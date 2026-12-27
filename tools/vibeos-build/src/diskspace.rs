//! Host-wide, crash-released disk admission, and the host free-space probe. Never deletes.
//!
//! Reservations bound estimated additional writes by cooperating CLI processes, not physical
//! allocation; legacy lanes and external writers stay unaccounted for. Policy is one host
//! file (`<hostlock>/disk/policy.json`), never a per-lane environment override.
//!
//! The decisions live here. The two flocks that must last as long as the command — the
//! admission lock around one claim, and the lease a claim leaves behind — are held by the
//! caller's process (`tests/qemu/cli/diskspace.py`), which passes this module the volumes it
//! measured so a test can stand in for the host.
//!
//! FULLNESS and ADMISSION HEADROOM are different numbers. `df` shows only the first; on
//! 2026-09-06 six lanes stalled with `df` fine and the unreserved headroom gone, so the probe
//! prints the admission number on the green path too.
use crate::{Error, Result};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
/// MEASURED 2026-12-20: nine builds in a day, of every arch, wrote more than the 12 GiB this
/// used to be. The largest one followed to its end, an amd64 build of 1,325 edges, wrote 21.55
/// GiB; 26 is that and a fifth.
/// It counts the cargo target dirs, which the 7.44 GiB build-dir peak of 2026-09-11 did not.
/// Each build records its own total as `extra.disk`: size this from those. The old 32 halted
/// the merge train (3 concurrent gate builds x 32 + 20 floor had to be free), so too large
/// costs as well. Don't re-order admission: `reserve` deliberately takes disk while holding no
/// CPU permit.
pub const REQUESTS: [(&str, f64); 4] = [
    ("build", 26.0),
    ("check-tooling", 4.0),
    ("gate", 0.0),
    ("land", 0.0),
];
/// Budgets for kinds the host policy does not pin. The policy file is shared by every lane's
/// binary and fails closed on an unknown key, so a new kind cannot be added to it without
/// breaking older lanes; these fall back to the code. `build --test-tree` builds host tools,
/// import libs and the named Wine suites, not an OS: MEASURED 2026-12-20, a cold
/// build-i386-tests for user32 is 199 MiB (20261220-072946-dIXyKx-build-tests-i386); 1 GiB
/// leaves room for a few more suites.
///
/// `build-warm` is what a build in an existing build dir starts with, for the stages before its
/// main ninja: `Lease::resize` then sets the hold from ninja's planned step count, up to
/// `build`. Of 1,157 builds on 2026-12-20..22, half wrote under 1 GiB, and flat 26 GiB holds
/// made builds wait with 150 GiB free.
pub const UNPINNED: [(&str, f64); 2] = [("build-tests", 1.0), ("build-warm", 8.0)];
pub const BACKING_FILE: &str = "/etc/vibeos/disk-backing-mounts";
/// Below this, refuse to start a gate rather than fail somewhere unhelpful: a gate writes
/// three ISOs plus artifact dirs, and at 0 bytes the harness cannot even write summary.json.
pub const MIN_FREE_BYTES: u64 = 5 << 30;
/// "Can the harness still record a verdict at all."
pub const CRITICAL_FREE_BYTES: u64 = 256 << 20;

type Env = BTreeMap<String, String>;

fn refuse(message: impl Into<String>) -> Error {
    Error::classified("admission", message)
}
fn not_found(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::NotFound
}

/// The host policy. `initialize` (only under the admission lock) pins the defaults for the
/// whole host the first time, so later lane versions read it rather than choosing their own.
/// Anything malformed fails closed.
pub fn policy(root: &Path, initialize: bool) -> Result<Value> {
    let path = root.join("policy.json");
    let requests: Map<String, Value> = REQUESTS
        .iter()
        .map(|(k, v)| ((*k).into(), json!(*v as u64)))
        .collect();
    let default = json!({"version": 1, "min_free_gib": 20, "requests_gib": requests});
    if !path.exists() {
        if !initialize {
            return Ok(default);
        }
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        f.write_all(default.to_string().as_bytes())?;
        f.sync_all()?;
    }
    let bad = |why: String| {
        refuse(format!(
            "invalid host disk policy {}: {why}",
            path.display()
        ))
    };
    let text = fs::read_to_string(&path).map_err(|e| bad(e.to_string()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| bad(e.to_string()))?;
    let keys = |v: &Value| -> Option<Vec<String>> {
        let mut k: Vec<String> = v.as_object()?.keys().cloned().collect();
        k.sort();
        Some(k)
    };
    if keys(&value) != keys(&default) || value["version"].as_f64() != Some(1.0) {
        return Err(bad("expected version, min_free_gib, requests_gib".into()));
    }
    let amounts = &value["requests_gib"];
    if keys(amounts) != keys(&default["requests_gib"]) {
        return Err(bad(
            "requests_gib must name build, check-tooling, gate, land".into(),
        ));
    }
    let mut all = vec![&value["min_free_gib"]];
    all.extend(amounts.as_object().into_iter().flat_map(|o| o.values()));
    for amount in all {
        let Some(n) = amount.as_f64().filter(|_| amount.is_number()) else {
            return Err(bad("budgets must be finite numbers".into()));
        };
        if !n.is_finite() || n < 0.0 {
            return Err(bad("budgets must be nonnegative and finite".into()));
        }
    }
    let n = |v: &Value| v.as_f64().unwrap_or(0.0);
    if n(&value["min_free_gib"]) < 1.0
        || n(&amounts["build"]) <= 0.0
        || n(&amounts["check-tooling"]) <= 0.0
    {
        return Err(bad(
            "keep at least 1 GiB headroom and positive writer reservations".into(),
        ));
    }
    Ok(value)
}

/// Why the host's pinned policy reserves too little, when it does. The file is written once per
/// boot and read by every lane from then on, so a budget raised in REQUESTS reaches no build
/// until the file is updated. A pin above the default is a choice, and says nothing.
pub fn stale_policy(root: &Path) -> Option<String> {
    let pinned = policy(root, false).ok()?;
    let low: Vec<String> = REQUESTS
        .iter()
        .filter_map(|(kind, want)| {
            let has = pinned["requests_gib"][kind].as_f64()?;
            (has < *want).then(|| format!("{kind} {has} GiB (the code now asks {want})"))
        })
        .collect();
    (!low.is_empty()).then(|| {
        format!(
            "the host disk policy {} predates this code and reserves too little: {}. \
             Update its requests_gib; it is otherwise rewritten only after a reboot",
            root.join("policy.json").display(),
            low.join(", ")
        )
    })
}

fn budget_bytes(policy: &Value, kind: &str) -> Result<u64> {
    let gib = policy["requests_gib"][kind]
        .as_f64()
        .or_else(|| UNPINNED.iter().find(|(k, _)| *k == kind).map(|(_, g)| *g))
        .ok_or_else(|| refuse(format!("no disk request for {kind}")))?;
    Ok((gib * GIB) as u64)
}
fn floor_bytes(policy: &Value) -> u64 {
    (policy["min_free_gib"].as_f64().unwrap_or(0.0) * GIB) as u64
}

/// Host volumes BACKING our filesystem, which `df /` cannot see.
///
/// A WSL ext4 lives in a sparse .vhdx on a Windows volume, so the guest reports the VHDX
/// CEILING while the real constraint is the host volume underneath. On 2026-09-13 that gap ate
/// the fleet: a 1 TiB ceiling over a C: with 620 GiB free, seven concurrent builds filled the
/// HOST while `df /` still showed room. Only a DYNAMIC .vhdx's host belongs here.
///
/// Read from the host file on every call — as an exported variable, a layout change reached
/// no running session. The file wins over `VIBEOS_DISK_BACKING_MOUNTS` (colon-separated) so a
/// stale export cannot override it. Neither means unarmed, right for a bare-metal host.
pub fn backing_mounts(file: &Path, env: &Env) -> Result<Vec<PathBuf>> {
    Ok(backing_pairs(file, env)?.into_iter().map(|(host, _)| host).collect())
}

/// Each backing line is `<host volume> [<guest mount it backs>]`; the guest defaults to `/`.
/// Only a job writing to THAT guest filesystem can grow the host volume. 2026-12-06: every
/// build was charged its full budget against C: as well, because the file lists C: (under
/// the root ext4) — while builds write only to /data, a FIXED vhdx on G: that never grows
/// C:. A refused build at 187 GiB free was half that double charge.
pub fn backing_pairs(file: &Path, env: &Env) -> Result<Vec<(PathBuf, PathBuf)>> {
    let lines: Vec<String> = match fs::read_to_string(file) {
        Ok(text) => text
            .lines()
            .map(|l| l.split('#').next().unwrap_or("").trim().to_owned())
            .collect(),
        Err(e) if not_found(&e) => env
            .get("VIBEOS_DISK_BACKING_MOUNTS")
            .map(|raw| raw.split(':').map(str::to_owned).collect())
            .unwrap_or_default(),
        Err(e) => return Err(e.into()),
    };
    Ok(lines
        .iter()
        .filter_map(|l| {
            let mut words = l.split_whitespace();
            let host = words.next()?;
            Some((PathBuf::from(host), PathBuf::from(words.next().unwrap_or("/"))))
        })
        .collect())
}

fn device_of(p: &Path) -> Option<u64> {
    fs::metadata(nearest_existing(p)).ok().map(|m| m.dev())
}

/// Free bytes on the filesystem holding `path` (statvfs `f_bavail`, as `shutil.disk_usage`).
pub fn free_bytes(path: &Path) -> io::Result<u64> {
    let c = std::ffi::CString::new(path.as_os_str().as_encoded_bytes())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    // SAFETY: statvfs writes only into the zeroed struct we own.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut st) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(st.f_bavail as u64 * st.f_frsize as u64)
}

fn nearest_existing(p: &Path) -> PathBuf {
    let mut p = crate::prune::resolve(p);
    while !p.exists() {
        match p.parent() {
            Some(parent) => p = parent.to_path_buf(),
            None => break,
        }
    }
    p
}

/// Every volume a build writes to, each device once: the tree, both compiler caches, the temp
/// dir, the artifact root, and the backing mounts — each a distinct `st_dev` folded in as one
/// more volume, so every floor/reservation check applies to it unchanged.
pub fn filesystems(paths: &[PathBuf]) -> Result<Vec<Value>> {
    let mut order: Vec<String> = Vec::new();
    let mut devices: BTreeMap<String, Value> = BTreeMap::new();
    for p in paths {
        let path = nearest_existing(p);
        let dev = fs::metadata(&path)?.dev().to_string();
        if !devices.contains_key(&dev) {
            order.push(dev.clone());
        }
        // Last path naming a device wins, as the dict assignment it replaces did.
        devices.insert(
            dev.clone(),
            json!({"device": dev, "path": path, "free_bytes": free_bytes(&path)?}),
        );
    }
    Ok(order
        .into_iter()
        .filter_map(|d| devices.remove(&d))
        .collect())
}

pub fn volume_paths(repo: &Path, env: &Env, tmpdir: &Path, backing: &Path) -> Result<Vec<PathBuf>> {
    let cache = crate::build_policy::cache_make(repo, env)?;
    let mut paths = vec![
        repo.to_path_buf(),
        cache.ccache_dir,
        cache.sccache_dir,
        tmpdir.to_path_buf(),
        PathBuf::from(
            env.get("VIBEOS_ARTIFACT_ROOT")
                .map_or("/tmp/vibeos-cli", String::as_str),
        ),
    ];
    let charged = backing_for(&paths, backing_pairs(backing, env)?);
    paths.extend(charged);
    Ok(paths)
}

/// The backing hosts a job writing to `paths` can grow: those whose guest filesystem is one
/// of `paths`' devices. A guest we cannot stat is charged anyway — over-reserving is the
/// safe error.
fn backing_for(paths: &[PathBuf], pairs: Vec<(PathBuf, PathBuf)>) -> Vec<PathBuf> {
    let written: Vec<Option<u64>> = paths.iter().map(|p| device_of(p)).collect();
    pairs
        .into_iter()
        .filter(|(_, guest)| {
            let guest = device_of(guest);
            guest.is_none() || written.contains(&guest)
        })
        .map(|(host, _)| host)
        .collect()
}

fn try_lock(f: &File) -> io::Result<bool> {
    // SAFETY: flock on a descriptor we own.
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return Ok(true);
    }
    let e = io::Error::last_os_error();
    if e.raw_os_error() == Some(libc::EWOULDBLOCK) {
        Ok(false)
    } else {
        Err(e)
    }
}

