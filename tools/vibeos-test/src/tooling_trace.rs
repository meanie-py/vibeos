//! Receipts keyed on what a check was seen to read (read_trace.rs). Each run of a traced check
//! adds a line to `trial.jsonl` that says whether its receipt would have skipped it and whether
//! it then passed. A failure on a would-be skip means the receipt misses an input.
//!
//! A lane skips a check in `SKIPPED` whose receipt matches, and says which receipt it used. The
//! integrator's tree always runs it. If it ever fails there, or anywhere, although its receipt
//! matches, `OFF` is written beside the receipts and nobody skips until a person has explained
//! it and removed that file.
//!
//! A receipt belongs to an action: the check's name, command, folder and environment. Under
//! it, like the cell cache: `list-*`, the paths one passing run touched and how, and `pass-*`,
//! named by the state those paths were in. A check would be skipped when, for some list, the
//! paths' state now is one that passed. The state is read from the disk, so uncommitted
//! changes count like any other, and another worktree's pass counts here.
use crate::read_trace::{found, kept, Found};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use vibeos_build::Result;

/// The checks traced so far. Each joins once its trace is complete and its cost measured. A
/// check that compares file times, as make and cargo do, must not join: the receipt holds
/// contents and modes, not dates.
///
/// With each, the variables it needs besides `ENV`. It is given no others, so it cannot depend
/// on one the receipt leaves out: a list of what to drop would miss the next session id, and a
/// missing name here fails the check instead of skipping it wrongly.
const TRACED: &[(&str, &[&str])] = &[("pyright:tools/rustconv/rustconv", &["PYRIGHT_PYTHON_*", "XDG_CACHE_HOME"])];
/// The traced checks a lane may skip. One joins after about 30 would-be skips without a wrong
/// one, and with a test that every kind of input it has ends its receipt.
const SKIPPED: &[&str] = &["pyright:tools/rustconv/rustconv"];
const OFF: &str = "skipping-off";
const ENV: &[&str] = &["PATH", "HOME", "TMPDIR", "LANG", "LC_*", "PYTHONPATH", "VIRTUAL_ENV"];
const REPO: &str = "<repo>";
const MAX_LISTS: usize = 16;

pub fn traced(label: &str) -> bool {
    TRACED.iter().any(|(l, _)| *l == label)
}

/// The variables a check is given, as `read_trace::kept` takes them.
fn names(label: &str) -> Vec<&'static str> {
    let own = TRACED.iter().find(|(l, _)| *l == label).map_or(&[][..], |(_, own)| own);
    ENV.iter().chain(own).copied().collect()
}

