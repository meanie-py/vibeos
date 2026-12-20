//! `vibeos-cli kill --build [--arch X]`: stop this worktree's builds, and only those.
//!
//! A build is found by its front process, whose own arguments name the worktree and the
//! arch, never by a pattern or a cwd: every lane builds at /tmp/vibeos, so cwds look alike.
//! Stopping the front process is the whole request. Its supervisors stop their private
//! process groups when it dies, and its build-dir lock, disk lease and broker slots are
//! flocks that end with their holders. What this adds is proof: the process tree is recorded
//! first and waited for, whatever declines is killed, and a process of this worktree's mount
//! that belongs to no build is reported and left alone.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::MetadataExt,
    path::Path,
    time::{Duration, Instant},
};

const CANON: &str = "tmp/vibeos";
/// Shared by every lane and outliving any build: never part of one.
const SERVICES: [&str; 2] = ["sccache", "ccache"];

#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    parent: i32,
    /// Start time in clock ticks: with the pid, an identity that survives pid reuse.
    started: u64,
    comm: String,
    argv: Vec<String>,
}

fn read(pid: i32) -> Option<Proc> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (head, tail) = stat.rsplit_once(')')?;
    let fields: Vec<&str> = tail.split_whitespace().collect();
    if matches!(*fields.first()?, "Z" | "X") {
        return None;
    }
    let argv = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    Some(Proc {
        parent: fields.get(1)?.parse().ok()?,
        started: fields.get(19)?.parse().ok()?,
        comm: head.split_once('(')?.1.to_owned(),
        argv: argv.split(|b| *b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect(),
    })
}

fn table() -> BTreeMap<i32, Proc> {
    fs::read_dir("/proc").into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .filter_map(|pid| Some((pid, read(pid)?)))
        .collect()
}

/// The arch a `vibeos-test --root REPO cli build --arch X` process builds in `repo`.
fn building(argv: &[String], repo: &Path) -> Option<String> {
    if !Path::new(argv.first()?).file_name()?.eq("vibeos-test") {
        return None;
    }
    let root = argv.iter().position(|a| a == "--root").and_then(|i| argv.get(i + 1))?;
    let cli = argv.iter().position(|a| a == "cli")?;
    if argv.get(cli + 1)? != "build" || !same_dir(Path::new(root), repo) {
        return None;
    }
    let rest = &argv[cli + 2..];
    let arch = rest.iter().position(|a| a == "--arch").and_then(|i| rest.get(i + 1)).map(String::as_str)
        .or_else(|| rest.iter().find_map(|a| a.strip_prefix("--arch=")))?;
    Some(family(arch).to_owned())
}

/// `i386-uefi` builds build-i386.
fn family(arch: &str) -> &str {
    arch.split('-').next().unwrap_or(arch)
}

fn same_dir(a: &Path, b: &Path) -> bool {
    matches!((fs::metadata(a), fs::metadata(b)), (Ok(a), Ok(b)) if (a.dev(), a.ino()) == (b.dev(), b.ino()))
}

/// `root` and everything below it but shared services.
fn tree(table: &BTreeMap<i32, Proc>, root: i32) -> BTreeSet<i32> {
    let mut found = BTreeSet::from([root]);
    let mut todo = vec![root];
    while let Some(at) = todo.pop() {
        for (pid, p) in table.iter().filter(|(_, p)| p.parent == at) {
            if !SERVICES.contains(&p.comm.as_str()) && found.insert(*pid) {
                todo.push(*pid);
            }
        }
    }
    found
}

fn alive(recorded: &BTreeMap<i32, u64>) -> Vec<i32> {
    recorded.iter().filter(|(pid, at)| read(**pid).is_some_and(|p| p.started == **at)).map(|(p, _)| *p).collect()
}

fn signal(pid: i32, sig: i32) {
    if pid > 1 {
        // SAFETY: a plain kill(2) of one real pid; 0 and negative ones mean process groups.
        unsafe { libc::kill(pid, sig) };
    }
}

