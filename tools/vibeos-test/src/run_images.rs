//! Disk images of old test runs: `vibeos-cli pin` keeps one, and once a day the end of a build
//! removes those that have expired.
//!
//! `prune --runs` had to be started by hand and nobody did, so 9,253 runs held 73 GiB of images
//! (2026-12-27). What may go is `run_retention`'s decision, the same as there, and here only
//! images go: logs, screenshots and summaries stay. The build starts it as a process of its own
//! and does not wait: reading what names a run takes a minute.
//!
//! The same round keeps the lint facts store under its cap: only `prune --trim` over the whole
//! fleet did, which nobody runs either.
use crate::{cli_prune, store_gc};
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use vibeos_build::{build_policy::{self, Environment}, run_retention as rr, trim, Error, Result};

const EVERY_HOURS: f64 = 24.0;
const GIB: u64 = 1 << 30;
/// More than this in one round is a mistake in the rule or in a clock, not a day's work: then
/// nothing goes. The busiest day so far left 244 passed runs with 23 GiB of images (27 December
/// 2026). Not a share of all runs: after a week without work every one of them has expired.
const MOST_BYTES: u64 = 60 * GIB;
const MOST_RUNS: usize = 500;
/// When the last round began, whatever came of it.
const STAMP: &str = "images-removed.last";
/// Why the last round removed nothing though something had expired. Every tree's builds repeat it
/// until one round goes through, here or by hand: one person has to look, once.
const REFUSED: &str = "images-removed.refused";
/// One line per run that lost its images. Only ever appended to.
const LOG: &str = "images-removed.tsv";

fn age_hours(stamp: &Path) -> Option<f64> {
    fs::metadata(stamp).and_then(|m| m.modified()).ok()?.elapsed().ok().map(|a| a.as_secs_f64() / 3600.0)
}

/// Why no round starts now, if one is due at all.
fn blocked(root: &Path, stop: &dyn Fn() -> Option<String>) -> Option<String> {
    if age_hours(&root.join(STAMP)).is_some_and(|h| h < EVERY_HOURS) {
        return Some("it ran less than a day ago".into());
    }
    stop()
}

/// At the end of a build: starts the round if it is due. Says what kept the last one from
/// removing anything.
pub fn after_build(repo: &Path, env: &Environment) {
    if env.get("VIBEOS_TRIM").is_some_and(|v| v == "0") {
        return;
    }
    let (root, stop) = (cli_prune::runs_folder(repo, env), cli_prune::images_stop(repo, env));
    if let Ok(why) = fs::read_to_string(root.join(REFUSED)) {
        println!("[run-images] WARNING: {}", why.trim());
    }
    if !root.is_dir() || blocked(&root, &stop).is_some() {
        return;
    }
    let started = std::env::current_exe().map_err(Error::from)
        .and_then(|me| store_gc::hand_over(&me, repo, "run-images", &root, &root.join("images-removed.log")));
    if let Err(e) = started {
        eprintln!("[run-images] could not start: {}", e.message);
    }
}

/// The process that `after_build` starts.
pub fn round(repo: &Path, env: &Environment) -> Result<u8> {
    let root = cli_prune::runs_folder(repo, env);
    let stop = cli_prune::images_stop(repo, env);
    let plan = || cli_prune::expired_images(repo, env);
    let proc_root = Path::new("/proc");
    let facts = build_policy::lint_facts_dir(repo, env)?;
    let evict = || evict_facts(&facts, trim::LINT_FACTS_CAP);
    run(&root, proc_root, &stop, &evict, &plan, &mut |line| println!("{} {line}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")))?;
    Ok(0)
}

/// The least recently used lint facts over `cap`. Whoever misses one computes it again.
fn evict_facts(store: &Path, cap: u64) -> Result<String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let plan = trim::plan_lint_facts(store, now, cap)?;
    let done = trim::apply(store, &plan)?;
    let failed = done.failures.first().map(|f| format!("; {} FAILED, the first: {f}", done.failures.len()));
    Ok(format!("{} lint facts over the cap removed, {} MiB{}", plan.paths.len(), done.freed >> 20, failed.unwrap_or_default()))
}

