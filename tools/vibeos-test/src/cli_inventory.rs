//! `vibeos-cli artifact-store inventory`: the read-only allocated-block/content inventory of
//! explicit local Rust output roots. Native-only: the Python it was ported from
//! (`tools/rust_storage_report.py`) and its facade are retired, and their tests live below.
//!
//! Paths label roles, never content identity. SHA-256 reads every archive/rlib/rmeta once per
//! inode, checks metadata around the read, and revalidates aliases at the end. Live trees are
//! not an atomic snapshot: detected races exclude whole inodes from content claims and make
//! coverage incomplete. No symlinks are followed, including root ancestors and directory
//! replacements during traversal. The report is the Python one, key order included.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{json, Value};
use sha2::Digest;
use vibeos_build::{Error, Result};

use crate::cli_front::py_json_indent;

/// A JSON value with object keys in insertion order (serde sorts its maps), rendered as
/// Python's `json.dump(value, indent=2)` writes it.
pub(crate) enum Ordered {
    V(Value),
    O(Vec<(String, Ordered)>),
    A(Vec<Ordered>),
}

pub(crate) fn obj(fields: Vec<(&str, Ordered)>) -> Ordered {
    Ordered::O(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

impl Ordered {
    fn render(&self, out: &mut String, depth: usize) {
        let pad = |n: usize| "  ".repeat(n);
        match self {
            Ordered::V(v) => out.push_str(&py_json_indent(v).replace('\n', &format!("\n{}", pad(depth)))),
            Ordered::O(fields) if fields.is_empty() => out.push_str("{}"),
            Ordered::A(items) if items.is_empty() => out.push_str("[]"),
            Ordered::O(fields) => {
                out.push_str("{\n");
                for (i, (k, v)) in fields.iter().enumerate() {
                    out.push_str(&format!("{}{}: ", pad(depth + 1), py_json_indent(&json!(k))));
                    v.render(out, depth + 1);
                    out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
                }
                out.push_str(&format!("{}}}", pad(depth)));
            }
            Ordered::A(items) => {
                out.push_str("[\n");
                for (i, v) in items.iter().enumerate() {
                    out.push_str(&pad(depth + 1));
                    v.render(out, depth + 1);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                out.push_str(&format!("{}]", pad(depth)));
            }
        }
    }

    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        self.render(&mut out, 0);
        out
    }
}

/// A `collections.Counter`: keys in first-increment order.
#[derive(Clone, Default)]
struct Counter(Vec<(String, i64)>);

impl Counter {
    fn add(&mut self, k: &str, n: i64) {
        match self.0.iter_mut().find(|(key, _)| key == k) {
            Some((_, v)) => *v += n,
            None => self.0.push((k.to_owned(), n)),
        }
    }
    fn get(&self, k: &str) -> i64 {
        self.0.iter().find(|(key, _)| key == k).map_or(0, |(_, v)| *v)
    }
    fn ordered(&self) -> Ordered {
        Ordered::O(self.0.iter().map(|(k, v)| (k.clone(), Ordered::V(json!(v)))).collect())
    }
}

/// `defaultdict(Counter)`: inner counters in first-use order.
#[derive(Default)]
struct Counters(Vec<(String, Counter)>);

impl Counters {
    fn entry(&mut self, k: &str) -> &mut Counter {
        let i = match self.0.iter().position(|(key, _)| key == k) {
            Some(i) => i,
            None => {
                self.0.push((k.to_owned(), Counter::default()));
                self.0.len() - 1
            }
        };
        &mut self.0[i].1
    }
    fn ordered(&self) -> Ordered {
        Ordered::O(self.0.iter().map(|(k, c)| (k.clone(), c.ordered())).collect())
    }
}

const ARTIFACT_SUFFIXES: [&str; 4] = [".a", ".lib", ".rlib", ".rmeta"];

/// The metadata a race check compares: ctime catches an identical-mtime rewrite, mode a FIFO
/// swapped in for a regular file, and allocation changes invalidate too.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity {
    dev: u64,
    ino: u64,
    mode: u32,
    size: i64,
    mtime_ns: i128,
    ctime_ns: i128,
    blocks: i64,
    nlink: u64,
}

fn identity(st: &libc::stat) -> Identity {
    Identity {
        dev: st.st_dev,
        ino: st.st_ino,
        mode: st.st_mode,
        size: st.st_size,
        mtime_ns: st.st_mtime as i128 * 1_000_000_000 + st.st_mtime_nsec as i128,
        ctime_ns: st.st_ctime as i128 * 1_000_000_000 + st.st_ctime_nsec as i128,
        blocks: st.st_blocks,
        nlink: st.st_nlink,
    }
}

/// `str(OSError)` for the last errno, about `name` (or an fd, as Python names one).
fn os_error(name: &str) -> String {
    let e = std::io::Error::last_os_error();
    let code = e.raw_os_error().unwrap_or(0);
    // SAFETY: strerror returns a static NUL-terminated string.
    let msg = unsafe { std::ffi::CStr::from_ptr(libc::strerror(code)) }.to_string_lossy().into_owned();
    format!("[Errno {code}] {msg}: {name}")
}

/// Python's `repr()` of a str, as OSError quotes its filename.
fn quoted(name: &str) -> String {
    crate::cli_front::py_repr(name)
}

const DIRECTORY: libc::c_int = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;

fn openat(dir: libc::c_int, name: &str, flags: libc::c_int) -> std::result::Result<OwnedFd, String> {
    let c = CString::new(name).map_err(|e| e.to_string())?;
    // SAFETY: a NUL-terminated name; the returned fd is owned below.
    let fd = unsafe { libc::openat(dir, c.as_ptr(), flags) };
    if fd < 0 {
        return Err(os_error(&quoted(name)));
    }
    // SAFETY: fd is a fresh descriptor we own.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn fstat(fd: libc::c_int) -> std::result::Result<libc::stat, String> {
    // SAFETY: fstat writes into the zeroed struct we own.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        return Err(os_error(&fd.to_string()));
    }
    Ok(st)
}

fn lstatat(dir: libc::c_int, name: &str) -> std::result::Result<libc::stat, String> {
    let c = CString::new(name).map_err(|e| e.to_string())?;
    // SAFETY: as fstat.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatat(dir, c.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(os_error(&quoted(name)));
    }
    Ok(st)
}

/// The names in a directory, in readdir order (`os.scandir(fd)`).
fn list(dir: libc::c_int) -> std::result::Result<Vec<String>, String> {
    // SAFETY: fdopendir takes ownership of the dup; closedir releases it.
    let dup = unsafe { libc::dup(dir) };
    if dup < 0 {
        return Err(os_error(&dir.to_string()));
    }
    let d = unsafe { libc::fdopendir(dup) };
    if d.is_null() {
        let e = os_error(&dir.to_string());
        unsafe { libc::close(dup) };
        return Err(e);
    }
    unsafe { libc::rewinddir(d) };
    let mut names = Vec::new();
    loop {
        // SAFETY: readdir on our open DIR*.
        let ent = unsafe { libc::readdir(d) };
        if ent.is_null() {
            break;
        }
        let name = unsafe { std::ffi::CStr::from_ptr((*ent).d_name.as_ptr()) }.to_string_lossy().into_owned();
        if name != "." && name != ".." {
            names.push(name);
        }
    }
    unsafe { libc::closedir(d) };
    Ok(names)
}

/// Open every component without following any ancestor symlink.
fn open_root(path: &Path) -> std::result::Result<OwnedFd, String> {
    let mut fd = openat(libc::AT_FDCWD, "/", DIRECTORY)?;
    for c in path.components().skip(1) {
        fd = openat(fd.as_raw_fd(), &c.as_os_str().to_string_lossy(), DIRECTORY)?;
    }
    Ok(fd)
}

/// `Path.resolve()` (non-strict): symlinks followed as far as the path exists, the rest
/// appended lexically -- so a symlinked `--output` cannot land inside a surveyed root.
fn resolve(p: &Path) -> PathBuf {
    let p = abspath(p);
    let mut existing = p.as_path();
    let mut rest = Vec::new();
    while !existing.exists() {
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                existing = parent;
            }
            _ => return p,
        }
    }
    let mut out = std::fs::canonicalize(existing).unwrap_or_else(|_| existing.to_path_buf());
    out.extend(rest.iter().rev());
    out
}

/// `os.path.abspath`: absolute and lexically normalized, symlinks untouched.
fn abspath(p: &Path) -> PathBuf {
    let joined = if p.is_absolute() { p.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(p) };
    let mut out: Vec<String> = Vec::new();
    for c in joined.components() {
        match c {
            std::path::Component::Normal(n) => out.push(n.to_string_lossy().into_owned()),
            std::path::Component::ParentDir => {
                out.pop();
            }
            _ => {}
        }
    }
    PathBuf::from(format!("/{}", out.join("/")))
}

/// `PurePath.suffix`.
fn suffix(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 && i + 1 < name.len() => name[i..].to_owned(),
        _ => String::new(),
    }
}

