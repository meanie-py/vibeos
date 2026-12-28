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
//! - it carries a `.pin` file whose `until:` date, if it has one, has not passed;
//! - its summary.json is `incomplete` and names a pid that is still alive (a running command);
//! - a KEPT run's summary.json names it (a gate keeps the child runs it reports);
//! - a text file under one of the caller's `named_in` folders names it, or a run inside it (a
//!   gate's smoke): the docs, the roadmap, and the lanes' notes in `~/vibeos-rust-staging`;
//! - it was asked to keep its disks (`--keep-disk`) and is younger than `KEPT_DISK_DAYS`.
//!
//! A kept smoke, install-smoke or gate that passed still loses its disk images after
//! `IMAGE_HOURS`; logs, pages and summary stay. 659 such smokes held 20.7 GB, most of it whole
//! copies of the CD (2026-12-26), and nobody booted from another run's image. Its images stay
//! only for a pin that says why (`vibeos-cli pin`) or `--keep-disk`: a note names a run to prove
//! a result, a pin says that somebody needs the disk. Notes alone held 215 such runs, 5.8 GiB,
//! and pins without a word more (2026-12-27). A run that failed stays `FAILED_DAYS`, its images
//! `FAILED_IMAGE_DAYS`, or as long as a note names it (`.md` among the lanes' files, anything in
//! the repo's docs or in the lanes' evidence folders), since its disk is what gets looked at
//! later; one inside a gate that passed keeps them as long as the gate stays. An install drops its disks as it passes
//! (`cli_front.rs install_smoke`).
//!
//! `--runs` also takes what else our tools leave in /tmp (`scraps`): the outputs of single
//! commands that ran outside a run, and temp folders of our tests that nobody uses any more.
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
/// How long a passed run keeps the disk images it was not asked to keep.
pub const IMAGE_HOURS: f64 = 24.0;
/// A finished build's request records are packed into one file after this.
pub const RECORD_HOURS: f64 = 24.0;
/// How long a run keeps the disks somebody asked it to keep, and itself with them.
pub const KEPT_DISK_DAYS: f64 = 14.0;
/// How long a run that failed stays.
pub const FAILED_DAYS: f64 = 14.0;
/// And its disk images.
pub const FAILED_IMAGE_DAYS: f64 = 7.0;
/// What a run that lost its images says, in its output and its summary.json.
pub const IMAGES_REMOVED: &str = "disk images removed because the run passed; --keep-disk keeps them";
pub const FAILED_IMAGES_REMOVED: &str = "disk images removed a week after the run failed; a .pin that says why keeps them";

/// How long the output of a command outside a run stays when the command failed.
pub const FAILED_COMMAND_DAYS: f64 = 14.0;
/// How long a test's temp folder stays. A test that still runs also shows in /proc.
pub const TEST_TEMP_DAYS: f64 = 1.0;
/// A log of commands outside a run is set aside at this size; the one before it goes.
pub const COMMAND_LOG_BYTES: u64 = 64 << 20;
/// The temp folders of our own tests and VMs, by the name each is made with (`prefix`,
/// `temp_dir().join`). Nothing with a general name like `tmp.*`: it may be anybody's.
const TEST_TEMPS: &[&str] = &[
    "guidlib-test-",
    "module-facts-",
    "pytest-tooling-",
    "vibeos-binary-",
    "vibeos-verdict-",
    "vibeos-vm-",
];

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
    /// Its id stands in the docs or in a lane's notes.
    pub named: bool,
    /// A person wrote it there: a failed run keeps its images too.
    pub noted: bool,
    /// Its pin says why: it keeps its images.
    pub wanted: bool,
    pub live: bool,
    /// `--keep-disk`.
    pub keep_disk: bool,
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

