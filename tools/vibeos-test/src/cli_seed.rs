//! Seeded build dirs: start a new worktree's `build-<arch>` from a published green build.
//!
//! `publish` clones a finished build's outputs (reflinks, so almost no disk) into a snapshot
//! beside the commit they were built from. `provision` clones the snapshot into a worktree
//! that has no build of that arch, and dates the sources so ninja and cargo, which judge by
//! mtime, see what differs from that commit and nothing else.
//!
//! Copying a build dir by hand stays forbidden, because the copy's mtimes say nothing about
//! the copier's sources. Here every date is derived from a content comparison:
//! - a tracked file equal to the seed commit's gets one fixed old date. "Just before the
//!   seed's build" is not old enough: an incrementally built tree keeps outputs for days;
//! - every other file, and every directory above one, is dated now. A checkout's own date
//!   will not do: a changed file checked out before the seed was built would look older than
//!   the outputs made without it;
//! - directories count because cargo cells list them as inputs.
//!
//! Cells also list archives of the artifact store, which keeps an archive only while some
//! lane's reference to it is alive. A cloned cell never asked the store for anything, so
//! `publish` takes references for the snapshot and `provision` for the new lane. Without
//! them a collected archive is a missing input, and its cells relink on every build.
//!
//! This lives here and not in vibeos-build, whose lib.rs is part of the artifact store's
//! identity: adding a module there relinks every cell in every lane.
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, String>;
const SCHEMA: &str = "vibeos-build-seed-v1";
/// 2001-09-09. Older than any build, and not 0, which ninja reads as "missing".
pub(crate) const OLD: Duration = Duration::from_secs(1_000_000_000);
/// Written once a seed has dropped every cargo fingerprint, before it dates a source `OLD`.
/// A tree with such dates and no marker was seeded by a tool that kept them, so cargo there
/// may link old code: the cell cache records nothing from it (cell_cache.rs `record`).
pub(crate) const FORGOTTEN: &str = vibeos_build::trim::REGISTER_DROPPED;
/// Files cells watch by mtime and no ninja edge makes; the build refreshes them by content.
const STAMPS: [&str; 2] = [
    ".cache/vibeos-build/artifact-identity.json",
    ".cache/vibeos-build/artifact-toolchain.json",
];
const ARCHES: [&str; 3] = ["i386", "amd64", "arm64"];
const TARGETS: &str = "sdk/lib/rust/target";
const TOOLCHAIN: &str = ".build-tools/llvm-mingw";

/// The arches `land` publishes: those whose seeded ISO was compared with a cold build's.
/// Each costs disk too, since a snapshot pins old blocks as the live build moves on.
pub const LANDED: [&str; 3] = ["i386", "arm64", "amd64"];

/// Whether `build --arch <arch> --seed` could start here: a snapshot is published for `arch`
/// and its commit is behind HEAD. Ok(commit), or why not. The toolchain is checked by the
/// build itself; this is what a caller can say before it starts one.
pub fn usable(repo: &Path, arch: &str, root: &Path) -> Result<String> {
    let path = root.join(arch).join("seed.json");
    if !path.is_file() {
        return Err(format!("no published {arch} build in {}", root.display()));
    }
    let record: Value =
        serde_json::from_slice(&at(&path, fs::read(&path))?).map_err(|e| format!("{}: {e}", path.display()))?;
    let commit = record["commit"].as_str().ok_or(format!("{} has no commit", path.display()))?;
    git(repo, &["merge-base", "--is-ancestor", commit, "HEAD"])
        .map_err(|_| format!("the published {arch} build's commit {commit} is not an ancestor of HEAD"))?;
    Ok(commit.to_owned())
}

/// Where snapshots live: on the worktrees' filesystem, since only there can they be reflinks.
pub fn root() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("VIBEOS_SEED_DIR").filter(|d| !d.is_empty()) {
        return Ok(dir.into());
    }
    let home = std::env::var_os("HOME").ok_or("HOME is not set; set VIBEOS_SEED_DIR")?;
    Ok(Path::new(&home).join(".local/share/vibeos/seeds"))
}

fn at<T>(path: &Path, r: std::io::Result<T>) -> Result<T> {
    r.map_err(|e| format!("{}: {e}", path.display()))
}

fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git").arg("-C").arg(repo).args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

fn git_line(repo: &Path, args: &[&str]) -> Result<String> {
    Ok(String::from_utf8_lossy(&git(repo, args)?).trim().to_owned())
}

fn git_paths(repo: &Path, args: &[&str]) -> Result<BTreeSet<PathBuf>> {
    Ok(git(repo, args)?
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| PathBuf::from(OsStr::from_bytes(p)))
        .collect())
}

/// The build dir and the cargo target dirs of `arch` that exist under `base`.
fn trees(base: &Path, arch: &str) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let build = PathBuf::from(format!("build-{arch}"));
    if base.join(&build).is_dir() {
        found.push(build);
    }
    let targets = base.join(TARGETS);
    if targets.is_dir() {
        for entry in at(&targets, fs::read_dir(&targets))? {
            let name = at(&targets, entry)?.file_name().to_string_lossy().into_owned();
            if ["body-storage-v1", "cell-link-v1"].iter().any(|k| name.starts_with(&format!("{k}-{arch}-"))) {
                found.push(Path::new(TARGETS).join(name));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Clone each of `trees` from one base to another, a few at a time.
fn clone_trees(from: &Path, to: &Path, trees: &[PathBuf]) -> Result<()> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || -> Result<()> {
        while let Some(tree) = trees.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let dst = to.join(tree);
            let parent = dst.parent().ok_or("a tree has no parent")?;
            at(parent, fs::create_dir_all(parent))?;
            // `always`: falling back to a real copy would write about 15 GiB without a word.
            let out = Command::new("cp").args(["-a", "--reflink=always", "--"]).arg(from.join(tree)).arg(&dst)
                .output().map_err(|e| format!("cp: {e}"))?;
            if !out.status.success() {
                let text = String::from_utf8_lossy(&out.stderr);
                return Err(format!("cannot clone {}: {}", tree.display(), text.lines().next().unwrap_or("cp failed")));
            }
        }
        Ok(())
    };
    std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        jobs.into_iter().try_for_each(|j| j.join().map_err(|_| "a clone thread panicked".to_owned())?)
    })
}

/// Where a seed's time went, for its log line: arm64's took 457 s on 2026-12-23, 340 of them
/// waiting for a lane that was still copying from the last one, and nothing said so.
struct Steps(std::time::Instant, serde_json::Map<String, Value>);
impl Steps {
    fn new() -> Self {
        Self(std::time::Instant::now(), serde_json::Map::new())
    }
    /// The time since the last step was spent on `step`.
    fn did(&mut self, step: &str) {
        self.1.insert(step.into(), json!((self.0.elapsed().as_secs_f64() * 10.0).round() / 10.0));
        self.0 = std::time::Instant::now();
    }
}

fn lock(root: &Path, arch: &str) -> Result<File> {
    at(root, fs::create_dir_all(root))?;
    let path = root.join(format!("{arch}.lock"));
    at(&path, OpenOptions::new().create(true).read(true).append(true).open(&path))
}

/// This worktree's seed lock: `--seed` holds it alone while it copies a build in and redates
/// the sources, `check` and `check-tooling` share it while they run. Waits, and says what for.
pub fn worktree_lock(repo: &Path, shared: bool) -> Result<File> {
    let root = repo.join(".cache/vibeos-build");
    let f = lock(&root, "worktree-seed")?;
    let free = if shared { f.try_lock_shared() } else { f.try_lock() };
    match free {
        Ok(()) => return Ok(f),
        Err(std::fs::TryLockError::WouldBlock) => {}
        Err(std::fs::TryLockError::Error(e)) => return Err(format!("{}: {e}", root.display())),
    }
    println!(
        "[seed] waiting for {} in this worktree to finish",
        if shared { "a `build --seed` that is copying files" } else { "`check` or `check-tooling`, which --seed would disturb," }
    );
    at(&root, if shared { f.lock_shared() } else { f.lock() })?;
    Ok(f)
}

fn toolchain(repo: &Path) -> Result<String> {
    let link = repo.join(TOOLCHAIN);
    Ok(at(&link, fs::canonicalize(&link))?.display().to_string())
}

/// The commit whose tree is exactly what is checked out, or why there is none.
fn clean_commit(repo: &Path) -> Result<String> {
    let tree = vibeos_build::warmth::worktree_tree(repo).map_err(|e| e.to_string())?;
    if tree != git_line(repo, &["rev-parse", "HEAD^{tree}"])? {
        return Err("the worktree has uncommitted changes".into());
    }
    git_line(repo, &["rev-parse", "HEAD"])
}

/// References moved into place per hold of the store's lock, which every lane's build takes.
const REF_BATCH: usize = 256;
/// A lane's references for one arch: consumer and action.
type Shared = BTreeMap<String, String>;
/// In a snapshot: the references its cells need, one a line. A count alone could hide one that is
/// gone behind one too many.
const REFERENCES: &str = "store-refs.json";

/// Refuse a seed whose lane does not hold every reference the snapshot was published with. More
/// than those do no harm. A snapshot from before 2026-12-27 has only their number.
fn all_there(snapshot: &Path, record: &Value, held: &Shared) -> Result<()> {
    let path = snapshot.join(REFERENCES);
    if record["references"] != REFERENCES {
        if json!(held.len()) != record["archives"] {
            return Err(format!("the snapshot has {} store archives, but only {} are still there", record["archives"], held.len()));
        }
        return Ok(());
    }
    let wanted: Shared = serde_json::from_slice(&at(&path, fs::read(&path))?).map_err(|e| format!("{}: {e}", path.display()))?;
    let gone: Vec<&String> = wanted.iter().filter(|(c, a)| held.get(*c) != Some(*a)).map(|(c, _)| c).collect();
    match gone.first() {
        None => Ok(()),
        Some(first) => Err(format!(
            "{} of the snapshot's {} store archives are no longer held for it, the first for {first}: \
             build without --seed; the next landing publishes a new one",
            gone.len(),
            wanted.len()
        )),
    }
}
/// Threads that sync reference files, which is nearly all of the time: 7,257 took 50 s with 8
/// and 21 s with 32, and `Store::bind` 41 ms each (busy host, 2026-12-23).
const REF_WRITERS: usize = 32;

/// Returns once nobody holds the store's lock, so that a wait for its daily collection, which is
/// minutes, is a step of its own: 518's log had it as 233 s of "store references" (2026-12-23).
fn wait_for_store(store: &Path) -> Result<()> {
    if store.join("v1").is_dir() {
        let said = |e: vibeos_build::artifact_store::StoreError| format!("artifact store: {e}");
        drop(vibeos_build::artifact_store::Store::new(store).map_err(said)?.gc_lock().map_err(said)?);
    }
    Ok(())
}

