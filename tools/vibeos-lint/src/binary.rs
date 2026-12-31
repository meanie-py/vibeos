//! Post-link plugins share checked, content-addressed extraction, never verdicts.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::HashMap,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

mod bindall;
mod boot_drivers;
pub(crate) mod cohab;
mod drift;
mod flex;
mod freeldr;
mod import_shadows;
mod imports;
mod ir;
mod lost_fns;
mod mem_calls;
mod sacred;
mod shim_members;
mod sign_compare;
mod simple;
mod ud2;
mod unwind;
mod warnings;
pub use warnings::prove_store_owners;
mod wide_strings;
mod wow64_layer;

pub const RULES: &[&str] = &[
    "freeldr_size",
    "scan_ud2",
    "sacred_primitives",
    "rust_ub_deny",
    "scan_self_recursive",
    "scan_mem_self_calls",
    "scan_flex_array_panic",
    "scan_export_thunks",
    "scan_xchg_ebx_deref",
    "scan_unresolved_imports",
    "boot_drivers_installed",
    "wow64_layer_binding",
    "committed_drift",
    "verify_layout",
    "verify_cohab_coverage",
    "verify_arm64_unwind",
    "lint_wide_strings",
    "scan_bind_all_matches",
    "scan_captures",
    "scan_ir_mismatch",
    "scan_sign_compare_minmax",
    "scan_lost_functions",
    "scan_dropped_shim_members",
    "scan_import_shadows",
];
pub const STAGING: &[&str] = &[
    "boot/stripped",
    "boot/ramdisk",
    "boot/ramdisk-overlay",
    "livecd",
    "bootcd",
    "CMakeFiles",
    "host-tools",
];
pub const SUFFIXES: &[&str] = &[".sys", ".dll", ".exe", ".drv"];
pub const BASIS: &str = "build tree (the livecd DAG re-rolls every shipped binary each build)";
type Cached = Arc<Mutex<()>>;
#[derive(Default, Debug, Clone)]
pub struct CheckOutput {
    pub stdout: String,
    pub stderr: String,
    pub returncode: i32,
    /// What the rule read, for `judge`. A rule in `COUNTED` that passes must say.
    pub coverage: Option<Coverage>,
}
/// How many files a rule read, and the names of those it was to read and could not find.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct Coverage {
    pub read: usize,
    pub missing: Vec<String>,
}
impl CheckOutput {
    #[must_use]
    pub fn reading(mut self, read: usize, missing: Vec<String>) -> Self {
        self.coverage = Some(Coverage { read, missing });
        self
    }
    pub fn new(stdout: String, returncode: i32) -> Self {
        Self {
            stdout,
            returncode,
            stderr: String::new(),
            coverage: None,
        }
    }
}
pub struct BinaryContext {
    pub root: PathBuf,
    pub build_dir: PathBuf,
    pub arch: String,
    pub inputs: Vec<PathBuf>,
    pub target: String,
    pub packages: Vec<String>,
    pub include_declarations: bool,
    /// `lint --update-baseline`: a rule with its own baseline rewrites this arch's entries.
    pub update_baseline: bool,
    pub crates: Vec<String>,
    /// Where extraction records and findings memos live (`default_facts`).
    pub facts: PathBuf,
    commands: Mutex<HashMap<String, Cached>>,
    digests: Mutex<HashMap<PathBuf, (Stamp, String)>>,
    /// Names looked up through PATH by `executable_or_file`, found or not.
    tools: Mutex<HashMap<String, Option<PathBuf>>>,
}
struct Extraction {
    tool: PathBuf,
    key: String,
    snapshots: Vec<(PathBuf, PathBuf, Stamp)>,
    /// (placeholder, the argument as given) for each input the key holds by content alone.
    named: Vec<(String, String)>,
}

thread_local! {
    /// The extractions a findings memo's computation made on this thread (`BinaryContext::memo`).
    static RECORDING: RefCell<Option<Vec<Value>>> = const { RefCell::new(None) };
}

/// The source identity of a rule's per-binary computation: the rule's own module plus what
/// every rule shares (this file, `regexes.rs`, the crate lockfile). A rule calling into
/// another module must add it (`memo_rules_cover_their_modules` enforces it).
///
/// A file's closing test module is left out: it cannot change a finding, and a one-word
/// edit to a test here made every lane rescan every binary (35% of a day's 18,628 recorded
/// findings repeated a known rule and content, with the same result each time, 2026-12-21).
pub(crate) fn rule_identity(rule: &[(&str, &[u8])]) -> String {
    let shared: [(&str, &[u8]); 3] = [
        ("binary.rs", include_bytes!("binary.rs")),
        ("regexes.rs", include_bytes!("regexes.rs")),
        ("Cargo.lock", include_bytes!("../Cargo.lock")),
    ];
    let hashes: std::collections::BTreeMap<&str, String> = shared
        .iter()
        .chain(rule)
        .map(|(name, bytes)| (*name, hex(without_tests(bytes))))
        .collect();
    hex(json!(hashes).to_string())
}

/// A linker symbol without its decoration (`decorated`: as an `arch` image spells it), and a
/// Rust one as its path, whichever way the compiler mangled it.
pub(crate) fn normalize_symbol(mut s: String, arch: &str, decorated: bool) -> String {
    if decorated && arch == "i386" && (s.starts_with('_') || s.starts_with('@')) {
        s.remove(0);
    }
    if let Some(i) = s.rfind('@') {
        if s[i + 1..].bytes().all(|b| b.is_ascii_digit()) && i + 1 < s.len() {
            s.truncate(i);
        }
    }
    if let Some(i) = s.rfind(".llvm.") {
        if s[i + 6..].bytes().all(|b| b.is_ascii_digit()) {
            s.truncate(i);
        }
    }
    // The path a Rust symbol stands for, without hashes: the same from either mangling.
    // Only the new one writes a type's own method as `<krate::Type>::method`.
    match rustc_demangle::try_demangle(&s) {
        Ok(name) => crate::regexes::cached(r"^<([^<> ]+)>::")
            .expect("valid regex")
            .replace(&format!("{name:#}"), "$1::")
            .into_owned(),
        Err(_) => s,
    }
}

/// `source` up to its `#[cfg(test)] mod tests { ... }`, when that module is the last thing
/// in the file; the whole of it otherwise, so code after a test module always counts.
fn without_tests(source: &[u8]) -> &[u8] {
    let Ok(text) = std::str::from_utf8(source) else {
        return source;
    };
    let Some(at) = text.find("\n#[cfg(test)]\nmod tests {\n") else {
        return source;
    };
    match text[at..].find("\n}\n") {
        Some(end) if text[at + end + 3..].trim().is_empty() => &source[..at],
        _ => source,
    }
}

/// `VIBEOS_LINT_FINDINGS_CACHE=0` recomputes every finding (the equivalence switch).
pub fn findings_cache_enabled() -> bool {
    std::env::var("VIBEOS_LINT_FINDINGS_CACHE").as_deref() != Ok("0")
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Stamp {
    len: u64,
    modified: std::time::SystemTime,
    inode: u64,
    device: u64,
    ctime: (i64, i64),
}
pub(crate) fn stamp(p: &Path) -> Result<Stamp, String> {
    use std::os::unix::fs::MetadataExt;
    let m = fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(Stamp {
        len: m.len(),
        modified: m.modified().map_err(|e| e.to_string())?,
        inode: m.ino(),
        device: m.dev(),
        ctime: (m.ctime(), m.ctime_nsec()),
    })
}
impl Stamp {
    pub(crate) fn record(&self) -> Value {
        let mtime = self
            .modified
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos().to_string())
            .unwrap_or_default();
        json!([self.len, mtime, self.inode, self.device, self.ctime.0, self.ctime.1])
    }
    /// Changed so recently that a rewrite in the same clock tick, at the same length, would
    /// leave the stamp as it is: such a file's digest is not persisted (git's racy-clean rule).
    pub(crate) fn racy(&self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(i64::MAX);
        let mtime = self
            .modified
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(i64::MAX);
        now - self.ctime.0.max(mtime) < 2
    }
}
fn hex(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes.as_ref()))
}
pub fn executable(name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let paths = if name.contains('/') {
        vec![PathBuf::from(name)]
    } else {
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|d| d.join(name))
            .collect()
    };
    paths
        .into_iter()
        .find(|p| p.is_file() && fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o111 != 0))
}
/// Records unused for this many days are evicted (`VIBEOS_BINARY_CACHE_DAYS`).
const CACHE_DAYS: f64 = 7.0;
/// Then oldest-first down to this many GiB (`VIBEOS_BINARY_CACHE_GIB`). One store serves
/// every worktree; each used to keep its own, capped at 8.
/// Of 739,148 hits in a day 17 were on records that 16 GiB would have dropped, 22,580 with 10
/// (2026-12-27, a Sunday).
const CACHE_GIB: f64 = 16.0;

