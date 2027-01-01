//! The artifact store's collection, holding the store's lock only for short moments.
//!
//! `Store::gc` holds `gc.lock` from its first look to its last removal, and every build start
//! needs that lock: 164 to 193 s of standstill per run (2026-12-27). Here the store is read
//! without the lock, and what looks unused is removed in small groups under it.
//!
//! What may have come back into use meanwhile is found through inotify. Everything that puts an
//! entry to use renames a file into `refs`, `leases` or `actions` while it holds `gc.lock`, in
//! every version of the store's code. The kernel queues the notice before that rename returns, so
//! once the lock is ours, all of them are there to read, and reading what they name is enough.
//! The watches start before the first look, so nothing falls between the two.
//!
//! The order keeps the store whole if this process dies at any point: references first, then
//! actions with no action left that depends on them, then bodies that no action names; each kind
//! is on disk before the next begins. Disk syncs happen between holds, never under the lock.
//!
//! Here and not in `artifact_store.rs`, which is part of the artifact identity: a change there
//! rebuilds every cell in every lane. When that file changes for another reason, `Store::gc` can
//! go. Until then a few lines are here twice (torn leases, abandoned stages).
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs, io,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::MetadataExt,
    },
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vibeos_build::{
    artifact_store::{self as store, exists, owner_alive, read_json, Store, SCHEMA},
    Error, Result,
};

/// A hold ends with the removal that passes this; control-plane's limit is 2 s (2026-12-31).
pub const HOLD: Duration = Duration::from_millis(500);
/// The least time between two holds, for the builds that wait: `flock` has no queue.
pub const PAUSE: Duration = Duration::from_millis(50);
/// How often the notices are taken from the kernel, which keeps at most
/// /proc/sys/fs/inotify/max_queued_events of them (16,384). One cell binds a dozen references.
const DRAIN: Duration = Duration::from_millis(50);
/// Reads side by side. Nobody waits for them, and every build shares the disk.
const READERS: usize = 6;

fn err(e: impl std::fmt::Display) -> Error {
    Error::new(e.to_string())
}

/// The folders whose files say what is in use.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Kind {
    Refs,
    Leases,
    Actions,
}
const KINDS: [(Kind, &str); 3] = [(Kind::Refs, "refs"), (Kind::Leases, "leases"), (Kind::Actions, "actions")];

/// The `.json` names that appeared in those folders and nobody has looked at yet.
struct Watch {
    fd: OwnedFd,
    kinds: HashMap<i32, Kind>,
    new: BTreeSet<(Kind, String)>,
    lost: bool,
}

impl Watch {
    fn start(base: &Path) -> Result<Self> {
        // SAFETY: no pointers; the descriptor is ours alone.
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        if fd < 0 {
            return Err(err(format!("inotify: {}", io::Error::last_os_error())));
        }
        // SAFETY: just opened, and owned by nothing else.
        let mut watch = Self { fd: unsafe { OwnedFd::from_raw_fd(fd) }, kinds: HashMap::new(), new: BTreeSet::new(), lost: false };
        for (kind, folder) in KINDS {
            let path = std::ffi::CString::new(base.join(folder).into_os_string().into_encoded_bytes()).map_err(err)?;
            // SAFETY: an open descriptor and a string that ends in 0.
            let wd = unsafe {
                libc::inotify_add_watch(fd, path.as_ptr(), libc::IN_MOVED_TO | libc::IN_CREATE | libc::IN_CLOSE_WRITE | libc::IN_ONLYDIR)
            };
            if wd < 0 {
                return Err(err(format!("inotify on {}: {}", base.join(folder).display(), io::Error::last_os_error())));
            }
            watch.kinds.insert(wd, kind);
        }
        Ok(watch)
    }

    fn drain(&mut self) -> Result<()> {
        let mut buffer = vec![0u8; 64 << 10];
        loop {
            // SAFETY: at most `len` bytes into a buffer of that length.
            let n = unsafe { libc::read(self.fd.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };
            if n < 0 {
                let e = io::Error::last_os_error();
                match e.kind() {
                    io::ErrorKind::WouldBlock => return Ok(()),
                    io::ErrorKind::Interrupted => continue,
                    _ => return Err(err(format!("inotify: {e}"))),
                }
            }
            // struct inotify_event: wd i32, mask u32, cookie u32, len u32, name of len bytes.
            let mut rest = &buffer[..n as usize];
            while rest.len() >= 16 {
                let word = |at: usize| u32::from_ne_bytes(rest[at..at + 4].try_into().unwrap());
                let (wd, mask, len) = (word(0) as i32, word(4), word(12) as usize);
                let name = &rest[16..16 + len];
                let name = String::from_utf8_lossy(name.split(|b| *b == 0).next().unwrap()).into_owned();
                // The folder itself going away counts as lost too.
                self.lost |= mask & (libc::IN_Q_OVERFLOW | libc::IN_IGNORED | libc::IN_UNMOUNT) != 0;
                if let Some(kind) = self.kinds.get(&wd).filter(|_| name.ends_with(".json")) {
                    self.new.insert((*kind, name));
                }
                rest = &rest[16 + len..];
            }
        }
    }
}

/// What a collection keeps of one manifest; a whole one is 147 KB (`Store::gc`).
struct Kept {
    dependencies: Vec<String>,
    blobs: Vec<String>,
    fresh: bool,
}

/// Where a test may step in, and where production does nothing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At {
    /// The candidates are known; nothing has been removed.
    Collected,
    /// Under the lock, before what changed is read.
    Locked,
    /// The lock is free again.
    Released,
    /// One file was removed.
    Removed,
}

pub struct Options<'a> {
    /// What changed less than this many seconds ago stays.
    pub grace: f64,
    /// Whether the build that a reference belongs to can still exist.
    pub alive: &'a (dyn Fn(&Value) -> Result<bool> + Sync),
    pub hold: Duration,
    pub pause: Duration,
    pub step: &'a mut dyn FnMut(At),
}

struct Sweep<'a> {
    store: &'a Store,
    watch: &'a Mutex<Watch>,
    manifests: HashMap<String, Kept>,
    /// Actions in use, with everything they depend on, and their bodies.
    used: HashSet<String>,
    bodies: HashSet<String>,
    holds: u64,
    longest: Duration,
}

