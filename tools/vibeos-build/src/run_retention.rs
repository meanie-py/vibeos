//! `vibeos-cli prune --runs`: age-based retention for the CLI's run dirs (`/tmp/vibeos-cli`).
//!
//! Every `vibeos-cli` command writes a run dir (`<ts>-<rand6>-<command>-<arch>`, full.log and
//! summary.json), and nothing ever deleted them: the root reached 37G / 5829 runs and was
//! cleared by hand on 2026-11-22. Failures that matter are already copied to the durable farm
//! (`preserve_failure`), so a run dir is scratch, and this decides which are safe to drop.
//! Only names in the run-dir shape are ever candidates (`gate-commands/` is not), symlinks
//! are never followed, and a run is KEPT when any of these hold:
//!
//! - it is younger than the window (its own mtime, or any file directly inside it);
//! - it is the newest run of its command+arch, whatever its age (the "latest" a lane reads);
//! - it carries a `.pin` file;
//! - its summary.json is `incomplete` and names a pid that is still alive (a running command);
//! - a KEPT run's summary.json names it (a gate keeps the child runs it reports).
//!
//! A kept install-smoke run that passed still loses its disk images after `IMAGE_HOURS`: two
//! disks and a CD copy, about 1.3 GB, against a few MB for its logs and pages (58 GB of the
//! 123 under the root, 2026-12-23). The run itself drops them when it passes
//! (`cli_front.rs install_smoke`); this is for runs from before that.
//!
//! The Python facade (`tests/qemu/cli/prune.py`) prints the plan and deletes.
use crate::Result;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const DEFAULT_MAX_AGE_DAYS: f64 = 3.0;
/// How long a passed install keeps the disk images it was not asked to keep.
pub const IMAGE_HOURS: f64 = 12.0;
/// What a run that lost its images says, in its output and its summary.json.
pub const IMAGES_REMOVED: &str = "disk images removed because the run passed; --keep-disk keeps them";

fn run_name() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^(\d{8}-\d{6})-[A-Za-z0-9]{6}-(.+)$").unwrap())
}

#[derive(Debug, Clone)]
pub struct Run {
    pub path: PathBuf,
    /// `<command>-<arch>`, the part after the timestamp and random tag.
    pub key: String,
    pub stamp: String,
    pub newest_mtime: f64,
    pub size: u64,
    pub pinned: bool,
    pub live: bool,
    pub summary: String,
}

fn mtime(m: &fs::Metadata) -> f64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

fn tree_size(p: &Path) -> u64 {
    let Ok(m) = fs::symlink_metadata(p) else {
        return 0;
    };
    if !m.is_dir() {
        return m.len();
    }
    fs::read_dir(p)
        .map(|rd| rd.flatten().map(|e| tree_size(&e.path())).sum())
        .unwrap_or(0)
}

/// The disks and CD copies test_install.py leaves in `<run>/pytest/install<n>/`, by name.
/// Everything else there is evidence and stays. Links are never followed.
pub fn install_images(run: &Path) -> Vec<(PathBuf, u64)> {
    let real = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let base = run.join("pytest");
    if !real(run) || !real(&base) {
        return Vec::new();
    }
    let mut found = Vec::new();
    for dir in fs::read_dir(&base).into_iter().flatten().flatten() {
        if !dir.file_name().to_string_lossy().starts_with("install") || !real(&dir.path()) {
            continue;
        }
        for f in fs::read_dir(dir.path()).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            let image = matches!(name.as_str(), "install.qcow2" | "finished.qcow2") || name.ends_with(".iso");
            if let (true, Ok(m)) = (image, fs::symlink_metadata(f.path())) {
                if m.is_file() {
                    found.push((f.path(), std::os::unix::fs::MetadataExt::blocks(&m) * 512));
                }
            }
        }
    }
    found.sort();
    found
}

/// Remove a run's disk images: the bytes freed and what could not be removed.
pub fn remove_install_images(run: &Path) -> (u64, Vec<String>) {
    let (mut freed, mut failures) = (0, Vec::new());
    for (image, size) in install_images(run) {
        match fs::remove_file(&image) {
            Ok(()) => freed += size,
            Err(e) => failures.push(format!("{}: {e}", image.display())),
        }
    }
    (freed, failures)
}