/// Give lane `to` every reference lane `from` holds for its `arch` cells. The store judges
/// a reference by whether the cell's output dir exists under the lane, so a snapshot, laid
/// out like a worktree, can be one.
///
/// `Store::bind`, one reference at a time, takes the store's lock and syncs two files and two
/// directories each: 7,000 of them took 8 minutes of 515's landing beside another lane's build
/// (2026-12-23). Here the files are written and synced before the lock, and moved in by the
/// batch. References are only added or replaced, so a crash leaves too many, never too few.
/// Only the cells whose output dirs `files`, laid out as `to` will be, holds: a publisher leaves
/// some out of its snapshot, and one counted all the same would fail every seed from it.
/// `before_first` runs once, before the first is moved in, and not at all if none has to be.
/// Returns the references `to` now shares: each consumer with its action.
///
/// Not a Store method because artifact_store.rs is part of the artifact identity: a change
/// there rebuilds every cell in every lane.
fn share_archives(
    store: &Path,
    from: &Path,
    to: &Path,
    files: &Path,
    arch: &str,
    before_first: impl FnOnce() -> Result<()>,
) -> Result<Shared> {
    use vibeos_build::artifact_store as st;
    if !store.join("v1").is_dir() {
        return Ok(Shared::new());
    }
    let said = |e: st::StoreError| format!("artifact store: {e}");
    let store = st::Store::new(store).map_err(said)?;
    let (from, to) = (from.display().to_string(), to.display().to_string());
    let cell = format!("/cell-link-v1-{arch}-");
    let (mut bound, mut moves) = (Shared::new(), vec![]);
    for r in store.list_refs(&from).map_err(said)? {
        let field = |k: &str| r[k].as_str().ok_or(format!("a store reference has no {k}"));
        let (consumer, action) = (field("consumer")?, field("action_key")?);
        let alive = |r: &Value| vibeos_build::artifact_runtime::lane_ref_alive(r, None).map_err(|e| e.to_string());
        let mut there = r.clone();
        there["lane"] = json!(files);
        if !consumer.contains(&cell) || !alive(&r)? || !alive(&there)? {
            continue;
        }
        bound.insert(consumer.to_owned(), action.to_owned());
        let path = store.ref_path(&to, consumer).map_err(said)?;
        let mut mine = r.clone();
        mine["lane"] = json!(to);
        if st::exists(&path) && st::read_json(&path).map_err(said)? == mine {
            // Still checked below: an archive that is gone must fail the seed, as `bind` did.
            moves.push((action.to_owned(), None));
        } else {
            moves.push((action.to_owned(), Some((path, mine))));
        }
    }
    let tag = format!("{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    let ready = |path: &Path| path.with_file_name(format!(".{}.{tag}", path.file_name().unwrap().to_string_lossy()));
    let done = (|| {
        let changed: Vec<_> = moves.iter().filter_map(|(_, m)| m.as_ref()).collect();
        std::thread::scope(|s| {
            let jobs: Vec<_> = changed.chunks(changed.len().div_ceil(REF_WRITERS).max(1))
                .map(|part| s.spawn(move || part.iter().try_for_each(|(path, r)| st::write_new(&ready(path), &st::canonical(r)?))))
                .collect();
            jobs.into_iter().try_for_each(|j| j.join().map_err(|_| "a reference writer panicked".to_owned())?.map_err(said))
        })?;
        // All of them once before anything changes: an archive that is gone stops it here.
        let mut whole = BTreeSet::new();
        for batch in moves.chunks(REF_BATCH) {
            let _gc = store.gc_lock().map_err(said)?;
            for (action, _) in batch {
                still_whole(&store, action, &mut whole).map_err(said)?;
            }
        }
        if changed.is_empty() {
            return Ok(bound);
        }
        before_first()?;
        whole.clear();
        for batch in moves.chunks(REF_BATCH) {
            // No collection runs while this is held, and `from`'s references held these
            // archives until now.
            let _gc = store.gc_lock().map_err(said)?;
            for (action, _) in batch {
                still_whole(&store, action, &mut whole).map_err(said)?;
            }
            for (path, _) in batch.iter().filter_map(|(_, m)| m.as_ref()) {
                at(path, fs::rename(ready(path), path))?;
            }
            st::fsync_dir(&store.base.join("refs")).map_err(said)?;
        }
        Ok(bound)
    })();
    if done.is_err() {
        for (path, _) in moves.iter().filter_map(|(_, m)| m.as_ref()) {
            let _ = fs::remove_file(ready(path));
        }
    }
    done
}

/// Remove the references lane `of` holds for `arch` cells that are not in `keep`. Returns how many.
///
/// A snapshot's lane keeps its name from landing to landing, and `share_archives` only adds. One
/// from an earlier snapshot whose output dir is still copied, though the publisher holds no
/// reference for it, was counted by every seed and not by the publisher: 13 such made all
/// lanes refuse 536's i386 snapshot (2026-12-27). They also kept archives nobody needs.
/// `before_first` runs once, before the first goes, and not at all if none has to.
///
/// Not `Store::release_ref`, which locks and syncs for each: this does so per batch. In place of
/// the consumer's lock that takes, the caller holds the seed's lock exclusively, so no lane is
/// seeding from this snapshot and nobody else binds in its name.
fn drop_other_refs(
    store: &Path,
    of: &Path,
    arch: &str,
    keep: &Shared,
    before_first: impl FnOnce() -> Result<()>,
) -> Result<usize> {
    use vibeos_build::artifact_store as st;
    if !store.join("v1").is_dir() {
        return Ok(0);
    }
    let said = |e: st::StoreError| format!("artifact store: {e}");
    let store = st::Store::new(store).map_err(said)?;
    let of = of.display().to_string();
    let cell = format!("/cell-link-v1-{arch}-");
    let mut gone = vec![];
    // Only this lane's own: `list_refs` compares the whole name.
    for r in store.list_refs(&of).map_err(said)? {
        let consumer = r["consumer"]
            .as_str()
            .ok_or("a store reference has no consumer")?;
        if consumer.contains(&cell) && !keep.contains_key(consumer) {
            gone.push(store.ref_path(&of, consumer).map_err(said)?);
        }
    }
    if gone.is_empty() {
        return Ok(0);
    }
    before_first()?;
    for batch in gone.chunks(REF_BATCH) {
        let _gc = store.gc_lock().map_err(said)?;
        for path in batch {
            match fs::remove_file(path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {} // a collection was first
                r => at(path, r)?,
            }
        }
        st::fsync_dir(&store.base.join("refs")).map_err(said)?;
    }
    Ok(gone.len())
}

/// Whether an action and all it depends on are in the store with every output. The caller
/// holds the store's lock.
fn still_whole(
    store: &vibeos_build::artifact_store::Store,
    action: &str,
    whole: &mut BTreeSet<String>,
) -> vibeos_build::artifact_store::StoreResult<()> {
    use vibeos_build::artifact_store as st;
    if !whole.insert(action.to_owned()) {
        return Ok(());
    }
    let manifest = st::read_json(&store.action_path(action)?)?;
    let gone = |what: &str| st::StoreError::new("ArtifactCorrupt", format!("action {action}: {what}"));
    for o in manifest["outputs"].as_array().ok_or_else(|| gone("no outputs"))? {
        let digest = o["sha256"].as_str().ok_or_else(|| gone("an output without a digest"))?;
        if !st::exists(&store.blob(digest)?) {
            return Err(gone(&format!("output {digest} is not in the store")));
        }
    }
    for d in manifest["dependency_actions"].as_array().into_iter().flatten() {
        still_whole(store, d.as_str().ok_or_else(|| gone("a dependency without a key"))?, whole)?;
    }
    Ok(())
}

/// Source files the build's CMake globs recorded that git does not track: a lane seeded from
/// this build lacks them, so its first ninja finds the globs changed and re-runs CMake (120 s).
/// A stray `sdk/tools/__pycache__/*.pyc` in the publishing tree did that to every seeded lane
/// (2026-12-21). Build dirs are left out; they are part of the snapshot.
pub fn untracked_glob_inputs(repo: &Path, arch: &str) -> Result<Vec<String>> {
    let path = repo.join(format!("build-{arch}/CMakeFiles/VerifyGlobs.cmake"));
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(vec![]); // no CONFIGURE_DEPENDS glob was recorded
    };
    let recorded: BTreeSet<&str> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("\"/tmp/vibeos/")?.strip_suffix('"'))
        .filter(|rel| !rel.starts_with("build-"))
        .collect();
    let tracked: BTreeSet<Vec<u8>> = git(repo, &["ls-files", "-z"])?
        .split(|b| *b == 0)
        .map(<[u8]>::to_vec)
        .collect();
    Ok(recorded
        .into_iter()
        .filter(|rel| !tracked.contains(rel.as_bytes()))
        .map(str::to_owned)
        .collect())
}

/// Drop every cargo `.fingerprint` directory under `root` (a published snapshot, or the lane
/// being seeded); returns how many went. Cargo then judges nothing there by date.
///
/// A seeded lane dates each unchanged source to 2001, so any cargo output already there
/// looks newer than its sources, whatever it was built from. Two ways that went wrong:
/// - In the snapshot: a whole-cell cache hit restores a cell without running cargo, so its
///   target dir keeps the build scripts and fingerprints of the last commit that really
///   built it. Seeded lanes linked pcix/secur32 with a build.rs from 12-20 that still
///   embedded rust_varargs_shim (2026-12-21, vibeos-pagein-iosb2, 20261221-110134-p65XfY).
/// - In the lane: after a merge and a seed, cargo called a vibeos-lint built before the
///   merge fresh, and it was published fleet-wide under the merged sources' key, one rule
///   short (2026-12-21, vibeos-upstream-plan, 20261221-174926-so9fzI).
///
/// Without fingerprints cargo rebuilds what it is next asked for, from the lane's sources; a
/// cell cache hit never runs cargo. Cell compiles still come from sccache.
///
/// Under `tools` (the lane's own `.cache`) the compiled units go too: cargo can never use them
/// again, and 15.6G of them stayed in one lane (vibeos-lint, 2026-12-24). The finished tools
/// beside them stay, and so does `incremental/`, which rustc checks by content. A profile a
/// cargo holds keeps its units; `prune --trim` finds them later.
fn drop_cargo_fingerprints(root: &Path, tools: Option<&Path>) -> Result<usize> {
    let mut dropped = 0;
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            // A lane's other tools make and remove scratch directories.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return at(&dir, Err(e)),
        };
        let mut below = vec![];
        let mut profile = false;
        for entry in entries {
            let entry = at(&dir, entry)?;
            // Not through symlinks: they lead out of this tree.
            if !at(&entry.path(), entry.file_type())?.is_dir() || entry.file_name() == ".git" {
                continue;
            }
            use vibeos_build::cell_manifest::cargo_unit::unit_dirs;
            let own = match entry.file_name() == "build" {
                true => unit_dirs(&dir), // cargo 1.100: each unit's is in its own dir
                false => vec![],
            };
            if entry.file_name() == ".fingerprint" || !own.is_empty() {
                let mut prints: Vec<PathBuf> = own
                    .into_iter()
                    .map(|(_, u)| u.join("fingerprint"))
                    .collect();
                if prints.is_empty() {
                    prints.push(entry.path());
                }
                for print in prints.iter().filter(|p| p.exists()) {
                    at(print, fs::remove_dir_all(print))?;
                }
                if tools.is_some_and(|t| dir.starts_with(t)) {
                    drop_units(&dir)?;
                }
                dropped += 1;
                profile = true;
            } else {
                below.push(entry.path());
            }
        }
        // Beside a fingerprint dir is cargo's own output, large and with none inside.
        if !profile {
            todo.append(&mut below);
        }
    }
    Ok(dropped)
}