struct Label {
    fields: Vec<(String, Value)>,
}

impl Label {
    fn set(&mut self, k: &str, v: Value) {
        match self.fields.iter_mut().find(|(key, _)| key == k) {
            Some((_, old)) => *old = v,
            None => self.fields.push((k.to_owned(), v)),
        }
    }
    fn get(&self, k: &str) -> &Value {
        self.fields.iter().find(|(key, _)| key == k).map_or(&Value::Null, |(_, v)| v)
    }
}

/// Classify layout only; labels do not establish reachability or identity.
fn classify(parts: &[String], kind: &str) -> Label {
    let mut label = Label { fields: vec![("role".into(), json!("other")), ("layout".into(), json!("other"))] };
    let Some(first) = parts.first() else { return label };
    let suf = suffix(parts.last().unwrap()).to_lowercase();
    let artifact = ARTIFACT_SUFFIXES.contains(&suf.as_str());
    let arch = regex::Regex::new(r"(?:^|-)(amd64|arm64|i386)(?:-|$)").unwrap();
    if let Some(m) = arch.captures(first) {
        label.set("architecture", json!(&m[1]));
    }
    if parts.iter().any(|p| p == "body-storage") {
        label.set("role", json!(if artifact { "consumer_snapshot" } else { "consumer_snapshot_other" }));
        label.set("layout", json!("consumer_snapshot"));
        return label;
    }
    let body = regex::Regex::new(r"^body-storage-v1-(amd64|arm64|i386)-([0-9a-f]{16})-(\d+)-rustlib$").unwrap();
    let parent = || parts.len().checked_sub(2).map(|i| parts[i].as_str()).unwrap_or(parts.last().unwrap());
    let primary = |s: &str| matches!(s, ".a" | ".lib") && matches!(parent(), "release" | "debug" | "deps");
    // A cargo-built dependency's dir: `deps/` (cargo 1.92), or `build/<pkg>/<16-hex>/out/`
    // (cargo 1.100's build-dir layout; rust-1.100-bump-plan.md §3a item 1).
    let in_deps = |ps: &[String]| {
        ps.iter().any(|p| p == "deps")
            || ps.windows(4).any(|w| {
                w[0] == "build"
                    && w[3] == "out"
                    && w[2].len() == 16
                    && w[2].bytes().all(|b| b.is_ascii_hexdigit())
            })
    };
    if let Some(b) = body.captures(first).filter(|_| kind == "workspace") {
        label.set("layout", json!("body_shard"));
        label.set("architecture", json!(&b[1]));
        label.set("configuration_label", json!(&b[2]));
        label.set("shard", json!(b[3].parse::<i64>().unwrap_or(0)));
        label.set("storage_root", json!(first));
        let role = if matches!(suf.as_str(), ".rlib" | ".rmeta") && in_deps(&parts[1..]) {
            "body_dependencies"
        } else if primary(&suf) {
            "body_primary_archive"
        } else {
            "body_other"
        };
        label.set("role", json!(role));
    } else if kind == "workspace" && (first.ends_with("-cargo-link") || first.starts_with("cell-link-v1-")) {
        label.set("layout", json!("outer_coordinator"));
        label.set("storage_root", json!(first));
        let role = if parts.len() > 2 && matches!(parts[1].as_str(), "release" | "debug") {
            if parts[2] == "deps" || in_deps(&parts[2..]) { "outer_host_dependencies" } else { "outer_host_other" }
        } else {
            "outer_target_other"
        };
        label.set("role", json!(role));
    } else if kind == "workspace" && first.ends_with("-rustlib") {
        label.set("layout", json!("legacy_private_body"));
        label.set("role", json!("legacy_private_body"));
        label.set("storage_root", json!(first));
        if first.starts_with("storage-pilot-") {
            label.set("layout", json!("older_storage_pilot"));
            label.set("role", json!("older_storage_pilot"));
        }
    } else if kind == "build" {
        let direct = regex::Regex::new(r"^rust-shared-(\d+)-target$").unwrap();
        let shared = parts.iter().find(|p| direct.is_match(p));
        let private = parts.iter().find(|p| p.ends_with("-target") && (p.starts_with("rust-") || p.contains("rust-target")));
        if let Some(root) = shared.or(private) {
            label.set("layout", json!(if shared.is_some() { "direct_cmake_shared" } else { "direct_cmake_private" }));
            label.set("storage_root", json!(root));
            let role = if matches!(suf.as_str(), ".rlib" | ".rmeta") && in_deps(&parts) {
                "direct_cmake_dependencies"
            } else if primary(&suf) {
                "direct_cmake_primary_archive"
            } else {
                "direct_cmake_other"
            };
            label.set("role", json!(role));
        } else {
            label.set("layout", json!("build_other"));
            label.set("role", json!("build_other"));
        }
    }
    label
}

struct PathRecord {
    path: String,
    root_index: usize,
    relative: String,
    label: Label,
}

struct Record {
    device: u64,
    inode: u64,
    kind: &'static str,
    allocated: i64,
    logical: i64,
    mtime_ns: i128,
    ctime_ns: i128,
    link_count: u64,
    paths: Vec<PathRecord>,
    identity: Identity,
    hash_status: &'static str,
    sha256: Option<String>,
    candidate: bool,
}