/// Live leases: a lease file whose flock someone holds. One nobody holds is an orphan of a
/// crashed process (the kernel released its lock) and is reaped when `reap`. A live lease
/// whose metadata cannot be read fails closed — an unknown protocol is not free space.
pub fn live(root: &Path, reap: bool) -> Result<Vec<Value>> {
    let mut names: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(it) => it
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("lease-") && n.ends_with(".json"))
            })
            .collect(),
        Err(e) if not_found(&e) => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    names.sort();
    let mut leases = Vec::new();
    for path in names {
        let mut f = match OpenOptions::new().read(true).write(true).open(&path) {
            Ok(f) => f,
            Err(e) if not_found(&e) => continue,
            Err(e) => return Err(e.into()),
        };
        if try_lock(&f)? {
            if reap {
                let _ = fs::remove_file(&path);
            }
            // Not left to the close: see `trim::Held`.
            let _ = f.unlock();
            continue;
        }
        let mut text = String::new();
        let bad = |why: &str| {
            refuse(format!(
                "unreadable live disk lease {}: {why}",
                path.display()
            ))
        };
        f.read_to_string(&mut text)
            .map_err(|e| bad(&e.to_string()))?;
        let meta: Value = serde_json::from_str(&text).map_err(|e| bad(&e.to_string()))?;
        if meta["version"].as_f64() != Some(1.0) || !meta["reservations"].is_object() {
            return Err(bad("invalid reservation metadata"));
        }
        if meta["reservations"]
            .as_object()
            .is_some_and(|r| r.values().any(|n| n.as_u64().is_none()))
        {
            return Err(bad("invalid reserved byte count"));
        }
        let consumed = &meta["consumed"];
        if !(consumed.is_null()
            || consumed
                .as_object()
                .is_some_and(|c| c.values().all(|n| n.as_u64().is_some())))
        {
            return Err(bad("invalid consumed byte count"));
        }
        leases.push(meta);
    }
    Ok(leases)
}

/// What live leases still hold on `device`: each budget minus what that job has already
/// written there (`consumed`), which `free` no longer shows. Charging the whole budget
/// counted a running build's writes twice — once gone from `free`, once still reserved.
/// `consumed` is refreshed only now and then, so between refreshes it is stale LOW and this
/// over-reserves: the safe direction.
fn reserved_on(leases: &[Value], device: &str) -> u64 {
    leases
        .iter()
        .map(|l| {
            let budget = l["reservations"][device].as_u64().unwrap_or(0);
            budget.saturating_sub(l["consumed"][device].as_u64().unwrap_or(0))
        })
        .sum()
}

/// What one unfinished ninja edge may still write. MEASURED 2026-12-19 over 13 live builds: 4.6
/// to 16.5 MiB an edge in the six past their first 100 edges (configure and headers weigh on
/// the rest). It was 20 until 2026-12-27: of 2,105 warm builds in five days ten wrote more than
/// they held, the largest of them (685 to 789 steps, where most cells were new) by up to 1.3 GiB.
/// With 24, five of the ten still do, all near 110 steps and by at most 0.6 GiB, and a build
/// holds 0.4 GiB more on average.
pub const EDGE_BYTES: u64 = 24 << 20;
/// What a build holds until it ends: the ISO, the staged trees and the closing stages. Measured
/// 2026-12-20: 2.17 GiB written after the sample with one edge left. With 3 GiB here, 22 of
/// 1,148 builds wrote more than steps x EDGE_BYTES plus this; with 5, six did, two of which
/// passed the whole 26 GiB budget too (42.6 and 28.2, unexplained).
pub const TAIL_BYTES: u64 = 5 << 30;
/// How long a lane's raise that does not fit lets smaller jobs go first. After that its claim
/// counts against new ones, so a stream of small builds cannot keep it waiting for good. A
/// landing build's claim counts from the start.
pub const YIELD_SECONDS: f64 = 300.0;

/// What a build of `steps` planned ninja steps may write in all, within `budget`. An unknown
/// count holds the whole budget.
pub fn planned_bytes(budget: u64, steps: Option<u64>) -> u64 {
    steps.map_or(budget, |n| {
        budget.min(n.saturating_mul(EDGE_BYTES).saturating_add(TAIL_BYTES))
    })
}
/// The host's whole-build budget, the most `resize` is ever asked for.
pub fn build_budget(root: &Path) -> Result<u64> {
    budget_bytes(&policy(root, false)?, "build")
}

/// What a running build must still hold of `budget`: no more than it has left unwritten, and no
/// more than its remaining edges can write. The fixed budget is a whole cold build's; half of
/// 733 builds ran under 100 edges and held all of it, so on 2026-12-19 lanes were refused with
/// 227 GiB free behind 164 GiB of reservations.
pub fn held(budget: u64, written: u64, edges_left: Option<u64>) -> u64 {
    let unwritten = budget.saturating_sub(written);
    edges_left
        .map_or(unwritten, |n| {
            unwritten.min(n.saturating_mul(EDGE_BYTES).saturating_add(TAIL_BYTES))
        })
        .max(TAIL_BYTES.min(budget))
}

/// Net bytes process `pid` and its descendants have written to disk, the reaped ones included
/// (the kernel adds a child's count to its parent's on wait). A build's cargo target dirs are
/// several times its build dir, which was all that used to be counted.
pub fn tree_writes(pid: u32) -> u64 {
    let mut children: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for e in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(p) = e.file_name().to_str().and_then(|n| n.parse().ok()) else {
            continue;
        };
        let stat = fs::read_to_string(e.path().join("stat")).unwrap_or_default();
        // `pid (comm) state ppid`: comm may itself hold spaces and parentheses.
        let parent = stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().nth(1)?.parse().ok());
        if let Some(parent) = parent {
            children.entry(parent).or_default().push(p);
        }
    }
    let (mut total, mut todo) = (0u64, vec![pid]);
    while let Some(p) = todo.pop() {
        let io = fs::read_to_string(format!("/proc/{p}/io")).unwrap_or_default();
        let field = |name: &str| -> u64 {
            io.lines()
                .find_map(|l| l.strip_prefix(name)?.trim().parse().ok())
                .unwrap_or(0)
        };
        total += field("write_bytes:").saturating_sub(field("cancelled_write_bytes:"));
        todo.extend(children.remove(&p).unwrap_or_default());
    }
    total
}

/// `(finished, total)` from a ninja log's last progress line. The manifest's own regeneration
/// counts its two or three edges in the same form, and is not the build's work.
pub fn ninja_progress(log: &str) -> Option<(u64, u64)> {
    log.lines().rev().find_map(|l| {
        let (done, rest) = l.strip_prefix('[')?.split_once('/')?;
        let (total, what) = rest.split_once(']')?;
        if what.contains("Re-checking globbed") || what.contains("Re-running CMake") {
            return None;
        }
        Some((done.parse().ok()?, total.parse().ok()?))
    })
}