/// Drop from the snapshot `new` each cell's build-script output that its image was not linked
/// from; returns how many went. A changed profile or cargo gives a cell a new one and leaves
/// the old. Only cargo's records in `repo` tell them apart, and the snapshot has none, so in a
/// seeded lane `scan_dropped_shim_members` could not judge such a cell. Where the records do
/// not name one either, all stay.
fn drop_unlinked_units(repo: &Path, new: &Path, trees: &[PathBuf]) -> Result<usize> {
    use vibeos_build::cell_manifest::cargo_unit::{linked_unit, script_runs, units};
    let names = |dir: &Path| -> Vec<String> {
        let list = fs::read_dir(dir).into_iter().flatten().flatten();
        list.map(|e| e.file_name().to_string_lossy().into_owned()).collect()
    };
    let mut dropped = 0;
    for tree in trees.iter().filter(|t| t.starts_with("sdk/lib/rust/target")) {
        for triple in names(&repo.join(tree)) {
            let release = tree.join(triple).join("release");
            let here = repo.join(&release);
            let mut ran: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for (krate, unit, _) in script_runs(&here) {
                ran.entry(krate).or_default().push(unit);
            }
            ran.retain(|_, u| u.len() > 1);
            if ran.is_empty() {
                continue;
            }
            let prints = at(&here, units(&here))?;
            for (krate, units) in ran {
                let bins: BTreeSet<String> = prints
                    .iter()
                    .filter(|p| p.pkg == krate)
                    .flat_map(|p| names(&p.fingerprint))
                    .filter_map(|f| Some(f.strip_prefix("bin-")?.strip_suffix(".json")?.to_owned()))
                    .collect();
                let images = bins.iter().flat_map(|b| ["exe", "efi", "dll", "sys"].map(|x| (b, here.join(format!("{b}.{x}")))));
                let linked: Vec<Option<String>> = images
                    .filter(|(_, image)| image.is_file())
                    .map(|(bin, image)| {
                        // A restored image was not linked from anything here.
                        let restored = Path::new(&format!("{}.cell-cache", image.display())).exists();
                        if restored { None } else { linked_unit(&here, &krate, bin, &image).ok().flatten() }
                    })
                    .collect();
                if linked.is_empty() || linked.iter().any(|l| l.as_ref().is_none_or(|l| !units.contains(l))) {
                    continue;
                }
                for unit in units.iter().filter(|u| !linked.contains(&Some((*u).clone()))) {
                    let gone = new.join(&release).join("build").join(unit);
                    at(&gone, fs::remove_dir_all(&gone))?;
                    dropped += 1;
                }
            }
        }
    }
    Ok(dropped)
}

/// Remove a cargo profile's compiled units, unless a cargo holds the profile.
fn drop_units(profile: &Path) -> Result<()> {
    let lock = profile.join(".cargo-lock");
    let Ok(held) = File::options().read(true).write(true).open(&lock) else {
        return Ok(());
    };
    if held.try_lock().is_err() {
        return Ok(());
    }
    for units in ["deps", "build"].map(|d| profile.join(d)) {
        if fs::symlink_metadata(&units).is_ok_and(|m| m.is_dir()) {
            at(&units, fs::remove_dir_all(&units))?;
        }
    }
    at(&lock, held.unlock())
}

/// Fingerprints go before any date moves: a seed that stops between the two must not leave
/// 2001 dates beside old fingerprints. A cargo running after this compiles the lane's own
/// sources, which dating does not change. Beside another build (`alone` false) no source is
/// made older, so that build's fingerprints still tell the truth.
fn forget_then_date(repo: &Path, commit: &str, alone: bool, published: Option<u64>) -> Result<(usize, usize, usize)> {
    let mut dropped = 0;
    if alone {
        dropped = drop_cargo_fingerprints(repo, Some(&repo.join(".cache")))?;
        let marker = repo.join(FORGOTTEN);
        at(&marker, fs::create_dir_all(marker.parent().unwrap()))?;
        at(&marker, fs::write(&marker, format!("{commit}\n")))?;
    }
    let (dated, changed) = date_sources(repo, commit, alone, published)?;
    Ok((dropped, dated, changed))
}

/// Publish this worktree's finished `arch` build. The caller holds the build dir's lock.
pub fn publish(repo: &Path, arch: &str, root: &Path, store: &Path) -> Result<Value> {
    let mut steps = Steps::new();
    let commit = clean_commit(repo)?;
    let stamp = repo.join(format!("build-{arch}")).join(vibeos_build::provenance::STAMP_NAME);
    let built: Value = serde_json::from_slice(&at(&stamp, fs::read(&stamp))?).map_err(|e| format!("{}: {e}", stamp.display()))?;
    if built["head_sha"] != json!(commit) {
        return Err(format!("build-{arch} was built at {}, not at {commit}", built["head_sha"]));
    }
    let held = lock(root, arch)?;
    steps.did("check the tree");
    at(root, held.lock())?;
    steps.did("wait for lanes copying the last seed");
    let (live, new, old) = (root.join(arch), root.join(format!("{arch}.new")), root.join(format!("{arch}.old")));
    for left in [&new, &old] {
        if left.exists() {
            at(left, fs::remove_dir_all(left))?;
        }
    }
    let trees = trees(repo, arch)?;
    clone_trees(repo, &new, &trees)?;
    steps.did("copy");
    let units_dropped = drop_unlinked_units(repo, &new, &trees)?;
    let fingerprints_dropped = drop_cargo_fingerprints(&new, None)?;
    let stamps: Vec<PathBuf> = STAMPS.iter().map(PathBuf::from).collect();
    clone_trees(repo, &new, &stamps)?;
    if clean_commit(repo)? != commit {
        return Err("the worktree moved while its build was being published".into());
    }
    // The references go by the live snapshot's path, so moving them in takes them from the
    // snapshot still there. Withdraw it first: stopped half way, a lane then finds no
    // snapshot, not one whose archives a collection may take.
    let current = live.join("seed.json");
    let withdraw = || if current.exists() { at(&current, fs::remove_file(&current)) } else { Ok(()) };
    steps.did("drop fingerprints");
    wait_for_store(store)?;
    steps.did("wait for the store's lock");
    let shared = share_archives(store, repo, &live, &new, arch, withdraw)?;
    steps.did("store references");
    // Withdraws the snapshot too: if nothing was new above, it still stands.
    let refs_dropped = drop_other_refs(store, &live, arch, &shared, withdraw)?;
    steps.did("drop old references");
    let mut record = json!({
        "schema": SCHEMA, "arch": arch, "commit": commit, "toolchain": toolchain(repo)?,
        "worktree": repo, "trees": trees, "archives": shared.len(), "references": REFERENCES, "old_references_dropped": refs_dropped,
        "livecd_sha256": built["boot_media_sha"],
        "untracked_glob_inputs": untracked_glob_inputs(repo, arch)?,
        "fingerprint_dirs_dropped": fingerprints_dropped,
        "unlinked_units_dropped": units_dropped,
        "published": SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
    });
    let path = new.join(REFERENCES);
    at(&path, fs::write(&path, json!(shared).to_string()))?;
    let path = new.join("seed.json");
    at(&path, fs::write(&path, format!("{record}\n")))?;
    if live.exists() {
        at(&live, fs::rename(&live, &old))?;
    }
    at(&new, fs::rename(&new, &live))?;
    if old.exists() {
        at(&old, fs::remove_dir_all(&old))?;
    }
    steps.did("swap in and delete the old one");
    record["seconds"] = Value::Object(steps.1);
    Ok(record)
}

/// `publish` for a commit that has just landed, as `land`'s stage. The landing is done, so
/// this can only warn. `gated`: this landing built the tree. One that skipped its gate
/// (docs only) has no build of its commit, and the last snapshot still serves every lane.
pub fn publish_landed(repo: &Path, arch: &str, gated: bool, root: &Path, store: &Path) -> crate::cli_run::Stage {
    let clock = std::time::Instant::now();
    let build = repo.join(format!("build-{arch}"));
    let got = match crate::cli_build_door::acquire_build_dir(&build, 600.0, json!({"arch": arch, "reader": "seed snapshot"})) {
        Ok(Some(_lock)) => publish(repo, arch, root, store),
        Ok(None) => Err(format!("build-{arch} stayed locked")),
        Err(e) => Err(e.to_string()),
    };
    let (status, detail) = match got {
        Ok(r) if r["untracked_glob_inputs"].as_array().is_some_and(|u| !u.is_empty()) => {
            let u = r["untracked_glob_inputs"].as_array().unwrap();
            let names: Vec<&str> = u.iter().filter_map(Value::as_str).take(4).collect();
            (
                "warn",
                format!(
                    "published {}, but its CMake globs list {} file(s) git does not track ({}{}), so every \
                     lane seeded from it re-runs CMake (about 2 min): delete them from this tree",
                    r["commit"],
                    u.len(),
                    names.join(", "),
                    if u.len() > 4 { ", ..." } else { "" }
                ),
            )
        }
        Ok(r) => (
            "ok",
            format!(
                "published {} for build --seed; {} old store references removed; seconds: {}",
                r["commit"], r["old_references_dropped"], r["seconds"]
            ),
        ),
        Err(e) if !gated => ("skip", format!("no gate, so the last snapshot stays: {e}")),
        Err(e) => ("warn", format!("landed, but new worktrees still get the last snapshot: {e}")),
    };
    let mut stage = crate::cli_run::Stage::new(&format!("seed:{arch}"), status, detail);
    stage.seconds = clock.elapsed().as_secs_f64();
    stage
}

/// Present while a seed of `arch` is being copied in, so left behind by one that was stopped.
fn partial(repo: &Path, arch: &str) -> PathBuf {
    repo.join(format!(".cache/vibeos-build/seed-partial-{arch}"))
}

/// Remove what a stopped `--seed` left: half a build, which the next seed refused to replace and
/// a plain build would have taken for its own. All of this arch's trees are the seed's, since
/// it starts only where there are none. Returns how many went.
fn discard_partial(repo: &Path, arch: &str) -> Result<usize> {
    let mark = partial(repo, arch);
    if !mark.is_file() {
        return Ok(0);
    }
    let left = trees(repo, arch)?;
    for tree in &left {
        let path = repo.join(tree);
        at(&path, fs::remove_dir_all(&path))?;
    }
    at(&mark, fs::remove_file(&mark))?;
    Ok(left.len())
}

/// `discard_partial` for any build, seeded or not. One still copying holds the worktree's lock
/// and is waited for; its mark is gone by then.
pub fn discard_interrupted(repo: &Path, arch: &str) -> Result<usize> {
    if !partial(repo, arch).is_file() {
        return Ok(0);
    }
    let _tree = worktree_lock(repo, false)?;
    discard_partial(repo, arch)
}

/// The stable rustc that built `have`, if none of it is by the one `rust-toolchain.toml` names
/// now: this worktree can never use that output again, so `--seed` may replace it. Cargo writes
/// the compiler into every target dir. Nightly ones (i386 kernel cells) have a pin of their own
/// and say nothing. None as well where nothing says so: then the build is left alone.
fn other_channel(repo: &Path, have: &[PathBuf]) -> Option<String> {
    let text = fs::read_to_string(repo.join("rust-toolchain.toml")).ok()?;
    let now = vibeos_build::toolchain_pin::parse_channel(&text)?;
    let mut old = BTreeSet::new();
    for tree in have {
        let Ok(info) = fs::read_to_string(repo.join(tree).join(".rustc_info.json")) else {
            continue;
        };
        for word in info.split("rustc ").skip(1).filter_map(|t| t.split_once(" (")).map(|(w, _)| w) {
            if word.starts_with(|c: char| c.is_ascii_digit()) && !word.contains('-') {
                old.insert(word.to_owned());
            }
        }
    }
    (!old.is_empty() && !old.contains(now)).then(|| old.into_iter().collect::<Vec<_>>().join(", "))
}

