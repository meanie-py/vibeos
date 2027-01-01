//! `vibeos-cli prune` and `vibeos-cli retention` in the native front door
//! (`tests/qemu/cli/prune.py`, `retention.py`, `trim.py`'s adapter).
//!
//! Every decision was already native (prune.rs: liveness, the protection gates, sizes, the
//! budget; trim.rs: the planner and the deleter; run_retention.rs: the run window;
//! retention.rs: owner, kill switch, policy, units, fleet compatibility). What moves here is
//! the maintenance lock, the printout, and the delete loop, which rechecks the kill switch
//! and live QEMUs/builds before EVERY directory.
//!
//! The interlock protocol is declared twice: tests/qemu/cli/maintenance.py (the reference
//! scheduled retention compares every lane against) and cli_front.rs's INTERLOCK_PROTOCOL /
//! WORKTREE_LOCKS, which a lane is judged by once its maintenance.py is retired.

use crate::share_blocks as sb;
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Error, Result};

use crate::share_nightly::{self, Round};
use crate::cli_front::{flock_nb, hostlock_dir, py_json_indent, worktree_lock};

const UNIT: &str = "vibeos-retention";

fn err(m: impl Into<String>) -> Error {
    Error::new(m.into())
}

/// A refusal the command prints as `<PREFIX>_REFUSED: msg` and exits 2 on
/// (`maintenance.MaintenanceError` / `ValueError` / `OSError` in the Python).
fn refused(m: impl Into<String>) -> Error {
    err(m).with_kind("Refused")
}

fn op(repo: &Path, name: &str, kwargs: Value) -> Result<Value> {
    vibeos_build::ops::api(repo, &json!({"op": name, "kwargs": kwargs}))
}

/// `prune._call`: a native "maintenance" error is a refusal.
fn prune_op(repo: &Path, name: &str, kwargs: Value) -> Result<Value> {
    op(repo, &format!("prune_{name}"), kwargs).map_err(|e| {
        if e.kind.as_deref() == Some("maintenance") { refused(e.message) } else { e }
    })
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// `prune._fmt`.
fn fmt_size(n: u64) -> String {
    let g = n as f64 / 1024f64.powi(3);
    if g >= 0.1 { format!("{g:6.1} G") } else { format!("{:6.0} M", n as f64 / 1024f64.powi(2)) }
}

/// Python's `format(x, "g")`.
fn py_g(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return if x.is_nan() { "nan".into() } else if x.is_infinite() { if x > 0.0 { "inf".into() } else { "-inf".into() } } else { "0".into() };
    }
    let sci = format!("{x:.5e}");
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let strip = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s };
    if (-4..6).contains(&exp) {
        strip(format!("{x:.*}", (5 - exp).max(0) as usize))
    } else {
        format!("{}e{}{:02}", strip(mantissa.to_owned()), if exp < 0 { '-' } else { '+' }, exp.abs())
    }
}

/// `str(OSError)` for an error about `path`.
fn py_oserror(e: &std::io::Error, path: &Path) -> String {
    match e.raw_os_error() {
        Some(code) => {
            // SAFETY: strerror returns a static NUL-terminated string.
            let msg = unsafe { std::ffi::CStr::from_ptr(libc::strerror(code)) }.to_string_lossy().into_owned();
            format!("[Errno {code}] {msg}: '{}'", path.display())
        }
        None => e.to_string(),
    }
}

fn read(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

fn resolve(p: &Path) -> PathBuf {
    vibeos_build::prune::resolve(p)
}

fn name(p: &Path) -> String {
    p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
}

fn paths(v: &Value) -> Vec<PathBuf> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(PathBuf::from).collect()
}

struct Fleet<'a> {
    repo: &'a Path,
    env: &'a Environment,
    hostlock: PathBuf,
}

impl Fleet<'_> {
    fn git_worktrees(&self) -> Result<Vec<PathBuf>> {
        Ok(paths(&prune_op(self.repo, "git_worktrees", json!({"repo": self.repo}))?))
    }

    fn live_qemu(&self, worktrees: &[PathBuf]) -> Result<Vec<PathBuf>> {
        Ok(paths(&prune_op(self.repo, "live_qemu", json!({"worktrees": worktrees}))?))
    }

    fn active_builds(&self, worktrees: &[PathBuf]) -> Result<Vec<PathBuf>> {
        let canonical = op(self.repo, "cli_canon_path", json!({"env": self.env}))?;
        Ok(paths(&prune_op(self.repo, "active_builds", json!({"worktrees": worktrees, "canonical": canonical}))?))
    }

    fn kill_switch(&self) -> bool {
        self.hostlock.join("maintenance-disabled").exists()
    }

    /// `maintenance.check_owner`.
    fn check_owner(&self) -> Result<()> {
        let refusal = op(self.repo, "retention_owner_refusal", json!({"dir": self.hostlock, "repo": resolve(self.repo)}))?;
        match refusal.as_str() {
            Some(r) if !r.is_empty() => Err(refused(r)),
            _ => Ok(()),
        }
    }

    /// `maintenance.activity(repo, exclusive=..., targets=...)` for cleanup.
    fn cleanup_lock(&self, exclusive: bool, targets: &[PathBuf]) -> Result<Vec<std::fs::File>> {
        std::fs::create_dir_all(&self.hostlock)?;
        let busy = |e: Error| if e.kind.as_deref() == Some("Busy") || e.message.contains("in progress") { refused(e.message) } else { e };
        let mut held = vec![flock_nb(&self.hostlock.join("maintenance.lock"),
            if exclusive { libc::LOCK_EX } else { libc::LOCK_SH },
            "fleet activity/cleanup in progress; retry after it completes").map_err(busy)?];
        for wt in targets {
            held.push(flock_nb(&worktree_lock(&self.hostlock, wt), libc::LOCK_EX,
                &format!("activity in progress in {}; retry after it completes", name(wt))).map_err(busy)?);
        }
        if exclusive || !targets.is_empty() {
            self.check_owner()?;
        }
        Ok(held)
    }

    /// `prune._select`, plus `--exclude`: the `--only` worktrees (all when unset) minus
    /// the excluded ones. A name in either list that matches no worktree is REFUSED: an
    /// exclusion is how a tree is kept out of a delete, so a typo must stop the run, not
    /// quietly let it act on the tree it was meant to protect.
    fn select(worktrees: Vec<PathBuf>, only: &[String], exclude: &[String]) -> Result<Vec<PathBuf>> {
        let names: std::collections::BTreeMap<String, PathBuf> = worktrees.iter().map(|w| (name(w), w.clone())).collect();
        for (flag, list) in [("--only", only), ("--exclude", exclude)] {
            let mut unknown: Vec<&String> = list.iter().filter(|n| !names.contains_key(*n)).collect();
            unknown.sort();
            unknown.dedup();
            if !unknown.is_empty() {
                let have: Vec<&String> = names.keys().collect();
                return Err(refused(format!("{flag} names no worktree: {} (have: {})",
                    unknown.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "),
                    have.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))));
            }
        }
        let chosen: Vec<PathBuf> = if only.is_empty() { worktrees } else { only.iter().map(|n| names[n].clone()).collect() };
        Ok(chosen.into_iter().filter(|w| !exclude.contains(&name(w))).collect())
    }

    /// `retention.verify_fleet`: every lane's CLI honours the interlock; optionally a quiet
    /// fleet; and the controls live outside every worktree.
    fn verify_fleet(&self, require_quiet: bool) -> Result<()> {
        let worktrees = self.git_worktrees()?;
        if worktrees.is_empty() {
            return Err(refused("cannot enumerate fleet for maintenance cutover"));
        }
        let ref_path = self.repo.join("tests/qemu/cli/maintenance.py");
        // Absent once the Python door is retired: an empty reference means "this binary's
        // native INTERLOCK_PROTOCOL" (retention::incompatible). Any other read error refuses.
        let reference = match std::fs::read(&ref_path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            r => r.map_err(|e| refused(py_oserror(&e, &ref_path)))?,
        };
        let lanes: Vec<Value> = worktrees.iter().map(|wt| json!({
            "path": wt,
            "maintenance": read(&wt.join("tests/qemu/cli/maintenance.py")),
            "main": read(&wt.join("tests/qemu/cli/__main__.py")),
            "front": read(&wt.join("tools/vibeos-test/src/cli_front.rs")),
        })).collect();
        let reference = String::from_utf8_lossy(&reference).into_owned();
        let bad = op(self.repo, "retention_incompatible", json!({"reference": reference, "lanes": lanes}))?;
        let bad: Vec<&str> = bad.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        if !bad.is_empty() {
            return Err(refused(format!("update maintenance admission before cutover: {}", bad.join(", "))));
        }
        if require_quiet && (!self.live_qemu(&worktrees)?.is_empty() || !self.active_builds(&worktrees)?.is_empty()) {
            return Err(refused("raw/legacy build or QEMU remains active; retry cutover when idle"));
        }
        let control = resolve(&self.hostlock);
        if worktrees.iter().any(|wt| control.starts_with(resolve(wt))) {
            return Err(refused("maintenance controls must be outside every worktree"));
        }
        Ok(())
    }
}

struct Opts {
    apply: bool,
    allow_self: bool,
    include_integration: bool,
    retain_gib: Option<f64>,
    min_free_gib: Option<f64>,
    idle_hours: f64,
    only: Vec<String>,
    exclude: Vec<String>,
}

