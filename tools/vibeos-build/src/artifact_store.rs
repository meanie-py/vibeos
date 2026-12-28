//! Trusted local immutable body store. Lock order: consumer -> action -> GC.
//! GC never waits for an action lock. Stable lock files are never removed.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use crate::artifact_ref_owners::{lane_id, name_id, Lane, Name, Owners};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::CString,
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    os::{
        fd::AsRawFd,
        unix::{
            ffi::OsStrExt,
            fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
        },
    },
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
/// `std::fs` whose errors name the operation and the path. "No such file or directory" alone did
/// not say which of a store's 200,000 files was meant (2026-12-27).
mod fs {
    pub use std::fs::*;
    use std::{fs, io::Result, path::Path};

    /// The error keeps its kind; its OS code is in the text only.
    pub fn at<T>(what: &str, p: &Path, r: Result<T>) -> Result<T> {
        r.map_err(|e| std::io::Error::new(e.kind(), format!("{what} {}: {e}", p.display())))
    }
    macro_rules! named {
        ($($name:ident -> $out:ty;)*) => {$(
            pub fn $name(p: impl AsRef<Path>) -> Result<$out> {
                at(stringify!($name), p.as_ref(), fs::$name(p.as_ref()))
            }
        )*};
    }
    named! {
        create_dir -> ();
        metadata -> Metadata;
        read -> Vec<u8>;
        read_dir -> ReadDir;
        read_to_string -> String;
        remove_dir_all -> ();
        remove_file -> ();
        symlink_metadata -> Metadata;
    }
    pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
        let to = to.as_ref();
        at(&format!("rename to {} from", to.display()), from.as_ref(), fs::rename(&from, to))
    }
    pub fn set_permissions(p: impl AsRef<Path>, to: Permissions) -> Result<()> {
        at("set_permissions", p.as_ref(), fs::set_permissions(p.as_ref(), to))
    }
}
pub const SCHEMA: &str = "vibeos-artifact-store-v1";
/// How long a blob's recorded hash is trusted before the blob is hashed again (verify_blob).
const VERIFIED_TTL_SECONDS: f64 = 7.0 * 86400.0;
/// A blob changed this recently is hashed but not recorded (verify_blob).
const VERIFIED_RACY_SECONDS: f64 = 2.0;
#[derive(Debug, Clone, Serialize)]
pub struct StoreError {
    pub kind: String,
    pub message: String,
}
impl StoreError {
    pub fn new(kind: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            message: message.into(),
        }
    }
}
impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for StoreError {}
impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        Self::new("StoreError", e.to_string())
    }
}
impl From<serde_json::Error> for StoreError {
    fn from(e: serde_json::Error) -> Self {
        Self::new("StoreError", e.to_string())
    }
}
pub type StoreResult<T> = std::result::Result<T, StoreError>;
fn error(message: impl Into<String>) -> StoreError {
    StoreError::new("StoreError", message)
}
fn corrupt(message: impl Into<String>) -> StoreError {
    StoreError::new("CorruptStore", message)
}
fn session_error(message: impl Into<String>) -> StoreError {
    StoreError::new("SessionError", message)
}
fn conflict(message: impl Into<String>) -> StoreError {
    StoreError::new("ActionConflict", message)
}
pub fn canonical(v: &Value) -> StoreResult<Vec<u8>> {
    crate::json::canonical(v)
        .map(|s| s.into_bytes())
        .map_err(|e| error(e.message))
}
pub fn action_key(v: &Value) -> StoreResult<String> {
    if !v.is_object() {
        return Err(error("action descriptor must be a JSON object"));
    }
    Ok(hash(&canonical(v)?))
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn key(value: &str) -> StoreResult<&str> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(error(format!("invalid SHA-256 identity: {value:?}")));
    }
    Ok(value)
}
pub fn name(value: &str) -> StoreResult<&str> {
    let p = Path::new(value);
    let normalized = p
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    if value.is_empty()
        || p.is_absolute()
        || p.components().any(|c| matches!(c, Component::ParentDir))
        || normalized != value
        || value == "."
    {
        return Err(error(format!("invalid output name: {value:?}")));
    }
    Ok(value)
}
fn now_ns() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
fn now() -> f64 {
    now_ns() as f64 / 1_000_000_000.0
}
fn random_hex(bytes: usize) -> StoreResult<String> {
    let mut b = vec![0; bytes];
    File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(b.iter().map(|b| format!("{b:02x}")).collect())
}
pub fn start_identity(pid: u32) -> Option<Value> {
    crate::artifact_lifetime::start_identity(pid)
}
pub fn owner() -> StoreResult<Value> {
    let pid = std::process::id();
    Ok(
        json!({"pid":pid,"start_identity":start_identity(pid).ok_or_else(||error("Linux process start identity unavailable"))?}),
    )
}
fn fields(v: &Value, names: &[&str]) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == names.len() && names.iter().all(|n| m.contains_key(*n)))
}
pub fn owner_alive(v: &Value) -> StoreResult<bool> {
    if !fields(v, &["pid", "start_identity"]) {
        return Err(corrupt("invalid process owner identity"));
    }
    let identity = &v["start_identity"];
    let pid = v["pid"]
        .as_u64()
        .filter(|p| *p > 0 && *p <= u32::MAX as u64);
    if pid.is_none()
        || !fields(identity, &["boot_id", "start_ticks"])
        || identity
            .as_object()
            .is_none_or(|m| m.values().any(|v| v.as_str().is_none_or(|s| s.is_empty())))
    {
        return Err(corrupt("invalid process start identity"));
    }
    Ok(start_identity(pid.unwrap() as u32).as_ref() == Some(identity))
}
pub fn exists(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok()
}
/// Every disk sync of this file passes here: one takes ~20 ms on the build disk, and while
/// `gc.lock` is held every other lane's store requests wait for it (`syncs_under_lock`).
fn synced() {
    #[cfg(test)]
    GC_HELD.with(|held| {
        if held.get() > 0 {
            SYNCS_UNDER_LOCK.with(|n| n.set(n.get() + 1));
        }
    });
}
#[cfg(test)]
thread_local! {
    static BEFORE_BODY_COMPARE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    static AFTER_BODY_COMPARE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    static BEFORE_COMPARE_LOCK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    static BEFORE_INDEX_LOCK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    /// Runs once in `gc`, between listing the stages and the first look at one.
    static AFTER_STAGE_LIST: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    /// Runs once in `gc`, between the first look at a stage and asking for its action's lock.
    static BEFORE_STAGE_LOCK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    /// Runs once in `bind_all`, between the first read of the references and the lock.
    static BEFORE_BIND_LOCK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    static HELD_FOR: std::cell::RefCell<Vec<std::time::Duration>> = const { std::cell::RefCell::new(Vec::new()) };
    static HELD_SINCE: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
    /// How often this thread has taken `gc.lock`.
    static GC_HOLDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CRASH_AFTER_REF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static GC_HELD: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SYNCS_UNDER_LOCK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static EVENTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) };
}
/// Tests ask in which order things become durable: every folder sync and index rename.
fn noted(_what: &str, _p: &Path) {
    #[cfg(test)]
    EVENTS.with(|e| {
        let folder = if _what == "rename" { _p.parent().unwrap() } else { _p };
        e.borrow_mut().push(format!("{_what} {}", folder.file_name().unwrap().to_string_lossy()));
    });
}
pub fn fsync_dir(p: &Path) -> StoreResult<()> {
    noted("sync", p);
    let file = fs::at("open", p, OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(p))?;
    synced();
    fs::at("sync", p, file.sync_all())?;
    Ok(())
}
pub fn mkdir(p: &Path) -> StoreResult<()> {
    let mut missing = vec![];
    let mut current = p;
    while !exists(current) {
        missing.push(current.to_owned());
        current = current
            .parent()
            .ok_or_else(|| corrupt("directory has no existing ancestor"))?;
    }
    if !fs::symlink_metadata(current)?.is_dir() {
        return Err(corrupt(format!(
            "store directory ancestor is not a real directory: {}",
            current.display()
        )));
    }
    for directory in missing.iter().rev() {
        match fs::create_dir(directory) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
        if !fs::symlink_metadata(directory)?.is_dir() {
            return Err(corrupt(format!(
                "store directory is not a real directory: {}",
                directory.display()
            )));
        }
        fsync_dir(directory)?;
        fsync_dir(directory.parent().unwrap())?;
    }
    if !fs::symlink_metadata(p)?.is_dir() {
        return Err(corrupt(format!(
            "store directory is not a real directory: {}",
            p.display()
        )));
    }
    Ok(())
}
pub fn open_regular(p: &Path) -> StoreResult<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(p)
        .map_err(|e| {
            corrupt(format!(
                "cannot open regular store file {}: {e}",
                p.display()
            ))
        })?;
    if !file.metadata()?.is_file() {
        return Err(corrupt(format!("not a regular file: {}", p.display())));
    }
    Ok(file)
}
fn stamp(m: &fs::Metadata) -> [i128; 5] {
    crate::artifact_fs::stamp(m)
}
pub fn read(p: &Path) -> StoreResult<Vec<u8>> {
    let mut f = open_regular(p)?;
    let before = stamp(&f.metadata()?);
    let mut b = vec![];
    fs::at("read", p, f.read_to_end(&mut b))?;
    if before != stamp(&f.metadata()?) {
        return Err(corrupt(format!(
            "file changed during read: {}",
            p.display()
        )));
    }
    Ok(b)
}
pub fn read_json(p: &Path) -> StoreResult<Value> {
    let raw = read(p)?;
    let v: Value = serde_json::from_slice(&raw)
        .map_err(|e| corrupt(format!("invalid JSON at {}: {e}", p.display())))?;
    if !v.is_object() || canonical(&v)? != raw {
        return Err(corrupt(format!(
            "invalid JSON at {}: noncanonical JSON object",
            p.display()
        )));
    }
    Ok(v)
}
#[cfg(test)]
thread_local! {
    /// Runs once between `lane_refs`' two passes: what other builds and GC do meanwhile.
    #[allow(clippy::type_complexity)]
    static BEFORE_REF_LOCK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
thread_local! {static VERIFIED_RACY_OVERRIDE:std::cell::Cell<Option<f64>>=const{std::cell::Cell::new(None)};}
#[cfg(test)]
thread_local! {static DIGEST_OVERRIDE:std::cell::RefCell<Option<(String,u64)>>=const{std::cell::RefCell::new(None)};static DIGEST_READS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};static FAIL_ACTION_WRITE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};static CRASH_AFTER_BLOB:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub fn digest_file(p: &Path) -> StoreResult<(String, u64)> {
    #[cfg(test)]
    {
        DIGEST_READS.with(|n| n.set(n.get() + 1));
        if let Some(v) = DIGEST_OVERRIDE.with(|v| v.borrow().clone()) {
            return Ok(v);
        }
    }
    let mut f = open_regular(p)?;
    let before = stamp(&f.metadata()?);
    let mut digest = Sha256::new();
    let mut size = 0;
    let mut b = vec![0; 1024 * 1024];
    loop {
        let n = fs::at("read", p, f.read(&mut b))?;
        if n == 0 {
            break;
        }
        digest.update(&b[..n]);
        size += n as u64;
    }
    if before != stamp(&f.metadata()?) {
        return Err(corrupt(format!(
            "file changed during hashing: {}",
            p.display()
        )));
    }
    Ok((format!("{:x}", digest.finalize()), size))
}
fn stamp_text(m: &fs::Metadata) -> String {
    stamp(m)
        .iter()
        .map(i128::to_string)
        .collect::<Vec<_>>()
        .join(":")
}
/// Whether a stamp is old enough to record (verify_blob): its ctime is over
/// VERIFIED_RACY_SECONDS old.
fn settled(m: &fs::Metadata) -> bool {
    older(m, racy_seconds())
}
/// VERIFIED_RACY_SECONDS, or what this thread's test set: ask before handing work to others.
fn racy_seconds() -> f64 {
    #[cfg(test)]
    if let Some(racy) = VERIFIED_RACY_OVERRIDE.with(|v| v.get()) {
        return racy;
    }
    VERIFIED_RACY_SECONDS
}
fn older(m: &fs::Metadata, racy: f64) -> bool {
    now() - (m.ctime() as f64 + m.ctime_nsec() as f64 / 1_000_000_000.0) > racy
}
/// Write a verified record. A cache: a lost or torn record only costs the next reader a
/// re-verification, so no fsync, and an unreadable one reads as absent.
fn write_record(record: &Path, r: &Value) -> StoreResult<()> {
    mkdir(record.parent().unwrap())?;
    let name = record.file_name().unwrap().to_string_lossy();
    let temporary = record.with_file_name(format!(".{name}.{}", random_hex(8)?));
    let mut f = fs::at("open", &temporary, OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o444)
        .custom_flags(libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(&temporary))?;
    fs::at("write", &temporary, f.write_all(&canonical(r)?))?;
    drop(f);
    fs::rename(&temporary, record)?;
    Ok(())
}
pub fn same_bytes(first: &Path, second: &Path) -> StoreResult<bool> {
    let mut a = open_regular(first)?;
    let mut b = open_regular(second)?;
    let mut x = vec![0; 1024 * 1024];
    let mut y = vec![0; 1024 * 1024];
    loop {
        let an = fs::at("read", first, a.read(&mut x))?;
        let bn = fs::at("read", second, b.read(&mut y))?;
        if x[..an] != y[..bn] {
            return Ok(false);
        }
        if an == 0 {
            return Ok(true);
        }
    }
}
pub fn rename_noreplace(src: &Path, dst: &Path) -> StoreResult<bool> {
    let renamed = rename_noreplace_unsynced(src, dst)?;
    if renamed {
        fsync_dir(dst.parent().unwrap())?;
        if src.parent() != dst.parent() {
            fsync_dir(src.parent().unwrap())?;
        }
    }
    Ok(renamed)
}
fn rename_noreplace_unsynced(src: &Path, dst: &Path) -> StoreResult<bool> {
    let a = CString::new(src.as_os_str().as_bytes()).map_err(|_| error("NUL in store path"))?;
    let b = CString::new(dst.as_os_str().as_bytes()).map_err(|_| error("NUL in store path"))?;
    let rc = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc == 0 {
        return Ok(true);
    }
    let e = std::io::Error::last_os_error();
    if e.raw_os_error() == Some(libc::EEXIST) {
        return Ok(false);
    }
    Err(error(format!("rename to {} from {}: {e}", dst.display(), src.display())))
}
pub fn write_new(p: &Path, payload: &[u8]) -> StoreResult<()> {
    #[cfg(test)]
    if FAIL_ACTION_WRITE.with(|v| v.get()) && p.file_name().is_some_and(|n| n == "action.json") {
        return Err(std::io::Error::from_raw_os_error(libc::ENOSPC).into());
    }
    let mut f = fs::at("open", p, OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(p))?;
    fs::at("write", p, f.write_all(payload))?;
    synced();
    fs::at("sync", p, f.sync_all())?;
    fs::set_permissions(p, fs::Permissions::from_mode(0o444))?;
    Ok(())
}
pub fn remove_private_tree(p: &Path) -> StoreResult<()> {
    let m = fs::symlink_metadata(p)?;
    if !m.is_dir() {
        return Err(corrupt(format!(
            "scratch root is not a real directory: {}",
            p.display()
        )));
    }
    fn chmod_dirs(p: &Path) -> StoreResult<()> {
        let m = fs::symlink_metadata(p)?;
        if !m.is_dir() {
            return Ok(());
        }
        fs::set_permissions(p, fs::Permissions::from_mode(m.mode() | 0o700))?;
        for e in fs::read_dir(p)? {
            let e = e?;
            if e.file_type()?.is_dir() {
                chmod_dirs(&e.path())?;
            }
        }
        Ok(())
    }
    chmod_dirs(p)?;
    fs::remove_dir_all(p)?;
    Ok(())
}
pub fn replace_json(p: &Path, v: &Value) -> StoreResult<()> {
    let temporary = beside(p)?;
    write_new(&temporary, &canonical(v)?)?;
    fs::rename(&temporary, p)?;
    fsync_dir(p.parent().unwrap())
}
/// A new version of the JSON file `path`, on disk under another name. Writing it is the slow part,
/// so it happens before `gc.lock` is taken; `commit` only renames. The caller syncs the folder
/// after the lock.
struct Prepared {
    temporary: PathBuf,
    path: PathBuf,
}
impl Prepared {
    fn new(path: &Path, v: &Value) -> StoreResult<Self> {
        let temporary = beside(path)?;
        write_new(&temporary, &canonical(v)?)?;
        Ok(Self { temporary, path: path.to_owned() })
    }
    fn commit(self) -> StoreResult<()> {
        noted("rename", &self.path);
        Ok(fs::rename(&self.temporary, &self.path)?)
    }
}
impl Drop for Prepared {
    /// Not committed: it was not needed. After `commit` the name is gone.
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.temporary);
    }
}
fn beside(p: &Path) -> StoreResult<PathBuf> {
    Ok(p.with_file_name(format!(".{}.{}", p.file_name().unwrap().to_string_lossy(), random_hex(16)?)))
}
/// Replace a supervisor lease, without a disk sync. It only counts while the process that owns it
/// lives, so it need not outlive a power loss; what one leaves may be torn, and `gc` sets that
/// aside (`torn_lease`).
fn replace_lease(p: &Path, v: &Value) -> StoreResult<()> {
    let temporary = beside(p)?;
    let mut f = fs::at("open", &temporary, OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o444)
        .custom_flags(libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(&temporary))?;
    fs::at("write", &temporary, f.write_all(&canonical(v)?))?;
    drop(f);
    Ok(fs::rename(&temporary, p)?)
}
/// When this machine started, in seconds since the epoch.
fn booted() -> StoreResult<f64> {
    fs::read_to_string("/proc/stat")?
        .lines()
        .find_map(|l| l.strip_prefix("btime ")?.trim().parse().ok())
        .ok_or_else(|| error("no btime in /proc/stat"))
}
/// `gc.lock`, held.
#[derive(Debug)]
pub struct GcLock {
    _file: FileLock,
}
impl GcLock {
    fn acquire(p: &Path) -> StoreResult<Self> {
        let asked = std::time::Instant::now();
        let file = match FileLock::acquire(p, true)? {
            Some(file) => file,
            None => FileLock::acquire(p, false)?.unwrap(),
        };
        note_wait(asked.elapsed());
        #[cfg(test)]
        {
            GC_HELD.with(|n| n.set(n.get() + 1));
            GC_HOLDS.with(|n| n.set(n.get() + 1));
            HELD_SINCE.with(|h| h.set(Some(std::time::Instant::now())));
        }
        Ok(Self { _file: file })
    }
}
#[cfg(test)]
impl Drop for GcLock {
    fn drop(&mut self) {
        GC_HELD.with(|n| n.set(n.get() - 1));
        if let Some(since) = HELD_SINCE.with(|h| h.take()) {
            HELD_FOR.with(|h| h.borrow_mut().push(since.elapsed()));
        }
    }
}
/// Add a wait for `gc.lock` to the run it happened in, for the build's summary: 40 processes
/// queued there with most CPU slots free, and nothing showed it (2026-12-25). One short append,
/// so lines of several processes do not mix. Losing one loses a number, never a build.
fn note_wait(waited: std::time::Duration) {
    if waited.as_millis() == 0 {
        return;
    }
    let Some(run) = std::env::var_os("VIBEOS_JOB_RUN").filter(|r| !r.is_empty()) else {
        return;
    };
    let file = OpenOptions::new().create(true).append(true).open(Path::new(&run).join(WAITS));
    if let Ok(mut f) = file {
        let _ = f.write_all(format!("{}\n", waited.as_millis()).as_bytes());
    }
}
/// Milliseconds waited for `gc.lock`, a line each, in the run folder.
pub const WAITS: &str = "store-lock-waits";
#[derive(Debug)]
pub struct FileLock {
    file: File,
}
impl FileLock {
    pub fn acquire(p: &Path, nonblocking: bool) -> StoreResult<Option<Self>> {
        let f = fs::at("open", p, OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_CLOEXEC | libc::O_NOFOLLOW)
            .open(p))?;
        if !f.metadata()?.is_file() {
            return Err(corrupt(format!("lock is not regular: {}", p.display())));
        }
        let rc = unsafe {
            libc::flock(
                f.as_raw_fd(),
                libc::LOCK_EX | if nonblocking { libc::LOCK_NB } else { 0 },
            )
        };
        if rc < 0 {
            let e = std::io::Error::last_os_error();
            if nonblocking && e.kind() == std::io::ErrorKind::WouldBlock {
                return Ok(None);
            }
            return Err(fs::at::<()>("lock", p, Err(e)).unwrap_err().into());
        }
        Ok(Some(Self { file: f }))
    }
}
fn held(p: &Path) -> StoreResult<bool> {
    if !exists(p) {
        return Ok(false);
    }
    Ok(FileLock::acquire(p, true)?.is_none())
}
fn clone_or_copy_with<F>(incoming: &mut File, outgoing: &mut File, mut copy: F) -> StoreResult<()>
where
    F: FnMut(i32, i32) -> std::io::Result<usize>,
{
    loop {
        match copy(incoming.as_raw_fd(), outgoing.as_raw_fd()) {
            Ok(0) => return Ok(()),
            Ok(_) => {}
            Err(e) if e.raw_os_error() == Some(libc::EINTR) => continue,
            Err(e)
                if [libc::EXDEV, libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP]
                    .contains(&e.raw_os_error().unwrap_or(0)) =>
            {
                break
            }
            Err(e) => return Err(e.into()),
        }
    }
    incoming.seek(SeekFrom::Start(0))?;
    outgoing.seek(SeekFrom::Start(0))?;
    outgoing.set_len(0)?;
    std::io::copy(incoming, outgoing)?;
    Ok(())
}
pub fn clone_or_copy(incoming: &mut File, outgoing: &mut File) -> StoreResult<()> {
    clone_or_copy_with(incoming, outgoing, |src, dst| {
        let rc = unsafe {
            libc::copy_file_range(
                src,
                std::ptr::null_mut(),
                dst,
                std::ptr::null_mut(),
                1 << 30,
                0,
            )
        };
        if rc < 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(rc as usize)
        }
    })
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Output {
    pub path: PathBuf,
    #[serde(default = "archive_role")]
    pub role: String,
}
fn archive_role() -> String {
    "archive".into()
}
impl Output {
    pub fn archive(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            role: archive_role(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildResult {
    pub outputs: BTreeMap<String, Output>,
    #[serde(default = "empty_object")]
    pub provenance: Value,
    #[serde(default)]
    pub dependency_actions: Vec<String>,
    #[serde(default)]
    pub input_inventory: Value,
}
fn empty_object() -> Value {
    json!({})
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Handle {
    pub action_key: String,
    pub manifest: Value,
    pub outputs: BTreeMap<String, PathBuf>,
    pub hit: bool,
    pub verified_rebuild: bool,
    pub session_verified: bool,
}
impl Handle {
    pub fn blob_path(&self) -> StoreResult<PathBuf> {
        let archives: Vec<_> = array(&self.manifest["outputs"], "outputs")?
            .iter()
            .filter(|v| v["role"] == "archive")
            .collect();
        if archives.len() != 1 {
            return Err(error("handle does not have exactly one archive output"));
        }
        self.outputs
            .get(text(&archives[0]["name"], "output name")?)
            .cloned()
            .ok_or_else(|| corrupt("archive path missing"))
    }
}
#[derive(Clone, Debug)]
pub struct Store {
    pub root: PathBuf,
    pub base: PathBuf,
}
#[derive(Debug)]
pub struct Session {
    pub store: Store,
    pub owner: Value,
    pub owned: bool,
    pub identifier: String,
    pub token: String,
    pub closed: bool,
    lock: Option<FileLock>,
    creator_pid: u32,
}
impl Session {
    /// Release a disconnected supervisor's OS lease but retain its durable evidence.
    pub fn abandon(&mut self) {
        self.lock.take();
        self.closed = true;
        self.owned = false;
    }
    pub fn close(&mut self) -> StoreResult<()> {
        if self.owned && self.lock.is_some() {
            if self.creator_pid != std::process::id() {
                return Err(session_error("fork child cannot close supervisor session"));
            }
            let _gc = self.store.gc_lock()?;
            // Not synced: one that a power loss brings back has a dead owner.
            unlink_missing(&self.store.lease_path(&self.identifier)?)?;
            self.lock.take();
        }
        self.closed = true;
        Ok(())
    }
    pub fn pin(&self, key: &str) -> StoreResult<Handle> {
        self.store.lookup(key, self)
    }
    pub fn bind(&self, lane: &str, consumer: &str, key: &str) -> StoreResult<PathBuf> {
        self.store.bind(lane, consumer, key, self)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.creator_pid == std::process::id() {
            let _ = self.close();
        }
    }
}
#[derive(Debug)]
pub struct ConsumerGuard {
    pub store: Store,
    pub lane: String,
    pub consumer: String,
    owner: u32,
    lock: Option<FileLock>,
}
impl ConsumerGuard {
    pub fn close(&mut self) {
        self.lock.take();
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct BuildOptions {
    pub verify: bool,
    pub verify_once_per_session: bool,
    pub require_verified: bool,
}
#[derive(Debug)]
pub struct BuildTransaction {
    pub key: String,
    pub stage: PathBuf,
    pub scratch: PathBuf,
    descriptor: Value,
    original: Option<Value>,
    verify: bool,
    repair: bool,
    _action: FileLock,
}
#[derive(Debug)]
pub enum BeginBuild {
    Hit(Handle),
    Build(BuildTransaction),
}
fn text<'a>(v: &'a Value, label: &str) -> StoreResult<&'a str> {
    v.as_str()
        .ok_or_else(|| corrupt(format!("invalid {label}")))
}
fn array<'a>(v: &'a Value, label: &str) -> StoreResult<&'a Vec<Value>> {
    v.as_array()
        .ok_or_else(|| corrupt(format!("invalid {label}")))
}
fn sorted_json(directory: &Path) -> StoreResult<Vec<PathBuf>> {
    let mut v = fs::read_dir(directory)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    v.retain(|p| p.extension().is_some_and(|e| e == "json"));
    v.sort();
    Ok(v)
}
/// `read` for every path, in parallel and in path order: from a cold page cache one thread
/// took 18-21 s for ~50k references, 8-16 took ~1-2 s.
fn read_all<T: Send>(paths: &[PathBuf], read: impl Fn(&Path) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .clamp(1, 16);
    let chunk = paths.len().div_ceil(threads).max(1);
    let read = &read;
    std::thread::scope(|scope| {
        let workers: Vec<_> = paths
            .chunks(chunk)
            .map(|c| scope.spawn(move || c.iter().map(|p| read(p)).collect::<Vec<_>>()))
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().expect("reference reader panicked"))
            .collect()
    })
}
/// Every durable reference, read and validated, in path order, so the same store fails the
/// same way whichever thread got there first. Only GC needs them all; see `lane_refs`.
fn read_refs(store: &Store) -> StoreResult<Vec<(PathBuf, Value)>> {
    let paths = sorted_json(&store.base.join("refs"))?;
    let read = read_all(&paths, read_json);
    paths
        .into_iter()
        .zip(read)
        .map(|(p, r)| {
            let r = r?;
            store.validate_ref(&p, &r)?;
            Ok((p, r))
        })
        .collect()
}
/// A lane's references by path, each with the stamp it was read under (None: too recent to
/// tell a later change by).
type LaneRefs = BTreeMap<PathBuf, (Option<String>, Value)>;
/// Whether to read every reference and fail on one the owner list has under a wrong lane: in
/// the integrator's gate (warmth::GATE_TREE, spelled out to keep that file out of the store's
/// identity) or on request.
fn prove_owners() -> bool {
    std::env::var_os("VIBEOS_GATE_TREE").is_some()
        || std::env::var("VIBEOS_REF_OWNERS").as_deref() == Ok("check")
}
fn children(directory: &Path) -> StoreResult<Vec<PathBuf>> {
    let mut v = fs::read_dir(directory)?
        .map(|e| fs::at("read_dir", directory, e.map(|e| e.path())))
        .collect::<std::io::Result<Vec<_>>>()?;
    v.sort();
    Ok(v)
}
/// How often a body that is replaced under the comparison is compared again (`publish_outputs`).
const BODY_TRIES: usize = 8;
/// What a collection does with a stage.
enum StageState {
    Kept,
    Abandoned,
    /// Its build was killed before `producer.json` was whole.
    Torn,
}
/// The action whose build made this stage, if the name has exactly the form `stage` gives it.
fn stage_key(stage: &Path) -> Option<&str> {
    let (k, random) = stage.file_name()?.to_str()?.rsplit_once('-')?;
    let hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    (random.len() == 32 && random.bytes().all(hex)).then_some(())?;
    key(k).ok()
}
/// What was found, or None if it is gone. A build that is done removes its stage and its
/// temporary files without `gc.lock`, so one that was listed under it may be gone at the look.
fn unless_gone<T>(found: std::io::Result<T>) -> StoreResult<Option<T>> {
    match found {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
fn unlink_missing(p: &Path) -> StoreResult<()> {
    match fs::remove_file(p) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
impl Store {
    pub fn new(root: &Path) -> StoreResult<Self> {
        if !root.is_absolute() {
            return Err(error("store root must be explicitly absolute"));
        }
        let store = Self {
            root: root.to_owned(),
            base: root.join("v1"),
        };
        for p in [root.to_owned(), store.base.clone()] {
            mkdir(&p)?;
        }
        for n in [
            "blobs",
            "blobs/sha256",
            "actions",
            "locks",
            "staging",
            "leases",
            "refs",
            "quarantine",
            "verified",
        ] {
            mkdir(&store.base.join(n))?;
        }
        Ok(store)
    }
    pub fn manifest_path(&self, k: &str) -> StoreResult<PathBuf> {
        self.action_path(k)
    }
    pub fn action_path(&self, k: &str) -> StoreResult<PathBuf> {
        Ok(self.base.join("actions").join(format!("{}.json", key(k)?)))
    }
    pub fn action_lock(&self, k: &str) -> StoreResult<PathBuf> {
        Ok(self.base.join("locks").join(format!("{}.lock", key(k)?)))
    }
    pub fn blob(&self, k: &str) -> StoreResult<PathBuf> {
        key(k)?;
        Ok(self.base.join("blobs/sha256").join(&k[..2]).join(k))
    }
    fn verified_path(&self, k: &str) -> StoreResult<PathBuf> {
        key(k)?;
        Ok(self
            .base
            .join("verified")
            .join(&k[..2])
            .join(format!("{k}.json")))
    }
    /// Check a blob against its manifest digest. Every build's preflight verifies every blob
    /// its lane references, and hashing them all (about 7 G and 1,300 blobs per lane) cost
    /// 13-53 s a build, under the exclusive GC lock, so every other lane's store requests
    /// queued behind it. A blob is immutable once published, so a hash is recorded with the
    /// blob's stat stamp (dev, inode, size, mtime, ctime) and trusted while that stamp holds,
    /// for at most VERIFIED_TTL_SECONDS; then it is hashed again. Any write, chmod, link or
    /// replacement changes the ctime, which userspace cannot set. Records are shared by every
    /// lane, like the blobs. A stamp is recorded only once its ctime is older than
    /// VERIFIED_RACY_SECONDS: timestamps are coarse, and a same-size rewrite inside the tick
    /// the stamp was taken in would otherwise keep the stamp (git's "racily clean" case).
    fn verify_blob(&self, blob: &Path, d: &str, bytes: u64) -> StoreResult<()> {
        let record = self.verified_path(d)?;
        // A missing or irregular blob falls through to digest_file, whose CorruptStore
        // the callers handle.
        let Ok(before) = fs::symlink_metadata(blob) else {
            digest_file(blob)?;
            return Err(corrupt(format!("blob vanished: {}", blob.display())));
        };
        if before.is_file() {
            if let Ok(r) = read_json(&record) {
                if r["schema"] == SCHEMA
                    && r["sha256"] == d
                    && r["bytes"] == bytes
                    && r["stamp"] == stamp_text(&before)
                    && r["verified_s"]
                        .as_f64()
                        .is_some_and(|t| now() - t < VERIFIED_TTL_SECONDS && t <= now())
                {
                    return Ok(());
                }
            }
        }
        if digest_file(blob)? != (d.to_owned(), bytes) {
            return Err(corrupt(format!(
                "blob digest/size mismatch: {}",
                blob.display()
            )));
        }
        let after = fs::symlink_metadata(blob)?;
        if stamp(&after) == stamp(&before) && settled(&after) {
            let r = json!({"schema":SCHEMA,"sha256":d,"bytes":bytes,"stamp":stamp_text(&after),"verified_s":now()});
            write_record(&record, &r)?;
        }
        Ok(())
    }
    pub fn lease_path(&self, id: &str) -> StoreResult<PathBuf> {
        if id.len() != 32
            || !id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(session_error("invalid supervisor session id"));
        }
        Ok(self.base.join("leases").join(format!("{id}.json")))
    }
    pub fn lease_lock(&self, id: &str) -> StoreResult<PathBuf> {
        self.lease_path(id)?;
        Ok(self.base.join("locks").join(format!("lease-{id}.lock")))
    }
    pub fn conflict_path(&self, k: &str) -> StoreResult<PathBuf> {
        Ok(self
            .base
            .join("quarantine")
            .join(key(k)?)
            .join("conflict.json"))
    }
    /// The one lock between consumers and `gc`, for the whole fleet. Hold it for reads, checks and
    /// renames only: no disk sync (`synced`).
    pub fn gc_lock(&self) -> StoreResult<GcLock> {
        GcLock::acquire(&self.base.join("locks/gc.lock"))
    }
    pub fn session(&self) -> StoreResult<Session> {
        self.session_with_owner(owner()?)
    }
    pub fn session_with_owner(&self, identity: Value) -> StoreResult<Session> {
        if !owner_alive(&identity)? {
            return Err(session_error("supervisor owner is dead/reused"));
        }
        let identifier = random_hex(16)?;
        let token = format!("{identifier}:{}", random_hex(32)?);
        let lock = FileLock::acquire(&self.lease_lock(&identifier)?, false)?.unwrap();
        let session = Session {
            store: self.clone(),
            owner: identity,
            owned: true,
            identifier,
            token,
            closed: false,
            lock: Some(lock),
            creator_pid: std::process::id(),
        };
        {
            let _gc = self.gc_lock()?;
            replace_lease(
                &self.lease_path(&session.identifier)?,
                &json!({"schema":SCHEMA,"id":session.identifier,"owner":session.owner,"capability_sha256":hash(session.token.as_bytes()),"actions":[],"forced_actions":{}}),
            )?;
        }
        Ok(session)
    }
    pub fn attach_session(&self, token: &str) -> StoreResult<Session> {
        let Some((id, _)) = token.split_once(':') else {
            return Err(session_error("invalid session capability"));
        };
        let s = Session {
            store: self.clone(),
            owner: owner()?,
            owned: false,
            identifier: id.to_owned(),
            token: token.to_owned(),
            closed: false,
            lock: None,
            creator_pid: std::process::id(),
        };
        {
            let _gc = self.gc_lock()?;
            self.session_record(&s)?;
        }
        Ok(s)
    }
    pub fn lock_held(&self, path: &Path) -> StoreResult<bool> {
        held(path)
    }
    fn validate_lease(&self, record: &Value) -> StoreResult<()> {
        if !fields(
            record,
            &[
                "schema",
                "id",
                "owner",
                "capability_sha256",
                "actions",
                "forced_actions",
            ],
        ) || record["schema"] != SCHEMA
        {
            return Err(corrupt("invalid supervisor lease fields/schema"));
        }
        self.lease_path(text(&record["id"], "supervisor id")?)?;
        owner_alive(&record["owner"])?;
        key(text(&record["capability_sha256"], "capability hash")?)?;
        let actions = array(&record["actions"], "supervisor pin inventory")?;
        let names = actions
            .iter()
            .map(|a| text(a, "supervisor pin inventory"))
            .collect::<StoreResult<Vec<_>>>()?;
        if names.windows(2).any(|w| w[0] >= w[1]) {
            return Err(corrupt("noncanonical supervisor pin inventory"));
        }
        for a in &names {
            key(a)?;
        }
        let forced = record["forced_actions"]
            .as_object()
            .ok_or_else(|| corrupt("invalid supervisor forced-build inventory"))?;
        if forced.iter().any(|(k, v)| {
            names.binary_search(&k.as_str()).is_err()
                || !matches!(v.as_str(), Some("built" | "verified"))
        }) {
            return Err(corrupt("invalid supervisor forced-build inventory"));
        }
        Ok(())
    }
    pub fn session_record(&self, s: &Session) -> StoreResult<Value> {
        if s.store.root != self.root || s.closed {
            return Err(session_error("closed session or wrong store"));
        }
        let record = read_json(&self.lease_path(&s.identifier)?).map_err(|e| {
            if e.kind == "CorruptStore" {
                session_error("supervisor session no longer exists")
            } else {
                e
            }
        })?;
        self.validate_lease(&record)?;
        if record["id"] != s.identifier {
            return Err(session_error("invalid supervisor lease identity"));
        }
        if record["capability_sha256"] != hash(s.token.as_bytes()) {
            return Err(session_error("supervisor capability mismatch"));
        }
        if !owner_alive(&record["owner"])? || !held(&self.lease_lock(&s.identifier)?)? {
            return Err(session_error(
                "supervisor owner is dead/reused or its OS lease lock is not held",
            ));
        }
        if s.owned && s.creator_pid != std::process::id() {
            return Err(session_error(
                "fork child must attach to supervisor capability",
            ));
        }
        Ok(record)
    }
    fn pin_locked(&self, s: &Session, k: &str) -> StoreResult<()> {
        self.pin_all_locked(s, [k])
    }
    /// Pin several actions in one lease rewrite. Each rewrite re-reads the whole pin list (and
    /// synced the lease and its directory then), so pinning a lane's ~1,330 restored actions one by
    /// one was quadratic and cost ~30 s of every build's preflight.
    fn pin_all_locked<'k>(
        &self,
        s: &Session,
        keys: impl IntoIterator<Item = &'k str>,
    ) -> StoreResult<()> {
        let mut record = self.session_record(s)?;
        // session_record validates the canonical sorted inventory even on a hit.
        // Both lookup and bind pin the action under the fleet-wide GC lock.
        // Only a new pin rewrites the lease.
        let pins = array(&record["actions"], "pins")?;
        let mut added = BTreeSet::new();
        for k in keys {
            let k = key(k)?;
            if pins.binary_search_by(|v| v.as_str().unwrap().cmp(k)).is_err() {
                added.insert(k);
            }
        }
        if added.is_empty() {
            return Ok(());
        }
        added.extend(pins.iter().map(|v| v.as_str().unwrap()));
        record["actions"] = json!(added);
        replace_lease(&self.lease_path(&s.identifier)?, &record)
    }
    fn mark_forced_locked(&self, s: &Session, k: &str, status: &str) -> StoreResult<()> {
        let mut record = self.session_record(s)?;
        record["forced_actions"][k] = json!(status);
        replace_lease(&self.lease_path(&s.identifier)?, &record)
    }
    fn quarantine_corruption_locked(&self, k: &str, err: &StoreError) -> StoreResult<()> {
        let folder = self
            .base
            .join("quarantine")
            .join(k)
            .join(format!("corruption-{}", random_hex(16)?));
        mkdir(&folder)?;
        let mut evidence = json!({"schema":SCHEMA,"action_key":k,"error":err.message,"observer":owner()?,"created_ns":now_ns(),"outputs":[]});
        let parsed = match read(&self.action_path(k)?) {
            Ok(raw) => {
                write_new(&folder.join("manifest.raw"), &raw)?;
                match serde_json::from_slice::<Value>(&raw) {
                    Ok(v) => v,
                    Err(e) => {
                        evidence["manifest_read_error"] = json!(e.to_string());
                        json!({})
                    }
                }
            }
            Err(e) => {
                evidence["manifest_read_error"] = json!(e.message);
                json!({})
            }
        };
        for output in parsed["outputs"].as_array().into_iter().flatten() {
            let Some(identity) = output["sha256"].as_str() else {
                continue;
            };
            if key(identity).is_err() {
                continue;
            }
            let blob = self.blob(identity)?;
            let mut observed =
                json!({"expected_sha256":identity,"path":blob,"exists":exists(&blob)});
            if exists(&blob) {
                match digest_file(&blob) {
                    Ok((digest, size)) => {
                        observed["observed_sha256"] = json!(digest);
                        observed["observed_bytes"] = json!(size);
                        if digest != identity || output["bytes"] != size {
                            let retained = folder.join(format!("{identity}.corrupt"));
                            if !exists(&retained) {
                                write_new(&retained, &read(&blob)?)?;
                            }
                            observed["retained_file"] =
                                json!(retained.file_name().unwrap().to_string_lossy());
                        }
                    }
                    Err(e) => observed["read_error"] = json!(e.message),
                }
            }
            evidence["outputs"].as_array_mut().unwrap().push(observed);
        }
        write_new(&folder.join("diagnostic.json"), &canonical(&evidence)?)?;
        fsync_dir(&folder)
    }
    fn manifest_locked(
        &self,
        k: &str,
        missing_ok: bool,
        allow_missing: bool,
        verify: bool,
    ) -> StoreResult<Option<Value>> {
        key(k)?;
        match self.read_manifest_locked(k, missing_ok, allow_missing, verify) {
            Err(e) if e.kind == "CorruptStore" => {
                if let Err(q) = self.quarantine_corruption_locked(k, &e) {
                    return Err(corrupt(format!(
                        "{}; corruption evidence failed: {}",
                        e.message, q.message
                    )));
                }
                Err(e)
            }
            v => v,
        }
    }
    fn read_manifest_locked(
        &self,
        k: &str,
        missing_ok: bool,
        allow_missing: bool,
        verify: bool,
    ) -> StoreResult<Option<Value>> {
        key(k)?;
        let cp = self.conflict_path(k)?;
        if exists(&cp) {
            return Err(conflict(format!(
                "action {k} is marked conflicting: {}",
                cp.display()
            )));
        }
        let path = self.action_path(k)?;
        if !exists(&path) {
            return if missing_ok {
                Ok(None)
            } else {
                Err(corrupt(format!(
                    "indexed/referenced action is missing: {k}"
                )))
            };
        }
        let manifest = read_json(&path)?;
        if !fields(
            &manifest,
            &[
                "schema",
                "action_key",
                "descriptor",
                "input_inventory",
                "configuration",
                "outputs",
                "dependency_actions",
                "publication",
            ],
        ) || !manifest["descriptor"].is_object()
        {
            return Err(corrupt(format!(
                "invalid manifest fields: {}",
                path.display()
            )));
        }
        if manifest["schema"] != SCHEMA
            || manifest["action_key"] != k
            || action_key(&manifest["descriptor"])? != k
        {
            return Err(corrupt(format!(
                "action identity/schema mismatch: {}",
                path.display()
            )));
        }
        let outputs = array(&manifest["outputs"], "output inventory")?;
        if outputs.is_empty() {
            return Err(corrupt(format!(
                "missing output inventory: {}",
                path.display()
            )));
        }
        let mut names = vec![];
        for output in outputs {
            let validate = || -> StoreResult<(String, String, u64)> {
                let n = name(text(&output["name"], "output name")?)?.to_owned();
                let d = key(text(&output["sha256"], "output digest")?)?.to_owned();
                if output["role"].as_str().is_none_or(|s| s.is_empty()) {
                    return Err(error("invalid role"));
                }
                let bytes = output["bytes"]
                    .as_u64()
                    .ok_or_else(|| error("invalid size"))?;
                Ok((n, d, bytes))
            };
            let (n, d, bytes) = validate()
                .map_err(|_| corrupt(format!("invalid output inventory: {}", path.display())))?;
            names.push(n);
            let blob = self.blob(&d)?;
            if !verify || (allow_missing && !exists(&blob)) {
                continue;
            }
            self.verify_blob(&blob, &d, bytes)?;
        }
        if names
            != names
                .iter()
                .cloned()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
        {
            return Err(corrupt(format!(
                "duplicate/unsorted output names: {}",
                path.display()
            )));
        }
        let deps = array(
            &manifest["dependency_actions"],
            "dependency action inventory",
        )?;
        let ds = deps
            .iter()
            .map(|v| text(v, "dependency action inventory"))
            .collect::<StoreResult<Vec<_>>>()?;
        if ds
            != ds
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
        {
            return Err(corrupt(format!(
                "invalid dependency action inventory: {}",
                path.display()
            )));
        }
        for d in ds {
            key(d)?;
        }
        Ok(Some(manifest))
    }
    pub fn inspect_manifest(&self, k: &str, s: Option<&Session>) -> StoreResult<Value> {
        let _gc = self.gc_lock()?;
        let m = self.manifest_locked(k, false, false, false)?.unwrap();
        if let Some(s) = s {
            self.pin_locked(s, k)?;
        }
        Ok(m)
    }
    fn verify_tree_locked(
        &self,
        k: &str,
        cache: &mut BTreeMap<String, Value>,
        visiting: &mut BTreeSet<String>,
    ) -> StoreResult<Value> {
        if visiting.contains(k) {
            return Err(corrupt(format!("cyclic dependency action references: {k}")));
        }
        if let Some(v) = cache.get(k) {
            return Ok(v.clone());
        }
        visiting.insert(k.to_owned());
        let m = self.manifest_locked(k, false, false, true)?.unwrap();
        for d in array(&m["dependency_actions"], "dependencies")? {
            self.verify_tree_locked(text(d, "dependency")?, cache, visiting)?;
        }
        visiting.remove(k);
        cache.insert(k.to_owned(), m.clone());
        Ok(m)
    }
    /// `verify_tree_locked` for `restore_refs`, which needs only each action's outputs and
    /// dependencies: it returns `{action_key, outputs, dependency_actions}` summaries. A
    /// manifest (~145 KB) that verified whole is recorded with its stat stamp, like a blob
    /// (`verify_blob`), and while the stamp holds its summary stands in for re-reading and
    /// re-validating it; the conflict marker and every output blob are still checked each
    /// time. Parsing and cloning a lane's 1,334 whole manifests was ~7 s of every preflight.
    fn verify_summary_tree_locked(
        &self,
        k: &str,
        cache: &mut BTreeMap<String, Value>,
        visiting: &mut BTreeSet<String>,
    ) -> StoreResult<Value> {
        if visiting.contains(k) {
            return Err(corrupt(format!("cyclic dependency action references: {k}")));
        }
        if let Some(v) = cache.get(k) {
            return Ok(v.clone());
        }
        visiting.insert(k.to_owned());
        let summary = self.verified_summary_locked(k)?;
        for d in array(&summary["dependency_actions"], "dependencies")? {
            self.verify_summary_tree_locked(text(d, "dependency")?, cache, visiting)?;
        }
        visiting.remove(k);
        cache.insert(k.to_owned(), summary.clone());
        Ok(summary)
    }
    fn verified_summary_locked(&self, k: &str) -> StoreResult<Value> {
        key(k)?;
        let record = self
            .base
            .join("verified/actions")
            .join(&k[..2])
            .join(format!("{k}.json"));
        let manifest = self.action_path(k)?;
        let conflict = exists(&self.conflict_path(k)?);
        let before = fs::symlink_metadata(&manifest).ok();
        if let (Some(before), false) = (&before, conflict) {
            if let Ok(r) = read_json(&record) {
                if r["schema"] == SCHEMA
                    && r["summary"]["action_key"] == k
                    && r["stamp"] == stamp_text(before)
                    && r["verified_s"]
                        .as_f64()
                        .is_some_and(|t| now() - t < VERIFIED_TTL_SECONDS && t <= now())
                {
                    let summary = r["summary"].clone();
                    for o in array(&summary["outputs"], "outputs")? {
                        let digest = text(&o["sha256"], "output digest")?;
                        let bytes = o["bytes"]
                            .as_u64()
                            .ok_or_else(|| corrupt("invalid recorded output size"))?;
                        self.verify_blob(&self.blob(digest)?, digest, bytes)?;
                    }
                    return Ok(summary);
                }
            }
        }
        let m = self.manifest_locked(k, false, false, true)?.unwrap();
        let summary = json!({"action_key":k,"outputs":m["outputs"],"dependency_actions":m["dependency_actions"]});
        let after = fs::symlink_metadata(&manifest)?;
        if before.is_some_and(|b| stamp(&b) == stamp(&after)) && settled(&after) {
            let r = json!({"schema":SCHEMA,"stamp":stamp_text(&after),"summary":summary,"verified_s":now()});
            write_record(&record, &r)?;
        }
        Ok(summary)
    }
    /// Everything below action `k`, whose own manifest `m` the caller has just read. By summary:
    /// reading 40 manifests of ~145 KB took 30-40 ms, with the whole fleet waiting for the lock.
    /// `k` stays on the active path, to find a cycle through a child.
    fn verify_dependencies_locked(&self, k: &str, m: &Value) -> StoreResult<()> {
        let (mut cache, mut visiting) = (BTreeMap::new(), BTreeSet::from([k.to_owned()]));
        for d in array(&m["dependency_actions"], "dependencies")? {
            self.verify_summary_tree_locked(text(d, "dependency")?, &mut cache, &mut visiting)?;
        }
        Ok(())
    }
    fn verify_tree(&self, k: &str) -> StoreResult<Value> {
        self.verify_tree_locked(k, &mut BTreeMap::new(), &mut BTreeSet::new())
    }
    fn handle(
        &self,
        m: Value,
        hit: bool,
        verified: bool,
        session_verified: bool,
    ) -> StoreResult<Handle> {
        let mut outputs = BTreeMap::new();
        for o in array(&m["outputs"], "outputs")? {
            outputs.insert(
                text(&o["name"], "output name")?.to_owned(),
                self.blob(text(&o["sha256"], "output digest")?)?,
            );
        }
        Ok(Handle {
            action_key: text(&m["action_key"], "action key")?.to_owned(),
            manifest: m,
            outputs,
            hit,
            verified_rebuild: verified,
            session_verified,
        })
    }
    pub fn lookup(&self, k: &str, s: &Session) -> StoreResult<Handle> {
        let _gc = self.gc_lock()?;
        let m = self.manifest_locked(k, false, false, true)?.unwrap();
        self.verify_dependencies_locked(k, &m)?;
        self.pin_locked(s, k)?;
        self.handle(m, true, false, false)
    }
    fn stage(
        &self,
        k: &str,
        descriptor: Value,
        original: Option<Value>,
        verify: bool,
        repair: bool,
        action: FileLock,
    ) -> StoreResult<BuildTransaction> {
        let stage = self
            .base
            .join("staging")
            .join(format!("{k}-{}", random_hex(16)?));
        fs::create_dir(&stage)?;
        write_new(
            &stage.join("producer.json"),
            &canonical(&json!({"schema":SCHEMA,"action_key":k,"owner":owner()?}))?,
        )?;
        let scratch = stage.join("worker");
        fs::create_dir(&scratch)?;
        Ok(BuildTransaction {
            key: k.to_owned(),
            stage,
            scratch,
            descriptor,
            original,
            verify,
            repair,
            _action: action,
        })
    }
    pub fn begin_build(
        &self,
        descriptor: &Value,
        s: &Session,
        options: &BuildOptions,
    ) -> StoreResult<BeginBuild> {
        if options.verify_once_per_session && !options.verify {
            return Err(error("verify_once_per_session requires verify=True"));
        }
        if options.require_verified && !options.verify {
            return Err(error("require_verified requires verify=True"));
        }
        let descriptor = descriptor.clone();
        canonical(&descriptor)?;
        let k = action_key(&descriptor)?;
        let action = FileLock::acquire(&self.action_lock(&k)?, false)?.unwrap();
        {
            let _gc = self.gc_lock()?;
            self.pin_locked(s, &k)?;
            if let Some(previous) = self.manifest_locked(&k, true, false, true)? {
                self.verify_dependencies_locked(&k, &previous)?;
                let record = self.session_record(s)?;
                let forced = record["forced_actions"][&k].as_str();
                let satisfied = forced == Some("verified")
                    || (forced == Some("built") && !options.require_verified);
                if !options.verify || (options.verify_once_per_session && satisfied) {
                    return Ok(BeginBuild::Hit(self.handle(
                        previous,
                        true,
                        false,
                        forced == Some("verified"),
                    )?));
                }
            }
        }
        Ok(BeginBuild::Build(self.stage(
            &k,
            descriptor,
            None,
            options.verify,
            false,
            action,
        )?))
    }
    pub fn begin_repair(&self, k: &str, s: &Session) -> StoreResult<BuildTransaction> {
        key(k)?;
        let action = FileLock::acquire(&self.action_lock(k)?, false)?.unwrap();
        let original;
        {
            let _gc = self.gc_lock()?;
            original = self.manifest_locked(k, false, true, true)?.unwrap();
            if array(&original["outputs"], "outputs")?.iter().all(|o| {
                self.blob(o["sha256"].as_str().unwrap())
                    .is_ok_and(|p| exists(&p))
            }) {
                return Err(error(
                    "repair_missing requires at least one absent indexed blob",
                ));
            }
            self.pin_locked(s, k)?;
        }
        self.stage(
            k,
            original["descriptor"].clone(),
            Some(original),
            true,
            true,
            action,
        )
    }
    fn prepare(&self, tx: &BuildTransaction, built: &BuildResult) -> StoreResult<Value> {
        if built.outputs.is_empty() {
            return Err(error(if tx.repair {
                "repair builder must return nonempty BuildResult"
            } else {
                "builder must return nonempty BuildResult"
            }));
        }
        let mut outputs = vec![];
        for (n, output) in &built.outputs {
            name(n)?;
            let source = if output.path.is_absolute() {
                output.path.clone()
            } else {
                tx.scratch.join(&output.path)
            };
            let resolved = crate::artifact_fs::resolve(&source).map_err(|e| error(e.message))?;
            if !resolved.starts_with(&tx.scratch) {
                return Err(error(format!(
                    "builder output escapes private scratch: {}",
                    source.display()
                )));
            }
            if output.role.is_empty() {
                return Err(error("output role must be nonempty"));
            }
            let target = tx.stage.join(format!("output-{}", outputs.len()));
            let mut incoming = open_regular(&source)?;
            let mut outgoing = fs::at("open", &target, OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&target))?;
            let before = stamp(&incoming.metadata()?);
            clone_or_copy(&mut incoming, &mut outgoing).map_err(|e| {
                StoreError::new(e.kind, format!("copy {} to {}: {}", source.display(), target.display(), e.message))
            })?;
            if before != stamp(&incoming.metadata()?) {
                return Err(error(format!(
                    "builder output changed during copy: {}",
                    source.display()
                )));
            }
            fs::at("write", &target, outgoing.flush())?;
            synced();
            fs::at("sync", &target, outgoing.sync_all())?;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o444))?;
            let (digest, size) = digest_file(&target)?;
            outputs.push(json!({"name":n,"role":output.role,"sha256":digest,"bytes":size}));
        }
        let mut dependencies = BTreeSet::new();
        for value in &built.dependency_actions {
            dependencies.insert(key(value)?.to_owned());
        }
        if dependencies.contains(&tx.key) {
            return Err(error("action cannot depend on itself"));
        }
        let m = json!({"schema":SCHEMA,"action_key":tx.key,"descriptor":tx.descriptor,"input_inventory":if built.input_inventory.is_null(){tx.descriptor.get("packages").cloned().unwrap_or_else(empty_object)}else{built.input_inventory.clone()},"configuration":tx.descriptor.get("context").cloned().unwrap_or_else(empty_object),"outputs":outputs,"dependency_actions":dependencies,"publication":{"producer":owner()?,"created_ns":now_ns(),"provenance":built.provenance}});
        canonical(&m)?;
        fsync_dir(&tx.stage)?;
        Ok(m)
    }
    fn publish_outputs(&self, stage: &Path, m: &Value) -> StoreResult<()> {
        for (i, output) in array(&m["outputs"], "outputs")?.iter().enumerate() {
            let candidate = stage.join(format!("output-{i}"));
            let digest = text(&output["sha256"], "digest")?;
            let destination = self.blob(digest)?;
            mkdir(destination.parent().unwrap())?;
            // `publish_new` holds no lock here, so `gc` may remove a body that nothing names yet
            // while it is looked at: then this one takes its place.
            let mut tries = 0;
            while !rename_noreplace(&candidate, &destination)? {
                let there = || -> StoreResult<Option<[i128; 5]>> {
                    Ok(unless_gone(fs::symlink_metadata(&destination))?.map(|m| stamp(&m)))
                };
                let compared = there()?;
                #[cfg(test)]
                BEFORE_BODY_COMPARE.with(|f| {
                    if let Some(f) = f.borrow_mut().take() {
                        f()
                    }
                });
                let same = self.same_body(&candidate, &destination, output);
                #[cfg(test)]
                AFTER_BODY_COMPARE.with(|f| {
                    if let Some(f) = f.borrow_mut().take() {
                        f()
                    }
                });
                match same {
                    Ok(()) => {
                        // Whoever put it there may not have synced its folder yet.
                        fsync_dir(destination.parent().unwrap())?;
                        fs::remove_file(&candidate)?;
                        fsync_dir(stage)?;
                        break;
                    }
                    Err(e) if e.kind == "BlobCollision" => return Err(e),
                    // Gone, or gone and put there again by another build: not the one compared.
                    Err(e) if there()? != compared => {
                        tries += 1;
                        if tries == BODY_TRIES {
                            return Err(error(format!(
                                "{} was replaced {tries} times while it was compared; the last time: {}",
                                destination.display(),
                                e.message
                            )));
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
            #[cfg(test)]
            if CRASH_AFTER_BLOB.with(|v| v.get()) {
                std::process::exit(73);
            }
        }
        Ok(())
    }
    /// The body in place is what `output` says and what this build made.
    fn same_body(&self, candidate: &Path, destination: &Path, output: &Value) -> StoreResult<()> {
        let digest = text(&output["sha256"], "digest")?;
        let bytes = output["bytes"].as_u64().ok_or_else(|| corrupt("invalid output size"))?;
        if digest_file(destination)? != (digest.to_owned(), bytes) {
            return Err(corrupt(format!(
                "existing blob has wrong identity: {}",
                destination.display()
            )));
        }
        if !same_bytes(candidate, destination)? {
            return Err(StoreError::new(
                "BlobCollision",
                format!("different bytes claim digest {digest}"),
            ));
        }
        Ok(())
    }
    fn quarantine_conflict(
        &self,
        stage: &Path,
        k: &str,
        previous: &Value,
        candidate: &Value,
    ) -> StoreResult<()> {
        let folder = self.base.join("quarantine").join(k);
        mkdir(&folder)?;
        let retained = folder.join(stage.file_name().unwrap());
        if !rename_noreplace(stage, &retained)? {
            return Err(corrupt("quarantine destination already exists"));
        }
        let temporary = folder.join(format!(".conflict-{}", random_hex(16)?));
        write_new(
            &temporary,
            &canonical(
                &json!({"schema":SCHEMA,"action_key":k,"previous":previous,"candidate":candidate,"candidate_directory":retained.file_name().unwrap().to_string_lossy()}),
            )?,
        )?;
        if !rename_noreplace(&temporary, &folder.join("conflict.json"))? {
            fs::remove_file(temporary)?;
        }
        Ok(())
    }
    fn finish_inner(
        &self,
        tx: &BuildTransaction,
        built: &BuildResult,
        s: &Session,
    ) -> StoreResult<Handle> {
        let candidate = self.prepare(tx, built)?;
        // The action lock is held, so nobody else can index this key now.
        if !tx.repair && !exists(&self.action_path(&tx.key)?) {
            let handle = self.publish_new(tx, built, candidate, s)?;
            remove_private_tree(&tx.stage)?;
            fsync_dir(&self.base.join("staging"))?;
            return Ok(handle);
        }
        #[cfg(test)]
        BEFORE_COMPARE_LOCK.with(|f| {
            if let Some(f) = f.borrow_mut().take() {
                f()
            }
        });
        let handle;
        {
            let gc = self.gc_lock()?;
            self.session_record(s)?;
            if tx.repair {
                let original = tx
                    .original
                    .as_ref()
                    .ok_or_else(|| error("repair transaction lacks original manifest"))?;
                let current = self.manifest_locked(&tx.key, false, true, true)?.unwrap();
                if &current != original {
                    return Err(corrupt("indexed manifest changed during explicit repair"));
                }
                let mut identical = original["outputs"] == candidate["outputs"]
                    && original["dependency_actions"] == candidate["dependency_actions"];
                if identical {
                    for (i, o) in array(&candidate["outputs"], "outputs")?.iter().enumerate() {
                        let blob = self.blob(text(&o["sha256"], "digest")?)?;
                        if exists(&blob)
                            && !same_bytes(&tx.stage.join(format!("output-{i}")), &blob)?
                        {
                            identical = false;
                            break;
                        }
                    }
                }
                if !identical {
                    self.quarantine_conflict(&tx.stage, &tx.key, original, &candidate)?;
                    return Err(conflict(format!(
                        "repair outputs disagree with indexed identity for {}",
                        tx.key
                    )));
                }
                for d in array(&original["dependency_actions"], "dependencies")? {
                    self.verify_tree(text(d, "dependency")?)?;
                }
                self.publish_outputs(&tx.stage, &candidate)?;
                self.pin_locked(s, &tx.key)?;
                self.mark_forced_locked(s, &tx.key, "verified")?;
                handle = self.handle(original.clone(), false, true, true)?;
            } else {
                let previous = self.manifest_locked(&tx.key, true, false, true)?;
                if let Some(previous) = previous {
                    let mut same = previous["outputs"] == candidate["outputs"]
                        && previous["dependency_actions"] == candidate["dependency_actions"];
                    if same {
                        for (i, o) in array(&candidate["outputs"], "outputs")?.iter().enumerate() {
                            if !same_bytes(
                                &tx.stage.join(format!("output-{i}")),
                                &self.blob(text(&o["sha256"], "digest")?)?,
                            )? {
                                same = false;
                                break;
                            }
                        }
                    }
                    if !same {
                        self.quarantine_conflict(&tx.stage, &tx.key, &previous, &candidate)?;
                        return Err(conflict(format!(
                            "independent output conflict for {}; evidence retained",
                            tx.key
                        )));
                    }
                    self.pin_locked(s, &tx.key)?;
                    if tx.verify {
                        self.mark_forced_locked(s, &tx.key, "verified")?;
                    }
                    handle = self.handle(previous, false, true, true)?;
                } else {
                    // Gone since `exists` above: then this build is the one to publish it.
                    drop(gc);
                    handle = self.publish_new(tx, built, candidate, s)?;
                }
            }
        }
        remove_private_tree(&tx.stage)?;
        fsync_dir(&self.base.join("staging"))?;
        Ok(handle)
    }
    /// Before a reference or a dependent action is renamed into place, everything it names must be
    /// on disk: whoever indexed that action may still be about to sync it (`publish_new`). A name
    /// without its action after a power loss would stop every later build of the lane, and `gc`.
    /// Costs next to nothing when the folder is already clean.
    fn sync_actions(&self) -> StoreResult<()> {
        fsync_dir(&self.base.join("actions"))
    }
    /// Index an action nobody has indexed. Its bodies and its manifest are on disk before the lock
    /// is taken, bodies in their final place, so an indexed action never lacks one, not even after
    /// a power loss. Until then nothing refers to those bodies and `gc` may take one: under the
    /// lock they are looked for, and if one is gone all are staged again from the scratch folder.
    fn publish_new(
        &self,
        tx: &BuildTransaction,
        built: &BuildResult,
        mut candidate: Value,
        s: &Session,
    ) -> StoreResult<Handle> {
        let temporary = tx.stage.join("action.json");
        loop {
            self.publish_outputs(&tx.stage, &candidate)?;
            write_new(&temporary, &canonical(&candidate)?)?;
            if !array(&candidate["dependency_actions"], "dependencies")?.is_empty() {
                self.sync_actions()?;
            }
            #[cfg(test)]
            BEFORE_INDEX_LOCK.with(|f| {
                if let Some(f) = f.borrow_mut().take() {
                    f()
                }
            });
            let gc = self.gc_lock()?;
            self.session_record(s)?;
            if self.manifest_locked(&tx.key, true, false, true)?.is_some() {
                return Err(corrupt("action index appeared despite exclusive producer lock"));
            }
            let mut complete = true;
            for o in array(&candidate["outputs"], "outputs")? {
                complete &= exists(&self.blob(text(&o["sha256"], "digest")?)?);
            }
            if !complete {
                drop(gc);
                fs::remove_file(&temporary)?;
                for i in 0..array(&candidate["outputs"], "outputs")?.len() {
                    unlink_missing(&tx.stage.join(format!("output-{i}")))?;
                }
                candidate = self.prepare(tx, built)?;
                continue;
            }
            self.verify_dependencies_locked(&tx.key, &candidate)?;
            noted("rename", &self.action_path(&tx.key)?);
            if !rename_noreplace_unsynced(&temporary, &self.action_path(&tx.key)?)? {
                return Err(corrupt("action index appeared despite exclusive producer lock"));
            }
            self.pin_locked(s, &tx.key)?;
            if tx.verify {
                self.mark_forced_locked(s, &tx.key, "built")?;
            }
            drop(gc);
            fsync_dir(&self.base.join("actions"))?;
            return self.handle(candidate, false, false, false);
        }
    }
    fn record_failure(&self, tx: &BuildTransaction, kind: &str, message: &str) -> StoreResult<()> {
        if exists(&tx.stage) {
            replace_json(
                &tx.stage.join("failure.json"),
                &json!({"schema":SCHEMA,"error":kind,"message":message}),
            )?;
        }
        Ok(())
    }
    pub fn finish_build(
        &self,
        tx: BuildTransaction,
        built: BuildResult,
        s: &Session,
    ) -> StoreResult<Handle> {
        match self.finish_inner(&tx, &built, s) {
            Ok(h) => Ok(h),
            Err(e) => {
                self.record_failure(&tx, &e.kind, &e.message)?;
                Err(e)
            }
        }
    }
    pub fn abort_build(&self, tx: BuildTransaction, kind: &str, message: &str) -> StoreResult<()> {
        self.record_failure(&tx, kind, message)
    }
    pub fn lookup_or_build<F>(
        &self,
        descriptor: &Value,
        builder: F,
        s: &Session,
        options: &BuildOptions,
    ) -> StoreResult<Handle>
    where
        F: FnOnce(&Path) -> StoreResult<BuildResult>,
    {
        match self.begin_build(descriptor, s, options)? {
            BeginBuild::Hit(h) => Ok(h),
            BeginBuild::Build(tx) => match builder(&tx.scratch) {
                Ok(b) => self.finish_build(tx, b, s),
                Err(e) => {
                    self.abort_build(tx, &e.kind, &e.message)?;
                    Err(e)
                }
            },
        }
    }
    pub fn repair_missing<F>(&self, k: &str, builder: F, s: &Session) -> StoreResult<Handle>
    where
        F: FnOnce(&Path) -> StoreResult<BuildResult>,
    {
        let tx = self.begin_repair(k, s)?;
        match builder(&tx.scratch) {
            Ok(b) => self.finish_build(tx, b, s),
            Err(e) => {
                self.abort_build(tx, &e.kind, &e.message)?;
                Err(e)
            }
        }
    }
    pub fn ref_id(&self, lane: &str, consumer: &str) -> StoreResult<String> {
        if lane.is_empty() || consumer.is_empty() {
            return Err(error(
                "lane and consumer must be nonempty logical identities",
            ));
        }
        Ok(hash(&canonical(&json!([lane, consumer]))?))
    }
    pub fn ref_path(&self, lane: &str, consumer: &str) -> StoreResult<PathBuf> {
        Ok(self
            .base
            .join("refs")
            .join(format!("{}.json", self.ref_id(lane, consumer)?)))
    }
    pub fn consumer_guard(&self, lane: &str, consumer: &str) -> StoreResult<ConsumerGuard> {
        let id = self.ref_id(lane, consumer)?;
        let lock = FileLock::acquire(
            &self.base.join("locks").join(format!("consumer-{id}.lock")),
            false,
        )?
        .unwrap();
        Ok(ConsumerGuard {
            store: self.clone(),
            lane: lane.to_owned(),
            consumer: consumer.to_owned(),
            owner: std::process::id(),
            lock: Some(lock),
        })
    }
    pub fn bind(&self, lane: &str, consumer: &str, k: &str, s: &Session) -> StoreResult<PathBuf> {
        self.bind_all(lane, &[(consumer, k)], s)?;
        self.ref_path(lane, consumer)
    }
    /// Bind every (consumer, action) of `rows`, or none of them, under one hold of `gc.lock` and
    /// with one lease rewrite. Each reference is a file of its own, so a process killed between two
    /// renames leaves the first ones: whole, verified, and only keeping bodies a little longer.
    /// Its caller had not answered yet, so nobody took the cell for bound; the next bind of the
    /// same rows adds the rest. Too many references for a while are harmless; what must never be
    /// is a cell that counts as restored while its bodies can be collected. A cell that the cell cache restores names 12 bodies on average:
    /// bound one by one, the three builds of a gate waited 24,700 times for each other
    /// (20261227-031739).
    pub fn bind_all(&self, lane: &str, rows: &[(&str, &str)], s: &Session) -> StoreResult<()> {
        if rows.is_empty() {
            return Ok(());
        }
        struct Row<'a> {
            path: PathBuf,
            action: &'a str,
            wanted: Value,
            unchanged: bool,
        }
        let mut by_consumer = BTreeMap::new();
        for (consumer, k) in rows {
            if by_consumer.insert(*consumer, key(k)?).is_some_and(|other| other != *k) {
                return Err(error(format!("two actions for one consumer: {consumer}")));
            }
        }
        // In the consumers' order, so two calls cannot each hold what the other waits for.
        let mut guards = vec![];
        let mut refs = vec![];
        for (consumer, k) in by_consumer {
            guards.push(self.consumer_guard(lane, consumer)?);
            let path = self.ref_path(lane, consumer)?;
            let wanted = json!({"schema":SCHEMA,"lane":lane,"consumer":consumer,"action_key":k});
            // The consumer guard keeps everybody but `gc` off this reference, so what is read here
            // still holds under the lock unless `gc` removed it: then go round again.
            let unchanged = read_json(&path).is_ok_and(|current| current == wanted);
            refs.push(Row { path, action: k, wanted, unchanged });
        }
        loop {
            if refs.iter().any(|r| !r.unchanged) {
                self.sync_actions()?;
            }
            let mut prepared = vec![];
            for r in &refs {
                prepared.push(if r.unchanged { None } else { Some(Prepared::new(&r.path, &r.wanted)?) });
            }
            #[cfg(test)]
            BEFORE_BIND_LOCK.with(|f| {
                if let Some(f) = f.borrow_mut().take() {
                    f()
                }
            });
            let gc = self.gc_lock()?;
            // A binding only needs the verified closure. Summary validation still
            // checks conflicts and every referenced blob, including on a warm hit.
            let mut cache = BTreeMap::new();
            for r in &refs {
                self.verify_summary_tree_locked(r.action, &mut cache, &mut BTreeSet::new())?;
            }
            self.pin_all_locked(s, refs.iter().map(|r| r.action))?;
            let mut again = false;
            for (r, new) in refs.iter_mut().zip(&mut prepared) {
                if exists(&r.path) {
                    let current = read_json(&r.path)?;
                    self.validate_ref(&r.path, &current)?;
                    if current == r.wanted {
                        *new = None;
                        continue;
                    }
                }
                again |= new.is_none();
                r.unchanged = false;
            }
            if again {
                continue;
            }
            let mut changed = false;
            for new in prepared.into_iter().flatten() {
                new.commit()?;
                changed = true;
                #[cfg(test)]
                if CRASH_AFTER_REF.with(|v| v.get()) {
                    std::process::exit(74);
                }
            }
            drop(gc);
            if changed {
                // A power loss before this loses the references, as if the build had not come so far.
                fsync_dir(&self.base.join("refs"))?;
            }
            return Ok(());
        }
    }
    pub fn release_ref(
        &self,
        lane: &str,
        consumer: &str,
        guard: &ConsumerGuard,
    ) -> StoreResult<()> {
        if guard.store.root != self.root
            || guard.lane != lane
            || guard.consumer != consumer
            || guard.lock.is_none()
            || guard.owner != std::process::id()
        {
            return Err(error(
                "release_ref requires the matching held consumer guard",
            ));
        }
        guard.lock.as_ref().unwrap().file.metadata()?;
        let gc = self.gc_lock()?;
        unlink_missing(&self.ref_path(lane, consumer)?)?;
        drop(gc);
        fsync_dir(&self.base.join("refs"))
    }
    fn validate_ref(&self, p: &Path, v: &Value) -> StoreResult<()> {
        if !fields(v, &["schema", "lane", "consumer", "action_key"])
            || v["schema"] != SCHEMA
            || v["lane"].as_str().is_none_or(|s| s.is_empty())
            || v["consumer"].as_str().is_none_or(|s| s.is_empty())
        {
            return Err(corrupt(format!(
                "invalid durable reference: {}",
                p.display()
            )));
        }
        if self.ref_path(v["lane"].as_str().unwrap(), v["consumer"].as_str().unwrap())? != p {
            return Err(corrupt(format!(
                "durable reference identity/path mismatch: {}",
                p.display()
            )));
        }
        key(text(&v["action_key"], "reference key")?)?;
        Ok(())
    }
    /// `lane`'s references as they are now, and the GC lock they were settled under.
    ///
    /// Every lane's references share one directory and only their content says whose they are.
    /// Reading all of them (~527,000) was 63-93 % of each build's start on 2026-12-25, under
    /// the lock, so starts also waited for each other. They are read before the lock is
    /// taken, without those the owner list has under another lane; a name's owner never
    /// changes. Under the lock the names are listed again and what is new or has changed
    /// since is read, so nothing bound, released or collected in between is missed.
    fn lane_refs(&self, lane: &str, prove: bool) -> StoreResult<(GcLock, Vec<Value>)> {
        let mut owners = Owners::load(self.base.join("ref-owners-v1.bin"));
        let (before, learned, listed) =
            self.read_lane_refs(lane, &owners, &LaneRefs::new(), prove, false)?;
        owners.learn(learned, listed, |n| {
            let hex: String = n.iter().map(|b| format!("{b:02x}")).collect();
            exists(&self.base.join("refs").join(hex + ".json"))
        });
        #[cfg(test)]
        BEFORE_REF_LOCK.with(|f| {
            if let Some(f) = f.borrow_mut().take() {
                f()
            }
        });
        let gc = self.gc_lock()?;
        let (now, _, _) = self.read_lane_refs(lane, &owners, &before, false, true)?;
        Ok((gc, now.into_values().map(|(_, r)| r).collect()))
    }
    /// The references `owners` does not have under another lane (all of them to `prove`):
    /// `lane`'s, the owners it did not know, and how many names there are. One in `kept`
    /// whose stamp still holds is not read again. Without the lock a reference can vanish or
    /// be replaced under the read: it is returned as null then, and as `kept` in the pass under
    /// the lock it is read again, whoever it belongs to.
    fn read_lane_refs(
        &self,
        lane: &str,
        owners: &Owners,
        kept: &LaneRefs,
        prove: bool,
        locked: bool,
    ) -> StoreResult<(LaneRefs, Vec<(Name, Lane)>, usize)> {
        let me = lane_id(lane);
        let owner = |p: &Path| owners.owner(&name_id(p.file_name()?.to_str()?)?).copied();
        // Looked up only if there is one: for 527,000 names it took 1.5 s, under the lock.
        let failed = kept.values().any(|(_, r)| r.is_null());
        let again = |p: &Path| failed && kept.get(p).is_some_and(|(_, r)| r.is_null());
        let (mut paths, mut listed) = (vec![], 0);
        for entry in fs::read_dir(self.base.join("refs"))? {
            let p = entry?.path();
            if p.extension().is_some_and(|e| e == "json") {
                listed += 1;
                if prove || owner(&p).is_none_or(|o| o == me) || again(&p) {
                    paths.push(p);
                }
            }
        }
        paths.sort();
        let racy = racy_seconds();
        let read = read_all(&paths, |p| -> StoreResult<(Option<String>, Value)> {
            let m = fs::symlink_metadata(p)?;
            let stamp = older(&m, racy).then(|| stamp_text(&m));
            if let Some(known) = kept.get(p) {
                if stamp.is_some() && known.0 == stamp {
                    return Ok(known.clone());
                }
            }
            let r = read_json(p)?;
            self.validate_ref(p, &r)?;
            Ok((stamp, r))
        });
        let (mut mine, mut learned) = (LaneRefs::new(), vec![]);
        for (p, r) in paths.into_iter().zip(read) {
            let (stamp, r) = match r {
                Err(_) if !locked => {
                    mine.insert(p, (None, Value::Null));
                    continue;
                }
                r => r?,
            };
            let whose = lane_id(text(&r["lane"], "reference lane")?);
            match owner(&p) {
                Some(o) if o != whose => {
                    return Err(corrupt(format!(
                        "{}: the owner list has it under another lane than its own; delete {} \
                         and report this",
                        p.display(),
                        self.base.join("ref-owners-v1.bin").display()
                    )));
                }
                Some(_) => {}
                None => {
                    let name = p.file_name().and_then(|n| n.to_str()).and_then(name_id);
                    learned.extend(name.map(|n| (n, whose)));
                }
            }
            if r["lane"] == lane {
                mine.insert(p, (stamp, r));
            }
        }
        Ok((mine, learned, listed))
    }
    pub fn list_refs(&self, lane: &str) -> StoreResult<Vec<Value>> {
        if lane.is_empty() {
            return Err(error("lane must be a nonempty logical identity"));
        }
        let (_gc, mut refs) = self.lane_refs(lane, prove_owners())?;
        refs.sort_by(|a, b| a["consumer"].as_str().cmp(&b["consumer"].as_str()));
        Ok(refs)
    }
    pub fn restore_refs(&self, lane: &str, s: &Session) -> StoreResult<Vec<Handle>> {
        let (_gc, refs) = self.lane_refs(lane, prove_owners())?;
        let mut keys = BTreeSet::new();
        for r in &refs {
            keys.insert(text(&r["action_key"], "reference key")?.to_owned());
        }
        let mut cache = BTreeMap::new();
        let mut handles = vec![];
        for k in &keys {
            // Handles carry the manifest summary, not the whole manifest.
            let summary = self.verify_summary_tree_locked(k, &mut cache, &mut BTreeSet::new())?;
            handles.push(self.handle(summary, true, false, false)?);
        }
        // One rewrite for all of them; the GC lock held since `lane_refs` keeps them alive
        // until it lands, as the per-key pins did.
        self.pin_all_locked(s, keys.iter().map(String::as_str))?;
        Ok(handles)
    }
    pub fn status(&self) -> StoreResult<Value> {
        let _gc = self.gc_lock()?;
        let mut report = json!({"schema":SCHEMA,"root":self.root,"verified":false,"roles":{},"logical_bytes":0,"allocated_bytes":0,"unique_inodes":0});
        let mut seen = BTreeSet::new();
        let mut infrastructure = 0;
        for p in [&self.root, &self.base] {
            let m = fs::symlink_metadata(p)?;
            infrastructure += m.blocks() * 512;
            seen.insert((m.dev(), m.ino()));
        }
        report["roles"]["infrastructure"] =
            json!({"files":0,"logical_bytes":0,"allocated_bytes":infrastructure});
        let mut logical = 0;
        let mut allocated = infrastructure;
        for role in [
            "blobs",
            "actions",
            "staging",
            "leases",
            "refs",
            "quarantine",
            "locks",
            "verified",
        ] {
            let root = self.base.join(role);
            let m = fs::symlink_metadata(&root)?;
            seen.insert((m.dev(), m.ino()));
            let mut count = 0;
            let mut bytes = 0;
            let mut blocks = m.blocks() * 512;
            let mut pending = vec![root];
            while let Some(dir) = pending.pop() {
                let entries = match children(&dir) {
                    Err(_) if !exists(&dir) => continue,
                    entries => entries?,
                };
                for path in entries {
                    let Some(info) = unless_gone(fs::symlink_metadata(&path))? else {
                        continue;
                    };
                    let scratch_link =
                        ["staging", "quarantine"].contains(&role) && info.file_type().is_symlink();
                    if !(info.is_file() || info.is_dir() || scratch_link) {
                        return Err(corrupt(format!(
                            "non-regular accounting object: {}",
                            path.display()
                        )));
                    }
                    if info.is_dir() {
                        pending.push(path);
                    }
                    if !seen.insert((info.dev(), info.ino())) {
                        continue;
                    }
                    blocks += info.blocks() * 512;
                    if info.is_file() || scratch_link {
                        count += 1;
                        bytes += info.size();
                    }
                }
            }
            report["roles"][role] =
                json!({"files":count,"logical_bytes":bytes,"allocated_bytes":blocks});
            logical += bytes;
            allocated += blocks;
        }
        report["logical_bytes"] = json!(logical);
        report["allocated_bytes"] = json!(allocated);
        report["unique_inodes"] = json!(seen.len());
        Ok(report)
    }
    /// Is this lease what a power loss left of one (`replace_lease`)? Only if it does not parse,
    /// nobody holds its lock and it is older than this boot, so no running build can own it. Any
    /// other unreadable lease stops the collection, which cannot know what it pinned.
    fn torn_lease(&self, p: &Path) -> StoreResult<bool> {
        let raw = read(p)?;
        if serde_json::from_slice::<Value>(&raw).is_ok() {
            return Ok(false);
        }
        let id = p.file_stem().and_then(|n| n.to_str()).unwrap_or_default();
        if held(&self.lease_lock(id)?)? || mtime(&fs::metadata(p)?) >= booted()? {
            return Err(corrupt(format!(
                "unreadable lease of this boot or of a running build: {}",
                p.display()
            )));
        }
        Ok(true)
    }
    /// Whether a build still works in this stage, or left it more than the grace ago.
    ///
    /// A build makes, fills and removes its stage without `gc.lock`, but under its action's lock
    /// (`begin_build`, `begin_repair`). So that lock is asked first, by the stage's name: once it
    /// is free, nobody writes here. A producer that is missing or does not parse is then what a
    /// killed build left; it used to stay for ever, and an unreadable one stopped every
    /// collection after it. One that parses and is wrong is no torn write, and still does.
    fn stage_state(&self, stage: &Path, now: f64, grace_seconds: f64) -> StoreResult<StageState> {
        #[cfg(test)]
        BEFORE_STAGE_LOCK.with(|f| {
            if let Some(f) = f.borrow_mut().take() {
                f()
            }
        });
        let named = stage_key(stage);
        if let Some(k) = named {
            if held(&self.action_lock(k)?)? {
                return Ok(StageState::Kept);
            }
        }
        // Looked at after the lock: the build may have finished since the caller's look, and
        // taken its stage along. One that is there now stays as it is, so this look serves below.
        let Some(info) = unless_gone(fs::symlink_metadata(stage))? else {
            return Ok(StageState::Kept);
        };
        let over = |changed: f64| now - changed >= grace_seconds;
        let path = stage.join("producer.json");
        let raw = unless_gone(fs::read(&path))?;
        let whole = raw.is_some_and(|raw| serde_json::from_slice::<Value>(&raw).is_ok());
        if !whole && (named.is_some() || !exists(&path)) {
            let mut changed = mtime(&info);
            if let Some(m) = unless_gone(fs::symlink_metadata(&path))? {
                changed = changed.max(mtime(&m));
            }
            // Without a producer and under another name: not from `stage`, so not ours to judge.
            let torn = named.is_some() && over(changed);
            return Ok(if torn { StageState::Torn } else { StageState::Kept });
        }
        let producer = read_json(&path)?;
        let k = text(&producer["action_key"], "producer action")?;
        if producer["schema"] != SCHEMA || named.is_some_and(|n| n != k) {
            return Err(corrupt(format!(
                "invalid staging producer: {}",
                stage.display()
            )));
        }
        if held(&self.action_lock(k)?)?
            || (owner_alive(&producer["owner"])? && !exists(&stage.join("failure.json")))
            || !over(mtime(&info))
        {
            return Ok(StageState::Kept);
        }
        Ok(StageState::Abandoned)
    }
    pub fn gc(
        &self,
        apply: bool,
        grace_seconds: f64,
        ref_alive: Option<&mut dyn FnMut(&Value) -> StoreResult<bool>>,
    ) -> StoreResult<Value> {
        self.gc_within(GC_MEMORY, apply, grace_seconds, ref_alive)
    }
    /// `gc`, failing before it removes anything if reading the store adds `memory` bytes to
    /// this process.
    fn gc_within(
        &self,
        memory: u64,
        apply: bool,
        grace_seconds: f64,
        mut ref_alive: Option<&mut dyn FnMut(&Value) -> StoreResult<bool>>,
    ) -> StoreResult<Value> {
        let before = resident();
        let bounded = || {
            let grown = resident().saturating_sub(before);
            if grown < memory {
                return Ok(());
            }
            Err(error(format!(
                "GC stopped before removing anything: it took {} MiB of memory, over its limit of {}",
                grown >> 20,
                memory >> 20
            )))
        };
        if !grace_seconds.is_finite() || grace_seconds < 0.0 {
            return Err(error("GC grace must be finite and nonnegative"));
        }
        let now = now();
        let mut report = json!({"apply":apply,"actions":[],"blobs":[],"staging":[],"torn_stages":[],"stale_leases":[],"torn_leases":[],"dead_refs":[],"protected_actions":[],"lease_anomalies":[]});
        let _gc = self.gc_lock()?;
        let mut roots = BTreeSet::new();
        for p in sorted_json(&self.base.join("leases"))? {
            if self.torn_lease(&p)? {
                push_path(&mut report, "torn_leases", &p);
                continue;
            }
            let lease = read_json(&p)?;
            self.validate_lease(&lease)?;
            let id = text(&lease["id"], "lease id")?;
            if lease["schema"] != SCHEMA || self.lease_path(id)? != p {
                return Err(corrupt(format!("invalid lease: {}", p.display())));
            }
            let lock = held(&self.lease_lock(id)?)?;
            let alive = owner_alive(&lease["owner"])?;
            if lock || alive {
                for k in array(&lease["actions"], "lease actions")? {
                    roots.insert(key(text(k, "lease key")?)?.to_owned());
                }
                if lock != alive {
                    report["lease_anomalies"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"id":id,"held_lock":lock,"same_owner_alive":alive}));
                }
            } else {
                push_path(&mut report, "stale_leases", &p);
            }
        }
        let mut manifests = BTreeMap::new();
        for p in sorted_json(&self.base.join("actions"))? {
            let k = key(p
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| corrupt("invalid action filename"))?)?;
            // Only what the sweep reads. Whole manifests are 147 KB each, six times that
            // parsed: 28,270 of them took 24.4 GiB during a gate (2026-12-23).
            let whole = self.manifest_locked(k, false, false, false)?.unwrap();
            let list = |rows: &Value, field: Option<&str>, label: &str| -> StoreResult<Vec<String>> {
                array(rows, label)?
                    .iter()
                    .map(|v| Ok(text(field.map_or(v, |f| &v[f]), label)?.to_owned()))
                    .collect()
            };
            manifests.insert(
                k.to_owned(),
                Kept {
                    dependencies: list(&whole["dependency_actions"], None, "dependencies")?,
                    blobs: list(&whole["outputs"], Some("sha256"), "outputs")?,
                },
            );
            if now - mtime(&fs::metadata(&p)?) < grace_seconds {
                roots.insert(k.to_owned());
            }
            if manifests.len() % 256 == 0 {
                bounded()?;
            }
        }
        let refs = read_refs(self)?;
        bounded()?;
        for (p, reference) in refs {
            if now - mtime(&fs::metadata(&p)?) >= grace_seconds {
                if let Some(callback) = ref_alive.as_mut() {
                    if !callback(&reference)? {
                        push_path(&mut report, "dead_refs", &p);
                        continue;
                    }
                }
            }
            let k = text(&reference["action_key"], "reference key")?;
            if !manifests.contains_key(k) {
                self.manifest_locked(k, false, false, false)?;
            }
            roots.insert(k.to_owned());
        }
        for m in manifests.values() {
            if m.dependencies.iter().any(|d| !manifests.contains_key(d)) {
                return Err(corrupt(
                    "indexed manifest references a missing dependency action",
                ));
            }
        }
        let mut protected = BTreeSet::new();
        let mut pending: Vec<_> = roots.into_iter().collect();
        while let Some(k) = pending.pop() {
            if !protected.insert(k.clone()) {
                continue;
            }
            if let Some(m) = manifests.get(&k) {
                for d in &m.dependencies {
                    if !manifests.contains_key(d) {
                        return Err(corrupt(format!("missing dependency action {d}")));
                    }
                    pending.push(d.clone());
                }
            }
        }
        report["protected_actions"] = json!(protected);
        let mut keep_blobs = BTreeSet::new();
        for k in &protected {
            if let Some(m) = manifests.get(k) {
                for digest in &m.blobs {
                    if !exists(&self.blob(digest)?) {
                        return Err(corrupt(format!("protected action {k} is missing a blob")));
                    }
                    keep_blobs.insert(digest.clone());
                }
            }
        }
        for k in manifests.keys().filter(|k| !protected.contains(*k)) {
            push_path(&mut report, "actions", &self.action_path(k)?);
        }
        for prefix in children(&self.base.join("blobs/sha256"))? {
            if !fs::symlink_metadata(&prefix)?.is_dir() {
                return Err(corrupt(format!(
                    "invalid blob prefix: {}",
                    prefix.display()
                )));
            }
            for p in children(&prefix)? {
                let digest = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or_else(|| corrupt("invalid blob filename"))?;
                if p != self.blob(digest)? {
                    return Err(corrupt(format!("invalid blob path: {}", p.display())));
                }
                if keep_blobs.contains(digest) || now - mtime(&fs::metadata(&p)?) < grace_seconds {
                    continue;
                }
                if digest_file(&p)?.0 != digest {
                    return Err(corrupt(format!(
                        "orphan/indexed blob digest mismatch: {}",
                        p.display()
                    )));
                }
                push_path(&mut report, "blobs", &p);
            }
        }
        let stages = children(&self.base.join("staging"))?;
        #[cfg(test)]
        AFTER_STAGE_LIST.with(|f| {
            if let Some(f) = f.borrow_mut().take() {
                f()
            }
        });
        for stage in stages {
            let Some(info) = unless_gone(fs::symlink_metadata(&stage))? else {
                continue;
            };
            if !info.is_dir() {
                return Err(corrupt(format!(
                    "non-directory staging object: {}",
                    stage.display()
                )));
            }
            match self.stage_state(&stage, now, grace_seconds)? {
                StageState::Kept => {}
                StageState::Abandoned => push_path(&mut report, "staging", &stage),
                StageState::Torn => push_path(&mut report, "torn_stages", &stage),
            }
        }
        if apply {
            for p in array(&report["torn_leases"], "torn leases")? {
                let p = Path::new(text(p, "torn lease")?);
                let name = p.file_name().unwrap().to_string_lossy();
                let kept = self.base.join("quarantine").join(format!("{name}.{}", random_hex(8)?));
                fs::rename(p, &kept)?;
                eprintln!("store: lease {name} was left unreadable before this machine started; nobody holds it; moved to {}", kept.display());
            }
            for p in array(&report["dead_refs"], "dead refs")? {
                unlink_missing(Path::new(text(p, "dead ref")?))?;
            }
            if !array(&report["dead_refs"], "dead refs")?.is_empty() {
                fsync_dir(&self.base.join("refs"))?;
            }
            for p in array(&report["actions"], "actions")? {
                let p = Path::new(text(p, "action")?);
                fs::remove_file(p)?;
                // And its summary record (verified_summary_locked).
                if let Some(k) = p.file_stem().and_then(|n| n.to_str()) {
                    unlink_missing(
                        &self
                            .base
                            .join("verified/actions")
                            .join(&key(k)?[..2])
                            .join(format!("{k}.json")),
                    )?;
                }
            }
            fsync_dir(&self.base.join("actions"))?;
            for role in ["blobs", "stale_leases"] {
                for p in array(&report[role], role)? {
                    fs::remove_file(text(p, role)?)?;
                }
            }
            // A blob's verified record goes with it (verify_blob). One left behind would
            // never match a re-published blob's inode and ctime, but it would accumulate.
            for p in array(&report["blobs"], "blobs")? {
                let digest = Path::new(text(p, "blob")?)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or_else(|| corrupt("invalid blob filename"))?;
                unlink_missing(&self.verified_path(digest)?)?;
            }
            for role in ["staging", "torn_stages"] {
                for p in array(&report[role], role)? {
                    let stage = Path::new(text(p, "stage")?);
                    match remove_private_tree(stage) {
                        Err(e) if exists(stage) => return Err(e),
                        _ => {}
                    }
                    if role == "torn_stages" {
                        eprintln!("store: stage {} was left by a build that was killed before its producer.json was whole; removed", stage.display());
                    }
                }
            }
            for p in [
                self.base.join("actions"),
                self.base.join("leases"),
                self.base.join("staging"),
            ]
            .into_iter()
            .chain(children(&self.base.join("blobs/sha256"))?)
            {
                fsync_dir(&p)?;
            }
        }
        Ok(report)
    }
}
/// The most memory a collection may add: eight times what 17,594 actions and 323,828 refs took.
const GC_MEMORY: u64 = 4 << 30;
/// This process's resident memory, or 0 where /proc does not say.
fn resident() -> u64 {
    fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|t| t.split_whitespace().nth(1)?.parse::<u64>().ok())
        // SAFETY: a query with no pointers.
        .map_or(0, |pages| pages * unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64)
}
/// What a collection keeps of one manifest.
struct Kept {
    dependencies: Vec<String>,
    blobs: Vec<String>,
}
fn mtime(m: &fs::Metadata) -> f64 {
    m.mtime() as f64 + m.mtime_nsec() as f64 / 1_000_000_000.0
}
fn push_path(v: &mut Value, k: &str, p: &Path) {
    v[k].as_array_mut().unwrap().push(json!(p));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn build(scratch: &Path, bytes: &[u8]) -> StoreResult<BuildResult> {
        let p = scratch.join("body.a");
        fs::write(&p, bytes)?;
        Ok(BuildResult {
            outputs: BTreeMap::from([("body.a".into(), Output::archive(p))]),
            provenance: json!({"fixture":true}),
            dependency_actions: vec![],
            input_inventory: Value::Null,
        })
    }
    fn fixture() -> (tempfile::TempDir, Store) {
        let root = tempfile::tempdir().unwrap();
        let store = Store::new(&root.path().join("store")).unwrap();
        (root, store)
    }
    #[test]
    fn repeated_hit_and_bind_leave_durable_records_in_place() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let lease = store.lease_path(&session.identifier).unwrap();
        let fetch = |id| {
            store.lookup_or_build(
                &json!({"fixture":id}),
                |p| build(p, b"archive"),
                &session,
                &BuildOptions::default(),
            ).unwrap()
        };
        let first = fetch(1);
        let path = store.bind("lane", "cell", &first.action_key, &session).unwrap();
        // Hold the old files open so an atomic replacement cannot reuse their inodes.
        let old_lease = File::open(&lease).unwrap();
        let old_ref = File::open(&path).unwrap();
        assert!(fetch(1).hit);
        store.bind("lane", "cell", &first.action_key, &session).unwrap();
        store.restore_refs("lane", &session).unwrap();
        assert_eq!(old_lease.metadata().unwrap().ino(), fs::metadata(&lease).unwrap().ino());
        assert_eq!(old_ref.metadata().unwrap().ino(), fs::metadata(&path).unwrap().ino());
        let second = fetch(2);
        store.bind("lane", "cell", &second.action_key, &session).unwrap();
        assert_eq!(read_json(&path).unwrap()["action_key"], second.action_key);
        assert_eq!(store.session_record(&session).unwrap()["actions"].as_array().unwrap().len(), 2);
        replace_json(&path, &json!({"schema":"broken"})).unwrap();
        assert!(store.bind("lane", "cell", &second.action_key, &session).is_err());
    }
    #[test]
    fn publication_hit_verification_and_gc_keep_bytes_immutable() {
        let (_root, store) = fixture();
        let descriptor = json!({"fixture":1});
        let mut session = store.session().unwrap();
        let first = store
            .lookup_or_build(
                &descriptor,
                |p| build(p, b"archive"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        assert!(!first.hit);
        assert_eq!(fs::read(first.blob_path().unwrap()).unwrap(), b"archive");
        let metadata = fs::metadata(first.blob_path().unwrap()).unwrap();
        assert_eq!(metadata.nlink(), 1);
        assert_eq!(metadata.mode() & 0o222, 0);
        let hit = store
            .lookup_or_build(
                &descriptor,
                |_| panic!("hit compiled"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        assert!(hit.hit);
        assert_eq!(first.manifest, hit.manifest);
        let verified = store
            .lookup_or_build(
                &descriptor,
                |p| build(p, b"archive"),
                &session,
                &BuildOptions {
                    verify: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(verified.verified_rebuild && verified.session_verified && !verified.hit);
        let again = store
            .lookup_or_build(
                &descriptor,
                |_| panic!("session verification repeated"),
                &session,
                &BuildOptions {
                    verify: true,
                    verify_once_per_session: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(again.hit && again.session_verified);
        DIGEST_READS.with(|n| n.set(0));
        assert!(store.gc(false, 0.0, None).unwrap()["blobs"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(DIGEST_READS.with(|n| n.get()), 0);
        session.close().unwrap();
        let report = store.gc(true, 0.0, None).unwrap();
        assert_eq!(report["actions"].as_array().unwrap().len(), 1);
        assert_eq!(report["blobs"].as_array().unwrap().len(), 1);
        assert!(!first.blob_path().unwrap().exists());
        assert!(store.action_lock(&first.action_key).unwrap().exists());
    }
    #[test]
    fn digest_collisions_compare_bytes_and_cannot_replace_the_first_blob() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                DIGEST_OVERRIDE.with(|v| *v.borrow_mut() = None);
            }
        }
        let _reset = Reset;
        DIGEST_OVERRIDE.with(|v| *v.borrow_mut() = Some(("a".repeat(64), 4)));
        let first = store
            .lookup_or_build(
                &json!({"variant":1}),
                |p| build(p, b"aaaa"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        let second = json!({"variant":2});
        let err = store
            .lookup_or_build(
                &second,
                |p| build(p, b"bbbb"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap_err();
        assert_eq!(err.kind, "BlobCollision");
        assert_eq!(fs::read(first.blob_path().unwrap()).unwrap(), b"aaaa");
        assert!(!store
            .action_path(&action_key(&second).unwrap())
            .unwrap()
            .exists());
    }
    #[test]
    fn disk_full_during_manifest_write_exposes_no_action() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                FAIL_ACTION_WRITE.with(|v| v.set(false));
            }
        }
        let _reset = Reset;
        FAIL_ACTION_WRITE.with(|v| v.set(true));
        let d = json!({"disk-full":true});
        let err = store
            .lookup_or_build(
                &d,
                |p| build(p, b"orphan output"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap_err();
        assert!(err.message.contains("No space"));
        assert!(!store
            .action_path(&action_key(&d).unwrap())
            .unwrap()
            .exists());
        let report = store.gc(true, 0.0, None).unwrap();
        assert_eq!(report["staging"].as_array().unwrap().len(), 1);
        assert_eq!(report["blobs"].as_array().unwrap().len(), 1);
    }
    #[test]
    fn copy_range_fallback_restarts_both_files_only_for_allowed_errors() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("in");
        let dest = root.path().join("out");
        fs::write(&source, b"whole source").unwrap();
        for errno in [libc::EXDEV, libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP] {
            let mut incoming = File::open(&source).unwrap();
            incoming.seek(SeekFrom::Start(3)).unwrap();
            let mut outgoing = OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&dest)
                .unwrap();
            outgoing.write_all(b"partial trash").unwrap();
            clone_or_copy_with(&mut incoming, &mut outgoing, |_, _| {
                Err(std::io::Error::from_raw_os_error(errno))
            })
            .unwrap();
            assert_eq!(fs::read(&dest).unwrap(), b"whole source");
        }
        for errno in [libc::ENOSPC, libc::EIO] {
            let mut incoming = File::open(&source).unwrap();
            let mut outgoing = OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&dest)
                .unwrap();
            outgoing.write_all(b"partial").unwrap();
            assert!(clone_or_copy_with(&mut incoming, &mut outgoing, |_, _| Err(
                std::io::Error::from_raw_os_error(errno)
            ))
            .is_err());
            assert_eq!(fs::read(&dest).unwrap(), b"partial");
        }
    }
    #[test]
    fn restore_refs_hashes_each_distinct_action_once_and_gc_can_drop_dead_refs() {
        // Pin the racy window open, so a blob is never "settled" and restore hashes it. With
        // the real 2 s window, a loaded host that took longer than that between the build and
        // the restore had already recorded the blob as verified, the restore hashed nothing,
        // and the count read 0 (check-tooling 20261221-011859-XwcIzE). The claim under test is
        // the dedupe across two refs, not the stamp record.
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                VERIFIED_RACY_OVERRIDE.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        VERIFIED_RACY_OVERRIDE.with(|v| v.set(Some(f64::INFINITY)));
        let (_root, store) = fixture();
        let mut session = store.session().unwrap();
        let h = store
            .lookup_or_build(
                &json!({"shared":true}),
                |p| build(p, b"shared"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        session.bind("lane", "one", &h.action_key).unwrap();
        session.bind("lane", "two", &h.action_key).unwrap();
        DIGEST_READS.with(|n| n.set(0));
        let handles = store.restore_refs("lane", &session).unwrap();
        assert_eq!(handles.len(), 1);
        assert_eq!(DIGEST_READS.with(|n| n.get()), 1);
        assert_eq!(store.list_refs("lane").unwrap().len(), 2);
        session.close().unwrap();
        let mut dead = |_: &Value| Ok(false);
        let report = store.gc(true, 0.0, Some(&mut dead)).unwrap();
        assert_eq!(report["dead_refs"].as_array().unwrap().len(), 2);
        assert_eq!(report["actions"].as_array().unwrap().len(), 1);
    }
    #[test]
    fn verified_blobs_are_hashed_once_per_stamp_and_again_after_any_change() {
        let (_root, store) = fixture();
        let mut session = store.session().unwrap();
        let h = store
            .lookup_or_build(
                &json!({"cached":true}),
                |p| build(p, b"cached"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        session.bind("lane", "one", &h.action_key).unwrap();
        let reads = || {
            DIGEST_READS.with(|n| n.set(0));
            store.restore_refs("lane", &session).unwrap();
            DIGEST_READS.with(|n| n.get())
        };
        // A blob changed within the racy window is hashed every time and never recorded.
        assert_eq!(reads(), 1);
        assert_eq!(reads(), 1);
        let record = store
            .verified_path(h.manifest["outputs"][0]["sha256"].as_str().unwrap())
            .unwrap();
        assert!(!record.exists());
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                VERIFIED_RACY_OVERRIDE.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        VERIFIED_RACY_OVERRIDE.with(|v| v.set(Some(-1.0)));
        assert_eq!(reads(), 1);
        assert!(record.exists());
        assert_eq!(reads(), 0);
        // A chmod changes only the ctime: hashed again, still valid, recorded afresh.
        let blob = h.blob_path().unwrap();
        fs::set_permissions(&blob, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(reads(), 1);
        assert_eq!(reads(), 0);
        // A same-size rewrite is caught. (The sleep leaves the coarse timestamp tick the
        // record was stamped in, which is the production racy guard's job, overridden here.)
        std::thread::sleep(std::time::Duration::from_millis(50));
        fs::write(&blob, b"CACHED").unwrap();
        DIGEST_READS.with(|n| n.set(0));
        assert_eq!(
            store.restore_refs("lane", &session).unwrap_err().kind,
            "CorruptStore"
        );
        fs::write(&blob, b"cached").unwrap();
        assert_eq!(reads(), 1);
        // An expired record is hashed again.
        let mut r = read_json(&record).unwrap();
        r["verified_s"] = json!(now() - VERIFIED_TTL_SECONDS - 1.0);
        replace_json(&record, &r).unwrap();
        assert_eq!(reads(), 1);
        assert_eq!(reads(), 0);
        // So is an unreadable one.
        fs::remove_file(&record).unwrap();
        fs::write(&record, b"{").unwrap();
        assert_eq!(reads(), 1);
        assert_eq!(reads(), 0);
        // GC takes the record with the blob.
        session.close().unwrap();
        let mut dead = |_: &Value| Ok(false);
        let report = store.gc(true, 0.0, Some(&mut dead)).unwrap();
        assert_eq!(report["blobs"].as_array().unwrap().len(), 1);
        assert!(!record.exists());
    }
    #[test]
    fn a_lane_reads_only_its_own_references_and_misses_nothing_bound_meanwhile() {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                VERIFIED_RACY_OVERRIDE.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        // 1e9: no stamp counts as old, so everything of the lane's is read under the lock.
        // -1: every stamp does, so only what is new or changed is.
        for racy in [1e9, -1.0] {
            VERIFIED_RACY_OVERRIDE.with(|v| v.set(Some(racy)));
            let (_root, store) = fixture();
            let mut session = store.session().unwrap();
            let action = |n: u32| {
                store
                    .lookup_or_build(
                        &json!({"owned":n}),
                        |p| build(p, format!("body {n}").as_bytes()),
                        &session,
                        &BuildOptions::default(),
                    )
                    .unwrap()
                    .action_key
            };
            let (a, b, c) = (action(1), action(2), action(3));
            for (lane, consumer, k) in [
                ("lane", "stays", &a),
                ("lane", "moves", &a),
                ("lane", "goes", &b),
                ("other", "stays", &b),
                ("other", "goes", &b),
            ] {
                session.bind(lane, consumer, k).unwrap();
            }
            let list = |prove| -> StoreResult<Vec<(String, String)>> {
                let field = |r: &Value, f: &str| r[f].as_str().unwrap().to_owned();
                let (_gc, refs) = store.lane_refs("lane", prove)?;
                let mut got: Vec<_> =
                    refs.iter().map(|r| (field(r, "consumer"), field(r, "action_key"))).collect();
                got.sort();
                Ok(got)
            };
            let want = |rows: &[(&str, &String)]| {
                let mut v: Vec<_> =
                    rows.iter().map(|(c, k)| (c.to_string(), k.to_string())).collect();
                v.sort();
                v
            };
            let first = want(&[("stays", &a), ("moves", &a), ("goes", &b)]);
            assert_eq!(list(false).unwrap(), first);
            assert_eq!(list(false).unwrap(), first);
            // Between the passes another build of this very tree binds a new reference and
            // moves one, one of its and one of another lane's is released, a new lane appears.
            let (root, k) = (store.root.clone(), c.clone());
            let meanwhile = move || {
                let store = Store::new(&root).unwrap();
                let session = store.session().unwrap();
                session.bind("lane", "new", &k).unwrap();
                session.bind("lane", "moves", &k).unwrap();
                session.bind("third", "new", &k).unwrap();
                for lane in ["lane", "other"] {
                    let guard = store.consumer_guard(lane, "goes").unwrap();
                    store.release_ref(lane, "goes", &guard).unwrap();
                }
            };
            BEFORE_REF_LOCK.with(|f| *f.borrow_mut() = Some(Box::new(meanwhile)));
            let second = want(&[("stays", &a), ("moves", &c), ("new", &c)]);
            assert_eq!(list(false).unwrap(), second);
            assert_eq!(list(true).unwrap(), second);
            let owners = store.base.join("ref-owners-v1.bin");
            let full = fs::read(&owners).unwrap();
            // Missing, torn, damaged, foreign: the same answer as with a good list.
            let mut torn = full[..full.len() - 9].to_vec();
            torn[40] ^= 1;
            for left in [Some(torn), Some(b"not this format".to_vec()), Some(vec![]), None] {
                match left {
                    Some(bytes) => fs::write(&owners, bytes).unwrap(),
                    None => fs::remove_file(&owners).unwrap(),
                }
                assert_eq!(list(false).unwrap(), second);
            }
            // One that can be neither read nor written, or whose lock another process keeps,
            // never stops a start or makes it wait for long.
            fs::remove_file(&owners).unwrap();
            fs::create_dir(&owners).unwrap();
            assert_eq!(list(false).unwrap(), second);
            fs::remove_dir(&owners).unwrap();
            let held = File::create(owners.with_extension("lock")).unwrap();
            held.lock().unwrap();
            assert_eq!(list(false).unwrap(), second);
            assert!(!owners.exists());
            drop(held);
            assert_eq!(list(false).unwrap(), second);
            assert!(owners.exists());
            // Another lane's reference is passed over by its name; an unknown one is read.
            let theirs = store.ref_path("other", "stays").unwrap();
            let good = fs::read(&theirs).unwrap();
            fs::remove_file(&theirs).unwrap();
            fs::write(&theirs, "{ not json").unwrap();
            assert_eq!(list(false).unwrap(), second);
            assert_eq!(list(true).unwrap_err().kind, "CorruptStore");
            fs::remove_file(&owners).unwrap();
            assert_eq!(list(false).unwrap_err().kind, "CorruptStore");
            fs::write(&theirs, good).unwrap();
            assert_eq!(list(false).unwrap(), second);
            // Nothing in the code writes a wrong owner; if one were there, proving finds it.
            fs::remove_file(&owners).unwrap();
            let own = store.ref_path("lane", "stays").unwrap();
            let own = name_id(own.file_name().unwrap().to_str().unwrap()).unwrap();
            Owners::load(owners.clone()).learn(vec![(own, lane_id("other"))], 9, |_| true);
            assert_eq!(list(false).unwrap(), want(&[("moves", &c), ("new", &c)]));
            assert!(list(true).unwrap_err().message.contains("under another lane"));
            fs::remove_file(&owners).unwrap();
            // GC between the passes, with every lane gone: nothing is left to restore.
            session.close().unwrap();
            let root = store.root.clone();
            let collect = move || {
                let store = Store::new(&root).unwrap();
                store.gc(true, 0.0, Some(&mut |_: &Value| Ok(false))).unwrap();
            };
            BEFORE_REF_LOCK.with(|f| *f.borrow_mut() = Some(Box::new(collect)));
            assert_eq!(list(false).unwrap(), vec![]);
            assert_eq!(fs::read_dir(store.base.join("actions")).unwrap().count(), 0);
        }
    }
    #[test]
    fn restore_refs_summaries_stand_in_for_unchanged_manifests_only() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let h = store
            .lookup_or_build(
                &json!({"summary":true}),
                |p| build(p, b"summary"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        session.bind("lane", "one", &h.action_key).unwrap();
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                VERIFIED_RACY_OVERRIDE.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        VERIFIED_RACY_OVERRIDE.with(|v| v.set(Some(-1.0)));
        let record = store
            .base
            .join("verified/actions")
            .join(&h.action_key[..2])
            .join(format!("{}.json", h.action_key));
        let restored = store.restore_refs("lane", &session).unwrap();
        assert!(record.exists());
        let again = store.restore_refs("lane", &session).unwrap();
        assert_eq!(again[0].action_key, restored[0].action_key);
        assert_eq!(again[0].outputs, restored[0].outputs);
        assert_eq!(again[0].manifest["outputs"], h.manifest["outputs"]);
        // A rewritten manifest is validated whole again, and its tampering is caught.
        std::thread::sleep(std::time::Duration::from_millis(50));
        let manifest = store.action_path(&h.action_key).unwrap();
        fs::set_permissions(&manifest, fs::Permissions::from_mode(0o644)).unwrap();
        let mut m = read_json(&manifest).unwrap();
        m["descriptor"] = json!({"tampered":true});
        fs::write(&manifest, canonical(&m).unwrap()).unwrap();
        assert_eq!(
            store.restore_refs("lane", &session).unwrap_err().kind,
            "CorruptStore"
        );
    }
    #[test]
    fn restore_refs_summary_records_still_check_blobs_and_conflicts() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let h = store
            .lookup_or_build(
                &json!({"summary-blob":true}),
                |p| build(p, b"payload"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        session.bind("lane", "one", &h.action_key).unwrap();
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                VERIFIED_RACY_OVERRIDE.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        VERIFIED_RACY_OVERRIDE.with(|v| v.set(Some(-1.0)));
        store.restore_refs("lane", &session).unwrap();
        store.restore_refs("lane", &session).unwrap();
        // The summary record holds, but the blob's own stamp moved: hashed and caught.
        std::thread::sleep(std::time::Duration::from_millis(50));
        let blob = h.blob_path().unwrap();
        fs::set_permissions(&blob, fs::Permissions::from_mode(0o644)).unwrap();
        fs::write(&blob, b"PAYLOAD").unwrap();
        assert_eq!(
            store.restore_refs("lane", &session).unwrap_err().kind,
            "CorruptStore"
        );
        fs::write(&blob, b"payload").unwrap();
        store.restore_refs("lane", &session).unwrap();
        // A conflict marker refuses even with a current summary record.
        let conflict = store.conflict_path(&h.action_key).unwrap();
        fs::create_dir_all(conflict.parent().unwrap()).unwrap();
        fs::write(&conflict, b"{}").unwrap();
        assert_eq!(
            store.restore_refs("lane", &session).unwrap_err().kind,
            "ActionConflict"
        );
    }
    #[test]
    fn repair_preserves_the_exact_index_and_conflict_is_persistent() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let d = json!({"repair":true});
        let h = store
            .lookup_or_build(
                &d,
                |p| build(p, b"same"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        let bytes = fs::read(store.action_path(&h.action_key).unwrap()).unwrap();
        fs::remove_file(h.blob_path().unwrap()).unwrap();
        let repair = store
            .repair_missing(&h.action_key, |p| build(p, b"same"), &session)
            .unwrap();
        assert!(repair.verified_rebuild && repair.session_verified);
        assert_eq!(
            fs::read(store.action_path(&h.action_key).unwrap()).unwrap(),
            bytes
        );
        let err = store
            .lookup_or_build(
                &d,
                |p| build(p, b"different"),
                &session,
                &BuildOptions {
                    verify: true,
                    ..Default::default()
                },
            )
            .unwrap_err();
        assert_eq!(err.kind, "ActionConflict");
        assert_eq!(fs::read(h.blob_path().unwrap()).unwrap(), b"same");
        assert_eq!(
            store
                .lookup_or_build(
                    &d,
                    |_| panic!("conflicting action rebuilt"),
                    &session,
                    &BuildOptions::default()
                )
                .unwrap_err()
                .kind,
            "ActionConflict"
        );
        assert!(store.conflict_path(&h.action_key).unwrap().exists());
    }
    #[test]
    fn bad_capabilities_and_missing_os_lease_do_not_authorize_reads() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        assert_eq!(
            store
                .attach_session(&format!("{}:wrong", session.identifier))
                .unwrap_err()
                .kind,
            "SessionError"
        );
        let p = store.lease_path(&session.identifier).unwrap();
        let mut record = read_json(&p).unwrap();
        record["owner"]["start_identity"]["start_ticks"] = json!("not-current");
        replace_json(&p, &record).unwrap();
        assert_eq!(
            store.attach_session(&session.token).unwrap_err().kind,
            "SessionError"
        );
        let report = store.gc(true, 0.0, None).unwrap();
        assert!(report["stale_leases"].as_array().unwrap().is_empty());
        assert_eq!(report["lease_anomalies"].as_array().unwrap().len(), 1);
    }
    #[test]
    fn a_collection_over_its_memory_limit_removes_nothing() {
        let (_t, store) = fixture();
        let mut session = store.session().unwrap();
        store
            .lookup_or_build(&json!({"fixture":1}), |p| build(p, b"dead"), &session, &BuildOptions::default())
            .unwrap();
        session.close().unwrap();
        drop(session);
        let left = || (sorted_json(&store.base.join("actions")).unwrap(), store.status().unwrap()["roles"].clone());
        let before = left();
        let e = store.gc_within(0, true, 0.0, None).unwrap_err();
        assert!(e.message.contains("before removing anything"), "{}", e.message);
        assert_eq!(left(), before);
        // Within it, the same call collects the action nothing refers to.
        let report = store.gc_within(GC_MEMORY, true, 0.0, None).unwrap();
        assert_eq!(report["actions"].as_array().unwrap().len(), 1);
        assert!(resident() > 0 && left() != before);
    }
    #[test]
    fn gc_does_not_wait_for_a_live_producer_and_abort_bounds_scratch_retention() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let BeginBuild::Build(tx) = store
            .begin_build(&json!({"producer":1}), &session, &BuildOptions::default())
            .unwrap()
        else {
            panic!("unexpected hit")
        };
        let path = tx.stage.clone();
        let copy = store.clone();
        let mut started = test_budget::fixed(std::time::Duration::from_secs(5));
        let report = std::thread::spawn(move || copy.gc(true, 0.0, None).unwrap())
            .join()
            .unwrap();
        started.check(|| "gc waited for a live producer".into());
        assert!(report["staging"].as_array().unwrap().is_empty());
        store
            .abort_build(tx, "FixtureError", "producer failed")
            .unwrap();
        let report = store.gc(true, 0.0, None).unwrap();
        assert_eq!(report["staging"].as_array().unwrap().len(), 1);
        assert!(!path.exists());
    }

    #[test]
    fn abandoned_lease_retains_evidence_until_both_lock_and_owner_are_gone() {
        let (_root, store) = fixture();
        let mut session = store.session().unwrap();
        let handle = store
            .lookup_or_build(
                &json!({"abandon":true}),
                |p| build(p, b"retained"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        let path = store.lease_path(&session.identifier).unwrap();
        session.abandon();
        assert!(path.exists());
        let report = store.gc(true, 0.0, None).unwrap();
        assert!(report["stale_leases"].as_array().unwrap().is_empty());
        assert_eq!(report["lease_anomalies"].as_array().unwrap().len(), 1);
        assert!(handle.blob_path().unwrap().exists());
        let mut record = read_json(&path).unwrap();
        record["owner"]["start_identity"]["start_ticks"] = json!("reused-pid");
        replace_json(&path, &record).unwrap();
        let report = store.gc(true, 0.0, None).unwrap();
        assert_eq!(report["stale_leases"].as_array().unwrap().len(), 1);
        assert!(!handle.blob_path().unwrap().exists());
    }

    /// 40 processes queued at `gc.lock` on 2026-12-25 because each holder synced the disk twice
    /// under it, ~41 ms. Every path a build takes, cold and warm: none may sync there.
    #[test]
    fn no_disk_sync_happens_under_the_gc_lock() {
        let (_root, store) = fixture();
        let zero = |what: &str| {
            assert_eq!(SYNCS_UNDER_LOCK.with(|n| n.replace(0)), 0, "{what} synced under gc.lock");
            assert_eq!(GC_HELD.with(|n| n.get()), 0, "{what} kept gc.lock");
        };
        zero("nothing yet");
        let mut session = store.session().unwrap();
        zero("opening a session");
        let attached = store.attach_session(&session.token).unwrap();
        zero("attaching");
        let (plain, forced) = (
            BuildOptions::default(),
            BuildOptions { verify: true, verify_once_per_session: true, require_verified: false },
        );
        let base = store
            .lookup_or_build(&json!({"base":1}), |p| build(p, b"base"), &attached, &plain)
            .unwrap();
        zero("publishing a new action");
        let on_base = |p: &Path| {
            let mut out = build(p, b"base")?; // The same body as `base`'s: already in the store.
            out.dependency_actions = vec![base.action_key.clone()];
            Ok(out)
        };
        let top = store.lookup_or_build(&json!({"top":1}), on_base, &attached, &forced).unwrap();
        zero("publishing one with a dependency and a known body");
        for (what, consumer, key) in [
            ("a first binding", "cell", &base.action_key),
            ("the same binding", "cell", &base.action_key),
            ("a changed binding", "cell", &top.action_key),
        ] {
            store.bind("lane", consumer, key, &attached).unwrap();
            zero(what);
        }
        let mut second = store.session().unwrap();
        second.pin(&base.action_key).unwrap();
        zero("a lookup by another session");
        assert!(store.lookup_or_build(&json!({"top":1}), on_base, &second, &plain).unwrap().hit);
        zero("a hit");
        store.restore_refs("lane", &second).unwrap();
        store.list_refs("lane").unwrap();
        store.inspect_manifest(&top.action_key, Some(&second)).unwrap();
        zero("restoring");
        let guard = store.consumer_guard("lane", "cell").unwrap();
        store.release_ref("lane", "cell", &guard).unwrap();
        zero("releasing");
        second.close().unwrap();
        session.close().unwrap();
        zero("closing");
    }

    /// A hit looks at its dependencies by their summaries; a dependency damaged since must not
    /// pass, whether its body went or its manifest was rewritten.
    #[test]
    fn a_hit_on_a_damaged_dependency_fails() {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                VERIFIED_RACY_OVERRIDE.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        VERIFIED_RACY_OVERRIDE.with(|v| v.set(Some(-1.0))); // Record summaries at once.
        for body_goes in [true, false] {
            let (_root, store) = fixture();
            let session = store.session().unwrap();
            let plain = BuildOptions::default();
            let base = store
                .lookup_or_build(&json!({"base":1}), |p| build(p, b"base"), &session, &plain)
                .unwrap();
            let on_base = |p: &Path| {
                let mut out = build(p, b"top")?;
                out.dependency_actions = vec![base.action_key.clone()];
                Ok(out)
            };
            let top = store.lookup_or_build(&json!({"top":1}), on_base, &session, &plain).unwrap();
            assert!(store.lookup_or_build(&json!({"top":1}), on_base, &session, &plain).unwrap().hit);
            assert!(store.lookup(&top.action_key, &session).unwrap().hit);
            let record = store.base.join("verified/actions").join(&base.action_key[..2]);
            assert!(exists(&record.join(format!("{}.json", base.action_key))), "no summary was used");
            if body_goes {
                fs::remove_file(base.blob_path().unwrap()).unwrap();
            } else {
                let manifest = store.action_path(&base.action_key).unwrap();
                let mut m = read_json(&manifest).unwrap();
                m["outputs"][0]["bytes"] = json!(5);
                fs::remove_file(&manifest).unwrap();
                write_new(&manifest, &canonical(&m).unwrap()).unwrap();
            }
            let again = store.lookup_or_build(&json!({"top":1}), on_base, &session, &plain);
            assert_eq!(again.unwrap_err().kind, "CorruptStore", "body_goes {body_goes}");
            assert!(store.lookup(&top.action_key, &session).is_err());
        }
    }

    /// A body is in place before its action is indexed, and until then `gc` may take it.
    #[test]
    fn a_body_collected_before_its_action_is_indexed_is_published_again() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let collector = store.clone();
        BEFORE_INDEX_LOCK.with(|f| {
            *f.borrow_mut() = Some(Box::new(move || {
                let report = collector.gc(true, 0.0, None).unwrap();
                assert_eq!(report["blobs"].as_array().unwrap().len(), 1, "it took the body");
            }))
        });
        let made = store
            .lookup_or_build(&json!({"a":1}), |p| build(p, b"taken"), &session, &BuildOptions::default())
            .unwrap();
        assert_eq!(fs::read(made.blob_path().unwrap()).unwrap(), b"taken");
        store.gc(true, 0.0, None).unwrap();
        assert!(store.lookup(&made.action_key, &session).unwrap().hit);
        assert!(children(&store.base.join("staging")).unwrap().is_empty());
    }

    /// The same while the body that is already there is compared.
    #[test]
    fn a_body_collected_while_it_is_compared_is_published_again() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let plain = BuildOptions::default();
        let made = |id: u32| {
            store
                .lookup_or_build(&json!({"a":id}), |p| build(p, b"same"), &session, &plain)
                .unwrap()
        };
        let blob = made(1).blob_path().unwrap().to_owned();
        let gone = blob.clone();
        BEFORE_BODY_COMPARE
            .with(|f| *f.borrow_mut() = Some(Box::new(move || fs::remove_file(gone).unwrap())));
        assert_eq!(made(2).blob_path().unwrap(), blob);
        assert_eq!(fs::read(&blob).unwrap(), b"same");
        assert!(BEFORE_BODY_COMPARE.with(|f| f.borrow().is_none()), "it was compared");
    }

    /// And when another build has put the body back by the time this one asks whether it is there.
    #[test]
    fn a_body_put_back_right_after_it_was_collected_is_compared_again() {
        let (root, store) = fixture();
        let session = store.session().unwrap();
        let plain = BuildOptions::default();
        let made = |id: u32| {
            store.lookup_or_build(&json!({"a":id}), |p| build(p, b"same"), &session, &plain)
        };
        let blob = made(1).unwrap().blob_path().unwrap().to_owned();
        let (goes, comes, copy) = (blob.clone(), blob.clone(), root.path().join("copy"));
        fs::copy(&blob, &copy).unwrap();
        BEFORE_BODY_COMPARE
            .with(|f| *f.borrow_mut() = Some(Box::new(move || fs::remove_file(goes).unwrap())));
        AFTER_BODY_COMPARE
            .with(|f| *f.borrow_mut() = Some(Box::new(move || fs::rename(copy, comes).unwrap())));
        assert_eq!(made(2).unwrap().blob_path().unwrap(), blob);
        assert!(AFTER_BODY_COMPARE.with(|f| f.borrow().is_none()), "the order was forced");
        assert_eq!(fs::read(&blob).unwrap(), b"same");
        // One that stays and is wrong is an error, and says which file.
        fs::set_permissions(&blob, fs::Permissions::from_mode(0o644)).unwrap();
        fs::write(&blob, "other").unwrap();
        let e = made(3).unwrap_err();
        assert!(e.message.contains(&blob.display().to_string()), "{e:?}");
    }

    #[test]
    fn a_failed_file_operation_names_the_path() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("absent/x.json");
        let named = |r: StoreResult<()>| {
            let e = r.unwrap_err();
            assert!(e.message.contains(p.to_str().unwrap()), "{e:?}");
        };
        named(fs::metadata(&p).map(drop).map_err(Into::into));
        named(fs::rename(&p, t.path().join("y")).map_err(Into::into));
        named(write_new(&p, b""));
        named(read(&p).map(drop));
        named(fsync_dir(&p));
        named(FileLock::acquire(&p, true).map(drop));
        named(remove_private_tree(&p));
        named(rename_noreplace(&p, &t.path().join("y")).map(drop));
        let e = fs::metadata(&p).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::NotFound, "callers still tell the kinds apart");
    }

    /// What a restored cell binds: one hold of the lock however many bodies, and all or none.
    #[test]
    fn many_references_are_bound_under_one_lock_and_all_or_none() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let plain = BuildOptions::default();
        let made: Vec<String> = (0..12)
            .map(|n| {
                let body = format!("body {n}");
                let d = json!({"n":n});
                store.lookup_or_build(&d, |p| build(p, body.as_bytes()), &session, &plain).unwrap().action_key
            })
            .collect();
        let consumers: Vec<String> = (0..12).map(|n| format!("cell-cache:{n}")).collect();
        let rows: Vec<(&str, &str)> =
            consumers.iter().map(String::as_str).zip(made.iter().map(String::as_str)).collect();
        let fresh = store.session().unwrap();
        let pins = || {
            let record = store.session_record(&fresh).unwrap();
            record["actions"].as_array().unwrap().len()
        };
        let holds = |f: &dyn Fn()| {
            let before = GC_HOLDS.with(|n| n.get());
            f();
            GC_HOLDS.with(|n| n.get()) - before
        };

        // One that is not there: nothing is bound, and nothing pinned.
        let mut bad = rows.clone();
        let absent = "f".repeat(64);
        bad[7].1 = &absent;
        assert!(store.bind_all("lane", &bad, &fresh).is_err());
        assert_eq!((store.list_refs("lane").unwrap().len(), pins()), (0, 0));
        assert_eq!(children(&store.base.join("refs")).unwrap().len(), 0, "no temporary file stays");
        // Two actions for one consumer make no sense; the same row twice does.
        assert!(store.bind_all("lane", &[rows[0], (rows[0].0, rows[1].1)], &fresh).is_err());
        store.bind_all("lane", &[rows[0], rows[0]], &fresh).unwrap();

        assert_eq!(holds(&|| store.bind_all("lane", &rows, &fresh).unwrap()), 1, "one is there already");
        let bound = store.list_refs("lane").unwrap();
        assert_eq!((bound.len(), pins()), (12, 12));
        for r in &bound {
            let n = consumers.iter().position(|c| r["consumer"] == **c).unwrap();
            assert_eq!(r["action_key"], *made[n]);
        }
        assert_eq!(holds(&|| store.bind_all("lane", &rows, &fresh).unwrap()), 1, "all are there");
        store.bind_all("lane", &[], &fresh).unwrap();
        // They hold what they name.
        assert_eq!(store.gc(true, 0.0, None).unwrap()["actions"], json!([]));
    }

    /// Not a check: prints how long `gc.lock` is held, one by one and in one go.
    /// `cargo test --release -- --ignored --nocapture how_long_a_bind_holds`
    #[test]
    #[ignore = "a measurement"]
    fn how_long_a_bind_holds_the_lock() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let plain = BuildOptions::default();
        let keys: Vec<String> = (0..1000)
            .map(|n| {
                let body = format!("body {n}").repeat(100);
                let made = store.lookup_or_build(&json!({"n":n}), |p| build(p, body.as_bytes()), &session, &plain);
                made.unwrap().action_key
            })
            .collect();
        // 27 is the most bodies a cell had on 2026-12-27; a lane's session pins some 1,300 actions.
        for many in [12, 27, 200] {
            for pinned in [0, 700] {
                let bind = |tag: &str, step: usize| {
                    let fresh = store.session().unwrap();
                    let before: Vec<&str> = keys[300..300 + pinned].iter().map(String::as_str).collect();
                    let gc = store.gc_lock().unwrap();
                    store.pin_all_locked(&fresh, before).unwrap();
                    drop(gc);
                    let names: Vec<String> = (0..many).map(|i| format!("{tag}-{many}-{pinned}-{i}")).collect();
                    let rows: Vec<_> = names.iter().map(String::as_str).zip(keys.iter().map(String::as_str)).collect();
                    HELD_FOR.with(|h| h.borrow_mut().clear());
                    let clock = std::time::Instant::now();
                    for part in rows.chunks(step) {
                        store.bind_all("lane", part, &fresh).unwrap();
                    }
                    let took = clock.elapsed();
                    let held = HELD_FOR.with(|h| h.borrow().clone());
                    (took, held.iter().sum::<std::time::Duration>(), held.iter().max().copied().unwrap())
                };
                // The first pass verifies the bodies and records that; it is not counted.
                bind("warm", many);
                let one = bind("one", 1);
                let all = bind("all", many);
                println!("{many} rows, {pinned} pinned before: one by one {:.0?}, held {:.1?}, longest {:.1?}; in one go {:.0?}, held {:.1?}", one.0, one.1, one.2, all.0, all.1);
            }
        }
    }

    /// `gc` takes a reference between the first read and the lock: it is written again, with the
    /// others untouched.
    #[test]
    fn a_reference_collected_while_many_are_bound_is_written_again() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let made = store
            .lookup_or_build(&json!({"a":1}), |p| build(p, b"x"), &session, &BuildOptions::default())
            .unwrap();
        let rows = [("one", made.action_key.as_str()), ("two", made.action_key.as_str())];
        store.bind_all("lane", &rows, &session).unwrap();
        let goes = store.ref_path("lane", "two").unwrap();
        let g = goes.clone();
        BEFORE_BIND_LOCK.with(|f| *f.borrow_mut() = Some(Box::new(move || fs::remove_file(g).unwrap())));
        store.bind_all("lane", &rows, &session).unwrap();
        assert!(goes.exists());
        assert_eq!(store.list_refs("lane").unwrap().len(), 2);
    }

    /// After a power loss a name must never be there without what it names, whoever made that:
    /// what is named is synced before the name appears.
    #[test]
    fn what_a_name_points_to_is_durable_before_the_name() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let plain = BuildOptions::default();
        let base = store
            .lookup_or_build(&json!({"base":1}), |p| build(p, b"body"), &session, &plain)
            .unwrap();
        let shard = base.blob_path().unwrap().parent().unwrap().file_name().unwrap().to_owned();
        let shard = format!("sync {}", shard.to_string_lossy());
        let events = || EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()));
        let before = |events: &[String], first: &str, then: &str| {
            let at = |what: &str| events.iter().position(|e| e == what);
            let (a, b) = (at(first), at(then));
            assert!(a.is_some() && b.is_some() && a < b, "{first} before {then}: {events:?}");
        };
        events();
        let top = |p: &Path| {
            let mut out = build(p, b"body")?; // Already there, perhaps not synced by its maker.
            out.dependency_actions = vec![base.action_key.clone()];
            Ok(out)
        };
        let top = store.lookup_or_build(&json!({"top":1}), top, &session, &plain).unwrap();
        let seen = events();
        before(&seen, &shard, "rename actions");
        before(&seen, "sync actions", "rename actions");
        store.bind("lane", "cell", &top.action_key, &session).unwrap();
        before(&events(), "sync actions", "rename refs");
    }

    /// An action that goes while a verifying build compares it is published, not an error.
    #[test]
    fn an_action_gone_during_its_verification_is_published() {
        let (_root, store) = fixture();
        let session = store.session().unwrap();
        let descriptor = json!({"a":1});
        let options =
            BuildOptions { verify: true, verify_once_per_session: false, require_verified: false };
        let made = store
            .lookup_or_build(&descriptor, |p| build(p, b"x"), &session, &BuildOptions::default())
            .unwrap();
        let manifest = store.action_path(&made.action_key).unwrap();
        let BeginBuild::Build(tx) = store.begin_build(&descriptor, &session, &options).unwrap()
        else {
            panic!("a verifying build compiles")
        };
        let built = build(&tx.scratch, b"x").unwrap();
        // Between the look without the lock and the one under it.
        let goes = manifest.clone();
        BEFORE_COMPARE_LOCK
            .with(|f| *f.borrow_mut() = Some(Box::new(move || fs::remove_file(goes).unwrap())));
        assert!(!store.finish_build(tx, built, &session).unwrap().hit);
        assert!(exists(&manifest));
        assert!(!exists(&store.base.join("quarantine").join(&made.action_key)));
        assert!(store.lookup(&made.action_key, &session).unwrap().hit);
    }

    /// Only what a power loss can leave is set aside: a lease that does not parse, of an earlier
    /// boot, that nobody holds. Any other one stops the collection before it removes anything.
    #[test]
    fn a_torn_lease_is_quarantined_only_when_no_running_build_can_own_it() {
        let (_root, store) = fixture();
        let mut session = store.session().unwrap();
        let made = store
            .lookup_or_build(&json!({"a":1}), |p| build(p, b"pinned"), &session, &BuildOptions::default())
            .unwrap();
        let lease = store.lease_path(&session.identifier).unwrap();
        let tear = |before_boot: bool| {
            unlink_missing(&lease).unwrap();
            fs::write(&lease, [0u8; 64]).unwrap();
            if before_boot {
                let at = UNIX_EPOCH + std::time::Duration::from_secs_f64(booted().unwrap() - 60.0);
                File::options().write(true).open(&lease).unwrap().set_modified(at).unwrap();
            }
        };
        tear(true);
        assert_eq!(store.gc(true, 0.0, None).unwrap_err().kind, "CorruptStore", "its lock is held");
        assert!(made.blob_path().unwrap().exists() && lease.exists());
        session.abandon();
        tear(false);
        assert_eq!(store.gc(true, 0.0, None).unwrap_err().kind, "CorruptStore", "from this boot");
        assert!(made.blob_path().unwrap().exists() && lease.exists());
        tear(true);
        assert_eq!(store.gc(false, 0.0, None).unwrap()["torn_leases"], json!([lease]));
        assert!(lease.exists(), "a dry run moves nothing");
        store.gc(true, 0.0, None).unwrap();
        assert!(!lease.exists());
        let kept = children(&store.base.join("quarantine")).unwrap();
        assert_eq!(kept.iter().map(|p| fs::read(p).unwrap()).collect::<Vec<_>>(), [vec![0u8; 64]]);
    }

    /// `gc` without grace, over and over, against processes that publish, bind, look up, rebind and
    /// release: what a session pinned or a reference names is never gone, also when some are
    /// killed at any point.
    #[test]
    fn gc_never_takes_what_eight_processes_use_while_some_are_killed() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("store");
        let store = Store::new(&path).unwrap();
        let spawn = |n: usize| {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "artifact_store::tests::consumer_worker", "--ignored"])
                .env("VIBEOS_STORE_TEST_WORKER", format!("{n}"))
                .env("VIBEOS_STORE_TEST_CRASH_ROOT", &path)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let mut steady: Vec<_> = (0..6).map(spawn).collect();
        let (mut collections, mut killed, mut next) = (0, 0, 6);
        let mut victims = [spawn(100), spawn(101)];
        while steady.iter_mut().any(|c| c.try_wait().unwrap().is_none()) {
            store.gc(true, 0.0, None).unwrap();
            collections += 1;
            // Kills land wherever the victim is: a different number of collections each time.
            if collections % (3 + killed % 5) == 0 {
                let v = &mut victims[killed % 2];
                let _ = v.kill();
                v.wait().unwrap();
                *v = spawn(100 + next);
                (killed, next) = (killed + 1, next + 1);
            }
        }
        for v in &mut victims {
            let _ = v.kill();
            v.wait().unwrap();
        }
        for (n, c) in steady.iter_mut().enumerate() {
            assert!(c.wait().unwrap().success(), "consumer {n} lost something it used");
        }
        assert!(collections > 20 && killed > 4, "{collections} collections, {killed} killed");
        // Everything still referenced is whole, and nothing else is left.
        store.gc(true, 0.0, None).unwrap();
        let refs = read_refs(&store).unwrap();
        for (_, r) in &refs {
            store.verify_tree(r["action_key"].as_str().unwrap()).unwrap();
        }
        let held: BTreeSet<_> = refs.iter().map(|(_, r)| r["action_key"].as_str().unwrap()).collect();
        assert_eq!(sorted_json(&store.base.join("actions")).unwrap().len(), held.len());
        assert!(sorted_json(&store.base.join("leases")).unwrap().is_empty());
    }

    #[test]
    #[ignore = "subprocess; invoked by gc_never_takes_what_eight_processes_use_while_some_are_killed"]
    fn consumer_worker() {
        let root = std::env::var_os("VIBEOS_STORE_TEST_CRASH_ROOT").expect("private test root");
        let me: usize = std::env::var("VIBEOS_STORE_TEST_WORKER").unwrap().parse().unwrap();
        let store = Store::new(Path::new(&root)).unwrap();
        for round in 0..12 {
            let session = store.session().unwrap();
            let mut keys = vec![];
            for i in 0..5 {
                // Every action is wanted by several processes, and two share each body.
                let id = (me + round * 7 + i * 3) % 40;
                let body = format!("body {}", id / 2);
                let made = store
                    .lookup_or_build(
                        &json!({"shared":id}),
                        |p| build(p, body.as_bytes()),
                        &session,
                        &BuildOptions::default(),
                    )
                    .unwrap();
                assert_eq!(fs::read(made.blob_path().unwrap()).unwrap(), body.as_bytes());
                let (lane, consumer) = (format!("lane-{me}"), format!("cell-{i}"));
                store.bind(&lane, &consumer, &made.action_key, &session).unwrap();
                let again = store.lookup(&made.action_key, &session).unwrap();
                assert_eq!(fs::read(again.blob_path().unwrap()).unwrap(), body.as_bytes());
                if (round + i) % 4 == 0 {
                    let guard = store.consumer_guard(&lane, &consumer).unwrap();
                    store.release_ref(&lane, &consumer, &guard).unwrap();
                    // Released, but still pinned by this session.
                    store.lookup(&made.action_key, &session).unwrap();
                }
                keys.push((format!("many-{i}"), made.action_key));
            }
            // What a restored cell does, by a session that has pinned nothing yet.
            let rows: Vec<(&str, &str)> = keys.iter().map(|(c, k)| (c.as_str(), k.as_str())).collect();
            let restoring = store.session().unwrap();
            store.bind_all(&format!("cells-{me}"), &rows, &restoring).unwrap();
            drop(session);
            for (_, k) in &keys {
                let h = store.lookup(k, &restoring).unwrap();
                fs::read(h.blob_path().unwrap()).unwrap();
            }
        }
    }

    /// Killed after the first of three renames: one reference is there and whole, no temporary
    /// file is in the way, the collection still works, and the next bind adds the others.
    #[test]
    fn a_bind_that_is_killed_halfway_harms_nothing_and_the_next_one_completes_it() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("store");
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "artifact_store::tests::bind_crash_worker", "--ignored"])
            .env("VIBEOS_STORE_TEST_CRASH_ROOT", &path)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(74));
        let store = Store::new(&path).unwrap();
        let left = store.list_refs("lane").unwrap();
        assert_eq!(left.len(), 1);
        store.verify_tree(left[0]["action_key"].as_str().unwrap()).unwrap();
        let report = store.gc(true, 3600.0, None).unwrap();
        assert_eq!((&report["actions"], &report["stale_leases"].as_array().unwrap().len()), (&json!([]), &1));
        let session = store.session().unwrap();
        let k = left[0]["action_key"].as_str().unwrap();
        store.bind_all("lane", &[("one", k), ("two", k), ("three", k)], &session).unwrap();
        assert_eq!(store.list_refs("lane").unwrap().len(), 3);
    }

    #[test]
    #[ignore = "subprocess; invoked by a_bind_that_is_killed_halfway"]
    fn bind_crash_worker() {
        let root = std::env::var_os("VIBEOS_STORE_TEST_CRASH_ROOT").expect("private test root");
        let store = Store::new(Path::new(&root)).unwrap();
        let session = store.session().unwrap();
        let made = store
            .lookup_or_build(&json!({"a":1}), |p| build(p, b"x"), &session, &BuildOptions::default())
            .unwrap();
        CRASH_AFTER_REF.with(|v| v.set(true));
        let k = made.action_key.as_str();
        let _ = store.bind_all("lane", &[("one", k), ("two", k), ("three", k)], &session);
        panic!("crash hook did not exit");
    }

    #[test]
    #[ignore = "subprocess crash worker; invoked by publication_crash_exposes_no_index"]
    fn crash_worker() {
        let root = std::env::var_os("VIBEOS_STORE_TEST_CRASH_ROOT").expect("private test root");
        let store = Store::new(Path::new(&root)).unwrap();
        let session = store.session().unwrap();
        CRASH_AFTER_BLOB.with(|v| v.set(true));
        store
            .lookup_or_build(
                &json!({"crash":true}),
                |p| build(p, b"orphan from crashed publisher"),
                &session,
                &BuildOptions::default(),
            )
            .unwrap();
        panic!("crash hook did not exit");
    }

    /// A build that finishes removes its stage without the collection's lock (2026-12-27: `gc`
    /// failed with ENOENT, and a failed one keeps the next away for 6 hours).
    #[test]
    fn a_stage_that_its_build_removes_meanwhile_does_not_stop_the_collection() {
        let (_root, store) = fixture();
        let staging = store.base.join("staging");
        let stage = |name: &str, producer: &str| {
            let dir = staging.join(name);
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("producer.json"), producer).unwrap();
            dir
        };
        let after_list = |f: Box<dyn FnOnce()>| AFTER_STAGE_LIST.with(|h| *h.borrow_mut() = Some(f));
        // Gone whole, and half gone: `remove_dir_all` has unlinked the producer, not the folder.
        let (whole, half) = (stage("a", "{}"), stage("b", "{}"));
        let (w, h) = (whole.clone(), half.clone());
        after_list(Box::new(move || {
            fs::remove_dir_all(w).unwrap();
            fs::remove_file(h.join("producer.json")).unwrap();
        }));
        let report = store.gc(true, 0.0, None).unwrap();
        assert!(AFTER_STAGE_LIST.with(|h| h.borrow().is_none()));
        assert_eq!(report["staging"], json!([]));
        assert!(!whole.exists() && half.exists());
        // Gone between that look and the question for the action's lock, which is free by then.
        let late = stage(&format!("{}-{}", "0".repeat(64), "1".repeat(32)), "{}");
        let l = late.clone();
        BEFORE_STAGE_LOCK.with(|h| {
            *h.borrow_mut() = Some(Box::new(move || {
                let _ = fs::remove_dir_all(l);
            }))
        });
        // The only stage left, so the hook's one run is for it.
        fs::remove_dir_all(&half).unwrap();
        let report = store.gc(true, 0.0, None).unwrap();
        assert!(!late.exists() && BEFORE_STAGE_LOCK.with(|h| h.borrow().is_none()));
        assert_eq!((&report["staging"], &report["torn_stages"]), (&json!([]), &json!([])));
        // A file among the stages is still an error.
        fs::write(staging.join("d"), "").unwrap();
        assert!(store.gc(true, 0.0, None).unwrap_err().message.contains("non-directory"));
    }

    /// Killed between making its stage and a whole producer.json: collected once the action's
    /// lock is free and the grace is over, but only under a name `stage` gives.
    #[test]
    fn a_stage_with_a_torn_or_missing_producer_is_collected_when_its_build_is_gone() {
        let (_root, store) = fixture();
        let staging = store.base.join("staging");
        let k = "0".repeat(64);
        let stage = |name: &str, producer: Option<&str>| {
            let dir = staging.join(name);
            fs::create_dir(&dir).unwrap();
            if let Some(p) = producer {
                fs::write(dir.join("producer.json"), p).unwrap();
            }
            dir
        };
        let ours = |n: char| format!("{k}-{}", n.to_string().repeat(32));
        let stages = [
            stage(&ours('1'), None),
            stage(&ours('2'), Some("")),
            stage(&ours('3'), Some("{\"action_key\":\"00")),
        ];
        let torn = |r: Value| r["torn_stages"].as_array().unwrap().len();
        let building = FileLock::acquire(&store.action_lock(&k).unwrap(), true).unwrap().unwrap();
        assert_eq!(torn(store.gc(true, 0.0, None).unwrap()), 0, "its build may be writing");
        drop(building);
        assert_eq!(torn(store.gc(true, 3600.0, None).unwrap()), 0, "within the grace");
        // The folder is old, its producer is not: the newer one counts.
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        for s in &stages {
            File::open(s).unwrap().set_modified(old).unwrap();
        }
        let report = store.gc(false, 3600.0, None).unwrap();
        assert_eq!(report["torn_stages"], json!([stages[0]]));
        let report = store.gc(true, 0.0, None).unwrap();
        assert_eq!(report["torn_stages"], json!(stages));
        assert_eq!(report["staging"], json!([]), "counted apart");
        assert!(stages.iter().all(|s| !s.exists()));

        // Whole but wrong, or torn under another name: not understood, so it stops there.
        let theirs = |key: &str, schema: &str| {
            let p = json!({"schema":schema,"action_key":key,"owner":owner().unwrap()});
            String::from_utf8(canonical(&p).unwrap()).unwrap()
        };
        for (name, producer) in [
            (ours('4'), theirs(&k, "another")),
            (ours('5'), theirs(&"1".repeat(64), SCHEMA)),
            (format!("{k}-1"), String::new()),
            ("x".to_owned(), "{".to_owned()),
        ] {
            let dir = stage(&name, Some(&producer));
            assert!(store.gc(true, 0.0, None).is_err(), "{name}");
            assert!(dir.exists());
            fs::remove_dir_all(dir).unwrap();
        }
        // Another name and no producer: left alone, as before.
        let other = stage("y", None);
        assert_eq!(torn(store.gc(true, 0.0, None).unwrap()), 0);
        assert!(other.exists());
    }

    #[test]
    fn publication_crash_exposes_no_index_and_gc_recovers_without_waiting() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("store");
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "artifact_store::tests::crash_worker",
                "--ignored",
            ])
            .env("VIBEOS_STORE_TEST_CRASH_ROOT", &path)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(73));
        let store = Store::new(&path).unwrap();
        assert!(!store
            .action_path(&action_key(&json!({"crash":true})).unwrap())
            .unwrap()
            .exists());
        let report = store.gc(true, 0.0, None).unwrap();
        assert_eq!(report["staging"].as_array().unwrap().len(), 1);
        assert_eq!(report["stale_leases"].as_array().unwrap().len(), 1);
        assert_eq!(report["blobs"].as_array().unwrap().len(), 1);
    }
}