/// Start this worktree's `arch` build from the published one. The caller holds the build
/// dir's lock. Every refusal comes before anything is written. Headers-only output, of any
/// arch, is discarded first: `check` makes it in a worktree that has built nothing, and it
/// would both block the seed and, read as another build, keep the sources' new dates and so
/// rebuild everything. `check` makes it again. So are builds by another stable rustc than the one
/// pinned now (`other_channel`), of every arch: beside one of them no source could be dated old,
/// and the seed would build again all that the merge touched. Any other build is refused.
pub fn provision(repo: &Path, arch: &str, root: &Path, store: &Path) -> Result<Value> {
    provision_then(repo, arch, root, store, &hold_build, || ())
}

fn hold_build(dir: &Path) -> Result<Option<File>> {
    crate::cli_build_door::acquire_build_dir(dir, 0.0, json!({"arch": "seed"})).map_err(|e| e.to_string())
}

/// `released` runs once the snapshot is no longer locked: a test publishes the next one there.
/// `hold` locks another arch's build dir, or gives None while a build runs there.
fn provision_then(
    repo: &Path,
    arch: &str,
    root: &Path,
    store: &Path,
    hold: &dyn Fn(&Path) -> Result<Option<File>>,
    released: impl FnOnce(),
) -> Result<Value> {
    let mut steps = Steps::new();
    let _tree = worktree_lock(repo, false)?;
    discard_partial(repo, arch)?;
    let light: Vec<&str> = ARCHES.into_iter().filter(|a| headers_only(repo, a)).collect();
    let have = if light.contains(&arch) { vec![] } else { trees(repo, arch)? };
    let mut old = BTreeMap::new();
    for a in ARCHES.into_iter().filter(|a| !light.contains(a)) {
        let there = trees(repo, a)?;
        if let Some(rustc) = other_channel(repo, &there) {
            old.insert(a, (rustc, there));
        }
    }
    if let Some(have) = have.first().filter(|_| !old.contains_key(arch)) {
        return Err(format!(
            "{} already exists; --seed only starts a build that is not there. To start over: \
             rm -rf build-{arch} {TARGETS}/{{body-storage,cell-link}}-v1-{arch}-*",
            have.display()
        ));
    }
    if let Some((rustc, _)) = old.get("i386").filter(|_| arch != "i386") {
        return Err(format!(
            "build-i386 is by rustc {rustc}, which rust-toolchain.toml no longer names, and goes with this seed: \
             seed i386 first (./vibeos-cli build --arch i386 --seed)"
        ));
    }
    let mut builds = Vec::new();
    for a in old.keys().filter(|a| **a != arch) {
        builds.push(hold(&repo.join(format!("build-{a}")))?.ok_or(format!(
            "a build is running in build-{a}, whose output is by a rustc this tree no longer uses and goes with this seed: try again after it"
        ))?);
    }
    let held = lock(root, arch)?;
    steps.did("prepare");
    at(root, held.lock_shared())?;
    steps.did("wait for the seed being published");
    let seed = root.join(arch);
    let path = seed.join("seed.json");
    if !path.is_file() {
        return Err(format!("no published {arch} build in {}", root.display()));
    }
    let record: Value = serde_json::from_slice(&at(&path, fs::read(&path))?).map_err(|e| format!("{}: {e}", path.display()))?;
    if record["schema"] != SCHEMA || record["arch"] != arch {
        return Err(format!("{} is not a {SCHEMA} snapshot of {arch}", path.display()));
    }
    let text = |k: &str| record[k].as_str().ok_or(format!("{} has no {k}", path.display()));
    let (commit, source) = (text("commit")?, text("worktree")?);
    git(repo, &["merge-base", "--is-ancestor", commit, "HEAD"])
        .map_err(|_| format!("the published build's commit {commit} is not an ancestor of HEAD"))?;
    // A new worktree has no link until a build's first stage makes it, and this runs before that.
    let env = std::env::vars().collect();
    vibeos_build::cli_canon::ensure_toolchain(repo, &env).map_err(|e| e.to_string())?;
    if toolchain(repo)? != text("toolchain")? {
        return Err(format!("the published build used the toolchain {}", text("toolchain")?));
    }
    let published: Vec<PathBuf> = serde_json::from_value(record["trees"].clone()).map_err(|e| e.to_string())?;
    for a in &light {
        for tree in trees(repo, a)? {
            let path = repo.join(tree);
            at(&path, fs::remove_dir_all(&path))?;
        }
    }
    for (a, (rustc, gone)) in &old {
        println!("[seed] removing this worktree's {a} build: it is by rustc {rustc}, and rust-toolchain.toml names another");
        for tree in gone {
            let path = repo.join(tree);
            at(&path, fs::remove_dir_all(&path))?;
        }
    }
    if !old.is_empty() {
        steps.did("remove the old builds");
    }
    let alone = !others(repo)?;
    let trees = published;
    let mark = partial(repo, arch);
    at(&mark, fs::write(&mark, commit))?;
    let made = (|| {
        clone_trees(&seed, repo, &trees)?;
        steps.did("copy");
        // That build's receipt: nothing has been built here yet.
        let stamp = repo.join(format!("build-{arch}")).join(vibeos_build::provenance::STAMP_NAME);
        at(&stamp, fs::remove_file(&stamp))?;
        let mut moved = 0;
        for tree in &trees {
            moved += repoint(&repo.join(tree), source, &repo.display().to_string())?;
        }
        for stamp in STAMPS {
            let (from, to) = (seed.join(stamp), repo.join(stamp));
            // Another arch's build may have seen other content here, so only its own
            // refresh may touch the date.
            if from.is_file() && (alone || !to.exists()) {
                if to.exists() {
                    at(&to, fs::remove_file(&to))?;
                }
                clone_trees(&seed, repo, &[stamp.into()])?;
            }
        }
        steps.did("name this worktree");
        wait_for_store(store)?;
        steps.did("wait for the store's lock");
        let shared = share_archives(store, &seed, repo, repo, arch, || Ok(()))?;
        all_there(&seed, &record, &shared)?;
        let archives = shared.len();
        steps.did("store references");
        // From here only this worktree is read: its files are its own, its references hold its
        // archives, and `commit` was read above. A landing waits for this to publish the next.
        drop(held);
        released();
        let (fingerprints, dated, changed) = forget_then_date(repo, commit, alone, record["published"].as_u64())?;
        steps.did("date the sources");
        Ok(json!({"seconds": steps.1, "fingerprint_dirs_dropped": fingerprints, "commit": commit, "trees": trees.len(), "archives": archives, "repointed": moved, "unchanged": dated, "changed": changed, "headers_only_discarded": light}))
    })();
    if made.is_err() {
        // If this fails too, the mark stays, and the next build tries again.
        let _ = discard_partial(repo, arch);
    } else {
        at(&mark, fs::remove_file(&mark))?;
    }
    made
}

fn headers_only(repo: &Path, arch: &str) -> bool {
    repo.join(format!("build-{arch}")).join(vibeos_build::cli_build_entry::HEADERS_ONLY_MARK).is_file()
}

/// Does this worktree hold build outputs of any arch?
fn others(repo: &Path) -> Result<bool> {
    for arch in ARCHES {
        if !trees(repo, arch)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Rewrite the publisher's worktree path to this one in the records that name inputs. Cells
/// list files the artifact store reported from outside the /tmp/vibeos mount, by real path:
/// left alone, this worktree's cells would watch the publisher's sources and miss its own.
fn repoint(dir: &Path, from: &str, to: &str) -> Result<usize> {
    let (from, to) = (format!("{from}/"), format!("{to}/"));
    let mut moved = 0;
    for entry in at(dir, fs::read_dir(dir))? {
        let entry = at(dir, entry)?;
        let path = entry.path();
        let kind = at(&path, entry.file_type())?;
        if kind.is_dir() {
            moved += repoint(&path, from.trim_end_matches('/'), to.trim_end_matches('/'))?;
        } else if kind.is_file()
            && (path.file_name() == Some(OsStr::new("output"))
                || matches!(path.extension().and_then(OsStr::to_str), Some("d" | "json")))
        {
            let bytes = at(&path, fs::read(&path))?;
            let Ok(text) = std::str::from_utf8(&bytes) else { continue };
            if text.contains(&from) {
                let when = at(&path, fs::metadata(&path).and_then(|m| m.modified()))?;
                let new = text.replace(&from, &to);
                at(&path, fs::write(&path, &new))?;
                set_mtime(&path, when)?;
                carry_link_proof(&path, &bytes, new.as_bytes())?;
                moved += 1;
            }
        }
    }
    Ok(moved)
}

/// A `.vibeos-link` proof (vibeos-build's depfile.rs) names its PE's depfile by hash, so a
/// repointed depfile voids it and the smoke calls a correct PE stale. Give the proof the new
/// hash, but only if it held for the old bytes: a proof that was already void stays void.
fn carry_link_proof(depfile: &Path, old: &[u8], new: &[u8]) -> Result<()> {
    use sha2::{Digest, Sha256};
    let name = depfile.to_string_lossy();
    let Some(pe) = name.strip_suffix(".cargo.d").or_else(|| name.strip_suffix(".d")) else { return Ok(()) };
    let path = PathBuf::from(format!("{pe}.vibeos-link"));
    let raw = match fs::read(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        r => at(&path, r)?,
    };
    let mut proof: Value = serde_json::from_slice(&raw).map_err(|e| format!("{}: {e}", path.display()))?;
    if proof["depfile_sha256"] != format!("{:x}", Sha256::digest(old)) {
        return Ok(());
    }
    proof["depfile_sha256"] = format!("{:x}", Sha256::digest(new)).into();
    let when = at(&path, fs::metadata(&path).and_then(|m| m.modified()))?;
    at(&path, fs::write(&path, proof.to_string()))?;
    set_mtime(&path, when)
}

/// Set a path's own mtime; of a symlink, the link's.
fn set_mtime(path: &Path, when: SystemTime) -> Result<()> {
    let since = when.duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|e| e.to_string())?;
    let times = [
        libc::timespec { tv_sec: 0, tv_nsec: libc::UTIME_OMIT },
        libc::timespec { tv_sec: since.as_secs() as libc::time_t, tv_nsec: since.subsec_nanos() as libc::c_long },
    ];
    // SAFETY: `c` and `times` outlive the call, which reads one path and two timespecs.
    let rc = unsafe { libc::utimensat(libc::AT_FDCWD, c.as_ptr(), times.as_ptr(), libc::AT_SYMLINK_NOFOLLOW) };
    at(path, if rc == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) })
}

/// Sources of programs that a seed doesn't hold: FEX and its ladder programs (build-fex-*), the
/// kmtest sweep, ucrtdiff's case list. What was built from them here may be of any age, so they
/// never get the old date. With it, the ladder graded a spawn64.exe from before its source's last
/// change (20261226-220939-AXMjj5), and ninja would have kept an outdated FEX the same way.
const NOT_IN_A_SEED: [&str; 5] = [
    "vendor/fex/",
    "tools/fex/",
    "sdk/include/reactos/wowx64/",
    "tools/payloads/kmtest/",
    "tools/vibeos-codegen/src/ucrt_cases/",
];