fn summary_of(run: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(run.join("summary.json")).ok()?).ok()
}
/// What a run's `.pin` says, or None without one or once its last day has passed. A pin keeps the
/// run; the images too if it says why. The `until: YYYY-MM-DD` line may stand anywhere in it.
pub fn pin(run: &Path) -> Option<String> {
    let text = match fs::read(run.join(".pin")) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).trim().to_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        // It is there and cannot be read: keep everything.
        Err(e) => return Some(format!("unreadable: {e}")),
    };
    let last = text.lines().find_map(|l| l.trim().strip_prefix("until:")).map(str::trim).filter(|d| is_date(d));
    (!last.is_some_and(|d| d < today().as_str())).then_some(text)
}
/// Whether it says why.
pub fn pin_with_reason(run: &Path) -> bool {
    pin(run).is_some_and(|t| t.lines().any(|l| !l.trim().is_empty() && !l.trim().starts_with("until:")))
}
/// `YYYY-MM-DD`, of a month and a day that can be.
pub fn is_date(d: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$").unwrap()).is_match(d)
}
pub fn today() -> String {
    // SAFETY: a zeroed tm is valid, and localtime_r fills the one it is given.
    let tm = unsafe {
        let (now, mut tm) = (libc::time(std::ptr::null_mut()), std::mem::zeroed::<libc::tm>());
        libc::localtime_r(&now, &mut tm);
        tm
    };
    format!("{:04}-{:02}-{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday)
}
fn failed(summary: &Value) -> bool {
    summary["incomplete"] != true && summary["verdict"] == "FAIL"
}
fn passed(summary: &Value) -> bool {
    summary["incomplete"] != true && matches!(summary["verdict"].as_str(), Some("OK" | "WARN"))
}
/// Every disk image of a finished run. A run inside it that did not pass, or whose pin says why,
/// keeps its own. Links are never followed.
pub fn run_images(run: &Path) -> Vec<(PathBuf, u64)> {
    fn walk(dir: &Path, found: &mut Vec<(PathBuf, u64)>) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let (path, Ok(m)) = (e.path(), e.metadata()) else { continue };
            let kind = path.extension().and_then(|x| x.to_str());
            if m.is_dir() {
                let run = path.join("summary.json").exists() || run_name().is_match(&e.file_name().to_string_lossy());
                if !run || (!pin_with_reason(&path) && summary_of(&path).is_some_and(|v| passed(&v))) {
                    walk(&path, found);
                }
            } else if m.is_file() && matches!(kind, Some("iso" | "img" | "qcow2" | "raw" | "vhd" | "vhdx")) {
                found.push((path, std::os::unix::fs::MetadataExt::blocks(&m) * 512));
            }
        }
    }
    let mut found = Vec::new();
    if real_dir(run).is_some() {
        walk(run, &mut found);
    }
    found.sort();
    found
}
/// The folders of request records of builds that have ended, in this run or in a gate's lanes.
fn record_dirs(run: &Path) -> Vec<(PathBuf, u64)> {
    fn walk(dir: &Path, depth: u32, found: &mut Vec<(PathBuf, u64)>) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            if real_dir(&path).is_none() {
                continue;
            }
            if dir.file_name().is_some_and(|n| n == "artifact-supervisor") {
                let records = path.join("activity");
                let ended = summary_of(&path).is_some_and(|v| v["finished_ns"].is_number());
                if ended && real_dir(&records).is_some() {
                    // In blocks: most of these files are far smaller than what they take.
                    let files = fs::read_dir(&records).into_iter().flatten().flatten();
                    let size = files.filter_map(|e| e.metadata().ok()).map(|m| std::os::unix::fs::MetadataExt::blocks(&m) * 512).sum();
                    found.push((records, size));
                }
            } else if depth > 0 {
                walk(&path, depth - 1, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(run, 3, &mut found);
    found.sort();
    found
}
/// The names of the runs inside a gate's folder.
fn runs_inside(gate: &Path) -> Vec<String> {
    let dirs = |p: &Path| fs::read_dir(p).into_iter().flatten().flatten().filter(|e| real_dir(&e.path()).is_some());
    dirs(gate).flat_map(|step| dirs(&step.path()).collect::<Vec<_>>())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| run_name().is_match(n))
        .collect()
}

/// Remove an install's disk images: the bytes freed and what could not be removed.
pub fn remove_install_images(run: &Path) -> (u64, Vec<String>) {
    remove(install_images(run))
}
fn remove(images: Vec<(PathBuf, u64)>) -> (u64, Vec<String>) {
    let (mut freed, mut failures) = (0, Vec::new());
    for (image, size) in images {
        match fs::remove_file(&image) {
            Ok(()) => freed += size,
            Err(e) => failures.push(format!("{}: {e}", image.display())),
        }
    }
    (freed, failures)
}

/// Remove the images of a finished run; its summary.json says so. The dates stay as they
/// were, or the run would count as recent again and outlive its window.
pub fn retire_images(run: &Path) -> (u64, Vec<String>) {
    let (freed, mut failures) = remove(run_images(run));
    let summary = run.join("summary.json");
    let note = || -> std::io::Result<()> {
        let dates = [fs::metadata(&summary)?.modified()?, fs::metadata(run)?.modified()?];
        let mut v: Value = serde_json::from_str(&fs::read_to_string(&summary)?)?;
        v["images"] = json!(if failed(&v) { FAILED_IMAGES_REMOVED } else { IMAGES_REMOVED });
        v["images_removed"] = json!(today());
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

/// Whether a kept run is past the time its images stay.
fn images_expired(r: &Run, now: f64) -> bool {
    let v: Value = serde_json::from_str(&r.summary).unwrap_or(Value::Null);
    let hours = match v["keep_disk"] == true {
        true => KEPT_DISK_DAYS * 24.0,
        false if failed(&v) => FAILED_IMAGE_DAYS * 24.0,
        false => IMAGE_HOURS,
    };
    ["smoke-", "install-smoke-", "gate-"].iter().any(|k| r.key.starts_with(k))
        && !r.live
        && !r.wanted
        && (passed(&v) || (failed(&v) && !r.noted))
        && now - r.newest_mtime >= hours * 3600.0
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
            pinned: pin(&path).is_some(),
            named: false,
            noted: false,
            wanted: pin_with_reason(&path),
            size: 0,
            key: c[2].to_string(),
            stamp: c[1].to_string(),
            newest_mtime: newest,
            path,
            live,
            keep_disk: v["keep_disk"] == true,
            summary,
        });
    }
    runs.sort_by(|a, b| a.path.cmp(&b.path));
    let share = runs.len().div_ceil(8).max(1);
    std::thread::scope(|s| {
        for part in runs.chunks_mut(share) {
            s.spawn(|| part.iter_mut().for_each(|r| r.size = tree_size(&r.path)));
        }
    });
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
            } else if now - r.newest_mtime < FAILED_DAYS * 86400.0
                && serde_json::from_str::<Value>(&r.summary).is_ok_and(|v| failed(&v))
            {
                Some("failed")
            } else if r.named {
                Some("named in the docs or a lane's notes")
            } else if r.keep_disk && now - r.newest_mtime < KEPT_DISK_DAYS * 86400.0 {
                Some("asked to keep its disks")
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

/// What a text can name: a run by its time and random part, a command's output, a test folder.
fn a_name() -> &'static regex::bytes::Regex {
    static RE: OnceLock<regex::bytes::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let scraps = format!(r"(?:cmd-|{})[A-Za-z0-9._()-]+", TEST_TEMPS.join("|"));
        regex::bytes::Regex::new(&format!(r"[0-9]{{8}}-[0-9]{{6}}-[A-Za-z0-9_]{{6}}|{scraps}")).unwrap()
    })
}
fn names_in(text: &[u8]) -> impl Iterator<Item = String> + '_ {
    a_name().find_iter(text).map(|m| {
        // The dot that ends a sentence is no part of the name.
        String::from_utf8_lossy(m.as_bytes()).trim_end_matches('.').to_owned()
    })
}
/// The command outputs and test folders that the runs which stay name.
fn named_by(kept: &[&Run]) -> BTreeSet<String> {
    kept.iter().flat_map(|r| names_in(r.summary.as_bytes())).collect()
}
/// Every text file under `dir`. Build folders and the answers of paid translations name no run.
fn texts(dir: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for e in entries {
        let e = e?;
        let kind = e.file_type()?;
        let name = e.file_name().to_string_lossy().into_owned();
        if kind.is_file() {
            found.push(e.path());
        } else if kind.is_dir() && !name.starts_with("target") && name != ".git" && name != ".responses" {
            texts(&e.path(), found)?;
        }
    }
    Ok(())
}
/// What the text files under `dirs` name. A file that cannot be read is an error: what it
/// names would be deleted.
///
/// Each name comes with one file it stands in. The second map is what a person meant to keep:
/// under a folder of `printed` that is an `.md` file, or anything in a folder of `evidence`.
/// People often write a run's six random characters alone (`224957-rbfizG`), so there each of
/// `tags` counts as a word, too; not in a file of `journals`, which lists nearly every run.
type Names = BTreeMap<String, PathBuf>;
fn named_in(dirs: &[PathBuf], printed: &[PathBuf], evidence: &[PathBuf], journals: &[PathBuf], tags: &BTreeSet<&str>) -> std::io::Result<[Names; 2]> {
    let word = regex::bytes::Regex::new(r"(?-u)\b[A-Za-z0-9]{6}\b").unwrap();
    let mut files = Vec::new();
    for dir in dirs {
        texts(dir, &mut files)?;
    }
    let under = |p: &Path, dirs: &[PathBuf]| dirs.iter().any(|d| p.starts_with(d));
    let meant = |p: &Path| p.extension().is_some_and(|x| x == "md") || !under(p, printed) || under(p, evidence);
    let read = |path: &PathBuf, found: &mut Names| -> std::io::Result<()> {
        use std::io::Read;
        const OVERLAP: usize = 256; // longer than any name
        let mut file = match fs::File::open(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            file => file?,
        };
        let mut text = Vec::new();
        for first in std::iter::once(true).chain(std::iter::repeat(false)) {
            let read = file.by_ref().take(4 << 20).read_to_end(&mut text)?;
            if read == 0 || (first && text.iter().take(8192).any(|b| *b == 0)) {
                break;
            }
            found.extend(names_in(&text).map(|n| (n, path.clone())));
            if meant(path) && !journals.contains(path) {
                let words = word.find_iter(&text).filter_map(|m| std::str::from_utf8(m.as_bytes()).ok());
                found.extend(words.filter(|w| tags.contains(w)).map(|w| (w.to_owned(), path.clone())));
            }
            text.drain(..text.len().saturating_sub(OVERLAP));
        }
        Ok(())
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let mut found = [Names::new(), Names::new()];
                    while let Some(path) = files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        read(path, &mut found[usize::from(meant(path))])
                            .map_err(|e| std::io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
                    }
                    Ok::<_, std::io::Error>(found)
                })
            })
            .collect();
        let mut all = [Names::new(), Names::new()];
        for w in workers {
            let [printed, meant] = w.join().expect("a reader panicked")?;
            all[0].extend(printed);
            all[0].extend(meant.clone());
            all[1].extend(meant);
        }
        Ok(all)
    })
}
fn real_dir(p: &Path) -> Option<fs::Metadata> {
    fs::symlink_metadata(p).ok().filter(|m| m.is_dir())
}