impl Record {
    fn roles(&self) -> Vec<String> {
        self.paths.iter().filter_map(|p| p.label.get("role").as_str().map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect()
    }
    fn layouts(&self) -> Vec<String> {
        self.paths.iter().filter_map(|p| p.label.get("layout").as_str().map(str::to_owned)).collect::<BTreeSet<_>>().into_iter().collect()
    }
    fn distinct_paths(&self) -> usize {
        self.paths.iter().map(|p| p.path.as_str()).collect::<HashSet<_>>().len()
    }
}

/// The points the race tests interpose at -- where the Python tests monkeypatched
/// `os.open`, `os.read` and `_hash_file`. Compiled out of the shipping binary.
#[cfg(test)]
pub(crate) enum Event<'a> {
    /// About to open the directory `name` during the walk.
    OpenDir(&'a str),
    /// The first chunk of a candidate has just been read.
    FirstRead,
    /// About to hash a candidate; a hook returning true makes it unreadable.
    BeforeHash,
    /// A candidate has just been hashed successfully.
    AfterHash,
}

#[cfg(test)]
thread_local! {
    pub(crate) static HOOK: std::cell::RefCell<Option<Box<dyn FnMut(&Event) -> bool>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn hook(e: Event) -> bool {
    HOOK.with(|h| h.borrow_mut().as_mut().is_some_and(|f| f(&e)))
}

fn hash_file(parent: libc::c_int, name: &str, expected: Identity) -> std::result::Result<(String, i64), (bool, String)> {
    let flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK;
    let fd = openat(parent, name, flags).map_err(|e| (false, e))?;
    let before = fstat(fd.as_raw_fd()).map_err(|e| (false, e))?;
    if identity(&before) != expected || before.st_mode & libc::S_IFMT != libc::S_IFREG {
        return Err((true, "changed before hashing".into()));
    }
    let mut digest = sha2::Sha256::new();
    let mut read = 0i64;
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        // SAFETY: reading into our buffer.
        let n = unsafe { libc::read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
        if n < 0 {
            return Err((false, os_error(&fd.as_raw_fd().to_string())));
        }
        if n == 0 {
            break;
        }
        #[cfg(test)]
        if read == 0 {
            hook(Event::FirstRead);
        }
        digest.update(&buf[..n as usize]);
        read += n as i64;
    }
    let after = fstat(fd.as_raw_fd()).map_err(|e| (false, e))?;
    let at_path = lstatat(parent, name).map_err(|e| (false, e))?;
    if identity(&after) != expected || identity(&at_path) != expected || read != before.st_size {
        return Err((true, "changed during hashing or path was replaced".into()));
    }
    Ok((format!("{:x}", digest.finalize()), read))
}

struct Survey {
    roots: Vec<(PathBuf, &'static str)>,
    records: Vec<Record>,
    index: HashMap<(u64, u64), usize>,
    seen: HashSet<(usize, String)>,
    errors: Vec<(String, String, String)>,
    hash_content: bool,
    hash_bytes: i64,
    hash_seconds: f64,
    skipped_symlinks: i64,
}

impl Survey {
    fn error(&mut self, path: &str, stage: &str, message: &str) {
        self.errors.push((path.to_owned(), stage.to_owned(), message.to_owned()));
    }

    fn absolute(&self, root: usize, parts: &[String]) -> String {
        let mut p = self.roots[root].0.clone();
        for c in parts {
            p.push(c);
        }
        p.display().to_string()
    }

    fn add(&mut self, root: usize, parts: &[String], st: &libc::stat, parent: Option<libc::c_int>) {
        let absolute = self.absolute(root, parts);
        if !self.seen.insert((root, absolute.clone())) {
            return;
        }
        let key = (st.st_dev, st.st_ino);
        let kind = match st.st_mode & libc::S_IFMT {
            libc::S_IFREG => "regular",
            libc::S_IFDIR => "directory",
            libc::S_IFLNK => {
                self.skipped_symlinks += 1;
                "symlink"
            }
            _ => "special",
        };
        let path_record = PathRecord {
            path: absolute.clone(),
            root_index: root,
            relative: parts.join("/"),
            label: classify(parts, self.roots[root].1),
        };
        let id = identity(st);
        let i = match self.index.get(&key) {
            Some(&i) => {
                if self.records[i].identity != id {
                    self.records[i].hash_status = "raced";
                    self.records[i].sha256 = None;
                    self.error(&absolute, "alias_stat", "inode changed between alias observations");
                }
                i
            }
            None => {
                self.records.push(Record {
                    device: st.st_dev, inode: st.st_ino, kind, allocated: st.st_blocks * 512, logical: st.st_size,
                    mtime_ns: id.mtime_ns, ctime_ns: id.ctime_ns, link_count: st.st_nlink, paths: Vec::new(),
                    identity: id, hash_status: "not_candidate", sha256: None, candidate: false,
                });
                self.index.insert(key, self.records.len() - 1);
                self.records.len() - 1
            }
        };
        self.records[i].paths.push(path_record);
        let candidate = kind == "regular"
            && parts.last().is_some_and(|n| ARTIFACT_SUFFIXES.contains(&suffix(n).to_lowercase().as_str()));
        if candidate {
            self.records[i].candidate = true;
        }
        if !candidate || self.records[i].hash_status != "not_candidate" {
            return;
        }
        if !self.hash_content {
            self.records[i].hash_status = "disabled";
            return;
        }
        let begin = Instant::now();
        let hashed = {
            #[cfg(test)]
            let refused = hook(Event::BeforeHash);
            #[cfg(not(test))]
            let refused = false;
            if refused {
                Err((false, "[Errno 13] controlled unreadable fixture".to_owned()))
            } else {
                hash_file(parent.expect("a candidate has a parent"), parts.last().unwrap(), self.records[i].identity)
            }
        };
        #[cfg(test)]
        if hashed.is_ok() {
            hook(Event::AfterHash);
        }
        match hashed {
            Ok((digest, n)) => {
                self.records[i].sha256 = Some(digest);
                self.records[i].hash_status = "verified";
                self.hash_bytes += n;
            }
            Err((raced, message)) => {
                self.records[i].hash_status = if raced { "raced" } else { "unreadable" };
                self.error(&absolute, "hash", &message);
            }
        }
        self.hash_seconds += begin.elapsed().as_secs_f64();
    }

    fn walk(&mut self, root: usize, dir: libc::c_int, parts: &[String]) {
        let here = self.absolute(root, parts);
        let before = fstat(dir).map(|s| identity(&s));
        match list(dir) {
            Err(e) => self.error(&here, "walk", &e),
            Ok(names) => {
                for name in names {
                    let mut child = parts.to_vec();
                    child.push(name.clone());
                    let absolute = self.absolute(root, &child);
                    let st = match lstatat(dir, &name) {
                        Ok(st) => st,
                        Err(e) => {
                            self.error(&absolute, "walk", &e);
                            continue;
                        }
                    };
                    self.add(root, &child, &st, Some(dir));
                    if st.st_mode & libc::S_IFMT == libc::S_IFDIR {
                        #[cfg(test)]
                        hook(Event::OpenDir(&name));
                        match openat(dir, &name, DIRECTORY).and_then(|fd| fstat(fd.as_raw_fd()).map(|s| (fd, s))) {
                            Err(e) => self.error(&absolute, "walk", &e),
                            Ok((fd, now)) if identity(&now) != identity(&st) => {
                                drop(fd);
                                self.error(&absolute, "walk", "directory replaced before open");
                            }
                            Ok((fd, _)) => self.walk(root, fd.as_raw_fd(), &child),
                        }
                    }
                }
            }
        }
        let after = fstat(dir).map(|s| identity(&s));
        if before.ok() != after.ok() {
            self.error(&here, "walk", "directory changed during enumeration; membership coverage incomplete");
        }
    }
}

/// Python's `datetime.now(timezone.utc).isoformat()`.
fn utc_iso() -> String {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let t = d.as_secs() as libc::time_t;
    // SAFETY: gmtime_r fills the tm we own.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::gmtime_r(&t, &mut tm) };
    let micros = d.subsec_micros();
    let frac = if micros == 0 { String::new() } else { format!(".{micros:06}") };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{frac}+00:00", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
}

fn counter_add(c: &mut Counter, r: &Record) {
    c.add("unique_inodes", 1);
    c.add(&format!("{}_inodes", r.kind), 1);
    c.add("allocated_bytes", r.allocated);
    if r.kind == "regular" {
        c.add("logical_bytes", r.logical);
    }
    c.add("path_count", r.distinct_paths() as i64);
}

/// Survey an explicit workspace target and optional build dirs, deduping inodes globally.
/// `root_kind` is "workspace" (a Cargo target dir) or "build" (a `build-<arch>` dir, which
/// classifies by the CMake layouts instead).
pub(crate) fn measure(root: &Path, root_kind: &'static str, hash_content: bool, build_roots: &[PathBuf], detailed: bool) -> Ordered {
    let started = utc_iso();
    let t0 = Instant::now();
    let mut roots = vec![(abspath(root), root_kind)];
    roots.extend(build_roots.iter().map(|p| (abspath(p), "build")));
    let mut s = Survey { roots, records: Vec::new(), index: HashMap::new(), seen: HashSet::new(), errors: Vec::new(),
        hash_content, hash_bytes: 0, hash_seconds: 0.0, skipped_symlinks: 0 };
    let mut handles: Vec<(usize, OwnedFd)> = Vec::new();
    for i in 0..s.roots.len() {
        let path = s.roots[i].0.clone();
        match open_root(&path).and_then(|fd| fstat(fd.as_raw_fd()).map(|st| (fd, st))) {
            Err(e) => s.error(&path.display().to_string(), "root", &e),
            Ok((fd, st)) => {
                s.add(i, &[], &st, None);
                s.walk(i, fd.as_raw_fd(), &[]);
                handles.push((i, fd));
            }
        }
    }
    let mut invalid = HashSet::new();
    for (i, fd) in &handles {
        let path = s.roots[*i].0.clone();
        let check = open_root(&path).and_then(|fresh| {
            let (a, b) = (fstat(fd.as_raw_fd())?, fstat(fresh.as_raw_fd())?);
            if (a.st_dev, a.st_ino) != (b.st_dev, b.st_ino) {
                return Err("root or ancestor replaced during inventory".to_owned());
            }
            Ok(())
        });
        if let Err(e) = check {
            invalid.insert(*i);
            s.error(&path.display().to_string(), "root_revalidate", &e);
        }
    }
    // Recheck every candidate alias, differently named hardlinks included, opening parents
    // relative to the held root descriptors so a replaced directory cannot lead outside.
    let handle = |i: usize| handles.iter().find(|(j, _)| *j == i).map(|(_, fd)| fd.as_raw_fd());
    let mut late: Vec<(String, String)> = Vec::new();
    for r in &mut s.records {
        if r.hash_status != "verified" {
            continue;
        }
        if r.paths.iter().any(|p| invalid.contains(&p.root_index)) {
            r.hash_status = "raced";
            r.sha256 = None;
            continue;
        }
        for alias in &r.paths {
            let parts: Vec<&str> = alias.relative.split('/').filter(|c| !c.is_empty()).collect();
            let check = (|| -> std::result::Result<(), String> {
                let root_fd = handle(alias.root_index).ok_or("root not held")?;
                // SAFETY: dup of a descriptor we hold.
                let dup = unsafe { libc::dup(root_fd) };
                if dup < 0 {
                    return Err(os_error(&root_fd.to_string()));
                }
                let mut fd = unsafe { OwnedFd::from_raw_fd(dup) };
                for c in &parts[..parts.len().saturating_sub(1)] {
                    fd = openat(fd.as_raw_fd(), c, DIRECTORY)?;
                }
                let current = lstatat(fd.as_raw_fd(), parts.last().copied().unwrap_or("."))?;
                if identity(&current) != r.identity {
                    return Err("candidate changed after hashing".into());
                }
                Ok(())
            })();
            if let Err(e) = check {
                r.hash_status = "raced";
                r.sha256 = None;
                late.push((alias.path.clone(), e));
            }
        }
    }
    for (path, e) in late {
        s.error(&path, "revalidate", &e);
    }
    drop(handles);
    report(s, detailed, started, t0.elapsed().as_secs_f64())
}

fn report(s: Survey, detailed: bool, started: String, seconds: f64) -> Ordered {
    let (mut roles, mut layouts, mut refs) = (Counters::default(), Counters::default(), Counters::default());
    let mut extensions = Counter::default();
    let mut total = Counter(vec![("unique_inodes".into(), 0), ("allocated_bytes".into(), 0), ("logical_bytes".into(), 0), ("path_count".into(), 0)]);
    let mut statuses = Counter::default();
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    // key -> (root_index, architecture, directory_label, shards)
    let mut configs: Vec<(String, Value, Value, Value, BTreeSet<i64>)> = Vec::new();
    for (i, r) in s.records.iter().enumerate() {
        let (rs, ls) = (r.roles(), r.layouts());
        counter_add(&mut total, r);
        counter_add(roles.entry(if rs.len() == 1 { &rs[0] } else { "ambiguous" }), r);
        counter_add(layouts.entry(if ls.len() == 1 { &ls[0] } else { "ambiguous" }), r);
        for role in &rs {
            counter_add(refs.entry(role), r);
        }
        let ext: BTreeSet<String> = r.paths.iter().map(|p| suffix(Path::new(&p.path).file_name().map_or("", |n| n.to_str().unwrap_or("")))).collect();
        extensions.add(if ext.len() == 1 { ext.iter().next().unwrap() } else { "ambiguous" }, r.allocated);
        if r.candidate {
            statuses.add(r.hash_status, 1);
        }
        if r.hash_status == "verified" {
            let digest = r.sha256.clone().unwrap_or_default();
            match groups.iter_mut().find(|(d, _)| *d == digest) {
                Some((_, members)) => members.push(i),
                None => groups.push((digest, vec![i])),
            }
        }
        for p in &r.paths {
            if p.label.get("layout") == "body_shard" {
                let (arch, conf) = (p.label.get("architecture").clone(), p.label.get("configuration_label").clone());
                let key = format!("{}:{}:{}", p.root_index, arch.as_str().unwrap_or(""), conf.as_str().unwrap_or(""));
                let shard = p.label.get("shard").as_i64().unwrap_or(0);
                match configs.iter_mut().find(|c| c.0 == key) {
                    Some(c) => {
                        c.4.insert(shard);
                    }
                    None => configs.push((key, json!(p.root_index), arch, conf, BTreeSet::from([shard]))),
                }
            }
        }
    }
    let rec = |i: usize| &s.records[i];
    struct Dup { digest: String, members: Vec<usize>, allocation: i64, duplicate: i64, roles: Vec<String>, snapshot: i64 }
    let mut dups: Vec<Dup> = groups.iter().filter(|(_, m)| m.len() >= 2).map(|(d, m)| {
        let allocation: i64 = m.iter().map(|&i| rec(i).allocated).sum();
        let roles: Vec<String> = m.iter().flat_map(|&i| rec(i).roles()).collect::<BTreeSet<_>>().into_iter().collect();
        Dup {
            digest: d.clone(), members: m.clone(), allocation,
            duplicate: allocation - m.iter().map(|&i| rec(i).allocated).max().unwrap_or(0),
            snapshot: m.iter().filter(|&&i| rec(i).roles() == ["consumer_snapshot"]).map(|&i| rec(i).allocated).sum(),
            roles,
        }
    }).collect();
    dups.sort_by(|a, b| b.duplicate.cmp(&a.duplicate));
    let dup_json = |d: &Dup| obj(vec![
        ("sha256", Ordered::V(json!(d.digest))), ("logical_bytes_per_inode", Ordered::V(json!(rec(d.members[0]).logical))),
        ("unique_inodes", Ordered::V(json!(d.members.len()))), ("allocated_bytes", Ordered::V(json!(d.allocation))),
        ("duplicate_allocated_bytes", Ordered::V(json!(d.duplicate))), ("roles", Ordered::V(json!(d.roles))),
        ("cross_role", Ordered::V(json!(d.roles.len() > 1))), ("snapshot_allocated_bytes", Ordered::V(json!(d.snapshot))),
        ("members", Ordered::A(d.members.iter().map(|&i| obj(vec![("device", Ordered::V(json!(rec(i).device))),
            ("inode", Ordered::V(json!(rec(i).inode))), ("roles", Ordered::V(json!(rec(i).roles())))])).collect())),
    ]);
    let verified: Vec<&Record> = s.records.iter().filter(|r| r.hash_status == "verified").collect();
    let content = || obj(vec![
        ("verified_inodes", Ordered::V(json!(verified.len()))), ("distinct_contents", Ordered::V(json!(groups.len()))),
        ("verified_allocated_bytes", Ordered::V(json!(verified.iter().map(|r| r.allocated).sum::<i64>()))),
        ("verified_logical_bytes", Ordered::V(json!(verified.iter().map(|r| r.logical).sum::<i64>()))),
        ("duplicate_groups", Ordered::V(json!(dups.len()))),
        ("duplicate_inodes", Ordered::V(json!(dups.iter().map(|d| d.members.len() - 1).sum::<usize>()))),
        ("duplicate_allocated_bytes", Ordered::V(json!(dups.iter().map(|d| d.duplicate).sum::<i64>()))),
        ("cross_role_duplicate_groups", Ordered::V(json!(dups.iter().filter(|d| d.roles.len() > 1).count()))),
        ("cross_role_duplicate_allocated_bytes", Ordered::V(json!(dups.iter().filter(|d| d.roles.len() > 1).map(|d| d.duplicate).sum::<i64>()))),
        ("unique_content_allocated_bytes", Ordered::V(json!(groups.iter().map(|(_, m)| m.iter().map(|&i| rec(i).allocated).max().unwrap_or(0)).sum::<i64>()))),
        ("hashed_bytes_read", Ordered::V(json!(s.hash_bytes))), ("hash_seconds", Ordered::V(json!(s.hash_seconds))),
    ]);
    let errors = Ordered::A(s.errors.iter().map(|(p, st, m)| obj(vec![("path", Ordered::V(json!(p))),
        ("stage", Ordered::V(json!(st))), ("message", Ordered::V(json!(m)))])).collect());
    let coverage = obj(vec![
        ("complete", Ordered::V(json!(s.errors.is_empty()))),
        ("hash_complete", Ordered::V(json!(s.hash_content && s.errors.is_empty()))),
        ("candidate_status_counts", statuses.ordered()), ("errors", errors),
        ("symlink_inodes_skipped", Ordered::V(json!(s.records.iter().filter(|r| r.kind == "symlink").count()))),
        ("symlink_paths_skipped", Ordered::V(json!(s.skipped_symlinks))),
        ("ambiguous_role_inodes", Ordered::V(json!(roles.0.iter().find(|(k, _)| k == "ambiguous").map_or(0, |(_, c)| c.get("unique_inodes"))))),
        ("regular_inodes_with_unobserved_hardlinks", Ordered::V(json!(s.records.iter()
            .filter(|r| r.kind == "regular" && r.link_count as usize > r.distinct_paths()).count()))),
    ]);
    let roots = Ordered::A(s.roots.iter().map(|(p, k)| obj(vec![("path", Ordered::V(json!(p.display().to_string()))), ("kind", Ordered::V(json!(k)))])).collect());
    let mut fields: Vec<(String, Ordered)> = vec![
        ("schema_version".into(), Ordered::V(json!(2))), ("root".into(), Ordered::V(json!(s.roots[0].0.display().to_string()))),
        ("roots".into(), roots), ("started_at".into(), Ordered::V(json!(started))), ("finished_at".into(), Ordered::V(json!(utc_iso()))),
        ("elapsed_seconds".into(), Ordered::V(json!(seconds))), ("content_hashed".into(), Ordered::V(json!(s.hash_content))),
    ];
    fields.extend(total.0.iter().map(|(k, v)| (k.clone(), Ordered::V(json!(v)))));
    let configurations = Ordered::A(configs.iter().map(|(_, root, arch, conf, shards)| obj(vec![("root_index", Ordered::V(root.clone())),
        ("architecture", Ordered::V(arch.clone())), ("directory_label", Ordered::V(conf.clone())),
        ("observed_shards", Ordered::V(json!(shards.iter().collect::<Vec<_>>())))])).collect());
    fields.extend([
        ("roles".into(), roles.ordered()), ("role_references".into(), refs.ordered()), ("layouts".into(), layouts.ordered()),
        ("allocated_by_extension".into(), extensions.ordered()), ("configurations".into(), configurations),
        ("content".into(), content()), ("duplicates".into(), if s.hash_content { content() } else { Ordered::O(vec![]) }),
        ("coverage".into(), coverage), ("method".into(), method_json()),
    ]);
    if detailed {
        let inventory = Ordered::A(s.records.iter().map(|r| {
            let mut f = vec![
                ("device", Ordered::V(json!(r.device))), ("inode", Ordered::V(json!(r.inode))), ("kind", Ordered::V(json!(r.kind))),
                ("allocated_bytes", Ordered::V(json!(r.allocated))), ("logical_bytes", Ordered::V(json!(r.logical))),
                ("mtime_ns", Ordered::V(json!(r.mtime_ns as i64))), ("ctime_ns", Ordered::V(json!(r.ctime_ns as i64))),
                ("link_count", Ordered::V(json!(r.link_count))),
                ("paths", Ordered::A(r.paths.iter().map(|p| {
                    let mut pf: Vec<(String, Ordered)> = vec![("path".into(), Ordered::V(json!(p.path))),
                        ("root_index".into(), Ordered::V(json!(p.root_index))), ("relative".into(), Ordered::V(json!(p.relative)))];
                    pf.extend(p.label.fields.iter().map(|(k, v)| (k.clone(), Ordered::V(v.clone()))));
                    Ordered::O(pf)
                }).collect())),
                ("hash_status", Ordered::V(json!(r.hash_status))), ("sha256", Ordered::V(json!(r.sha256))),
            ];
            if r.candidate {
                f.push(("candidate", Ordered::V(json!(true))));
            }
            f.push(("roles", Ordered::V(json!(r.roles()))));
            f.push(("layouts", Ordered::V(json!(r.layouts()))));
            obj(f)
        }).collect());
        fields.push(("inventory".into(), inventory));
        fields.push(("content_groups".into(), Ordered::A(dups.iter().map(dup_json).collect())));
    }
    Ordered::O(fields)
}

fn method_json() -> Ordered {
    let v = |s: &str| Ordered::V(json!(s));
    obj(vec![
        ("allocated", v("st_blocks * 512, every observed inode counted once globally; includes directories/symlinks")),
        ("logical", v("regular file st_size, once per inode")),
        ("identity", v("SHA-256 actual bytes across all .a/.lib/.rlib/.rmeta, regardless of filename or extension")),
        ("races", v("device/inode/mode/size/mtime_ns/ctime_ns/blocks/nlink checked before+after read and all aliases at end; directories checked around enumeration; roots reopened")),
        ("duplicates", v("sum allocated blocks minus largest member per content group; a conservative redundant-copy allocation, NOT reclaimable space")),
        ("roles", v("exclusive partition; multi-role inodes go to ambiguous; role_references overlaps intentionally")),
        ("limits", Ordered::V(json!([
            "Live survey is not an atomic filesystem snapshot; files can change after their final check.",
            "Block accounting cannot detect reflink/dedup/compression sharing or filesystem metadata beyond observed inodes.",
            "Observed configuration/shard directory labels are not semantic action keys or effective shard settings.",
            "Private layout presence does not establish staleness, reachability, or permission to prune.",
            "Body shard intermediates can remain needed by other misses; net savings require action eligibility, store/snapshot/scratch/GC accounting.",
        ]))),
    ])
}

/// The stdout form of a report: everything but the per-inode detail, with coverage errors
/// capped at ten and counted (the full list is durable in `--output`), as
/// the retired `rust_storage_report.py` printed it -- bounded even on a live build tree.
fn summary(report: Ordered) -> Ordered {
    let Ordered::O(fields) = report else { return report };
    Ordered::O(
        fields
            .into_iter()
            .filter(|(k, _)| k != "inventory" && k != "content_groups")
            .map(|(k, v)| match (k.as_str(), v) {
                ("coverage", Ordered::O(cov)) => {
                    let mut count = 0usize;
                    let mut cov: Vec<(String, Ordered)> = cov
                        .into_iter()
                        .map(|(ck, cv)| {
                            if ck != "errors" {
                                return (ck, cv);
                            }
                            let capped = match cv {
                                Ordered::A(items) => {
                                    count = items.len();
                                    Ordered::A(items.into_iter().take(10).collect())
                                }
                                Ordered::V(Value::Array(items)) => {
                                    count = items.len();
                                    Ordered::V(Value::Array(items.into_iter().take(10).collect()))
                                }
                                other => other,
                            };
                            (ck, capped)
                        })
                        .collect();
                    cov.push(("error_count".into(), Ordered::V(json!(count))));
                    (k, Ordered::O(cov))
                }
                (_, v) => (k, v),
            })
            .collect(),
    )
}

/// `vibeos-cli artifact-store inventory`. `--root` (default the workspace Cargo target) or
/// `--arch` (that arch's `build-<arch>`, classified as a build tree). With `--output` the
/// full detailed report is written there; without it a bounded summary goes to stdout.
/// Either way an incomplete survey exits 2.
pub fn inventory(repo: &Path, args: &Value) -> Result<u8> {
    let path = |k: &str| { let v = &args[k]; v.as_str().or_else(|| v["path"].as_str()).map(PathBuf::from) };
    let (root, kind) = match args["arch"].as_str() {
        Some(arch) => (repo.join(format!("build-{arch}")), "build"),
        None => (path("root").unwrap_or_else(|| repo.join("sdk/lib/rust/target")), "workspace"),
    };
    let build_roots: Vec<PathBuf> = args["build_root"].as_array().into_iter().flatten()
        .filter_map(|v| v.as_str().or_else(|| v["path"].as_str()).map(PathBuf::from)).collect();
    let output = path("output");
    // A report written inside a surveyed root would be surveyed by the next run, and races
    // this one's walk.
    if let Some(out) = &output {
        let out = resolve(out);
        for surveyed in std::iter::once(&root).chain(&build_roots) {
            let source = resolve(surveyed);
            if out.starts_with(&source) {
                println!("artifact inventory failed: --output must be outside every surveyed root ({})", source.display());
                return Ok(2);
            }
        }
    }
    let report = measure(&root, kind, args["no_hash"] != true, &build_roots, output.is_some());
    let Some(output) = output else {
        let parsed: Value = serde_json::from_str(&report.text()).map_err(|e| Error::new(e.to_string()))?;
        let complete = parsed["coverage"]["complete"] == true;
        println!("{}", summary(report).text());
        return Ok(if complete { 0 } else { 2 });
    };
    let text = report.text();
    let parsed: Value = serde_json::from_str(&text).map_err(|e| Error::new(e.to_string()))?;
    let written = (|| -> std::io::Result<()> {
        if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        let mut f = std::fs::File::options().write(true).create_new(true).open(&output)?;
        std::io::Write::write_all(&mut f, format!("{text}\n").as_bytes())
    })();
    if let Err(e) = written {
        let code = e.raw_os_error().unwrap_or(0);
        // SAFETY: strerror returns a static string.
        let msg = unsafe { std::ffi::CStr::from_ptr(libc::strerror(code)) }.to_string_lossy().into_owned();
        println!("artifact inventory failed: [Errno {code}] {msg}: {}", quoted(&output.display().to_string()));
        return Ok(2);
    }
    println!("artifact inventory: {:.3} GiB allocated", parsed["allocated_bytes"].as_f64().unwrap_or(0.0) / 1024f64.powi(3));
    println!("report: {}", output.display());
    // An incomplete survey is a failure. (The Python door read a top-level "errors" key the
    // report never has, so it exited 0 on any error; fixed in both doors.)
    Ok(if parsed["coverage"]["complete"] == true { 0 } else { 2 })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn labels(parts: &[&str], kind: &str) -> Vec<(String, Value)> {
        classify(&parts.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), kind).fields
    }
    const SHARD: &str = "body-storage-v1-amd64-0123456789abcdef-0-rustlib";

    fn put(root: &Path, relative: &str, data: &[u8]) -> PathBuf {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, data).unwrap();
        path
    }

    /// `measure(root, detailed=True)` with `hook` interposed, as the Python tests monkeypatched.
    fn measured(root: &Path, hook: impl FnMut(&Event) -> bool + 'static) -> Value {
        HOOK.with(|h| *h.borrow_mut() = Some(Box::new(hook)));
        let report = measure(root, "workspace", true, &[], true);
        HOOK.with(|h| *h.borrow_mut() = None);
        serde_json::from_str(&report.text()).unwrap()
    }

    fn statuses(r: &Value) -> Value {
        r["coverage"]["candidate_status_counts"].clone()
    }

    fn stages(r: &Value) -> Vec<String> {
        r["coverage"]["errors"].as_array().unwrap().iter().map(|e| e["stage"].as_str().unwrap().to_owned()).collect()
    }

    #[test]
    fn same_size_same_mtime_rewrite_during_hash_is_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let source = put(&root, "body.a", b"before");
        let r = measured(&root, move |e| {
            if matches!(e, Event::FirstRead) {
                let old = std::fs::metadata(&source).unwrap();
                std::fs::write(&source, b"after!").unwrap();
                let f = std::fs::File::options().write(true).open(&source).unwrap();
                f.set_modified(old.modified().unwrap()).unwrap();
            }
            false
        });
        assert_eq!(r["content"]["verified_inodes"], 0);
        assert_eq!(statuses(&r), json!({"raced": 1}));
        assert_eq!(r["inventory"].as_array().unwrap().iter().find(|i| i["kind"] == "regular").unwrap()["sha256"], Value::Null);
    }