/// `prune._prune`: plan, print, and (with apply) delete the eligible trees.
struct Cand { worktree: PathBuf, dirs: Vec<(PathBuf, u64)>, eligible: bool, skip: String }
impl Cand {
    fn total(&self) -> u64 {
        self.dirs.iter().map(|(_, s)| s).sum()
    }
}
/// A tree's row, and under one that goes, each folder --apply would delete: whoever knows of
/// something that must stay sees whether it is among them. (With --apply each is named as it goes.)
fn plan_rows(c: &Cand, apply: bool) -> Vec<String> {
    let (mark, note) = if c.eligible { ("PRUNE ", String::new()) } else { ("keep  ", format!("  ({})", c.skip)) };
    let mut rows = vec![format!("  {mark} {}  {}{note}", fmt_size(c.total()), name(&c.worktree))];
    if c.eligible && !apply {
        rows.extend(c.dirs.iter().map(|(d, size)| {
            format!("           {}  {}", fmt_size(*size), d.strip_prefix(&c.worktree).unwrap_or(d).display())
        }));
    }
    rows
}
fn full_prune(f: &Fleet, o: &Opts) -> Result<u8> {
    let all = f.git_worktrees()?;
    if all.is_empty() {
        println!("prune: no git worktrees found");
        return Ok(1);
    }
    let worktrees = allowed(f.repo, Fleet::select(all, &o.only, &o.exclude)?, &o.only)?;
    if o.apply {
        let control = resolve(&f.hostlock);
        if worktrees.iter().any(|wt| control.starts_with(resolve(wt))) {
            return Err(refused("host maintenance controls must be outside all worktrees"));
        }
    }
    let free = match o.min_free_gib {
        None => Value::Null,
        Some(_) => json!(vibeos_build::diskspace::free_bytes(f.repo)?),
    };
    // The survey reads every lane's build outputs; say so before a silence that can last a
    // minute on a cold cache, or the operator kills it as hung.
    eprintln!("prune: measuring build outputs in {} worktree(s)...", worktrees.len());
    let plan = prune_op(f.repo, "plan", json!({
        "repo": f.repo, "worktrees": worktrees, "live": f.live_qemu(&worktrees)?,
        "active": f.active_builds(&worktrees)?, "now": now(), "allow_self": o.allow_self,
        "include_integration": o.include_integration, "idle_hours": o.idle_hours,
        "retain_gib": o.retain_gib, "min_free_gib": o.min_free_gib, "free_bytes": free,
    }));
    let plan = match plan {
        Ok(p) => p,
        Err(e) if e.kind.as_deref() == Some("budget") => {
            println!("PRUNE_REFUSED: {}", e.message);
            return Ok(2);
        }
        Err(e) => return Err(e),
    };
    let candidates: Vec<Cand> = plan["candidates"].as_array().into_iter().flatten().map(|c| Cand {
        worktree: PathBuf::from(c["worktree"].as_str().unwrap_or("")),
        dirs: c["dirs"].as_array().into_iter().flatten()
            .map(|d| (PathBuf::from(d[0].as_str().unwrap_or("")), d[1].as_u64().unwrap_or(0))).collect(),
        eligible: c["eligible"] == true,
        skip: c["skip_reason"].as_str().unwrap_or("None").to_owned(),
    }).collect();
    let total = Cand::total;
    let reclaim: u64 = candidates.iter().filter(|c| c.eligible).map(total).sum();
    let held: u64 = candidates.iter().filter(|c| !c.eligible).map(total).sum();
    let header = if o.apply { "PRUNING" } else { "DRY-RUN (nothing deleted; pass --apply)" };
    println!("vibeos-cli prune — {header}\n");
    for c in &candidates {
        for line in plan_rows(c, o.apply) {
            println!("{line}");
        }
    }
    println!();
    println!("  reclaimable: {}   held (in use/recent): {}", fmt_size(reclaim), fmt_size(held));
    if let Some(budget) = plan["budget"].as_f64() {
        if held as f64 > budget * 1024f64.powi(3) {
            println!("  budget cannot be met: protected outputs exceed it; protection takes precedence");
        }
    }
    if !o.apply {
        println!("\n  → re-run with --apply to delete the PRUNE rows.");
        return Ok(0);
    }
    let (mut freed, mut failures) = (0u64, 0u32);
    for c in candidates.iter().filter(|c| c.eligible) {
        for (d, sz) in &c.dirs {
            f.check_owner()?; // the kill switch, rechecked for every directory
            // Never follow an ancestor symlink outside the selected worktree.
            let rel = d.strip_prefix(&c.worktree).map_err(|_| refused(format!("symlinked output path: {}", d.display())))?;
            if resolve(d) != resolve(&c.worktree).join(rel) {
                return Err(refused(format!("symlinked output path: {}", d.display())));
            }
            // Raw/legacy activity visible at deletion time.
            if !f.live_qemu(&worktrees)?.is_empty() || !f.active_builds(&worktrees)?.is_empty() {
                return Err(refused("live QEMU/build detected; nothing further removed"));
            }
            match std::fs::remove_dir_all(d) {
                Ok(()) => {
                    freed += sz;
                    println!("  removed {}", d.display());
                }
                Err(e) => {
                    failures += 1;
                    println!("  FAILED {}: {}", d.display(), py_oserror(&e, d));
                }
            }
        }
    }
    println!("\n  freed {}.", fmt_size(freed));
    Ok(u8::from(failures > 0))
}

fn runs_root(f: &Fleet) -> PathBuf {
    PathBuf::from(f.env.get("VIBEOS_ARTIFACT_ROOT").cloned().unwrap_or_else(|| "/tmp/vibeos-cli".into()))
}

fn runs_delete(plan: &Value) -> Vec<(PathBuf, u64)> {
    planned(plan, "delete")
}
fn planned(plan: &Value, what: &str) -> Vec<(PathBuf, u64)> {
    plan[what].as_array().into_iter().flatten()
        .map(|d| (PathBuf::from(d[0].as_str().unwrap_or("")), d[1].as_u64().unwrap_or(0))).collect()
}

/// Delete planned run dirs: (freed, failures), or None when the kill switch appeared.
fn delete_runs(f: &Fleet, root: &Path, delete: &[(PathBuf, u64)]) -> Option<(u64, usize)> {
    let (mut freed, mut failures) = (0u64, 0usize);
    for (d, sz) in delete {
        // rechecked per run, so a kill switch stops it mid-way
        if f.kill_switch() {
            println!("PRUNE_REFUSED: host maintenance-disabled kill switch is present");
            return None;
        }
        if d.is_symlink() || d.parent() != Some(root) {
            failures += 1;
            println!("  FAILED {}: not a run dir directly under {}", d.display(), root.display());
            continue;
        }
        match std::fs::remove_dir_all(d) {
            Ok(()) => freed += sz,
            Err(e) => {
                failures += 1;
                println!("  FAILED {}: {}", d.display(), py_oserror(&e, d));
            }
        }
    }
    Some((freed, failures))
}

/// The disk images of kept runs that passed (`run_retention::run_images`), under the
/// same guards as `delete_runs`.
fn delete_images(f: &Fleet, root: &Path, runs: &[(PathBuf, u64)]) -> Option<(u64, usize)> {
    let (mut freed, mut failures) = (0u64, 0usize);
    for (run, _) in runs {
        if f.kill_switch() {
            println!("PRUNE_REFUSED: host maintenance-disabled kill switch is present");
            return None;
        }
        let (bytes, failed) = crate::run_images::remove(root, run);
        freed += bytes;
        failures += failed.len();
        for line in failed {
            println!("  FAILED {line}");
        }
    }
    crate::run_images::settle(root);
    Some((freed, failures))
}

pub(crate) fn runs_folder(repo: &Path, env: &Environment) -> PathBuf {
    runs_root(&Fleet { repo, env, hostlock: hostlock_dir(env) })
}
/// The runs whose disk images may go now, as `prune --runs` finds them.
pub(crate) fn expired_images(repo: &Path, env: &Environment) -> Result<Vec<(PathBuf, u64)>> {
    let f = Fleet { repo, env, hostlock: hostlock_dir(env) };
    Ok(planned(&prune_op(repo, "runs_plan", runs_question(&f, None, false))?, "images"))
}
/// What removing images by itself makes way for.
pub(crate) fn images_stop(repo: &Path, env: &Environment) -> impl Fn() -> Option<String> {
    let f = Fleet { repo, env, hostlock: hostlock_dir(env) };
    let off = f.hostlock.join("maintenance-disabled");
    let stop = share_stop(runs_root(&f), staging(&f).join("handoff/BUILD-HOLD"));
    move || if off.exists() { Some("the maintenance-disabled kill switch is present".into()) } else { stop() }
}
/// What `runs_plan` is asked, here and in a trim.
fn runs_question(f: &Fleet, max_age_days: Option<f64>, scraps: bool) -> Value {
    json!({"root": runs_root(f), "now": now(), "max_age_days": max_age_days, "scraps": scraps, "named_in": notes(f),
        "printed_in": [staging(f)], "evidence_in": evidence(f), "journals": journals(f)})
}

/// Packs the request records of finished builds (`condense_records`), under the same guards.
fn pack_records(f: &Fleet, root: &Path, dirs: &[(PathBuf, u64)]) -> Option<(u64, usize)> {
    let (mut freed, mut failures) = (0u64, 0usize);
    for (d, _) in dirs {
        if f.kill_switch() {
            println!("PRUNE_REFUSED: host maintenance-disabled kill switch is present");
            return None;
        }
        let packed = if d.starts_with(root) && resolve(d) == resolve(root).join(d.strip_prefix(root).unwrap_or(d)) {
            crate::condense_records::condense(d)
        } else {
            Err(std::io::Error::other(format!("not under {}", root.display())))
        };
        match packed {
            Ok(bytes) => freed += bytes,
            Err(e) => {
                failures += 1;
                println!("  FAILED {}: {e}", d.display());
            }
        }
    }
    Some((freed, failures))
}

/// Where the notes are whose runs stay: this tree's docs with the roadmap, the expected results of
/// tests and payloads (they name the Windows 11 run they come from), and what the lanes keep.
fn notes(f: &Fleet) -> Vec<PathBuf> {
    let home = PathBuf::from(f.env.get("HOME").cloned().unwrap_or_default());
    let in_repo = ["docs", "tools/payloads", "tools/conformance-baseline"].map(|d| f.repo.join(d));
    in_repo.into_iter().chain([home.join("vibeos-rust-staging")]).collect()
}
/// The lanes' files. Saved console output lies among them, so for a run's disk images only an
/// `.md` file here counts as a note, and whatever is in the folders of `evidence`. A note keeps a
/// run's logs, and a failed run's images.
fn staging(f: &Fleet) -> PathBuf {
    PathBuf::from(f.env.get("HOME").cloned().unwrap_or_default()).join("vibeos-rust-staging")
}
/// Where the proofs of open bugs are kept, whatever kind of file they are.
fn evidence(f: &Fleet) -> [PathBuf; 3] {
    ["research/landings", "handoff", "analyst"].map(|d| staging(f).join(d))
}
/// The integrator's journal lists nearly every run by its short name; that asks for none.
fn journals(f: &Fleet) -> [PathBuf; 1] {
    [staging(f).join("handoff/merge-integrator.md")]
}

/// Command outputs and test folders from the plan, each of which must stand directly in `parent`.
fn delete_scraps(f: &Fleet, parent: &Path, dirs: &[(PathBuf, u64)]) -> Option<(u64, usize)> {
    let (mut freed, mut failures) = (0u64, 0usize);
    for (d, size) in dirs {
        if f.kill_switch() {
            println!("PRUNE_REFUSED: host maintenance-disabled kill switch is present");
            return None;
        }
        // Tests make folders read-only, which a plain removal stops at.
        let removed = if d.is_symlink() || d.parent() != Some(parent) {
            Err(std::io::Error::other(format!("not a folder directly under {}", parent.display())))
        } else {
            crate::tooling::writable(d).and_then(|()| std::fs::remove_dir_all(d))
        };
        match removed {
            Ok(()) => freed += size,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                failures += 1;
                println!("  FAILED {}: {e}", d.display());
            }
        }
    }
    Some((freed, failures))
}