/// Outputs of single commands under `<root>/gate-commands` that may go: 3 days old when the
/// command passed, 14 when it failed, timed out or left no word. One that a kept run names stays.
fn old_commands(
    root: &Path,
    now: f64,
    days: f64,
    asked: &BTreeSet<String>,
) -> Vec<(PathBuf, u64)> {
    let dir = root.join("gate-commands/commands");
    if real_dir(&root.join("gate-commands")).is_none() || real_dir(&dir).is_none() {
        return Vec::new();
    }
    // `exit.json` says how the command ended, but not that it was stopped; the log does.
    let mut failed = BTreeSet::new();
    for log in ["commands.previous.jsonl", "commands.jsonl"] {
        let text = fs::read_to_string(root.join("gate-commands").join(log)).unwrap_or_default();
        for v in text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            let sub = v["stdout_path"].as_str().and_then(|p| Path::new(p).parent()?.file_name());
            if let Some(sub) = sub.filter(|_| v["exit"] != 0 || v["timed_out"] == true) {
                failed.insert(sub.to_owned());
            }
        }
    }
    let mut old = Vec::new();
    for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
        let (path, name) = (e.path(), e.file_name());
        let shown = name.to_string_lossy();
        let Some(meta) = real_dir(&path).filter(|_| shown.starts_with("cmd-")) else {
            continue;
        };
        let exit = fs::read_to_string(path.join("exit.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let passed = exit.is_some_and(|v| v["exit_code"] == 0) && !failed.contains(&name);
        let limit = if passed { days } else { days.max(FAILED_COMMAND_DAYS) };
        let inside = fs::read_dir(&path).into_iter().flatten().flatten();
        let newest = inside
            .filter_map(|f| fs::symlink_metadata(f.path()).ok())
            .fold(mtime(&meta), |a, m| a.max(mtime(&m)));
        let asked = asked.contains(shown.as_ref()) || path.join(".pin").exists();
        if now - newest >= limit * 86400.0 && !asked {
            old.push((path.clone(), tree_size(&path)));
        }
    }
    old.sort();
    old
}

/// Whether a process of ours uses this run, or that cannot be told.
pub fn used(proc_root: &Path, run: &Path) -> bool {
    in_use(proc_root).is_none_or(|u| u.range(run.to_path_buf()..).next().is_some_and(|p| p.starts_with(run)))
}

/// Every path a process of ours stands in, has open or was started with. None if /proc cannot
/// be read: then nothing is known to be unused.
fn in_use(proc_root: &Path) -> Option<BTreeSet<PathBuf>> {
    let mut used = BTreeSet::new();
    let mut read = false;
    for e in fs::read_dir(proc_root).ok()?.flatten() {
        if e.file_name().to_string_lossy().parse::<u32>().is_err() {
            continue;
        }
        let p = e.path();
        read |= p.join("cmdline").exists();
        used.extend(["cwd", "root"].iter().filter_map(|l| fs::read_link(p.join(l)).ok()));
        for fd in fs::read_dir(p.join("fd")).into_iter().flatten().flatten() {
            used.extend(fs::read_link(fd.path()).ok());
        }
        // Arguments name a folder in many ways (`--basetemp=/tmp/x/run`): from its first slash.
        for raw in ["cmdline", "environ"].iter().filter_map(|f| fs::read(p.join(f)).ok()) {
            for word in raw.split(|b| *b == 0) {
                let word = String::from_utf8_lossy(word);
                for part in word.split([':', ',', '=', ' ', '\'', '"']).filter(|w| w.starts_with('/')) {
                    used.insert(PathBuf::from(part));
                }
            }
        }
    }
    read.then_some(used)
}

