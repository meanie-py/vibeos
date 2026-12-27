//! `prune --trim` and the post-build trim: cut cargo target dirs back to what a build can
//! still read. Everything planned here is unreachable by the CURRENT build configuration, so
//! it runs on live lanes and never costs a warm build. The removal classes:
//!
//! * SUPERSEDED UNITS: cargo names outputs `<crate>-<hash>` where the hash covers toolchain,
//!   deps, flags and features but not source; a toolchain/dep/flag change orphans the old
//!   outputs forever (1-4 G per lane). Units are compared by cargo's own fingerprint identity
//!   (target, path, profile, features, compile kind): two units differing in any of those are
//!   BOTH live — one host `release/` holds `crt-shared-rust` with two feature sets.
//! * AD-HOC TARGET TREES: a hand-run `cargo check --target <triple>`, `target/debug`, or
//!   `cargo_orchestrate`'s private dirs (up to 8.4 G in one lane).
//! * DEAD CUSTOM TARGETS: a per-module `<triple-json-stem>/` whose cell no longer has that
//!   `<name>.json` (215 dirs / 27 G after the i386 kernel cells left `i686-kernel.json`).
//! * RETIRED LAYOUTS: `build-<arch>/**/rust-*-target` dirs build.ninja no longer names, the
//!   private `-cargo-link` / `-rustlib` dirs an arch stops reading once its cache enables
//!   link/body shards, and body-storage shards no build has acquired for three days, or
//!   for an hour when the toolchain pin they record is no longer the tree's (`other_pin`).
//!
//! Nothing younger than the idle window (default 24h) is touched. Idle is NOT unused: cargo
//! never rewrites a fresh unit, so a unit only some cells link reads as idle whenever those
//! cells went unrebuilt for a day. And identity is not liveness: a `cell-link` shard serves
//! many cells, each `cargo build -p <cell>` resolves features on its own, so one package can
//! sit there in several hashes that differ only in `deps`, every one of them linked by some
//! cell. A superseded candidate that any surviving unit still names in its fingerprint
//! `deps` is therefore kept, transitively. Deleting a unit under a RUNNING cargo is worse
//! than a recompile: cargo still exits 0 and uplifts the binary but silently drops its
//! `release/<bin>.d` when a unit in the closure lost its dep-info, which failed i386 cell
//! links fleet-wide (2026-12-03). So `apply` also takes cargo's own `.cargo-lock` for each
//! profile it deletes from, without blocking, and skips a profile a build holds.
//!
//! * IDLE LANE CACHES: `.cache/binary-facts-rust` (vibeos-lint's content-addressed tool
//!   output; 84G in one idle lane, 2026-11-29) and `.cache/vibeos-lint/test-target` (the
//!   check-tooling cargo tree), each going whole once nothing in it was touched inside the
//!   idle window. The facts cache bounds itself while in use (binary.rs `sweep_cache`); this
//!   is for the lane that stopped using it. Both regenerate on demand.
//!   check-tooling's other `cargo test` trees go the same way: `.cache/vibeos-codegen/
//!   test-target`, and `.cache/vibeos-build/target/debug` (vibeos-test and vibeos-build
//!   test there; build-infra builds only `release/` in that target and execs a copy).
//!   So do the databases of Python lints the tree no longer has (`retired_lint_dbs`).
//!   Across 35 worktrees on 2026-12-09, test-targets came to 168G apparent and the tool
//!   targets' debug/ profiles to 424G. NOT `.cache/vibeos-bench/target`: bench-infra
//!   provisions a live tool from it.
//!
//! * TOOL TARGETS: the native tools' own cargo trees, `.cache/<tool>/target` and
//!   `.cache/<tool>/test-target` (vibeos-lint, -codegen, -build, -test, -bench, ...), while
//!   IN USE. Only two classes apply there. Superseded units, by the transitive-reference
//!   rule above and the same identity less the profile (`TOOL_IDENTITY`). And incremental dirs idle past the window: rustc
//!   names them `<crate>-<base36 stable crate id>`, never the unit hash, so the superseded
//!   rule cannot see them, and every edit-test cycle leaves one behind (vibeos-research's
//!   lint test-target held 23 for vibeos_lint, 7.4 of its 9.3G outside the newest per
//!   crate, 2026-12-09). An idle incremental dir of a still-live unit costs that unit one
//!   non-incremental rebuild, never correctness. Not the ad-hoc class: `debug/` and the
//!   triple dirs ARE these trees' live profiles. The 2026-12-09 fleet trim of the idle tool
//!   caches freed 75G real of 84G apparent, so these bytes are not shared by extent dedup.
//!
//! * UNREGISTERED TOOL OUTPUT: under `.cache`, files in a profile's `deps/` and `build/` whose
//!   unit has no `.fingerprint/<pkg>-<hash>` any more. Cargo rebuilds such a unit whatever is
//!   there, so they are dead, and the superseded rule cannot see them: it reads the register.
//!   `build --seed` drops the whole register (cli_seed `drop_cargo_fingerprints`), tools/codegen
//!   its own units'. 37.9 of 201G in 36 worktrees, 15.6 of them in one freshly seeded tree
//!   (2026-12-24). No register, an empty one or a layout not recognised here means nothing
//!   goes, not everything: only the seed's own marker says
//!   that the register is gone on purpose, and then only output older than the marker goes.
//!   `apply` looks the unit up again under cargo's lock. In 1.100's layout it is a dir
//!   `build/<pkg>/<hash>` without its `fingerprint`.
//!
//! * THE OLDER CARGO LAYOUT: a profile that cargo 1.100 builds in never reads the units an
//!   earlier cargo left beside its own; they go once all of them are idle past the window.
//!   In a worktree pinned to such a cargo that holds for every profile of its OS targets, with
//!   or without a register: one whose cells all come from the cell cache never gets a unit of
//!   the new layout, and a seed drops the register. 9 GB were left that way in each of two
//!   seeded lanes (2026-12-27). That part is all or nothing for a worktree: one such file
//!   younger than the window, a cargo at work or a build of the worktree under way, and
//!   everything stays. The worktrees in `off_limits.txt` are never judged by it.
//!
//! * CARGO LIVENESS: a whole cargo dir (an ad-hoc triple or `debug/` dir, a port staging
//!   `target-*`, a worktree's `tools/<tool>/target`) is idle when no cargo holds any of its
//!   `.cargo-lock`s and nothing in it changed for `CARGO_IDLE_FLOOR`, not the full idle
//!   window. An active lane touches its checks every few hours, so the 24h window never fired:
//!   iedlls's per-triple `debug/` check trees reached 58G (101G target, 2026-12-13) with every
//!   unit live, and port staging held 239 dirs (16G) all under a day old. `apply` holds those
//!   locks while it empties the dir and leaves the lock files, so a cargo that starts
//!   meanwhile waits, then rebuilds into an empty dir.
//!
//! * HAND-RUN TOOL TARGETS: `tools/<tool>/target`. No front-door command writes there
//!   (check-tooling and tools/codegen build under `.cache/`), so these are leftovers of
//!   cargo run by hand: 11G in one worktree, 7.9G of vibeos-lint in another (2026-12-13).
//!
//! It also trims rustconv PORT STAGING caches (`~/vibeos-rust-staging/port/<stem>/target-*`):
//! pure cargo output beside paid artifacts that are FILES (state.json, banked fixes,
//! responses) and are never planned.
use crate::cell_manifest::cargo_unit::{unit_dirs, units, Unit as Registered};
use crate::{Error, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Cargo target roots inside a worktree (the non-build-* half of prune's reldirs).
pub const TARGET_RELDIRS: [&str; 2] = ["sdk/lib/rust/target", "ntoskrnl/rust-kernel-target"];
/// Cargo trees the lints run (vibeos-lint's `binary/bindall.rs` TARGET_RELDIR), judged by
/// cargo liveness like any cargo dir, not by mtime alone.
pub const LINT_CARGO_RELDIRS: [&str; 1] = [".cache/vibeos-lint/bindall-target"];
/// Per-worktree caches that go whole when idle (see IDLE LANE CACHES above).
pub const IDLE_CACHE_RELDIRS: [&str; 4] = [
    ".cache/binary-facts-rust",
    ".cache/vibeos-lint/test-target",
    ".cache/vibeos-codegen/test-target",
    ".cache/vibeos-build/target/debug",
];
const ARCHES: [&str; 3] = ["i386", "amd64", "arm64"];
// The fingerprint fields that make two units DIFFERENT things rather than versions of one.
// Left out on purpose: rustc, deps, rustflags, config, local — exactly what changes when a
// unit is superseded.
const IDENTITY: [&str; 5] = ["target", "path", "profile", "features", "compile_kind"];
// In a tool's own tree the profile is a version too: editing `[profile.dev]` leaves the whole
// old set beside the new one. A dependency built once for a build script and once for the
// tool also differs only there; there the unit that links each keeps it (`keep_referenced`).
const TOOL_IDENTITY: [&str; 4] = ["target", "path", "features", "compile_kind"];
const HASHED_SUBDIRS: [&str; 4] = ["deps", "build", "incremental", ".fingerprint"];
const MODULE_DIR_OTHER: [&str; 4] = ["release", "debug", "CACHEDIR.TAG", "tmp"];
pub const BODY_SHARD_IDLE_SECONDS: f64 = 72.0 * 3600.0;
/// reactos-link's body_storage.rs: a shard's lock, and the configuration it was built for.
const BODY_LOCK: &str = ".body-storage.lock";
/// Cargo's locks in a profile. Every cargo holds the first while it builds (1.100 shared, with
/// the other two exclusive), so taking that one alone keeps them all out.
const CARGO_LOCKS: [&str; 3] = [".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"];
const BODY_CONFIG: &str = ".body-storage.config-v1";
/// Written by `build --seed` once it has dropped every `.fingerprint` of the tree.
pub const REGISTER_DROPPED: &str = ".cache/vibeos-seed/fingerprints-dropped";
/// How long a whole cargo dir whose locks are all free must be untouched (CARGO LIVENESS).
/// The lock says no cargo is running; this covers the gap between two runs of a loop.
pub const CARGO_IDLE_FLOOR: f64 = 3600.0;

fn re(p: &str) -> Regex {
    Regex::new(p).expect("static trim regex")
}
static ADHOC_TRIPLE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(x86_64|i[3-6]86|aarch64|arm64ec|armv7|thumbv7a)-[a-z0-9_]+-[a-z0-9_]+(-[a-z0-9_]+)?$")
});
static ADHOC_ORCHESTRATE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^orchestrate-(?:i386|amd64|arm64)-[0-9a-f]{12}$"));
static HASH: LazyLock<Regex> = LazyLock::new(|| re(r"-([0-9a-f]{16})(?:\.|$)"));
/// A unit's own dir in cargo 1.100's layout, `build/<pkg>/<hash>`.
static UNIT_DIR: LazyLock<Regex> = LazyLock::new(|| re(r"^[0-9a-f]{16}$"));
static CELL_LINK: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?P<cell>.+?)-(?:i386|amd64|arm64)-cargo-link$"));
static CELL_RUSTLIB: LazyLock<Regex> = LazyLock::new(|| re(r"^(?P<cell>.+?-cargo)-.+-rustlib$"));
static BODY_SHARD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^body-storage-v1-(?:i386|amd64|arm64)-[0-9a-f]{16}-\d+-rustlib$"));
/// A facts database `tools/lint_facts.py` keeps for the Python lint of the same name.
static LINT_DB: LazyLock<Regex> =
    LazyLock::new(|| re(r"^((?:scan|verify|fix)_[a-z0-9_]+)\.sqlite3(?:-wal|-shm|-journal)?$"));

#[derive(Debug, Default, Clone, PartialEq)]
pub struct TrimPlan {
    pub paths: Vec<(PathBuf, u64)>,
    pub superseded_units: usize,
    pub adhoc_dirs: usize,
    pub dead_targets: usize,
    pub retired_dirs: usize,
    pub idle_caches: usize,
    /// Tool-target incremental dirs idle past the window (TOOL TARGETS above).
    pub stale_incremental: usize,
    /// Those of `paths` that are UNREGISTERED TOOL OUTPUT; `apply` checks each once more.
    pub unregistered: BTreeSet<PathBuf>,
    /// Those of `paths` an older cargo left in a tree pinned to 1.100; `apply` looks again.
    pub older: BTreeSet<PathBuf>,
    /// Superseded-by-identity candidates kept anyway, because a surviving unit still links
    /// them (or a torn fingerprint json made links unknowable). Reported so a trim that
    /// deletes nothing still says why: "kept 57" and "found nothing" are different news.
    pub kept_units: usize,
}
impl TrimPlan {
    pub fn total(&self) -> u64 {
        self.paths.iter().map(|(_, s)| s).sum()
    }
    pub fn to_json(&self) -> Value {
        json!({
            "paths": self.paths.iter().map(|(p, s)| json!([p, s])).collect::<Vec<_>>(),
            "superseded_units": self.superseded_units,
            "adhoc_dirs": self.adhoc_dirs,
            "dead_targets": self.dead_targets,
            "retired_dirs": self.retired_dirs,
            "idle_caches": self.idle_caches,
            "stale_incremental": self.stale_incremental,
            "unregistered": self.unregistered,
            "older": self.older,
            "kept_units": self.kept_units,
            "total": self.total(),
        })
    }
    pub fn from_json(v: &Value) -> Result<Self> {
        let paths = v["paths"]
            .as_array()
            .ok_or("trim plan needs paths")?
            .iter()
            .map(|row| {
                Ok((
                    PathBuf::from(row[0].as_str().ok_or("trim path must be a string")?),
                    row[1].as_u64().ok_or("trim size must be an integer")?,
                ))
            })
            .collect::<Result<_>>()?;
        let n = |k: &str| v[k].as_u64().unwrap_or(0) as usize;
        let older = v["older"].as_array().into_iter().flatten();
        Ok(Self {
            paths,
            older: older.filter_map(|p| p.as_str().map(PathBuf::from)).collect(),
            superseded_units: n("superseded_units"),
            adhoc_dirs: n("adhoc_dirs"),
            kept_units: n("kept_units"),
            dead_targets: n("dead_targets"),
            retired_dirs: n("retired_dirs"),
            idle_caches: n("idle_caches"),
            stale_incremental: n("stale_incremental"),
            unregistered: v["unregistered"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(PathBuf::from))
                .collect(),
        })
    }
}