/// `prune --runs`: CLI run dirs past the retention window, the disk images of passed runs
/// after half a day, and what single commands and our tests left behind.
fn runs(f: &Fleet, apply: bool, max_age_days: Option<f64>) -> Result<u8> {
    let root = runs_root(f);
    let plan = match prune_op(f.repo, "runs_plan", runs_question(f, max_age_days, true)) {
        Ok(p) => p,
        Err(e) => {
            println!("PRUNE_REFUSED: {}", e.message);
            return Ok(2);
        }
    };
    let header = if apply { "PRUNING" } else { "DRY-RUN (nothing deleted; pass --apply)" };
    println!("vibeos-cli prune --runs — {header}  ({}, older than {}d)\n", root.display(), py_g(plan["max_age_days"].as_f64().unwrap_or(0.0)));
    let delete = runs_delete(&plan);
    for k in plan["kept"].as_array().into_iter().flatten() {
        println!("  keep   {}  {:5} runs  ({})", fmt_size(k[2].as_u64().unwrap_or(0)), k[1].as_u64().unwrap_or(0), k[0].as_str().unwrap_or(""));
    }
    let mark = if apply { "PRUNE " } else { "would " };
    println!("  {mark} {}  {:5} runs", fmt_size(delete.iter().map(|(_, s)| s).sum()), delete.len());
    let images = planned(&plan, "images");
    if !images.is_empty() {
        println!("  {mark} {}  {:5} runs' disk images (passed a day ago or failed a week ago; their logs stay)", fmt_size(images.iter().map(|(_, s)| s).sum()), images.len());
    }
    let (commands, temps, logs) = (planned(&plan, "commands"), planned(&plan, "temps"), planned(&plan, "logs"));
    let records = planned(&plan, "records");
    let sum = |l: &[(PathBuf, u64)]| fmt_size(l.iter().map(|(_, s)| s).sum());
    if !records.is_empty() {
        println!("  {} {}  {:5} finished builds' request records, into one packed file each", if apply { "PACK  " } else { "would pack" }, sum(&records), records.len());
    }
    if !commands.is_empty() {
        println!("  {mark} {}  {:5} outputs of commands outside a run (passed 3 days, others 14)", sum(&commands), commands.len());
    }
    if !temps.is_empty() {
        println!("  {mark} {}  {:5} temp folders of our tests, a day old and in nobody's use", sum(&temps), temps.len());
    }
    for (log, size) in &logs {
        println!("  {} {}  {} (kept once, as .previous)", if apply { "ROTATE" } else { "would rotate" }, fmt_size(*size), log.display());
    }
    let list = root.join(if apply { "prune-runs-applied.txt" } else { "prune-runs-planned.txt" });
    let lines: String = [("run", &delete), ("images", &images), ("command", &commands), ("test folder", &temps), ("log", &logs), ("pack", &records)]
        .iter()
        .flat_map(|(what, l)| l.iter().map(move |(p, size)| (what, p, size)))
        .map(|(what, p, size)| {
            let why = plan[what].as_array().into_iter().flatten()
                .find(|x| x[0].as_str().is_some_and(|x| Path::new(x) == p.as_path()))
                .and_then(|x| x[2].as_str()).filter(|w| !w.is_empty());
            format!("{what}\t{size}\t{}{}\n", p.display(), why.map(|w| format!("\t{w}")).unwrap_or_default())
        })
        .collect();
    if let Err(e) = std::fs::write(&list, lines) {
        println!("PRUNE_REFUSED: cannot write the list: {}", py_oserror(&e, &list));
        return Ok(2);
    }
    println!("  list   {}", list.display());
    if !apply {
        println!("\n  → re-run with --apply to delete.");
        return Ok(0);
    }
    let Some((freed, failures)) = delete_runs(f, &root, &delete) else {
        return Ok(2);
    };
    let Some((image_bytes, image_failures)) = delete_images(f, &root, &images) else {
        return Ok(2);
    };
    let Some((command_bytes, command_failures)) = delete_scraps(f, &root.join("gate-commands/commands"), &commands) else {
        return Ok(2);
    };
    let tmp = PathBuf::from(plan["tmp"].as_str().unwrap_or("/tmp"));
    let Some((temp_bytes, temp_failures)) = delete_scraps(f, &tmp, &temps) else {
        return Ok(2);
    };
    let Some((record_bytes, record_failures)) = pack_records(f, &root, &records) else {
        return Ok(2);
    };
    let (mut log_bytes, mut log_failures) = (0, 0);
    for (log, _) in &logs {
        match vibeos_build::run_retention::rotate_command_log(log) {
            Ok(bytes) => log_bytes += bytes,
            Err(e) => {
                log_failures += 1;
                println!("  FAILED {}: {}", log.display(), py_oserror(&e, log));
            }
        }
    }
    println!("\n  freed {} ({} runs, the disk images of {} more, {} command outputs, {} test folders, {} builds' records packed).",
        fmt_size(freed + image_bytes + command_bytes + temp_bytes + record_bytes + log_bytes), delete.len() - failures, images.len(),
        commands.len() - command_failures, temps.len() - temp_failures, records.len() - record_failures);
    Ok(u8::from(failures + image_failures + command_failures + temp_failures + record_failures + log_failures > 0))
}

/// The trim plan of every worktree that has one, and how many could not be planned. A tree
/// removed meanwhile (2026-12-06) is only named. One that is there but cannot be read is named
/// with its error, gets no plan, so nothing in it is deleted, and makes the run exit 1; it does
/// not cost the other trees their trim (2026-12-21).
/// Four trees at a time: planning only reads. One line per tree as it is done: some forty trees took a
/// quarter of an hour without a word on 2026-12-26.
fn plan_each(worktrees: &[PathBuf], plan: impl Fn(&Path) -> Result<Value> + Sync) -> (Vec<(PathBuf, Value)>, usize) {
    let (next, done) = (AtomicUsize::new(0), Mutex::new((Vec::new(), 0, 0)));
    std::thread::scope(|s| {
        for _ in 0..worktrees.len().min(4) {
            s.spawn(|| {
                while let Some(wt) = worktrees.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let at = Instant::now();
                    let planned = plan(wt);
                    let mut g = done.lock().unwrap();
                    let (plans, unreadable, looked_at) = &mut *g;
                    *looked_at += 1;
                    let place = format!("[{looked_at}/{}]", worktrees.len());
                    match planned {
                        Ok(p) => {
                            println!("  {place} {}: looked through in {} s", name(wt), at.elapsed().as_secs());
                            plans.push((wt.clone(), p));
                        }
                        Err(_) if vanished(wt) => println!("  {place} SKIPPED {}: worktree removed during the trim", name(wt)),
                        Err(e) => {
                            println!("  {place} FAILED {}: cannot plan it, nothing in it is trimmed: {}", name(wt), e.message);
                            *unreadable += 1;
                        }
                    }
                }
            });
        }
    });
    let (plans, unreadable, _) = done.into_inner().unwrap();
    (plans, unreadable)
}

/// The worktrees a prune or trim started from `repo` may plan for, and the off-limits ones it
/// leaves out. Leaving those out hung on somebody remembering `--exclude` (2026-12-27).
fn keep_out(repo: &Path, trees: Vec<PathBuf>, only: &[String]) -> Result<(Vec<PathBuf>, Vec<String>)> {
    let never = vibeos_build::trim::off_limits_trees();
    let (out, go): (Vec<PathBuf>, Vec<PathBuf>) =
        trees.into_iter().partition(|w| never.contains(&name(w).as_str()) && resolve(w) != resolve(repo));
    let out: Vec<String> = out.iter().map(|w| name(w)).collect();
    match out.iter().find(|n| only.contains(n)) {
        Some(n) => Err(refused(format!("{n} is off limits to a prune from another tree: it stands in tools/vibeos-build/src/off_limits.txt"))),
        None => Ok((go, out)),
    }
}

/// [`keep_out`], with its line of output.
fn allowed(repo: &Path, trees: Vec<PathBuf>, only: &[String]) -> Result<Vec<PathBuf>> {
    let (trees, out) = keep_out(repo, trees, only)?;
    if !out.is_empty() {
        println!("prune: skipped {}: off limits to the fleet's tools (tools/vibeos-build/src/off_limits.txt)", out.join(", "));
    }
    Ok(trees)
}

/// `prune --trim`: superseded cargo units + idle ad-hoc target trees.
fn trim(f: &Fleet, apply: bool, idle_hours: f64, only: &[String], exclude: &[String]) -> Result<u8> {
    let worktrees = Fleet::select(f.git_worktrees()?, only, exclude)?;
    if worktrees.is_empty() {
        println!("prune: no git worktrees found");
        return Ok(1);
    }
    let worktrees = allowed(f.repo, worktrees, only)?;
    let idle = if idle_hours == 0.0 {
        let free = vibeos_build::diskspace::free_bytes(f.repo)?;
        let idle = vibeos_build::trim::default_idle_hours(free);
        if idle < 24.0 {
            println!("prune: only {} free, so idle means {}h instead of 24h", fmt_size(free).trim(), py_g(idle));
        }
        idle
    } else {
        idle_hours
    };
    if !idle.is_finite() || idle < 1.0 {
        println!("PRUNE_REFUSED: --trim needs --idle-hours >= 1");
        return Ok(2);
    }
    let header = if apply { "TRIMMING" } else { "DRY-RUN (nothing deleted; pass --apply)" };
    println!("vibeos-cli prune --trim — {header}  (untouched >= {}h)\n", py_g(idle));
    let total = |p: &Value| p["paths"].as_array().into_iter().flatten().map(|x| x[1].as_u64().unwrap_or(0)).sum::<u64>();
    let n = |p: &Value, k: &str| p[k].as_u64().unwrap_or(0);
    let (mut plans, unreadable) = plan_each(&worktrees, |wt| {
        op(f.repo, "trim_plan_worktree", json!({"worktree": wt, "now": now(), "idle_hours": idle}))
    });
    plans.sort_by_key(|(wt, p)| (std::cmp::Reverse(total(p)), wt.clone()));
    println!();
    for (wt, p) in &plans {
        if p["paths"].as_array().is_some_and(|a| !a.is_empty()) {
            println!("  {}  {}  ({} superseded units, {} ad-hoc dirs, {} dead custom targets, {} retired layouts, {} idle caches, {} stale incremental, {} unregistered, {} paths from an older cargo)",
                fmt_size(total(p)), name(wt), n(p, "superseded_units"), n(p, "adhoc_dirs"), n(p, "dead_targets"),
                n(p, "retired_dirs"), n(p, "idle_caches"), n(p, "stale_incremental"),
                p["unregistered"].as_array().map_or(0, Vec::len), p["older"].as_array().map_or(0, Vec::len));
        }
    }
    // The rustconv port staging root is shared by every lane, so it is outside any --only.
    if only.is_empty() {
        let root = f.env.get("RUSTCONV_PORT_STATE").map_or_else(
            || PathBuf::from(f.env.get("HOME").cloned().unwrap_or_default()).join("vibeos-rust-staging/port"), PathBuf::from);
        let staging = op(f.repo, "trim_plan_port_staging", json!({"root": root, "now": now(), "idle_hours": idle}))?;
        if staging["paths"].as_array().is_some_and(|a| !a.is_empty()) {
            println!("  {}  {}  ({} idle port cargo targets)", fmt_size(total(&staging)), root.display(), n(&staging, "adhoc_dirs"));
            plans.push((root, staging));
        }
    }
    // So is the lint facts store: evicted least recently used first, down to its cap.
    if only.is_empty() {
        let root = vibeos_build::build_policy::lint_facts_dir(f.repo, f.env)?;
        let facts = op(
            f.repo,
            "trim_plan_lint_facts",
            json!({"root": root, "now": now()}),
        )?;
        if facts["paths"].as_array().is_some_and(|a| !a.is_empty()) {
            println!(
                "  {}  {}  ({} least recently used lint facts over the cap)",
                fmt_size(total(&facts)),
                root.display(),
                n(&facts, "idle_caches")
            );
            plans.push((root, facts));
        }
    }
    // And the CLI's run dirs past their retention (`prune --runs`, same plan and keep rules):
    // nothing else runs it, and 9,738 of them had regrown to 38.5G (2026-12-13).
    let (mut old_runs, mut old_images) = (Vec::new(), Vec::new());
    let runs_dir = runs_root(f);
    if only.is_empty() {
        let plan = prune_op(f.repo, "runs_plan", runs_question(f, None, false));
        if let Err(e) = &plan {
            println!("  no CLI run goes: {e}");
        }
        if let Ok(plan) = plan {
            old_runs = runs_delete(&plan);
            old_images = planned(&plan, "images");
            if !old_images.is_empty() {
                println!("  {}  {}  (disk images of {} finished runs)", fmt_size(old_images.iter().map(|(_, s)| s).sum()),
                    runs_dir.display(), old_images.len());
            }
            if !old_runs.is_empty() {
                println!("  {}  {}  ({} CLI runs older than {}d)", fmt_size(old_runs.iter().map(|(_, s)| s).sum()),
                    runs_dir.display(), old_runs.len(), py_g(plan["max_age_days"].as_f64().unwrap_or(0.0)));
            }
        }
    }
    let runs_total: u64 = old_runs.iter().chain(&old_images).map(|(_, s)| s).sum();
    println!("\n  trimmable: {}", fmt_size(plans.iter().map(|(_, p)| total(p)).sum::<u64>() + runs_total));
    println!("  (hard-linked and shared files count in full: expect about two thirds of that on the disk)");
    if !apply {
        println!("\n  → re-run with --apply to delete.");
        return Ok(u8::from(unreadable > 0));
    }
    if f.kill_switch() {
        println!("PRUNE_REFUSED: host maintenance-disabled kill switch is present");
        return Ok(2);
    }
    let (mut freed, mut failures) = (0u64, unreadable);
    for (wt, p) in &plans {
        let r = match op(f.repo, "trim_apply", json!({"root": wt, "plan": p})) {
            Ok(r) => r,
            Err(_) if vanished(wt) => {
                println!("  SKIPPED {}: worktree removed during the trim", name(wt));
                continue;
            }
            Err(e) => return Err(e),
        };
        println!("  {} removed from {}", fmt_size(r["freed"].as_u64().unwrap_or(0)).trim(), name(wt));
        for line in r["failures"].as_array().into_iter().flatten() {
            println!("  FAILED {}", line.as_str().unwrap_or(""));
        }
        for profile in r["busy"].as_array().into_iter().flatten() {
            println!("  SKIPPED {}: a cargo build holds it", profile.as_str().unwrap_or(""));
        }
        freed += r["freed"].as_u64().unwrap_or(0);
        failures += r["failures"].as_array().map_or(0, Vec::len);
    }
    let Some((runs_freed, runs_failed)) = delete_runs(f, &runs_dir, &old_runs) else {
        return Ok(2);
    };
    let Some((image_bytes, image_failures)) = delete_images(f, &runs_dir, &old_images) else {
        return Ok(2);
    };
    freed += runs_freed + image_bytes;
    failures += runs_failed + image_failures;
    println!("  freed {}.", fmt_size(freed));
    Ok(u8::from(failures > 0))
}