/// Temp folders of our tests that may go: ours, a day old and in no process's use.
fn test_temps(
    tmp: &Path,
    proc_root: &Path,
    uid: u32,
    now: f64,
    asked: &BTreeSet<String>,
) -> Vec<(PathBuf, u64)> {
    use std::os::unix::fs::MetadataExt;
    let mut old: Vec<PathBuf> = Vec::new();
    for e in fs::read_dir(tmp).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !TEST_TEMPS.iter().any(|t| name.starts_with(t))
            || asked.contains(&name)
            || e.path().join(".pin").exists()
        {
            continue;
        }
        let limit = TEST_TEMP_DAYS * 86400.0;
        if real_dir(&e.path()).is_some_and(|m| m.uid() == uid && now - mtime(&m) >= limit) {
            old.push(e.path());
        }
    }
    let Some(used) = in_use(proc_root).filter(|_| !old.is_empty()) else {
        return Vec::new();
    };
    // Paths order by their parts, so `dir` and what is below it come first from `dir` on.
    old.retain(|dir| !used.range(dir.clone()..).next().is_some_and(|p| p.starts_with(dir)));
    old.sort();
    old.into_iter()
        .map(|p| {
            let size = tree_size(&p);
            (p, size)
        })
        .collect()
}

/// The logs of commands outside a run that have grown past `COMMAND_LOG_BYTES`.
fn big_command_logs(root: &Path) -> Vec<(PathBuf, u64)> {
    ["commands.jsonl", "full.log"]
        .iter()
        .filter_map(|n| {
            let p = root.join("gate-commands").join(n);
            let m = fs::symlink_metadata(&p).ok()?;
            (m.is_file() && m.len() > COMMAND_LOG_BYTES).then_some((p, m.len()))
        })
        .collect()
}
/// Set such a log aside as `<name>.previous.<ext>`, under the lock its writers append with.
/// The bytes freed: the previous one's.
pub fn rotate_command_log(log: &Path) -> std::io::Result<u64> {
    use std::os::fd::AsRawFd;
    let lock = fs::File::options().create(true).append(true).open(log.with_file_name("report.lock"))?;
    // SAFETY: an flock on a descriptor this function holds.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let (stem, ext) = (log.file_stem().unwrap_or_default(), log.extension().unwrap_or_default());
    let previous =
        log.with_file_name(format!("{}.previous.{}", stem.to_string_lossy(), ext.to_string_lossy()));
    let freed = fs::symlink_metadata(&previous).map_or(0, |m| m.len());
    fs::rename(log, previous)?;
    Ok(freed)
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
    let dirs: Vec<PathBuf> = serde_json::from_value(a["named_in"].clone())
        .map_err(|_| crate::Error::classified("budget", "named_in must list the folders whose notes keep runs"))?;
    let folders = |key: &str| -> Result<Vec<PathBuf>> {
        match &a[key] {
            Value::Null => Ok(Vec::new()),
            v => serde_json::from_value(v.clone())
                .map_err(|_| crate::Error::classified("budget", format!("{key} must list folders"))),
        }
    };
    let mut runs = scan(&root, &proc_root);
    // Each run's own name, and those of the runs inside a gate.
    let names: Vec<Vec<String>> = runs.iter().map(|r| {
        let inside = if r.key.starts_with("gate-") { runs_inside(&r.path) } else { Vec::new() };
        std::iter::once(r.path.file_name().unwrap_or_default().to_string_lossy().into_owned()).chain(inside).collect()
    }).collect();
    // `<date>-<time>-<random>`, as `run_name` has it.
    let tags = names.iter().flatten().filter_map(|n| n.get(16..22)).collect();
    let [named, meant] = named_in(&dirs, &folders("printed_in")?, &folders("evidence_in")?, &folders("journals")?, &tags)
        .map_err(|e| crate::Error::classified("budget", format!("cannot read what names a run: {e}")))?;
    let mut because: BTreeMap<PathBuf, String> = BTreeMap::new();
    for (r, names) in runs.iter_mut().zip(&names) {
        let among = |ids: &Names| {
            names.iter().find_map(|n| ids.get(n.get(..22)?).or_else(|| ids.get(n.get(16..22)?)).cloned())
        };
        let by = among(&named);
        r.named = by.is_some();
        r.noted = among(&meant).is_some();
        let pin = r.pinned.then(|| "a pin without a reason".to_owned());
        let why: Vec<String> = pin.into_iter().chain(by.map(|p| format!("named in {}", p.display()))).collect();
        because.insert(r.path.clone(), why.join(", "));
    }
    let mut kept: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    let mut delete = Vec::new();
    let mut images = Vec::new();
    let mut records = Vec::new();
    let mut staying = Vec::new();
    for (r, why) in decide(&runs, now, days) {
        match why {
            Some(w) => {
                staying.push(r);
                if images_expired(r, now) {
                    let size: u64 = run_images(&r.path).iter().map(|x| x.1).sum();
                    if size > 0 {
                        images.push(json!([r.path, size, because[&r.path]]));
                    }
                }
                // Packing loses nothing, so runs that a note names are packed too.
                if a["scraps"] == true && !r.live && !r.pinned && now - r.newest_mtime >= RECORD_HOURS * 3600.0 {
                    records.extend(record_dirs(&r.path).into_iter().map(|(p, size)| json!([p, size])));
                }
                let k = kept.entry(w).or_default();
                k.0 += 1;
                k.1 += r.size;
            }
            None => delete.push(json!([r.path, r.size])),
        }
    }
    // Somebody may boot from one all the same: no images go from a run that a process names,
    // nor any where /proc says nothing.
    if !images.is_empty() {
        let used = in_use(&proc_root);
        images.retain(|x| {
            let run = PathBuf::from(x[0].as_str().unwrap_or_default());
            used.as_ref().is_some_and(|u| !u.range(run.clone()..).next().is_some_and(|p| p.starts_with(&run)))
        });
    }
    let tmp = a["tmp"].as_str().map_or_else(std::env::temp_dir, PathBuf::from);
    let asked = named_by(&staying);
    // SAFETY: no arguments, cannot fail.
    let uid = unsafe { libc::getuid() };
    let mut plan = json!({
        "delete": delete,
        "images": images,
        "kept": kept.iter().map(|(w, (n, sz))| json!([w, n, sz])).collect::<Vec<_>>(),
        "max_age_days": days,
    });
    // Asked for by `prune --runs` alone: a budget run and the Python door take runs only.
    if a["scraps"] == true {
        plan["records"] = json!(records);
        plan["commands"] = json!(old_commands(&root, now, days, &asked.iter().chain(named.keys()).cloned().collect()));
        // Not `named`: a listing of /tmp among the notes would keep every one of them.
        plan["temps"] = json!(test_temps(&tmp, &proc_root, uid, now, &asked));
        plan["tmp"] = json!(tmp);
        plan["logs"] = json!(big_command_logs(&root));
    }
    Ok(plan)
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
            named: false,
            noted: false,
            wanted: false,
            live: false,
            keep_disk: summary.contains("keep_disk"),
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
    fn command_outputs_go_after_three_days_and_failed_ones_after_fourteen() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("gate-commands/commands");
        let now = crate::trim::now();
        let old = |p: &Path, days: f64| {
            let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(now - days * 86400.0);
            fs::File::open(p).unwrap().set_modified(at).unwrap();
        };
        let make = |name: &str, exit: &str, days: f64| {
            let p = dir.join(name);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("exit.json"), exit).unwrap();
            old(&p.join("exit.json"), days);
            old(&p, days);
            p
        };
        let ok = r#"{"exit_code":0}"#;
        let gone = make("cmd-passed", ok, 3.1);
        make("cmd-recent", ok, 2.9);
        make("cmd-failed", r#"{"exit_code":127}"#, 13.0);
        let failed = make("cmd-failold", r#"{"exit_code":1}"#, 14.1);
        make("cmd-silent", "", 13.0);
        make("cmd-stopped", ok, 13.0);
        make("cmd-named", ok, 20.0);
        let pinned = make("cmd-pinned", ok, 20.0);
        fs::write(pinned.join(".pin"), "").unwrap();
        old(&pinned.join(".pin"), 20.0);
        old(&pinned, 20.0);
        let written = make("cmd-written", ok, 20.0);
        fs::write(written.join("stdout.log"), "just now").unwrap();
        old(&written, 20.0);
        make("other", ok, 20.0);
        let elsewhere = t.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join("cmd-link")).unwrap();
        let row = json!({"stdout_path":dir.join("cmd-stopped/stdout.log"),"exit":0,"timed_out":true});
        fs::write(t.path().join("gate-commands/commands.jsonl"), format!("{row}\nnot json\n")).unwrap();
        let kept = run("20261220-101010-abcdef-smoke-amd64", 0.0, "see gate-commands/commands/cmd-named/stdout.log");
        let asked = named_by(&[&kept]);
        let plan = old_commands(t.path(), now, 3.0, &asked);
        assert_eq!(plan.into_iter().map(|x| x.0).collect::<Vec<_>>(), [failed, gone]);
    }
    fn gone_paths(plan: &Value) -> Vec<String> {
        plan["delete"].as_array().unwrap().iter().map(|x| x[0].as_str().unwrap().to_owned()).collect()
    }
    #[test]
    fn disks_that_somebody_asked_for_stay_two_weeks() {
        let names = ["20261201-100000-aaaaaa", "20261202-100000-bbbbbb", "20261203-100000-cccccc"].map(|n| format!("{n}-install-smoke-amd64-uefi"));
        let runs = [run(&names[0], 15.0, r#""keep_disk""#), run(&names[1], 13.0, r#""keep_disk""#), run(&names[2], 5.0, "")];
        let why: Vec<_> = kept(&runs).into_iter().map(|x| x.1).collect();
        assert_eq!(why, [None, Some("asked to keep its disks"), Some("newest of its command")]);
    }
    #[test]
    fn a_run_that_a_note_names_stays_without_its_images() {
        let t = tempfile::tempdir().unwrap();
        let (root, notes) = (t.path().join("runs"), t.path().join("notes"));
        fs::create_dir_all(notes.join("lane/target-x")).unwrap();
        fs::create_dir_all(notes.join(".responses")).unwrap();
        let ids = ["aaaaaa", "bbbbbb", "cccccc", "dddddd", "eeeeee", "ffffff"].map(|r| format!("20261101-100000-{r}"));
        for id in &ids {
            let run = root.join(format!("{id}-install-smoke-amd64-uefi"));
            fs::create_dir_all(run.join("pytest/install0")).unwrap();
            fs::write(run.join("pytest/install0/finished.qcow2"), "disk").unwrap();
            fs::write(run.join("summary.json"), r#"{"verdict":"OK"}"#).unwrap();
        }
        fs::write(notes.join("lane/plan.md"), format!("See `{}`.", ids[0])).unwrap();
        // Across the border between two reads.
        let mut long = vec![b'.'; (4 << 20) - 10];
        long.extend(ids[1].as_bytes());
        fs::write(notes.join("lane/long.log"), long).unwrap();
        fs::write(notes.join("lane/program"), format!("\0{}", ids[2])).unwrap();
        fs::write(notes.join("lane/target-x/log"), &ids[3]).unwrap();
        fs::write(notes.join(".responses/answer.json"), &ids[4]).unwrap();
        let plan = |dirs: Value| {
            let at = crate::trim::now() + 5.0 * 86400.0;
            dispatch_plan(&json!({"root":root,"now":at,"named_in":dirs}))
        };
        let gone = |p: &Value, what: &str| p[what].as_array().unwrap().iter()
            .map(|x| x[0].as_str().unwrap().split("100000-").nth(1).unwrap()[..6].to_owned()).collect::<Vec<_>>();
        let p = plan(json!([notes, t.path().join("not there")])).unwrap();
        assert_eq!(gone(&p, "delete"), ["cccccc", "dddddd", "eeeeee"]);
        assert_eq!(gone(&p, "images"), ["aaaaaa", "bbbbbb", "ffffff"], "no pin says that somebody needs one");
        let why: Vec<_> = p["kept"].as_array().unwrap().iter().map(|k| (k[0].as_str().unwrap(), &k[1])).collect();
        assert_eq!(why, [("named in the docs or a lane's notes", &json!(2)), ("newest of its command", &json!(1))]);
        // A note keeps a command's output too, but a listing of /tmp keeps no test folder.
        let tmp = t.path().join("tmp");
        for dir in [root.join("gate-commands/commands/cmd-noted"), tmp.join("vibeos-vm-listed")] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(notes.join("lane/ls.txt"), "See cmd-noted. And vibeos-vm-listed").unwrap();
        let at = crate::trim::now() + 30.0 * 86400.0;
        let p = dispatch_plan(&json!({"root":root,"now":at,"named_in":[notes],"scraps":true,"tmp":tmp})).unwrap();
        assert_eq!(p["commands"], json!([]));
        assert_eq!(p["temps"][0][0], json!(tmp.join("vibeos-vm-listed")));
        // A note about a gate's smoke keeps the gate.
        for gate in ["20261102-100000-gate01", "20261102-100000-gate02", "20261103-100000-gate03"] {
            fs::create_dir_all(root.join(format!("{gate}-gate-all/smoke-amd64-a1/{gate}-smoke-amd64").replacen("/20261102-1", "/20261102-2", 1))).unwrap();
        }
        fs::write(notes.join("lane/gate.md"), "20261102-200000-gate01").unwrap();
        let p = plan(json!([notes])).unwrap();
        assert!(gone_paths(&p).iter().any(|d| d.contains("gate02")) && !gone_paths(&p).iter().any(|d| d.contains("gate01")));
        assert!(plan(Value::Null).is_err(), "a caller must say where the notes are");
        // Not a folder: what it names is unknown.
        assert!(plan(json!([notes.join("lane/plan.md")])).is_err());
    }
    #[test]
    fn only_our_own_unused_test_folders_go() {
        let t = tempfile::tempdir().unwrap();
        let (tmp, proc_root) = (t.path().join("tmp"), t.path().join("proc"));
        let now = crate::trim::now() + 2.0 * 86400.0; // Everything here is two days old then.
        let make = |name: &str| {
            fs::create_dir_all(tmp.join(name).join("run")).unwrap();
            tmp.join(name)
        };
        // SAFETY: no arguments, cannot fail.
        let me = unsafe { libc::getuid() };
        let gone = make("pytest-tooling-old");
        let tool = make("vibeos-binary-7-1-tool");
        let first = make("guidlib-test-9-a");
        make("guidlib-test-9-a-dup");
        for name in [
            "vibeos-binary-7-1", "pytest-tooling-cwd", "pytest-tooling-open", "pytest-tooling-argument",
            "vibeos-vm-named", "tmp.AbCdEf", ".tmpAbCdEf", "claude-1000",
        ] {
            make(name);
        }
        fs::write(make("vibeos-vm-pin").join(".pin"), "").unwrap();
        std::os::unix::fs::symlink(make("target"), tmp.join("vibeos-vm-link")).unwrap();
        let p = proc_root.join("42");
        fs::create_dir_all(p.join("fd")).unwrap();
        std::os::unix::fs::symlink(tmp.join("pytest-tooling-cwd/run"), p.join("cwd")).unwrap();
        std::os::unix::fs::symlink(tmp.join("pytest-tooling-open/run/log"), p.join("fd/3")).unwrap();
        let arguments = format!("python\0--basetemp={}/run\0", tmp.join("pytest-tooling-argument").display());
        fs::write(p.join("cmdline"), arguments).unwrap();
        let tools = format!(
            "TOOLS={}:/bin\0A={}\0",
            tmp.join("vibeos-binary-7-1").display(),
            tmp.join("guidlib-test-9-a-dup/x").display()
        );
        fs::write(p.join("environ"), tools).unwrap();
        let asked = named_by(&[&run("20261220-101010-abcdef-smoke-amd64", 0.0, "sockets in /tmp/vibeos-vm-named/qmp.sock")]);
        let plan = |uid, now| -> Vec<PathBuf> {
            test_temps(&tmp, &proc_root, uid, now, &asked).into_iter().map(|x| x.0).collect()
        };
        assert_eq!(plan(me, now), [first, gone, tool]);
        assert!(plan(me + 1, now).is_empty(), "another user's");
        assert!(plan(me, now - 1.5 * 86400.0).is_empty(), "half a day old");
        fs::remove_dir_all(&p).unwrap();
        assert!(plan(me, now).is_empty(), "/proc says nothing about anybody");
    }
    #[test]
    fn a_full_command_log_is_set_aside_and_the_one_before_goes() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("gate-commands");
        fs::create_dir(&dir).unwrap();
        let log = dir.join("commands.jsonl");
        fs::write(&log, "new").unwrap();
        assert!(big_command_logs(t.path()).is_empty());
        fs::write(dir.join("commands.previous.jsonl"), "older").unwrap();
        fs::File::options().write(true).open(&log).unwrap().set_len(COMMAND_LOG_BYTES + 1).unwrap();
        assert_eq!(big_command_logs(t.path()), [(log.clone(), COMMAND_LOG_BYTES + 1)]);
        assert_eq!(rotate_command_log(&log).unwrap(), 5);
        assert!(!log.exists());
        assert_eq!(fs::metadata(dir.join("commands.previous.jsonl")).unwrap().len(), COMMAND_LOG_BYTES + 1);
    }
    #[test]
    fn a_passed_run_loses_its_images_after_the_window_and_nothing_else() {
        let t = tempfile::tempdir().unwrap();
        let outside = t.path().join("outside.iso");
        fs::write(&outside, "mine").unwrap();
        let fill = |run: &Path, inner: &str, summary: Value| {
            let inner = run.join(inner);
            fs::create_dir_all(inner.join("pages")).unwrap();
            for f in ["finished.qcow2", "nologon-livecd.iso", "serial.log", "pages/1.png"] {
                fs::write(inner.join(f), "x".repeat(5000)).unwrap();
            }
            std::os::unix::fs::symlink(&outside, inner.join("linked.iso")).unwrap();
            std::os::unix::fs::symlink(&inner, run.join("current")).unwrap();
            fs::write(run.join("summary.json"), summary.to_string()).unwrap();
        };
        let make = |name: &str, summary: Value| {
            let run = t.path().join("runs").join(name);
            fill(&run, if name.contains("install") { "pytest/install0" } else { "boot0" }, summary);
            run
        };
        let passed = make("20261220-100000-aaaaaa-install-smoke-amd64-bios", json!({"verdict": "OK"}));
        let warned = make("20261220-100001-bbbbbb-smoke-amd64", json!({"verdict": "WARN"}));
        let gate = make("20261220-100002-cccccc-gate-amd64", json!({"verdict": "OK"}));
        let inside = |step: &str, tag: &str, summary| {
            let run = gate.join(step).join(format!("20261220-100003-{tag}-smoke-amd64"));
            fill(&run, "boot0", summary);
            run
        };
        let good = inside("smoke-amd64-a2", "inner1", json!({"verdict": "OK"}));
        let red = inside("smoke-amd64-a1", "inner2", json!({"verdict": "FAIL"}));
        let pin = inside("smoke-amd64-bios-a1", "inner3", json!({"verdict": "OK"}));
        for (name, summary) in [
            ("20261220-100005-dddddd-install-smoke-arm64", json!({"verdict": "FAIL"})),
            ("20261220-100006-eeeeee-smoke-i386", json!({"verdict": "RUNNING", "incomplete": true})),
            ("20261220-100007-ffffff-checkpoint-capture", json!({"verdict": "OK"})),
        ] {
            make(name, summary);
        }
        make("20261220-100008-gggggg-install-smoke-amd64-uefi", json!({"verdict": "OK", "keep_disk": true}));
        let pinned = make("20261220-100009-hhhhhh-smoke-arm64", json!({"verdict": "OK"}));
        for run in [&pinned, &pin] {
            fs::write(run.join(".pin"), "lane: evidence\n").unwrap();
        }
        let wordless = make("20261220-100010-iiiiii-smoke-arm64", json!({"verdict": "OK"}));
        fs::write(wordless.join(".pin"), "\n").unwrap();
        let proc_root = t.path().join("proc");
        fs::create_dir_all(proc_root.join("42")).unwrap();
        let command = |line: String| fs::write(proc_root.join("42/cmdline"), line).unwrap();
        command("sh\0".into());
        let runs = t.path().join("runs");
        let plan = |hours: f64, proc_root: &Path| {
            let at = crate::trim::now() + hours * 3600.0;
            dispatch_plan(&json!({"named_in":[],"root":runs,"now":at,"proc_root":proc_root})).unwrap()
        };
        let due = |hours: f64| -> Vec<PathBuf> {
            let p = plan(hours, &proc_root);
            assert_eq!(p["delete"], json!([]));
            p["images"].as_array().unwrap().iter().map(|x| PathBuf::from(x[0].as_str().unwrap())).collect()
        };
        assert!(due(23.0).is_empty());
        assert_eq!(due(25.0), [&passed, &warned, &gate, &wordless].map(Clone::clone));
        command(format!("qemu\0file={}/boot0/nologon-livecd.iso,format=raw\0", warned.display()));
        assert_eq!(due(25.0), [&passed, &gate, &wordless].map(Clone::clone), "a process uses one");
        assert_eq!(plan(25.0, &t.path().join("no proc"))["images"], json!([]));
        command("sh\0".into());
        assert!(retire_images(&gate).1.is_empty());
        let has = |run: &Path| run.join("boot0/finished.qcow2").exists();
        assert_eq!([&gate, &good, &red, &pin].map(|r| has(r)), [false, false, true, true]);
        let date = fs::metadata(passed.join("summary.json")).unwrap().modified().unwrap();
        let (freed, failures) = retire_images(&passed);
        assert!(freed >= 10000 && failures.is_empty(), "{freed} {failures:?}");
        let mut left: Vec<_> = fs::read_dir(passed.join("pytest/install0")).unwrap().flatten()
            .map(|e| e.file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["linked.iso", "pages", "serial.log"]);
        assert_eq!(fs::read_to_string(&outside).unwrap(), "mine");
        let summary = passed.join("summary.json");
        assert_eq!(fs::metadata(&summary).unwrap().modified().unwrap(), date);
        let v: Value = serde_json::from_str(&fs::read_to_string(&summary).unwrap()).unwrap();
        assert_eq!((&v["verdict"], &v["images"]), (&json!("OK"), &json!(IMAGES_REMOVED)));
        assert_eq!(due(25.0), [warned, wordless]);
        let late = plan(24.0 * 14.0 + 1.0, &proc_root)["images"].to_string();
        assert!(late.contains("gggggg"), "asked for, and two weeks old: {late}");
    }
    #[test]
    fn a_note_keeps_a_run_and_only_a_failed_ones_images() {
        let t = tempfile::tempdir().unwrap();
        let (root, repo, lanes) = (t.path().join("runs"), t.path().join("docs"), t.path().join("lanes"));
        let make = |tag: &str, verdict: &str| {
            let run = root.join(format!("20261101-100000-{tag}-smoke-amd64"));
            fs::create_dir_all(&run).unwrap();
            fs::write(run.join("cd.iso"), "disk").unwrap();
            fs::write(run.join("summary.json"), json!({"verdict": verdict}).to_string()).unwrap();
        };
        for tag in ["noted1", "output", "indocs"] {
            make(tag, "OK");
        }
        for tag in ["proofs", "rbfizG", "Longer", "diary1", "echoed"] {
            make(tag, "OK");
        }
        make("failed", "FAIL");
        make("zzlast", "OK");
        for dir in [&repo, &lanes] {
            fs::create_dir(dir).unwrap();
        }
        fs::write(lanes.join("plan.md"), "20261101-100000-noted1. Boot 100000-rbfizG hung. No Longerword.").unwrap();
        fs::write(lanes.join("journal.md"), "diary1").unwrap();
        fs::write(lanes.join("short.log"), "echoed").unwrap();
        fs::write(lanes.join("smoke.log"), "live log /tmp/vibeos-cli/20261101-100000-output-smoke-amd64/boot0").unwrap();
        fs::create_dir(lanes.join("landings")).unwrap();
        fs::write(lanes.join("landings/boot.log"), "20261101-100000-proofs").unwrap();
        fs::write(repo.join("list.txt"), "20261101-100000-indocs").unwrap();
        for (tag, note) in [("redone", "plan2.md"), ("redlog", "red.log")] {
            make(tag, "FAIL");
            fs::write(lanes.join(note), tag.to_owned() + if tag == "redlog" { " 20261101-100000-redlog" } else { "" }).unwrap();
        }
        let plan = |days: f64, printed: Value| {
            let at = crate::trim::now() + days * 86400.0;
            dispatch_plan(&json!({"root":root,"now":at,"named_in":[repo, lanes],"printed_in":printed,"evidence_in":[lanes.join("landings")],"journals":[lanes.join("journal.md")]})).unwrap()
        };
        let tags = |v: &Value| v.as_array().unwrap().iter()
            .map(|x| x[0].as_str().unwrap().split("100000-").nth(1).unwrap()[..6].to_owned()).collect::<Vec<_>>();
        let p = plan(5.0, json!([lanes]));
        let gone = ["indocs", "noted1", "output", "proofs", "rbfizG", "zzlast"].map(String::from).to_vec();
        assert_eq!((tags(&p["images"]), tags(&p["delete"])), (gone, ["Longer", "diary1", "echoed"].map(String::from).to_vec()));
        assert_eq!(p["images"][2][2], json!(format!("named in {}", lanes.join("smoke.log").display())));
        // A week after a failure: only the one that no note names, not even by its short name.
        let p = plan(8.0, json!([lanes]));
        let red: Vec<_> = tags(&p["images"]).into_iter().filter(|t| ["failed", "redone", "redlog"].contains(&t.as_str())).collect();
        assert_eq!(red, ["failed", "redlog"]);
        let kept = tags(&plan(8.0, Value::Null)["images"]);
        assert!(!kept.contains(&"redlog".to_owned()), "nobody said which folders hold output: {kept:?}");
        let gone = tags(&plan(15.0, json!([lanes]))["delete"]);
        assert!(gone.contains(&"failed".into()) && !gone.contains(&"redone".into()) && !gone.contains(&"rbfizG".into()), "{gone:?}");
    }
    #[test]
    fn a_pin_keeps_the_images_if_it_says_why_and_ends_with_its_last_day() {
        let t = tempfile::tempdir().unwrap();
        let state = |text: &str| {
            fs::write(t.path().join(".pin"), text).unwrap();
            (pin(t.path()).is_some(), pin_with_reason(t.path()))
        };
        assert_eq!(state(""), (true, false));
        assert_eq!(state("until: 2999-01-01\n"), (true, false), "a date is no reason");
        assert_eq!(state("a hang, see the roadmap"), (true, true));
        assert_eq!(state("a hang\nuntil: 2999-01-01"), (true, true));
        assert_eq!(state(&format!("a hang\nuntil: {}", today())), (true, true), "its last day counts");
        assert_eq!(state("a hang\nuntil: 2001-01-01\n"), (false, false));
        assert_eq!(state("batch 539\nuntil: 541 has landed"), (true, true), "no date: it stays");
        assert_eq!(["2026-12-31", "2026-13-01", "2026-1-1", "soon"].map(is_date), [true, false, false, false]);
        fs::remove_file(t.path().join(".pin")).unwrap();
        fs::create_dir(t.path().join(".pin")).unwrap();
        assert!(pin_with_reason(t.path()), "one that cannot be read keeps everything");
    }
    #[test]
    fn request_records_are_packed_a_day_after_the_build_ended() {
        let t = tempfile::tempdir().unwrap();
        let runs = t.path().join("runs");
        let make = |name: &str, summary: Value, finished: Value| -> PathBuf {
            let supervisor = runs.join(name).join("artifact-supervisor/artifact-supervisor-x");
            fs::create_dir_all(supervisor.join("activity")).unwrap();
            fs::write(supervisor.join("activity/1.json"), "{}").unwrap();
            fs::write(supervisor.join("summary.json"), json!({"finished_ns": finished}).to_string()).unwrap();
            fs::write(runs.join(name).join("summary.json"), summary.to_string()).unwrap();
            supervisor.join("activity")
        };
        let red = make("20261220-100000-aaaaaa-build-amd64", json!({"verdict": "FAIL"}), json!(5));
        make("20261220-100001-bbbbbb-build-amd64", json!({"verdict": "FAIL"}), json!(null));
        make("20261220-100002-cccccc-build-amd64", json!({"incomplete": true, "pid": 42}), json!(5));
        let pinned = make("20261220-100003-dddddd-build-amd64", json!({"verdict": "OK"}), json!(5));
        fs::write(pinned.ancestors().nth(3).unwrap().join(".pin"), "").unwrap();
        let proc_root = t.path().join("proc");
        fs::create_dir_all(proc_root.join("42")).unwrap();
        let due = |hours: f64, scraps: bool| -> Value {
            let at = crate::trim::now() + hours * 3600.0;
            let tmp = t.path().join("tmp");
            dispatch_plan(&json!({"named_in":[],"root":runs,"now":at,"proc_root":proc_root,"scraps":scraps,"tmp":tmp})).unwrap()["records"].clone()
        };
        assert_eq!(due(23.0, true), json!([]));
        assert_eq!(due(25.0, false), json!(null), "the budget run takes runs only");
        let found = due(25.0, true);
        assert_eq!((found.as_array().unwrap().len(), &found[0][0]), (1, &json!(red)));
    }
}