/// Devices where a lease has written more than it reserved: `(device, written, reserved)`.
/// A job past its budget means the budget is wrong (REQUESTS), not that the job is.
pub fn overruns(meta: &Value) -> Vec<(String, u64, u64)> {
    let written = if meta["written"].is_object() {
        &meta["written"]
    } else {
        &meta["consumed"]
    };
    written
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(d, c)| {
            let (c, r) = (c.as_u64()?, meta["reservations"][d].as_u64().unwrap_or(0));
            (c > r).then(|| (d.clone(), c, r))
        })
        .collect()
}
fn gib(n: u64) -> String {
    format!("{:.1}", n as f64 / GIB)
}
fn vol<'a>(v: &'a Value) -> (&'a str, &'a str, u64) {
    (
        v["device"].as_str().unwrap_or(""),
        v["path"].as_str().unwrap_or(""),
        v["free_bytes"].as_u64().unwrap_or(0),
    )
}

/// Fail-fast half of a DEFERRED kind's admission: is the host too full for this at ALL?
/// Deliberately ignores other lanes' live reservations — counting contention here refuses a
/// build for space a concurrent build merely holds a claim on. Without it, a genuinely full
/// host would queue every build for a CPU permit just to refuse it after.
pub fn refuse_if_hopeless(root: &Path, kind: &str, volumes: &[Value]) -> Result<()> {
    let config = policy(root, false)?;
    let (budget, floor) = (budget_bytes(&config, kind)?, floor_bytes(&config));
    for v in volumes {
        let (_, path, free) = vol(v);
        if free < floor + budget {
            return Err(refuse(format!(
                "{kind}: {path} has {} GiB free; need {} headroom + {} requested, before any \
                 other lane is counted. Use vibeos-cli disk-status; reclaim completed \
                 disposable outputs.",
                gib(free),
                gib(floor),
                gib(budget)
            )));
        }
    }
    Ok(())
}

/// This process's `VIBEOS_JOB_CLASS`, normalized as hostlock::job_class does.
pub fn job_class() -> String {
    match std::env::var("VIBEOS_JOB_CLASS").as_deref().unwrap_or("interactive") {
        v @ ("interactive" | "integration" | "background") => v.to_string(),
        _ => "unknown".to_string(),
    }
}

/// One admission decision; the caller holds the admission lock across it and the lease it
/// then writes. Short only because of other jobs' live reservations is `contention` (space
/// that frees itself); short regardless is `admission`.
pub fn claim(root: &Path, kind: &str, volumes: &[Value]) -> Result<Value> {
    claim_for(root, kind, volumes, &job_class())
}

/// `claim` as `class`. The integration class (the integrator's gate, which every lane's
/// landing waits on) counts only other INTEGRATION leases' reservations, not lanes': it has
/// the whole pool above the floor, as it has half the CPU and boot permits. Lanes still count
/// its lease, so they yield to it. Gate 350 (20261211-213250-MCSqzv) waited 1800 s and was
/// refused with 200.9 GiB free, behind 175.7 GiB of lane reservations: 19 builds holding 12
/// each for hours with at most 0.6 GiB written, most of their units queued for CPU. The
/// floor still applies to everyone, and a lane's real writes are what `free` already shows.
pub fn claim_for(root: &Path, kind: &str, volumes: &[Value], class: &str) -> Result<Value> {
    fs::create_dir_all(root)?;
    let config = policy(root, true)?;
    let (budget, floor) = (budget_bytes(&config, kind)?, floor_bytes(&config));
    let mut leases = live(root, true)?;
    if class == "integration" {
        leases.retain(|l| l["job_class"] == "integration");
    }
    let mut reservations = Map::new();
    for v in volumes {
        let (device, path, free) = vol(v);
        // A kind that asks for nothing takes nothing from the others: `land` waited on
        // 199.7 GiB of their reservations to print a message (2026-12-22).
        let reserved = if budget == 0 { 0 } else { reserved_on(&leases, device) };
        if free < floor + reserved + budget {
            let class = if free >= floor + budget {
                "contention"
            } else {
                "admission"
            };
            return Err(Error::classified(
                class,
                format!(
                    "{kind}: {path} has {} GiB free; need {} headroom + {} live reservations \
                     + {} requested. Use vibeos-cli disk-status; reclaim completed disposable \
                     outputs or wait for reservations to finish.",
                    gib(free),
                    gib(floor),
                    gib(reserved),
                    gib(budget)
                ),
            ));
        }
        reservations.insert(device.into(), json!(budget));
    }
    Ok(json!({"kind": kind, "job_class": class, "reservations": reservations}))
}

/// `disk-status`: read-only — never creates the policy or reaps a lease.
/// A held disk reservation: a `lease-<hex>.json` holding its metadata under our flock.
/// Dropping it unlinks the file while still holding the lock, so a reaper never mistakes
/// a live reservation for an orphan; a killed holder instead releases the flock, and the
/// next claim reaps the file. Field for field what `diskspace.reserve` writes.
pub struct Lease {
    path: PathBuf,
    file: File,
    /// Bytes on disk: a rewrite pads to at least this, so the file never shrinks.
    written: usize,
    pub meta: Value,
}

impl Lease {
    /// Record how far this build has got: admission then charges it `held`, no longer its
    /// whole budget. Published as `consumed`, the part of the budget given back, because that
    /// is what every lane's reader already subtracts, whatever version it runs.
    pub fn record_progress(
        &mut self,
        root: &Path,
        device: &str,
        written: u64,
        edges_left: Option<u64>,
    ) -> Result<()> {
        let budget = self.meta["reservations"][device].as_u64().unwrap_or(0);
        if !self.meta["written"].is_object() {
            self.meta["written"] = json!({});
        }
        self.meta["written"][device] = json!(written);
        self.meta["edges_left"] = json!(edges_left);
        self.record_consumed(root, device, budget - held(budget, written, edges_left))
    }

    /// Record that this job has now written `bytes` to `device`, which admission then stops
    /// charging against its budget. Rewritten in place under the admission lock (a claim
    /// reads leases only under it), padded with spaces to the old length — trailing
    /// whitespace is valid JSON — so no reader ever sees a shorter, truncated file.
    pub fn record_consumed(&mut self, root: &Path, device: &str, bytes: u64) -> Result<()> {
        if !self.meta["consumed"].is_object() {
            self.meta["consumed"] = json!({});
        }
        self.meta["consumed"][device] = json!(bytes);
        let _lock = admission_lock(root)?;
        self.publish()
    }

    /// Rewrite the lease file from `meta`; the caller holds the admission lock.
    fn publish(&mut self) -> Result<()> {
        use std::os::unix::fs::FileExt;
        let mut text = self.meta.to_string();
        while text.len() < self.written {
            text.push(' ');
        }
        self.file.write_all_at(text.as_bytes(), 0)?;
        self.written = text.len();
        Ok(())
    }

    /// Make this lease hold `total` for the whole job, of which `written` (by device) is on
    /// disk already. The caller writes nothing until this returns, so a raise that does not fit
    /// waits instead of overcommitting. Two rules keep raises from waiting on each other for
    /// good: a waiting lane gives its unused hold back (for YIELD_SECONDS), and of two waiting
    /// raises of one class the later does not count against the earlier. A landing build counts
    /// no lane, and every lane counts it.
    /// Returns the seconds waited.
    #[allow(clippy::too_many_arguments)]
    pub fn resize(
        &mut self,
        root: &Path,
        total: u64,
        written: &BTreeMap<String, u64>,
        mut probe: impl FnMut() -> Result<Vec<Value>>,
        wait_s: f64,
        poll_s: f64,
        yield_s: f64,
        say: &mut dyn FnMut(&str),
    ) -> Result<f64> {
        let start = std::time::Instant::now();
        let mut said = false;
        loop {
            let volumes = probe().map_err(|e| e.with_kind("admission"))?;
            let waited = start.elapsed().as_secs_f64();
            match self.try_resize(root, total, written, &volumes, waited >= yield_s) {
                Err(e) if e.kind.as_deref() == Some("contention") && waited < wait_s => {
                    if !said {
                        say(&format!("disk admission: this build waits before ninja writes ({})", e.message));
                        said = true;
                    }
                    std::thread::sleep(std::time::Duration::from_secs_f64(poll_s));
                }
                Err(e) => return Err(e),
                Ok(()) => {
                    if said {
                        say(&format!("disk admission: got {} GiB after {waited:.0}s", gib(total)));
                    }
                    return Ok(if said { waited } else { 0.0 });
                }
            }
        }
    }