/// A worktree that no longer exists: removed by its lane since `git worktree list` named it.
fn vanished(wt: &Path) -> bool {
    matches!(std::fs::symlink_metadata(wt), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// `--pin-owner` / `--unpin-owner`: arm or disarm --apply for this checkout.
fn pin(f: &Fleet, unpin: bool) -> Result<u8> {
    let pin = f.hostlock.join("maintenance-owner");
    let me = resolve(f.repo).display().to_string();
    let current = read(&pin).unwrap_or_default().trim().to_owned();
    if unpin {
        if current.is_empty() {
            println!("prune: no owner is pinned ({})", pin.display());
            return Ok(0);
        }
        if current != me {
            println!("PRUNE_REFUSED: the pin belongs to {current}; unpin it from there");
            return Ok(2);
        }
        std::fs::remove_file(&pin)?;
        println!("prune: unpinned {me}");
        return Ok(0);
    }
    if !current.is_empty() && current != me {
        println!("PRUNE_REFUSED: {current} already owns cleanup; unpin it from there first");
        return Ok(2);
    }
    // A quiet fleet is NOT required: --only prunes closed lanes while live ones work.
    if let Err(e) = f.verify_fleet(false) {
        println!("PRUNE_REFUSED: {}", e.message); // ValueError, native ones included
        return Ok(2);
    }
    std::fs::create_dir_all(&f.hostlock)?;
    std::fs::write(&pin, format!("{me}\n"))?;
    println!("prune: pinned {me} as cleanup owner ({}); `--unpin-owner` releases it", pin.display());
    if f.kill_switch() {
        println!("  note: the maintenance-disabled kill switch is present, so --apply still refuses");
    }
    Ok(0)
}

/// `prune._lock_targets`: the --only worktrees when each runs a CLI holding its own
/// worktree lock; otherwise none (lock the whole host).
fn lock_targets(f: &Fleet, only: &[String]) -> Result<Vec<PathBuf>> {
    if only.is_empty() {
        return Ok(Vec::new());
    }
    let names: std::collections::BTreeMap<String, PathBuf> = f.git_worktrees()?.into_iter().map(|w| (name(&w), w)).collect();
    let targets: Vec<PathBuf> = only.iter().filter_map(|n| names.get(n).cloned()).collect();
    if targets.len() != only.len() {
        return Ok(Vec::new()); // the prune names the unknown worktree
    }
    let mut legacy = Vec::new();
    for wt in &targets {
        let text = |rel: &str| read(&wt.join(rel)).unwrap_or_default();
        let ok = op(f.repo, "retention_worktree_locks", json!({"maintenance": text("tests/qemu/cli/maintenance.py"),
            "main": text("tests/qemu/cli/__main__.py"), "front": text("tools/vibeos-test/src/cli_front.rs")}))?;
        if ok != true {
            legacy.push(name(wt));
        }
    }
    if !legacy.is_empty() {
        println!("prune: {} predate per-worktree locks (merge master there to fix); locking the whole host instead, \
                  so every running command blocks this", legacy.join(", "));
        return Ok(Vec::new());
    }
    Ok(targets)
}

/// `prune --share`: identical files use the same disk blocks from then on. With `--only`, just
/// those worktrees; else every worktree but the excluded ones, the seeds and the store.
/// `night` makes it the nightly round, which ends for what another one waits out.
fn share(f: &Fleet, apply: bool, new: bool, only: &[String], exclude: &[String], night: Option<&NightRules>) -> Result<Round> {
    let home = f.env.get("HOME").cloned().unwrap_or_default();
    let state = share_nightly::state_dir(&home);
    let handoff = staging(f).join("handoff");
    if let Some(why) = share_nightly::stopped_for_good(&state, &handoff).filter(|_| apply) {
        return Err(refused(format!("sharing is stopped: {why}")));
    }
    let all = f.git_worktrees()?;
    let never = vibeos_build::trim::off_limits_trees();
    if let Some(n) = only.iter().find(|n| never.contains(&n.as_str())) {
        return Err(refused(format!("{n} is never shared: it stands in tools/vibeos-build/src/off_limits.txt")));
    }
    let mut trees = Fleet::select(all.clone(), only, exclude)?;
    trees.retain(|w| !never.contains(&name(w).as_str()));
    let skip: Vec<PathBuf> = all.iter().filter(|w| !trees.contains(w)).cloned().collect();
    let mut roots = trees.clone();
    if only.is_empty() {
        roots.extend([crate::cli_seed::root()?, artifact_store(f.env)]);
    }
    roots.retain(|r| r.is_dir());
    let header = if apply { "SHARING" } else { "DRY-RUN (nothing changed; pass --apply)" };
    println!("vibeos-cli prune --share — {header}  (files from {} KiB up)", SHARE_FROM >> 10);
    println!("  left out: {}", if skip.is_empty() { "no worktree".into() } else { skip.iter().map(|w| name(w)).collect::<Vec<_>>().join(", ") });
    let runs = PathBuf::from(f.env.get("VIBEOS_ARTIFACT_ROOT").map_or("/tmp/vibeos-cli", String::as_str));
    std::fs::create_dir_all(&runs)?;
    let free = vibeos_build::diskspace::free_bytes(f.repo)?;
    // `--new` goes on where the last whole round began; without one it is a whole round itself.
    let stamp = runs.join("share-blocks.last");
    let left_out: Vec<String> = skip.iter().map(|w| name(w)).collect();
    // Blocks that these use as well don't become free. Trees that are never shared aren't even
    // looked at, and with --only looking at all the others would take longer than the round.
    let beside: Vec<PathBuf> = if only.is_empty() { skip.iter().filter(|w| !never.contains(&name(w).as_str())).cloned().collect() } else { vec![] };
    let since = if new { last_round(&read(&stamp).unwrap_or_default(), &left_out) } else { None };
    if new {
        match since {
            Some(t) => println!("  only files changed since {} and their twins", clock(t)),
            None => println!("  no earlier round covers these trees, so this one looks at every file"),
        }
    }
    let began = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as i64);
    let hold = handoff.join("BUILD-HOLD");
    std::fs::create_dir_all(&state)?;
    let sign = state.join(share_nightly::SIGN);
    let for_good = || share_nightly::stopped_for_good(&state, &handoff).map(|why| format!("sharing is stopped: {why}"));
    let nights_end = night.map(|n| n.over);
    let over = || for_good().or_else(|| nights_end.and_then(|ends| ends()));
    let look = Duration::from_secs(5);
    let brake: Box<sb::Ask> = match night {
        Some(n) => Box::new(share_brake(n.stop, &over, host_busy, PATIENCE, look)),
        None => Box::new(share_brake(share_stop(runs.clone(), hold.clone()), &over, host_busy, PATIENCE, look)),
    };
    // The search waits too, and keeps what it has found: it takes a quarter of an hour.
    let wait = night.map(|n| share_brake(n.stop, &over, || false, PATIENCE, look));
    let halt = wait.as_ref().map(|w| w as &sb::AskAll);
    if apply && night.is_none() {
        if let Some(why) = share_stop(runs.clone(), hold)() {
            return Err(refused(format!("{why}; --share works between two gates")));
        }
    }
    let at = if apply { list_of_this_run(&runs)? } else { runs.join("share-blocks.jsonl") };
    let mut log = std::io::BufWriter::new(std::fs::File::create(&at)?);
    let r = sb::run(&roots, sb::Options { skip: &skip, beside: &beside, min: SHARE_FROM, threads: 6, apply: if apply { Some(&brake) } else { None }, log: Some(&mut log), memory: Some((&runs.join("share-blocks.hashes"), !only.is_empty() || since.is_some())), since, halt, in_use: night.map(|n| n.in_use), sign: Some(&sign) })?;
    std::io::Write::flush(&mut log)?;
    println!("\n  file size              files   would share       freed");
    for (i, c) in r.classes.iter().enumerate().filter(|(_, c)| c.files > 0) {
        let label = match sb::CLASSES.get(i) {
            Some(to) => format!("below {} KiB", to >> 10),
            None => "above".into(),
        };
        println!("  {label:<16}{:>12}{:>14}{:>12}", c.files, c.to_share, fmt_size(c.bytes).trim());
    }
    println!("\n  by place:");
    let mut places: Vec<_> = r.places.iter().filter(|(_, b)| **b > 0).collect();
    places.sort_by_key(|(_, b)| std::cmp::Reverse(**b));
    for (place, bytes) in places {
        println!("  {place:<24}{:>12}", fmt_size(*bytes).trim());
    }
    if beside.len() < skip.len() {
        println!("\n  may be less: files of {} that already share blocks with these weren't looked at", if only.is_empty() { never.join(" and ") } else { "the other worktrees, the seeds and the store".into() });
    }
    println!("\n  total {}; those files lie in {} pieces, {} once shared", fmt_size(r.total()).trim(), r.pieces.0, r.pieces.1);
    println!("  compared {} of files with a twin and {} without; read {} of it, the rest was known from an earlier run",
        fmt_size(r.read_matched).trim(), fmt_size(r.read_unmatched).trim(), fmt_size(r.read).trim());
    println!("  took {:.0} s to list, {:.0} s for the block maps, {:.0} s to read, {:.0} s to share", r.walk_s, r.maps_s, r.read_s, r.share_s);
    if r.unreadable > 0 {
        println!("  {} files left out: not readable, or not on the disk yet", r.unreadable);
    }
    if r.left > 0 {
        println!("  {} files left alone: their worktrees got busy", r.left);
    }
    if let Some(why) = &r.stopped {
        println!("  STOPPED before the end: {why}. What is shared stays; run it again for the rest");
    }
    if apply {
        let now = vibeos_build::diskspace::free_bytes(f.repo)?;
        println!("  shared {}; {} files left alone because they had changed; free space {} -> {}",
            fmt_size(r.shared).trim(), r.refused, fmt_size(free).trim(), fmt_size(now).trim());
        println!("  read {} of the shared files again: {} as before, {} changed by somebody else meanwhile, {} WRONG",
            r.checked + r.changed + r.wrong.len() as u64, r.checked, r.changed, r.wrong.len());
    }
    println!("  every group of identical files: {}", at.display());
    if apply {
        let whole = r.stopped.is_none() && r.wrong.is_empty() && r.left == 0 && only.is_empty();
        if whole {
            std::fs::write(&stamp, std::iter::once(began.to_string()).chain(left_out).collect::<Vec<_>>().join("\n"))?;
        }
        let line = format!("{}  {}: shared {}, free {} -> {}, {} checked, {} wrong{}  {}", clock(began), if since.is_some() { "new files" } else { "all files" },
            fmt_size(r.shared).trim(), fmt_size(free).trim(), fmt_size(vibeos_build::diskspace::free_bytes(f.repo)?).trim(), r.checked, r.wrong.len(),
            if whole { "" } else { ", not a whole round" }, at.display());
        let history = runs.join("share-blocks.history");
        std::io::Write::write_all(&mut std::fs::OpenOptions::new().create(true).append(true).open(&history)?, format!("{line}\n").as_bytes())?;
        println!("  this round, also in {}:\n  {line}", history.display());
    }
    if !r.wrong.is_empty() && night.is_none() {
        share_nightly::stop_for_good(&state, &handoff, &r.wrong, local_now())?;
    }
    Ok(Round { shared: r.shared, checked: r.checked + r.changed + r.wrong.len() as u64, wrong: r.wrong, stopped: r.stopped, without: vec![], left: r.left })
}

/// What the nightly round makes way for.
struct NightRules<'a> {
    stop: &'a (dyn Fn() -> Option<String> + Sync),
    /// Why the round ends instead of waiting.
    over: &'a (dyn Fn() -> Option<String> + Sync),
    in_use: &'a dyn Fn(&Path) -> bool,
}
const INTEGRATOR: &str = "vibeos-integration";
/// Memory for the round itself and for a build that starts beside it.
const NIGHT_MEMORY: u64 = 8 << 30;