/// Stands for the worktree root in every key and record, so a store serves every worktree:
/// lanes link byte-identical images (1,496 of 1,642 i386 images, at commits 318 files apart,
/// 2026-12-20), but each keyed and filed its records under its own path, so a new, seeded or
/// trimmed lane disassembled everything again (979 s against 43 s warm).
const ROOT_TOKEN: &str = "@@vibeos-worktree@@";
/// Text holding this was not written by `portable`/`portable_out` and is never stored.
const TOKEN_PREFIX: &str = "@@vibeos-";

/// The host's one store: `VIBEOS_BINARY_FACTS_DIR`, else `~/.cache/vibeos/binary-facts`.
/// Unit tests keep theirs inside their fixture root.
fn default_facts(root: &Path) -> PathBuf {
    let local = root.join(".cache/binary-facts-rust");
    if cfg!(test) {
        return local;
    }
    if let Some(dir) = std::env::var_os("VIBEOS_BINARY_FACTS_DIR").filter(|d| !d.is_empty()) {
        return dir.into();
    }
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map_or(local, |h| Path::new(&h).join(".cache/vibeos/binary-facts"))
}

fn env_f64(name: &str, default: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(default)
}

/// Drop the small records (digests, findings) unused for `CACHE_DAYS`: a rule or build change
/// leaves its old ones behind. One slice of them an hour, for the whole host: the directories
/// hold a million files, and a process that noted one new digest used to look at each of them,
/// 20 to 60 s after every build (2026-12-26).
fn sweep_small(dir: &Path, slices: u64, gib: f64) {
    let now = std::time::SystemTime::now();
    if !sweep_is_due(dir) {
        return;
    }
    let max_age =
        Duration::from_secs_f64(env_f64("VIBEOS_BINARY_CACHE_DAYS", CACHE_DAYS) * 86400.0);
    let hour = now.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() / 3600;
    sweep_slice(dir, now, max_age, (gib * f64::from(1 << 30)) as u64, slices, hour % slices);
}
/// All slices take 64 hours, which is little beside `CACHE_DAYS`.
const SWEEP_SLICES: u64 = 64;
/// Findings have a size limit too, as each version of a module has its own: about 56,000 versions
/// a day, some 1.4 GiB (estimate, 2026-12-28). The limit binds a slice when its turn comes, hence
/// about once a day; 25 and not 24, or a slice would always come at the same hour of the day.
const FINDINGS_SLICES: u64 = 25;
/// `VIBEOS_BINARY_FINDINGS_GIB`, in space on disk: most records are far smaller than a block.
const FINDINGS_GIB: f64 = 4.0;

/// The names are hashes, so their first byte divides them evenly. Whatever has another name (a
/// dead writer's `.tmp`) is in every slice.
/// Goes: what is unused for `max_age`, then the oldest until the slice fits its share of `cap`.
fn sweep_slice(
    dir: &Path,
    now: std::time::SystemTime,
    max_age: Duration,
    cap: u64,
    slices: u64,
    slice: u64,
) {
    use std::os::unix::fs::MetadataExt;
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut kept = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        let first = name.get(..2).and_then(|n| u64::from_str_radix(n, 16).ok());
        if name == ".swept" || first.is_some_and(|n| n % slices != slice) {
            continue;
        }
        let Ok(m) = e.metadata() else { continue };
        let modified = m.modified().unwrap_or(now);
        if now.duration_since(modified).unwrap_or_default() > max_age {
            let _ = fs::remove_file(e.path());
        } else if first.is_some() {
            kept.push((modified, m.blocks() * 512, e.path()));
        }
    }
    let share = (0..256).filter(|n| n % slices == slice).count() as u64;
    let cap = cap / 256 * share;
    let mut total: u64 = kept.iter().map(|k| k.1).sum();
    kept.sort();
    for (_, size, path) in kept {
        if total <= cap {
            break;
        }
        // A reader that misses it computes it again.
        let _ = fs::remove_file(path);
        total -= size;
    }
}

/// Whether nobody has swept `cache` for an hour (its `.swept` stamp); if so, the caller does.
fn sweep_is_due(cache: &Path) -> bool {
    let stamp = cache.join(".swept");
    let due = fs::metadata(&stamp)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_none_or(|age| age > Duration::from_secs(3600));
    due && File::create(&stamp).is_ok()
}

/// Sweep at most hourly per cache (a `.swept` stamp), so a check's hundreds of lint
/// processes do not each walk the directory.
fn sweep_if_due(cache: &Path) {
    if !sweep_is_due(cache) {
        return;
    }
    let days = env_f64("VIBEOS_BINARY_CACHE_DAYS", CACHE_DAYS);
    let gib = env_f64("VIBEOS_BINARY_CACHE_GIB", CACHE_GIB);
    let _ = sweep_cache(
        cache,
        std::time::SystemTime::now(),
        Duration::from_secs_f64(days * 86400.0),
        (gib * 1024.0 * 1024.0 * 1024.0) as u64,
    );
}

/// Bound the binary facts cache: drop records unused for `max_age`, then the oldest until
/// the rest fit `cap` bytes. A record whose per-key lock is held (in use) is skipped.
/// Every record is a pure function of its key, so an evicted one is recomputed on demand.
/// Returns (records removed, bytes freed).
pub(crate) fn sweep_cache(
    cache: &Path,
    now: std::time::SystemTime,
    max_age: Duration,
    cap: u64,
) -> std::io::Result<(usize, u64)> {
    let mut records: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
    for e in fs::read_dir(cache)?.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(m) = e.metadata() else { continue };
        let modified = m.modified().unwrap_or(now);
        let old = now.duration_since(modified).unwrap_or_default();
        if name.ends_with(".json.zst") {
            records.push((modified, m.len(), p));
        } else if (name.starts_with('.') && name.ends_with(".tmp"))
            && old > Duration::from_secs(86400)
        {
            let _ = fs::remove_file(&p); // a writer that died mid-record
        } else if name.ends_with(".lock")
            && old > Duration::from_secs(86400)
            && !cache.join(name.replace(".lock", ".json.zst")).exists()
        {
            let _ = fs::remove_file(&p); // a lock whose record is gone
        }
    }
    records.sort(); // oldest first
    let mut total: u64 = records.iter().map(|r| r.1).sum();
    let (mut removed, mut freed) = (0, 0);
    for (modified, len, path) in records {
        let stale = now.duration_since(modified).unwrap_or_default() > max_age;
        if !stale && total <= cap {
            break; // sorted oldest-first: nothing later is stale either
        }
        let lock_path = PathBuf::from(path.to_string_lossy().replace(".json.zst", ".lock"));
        let lock = File::options().create(true).append(true).open(&lock_path)?;
        if lock.try_lock().is_err() {
            continue; // being read or written right now
        }
        if fs::remove_file(&path).is_ok() {
            removed += 1;
            freed += len;
            total -= len;
        }
        let _ = fs::remove_file(&lock_path);
    }
    Ok((removed, freed))
}