/// `remove_install_images` for a finished run: its summary.json says so. The dates stay as they
/// were, or the run would count as recent again and outlive its window.
pub fn retire_install_images(run: &Path) -> (u64, Vec<String>) {
    let (freed, mut failures) = remove_install_images(run);
    let summary = run.join("summary.json");
    let note = || -> std::io::Result<()> {
        let dates = [fs::metadata(&summary)?.modified()?, fs::metadata(run)?.modified()?];
        let mut v: Value = serde_json::from_str(&fs::read_to_string(&summary)?)?;
        v["install_images"] = json!(IMAGES_REMOVED);
        let tmp = run.join("summary.json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(&v)? + "\n")?;
        fs::rename(&tmp, &summary)?;
        fs::File::open(&summary)?.set_modified(dates[0])?;
        fs::File::open(run)?.set_modified(dates[1])
    };
    if freed > 0 {
        if let Err(e) = note() {
            failures.push(format!("{}: {e}", summary.display()));
        }
    }
    (freed, failures)
}

/// Whether a kept run is a passed install that nobody asked to keep the disks of.
fn images_expired(r: &Run, now: f64) -> bool {
    let v: Value = serde_json::from_str(&r.summary).unwrap_or(Value::Null);
    r.key.starts_with("install-smoke-")
        && !r.live
        && !r.pinned
        && v["incomplete"] != true
        && v["verdict"] == "OK"
        && v["keep_disk"] != true
        && now - r.newest_mtime >= IMAGE_HOURS * 3600.0
}

fn pid_alive(proc_root: &Path, pid: u64) -> bool {
    pid > 0 && proc_root.join(pid.to_string()).exists()
}

/// Every run dir under `root`, with what the decision needs.
pub fn scan(root: &Path, proc_root: &Path) -> Vec<Run> {
    let Ok(rd) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut runs = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(c) = run_name().captures(&name) else {
            continue;
        };
        let path = e.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_dir() {
            continue; // a symlink or a stray file is never ours to delete
        }
        let mut newest = mtime(&meta);
        if let Ok(inner) = fs::read_dir(&path) {
            for f in inner.flatten() {
                if let Ok(m) = fs::symlink_metadata(f.path()) {
                    newest = newest.max(mtime(&m));
                }
            }
        }
        let summary = fs::read_to_string(path.join("summary.json")).unwrap_or_default();
        let v: Value = serde_json::from_str(&summary).unwrap_or(Value::Null);
        let live = v["incomplete"].as_bool() == Some(true)
            && v["pid"].as_u64().is_some_and(|p| pid_alive(proc_root, p));
        runs.push(Run {
            pinned: path.join(".pin").exists(),
            size: tree_size(&path),
            key: c[2].to_string(),
            stamp: c[1].to_string(),
            newest_mtime: newest,
            path,
            live,
            summary,
        });
    }
    runs.sort_by(|a, b| a.path.cmp(&b.path));
    runs
}

/// Each run with the reason it is kept, or None when it may be deleted.
pub fn decide(runs: &[Run], now: f64, max_age_days: f64) -> Vec<(&Run, Option<&'static str>)> {
    let cutoff = now - max_age_days * 86400.0;
    let mut newest: BTreeMap<&str, &Run> = BTreeMap::new();
    for r in runs {
        let e = newest.entry(r.key.as_str()).or_insert(r);
        if (r.stamp.as_str(), r.path.as_path()) > (e.stamp.as_str(), e.path.as_path()) {
            *e = r;
        }
    }
    let mut reason: Vec<Option<&'static str>> = runs
        .iter()
        .map(|r| {
            if r.live {
                Some("running")
            } else if r.pinned {
                Some("pinned")
            } else if newest
                .get(r.key.as_str())
                .is_some_and(|n| std::ptr::eq(*n, r))
            {
                Some("newest of its command")
            } else if r.newest_mtime >= cutoff {
                Some("recent")
            } else {
                None
            }
        })
        .collect();
    // a kept run keeps the runs it reports (a gate's per-arch children); chase to a fixpoint
    let names: BTreeMap<String, usize> = runs
        .iter()
        .enumerate()
        .filter_map(|(i, r)| Some((r.path.file_name()?.to_string_lossy().into_owned(), i)))
        .collect();
    let mut frontier: Vec<usize> = (0..runs.len()).filter(|&i| reason[i].is_some()).collect();
    let mut seen: BTreeSet<usize> = frontier.iter().copied().collect();
    while let Some(i) = frontier.pop() {
        for (name, &j) in &names {
            if reason[j].is_none() && runs[i].summary.contains(name.as_str()) && seen.insert(j) {
                reason[j] = Some("referenced by a kept run");
                frontier.push(j);
            }
        }
    }
    runs.iter().zip(reason).collect()
}