/// Why the nightly round may not go on now, though perhaps later. Another round waits for a gate
/// and an install; this one also makes way for whatever the integrator does. The lanes' installs
/// follow one another all night, so it leaves out their worktrees instead (`nightly_run`).
fn night_stop(runs: PathBuf, hold: PathBuf, seeds: PathBuf, integrator: Option<PathBuf>) -> impl Fn() -> Option<String> + Sync {
    move || {
        if let Some(why) = make_way(&runs, &hold, &["gate", "land"]) {
            return Some(why);
        }
        if let Some(arch) = seed_being_published(&seeds) {
            return Some(format!("the {arch} seed is being published"));
        }
        let tree = integrator.as_ref()?;
        let work = ["build", "check", "check-tooling", "smoke", "conformance", "install-smoke"];
        crate::store_gc::running_in(&runs, &work, Some(tree)).map(|run| format!("the integrator's worktree is busy ({run})"))
    }
}
/// Why the nightly round ends: its hours are over, or its own memory is needed.
fn night_over(clock: fn() -> chrono::NaiveDateTime, memory: fn() -> u64) -> Option<String> {
    if share_nightly::outside(clock()) {
        return Some("its hours are over".into());
    }
    (memory() < NIGHT_MEMORY).then(|| "memory is short".into())
}
/// A publication reads the integrator's build and holds the seed's lock alone; `--seed` shares it.
fn seed_being_published(seeds: &Path) -> Option<String> {
    std::fs::read_dir(seeds).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "lock"))
        .find(|p| std::fs::File::open(p).is_ok_and(|f| matches!(f.try_lock_shared(), Err(std::fs::TryLockError::WouldBlock))))
        .map(|p| p.file_stem().unwrap_or_default().to_string_lossy().into_owned())
}
fn local_now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}
fn available_memory() -> u64 {
    vibeos_build::build_bench::read_meminfo(Path::new("/proc/meminfo")).ok().and_then(|m| m.get("MemAvailable").copied()).unwrap_or(0)
}
/// Whether a worktree has `master` checked out, by its own files: asked every few seconds.
fn on_master(tree: &Path) -> bool {
    let git = tree.join(".git");
    let dir = read(&git).and_then(|t| t.trim().strip_prefix("gitdir: ").map(PathBuf::from)).unwrap_or(git);
    read(&dir.join("HEAD")).is_some_and(|h| h.trim() == "ref: refs/heads/master")
}

fn nightly(f: &Fleet, what: &str) -> Result<u8> {
    let home = f.env.get("HOME").cloned().unwrap_or_default();
    let handoff = staging(f).join("handoff");
    match what {
        "status" => share_nightly::status(&home, &handoff),
        "remove" => share_nightly::remove(&home, &systemctl)?,
        "install" => {
            // The main checkout stays; a lane's worktree goes when its branch has landed.
            let main = f.git_worktrees()?.into_iter().find(|w| w.join(".git").is_dir()).ok_or_else(|| refused("no main checkout found"))?;
            share_nightly::install(&home, &handoff, &std::env::current_exe()?, &main, &systemctl)?;
        }
        _ => return nightly_run(f, &home),
    }
    Ok(0)
}

/// Whether a file's worktree is in use: looked up every few seconds, and at once after a pause,
/// which sets `old`.
fn trees_in_use<'a>(busy: impl Fn() -> Vec<PathBuf> + 'a, old: &'a std::sync::atomic::AtomicBool) -> impl Fn(&Path) -> bool + 'a {
    let seen = std::cell::RefCell::new(None::<(Instant, Vec<PathBuf>)>);
    move |p| {
        let mut seen = seen.borrow_mut();
        if old.swap(false, Ordering::SeqCst) || seen.as_ref().is_none_or(|s| s.0.elapsed() > Duration::from_secs(5)) {
            *seen = Some((Instant::now(), busy()));
        }
        seen.as_ref().is_some_and(|s| s.1.iter().any(|w| p.starts_with(w)))
    }
}
fn nightly_run(f: &Fleet, home: &str) -> Result<u8> {
    let trees = f.git_worktrees()?;
    let integrator = trees.iter().find(|w| name(w) == INTEGRATOR).cloned();
    let handoff = staging(f).join("handoff");
    let ask = night_stop(runs_root(f), handoff.join("BUILD-HOLD"), crate::cli_seed::root()?, integrator.clone());
    let old = std::sync::atomic::AtomicBool::new(false);
    let stop = || ask().inspect(|_| old.store(true, Ordering::SeqCst));
    let over = || night_over(local_now, available_memory);
    let busy = || -> Vec<(PathBuf, &str)> {
        // Unreadable process tables count as "everything builds", as for prune.
        let mut all: Vec<(PathBuf, &str)> = f.active_builds(&trees).unwrap_or_else(|_| trees.clone()).into_iter().map(|w| (w, "building")).collect();
        all.extend(integrator.iter().filter(|w| !on_master(w)).map(|w| (w.clone(), "not on master")));
        all.extend(crate::store_gc::trees_running(&runs_root(f), &["install-smoke"]).into_iter().map(|w| (w, "installing")));
        all
    };
    let in_use = trees_in_use(|| busy().into_iter().map(|(w, _)| w).collect(), &old);
    let mut round = || -> Result<Round> {
        let skip = busy();
        // The program is a copy from its installation: the list may have grown since.
        let grown = std::process::Command::new("git").arg("-C").arg(f.repo).args(["show", "origin/master:tools/vibeos-build/src/off_limits.txt"]).output()?;
        if !grown.status.success() {
            return Err(err("the list of worktrees that are never shared can't be read from origin/master"));
        }
        let grown = String::from_utf8_lossy(&grown.stdout).into_owned();
        let exists = |n: &String| trees.iter().any(|w| name(w) == *n);
        let mut exclude: Vec<String> = grown.lines().map(|l| l.split('#').next().unwrap_or("").trim().to_owned()).filter(exists).collect();
        exclude.extend(skip.iter().map(|(w, _)| name(w)));
        exclude.sort();
        exclude.dedup();
        let mut r = share(f, true, true, &[], &exclude, Some(&NightRules { stop: &stop, over: &over, in_use: &in_use }))?;
        r.without = skip.iter().map(|(w, why)| format!("{} ({why})", name(w))).collect();
        Ok(r)
    };
    share_nightly::night(&mut share_nightly::Night {
        state: &share_nightly::state_dir(home),
        handoff: &handoff,
        clock: &local_now,
        stop: &|| over().or_else(&stop),
        round: &mut round,
        sleep: &std::thread::sleep,
    })
}
/// Each sharing run keeps its list, to show afterwards which files it touched; the next one
/// used to overwrite it. The four newest stay.
fn list_of_this_run(runs: &Path) -> Result<PathBuf> {
    const KEPT: usize = 4;
    let mut lists: Vec<PathBuf> = std::fs::read_dir(runs)?
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("share-blocks-") && n.ends_with(".jsonl")))
        .collect();
    lists.sort();
    for old in lists.iter().rev().skip(KEPT - 1) {
        std::fs::remove_file(old)?;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    Ok(runs.join(format!("share-blocks-{now}.jsonl")))
}
/// When the last whole round began, from its note: the time, then the worktrees it left out, one
/// per line. None if it left out one that is looked at now, whose files nobody has compared yet.
fn last_round(note: &str, left_out: &[String]) -> Option<i64> {
    let mut lines = note.lines();
    let began = lines.next()?.parse().ok()?;
    lines.all(|w| left_out.iter().any(|l| l == w)).then_some(began)
}
fn clock(nanos: i64) -> String {
    chrono::DateTime::from_timestamp_nanos(nanos).with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string()
}
/// How long a round stands aside in all before it ends: a gate takes about two hours.
const PATIENCE: Duration = Duration::from_secs(6 * 3600);