fn not_found(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::NotFound
}
fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
fn is_symlink(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink())
}
/// A real (non-symlink) directory.
fn real_dir(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
}
fn is_lock(p: &Path) -> bool {
    let n = name_of(p);
    n == BODY_LOCK || CARGO_LOCKS.contains(&n.as_str())
}
fn mtime(m: &fs::Metadata) -> f64 {
    m.mtime() as f64 + m.mtime_nsec() as f64 / 1e9
}
pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// `os.walk` (top-down, followlinks=False, unreadable dirs skipped): `visit(dir, subdirs)`
/// sees every directory entry that is a dir or a symlink to one, and prunes descent by
/// removing names. Symlinked dirs are listed but never entered.
fn walk(top: &Path, visit: &mut dyn FnMut(&Path, &mut Vec<String>)) {
    let Ok(entries) = fs::read_dir(top) else {
        return;
    };
    let mut dirs = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        if fs::metadata(&p).is_ok_and(|m| m.is_dir()) {
            dirs.push(name_of(&p));
        }
    }
    visit(top, &mut dirs);
    for d in dirs {
        let p = top.join(&d);
        if !is_symlink(&p) {
            walk(&p, visit);
        }
    }
}
/// Every entry below `top` (not `top` itself), without following symlinks.
fn each_below(top: &Path, f: &mut dyn FnMut(&Path) -> io::Result<()>) -> io::Result<()> {
    let Ok(entries) = fs::read_dir(top) else {
        return Ok(());
    };
    for e in entries.flatten() {
        let p = e.path();
        f(&p)?;
        if real_dir(&p) {
            each_below(&p, f)?;
        }
    }
    Ok(())
}

/// Allocated bytes of a path and everything below it, never following symlinks.
pub fn size(path: &Path) -> io::Result<u64> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if not_found(&e) => return Ok(0),
        Err(e) => return Err(e),
    };
    let mut total = meta.blocks() * 512;
    if !meta.is_dir() {
        return Ok(total);
    }
    each_below(path, &mut |p| {
        match fs::symlink_metadata(p) {
            Ok(m) => total += m.blocks() * 512,
            Err(e) if not_found(&e) => {}
            Err(e) => return Err(at(p)(e)),
        }
        Ok(())
    })?;
    Ok(total)
}
/// Newest lstat mtime of a path and everything below it. Missing `path` is an error (the
/// caller treats a vanished candidate as not idle); a vanished descendant is skipped.
fn newest_mtime(path: &Path) -> io::Result<f64> {
    let mut best = mtime(&fs::symlink_metadata(path).map_err(at(path))?);
    each_below(path, &mut |p| {
        match fs::symlink_metadata(p) {
            Ok(m) => best = best.max(mtime(&m)),
            Err(e) if not_found(&e) => {}
            Err(e) => return Err(at(p)(e)),
        }
        Ok(())
    })?;
    Ok(best)
}
/// Whether anything at or below `path` was touched at or after `cutoff`, stopping at the
/// first such entry: a cache in use answers after a handful of stats instead of walking
/// all of its (up to ~10^6) records.
fn touched_since(path: &Path, cutoff: f64) -> io::Result<bool> {
    if mtime(&fs::symlink_metadata(path).map_err(at(path))?) >= cutoff {
        return Ok(true);
    }
    const FOUND: &str = "touched_since: found";
    let r = each_below(path, &mut |p| match fs::symlink_metadata(p) {
        Ok(m) if mtime(&m) >= cutoff => Err(io::Error::other(FOUND)),
        Ok(_) => Ok(()),
        Err(e) if not_found(&e) => Ok(()),
        Err(e) => Err(e),
    });
    match r {
        Ok(()) => Ok(false),
        Err(e) if e.to_string() == FOUND => Ok(true),
        Err(e) => Err(e),
    }
}

/// The `.cargo-lock`s of a cargo dir: its own, its profiles' (`<dir>/release`), and its
/// per-triple profiles' (`<dir>/<triple>/debug`).
fn cargo_locks(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut level = vec![dir.to_path_buf()];
    for _ in 0..3 {
        let mut next = vec![];
        for d in level {
            let l = d.join(".cargo-lock");
            if l.is_file() {
                out.push(l);
            }
            if let Ok(rd) = fs::read_dir(&d) {
                next.extend(rd.flatten().map(|e| e.path()).filter(|p| real_dir(p)));
            }
        }
        level = next;
    }
    out.sort();
    out
}

/// A held file lock, released by unlocking it. Closing the file is not enough: a child another
/// thread is starting holds a copy of the descriptor from its fork to its exec, and the lock
/// lives as long as any copy (four tests failed on that in 4 runs of 10, 2026-12-20).
pub(crate) struct Held(pub(crate) fs::File);
impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// Every lock of `locks` taken without waiting, or None when a cargo holds one.
fn take_locks(locks: &[PathBuf]) -> Option<Vec<Held>> {
    locks
        .iter()
        .map(|l| {
            let f = fs::File::options().read(true).write(true).open(l).ok()?;
            f.try_lock().ok().map(|()| Held(f))
        })
        .collect()
}

/// A whole cargo dir no cargo is using (CARGO LIVENESS): its locks are free and nothing in
/// it changed for `CARGO_IDLE_FLOOR`, or for `idle` if that is shorter.
fn cargo_idle(dir: &Path, now: f64, idle: f64) -> Result<bool> {
    if take_locks(&cargo_locks(dir)).is_none() {
        return Ok(false);
    }
    idle_for(dir, now, idle.min(CARGO_IDLE_FLOOR))
}

/// Remove everything in `dir` but its lock files (and the dirs that hold them),
/// which the caller holds: deleting a held lock would let a new cargo lock a fresh inode.
fn empty_but_locks(dir: &Path) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if is_lock(&p) {
            continue;
        }
        let r = if real_dir(&p) {
            if cargo_locks(&p).is_empty() {
                fs::remove_dir_all(&p)
            } else {
                empty_but_locks(&p)
            }
        } else {
            fs::remove_file(&p)
        };
        match r {
            Err(e) if !not_found(&e) => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// Idle for at least `seconds`; a candidate that vanished is not idle.
fn idle_for(path: &Path, now: f64, seconds: f64) -> Result<bool> {
    match newest_mtime(path) {
        Ok(t) => Ok(now - t >= seconds),
        Err(e) if not_found(&e) => Ok(false),
        Err(e) => Err(e.into()),
    }
}

/// Canonical identity of one unit, or None when it holds no readable fingerprint json (cargo
/// mid-write, or a layout we do not know).
fn identity(unit: &Registered, fields: &[&str]) -> Option<String> {
    let (pkg, fp_dir) = (&unit.pkg, &unit.fingerprint);
    let mut files: Vec<PathBuf> = fs::read_dir(fp_dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut keys = Vec::new();
    for js in files {
        let data: Value = serde_json::from_str(&fs::read_to_string(&js).ok()?).ok()?;
        let obj = data.as_object()?;
        let mut key = vec![name_of(&js)];
        for k in fields {
            key.push(serde_json::to_string(obj.get(*k)?).ok()?);
        }
        keys.push(key);
    }
    if keys.is_empty() {
        return None;
    }
    keys.sort();
    Some(serde_json::to_string(&json!([pkg, keys])).ok()?)
}

/// Unit hashes in one profile dir that a newer unit with the same identity replaced and
/// that are older than the idle window. A profile that cargo 1.100 builds in has no use for
/// the older layout's units either, once none of them was touched for that long.
fn replaced(profile: &Path, now: f64, idle: f64, fields: &[&str]) -> Result<BTreeSet<String>> {
    let mut groups: BTreeMap<String, Vec<(f64, String)>> = BTreeMap::new();
    let mut old_layout: Vec<(f64, String)> = Vec::new();
    let mut has_new = false;
    for unit in units(profile)? {
        has_new |= unit.own_dir.is_some();
        let t = match newest_mtime(&unit.fingerprint) {
            Ok(t) => t,
            Err(e) if not_found(&e) => continue,
            Err(e) => return Err(e.into()),
        };
        if unit.own_dir.is_none() {
            old_layout.push((t, unit.hash.clone()));
        }
        if let Some(id) = identity(&unit, fields) {
            groups.entry(id).or_default().push((t, unit.hash));
        }
    }
    let mut dead = BTreeSet::new();
    for units in groups.values_mut() {
        if units.len() < 2 {
            continue;
        }
        units.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let newest = units.last().unwrap().0;
        for (t, h) in &units[..units.len() - 1] {
            if *t < newest && now - t >= idle {
                dead.insert(h.clone());
            }
        }
    }
    if has_new && old_layout.iter().all(|(t, _)| now - t >= idle) {
        dead.extend(old_layout.into_iter().map(|(_, hash)| hash));
    }
    Ok(dead)
}

fn profile_dirs(target_root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(target_root, &mut |dir, dirs| {
        if dirs.iter().any(|d| d == ".fingerprint")
            || (dirs.iter().any(|d| d == "build") && !unit_dirs(dir).is_empty())
        {
            out.push(dir.to_path_buf());
        }
        dirs.retain(|d| !HASHED_SUBDIRS.contains(&d.as_str()));
    });
    out
}
/// An I/O error that says which path it is about: a bare "No such file or directory" stopped a
/// whole fleet trim and named nothing (2026-12-21).
fn at(path: &Path) -> impl Fn(io::Error) -> io::Error + '_ {
    move |e| io::Error::new(e.kind(), format!("{}: {e}", path.display()))
}
fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).map_err(at(dir))?.flatten().map(|e| e.path()).collect();
    v.sort();
    Ok(v)
}
fn under(p: &Path, d: &Path) -> bool {
    p != d && p.starts_with(d)
}

/// Cargo spells a fingerprint hash as the u64's little-endian bytes in hex: the text of a
/// unit's `<kind>-<name>` hash file, and what its dependents' json `deps[i][3]` names.
fn fingerprint_hex(n: u64) -> String {
    n.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

/// One unit's own fingerprint hashes and the dependency hashes its json names, or Err when
/// a json is there but unreadable. A dir with no json at all names nothing.
fn unit_links(fp: &Path) -> std::result::Result<(Vec<String>, Vec<String>), String> {
    let (mut own, mut refs) = (Vec::new(), Vec::new());
    let entries = fs::read_dir(fp).map_err(|e| format!("{}: {e}", fp.display()))?;
    for js in entries.flatten().map(|e| e.path()) {
        if js.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let bad = |why: &str| format!("{}: {why}", js.display());
        let text = fs::read_to_string(&js).map_err(|e| bad(&e.to_string()))?;
        let data: Value = serde_json::from_str(&text).map_err(|e| bad(&e.to_string()))?;
        for dep in data["deps"]
            .as_array()
            .ok_or_else(|| bad("no deps array"))?
        {
            let hash = dep[3].as_u64().ok_or_else(|| bad("a dep without a hash"))?;
            refs.push(fingerprint_hex(hash));
        }
        if let Ok(hash) = fs::read_to_string(js.with_extension("")) {
            own.push(hash.trim().to_owned());
        }
    }
    Ok((own, refs))
}

/// Drop from `dead` (profile dir -> superseded unit hashes) every unit a surviving unit in
/// `profiles` still names through its fingerprint `deps`, to a fixed point. References
/// cross profiles (a triple's units link host build scripts and proc-macros), so this runs
/// over the whole target root. A json that cannot be read proves nothing either way, so
/// nothing in the root is kept-or-killed on its say: every candidate stays.
/// Returns how many candidates it kept.
fn keep_referenced(profiles: &[PathBuf], dead: &mut BTreeMap<PathBuf, BTreeSet<String>>) -> usize {
    let candidates: usize = dead.values().map(BTreeSet::len).sum();
    struct Unit {
        profile: PathBuf,
        hash: String,
        own: Vec<String>,
        refs: Vec<String>,
    }
    let mut linked = Vec::new();
    for prof in profiles {
        let Ok(registered) = units(prof) else {
            dead.clear();
            return candidates;
        };
        for u in registered {
            match unit_links(&u.fingerprint) {
                Ok((own, refs)) => linked.push(Unit {
                    profile: prof.clone(),
                    hash: u.hash,
                    own,
                    refs,
                }),
                Err(_) => {
                    dead.clear();
                    return candidates;
                }
            }
        }
    }
    let units = linked;
    let is_dead = |dead: &BTreeMap<PathBuf, BTreeSet<String>>, u: &Unit| {
        dead.get(&u.profile).is_some_and(|d| d.contains(&u.hash))
    };
    let mut live: BTreeSet<String> = units
        .iter()
        .filter(|u| !is_dead(dead, u))
        .flat_map(|u| u.refs.iter().cloned())
        .collect();
    loop {
        let rescued: Vec<usize> = (0..units.len())
            .filter(|&i| is_dead(dead, &units[i]) && units[i].own.iter().any(|h| live.contains(h)))
            .collect();
        if rescued.is_empty() {
            break;
        }
        for i in rescued {
            let u = &units[i];
            if let Some(d) = dead.get_mut(&u.profile) {
                d.remove(&u.hash);
            }
            live.extend(u.refs.iter().cloned());
        }
    }
    dead.retain(|_, d| !d.is_empty());
    candidates - dead.values().map(BTreeSet::len).sum::<usize>()
}

pub fn plan_target(target_root: &Path, now: f64, idle_hours: f64) -> Result<TrimPlan> {
    let mut plan = TrimPlan::default();
    if !target_root.is_dir() {
        return Ok(plan);
    }
    let idle = idle_hours * 3600.0;
    let mut adhoc = Vec::new();
    for entry in sorted_entries(target_root)? {
        let n = name_of(&entry);
        let named = n == "debug" || ADHOC_TRIPLE.is_match(&n) || ADHOC_ORCHESTRATE.is_match(&n);
        if named && real_dir(&entry) && cargo_idle(&entry, now, idle)? {
            adhoc.push(entry);
        }
    }
    for d in &adhoc {
        plan.paths.push((d.clone(), size(d)?));
        plan.adhoc_dirs += 1;
    }
    let dead_targets = dead_custom_targets(target_root, now, idle.min(3600.0))?;
    for d in &dead_targets {
        plan.paths.push((d.clone(), size(d)?));
        plan.dead_targets += 1;
    }
    adhoc.extend(dead_targets);
    let profiles: Vec<PathBuf> = profile_dirs(target_root)
        .into_iter()
        .filter(|prof| !adhoc.iter().any(|d| prof == d || under(prof, d))) // going whole
        .collect();
    plan_superseded(&profiles, now, idle, &IDENTITY, &mut plan)?;
    Ok(plan)
}

/// The worktrees in `off_limits.txt`, which says what keeps out of them.
pub fn off_limits_trees() -> Vec<&'static str> {
    include_str!("off_limits.txt")
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .collect()
}