    /// One attempt of `resize`, under the admission lock.
    fn try_resize(
        &mut self,
        root: &Path,
        total: u64,
        written: &BTreeMap<String, u64>,
        volumes: &[Value],
        insist: bool,
    ) -> Result<()> {
        let _lock = admission_lock(root)?;
        let floor = floor_bytes(&policy(root, false)?);
        let landing = self.meta["job_class"] == "integration";
        let since = self.meta["waiting_since_ns"].as_u64();
        let mut others = live(root, false)?;
        others.retain(|l| {
            l["id"] != self.meta["id"]
                && (!landing || l["job_class"] == "integration")
                && match (l["waiting_since_ns"].as_u64(), since) {
                    // A landing build goes before every waiting lane, whoever came first.
                    _ if l["job_class"] == "integration" && !landing => true,
                    (Some(theirs), Some(mine)) => (theirs, l["id"].as_str()) < (mine, self.meta["id"].as_str()),
                    _ => true,
                }
        });
        let on_disk = |device: &str| written.get(device).copied().unwrap_or(0).min(total);
        let mut short = None;
        for v in volumes {
            let (device, path, free) = vol(v);
            let need = total - on_disk(device);
            // A claim published while waiting was never granted: it is not room this build has.
            let has = if since.is_some() {
                0
            } else {
                self.meta["reservations"][device].as_u64().unwrap_or(0)
                    .saturating_sub(self.meta["consumed"][device].as_u64().unwrap_or(0))
            };
            let reserved = reserved_on(&others, device);
            if need > has && free < floor + reserved + need {
                let class = if free >= floor + need { "contention" } else { "admission" };
                short = Some(Error::classified(class, format!(
                    "{path} has {} GiB free; need {} headroom + {} live reservations + {} for \
                     this build's planned steps. Use vibeos-cli disk-status; reclaim completed \
                     disposable outputs or wait for reservations to finish.",
                    gib(free), gib(floor), gib(reserved), gib(need)
                )));
                break;
            }
        }
        let claimed = short.is_none() || landing || insist;
        for v in volumes {
            let device = vol(v).0;
            if !self.meta["consumed"].is_object() {
                self.meta["consumed"] = json!({});
            }
            if claimed {
                self.meta["reservations"][device] = json!(total);
                self.meta["consumed"][device] = json!(on_disk(device));
            } else {
                self.meta["consumed"][device] = self.meta["reservations"][device].clone();
            }
        }
        if short.is_none() {
            self.meta["waiting_since_ns"] = Value::Null;
        } else if since.is_none() {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            self.meta["waiting_since_ns"] = json!(now.map_or(0, |d| d.as_nanos() as u64));
        }
        self.publish()?;
        short.map_or(Ok(()), Err)
    }
}

/// The host's one admission lock, held until the file drops.
fn admission_lock(root: &Path) -> Result<File> {
    let lock = OpenOptions::new().create(true).append(true).open(root.join("admission.lock"))?;
    // SAFETY: flock on a descriptor we own.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(io::Error::last_os_error().into());
    }
    Ok(lock)
}

impl Drop for Lease {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn lease_name() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!(
        "lease-{}.json",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    ))
}

/// One admission attempt under the host's `admission.lock`: the lease, or the claim's
/// `contention` / `admission` refusal. A filesystem failure before anything is reserved is
/// an `admission` refusal too: the command never runs unprotected.
pub fn claim_lease(root: &Path, kind: &str, volumes: &[Value], worktree: &Path) -> Result<Lease> {
    claim_lease_for(root, kind, volumes, worktree, &job_class())
}

fn claim_lease_for(root: &Path, kind: &str, volumes: &[Value], worktree: &Path, class: &str) -> Result<Lease> {
    let unavailable =
        |e: io::Error| Error::classified("admission", format!("disk reservation unavailable: {e}"));
    fs::create_dir_all(root).map_err(unavailable)?;
    let lock = OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("admission.lock"))
        .map_err(unavailable)?;
    // SAFETY: flock on a descriptor we own; released when `lock` drops at return.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(unavailable(io::Error::last_os_error()));
    }
    let granted = claim_for(root, kind, volumes, class)?;
    let name = lease_name().map_err(unavailable)?;
    let meta = json!({
        "version": 1,
        "id": name,
        "pid": std::process::id(),
        "kind": kind,
        "job_class": granted["job_class"],
        "worktree": fs::canonicalize(worktree).unwrap_or_else(|_| worktree.to_path_buf()),
        "reservations": granted["reservations"],
    });
    let path = root.join(&name);
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(unavailable)?;
    let length = meta.to_string().len();
    let lease = |file| Lease {
        path: path.clone(),
        file,
        written: length,
        meta: meta.clone(),
    };
    // Waits: nobody else owns this file, but a `status` that lists the leases just now holds it
    // for a moment, and the command was refused for that.
    // SAFETY: flock on a descriptor we own.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(unavailable(io::Error::last_os_error()));
    }
    let written = file
        .write_all(meta.to_string().as_bytes())
        .and_then(|()| file.flush());
    let held = lease(file); // from here a failure still unlinks it
    written.map_err(unavailable)?;
    Ok(held)
}

/// `diskspace.reserve`: claim the kind's budget for the life of the returned lease. A disk
/// too full for it even with nobody else's claim refuses at once. One short only because of
/// other jobs' live reservations waits, polling with the admission lock released, until
/// `wait_s` has passed, then refuses the same way. `say` hears the single waiting notice.
pub fn reserve(
    root: &Path,
    kind: &str,
    probe: impl FnMut() -> Result<Vec<Value>>,
    worktree: &Path,
    wait_s: f64,
    poll_s: f64,
    say: &mut dyn FnMut(&str),
) -> Result<Lease> {
    reserve_for(root, kind, probe, worktree, wait_s, poll_s, say, &job_class())
}

#[allow(clippy::too_many_arguments)]
fn reserve_for(
    root: &Path,
    kind: &str,
    mut probe: impl FnMut() -> Result<Vec<Value>>,
    worktree: &Path,
    wait_s: f64,
    poll_s: f64,
    say: &mut dyn FnMut(&str),
    class: &str,
) -> Result<Lease> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs_f64(wait_s.max(0.0));
    let mut said = false;
    loop {
        // Each retry needs current capacity as well as current leases. A job
        // can finish after consuming its budget, or free space while we wait.
        let volumes = probe().map_err(|e| e.with_kind("admission"))?;
        match claim_lease_for(root, kind, &volumes, worktree, class) {
            Err(e)
                if e.kind.as_deref() == Some("contention")
                    && std::time::Instant::now() < deadline =>
            {
                if !said {
                    say(&format!(
                        "disk admission: waiting for other jobs' reservations ({})",
                        e.message
                    ));
                    said = true;
                }
                std::thread::sleep(std::time::Duration::from_secs_f64(poll_s));
            }
            other => return other,
        }
    }
}

pub fn status(
    root: &Path,
    hostlock: &Path,
    volumes: &[Value],
    backing: &[PathBuf],
    backing_file: &Path,
    footprints: Option<&[PathBuf]>,
) -> Result<Value> {
    let config = policy(root, false)?;
    let leases = live(root, false)?;
    let floor = floor_bytes(&config);
    let volumes: Vec<Value> = volumes
        .iter()
        .map(|v| {
            let (device, _, free) = vol(v);
            let reserved = reserved_on(&leases, device);
            let mut v = v.clone();
            v["reserved_bytes"] = json!(reserved);
            v["unreserved_above_floor_bytes"] = json!(free.saturating_sub(reserved + floor));
            v
        })
        .collect();
    let retention = hostlock.join("retention.json");
    let timer_active = retention.exists()
        && !hostlock.join("maintenance-disabled").exists()
        && crate::process::capture(
            std::process::Command::new("systemctl").args([
                "--user",
                "is-active",
                "--quiet",
                "vibeos-retention.timer",
            ]),
            5,
        )
        .map_err(|e| refuse(e.to_string()))?
        .code
            == 0;
    let mut result = json!({
        "policy_path": root.join("policy.json"),
        "policy": config,
        "policy_stale": stale_policy(root),
        "filesystems": volumes,
        "leases": leases,
        "coverage": "cooperating CLI build/tooling jobs only; not a physical quota",
        // Say ARMED/UNARMED positively: an absent guard that reports nothing reads
        // identically to a guard that found nothing to worry about.
        "backing_mounts": if backing.is_empty() {
            json!(format!("UNARMED: list the host volumes in {}", backing_file.display()))
        } else {
            json!(backing)
        },
        "automatic_retention": timer_active,
        "retention_policy_path": retention,
    });
    if let Some(paths) = footprints {
        let mut sizes = Vec::new();
        for p in paths.iter().filter(|p| p.is_dir()) {
            sizes.push(json!({"path": p, "bytes": crate::prune::disk_usage_bytes(p)?}));
        }
        result["footprints"] = json!(sizes);
    }
    Ok(result)
}

/// Bytes -> short human string. Exact enough to act on, short enough to log.
pub fn human(n: u64) -> String {
    let mut v = n as f64;
    for unit in ["B", "K", "M", "G", "T"] {
        if v.abs() < 1024.0 || unit == "T" {
            return if unit == "B" {
                format!("{v:.0}{unit}")
            } else {
                format!("{v:.1}{unit}")
            };
        }
        v /= 1024.0;
    }
    unreachable!()
}

/// Check every distinct filesystem behind `paths`; `lines` already carry the numbers, so
/// callers print them verbatim — "DISK_FULL: 192K free on / (need 5.0G)" ends the
/// investigation in one line where four agents reading a RED with no failing test did not.
pub fn probe(paths: &[PathBuf], threshold: u64) -> Value {
    let mut seen: Vec<(u64, PathBuf, u64)> = Vec::new();
    for p in paths {
        let near = nearest_existing(p);
        let Ok(n) = free_bytes(&near) else { continue };
        let Ok(meta) = fs::metadata(&near) else {
            continue;
        };
        // One report per filesystem, attributed to the first path that named it.
        if !seen.iter().any(|(d, _, _)| *d == meta.dev()) {
            seen.push((meta.dev(), p.clone(), n));
        }
    }
    let mut lines = Vec::new();
    let (mut ok, mut critical) = (true, false);
    let mut by_free = seen.clone();
    by_free.sort_by_key(|(_, _, n)| *n);
    for (_, p, n) in &by_free {
        if *n < threshold {
            ok = false;
            lines.push(format!(
                "DISK_FULL: {} free on {} (need {})",
                human(*n),
                p.display(),
                human(threshold)
            ));
            if *n < CRITICAL_FREE_BYTES {
                critical = true;
                lines.push(format!(
                    "  CRITICAL: below {} — the harness may be unable to write summary.json \
                     or even run `true`, so any verdict from this host is unreliable rather \
                     than merely red.",
                    human(CRITICAL_FREE_BYTES)
                ));
            }
        }
    }
    let free: Map<String, Value> = seen
        .iter()
        .map(|(_, p, n)| (p.display().to_string(), json!(n)))
        .collect();
    json!({"ok": ok, "critical": critical, "lines": lines, "free": free})
}