fn seconds(at: SystemTime) -> f64 {
    at.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

fn mtime(m: &fs::Metadata) -> f64 {
    m.mtime() as f64 + m.mtime_nsec() as f64 / 1e9
}

fn unless_gone<T>(found: io::Result<T>) -> Result<Option<T>> {
    match found {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn unlink(p: &Path) -> Result<()> {
    unless_gone(fs::remove_file(p)).map(|_| ())
}

fn sync(folder: &Path) -> Result<()> {
    store::fsync_dir(folder).map_err(err)
}

/// The `.json` files of a folder, by name without the ending.
fn names(folder: &Path) -> Result<Vec<String>> {
    let mut v = vec![];
    for e in fs::read_dir(folder)? {
        if let Some(n) = e?.file_name().to_str().and_then(|n| n.strip_suffix(".json")) {
            v.push(n.to_owned());
        }
    }
    v.sort();
    Ok(v)
}

fn strings(v: &Value, field: Option<&str>, what: &str) -> Result<Vec<String>> {
    v.as_array()
        .and_then(|a| a.iter().map(|v| field.map_or(v, |f| &v[f]).as_str().map(str::to_owned)).collect())
        .ok_or_else(|| err(format!("store: invalid {what}")))
}

fn is_key(k: &str) -> bool {
    k.len() == 64 && k.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `read` for every name, a few at a time and in their order.
fn each<T: Send>(names: &[String], read: impl Fn(&str) -> Result<T> + Sync) -> Result<Vec<T>> {
    let read = &read;
    std::thread::scope(|scope| {
        let workers: Vec<_> = names
            .chunks(names.len().div_ceil(READERS).max(1))
            .map(|c| scope.spawn(move || c.iter().map(|n| read(n)).collect::<Result<Vec<_>>>()))
            .collect();
        let mut all = Vec::with_capacity(names.len());
        for w in workers {
            all.extend(w.join().map_err(|_| err("store: a reader panicked"))??);
        }
        Ok(all)
    })
}

/// The object in a file that builds may replace or touch at any time, and the file's state from
/// before it was read; None if there is no such file. `read_json` refuses a file that changes
/// while it is read, which without the store's lock is no damage: it is read again.
fn current(path: &Path) -> Result<Option<(Value, fs::Metadata)>> {
    let state = |m: &fs::Metadata| (m.dev(), m.ino(), m.ctime(), m.ctime_nsec());
    let mut tries = 0;
    loop {
        let Some(before) = unless_gone(fs::symlink_metadata(path))? else { return Ok(None) };
        let e = match read_json(path) {
            Ok(v) => return Ok(Some((v, before))),
            Err(e) => e,
        };
        let now = unless_gone(fs::symlink_metadata(path))?;
        tries += 1;
        if now.is_some_and(|m| state(&m) == state(&before)) || tries == 100 {
            return Err(err(e));
        }
    }
}

/// A manifest, or None if there is none by this key.
fn manifest(s: &Store, k: &str, now: f64, grace: f64) -> Result<Option<Kept>> {
    let path = s.action_path(k).map_err(err)?;
    let Some((whole, found)) = current(&path)? else { return Ok(None) };
    let conflict = s.conflict_path(k).map_err(err)?;
    if exists(&conflict) {
        return Err(err(format!("store: action {k} is marked conflicting: {}", conflict.display())));
    }
    let named = store::action_key(&whole["descriptor"]).map_err(err)?;
    if whole["schema"] != SCHEMA || whole["action_key"] != k || named != k {
        return Err(err(format!("store: action identity/schema mismatch: {}", path.display())));
    }
    Ok(Some(Kept {
        dependencies: strings(&whole["dependency_actions"], None, "dependency actions")?,
        blobs: strings(&whole["outputs"], Some("sha256"), "outputs")?,
        fresh: now - mtime(&found) < grace,
    }))
}

/// A reference as it is now: its content, and whether it is younger than the grace.
fn reference(s: &Store, name: &str, now: f64, grace: f64) -> Result<Option<(Value, bool)>> {
    let path = s.base.join("refs").join(format!("{name}.json"));
    let Some((v, m)) = current(&path)? else { return Ok(None) };
    let (Some(lane), Some(consumer), Some(k)) = (v["lane"].as_str(), v["consumer"].as_str(), v["action_key"].as_str()) else {
        return Err(err(format!("store: invalid durable reference: {}", path.display())));
    };
    if v["schema"] != SCHEMA || !is_key(k) || s.ref_id(lane, consumer).map_err(err)? != name {
        return Err(err(format!("store: invalid durable reference: {}", path.display())));
    }
    Ok(Some((v, now - mtime(&m) < grace)))
}

enum Lease {
    Gone,
    /// What it pins, for a build that lives.
    Held(Vec<String>),
    /// Its build is gone.
    Stale,
    /// Unreadable since a power loss (`replace_lease` does not sync), and nobody's.
    Torn,
}

fn lease(s: &Store, id: &str) -> Result<Lease> {
    let path = s.lease_path(id).map_err(err)?;
    let Some(m) = unless_gone(fs::symlink_metadata(&path))? else { return Ok(Lease::Gone) };
    let Some(raw) = unless_gone(fs::read(&path))? else { return Ok(Lease::Gone) };
    let held = s.lock_held(&s.lease_lock(id).map_err(err)?).map_err(err)?;
    let Ok(v) = serde_json::from_slice::<Value>(&raw) else {
        let booted = fs::read_to_string("/proc/stat")?.lines()
            .find_map(|l| l.strip_prefix("btime ")?.trim().parse::<f64>().ok())
            .ok_or_else(|| err("no btime in /proc/stat"))?;
        if held || mtime(&m) >= booted {
            return Err(err(format!("store: unreadable lease of this boot or of a running build: {}", path.display())));
        }
        return Ok(Lease::Torn);
    };
    let actions = strings(&v["actions"], None, "supervisor pin inventory")?;
    if v["schema"] != SCHEMA || v["id"] != id || !actions.iter().all(|k| is_key(k)) {
        return Err(err(format!("store: invalid lease: {}", path.display())));
    }
    Ok(if held || owner_alive(&v["owner"]).map_err(err)? { Lease::Held(actions) } else { Lease::Stale })
}

#[derive(PartialEq, Clone, Copy)]
enum Stage {
    Kept,
    Abandoned,
    Torn,
}

/// `Store::stage_state`. A build makes, fills and removes its stage under its action's lock and
/// without `gc.lock`, and no later build takes over a stage: its name is random. So a stage whose
/// action's lock is free can be judged and removed without `gc.lock` as well.
fn stage(s: &Store, at: &Path, now: f64, grace: f64) -> Result<Stage> {
    let named = at.file_name().and_then(|n| n.to_str()).and_then(|n| n.rsplit_once('-'))
        .filter(|(k, r)| is_key(k) && r.len() == 32).map(|(k, _)| k.to_owned());
    let busy = |k: &str| s.lock_held(&s.action_lock(k).map_err(err)?).map_err(err);
    if let Some(k) = &named {
        if busy(k)? {
            return Ok(Stage::Kept);
        }
    }
    let Some(info) = unless_gone(fs::symlink_metadata(at))? else { return Ok(Stage::Kept) };
    if !info.is_dir() {
        return Err(err(format!("store: non-directory staging object: {}", at.display())));
    }
    let over = |changed: f64| now - changed >= grace;
    let path = at.join("producer.json");
    let producer = unless_gone(fs::read(&path))?.and_then(|raw| serde_json::from_slice::<Value>(&raw).ok());
    let Some(producer) = producer else {
        let changed = unless_gone(fs::symlink_metadata(&path))?.map_or(0.0, |m| mtime(&m)).max(mtime(&info));
        return Ok(if named.is_some() && over(changed) { Stage::Torn } else { Stage::Kept });
    };
    let k = producer["action_key"].as_str().filter(|k| is_key(k) && named.as_deref().is_none_or(|n| n == *k));
    let (Some(k), true) = (k, producer["schema"] == SCHEMA) else {
        return Err(err(format!("store: invalid staging producer: {}", at.display())));
    };
    let working = busy(k)? || owner_alive(&producer["owner"]).map_err(err)? && !exists(&at.join("failure.json"));
    Ok(if working || !over(mtime(&info)) { Stage::Kept } else { Stage::Abandoned })
}

impl Sweep<'_> {
    /// `k` is in use, and with it all it depends on. False if there is no such action: a lease
    /// may name one that its build is still making.
    fn mark(&mut self, k: &str, now: f64, grace: f64) -> Result<bool> {
        let mut todo = vec![k.to_owned()];
        while let Some(at) = todo.pop() {
            if self.used.contains(&at) {
                continue;
            }
            if !self.manifests.contains_key(&at) {
                match manifest(self.store, &at, now, grace)? {
                    Some(m) => self.manifests.insert(at.clone(), m),
                    None if at == k => return Ok(false),
                    None => return Err(err(format!("store: missing dependency action {at}"))),
                };
            }
            let m = &self.manifests[&at];
            self.bodies.extend(m.blobs.iter().cloned());
            todo.extend(m.dependencies.iter().cloned());
            self.used.insert(at);
        }
        Ok(true)
    }

    /// Whatever the notices name is in use from now on, however old it looks.
    fn catch_up(&mut self) -> Result<()> {
        let new = {
            let mut w = self.watch.lock().unwrap();
            w.drain()?;
            if w.lost {
                return Err(err("store: change notices were lost, so what is unused can't be told; nothing more was removed"));
            }
            std::mem::take(&mut w.new)
        };
        for (kind, file) in new {
            let name = file.trim_end_matches(".json");
            match kind {
                Kind::Refs => {
                    if let Some((r, _)) = reference(self.store, name, 0.0, 0.0)? {
                        let k = r["action_key"].as_str().unwrap();
                        if !self.mark(k, 0.0, 0.0)? && exists(&self.store.base.join("refs").join(&file)) {
                            return Err(err(format!("store: indexed/referenced action is missing: {k}")));
                        }
                    }
                }
                Kind::Leases => {
                    if let Lease::Held(actions) = lease(self.store, name)? {
                        for k in actions {
                            self.mark(&k, 0.0, 0.0)?;
                        }
                    }
                }
                Kind::Actions => {
                    self.mark(name, 0.0, 0.0)?;
                }
            }
        }
        Ok(())
    }

    /// `remove` for each of `items`, in short holds of the store's lock. Before the first removal
    /// of each hold, everything that came into use so far is known.
    fn in_holds<T>(&mut self, items: &[T], o: &mut Options<'_>, mut remove: impl FnMut(&mut Self, &T) -> Result<bool>) -> Result<usize> {
        let (mut at, mut removed) = (0, 0);
        while at < items.len() {
            self.catch_up()?; // most of it, while nobody waits
            let lock = self.store.gc_lock().map_err(err)?;
            let clock = Instant::now();
            (o.step)(At::Locked);
            self.catch_up()?;
            loop {
                if remove(self, &items[at])? {
                    removed += 1;
                    (o.step)(At::Removed);
                }
                at += 1;
                if at == items.len() || clock.elapsed() >= o.hold {
                    break;
                }
            }
            let held = clock.elapsed();
            drop(lock);
            self.holds += 1;
            self.longest = self.longest.max(held);
            (o.step)(At::Released);
            std::thread::sleep(o.pause.max(held / 2));
        }
        Ok(removed)
    }
}

/// Removes what no build can need any more, and says how much. The caller holds the claim that
/// keeps a second collection away.
pub fn collect(s: &Store, mut o: Options<'_>) -> Result<Value> {
    if !o.grace.is_finite() || o.grace < 0.0 {
        return Err(err("GC grace must be finite and nonnegative"));
    }
    let watch = Mutex::new(Watch::start(&s.base)?);
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        // The queue is short and the first look takes minutes.
        let drain = scope.spawn(|| {
            while !done.load(SeqCst) {
                // An error shows again in `catch_up`.
                let _ = watch.lock().unwrap().drain();
                std::thread::park_timeout(DRAIN);
            }
        });
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sweep(s, &watch, &mut o)));
        done.store(true, SeqCst);
        drain.thread().unpark();
        got.unwrap_or_else(|p| std::panic::resume_unwind(p))
    })
}