/// By the name git registered the worktree under as well as its dir's: a build may see the
/// tree at the canonical path.
fn off_limits(worktree: &Path) -> bool {
    let git = fs::read_to_string(worktree.join(".git")).unwrap_or_default();
    let registered = git.trim().rsplit('/').next().unwrap_or("").to_owned();
    let dir = fs::canonicalize(worktree).map(|p| name_of(&p)).unwrap_or_default();
    off_limits_trees().iter().any(|t| *t == registered || *t == dir)
}

/// This process and those it runs under.
fn own_line() -> Vec<u32> {
    let mut line = vec![std::process::id()];
    while let Some(up) = fs::read_to_string(format!("/proc/{}/stat", line[line.len() - 1]))
        .ok()
        .and_then(|s| s.rsplit(") ").next()?.split(' ').nth(1)?.parse().ok())
        .filter(|up| *up > 1 && !line.contains(up))
    {
        line.push(up);
    }
    line
}

/// Whether a process outside `own` holds the lock of one of this worktree's build dirs, which
/// a build keeps from start to end. Read from /proc/locks: trying the lock would make a build
/// that starts at that moment find it taken.
fn builds_elsewhere(worktree: &Path, locks: &Path, own: &[u32]) -> Result<bool> {
    use sha1::Digest as _;
    let root = fs::canonicalize(worktree)?;
    let mut held = BTreeSet::new();
    for dir in sorted_entries(&root)? {
        if !name_of(&dir).starts_with("build-") {
            continue;
        }
        let slug = format!("{:x}", sha1::Sha1::digest(dir.display().to_string().as_bytes()));
        if let Ok(m) = fs::metadata(locks.join(format!("builddir-{}", &slug[..16]))) {
            held.insert(m.ino().to_string());
        }
    }
    // `1: FLOCK  ADVISORY  WRITE 4119837 08:30:1234 0 EOF`; a waiter has `->` before FLOCK.
    let table = fs::read_to_string("/proc/locks")?;
    Ok(table.lines().any(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        f.len() > 5
            && f[1] == "FLOCK"
            && f[5].rsplit(':').next().is_some_and(|ino| held.contains(ino))
            && !f[4].parse().is_ok_and(|pid| own.contains(&pid))
    }))
}