pub fn dispatch_plan(a: &Value) -> Result<Value> {
    let root = PathBuf::from(a["root"].as_str().unwrap_or("/tmp/vibeos-cli"));
    let proc_root = PathBuf::from(a["proc_root"].as_str().unwrap_or("/proc"));
    let now = a["now"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .or_else(|| a["now"].as_f64())
        .unwrap_or_else(crate::trim::now);
    let days = a["max_age_days"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .or_else(|| a["max_age_days"].as_f64())
        .unwrap_or(DEFAULT_MAX_AGE_DAYS);
    if !days.is_finite() || days < 1.0 {
        return Err(crate::Error::classified(
            "budget",
            "--max-age-days must be at least 1",
        ));
    }
    let runs = scan(&root, &proc_root);
    let mut kept: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    let mut delete = Vec::new();
    let mut images = Vec::new();
    for (r, why) in decide(&runs, now, days) {
        match why {
            Some(w) => {
                if images_expired(r, now) {
                    let size: u64 = install_images(&r.path).iter().map(|x| x.1).sum();
                    if size > 0 {
                        images.push(json!([r.path, size]));
                    }
                }
                let k = kept.entry(w).or_default();
                k.0 += 1;
                k.1 += r.size;
            }
            None => delete.push(json!([r.path, r.size])),
        }
    }
    Ok(json!({
        "delete": delete,
        "images": images,
        "kept": kept.iter().map(|(w, (n, sz))| json!([w, n, sz])).collect::<Vec<_>>(),
        "max_age_days": days,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(name: &str, age_days: f64, summary: &str) -> Run {
        let c = run_name().captures(name).unwrap();
        Run {
            path: PathBuf::from(format!("/r/{name}")),
            key: c[2].to_string(),
            stamp: c[1].to_string(),
            newest_mtime: 100.0 * 86400.0 - age_days * 86400.0,
            size: 1,
            pinned: false,
            live: false,
            summary: summary.into(),
        }
    }

    fn kept(runs: &[Run]) -> Vec<(String, Option<&'static str>)> {
        decide(runs, 100.0 * 86400.0, 3.0)
            .into_iter()
            .map(|(r, w)| {
                (
                    r.path.file_name().unwrap().to_string_lossy().into_owned(),
                    w,
                )
            })
            .collect()
    }

    #[test]
    fn old_runs_go_but_the_newest_per_command_recent_pinned_and_running_stay() {
        let mut runs = vec![
            run("20261101-100000-aaaaaa-build-amd64", 27.0, ""),
            run("20261102-100000-bbbbbb-build-amd64", 26.0, ""),
            run("20261127-100000-cccccc-smoke-i386", 1.0, ""),
            run("20261101-100000-dddddd-smoke-i386", 27.0, ""),
            run("20261101-100000-eeeeee-farm-arm64", 27.0, ""),
            run("20261101-110000-ffffff-farm-arm64", 27.0, ""),
            run("20261101-120000-gggggg-farm-arm64", 27.0, ""),
        ];
        runs[3].pinned = true;
        runs[4].live = true;
        assert_eq!(
            kept(&runs),
            vec![
                ("20261101-100000-aaaaaa-build-amd64".into(), None),
                (
                    "20261102-100000-bbbbbb-build-amd64".into(),
                    Some("newest of its command")
                ),
                (
                    "20261127-100000-cccccc-smoke-i386".into(),
                    Some("newest of its command")
                ),
                ("20261101-100000-dddddd-smoke-i386".into(), Some("pinned")),
                ("20261101-100000-eeeeee-farm-arm64".into(), Some("running")),
                ("20261101-110000-ffffff-farm-arm64".into(), None),
                (
                    "20261101-120000-gggggg-farm-arm64".into(),
                    Some("newest of its command")
                ),
            ]
        );
    }

    #[test]
    fn a_kept_gate_keeps_the_child_runs_its_summary_names() {
        let runs = vec![
            run("20261101-100000-aaaaaa-smoke-amd64", 27.0, ""),
            run("20261101-100001-bbbbbb-smoke-amd64", 27.0, ""),
            run(
                "20261101-100002-cccccc-gate-amd64",
                27.0,
                r#"{"children": ["/tmp/vibeos-cli/20261101-100000-aaaaaa-smoke-amd64"]}"#,
            ),
        ];
        let k = kept(&runs);
        assert_eq!(k[0].1, Some("referenced by a kept run"));
        assert_eq!(k[2].1, Some("newest of its command"));
    }

    #[test]
    fn scan_reads_only_run_shaped_dirs_and_never_a_symlink() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        fs::create_dir(r.join("gate-commands")).unwrap();
        fs::create_dir(r.join("20261101-100000-aaaaaa-build-amd64")).unwrap();
        fs::write(r.join("20261101-100000-aaaaaa-build-amd64/full.log"), "x").unwrap();
        fs::create_dir(r.join("20261101-100000-bbbbbb-build-i386")).unwrap();
        fs::write(
            r.join("20261101-100000-bbbbbb-build-i386/summary.json"),
            format!(r#"{{"incomplete": true, "pid": {}}}"#, std::process::id()),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            r.join("gate-commands"),
            r.join("20261101-100000-cccccc-x-y"),
        )
        .unwrap();
        let runs = scan(r, Path::new("/proc"));
        let names: Vec<_> = runs.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(names, vec!["build-amd64", "build-i386"]);
        assert_eq!(runs[0].size, 1);
        assert!(runs[1].live, "a running command's run dir is live");
    }

    #[test]
    fn a_passed_install_loses_its_images_after_the_window_and_nothing_else() {
        let t = tempfile::tempdir().unwrap();
        let outside = t.path().join("outside.iso");
        fs::write(&outside, "mine").unwrap();
        let make = |name: &str, summary: Value| {
            let run = t.path().join("runs").join(name);
            let inner = run.join("pytest/install0");
            fs::create_dir_all(inner.join("pages")).unwrap();
            for f in ["install.qcow2", "finished.qcow2", "bootcd-bus.iso", "serial.log", "pages/1.png"] {
                fs::write(inner.join(f), "x".repeat(5000)).unwrap();
            }
            std::os::unix::fs::symlink(&outside, inner.join("linked.iso")).unwrap();
            std::os::unix::fs::symlink(&inner, run.join("pytest/installcurrent")).unwrap();
            fs::write(run.join("summary.json"), summary.to_string()).unwrap();
            run
        };
        let passed = make("20261220-100000-aaaaaa-install-smoke-amd64-bios", json!({"verdict": "OK"}));
        for (name, summary) in [
            ("20261220-100001-bbbbbb-install-smoke-amd64-bios", json!({"verdict": "FAIL"})),
            ("20261220-100002-cccccc-install-smoke-amd64-bios", json!({"verdict": "OK", "keep_disk": true})),
            ("20261220-100003-dddddd-install-smoke-amd64-bios", json!({"verdict": "RUNNING", "incomplete": true})),
            ("20261220-100004-eeeeee-smoke-amd64", json!({"verdict": "OK"})),
        ] {
            make(name, summary);
        }
        let pinned = make("20261220-100005-ffffff-install-smoke-amd64-bios", json!({"verdict": "OK"}));
        fs::write(pinned.join(".pin"), "").unwrap();
        let plan = |hours: f64| {
            let at = crate::trim::now() + hours * 3600.0;
            dispatch_plan(&json!({"root": t.path().join("runs"), "now": at})).unwrap()
        };
        assert_eq!(plan(11.0)["images"], json!([]));
        let due = plan(13.0);
        assert_eq!(due["delete"], json!([]));
        assert_eq!(due["images"].as_array().unwrap().len(), 1);
        assert_eq!(due["images"][0][0], json!(passed));
        let date = fs::metadata(passed.join("summary.json")).unwrap().modified().unwrap();
        let (freed, failures) = retire_install_images(&passed);
        assert!(freed >= 15000 && failures.is_empty(), "{freed} {failures:?}");
        let mut left: Vec<_> = fs::read_dir(passed.join("pytest/install0")).unwrap().flatten()
            .map(|e| e.file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["linked.iso", "pages", "serial.log"]);
        assert_eq!(fs::read_to_string(&outside).unwrap(), "mine");
        let summary = passed.join("summary.json");
        assert_eq!(fs::metadata(&summary).unwrap().modified().unwrap(), date);
        let v: Value = serde_json::from_str(&fs::read_to_string(&summary).unwrap()).unwrap();
        assert_eq!((&v["verdict"], &v["install_images"]), (&json!("OK"), &json!(IMAGES_REMOVED)));
        assert_eq!(plan(13.0)["images"], json!([]));
    }
}