impl BinaryContext {
    pub fn new(root: PathBuf, build_dir: PathBuf, arch: String) -> Self {
        let facts = default_facts(&root);
        Self {
            root,
            build_dir,
            arch,
            inputs: Vec::new(),
            target: "x86_64-pc-windows-gnu".into(),
            packages: Vec::new(),
            include_declarations: false,
            update_baseline: false,
            crates: Vec::new(),
            facts,
            commands: Mutex::new(HashMap::new()),
            digests: Mutex::new(HashMap::new()),
            tools: Mutex::default(),
        }
    }
    /// `text` with this worktree's root replaced by `ROOT_TOKEN`; None when the text holds
    /// the token already, which then could not be told from a root and is not stored.
    fn portable(&self, text: &str) -> Option<String> {
        if text.contains(TOKEN_PREFIX) {
            return None;
        }
        Some(self.rooted(text))
    }
    /// `text` with the root replaced, unchecked (`portable` checks).
    fn rooted(&self, text: &str) -> String {
        let root = self.root.to_string_lossy();
        if root.is_empty() {
            return text.to_owned();
        }
        text.replace(&format!("{root}/"), &format!("{ROOT_TOKEN}/"))
    }
    /// The inverse of `portable`, for this worktree.
    fn local(&self, text: &str) -> String {
        text.replace(&format!("{ROOT_TOKEN}/"), &format!("{}/", self.root.to_string_lossy()))
    }
    /// A tool's output as stored: each input it was named by replaced with that input's
    /// placeholder (longest first, so no path rewrites part of another), then the root.
    fn portable_out(&self, text: &str, named: &[(String, String)]) -> Option<String> {
        if text.contains(TOKEN_PREFIX) {
            return None;
        }
        let mut order: Vec<&(String, String)> = named.iter().collect();
        order.sort_by_key(|(_, given)| std::cmp::Reverse(given.len()));
        let mut out = text.to_owned();
        for (placeholder, given) in order {
            out = out.replace(given.as_str(), placeholder);
        }
        Some(self.rooted(&out))
    }
    /// The inverse of `portable_out`, with THIS caller's paths.
    fn local_out(&self, text: &str, named: &[(String, String)]) -> String {
        let mut out = text.to_owned();
        for (placeholder, given) in named {
            out = out.replace(placeholder.as_str(), given);
        }
        self.local(&out)
    }
    /// A key part: `portable`, or the text itself when it cannot be (the key then is this
    /// worktree's alone, which is safe).
    fn keyed(&self, text: &str) -> String {
        self.portable(text).unwrap_or_else(|| text.to_owned())
    }
    pub fn objdump(&self) -> String {
        let p = self.root.join(".build-tools/llvm-mingw/bin/llvm-objdump");
        if p.is_file() {
            p.to_string_lossy().into()
        } else {
            "llvm-objdump".into()
        }
    }
    fn digest(&self, p: &Path) -> Result<(PathBuf, Stamp, String), String> {
        let resolved = fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let initial = stamp(&resolved)?;
        if let Some((s, d)) = self.digests.lock().unwrap().get(&resolved) {
            if *s == initial {
                return Ok((resolved, initial, d.clone()));
            }
        }
        // A digest recorded by an earlier run, while the file's stamp is unchanged: a warm
        // lint otherwise re-reads every image to check its memos, which after a build under
        // load came from disk (113 s of a 2.3 s scan, 2026-12-20).
        let persisted = findings_cache_enabled().then(|| {
            let dir = self.facts.join("digests-v1");
            dir.join(format!("{}.json", hex(resolved.to_string_lossy().as_bytes())))
        });
        if let Some(path) = &persisted {
            let known = fs::read_to_string(path)
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .filter(|v| v["path"] == resolved.to_string_lossy().as_ref())
                .filter(|v| v["stamp"] == initial.record())
                .and_then(|v| v["sha256"].as_str().map(str::to_owned))
                .filter(|d| d.len() == 64);
            if let Some(d) = known {
                self.digests
                    .lock()
                    .unwrap()
                    .insert(resolved.clone(), (initial.clone(), d.clone()));
                return Ok((resolved, initial, d));
            }
        }
        let mut hash = Sha256::new();
        let mut f = File::open(&resolved).map_err(|e| e.to_string())?;
        let mut buf = [0; 65536];
        loop {
            let n = f.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        if stamp(&resolved)? != initial {
            return Err(format!("input changed while hashing: {}", p.display()));
        }
        let d = format!("{:x}", hash.finalize());
        if let Some(path) = persisted.filter(|_| !initial.racy()) {
            let dir = path.parent().unwrap();
            if fs::create_dir_all(dir).is_ok() {
                static SWEPT: std::sync::Once = std::sync::Once::new();
                SWEPT.call_once(|| sweep_small(dir, SWEEP_SLICES, f64::MAX));
                let tmp = dir.join(format!(
                    ".{}.{}.{:?}.tmp",
                    path.file_stem().unwrap().to_string_lossy(),
                    std::process::id(),
                    std::thread::current().id()
                ));
                let record = json!({"path": resolved, "stamp": initial.record(), "sha256": d});
                if fs::write(&tmp, record.to_string()).is_ok() {
                    let _ = fs::rename(&tmp, &path); // a lost write only costs a re-hash
                }
                let _ = fs::remove_file(&tmp);
            }
        }
        self.digests
            .lock()
            .unwrap()
            .insert(resolved.clone(), (initial.clone(), d.clone()));
        Ok((resolved, initial, d))
    }
    /// The content-addressed key of one extraction: the tool's bytes, its args, every input
    /// file's content and the env. Shared by `command` and by findings-cache validation.
    fn extraction(&self, program: &str, args: &[String]) -> Result<Extraction, String> {
        let tool =
            executable(program).ok_or_else(|| format!("cannot resolve executable: {program}"))?;
        // The cached value is the TOOL's stdout, so the key is the tool, its args, every
        // input's content and the env, and NOT this binary: keying on current_exe() made
        // every vibeos-lint rebuild (each merge touching it) miss the whole cache and write
        // a second copy of it (one no-op rebuild: +607 records; fleet ~300G, 2026-11-29).
        // Inputs are keyed by content and file name, not by where they sit: lanes, and the
        // cells of one lane, hold byte-identical copies at different paths (3,977 per-cell
        // implib archives on i386 alone, rustconv-speedrun 2026-12-20). An argument naming
        // one becomes a placeholder, in the key and in the stored output. Only path-like
        // arguments (with a '/'): a bare name could match unrelated output text.
        let file = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
        let (_, tool_stamp, tool_digest) = self.digest(&tool)?;
        let mut snapshots = vec![(tool.clone(), fs::canonicalize(&tool).map_err(|e| e.to_string())?, tool_stamp)];
        let mut identities = vec![json!(["tool", file(&tool), tool_digest])];
        let mut named = Vec::new();
        let mut key_args = Vec::new();
        for arg in args {
            let p = PathBuf::from(arg);
            let p = if p.is_absolute() { p } else { self.root.join(p) };
            if !p.is_file() {
                key_args.push(self.keyed(arg));
                continue;
            }
            let (resolved, s, d) = self.digest(&p)?;
            if arg.contains('/') {
                let placeholder = format!("{TOKEN_PREFIX}input-{}@@", named.len());
                identities.push(json!([placeholder, file(&p), d]));
                key_args.push(placeholder.clone());
                named.push((placeholder, arg.clone()));
            } else {
                let (path, real) = (p.to_string_lossy(), resolved.to_string_lossy());
                identities.push(json!([self.keyed(&path), self.keyed(&real), d]));
                key_args.push(self.keyed(arg));
            }
            snapshots.push((p, resolved, s));
        }
        let env = self.tool_env();
        let key = hex(json!(["binary-extraction-v4", key_args, identities, env]).to_string());
        Ok(Extraction {
            tool,
            key,
            snapshots,
            named,
        })
    }
    /// The environment that can change what a tool prints.
    fn tool_env(&self) -> std::collections::BTreeMap<String, String> {
        std::env::vars()
            .filter(|(k, _)| {
                k.starts_with("LC_")
                    || k.starts_with("LD_")
                    || k.starts_with("DYLD_")
                    || k.starts_with("LLVM_")
                    || ["LANG", "LANGUAGE", "PATH", "SYSTEMROOT", "TZ"].contains(&k.as_str())
            })
            .map(|(k, v)| (k, self.keyed(&v)))
            .collect()
    }
    /// The file a memo's parameter names: a path, or a tool found through PATH. Each name is
    /// looked up once: PATH holds 50 Windows folders under WSL, and searching them all for
    /// `amd64`, for each of a check's thousands of memos, took longer than the check.
    fn executable_or_file(&self, text: &str) -> Option<PathBuf> {
        let path = PathBuf::from(text);
        if path.is_absolute() {
            return path.is_file().then_some(path);
        }
        let mut tools = self.tools.lock().unwrap();
        tools.entry(text.to_owned()).or_insert_with(|| executable(text)).clone()
    }
    /// The content of each file among a memo's `params`. Every lane builds the same modules at
    /// the same places in its tree: named by those alone, a record was replaced by the next
    /// lane with another version, and each found only its own last run (2 s, or 18 to 23 s
    /// after another tree's, 2026-12-28).
    fn contents(&self, params: &Value) -> Result<Vec<String>, String> {
        let values = params.as_object().into_iter().flat_map(|o| o.values());
        values
            .filter_map(Value::as_str)
            .filter_map(|text| self.executable_or_file(text))
            .map(|p| Ok(self.digest(&p)?.2))
            .collect()
    }
    /// Memoize one binary's RAW findings for one rule (never baseline-filtered: baselines
    /// and waivers apply after, on every run, so editing one needs no invalidation).
    ///
    /// A no-op build used to re-derive every finding from cached extractions: one amd64
    /// binary lint decompressed, parsed and re-hashed 7.2 GB of disassembly text to reprint
    /// unchanged findings (137 CPU-s and 355 s of a 447 s no-op build under load,
    /// 2026-12-12).
    ///
    /// The record holds the result and every extraction `f` made, keyed by content (tool
    /// bytes, args, input bytes, env: `extraction`). A hit requires each recorded
    /// extraction to re-key identically, plus the same rule identity, root, arch and
    /// `params`. Nothing is mtime-based. `f` must read ONLY through `self.command`, on the
    /// calling thread (no rayon inside); a direct file read would go unrecorded.
    pub fn memo(
        &self,
        rule: &str,
        identity: &str,
        params: &Value,
        f: impl FnOnce() -> Result<Value, String>,
    ) -> Result<Value, String> {
        if !findings_cache_enabled() {
            return f();
        }
        let dir = self.facts.join("findings-v2");
        let name = hex(json!([
            "findings-v2",
            rule,
            identity,
            self.arch,
            self.keyed(&params.to_string()),
            self.contents(params)?,
            self.tool_env()
        ])
        .to_string());
        let path = dir.join(format!("{name}.json"));
        let hit = fs::read_to_string(&path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&self.local(&t)).ok())
            .filter(|v| v["name"] == name.as_str())
            .filter(|v| {
                v["calls"].as_array().is_some_and(|calls| {
                    calls.iter().all(|c| {
                        let (Some(program), Some(args), Some(key)) =
                            (c[0].as_str(), c[1].as_array(), c[2].as_str())
                        else {
                            return false;
                        };
                        let args: Option<Vec<String>> =
                            args.iter().map(|a| a.as_str().map(str::to_owned)).collect();
                        args.is_some_and(|args| {
                            self.extraction(program, &args).is_ok_and(|e| e.key == key)
                        })
                    })
                })
            });
        if let Some(v) = hit {
            if let Ok(f) = File::options().write(true).open(&path) {
                let _ = f.set_modified(std::time::SystemTime::now()); // eviction by last use
            }
            return Ok(v["value"].clone());
        }
        let outer = RECORDING.with(|r| r.borrow_mut().replace(Vec::new()));
        if outer.is_some() {
            return Err(format!("nested findings memo for {rule}"));
        }
        let result = f();
        let calls = RECORDING
            .with(|r| r.borrow_mut().take())
            .unwrap_or_default();
        let value = result?;
        let record = json!({"name": name, "rule": rule, "calls": calls, "value": value}).to_string();
        let Some(record) = self.portable(&record) else {
            return Ok(value);
        };
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        static SWEPT: std::sync::Once = std::sync::Once::new();
        SWEPT.call_once(|| {
            sweep_small(&dir, FINDINGS_SLICES, env_f64("VIBEOS_BINARY_FINDINGS_GIB", FINDINGS_GIB))
        });
        let tmp = dir.join(format!(
            ".{name}.{}.{:?}.tmp",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::write(&tmp, record).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(value)
    }
    pub fn command(&self, program: &str, args: &[String]) -> Result<String, String> {
        let Extraction {
            tool,
            key,
            snapshots,
            named,
        } = self.extraction(program, args)?;
        // A findings memo running on this thread depends on this extraction.
        RECORDING.with(|r| {
            if let Some(calls) = r.borrow_mut().as_mut() {
                calls.push(json!([program, args, key]));
            }
        });
        let cell = self
            .commands
            .lock()
            .unwrap()
            .entry(key.clone())
            .or_default()
            .clone();
        let verify = || -> Result<(), String> {
            for (requested, resolved, s) in &snapshots {
                if fs::canonicalize(requested).map_err(|e| e.to_string())? != *resolved
                    || stamp(resolved)? != *s
                {
                    return Err(format!(
                        "extraction input changed: {}; retry scan",
                        requested.display()
                    ));
                }
            }
            Ok(())
        };
        let _command_lock = cell.lock().map_err(|_| "binary command lock poisoned")?;
        let value = (|| {
            let cache = self.facts.clone();
            fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
            static SWEPT: std::sync::Once = std::sync::Once::new();
            SWEPT.call_once(|| sweep_if_due(&cache));
            let enabled = std::env::var("VIBEOS_BINARY_CACHE").as_deref() != Ok("0");
            let lock =
                File::create(cache.join(format!("{key}.lock"))).map_err(|e| e.to_string())?;
            lock.lock().map_err(|e| e.to_string())?;
            verify()?;
            let record = cache.join(format!("{key}.json.zst"));
            if enabled && record.exists() {
                let v: Value = serde_json::from_slice(
                    &zstd::stream::decode_all(
                        fs::read(&record).map_err(|e| e.to_string())?.as_slice(),
                    )
                    .map_err(|e| {
                        format!(
                            "corrupt binary facts cache {}: {e}; remove record and retry",
                            record.display()
                        )
                    })?,
                )
                .map_err(|e| {
                    format!(
                        "corrupt binary facts cache {}: {e}; remove record and retry",
                        record.display()
                    )
                })?;
                let stored = v["stdout"]
                    .as_str()
                    .ok_or("corrupt binary facts cache stdout")?;
                if v["key"] != key || v["sha256"] != hex(stored) {
                    return Err(format!(
                        "corrupt binary facts cache {}; remove record and retry",
                        record.display()
                    ));
                }
                verify()?;
                // a hit is a use: eviction goes by last use, not by first write
                if let Ok(f) = File::options().write(true).open(&record) {
                    let _ = f.set_modified(std::time::SystemTime::now());
                }
                return Ok(self.local_out(stored, &named));
            }
            let out = checked_command(&self.root, &tool, args)?;
            verify()?;
            if let Some(stored) = self.portable_out(&out, &named).filter(|_| enabled) {
                let tmp = cache.join(format!(".{key}.{}.tmp", std::process::id()));
                let payload = json!({"key":key,"stdout":stored,"sha256":hex(&stored)}).to_string();
                let result = (|| -> Result<(), String> {
                    let mut f = File::create(&tmp).map_err(|e| e.to_string())?;
                    f.write_all(
                        &zstd::stream::encode_all(payload.as_bytes(), 1)
                            .map_err(|e| e.to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                    f.sync_all().map_err(|e| e.to_string())?;
                    verify()?;
                    fs::rename(&tmp, &record).map_err(|e| e.to_string())
                })();
                let _ = fs::remove_file(tmp);
                result?;
            }
            Ok(out)
        })();
        verify()?;
        value
    }
    pub fn binaries(&self, suffixes: &[&str], staging: &[&str]) -> Result<Vec<PathBuf>, String> {
        let mut paths = Vec::new();
        if !self.build_dir.is_dir() {
            return Err(format!("no such build dir: {}", self.build_dir.display()));
        }
        fn walk(
            dir: &Path,
            root: &Path,
            suffixes: &[&str],
            staging: &[&str],
            out: &mut Vec<PathBuf>,
        ) -> Result<(), String> {
            for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
                let e = entry.map_err(|e| e.to_string())?;
                let p = e.path();
                let rel = p
                    .strip_prefix(root)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .replace('\\', "/");
                let ty = e.file_type().map_err(|e| e.to_string())?;
                if ty.is_dir() {
                    if !staging.iter().any(|s| format!("/{rel}/").contains(s)) {
                        walk(&p, root, suffixes, staging, out)?
                    }
                } else if !p.is_dir()
                    && rel != "boot/freeldr/freeldr/freeldr.sys"
                    && suffixes.iter().any(|s| {
                        p.extension().is_some_and(|e| {
                            format!(".{}", e.to_string_lossy().to_lowercase()) == *s
                        })
                    })
                {
                    out.push(p)
                }
            }
            Ok(())
        }
        walk(
            &self.build_dir,
            &self.build_dir,
            suffixes,
            staging,
            &mut paths,
        )?;
        paths.sort();
        Ok(paths)
    }
}
fn checked_command(root: &Path, tool: &Path, args: &[String]) -> Result<String, String> {
    let mut child = Command::new(tool)
        .args(args)
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: {e}", tool.display()))?;
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut b = Vec::new();
        stdout.read_to_end(&mut b).map(|_| b)
    });
    let errors = std::thread::spawn(move || {
        let mut b = Vec::new();
        stderr.read_to_end(&mut b).map(|_| b)
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Ok(s),
            Ok(None) => {
                if start.elapsed() > Duration::from_secs(300) {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err("extraction timed out after 300 seconds".to_string());
                }
                std::thread::sleep(Duration::from_millis(20))
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(e.to_string());
            }
        }
    };
    let out = reader
        .join()
        .map_err(|_| "stdout reader panicked")?
        .map_err(|e| e.to_string())?;
    let err = errors
        .join()
        .map_err(|_| "stderr reader panicked")?
        .map_err(|e| e.to_string())?;
    let status = status?;
    if !status.success() {
        return Err(format!(
            "{} {:?} exited {status}: {}",
            tool.display(),
            args,
            String::from_utf8_lossy(&err)
        ));
    }
    Ok(String::from_utf8_lossy(&out).into())
}
/// The rules that keep their own baseline and implement `lint --update-baseline`. Any
/// other rule refuses the flag rather than run a normal scan and leave the caller thinking
/// a baseline was written.
pub const UPDATES_BASELINE: &[&str] = &["scan_self_recursive", "rust_ub_deny"];

/// The rules `check --scope arch` runs after a link: each must have read something, and
/// everything it was to read. The others belong to a build step or a door that names their
/// inputs, and fail there on a missing one.
pub const COUNTED: &[&str] = &[
    "freeldr_size",
    "scan_ud2",
    "sacred_primitives",
    "rust_ub_deny",
    "scan_self_recursive",
    "scan_mem_self_calls",
    "scan_flex_array_panic",
    "scan_export_thunks",
    "scan_xchg_ebx_deref",
    "scan_unresolved_imports",
    "boot_drivers_installed",
    "wow64_layer_binding",
    "scan_import_shadows",
];
const EXCEPTIONS: &str = "tools/binary_rule_exceptions.txt";

/// One row of `EXCEPTIONS`: a rule, the arches, a file name (None: the whole rule), why.
#[derive(Debug, Clone, PartialEq)]
struct Exception {
    rule: String,
    arches: Vec<String>,
    file: Option<String>,
    reason: String,
}

fn parse_exceptions(text: &str) -> Result<Vec<Exception>, String> {
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let (rule, arches, file) = (words.next(), words.next(), words.next());
        let reason = words.collect::<Vec<_>>().join(" ");
        let (Some(rule), Some(arches), Some(file), false) = (rule, arches, file, reason.is_empty())
        else {
            return Err(format!(
                "{EXCEPTIONS}:{}: want `<rule> <arches> <file or -> <reason>`",
                i + 1
            ));
        };
        if !COUNTED.contains(&rule) {
            return Err(format!(
                "{EXCEPTIONS}:{}: {rule} is not a rule that counts its files",
                i + 1
            ));
        }
        rows.push(Exception {
            rule: rule.into(),
            arches: arches.split(',').map(str::to_owned).collect(),
            file: (file != "-").then(|| file.to_owned()),
            reason,
        });
    }
    Ok(rows)
}