fn run(
    root: &Path,
    proc_root: &Path,
    stop: &dyn Fn() -> Option<String>,
    evict: &dyn Fn() -> Result<String>,
    plan: &dyn Fn() -> Result<Vec<(PathBuf, u64)>>,
    say: &mut dyn FnMut(String),
) -> Result<()> {
    // One round for the whole host. The lock goes with this process.
    let Ok(_claim) = crate::cli_front::flock_nb(&root.join("images-removed.lock"), libc::LOCK_EX, "") else {
        return Ok(());
    };
    if let Some(why) = blocked(root, stop) {
        say(format!("nothing done: {why}"));
        return Ok(());
    }
    // The images go whatever comes of this.
    say(evict().unwrap_or_else(|e| format!("FAILED to clean the lint facts: {}", e.message)));
    let images = plan()?;
    let bytes: u64 = images.iter().map(|x| x.1).sum();
    let gib = |n: u64| format!("{:.1} GiB", n as f64 / GIB as f64);
    if bytes > MOST_BYTES || images.len() > MOST_RUNS {
        let mut largest = images.clone();
        largest.sort_by_key(|x| std::cmp::Reverse(x.1));
        let largest: String = largest.iter().take(5).map(|(run, b)| format!("\n    {}  {}", gib(*b), run.display())).collect();
        let why = format!(
            "the daily clean-up removed no disk images of test runs: {} of {} runs would have gone at once, and more than {} or {MOST_RUNS} runs \
             may be a mistake. After some days without work it is normal, since everything expires together. The largest:{largest}\n  \
             See them all: vibeos-cli prune --runs. If that looks right, run it once, in any tree: vibeos-cli prune --runs --apply. \
             That ends this warning everywhere",
            gib(bytes), images.len(), gib(MOST_BYTES)
        );
        fs::write(root.join(REFUSED), &why)?;
        fs::write(root.join(STAMP), "")?;
        say(why);
        return Ok(());
    }
    let (mut freed, mut runs) = (0, 0);
    for (run, _) in &images {
        // The host can change while this works.
        if let Some(why) = stop() {
            say(format!("stopped after {runs} runs, {}: {why}; a later build goes on", gib(freed)));
            return Ok(());
        }
        // Pinned, or taken into use, since the plan was made.
        if rr::pin_with_reason(run) || rr::used(proc_root, run) {
            continue;
        }
        let (b, failures) = remove(root, run);
        for line in failures {
            say(format!("FAILED {line}"));
        }
        freed += b;
        runs += usize::from(b > 0);
    }
    fs::write(root.join(STAMP), "")?;
    settle(root);
    say(format!("{} of disk images removed from {runs} runs; which ones: {}", gib(freed), root.join(LOG).display()));
    Ok(())
}

/// A round went through, by hand or by itself: the warning of the one that did not is over.
pub fn settle(root: &Path) {
    let _ = fs::remove_file(root.join(REFUSED));
}

/// Removes a run's images and notes it in the log that stays, so whoever misses one can see
/// where it went.
pub fn remove(root: &Path, run: &Path) -> (u64, Vec<String>) {
    if run.is_symlink() || run.parent() != Some(root) {
        return (0, vec![format!("{}: not a run dir directly under {}", run.display(), root.display())]);
    }
    let (bytes, mut failures) = rr::retire_images(run);
    if bytes > 0 {
        let line = format!("{}\t{bytes}\t{}\n", chrono::Local::now().format("%Y-%m-%d %H:%M"), run.display());
        let log = fs::OpenOptions::new().create(true).append(true).open(root.join(LOG));
        if let Err(e) = log.and_then(|mut f| f.write_all(line.as_bytes())) {
            failures.push(format!("{}: {e}", root.join(LOG).display()));
        }
    }
    (bytes, failures)
}

/// The run a name means: its folder's name or path, the start of it, or the six random characters.
fn find(root: &Path, name: &str) -> std::result::Result<PathBuf, String> {
    let name = name.trim_end_matches('/');
    let name = Path::new(name).strip_prefix(root).ok().and_then(|p| p.to_str()).unwrap_or(name);
    let mut found: Vec<PathBuf> = fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))?.flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n == name || (n.len() > 23 && n.is_char_boundary(22) && (&n[..22] == name || n.get(16..22) == Some(name) || n.get(9..22) == Some(name)))
        })
        .map(|e| e.path()).collect();
    found.sort();
    match found.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(format!("no run under {} is called {name}", root.display())),
        many => Err(format!("{name} could be any of these:\n{}", many.iter().map(|p| format!("  {}", p.display())).collect::<Vec<_>>().join("\n"))),
    }
}

/// `vibeos-cli pin RUN REASON [--until DATE]`, `pin RUN --remove`, or `pin` for the list.
pub fn pin(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let root = cli_prune::runs_folder(repo, env);
    let lane = repo.file_name().unwrap_or_default().to_string_lossy();
    match set_pin(&root, &lane, args) {
        Ok(text) => println!("{text}"),
        Err(why) => {
            println!("PIN_REFUSED: {why}");
            return Ok(2);
        }
    }
    Ok(0)
}