fn hostlock_dir() -> PathBuf {
    std::env::var_os("VIBEOS_HOSTLOCK_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(|| "/tmp/vibeos-qemu-locks/host".into(), PathBuf::from)
}

/// Whether the tree's pinned cargo keeps its units as `build/<pkg>/<hash>/`, as 1.100 and later do.
fn pins_new_cargo(worktree: &Path) -> bool {
    let Ok(text) = fs::read_to_string(worktree.join("rust-toolchain.toml")) else {
        return false;
    };
    let mut parts = crate::toolchain_pin::parse_channel(&text).unwrap_or("").split('.');
    let mut number = || parts.next().and_then(|p| p.parse::<u32>().ok());
    matches!((number(), number()), (Some(major), Some(minor)) if (major, minor) >= (1, 100))
}

/// The window for an older cargo's units, in seconds: a day even where a short disk has cut
/// `default_idle_hours` to 3, or a lane that switches branches would compile them all again.
fn older_idle(idle_hours: f64) -> f64 {
    idle_hours.max(24.0) * 3600.0
}

/// What a cargo before 1.100 left in the profiles of the worktree's OS targets (`deps/`,
/// `.fingerprint/` and `build/<pkg>-<hash>/`), or nothing unless all of it is idle and nobody
/// builds here. 1.100 makes no `deps/` and no `.fingerprint/`, and reads neither.
fn older_cargos_units(worktree: &Path, now: f64, idle: f64, locks: &Path, own: &[u32]) -> Result<Vec<PathBuf>> {
    if !pins_new_cargo(worktree) || off_limits(worktree) || builds_elsewhere(worktree, locks, own)? {
        return Ok(vec![]);
    }
    let mut profiles = Vec::new();
    for rel in TARGET_RELDIRS {
        walk(&worktree.join(rel), &mut |dir, dirs| {
            if dir.join(".cargo-lock").is_file() {
                profiles.push(dir.to_path_buf());
            }
            dirs.retain(|d| !HASHED_SUBDIRS.contains(&d.as_str()));
        });
    }
    let cargo_locks: Vec<PathBuf> = profiles.iter().map(|p| p.join(".cargo-lock")).collect();
    if take_locks(&cargo_locks).is_none() {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for prof in profiles {
        for sub in ["deps", "build", ".fingerprint"].map(|s| prof.join(s)).iter().filter(|d| real_dir(d)) {
            for p in sorted_entries(sub)?.into_iter().filter(|p| HASH.is_match(&name_of(p))) {
                match newest_mtime(&p) {
                    Err(e) if not_found(&e) => {}
                    Err(e) => return Err(e.into()),
                    Ok(t) if now - t < idle => return Ok(vec![]),
                    Ok(_) => out.push(p),
                }
            }
        }
    }
    Ok(out)
}

/// Free space below which a trim stops waiting a day: retention's own headroom default.
pub const PRESSURE_FREE: u64 = 150 << 30;

/// The default idle window, in hours, for `free` bytes left. On 2026-12-20 /data fell from 137
/// to 38 GiB in 90 minutes while the 24 h window kept everything; three hours freed 428 GiB.
pub fn default_idle_hours(free: u64) -> f64 {
    if free < PRESSURE_FREE {
        3.0
    } else {
        24.0
    }
}

/// Hours between a build's own trims of one tree. Planning reads every unit's fingerprint
/// (117 s at worst on a busy disk) for units idle a day, and 962 of 1,137 builds that did it
/// freed under 0.1 G (21-23 Dec 2026). `prune --trim` plans on its own and always runs.
pub const EVERY_HOURS: f64 = 6.0;
/// Free space below which every build trims: above the 150 G at which the integrator trims
/// the fleet by hand, so the builds start first.
pub const EVERY_BUILD_FREE: u64 = 200 << 30;

fn finished_path(worktree: &Path) -> PathBuf {
    worktree.join(".cache/vibeos-build/trim-finished")
}

/// When this tree's last build trim finished, if that was recent enough to skip one now.
/// A missing or unreadable stamp, or one from the future, means trim.
pub fn finished_lately(worktree: &Path, now: f64, free: u64) -> Option<f64> {
    if free < EVERY_BUILD_FREE {
        return None;
    }
    let last: f64 = fs::read_to_string(finished_path(worktree)).ok()?.trim().parse().ok()?;
    (0.0..EVERY_HOURS * 3600.0).contains(&(now - last)).then_some(last)
}

/// Record a trim that finished. Failing to costs one more trim, so it is not an error.
pub fn record_finished(worktree: &Path, now: f64) {
    let path = finished_path(worktree);
    let _ = path.parent().map(fs::create_dir_all);
    let _ = fs::write(path, format!("{now}\n"));
}

/// The native tools' cargo trees in a worktree: `.cache/<tool>/{target,test-target}`.
pub fn tool_target_roots(worktree: &Path) -> Result<Vec<PathBuf>> {
    let cache = worktree.join(".cache");
    if !real_dir(&cache) {
        return Ok(vec![]);
    }
    let mut out = vec![];
    for tool in sorted_entries(&cache)? {
        for sub in ["target", "test-target"] {
            let t = tool.join(sub);
            if real_dir(&tool) && real_dir(&t) {
                out.push(t);
            }
        }
    }
    Ok(out)
}

/// A live tool target: superseded units and idle incremental dirs only (TOOL TARGETS).
pub fn plan_tool_target(target_root: &Path, now: f64, idle_hours: f64) -> Result<TrimPlan> {
    let mut plan = TrimPlan::default();
    if !real_dir(target_root) {
        return Ok(plan);
    }
    let idle = idle_hours * 3600.0;
    let profiles = profile_dirs(target_root);
    plan_superseded(&profiles, now, idle, &TOOL_IDENTITY, &mut plan)?;
    for prof in &profiles {
        let inc = prof.join("incremental");
        if !real_dir(&inc) {
            continue;
        }
        for d in sorted_entries(&inc)? {
            if real_dir(&d) && idle_for(&d, now, idle)? {
                plan.paths.push((d.clone(), size(&d)?));
                plan.stale_incremental += 1;
            }
        }
    }
    Ok(plan)
}

/// The unit hashes a profile's `.fingerprint` holds, or None when it says nothing we can rely
/// on: it is missing, empty, unreadable, or holds an entry that is no `<pkg>-<hash>`.
fn registered(profile: &Path) -> Option<BTreeSet<String>> {
    let mut have = BTreeSet::new();
    for e in fs::read_dir(profile.join(".fingerprint")).ok()? {
        have.insert(HASH.captures(&name_of(&e.ok()?.path()))?[1].to_owned());
    }
    (!have.is_empty()).then_some(have)
}

/// UNREGISTERED TOOL OUTPUT of every cargo profile under the worktree's `.cache`.
fn plan_unregistered(worktree: &Path, now: f64, idle_hours: f64) -> Result<Vec<(PathBuf, u64)>> {
    // By the entries' own type, not `walk`'s stat of each: `.cache` holds up to ~10^6 files,
    // and this runs after every build.
    let mut profiles = Vec::new();
    let mut todo = vec![worktree.join(".cache")];
    while let Some(dir) = todo.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect();
        if dirs
            .iter()
            .any(|d| ["deps", "build"].contains(&name_of(d).as_str()))
            && dir.join(".cargo-lock").is_file()
        {
            dirs.retain(|d| !HASHED_SUBDIRS.contains(&name_of(d).as_str()));
            profiles.push(dir);
        }
        dirs.retain(|d| !name_of(d).starts_with("binary-facts"));
        todo.append(&mut dirs);
    }
    profiles.sort();
    let dropped = fs::symlink_metadata(worktree.join(REGISTER_DROPPED)).ok().filter(|m| m.is_file()).map(|m| mtime(&m));
    let idle = (idle_hours * 3600.0).min(CARGO_IDLE_FLOOR);
    let mut out = Vec::new();
    for prof in profiles {
        // 1.100: a unit's dir says itself whether it is registered.
        let new = unit_dirs(&prof);
        for (_, dir) in &new {
            let last = match newest_mtime(dir) {
                Err(e) if not_found(&e) => continue,
                t => t?,
            };
            if !dir.join("fingerprint").exists()
                && last < dropped.unwrap_or(now - idle).max(now - idle)
            {
                out.push((dir.clone(), size(dir)?));
            }
        }
        // Before: `build/<pkg>-<hash>`.
        let build = prof.join("build");
        let known = !build.exists()
            || sorted_entries(&build)?.iter().all(|p| {
                HASH.is_match(&name_of(p)) || new.iter().any(|(_, u)| u.parent() == Some(p))
            });
        let have = registered(&prof);
        // Without a register, what the seed that dropped it found there: anything older.
        let before = match (&have, dropped) {
            _ if !known => continue,
            (Some(_), _) => now - idle,
            (None, Some(t)) if !prof.join(".fingerprint").exists() => t,
            (None, _) => continue,
        };
        for sub in ["deps", "build"].map(|s| prof.join(s)).iter().filter(|d| real_dir(d)) {
            for p in sorted_entries(sub)? {
                let name = name_of(&p);
                let Some(hash) = HASH.captures(&name) else { continue };
                if have.as_ref().is_some_and(|h| h.contains(&hash[1])) {
                    continue;
                }
                let last = match newest_mtime(&p) {
                    Err(e) if not_found(&e) => continue,
                    t => t?,
                };
                if last < before {
                    let sz = size(&p)?;
                    out.push((p, sz));
                }
            }
        }
    }
    Ok(out)
}

/// The superseded units of `profiles` (identity groups, minus whatever a survivor links).
fn plan_superseded(
    profiles: &[PathBuf],
    now: f64,
    idle: f64,
    fields: &[&str],
    plan: &mut TrimPlan,
) -> Result<()> {
    let mut superseded = BTreeMap::new();
    for prof in profiles {
        let dead = replaced(prof, now, idle, fields)?;
        if !dead.is_empty() {
            superseded.insert(prof.clone(), dead);
        }
    }
    plan.kept_units += keep_referenced(profiles, &mut superseded);
    for (prof, dead) in superseded {
        plan.superseded_units += dead.len();
        for dir in units(&prof)?
            .into_iter()
            .filter(|u| dead.contains(&u.hash))
            .filter_map(|u| u.own_dir)
        {
            let sz = size(&dir)?;
            plan.paths.push((dir, sz));
        }
        for sub in HASHED_SUBDIRS {
            let sd = prof.join(sub);
            if !sd.is_dir() {
                continue;
            }
            for p in sorted_entries(&sd)? {
                if HASH
                    .captures(&name_of(&p))
                    .is_some_and(|m| dead.contains(&m[1]))
                {
                    plan.paths.push((p.clone(), size(&p)?));
                }
            }
        }
    }
    Ok(())
}

/// Custom-target subdirs of per-module dirs whose cell no longer has the target's json.
/// Judged against THIS worktree's source only; a dir whose cell cannot be found is not
/// judged. The idle window is capped at an hour: the rule is exact, the window only keeps
/// clear of a build that started before the json went.
fn dead_custom_targets(target_root: &Path, now: f64, idle: f64) -> Result<Vec<PathBuf>> {
    let Some(rust) = target_root.parent() else {
        return Ok(vec![]);
    };
    if name_of(rust) != "rust" || !target_root.is_dir() {
        return Ok(vec![]);
    }
    let mut dead = Vec::new();
    for entry in sorted_entries(target_root)? {
        let n = name_of(&entry);
        let Some(m) = CELL_LINK.captures(&n).or_else(|| CELL_RUSTLIB.captures(&n)) else {
            continue;
        };
        if !real_dir(&entry) {
            continue;
        }
        let cell = rust.join(&m["cell"]);
        if !cell.join("Cargo.toml").is_file() {
            continue;
        }
        for sub in sorted_entries(&entry)? {
            let s = name_of(&sub);
            if MODULE_DIR_OTHER.contains(&s.as_str()) || ADHOC_TRIPLE.is_match(&s) {
                continue;
            }
            if !real_dir(&sub) || cell.join(format!("{s}.json")).exists() {
                continue;
            }
            if idle_for(&sub, now, idle)? {
                dead.push(sub);
            }
        }
    }
    Ok(dead)
}

fn cache_value(build: &Path, name: &str) -> Option<String> {
    let bytes = fs::read(build.join("CMakeCache.txt")).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let pattern = Regex::new(&format!(r"(?m)^{}:[A-Z]+=(.*)$", regex::escape(name))).ok()?;
    pattern
        .captures(&text)
        .map(|m| m[1].trim_matches(|c: char| c.is_whitespace()).to_owned())
}
fn sharded(v: Option<String>) -> bool {
    v.is_some_and(|s| !s.is_empty() && s != "0")
}

fn retired_layouts(worktree: &Path, now: f64, idle: f64) -> Result<Vec<PathBuf>> {
    let mut dead = Vec::new();
    let builds: Vec<PathBuf> = ARCHES
        .iter()
        .map(|a| worktree.join(format!("build-{a}")))
        .filter(|b| b.is_dir())
        .collect();
    for build in &builds {
        let Ok(bytes) = fs::read(build.join("build.ninja")) else {
            continue; // unconfigured: nothing says what is live
        };
        let ninja = String::from_utf8_lossy(&bytes);
        let mut found = Vec::new();
        walk(build, &mut |parent, dirs| {
            dirs.retain(|name| {
                if name.starts_with("rust-") && name.ends_with("-target") {
                    found.push((parent.join(name), name.clone()));
                    false
                } else {
                    !(name == "CMakeFiles" || name == ".git" || name.ends_with("-target"))
                }
            });
        });
        for (path, name) in found {
            if !ninja.contains(&format!("/{name}"))
                && !is_symlink(&path)
                && idle_for(&path, now, idle)?
            {
                dead.push(path);
            }
        }
    }
    // Cells of an arch whose cache shares link dirs no longer read their own.
    let target = worktree.join("sdk/lib/rust/target");
    for build in &builds {
        let arch = name_of(build).trim_start_matches("build-").to_owned();
        if !sharded(cache_value(build, "VIBEOS_CARGO_LINK_SHARDS")) || !target.is_dir() {
            continue;
        }
        let suffix = format!("-{arch}-cargo-link");
        for entry in sorted_entries(&target)? {
            if name_of(&entry).ends_with(&suffix)
                && real_dir(&entry)
                && idle_for(&entry, now, idle)?
            {
                dead.push(entry);
            }
        }
    }
    dead.extend(idle_body_shards(worktree, &target, now)?);
    if !builds.is_empty()
        && target.is_dir()
        && builds
            .iter()
            .all(|b| sharded(cache_value(b, "VIBEOS_RUST_BODY_SHARDS")))
    {
        for entry in sorted_entries(&target)? {
            if CELL_RUSTLIB.is_match(&name_of(&entry))
                && real_dir(&entry)
                && idle_for(&entry, now, idle)?
            {
                dead.push(entry);
            }
        }
    }
    Ok(dead)
}

/// Whether the shard records a toolchain pin that is not the tree's: reactos-link names a
/// shard by `<target>|<compiler>|<flags>` (`.body-storage.config-v1`), so no build of
/// this tree can ask for it again. An edit of rust-toolchain.toml that kept the compiler left
/// a second full generation (3 to 6 GiB) in every lane for three days (2026-12-20). What the
/// builds link cannot say which shards are in use: a cell-cache hit links none.
fn other_pin(shard: &Path, pins: &[String]) -> bool {
    let Ok(config) = fs::read_to_string(shard.join(BODY_CONFIG)) else {
        return false;
    };
    let mut parts = config.splitn(3, '|');
    let (Some(_), Some(pin), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    // As a build writes it, or this is a layout we do not know.
    let known = |open, close| pin.starts_with(open) && pin.ends_with(close);
    (known('[', ']') || known('"', '"')) && !pins.iter().any(|p| p == pin)
}
/// The pins as this tree's own reactos-link records them: the compiler's name, or in a
/// tree from before that the file's bytes. Told by its source, since `prune` also trims other
/// worktrees: judged by this tool's form, every shard an older lane uses would go.
fn tree_pins(worktree: &Path) -> Option<Vec<String>> {
    let read = |f: &str| fs::read_to_string(worktree.join(f)).ok();
    let stable = read("rust-toolchain.toml")?;
    // Only a lane from before i386 user mode moved to the stable pin has one.
    let nightly = read(".rust-nightly");
    let storage = read("sdk/lib/rust/reactos-link/src/body_storage.rs")?;
    if !storage.contains("pub fn compiler(pin: &str)") {
        let files = [Some(stable), nightly].into_iter().flatten();
        return Some(files.map(|t| format!("{:?}", t.as_bytes())).collect());
    }
    let channel = crate::toolchain_pin::parse_channel(&stable)?;
    let names = [Some(channel), nightly.as_deref().map(str::trim)]
        .into_iter()
        .flatten();
    Some(names.map(|name| format!("{name:?}")).collect())
}
/// Nothing left but lock files: what `apply` leaves of a shard.
fn only_locks(dir: &Path) -> bool {
    each_below(dir, &mut |p| {
        if is_lock(p) || real_dir(p) {
            Ok(())
        } else {
            Err(io::Error::other("a file"))
        }
    })
    .is_ok()
}

/// Body-storage shards no build holds right now and whose `.body-storage.lock` (stamped on
/// every acquire) is three days old, or an hour for one of another toolchain pin.
fn idle_body_shards(worktree: &Path, target_root: &Path, now: f64) -> Result<Vec<PathBuf>> {
    let mut dead = Vec::new();
    // Without them no shard is judged by its pin.
    let pins = tree_pins(worktree);
    if !target_root.is_dir() {
        return Ok(dead);
    }
    for entry in sorted_entries(target_root)? {
        if !BODY_SHARD.is_match(&name_of(&entry)) || !real_dir(&entry) {
            continue;
        }
        let lock = entry.join(BODY_LOCK);
        let meta = match fs::metadata(&lock) {
            Ok(m) => m,
            Err(e) if not_found(&e) => continue, // no lock yet: not ours to judge
            Err(e) => return Err(e.into()),
        };
        let unreachable = pins.as_ref().is_some_and(|pins| other_pin(&entry, pins));
        let idle = if unreachable { CARGO_IDLE_FLOOR } else { BODY_SHARD_IDLE_SECONDS };
        if now - mtime(&meta) < idle || only_locks(&entry) {
            continue;
        }
        let handle = match fs::File::open(&lock) {
            Ok(h) => h,
            Err(e) if not_found(&e) => continue,
            Err(e) => return Err(e.into()),
        };
        let fd = handle.as_raw_fd();
        if unsafe { libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::EWOULDBLOCK) {
                continue; // a build holds it right now
            }
            return Err(e.into());
        }
        unsafe { libc::flock(fd, libc::LOCK_UN) };
        dead.push(entry);
    }
    Ok(dead)
}

pub fn plan_worktree(worktree: &Path, now: f64, idle_hours: f64) -> Result<TrimPlan> {
    let mut plan = TrimPlan::default();
    for rel in TARGET_RELDIRS {
        let sub = plan_target(&worktree.join(rel), now, idle_hours)?;
        plan.paths.extend(sub.paths);
        plan.superseded_units += sub.superseded_units;
        plan.adhoc_dirs += sub.adhoc_dirs;
        plan.dead_targets += sub.dead_targets;
        plan.kept_units += sub.kept_units;
    }
    let going: BTreeSet<PathBuf> = plan.paths.iter().map(|(p, _)| p.clone()).collect();
    for p in older_cargos_units(worktree, now, older_idle(idle_hours), &hostlock_dir(), &own_line())? {
        if !p.ancestors().any(|a| going.contains(a)) {
            let sz = size(&p)?;
            plan.paths.push((p.clone(), sz));
            plan.older.insert(p);
        }
    }
    let going: Vec<PathBuf> = plan.paths.iter().map(|(p, _)| p.clone()).collect();
    for d in retired_layouts(worktree, now, idle_hours * 3600.0)? {
        if going.iter().any(|g| *g == d || under(&d, g)) {
            continue;
        }
        // A unit already planned inside a retired dir goes with it.
        plan.paths.retain(|(p, _)| !under(p, &d));
        let sz = size(&d)?;
        plan.paths.push((d, sz));
        plan.retired_dirs += 1;
    }
    // Last guard, over every class: nothing a linked output still names as an input goes.
    // A warm ninja never reruns cargo for an up-to-date cell, so nothing re-stamps the
    // body shard it was built from, and ninja does not track the cargo depfile either:
    // after a six-day fleet park the post-build trim retired shards that
    // build-i386/base/system/services/services.exe.d still listed, and every later smoke of
    // that tree refused its media as unverifiable (batch 207, 2026-11-28).
    // HAND-RUN TOOL TARGETS.
    if let Ok(tools) = sorted_entries(&worktree.join("tools")) {
        for tool in tools {
            let t = tool.join("target");
            if real_dir(&tool) && real_dir(&t) && cargo_idle(&t, now, idle_hours * 3600.0)? {
                let sz = size(&t)?;
                plan.paths.push((t, sz));
                plan.adhoc_dirs += 1;
            }
        }
    }
    // LINT CARGO TREES: scan_bind_all_matches' `cargo check` of the workspace (2.5G),
    // whole once no cargo holds it and it sat idle. It regenerates on the next scan.
    for rel in LINT_CARGO_RELDIRS {
        let t = worktree.join(rel);
        if real_dir(&t) && cargo_idle(&t, now, idle_hours * 3600.0)? {
            let sz = size(&t)?;
            plan.paths.push((t, sz));
            plan.idle_caches += 1;
        }
    }
    for rel in IDLE_CACHE_RELDIRS {
        let d = worktree.join(rel);
        let cutoff = now - idle_hours * 3600.0;
        let idle = match touched_since(&d, cutoff) {
            Ok(t) => !t,
            Err(e) if not_found(&e) => false,
            Err(e) => return Err(e.into()),
        };
        if real_dir(&d) && idle {
            let sz = size(&d)?;
            plan.paths.push((d, sz));
            plan.idle_caches += 1;
        }
    }
    for db in retired_lint_dbs(worktree, now - idle_hours * 3600.0)? {
        let sz = size(&db)?;
        plan.paths.push((db, sz));
        plan.idle_caches += 1;
    }
    // Tool targets still in use: whatever is not already going whole as an idle cache.
    let whole: Vec<PathBuf> = plan.paths.iter().map(|(p, _)| p.clone()).collect();
    for root in tool_target_roots(worktree)? {
        if whole.iter().any(|g| *g == root || under(&root, g)) {
            continue;
        }
        let sub = plan_tool_target(&root, now, idle_hours)?;
        for (p, sz) in sub.paths {
            if !whole.iter().any(|g| under(&p, g)) {
                plan.paths.push((p, sz));
            }
        }
        plan.superseded_units += sub.superseded_units;
        plan.stale_incremental += sub.stale_incremental;
        plan.kept_units += sub.kept_units;
    }
    for (p, sz) in plan_unregistered(worktree, now, idle_hours)? {
        if !whole.iter().any(|g| under(&p, g)) {
            plan.unregistered.insert(p.clone());
            plan.paths.push((p, sz));
        }
    }
    let linked = linked_inputs(worktree);
    plan.paths.retain(|(p, _)| !names_an_input(&linked, p));
    let left: BTreeSet<&PathBuf> = plan.paths.iter().map(|(p, _)| p).collect();
    plan.older.retain(|p| left.contains(p));
    Ok(plan)
}

/// Facts databases of Python lints this tree no longer has: they became Rust rules, and nothing
/// opens the files again (24 GB in 8 trees, untouched since 2026-10-17). One whose
/// `tools/<name>.py` is still there stays, and so does every other database in that folder.
fn retired_lint_dbs(worktree: &Path, cutoff: f64) -> Result<Vec<PathBuf>> {
    let dir = worktree.join(".cache/vibeos-lint");
    let mut dead = Vec::new();
    if !dir.is_dir() {
        return Ok(dead);
    }
    for f in sorted_entries(&dir)? {
        let name = name_of(&f);
        let Some(lint) = LINT_DB.captures(&name).map(|c| c[1].to_owned()) else {
            continue;
        };
        let meta = match fs::symlink_metadata(&f) {
            Ok(m) => m,
            Err(e) if not_found(&e) => continue,
            Err(e) => return Err(e.into()),
        };
        if meta.is_file() && mtime(&meta) < cutoff && !worktree.join(format!("tools/{lint}.py")).exists() {
            dead.push(f);
        }
    }
    Ok(dead)
}

/// Cargo-target paths that the cargo link depfiles in this worktree's build dirs
/// (`<out>.d` / `<out>.cargo.d`, written by add_cargo_module) list as inputs, mapped back to
/// this worktree (they may be spelled at the canonical /tmp/vibeos mount).
pub fn linked_inputs(worktree: &Path) -> BTreeSet<PathBuf> {
    let mut out = BTreeSet::new();
    for arch in ARCHES {
        let build = worktree.join(format!("build-{arch}"));
        let _ = each_below(&build, &mut |p| {
            if !name_of(p).ends_with(".d") {
                return Ok(());
            }
            let Ok(m) = fs::symlink_metadata(p) else {
                return Ok(());
            };
            if !m.is_file() || m.len() > 16 << 20 {
                return Ok(());
            }
            let Ok(text) = fs::read_to_string(p) else {
                return Ok(());
            };
            for word in text.split_whitespace() {
                let word = word.trim_end_matches(':');
                for rel in TARGET_RELDIRS {
                    if let Some(i) = word.find(&format!("/{rel}/")) {
                        out.insert(worktree.join(&word[i + 1..]));
                    }
                }
            }
            Ok(())
        });
    }
    out
}
/// Whether `path` is one of `inputs` or contains one.
fn names_an_input(inputs: &BTreeSet<PathBuf>, path: &Path) -> bool {
    inputs
        .range(path.to_path_buf()..)
        .next()
        .is_some_and(|i| i.starts_with(path))
}

/// rustconv `port`'s shared state root (RUSTCONV_PORT_STATE overrides).
pub fn port_state_root() -> PathBuf {
    std::env::var_os("RUSTCONV_PORT_STATE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("vibeos-rust-staging/port")
        })
}

/// Idle `<stem>/target-*` cargo dirs under the port state root, each going whole.
pub fn plan_port_staging(root: &Path, now: f64, idle_hours: f64) -> Result<TrimPlan> {
    let mut plan = TrimPlan::default();
    if !root.is_dir() {
        return Ok(plan);
    }
    for stem in sorted_entries(root)? {
        if !real_dir(&stem) {
            continue;
        }
        for t in sorted_entries(&stem)? {
            if !name_of(&t).starts_with("target-") || !real_dir(&t) {
                continue;
            }
            if !cargo_idle(&t, now, idle_hours * 3600.0)? {
                continue;
            }
            let sz = size(&t)?;
            plan.paths.push((t, sz));
            plan.adhoc_dirs += 1;
        }
    }
    Ok(plan)
}

/// The default size cap of the fleet-shared lint facts store (`vibeos-lint` `facts_store`):
/// probe diagnostics and feature resolutions, a few KiB each. A lane's full set is tens of
/// MiB, so this holds many lanes' worth while the host is short of disk.
pub const LINT_FACTS_CAP: u64 = 2 << 30;