/// The filesystems a gate writes to: the tree, its build dirs, and /tmp — where artifact
/// dirs and every command's stdout file live, and where the 2026-09-06 ENOSPC was raised.
pub fn gate_paths(repo: &Path, arches: &[String]) -> Vec<PathBuf> {
    let mut out = vec![repo.to_path_buf(), PathBuf::from("/tmp")];
    out.extend(arches.iter().map(|a| repo.join(format!("build-{a}"))));
    out
}

/// Salient lines for an ENOSPC classification — always carrying the number.
pub fn enospc_detail(repo: &Path) -> Vec<String> {
    let rep = probe(&gate_paths(repo, &[]), MIN_FREE_BYTES);
    let lines: Vec<String> = rep["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| l.as_str().map(str::to_owned))
        .take(3)
        .collect();
    if !lines.is_empty() {
        return lines;
    }
    // Space was reclaimed between the failure and this probe: say so, rather than print a
    // reassuring "plenty free" that contradicts the error just seen.
    let now = rep["free"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| format!("{k}={}", human(v.as_u64().unwrap_or(0))))
        .collect::<Vec<_>>()
        .join(", ");
    vec![format!(
        "ENOSPC reported by the toolchain but the filesystem now has headroom — space was \
         freed after the failure, or a different mount filled. now: {now}"
    )]
}

/// The admission headroom a run actually needs, printed on the GREEN path too: "df looks
/// fine" is a documented false negative for this class. A failure to read is reported, never
/// swallowed, and never blocks the free-space verdict.
pub fn admission_lines(status: Result<Value>, arch_count: usize) -> Vec<String> {
    let st = match status {
        Ok(st) => st,
        Err(e) => return vec![format!("admission headroom unavailable ({e})")],
    };
    let requests = &st["policy"]["requests_gib"];
    let floor = &st["policy"]["min_free_gib"];
    let n = arch_count.max(1);
    let wants = requests["build"].as_f64().unwrap_or(0.0) * n as f64
        + requests["check-tooling"].as_f64().unwrap_or(0.0);
    let num = |v: f64| {
        if v.fract() == 0.0 {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    };
    let stale = st["policy_stale"].as_str().map(|s| format!("WARNING: {s}"));
    let lines = st["filesystems"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|fs| {
            let head = fs["unreserved_above_floor_bytes"].as_u64().unwrap_or(0);
            let mark = if head as f64 >= wants * GIB {
                ""
            } else {
                "  << SHORT"
            };
            format!(
                "admission: {} unreserved above the {}G floor on {} ({n}-arch run requests \
                 ~{}G){mark}",
                human(head),
                num(floor.as_f64().unwrap_or(0.0)),
                fs["path"].as_str().unwrap_or(""),
                num(wants)
            )
        });
    stale.into_iter().chain(lines).collect()
}

fn path_arg(a: &Value, k: &str) -> Result<PathBuf> {
    a[k].as_str()
        .map(PathBuf::from)
        .ok_or_else(|| Error::new(format!("missing {k}")))
}
fn paths(v: &Value) -> Vec<PathBuf> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
}
fn env_arg(a: &Value) -> Env {
    serde_json::from_value(a["environment"].clone()).unwrap_or_default()
}
fn volumes_arg(a: &Value) -> Vec<Value> {
    a["volumes"].as_array().cloned().unwrap_or_default()
}
fn backing_file(a: &Value) -> PathBuf {
    PathBuf::from(a["backing_file"].as_str().unwrap_or(BACKING_FILE))
}

/// Every failure leaves here classified, so the facade can name it DISK_ADMISSION_FAIL:
/// `contention` (wait and retry) or `admission`.
pub fn dispatch(request: &Value) -> Result<Value> {
    let a = &request["kwargs"];
    let op = request["op"].as_str().unwrap_or("");
    let run = || -> Result<Value> {
        match op {
            "disk_policy" => policy(&path_arg(a, "root")?, false),
            "disk_backing_mounts" => Ok(json!(backing_mounts(&backing_file(a), &env_arg(a))?)),
            "disk_filesystems" => {
                let p = volume_paths(
                    &path_arg(a, "repo")?,
                    &env_arg(a),
                    &path_arg(a, "tmpdir")?,
                    &backing_file(a),
                )?;
                Ok(json!(filesystems(&p)?))
            }
            "disk_live" => Ok(json!(live(&path_arg(a, "root")?, false)?)),
            "disk_refuse_if_hopeless" => {
                let kind = a["kind"].as_str().unwrap_or("");
                refuse_if_hopeless(&path_arg(a, "root")?, kind, &volumes_arg(a))
                    .map(|()| json!(null))
            }
            "disk_claim" => claim(
                &path_arg(a, "root")?,
                a["kind"].as_str().unwrap_or(""),
                &volumes_arg(a),
            ),
            "disk_status" => {
                let footprints = a["footprints"].as_array().map(|_| paths(&a["footprints"]));
                status(
                    &path_arg(a, "root")?,
                    &path_arg(a, "hostlock")?,
                    &volumes_arg(a),
                    &backing_mounts(&backing_file(a), &env_arg(a))?,
                    &backing_file(a),
                    footprints.as_deref(),
                )
            }
            "disk_probe" => Ok(probe(
                &paths(&a["paths"]),
                a["threshold"].as_u64().unwrap_or(MIN_FREE_BYTES),
            )),
            "disk_gate_paths" => {
                let arches: Vec<String> =
                    serde_json::from_value(a["arches"].clone()).unwrap_or_default();
                Ok(json!(gate_paths(&path_arg(a, "repo")?, &arches)))
            }
            "disk_enospc_detail" => Ok(json!(enospc_detail(&path_arg(a, "repo")?))),
            "disk_admission_lines" => {
                // The status that feeds these is the facade's (it measured the volumes);
                // a failure to produce it arrives as `status_error`.
                let st = match a["status_error"].as_str() {
                    Some(e) => Err(Error::new(e)),
                    None => Ok(a["status"].clone()),
                };
                Ok(json!(admission_lines(
                    st,
                    a["arch_count"].as_u64().unwrap_or(0) as usize
                )))
            }
            "disk_requests" => Ok(json!(REQUESTS
                .iter()
                .map(|(k, v)| ((*k).to_owned(), json!(*v as u64)))
                .collect::<Map<_, _>>())),
            "disk_human" => Ok(json!(human(a["n"].as_u64().unwrap_or(0)))),
            "disk_free_bytes" => Ok(json!(
                free_bytes(&nearest_existing(&path_arg(a, "path")?)).ok()
            )),
            _ => Err(Error::new(format!("unknown disk operation {op}"))),
        }
    };
    run().map_err(|e| match e.kind {
        Some(_) => e,
        None => e.with_kind("admission"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hermetic `claim`: the real one reads VIBEOS_JOB_CLASS, and the gate runs this suite
    /// as `integration`, which ignores lane leases, so a test expecting contention from
    /// its own lane-class hold passed locally and failed under the gate. Tests that
    /// exercise a class call `claim_for` directly.
    fn claim(root: &Path, kind: &str, volumes: &[Value]) -> Result<Value> {
        claim_for(root, kind, volumes, "interactive")
    }
    /// The same for `claim_lease` and `reserve`: three tests of waiting lanes failed under the
    /// gate only (20261222-135755-4r4Dgc).
    fn claim_lease(root: &Path, kind: &str, volumes: &[Value], worktree: &Path) -> Result<Lease> {
        claim_lease_for(root, kind, volumes, worktree, "interactive")
    }
    fn reserve(
        root: &Path,
        kind: &str,
        probe: impl FnMut() -> Result<Vec<Value>>,
        worktree: &Path,
        wait_s: f64,
        poll_s: f64,
        say: &mut dyn FnMut(&str),
    ) -> Result<Lease> {
        reserve_for(root, kind, probe, worktree, wait_s, poll_s, say, "interactive")
    }

    fn volume(free: u64) -> Vec<Value> {
        vec![json!({"device": "1", "path": "/fixture", "free_bytes": free})]
    }
    /// One build's budget. Derived, so re-measuring REQUESTS cannot change what a test says.
    const BUILD: u64 = (REQUESTS[0].1 as u64) << 30;
    /// Room for exactly one build plus a check-tooling job, and not two builds.
    const ONE_BUILD: u64 = BUILD + ((20 + 4 + 1) << 30);

    #[test]
    fn a_status_that_looks_at_a_new_lease_does_not_refuse_its_owner() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let done = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    while !done.load(std::sync::atomic::Ordering::Relaxed) {
                        // What it says of a lease half written does not matter here.
                        let _ = live(root, false);
                    }
                });
            }
            let refused: Vec<String> = (0..300)
                .filter_map(|_| claim_lease(root, "build", &volume(ONE_BUILD), root).err())
                .map(|e| e.message)
                .collect();
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            assert!(refused.is_empty(), "{} of 300: {}", refused.len(), refused[0]);
        });
    }

    fn hold(root: &Path, kind: &str, volumes: &[Value]) -> crate::trim::Held {
        let meta = claim_for(root, kind, volumes, "interactive").unwrap();
        let path = root.join(format!("lease-{kind}-{}.json", std::process::id()));
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        assert!(try_lock(&f).unwrap());
        let mut lease = meta.clone();
        lease["version"] = json!(1);
        (&f).write_all(lease.to_string().as_bytes()).unwrap();
        crate::trim::Held(f)
    }

    #[test]
    fn a_backing_host_is_charged_only_to_jobs_writing_to_the_guest_it_backs() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("backing");
        fs::write(&file, "# comment\n/mnt/c\n/mnt/g  /proc   # elsewhere\n").unwrap();
        let pairs = backing_pairs(&file, &Env::new()).unwrap();
        assert_eq!(
            pairs,
            vec![
                (PathBuf::from("/mnt/c"), PathBuf::from("/")),
                (PathBuf::from("/mnt/g"), PathBuf::from("/proc")),
            ]
        );
        let written = vec![tmp.path().to_path_buf()];
        let on_tmp = vec![(PathBuf::from("/host"), tmp.path().join("not-yet-created"))];
        assert_eq!(backing_for(&written, on_tmp), vec![PathBuf::from("/host")]);
        let on_proc = vec![(PathBuf::from("/host"), PathBuf::from("/proc"))];
        assert!(backing_for(&written, on_proc).is_empty(), "/proc is never a build's device");
    }

    #[test]
    fn what_a_running_build_has_written_is_not_charged_twice() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let (floor, build) = (20u64 << 30, BUILD);
        let mut first = claim_lease(&root, "build", &volume(ONE_BUILD), tmp.path()).unwrap();
        // It has since written all but 2 GiB, which `free` already shows gone.
        first.record_consumed(&root, "1", BUILD - (2 << 30)).unwrap();
        let free = floor + (2 << 30) + build + (1 << 30);
        assert!(free < floor + build + build, "the old full charge refused this");
        let second = claim_lease(&root, "build", &volume(free), tmp.path()).unwrap();
        assert_eq!(live(&root, false).unwrap().len(), 2);
        // Without the record it is contention, as before.
        drop(second);
        first.record_consumed(&root, "1", 0).unwrap();
        let err = claim_lease(&root, "build", &volume(free), tmp.path()).err().unwrap();
        assert_eq!(err.kind.as_deref(), Some("contention"));
    }

    #[test]
    fn a_build_holds_no_more_than_its_remaining_edges_can_write() {
        let g = |n: u64| n << 30;
        let edges = |n: u64| n * EDGE_BYTES + TAIL_BYTES;
        assert_eq!(held(g(12), 0, None), g(12), "no progress yet: the whole budget");
        assert_eq!(held(g(12), 0, Some(5000)), g(12), "never more than the budget");
        assert_eq!(held(g(12), 0, Some(100)), edges(100));
        assert_eq!(held(g(12), g(5), Some(5000)), g(7), "what is written is gone from free");
        assert_eq!(held(g(12), g(40), Some(400)), TAIL_BYTES, "a tail until the build ends");
        assert_eq!(held(g(1), g(40), Some(0)), g(1), "nor a tail above the budget");
    }

    #[test]
    fn a_nearly_finished_build_does_not_refuse_the_next_one() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let (floor, build) = (20u64 << 30, BUILD);
        let mut first = claim_lease(&root, "build", &volume(ONE_BUILD), tmp.path()).unwrap();
        let free = floor + build + TAIL_BYTES + (1 << 30);
        let refused = |root: &Path| {
            claim_lease(root, "build", &volume(free), tmp.path()).err().map(|e| e.kind)
        };
        // It has written little, but only ten edges are left to write anything.
        first.record_progress(&root, "1", 1 << 30, Some(10)).unwrap();
        assert!(refused(&root).is_none());
        // The same build with its work ahead of it still holds its room, and the floor stands.
        first.record_progress(&root, "1", 1 << 30, Some(800)).unwrap();
        assert_eq!(refused(&root), Some(Some("contention".into())));
        assert!(overruns(&first.meta).is_empty(), "giving room back is not an overrun");
        first.record_progress(&root, "1", BUILD + 1, Some(800)).unwrap();
        assert_eq!(overruns(&first.meta), vec![("1".into(), BUILD + 1, BUILD)]);
    }

    fn raise(l: &mut Lease, root: &Path, total: u64, free: u64, wait: f64, yield_s: f64) -> Result<f64> {
        l.resize(root, total, &BTreeMap::new(), || Ok(volume(free)), wait, 0.01, yield_s, &mut |_| {})
    }
    fn as_class(l: &mut Lease, root: &Path, class: &str) {
        l.meta["job_class"] = json!(class);
        let _lock = admission_lock(root).unwrap();
        l.publish().unwrap();
    }
    const G: u64 = 1 << 30;

    #[test]
    fn the_planned_steps_size_the_hold() {
        assert_eq!(planned_bytes(26 * G, Some(0)), TAIL_BYTES);
        assert_eq!(planned_bytes(26 * G, Some(100)), 100 * EDGE_BYTES + TAIL_BYTES);
        assert_eq!(planned_bytes(26 * G, Some(5000)), 26 * G, "never past the budget");
        assert_eq!(planned_bytes(26 * G, None), 26 * G, "an unknown count is not a small one");
        // MEASURED: (steps, GiB written) of the large builds that 20 MiB a step was too little for.
        for (steps, wrote) in [(684, 19.2), (685, 19.6), (756, 21.0), (789, 21.1)] {
            assert!(planned_bytes(26 * G, Some(steps)) as f64 > wrote * GIB, "{steps} steps wrote {wrote} GiB");
        }
    }

    #[test]
    fn builds_that_start_and_raise_together_never_pass_the_headroom() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let free = 20 * G + 40 * G;
        // By class: a landing build passes lanes' reservations by design, so what each class
        // may write must fit on its own.
        let holding = [0, 0].map(std::sync::atomic::AtomicU64::new);
        let most = [0, 0].map(std::sync::atomic::AtomicU64::new);
        std::thread::scope(|s| {
            for n in 0..24u64 {
                let (root, holding, most, dir) = (&root, &holding, &most, tmp.path());
                s.spawn(move || {
                    use std::sync::atomic::Ordering::SeqCst;
                    let class = usize::from(n % 2 == 0);
                    // Claimed as its class, as a real build does. Relabelled afterwards, it was
                    // not counted by a landing build that raised in between: 50 GiB of 40.
                    let name = ["interactive", "integration"][class];
                    let mut l =
                        reserve_for(root, "build-warm", || Ok(volume(free)), dir, 60.0, 0.01, &mut |_| {}, name).unwrap();
                    let want = [5 * G, 26 * G, 14 * G][n as usize % 3];
                    raise(&mut l, root, want, free, 60.0, 0.02).unwrap();
                    // From here the build writes.
                    most[class].fetch_max(holding[class].fetch_add(want, SeqCst) + want, SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    holding[class].fetch_sub(want, SeqCst);
                    drop(l);
                });
            }
        });
        for most in most {
            let most = most.into_inner();
            assert!((26 * G..=40 * G).contains(&most), "{}", gib(most));
        }
        assert!(live(&root, true).unwrap().is_empty(), "everyone finished");
    }

    #[test]
    fn lanes_raising_together_stay_above_the_floor() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let free = 80 * G;
        let mut leases: Vec<Lease> = (0..7)
            .map(|_| claim_lease(&root, "build-warm", &volume(free), tmp.path()).unwrap())
            .collect();
        assert!(claim_lease(&root, "build-warm", &volume(free), tmp.path()).is_err(), "7 x 8 + 20 = 76");
        let got = leases.iter_mut().filter_map(|l| raise(l, &root, 26 * G, free, 0.0, 300.0).ok()).count();
        assert!(got >= 1, "those that wait make room");
        assert!(free >= 20 * G + reserved_on(&live(&root, false).unwrap(), "1"));
    }

    #[test]
    fn waiting_raises_cannot_block_each_other() {
        for class in ["interactive", "integration"] {
            // At once for the first pass (nobody insists), and with every claim standing.
            for yield_s in [300.0, 0.0] {
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path().join("disk");
                let free = 50 * G; // room for one raise of 26, not two
                let mut both: Vec<Lease> = (0..2)
                    .map(|_| claim_lease(&root, "build-warm", &volume(free), tmp.path()).unwrap())
                    .collect();
                for l in &mut both {
                    as_class(l, &root, class);
                }
                std::thread::scope(|s| {
                    for mut l in both.drain(..) {
                        let root = &root;
                        s.spawn(move || {
                            // One after the other: in a standoff both run out of waiting time.
                            raise(&mut l, root, 26 * G, free, 30.0, yield_s).unwrap();
                            std::thread::sleep(std::time::Duration::from_millis(50));
                        });
                    }
                });
            }
        }
    }

    #[test]
    fn a_landing_builds_raise_goes_before_waiting_lanes() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let mut gate = claim_lease(&root, "build-warm", &volume(200 * G), tmp.path()).unwrap();
        as_class(&mut gate, &root, "integration");
        let mut lane = claim_lease(&root, "build-warm", &volume(200 * G), tmp.path()).unwrap();
        let mut other = claim_lease(&root, "build-warm", &volume(200 * G), tmp.path()).unwrap();
        as_class(&mut other, &root, "integration");
        // Another landing build holds the room, so the gate's raise has to wait.
        raise(&mut other, &root, 26 * G, 200 * G, 0.0, 300.0).unwrap();
        let free = 70 * G;
        let e = raise(&mut lane, &root, 26 * G, 60 * G, 0.0, 300.0).unwrap_err();
        assert_eq!(e.kind.as_deref(), Some("contention"));
        let e = raise(&mut gate, &root, 26 * G, free, 0.0, 300.0).unwrap_err();
        assert!(e.message.contains("70.0 GiB free") && e.message.contains("26.0 live reservations"), "{e}");
        // The room comes free: the lane asks first, and still counts the gate's claim.
        drop(other);
        assert!(raise(&mut lane, &root, 26 * G, free, 0.0, 300.0).is_err());
        assert_eq!(raise(&mut gate, &root, 26 * G, free, 0.0, 300.0).unwrap(), 0.0);
    }

    #[test]
    fn a_waiting_lane_yields_first_and_then_keeps_its_place() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let free = 60 * G;
        let running = claim_lease(&root, "build", &volume(free), tmp.path()).unwrap();
        let mut waiting = claim_lease(&root, "build-warm", &volume(free), tmp.path()).unwrap();
        let small = |root: &Path| claim_lease(root, "build-warm", &volume(free), tmp.path());
        assert!(raise(&mut waiting, &root, 26 * G, free, 0.0, 300.0).is_err());
        assert!(small(&root).is_ok(), "its unused hold is given back");
        assert!(raise(&mut waiting, &root, 26 * G, free, 0.0, 0.0).is_err());
        assert!(small(&root).is_err(), "after a while its claim counts");
        drop(running);
        raise(&mut waiting, &root, 26 * G, free, 0.0, 0.0).unwrap();
        assert_eq!(waiting.meta["reservations"]["1"], json!(26 * G));
    }

    #[test]
    fn a_waiting_claim_is_not_room_the_build_already_has() {
        for class in ["interactive", "integration"] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().join("disk");
            let mut running = claim_lease(&root, "build", &volume(60 * G), tmp.path()).unwrap();
            let mut waiting = claim_lease(&root, "build-warm", &volume(60 * G), tmp.path()).unwrap();
            as_class(&mut running, &root, class);
            as_class(&mut waiting, &root, class);
            // It needs 72 GiB and claims its 26 while it waits: every further try is refused
            // too, and less so with less free.
            for free in [60, 60, 71, 47] {
                let e = raise(&mut waiting, &root, 26 * G, free * G, 0.0, 0.0).unwrap_err();
                assert_eq!(e.kind.as_deref(), Some("contention"), "{class}, {free} GiB free");
            }
            let e = raise(&mut waiting, &root, 26 * G, 21 * G, 0.0, 0.0).unwrap_err();
            assert_eq!(e.kind.as_deref(), Some("admission"), "{class}");
            raise(&mut waiting, &root, 26 * G, 72 * G, 0.0, 0.0).unwrap();
            // Granted: now it has them, and asking again takes nothing more.
            raise(&mut waiting, &root, 26 * G, 21 * G, 0.0, 0.0).unwrap();
        }
    }

    #[test]
    fn a_raise_counts_what_is_written_and_a_full_disk_refuses_at_once() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let mut l = claim_lease(&root, "build-warm", &volume(40 * G), tmp.path()).unwrap();
        let done = BTreeMap::from([("1".to_owned(), 6 * G)]);
        l.resize(&root, 26 * G, &done, || Ok(volume(40 * G)), 0.0, 0.01, 300.0, &mut |_| {}).unwrap();
        assert_eq!(reserved_on(&live(&root, false).unwrap(), "1"), 20 * G);
        // Giving room back needs none, however full the disk is.
        l.resize(&root, 7 * G, &done, || Ok(volume(1 * G)), 0.0, 0.01, 300.0, &mut |_| {}).unwrap();
        let e = raise(&mut l, &root, 26 * G, 30 * G, 30.0, 300.0).unwrap_err();
        assert_eq!(e.kind.as_deref(), Some("admission"), "waiting would not help");
    }

    #[test]
    fn a_job_that_asks_for_nothing_does_not_wait_for_the_others() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let _build = claim_lease(&root, "build", &volume(47 * G), tmp.path()).unwrap();
        assert!(claim(&root, "land", &volume(30 * G)).is_ok());
        assert!(claim(&root, "land", &volume(19 * G)).is_err(), "the floor still stands");
    }

    #[test]
    fn progress_is_the_builds_own_not_the_manifests() {
        let log = "[0/2] Re-checking globbed directories...\n[1/2] Re-running CMake...\n";
        assert_eq!(ninja_progress(log), None);
        let log = format!("{log}[7/937] Cargo-linking a.dll\nwarning: [x/y] noise\n");
        assert_eq!(ninja_progress(&log), Some((7, 937)));
    }

    /// Counted on a shell of its own: this process's count also moves with every other test's
    /// temp files, and deleting one before it is written back takes bytes off (it read 8069120
    /// for 8 MiB, 2026-12-20).
    #[test]
    fn a_finished_childs_writes_still_count() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        // On a disk, which /tmp may not be, and out of the sources, whose name it changed.
        let exe = std::env::current_exe().unwrap();
        let tmp = tempfile::Builder::new().tempdir_in(exe.parent().unwrap()).unwrap();
        let dd = "dd if=/dev/zero of=\"$0\" bs=1M count=8 conv=fsync status=none && echo done && read _";
        let mut shell = Command::new("sh")
            .args(["-c", dd])
            .arg(tmp.path().join("x"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut said = String::new();
        BufReader::new(shell.stdout.take().unwrap()).read_line(&mut said).unwrap();
        // dd has been reaped; only the shell, waiting on its stdin, is left to ask.
        let grew = tree_writes(shell.id());
        drop(shell.stdin.take());
        let _ = shell.wait();
        assert_eq!(said, "done\n");
        // 8 MiB less a page in 3 runs of 300, cause unknown; a child not counted reads near 0.
        assert!(grew >= 7 << 20, "{grew}");
    }

    #[test]
    fn a_rewritten_lease_stays_readable_and_reports_an_overrun() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let mut lease = claim_lease(&root, "build", &volume(ONE_BUILD), tmp.path()).unwrap();
        lease.record_consumed(&root, "1", 123_456_789_012).unwrap();
        lease.record_consumed(&root, "1", 1).unwrap(); // shorter text: padded, never torn
        let seen = live(&root, false).unwrap();
        assert_eq!(seen[0]["consumed"]["1"], json!(1));
        assert!(overruns(&lease.meta).is_empty());
        lease.record_consumed(&root, "1", BUILD + 1).unwrap();
        assert_eq!(overruns(&lease.meta), vec![("1".into(), BUILD + 1, BUILD)]);
    }

    #[test]
    fn a_lease_is_live_while_held_and_gone_when_dropped() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let v = volume(ONE_BUILD);
        let lease = reserve(&root, "build", || Ok(v.clone()), tmp.path(), 0.0, 0.01, &mut |_| {}).unwrap();
        // what a Python reader (diskspace.status, another lane's claim) sees
        let seen = live(&root, false).unwrap();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0]["kind"], "build");
        assert_eq!(seen[0]["pid"], json!(std::process::id()));
        assert_eq!(seen[0]["reservations"]["1"], json!(BUILD));
        let second = reserve(&root, "build", || Ok(v.clone()), tmp.path(), 0.0, 0.01, &mut |_| {});
        assert_eq!(second.err().unwrap().kind.as_deref(), Some("contention"));
        drop(lease);
        assert!(live(&root, false).unwrap().is_empty());
        let names: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert!(
            names
                .iter()
                .all(|n| !n.to_string_lossy().starts_with("lease-")),
            "{names:?}"
        );
    }

    #[test]
    fn retries_remeasure_capacity_in_both_directions() {
        for (next, enough) in [(20 + 2 * (BUILD >> 30), true), (25, false)] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().join("disk");
            let _first = claim_lease(&root, "build", &volume(ONE_BUILD), tmp.path()).unwrap();
            let mut samples = [ONE_BUILD, next << 30].into_iter();
            let result = reserve(
                &root,
                "build",
                || Ok(volume(samples.next().expect("unexpected third probe"))),
                tmp.path(),
                30.0,
                0.0,
                &mut |_| {},
            );
            assert!(samples.next().is_none());
            if enough {
                assert!(result.is_ok());
            } else {
                assert_eq!(result.err().unwrap().kind.as_deref(), Some("admission"));
            }
        }
    }

    #[test]
    fn contention_waits_once_and_a_full_disk_refuses_at_once() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let v = volume(ONE_BUILD);
        let _first = reserve(&root, "build", || Ok(v.clone()), tmp.path(), 0.0, 0.01, &mut |_| {}).unwrap();
        let mut heard = Vec::new();
        let t = std::time::Instant::now();
        let e = reserve(&root, "build", || Ok(v.clone()), tmp.path(), 0.2, 0.05, &mut |m| {
            heard.push(m.to_owned())
        })
        .err()
        .unwrap();
        assert_eq!(e.kind.as_deref(), Some("contention"));
        assert!(t.elapsed().as_secs_f64() >= 0.2, "it waited out the window");
        assert_eq!(
            heard.len(),
            1,
            "one waiting notice, not one per poll: {heard:?}"
        );
        assert!(heard[0].starts_with("disk admission: waiting for other jobs' reservations ("));
        let mut t = test_budget::fixed(std::time::Duration::from_secs(5));
        let full = reserve(
            &root,
            "build",
            || Ok(volume(5 << 30)),
            tmp.path(),
            30.0,
            0.05,
            &mut |_| {},
        )
        .err()
        .unwrap();
        assert_eq!(full.kind.as_deref(), Some("admission"));
        t.check(|| "a full disk does not wait".into());
    }

    #[test]
    fn the_gate_is_not_queued_behind_lane_reservations_but_lanes_yield_to_it() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        // Room for one build beside the floor, already reserved by a lane.
        let v = volume(BUILD + ((20 + 1) << 30));
        let lane = claim_for(&root, "build", &v, "interactive").unwrap();
        assert_eq!(lane["job_class"], "interactive");
        let _lane = hold(&root, "build", &v);
        let blocked = claim_for(&root, "build", &v, "background").unwrap_err();
        assert_eq!(blocked.kind.as_deref(), Some("contention"));
        // The gate's build is admitted past it...
        let gate = claim_for(&root, "build", &v, "integration").unwrap();
        assert_eq!(gate["job_class"], "integration");
        let path = root.join("lease-gate.json");
        let f = OpenOptions::new().read(true).write(true).create_new(true).open(&path).unwrap();
        assert!(try_lock(&f).unwrap());
        let mut meta = gate.clone();
        meta["version"] = json!(1);
        (&f).write_all(meta.to_string().as_bytes()).unwrap();
        // ...a second gate build still counts the first...
        let second = claim_for(&root, "build", &v, "integration").unwrap_err();
        assert_eq!(second.kind.as_deref(), Some("contention"));
        // ...and nobody passes the floor.
        let full = claim_for(&root, "build", &volume(25 << 30), "integration").unwrap_err();
        assert_eq!(full.kind.as_deref(), Some("admission"));
    }

    #[test]
    fn a_second_build_is_contention_and_a_full_disk_is_not() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let v = volume(ONE_BUILD);
        let _first = hold(&root, "build", &v);
        let second = claim(&root, "build", &v).unwrap_err();
        assert_eq!(second.kind.as_deref(), Some("contention"));
        assert!(
            second.to_string().contains(&format!("{} live reservations", gib(BUILD))),
            "{second}"
        );
        // A job that fits beside the live one is still admitted.
        assert!(claim(&root, "check-tooling", &v).is_ok());
        // Fail-fast admission ignores the live claim: it is not a full host.
        refuse_if_hopeless(&root, "build", &v).unwrap();
        let full = claim(&root, "build", &volume(5 << 30)).unwrap_err();
        assert_eq!(full.kind.as_deref(), Some("admission"));
        assert!(refuse_if_hopeless(&root, "build", &volume(0)).is_err());
    }

    #[test]
    fn a_pinned_policy_below_the_code_default_says_so() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert_eq!(stale_policy(root), None, "nothing pinned yet");
        policy(root, true).unwrap();
        assert_eq!(stale_policy(root), None, "freshly pinned from the defaults");
        let pin = |build: f64| {
            let mut p = policy(root, false).unwrap();
            p["requests_gib"]["build"] = json!(build);
            fs::write(root.join("policy.json"), p.to_string()).unwrap();
        };
        let want = REQUESTS[0].1;
        pin(want + 8.0);
        assert_eq!(stale_policy(root), None, "a higher pin is a choice");
        pin(want - 1.0);
        let said = stale_policy(root).unwrap();
        assert!(said.contains("build") && said.contains("policy.json"), "{said}");
        let st = status(root, root, &volume(ONE_BUILD), &[], Path::new("/x"), None).unwrap();
        assert!(admission_lines(Ok(st), 1)[0].contains(&said));
    }

    #[test]
    fn a_crashed_holder_is_reaped_and_status_never_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let host = tmp.path();
        let st = status(&root, host, &volume(ONE_BUILD), &[], Path::new("/x"), None).unwrap();
        assert_eq!(st["leases"], json!([]));
        assert!(!root.exists(), "status is read-only");
        let v = volume(ONE_BUILD);
        let held = hold(&root, "build", &v);
        let st = status(&root, host, &v, &[], Path::new("/x"), None).unwrap();
        assert_eq!(st["filesystems"][0]["reserved_bytes"], json!(BUILD));
        assert_eq!(
            st["backing_mounts"],
            json!("UNARMED: list the host volumes in /x")
        );
        drop(held); // the kernel releases the flock, as for a killed process
        assert_eq!(live(&root, false).unwrap().len(), 0);
        assert_eq!(
            fs::read_dir(&root).unwrap().count(),
            2,
            "policy + orphan, not reaped"
        );
        claim(&root, "build", &v).unwrap();
        assert_eq!(
            fs::read_dir(&root).unwrap().count(),
            1,
            "orphan reaped under claim"
        );
    }

    #[test]
    fn foreign_live_metadata_fails_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        fs::create_dir_all(&root).unwrap();
        let f = File::create(root.join("lease-foreign.json")).unwrap();
        assert!(try_lock(&f).unwrap());
        (&f).write_all(br#"{"version":2,"reservations":{}}"#)
            .unwrap();
        let e = claim(&root, "build", &volume(ONE_BUILD)).unwrap_err();
        assert!(e.to_string().contains("unreadable live"), "{e}");
    }

    #[test]
    fn invalid_policies_fail_closed_and_edits_are_reloaded() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for bad in [
            "{}",
            "null",
            "{",
            r#"{"version":2}"#,
            r#"{"version":1,"min_free_gib":0,"requests_gib":{"build":32,"check-tooling":4,"gate":0,"land":0}}"#,
            r#"{"version":1,"min_free_gib":true,"requests_gib":{"build":32,"check-tooling":4,"gate":0,"land":0}}"#,
            r#"{"version":1,"min_free_gib":20,"requests_gib":{"build":32,"check-tooling":4,"gate":0}}"#,
        ] {
            fs::write(root.join("policy.json"), bad).unwrap();
            let e = claim(root, "build", &volume(ONE_BUILD)).unwrap_err();
            assert_eq!(e.kind.as_deref(), Some("admission"), "{bad}");
        }
        fs::remove_file(root.join("policy.json")).unwrap();
        claim(root, "build", &volume(ONE_BUILD)).unwrap();
        let mut p = policy(root, false).unwrap();
        assert_eq!(
            p["requests_gib"]["build"],
            json!(REQUESTS[0].1 as u64),
            "the first claim pins the defaults"
        );
        p["min_free_gib"] = json!(50);
        fs::write(root.join("policy.json"), p.to_string()).unwrap();
        assert!(
            claim(root, "build", &volume(ONE_BUILD)).is_err(),
            "policy reloaded"
        );
    }

    #[test]
    fn the_host_file_names_the_backing_volumes_and_beats_a_stale_export() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("disk-backing-mounts");
        let env: Env = [(
            "VIBEOS_DISK_BACKING_MOUNTS".to_owned(),
            "/mnt/g:/mnt/h".to_owned(),
        )]
        .into_iter()
        .collect();
        assert_eq!(
            backing_mounts(&f, &env).unwrap(),
            [PathBuf::from("/mnt/g"), PathBuf::from("/mnt/h")]
        );
        assert!(
            backing_mounts(&f, &Env::new()).unwrap().is_empty(),
            "unarmed"
        );
        fs::write(
            &f,
            "# dynamic root vhdx host\n/mnt/c\n\n/mnt/x  # another\n",
        )
        .unwrap();
        assert_eq!(
            backing_mounts(&f, &env).unwrap(),
            [PathBuf::from("/mnt/c"), PathBuf::from("/mnt/x")]
        );
    }

    #[test]
    fn filesystems_count_each_device_once() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().to_path_buf();
        let v = filesystems(&[p.clone(), p.join("not/yet/created"), p.join("..")]).unwrap();
        let devs: std::collections::BTreeSet<String> =
            v.iter().map(|x| x["device"].to_string()).collect();
        assert_eq!(devs.len(), v.len());
    }

    #[test]
    fn the_probe_prints_the_number() {
        assert_eq!(human(1023), "1023B");
        assert_eq!(human(5 << 30), "5.0G");
        assert_eq!(human(192 << 10), "192.0K");
        let tmp = tempfile::tempdir().unwrap();
        let rep = probe(
            &[tmp.path().to_path_buf(), tmp.path().join("build-x")],
            u64::MAX,
        );
        assert_eq!(rep["ok"], json!(false));
        let lines = rep["lines"].as_array().unwrap();
        assert!(lines[0].as_str().unwrap().starts_with("DISK_FULL: "));
        assert_eq!(
            rep["free"].as_object().unwrap().len(),
            1,
            "one report per filesystem"
        );
        assert_eq!(probe(&[tmp.path().to_path_buf()], 0)["ok"], json!(true));
    }

    #[test]
    fn admission_lines_mark_short_headroom_and_report_failures() {
        let st = json!({
            "policy": {"min_free_gib": 20, "requests_gib": {"build": 12, "check-tooling": 4}},
            "filesystems": [
                {"path": "/a", "unreserved_above_floor_bytes": 100u64 << 30},
                {"path": "/b", "unreserved_above_floor_bytes": 10u64 << 30},
            ],
        });
        let lines = admission_lines(Ok(st), 3);
        assert_eq!(
            lines[0],
            "admission: 100.0G unreserved above the 20G floor on /a (3-arch run requests ~40G)"
        );
        assert!(lines[1].ends_with("~40G)  << SHORT"));
        let failed = admission_lines(Err(Error::new("boom")), 0);
        assert_eq!(failed, ["admission headroom unavailable (boom)"]);
    }
    #[test]
    fn an_unpinned_kind_has_a_budget_without_changing_the_shared_policy() {
        let tmp = tempfile::tempdir().unwrap();
        let policy = policy(tmp.path(), true).unwrap();
        assert!(policy["requests_gib"].get("build-tests").is_none(), "the policy schema is unchanged");
        assert_eq!(budget_bytes(&policy, "build-tests").unwrap(), 1u64 << 30);
        assert!(budget_bytes(&policy, "nonsense").is_err());
    }

}