    #[test]
    fn path_replacement_after_hash_invalidates_content() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let source = put(&root, "body.a", b"before");
        let replacement = root.join("new");
        let r = measured(&root, move |e| {
            if matches!(e, Event::AfterHash) {
                std::fs::write(&replacement, b"other!").unwrap();
                std::fs::rename(&replacement, &source).unwrap();
            }
            false
        });
        assert_eq!(r["content"]["verified_inodes"], 0);
        assert_eq!(r["coverage"]["complete"], false);
        assert!(stages(&r).iter().any(|s| s == "revalidate"));
    }

    #[test]
    fn root_replacement_invalidates_content() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        put(&root, "body.a", b"original");
        let (r2, moved) = (root.clone(), tmp.path().join("moved"));
        let r = measured(&root, move |e| {
            if matches!(e, Event::AfterHash) {
                std::fs::rename(&r2, &moved).unwrap();
                std::fs::create_dir(&r2).unwrap();
            }
            false
        });
        assert_eq!(r["content"]["verified_inodes"], 0);
        assert_eq!(r["coverage"]["complete"], false);
        assert!(stages(&r).iter().any(|s| s == "root_revalidate"));
    }

    #[test]
    fn unreadable_artifact_is_not_zero_or_verified() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let source = put(&root, "body.a", b"archive");
        let r = measured(&root, |e| matches!(e, Event::BeforeHash));
        assert_eq!(r["coverage"]["complete"], false);
        assert_eq!(statuses(&r), json!({"unreadable": 1}));
        let blocks = std::os::unix::fs::MetadataExt::blocks(&std::fs::metadata(&source).unwrap()) as i64;
        assert!(r["allocated_bytes"].as_i64().unwrap() >= blocks * 512);
        assert_eq!(r["content"]["duplicate_allocated_bytes"], 0);
    }

    #[test]
    fn directory_swap_to_symlink_cannot_escape_scope() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        put(&root, "child/inside.a", b"inside");
        let outside = tmp.path().join("outside");
        put(&outside, "secret.a", b"outside");
        let (r2, mut swapped) = (root.clone(), false);
        let r = measured(&root, move |e| {
            if matches!(e, Event::OpenDir("child")) && !swapped {
                swapped = true;
                std::fs::rename(r2.join("child"), r2.join("moved")).unwrap();
                std::os::unix::fs::symlink(&outside, r2.join("child")).unwrap();
            }
            false
        });
        assert_eq!(r["coverage"]["complete"], false);
        let paths: Vec<&str> = r["inventory"].as_array().unwrap().iter()
            .flat_map(|i| i["paths"].as_array().unwrap().iter().map(|p| p["path"].as_str().unwrap())).collect();
        assert!(!paths.iter().any(|p| p.ends_with("secret.a")), "{paths:?}");
    }

    #[test]
    fn roles_match_the_python_classification() {
        let role = |path: &str| labels(&path.split('/').collect::<Vec<_>>(), "workspace")[0].1.clone();
        assert_eq!(role(&format!("{SHARD}/triple/release/build/helper/out/libnative.a")), json!("body_other"));
        assert_eq!(role(&format!("{SHARD}/release/deps/libhost.rlib")), json!("body_dependencies"));
        // cargo 1.100's build-dir layout: build/<pkg>/<16-hex>/out/. The line above
        // (build/helper/out/, no hash dir) stays "other".
        assert_eq!(role(&format!("{SHARD}/release/build/host/b8f37e597fd21e33/out/libhost-b8f37e597fd21e33.rlib")), json!("body_dependencies"));
        assert_eq!(role("foo-cargo-arm64-cargo-link/release/build/host/b8f37e597fd21e33/out/libhost-b8f37e597fd21e33.rlib"), json!("outer_host_dependencies"));
        assert_eq!(role(&format!("{SHARD}/triple/release/libmain.a")), json!("body_primary_archive"));
        assert_eq!(role("foo-cargo-arm64-cargo-link/release/deps/libhost.so"), json!("outer_host_dependencies"));
        assert_eq!(role("foo-cargo-arm64-cargo-link/triple/release/foo.exe"), json!("outer_target_other"));
        assert_eq!(role("foo-cargo-foo_rust-rustlib/triple/release/deps/libdep.rlib"), json!("legacy_private_body"));
    }

    #[test]
    fn summary_drops_detail_and_caps_errors_in_place() {
        let errors = Ordered::A((0..12).map(|i| Ordered::V(json!(i))).collect());
        let report = obj(vec![
            ("a", Ordered::V(json!(1))),
            ("coverage", obj(vec![("complete", Ordered::V(json!(false))), ("errors", errors), ("z", Ordered::V(json!(0)))])),
            ("inventory", Ordered::A(vec![])),
            ("content_groups", Ordered::A(vec![])),
        ]);
        let v: Value = serde_json::from_str(&summary(report).text()).unwrap();
        assert_eq!(v["coverage"]["errors"].as_array().unwrap().len(), 10);
        assert_eq!(v["coverage"]["error_count"], 12);
        assert!(v.get("inventory").is_none() && v.get("content_groups").is_none());
        // Python's `{**coverage, "errors": ..., "error_count": n}`: errors keeps its slot.
        let text = summary(obj(vec![("coverage", obj(vec![("errors", Ordered::A(vec![])), ("z", Ordered::V(json!(0)))]))])).text();
        assert!(text.find("\"errors\"").unwrap() < text.find("\"z\"").unwrap());
        assert!(text.find("\"z\"").unwrap() < text.find("\"error_count\"").unwrap());
    }

    #[test]
    fn classify_matches_the_python_layouts() {
        assert_eq!(labels(&[], "workspace"), vec![("role".into(), json!("other")), ("layout".into(), json!("other"))]);
        let body = labels(&["body-storage-v1-amd64-0123456789abcdef-2-rustlib", "x86_64-pc-windows-gnu", "release", "deps", "libfoo.rlib"], "workspace");
        let keys: Vec<&str> = body.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["role", "layout", "architecture", "configuration_label", "shard", "storage_root"]);
        assert_eq!(body[0].1, json!("body_dependencies"));
        assert_eq!(labels(&["rust-shared-3-target", "release", "libx.a"], "build")[0].1, json!("direct_cmake_primary_archive"));
        assert_eq!(suffix(".hidden"), "");
        assert_eq!(suffix("a.b.RLIB"), ".RLIB");
        assert_eq!(suffix("foo."), "");
        assert_eq!(abspath(Path::new("/a/./b/../c")), PathBuf::from("/a/c"));
    }

    // ---- Ported from tools/test_rust_storage_report.py (it ran these through the retired
    // Python facade; the assertions are unchanged). ----

    fn survey(root: &Path, hash: bool, builds: &[PathBuf], detailed: bool) -> Value {
        serde_json::from_str(&measure(root, "workspace", hash, builds, detailed).text()).unwrap()
    }
    fn detailed(root: &Path) -> Value {
        survey(root, true, &[], true)
    }
    fn regular(r: &Value) -> Vec<Value> {
        r["inventory"].as_array().unwrap().iter().filter(|i| i["kind"] == "regular").cloned().collect()
    }
    fn blocks(p: &Path) -> u64 {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(p).unwrap().blocks() * 512
    }

    #[test]
    fn hardlinks_count_once_keep_all_roles_and_aliases() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let source = put(&root, &format!("{SHARD}/triple/release/libbody.a"), b"archive");
        let hashed = source.parent().unwrap().join("deps/libbody-aaaaaaaaaaaaaaaa.a");
        std::fs::create_dir(hashed.parent().unwrap()).unwrap();
        std::fs::hard_link(&source, &hashed).unwrap();
        let snapshot = root.join("foo-cargo-amd64-cargo-link/triple/release/build/foo/out/body-storage/id/libbody.a");
        std::fs::create_dir_all(snapshot.parent().unwrap()).unwrap();
        std::fs::hard_link(&source, &snapshot).unwrap();
        let r = detailed(&root);
        let files = regular(&r);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0]["paths"].as_array().unwrap().len(), 3);
        assert_eq!(files[0]["roles"], json!(["body_primary_archive", "consumer_snapshot"]));
        assert_eq!(r["roles"]["ambiguous"]["allocated_bytes"], blocks(&source));
        assert_eq!(r["content"]["duplicate_inodes"], 0);
        assert_eq!(r["content"]["hashed_bytes_read"], 7);
        assert_eq!(r["coverage"]["complete"], true);
        let sum: u64 = r["roles"].as_object().unwrap().values().map(|v| v["allocated_bytes"].as_u64().unwrap()).sum();
        assert_eq!(json!(sum), r["allocated_bytes"]);
    }

    #[test]
    fn equal_names_are_not_identity_different_names_are() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        put(&root, &format!("{SHARD}/triple/release/deps/libx-aaaaaaaaaaaaaaaa.rlib"), b"aaa");
        put(&root, "body-storage-v1-amd64-0123456789abcdef-1-rustlib/triple/release/deps/libx-aaaaaaaaaaaaaaaa.rlib", b"bbb");
        put(&root, "foo-cargo-amd64-cargo-link/release/deps/libdifferent.rmeta", b"aaa");
        let r = detailed(&root);
        assert_eq!(r["content"]["verified_inodes"], 3);
        assert_eq!(r["content"]["distinct_contents"], 2);
        assert_eq!(r["content"]["duplicate_inodes"], 1);
        let groups = r["content_groups"].as_array().unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0]["sha256"], json!(format!("{:x}", sha2::Sha256::digest(b"aaa"))));
        assert_eq!(groups[0]["roles"], json!(["body_dependencies", "outer_host_dependencies"]));
        assert_eq!(groups[0]["cross_role"], true);
        assert_eq!(r["configurations"][0]["observed_shards"], json!([0, 1]));
    }

    #[test]
    fn snapshot_bytes_and_old_private_layout_separate() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        put(&root, &format!("{SHARD}/triple/release/libfoo.a"), b"archive");
        let snapshot = put(&root, "foo-cargo-amd64-cargo-link/triple/release/build/foo/out/body-storage/namespace/libfoo.a", b"archive");
        let old = put(&root, "foo-cargo-foo_rust-rustlib/triple/release/libfoo.a", b"old");
        put(&root, "foo-cargo-amd64-cargo-link/release/deps/libhost.rlib", b"host");
        let r = detailed(&root);
        assert_eq!(r["roles"]["consumer_snapshot"]["allocated_bytes"], blocks(&snapshot));
        assert!(r["roles"]["legacy_private_body"]["allocated_bytes"].as_u64().unwrap() >= blocks(&old));
        assert_eq!(r["roles"]["outer_host_dependencies"]["regular_inodes"], 1);
        assert_eq!(r["content_groups"][0]["snapshot_allocated_bytes"], blocks(&snapshot));
        assert_eq!(r["layouts"]["legacy_private_body"]["regular_inodes"], 1);
    }

    #[test]
    fn sparse_duplicate_bound_uses_allocated_blocks_not_sizes() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let dense = put(&root, "dense.a", &vec![0u8; 1024 * 1024]);
        let sparse = root.join("sparse.rlib");
        std::fs::File::create(&sparse).unwrap().set_len(1024 * 1024).unwrap();
        let r = detailed(&root);
        assert_eq!(r["content"]["duplicate_allocated_bytes"], blocks(&dense).min(blocks(&sparse)));
        assert_eq!(r["content"]["duplicate_inodes"], 1);
        assert_eq!(r["content"]["unique_content_allocated_bytes"], blocks(&dense).max(blocks(&sparse)));
    }

    #[test]
    fn multiple_roots_globally_dedup_inodes_and_distinguish_direct_cmake() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let source = put(&root, &format!("{SHARD}/triple/release/deps/libshared.rlib"), b"archive");
        let build = tmp.path().join("build");
        let destination = build.join("rust-shared-2-target/triple/release/deps/libshared.rlib");
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::hard_link(&source, &destination).unwrap();
        let direct = put(&build, "sdk/rust-private-target/triple/release/libdirect.a", b"direct");
        put(&build, "CMakeFiles/foo.o", b"object");
        let r = survey(&root, true, &[build], true);
        let shared = regular(&r).into_iter().find(|f| f["paths"].as_array().unwrap().len() == 2).unwrap();
        assert_eq!(shared["roles"], json!(["body_dependencies", "direct_cmake_dependencies"]));
        assert_eq!(r["roles"]["direct_cmake_primary_archive"]["allocated_bytes"], blocks(&direct));
        assert_eq!(r["roles"]["build_other"]["regular_inodes"], 1);
        assert_eq!(r["content"]["verified_inodes"], 2);
        assert_eq!(r["content"]["duplicate_inodes"], 0);
    }

    #[test]
    fn overlapping_roots_do_not_double_count_same_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        put(&root, "foo.a", b"data");
        let r = survey(&root, true, &[root.clone()], true);
        let files = regular(&r);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0]["paths"].as_array().unwrap().len(), 2); // two scope/role annotations on one path
        assert_eq!(r["path_count"], 2); // root directory and regular file
        assert_eq!(r["content"]["hashed_bytes_read"], 4);
        assert_eq!(r["coverage"]["regular_inodes_with_unobserved_hardlinks"], 0);
    }

    #[test]
    fn no_symlinks_followed_including_root_ancestors() {
        let tmp = tempfile::tempdir().unwrap();
        let outside = tmp.path().join("outside");
        put(&outside, "secret.a", b"outside");
        let root = tmp.path().join("target");
        std::fs::create_dir(&root).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.a"), root.join("file.a")).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("directory")).unwrap();
        let r = detailed(&root);
        assert!(regular(&r).is_empty());
        assert_eq!(r["coverage"]["symlink_inodes_skipped"], 2);
        assert_eq!(r["content"]["verified_inodes"], 0);
        let alias = tmp.path().join("aliased");
        std::os::unix::fs::symlink(tmp.path(), &alias).unwrap();
        let bad = survey(&alias.join("target"), true, &[], false);
        assert_eq!(bad["coverage"]["complete"], false);
        assert_eq!(stages(&bad)[0], "root");
    }

    #[test]
    fn disabled_hashing_never_claims_content_equality() {
        let tmp = tempfile::tempdir().unwrap();
        put(tmp.path(), "a.a", b"equal");
        put(tmp.path(), "b.a", b"equal");
        let r = survey(tmp.path(), false, &[], false);
        assert_eq!(r["duplicates"], json!({}));
        assert_eq!(r["content_hashed"], false);
        assert_eq!(r["content"]["verified_inodes"], 0);
        assert_eq!(statuses(&r), json!({"disabled": 2}));
        assert_eq!(r["coverage"]["complete"], true);
        assert_eq!(r["coverage"]["hash_complete"], false);
    }

    #[test]
    fn missing_root_fails_coverage() {
        let tmp = tempfile::tempdir().unwrap();
        let r = survey(&tmp.path().join("missing"), true, &[], false);
        assert_eq!(r["coverage"]["complete"], false);
        assert_eq!(stages(&r)[0], "root");
    }

    #[test]
    fn external_hardlinks_are_visible() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        let source = put(&root, "a.a", b"archive");
        std::fs::hard_link(&source, tmp.path().join("external.a")).unwrap();
        let r = survey(&root, true, &[], false);
        assert_eq!(r["coverage"]["regular_inodes_with_unobserved_hardlinks"], 1);
    }

    /// From tools/test_rust_storage.py: hash on and off agree on bytes; one hardlink, one
    /// symlink to a file outside the root.
    #[test]
    fn report_counts_inodes_once_and_does_not_follow_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        put(&root, "one.rmeta", b"metadata");
        std::fs::hard_link(root.join("one.rmeta"), root.join("hardlink.rmeta")).unwrap();
        put(&root, "two.rmeta", b"metadata");
        let foreign = put(tmp.path(), "foreign.rmeta", b"foreign");
        std::os::unix::fs::symlink(&foreign, root.join("symlink.rmeta")).unwrap();
        let hashed = survey(&root, true, &[], false);
        let plain = survey(&root, false, &[], false);
        assert_eq!(plain["allocated_bytes"], hashed["allocated_bytes"]);
        assert_eq!(plain["content_hashed"], false);
        assert_eq!(plain["duplicates"], json!({}));
        assert_eq!(hashed["content"]["verified_logical_bytes"], 16);
        assert_eq!(hashed["content"]["duplicate_inodes"], 1);
        assert_eq!(hashed["content"]["distinct_contents"], 1);
    }

    /// The CLI door: the detailed report only goes to a file; stdout is bounded; an output
    /// inside a surveyed root or an incomplete survey exits 2 without writing. (The last
    /// half is the old tests/qemu/cli test of the Python door's inventory_command.)
    #[test]
    fn cli_detailed_output_is_opt_in_file_and_incomplete_is_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("target");
        put(&root, "a.a", b"archive");
        let output = tmp.path().join("report.json");
        assert_eq!(inventory(tmp.path(), &json!({"root": root, "output": output})).unwrap(), 0);
        let written: Value = serde_json::from_slice(&std::fs::read(&output).unwrap()).unwrap();
        assert!(!written["inventory"].as_array().unwrap().is_empty());
        let bounded = summary(measure(&root, "workspace", true, &[], false)).text();
        assert!(!bounded.contains("\"inventory\"") && bounded.len() < 15000);
        let bad = root.join("bad.json");
        assert_eq!(inventory(tmp.path(), &json!({"root": root, "output": bad})).unwrap(), 2);
        assert!(!bad.exists());
        assert_eq!(inventory(tmp.path(), &json!({"root": root.join("missing")})).unwrap(), 2);
        let evidence = tmp.path().join("evidence.json");
        assert_eq!(inventory(tmp.path(), &json!({"root": root.join("missing"), "output": evidence})).unwrap(), 2);
        let report: Value = serde_json::from_slice(&std::fs::read(&evidence).unwrap()).unwrap();
        assert_eq!(stages(&report)[0], "root");
        std::fs::write(&evidence, "prior evidence").unwrap();
        assert_eq!(inventory(tmp.path(), &json!({"root": root.join("missing"), "output": evidence})).unwrap(), 2);
        assert_eq!(std::fs::read_to_string(&evidence).unwrap(), "prior evidence");
    }

    // ---- Ported from tools/test_artifact_economics.py: economics over a real inventory. ----
    mod economics {
        use super::*;
        use vibeos_build::artifact_economics::{analyze, map_bodies, marker_fields, size_model, EconomicsOptions};

        fn fields(values: &[&[u8]]) -> Vec<u8> {
            values.iter().flat_map(|v| (v.len() as u64).to_le_bytes().into_iter().chain(v.iter().copied())).collect()
        }

        struct Fixture { _tmp: tempfile::TempDir, repo: PathBuf, root: PathBuf, marker: PathBuf }

        fn fixture(force: bool, staticlib: bool, filename: &str) -> Fixture {
            let tmp = tempfile::tempdir().unwrap();
            let repo = tmp.path().join("repo");
            let kind = if staticlib { "staticlib" } else { "rlib" };
            put(&repo, "sdk/lib/rust/body-rust/Cargo.toml",
                format!("[package]\nname=\"body-rust\"\nversion=\"0.1.0\"\n[lib]\nname=\"special_body\"\ncrate-type=[\"{kind}\"]\n").as_bytes());
            let root = tmp.path().join("target");
            let out = root.join("outer-cargo-amd64-cargo-link/triple/release/build/outer/out/body-storage/id");
            put(&out, filename, b"archive");
            let request = format!("body-rust|[\"feature\"]|false|true|{force}|config");
            let marker = put(&out, ".body-storage.request-v1",
                &fields(&[b"amd64", b"body-rust", b"config", request.as_bytes(), filename.as_bytes()]));
            Fixture { _tmp: tmp, repo, root, marker }
        }
        fn standard() -> Fixture {
            fixture(false, true, "libspecial_body.a")
        }
        fn opts() -> EconomicsOptions {
            EconomicsOptions::default()
        }

        #[test]
        fn manifest_staticlib_without_force_and_custom_lib_name() {
            let f = standard();
            let r = map_bodies(&detailed(&f.root), &f.repo).unwrap();
            assert_eq!(r["unknown"], json!([]));
            let body = &r["bodies"]["body-rust"];
            assert_eq!(body["library_name"], "special_body");
            let requests = body["configurations"][0]["requests"].as_array().unwrap();
            assert_eq!(requests.len(), 1);
            assert_eq!(requests[0]["staticlib"], true);
            assert_eq!(requests[0]["force_staticlib"], false);
            assert_eq!(requests[0]["features"], json!(["feature"]));
            assert_eq!(requests[0]["default_features"], false);
        }

        #[test]
        fn forced_staticlib_on_rlib_manifest() {
            let f = fixture(true, false, "libspecial_body.a");
            let r = map_bodies(&detailed(&f.root), &f.repo).unwrap();
            assert_eq!(r["unknown"], json!([]));
            let requests = r["bodies"]["body-rust"]["configurations"][0]["requests"].as_array().unwrap();
            assert_eq!(requests.len(), 1);
            assert!(requests[0]["staticlib"] == true && requests[0]["force_staticlib"] == true);
        }

        #[test]
        fn wrong_filename_is_unknown_never_package_guess() {
            let f = fixture(false, true, "libbody_rust.a");
            let r = map_bodies(&detailed(&f.root), &f.repo).unwrap();
            assert_eq!(r["attributed_bodies"], 0);
            assert!(r["unknown"][0]["reason"].as_str().unwrap().contains("manifest lib name"));
        }

        #[test]
        fn changed_request_marker_is_unknown() {
            let f = standard();
            let saved = detailed(&f.root);
            let mut bytes = std::fs::read(&f.marker).unwrap();
            bytes.extend_from_slice(b"changed");
            std::fs::write(&f.marker, bytes).unwrap();
            let r = map_bodies(&saved, &f.repo).unwrap();
            assert_eq!(r["attributed_bodies"], 0);
            assert!(r["unknown"][0]["reason"].as_str().unwrap().contains("changed since inventory"));
        }

        #[test]
        fn bad_request_format_rejected() {
            let mut short = 999u64.to_le_bytes().to_vec();
            short.extend_from_slice(b"short");
            for payload in [b"x".to_vec(), fields(&[b"one"]), short] {
                assert!(marker_fields(&payload).is_err());
            }
        }

        #[test]
        fn archive_only_net_keeps_primaries_and_all_intermediates() {
            let f = standard();
            let first = f.marker.parent().unwrap().to_path_buf();
            let second = f.root.join("second-cargo-amd64-cargo-link/triple/release/build/second/out/body-storage/id");
            put(&second, ".body-storage.request-v1", &std::fs::read(&f.marker).unwrap());
            put(&second, "libspecial_body.a", b"archive");
            let primary = f.root.join("body-storage-v1-amd64-0123456789abcdef-0-rustlib/triple/release");
            put(&primary, "libspecial_body.a", b"archive");
            put(&primary, "deps/libdependency.rlib", &b"large retained dependency".repeat(4096));
            let result = analyze(&detailed(&f.root), &f.repo, &opts()).unwrap();
            let model = &result["all_bodies_archive_only_model"];
            let allocation = blocks(&first.join("libspecial_body.a")) as i64;
            assert_eq!(model["snapshot_inodes"], 2);
            assert_eq!(model["unique_content_groups"], 1);
            assert_eq!(model["snapshot_allocated_bytes"], 2 * allocation);
            assert_eq!(model["new_store_blobs_allocated_bytes"], allocation);
            assert_eq!(model["direct_archive_only_net_before_overheads_bytes"], allocation);
            assert_eq!(model["copying_archive_only_net_before_overheads_bytes"], -allocation);
            assert_eq!(model["shared_intermediate_reclaim_credit_bytes"], 0);
            assert_eq!(model["primary_archive_reclaim_credit_bytes"], 0);
            assert_eq!(result["source_eligible_archive_only_model"]["snapshot_inodes"], 0);
            assert_eq!(&result["all_bodies_by_architecture"]["amd64"], model);
            assert_eq!(result["complete"], true);
        }

        #[test]
        fn sparse_content_retention_conservative_and_ambiguous_excluded() {
            let row = |bytes: u64, roles: Value| json!({"hash_status": "verified", "roles": roles, "sha256": "same", "allocated_bytes": bytes});
            let rows = [
                row(8192, json!(["consumer_snapshot"])),
                row(4096, json!(["consumer_snapshot"])),
                row(65536, json!(["consumer_snapshot", "body_primary_archive"])),
            ];
            let result = size_model(&rows).unwrap();
            assert_eq!(result["new_store_blobs_allocated_bytes"], 8192);
            assert_eq!(result["direct_archive_only_net_before_overheads_bytes"], 4096);
            assert_eq!(result["unknown_or_ambiguous_snapshot_inodes"], 1);
        }

        #[test]
        fn missing_hashes_are_explicitly_incomplete() {
            let f = standard();
            let r = analyze(&survey(&f.root, false, &[], true), &f.repo, &opts()).unwrap();
            assert_eq!(r["complete"], false);
            assert_eq!(r["all_bodies_archive_only_model"]["snapshot_inodes"], 1);
            assert_eq!(r["all_bodies_archive_only_model"]["verified_exclusive_snapshot_inodes"], 0);
        }

        #[test]
        fn optional_source_discovery_uses_actual_request_and_no_context() {
            let f = fixture(true, false, "libspecial_body.a");
            let workspace = f.repo.join("sdk/lib/rust");
            put(&workspace, "Cargo.toml", b"[workspace]\nresolver=\"2\"\nmembers=[\"body-rust\"]\n");
            put(&workspace, "Cargo.lock", b"version=4\n[[package]]\nname=\"body-rust\"\nversion=\"0.1.0\"\n");
            let manifest = workspace.join("body-rust/Cargo.toml");
            let mut text = std::fs::read_to_string(&manifest).unwrap();
            text.push_str("[features]\nfeature=[]\n");
            std::fs::write(&manifest, text).unwrap();
            put(&workspace, "body-rust/src/lib.rs", b"pub fn fixture() {}\n");
            // The cargo running this test: a real resolver, no network (--offline, no deps).
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
            let scratch = f.root.parent().unwrap().join("scratch");
            let options = EconomicsOptions { eligibility_top: 1, cargo: cargo.clone(), scratch: Some(scratch), ..opts() };
            let r = analyze(&detailed(&f.root), &f.repo, &options).unwrap();
            let (source_id, discovery) = r["source_discovery"].as_object().unwrap().iter().next().unwrap();
            assert_eq!(serde_json::from_str::<Value>(source_id).unwrap(),
                json!({"body": "body-rust", "features": ["feature"], "default_features": false, "force_staticlib": true}));
            let command: Vec<&str> = discovery["provenance"]["resolution"]["command"].as_array().unwrap()
                .iter().map(|v| v.as_str().unwrap()).collect();
            assert_eq!(command[0], cargo);
            assert_eq!(command[command.iter().position(|a| *a == "--features").unwrap() + 1], "feature");
            assert!(command.contains(&"--no-default-features"));
            assert_eq!(r["source_eligible_archive_only_model"]["snapshot_inodes"], 1);
            assert_eq!(discovery["action_key"], Value::Null);
            let missing: BTreeSet<&str> = discovery["missing_context"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            assert_eq!(missing, BTreeSet::from(["target", "effective_flags", "effective_config", "toolchain", "environment", "execution_policy"]));
        }
    }
}