fn exceptions(root: &Path) -> Result<Vec<Exception>, String> {
    match fs::read_to_string(root.join(EXCEPTIONS)) {
        Ok(text) => parse_exceptions(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{EXCEPTIONS}: {e}")),
    }
}

/// The row that excuses one file (or, for None, the whole rule) on this arch.
fn excuse<'a>(
    rows: &'a [Exception],
    name: &str,
    arch: &str,
    file: Option<&str>,
) -> Option<&'a Exception> {
    rows.iter()
        .find(|r| r.rule == name && r.arches.iter().any(|a| a == arch) && r.file.as_deref() == file)
}

/// Whether a file `name` could not find is one it should have: not excused by a row.
pub fn owed(ctx: &BinaryContext, name: &str, missing: &[String]) -> Result<bool, String> {
    let rows = exceptions(&ctx.root)?;
    Ok(missing
        .iter()
        .any(|f| excuse(&rows, name, &ctx.arch, Some(f)).is_none()))
}

/// A pass is a pass only if the rule read what it was to read. A rule that already failed
/// keeps its own verdict.
fn judge(name: &str, arch: &str, mut out: CheckOutput, rows: &[Exception]) -> CheckOutput {
    if out.returncode != 0 || !COUNTED.contains(&name) {
        return out;
    }
    let fail = |out: &mut CheckOutput, why: String| {
        out.stderr
            .push_str(&format!("COVERAGE: {name} on {arch}: {why}\n"));
        out.returncode = 2;
    };
    let Some(seen) = out.coverage.clone() else {
        fail(&mut out, "the rule does not say what it read".into());
        return out;
    };
    let row = |file: Option<&str>| excuse(rows, name, arch, file);
    let missing: Vec<&str> = seen
        .missing
        .iter()
        .map(String::as_str)
        .filter(|f| row(Some(f)).is_none())
        .collect();
    if seen.read == 0 {
        match row(None) {
            Some(r) => out
                .stdout
                .push_str(&format!("NOT APPLICABLE on {arch}: {}\n", r.reason)),
            None => fail(
                &mut out,
                format!(
                    "nothing to read, so nothing was judged. fix: ./vibeos-cli build --arch {arch}"
                ),
            ),
        }
    } else if !missing.is_empty() {
        let shown = missing
            .iter()
            .take(20)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        fail(
            &mut out,
            format!(
                "coverage too low: {} of {} files read, {} missing: {shown}{}. \
                 fix: ./vibeos-cli build --arch {arch}",
                seen.read,
                seen.read + missing.len(),
                missing.len(),
                if missing.len() > 20 { ", ..." } else { "" }
            ),
        );
    }
    out
}