/// The part of `env` that a check is given: all that its receipt, and the trial's log, hold.
pub fn given(label: &str, env: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let names = names(label);
    env.iter().filter(|(k, _)| kept(names.iter().copied(), k)).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Not inputs: a followed process's view of itself (read_trace.rs has already turned its cwd/,
/// root/ and fd/ paths into real ones, and refused any other process's), the memory it may size a heap by, and devices with
/// no contents of their own. Everything else outside the tree counts.
fn ignored(p: &str) -> bool {
    let own = p.strip_prefix("/proc/").is_some_and(|r| {
        let first = r.split('/').next().unwrap_or("");
        first == "self" || first == "thread-self" || first == "meminfo" || (!first.is_empty() && first.bytes().all(|b| b.is_ascii_digit()))
    });
    own || p.starts_with("/sys/fs/cgroup/") || matches!(p, "/dev/null" | "/dev/zero" | "/dev/urandom" | "/dev/random" | "/dev/tty" | "/dev/full")
}

fn hex(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

pub fn short(v: &str) -> String {
    hex(v.as_bytes())[..8].into()
}

/// `how\tpath` lines: `names` for a listed directory, `is` for everything else.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    path: String,
    names: bool,
}

/// The rows of a finished trace, or why it cannot support a receipt.
fn rows(trace: &str, repo: &Path) -> std::result::Result<Vec<Row>, String> {
    let mut lines = trace.lines().map(|l| serde_json::from_str::<Value>(l).map_err(|e| format!("trace: {e}")));
    let head = lines.next().ok_or("empty trace")??;
    if let Some(why) = head["incomplete"].as_array().ok_or("trace has no header")?.first() {
        return Err(format!("trace incomplete: {}", why.as_str().unwrap_or("?")));
    }
    let seen = lines.collect::<std::result::Result<Vec<_>, _>>()?;
    let absent: BTreeSet<&str> = seen.iter().filter(|v| v["first"] == "absent").filter_map(|v| v["path"].as_str()).collect();
    let temp = std::env::temp_dir();
    let mut out = vec![];
    for v in &seen {
        let (p, first) = (v["path"].as_str().ok_or("trace row without a path")?, v["first"].as_str().unwrap_or(""));
        let path = Path::new(p);
        if ignored(p) {
            continue;
        }
        // Absent because its directory was: that row says it already.
        if path.ancestors().skip(1).any(|a| a.to_str().is_some_and(|a| absent.contains(a))) {
            continue;
        }
        // A temporary name of the command's own, new on every run.
        if v["made"] == true && path.parent() == Some(temp.as_path()) {
            continue;
        }
        match first {
            "other" => return Err(format!("reads a device or pipe: {p}")),
            "file" => {
                if v["written"] == true {
                    return Err(format!("the check writes a file it was given: {p}"));
                }
                // Hashed after the run, so it has to be the file the run saw.
                let now = match found(path) { Found::File { len, mtime_ns, ino } => format!("{len}/{mtime_ns}/{ino}"), _ => String::new() };
                if v["stamp"] != now.as_str() {
                    return Err(format!("changed during the run: {p}"));
                }
            }
            _ => {}
        }
        let names = first == "dir" && (v["listed"] == true || v["read"] == true);
        out.push(Row { path: to_repo(p, repo), names });
    }
    Ok(out)
}

fn to_repo(p: &str, repo: &Path) -> String {
    match Path::new(p).strip_prefix(repo) {
        Ok(r) if r.as_os_str().is_empty() => REPO.into(),
        Ok(r) => format!("{REPO}/{}", r.display()),
        Err(_) => p.into(),
    }
}
fn from_repo(p: &str, repo: &Path) -> PathBuf {
    match p.strip_prefix(REPO) {
        Some("") => repo.into(),
        Some(r) => repo.join(r.trim_start_matches('/')),
        None => p.into(),
    }
}

/// One path's state now: contents and mode of a file, names of a listed directory, or that it
/// is a directory, or missing; and where a symlink points.
fn state(row: &Row, repo: &Path, memo: &mut HashMap<PathBuf, String>) -> std::io::Result<String> {
    use std::os::unix::fs::PermissionsExt;
    let p = from_repo(&row.path, repo);
    let link = std::fs::read_link(&p).map(|t| format!("->{} ", to_repo(&t.to_string_lossy(), repo))).unwrap_or_default();
    let is = match found(&p) {
        Found::Absent => "absent".into(),
        Found::Other => "other".into(),
        Found::Dir if row.names => {
            let mut names = std::fs::read_dir(&p)?.map(|e| Ok(e?.file_name().to_string_lossy().into_owned())).collect::<std::io::Result<Vec<_>>>()?;
            names.sort();
            format!("names {}", hex(names.join("\0").as_bytes()))
        }
        Found::Dir => "dir".into(),
        Found::File { .. } => match memo.get(&p) {
            Some(h) => h.clone(),
            None => {
                let mode = std::fs::metadata(&p)?.permissions().mode() & 0o777;
                let h = format!("file {mode:o} {}", hex(&std::fs::read(&p)?));
                memo.insert(p, h.clone());
                h
            }
        },
    };
    Ok(link + &is)
}

fn digest(rows: &[Row], repo: &Path, memo: &mut HashMap<PathBuf, String>) -> std::io::Result<String> {
    let mut h = Sha256::new();
    for r in rows {
        h.update(format!("{}\0{}\n", r.path, state(r, repo, memo)?));
    }
    Ok(format!("{:x}", h.finalize()))
}

pub struct Trial {
    repo: PathBuf,
    dir: PathBuf,
    label: String,
    /// One place per worktree and check, not a fresh temporary: the broker knows a repeated
    /// job by its command. Locked, so two runs in one worktree cannot mix.
    out: PathBuf,
    _lock: std::fs::File,
    would_skip: Option<String>,
    lookup_s: f64,
}

/// The action's folder: everything about the check that is not a file.
fn action(repo: &Path, label: &str, argv: &[String], cwd: &str, env: &BTreeMap<String, String>) -> String {
    let norm = |s: &str| s.replace(&*repo.to_string_lossy(), REPO);
    let env: BTreeMap<&str, String> = env.iter().map(|(k, v)| (k.as_str(), norm(v))).collect();
    hex(json!([1, label, argv.iter().map(|a| norm(a)).collect::<Vec<_>>(), norm(cwd), env]).to_string().as_bytes())
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
}

impl Trial {
    fn begin(root: &Path, repo: &Path, label: &str, argv: &[String], cwd: &str, env: &BTreeMap<String, String>) -> Result<Self> {
        let at = std::time::Instant::now();
        let dir = root.join("traced").join(action(repo, label, argv, cwd, &given(label, env)));
        std::fs::create_dir_all(&dir)?;
        let cache = repo.join(".cache/read-trace");
        std::fs::create_dir_all(&cache)?;
        let out = cache.join(format!("{}.jsonl", label.replace(['/', ':'], "_")));
        let lock = std::fs::OpenOptions::new().create(true).append(true).open(out.with_extension("lock"))?;
        // A process forked elsewhere in this program holds a copy of a dropped lock until it
        // execs: that passes in a moment, another run's does not.
        let mut tries = 20;
        while let Err(e) = lock.try_lock() {
            tries -= 1;
            if tries == 0 {
                return Err(vibeos_build::Error::new(format!("{label} is being traced by another run here: {e}")));
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        // An older run's trace must not pass for this one's.
        std::fs::write(&out, "")?;
        let mut t = Self { repo: repo.into(), dir, label: label.into(), out, _lock: lock, would_skip: None, lookup_s: 0. };
        t.would_skip = t.lookup()?;
        t.lookup_s = at.elapsed().as_secs_f64();
        Ok(t)
    }

    /// The command to run in the check's place: itself, traced.
    fn command(&self, argv: &[String]) -> Result<Vec<String>> {
        let me = vibeos_build::process::self_exe()?;
        let mut v = vec![me.to_string_lossy().into_owned(), "--root".into(), self.repo.to_string_lossy().into_owned(),
            "read-trace".into(), "--out".into(), self.out.to_string_lossy().into_owned(),
            "--env".into(), names(&self.label).join(","), "--".into()];
        v.extend(argv.iter().cloned());
        Ok(v)
    }

    /// A trial for a check as check-tooling plans it: behind the slot broker, whose own reads
    /// and slot count are no part of the check. The check's command, traced inside it.
    pub fn planned(root: &Path, repo: &Path, label: &str, argv: &[String], cwd: &str, env: &BTreeMap<String, String>) -> Result<(Self, Vec<String>)> {
        let brokered = argv.first().is_some_and(|a| a.ends_with("/host-jobs"));
        let at = if brokered { argv.iter().position(|a| a == "--").ok_or("a broker command without --")? + 1 } else { 0 };
        let t = Self::begin(root, repo, label, &argv[at..], cwd, env)?;
        let traced = argv[..at].iter().cloned().chain(t.command(&argv[at..])?).collect();
        Ok((t, traced))
    }

    fn lookup(&self) -> Result<Option<String>> {
        let mut memo = HashMap::new();
        for e in std::fs::read_dir(&self.dir)? {
            let e = e?;
            if !e.file_name().to_string_lossy().starts_with("list-") {
                continue;
            }
            let rows: Vec<Row> = std::fs::read_to_string(e.path())?.lines()
                .filter_map(|l| l.split_once('\t')).map(|(how, p)| Row { path: p.into(), names: how == "names" }).collect();
            let key = digest(&rows, &self.repo, &mut memo)?;
            if self.dir.join(format!("pass-{key}")).exists() {
                return Ok(Some(key));
            }
        }
        Ok(None)
    }

    /// The line that stands in for the check when this lane may skip it.
    pub fn skips(&self) -> Option<String> {
        let key = self.would_skip.as_ref()?;
        let name = self.repo.file_name()?.to_str()?;
        // At the canonical path a tree does not say whose it is.
        let whose = !vibeos_build::prune::is_integration_dirname(name) && self.repo != Path::new("/tmp/vibeos");
        if !SKIPPED.contains(&self.label.as_str()) || !whose || self.off().exists() {
            return None;
        }
        let pass = std::fs::read_to_string(self.dir.join(format!("pass-{key}"))).ok()?;
        let by = if pass.is_empty() { "an earlier run" } else { pass.trim() };
        Some(format!("skipped: receipt {} of {by} covers these inputs; VIBEOS_TOOLING_CACHE=0 runs it", &key[..12]))
    }
    fn off(&self) -> PathBuf {
        self.dir.with_file_name(OFF)
    }
    fn log(&self, line: &Value) -> Result<()> {
        use std::io::Write;
        std::fs::OpenOptions::new().create(true).append(true).open(self.dir.with_file_name("trial.jsonl"))?
            .write_all((line.to_string() + "\n").as_bytes())?;
        Ok(())
    }
    /// Notes in the log that the check was skipped.
    pub fn skipped(self) -> Result<()> {
        self.log(&json!({"label":self.label,"repo":self.repo,"skipped":self.would_skip,"lookup_seconds":self.lookup_s,"at":now()}))
    }

    /// After the check ran: keep its receipt if it passed and was followed throughout, and
    /// write down what the trial learned. The line to show if the receipt was wrong.
    pub fn end(self, ok: bool, seconds: f64, facts: Value) -> Result<Option<String>> {
        let trace = std::fs::read_to_string(&self.out)?;
        let head: Value = trace.lines().next().and_then(|l| serde_json::from_str(l).ok()).unwrap_or(Value::Null);
        let mut kept = if ok { String::new() } else { "the check failed".into() };
        let mut key = None;
        if ok {
            match rows(&trace, &self.repo).and_then(|r| self.keep(&r).map_err(|e| e.to_string())) {
                Ok(k) => key = Some(k),
                Err(why) => kept = why,
            }
        }
        let wrong = !ok && self.would_skip.is_some();
        let line = json!({"label":self.label,"repo":self.repo,"would_skip":self.would_skip,"ok":ok,"wrong":wrong,"seconds":seconds,
            "lookup_seconds":self.lookup_s,"kept":key,"not_kept":kept,"stops":head["stops"],"processes":head["processes"],
            "action":self.dir.file_name().map(|n| n.to_string_lossy().into_owned()),"facts":facts,
            "at":now()});
        self.log(&line)?;
        if !wrong {
            return Ok(None);
        }
        std::fs::write(self.off(), format!("{line}\n"))?;
        Ok(Some(format!("{}: its receipt would have skipped this failing check: the receipt misses an input (tooling_trace.rs). \
            No tree skips a check until that is explained and {} is removed", self.label, self.off().display())))
    }

    fn keep(&self, rows: &[Row]) -> Result<String> {
        let key = digest(rows, &self.repo, &mut HashMap::new())?;
        let text: String = rows.iter().map(|r| format!("{}\t{}\n", if r.names { "names" } else { "is" }, r.path)).collect();
        let put = |name: String, text: &str| -> Result<()> {
            use std::io::Write;
            let mut t = tempfile::NamedTempFile::new_in(&self.dir)?;
            t.write_all(text.as_bytes())?;
            t.persist(self.dir.join(name)).map_err(|e| vibeos_build::Error::new(e.to_string()))?;
            Ok(())
        };
        put(format!("list-{}", &hex(text.as_bytes())[..16]), &text)?;
        put(format!("pass-{key}"), &format!("{} at {}", self.repo.file_name().unwrap_or_default().to_string_lossy(),
            chrono::Local::now().format("%d %b %H:%M")))?;
        let mut lists: Vec<_> = std::fs::read_dir(&self.dir)?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("list-"))
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
        lists.sort();
        for (_, p) in lists.iter().rev().skip(MAX_LISTS) {
            let _ = std::fs::remove_file(p);
        }
        Ok(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lane { _t: tempfile::TempDir, root: PathBuf, repo: PathBuf }
    fn lane() -> Lane {
        let t = tempfile::tempdir().unwrap();
        let base = t.path().canonicalize().unwrap();
        let l = Lane { root: base.join("receipts"), repo: base.join("one"), _t: t };
        fill(&l.repo);
        l
    }
    fn fill(repo: &Path) {
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(repo.join("src/a"), "a").unwrap();
        std::fs::write(repo.join("unread"), "u").unwrap();
    }
    const READS: &str = "cat src/a; ls src; test -e src/missing; echo x > \"$(mktemp -d)/scratch\"";
    /// Runs the check as check-tooling would; whether its receipt would have skipped it.
    fn go(l: &Lane, repo: &Path, script: &str, env: &[(&str, &str)]) -> (bool, Value, Option<String>) {
        let argv: Vec<String> = ["/bin/sh", "-c", &format!("cd {} && {{ {script}; }} >/dev/null", repo.display())].map(String::from).into();
        let env = env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let t = Trial::begin(&l.root, repo, "check", &argv, "", &env).unwrap();
        let skip = t.would_skip.is_some();
        let out = t.out.to_string_lossy().into_owned();
        let mut a = vec!["--out".to_string(), out, "--".into()];
        a.extend(argv);
        let rc = crate::read_trace::execute(&a).unwrap();
        let said = t.end(rc == 0, 0., Value::Null).unwrap();
        let log = std::fs::read_to_string(l.root.join("traced/trial.jsonl")).unwrap();
        (skip, serde_json::from_str(log.lines().last().unwrap()).unwrap(), said)
    }

    #[test]
    fn unchanged_inputs_would_skip_and_every_kind_of_change_would_not() {
        let l = lane();
        let r = &l.repo;
        let first = go(&l, r, READS, &[]);
        assert!(!first.0 && first.1["not_kept"] == "", "{}", first.1);
        assert!(go(&l, r, READS, &[]).0);
        std::fs::write(r.join("unread"), "other").unwrap();
        assert!(go(&l, r, READS, &[]).0, "a file it does not read");
        type Change = (&'static str, fn(&Path), fn(&Path));
        let changes: [Change; 5] = [
            ("contents", |r| std::fs::write(r.join("src/a"), "b").unwrap(), |r| std::fs::write(r.join("src/a"), "a").unwrap()),
            ("a new name where it lists", |r| std::fs::write(r.join("src/new"), "").unwrap(), |r| std::fs::remove_file(r.join("src/new")).unwrap()),
            ("a file it looked for appears", |r| std::fs::write(r.join("src/missing"), "").unwrap(), |r| std::fs::remove_file(r.join("src/missing")).unwrap()),
            ("mode", |r| mode(r, 0o755), |r| mode(r, 0o644)),
            ("a link to the same contents", |r| { std::fs::rename(r.join("src/a"), r.join("kept")).unwrap(); std::os::unix::fs::symlink("../kept", r.join("src/a")).unwrap() },
                |r| { std::fs::remove_file(r.join("src/a")).unwrap(); std::fs::rename(r.join("kept"), r.join("src/a")).unwrap() }),
        ];
        mode(r, 0o644);
        go(&l, r, READS, &[]);
        for (what, change, back) in changes {
            change(r);
            let t = Trial::begin(&l.root, r, "check", &argv(r), "", &BTreeMap::new()).unwrap();
            assert!(t.would_skip.is_none(), "{what}");
            drop(t);
            back(r);
            assert!(go(&l, r, READS, &[]).0, "{what}, undone");
        }
    }
    fn mode(r: &Path, m: u32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(r.join("src/a"), std::fs::Permissions::from_mode(m)).unwrap();
    }
    fn argv(r: &Path) -> Vec<String> {
        ["/bin/sh", "-c", &format!("cd {} && {{ {READS}; }} >/dev/null", r.display())].map(String::from).into()
    }

    #[test]
    fn the_variables_it_is_given_count_and_another_tree_shares() {
        let l = lane();
        go(&l, &l.repo, READS, &[("LANG", "1"), ("SESSION", "1")]);
        assert!(go(&l, &l.repo, READS, &[("LANG", "1"), ("SESSION", "2"), ("NEW", "")]).0);
        assert!(!go(&l, &l.repo, READS, &[("LANG", "2")]).0);
        assert!(!go(&l, &l.repo, READS, &[("LANG", "1"), ("LC_ALL", "")]).0);
        let two = l.repo.with_file_name("two");
        fill(&two);
        mode(&two, std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(l.repo.join("src/a")).unwrap().permissions()) & 0o777);
        assert!(go(&l, &two, READS, &[("LANG", "1")]).0, "another worktree with the same contents");
        std::fs::write(two.join("src/a"), "dirty").unwrap();
        assert!(!go(&l, &two, READS, &[("LANG", "1")]).0);
    }

    #[test]
    fn a_failure_an_untraceable_run_or_a_rewritten_input_keeps_no_receipt() {
        let l = lane();
        for (script, why) in [("cat src/a; false", "failed"), ("cat src/a; echo b >> src/a", "writes a file"), ("cat src/a; mv unread src/a", "")] {
            fill(&l.repo);
            let (_, line, said) = go(&l, &l.repo, script, &[]);
            assert!(line["kept"].is_null() && line["not_kept"].as_str().unwrap().contains(why), "{script}: {line}");
            assert!(said.is_none());
        }
        let py = "python3 -I -c 'import socket; s=socket.socket(); s.settimeout(1); s.connect_ex((\"127.0.0.1\", 9))'";
        let (_, line, _) = go(&l, &l.repo, py, &[]);
        assert!(line["not_kept"].as_str().unwrap().contains("network"), "{line}");
    }

    #[test]
    fn the_recorder_goes_inside_the_broker_and_the_command_repeats() {
        let l = lane();
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let plan = |cpus| v(&["/x/host-jobs", "--kind", "lint", "--cpus", cpus, "--", "tool", "--", "a"]);
        let env = BTreeMap::new();
        let (t, one) = Trial::planned(&l.root, &l.repo, "a:b/c", &plan("1"), "", &env).unwrap();
        assert_eq!(one[..6], plan("1")[..6]);
        assert_eq!(one[one.len() - 4..], v(&["--", "tool", "--", "a"]));
        let busy = Trial::planned(&l.root, &l.repo, "a:b/c", &plan("1"), "", &env).err().unwrap();
        assert!(busy.to_string().contains("another run"), "{busy}");
        let dir = t.dir.clone();
        drop(t);
        let (t, two) = Trial::planned(&l.root, &l.repo, "a:b/c", &plan("8"), "", &env).unwrap();
        assert_eq!((&one[6..], &dir), (&two[6..], &t.dir), "another width is the same check");
    }

    #[test]
    fn a_failure_the_receipt_would_have_hidden_is_said_and_logged() {
        let l = lane();
        // It depends on what an ignored file holds: the receipt cannot know.
        let script = format!("read a < {0}/flag/$(cat /proc/self/oom_score_adj >/dev/null; echo f); cat src/a", l.root.display());
        std::fs::create_dir_all(l.root.join("flag")).unwrap();
        std::fs::write(l.root.join("flag/f"), "1\n").unwrap();
        go(&l, &l.repo, &script, &[]);
        let argv: Vec<String> = ["/bin/sh", "-c", &format!("cd {} && {{ {script}; }} >/dev/null", l.repo.display())].map(String::from).into();
        let t = Trial::begin(&l.root, &l.repo, "check", &argv, "", &BTreeMap::new()).unwrap();
        assert!(t.would_skip.is_some());
        std::fs::write(&t.out, "{\"incomplete\":[]}\n").unwrap();
        assert!(t.end(false, 0., Value::Null).unwrap().unwrap().contains("misses an input"));
        assert!(std::fs::read_to_string(l.root.join("traced/trial.jsonl")).unwrap().lines().last().unwrap().contains("\"wrong\":true"));
    }

    #[test]
    fn a_lane_skips_a_listed_check_until_a_receipt_was_wrong_and_the_integrator_never_does() {
        let l = lane();
        let begin = |repo: &Path, label: &str| Trial::begin(&l.root, repo, label, &argv(repo), "", &BTreeMap::new()).unwrap();
        let pass = |repo: &Path, label: &str| {
            let t = begin(repo, label);
            let mut a = vec!["--out".to_string(), t.out.to_string_lossy().into_owned(), "--".into()];
            a.extend(argv(repo));
            assert_eq!(crate::read_trace::execute(&a).unwrap(), 0);
            t.end(true, 0., Value::Null).unwrap();
        };
        let listed = SKIPPED[0];
        assert!(begin(&l.repo, listed).skips().is_none(), "no receipt yet");
        pass(&l.repo, listed);
        let said = begin(&l.repo, listed).skips().unwrap();
        assert!(said.contains(" of one at ") && said.contains("VIBEOS_TOOLING_CACHE=0"), "{said}");
        pass(&l.repo, "another");
        assert!(begin(&l.repo, "another").would_skip.is_some() && begin(&l.repo, "another").skips().is_none());
        let integrator = l.repo.with_file_name("vibeos-integration");
        fill(&integrator);
        let t = begin(&integrator, listed);
        assert!(t.would_skip.is_some() && t.skips().is_none());
        // It fails there although the receipt matches: no tree skips any more.
        std::fs::write(&t.out, "{\"incomplete\":[]}\n").unwrap();
        assert!(t.end(false, 0., Value::Null).unwrap().unwrap().contains(OFF));
        let t = begin(&l.repo, listed);
        assert!(t.would_skip.is_some() && t.skips().is_none());
    }

    #[test]
    fn a_run_that_was_killed_or_never_finished_keeps_no_receipt() {
        let l = lane();
        let (_, line, _) = go(&l, &l.repo, "cat src/a; kill -9 $$", &[]);
        assert!(line["ok"] == false && line["kept"].is_null(), "{line}");
        // check-tooling's own time limit kills the recorder, or check-tooling dies with it: the
        // trace is empty or cut off, whatever status is reported.
        let env = BTreeMap::new();
        for left in ["", "{\"incomplete\":[],\"proc"] {
            let t = Trial::begin(&l.root, &l.repo, "check", &argv(&l.repo), "", &env).unwrap();
            std::fs::write(&t.out, left).unwrap();
            t.end(true, 0., Value::Null).unwrap();
        }
        drop(Trial::begin(&l.root, &l.repo, "check", &argv(&l.repo), "", &env).unwrap());
        let t = Trial::begin(&l.root, &l.repo, "check", &argv(&l.repo), "", &env).unwrap();
        assert!(t.would_skip.is_none());
        let kept = std::fs::read_dir(&t.dir).unwrap().flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.')).count();
        assert_eq!(kept, 0, "nothing was kept for this check");
    }

    /// Real pyright on a small copy of the real check: a package, a module outside it that it
    /// imports through the config in the root, and an environment of its own. Every kind of input
    /// that can change its answer must end the receipt; where the change is an error, pyright
    /// must say so, or this would prove nothing.
    #[test]
    fn every_input_of_pyright_ends_its_receipt() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        let python = PathBuf::from(crate::cli_controller::python(source, &std::env::vars().collect()));
        let site = "lib/python3.10/site-packages";
        let installed = python.parent().unwrap().parent().unwrap().join(site);
        assert!(installed.join("pyright").is_dir(), "no pyright beside {}", python.display());
        let l = lane();
        let r = &l.repo;
        let write = |p: &str, text: &str| {
            let p = r.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        for (p, text) in [
            ("pyproject.toml", "[tool.pyright]\ninclude = [\"rc\"]\nextraPaths = [\"shared\"]\npythonVersion = \"3.10\"\ntypeCheckingMode = \"basic\"\nreportMissingImports = true\n"),
            ("rc/__init__.py", ""),
            ("rc/util.py", "def f() -> int:\n    return 1\n"),
            ("rc/main.py", "from helper import h\nfrom rc.util import f\nfrom third import t\nfrom gen import g  # pyright: ignore[reportMissingImports]\n\na: int = f()\nb: int = h()\nc: int = t()\nd: int = g\n"),
            ("shared/helper.py", "def h() -> int:\n    return 1\n"),
            (".gitignore", "gen.py\n"),
            ("venv/pyvenv.cfg", "home = /usr/bin\ninclude-system-site-packages = false\n"),
            (&format!("venv/{site}/third/__init__.py"), "def t():\n    return 1\n"),
            (&format!("venv/{site}/third/__init__.pyi"), "def t() -> int: ...\n"),
        ] {
            write(p, text);
        }
        let copied = std::process::Command::new("cp").args(["-a", "--reflink=auto"])
            .args(["pyright", "nodeenv.py", "typing_extensions.py"].map(|n| installed.join(n)))
            .arg(r.join("venv").join(site)).status().unwrap();
        assert!(copied.success());
        std::fs::create_dir(r.join("venv/bin")).unwrap();
        std::os::unix::fs::symlink(python.canonicalize().unwrap(), r.join("venv/bin/python")).unwrap();
        write("other-python", &format!("#!/bin/sh\nexec {} \"$@\"\n", r.join("venv/bin/python").display()));

        let py = r.join("venv/bin/python").display().to_string();
        let given = |k: &str| format!("{k}={}", std::env::var(k).unwrap());
        // Started in the tree's root, as check-tooling does: that is where its config is found.
        let at_root = format!("cd {} && exec \"$@\"", r.display());
        let argv: Vec<String> = ["/bin/sh", "-c", &at_root, "sh", "env", "-i", &given("PATH"), &given("HOME"), "PYTHONDONTWRITEBYTECODE=1",
            "PYRIGHT_PYTHON_IGNORE_WARNINGS=1", &py, "-m", "pyright", "--pythonpath", &py, "rc"]
            .map(String::from).into();
        let begin = || Trial::begin(&l.root, r, "check", &argv, "", &BTreeMap::new()).unwrap();
        let run = || {
            let t = begin();
            let mut a = vec!["--out".to_string(), t.out.to_string_lossy().into_owned(), "--".into()];
            a.extend(argv.iter().cloned());
            let ok = crate::read_trace::execute(&a).unwrap() == 0;
            t.end(ok, 0., Value::Null).unwrap();
            let log = std::fs::read_to_string(l.root.join("traced/trial.jsonl")).unwrap();
            (ok, serde_json::from_str::<Value>(log.lines().last().unwrap()).unwrap())
        };
        let (ok, line) = run();
        assert!(ok && line["not_kept"] == "", "{line}");
        assert!(begin().would_skip.is_some(), "nothing changed");

        // What changes, to what (None: it goes), and whether pyright must then fail.
        let third = format!("venv/{site}/third/__init__.pyi");
        let appears = format!("venv/{site}/gen.py");
        let version = format!("venv/{site}/pyright/_version.py");
        let text = |p: &str| std::fs::read_to_string(r.join(p)).unwrap();
        let config = text("pyproject.toml");
        let strings = "def h() -> str:\n    return ''\n";
        let changes: Vec<(&str, &str, Option<String>, bool)> = vec![
            ("a file it checks", "rc/util.py", Some("def f() -> str:\n    return ''\n".into()), true),
            ("a file outside that it imports", "shared/helper.py", Some(strings.into()), true),
            ("a new file", "rc/new.py", Some("x: int = ''\n".into()), true),
            ("a deleted file", "rc/util.py", None, true),
            ("a file git ignores", "shared/gen.py", Some("g: str = ''\n".into()), true),
            ("a new file that hides an import", "helper.py", Some(strings.into()), true),
            ("the config", "pyproject.toml", Some(config.replace("extraPaths = [\"shared\"]\n", "")), true),
            ("a config that wins over it", "pyrightconfig.json", Some("{\"include\":[\"rc\"]}".into()), true),
            ("an installed stub", &third, Some("def t() -> str: ...\n".into()), true),
            ("a removed package", &third, None, false),
            ("a package that appears", &appears, Some("g: str = ''\n".into()), true),
            ("pyright's version", &version, Some(text(&version) + "\n# other\n"), false),
            ("the environment's settings", "venv/pyvenv.cfg", Some(text("venv/pyvenv.cfg") + "version = 3.11.0\n"), false),
        ];
        for (what, path, new, red) in changes {
            let at = r.join(path);
            let old = std::fs::read(&at).ok();
            match new {
                Some(new) => write(path, &new),
                None => std::fs::remove_file(&at).unwrap(),
            }
            assert!(begin().would_skip.is_none(), "{what}: the receipt still matched");
            if red {
                // Untraced, which is most of the cost; the first one shows what a red run keeps.
                let plain = || std::process::Command::new(&argv[0]).args(&argv[1..]).output().unwrap().status.success();
                if what == "a file it checks" {
                    let (ok, line) = run();
                    assert!(!ok && line["kept"].is_null() && line["wrong"] == false, "{what}: {line}");
                    assert!(begin().would_skip.is_none(), "{what}: a red run left a receipt");
                } else {
                    assert!(!plain(), "{what}: pyright did not fail");
                }
            }
            match old {
                Some(old) => std::fs::write(&at, old).unwrap(),
                None => std::fs::remove_file(&at).unwrap(),
            }
        }
        assert!(begin().would_skip.is_some(), "all of it undone");
        std::fs::remove_file(r.join("venv/bin/python")).unwrap();
        std::os::unix::fs::symlink(r.join("other-python"), r.join("venv/bin/python")).unwrap();
        assert!(begin().would_skip.is_none(), "another Python");
    }
}