fn sweep(s: &Store, watch: &Mutex<Watch>, o: &mut Options<'_>) -> Result<Value> {
    let (now, grace, alive) = (seconds(SystemTime::now()), o.grace, o.alive);
    let base = &s.base;
    let mut w = Sweep { store: s, watch, manifests: HashMap::new(), used: HashSet::new(), bodies: HashSet::new(), holds: 0, longest: Duration::ZERO };

    // First look, without the lock. Whatever changes under it comes back as a notice.
    let (mut stale, mut torn) = (vec![], vec![]);
    let mut roots = BTreeSet::new();
    for id in names(&base.join("leases"))? {
        match lease(s, &id)? {
            Lease::Gone => {}
            Lease::Held(actions) => roots.extend(actions),
            Lease::Stale => stale.push(id),
            Lease::Torn => torn.push(id),
        }
    }
    let keys = names(&base.join("actions"))?;
    if let Some(k) = keys.iter().find(|k| !is_key(k)) {
        return Err(err(format!("store: invalid action filename {k}.json")));
    }
    for (k, m) in keys.iter().zip(each(&keys, |k| manifest(s, k, now, grace))?) {
        if let Some(m) = m {
            if m.fresh {
                roots.insert(k.clone());
            }
            w.manifests.insert(k.clone(), m);
        }
    }
    // Of a reference only its action is kept: there are 611,000. Dead: its build is gone.
    let refs = names(&base.join("refs"))?;
    let read = each(&refs, |n| {
        let Some((r, fresh)) = reference(s, n, now, grace)? else { return Ok(None) };
        Ok(Some((r["action_key"].as_str().unwrap().to_owned(), fresh || alive(&r)?)))
    })?;
    let mut dead = vec![];
    let mut named = BTreeMap::new();
    for (n, r) in refs.into_iter().zip(read) {
        match r {
            Some((k, true)) => drop(named.insert(k, n)),
            Some((_, false)) => dead.push(n),
            None => {}
        }
    }
    for k in &roots {
        w.mark(k, now, grace)?;
    }
    for (k, n) in &named {
        // Gone or changed since: the notice has the rest.
        if !w.mark(k, now, grace)? && reference(s, n, now, grace)?.is_some_and(|(r, _)| r["action_key"] == **k) {
            return Err(err(format!("store: indexed/referenced action is missing: {k}")));
        }
    }
    drop((roots, named));
    for b in &w.bodies {
        if !exists(&s.blob(b).map_err(err)?) {
            return Err(err(format!("store: an action in use is missing its blob {b}")));
        }
    }
    let actions = dependents_first(&w)?;
    let mut blobs = vec![];
    for prefix in fs::read_dir(base.join("blobs/sha256"))? {
        for e in fs::read_dir(prefix?.path())? {
            let p = e?.path();
            let digest = p.file_name().and_then(|n| n.to_str()).filter(|n| is_key(n)).unwrap_or_default().to_owned();
            if digest.is_empty() || s.blob(&digest).map_err(err)? != p {
                return Err(err(format!("store: invalid blob path: {}", p.display())));
            }
            let Some(m) = unless_gone(fs::symlink_metadata(&p))? else { continue };
            if w.bodies.contains(&digest) || now - mtime(&m) < grace {
                continue;
            }
            if store::digest_file(&p).map_err(err)?.0 != digest {
                return Err(err(format!("store: orphan/indexed blob digest mismatch: {}", p.display())));
            }
            blobs.push(digest);
        }
    }
    (o.step)(At::Collected);

    // References, and leases of builds that are gone.
    let n_dead = w.in_holds(&dead, o, |w, n| {
        // Bound again since, or its folder is back: then it counts.
        match reference(w.store, n, now, grace)? {
            None => return Ok(false),
            Some((r, fresh)) if fresh || alive(&r)? => {
                w.mark(r["action_key"].as_str().unwrap(), now, grace)?;
                return Ok(false);
            }
            Some(_) => {}
        }
        unlink(&w.store.base.join("refs").join(format!("{n}.json")))?;
        Ok(true)
    })?;
    let n_stale = w.in_holds(&stale, o, |w, id| {
        let gone = matches!(lease(w.store, id)?, Lease::Stale);
        if gone {
            unlink(&w.store.lease_path(id).map_err(err)?)?;
        }
        Ok(gone)
    })?;
    let n_torn = w.in_holds(&torn, o, |w, id| {
        let still = matches!(lease(w.store, id)?, Lease::Torn);
        if still {
            let kept = w.store.base.join("quarantine").join(format!("{id}.json.{:x}", (now * 1e6) as u64));
            fs::rename(w.store.lease_path(id).map_err(err)?, &kept)?;
            eprintln!("store: lease {id} was left unreadable before this machine started; nobody holds it; moved to {}", kept.display());
        }
        Ok(still)
    })?;
    sync(&base.join("refs"))?;
    sync(&base.join("leases"))?;

    let n_actions = w.in_holds(&actions, o, |w, k| {
        if w.used.contains(k) {
            return Ok(false);
        }
        unlink(&w.store.action_path(k).map_err(err)?)?;
        // And its summary record (`verified_summary_locked`).
        unlink(&w.store.base.join("verified/actions").join(&k[..2]).join(format!("{k}.json")))?;
        w.manifests.remove(k);
        Ok(true)
    })?;
    sync(&base.join("actions"))?;

    let mut prefixes = BTreeSet::new();
    let n_blobs = w.in_holds(&blobs, o, |w, b| {
        if w.bodies.contains(b) {
            return Ok(false);
        }
        unlink(&w.store.blob(b).map_err(err)?)?;
        // Its verified record goes with it (`verify_blob`).
        unlink(&w.store.base.join("verified").join(&b[..2]).join(format!("{b}.json")))?;
        prefixes.insert(b[..2].to_owned());
        Ok(true)
    })?;
    for p in prefixes {
        sync(&base.join("blobs/sha256").join(p))?;
    }

    let (mut abandoned, mut torn_stages, mut stages) = (0, 0, vec![]);
    for e in fs::read_dir(base.join("staging"))? {
        let p = e?.path();
        let state = stage(s, &p, now, grace)?;
        if state == Stage::Kept {
            continue;
        }
        if let Err(e) = store::remove_private_tree(&p) {
            if exists(&p) {
                return Err(err(e));
            }
        }
        stages.push(p.file_name().unwrap_or_default().to_string_lossy().into_owned());
        if state == Stage::Torn {
            torn_stages += 1;
            eprintln!("store: stage {} was left by a build that was killed before its producer.json was whole; removed", p.display());
        } else {
            abandoned += 1;
        }
    }
    sync(&base.join("staging"))?;
    Ok(json!({"dead_refs":n_dead,"stale_leases":n_stale,"torn_leases":n_torn,"actions":n_actions,"blobs":n_blobs,"staging":abandoned,
        "torn_stages":torn_stages,"staging_removed":stages,"protected_actions":w.used.len(),"holds":w.holds,"longest_hold_seconds":w.longest.as_secs_f64()}))
}