fn wait(recorded: &BTreeMap<i32, u64>, limit: Duration) -> Vec<i32> {
    let end = Instant::now() + limit;
    loop {
        let left = alive(recorded);
        if left.is_empty() || Instant::now() >= end {
            return left;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Stop a build by its front process. Returns (processes recorded, killed, still alive).
fn stop(front: i32, grace: Duration) -> (usize, usize, Vec<i32>) {
    let mut recorded = BTreeMap::new();
    let record = |recorded: &mut BTreeMap<i32, u64>| {
        let now = table();
        // Children started since, under any recorded process that still runs.
        for root in std::iter::once(front).chain(alive(recorded)) {
            for pid in tree(&now, root) {
                if let Some(p) = now.get(&pid) {
                    recorded.entry(pid).or_insert(p.started);
                }
            }
        }
    };
    record(&mut recorded);
    signal(front, libc::SIGTERM);
    let mut left = wait(&recorded, grace);
    let declined = left.len();
    if !left.is_empty() {
        record(&mut recorded);
        for pid in alive(&recorded) {
            signal(pid, libc::SIGKILL);
        }
        left = wait(&recorded, Duration::from_secs(10));
    }
    (recorded.len(), declined, left)
}

/// Processes that see `repo` at /tmp/vibeos and are under none of `fronts`.
fn strays(repo: &Path, fronts: &[i32]) -> Vec<(i32, String)> {
    let now = table();
    let owned: BTreeSet<i32> = fronts.iter().flat_map(|f| tree(&now, *f)).collect();
    now.iter()
        .filter(|(pid, p)| !owned.contains(pid) && !SERVICES.contains(&p.comm.as_str()))
        .filter(|(pid, _)| same_dir(&Path::new(&format!("/proc/{pid}/root")).join(CANON), repo))
        .map(|(pid, p)| (*pid, p.argv.join(" ").chars().take(100).collect()))
        .collect()
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub lines: Vec<String>,
    /// Why the request was not met, if it was not.
    pub failed: Option<String>,
}

/// Stop the builds of `arch` (all when `None`) in `repo`. `mine`: the caller's ancestors.
pub fn run(repo: &Path, arch: Option<&str>, dry: bool, mine: &BTreeSet<i64>) -> Outcome {
    let builds = || -> Vec<(i32, String)> {
        let now = table();
        now.iter()
            // The outermost process of each build: a nested one goes with it.
            .filter_map(|(pid, p)| Some((*pid, p.parent, building(&p.argv, repo)?)))
            .filter(|(_, parent, _)| now.get(parent).is_none_or(|p| building(&p.argv, repo).is_none()))
            .map(|(pid, _, a)| (pid, a))
            .collect()
    };
    let chosen: Vec<(i32, String)> = builds().into_iter().filter(|(_, a)| arch.is_none_or(|want| family(want) == a)).collect();
    let mut out = Outcome::default();
    if let Some((pid, a)) = chosen.iter().find(|(pid, _)| mine.contains(&i64::from(*pid))) {
        out.failed = Some(format!("the {a} build, pid {pid}, is this process's own ancestor; nothing was stopped"));
        return out;
    }
    for (pid, a) in &chosen {
        if dry {
            out.lines.push(format!("would stop the {a} build, pid {pid}, {} process(es)", tree(&table(), *pid).len()));
            continue;
        }
        let (all, declined, left) = stop(*pid, Duration::from_secs(15));
        out.lines.push(format!("stopped the {a} build, pid {pid}: {all} process(es), {declined} of them by SIGKILL"));
        if !left.is_empty() {
            out.failed = Some(format!("still alive after SIGKILL: {left:?}"));
        }
    }
    if chosen.is_empty() {
        out.lines.push("no such build is running in this worktree".into());
    }
    // Another arch's build may go on; anything else in the mount is somebody's and is named.
    let others: Vec<i32> = builds().into_iter().map(|(pid, _)| pid).collect();
    for (pid, argv) in strays(repo, &others) {
        if !mine.contains(&i64::from(pid)) {
            out.lines.push(format!("left alone, in this worktree's mount but in no build: pid {pid} {argv}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};

    /// A process whose arguments are a build's: a shell script under the CLI's file name.
    /// It leaves a child in a session of its own, as the build's supervisors do.
    fn fake(dir: &Path, repo: &Path, arch: &str, script: &str) -> Child {
        let sh = dir.join("sh/vibeos-test");
        fs::create_dir_all(sh.parent().unwrap()).unwrap();
        if !sh.exists() {
            std::os::unix::fs::symlink("/bin/sh", &sh).unwrap();
        }
        let ready = dir.join(format!("ready-{}-{arch}", repo.file_name().unwrap().to_string_lossy()));
        let body = format!("{script}; setsid sleep 300 & : > {}; wait; sleep 300", ready.display());
        let mut c = Command::new("/bin/sh");
        c.arg0(&sh).args(["-c", &body, "--root"]).arg(repo).args(["cli", "build", "--arch", arch]);
        let child = c.spawn().unwrap();
        let end = Instant::now() + Duration::from_secs(20);
        while !ready.exists() || tree(&table(), child.id() as i32).len() < 2 {
            assert!(Instant::now() < end, "the fake build never started");
            std::thread::sleep(Duration::from_millis(20));
        }
        child
    }
    fn pids(c: &Child) -> BTreeMap<i32, u64> {
        let now = table();
        tree(&now, c.id() as i32).into_iter().map(|p| (p, now[&p].started)).collect()
    }
    fn end(mut c: Child) {
        for pid in pids(&c).keys() {
            signal(*pid, libc::SIGKILL);
        }
        let _ = c.wait();
    }

    #[test]
    fn it_stops_the_asked_build_with_its_detached_children_and_no_other() {
        let tmp = tempfile::tempdir().unwrap();
        let (repo, other) = (tmp.path().join("lane"), tmp.path().join("lane-b"));
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&other).unwrap();
        let mut asked = fake(tmp.path(), &repo, "i386-uefi", ":");
        let (arm, foreign) = (fake(tmp.path(), &repo, "arm64", ":"), fake(tmp.path(), &other, "i386", ":"));
        let (gone, kept) = (pids(&asked), [pids(&arm), pids(&foreign)]);
        assert!(gone.len() >= 2, "{gone:?}");
        let dry = run(&repo, Some("i386"), true, &BTreeSet::new());
        assert!(dry.lines[0].starts_with("would stop the i386 build"), "{dry:?}");
        assert_eq!(alive(&gone).len(), gone.len());
        // Its own ancestor: refused whole.
        let own = run(&repo, None, false, &BTreeSet::from([i64::from(asked.id())]));
        assert!(own.failed.unwrap().contains("own ancestor"));
        assert_eq!(alive(&gone).len(), gone.len());
        let got = run(&repo, Some("i386"), false, &BTreeSet::new());
        assert!(got.failed.is_none(), "{got:?}");
        assert!(alive(&gone).is_empty(), "{got:?}");
        for k in &kept {
            assert_eq!(alive(k).len(), k.len(), "another arch's or lane's build was touched");
        }
        let _ = asked.wait();
        let none = run(&repo, Some("i386"), false, &BTreeSet::new());
        assert!(none.failed.is_none() && none.lines[0].contains("no such build"), "{none:?}");
        end(arm);
        end(foreign);
    }

    #[test]
    fn a_build_that_ignores_sigterm_is_killed() {
        let tmp = tempfile::tempdir().unwrap();
        let mut c = fake(tmp.path(), tmp.path(), "amd64", "trap '' TERM");
        let all = pids(&c);
        let (recorded, declined, left) = stop(c.id() as i32, Duration::from_millis(300));
        assert!(recorded >= 2 && declined >= 2 && left.is_empty(), "{recorded} {declined} {left:?}");
        assert!(alive(&all).is_empty());
        let _ = c.wait();
    }

    #[test]
    fn only_a_build_command_of_this_worktree_counts() {
        let tmp = tempfile::tempdir().unwrap();
        let at = tmp.path().display().to_string();
        let argv = |s: &str| s.replace("REPO", &at).split(' ').map(str::to_owned).collect::<Vec<_>>();
        let arch = |s: &str| building(&argv(s), tmp.path());
        assert_eq!(arch("/x/vibeos-test --root REPO cli build --arch amd64-uefi --check").as_deref(), Some("amd64"));
        assert_eq!(arch("/x/vibeos-test --root REPO cli build --arch=i386").as_deref(), Some("i386"));
        for not in [
            "/x/vibeos-test --root REPO cli smoke --arch i386",
            "/x/vibeos-test --root / cli build --arch i386",
            "grep vibeos-test --root REPO cli build --arch i386",
            "/x/vibeos-test --root REPO cli kill --build --arch i386",
        ] {
            assert_eq!(arch(not), None, "{not}");
        }
    }
}