/// Before each group of files to share: waits for a calm host, or says why to stop. Sharing
/// reads both files again, and builds come first. The fleet's usual load is about 1.3 per CPU,
/// so only more than 2 counts as busy: a lower limit would never let it finish.
///
/// For a gate, an install or a hold the round pauses and goes on afterwards. It used to end, and
/// 11 of its 17 minutes had gone into finding the files (2026-12-28). The list may be old by
/// then: the kernel compares both files itself and leaves alone what has changed.
///
/// `over` says why it ends at once, paused or not, and what it paused for goes with it.
///
/// The lock on the sign (`share_blocks::Working`) goes only while it waits. Each time it is taken, the
/// brake looks once more: who has had it alone in between counts on that.
fn share_brake(stop: impl Fn() -> Option<String> + Sync, over: impl Fn() -> Option<String> + Sync, busy: impl Fn() -> bool + Sync, patience: Duration, look: Duration) -> impl Fn(&sb::Working) -> Option<String> + Sync {
    // When it last looked, and how long it has waited in all.
    let state = std::sync::Mutex::new((None::<Instant>, Duration::ZERO));
    move |working| {
        let mut state = state.lock().unwrap();
        let (looked, waited) = &mut *state;
        let mut paused = None::<Instant>;
        let mut reason = String::new();
        loop {
            // Looking for a gate lists every run folder.
            let old = |t: Instant| t.elapsed() > Duration::from_secs(2) || working.since().is_some_and(|s| t < s);
            if paused.is_some() || looked.is_none_or(old) {
                *looked = Some(Instant::now());
                if let Some(why) = over() {
                    return Some(if paused.is_some() { format!("{why}, while it waited for: {reason}") } else { why });
                }
                match (stop(), paused) {
                    (Some(why), _) if *waited + paused.map_or(Duration::ZERO, |t| t.elapsed()) >= patience => {
                        return Some(why);
                    }
                    (Some(why), None) => {
                        paused = Some(Instant::now());
                        println!("  paused: {why}");
                        reason = why;
                    }
                    (None, Some(since)) => {
                        *waited += since.elapsed();
                        paused = None;
                        println!("  goes on after {} min", since.elapsed().as_secs() / 60);
                    }
                    _ => {}
                }
            }
            if paused.is_some() || busy() {
                working.rest();
                std::thread::sleep(look);
            } else if working.since().is_some() {
                return None;
            } else if let Err(e) = working.start() {
                return Some(format!("the sign that it works can't be given: {e}"));
            }
        }
    }
}
fn host_busy() -> bool {
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    load.split(' ').next().and_then(|l| l.parse::<f64>().ok()).is_some_and(|l| l > 2.0 * cpus)
}
/// What a sharing round makes way for, also when it starts in the middle of one.
fn share_stop(runs: PathBuf, hold: PathBuf) -> impl Fn() -> Option<String> {
    move || make_way(&runs, &hold, &["gate", "land", "install-smoke"])
}
fn make_way(runs: &Path, hold: &Path, commands: &[&str]) -> Option<String> {
    if hold.exists() {
        return Some("the integrator holds all builds (BUILD-HOLD)".into());
    }
    crate::store_gc::running(runs, commands).map(|run| format!("a gate, an install smoke or a landing is running ({run})"))
}
/// The worktrees, seeds, store and run folders, for `disk-status --map`.
pub(crate) fn known_places(repo: &Path, env: &Environment) -> Result<Vec<crate::disk_map::Place>> {
    use crate::disk_map::{Parts, Place};
    let f = Fleet { repo, env, hostlock: hostlock_dir(env) };
    let mut all: Vec<Place> = f.git_worktrees()?.into_iter().map(|w| Place { name: name(&w), at: w, parts: Parts::Worktree }).collect();
    let folders = [
        ("seeds", crate::cli_seed::root()?, Parts::Folders(1)),
        ("artifact store", artifact_store(env), Parts::Folders(2)),
        ("run folders", runs_root(&f), Parts::Runs),
    ];
    for (name, at, parts) in folders {
        all.push(Place { name: name.into(), at, parts });
    }
    Ok(all)
}
fn artifact_store(env: &Environment) -> PathBuf {
    match env.get("VIBEOS_ARTIFACT_STORE_ROOT").filter(|d| !d.is_empty()) {
        Some(dir) => dir.into(),
        None => PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-artifact-store"),
    }
}
/// 95 % of the bytes and 29 % of the files of two worktrees (2026-12-25).
const SHARE_FROM: u64 = 16 << 10;

/// `prune._unhonoured`: a selector the requested mode cannot honour is refused, never widened.
fn unhonoured(args: &Value) -> Option<String> {
    if args["new"] == true && args["share"] != true {
        return Some("--new goes with --share only".into());
    }
    if !args["nightly"].is_null() {
        if args["share"] != true {
            return Some("--nightly goes with --share only".into());
        }
        let others = args["new"] == true || args["apply"] == true || ["only", "exclude"].iter().any(|k| args[*k].as_array().is_some_and(|a| !a.is_empty()));
        if others {
            return Some("--nightly has its own rules and takes no other option".into());
        }
    }
    let mode = ["pin_owner", "unpin_owner", "runs", "trim", "share"].into_iter().find(|m| args[*m] == true)?;
    let flag = format!("--{}", mode.replace('_', "-"));
    for sel in ["only", "exclude"] {
        if args[sel].as_array().is_some_and(|a| !a.is_empty()) && !matches!(mode, "trim" | "share") {
            return Some(format!("--{sel} selects worktrees, and {flag} does not act on worktrees"));
        }
    }
    for knob in ["retain_gib", "min_free_gib"] {
        if !args[knob].is_null() && matches!(mode, "trim" | "runs" | "share") {
            return Some(format!("--{} is a full-prune budget; {flag} has none", knob.replace('_', "-")));
        }
    }
    None
}