/// The actions nobody uses, each before what it depends on. Between two holds a build may look
/// one up: then all of it is still there, and stays.
fn dependents_first(w: &Sweep<'_>) -> Result<Vec<String>> {
    let mut waiting: BTreeMap<&str, usize> = w.manifests.keys().filter(|k| !w.used.contains(*k)).map(|k| (k.as_str(), 0)).collect();
    let all: Vec<&str> = waiting.keys().copied().collect();
    for k in &all {
        for d in &w.manifests[*k].dependencies {
            if let Some(n) = waiting.get_mut(d.as_str()) {
                *n += 1;
            }
        }
    }
    let mut ready: Vec<&str> = all.iter().copied().filter(|k| waiting[k] == 0).collect();
    let mut order = Vec::with_capacity(all.len());
    while let Some(k) = ready.pop() {
        order.push(k.to_owned());
        for d in &w.manifests[k].dependencies {
            if let Some(n) = waiting.get_mut(d.as_str()) {
                *n -= 1;
                if *n == 0 {
                    ready.push(d);
                }
            }
        }
    }
    if order.len() != all.len() {
        return Err(err("store: cyclic dependency actions"));
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use vibeos_build::artifact_store::{BuildOptions, BuildResult, Output, Session};

    fn make(s: &Store, session: &Session, name: &str, body: &str, deps: &[&str]) -> String {
        let made = s.lookup_or_build(&json!({"name": name, "deps": deps}), |scratch| {
            let p = scratch.join("body.a");
            fs::write(&p, body)?;
            Ok(BuildResult {
                outputs: BTreeMap::from([("body.a".into(), Output::archive(p))]),
                provenance: json!({}),
                dependency_actions: deps.iter().map(|d| d.to_string()).collect(),
                input_inventory: Value::Null,
            })
        }, session, &BuildOptions::default()).unwrap();
        made.action_key
    }

    /// Used: `kept` on `base`. Unused, by a lane that is gone or by nobody: `top` on `middle` on
    /// `bottom`, and eight single ones.
    struct Fixture {
        _root: tempfile::TempDir,
        s: Store,
        keys: BTreeMap<String, String>,
    }

    fn fill(root: &Path) -> (Store, BTreeMap<String, String>) {
        let s = Store::new(root).unwrap();
        let mut session = s.session().unwrap();
        let mut keys = BTreeMap::<String, String>::new();
        for (name, deps) in [("base", vec![]), ("kept", vec!["base"]), ("bottom", vec![]), ("middle", vec!["bottom"]), ("top", vec!["middle"])] {
            let deps: Vec<&str> = deps.iter().map(|d: &&str| keys[*d].as_str()).collect();
            let k = make(&s, &session, name, name, &deps);
            keys.insert(name.to_owned(), k);
        }
        for n in 0..8 {
            let name = format!("single{n}");
            keys.insert(name.clone(), make(&s, &session, &name, &name, &[]));
        }
        s.bind("/here", "kept", &keys["kept"], &session).unwrap();
        s.bind("/gone", "top", &keys["top"], &session).unwrap();
        s.bind("/gone", "single", &keys["single0"], &session).unwrap();
        session.close().unwrap();
        (s, keys)
    }

    fn digest(body: &str) -> String {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(body))
    }

    /// Made once and copied, since each of its files was synced to disk.
    fn fixture() -> Fixture {
        static MADE: std::sync::OnceLock<(tempfile::TempDir, BTreeMap<String, String>)> = std::sync::OnceLock::new();
        let (made, keys) = MADE.get_or_init(|| {
            let root = tempfile::tempdir().unwrap();
            let (s, keys) = fill(&root.path().join("store"));
            // A record is written for what is read more than two seconds after it was made, so
            // on a busy host there are some, read-only, where a test puts its own.
            let _ = fs::remove_dir_all(s.base.join("verified"));
            (root, keys)
        });
        fn copy(from: &Path, to: &Path) {
            fs::create_dir(to).unwrap();
            for e in fs::read_dir(from).unwrap() {
                let (p, to) = (e.as_ref().unwrap().path(), to.join(e.unwrap().file_name()));
                if p.is_dir() { copy(&p, &to) } else { fs::copy(&p, &to).unwrap(); }
            }
        }
        let root = tempfile::tempdir().unwrap();
        copy(&made.path().join("store"), &root.path().join("store"));
        Fixture { s: Store::new(&root.path().join("store")).unwrap(), _root: root, keys: keys.clone() }
    }

    fn here(r: &Value) -> Result<bool> {
        Ok(r["lane"] == "/here")
    }

    fn sweep_with(s: &Store, hold: Duration, step: &mut dyn FnMut(At)) -> Result<Value> {
        collect(s, Options { grace: 0.0, alive: &here, hold, pause: Duration::ZERO, step })
    }

    /// Every file of the store that says or holds something. Not `verified`: whether a record is
    /// written there depends on how long ago its file was (`VERIFIED_RACY_SECONDS`).
    fn files(s: &Store) -> BTreeSet<String> {
        let mut all = BTreeSet::new();
        let mut todo: Vec<PathBuf> = ["refs", "leases", "actions", "blobs", "staging", "quarantine"].iter().map(|d| s.base.join(d)).collect();
        while let Some(d) = todo.pop() {
            for e in fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() { todo.push(p) } else { all.insert(p.strip_prefix(&s.base).unwrap().display().to_string()); }
            }
        }
        all
    }

    /// Each reference has its action, each action all it depends on and its bodies.
    fn whole(s: &Store) {
        let have = |k: &str| exists(&s.action_path(k).unwrap());
        for n in names(&s.base.join("refs")).unwrap() {
            let (r, _) = reference(s, &n, 0.0, 0.0).unwrap().unwrap();
            assert!(have(r["action_key"].as_str().unwrap()), "{r}");
        }
        for k in names(&s.base.join("actions")).unwrap() {
            let m = manifest(s, &k, 0.0, 0.0).unwrap().unwrap();
            assert!(m.dependencies.iter().all(|d| have(d)), "{k} lacks a dependency");
            assert!(m.blobs.iter().all(|b| exists(&s.blob(b).unwrap())), "{k} lacks its body");
        }
    }

    /// No verified record without what it is about: they would pile up.
    fn no_leftover_records(s: &Store) {
        for e in fs::read_dir(s.base.join("verified")).unwrap() {
            let d = e.unwrap().path();
            if d.file_name().unwrap() == "actions" {
                for e in fs::read_dir(d).unwrap() {
                    for k in names(&e.unwrap().path()).unwrap() {
                        assert!(exists(&s.action_path(&k).unwrap()), "record of action {k}");
                    }
                }
                continue;
            }
            for b in names(&d).unwrap() {
                assert!(exists(&s.blob(&b).unwrap()), "record of body {b}");
            }
        }
    }

    fn left(f: &Fixture) -> Vec<&str> {
        f.keys.iter().filter(|(_, k)| exists(&f.s.action_path(k).unwrap())).map(|(n, _)| n.as_str()).collect()
    }

    /// The same store through both: what is left has to be the same, file for file.
    #[test]
    fn it_leaves_what_the_collection_under_one_lock_left() {
        let (a, b) = (fixture(), fixture());
        for f in [&a, &b] {
            let record = f.s.base.join("verified/actions").join(&f.keys["top"][..2]);
            fs::create_dir_all(&record).unwrap();
            fs::write(record.join(format!("{}.json", f.keys["top"])), "{}").unwrap();
            let record = f.s.base.join("verified").join(&digest("top")[..2]);
            fs::create_dir_all(&record).unwrap();
            fs::write(record.join(format!("{}.json", digest("top"))), "{}").unwrap();
            // A killed build's stage, a stale lease, an orphan body.
            let stage = f.s.base.join("staging").join(format!("{}-{}", f.keys["base"], "0".repeat(32)));
            fs::create_dir(&stage).unwrap();
            fs::write(stage.join("producer.json"), "{").unwrap();
            let lease = json!({"schema": SCHEMA, "id": "1".repeat(32), "owner": {"pid": 1, "start_identity": {"boot_id": "another", "start_ticks": "1"}},
                "capability_sha256": "a".repeat(64), "actions": [f.keys["single7"]], "forced_actions": {}});
            fs::write(f.s.lease_path(&"1".repeat(32)).unwrap(), lease.to_string()).unwrap();
            let orphan = digest("orphan");
            fs::create_dir_all(f.s.blob(&orphan).unwrap().parent().unwrap()).unwrap();
            fs::write(f.s.blob(&orphan).unwrap(), "orphan").unwrap();
        }
        let before = files(&a.s);
        assert_eq!(before, files(&b.s), "the fixture is the same twice");
        let old = a.s.gc(true, 0.0, Some(&mut |r: &Value| Ok(r["lane"] == "/here"))).unwrap();
        let new = sweep_with(&b.s, HOLD, &mut |_| {}).unwrap();
        assert_eq!(files(&a.s), files(&b.s));
        for (what, n) in [("dead_refs", 2), ("actions", 11), ("blobs", 12), ("stale_leases", 1), ("torn_stages", 1)] {
            assert_eq!((old[what].as_array().unwrap().len(), &new[what]), (n, &json!(n)), "{what}");
        }
        assert_eq!(left(&b), ["base", "kept"]);
        whole(&b.s);
        no_leftover_records(&b.s);
        let (after, again) = (files(&b.s), sweep_with(&b.s, HOLD, &mut |_| {}).unwrap());
        assert!(after == files(&b.s) && again["actions"] == 0 && again["blobs"] == 0, "nothing more to do");
    }

    /// Each way back into use, at every moment the lock is free, with one removal per hold.
    #[test]
    fn what_came_back_into_use_since_the_first_look_stays_with_all_it_needs() {
        type Use = fn(&Fixture, &mut Vec<Session>);
        let uses: [(&str, Use, &[&str]); 5] = [
            ("bound", |f, _| {
                let mut session = f.s.session().unwrap();
                f.s.bind("/here", "new", &f.keys["top"], &session).unwrap();
                session.close().unwrap();
            }, &["base", "bottom", "kept", "middle", "top"]),
            ("a dead reference bound again", |f, _| {
                let mut session = f.s.session().unwrap();
                f.s.bind("/gone", "top", &f.keys["top"], &session).unwrap();
                f.s.bind("/gone", "top", &f.keys["middle"], &session).unwrap();
                session.close().unwrap();
            }, &["base", "bottom", "kept", "middle"]),
            ("looked up by a build that goes on", |f, open| {
                let session = f.s.session().unwrap();
                f.s.lookup(&f.keys["middle"], &session).unwrap();
                open.push(session);
            }, &["base", "bottom", "kept", "middle"]),
            ("a new action depends on it", |f, open| {
                let session = f.s.session().unwrap();
                make(&f.s, &session, "new", "new", &[&f.keys["middle"]]);
                open.push(session);
            }, &["base", "bottom", "kept", "middle"]),
            ("a new action has the same body", |f, open| {
                let session = f.s.session().unwrap();
                make(&f.s, &session, "new", "single3", &[]);
                open.push(session);
            }, &["base", "kept"]),
        ];
        for (what, back, stay) in uses {
            let mut tried = 0;
            for moment in 0.. {
                let f = fixture();
                let (mut free, mut open, mut done) = (0, vec![], false);
                sweep_with(&f.s, Duration::ZERO, &mut |at| {
                    if matches!(at, At::Collected | At::Released) {
                        // Only while the entries are still there: after that it is an ordinary miss.
                        let there = ["top", "middle"].iter().all(|n| exists(&f.s.action_path(&f.keys[*n]).unwrap()));
                        if free == moment && there {
                            back(&f, &mut open);
                            done = true;
                        }
                        free += 1;
                    }
                }).unwrap();
                if !done {
                    break;
                }
                tried += 1;
                whole(&f.s);
                let kept = left(&f);
                assert!(stay.iter().all(|n| kept.contains(n)), "{what}, moment {moment}: {kept:?}");
                if what == "a new action has the same body" {
                    assert!(exists(&f.s.blob(&digest("single3")).unwrap()));
                }
            }
            assert!(tried >= 3, "{what}: only {tried} moments");
        }
    }

    /// Killed for good after each single removal: what is left is whole, and the next run ends it.
    #[test]
    fn killed_after_any_removal_it_leaves_a_whole_store() {
        const CHILD: &str = "VIBEOS_TEST_SWEEP_KILLED";
        if let Some(v) = std::env::var_os(CHILD) {
            let v = v.into_string().unwrap();
            let (after, root) = v.split_once(':').unwrap();
            let (after, mut n) = (after.parse::<usize>().unwrap(), 0);
            sweep_with(&Store::new(Path::new(root)).unwrap(), HOLD, &mut |at| {
                n += usize::from(at == At::Removed);
                if at == At::Removed && n == after {
                    // SAFETY: ends this process, which is the point.
                    unsafe { libc::kill(libc::getpid(), libc::SIGKILL) };
                }
            }).unwrap();
            return;
        }
        let want = {
            let f = fixture();
            sweep_with(&f.s, HOLD, &mut |_| {}).unwrap();
            files(&f.s)
        };
        let mut kills = 0;
        for after in 1.. {
            let f = fixture();
            let before = files(&f.s).len();
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "store_sweep::tests::killed_after_any_removal_it_leaves_a_whole_store"])
                .env(CHILD, format!("{after}:{}", f.s.root.display())).output().unwrap();
            whole(&f.s);
            if out.status.success() {
                assert_eq!(files(&f.s), want);
                break;
            }
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(out.status.signal(), Some(libc::SIGKILL), "{}", String::from_utf8_lossy(&out.stdout));
            assert!(files(&f.s).len() < before);
            kills += 1;
            sweep_with(&f.s, HOLD, &mut |_| {}).unwrap();
            assert_eq!(files(&f.s), want, "after a kill at {after}");
        }
        assert_eq!(kills, 2 + 11 + 11, "references, actions, bodies");
    }

    /// Builds that bind, look up, publish and let go all the time, while it runs over and over.
    #[test]
    fn builds_beside_it_never_find_a_hole() {
        let f = fixture();
        let stop = AtomicBool::new(false);
        let rounds = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..4).map(|w| {
                let (f, stop, rounds) = (&f, &stop, &rounds);
                scope.spawn(move || {
                    let mut n = 0usize;
                    while !stop.load(SeqCst) {
                        n += 1;
                        let mut session = f.s.session().unwrap();
                        // Few names, so that what one lets go the next wants again.
                        let bottom = make(&f.s, &session, &format!("b{}", n % 3), &format!("b{}", n % 3), &[]);
                        let top = make(&f.s, &session, &format!("t{}", n % 5), &format!("b{}", n % 3), &[&bottom]);
                        f.s.bind("/here", &format!("c{w}"), &top, &session).unwrap();
                        session.close().unwrap();
                        whole_ref(&f.s, &format!("c{w}"));
                        rounds.fetch_add(1, SeqCst);
                    }
                })
            }).collect();
            // Also when a sweep fails: the scope waits for the workers before it says so.
            struct Stop<'a>(&'a AtomicBool);
            impl Drop for Stop<'_> {
                fn drop(&mut self) {
                    self.0.store(true, SeqCst);
                }
            }
            let end = Stop(&stop);
            let mut removed = 0;
            let mut runs = 0;
            while runs < 10 || rounds.load(SeqCst) < 40 {
                let r = sweep_with(&f.s, Duration::ZERO, &mut |_| {}).unwrap();
                removed += r["actions"].as_u64().unwrap();
                runs += 1;
                if workers.iter().any(|w| w.is_finished()) {
                    break;
                }
            }
            drop(end);
            for w in workers {
                w.join().unwrap();
            }
            assert!(removed > 11, "it met nothing of theirs");
        });
        whole(&f.s);
    }

    /// A build may replace or let go of a reference at the moment it is read (two red
    /// check-toolings on 2026-12-31). What does not change and cannot be read is still an error.
    #[test]
    fn a_reference_replaced_while_it_is_read_is_read_again() {
        let f = fixture();
        let path = f.s.ref_path("/here", "kept").unwrap();
        let name = path.file_stem().unwrap().to_str().unwrap();
        let raw = fs::read(&path).unwrap();
        let stop = AtomicBool::new(false);
        let (mut seen, mut gone, mut refused) = (0, 0, 0);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let temporary = path.with_extension("tmp");
                let mut n = 0u32;
                while !stop.load(SeqCst) {
                    fs::write(&temporary, &raw).unwrap();
                    fs::rename(&temporary, &path).unwrap();
                    n += 1;
                    if n % 16 == 0 {
                        fs::remove_file(&path).unwrap();
                    }
                }
            });
            // Until the case itself has come up often enough, however fast this host is.
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                while refused < 20 || seen < 200 || gone == 0 {
                    refused += read_json(&path).is_err_and(|e| e.message.contains("changed during read")) as u32;
                    match reference(&f.s, name, 0.0, 0.0).unwrap() {
                        Some(_) => seen += 1,
                        None => gone += 1,
                    }
                }
            }));
            stop.store(true, SeqCst);
            got.unwrap_or_else(|p| std::panic::resume_unwind(p));
        });
        fs::write(&path, "torn").unwrap();
        assert!(reference(&f.s, name, 0.0, 0.0).unwrap_err().message.contains("invalid JSON"));
    }

    /// The same with whole processes, six that work to their end and two that are killed at any
    /// point and replaced: `Store::gc`'s test of that name, for this collection.
    #[test]
    fn it_never_takes_what_eight_processes_use_while_some_are_killed() {
        struct Group(Vec<std::process::Child>);
        impl Drop for Group {
            fn drop(&mut self) {
                for c in &mut self.0 {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
        }
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("store");
        let s = Store::new(&path).unwrap();
        let spawn = |n: usize| {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "store_sweep::tests::consumer_worker", "--ignored"])
                .env("VIBEOS_SWEEP_TEST_WORKER", n.to_string())
                .env("VIBEOS_SWEEP_TEST_STORE", &path)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let every = |_: &Value| Ok(true);
        let sweep = |hold| collect(&s, Options { grace: 0.0, alive: &every, hold, pause: Duration::ZERO, step: &mut |_| {} }).unwrap();
        let mut steady = Group((0..6).map(spawn).collect());
        let mut victims = Group((100..102).map(spawn).collect());
        let (mut runs, mut removed, mut killed) = (0, 0, 0);
        while steady.0.iter_mut().any(|c| c.try_wait().unwrap().is_none()) {
            // One removal per hold and many, in turn.
            removed += sweep(if runs % 2 == 0 { Duration::ZERO } else { HOLD })["actions"].as_u64().unwrap();
            runs += 1;
            // Wherever the victim is: a different number of collections each time.
            if runs % (3 + killed % 5) == 0 {
                let v = &mut victims.0[killed % 2];
                let _ = v.kill();
                v.wait().unwrap();
                *v = spawn(106 + killed);
                killed += 1;
            }
        }
        drop(victims);
        for (n, c) in steady.0.iter_mut().enumerate() {
            assert!(c.wait().unwrap().success(), "consumer {n} lost something it used");
        }
        println!("{runs} collections removed {removed} actions; {killed} processes killed");
        assert!(runs > 20 && removed > 20 && killed > 4, "{runs} collections, {removed} removed, {killed} killed");
        // What is still referenced is whole, and nothing else is left.
        sweep(HOLD);
        whole(&s);
        let held: BTreeSet<_> = names(&s.base.join("refs")).unwrap().iter()
            .map(|n| reference(&s, n, 0.0, 0.0).unwrap().unwrap().0["action_key"].as_str().unwrap().to_owned()).collect();
        assert_eq!(names(&s.base.join("actions")).unwrap(), held.into_iter().collect::<Vec<_>>());
        assert!(names(&s.base.join("leases")).unwrap().is_empty());
    }

    #[test]
    #[ignore = "subprocess; invoked by it_never_takes_what_eight_processes_use_while_some_are_killed"]
    fn consumer_worker() {
        let me: usize = std::env::var("VIBEOS_SWEEP_TEST_WORKER").unwrap().parse().unwrap();
        let s = Store::new(Path::new(&std::env::var_os("VIBEOS_SWEEP_TEST_STORE").expect("a store of its own"))).unwrap();
        let read = |k: &str, session: &Session| fs::read_to_string(s.lookup(k, session).unwrap().blob_path().unwrap()).unwrap();
        for round in 0..12 {
            let session = s.session().unwrap();
            let mut keys = vec![];
            for i in 0..5 {
                // Every action is wanted by several processes, and two share each body.
                let id = (me + round * 7 + i * 3) % 40;
                let body = format!("body {}", id / 2);
                let k = make(&s, &session, &format!("shared{id}"), &body, &[]);
                assert_eq!(read(&k, &session), body);
                let (lane, consumer) = (format!("lane-{me}"), format!("cell-{i}"));
                s.bind(&lane, &consumer, &k, &session).unwrap();
                assert_eq!(read(&k, &session), body);
                if (round + i) % 4 == 0 {
                    let guard = s.consumer_guard(&lane, &consumer).unwrap();
                    s.release_ref(&lane, &consumer, &guard).unwrap();
                    // Released, but still pinned by this session.
                    assert_eq!(read(&k, &session), body);
                }
                keys.push((format!("many-{i}"), k, body));
            }
            // What a restored cell does, by a session that has pinned nothing yet.
            let rows: Vec<(&str, &str)> = keys.iter().map(|(c, k, _)| (c.as_str(), k.as_str())).collect();
            let restoring = s.session().unwrap();
            s.bind_all(&format!("cells-{me}"), &rows, &restoring).unwrap();
            drop(session);
            for (_, k, body) in &keys {
                assert_eq!(read(k, &restoring), *body);
            }
        }
    }

    fn whole_ref(s: &Store, consumer: &str) {
        let r = read_json(&s.ref_path("/here", consumer).unwrap()).unwrap();
        let m = manifest(s, r["action_key"].as_str().unwrap(), 0.0, 0.0).unwrap().expect("its action");
        assert!(m.blobs.iter().all(|b| exists(&s.blob(b).unwrap())));
    }

    #[test]
    fn it_removes_nothing_when_notices_were_lost_or_the_store_is_damaged() {
        let f = fixture();
        let before = files(&f.s);
        // More than the kernel queues, with nobody reading.
        let most: usize = fs::read_to_string("/proc/sys/fs/inotify/max_queued_events").unwrap().trim().parse().unwrap();
        let mut watch = Watch::start(&f.s.base).unwrap();
        let (a, b) = (f.s.base.join("refs/a.tmp"), f.s.base.join("refs/b.tmp"));
        fs::write(&a, "").unwrap();
        for _ in 0..most / 2 + 2 {
            fs::rename(&a, &b).unwrap();
            fs::rename(&b, &a).unwrap();
        }
        fs::remove_file(&a).unwrap();
        watch.drain().unwrap();
        assert!(watch.lost);
        let watch = Mutex::new(watch);
        let e = sweep(&f.s, &watch, &mut Options { grace: 0.0, alive: &here, hold: HOLD, pause: PAUSE, step: &mut |_| {} }).unwrap_err();
        assert!(e.message.contains("notices were lost"), "{}", e.message);
        assert_eq!(files(&f.s), before);

        fs::remove_file(f.s.action_path(&f.keys["base"]).unwrap()).unwrap();
        let before = files(&f.s);
        let e = sweep_with(&f.s, HOLD, &mut |_| {}).unwrap_err();
        assert!(e.message.contains("missing dependency action"), "{}", e.message);
        assert_eq!(files(&f.s), before);
    }

    /// The limit is a stop between two removals, and builds get the lock in between.
    #[test]
    fn a_hold_ends_when_its_time_is_up() {
        let f = fixture();
        let (mut locks, mut most, mut now) = (0u64, 0, 0);
        let r = sweep_with(&f.s, Duration::ZERO, &mut |at| match at {
            At::Locked => { locks += 1; now = 0; }
            At::Removed => { now += 1; most = most.max(now); }
            At::Released => drop(f.s.gc_lock().unwrap()),
            At::Collected => {}
        }).unwrap();
        assert!(most == 1 && r["holds"] == locks && locks >= 24, "{locks} holds, at most {most} removals in one");
        let g = fixture();
        assert_eq!(sweep_with(&g.s, Duration::from_secs(3600), &mut |_| {}).unwrap()["holds"], 3, "one for each kind");
    }
}