/// Date the sources against `commit`. `alone`: no other build here. With one, a file may
/// have changed back to the seed's content after that build read it, so nothing is made
/// older; leaving a newer date only costs a rebuild. Nor is a changed source made newer then if
/// its date is already past `published`, when the seed was finished: it is newer than everything
/// the seed holds, and a new date made the other arch's finished media stale (2026-12-28).
/// Returns (dated old, changed).
fn date_sources(repo: &Path, commit: &str, alone: bool, published: Option<u64>) -> Result<(usize, usize)> {
    let mut changed = git_paths(repo, &["diff", "--name-only", "--no-renames", "--no-ext-diff", "--no-textconv", "-z", commit, "--"])?;
    changed.extend(git_paths(repo, &["ls-files", "--others", "--exclude-standard", "-z"])?);
    let above = |p: &Path| p.ancestors().skip(1).map(Path::to_path_buf).collect::<Vec<_>>();
    let hot: BTreeSet<PathBuf> = changed.iter().flat_map(|p| above(p)).collect();
    let now = SystemTime::now();
    // `published` is in whole seconds, so one more is past it.
    let new_enough = published.filter(|_| !alone).map(|p| UNIX_EPOCH + Duration::from_secs(p + 1));
    for p in changed.iter().chain(&hot) {
        let path = repo.join(p);
        // A deleted file, or a directory that went with it, has no date to set.
        let Ok(meta) = path.symlink_metadata() else { continue };
        if new_enough.is_some_and(|t| meta.modified().is_ok_and(|m| m >= t && m <= now)) {
            continue;
        }
        set_mtime(&path, now)?;
    }
    let mut dated = 0;
    if alone {
        let tracked = git_paths(repo, &["ls-files", "-z"])?;
        let dirs: BTreeSet<PathBuf> = tracked.iter().flat_map(|p| above(p)).collect();
        for p in tracked.difference(&changed).chain(dirs.difference(&hot)) {
            if NOT_IN_A_SEED.iter().any(|dir| p.starts_with(dir)) {
                // An earlier seed may have dated it: it then counts as changed, once.
                let path = repo.join(p);
                let date =
                    std::os::unix::fs::MetadataExt::mtime(&at(&path, path.symlink_metadata())?);
                if date == OLD.as_secs() as i64 {
                    set_mtime(&path, now)?;
                }
                continue;
            }
            set_mtime(&repo.join(p), UNIX_EPOCH + OLD)?;
            dated += 1;
        }
    }
    // Every date moved, so let git learn them once and not at each later `git status`. It
    // exits 1 when a file is modified, which is fine here.
    let _ = Command::new("git").arg("-C").arg(repo).args(["update-index", "-q", "--refresh"]).output();
    Ok((dated, changed.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, path: &str, text: &str) {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    fn mtime(p: &Path) -> Duration {
        fs::metadata(p).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap()
    }
    fn run(repo: &Path, args: &[&str]) {
        let id = ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"];
        git(repo, &[&id[..], args].concat()).unwrap();
    }
    #[test]
    fn a_seed_and_check_tooling_wait_for_each_other() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().to_path_buf();
        let (one, two) = (worktree_lock(&repo, true).unwrap(), worktree_lock(&repo, true).unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        let seed = std::thread::spawn(move || {
            let held = worktree_lock(&repo, false).unwrap();
            tx.send(()).unwrap();
            held.unlock().unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err(), "the seed must wait for both readers");
        one.unlock().unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err(), "one reader is left");
        two.unlock().unwrap();
        rx.recv().unwrap();
        seed.join().unwrap();
    }
    /// A repo, its i386 build at HEAD, and a second worktree of the same commit. On this
    /// checkout's filesystem: /tmp may not be able to reflink.
    fn lanes() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.cache");
        fs::create_dir_all(&base).unwrap();
        let tmp = tempfile::tempdir_in(base.canonicalize().unwrap()).unwrap();
        let (a, b, seeds) = (tmp.path().join("lane"), tmp.path().join("lane-b"), tmp.path().join("seeds"));
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(tmp.path().join("llvm-mingw-1")).unwrap();
        run(&a, &["init", "-q"]);
        write(&a, ".gitignore", "build-*/\n.cache/\ntarget/\n.build-tools\n");
        for f in ["src/a.c", "src/sub/b.c", "lib/c.c", "lib/gone.c"] {
            write(&a, f, f);
        }
        run(&a, &["add", "-A"]);
        run(&a, &["commit", "-qm", "one"]);
        run(&a, &["worktree", "add", "-q", "--detach", b.to_str().unwrap()]);
        for w in [&a, &b] {
            fs::create_dir_all(w.join(".build-tools")).unwrap();
            std::os::unix::fs::symlink(tmp.path().join("llvm-mingw-1"), w.join(TOOLCHAIN)).unwrap();
        }
        let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        write(&a, "build-i386/.vibeos-build-stamp.json", &json!({"head_sha": head}).to_string());
        write(&a, "build-i386/a.o", "object");
        write(&a, "build-i386/x.d", &format!("x: {0}/src {0}-b/src /tmp/vibeos/src\n", a.display()));
        write(&a, "sdk/lib/rust/target/cell-link-v1-i386-0/out", "i386");
        write(&a, "sdk/lib/rust/target/cell-link-v1-amd64-0/out", "amd64");
        for s in STAMPS {
            write(&a, s, "{}");
        }
        (tmp, a, b, seeds)
    }

    #[test]
    fn the_snapshot_keeps_no_cargo_fingerprint_and_the_publisher_keeps_its_own() {
        let (_tmp, a, _b, seeds) = lanes();
        let cell = "sdk/lib/rust/target/cell-link-v1-i386-0";
        for f in [
            "release/.fingerprint/pcix-cargo-1/run-build-script-build",
            "release/build/pcix-cargo-1/build-script-build",
            "i686-pc-windows-gnu/release/.fingerprint/pcix-cargo-2/lib-pcix",
            "i686-pc-windows-gnu/release/deps/libpcix.rlib",
        ] {
            write(&a, &format!("{cell}/{f}"), "old");
        }
        let record = publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(record["fingerprint_dirs_dropped"], 2);
        let snap = seeds.join("i386").join(cell);
        assert!(!snap.join("release/.fingerprint").exists());
        assert!(!snap.join("i686-pc-windows-gnu/release/.fingerprint").exists());
        assert!(snap.join("release/build/pcix-cargo-1/build-script-build").is_file());
        assert!(snap.join("i686-pc-windows-gnu/release/deps/libpcix.rlib").is_file());
        assert!(
            a.join(cell).join("release/.fingerprint/pcix-cargo-1/run-build-script-build").is_file(),
            "the publishing tree is not touched"
        );
    }

    #[test]
    fn untracked_files_in_the_recorded_globs_are_named() {
        let (_tmp, a, _b, _seeds) = lanes();
        assert!(untracked_glob_inputs(&a, "i386").unwrap().is_empty(), "no globs recorded");
        write(&a, "src/__pycache__/x.cpython-310.pyc", "stray");
        write(
            &a,
            "build-i386/CMakeFiles/VerifyGlobs.cmake",
            "file(GLOB_RECURSE NEW_GLOB LIST_DIRECTORIES false \"/tmp/vibeos/src/*\")\nset(OLD_GLOB\n  \
             \"/tmp/vibeos/src/__pycache__/x.cpython-310.pyc\"\n  \"/tmp/vibeos/src/a.c\"\n  \
             \"/tmp/vibeos/build-i386/gen.h\"\n  )\n",
        );
        assert_eq!(untracked_glob_inputs(&a, "i386").unwrap(), ["src/__pycache__/x.cpython-310.pyc"]);
    }

    #[test]
    fn usable_says_why_a_seed_cannot_start_before_any_build_runs() {
        let (_tmp, a, b, seeds) = lanes();
        let none = usable(&b, "i386", &seeds).unwrap_err();
        assert!(none.contains("no published i386 build"), "{none}");
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(usable(&b, "i386", &seeds).unwrap(), head);
        // A lane behind the published commit cannot seed from it.
        run(&a, &["commit", "-q", "--allow-empty", "-m", "two"]);
        let ahead = seeds.join("i386/seed.json");
        let mut record: Value = serde_json::from_slice(&fs::read(&ahead).unwrap()).unwrap();
        record["commit"] = json!(git_line(&a, &["rev-parse", "HEAD"]).unwrap());
        fs::write(&ahead, record.to_string()).unwrap();
        let behind = usable(&b, "i386", &seeds).unwrap_err();
        assert!(behind.contains("is not an ancestor of HEAD"), "{behind}");
    }

    #[test]
    fn a_seed_published_while_a_lane_dates_its_sources_changes_nothing_in_the_lane() {
        // What a lane has after its seed: every output and source, with its date.
        fn found(b: &Path) -> Vec<(PathBuf, Vec<u8>, Duration)> {
            let (mut out, mut dirs) = (vec![], vec![b.to_owned()]);
            while let Some(d) = dirs.pop() {
                for e in fs::read_dir(&d).unwrap().flatten() {
                    let (p, kind) = (e.path(), e.file_type().unwrap());
                    if kind.is_dir() {
                        dirs.push(p);
                    } else if kind.is_file() && !p.starts_with(b.join(".cache")) && !p.ends_with(".git") {
                        out.push((p.strip_prefix(b).unwrap().to_owned(), fs::read(&p).unwrap(), mtime(&p)));
                    }
                }
            }
            out.sort();
            out
        }
        let lane = |next_seed: bool| {
            let (_tmp, a, b, seeds) = lanes();
            let store = seeds.join("store");
            let output = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
            for built in ["build-i386/a.o", "build-i386/x.d", "sdk/lib/rust/target/cell-link-v1-i386-0/out"] {
                set_mtime(&a.join(built), output).unwrap();
            }
            let first = publish(&a, "i386", &seeds, &store).unwrap();
            let mut ran = false;
            let got = provision_then(&b, "i386", &seeds, &store, &hold_build, || {
                ran = true;
                // Not `publish` alone: it would wait here for ever if the lane still held it. More
                // than one try: what another test starts holds every open lock until its exec.
                // Waiting hides no error: this runs inside the lane's own call, so a lane that
                // still holds the lock cannot let go of it meanwhile.
                let mut end = test_budget::fixed(Duration::from_secs(10));
                while lock(&seeds, "i386").unwrap().try_lock().is_err() {
                    end.check(|| "the lane still holds the seed".into());
                    std::thread::sleep(Duration::from_millis(5));
                }
                if !next_seed {
                    return;
                }
                write(&a, "src/a.c", "two");
                write(&a, "build-i386/a.o", "object two");
                run(&a, &["commit", "-qam", "two"]);
                let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
                write(&a, "build-i386/.vibeos-build-stamp.json", &json!({"head_sha": head}).to_string());
                assert_ne!(publish(&a, "i386", &seeds, &store).unwrap()["commit"], first["commit"]);
                assert_eq!(fs::read_to_string(seeds.join("i386/build-i386/a.o")).unwrap(), "object two");
            })
            .unwrap();
            assert!(ran && got["commit"] == first["commit"], "{got}");
            assert_eq!(mtime(&b.join("src/a.c")), OLD, "dated by the seed it copied, not by the next one");
            let place = b.display().to_string();
            found(&b).into_iter()
                .map(|(p, text, when)| (p, String::from_utf8_lossy(&text).replace(&place, "LANE"), when))
                .collect::<Vec<_>>()
        };
        let (quiet, raced) = (lane(false), lane(true));
        assert!(quiet.iter().any(|(p, text, _)| p.ends_with("build-i386/a.o") && text == "object"));
        assert_eq!(quiet, raced);
    }

    #[test]
    fn a_seeded_lane_sees_its_own_changes_and_nothing_else_as_new() {
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        // Changed BEFORE the seed was built, by date: content has to decide, not the date.
        write(&b, "src/sub/b.c", "edited");
        set_mtime(&b.join("src/sub/b.c"), UNIX_EPOCH + Duration::from_secs(1_100_000_000)).unwrap();
        fs::remove_file(b.join("lib/gone.c")).unwrap();
        write(&b, "new/n.c", "untracked");
        let got = provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(got["changed"], 3, "edited, deleted, untracked: {got}");
        assert!(got["seconds"]["date the sources"].is_number(), "{got}");
        let object = mtime(&b.join("build-i386/a.o"));
        assert_eq!(object, mtime(&a.join("build-i386/a.o")), "outputs keep their dates");
        for new in ["src/sub/b.c", "src/sub", "src", "lib", "new/n.c", "new"] {
            assert!(mtime(&b.join(new)) > object, "{new} must look newer than the outputs");
        }
        for old in ["src/a.c", "lib/c.c", ".gitignore"] {
            assert_eq!(mtime(&b.join(old)), OLD, "{old} is the seed's");
        }
        assert!(!b.join("build-i386/.vibeos-build-stamp.json").exists(), "nothing was built here yet");
        assert!(!b.join("sdk/lib/rust/target/cell-link-v1-amd64-0").exists(), "one arch at a time");
        assert_eq!(git_line(&b, &["status", "--short", "lib/c.c"]).unwrap(), "");
    }

    #[test]
    fn a_worktree_nothing_was_built_in_gets_its_toolchain_link() {
        // `git worktree add` and then `build --seed`: the first real use, refused for this link.
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        fs::remove_dir_all(b.join(".build-tools")).unwrap();
        provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(toolchain(&b).unwrap(), toolchain(&a).unwrap());
    }

    #[test]
    fn a_landing_publishes_what_it_built_and_never_fails_for_it() {
        let (_tmp, a, b, seeds) = lanes();
        let land = |gated| publish_landed(&a, "i386", gated, &seeds, &seeds.join("store"));
        let seeded = || git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        let first = seeded();
        let ok = land(true);
        assert!(ok.status == "ok" && ok.detail.contains("\"wait for lanes copying the last seed\":"), "{}", ok.detail);
        // A docs-only landing: the commit moved and nothing was built at it.
        run(&a, &["commit", "-q", "--allow-empty", "-m", "docs"]);
        assert_eq!(land(false).status, "skip");
        let missed = land(true);
        assert_eq!(missed.status, "warn", "{}", missed.detail);
        assert!(missed.detail.contains("was built at"), "{}", missed.detail);
        let got = provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(got["commit"], first, "the last good snapshot is still there");
    }

    #[test]
    fn records_name_this_worktree_and_not_one_whose_path_merely_starts_the_same() {
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        let before = mtime(&a.join("build-i386/x.d"));
        assert_eq!(provision(&b, "i386", &seeds, &seeds.join("store")).unwrap()["repointed"], 1);
        let want = format!("x: {0}/src {0}/src /tmp/vibeos/src\n", b.display());
        assert_eq!(fs::read_to_string(b.join("build-i386/x.d")).unwrap(), want);
        assert_eq!(mtime(&b.join("build-i386/x.d")), before);
    }

    #[test]
    fn a_link_proof_follows_its_repointed_depfile_unless_it_was_already_void() {
        use sha2::{Digest, Sha256};
        let (_tmp, a, b, seeds) = lanes();
        let sha = |p: &Path| format!("{:x}", Sha256::digest(fs::read(p).unwrap()));
        for (pe, dep) in [("good.exe", "good.exe.d"), ("tlb", "tlb.cargo.d"), ("void.exe", "void.exe.d")] {
            write(&a, &format!("build-i386/{dep}"), &format!("{pe}: {}/src\n", a.display()));
            let held = if pe == "void.exe" { "0".repeat(64) } else { sha(&a.join("build-i386").join(dep)) };
            let proof = json!({"candidate_ns": 1_766_000_000_123_456_789u64, "pe_sha256": "ab", "depfile_sha256": held});
            write(&a, &format!("build-i386/{pe}.vibeos-link"), &proof.to_string());
        }
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        for (pe, dep) in [("good.exe", "good.exe.d"), ("tlb", "tlb.cargo.d")] {
            let at = format!("build-i386/{pe}.vibeos-link");
            let proof: Value = serde_json::from_slice(&fs::read(b.join(&at)).unwrap()).unwrap();
            assert_ne!(sha(&a.join("build-i386").join(dep)), sha(&b.join("build-i386").join(dep)), "{dep} was repointed");
            assert_eq!(proof["depfile_sha256"], sha(&b.join("build-i386").join(dep)), "{pe}");
            assert_eq!(proof["candidate_ns"].to_string(), "1766000000123456789");
            assert_eq!(mtime(&b.join(&at)), mtime(&a.join(&at)), "the proof's date bounds what it covers");
        }
        let void = "build-i386/void.exe.vibeos-link";
        assert_eq!(fs::read(b.join(void)).unwrap(), fs::read(a.join(void)).unwrap());
    }

    #[test]
    fn a_seed_holds_only_the_build_script_output_its_image_was_linked_from() {
        let (_tmp, a, _b, seeds) = lanes();
        let release = "sdk/lib/rust/target/cell-link-v1-i386-0/i686-pc-windows-gnu/release";
        // Runs 1 and 2 of `krate`'s build script; its image is the one linked from run 2.
        let cell = |krate: &str| {
            let at = |rest: String| format!("{release}/{rest}");
            for n in [1u64, 2] {
                let (run, link) = (format!("{krate}-cargo-{n:016x}"), format!("{krate}-cargo-{:016x}", n + 8));
                write(&a, &at(format!("build/{run}/output")), "cargo:rustc-link-arg=x");
                write(&a, &at(format!(".fingerprint/{run}/run-build-script-build-script-build")), &format!("{n:02x}00000000000000"));
                write(&a, &at(format!(".fingerprint/{link}/bin-{krate}.json")), &json!({"deps": [[1, "build_script_build", false, n]]}).to_string());
                write(&a, &at(format!("deps/{krate}-{:016x}.exe", n + 8)), &format!("linked from {n}"));
            }
            write(&a, &at(format!("{krate}.exe")), "linked from 2");
        };
        for krate in ["linked", "restored", "unknown"] {
            cell(krate);
        }
        write(&a, &format!("{release}/restored.exe.cell-cache"), "the action's record");
        write(&a, &format!("{release}/unknown.exe"), "linked elsewhere");
        let record = publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(record["unlinked_units_dropped"], 1);
        let left = |root: &Path, krate: &str| [1, 2].map(|n| root.join(format!("{release}/build/{krate}-cargo-{n:016x}/output")).is_file());
        let snap = seeds.join("i386");
        assert_eq!(left(&snap, "linked"), [false, true]);
        assert_eq!((left(&snap, "restored"), left(&snap, "unknown")), ([true; 2], [true; 2]), "nothing says which");
        assert_eq!(left(&a, "linked"), [true; 2], "the publisher keeps its own");
    }

    #[test]
    fn a_seeded_lane_keeps_no_cargo_fingerprint_of_its_own_and_links_are_not_followed() {
        let (tmp, a, b, seeds) = lanes();
        write(&a, "build-i386/rust-shared-0-target/release/.fingerprint/x-1/lib-x", "publisher");
        let body = "sdk/lib/rust/target/body-storage-v1-i386-0123456789abcdef-3-rustlib/release";
        write(&a, &format!("{body}/.fingerprint/rtl_diag-1/lib-rtl_diag"), "publisher");
        write(&a, &format!("{body}/librtl_diag.a"), "archive");
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        let own = ".cache/vibeos-lint/target/release";
        write(&b, &format!("{own}/.fingerprint/vibeos-lint-1/bin-vibeos-lint"), "before the merge");
        write(&b, &format!("{own}/vibeos-lint"), "binary");
        for f in ["deps/libx-0123456789abcdef.rlib", "build/x-0123456789abcdef/out/y", "incremental/x/z", ".cargo-lock"] {
            write(&b, &format!("{own}/{f}"), "before the merge");
            write(&b, &format!(".cache/held/release/{f}"), "a cargo is at work here");
        }
        write(&b, ".cache/held/release/.fingerprint/x-1/lib-x", "before the merge");
        let held = File::options().write(true).open(b.join(".cache/held/release/.cargo-lock")).unwrap();
        held.lock().unwrap();
        write(tmp.path(), "elsewhere/release/.fingerprint/y", "another tree's");
        std::os::unix::fs::symlink(tmp.path().join("elsewhere"), b.join(".cache/link")).unwrap();
        let got = provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(got["fingerprint_dirs_dropped"], 2, "the snapshot brought none");
        assert!(b.join(FORGOTTEN).is_file(), "the cell cache may record from here");
        assert!(!b.join(own).join(".fingerprint").exists() && b.join(own).join("vibeos-lint").exists());
        assert!(!b.join(own).join("deps").exists() && !b.join(own).join("build").exists());
        assert!(b.join(own).join("incremental/x/z").exists());
        assert!(b.join(".cache/held/release/deps").exists());
        assert!(b.join(body).join("librtl_diag.a").exists() && !b.join(body).join(".fingerprint").exists());
        assert!(tmp.path().join("elsewhere/release/.fingerprint/y").exists());
    }

    #[test]
    fn a_seed_that_stops_while_dating_has_already_dropped_the_fingerprints() {
        let (_tmp, _a, b, _seeds) = lanes();
        write(&b, "t/release/.fingerprint/x-1/lib-x", "old");
        let before = mtime(&b.join("src/a.c"));
        assert!(forget_then_date(&b, "no-such-commit", true, None).is_err());
        assert!(!b.join("t/release/.fingerprint").exists() && b.join(FORGOTTEN).is_file());
        assert_eq!(mtime(&b.join("src/a.c")), before);
    }

    #[test]
    fn beside_another_build_no_source_is_made_older() {
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        write(&b, "build-amd64/a.o", "object");
        let before = mtime(&b.join("src/a.c"));
        write(&b, "lib/c.c", "edited");
        write(&b, ".cache/t/release/.fingerprint/x-1/lib-x", "its dates are still true");
        assert_eq!(provision(&b, "i386", &seeds, &seeds.join("store")).unwrap()["unchanged"], 0);
        assert!(b.join(".cache/t/release/.fingerprint/x-1/lib-x").exists());
        assert_eq!(mtime(&b.join("src/a.c")), before);
        assert!(mtime(&b.join("lib/c.c")) > mtime(&b.join("build-i386/a.o")));
    }

    #[test]
    fn a_second_archs_seed_leaves_a_changed_source_the_date_the_first_build_saw() {
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        write(&b, "build-amd64/a.o", "object");
        for f in ["lib/c.c", "src/a.c"] {
            write(&b, f, "edited");
        }
        // One date from after the seed was finished, one from before.
        let at = seeds.join("i386/seed.json");
        let mut record: Value = serde_json::from_slice(&fs::read(&at).unwrap()).unwrap();
        let published = record["published"].as_u64().unwrap() - 1000;
        record["published"] = json!(published);
        fs::write(&at, record.to_string()).unwrap();
        let [past, before] = [published + 1, published].map(Duration::from_secs);
        for (p, date) in [("lib/c.c", past), ("lib", past), ("src/a.c", before), ("src", before)] {
            set_mtime(&b.join(p), UNIX_EPOCH + date).unwrap();
        }
        provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        for p in ["lib/c.c", "lib"] {
            assert_eq!(mtime(&b.join(p)), past, "{p}: newer than all of the seed as it is");
        }
        for p in ["src/a.c", "src"] {
            assert!(mtime(&b.join(p)) > past, "{p} could be older than an output of the seed");
        }
    }

    #[test]
    fn sources_of_programs_outside_the_seed_keep_a_true_date() {
        let (_tmp, a, b, seeds) = lanes();
        write(&a, "tools/fex/g.c", "g");
        run(&a, &["add", "-A"]);
        run(&a, &["commit", "-qm", "a ladder program"]);
        let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        write(
            &a,
            "build-i386/.vibeos-build-stamp.json",
            &json!({"head_sha": head}).to_string(),
        );
        run(&b, &["checkout", "-q", "--detach", &head]);
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        let g = b.join("tools/fex/g.c");
        let before = mtime(&g);
        provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(mtime(&b.join("src/a.c")), OLD);
        assert_eq!(mtime(&g), before, "left alone");
        set_mtime(&g, UNIX_EPOCH + OLD).unwrap();
        date_sources(&b, &head, true, None).unwrap();
        assert!(mtime(&g) >= before, "an earlier seed's date goes");
    }

    #[test]
    fn headers_only_output_gives_way_to_a_seed_and_costs_it_nothing() {
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        for arch in ["i386", "amd64"] {
            write(&b, &format!("build-{arch}/{}", vibeos_build::cli_build_entry::HEADERS_ONLY_MARK), "");
            write(&b, &format!("build-{arch}/sdk/x.h"), "header");
        }
        write(&b, "sdk/lib/rust/target/cell-link-v1-amd64-0/out", "amd64");
        let got = provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert_eq!(got["headers_only_discarded"], json!(["i386", "amd64"]));
        assert!(b.join("build-i386/a.o").exists() && !b.join("build-i386/sdk/x.h").exists());
        assert!(!b.join("build-amd64").exists() && !b.join("sdk/lib/rust/target/cell-link-v1-amd64-0").exists());
        assert_eq!(mtime(&b.join("src/a.c")), OLD, "dated as if nothing else was here");
    }

    #[test]
    fn what_a_stopped_seed_left_is_removed_and_the_next_one_works() {
        let (_tmp, a, b, seeds) = lanes();
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        let half = |b: &Path| {
            write(b, ".cache/vibeos-build/seed-partial-i386", "");
            write(b, "build-i386/half", "half");
            write(b, "sdk/lib/rust/target/cell-link-v1-i386-9/out", "half");
            write(b, "sdk/lib/rust/target/cell-link-v1-amd64-0/out", "amd64");
        };
        half(&b);
        assert_eq!(
            discard_interrupted(&b, "amd64").unwrap(),
            0,
            "another arch's"
        );
        assert_eq!(discard_interrupted(&b, "i386").unwrap(), 2);
        assert!(!b.join("build-i386").exists() && !partial(&b, "i386").exists());
        assert!(b
            .join("sdk/lib/rust/target/cell-link-v1-amd64-0/out")
            .exists());
        half(&b);
        provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert!(b.join("build-i386/a.o").exists() && !b.join("build-i386/half").exists());
        assert!(!b.join("sdk/lib/rust/target/cell-link-v1-i386-9").exists());
        assert!(
            !partial(&b, "i386").exists(),
            "a finished seed leaves no mark"
        );
        // A build with no mark is somebody's work.
        assert_eq!(discard_interrupted(&b, "i386").unwrap(), 0);
        assert!(b.join("build-i386/a.o").exists());
    }

    /// After a toolchain bump every lane has a build it can never use again.
    #[test]
    fn a_build_by_another_toolchain_is_replaced_and_no_other() {
        let (_tmp, a, b, seeds) = lanes();
        let store = seeds.join("store");
        write(&a, "rust-toolchain.toml", "[toolchain]\nchannel = \"1.100.1\"\n");
        run(&a, &["add", "-A"]);
        run(&a, &["commit", "-qm", "bump"]);
        let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        write(&a, "build-i386/.vibeos-build-stamp.json", &json!({"head_sha": head}).to_string());
        run(&b, &["checkout", "-q", "--detach", &head]);
        let shard = |n: &str, rustc: &str| {
            let text = json!({"outputs": {"1": {"stdout": format!("rustc {rustc} (abc 2026-01-01)\nhost: x\n")}}}).to_string();
            write(&b, &format!("{TARGETS}/{n}/.rustc_info.json"), &text);
        };
        let seed = || provision(&b, "i386", &seeds, &store);
        write(&b, "build-i386/mine.o", "old");
        shard("cell-link-v1-i386-7", "1.92.0");
        // Refusals come first: nothing goes while there is no seed to take its place.
        assert!(seed().unwrap_err().contains("no published i386 build"));
        assert!(b.join("build-i386/mine.o").exists());
        publish(&a, "i386", &seeds, &store).unwrap();
        // Part of it by the present compiler, or nothing that says by which: a build to keep.
        shard("cell-link-v1-i386-8", "1.100.1");
        assert!(seed().unwrap_err().contains("already exists"));
        shard("cell-link-v1-i386-8", "1.92.0-nightly");
        fs::remove_dir_all(b.join(TARGETS).join("cell-link-v1-i386-7")).unwrap();
        assert!(seed().unwrap_err().contains("already exists"));
        assert!(b.join("build-i386/mine.o").exists());
        // All of its stable part by the old one: it goes, and so does amd64's, or the seed's sources
        // could not be dated old. arm64's is by the present one and stays.
        shard("cell-link-v1-i386-7", "1.92.0");
        shard("cell-link-v1-amd64-7", "1.92.0");
        write(&b, "build-amd64/mine.o", "old");
        let with = |arch: &str, busy: bool| {
            let hold = |dir: &Path| {
                assert!(dir.ends_with("build-amd64"), "{}", dir.display());
                Ok((!busy).then(|| tempfile::tempfile().unwrap()))
            };
            provision_then(&b, arch, &seeds, &store, &hold, || ())
        };
        assert!(with("i386", true).unwrap_err().contains("a build is running in build-amd64"));
        assert!(with("amd64", false).unwrap_err().contains("seed i386 first"));
        assert!(b.join("build-i386/mine.o").exists() && b.join("build-amd64/mine.o").exists());
        with("i386", false).unwrap();
        assert!(!b.join("build-i386/mine.o").exists() && b.join("build-i386/a.o").exists());
        assert!(!b.join("build-amd64").exists());
        for n in ["i386-7", "i386-8", "amd64-7"] {
            assert!(!b.join(TARGETS).join(format!("cell-link-v1-{n}")).exists(), "{n}");
        }
        assert_eq!(mtime(&b.join("src/a.c")), OLD, "nothing else was built here");
    }
    #[test]
    fn a_present_build_beside_an_old_one_stays() {
        let (_tmp, a, b, seeds) = lanes();
        write(&a, "rust-toolchain.toml", "channel = \"1.100.1\"\n");
        run(&a, &["add", "-A"]);
        run(&a, &["commit", "-qm", "bump"]);
        let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        write(&a, "build-i386/.vibeos-build-stamp.json", &json!({"head_sha": head}).to_string());
        run(&b, &["checkout", "-q", "--detach", &head]);
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        for (n, rustc) in [("i386-7", "1.92.0"), ("arm64-7", "1.100.1")] {
            write(&b, &format!("{TARGETS}/cell-link-v1-{n}/.rustc_info.json"), &format!("rustc {rustc} (abc)"));
        }
        provision(&b, "i386", &seeds, &seeds.join("store")).unwrap();
        assert!(!b.join(TARGETS).join("cell-link-v1-i386-7").exists());
        assert!(b.join(TARGETS).join("cell-link-v1-arm64-7").exists());
        assert!(mtime(&b.join("src/a.c")) > OLD, "arm64's build may have read it: not made older");
    }
    #[test]
    fn refusals_name_their_reason_and_leave_the_worktree_alone() {
        let (tmp, a, b, seeds) = lanes();
        let refused = |why: &str| {
            let e = provision(&b, "i386", &seeds, &seeds.join("store")).unwrap_err();
            assert!(e.contains(why), "{e}");
            assert!(!b.join("build-i386").exists());
        };
        refused("no published i386 build");
        write(&a, "src/a.c", "dirty");
        assert!(publish(&a, "i386", &seeds, &seeds.join("store")).unwrap_err().contains("uncommitted"));
        run(&a, &["commit", "-qam", "two"]);
        assert!(publish(&a, "i386", &seeds, &seeds.join("store")).unwrap_err().contains("was built at"));
        let head = git_line(&a, &["rev-parse", "HEAD"]).unwrap();
        write(&a, "build-i386/.vibeos-build-stamp.json", &json!({"head_sha": head}).to_string());
        publish(&a, "i386", &seeds, &seeds.join("store")).unwrap();
        refused("not an ancestor");
        run(&b, &["checkout", "-q", "--detach", &head]);
        fs::create_dir_all(tmp.path().join("other")).unwrap();
        fs::remove_file(b.join(TOOLCHAIN)).unwrap();
        std::os::unix::fs::symlink(tmp.path().join("other"), b.join(TOOLCHAIN)).unwrap();
        refused("toolchain");
        write(&b, "build-i386/mine", "mine");
        assert!(provision(&b, "i386", &seeds, &seeds.join("store")).unwrap_err().contains("already exists"));
        assert_eq!(fs::read_to_string(b.join("build-i386/mine")).unwrap(), "mine");
    }

    #[test]
    fn a_seeded_lanes_archives_survive_the_publisher_and_the_snapshot() {
        use vibeos_build::artifact_store::{BuildOptions, BuildResult, Output, Store};
        let (tmp, a, b, seeds) = lanes();
        let at = tmp.path().join("store");
        let store = Store::new(&at).unwrap();
        let mut session = store.session().unwrap();
        let made = |dir: &Path| {
            fs::write(dir.join("lib.a"), "archive").unwrap();
            Ok(BuildResult {
                outputs: [("archive".to_owned(), Output::archive("lib.a"))].into(),
                provenance: json!({}), dependency_actions: vec![], input_inventory: json!({}),
            })
        };
        let h = store.lookup_or_build(&json!({"body": "x"}), made, &session, &BuildOptions::default()).unwrap();
        let blob = h.blob_path().unwrap();
        let out = |n: &str, arch: &str| format!("cargo:c|/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-{arch}-0/{n}|x");
        write(&a, "sdk/lib/rust/target/cell-link-v1-i386-0/o/f", "");
        let lane = a.display().to_string();
        session.bind(&lane, &out("o", "i386"), &h.action_key).unwrap();
        session.bind(&lane, &out("removed", "i386"), &h.action_key).unwrap();
        session.bind(&lane, &out("out", "amd64"), &h.action_key).unwrap();
        session.close().unwrap();
        let gc = || {
            let mut alive = |r: &Value| {
                vibeos_build::artifact_runtime::lane_ref_alive(r, None)
                    .map_err(|e| vibeos_build::artifact_store::StoreError::new("test", e.to_string()))
            };
            store.gc(true, 0.0, Some(&mut alive)).unwrap();
            blob.exists()
        };
        let collecting = store.gc_lock().unwrap();
        // Held until 0.4 s after the publisher waits for it, however long it takes to get there:
        // the kernel lists a blocked waiter as "-> FLOCK ... dev:inode".
        let inode = std::os::unix::fs::MetadataExt::ino(&fs::metadata(at.join("v1/locks/gc.lock")).unwrap());
        std::thread::spawn(move || {
            let waits = |l: &str| l.contains("-> FLOCK") && l.contains(&format!(":{inode} "));
            while !fs::read_to_string("/proc/locks").unwrap().lines().any(waits) {
                std::thread::sleep(Duration::from_millis(5));
            }
            std::thread::sleep(Duration::from_millis(400));
            drop(collecting);
        });
        let record = publish(&a, "i386", &seeds, &at).unwrap();
        assert_eq!(record["archives"], 1, "live cells of this arch only");
        assert!(record["seconds"]["wait for the store's lock"].as_f64().unwrap() >= 0.3, "{record}");
        fs::remove_dir_all(a.join("sdk")).unwrap();
        assert!(gc(), "the snapshot holds it without the publisher");
        assert_eq!(provision(&b, "i386", &seeds, &at).unwrap()["archives"], 1);
        fs::remove_dir_all(seeds.join("i386")).unwrap();
        assert!(gc(), "the seeded lane holds it without the snapshot");
        fs::remove_dir_all(b.join("sdk")).unwrap();
        assert!(!gc(), "and nobody does once it is gone");
    }

    #[test]
    fn a_seed_without_an_unlinked_output_has_no_reference_for_it_and_lanes_can_use_it() {
        let (tmp, a, b, seeds) = lanes();
        let (store, made) = referenced(tmp.path(), &a, 1);
        let release = "sdk/lib/rust/target/cell-link-v1-i386-0/t/release";
        let at = |rest: String| format!("{release}/{rest}");
        let unit = |n: u64| format!("x-cargo-{n:016x}");
        let mut session = store.session().unwrap();
        for n in [1u64, 2] {
            write(&a, &at(format!("build/{}/output", unit(n))), "ran");
            write(&a, &at(format!("build/{}/out/f", unit(n))), "");
            write(&a, &at(format!(".fingerprint/{}/run-build-script-build-script-build", unit(n))), &format!("{n:02x}00000000000000"));
            let consumer = format!("cargo:c|/tmp/vibeos/{release}/build/{}/out|x", unit(n));
            session.bind(&a.display().to_string(), &consumer, &made[1].action_key).unwrap();
        }
        session.close().unwrap();
        write(&a, &at(format!(".fingerprint/{}/bin-x.json", unit(9))), &json!({"deps": [[1, "build_script_build", false, 2]]}).to_string());
        write(&a, &at(format!("deps/x-{:016x}.exe", 9)), "image");
        write(&a, &at("x.exe".into()), "image");
        let store = tmp.path().join("store");
        let record = publish(&a, "i386", &seeds, &store).unwrap();
        assert_eq!((&record["unlinked_units_dropped"], &record["archives"]), (&json!(1), &json!(2)));
        assert_eq!(provision(&b, "i386", &seeds, &store).unwrap()["archives"], 2);
        assert!(!b.join(at(format!("build/{}", unit(1)))).exists() && b.join(at(format!("build/{}/out/f", unit(2)))).exists());
    }

    /// Lane `a` with `n` cells' references in a new store, and one more archive nobody uses.
    fn referenced(tmp: &Path, a: &Path, n: usize) -> (vibeos_build::artifact_store::Store, Vec<vibeos_build::artifact_store::Handle>) {
        use vibeos_build::artifact_store::{BuildOptions, BuildResult, Output, Store};
        let store = Store::new(&tmp.join("store")).unwrap();
        let mut session = store.session().unwrap();
        let made: Vec<_> = (0..2)
            .map(|k| {
                let build = |dir: &Path| {
                    fs::write(dir.join("lib.a"), format!("archive {k}")).unwrap();
                    Ok(BuildResult {
                        outputs: [("archive".to_owned(), Output::archive("lib.a"))].into(),
                        provenance: json!({}), dependency_actions: vec![], input_inventory: json!({}),
                    })
                };
                store.lookup_or_build(&json!({"body": k}), build, &session, &BuildOptions::default()).unwrap()
            })
            .collect();
        for c in 0..n {
            write(a, &format!("sdk/lib/rust/target/cell-link-v1-i386-0/o{c}/f"), "");
            session.bind(&a.display().to_string(), &cell(c), &made[0].action_key).unwrap();
        }
        session.close().unwrap();
        (store, made)
    }
    fn cell(c: usize) -> String {
        format!("cargo:c|/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-i386-0/o{c}|x")
    }

    #[test]
    fn references_move_in_by_the_batch_exactly_as_bind_writes_them() {
        let (tmp, a, b, _) = lanes();
        let n = REF_BATCH + 3;
        let (store, made) = referenced(tmp.path(), &a, n);
        let at = tmp.path().join("store");
        let lane = b.display().to_string();
        // One reference is right already, one is to another archive.
        let mut session = store.session().unwrap();
        session.bind(&lane, &cell(0), &made[0].action_key).unwrap();
        session.bind(&lane, &cell(1), &made[1].action_key).unwrap();
        let bytes = fs::read(store.ref_path(&lane, &cell(0)).unwrap()).unwrap();
        let calls = std::cell::Cell::new(0);
        let count = || {
            calls.set(calls.get() + 1);
            Ok(())
        };
        assert_eq!(
            share_archives(&at, &a, &b, &a, "i386", count)
                .unwrap()
                .len(),
            n
        );
        assert_eq!(calls.get(), 1);
        let refs = store.list_refs(&lane).unwrap();
        assert_eq!(refs.len(), n);
        assert!(refs.iter().all(|r| r["action_key"] == made[0].action_key));
        // What bind writes for a reference is what stands there, so it rewrites nothing.
        let moved = store.ref_path(&lane, &cell(2)).unwrap();
        let before = fs::metadata(&moved).unwrap().modified().unwrap();
        session.bind(&lane, &cell(2), &made[0].action_key).unwrap();
        session.close().unwrap();
        assert_eq!(fs::metadata(&moved).unwrap().modified().unwrap(), before);
        assert_eq!(fs::read(&moved).unwrap().len(), bytes.len());
        // Nothing to change: nothing is withdrawn, and no temporary file stays.
        assert_eq!(
            share_archives(&at, &a, &b, &a, "i386", count)
                .unwrap()
                .len(),
            n
        );
        assert_eq!(calls.get(), 1);
        assert!(fs::read_dir(at.join("v1/refs")).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with('.')));
    }

    #[test]
    fn a_publish_removes_the_references_only_an_older_snapshot_had() {
        let (tmp, a, b, seeds) = lanes();
        let (store, made) = referenced(tmp.path(), &a, 4);
        let at = tmp.path().join("store");
        assert_eq!(
            publish(&a, "i386", &seeds, &at).unwrap()["old_references_dropped"],
            0
        );
        let live = seeds.join("i386");
        let (lane, seed) = (a.display().to_string(), live.display().to_string());
        // Another arch's under the snapshot's name, and one of a lane whose name starts with it.
        let other = cell(1).replace("-i386-", "-amd64-");
        let near = format!("{seed}-2");
        let mut session = store.session().unwrap();
        session.bind(&seed, &other, &made[0].action_key).unwrap();
        session.bind(&near, &cell(1), &made[0].action_key).unwrap();
        session.close().unwrap();
        // The publisher lets go of two; the output dir of the first stays and is copied again.
        for c in [1, 2] {
            let guard = store.consumer_guard(&lane, &cell(c)).unwrap();
            store.release_ref(&lane, &cell(c), &guard).unwrap();
        }
        fs::remove_dir_all(a.join("sdk/lib/rust/target/cell-link-v1-i386-0/o2")).unwrap();
        let held = |l: &str| -> Vec<String> {
            store
                .list_refs(l)
                .unwrap()
                .iter()
                .map(|r| r["consumer"].as_str().unwrap().to_owned())
                .collect()
        };
        // The snapshot is withdrawn before any goes, though no reference is new.
        let keep = [cell(0), cell(3)].map(|c| (c, made[0].action_key.clone())).into();
        let e = drop_other_refs(&at, &live, "i386", &keep, || Err("stopped".into())).unwrap_err();
        assert!(e == "stopped" && held(&seed).len() == 5, "{e}");
        let record = publish(&a, "i386", &seeds, &at).unwrap();
        assert_eq!(
            (&record["archives"], &record["old_references_dropped"]),
            (&json!(2), &json!(2))
        );
        assert!(live
            .join("sdk/lib/rust/target/cell-link-v1-i386-0/o1")
            .is_dir());
        assert_eq!(held(&seed), [other, cell(0), cell(3)]);
        assert_eq!(held(&near), [cell(1)]);
        // A lane that seeds keeps the references of its own.
        let mine = b.display().to_string();
        let mut session = store.session().unwrap();
        session.bind(&mine, &cell(9), &made[0].action_key).unwrap();
        session.close().unwrap();
        assert_eq!(provision(&b, "i386", &seeds, &at).unwrap()["archives"], 2);
        assert_eq!(held(&mine), [cell(0), cell(3), cell(9)]);
    }

    /// One archive is gone and an old one has come in its place: the number is right.
    #[test]
    fn a_seed_asks_for_its_references_by_name() {
        let (tmp, a, b, seeds) = lanes();
        let (store, made) = referenced(tmp.path(), &a, 3);
        let at = tmp.path().join("store");
        publish(&a, "i386", &seeds, &at).unwrap();
        let live = seeds.join("i386");
        let seed = live.display().to_string();
        let mut session = store.session().unwrap();
        let mut bind = |c: usize, n: usize| session.bind(&seed, &cell(c), &made[n].action_key).unwrap();
        // One too many alone does no harm.
        write(&live, "sdk/lib/rust/target/cell-link-v1-i386-0/o7/f", "");
        bind(7, 0);
        assert!(provision(&b, "i386", &seeds, &at).is_ok());
        let again = |why: &str| {
            for t in super::trees(&b, "i386").unwrap() {
                fs::remove_dir_all(b.join(t)).unwrap();
            }
            let e = provision(&b, "i386", &seeds, &at).unwrap_err();
            assert!(e.contains("1 of the snapshot's 3 store archives") && e.contains(&cell(1)), "{why}: {e}");
        };
        let guard = store.consumer_guard(&seed, &cell(1)).unwrap();
        store.release_ref(&seed, &cell(1), &guard).unwrap();
        drop(guard);
        again("gone, with one too many");
        bind(1, 1);
        again("another archive under its name");
        // A snapshot from before has no names: its number decides, as it did.
        let path = live.join("seed.json");
        let mut record: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        record.as_object_mut().unwrap().remove("references");
        let held = |n: usize| (0..n).map(|c| (cell(c), String::new())).collect::<Shared>();
        assert!(all_there(&live, &record, &held(3)).is_ok());
        assert!(all_there(&live, &record, &held(4)).unwrap_err().contains("has 3 store archives"));
    }

    #[test]
    fn a_publish_that_stops_leaves_the_old_snapshot_whole_or_none() {
        let (tmp, a, _, seeds) = lanes();
        let (store, made) = referenced(tmp.path(), &a, 3);
        let at = tmp.path().join("store");
        publish(&a, "i386", &seeds, &at).unwrap();
        let live = seeds.join("i386");
        let held = || store.list_refs(&live.display().to_string()).unwrap();
        let old = held();
        // The lane moves on to another archive, which is then lost: nothing has changed.
        let mut session = store.session().unwrap();
        session.bind(&a.display().to_string(), &cell(1), &made[1].action_key).unwrap();
        session.close().unwrap();
        let blob = made[1].blob_path().unwrap();
        fs::rename(&blob, tmp.path().join("lost")).unwrap();
        let e = publish(&a, "i386", &seeds, &at).unwrap_err();
        assert!(e.contains("is not in the store"), "{e}");
        assert!(live.join("seed.json").is_file() && held() == old);
        // Stopped after the first references moved in: there is no snapshot to start from.
        fs::rename(tmp.path().join("lost"), &blob).unwrap();
        let current = live.join("seed.json");
        share_archives(&at, &a, &live, &a, "i386", || super::at(&current, fs::remove_file(&current))).unwrap();
        assert!(held() != old && usable(&a, "i386", &seeds).unwrap_err().contains("no published i386 build"));
        // The next landing publishes as if nothing had happened.
        assert_eq!(publish(&a, "i386", &seeds, &at).unwrap()["archives"], 3);
        assert!(usable(&a, "i386", &seeds).is_ok());
    }
}