pub fn run(ctx: &BinaryContext, names: &[String]) -> Result<Value, String> {
    let rows = exceptions(&ctx.root)?;
    for n in names {
        if !RULES.contains(&n.as_str()) {
            return Err(format!("unknown binary rule: {n}"));
        }
        if ctx.update_baseline && !UPDATES_BASELINE.contains(&n.as_str()) {
            return Err(format!(
                "{n} keeps no baseline of its own, so --update-baseline would do nothing \
                 (rules that do: {})",
                UPDATES_BASELINE.join(", ")
            ));
        }
    }
    let mut result = serde_json::Map::new();
    for name in names {
        let started = Instant::now();
        let output = match name.as_str() {
            "freeldr_size" => freeldr::run(ctx),
            "scan_ud2" => ud2::run(ctx),
            "sacred_primitives" => sacred::run(ctx),
            "rust_ub_deny" => warnings::run(ctx),
            "scan_self_recursive" => simple::self_recursive(ctx),
            "scan_mem_self_calls" => mem_calls::run(ctx),
            "scan_export_thunks" => simple::export_thunks(ctx),
            "scan_xchg_ebx_deref" => simple::xchg_ebx_deref(ctx),
            "scan_unresolved_imports" => imports::run(ctx),
            "boot_drivers_installed" => boot_drivers::run(ctx),
            "wow64_layer_binding" => wow64_layer::run(ctx),
            "scan_flex_array_panic" => flex::run(ctx),
            "committed_drift" => drift::run(ctx),
            "verify_layout" => drift::layout(ctx),
            "verify_cohab_coverage" => cohab::run(ctx),
            "verify_arm64_unwind" => unwind::run(ctx),
            "lint_wide_strings" => wide_strings::run(ctx),
            "scan_bind_all_matches" => bindall::run(ctx),
            "scan_captures" => ir::captures(ctx, &ctx.inputs),
            "scan_ir_mismatch" => ir::mismatch(ctx, &ctx.inputs, ctx.include_declarations),
            "scan_sign_compare_minmax" => sign_compare::run(ctx),
            "scan_lost_functions" => lost_fns::run(ctx),
            "scan_dropped_shim_members" => shim_members::run(ctx),
            "scan_import_shadows" => import_shadows::run(ctx),
            _ => unreachable!(),
        }
        .unwrap_or_else(|e| CheckOutput {
            stdout: String::new(),
            stderr: format!("FATAL: {name}: {e}\n"),
            returncode: 2,
            coverage: None,
        });
        let output = if ctx.update_baseline {
            output
        } else {
            judge(name, &ctx.arch, output, &rows)
        };
        if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
            eprintln!("TIMING\t{name}\t{:.3}", started.elapsed().as_secs_f64());
        }
        result.insert(
            name.clone(),
            json!({"stdout":output.stdout,"stderr":output.stderr,"returncode":output.returncode}),
        );
    }
    Ok(Value::Object(result))
}