fn set_pin(root: &Path, lane: &str, args: &Value) -> std::result::Result<String, String> {
    let given = |k: &str| args[k].as_str().map(str::trim).filter(|s| !s.is_empty());
    let Some(name) = given("run") else {
        let mut lines: Vec<String> = fs::read_dir(root).into_iter().flatten().flatten()
            .filter(|e| e.path().join(".pin").exists())
            .map(|e| {
                let says = match rr::pin(&e.path()) {
                    None => "its last day has passed".into(),
                    Some(p) if p.is_empty() => "no reason: keeps the logs only".into(),
                    Some(p) => p.replace('\n', "; "),
                };
                format!("{}  {says}", e.file_name().to_string_lossy())
            }).collect();
        lines.sort();
        return Ok(if lines.is_empty() { "no run is pinned".into() } else { lines.join("\n") });
    };
    let run = find(root, name)?;
    let file = run.join(".pin");
    if args["remove"] == true {
        return match fs::remove_file(&file) {
            Ok(()) => Ok(format!("{} is no longer pinned", run.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(format!("{} is not pinned", run.display())),
            Err(e) => Err(format!("{}: {e}", file.display())),
        };
    }
    let reason = given("reason").ok_or("say why the disk is needed: vibeos-cli pin RUN \"reason\" [--until YYYY-MM-DD]")?;
    let until = given("until");
    if let Some(d) = until {
        if !rr::is_date(d) || d < rr::today().as_str() {
            return Err(format!("--until {d}: a day from today on, as YYYY-MM-DD"));
        }
    }
    let mut text = format!("{}\nby: {lane}, {}\n", reason.replace('\n', " "), rr::today());
    if let Some(d) = until {
        text += &format!("until: {d}\n");
    }
    fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    let gone = fs::read_to_string(run.join("summary.json")).is_ok_and(|s| s.contains("\"images_removed\""));
    Ok(format!("pinned {}{}{}", run.display(), until.map_or(String::new(), |d| format!(" until {d}")),
        if gone { "\nNOTE: its disk images are already gone; this keeps the logs" } else { "" }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn make(root: &Path, name: &str) -> PathBuf {
        let run = root.join(name);
        fs::create_dir_all(&run).unwrap();
        fs::write(run.join("cd.iso"), vec![1; 8192]).unwrap();
        fs::write(run.join("full.log"), "log").unwrap();
        fs::write(run.join("summary.json"), r#"{"verdict":"OK"}"#).unwrap();
        run
    }
    const A: &str = "20261201-100000-aaaaaa-smoke-amd64";
    const B: &str = "20261201-100000-bbbbbb-smoke-amd64";
    const C: &str = "20261201-100000-cccccc-smoke-amd64";

    struct Host {
        dir: tempfile::TempDir,
    }
    impl Host {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            fs::create_dir_all(dir.path().join("proc/42")).unwrap();
            fs::write(dir.path().join("proc/42/cmdline"), "sh\0").unwrap();
            fs::create_dir(dir.path().join("runs")).unwrap();
            Self { dir }
        }
        fn root(&self) -> PathBuf {
            self.dir.path().join("runs")
        }
        fn round(&self, stop: &dyn Fn() -> Option<String>, plan: Vec<(PathBuf, u64)>) -> String {
            let mut said = String::new();
            run(&self.root(), &self.dir.path().join("proc"), stop, &|| Ok("no facts".into()), &|| Ok(plan.clone()), &mut |l| said += &(l + "\n")).unwrap();
            said
        }
        fn left(&self) -> Vec<bool> {
            [A, B, C].iter().map(|n| self.root().join(n).join("cd.iso").exists()).collect()
        }
    }

    #[test]
    fn a_round_takes_images_only_once_a_day_and_logs_each_run() {
        let h = Host::new();
        let [a, b, c] = [A, B, C].map(|n| make(&h.root(), n));
        fs::write(b.join(".pin"), "a hang").unwrap();
        fs::write(h.dir.path().join("proc/42/cmdline"), format!("qemu\0file={}/cd.iso\0", c.display())).unwrap();
        let plan = vec![(a.clone(), 8192), (b, 8192), (c.clone(), 8192)];
        assert!(h.round(&|| None, plan.clone()).contains("from 1 runs"));
        assert_eq!(h.left(), [false, true, true], "one pinned since, one in use");
        assert!(a.join("full.log").exists());
        let log = fs::read_to_string(h.root().join(LOG)).unwrap();
        assert!(log.lines().count() == 1 && log.trim_end().ends_with(&format!("\t{}", a.display())), "{log}");
        fs::write(h.dir.path().join("proc/42/cmdline"), "sh\0").unwrap();
        assert!(h.round(&|| None, plan.clone()).contains("less than a day"));
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(25 * 3600);
        fs::File::open(h.root().join(STAMP)).unwrap().set_modified(old).unwrap();
        h.round(&|| None, plan);
        assert_eq!(h.left(), [false, true, false]);
        assert_eq!(fs::read_to_string(h.root().join(LOG)).unwrap().lines().count(), 2);
    }

    #[test]
    fn a_round_keeps_the_newest_lint_facts_under_the_cap() {
        let t = tempfile::tempdir().unwrap();
        let store = t.path().join("lint-facts");
        fs::create_dir_all(store.join("ns/aa")).unwrap();
        for (name, age) in [("old", 300), ("mid", 200), ("new", 100)] {
            let f = fs::File::create(store.join("ns/aa").join(name)).unwrap();
            f.set_len(10).unwrap();
            f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(age)).unwrap();
        }
        let left = || fs::read_dir(store.join("ns/aa")).unwrap().count();
        assert!(evict_facts(&store, 12 << 10).unwrap().starts_with("0 lint facts"));
        assert_eq!(left(), 3);
        assert!(evict_facts(&store, 4 << 10).unwrap().starts_with("2 lint facts"));
        assert!(left() == 1 && store.join("ns/aa/new").exists());
        assert!(evict_facts(&t.path().join("absent"), 0).is_ok());
    }

    #[test]
    fn a_gate_that_starts_meanwhile_stops_a_round_and_a_later_build_goes_on() {
        let h = Host::new();
        let runs = [A, B, C].map(|n| make(&h.root(), n));
        let plan: Vec<_> = runs.iter().map(|r| (r.clone(), 8192)).collect();
        assert!(h.round(&|| Some("a gate is running".into()), plan.clone()).contains("nothing done: a gate"));
        assert_eq!(h.left(), [true; 3]);
        let asked = std::cell::Cell::new(0);
        let stop = || {
            asked.set(asked.get() + 1);
            (asked.get() > 2).then(|| "a gate is running".to_owned())
        };
        assert!(h.round(&stop, plan.clone()).contains("stopped after 1 runs"));
        assert_eq!(h.left(), [false, true, true]);
        h.round(&|| None, plan);
        assert_eq!(h.left(), [false; 3]);
    }

    #[test]
    fn a_round_that_would_take_too_much_takes_nothing_and_says_so() {
        let h = Host::new();
        let a = make(&h.root(), A);
        let refused = h.root().join(REFUSED);
        for plan in [vec![(a.clone(), MOST_BYTES + 1)], vec![(a.clone(), 1); MOST_RUNS + 1]] {
            let _ = fs::remove_file(h.root().join(STAMP));
            let said = h.round(&|| None, plan);
            assert!(said.contains("may be a mistake") && said.contains(A) && said.contains("prune --runs --apply"), "{said}");
            assert!(said.lines().count() < 9, "not all 501 of them: {said}");
            assert!(a.join("cd.iso").exists() && refused.exists());
        }
        fs::remove_file(h.root().join(STAMP)).unwrap();
        h.round(&|| None, vec![(a.clone(), MOST_BYTES)]);
        assert!(!a.join("cd.iso").exists() && !refused.exists());
    }

    #[test]
    fn pin_takes_a_short_name_a_reason_and_a_last_day() {
        let t = tempfile::tempdir().unwrap();
        let (a, b) = (make(t.path(), A), make(t.path(), B));
        make(t.path(), "20261202-100000-bbbbbb-smoke-arm64");
        let pin = |args: Value| set_pin(t.path(), "lane-x", &args);
        assert_eq!(pin(json!({})).unwrap(), "no run is pinned");
        pin(json!({"run": "aaaaaa", "reason": "a hang", "until": "2999-01-01"})).unwrap();
        let says = rr::pin(&a).unwrap();
        assert!(says.starts_with("a hang\nby: lane-x, ") && says.ends_with("until: 2999-01-01"), "{says}");
        assert!(pin(json!({"run": "bbbbbb", "reason": "x"})).unwrap_err().contains("any of these"));
        for name in [B, "20261201-100000-bbbbbb", b.to_str().unwrap()] {
            pin(json!({"run": name, "reason": "x"})).unwrap();
        }
        assert_eq!(pin(json!({})).unwrap().lines().count(), 2);
        assert!(pin(json!({"run": "aaaaaa"})).unwrap_err().contains("say why"));
        for day in ["2001-01-01", "tomorrow"] {
            assert!(pin(json!({"run": "aaaaaa", "reason": "x", "until": day})).unwrap_err().contains("a day from today on"));
        }
        assert!(pin(json!({"run": "zzzzzz", "reason": "x"})).unwrap_err().contains("no run"));
        pin(json!({"run": "aaaaaa", "remove": true})).unwrap();
        assert!(!a.join(".pin").exists());
        rr::retire_images(&a);
        assert!(pin(json!({"run": "aaaaaa", "reason": "x"})).unwrap().contains("already gone"));
    }
}