/// `vibeos-cli prune`.
pub fn prune(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let f = Fleet { repo, env, hostlock: hostlock_dir(env) };
    if let Some(r) = unhonoured(args) {
        println!("PRUNE_REFUSED: {r}");
        return Ok(2);
    }
    let names = |k: &str| -> Vec<String> {
        args[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect()
    };
    let (only, exclude) = (names("only"), names("exclude"));
    let apply = args["apply"] == true;
    let result = (|| -> Result<u8> {
        if args["pin_owner"] == true || args["unpin_owner"] == true {
            return pin(&f, args["unpin_owner"] == true);
        }
        if args["runs"] == true {
            return runs(&f, apply, args["max_age_days"].as_f64());
        }
        if args["trim"] == true {
            return trim(&f, apply, args["idle_hours"].as_f64().unwrap_or(0.0), &only, &exclude);
        }
        if let Some(what) = args["nightly"].as_str() {
            return nightly(&f, what);
        }
        if args["share"] == true {
            return share(&f, apply, args["new"] == true, &only, &exclude, None).map(|r| u8::from(!r.wrong.is_empty()));
        }
        let o = Opts {
            apply,
            allow_self: args["self"] == true,
            include_integration: args["include_integration"] == true,
            retain_gib: args["retain_gib"].as_f64(),
            min_free_gib: args["min_free_gib"].as_f64(),
            idle_hours: args["idle_hours"].as_f64().unwrap_or(0.0),
            only: only.clone(),
            exclude: exclude.clone(),
        };
        if !apply {
            return full_prune(&f, &o);
        }
        let targets = lock_targets(&f, &only)?;
        // A full prune needs the host lock exclusive; `--only` lanes that hold their own
        // worktree locks need only those. --wait-minutes polls for the quiet moment.
        let wait = args["wait_minutes"].as_f64().unwrap_or(0.0);
        let deadline = Instant::now() + Duration::from_secs_f64((60.0 * wait).max(0.0));
        loop {
            match f.cleanup_lock(targets.is_empty(), &targets) {
                Ok(_held) => return full_prune(&f, &o),
                Err(e) if e.message.contains("in progress") && Instant::now() < deadline => {}
                Err(e) => return Err(e),
            }
            std::thread::sleep(Duration::from_secs(30));
        }
    })();
    match result {
        Err(e) if e.kind.as_deref() == Some("Refused") => {
            println!("PRUNE_REFUSED: {}", e.message);
            Ok(2)
        }
        other => other,
    }
}

/// `subprocess.run(argv, check=True)`.
fn systemctl(args: &[&str]) -> Result<()> {
    let mut argv = vec!["systemctl"];
    argv.extend(args);
    let status = std::process::Command::new(argv[0]).args(&argv[1..]).status()
        .map_err(|e| refused(py_oserror(&e, Path::new(argv[0]))))?;
    if !status.success() {
        let list = format!("[{}]", argv.iter().map(|a| format!("'{a}'")).collect::<Vec<_>>().join(", "));
        let how = match status.code() {
            Some(c) => format!("returned non-zero exit status {c}."),
            None => {
                use std::os::unix::process::ExitStatusExt;
                format!("died with <Signals.{}: {}>.", "SIG", status.signal().unwrap_or(0))
            }
        };
        return Err(refused(format!("Command '{list}' {how}")));
    }
    Ok(())
}

fn read_policy(f: &Fleet) -> Result<Value> {
    let path = f.hostlock.join("retention.json");
    let text = std::fs::read(&path).map_err(|e| refused(py_oserror(&e, &path)))?;
    op(f.repo, "retention_read_policy", json!({"text": String::from_utf8_lossy(&text), "owner": resolve(f.repo)}))
        .map_err(|e| refused(e.message)) // NativeError is a ValueError: every one is a refusal
}

fn enable(f: &Fleet, args: &Value) -> Result<()> {
    let root = &f.hostlock;
    std::fs::create_dir_all(root)?;
    let _lock = flock_nb(&root.join("maintenance.lock"), libc::LOCK_EX,
        "fleet activity in progress; retry activation after it completes").map_err(|e| refused(e.message))?;
    let policy = root.join("retention.json");
    let configured = policy.exists();
    if configured {
        read_policy(f)?; // only the current owner can reconfigure/re-enable
    }
    if root.join("maintenance-disabled").exists() && !configured {
        return Err(refused("maintenance-disabled kill switch is present"));
    }
    f.verify_fleet(true)?;
    let me = resolve(f.repo).display().to_string();
    let owner = root.join("maintenance-owner");
    if owner.exists() && read(&owner).unwrap_or_default().trim() != me {
        return Err(refused("another checkout owns maintenance; refusing to replace it"));
    }
    let value = crate::cli_winref::ordered_json(&[
        ("version", json!(1)), ("owner", json!(me)), ("retain_gib", args["retain_gib"].clone()),
        ("min_free_gib", args["min_free_gib"].clone()), ("idle_hours", args["idle_hours"].clone()),
    ]);
    let units = op(f.repo, "retention_units", json!({"repo": me}))?;
    let units: Vec<String> = units.as_array().into_iter().flatten().filter_map(|u| u.as_str().map(str::to_owned)).collect();
    let unit_root = PathBuf::from(f.env.get("HOME").cloned().unwrap_or_default()).join(".config/systemd/user");
    std::fs::create_dir_all(&unit_root)?;
    let unit_paths = [unit_root.join(format!("{UNIT}.service")), unit_root.join(format!("{UNIT}.timer"))];
    for (path, expected) in unit_paths.iter().zip(&units) {
        if path.exists() && (!configured || read(path).as_deref() != Some(expected.as_str())) {
            return Err(refused(format!("retention unit is not owned by this configuration: {}", path.display())));
        }
    }
    let mut controls = vec![policy.clone(), owner.clone(), root.join("maintenance-disabled")];
    controls.extend(unit_paths.iter().cloned());
    let previous: Vec<(PathBuf, Option<Vec<u8>>)> = controls.iter().map(|p| (p.clone(), std::fs::read(p).ok())).collect();
    let attempt = (|| -> Result<()> {
        std::fs::write(&policy, format!("{value}\n"))?;
        read_policy(f)?;
        std::fs::write(&owner, format!("{me}\n"))?;
        let _ = std::fs::remove_file(root.join("maintenance-disabled"));
        for (path, text) in unit_paths.iter().zip(&units) {
            std::fs::write(path, text)?;
        }
        systemctl(&["--user", "daemon-reload"])?;
        systemctl(&["--user", "enable", "--now", &format!("{UNIT}.timer")])
    })();
    if attempt.is_err() {
        // The service also requires this policy, so restoring it prevents any new deletion
        // even if systemd partially enabled the timer.
        for (path, content) in previous {
            let _ = match content {
                None => std::fs::remove_file(&path),
                Some(c) => std::fs::write(&path, c),
            };
        }
    }
    attempt?;
    println!("Retention enabled from {}; policy: {}", f.repo.display(), policy.display());
    Ok(())
}

/// `vibeos-cli retention`.
pub fn retention(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let f = Fleet { repo, env, hostlock: hostlock_dir(env) };
    let result = (|| -> Result<u8> {
        if args["enable"] == true {
            enable(&f, args)?;
            return Ok(0);
        }
        if args["disable"] == true {
            read_policy(&f)?; // refuse a different lane's maintenance configuration
            // Global switch first: an already-running prune checks it between dirs.
            std::fs::create_dir_all(&f.hostlock)?;
            std::fs::OpenOptions::new().create(true).append(true).open(f.hostlock.join("maintenance-disabled"))?;
            systemctl(&["--user", "disable", "--now", &format!("{UNIT}.timer")])?;
            println!("Retention disabled; maintenance-disabled also stops manual prune.");
            return Ok(0);
        }
        let policy = read_policy(&f)?;
        if args["run"] != true {
            println!("{}", py_json_indent(&policy));
            return Ok(0);
        }
        let _held = f.cleanup_lock(true, &[])?;
        f.verify_fleet(true)?; // a newly created legacy lane must stop scheduled deletion
        full_prune(&f, &Opts {
            apply: true,
            allow_self: true,
            include_integration: true,
            retain_gib: policy["retain_gib"].as_f64(),
            min_free_gib: policy["min_free_gib"].as_f64(),
            idle_hours: policy["idle_hours"].as_f64().unwrap_or(0.0),
            only: Vec::new(),
            exclude: Vec::new(),
        })
    })();
    match result {
        // OSError, ValueError (NativeError is one), SubprocessError, MaintenanceError: all.
        Err(e) => {
            println!("RETENTION_REFUSED: {}", e.message);
            Ok(2)
        }
        Ok(rc) => Ok(rc),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn python_number_formats() {
        for (x, s) in [(14.0, "14"), (0.5, "0.5"), (24.0, "24"), (1e-5, "1e-05"), (1234567.0, "1.23457e+06"), (2.25, "2.25")] {
            assert_eq!(py_g(x), s);
        }
        assert_eq!(fmt_size(0), "     0 M");
        assert_eq!(fmt_size(3 * 1024 * 1024 * 1024), "   3.0 G");
    }
    #[test]
    fn a_mode_refuses_a_selector_it_cannot_honour() {
        assert_eq!(unhonoured(&json!({"trim": true, "only": ["a"]})), None);
        assert!(unhonoured(&json!({"runs": true, "only": ["a"]})).unwrap().contains("--runs does not act"));
        assert!(unhonoured(&json!({"trim": true, "retain_gib": 5.0})).unwrap().starts_with("--retain-gib"));
        assert_eq!(unhonoured(&json!({"retain_gib": 5.0})), None);
        assert_eq!(unhonoured(&json!({"trim": true, "exclude": ["a"]})), None);
        assert_eq!(unhonoured(&json!({"share": true, "only": ["a"], "exclude": ["b"]})), None);
        assert!(unhonoured(&json!({"share": true, "retain_gib": 5.0})).is_some());
        assert!(unhonoured(&json!({"runs": true, "exclude": ["a"]})).unwrap().starts_with("--exclude selects"));
    }
    #[test]
    fn a_tree_that_cannot_be_planned_does_not_stop_the_others() {
        let t = tempfile::tempdir().unwrap();
        let [good, bad, gone] = ["good", "bad", "gone"].map(|n| t.path().join(n));
        std::fs::create_dir(&good).unwrap();
        std::fs::create_dir(&bad).unwrap();
        let (plans, unreadable) = plan_each(&[bad, gone, good.clone()], |wt| {
            if wt == good { Ok(json!({"paths": []})) } else { Err(Error::from("x: No such file".to_owned())) }
        });
        assert_eq!(plans.iter().map(|(p, _)| p).collect::<Vec<_>>(), [&good]);
        assert_eq!(unreadable, 1, "a removed worktree is not a failure");
    }
    #[test]
    fn a_round_over_new_files_needs_an_earlier_one_over_the_same_trees() {
        let out = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(last_round("", &[]), None);
        assert_eq!(last_round("17", &[]), Some(17));
        assert_eq!(last_round("17\nx\ny", &out(&["y", "x", "z"])), Some(17), "leaving out more is fine");
        assert_eq!(last_round("17\nx\ny", &out(&["x"])), None, "y was never compared");
        for other in [json!({"trim": true, "new": true}), json!({"new": true})] {
            assert!(unhonoured(&other).unwrap().starts_with("--new goes with --share"));
        }
        assert_eq!(unhonoured(&json!({"share": true, "new": true})), None);
        assert_eq!(unhonoured(&json!({"share": true, "nightly": "run"})), None);
        assert!(unhonoured(&json!({"nightly": "run"})).unwrap().starts_with("--nightly goes with --share"));
        assert!(unhonoured(&json!({"share": true, "nightly": "run", "apply": true})).unwrap().contains("no other option"));
    }
    #[test]
    fn the_nightly_round_makes_way_for_the_integrator_its_hours_and_memory() {
        fn night() -> chrono::NaiveDateTime {
            chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(4, 45, 0).unwrap()
        }
        fn morning() -> chrono::NaiveDateTime {
            night() + chrono::TimeDelta::minutes(75)
        }
        let t = tempfile::tempdir().unwrap();
        let (hold, tree) = (t.path().join("BUILD-HOLD"), t.path().join(INTEGRATOR));
        let ask = night_stop(t.path().to_owned(), hold.clone(), t.path().join("seeds"), Some(tree.clone()));
        assert_eq!(ask(), None);
        assert_eq!(night_over(night, || NIGHT_MEMORY), None);
        assert!(night_over(morning, || NIGHT_MEMORY).unwrap().contains("hours are over"));
        assert_eq!(night_over(night, || NIGHT_MEMORY - 1).unwrap(), "memory is short");
        std::fs::write(&hold, "").unwrap();
        assert!(ask().unwrap().contains("BUILD-HOLD"));
        std::fs::remove_file(&hold).unwrap();
        std::fs::create_dir(t.path().join("seeds")).unwrap();
        let lock = std::fs::File::create(t.path().join("seeds/amd64.lock")).unwrap();
        lock.lock_shared().unwrap();
        assert_eq!(ask(), None, "a lane that copies a seed is no reason to wait");
        lock.unlock().unwrap();
        lock.lock().unwrap();
        assert_eq!(ask().unwrap(), "the amd64 seed is being published");
        lock.unlock().unwrap();
        // A check that goes on: this test's own process stands for it.
        let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
        let start: u64 = stat.rsplit_once(')').unwrap().1.split_whitespace().nth(19).unwrap().parse().unwrap();
        let other = t.path().join("vibeos-other");
        for what in ["check", "install-smoke"] {
            let run = t.path().join(format!("20270102-044000-abcdef-{what}-all"));
            std::fs::create_dir(&run).unwrap();
            for (at, stops) in [(&tree, true), (&other, false)] {
                let summary = json!({"command": what, "verdict": "RUNNING", "pid": std::process::id(), "pid_start_ticks": start, "worktree": at});
                std::fs::write(run.join("summary.json"), summary.to_string()).unwrap();
                assert_eq!(ask().is_some(), stops, "{what} {}", at.display());
                // A lane's install is no reason to stop, but its worktree keeps its files.
                let installing = crate::store_gc::trees_running(t.path(), &["install-smoke"]);
                assert_eq!(installing, if what == "check" { vec![] } else { vec![at.clone()] });
            }
            std::fs::remove_dir_all(&run).unwrap();
        }
        // A linked worktree's HEAD lies where its .git file says.
        let dir = t.path().join("gitdir");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&tree).unwrap();
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", dir.display())).unwrap();
        for (head, is) in [("ref: refs/heads/master\n", true), ("ref: refs/heads/integration-547\n", false), ("6ed689cd5d6\n", false)] {
            std::fs::write(dir.join("HEAD"), head).unwrap();
            assert_eq!(on_master(&tree), is);
        }
    }
    #[test]
    fn a_round_pauses_for_a_hold_goes_on_after_it_and_ends_when_it_lasts() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("BUILD-HOLD");
        std::fs::write(&hold, "").unwrap();
        assert!(share_brake(share_stop(t.path().to_owned(), hold.clone()), || None, || false, Duration::ZERO, Duration::ZERO)(&idle()).unwrap().contains("BUILD-HOLD"));
        let (ask, asked) = std::sync::mpsc::channel();
        let (runs, held) = (t.path().to_owned(), hold.clone());
        let round = std::thread::spawn(move || {
            let brake = share_brake(share_stop(runs, held), || None, || false, PATIENCE, Duration::from_millis(10));
            ask.send(()).unwrap();
            brake(&idle())
        });
        asked.recv().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        assert!(!round.is_finished(), "it waits, it doesn't share");
        std::fs::remove_file(&hold).unwrap();
        assert_eq!(round.join().unwrap(), None, "and goes on");
        // What ends a round ends it in the middle of a pause as well.
        let asked = std::sync::atomic::AtomicU32::new(0);
        let over = || (asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 2).then(|| "its hours are over".to_owned());
        let brake = share_brake(|| Some("a hold".into()), over, || false, PATIENCE, Duration::ZERO);
        assert_eq!(brake(&idle()).as_deref(), Some("its hours are over, while it waited for: a hold"));
    }
    fn idle() -> sb::Working {
        sb::Working::new(None).unwrap()
    }
    /// An answer may be 2 s old, but not older than the lock: who had that alone in between counts on
    /// the round looking again.
    #[test]
    fn a_round_that_takes_its_lock_again_looks_again() {
        let looks = AtomicUsize::new(0);
        let stop = || {
            looks.fetch_add(1, Ordering::SeqCst);
            None
        };
        let brake = share_brake(stop, || None, || false, PATIENCE, Duration::ZERO);
        let working = idle();
        let ask = || {
            assert_eq!(brake(&working), None);
            assert!(working.since().is_some(), "it says go on, so it has the lock");
            looks.load(Ordering::SeqCst)
        };
        let first = ask();
        working.rest();
        assert!(ask() > first);
    }
    /// With the real brake: a hold stops it within seconds in the middle of a file, its lock says when
    /// that is so, and a worktree that got busy meanwhile keeps its file.
    #[test]
    fn a_hold_stops_a_round_within_a_file_and_the_list_of_busy_trees_is_new_after_it() {
        use std::sync::atomic::{AtomicBool, AtomicUsize};
        for builds in [false, true] {
            let t = tempfile::tempdir().unwrap();
            let at = |n: &str| t.path().join(n);
            let big: Vec<u8> = (0..16usize << 20).map(|i| (i * 7 % 251) as u8).collect();
            for n in ["a", "b"] {
                std::fs::create_dir(at(n)).unwrap();
                std::fs::write(at(n).join("x"), &big).unwrap();
                std::fs::File::open(at(n).join("x")).unwrap().sync_all().unwrap();
            }
            let (hold, sign) = (at("BUILD-HOLD"), at("sign"));
            let (old, building, pieces) = (AtomicBool::new(false), AtomicBool::new(false), AtomicUsize::new(0));
            let (at_work, started) = std::sync::mpsc::channel();
            let r = std::thread::scope(|s| {
                let round = s.spawn(|| {
                    let ask = share_stop(at("runs"), hold.clone());
                    let stop = || ask().inspect(|_| old.store(true, Ordering::SeqCst));
                    let brake = share_brake(stop, || None, || false, PATIENCE, Duration::from_millis(10));
                    let b = at("b");
                    let list = trees_in_use(|| building.load(Ordering::SeqCst).then(|| b.clone()).into_iter().collect(), &old);
                    let in_use = |p: &Path| {
                        pieces.fetch_add(1, Ordering::SeqCst);
                        let _ = at_work.send(());
                        // So slow that the file isn't through when the brake looks again, after 2 s.
                        std::thread::sleep(Duration::from_millis(100));
                        list(p)
                    };
                    sb::run(&[at("a"), at("b")], sb::Options { skip: &[], beside: &[], min: 1, threads: 2, apply: Some(&brake), log: None, memory: None, since: None, halt: None, in_use: Some(&in_use), sign: Some(&sign) }).unwrap()
                });
                if started.recv().is_err() {
                    return round.join().unwrap(); // no shared blocks on this file system
                }
                // Lifted when a check below fails as well, or the round would wait on and the test hang.
                struct Hold(PathBuf);
                impl Drop for Hold {
                    fn drop(&mut self) {
                        let _ = std::fs::remove_file(&self.0);
                    }
                }
                // What the integrator's script does, but waiting from before the hold on: it gets the
                // lock the first time that the round lets go.
                let lock = std::fs::File::open(&sign).unwrap();
                let (got, alone) = std::sync::mpsc::channel();
                s.spawn(move || {
                    lock.lock().unwrap();
                    lock.unlock().unwrap();
                    let _ = got.send(());
                });
                std::thread::sleep(Duration::from_millis(250));
                assert!(alone.try_recv().is_err(), "nothing holds it up, and it let go");
                std::fs::write(&hold, "").unwrap();
                let held = Hold(hold.clone());
                let mut budget = test_budget::fixed(Duration::from_secs(20));
                while alone.try_recv().is_err() {
                    budget.check(|| "the round works on in spite of the hold".into());
                    std::thread::sleep(Duration::from_millis(5));
                }
                let then = pieces.load(Ordering::SeqCst);
                assert!(!round.is_finished() && then < 30, "in the middle of the file: {then}");
                std::thread::sleep(Duration::from_millis(300));
                assert_eq!(pieces.load(Ordering::SeqCst), then, "it stands still");
                building.store(builds, Ordering::SeqCst);
                drop(held);
                round.join().unwrap()
            });
            if r.shared == 0 {
                return; // no shared blocks on this file system
            }
            assert_eq!((r.stopped, r.refused, r.left), (None, 0, u64::from(builds)));
            assert_eq!(r.shared < big.len() as u64, builds, "{}", r.shared);
        }
    }
    #[test]
    fn a_round_that_is_going_stops_for_a_hold_a_gate_an_install_smoke_and_a_landing() {
        let t = tempfile::tempdir().unwrap();
        let hold = t.path().join("BUILD-HOLD");
        let me = std::process::id();
        let stat = std::fs::read_to_string("/proc/self/stat").unwrap();
        let start: u64 = stat.rsplit_once(')').unwrap().1.split_whitespace().nth(19).unwrap().parse().unwrap();
        for what in ["hold", "gate", "install-smoke", "land"] {
            let brake = share_stop(t.path().to_owned(), hold.clone());
            assert_eq!(brake(), None, "{what}: nothing is going on yet");
            let run = t.path().join(format!("1-a-{what}-x"));
            if what == "hold" {
                std::fs::write(&hold, "").unwrap();
            } else {
                std::fs::create_dir(&run).unwrap();
                let summary = json!({"command": what, "verdict": "RUNNING", "pid": me, "pid_start_ticks": start});
                std::fs::write(run.join("summary.json"), summary.to_string()).unwrap();
            }
            let why = brake().expect(what);
            assert!(why.contains(if what == "hold" { "BUILD-HOLD" } else { what }), "{why}");
            let _ = std::fs::remove_file(&hold);
            let _ = std::fs::remove_dir_all(&run);
            assert_eq!(brake(), None, "{what}: over");
        }
    }
    #[test]
    fn a_dry_run_names_every_folder_that_would_go() {
        let mut c = Cand {
            worktree: "/w/lane".into(),
            dirs: vec![("/w/lane/build-amd64".into(), 2 << 30), ("/w/lane/sdk/lib/rust/target".into(), 1 << 30)],
            eligible: true,
            skip: String::new(),
        };
        let rows = plan_rows(&c, false);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].contains("PRUNE") && rows[0].ends_with("  lane"), "{rows:?}");
        assert!(rows[1].ends_with("  build-amd64") && rows[2].ends_with("  sdk/lib/rust/target"), "{rows:?}");
        // What is deleted is named as it goes; what is kept has nothing to name.
        assert_eq!(plan_rows(&c, true).len(), 1);
        (c.eligible, c.skip) = (false, "in use".into());
        assert_eq!(plan_rows(&c, false).len(), 1);
    }
    #[test]
    fn a_full_prune_deletes_nothing_in_an_off_limits_tree() {
        let t = tempfile::tempdir().unwrap();
        let at = |n: &str| t.path().join(n);
        let git = |args: &[&str]| {
            let who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "core.hooksPath=/dev/null"];
            let out = std::process::Command::new("git").arg("-C").arg(at("own")).args(who).args(args).output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        };
        std::fs::create_dir_all(at("own")).unwrap();
        git(&["init", "-q"]);
        git(&["commit", "-q", "--allow-empty", "-m", "x"]);
        for n in ["lane", "vibeos-unsafe"] {
            git(&["worktree", "add", "-q", "--detach", at(n).to_str().unwrap()]);
            std::fs::create_dir_all(at(n).join("build-amd64")).unwrap();
            std::fs::write(at(n).join("build-amd64/x.o"), "regenerable").unwrap();
        }
        std::fs::create_dir_all(at("host")).unwrap();
        std::fs::write(at("host/maintenance-owner"), at("own").display().to_string()).unwrap();
        let (own, env) = (at("own"), Environment::default());
        let f = Fleet { repo: &own, env: &env, hostlock: at("host") };
        let run = |only: &[&str]| {
            full_prune(&f, &Opts {
                apply: true, allow_self: false, include_integration: false, retain_gib: None, min_free_gib: None,
                idle_hours: 0.0, only: only.iter().map(|s| s.to_string()).collect(), exclude: vec![],
            })
        };
        assert!(run(&["vibeos-unsafe"]).unwrap_err().message.contains("vibeos-unsafe is off limits"));
        // The host's own processes count too: beside a compiler that is just ending, whose tree
        // can't be told, every tree is kept. Then once more.
        let mut budget = test_budget::fixed(std::time::Duration::from_secs(60));
        while at("lane/build-amd64").exists() {
            budget.check(|| "the others are pruned as before".to_owned());
            assert!(matches!(run(&[]), Ok(0)) || at("lane/build-amd64").exists());
        }
        assert!(at("vibeos-unsafe/build-amd64/x.o").exists());
    }
    #[test]
    fn a_prune_from_another_tree_leaves_the_off_limits_trees_out() {
        let fleet: Vec<PathBuf> = ["vibeos", "vibeos-gicv3", "vibeos-fex"].iter().map(|n| PathBuf::from("/w").join(n)).collect();
        let (go, out) = keep_out(Path::new("/w/vibeos-fex"), fleet.clone(), &[]).unwrap();
        assert_eq!((go, out), (vec![fleet[0].clone(), fleet[2].clone()], vec!["vibeos-gicv3".to_owned()]));
        // Asked for by name: refused, not quietly dropped.
        let e = keep_out(Path::new("/w/vibeos-fex"), vec![fleet[1].clone()], &["vibeos-gicv3".into()]).unwrap_err();
        assert!(e.message.contains("vibeos-gicv3 is off limits"), "{}", e.message);
        // From the tree itself, by its own lane.
        assert_eq!(keep_out(&fleet[1], fleet.clone(), &[]).unwrap(), (fleet, vec![]));
    }
    #[test]
    fn each_sharing_run_keeps_its_list() {
        let t = tempfile::tempdir().unwrap();
        for n in ["share-blocks.jsonl", "share-blocks.hashes", "share-blocks-1000000000001.jsonl", "share-blocks-1000000000002.jsonl", "share-blocks-1000000000003.jsonl", "share-blocks-1000000000004.jsonl"] {
            std::fs::write(t.path().join(n), "").unwrap();
        }
        let new = list_of_this_run(t.path()).unwrap();
        assert!(!new.exists() && new > t.path().join("share-blocks-1000000000004.jsonl"));
        let mut left: Vec<_> = std::fs::read_dir(t.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["share-blocks-1000000000002.jsonl", "share-blocks-1000000000003.jsonl", "share-blocks-1000000000004.jsonl", "share-blocks.hashes", "share-blocks.jsonl"]);
    }

    #[test]
    fn exclude_keeps_a_tree_out_and_a_misspelt_name_stops_the_run() {
        let fleet: Vec<PathBuf> = ["vibeos", "vibeos-gicv3", "vibeos-fex"].iter().map(|n| PathBuf::from("/w").join(n)).collect();
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let names = |r: Vec<PathBuf>| r.iter().map(|p| name(p)).collect::<Vec<_>>();
        // --trim with no --only: every tree but the excluded one
        assert_eq!(names(Fleet::select(fleet.clone(), &[], &s(&["vibeos-gicv3"])).unwrap()), ["vibeos", "vibeos-fex"]);
        // an --only that names the excluded tree still leaves it out
        assert_eq!(names(Fleet::select(fleet.clone(), &s(&["vibeos-gicv3", "vibeos-fex"]), &s(&["vibeos-gicv3"])).unwrap()), ["vibeos-fex"]);
        // a typo would otherwise trim the very tree it meant to protect
        let e = Fleet::select(fleet.clone(), &[], &s(&["vibeos-gicv"])).unwrap_err();
        assert!(e.message.contains("--exclude names no worktree: vibeos-gicv"), "{}", e.message);
        assert_eq!(Fleet::select(fleet.clone(), &[], &[]).unwrap(), fleet);
    }
}