/// Evict the lint facts store (`<fleet root>/lint-facts`) down to `cap` bytes, least
/// recently used first (a hit bumps an entry's mtime), plus temp files a dead writer left
/// (over an hour old). Every entry is a cache of a pure function of content, so evicting
/// one only costs its recomputation.
pub fn plan_lint_facts(root: &Path, now: f64, cap: u64) -> Result<TrimPlan> {
    let mut plan = TrimPlan::default();
    if !root.is_dir() {
        return Ok(plan);
    }
    let mut files: Vec<(f64, PathBuf, u64)> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for p in sorted_entries(&d)? {
            let m = match fs::symlink_metadata(&p) {
                Ok(m) => m,
                Err(e) if not_found(&e) => continue,
                Err(e) => return Err(e.into()),
            };
            if m.is_dir() {
                stack.push(p);
            } else if m.is_file() {
                let age = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0.0, |d| d.as_secs_f64());
                files.push((age, p, m.len()));
            }
        }
    }
    files.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut total: u64 = files.iter().map(|f| f.2).sum();
    for (mtime, p, len) in files {
        let stale_tmp = name_of(&p).ends_with(".tmp") && now - mtime > 3600.0;
        if total <= cap && !stale_tmp {
            continue;
        }
        total -= len;
        plan.paths.push((p, len));
        plan.idle_caches += 1;
    }
    Ok(plan)
}

/// Delete a plan's paths: (bytes freed, failure lines). Never follows a symlink out of
/// `root`; a path that resolves outside it is refused, not deleted.
/// What `apply` did: bytes freed, paths it failed to remove, and profiles it skipped
/// because a cargo build held them.
pub struct Applied {
    pub freed: u64,
    pub failures: Vec<String>,
    pub busy: Vec<String>,
}

/// The cargo profile dir a planned unit path lives in (`<profile>/deps/libx-<hash>.rlib`,
/// `<profile>/.fingerprint/x-<hash>`), whose `.cargo-lock` a running cargo holds.
/// So is that of a unit's own dir in 1.100's layout, `<profile>/build/<pkg>/<hash>`.
fn unit_profile(p: &Path) -> Option<&Path> {
    let sub = p.parent()?;
    let own_dir = || {
        let build = sub.parent()?;
        (UNIT_DIR.is_match(&name_of(p)) && name_of(build) == "build").then_some(build)
    };
    let sub = if HASHED_SUBDIRS.contains(&name_of(sub).as_str()) {
        sub
    } else {
        own_dir()?
    };
    sub.parent()
        .filter(|prof| prof.join(".cargo-lock").is_file())
}

pub fn apply(root: &Path, plan: &TrimPlan) -> Result<Applied> {
    // A root removed since planning (a lane removed its worktree) has nothing left to free.
    let root = match fs::canonicalize(root) {
        Ok(r) => r,
        Err(e) if not_found(&e) => {
            return Ok(Applied {
                freed: 0,
                failures: Vec::new(),
                busy: Vec::new(),
            });
        }
        Err(e) => return Err(e.into()),
    };
    let (mut freed, mut failures) = (0, Vec::new());
    // Profile dir -> its held lock, or None when a build holds it. Held until we return, so
    // no cargo starts in a profile while units are leaving it.
    let mut locks: BTreeMap<PathBuf, Option<Held>> = BTreeMap::new();
    let mut busy_dirs = Vec::new();
    // A build may have started since the plan was made.
    let building = !plan.older.is_empty() && builds_elsewhere(&root, &hostlock_dir(), &own_line())?;
    if building {
        busy_dirs.push(format!("{} (an older cargo's units)", root.display()));
    }
    for (p, sz) in &plan.paths {
        if plan.older.contains(p) && (building || !idle_for(p, now(), CARGO_IDLE_FLOOR).unwrap_or(false)) {
            continue;
        }
        if let Some(prof) = unit_profile(p) {
            let lock = locks.entry(prof.to_owned()).or_insert_with(|| {
                let f = fs::File::options()
                    .read(true)
                    .write(true)
                    .open(prof.join(".cargo-lock"))
                    .ok()?;
                f.try_lock().ok().map(|()| Held(f))
            });
            if lock.is_none() {
                continue;
            }
            // Registered since the plan was made: a cargo has built it again.
            if plan.unregistered.contains(p) {
                let name = name_of(p);
                let hash = HASH.captures(&name).map(|m| m[1].to_owned());
                let again = fs::read_dir(prof.join(".fingerprint"))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .any(|e| HASH.captures(&name_of(&e.path())).map(|m| m[1].to_owned()) == hash);
                if again || p.join("fingerprint").exists() {
                    continue;
                }
            }
        }
        let resolved = match fs::canonicalize(p) {
            Ok(r) => r,
            Err(e) if not_found(&e) => continue,
            Err(e) => {
                failures.push(format!("{}: {e}", p.display()));
                continue;
            }
        };
        if !under(&resolved, &root) {
            failures.push(format!(
                "{}: resolves outside {}",
                p.display(),
                root.display()
            ));
            continue;
        }
        let whole = if real_dir(p) && unit_profile(p).is_none() {
            let mut locks = cargo_locks(p);
            // A build holds the shard's own lock before cargo takes any.
            locks.extend(Some(p.join(BODY_LOCK)).filter(|l| l.is_file()));
            locks
        } else {
            vec![]
        };
        let held = if whole.is_empty() {
            None
        } else {
            match take_locks(&whole) {
                Some(h) => Some(h),
                None => {
                    busy_dirs.push(p.display().to_string());
                    continue;
                }
            }
        };
        let removed = if held.is_some() {
            empty_but_locks(p)
        } else if real_dir(p) {
            fs::remove_dir_all(p)
        } else {
            fs::remove_file(p)
        };
        match removed {
            Ok(()) => freed += sz,
            Err(e) if not_found(&e) => {}
            Err(e) => failures.push(format!("{}: {e}", p.display())),
        }
    }
    let mut busy: Vec<String> = locks
        .iter()
        .filter(|(_, l)| l.is_none())
        .map(|(prof, _)| prof.display().to_string())
        .collect();
    busy.extend(busy_dirs);
    Ok(Applied {
        freed,
        failures,
        busy,
    })
}