pub fn explain(ctx: &BinaryContext, substring: &str) -> Result<CheckOutput, String> {
    flex::explain(ctx, substring)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pass() -> CheckOutput {
        CheckOutput::new("OK\n".into(), 0)
    }

    #[test]
    fn a_rule_that_read_nothing_does_not_pass() {
        let out = judge("scan_ud2", "i386", pass().reading(0, vec![]), &[]);
        assert_eq!(out.returncode, 2);
        assert!(out.stderr.contains("nothing to read"), "{}", out.stderr);
        assert_eq!(
            judge("scan_ud2", "i386", pass().reading(1, vec![]), &[]).returncode,
            0
        );
    }

    #[test]
    fn a_counted_rule_must_say_what_it_read() {
        assert_eq!(judge("scan_ud2", "i386", pass(), &[]).returncode, 2);
        // One that is not run by `check --scope arch` need not.
        assert_eq!(judge("scan_captures", "i386", pass(), &[]).returncode, 0);
    }

    #[test]
    fn a_missing_file_is_named_and_a_finding_keeps_its_own_verdict() {
        let gone = || pass().reading(705, vec!["calc.exe".into()]);
        let out = judge("scan_flex_array_panic", "i386", gone(), &[]);
        assert_eq!(out.returncode, 2);
        assert!(
            out.stderr.contains("705 of 706") && out.stderr.contains("calc.exe"),
            "{}",
            out.stderr
        );
        let mut found = gone();
        found.returncode = 1;
        assert_eq!(
            judge("scan_flex_array_panic", "i386", found, &[]).returncode,
            1
        );
    }

    #[test]
    fn an_exception_covers_its_own_arch_and_file_only() {
        let rows = parse_exceptions(
            "# why\nfreeldr_size i386,arm64 - amd64 only\nscan_flex_array_panic i386 bmfd.dll not asked for\n",
        )
        .unwrap();
        let none = || pass().reading(0, vec![]);
        let out = judge("freeldr_size", "i386", none(), &rows);
        assert_eq!(out.returncode, 0);
        assert!(
            out.stdout.contains("NOT APPLICABLE on i386: amd64 only"),
            "{}",
            out.stdout
        );
        assert_eq!(judge("freeldr_size", "amd64", none(), &rows).returncode, 2);
        let lacks = |f: &str| pass().reading(9, vec![f.into()]);
        assert_eq!(
            judge("scan_flex_array_panic", "i386", lacks("bmfd.dll"), &rows).returncode,
            0
        );
        assert_eq!(
            judge("scan_flex_array_panic", "i386", lacks("calc.exe"), &rows).returncode,
            2
        );
        assert_eq!(
            judge("scan_flex_array_panic", "arm64", lacks("bmfd.dll"), &rows).returncode,
            2
        );
    }

    #[test]
    fn the_committed_exceptions_parse_and_a_row_needs_a_reason() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(!exceptions(&root).unwrap().is_empty());
        assert!(parse_exceptions("freeldr_size i386 -\n").is_err());
        assert!(parse_exceptions("no_such_rule i386 - why\n").is_err());
    }

    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    /// A child process writes the script: had this (multithreaded) test process held the
    /// write fd, another test's fork could inherit it until that child's exec, and running
    /// the script in that window fails with ETXTBSY ("Text file busy"). `sh` never forks
    /// while it holds the fd, so nothing else can.
    fn write_tool(tool: &Path, script: &str) {
        let ok = std::process::Command::new("sh")
            .args(["-c", "printf '%s' \"$1\" > \"$0\" && chmod 755 \"$0\""])
            .arg(tool)
            .arg(script)
            .status()
            .unwrap()
            .success();
        assert!(ok, "could not write the fixture tool");
    }
    fn fixture() -> (crate::TestDir, BinaryContext, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "vibeos-binary-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("build-amd64")).unwrap();
        let ctx = BinaryContext::new(root.clone(), root.join("build-amd64"), "amd64".into());
        let tool = root.join("objdump");
        write_tool(&tool, "#!/bin/sh\nprintf x >> \"$1.calls\"\ncat \"$1\"\n");
        (crate::TestDir(root), ctx, tool)
    }
    /// A later process takes a recorded digest while the stamp holds, and hashes again the
    /// moment anything about the file changes, even with its old length and mtime.
    #[test]
    fn a_recorded_digest_is_reused_only_while_the_stamp_holds() {
        let (root, ctx, _) = fixture();
        let file = root.join("image.dll");
        fs::write(&file, "aaaa").unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(60);
        let set = |t| File::options().write(true).open(&file).unwrap().set_modified(t).unwrap();
        set(old);
        std::thread::sleep(Duration::from_millis(2100)); // past the racy window for ctime
        let (_, _, first) = ctx.digest(&file).unwrap();
        let dir = ctx.facts.join("digests-v1");
        let records = || fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| !p.ends_with(".swept"));
        assert_eq!(records().count(), 1, "the digest is recorded");

        // Poison the record: a fresh process that trusts it returns the poisoned value,
        // which proves the record, not the bytes, answered.
        let rec = records().next().unwrap();
        let poisoned = fs::read_to_string(&rec).unwrap().replace(&first, &"0".repeat(64));
        fs::write(&rec, poisoned).unwrap();
        let fresh = || BinaryContext::new(root.clone(), root.join("build-amd64"), "amd64".into());
        assert_eq!(fresh().digest(&file).unwrap().2, "0".repeat(64));

        // Same length, same mtime, new bytes: ctime moved, so it hashes again.
        fs::write(&file, "bbbb").unwrap();
        set(old);
        let (_, _, again) = fresh().digest(&file).unwrap();
        assert_eq!(again, hex("bbbb"));
    }

    /// Two worktrees with byte-identical images share one store: the second neither runs the
    /// tool nor reruns a memo, and gets text naming ITS paths. Different bytes still miss.
    #[test]
    fn worktrees_share_records_by_content_and_each_reads_its_own_paths() {
        let (a, ctx_a, _) = fixture();
        let (b, mut ctx_b, _) = fixture();
        ctx_b.facts = ctx_a.facts.clone();
        // A tool that names its input, as objdump does in its header line. Outside both roots,
        // as the shared toolchain each worktree links to is.
        let shared = PathBuf::from(format!("{}-tool", a.display()));
        fs::create_dir_all(&shared).unwrap();
        let named = shared.join("named");
        let ok = std::process::Command::new("sh")
            .args(["-c", "printf '%s' \"$1\" > \"$0\" && chmod 755 \"$0\""])
            .arg(&named)
            .arg(format!("#!/bin/sh\nprintf x >> {}\necho \"$1: file format\"\ncat \"$1\"\n", shared.join("calls").display()))
            .status()
            .unwrap()
            .success();
        assert!(ok, "could not write the naming tool");
        let image = |root: &Path, bytes: &str| {
            let p = root.join("build-amd64/x.dll");
            fs::write(&p, bytes).unwrap();
            vec![p.to_string_lossy().into_owned()]
        };
        let (args_a, args_b) = (image(&a, "same"), image(&b, "same"));
        // The same bytes and name elsewhere in A: one record, with this copy's path in it.
        fs::create_dir_all(a.join("build-amd64/copy")).unwrap();
        fs::write(a.join("build-amd64/copy/x.dll"), "same").unwrap();
        let copy = vec![a.join("build-amd64/copy/x.dll").to_string_lossy().into_owned()];
        let tool_s = named.to_str().unwrap();
        assert_eq!(ctx_a.command(tool_s, &args_a).unwrap(), format!("{}: file format\nsame", args_a[0]));
        assert_eq!(ctx_b.command(tool_s, &args_b).unwrap(), format!("{}: file format\nsame", args_b[0]));
        assert_eq!(ctx_a.command(tool_s, &copy).unwrap(), format!("{}: file format\nsame", copy[0]));
        assert_eq!(fs::read_to_string(shared.join("calls")).unwrap(), "x", "B and A's copy hit one record");
        let stored = fs::read_dir(&ctx_a.facts).unwrap().filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().ends_with(".json.zst")).unwrap().path();
        let text = String::from_utf8(zstd::stream::decode_all(fs::read(stored).unwrap().as_slice()).unwrap()).unwrap();
        assert!(text.contains("@@vibeos-input-0@@") && !text.contains(a.to_str().unwrap()), "{text}");

        let runs = std::cell::Cell::new(0);
        let scan = |c: &BinaryContext, args: &Vec<String>| {
            c.memo("test_rule", "id", &json!({"path": args[0]}), || {
                runs.set(runs.get() + 1);
                Ok(json!([args[0], c.command(tool_s, args)?]))
            })
            .unwrap()
        };
        assert_eq!(scan(&ctx_a, &args_a)[0], args_a[0]);
        assert_eq!(scan(&ctx_b, &args_b)[0], args_b[0], "B's own path in A's memo");
        assert_eq!(runs.get(), 1, "B's memo hit A's");
        image(&b, "other");
        assert!(scan(&ctx_b, &args_b)[1].as_str().unwrap().ends_with("other"));
        assert_eq!(runs.get(), 2, "different bytes miss");
        assert_eq!(scan(&ctx_a, &args_a)[0], args_a[0]);
        assert_eq!(runs.get(), 2, "B's other version left A's result alone");
        image(&b, "samf");
        assert!(scan(&ctx_b, &args_b)[1].as_str().unwrap().ends_with("samf"));
        assert_eq!(runs.get(), 3, "one byte is another version");
        image(&b, "same");
        assert!(scan(&ctx_b, &args_b)[1].as_str().unwrap().ends_with("same"));
        assert_eq!(runs.get(), 3, "and A's serves B again");
        // Text that already holds the token is computed and returned, but never stored.
        let odd = image(&b, ROOT_TOKEN);
        let before = fs::read_dir(&ctx_a.facts).unwrap().count();
        assert!(ctx_b.command(tool_s, &odd).unwrap().ends_with(ROOT_TOKEN));
        assert_eq!(fs::read_dir(&ctx_a.facts).unwrap().count(), before + 1, "only its lock");
    }

    /// A findings memo reruns its computation exactly when something it read changed: an
    /// input's bytes (even with the old mtime), the tool's bytes, the params or the rule
    /// identity. Otherwise a fresh process gets the recorded value without running it.
    #[test]
    fn findings_memo_reruns_on_any_recorded_input_change() {
        let (root, ctx, tool) = fixture();
        let binary = root.join("memo.exe");
        fs::write(&binary, "bad").unwrap();
        let args = vec![binary.to_string_lossy().into_owned()];
        let runs = std::cell::Cell::new(0);
        let scan = |c: &BinaryContext, identity: &str, params: Value| {
            c.memo("test_rule", identity, &params, || {
                runs.set(runs.get() + 1);
                Ok(json!(c.command(tool.to_str().unwrap(), &args)?))
            })
            .unwrap()
        };
        let fresh = || BinaryContext::new(root.clone(), root.join("build-amd64"), "amd64".into());
        let p = json!({"path": binary});
        assert_eq!(scan(&ctx, "id1", p.clone()), "bad");
        assert_eq!(scan(&fresh(), "id1", p.clone()), "bad");
        assert_eq!(runs.get(), 1, "an unchanged input must not rerun");

        // Same length and mtime, different bytes: content keys it, not mtime.
        let old = fs::metadata(&binary).unwrap().modified().unwrap();
        fs::write(&binary, "nop").unwrap();
        File::options()
            .write(true)
            .open(&binary)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(old))
            .unwrap();
        assert_eq!(scan(&fresh(), "id1", p.clone()), "nop");
        assert_eq!(runs.get(), 2);

        let script = fs::read_to_string(&tool).unwrap();
        write_tool(&tool, &format!("{script}# v2\n"));
        assert_eq!(scan(&fresh(), "id1", p.clone()), "nop");
        assert_eq!(runs.get(), 3, "a changed tool must rerun");

        scan(&fresh(), "id2", p.clone());
        assert_eq!(runs.get(), 4, "a changed rule identity must rerun");
        scan(&fresh(), "id2", json!({"path": binary, "explain": true}));
        assert_eq!(runs.get(), 5, "changed params must rerun");
        scan(&fresh(), "id2", p.clone());
        assert_eq!(runs.get(), 5);
    }

    #[test]
    fn a_failed_scan_is_not_memoized_and_memos_do_not_nest() {
        let (root, ctx, _) = fixture();
        let p = json!({"path": root.join("x")});
        assert!(ctx.memo("t", "id", &p, || Err("boom".into())).is_err());
        let runs = std::cell::Cell::new(0);
        let v = ctx.memo("t", "id", &p, || {
            runs.set(runs.get() + 1);
            Ok(json!(1))
        });
        assert_eq!(v.unwrap(), json!(1));
        assert_eq!(
            runs.get(),
            1,
            "the failure must not have been recorded as a result"
        );
        let nested = ctx.memo("outer", "id", &p, || {
            ctx.memo("inner", "id", &p, || Ok(json!(0)))
        });
        assert!(nested.unwrap_err().contains("nested"));
    }

    /// The memoized rules' identity is their own module plus `binary.rs`, `regexes.rs` and
    /// the lockfile. A rule that starts calling another crate module must add it there, unless
    /// no finding can depend on it: `width` only sets how many workers scan at once.
    #[test]
    fn memo_rules_cover_their_modules() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for rule in ["simple", "flex", "ud2", "sacred"] {
            let text = fs::read_to_string(src.join(format!("binary/{rule}.rs"))).unwrap();
            let code = text.split("#[cfg(test)]").next().unwrap();
            for (at, _) in code.match_indices("crate::") {
                let module: String = code[at + 7..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                assert!(
                    ["binary", "regexes", "width"].contains(&module.as_str()),
                    "binary/{rule}.rs reaches crate::{module}, which its memo identity omits"
                );
            }
            assert!(
                !code.contains("super::"),
                "binary/{rule}.rs reaches a sibling via super::"
            );
        }
    }

    /// What a memoized rule's result may depend on, each tried on the real rule function:
    /// `scan(ctx, identity, tool, binary)` returns its findings, which must differ between the
    /// `clean` and the `bad` tool output.
    pub(crate) fn assert_memo_misses_on_every_input(
        clean: &str,
        bad: &str,
        scan: &dyn Fn(&BinaryContext, &str, &str, &Path) -> Value,
    ) {
        let (root, ctx, tool) = fixture();
        let bin = root.join("build-amd64/x.dll");
        fs::write(&bin, bad).unwrap();
        // The rules pass options first; the fixture tool prints its last argument's file.
        let script = "#!/bin/sh\nfor f; do :; done\ncat \"$f\"\n";
        write_tool(&tool, script);
        let t = tool.to_str().unwrap();
        // Without the sweep's own stamp, which sits in the same folder.
        let paths = || -> Vec<PathBuf> {
            fs::read_dir(ctx.facts.join("findings-v2")).map_or_else(
                |_| Vec::new(),
                |d| {
                    d.map(|e| e.unwrap().path())
                        .filter(|p| !p.ends_with(".swept"))
                        .collect()
                },
            )
        };
        let records = || paths().len();
        let fresh = || BinaryContext::new(root.clone(), root.join("build-amd64"), "amd64".into());
        let found = scan(&ctx, "rule v1", t, &bin);
        assert_eq!(records(), 1);
        assert_eq!(scan(&fresh(), "rule v1", t, &bin), found, "a remembered finding is reported");

        // The record answers, not a rescan: a poisoned one comes back as poisoned.
        let path = paths().remove(0);
        let good = fs::read_to_string(&path).unwrap();
        let mut poisoned: Value = serde_json::from_str(&good).unwrap();
        poisoned["value"] = json!("poisoned");
        fs::write(&path, poisoned.to_string()).unwrap();
        assert_eq!(scan(&fresh(), "rule v1", t, &bin), "poisoned", "the record is what answers");

        // Rule or allowlist: both are source of the rule's module, so both are its identity.
        assert_eq!(scan(&fresh(), "rule v2", t, &bin), found, "a changed rule rescans");
        assert_eq!(records(), 2);
        // The disassembler: other bytes, so the poisoned record no longer applies.
        write_tool(&tool, &format!("{script}# v2\n"));
        assert_eq!(scan(&fresh(), "rule v1", t, &bin), found, "a changed tool rescans");
        // The binary, with its old mtime.
        let old = fs::metadata(&bin).unwrap().modified().unwrap();
        fs::write(&bin, clean).unwrap();
        File::options().write(true).open(&bin).unwrap().set_modified(old).unwrap();
        assert_ne!(scan(&fresh(), "rule v1", t, &bin), found, "a changed binary rescans");
        // Lanes hold different versions of one module at the same place: both stay remembered.
        assert_eq!(records(), 4);
        fs::write(&bin, bad).unwrap();
        for path in paths() {
            let mut record: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            record["value"] = json!("remembered");
            fs::write(&path, record.to_string()).unwrap();
        }
        assert_eq!(scan(&fresh(), "rule v1", t, &bin), "remembered", "another version replaced it");
    }

    #[test]
    fn a_rule_identity_covers_code_and_leaves_out_only_the_closing_test_module() {
        let id = |s: &str| rule_identity(&[("r.rs", s.as_bytes())]);
        let base = "const ALLOW: &[&str] = &[\"a\"];\n";
        let tests = |body: &str| format!("\n#[cfg(test)]\nmod tests {{\n    {body}\n}}\n");
        assert_eq!(id(&format!("{base}{}", tests("x"))), id(&format!("{base}{}", tests("y"))));
        assert_ne!(id(base), id(&base.replace("\"a\"", "\"a\", \"b\"")), "an allowlist edit");
        assert_ne!(
            id(&format!("{base}{}fn f() {{}}\n", tests("x"))),
            id(&format!("{base}{}fn g() {{}}\n", tests("x"))),
            "code after the test module"
        );
        for (name, source) in [
            ("binary", &include_bytes!("binary.rs")[..]),
            ("ud2", &include_bytes!("binary/ud2.rs")[..]),
            ("sacred", &include_bytes!("binary/sacred.rs")[..]),
        ] {
            assert!(without_tests(source).len() < source.len(), "{name}: its tests are left out");
        }
        let ud2 = without_tests(include_bytes!("binary/ud2.rs"));
        let ud2 = std::str::from_utf8(ud2).unwrap();
        for list in [
            "EXPECTED_UD2",
            "EXPECTED_SPIN",
            "NEVER_RETURNS",
            "KNOWN_SITES",
        ] {
            assert!(ud2.contains(list), "scan_ud2's identity must hold {list}");
        }
    }

    #[test]
    fn content_cache_revalidates_bytes_and_tools() {
        let (root, ctx, tool) = fixture();
        let binary = root.join("fixture.exe");
        fs::write(&binary, "bad").unwrap();
        let args = vec![binary.to_string_lossy().into_owned()];
        assert_eq!(ctx.command(tool.to_str().unwrap(), &args).unwrap(), "bad");
        let fresh = BinaryContext::new(ctx.root.clone(), ctx.build_dir.clone(), ctx.arch.clone());
        assert_eq!(fresh.command(tool.to_str().unwrap(), &args).unwrap(), "bad");
        assert_eq!(
            fs::read_to_string(binary.with_extension("exe.calls")).unwrap(),
            "x"
        );
        let old = fs::metadata(&binary).unwrap().modified().unwrap();
        fs::write(&binary, "nop").unwrap();
        File::options()
            .write(true)
            .open(&binary)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(old))
            .unwrap();
        assert_eq!(fresh.command(tool.to_str().unwrap(), &args).unwrap(), "nop");
        assert_eq!(
            fs::read_to_string(binary.with_extension("exe.calls")).unwrap(),
            "xx"
        );
        write_tool(&tool, "#!/bin/sh\nprintf changed\n");
        assert_eq!(
            fresh.command(tool.to_str().unwrap(), &args).unwrap(),
            "changed"
        );
    }
    #[test]
    fn small_records_are_swept_a_slice_an_hour_and_all_in_the_end() {
        let dir = std::env::temp_dir().join(format!("vibeos-small-sweep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let day = Duration::from_secs(86400);
        let now = std::time::SystemTime::now();
        let put = |name: &str, age: Duration| {
            fs::write(dir.join(name), "{}").unwrap();
            File::options().write(true).open(dir.join(name)).unwrap().set_modified(now - age).unwrap();
        };
        for n in 0..=255 {
            put(&format!("{n:02x}old.json"), day * 30);
            put(&format!("{n:02x}new.json"), day);
        }
        put(".00.1.tmp", day * 30);
        let left = || fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect::<Vec<_>>();
        sweep_slice(&dir, now, day * 7, u64::MAX, SWEEP_SLICES, 5);
        let old: Vec<String> = left().into_iter().filter(|n| n.contains("old")).collect();
        assert_eq!(old.len(), 252, "one slice: 05, 45, 85 and c5");
        assert!(!old.contains(&"45old.json".to_string()) && !left().contains(&".00.1.tmp".to_string()));
        (0..SWEEP_SLICES).for_each(|slice| sweep_slice(&dir, now, day * 7, u64::MAX, SWEEP_SLICES, slice));
        assert!(left().iter().all(|n| n.contains("new")) && left().len() == 256, "{:?}", left());

        // The next one within the hour does nothing.
        assert!(sweep_is_due(&dir));
        assert!(!sweep_is_due(&dir));
        File::options().write(true).open(dir.join(".swept")).unwrap().set_modified(now - Duration::from_secs(3700)).unwrap();
        sweep_slice(&dir, now, day * 0, u64::MAX, SWEEP_SLICES, 0);
        assert!(left().contains(&".swept".to_string()), "a sweep spares its own stamp");
        assert!(sweep_is_due(&dir));
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn findings_over_their_size_limit_go_oldest_first() {
        use std::os::unix::fs::MetadataExt;
        let dir = std::env::temp_dir().join(format!("vibeos-findings-cap-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let now = std::time::SystemTime::now();
        // Two for each first byte, an older and a newer one.
        for n in 0..=255 {
            for (name, hours) in [("old", 5), ("new", 1)] {
                let p = dir.join(format!("{n:02x}{name}.json"));
                fs::write(&p, "x").unwrap();
                let at = now - Duration::from_secs(3600 * hours);
                File::options().write(true).open(&p).unwrap().set_modified(at).unwrap();
            }
        }
        let block = fs::metadata(dir.join("00old.json")).unwrap().blocks() * 512;
        assert!(block > 1, "the limit counts what a record takes on disk");
        let left = |name: &str| {
            let names = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name());
            names.filter(|n| n.to_string_lossy().ends_with(&format!("{name}.json"))).count()
        };
        let sweep = |cap| {
            for slice in 0..FINDINGS_SLICES {
                sweep_slice(&dir, now, Duration::from_secs(86400), cap, FINDINGS_SLICES, slice);
            }
        };
        sweep(block * 512);
        assert_eq!((left("old"), left("new")), (256, 256), "they just fit");
        sweep(block * 256);
        assert_eq!((left("old"), left("new")), (0, 256));
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn the_cache_sweep_evicts_unused_then_oldest_and_spares_held_records() {
        let dir = std::env::temp_dir().join(format!("vibeos-facts-sweep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let now = std::time::SystemTime::now();
        let day = Duration::from_secs(86400);
        let rec = |name: &str, age_days: u32, len: usize| {
            let p = dir.join(format!("{name}.json.zst"));
            fs::write(&p, vec![0u8; len]).unwrap();
            File::options()
                .write(true)
                .open(&p)
                .unwrap()
                .set_modified(now - day * age_days)
                .unwrap();
            fs::write(dir.join(format!("{name}.lock")), b"").unwrap();
        };
        rec("stale", 30, 10);
        rec("held", 30, 10);
        rec("old", 3, 40);
        rec("new", 0, 40);
        let held = File::options()
            .append(true)
            .open(dir.join("held.lock"))
            .unwrap();
        held.lock().unwrap();
        // 7-day window, 50-byte cap: `stale` goes (age), `held` is in use, `old` goes (cap)
        let (n, freed) = sweep_cache(&dir, now, day * 7, 50).unwrap();
        assert_eq!((n, freed), (2, 50));
        let left: Vec<_> = ["stale", "held", "old", "new"]
            .into_iter()
            .filter(|k| dir.join(format!("{k}.json.zst")).exists())
            .collect();
        assert_eq!(left, vec!["held", "new"]);
        assert!(!dir.join("stale.lock").exists());
        drop(held);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hit_refreshes_the_record_so_eviction_goes_by_last_use() {
        let (root, ctx, tool) = fixture();
        let binary = root.join("fixture.exe");
        fs::write(&binary, "fixture").unwrap();
        let args = vec![binary.to_string_lossy().into_owned()];
        ctx.command(tool.to_str().unwrap(), &args).unwrap();
        let record = fs::read_dir(root.join(".cache/binary-facts-rust"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.to_string_lossy().ends_with(".json.zst"))
            .unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(30 * 86400);
        File::options()
            .write(true)
            .open(&record)
            .unwrap()
            .set_modified(old)
            .unwrap();
        let fresh = BinaryContext::new(ctx.root.clone(), ctx.build_dir.clone(), ctx.arch.clone());
        fresh.command(tool.to_str().unwrap(), &args).unwrap();
        let after = fs::metadata(&record).unwrap().modified().unwrap();
        assert!(
            after > old + Duration::from_secs(86400),
            "a hit must refresh the record"
        );
        let records = fs::read_dir(root.join(".cache/binary-facts-rust"))
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".json.zst")
            })
            .count();
        assert_eq!(
            records, 1,
            "the second call hit, so there is still one record"
        );
    }

    #[test]
    fn corrupt_cache_and_failed_extraction_fail_loud() {
        let (root, ctx, tool) = fixture();
        let binary = root.join("fixture.exe");
        fs::write(&binary, "fixture").unwrap();
        let args = vec![binary.to_string_lossy().into_owned()];
        ctx.command(tool.to_str().unwrap(), &args).unwrap();
        let record = fs::read_dir(root.join(".cache/binary-facts-rust"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.to_string_lossy().ends_with(".json.zst"))
            .unwrap();
        fs::write(record, "{}").unwrap();
        let fresh = BinaryContext::new(ctx.root.clone(), ctx.build_dir.clone(), ctx.arch.clone());
        assert!(fresh
            .command(tool.to_str().unwrap(), &args)
            .unwrap_err()
            .contains("corrupt"));
        write_tool(&tool, "#!/bin/sh\necho invalid PE >&2\nexit 7\n");
        assert!(fresh
            .command(tool.to_str().unwrap(), &args)
            .unwrap_err()
            .contains("invalid PE"));
    }
    #[test]
    fn corpus_prunes_before_descent_and_keeps_each_scanners_policy() {
        let (root, ctx, _) = fixture();
        for rel in [
            "real.exe",
            "boot/stripped/copy.exe",
            "boot/staging/copy.exe",
            "livecd/copy.exe",
            "xCMakeFiles/real.exe",
            "boot/freeldr/freeldr/freeldr.sys",
            "boot/freeldr/freeldr/freeldr_pe.exe",
        ] {
            let p = ctx.build_dir.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, []).unwrap();
        }
        let default = ctx.binaries(SUFFIXES, STAGING).unwrap();
        assert_eq!(default.len(), 3);
        assert!(default.iter().any(|p| p.ends_with("boot/staging/copy.exe")));
    }
}