fn path_arg(a: &Value, k: &str) -> Result<PathBuf> {
    a[k].as_str()
        .map(PathBuf::from)
        .ok_or_else(|| Error::new(format!("missing {k}")))
}
fn idle_arg(a: &Value) -> Result<f64> {
    let idle = a["idle_hours"].as_f64().unwrap_or(24.0);
    if !idle.is_finite() || idle < 0.0 {
        return Err("idle_hours must be finite and nonnegative".into());
    }
    Ok(idle)
}
pub fn dispatch(request: &Value) -> Result<Value> {
    let a = &request["kwargs"];
    let now = a["now"].as_f64().unwrap_or_else(now);
    match request["op"].as_str().unwrap_or("") {
        "trim_plan_target" => {
            Ok(plan_target(&path_arg(a, "target_root")?, now, idle_arg(a)?)?.to_json())
        }
        "trim_plan_worktree" => {
            Ok(plan_worktree(&path_arg(a, "worktree")?, now, idle_arg(a)?)?.to_json())
        }
        "trim_plan_port_staging" => {
            let root = a["root"]
                .as_str()
                .map_or_else(port_state_root, PathBuf::from);
            let mut v = plan_port_staging(&root, now, idle_arg(a)?)?.to_json();
            v["root"] = json!(root);
            Ok(v)
        }
        "trim_plan_lint_facts" => {
            let root = path_arg(a, "root")?;
            let cap = a["cap_bytes"].as_u64().unwrap_or(LINT_FACTS_CAP);
            let mut v = plan_lint_facts(&root, now, cap)?.to_json();
            v["root"] = json!(root);
            Ok(v)
        }
        "trim_apply" => {
            let done = apply(&path_arg(a, "root")?, &TrimPlan::from_json(&a["plan"])?)?;
            Ok(json!({"freed":done.freed,"failures":done.failures,"busy":done.busy}))
        }
        op => Err(format!("unknown trim operation {op}").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn lint_facts_evicts_least_recently_used_down_to_the_cap() {
        let t = std::env::temp_dir().join(format!("trim-lint-facts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&t);
        let now = std::time::SystemTime::now();
        let mk = |rel: &str, len: usize, age_s: u64| {
            let p = t.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, vec![b'x'; len]).unwrap();
            fs::File::options()
                .write(true)
                .open(&p)
                .unwrap()
                .set_modified(now - std::time::Duration::from_secs(age_s))
                .unwrap();
        };
        mk("ns/aa/old.json", 100, 300);
        mk("ns/bb/mid.json", 100, 200);
        mk("ns/cc/new.json", 100, 100);
        mk("ns/cc/.new.json.9.tmp", 1, 7200);
        let at = now
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let names = |p: &TrimPlan| p.paths.iter().map(|x| name_of(&x.0)).collect::<Vec<_>>();
        // 301 bytes, cap 250: the stale tmp and the least recently used entry go.
        let p = plan_lint_facts(&t, at, 250).unwrap();
        assert_eq!(names(&p), [".new.json.9.tmp", "old.json"]);
        assert_eq!(p.paths.iter().map(|x| x.1).sum::<u64>(), 101);
        assert_eq!(
            names(&plan_lint_facts(&t, at, 1000).unwrap()),
            [".new.json.9.tmp"]
        );
        assert!(plan_lint_facts(&t.join("absent"), at, 0)
            .unwrap()
            .paths
            .is_empty());
        let _ = fs::remove_dir_all(&t);
    }

    /// A unit as cargo leaves it: `.fingerprint/<pkg>-<dir>/<kind>-<pkg>{,.json}` holding
    /// its own fingerprint hash and its deps, plus a `deps/` output, all `age_s` old.
    fn unit(prof: &Path, pkg: &str, dir: &str, hash: u64, kind: &str, deps: &[u64], age_s: f64) {
        let fp = prof.join(format!(".fingerprint/{pkg}-{dir}"));
        fs::create_dir_all(&fp).unwrap();
        let deps: Vec<Value> = deps.iter().map(|h| json!([1, "dep", false, h])).collect();
        let id = json!({"target": 7, "path": 9, "profile": 3, "features": "[]",
                        "compile_kind": 0, "rustc": 1, "deps": deps});
        fs::write(fp.join(format!("{kind}-{pkg}.json")), id.to_string()).unwrap();
        fs::write(fp.join(format!("{kind}-{pkg}")), fingerprint_hex(hash)).unwrap();
        fs::create_dir_all(prof.join("deps")).unwrap();
        let out = prof.join(format!("deps/lib{pkg}-{dir}.rlib"));
        fs::write(&out, "").unwrap();
        fs::write(prof.join(".cargo-lock"), "").unwrap();
        let at = SystemTime::now() - std::time::Duration::from_secs_f64(age_s);
        for f in [
            fp.join(format!("{kind}-{pkg}.json")),
            fp.join(format!("{kind}-{pkg}")),
            out,
        ] {
            fs::File::options()
                .write(true)
                .open(&f)
                .unwrap()
                .set_modified(at)
                .unwrap();
        }
        fs::File::open(&fp).unwrap().set_modified(at).unwrap();
    }

    /// The same unit as cargo 1.100 leaves it, all in `build/<pkg>/<dir>`.
    fn own_dir(prof: &Path, pkg: &str, dir: &str, hash: u64, deps: &[u64], age_s: f64) -> PathBuf {
        let old = tempfile::tempdir().unwrap();
        unit(old.path(), pkg, dir, hash, "lib", deps, age_s);
        let own = prof.join(format!("build/{pkg}/{dir}"));
        fs::create_dir_all(own.join("out")).unwrap();
        fs::write(prof.join(".cargo-lock"), "").unwrap();
        let rlib = format!("lib{pkg}-{dir}.rlib");
        // `rename` keeps a file's age, but a dir's own is the move's.
        fs::rename(
            old.path().join(format!(".fingerprint/{pkg}-{dir}")),
            own.join("fingerprint"),
        )
        .unwrap();
        fs::rename(
            old.path().join("deps").join(&rlib),
            own.join("out").join(rlib),
        )
        .unwrap();
        for d in ["fingerprint", "out", ""] {
            age(&own.join(d), age_s);
        }
        own
    }
    fn planned(target: &Path) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = plan_target(target, now(), 24.0)
            .unwrap()
            .paths
            .into_iter()
            .map(|p| p.0)
            .collect();
        v.sort();
        v
    }

    #[test]
    fn cargo_1_100s_layout_loses_a_replaced_unit_and_keeps_a_linked_one() {
        let t = tempfile::tempdir().unwrap();
        let prof = t.path().join("x86_64-pc-windows-gnu/release");
        let new = own_dir(&prof, "l", DIR_A, 0x11, &[], 0.0);
        let twin = own_dir(&prof, "l", DIR_B, 0x22, &[], 3.0 * DAY);
        let cell = own_dir(&prof, "b", DIR_C, 0x33, &[0x22], 3.0 * DAY);
        assert_eq!(planned(t.path()), Vec::<PathBuf>::new());
        fs::remove_dir_all(&cell).unwrap();
        assert_eq!(planned(t.path()), vec![twin.clone()]);

        let plan = plan_target(t.path(), now(), 24.0).unwrap();
        let cargo = fs::File::open(prof.join(".cargo-lock")).unwrap();
        cargo.lock_shared().unwrap(); // as cargo 1.100 holds it for a whole build
        assert_eq!(apply(t.path(), &plan).unwrap().busy.len(), 1);
        assert!(twin.exists());
        cargo.unlock().unwrap();
        let done = apply(t.path(), &plan).unwrap();
        assert!(done.failures.is_empty() && done.freed > 0);
        assert!(!twin.exists() && new.exists());
    }

    #[test]
    fn what_an_older_cargo_left_beside_1_100s_units_goes_once_all_of_it_is_idle() {
        let t = tempfile::tempdir().unwrap();
        let prof = t.path().join("release");
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 3.0 * DAY);
        unit(&prof, "m", DIR_B, 0x22, "lib", &[0x11], 60.0);
        assert_eq!(planned(t.path()), Vec::<PathBuf>::new());
        let new = own_dir(&prof, "z", DIR_C, 0x33, &[], 3.0 * DAY);
        assert_eq!(
            planned(t.path()),
            Vec::<PathBuf>::new(),
            "an older cargo still builds here"
        );
        unit(&prof, "m", DIR_B, 0x22, "lib", &[0x11], 3.0 * DAY);
        let want: Vec<PathBuf> = [
            format!(".fingerprint/l-{DIR_A}"),
            format!(".fingerprint/m-{DIR_B}"),
            format!("deps/libl-{DIR_A}.rlib"),
            format!("deps/libm-{DIR_B}.rlib"),
        ]
        .map(|p| prof.join(p))
        .into();
        assert_eq!(planned(t.path()), want);
        let plan = plan_target(t.path(), now(), 24.0).unwrap();
        assert!(apply(t.path(), &plan).unwrap().failures.is_empty());
        assert!(new.exists());
    }

    /// A worktree pinned to `channel` with two cells' own dirs, neither ever built in by 1.100:
    /// one as an older cargo left it, one whose register a seed dropped. And the paths to go.
    fn older_tree(wt: &Path, channel: &str) -> [PathBuf; 3] {
        let target = wt.join("sdk/lib/rust/target");
        let [idle, seeded] = ["cell-1", "cell-2"].map(|c| target.join(c).join("release"));
        unit(&idle, "l", DIR_A, 0x11, "lib", &[], 3.0 * DAY);
        unit(&seeded, "m", DIR_B, 0x22, "lib", &[], 3.0 * DAY);
        fs::remove_dir_all(seeded.join(".fingerprint")).unwrap();
        for prof in [&idle, &seeded] {
            fs::write(prof.join(".cargo-lock"), "").unwrap();
            fs::write(prof.join("libl.rlib"), "what the build reads").unwrap();
        }
        fs::write(wt.join("rust-toolchain.toml"), format!("channel = \"{channel}\"\n")).unwrap();
        [
            idle.join(format!(".fingerprint/l-{DIR_A}")),
            idle.join(format!("deps/libl-{DIR_A}.rlib")),
            seeded.join(format!("deps/libm-{DIR_B}.rlib")),
        ]
    }
    fn going(wt: &Path) -> Vec<PathBuf> {
        let plan = plan_worktree(wt, now(), 24.0).unwrap();
        assert_eq!(TrimPlan::from_json(&plan.to_json()).unwrap(), plan);
        let mut v: Vec<_> = plan.paths.into_iter().map(|p| p.0).collect();
        v.sort();
        v
    }
    const NOTHING: Vec<PathBuf> = Vec::new();

    #[test]
    fn a_tree_pinned_to_1_100_keeps_no_idle_units_of_an_older_cargo() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        for older in ["", "1.92.0", "1.99.9", "nightly-2026-12-01"] {
            older_tree(wt, older);
            assert_eq!(going(wt), NOTHING, "{older}");
        }
        assert_eq!(older_tree(wt, "2.0.0").to_vec(), going(wt));
        let want = older_tree(wt, "1.100.1");
        let new = own_dir(&wt.join("sdk/lib/rust/target/cell-2/release"), "z", DIR_C, 0x44, &[], 3.0 * DAY);
        // What a build's depfile still lists stays, whatever the pin.
        fs::create_dir_all(wt.join("build-amd64")).unwrap();
        let d = wt.join("build-amd64/x.dll.d");
        fs::write(&d, format!("x.dll: /tmp/vibeos/sdk/lib/rust/target/cell-1/release/deps/libl-{DIR_A}.rlib\n")).unwrap();
        assert_eq!(going(wt), [want[0].clone(), want[2].clone()]);
        fs::remove_file(d).unwrap();
        assert_eq!(going(wt), want);
        let plan = plan_worktree(wt, now(), 24.0).unwrap();
        // Used again between the plan and the deletion: it stays.
        age(&want[1], 60.0);
        assert!(apply(wt, &plan).unwrap().failures.is_empty());
        assert_eq!(want.each_ref().map(|p| p.exists()), [false, true, false]);
        age(&want[1], 3.0 * DAY);
        assert!(apply(wt, &plan).unwrap().failures.is_empty());
        assert!(!want[1].exists() && new.exists());
        assert!(["cell-1", "cell-2"].iter().all(|c| wt.join("sdk/lib/rust/target").join(c).join("release/libl.rlib").exists()));
    }

    #[test]
    fn one_young_file_of_an_older_cargo_keeps_all_of_them() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let want = older_tree(wt, "1.100.1");
        assert_eq!(going(wt), want);
        // In the other target root, too.
        let other = wt.join("ntoskrnl/rust-kernel-target/cell-3/release");
        unit(&other, "n", DIR_C, 0x33, "lib", &[], 23.0 * 3600.0);
        fs::write(other.join(".cargo-lock"), "").unwrap();
        assert_eq!(going(wt), NOTHING);
        // Nor with the short window of a short disk.
        assert!(plan_worktree(wt, now(), 3.0).unwrap().older.is_empty());
    }

    #[test]
    fn a_build_under_way_keeps_all_an_older_cargo_left() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let want = older_tree(wt, "1.100.1");
        // A cargo at work in one profile.
        let cargo = fs::File::options()
            .write(true)
            .open(wt.join("sdk/lib/rust/target/cell-2/release/.cargo-lock"))
            .unwrap();
        cargo.lock().unwrap();
        assert_eq!(going(wt), NOTHING);
        cargo.unlock().unwrap();
        // A build between two cargos holds only its build dir's lock.
        let locks = tempfile::tempdir().unwrap();
        fs::create_dir_all(wt.join("build-arm64")).unwrap();
        let key = fs::canonicalize(wt.join("build-arm64")).unwrap();
        let slug = {
            use sha1::Digest as _;
            format!("{:x}", sha1::Sha1::digest(key.display().to_string().as_bytes()))
        };
        let lock = fs::File::create(locks.path().join(format!("builddir-{}", &slug[..16]))).unwrap();
        let plan = |own: &[u32]| {
            let mut v = older_cargos_units(wt, now(), DAY, locks.path(), own).unwrap();
            v.sort();
            v
        };
        assert_eq!(plan(&[]), want);
        lock.lock().unwrap();
        assert_eq!(plan(&[]), NOTHING, "somebody else's build");
        assert_eq!(plan(&own_line()), want, "the build this trim ends");
    }

    #[test]
    fn a_worktree_that_is_off_limits_keeps_what_an_older_cargo_left() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(off_limits_trees(), ["vibeos-gicv3", "vibeos-unsafe"]);
        for tree in off_limits_trees() {
            // Under its own name, and at the path builds run at, where only git's file names it.
            for dir in [tree, "vibeos"] {
                let wt = t.path().join(tree).join(dir);
                fs::create_dir_all(&wt).unwrap();
                let want = older_tree(&wt, "1.100.1");
                let git = |name: &str| fs::write(wt.join(".git"), format!("gitdir: /x/.git/worktrees/{name}\n")).unwrap();
                git(tree);
                assert_eq!(going(&wt), NOTHING, "{tree} at {dir}");
                if dir == "vibeos" {
                    git("vibeos-lint");
                    assert_eq!(going(&wt), want);
                }
            }
        }
    }

    #[test]
    fn a_1_100_unit_dir_without_its_fingerprint_goes_unless_cargo_builds_it_again() {
        let t = tempfile::tempdir().unwrap();
        let prof = t.path().join(".cache/vibeos-lint/flavor-target/release");
        let live = own_dir(&prof, "live", DIR_A, 0x11, &[], 5.0 * DAY);
        let dead = own_dir(&prof, "dead", DIR_B, 0x22, &[], 5.0 * DAY);
        let fresh = own_dir(&prof, "fresh", DIR_C, 0x33, &[], 60.0);
        for (dir, days) in [(&dead, 5.0), (&fresh, 0.0)] {
            fs::remove_dir_all(dir.join("fingerprint")).unwrap();
            age(dir, days * DAY);
        }
        assert_eq!(unregistered(t.path()), [DIR_B]);
        let plan = plan_worktree(t.path(), now(), 24.0).unwrap();
        fs::create_dir(dead.join("fingerprint")).unwrap();
        apply(t.path(), &plan).unwrap();
        assert!(dead.exists());
        fs::remove_dir(dead.join("fingerprint")).unwrap();
        apply(t.path(), &plan).unwrap();
        assert!(!dead.exists() && live.exists() && fresh.exists());
    }

    fn planned_units(target: &Path) -> Vec<String> {
        let plan = plan_target(target, now(), 24.0).unwrap();
        let mut v: Vec<String> = plan
            .paths
            .iter()
            .filter(|(p, _)| p.parent().is_some_and(|d| name_of(d) == ".fingerprint"))
            .map(|(p, _)| name_of(p))
            .collect();
        v.sort();
        v
    }

    const DAY: f64 = 86400.0;
    const DIR_A: &str = "aaaaaaaaaaaaaaaa";
    const DIR_B: &str = "bbbbbbbbbbbbbbbb";
    const DIR_C: &str = "cccccccccccccccc";

    /// The names planned from `deps/` and `build/`, after checking the plan survives JSON.
    fn unregistered(wt: &Path) -> Vec<String> {
        let plan = plan_worktree(wt, now(), 24.0).unwrap();
        assert_eq!(TrimPlan::from_json(&plan.to_json()).unwrap(), plan);
        plan.unregistered.iter().map(|p| name_of(p)).collect()
    }
    fn age(p: &Path, seconds: f64) {
        let at = SystemTime::now() - std::time::Duration::from_secs_f64(seconds);
        fs::File::open(p).unwrap().set_modified(at).unwrap();
    }

    #[test]
    fn output_that_cargos_register_no_longer_names_goes_and_registered_output_stays() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        // Not one of the named tool targets: every cargo profile under .cache counts.
        let prof = wt.join(".cache/vibeos-lint/flavor-target/i686-pc-windows-gnu/release");
        unit(&prof, "live", DIR_A, 0x11, "lib", &[], 5.0 * DAY);
        unit(&prof, "dead", DIR_B, 0x22, "lib", &[], 5.0 * DAY);
        unit(&prof, "new", DIR_C, 0x33, "lib", &[], 60.0);
        for (pkg, dir) in [("dead", DIR_B), ("new", DIR_C)] {
            fs::remove_dir_all(prof.join(format!(".fingerprint/{pkg}-{dir}"))).unwrap();
        }
        for (dir, old) in [(DIR_A, 5.0), (DIR_B, 5.0)] {
            let b = prof.join(format!("build/x-{dir}"));
            fs::create_dir_all(&b).unwrap();
            age(&b, old * DAY);
        }
        fs::write(prof.join("deps/no-hash.txt"), "").unwrap();
        let want = [format!("x-{DIR_B}"), format!("libdead-{DIR_B}.rlib")];
        assert_eq!(unregistered(wt), want);

        let plan = plan_worktree(wt, now(), 24.0).unwrap();
        let dead = prof.join(format!("deps/libdead-{DIR_B}.rlib"));
        // A cargo at work in the profile: nothing goes.
        let lock = fs::File::options().write(true).open(prof.join(".cargo-lock")).unwrap();
        lock.lock().unwrap();
        assert_eq!(apply(wt, &plan).unwrap().busy.len(), 1);
        assert!(dead.exists());
        lock.unlock().unwrap();
        // Built again between the plan and the deletion: it stays.
        let back = prof.join(format!(".fingerprint/dead-{DIR_B}"));
        fs::create_dir_all(&back).unwrap();
        apply(wt, &plan).unwrap();
        assert!(dead.exists());
        fs::remove_dir_all(back).unwrap();
        assert!(apply(wt, &plan).unwrap().failures.is_empty());
        assert!(!dead.exists() && prof.join(format!("deps/liblive-{DIR_A}.rlib")).exists());
        assert!(unregistered(wt).is_empty());
    }

    #[test]
    fn without_a_register_only_what_a_seed_left_behind_goes() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let prof = wt.join(".cache/vibeos-codegen/target/debug");
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 5.0 * DAY);
        let reg = prof.join(".fingerprint");
        assert!(unregistered(wt).is_empty(), "registered");
        // An entry this rule cannot read, an empty register, none at all: nothing goes.
        fs::rename(reg.join(format!("l-{DIR_A}")), reg.join("l")).unwrap();
        assert!(unregistered(wt).is_empty(), "unreadable");
        fs::remove_dir(reg.join("l")).or_else(|_| fs::remove_dir_all(reg.join("l"))).unwrap();
        assert!(unregistered(wt).is_empty(), "empty");
        fs::remove_dir(&reg).unwrap();
        assert!(unregistered(wt).is_empty(), "missing, and no seed says why");
        // The seed says so, for what was there before it.
        let marker = wt.join(REGISTER_DROPPED);
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(&marker, "commit").unwrap();
        age(&marker, 6.0 * DAY);
        assert!(unregistered(wt).is_empty(), "newer than the seed");
        age(&marker, 60.0);
        assert_eq!(unregistered(wt), [format!("libl-{DIR_A}.rlib")]);
        // Cargo 1.100's own units beside it change nothing; a layout nobody knows does.
        own_dir(&prof, "n", DIR_B, 0x22, &[], 5.0 * DAY);
        assert_eq!(unregistered(wt), [format!("libl-{DIR_A}.rlib")]);
        fs::create_dir_all(prof.join("build/l/not-a-hash")).unwrap();
        assert!(unregistered(wt).is_empty(), "unknown layout");
    }

    #[test]
    fn a_live_tool_target_loses_only_superseded_units_and_idle_incremental_dirs() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let root = wt.join(".cache/vibeos-codegen/target");
        let prof = root.join("debug");
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 0.0); // the live unit
        unit(&prof, "l", DIR_B, 0x22, "lib", &[], 3.0 * DAY); // superseded by it
        let old_inc = prof.join("incremental/vibeos_codegen-0bguj1u5ue6o9");
        let new_inc = prof.join("incremental/vibeos_codegen-3rrtooxtjjatc");
        for (d, age) in [(&old_inc, 3.0 * DAY), (&new_inc, 0.0)] {
            fs::create_dir_all(d.join("s-x")).unwrap();
            let f = d.join("s-x/dep-graph.bin");
            fs::write(&f, b"abc").unwrap();
            let at = SystemTime::now() - std::time::Duration::from_secs_f64(age);
            fs::File::options()
                .write(true)
                .open(&f)
                .unwrap()
                .set_modified(at)
                .unwrap();
            fs::File::open(d.join("s-x"))
                .unwrap()
                .set_modified(at)
                .unwrap();
            fs::File::open(d).unwrap().set_modified(at).unwrap();
        }
        // An idle release/ build in the same tree is still that tool's live profile: the
        // ad-hoc class (which would take `debug/` or a triple dir whole) never applies.
        unit(
            &root.join("release"),
            "r",
            DIR_C,
            0x33,
            "lib",
            &[],
            5.0 * DAY,
        );
        let plan = plan_worktree(wt, now(), 24.0).unwrap();
        let mut got: Vec<PathBuf> = plan.paths.iter().map(|(p, _)| p.clone()).collect();
        got.sort();
        assert_eq!(
            got,
            vec![
                prof.join(format!(".fingerprint/l-{DIR_B}")),
                prof.join(format!("deps/libl-{DIR_B}.rlib")),
                old_inc.clone(),
            ]
        );
        assert_eq!(
            (
                plan.superseded_units,
                plan.stale_incremental,
                plan.adhoc_dirs
            ),
            (1, 1, 0)
        );
        assert_eq!(
            TrimPlan::from_json(&plan.to_json())
                .unwrap()
                .stale_incremental,
            1
        );
        // A tool target already going whole as an idle cache is not planned twice.
        let lint = wt.join(".cache/vibeos-lint/test-target/debug");
        unit(&lint, "q", DIR_A, 0x44, "lib", &[], 3.0 * DAY);
        unit(&lint, "q", DIR_B, 0x55, "lib", &[], 4.0 * DAY);
        let plan = plan_worktree(wt, now() + 3.0 * DAY, 24.0).unwrap();
        let lint_root = wt.join(".cache/vibeos-lint/test-target");
        assert!(plan.paths.iter().any(|(p, _)| *p == lint_root));
        assert!(!plan.paths.iter().any(|(p, _)| under(p, &lint_root)));
    }

    #[test]
    fn a_tool_whose_profile_changed_loses_the_old_set_and_a_build_scripts_twin_stays() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let prof = wt.join(".cache/vibeos-lint/test-target/debug");
        let old = |pkg: &str, dir: &str, kind: &str| {
            let js = prof.join(format!(".fingerprint/{pkg}-{dir}/{kind}-{pkg}.json"));
            let at = fs::metadata(&js).unwrap().modified().unwrap();
            let text = fs::read_to_string(&js).unwrap();
            fs::write(&js, text.replace("\"profile\":3", "\"profile\":4")).unwrap();
            fs::File::options().write(true).open(&js).unwrap().set_modified(at).unwrap();
        };
        let [d, e] = ["dddddddddddddddd", "eeeeeeeeeeeeeeee"];
        // Before the edit: the tool and its dependency. After it: both again.
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 3.0 * DAY);
        unit(&prof, "t", DIR_B, 0x22, "bin", &[0x11], 3.0 * DAY);
        old("l", DIR_A, "lib");
        old("t", DIR_B, "bin");
        unit(&prof, "l", DIR_C, 0x33, "lib", &[], 0.0);
        unit(&prof, "t", d, 0x44, "bin", &[0x33, 0x66], 0.0);
        // The dependency as the build script links it, untouched by the edit.
        unit(&prof, "l", e, 0x55, "lib", &[], 3.0 * DAY);
        old("l", e, "lib");
        unit(&prof, "s", "ffffffffffffffff", 0x66, "build-script", &[0x55], 3.0 * DAY);
        let plan = plan_worktree(wt, now(), 24.0).unwrap();
        let mut got: Vec<String> = plan.paths.iter().map(|(p, _)| name_of(p)).collect();
        got.sort();
        assert_eq!(
            got,
            [
                format!("l-{DIR_A}"),
                format!("libl-{DIR_A}.rlib"),
                format!("libt-{DIR_B}.rlib"),
                format!("t-{DIR_B}"),
            ]
        );
        // The OS's target keeps both: its cells build one crate under two profiles.
        assert!(replaced(&prof, now(), DAY, &IDENTITY)
            .unwrap()
            .iter()
            .all(|h| h != DIR_B));
    }

    #[test]
    fn a_twin_another_cell_still_links_is_kept_and_an_orphan_twin_goes() {
        // The 2026-12-03 flake: cells a and b share a shard; b's `l` differs from a's only in
        // deps, so it shares a's identity, and b went unrebuilt for three days.
        let t = tempfile::tempdir().unwrap();
        let prof = t.path().join("i686-pc-windows-gnu/release");
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 0.0); // a's, fresh
        unit(&prof, "l", DIR_B, 0x22, "lib", &[], 3.0 * DAY); // b's, idle
        unit(&prof, "b", DIR_C, 0x33, "bin", &[0x22], 3.0 * DAY);
        assert_eq!(planned_units(t.path()), Vec::<String>::new());
        assert_eq!(plan_target(t.path(), now(), 24.0).unwrap().kept_units, 1);
        // With no cell naming it, the same twin really is superseded.
        fs::remove_dir_all(prof.join(format!(".fingerprint/b-{DIR_C}"))).unwrap();
        assert_eq!(planned_units(t.path()), vec![format!("l-{DIR_B}")]);
        assert_eq!(plan_target(t.path(), now(), 24.0).unwrap().kept_units, 0);
    }

    #[test]
    fn a_reference_from_another_profile_keeps_the_unit_and_so_does_a_chain() {
        // A triple's unit names a host build script; that script names an old host lib.
        let t = tempfile::tempdir().unwrap();
        let host = t.path().join("release");
        let triple = t.path().join("i686-pc-windows-gnu/release");
        unit(&host, "s", DIR_A, 0x41, "build-script-build", &[], 0.0);
        unit(
            &host,
            "s",
            DIR_B,
            0x42,
            "build-script-build",
            &[0x52],
            3.0 * DAY,
        );
        unit(&host, "h", DIR_A, 0x51, "lib", &[], 0.0);
        unit(&host, "h", DIR_B, 0x52, "lib", &[], 3.0 * DAY);
        unit(&triple, "cell", DIR_C, 0x61, "bin", &[0x42], 3.0 * DAY);
        assert_eq!(planned_units(t.path()), Vec::<String>::new());
    }

    #[test]
    fn an_unreadable_fingerprint_keeps_every_candidate() {
        let t = tempfile::tempdir().unwrap();
        let prof = t.path().join("release");
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 0.0);
        unit(&prof, "l", DIR_B, 0x22, "lib", &[], 3.0 * DAY);
        let torn = prof.join(format!(".fingerprint/x-{DIR_C}"));
        fs::create_dir_all(&torn).unwrap();
        fs::write(torn.join("lib-x.json"), "{\"deps\": [[1, \"l\", fal").unwrap();
        assert_eq!(planned_units(t.path()), Vec::<String>::new());
        assert_eq!(plan_target(t.path(), now(), 24.0).unwrap().kept_units, 1);
    }

    #[test]
    fn apply_leaves_a_profile_a_cargo_build_holds() {
        let t = tempfile::tempdir().unwrap();
        let prof = t.path().join("release");
        unit(&prof, "l", DIR_A, 0x11, "lib", &[], 0.0);
        unit(&prof, "l", DIR_B, 0x22, "lib", &[], 3.0 * DAY);
        let plan = plan_target(t.path(), now(), 24.0).unwrap();
        assert_eq!(plan.superseded_units, 1);
        let cargo = fs::File::options()
            .read(true)
            .write(true)
            .open(prof.join(".cargo-lock"))
            .unwrap();
        cargo.lock().unwrap(); // what a running cargo holds
        let done = apply(t.path(), &plan).unwrap();
        assert_eq!((done.freed, done.failures.len()), (0, 0));
        assert_eq!(done.busy, vec![prof.display().to_string()]);
        assert!(prof.join(format!(".fingerprint/l-{DIR_B}")).exists());
        drop(cargo);
        let done = apply(t.path(), &plan).unwrap();
        assert!(done.busy.is_empty() && done.freed > 0);
        assert!(!prof.join(format!(".fingerprint/l-{DIR_B}")).exists());
    }

    #[test]
    fn a_short_disk_shortens_the_idle_window() {
        assert_eq!(default_idle_hours(PRESSURE_FREE), 24.0);
        assert_eq!(default_idle_hours(PRESSURE_FREE - 1), 3.0);
    }

    #[test]
    fn a_finished_trim_spares_the_tree_six_hours_unless_the_disk_is_short() {
        let t = tempfile::tempdir().unwrap();
        let (wt, h) = (t.path(), 3600.0);
        let at = |now: f64, free| finished_lately(wt, now, free);
        assert_eq!(at(9.0 * h, u64::MAX), None, "never trimmed");
        record_finished(wt, 9.0 * h);
        assert_eq!(at(9.0 * h, EVERY_BUILD_FREE), Some(9.0 * h));
        assert_eq!(at(14.9 * h, EVERY_BUILD_FREE), Some(9.0 * h));
        assert_eq!(at(15.0 * h, u64::MAX), None, "six hours on");
        assert_eq!(at(9.1 * h, EVERY_BUILD_FREE - 1), None, "short disk");
        assert_eq!(at(8.0 * h, u64::MAX), None, "a stamp from the future");
        for bad in ["", "yesterday", "NaN"] {
            fs::write(finished_path(wt), bad).unwrap();
            assert_eq!(at(9.1 * h, u64::MAX), None, "unreadable: {bad:?}");
        }
    }

    #[test]
    fn a_planning_error_names_its_path() {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir(t.path().join("release")).unwrap();
        fs::write(t.path().join("release/.fingerprint"), "").unwrap(); // no dir
        let e = replaced(&t.path().join("release"), now(), 1.0, &IDENTITY).unwrap_err();
        assert!(e.to_string().contains("release/.fingerprint"), "{e}");
    }

    #[test]
    fn a_worktree_removed_after_planning_frees_nothing_and_is_not_an_error() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path().join("lane");
        let cache = wt.join(".cache/binary-facts-rust");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("k"), b"0123456789").unwrap();
        let plan = plan_worktree(&wt, now() + 3.0 * 86400.0, 24.0).unwrap();
        assert!(!plan.paths.is_empty());
        fs::remove_dir_all(&wt).unwrap(); // the lane's `git worktree remove`
        let done = apply(&wt, &plan).unwrap();
        assert_eq!((done.freed, done.failures.len()), (0, 0));
    }

    /// A cargo dir as a check leaves it, `<dir>/<triple>/debug/{.cargo-lock,incremental/..}`,
    /// everything `age_s` old. Returns the profile's lock.
    fn cargo_tree(dir: &Path, age_s: f64) -> PathBuf {
        let prof = dir.join("x86_64-pc-windows-gnu/debug");
        fs::create_dir_all(prof.join("incremental/c-1abc")).unwrap();
        fs::write(prof.join("incremental/c-1abc/q.bin"), vec![7u8; 4096]).unwrap();
        fs::write(prof.join(".cargo-lock"), "").unwrap();
        let at = SystemTime::now() - std::time::Duration::from_secs_f64(age_s);
        let mut all = vec![dir.to_path_buf()];
        each_below(dir, &mut |p| {
            all.push(p.to_path_buf());
            Ok(())
        })
        .unwrap();
        for p in all {
            fs::File::open(&p).unwrap().set_modified(at).unwrap();
        }
        prof.join(".cargo-lock")
    }

    fn held(lock: &Path) -> Held {
        let f = fs::File::options()
            .read(true)
            .write(true)
            .open(lock)
            .unwrap();
        f.lock().unwrap(); // what a running cargo holds
        Held(f)
    }

    /// CARGO LIVENESS: a lane's check tree two hours idle goes under a 24h window once no
    /// cargo holds its lock; a held lock or a run inside the floor keeps it; `apply` takes
    /// the locks itself and leaves them in place.
    #[test]
    fn a_cargo_dir_no_cargo_holds_goes_after_the_floor_not_the_window() {
        let t = tempfile::tempdir().unwrap();
        let target = t.path().join("target");
        let lock = cargo_tree(&target.join("x86_64-pc-windows-gnu"), 2.0 * 3600.0);
        let triple = target.join("x86_64-pc-windows-gnu");
        let planned = |p: &TrimPlan| p.paths.iter().any(|(d, _)| *d == triple);
        let cargo = held(&lock);
        assert!(
            !planned(&plan_target(&target, now(), 24.0).unwrap()),
            "a cargo holds it"
        );
        drop(cargo);
        // A child another test is spawning holds a copy of the lock's descriptor from its fork
        // to its exec, so the lock can outlive the drop for a moment on a busy host.
        let start = std::time::Instant::now();
        let plan = loop {
            let plan = plan_target(&target, now(), 24.0).unwrap();
            if planned(&plan) || start.elapsed().as_secs() > 20 {
                break plan;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        assert!(planned(&plan), "2h idle, lock free: past the floor");
        // A cargo that starts between planning and applying keeps it.
        let cargo = held(&lock);
        let done = apply(&target, &plan).unwrap();
        assert_eq!((done.freed, done.busy.len()), (0, 1));
        assert!(triple
            .join("x86_64-pc-windows-gnu/debug/incremental/c-1abc/q.bin")
            .exists());
        drop(cargo);
        let done = apply(&target, &plan).unwrap();
        assert!(done.freed > 0 && done.busy.is_empty() && done.failures.is_empty());
        assert!(!triple
            .join("x86_64-pc-windows-gnu/debug/incremental")
            .exists());
        assert!(lock.is_file(), "the lock a waiting cargo may hold stays");
        // Inside the floor: kept even with the lock free.
        cargo_tree(&target.join("i686-pc-windows-gnu"), 600.0);
        assert!(!plan_target(&target, now(), 24.0)
            .unwrap()
            .paths
            .iter()
            .any(|(d, _)| name_of(d) == "i686-pc-windows-gnu"));
    }

    /// Port staging `target-*` and hand-run `tools/<tool>/target` use the same liveness.
    #[test]
    fn port_staging_and_hand_run_tool_targets_go_when_no_cargo_holds_them() {
        let t = tempfile::tempdir().unwrap();
        let port = t.path().join("port");
        fs::create_dir_all(port.join("dxgthk")).unwrap();
        fs::write(port.join("dxgthk/state.json"), "{}").unwrap();
        let lock = cargo_tree(&port.join("dxgthk/target-amd64"), 2.0 * 3600.0);
        let cargo = held(&lock);
        assert_eq!(
            plan_port_staging(&port, now(), 24.0).unwrap().paths.len(),
            0
        );
        drop(cargo);
        let plan = plan_port_staging(&port, now(), 24.0).unwrap();
        assert_eq!(plan.paths.len(), 1);
        assert_eq!(plan.paths[0].0, port.join("dxgthk/target-amd64"));
        let wt = t.path().join("wt");
        let lock = cargo_tree(&wt.join("tools/vibeos-lint/target"), 2.0 * 3600.0);
        fs::write(wt.join("tools/vibeos-lint/Cargo.toml"), "").unwrap();
        let going = |p: &TrimPlan| {
            p.paths
                .iter()
                .any(|(d, _)| *d == wt.join("tools/vibeos-lint/target"))
        };
        let cargo = held(&lock);
        assert!(!going(&plan_worktree(&wt, now(), 24.0).unwrap()));
        drop(cargo);
        let plan = plan_worktree(&wt, now(), 24.0).unwrap();
        assert!(going(&plan));
        assert!(!plan.paths.iter().any(|(d, _)| d.ends_with("Cargo.toml")));
    }

    #[test]
    fn the_bind_all_scan_target_goes_only_when_no_cargo_holds_it() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let target = wt.join(LINT_CARGO_RELDIRS[0]);
        let lock = cargo_tree(&target, 2.0 * 3600.0);
        let going = |p: &TrimPlan| p.paths.iter().any(|(d, _)| *d == target);
        let cargo = held(&lock);
        assert!(!going(&plan_worktree(wt, now(), 24.0).unwrap()));
        drop(cargo);
        assert!(going(&plan_worktree(wt, now(), 24.0).unwrap()));
    }

    #[test]
    fn an_idle_lanes_caches_go_whole_and_a_used_one_stays() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let facts = wt.join(".cache/binary-facts-rust");
        let tests = wt.join(".cache/vibeos-lint/test-target/debug");
        let codegen_tests = wt.join(".cache/vibeos-codegen/test-target/debug");
        let build_debug = wt.join(".cache/vibeos-build/target/debug");
        let build_release = wt.join(".cache/vibeos-build/target/release");
        let bench = wt.join(".cache/vibeos-bench/target/debug");
        fs::create_dir_all(&facts).unwrap();
        fs::create_dir_all(&tests).unwrap();
        for d in [&codegen_tests, &build_debug, &build_release, &bench] {
            fs::create_dir_all(d).unwrap();
            fs::write(d.join("x"), b"abc").unwrap();
        }
        fs::write(facts.join("k.json.zst"), b"0123456789").unwrap();
        fs::write(tests.join("x"), b"abc").unwrap();
        fs::write(wt.join(".cache/vibeos-lint/scan.sqlite3"), b"db").unwrap();
        let now = now() + 3.0 * 86400.0; // everything is three days old
        let plan = plan_worktree(wt, now, 24.0).unwrap();
        assert_eq!(plan.idle_caches, 4);
        let mut paths: Vec<_> = plan.paths.iter().map(|(p, _)| p.clone()).collect();
        paths.sort();
        // build-infra's release/ (the live tool's build) and bench-infra's target stay.
        assert_eq!(
            paths,
            vec![
                facts.clone(),
                build_debug.clone(),
                wt.join(".cache/vibeos-codegen/test-target"),
                wt.join(".cache/vibeos-lint/test-target"),
            ]
        );
        // a record used just now (a cache hit refreshes it) keeps the whole cache
        let f = fs::File::options()
            .write(true)
            .open(facts.join("k.json.zst"))
            .unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs_f64(now))
            .unwrap();
        let plan = plan_worktree(wt, now, 24.0).unwrap();
        assert_eq!(plan.idle_caches, 3, "the facts cache is in use");
        assert_eq!(TrimPlan::from_json(&plan.to_json()).unwrap().idle_caches, 3);
    }

    #[test]
    fn the_databases_of_python_lints_the_tree_dropped_go_and_no_other() {
        let t = tempfile::tempdir().unwrap();
        let wt = t.path();
        let dir = wt.join(".cache/vibeos-lint");
        fs::create_dir_all(dir.join("scan_dir.sqlite3")).unwrap();
        fs::create_dir_all(wt.join("tools")).unwrap();
        fs::write(wt.join("tools/scan_still_here.py"), "").unwrap();
        for f in [
            "scan_extern_arity.sqlite3",
            "scan_extern_arity.sqlite3-wal",
            "verify_match_consts.sqlite3",
            "scan_still_here.sqlite3",
            "rust_module_tree.sqlite3",
            "rust_module_tree.sqlite3-wal",
            "scan_x.sqlite3.bak",
            "history-1-v1.json",
        ] {
            fs::write(dir.join(f), b"db").unwrap();
        }
        let planned = |at: f64| -> Vec<String> {
            plan_worktree(wt, at, 24.0).unwrap().paths.iter().map(|(p, _)| name_of(p)).collect()
        };
        assert!(planned(now()).is_empty(), "written today");
        let later = now() + 3.0 * 86400.0;
        assert_eq!(
            planned(later),
            ["scan_extern_arity.sqlite3", "scan_extern_arity.sqlite3-wal", "verify_match_consts.sqlite3"]
        );
        let plan = plan_worktree(wt, later, 24.0).unwrap();
        apply(wt, &plan).unwrap();
        assert!(!dir.join("scan_extern_arity.sqlite3").exists());
        for kept in ["rust_module_tree.sqlite3", "rust_module_tree.sqlite3-wal", "scan_still_here.sqlite3", "scan_dir.sqlite3"] {
            assert!(dir.join(kept).exists(), "{kept}");
        }
    }

    #[test]
    fn a_shard_a_linked_output_still_names_is_never_planned() {
        let tmp = tempfile::tempdir().unwrap();
        let wt = tmp.path();
        let target = wt.join("sdk/lib/rust/target");
        let old = 10.0 * 24.0 * 3600.0;
        let mut shards = vec![];
        for n in 0..2 {
            let s = target.join(format!(
                "body-storage-v1-i386-{:016x}-{n}-rustlib",
                0xabcu64
            ));
            fs::create_dir_all(s.join("i686-pc-windows-gnu/release/build/stub-1/out")).unwrap();
            fs::write(
                s.join("i686-pc-windows-gnu/release/build/stub-1/out/s.rs"),
                "",
            )
            .unwrap();
            fs::write(s.join(".body-storage.lock"), "").unwrap();
            shards.push(s);
        }
        let services = wt.join("build-i386/base/system/services");
        fs::create_dir_all(&services).unwrap();
        // Spelled at the canonical mount, as the build writes it.
        fs::write(
            services.join("services.exe.d"),
            format!(
                "base/system/services/services.exe: /tmp/vibeos/sdk/lib/rust/target/{}/i686-pc-windows-gnu/release/build/stub-1/out/s.rs \\\n /tmp/vibeos/sdk/x.rs\n",
                name_of(&shards[0])
            ),
        )
        .unwrap();
        let plan = plan_worktree(wt, now() + old, 24.0).unwrap();
        let going: Vec<_> = plan.paths.iter().map(|(p, _)| p.clone()).collect();
        assert!(!going.contains(&shards[0]), "{going:?}");
        assert!(
            going.contains(&shards[1]),
            "the unreferenced idle shard still goes: {going:?}"
        );
    }

    #[test]
    fn a_shard_of_another_toolchain_pin_goes_after_an_hour_and_never_under_a_build() {
        let tmp = tempfile::tempdir().unwrap();
        let wt = tmp.path();
        fs::write(wt.join("rust-toolchain.toml"), "# new\nchannel = \"1.92.0\"\n").unwrap();
        fs::write(wt.join(".rust-nightly"), "nightly-x\n").unwrap();
        let storage = wt.join("sdk/lib/rust/reactos-link/src/body_storage.rs");
        fs::create_dir_all(storage.parent().unwrap()).unwrap();
        fs::write(&storage, "// keyed on the bytes").unwrap();
        let shard = |n: u32, pin: &str| {
            let s = wt.join(format!(
                "sdk/lib/rust/target/body-storage-v1-amd64-{n:016x}-0-rustlib"
            ));
            fs::create_dir_all(s.join("release/deps")).unwrap();
            fs::write(s.join("release/deps/libx.rlib"), "x").unwrap();
            fs::write(s.join("release/.cargo-lock"), "").unwrap();
            fs::write(s.join(BODY_LOCK), "").unwrap();
            let config = format!("{:?}|{:?}|[]", b"a|b", pin.as_bytes());
            fs::write(s.join(BODY_CONFIG), config).unwrap();
            s
        };
        let stable = shard(1, "# new\nchannel = \"1.92.0\"\n");
        let nightly = shard(2, "nightly-x\n");
        let old = shard(3, "channel = \"1.92.0\"\n");
        let unknown = shard(4, "");
        fs::write(unknown.join(BODY_CONFIG), "another layout").unwrap();
        let going = |at: f64| {
            let plan = plan_worktree(wt, now() + at, 24.0).unwrap();
            (plan.paths.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>(), plan)
        };
        assert!(going(1800.0).0.is_empty(), "used half an hour ago");
        let (paths, plan) = going(4000.0);
        assert_eq!(paths, [old.clone()], "only the one no build here can ask for");
        // A build that takes the shard after the plan keeps it whole.
        let held = fs::File::open(old.join(BODY_LOCK)).unwrap();
        held.lock().unwrap();
        assert!(going(4000.0).0.is_empty(), "not planned while held");
        let done = apply(wt, &plan).unwrap();
        assert_eq!((done.freed, done.busy.len()), (0, 1), "{:?}", done.failures);
        assert!(old.join("release/deps/libx.rlib").exists());
        held.unlock().unwrap();
        assert!(apply(wt, &plan).unwrap().freed > 0);
        assert!(!old.join("release/deps").exists() && old.join(BODY_LOCK).exists());
        assert!(!old.join(BODY_CONFIG).exists());
        // What is left is not planned again, and without a pin to compare nothing goes early.
        assert!(going(4000.0).0.is_empty());
        let old = shard(3, "channel = \"1.92.0\"\n");
        // A tree without a nightly pin has no use for a nightly's shard either.
        fs::remove_file(wt.join(".rust-nightly")).unwrap();
        assert_eq!(going(4000.0).0, [nightly.clone(), old.clone()]);
        fs::remove_file(wt.join("rust-toolchain.toml")).unwrap();
        assert!(going(4000.0).0.is_empty());
        let after = going(BODY_SHARD_IDLE_SECONDS + 60.0).0;
        assert_eq!(after, [stable, nightly, old, unknown], "the three-day rule is as it was");
    }

    /// The form is the tree's own, whichever tool trims it.
    #[test]
    fn a_tree_that_names_shards_by_compiler_drops_the_older_names_and_only_those() {
        let tmp = tempfile::tempdir().unwrap();
        let wt = tmp.path();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for f in [
            "rust-toolchain.toml",
            "sdk/lib/rust/reactos-link/src/body_storage.rs",
        ] {
            fs::create_dir_all(wt.join(f).parent().unwrap()).unwrap();
            fs::copy(root.join(f), wt.join(f)).unwrap();
        }
        let bytes = fs::read(wt.join("rust-toolchain.toml")).unwrap();
        let names = [
            format!("{:?}", crate::toolchain_pin::channel()),
            format!("{:?}", "nightly-2025-12-14"),
            format!("{:?}", "1.0.0"),
            format!("{bytes:?}"),
        ];
        let shards: Vec<PathBuf> = names
            .iter()
            .enumerate()
            .map(|(n, pin)| {
                let name = format!("body-storage-v1-i386-{n:016x}-0-rustlib");
                let s = wt.join("sdk/lib/rust/target").join(name);
                fs::create_dir_all(&s).unwrap();
                fs::write(s.join("libx.rlib"), "x").unwrap();
                fs::write(s.join(BODY_LOCK), "").unwrap();
                fs::write(s.join(BODY_CONFIG), format!("[1]|{pin}|[]")).unwrap();
                s
            })
            .collect();
        let going = || -> Vec<PathBuf> {
            let plan = plan_worktree(wt, now() + 4000.0, 24.0).unwrap();
            plan.paths.into_iter().map(|(p, _)| p).collect()
        };
        assert_eq!(
            going(),
            shards[1..],
            "another compiler's, and the older name of this one"
        );
        // A lane that has not merged the naming still uses the bytes.
        fs::write(wt.join("sdk/lib/rust/reactos-link/src/body_storage.rs"), "").unwrap();
        assert_eq!(going(), shards[..3]);
    }

    #[test]
    fn apply_never_deletes_through_a_symlink_out_of_root() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, outside) = (tmp.path().join("wt"), tmp.path().join("precious"));
        fs::create_dir_all(root.join("sdk")).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("state.json"), "{}").unwrap();
        symlink(&outside, root.join("sdk/escape")).unwrap();
        let inside = root.join("sdk/dead");
        fs::create_dir_all(&inside).unwrap();
        let plan = TrimPlan {
            paths: vec![
                (root.join("sdk/escape"), 1),
                (inside.clone(), 7),
                (root.join("gone"), 9),
            ],
            ..TrimPlan::default()
        };
        let Applied {
            freed, failures, ..
        } = apply(&root, &plan).unwrap();
        assert_eq!(
            freed, 7,
            "only the in-root dir counts; the vanished path is skipped"
        );
        assert_eq!(failures.len(), 1, "{failures:?}");
        assert!(failures[0].contains("resolves outside"));
        assert!(outside.join("state.json").exists() && root.join("sdk/escape").exists());
        assert!(!inside.exists());
    }

    #[test]
    fn identity_ignores_what_supersedes_and_keeps_what_distinguishes() {
        let tmp = tempfile::tempdir().unwrap();
        let fp = |name: &str, body: Value| {
            let d = tmp.path().join(name);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("lib-syn.json"), body.to_string()).unwrap();
            d
        };
        let unit_identity = |d: &PathBuf| {
            let name = name_of(d);
            let (pkg, hash) = name.rsplit_once('-').unwrap();
            let unit = Registered {
                pkg: pkg.into(),
                hash: hash.into(),
                fingerprint: d.clone(),
                own_dir: None,
            };
            identity(&unit, &IDENTITY)
        };
        let base = json!({"rustc":1,"features":"[\"default\"]","target":7,"profile":3,"path":5,"deps":[],"compile_kind":0});
        let mut newer = base.clone();
        newer["rustc"] = json!(2);
        newer["deps"] = json!([[1, "x"]]);
        let mut feature = base.clone();
        feature["features"] = json!("[\"full\"]");
        let a = unit_identity(&fp("syn-aaaaaaaaaaaaaaaa", base)).unwrap();
        assert_eq!(
            a,
            unit_identity(&fp("syn-bbbbbbbbbbbbbbbb", newer)).unwrap()
        );
        assert_ne!(
            a,
            unit_identity(&fp("syn-cccccccccccccccc", feature)).unwrap()
        );
        assert_ne!(a, unit_identity(&fp("quote-dddddddddddddddd", json!({"rustc":1,"features":"[\"default\"]","target":7,"profile":3,"path":5,"deps":[],"compile_kind":0}))).unwrap());
        fs::write(tmp.path().join("syn-eeeeeeeeeeeeeeee.json"), "").unwrap();
        let partial = fp("syn-ffffffffffffffff", json!({"rustc":1}));
        assert!(
            unit_identity(&partial).is_none(),
            "a fingerprint missing identity fields is never judged"
        );
    }
}
