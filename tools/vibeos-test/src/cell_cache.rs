//! Whole-cell cache: a cargo cell whose recorded inputs are unchanged skips cargo.
//!
//! A cargo cell's ninja edge is `cmake -E env ... <launcher> cargo build` followed by copy,
//! pefixup, fix-lld-forwarding and retarget-depfile. add_cargo_module puts
//! `test-infra cell-cache --spec F --` in front of the host-jobs launcher, so a hit skips
//! the slot queue as well as cargo and its build script, which are most of a warm cell's
//! cost (the link itself is ~2%; build-cost-plan.md). A hit restores what cargo would have
//! written (the cell's .exe and cargo's depfile); the edge's later steps run as always.
//!
//! Key, ccache "direct mode":
//! - action key: cargo's argv (from `cargo` on: the launcher in front cannot change the
//!   PE), cwd and outputs with the canonical and real worktree roots mapped to one token,
//!   the env block, the environment reactos-link reads, and the toolchain. Not this
//!   binary: lanes with the same source build different binaries, and the schema
//!   version is what moves when the key's meaning does;
//! - input key: per recorded input list, the content of every input. The list is the
//!   edge's DEPENDS (from the spec, known before the run) united with the depfile the
//!   run wrote; a depfile alone misses import libraries, pefixup and Cargo.toml files.
//!   Directories hash their names as well as their contents.
//!
//! cargo never saw a restored .exe, so its fingerprint can still call an older build fresh;
//! a hit leaves `<exe>.cell-cache` beside it, and the next miss deletes that .exe first so
//! cargo relinks instead of trusting it. Anything unexpected is a miss: cargo runs as
//! before. Side-output requests (IR, link map, link trace) and a verify nonce bypass.
use vibeos_build::{cell_manifest::{cargo_unit, link_facts}, Error, Result};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

// Lives in vibeos-test, not vibeos-build: vibeos-build's lib.rs and main.rs are code in
// the artifact store's identity, so a module there would rebuild every stored body.

// v4 (2026-12-21): trees seeded with old cargo fingerprints could record old code under
// current keys in v3, and nothing in an entry said which tree wrote it.
pub const SCHEMA: &str = "vibeos-cell-cache-v4";
/// Its own directory, so tools older than v4 neither read nor write here.
const DIR: &str = "cells-v2";
const TOKEN: &str = "@VIBEOS_ROOT@";
/// Environment reactos-link reads that shapes the PE (its env::var / rerun-if-env set).
const KEYED_ENV: &[&str] = &[
    "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_BOOTSTRAP", "RUSTUP_TOOLCHAIN",
    "VIBEOS_ARTIFACT_STORE_MODE", "VIBEOS_FORCE_CMAKE_OFF", "VIBEOS_GEN_DIR",
    "VIBEOS_RUST_BODY_SHARDS", "VIBEOS_RUST_STORAGE_PILOT", "VIBEOS_STRIP_RELEASE",
];
/// Side outputs the cache does not hold, or a verification run: never served.
const BYPASS_ENV: &[&str] = &[
    "VIBEOS_EMIT_LLVM_IR", "VIBEOS_LINK_MAP", "VIBEOS_LINK_TRACE", "VIBEOS_ARTIFACT_VERIFY_NONCE",
];
/// Input lists kept per action (a cell whose depfile changes shape gets a new one).
const MAX_LISTS: usize = 8;
/// A directory input bigger than this is not hashed: the edge runs uncached.
const MAX_DIR_FILES: usize = 50_000;
const DEFAULT_CAP_GIB: u64 = 40;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spec {
    /// cargo's outputs: the cell's .exe per bin.
    pub outs: Vec<String>,
    /// cargo's depfile for the first bin.
    pub depfile: String,
    /// The edge's DEPENDS.
    pub inputs: Vec<String>,
    /// The `cmake -E env` assignments the command runs under.
    pub env: Vec<String>,
    /// The command itself (the launcher and cargo), from after `--`.
    pub cmd: Vec<String>,
    /// Why this cell always builds (add_cargo_module's NO_CELL_CACHE), or empty.
    pub uncached: String,
    /// The `body-archives` fact (add_cargo_module's RESTORE_BODY_ARCHIVES): a hit also puts
    /// back the private body archives the link read, under `cell-objs/body/`.
    pub body_archives: bool,
}

/// Where a hit puts the private body archives, inside `cell-objs`: a subdirectory, so the
/// dropped-shim lint's `lib<shims>.a` lookup there never takes one for a member archive.
pub const BODY_DIR: &str = "body/";

/// The private body archives (`out/body-storage/*/lib*.a`) the depfile says the link read.
fn body_archives(dep_text: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = depfile_inputs(dep_text)
        .into_iter()
        .filter(|p| p.contains(PRIVATE_BODY))
        .map(PathBuf::from)
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy())
                .is_some_and(|n| n.starts_with("lib") && n.ends_with(".a"))
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The object spec2def's stubs compiled to, in the OUT_DIR of the cell that has `archive`:
/// `objs/*-module_stubs.o`, or `native-<hash>.o` beside a depfile that names their source.
fn stubs_object(archive: &Path) -> Option<PathBuf> {
    let out = archive.ancestors().nth(3)?;
    let list = |d: PathBuf| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path());
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    list(out.join("objs")).find(|p| name(p).ends_with("-module_stubs.o")).or_else(|| {
        list(out.into())
            .filter(|p| name(p).starts_with("native-") && p.extension().is_some_and(|e| e == "d"))
            .find(|p| fs::read_to_string(p).is_ok_and(|t| t.contains("/spec-gen/module_stubs.c")))
            .map(|p| p.with_extension("o"))
            .filter(|p| p.is_file())
    })
}
/// Where a hit puts it: `tools/codegen ucrt-burndown` reads it there.
const STUBS_OBJECT: &str = "body/module_stubs.o";

/// `key\tvalue` lines: out, depfile, input, env.
pub fn parse_spec(text: &str) -> Result<Spec> {
    let mut s = Spec::default();
    let mut lines = text.lines();
    if lines.next() != Some(SCHEMA) {
        return Err("cell-cache: spec does not start with its schema line".into());
    }
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (k, v) = line.split_once('\t').ok_or_else(|| Error::from(format!("cell-cache: bad spec line {line:?}")))?;
        match k {
            "out" => s.outs.push(v.into()),
            "depfile" => s.depfile = v.into(),
            "input" => s.inputs.push(v.into()),
            "env" => s.env.push(v.into()),
            "uncached" => s.uncached = v.into(),
            // What a hit restores for the checks. Not keyed: it only makes ninja rerun the
            // cells of a tree an older tool restored with less.
            "facts" => s.body_archives = v.split(',').any(|f| f == "body-archives"),
            _ => return Err(format!("cell-cache: unknown spec key {k:?}").into()),
        }
    }
    if s.outs.is_empty() || s.depfile.is_empty() {
        return Err("cell-cache: spec lacks out or depfile".into());
    }
    Ok(s)
}

/// Maps the canonical root and the worktree it is mounted from to one token.
#[derive(Clone, Debug)]
pub struct Roots {
    pub canon: String,
    pub real: Option<String>,
}

impl Roots {
    fn prefixes(&self) -> Vec<&str> {
        let mut v = vec![self.canon.as_str()];
        if let Some(r) = &self.real {
            v.push(r);
        }
        // Longest first, so a root nested in the other cannot shadow it.
        v.sort_by_key(|p| std::cmp::Reverse(p.len()));
        v
    }
    pub fn norm(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let prefixes = self.prefixes();
        let mut i = 0;
        'scan: while i < text.len() {
            for &p in &prefixes {
                if text[i..].starts_with(p) {
                    let end = i + p.len();
                    let boundary = text[end..].chars().next().is_none_or(|c| c == '/' || c.is_whitespace() || c == ':' || c == '=' || c == '"');
                    let start_ok = i == 0 || !text[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '-' || c == '.');
                    if boundary && start_ok {
                        out.push_str(TOKEN);
                        i = end;
                        continue 'scan;
                    }
                }
            }
            let c = text[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
        out
    }
    pub fn expand(&self, text: &str) -> String {
        text.replace(TOKEN, &self.canon)
    }
}

/// The worktree the canonical root is bind-mounted from (canon-run.sh), from mountinfo.
pub fn real_root(canon: &str) -> Option<String> {
    let info = fs::read_to_string("/proc/self/mountinfo").ok()?;
    let root = info.lines().rev().find_map(|l| {
        let f: Vec<&str> = l.split(' ').collect();
        (f.len() > 4 && f[4] == canon).then(|| f[3].replace("\\040", " "))
    })?;
    // The mount root is relative to its filesystem's root: trust it only when it names
    // the same directory.
    let (a, b) = (fs::metadata(&root).ok()?, fs::metadata(canon).ok()?);
    (a.ino() == b.ino() && a.dev() == b.dev() && root != canon).then_some(root)
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn hash_file(p: &Path) -> std::io::Result<String> {
    let mut h = Sha256::new();
    let mut f = fs::File::open(p)?;
    std::io::copy(&mut f, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

/// Content identity of one input, and the newest mtime under it (for the race check).
fn input_identity(p: &Path, memo: &mut HashMap<PathBuf, (String, SystemTime)>) -> Result<(String, SystemTime)> {
    if let Some(v) = memo.get(p) {
        return Ok(v.clone());
    }
    let v = match fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => ("missing".to_string(), SystemTime::UNIX_EPOCH),
        Err(e) => return Err(e.into()),
        Ok(m) if m.is_dir() => {
            let mut files = vec![];
            walk(p, p, &mut files)?;
            let mut h = Sha256::new();
            let mut newest = m.modified()?;
            for (rel, sub) in files {
                let sm = fs::symlink_metadata(&sub)?;
                newest = newest.max(sm.modified()?);
                let id = if sm.is_symlink() {
                    format!("link:{}", fs::read_link(&sub)?.display())
                } else if sm.is_dir() {
                    "dir".into()
                } else {
                    hash_file(&sub)?
                };
                h.update(format!("{rel}\0{id}\n").as_bytes());
            }
            (format!("dir:{:x}", h.finalize()), newest)
        }
        Ok(m) => {
            let m = fs::metadata(p).unwrap_or(m);
            (hash_file(p)?, m.modified()?)
        }
    };
    memo.insert(p.to_path_buf(), v.clone());
    Ok(v)
}

fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let rel = p.strip_prefix(base).unwrap().to_string_lossy().into_owned();
        let ft = e.file_type()?;
        out.push((rel, p.clone()));
        if out.len() > MAX_DIR_FILES {
            return Err(format!("cell-cache: {} holds over {MAX_DIR_FILES} files", base.display()).into());
        }
        if ft.is_dir() {
            walk(base, &p, out)?;
        }
    }
    Ok(())
}

/// The prerequisites of a make-style depfile (`target: a b\ c \` ...).
pub fn depfile_inputs(text: &str) -> Vec<String> {
    let joined = text.replace("\\\r\n", " ").replace("\\\n", " ");
    let mut out = vec![];
    for line in joined.lines() {
        let Some(colon) = find_rule_colon(line) else { continue };
        let mut cur = String::new();
        let mut chars = line[colon + 1..].chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\\' if chars.peek().is_some_and(|n| *n == ' ' || *n == '#' || *n == '\\') => cur.push(chars.next().unwrap()),
                '$' if chars.peek() == Some(&'$') => {
                    chars.next();
                    cur.push('$');
                }
                c if c.is_whitespace() => {
                    if !cur.is_empty() {
                        out.push(std::mem::take(&mut cur));
                    }
                }
                c => cur.push(c),
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    out
}

/// The rule's `:`; a `:` inside a token (C:\ on Windows, never here) is not one.
fn find_rule_colon(line: &str) -> Option<usize> {
    let b = line.as_bytes();
    (0..b.len()).find(|&i| b[i] == b':' && (i + 1 == b.len() || b[i + 1] == b' ' || b[i + 1] == b'\t'))
}

/// cargo's argv from `cargo` on: the host-jobs launcher in front of it (a per-lane
/// binary) only queues the step and cannot change the PE.
fn keyed_cmd(cmd: &[String]) -> &[String] {
    let at = cmd.iter().position(|a| a == "cargo" || a.ends_with("/cargo")).unwrap_or(0);
    &cmd[at..]
}

/// Every argv token that names a file (pefixup, build-infra, a launcher): its content is
/// part of the action, since a changed tool changes the output with no source change.
///
/// Not the workspace's Cargo.toml where the cell DEPENDS on its projection
/// (vibeos-build's workspace_inputs.rs), whose content then selects the entry: each new
/// member changed the file, and so the key of every cell of all three arches. i386 had 610
/// misses and 1 hit for one line in the member list (batch 541, 2026-12-28).
fn arg_files(spec: &Spec, roots: &Roots) -> Result<BTreeMap<String, String>> {
    let mut m = BTreeMap::new();
    for a in keyed_cmd(&spec.cmd) {
        let p = Path::new(a);
        if p.is_absolute() && p.is_file() {
            let id = if projected(p, spec) { PROJECTED.into() } else { hash_file(p)? };
            m.insert(roots.norm(a), id);
        }
    }
    Ok(m)
}
const PROJECTED: &str = "its projection";

/// Whether `inputs.json` among the spec's inputs is the projection of `manifest` as it is now:
/// `raw` beside it holds the manifest and the lock it was made from.
fn projected(manifest: &Path, spec: &Spec) -> bool {
    if manifest.file_name().is_none_or(|n| n != "Cargo.toml") {
        return false;
    }
    let mut dirs = spec.inputs.iter().filter_map(|i| i.strip_suffix("/rust-workspace-inputs/inputs.json"));
    dirs.any(|dir| {
        let read = |p: PathBuf| fs::read(p).ok();
        let raw = read(Path::new(dir).join("rust-workspace-inputs/raw"));
        let now = read(manifest.into()).zip(read(manifest.with_file_name("Cargo.lock")));
        raw.zip(now).is_some_and(|(raw, (toml, lock))| raw == [toml, lock].join(&0))
    })
}

/// The action this cell had while its key held the whole Cargo.toml, if it now holds the
/// projection. An entry found there is as good, since that key was the stricter one, and
/// `Cache::adopt` saves one build of every cell. To be dropped once the store has turned over
/// (from February 2027).
fn action_with_whole_manifest(spec: &Spec, roots: &Roots, env: &BTreeMap<String, String>, tools: &BTreeMap<String, String>) -> Option<String> {
    let mut whole = tools.clone();
    for (p, id) in whole.iter_mut().filter(|(_, id)| *id == PROJECTED) {
        *id = hash_file(Path::new(&roots.expand(p))).ok()?;
    }
    (whole != *tools).then(|| action_key(spec, roots, env, &whole))
}

/// The toolchain cargo's depfile does not name: rustc and the native tools (the store's
/// own artifact-toolchain.json), and each linker `.cargo/config.toml` names, resolved
/// through the .build-tools symlink to its pinned unpack (path, size and mtime: an
/// unpack is never edited in place, and hashing lld per lookup would cost more than
/// the rest of the key).
fn toolchain_identity(root: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let manifest = root.join(".cache/vibeos-build/artifact-toolchain.json");
    m.insert("@toolchain".into(), hash_file(&manifest).unwrap_or_else(|_| "missing".into()));
    let config = fs::read_to_string(root.join("sdk/lib/rust/.cargo/config.toml")).unwrap_or_default();
    for line in config.lines() {
        let Some(v) = line.trim().strip_prefix("linker").map(str::trim_start).and_then(|r| r.strip_prefix('=')) else { continue };
        let linker = v.trim().trim_matches('"');
        let id = fs::canonicalize(linker).and_then(|p| {
            let md = fs::metadata(&p)?;
            Ok(format!("{}|{}|{:?}", p.display(), md.len(), md.modified()?))
        });
        m.insert(format!("@linker:{linker}"), id.unwrap_or_else(|_| "missing".into()));
    }
    m
}

fn bypass_reason(spec: &Spec, env: &BTreeMap<String, String>) -> Option<String> {
    if env.get("VIBEOS_CELL_CACHE").map(String::as_str) == Some("0") {
        return Some("VIBEOS_CELL_CACHE=0".into());
    }
    if !spec.uncached.is_empty() {
        return Some(spec.uncached.clone());
    }
    for k in BYPASS_ENV {
        if env.get(*k).is_some_and(|v| !v.is_empty()) {
            return Some(format!("{k} is set"));
        }
        let prefix = format!("{k}=");
        if spec.env.iter().any(|a| a.strip_prefix(&prefix).is_some_and(|v| !v.is_empty())) {
            return Some(format!("{k} is set on the command"));
        }
    }
    None
}

/// The action key: everything about the edge except its input contents.
pub fn action_key(spec: &Spec, roots: &Roots, env: &BTreeMap<String, String>, tools: &BTreeMap<String, String>) -> String {
    let mut h = Sha256::new();
    let mut put = |k: &str, v: &str| {
        h.update(k.as_bytes());
        h.update([0]);
        h.update(v.as_bytes());
        h.update([1]);
    };
    put("schema", SCHEMA);
    put("cwd", &roots.norm(&std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()));
    for o in &spec.outs {
        put("out", &roots.norm(o));
    }
    put("depfile", &roots.norm(&spec.depfile));
    for e in &spec.env {
        put("env", &roots.norm(e));
    }
    for a in keyed_cmd(&spec.cmd) {
        put("arg", &roots.norm(a));
    }
    for k in KEYED_ENV {
        put(k, env.get(*k).map(String::as_str).unwrap_or("\u{0}unset"));
    }
    for (p, id) in tools {
        put("tool", &format!("{p}={id}"));
    }
    format!("{:x}", h.finalize())
}

/// Paths the key treats specially: the cargo target tree is cargo's own intermediates
/// (build.rs rewrites its body-storage archives every run), derived from the other
/// inputs, so it is left out (see `cargo_tree`); the artifact store's blobs are content-addressed and
/// immutable, so their path is their identity.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub target_dir: Option<String>,
    pub store: Option<String>,
    /// This cell's own CARGO_TARGET_DIR (`target_dir` is the tree of every cell).
    pub cell_dir: Option<String>,
}

/// The tree of cargo intermediates a cell may list: its CARGO_TARGET_DIR, widened to the
/// workspace's `target` when it is a direct child of one. Nested body builds use sibling
/// dirs there (`target/body-storage-v1-*`), and an RPC stub's build.rs writes
/// `<name>_s.rs` in one during the cell's own run: as an input that refused to record
/// services/winlogon/samsrv/lsasrv, and it does not exist in another lane. Cargo's
/// depfile names what those files are generated from.
fn cargo_tree(target_dir: String) -> String {
    match Path::new(&target_dir).parent() {
        Some(p) if p.file_name().is_some_and(|n| n == "target") => p.to_string_lossy().into_owned(),
        _ => target_dir,
    }
}

fn under(p: &str, dir: &Option<String>) -> bool {
    dir.as_deref().is_some_and(|d| p.strip_prefix(d).is_some_and(|r| r.is_empty() || r.starts_with('/')))
}

fn input_key(list: &[String], roots: &Roots, scope: &Scope, memo: &mut HashMap<PathBuf, (String, SystemTime)>) -> Result<(String, SystemTime)> {
    let mut h = Sha256::new();
    let mut newest = SystemTime::UNIX_EPOCH;
    for p in list {
        let real = roots.expand(p);
        if under(&real, &scope.store) {
            h.update(format!("{p}\0store\n").as_bytes());
            continue;
        }
        let (id, t) = input_identity(Path::new(&real), memo)?;
        newest = newest.max(t);
        h.update(format!("{p}\0{id}\n").as_bytes());
    }
    Ok((format!("{:x}", h.finalize()), newest))
}

pub struct Cache {
    pub dir: PathBuf,
    /// The longest wait for a build whose inputs are not known.
    pub blind_wait: Duration,
}

pub const BLIND_WAIT: Duration = Duration::from_secs(120);
/// A wait longer than this is told to the build's output.
const SAY_WAIT: Duration = Duration::from_millis(if cfg!(test) { 200 } else { 5000 });

/// The lock on one build of a cell. The file goes with it: whoever waited on it finds the
/// entry, or builds, whether or not the name still exists.
struct Building {
    path: PathBuf,
    _file: fs::File,
}
impl Drop for Building {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
/// The end of a miss's queueing: the lock, or None after `Cache::blind_wait`, and any wait.
struct Turn {
    lock: Option<Building>,
    waited: Option<Duration>,
}

impl Cache {
    fn blob(&self, h: &str) -> PathBuf {
        self.dir.join("blobs").join(&h[..2]).join(h)
    }
    fn action_dir(&self, a: &str) -> PathBuf {
        self.dir.join("actions").join(&a[..2]).join(a)
    }
    /// What a miss locks while it builds: the cell and the inputs it builds from, by the
    /// newest input list. A lane with other inputs takes another lock and builds at once;
    /// with one lock per cell the integrator's msvcrt waited 7 minutes for a lane at another
    /// commit, whose result it could never use (gate 20261223-111954). None while no list
    /// exists: then nothing says what the other lane builds from.
    fn building_key(&self, action: &str, roots: &Roots, scope: &Scope) -> Option<String> {
        let (_, list) = self.lists(action).into_iter().next()?;
        input_key(&list, roots, scope, &mut HashMap::new()).ok().map(|(key, _)| key)
    }
    /// Only misses come here. The kernel releases the lock even if its owner dies.
    fn producer(&self, action: &str, key: Option<&str>, me: &str, say: &dyn Fn(&str)) -> std::io::Result<Turn> {
        let dir = self.action_dir(action);
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("building-{}", key.unwrap_or("unknown")));
        let mut file = fs::File::options().create(true).append(true).read(true).open(&path)?;
        let began = Instant::now();
        let mut said = false;
        loop {
            match file.try_lock() {
                Ok(()) => break,
                Err(std::fs::TryLockError::WouldBlock) => {}
                Err(std::fs::TryLockError::Error(e)) => return Err(e),
            }
            let waited = began.elapsed();
            let other = || fs::read_to_string(&path).ok().map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
                .unwrap_or_else(|| "another lane".into());
            if key.is_none() && waited >= self.blind_wait {
                return Ok(Turn { lock: None, waited: Some(waited) });
            }
            if !said && waited >= SAY_WAIT {
                said = true;
                say(&match key {
                    Some(_) => format!("waits for {}, which builds it from the same inputs", other()),
                    None => format!("waits up to {} s for {}: no record says what that builds it from", self.blind_wait.as_secs(), other()),
                });
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let waited = began.elapsed();
        file.set_len(0)?;
        file.write_all(me.as_bytes())?;
        Ok(Turn { lock: Some(Building { path, _file: file }), waited: (waited >= Duration::from_millis(100)).then_some(waited) })
    }
    // Keep the bytes we verified. Pruning may unlink the name between lookup
    // and publication, and the restored depfile controls future invalidation.
    fn read_blob(&self, id: &str) -> Result<Vec<u8>> {
        let path = self.blob(id);
        let bytes = vibeos_build::artifact_fs::verified_read(&path, "cell cache blob")?;
        if sha(&bytes) != id {
            return Err(format!("cell-cache: digest mismatch for {}", path.display()).into());
        }
        touch(&path);
        Ok(bytes)
    }
    fn put_blob(&self, bytes: &[u8]) -> Result<String> {
        let h = sha(bytes);
        let dst = self.blob(&h);
        if dst.is_file() && hash_file(&dst)? == h {
            touch(&dst);
            return Ok(h);
        }
        fs::create_dir_all(dst.parent().unwrap())?;
        let tmp = dst.with_extension(format!("tmp.{}", std::process::id()));
        let _ = fs::remove_file(&tmp);
        vibeos_build::artifact_store::write_new(&tmp, bytes).map_err(|e| Error::from(e.to_string()))?;
        // Rebuilds replace damaged blobs. Concurrent writers of this key
        // publish the same bytes, and readers never see an unfinished file.
        fs::rename(&tmp, &dst)?;
        Ok(h)
    }
    /// `put_blob` of a file: the blob shares the file's disk blocks where it can.
    fn put_file(&self, src: &Path) -> Result<String> {
        let bytes = fs::read(src)?;
        let h = sha(&bytes);
        let dst = self.blob(&h);
        if !dst.is_file() {
            fs::create_dir_all(dst.parent().unwrap())?;
            let tmp = dst.with_extension(format!("tmp.{}", std::process::id()));
            // Judged by the clone's own bytes: `src` may have changed since it was read.
            if clone_file(&fs::File::open(src)?, &tmp)? && hash_file(&tmp)? == h {
                fs::File::open(&tmp)?.sync_all()?;
                fs::set_permissions(&tmp, fs::Permissions::from_mode(0o444))?;
                fs::rename(&tmp, &dst)?;
                return Ok(h);
            }
            let _ = fs::remove_file(&tmp);
        }
        self.put_blob(&bytes)
    }
    /// Blob `id` at `dst`, sharing its disk blocks where it can. A later write to `dst` gets
    /// blocks of its own, so the blob stays as it is; a hard link would let it be changed.
    fn restore(&self, dst: &Path, id: &str) -> Result<()> {
        // Opened before it is read and checked: a blob is never written in place, so the same
        // inode still under its name has the bytes that were checked.
        let blob = fs::File::open(self.blob(id))?;
        let bytes = self.read_blob(id)?;
        if fs::read(dst).is_ok_and(|old| old == bytes) {
            return Ok(());
        }
        fs::create_dir_all(dst.parent().unwrap())?;
        let tmp = dst.with_extension(format!("cellcache.{}", std::process::id()));
        let same = blob.metadata()?.ino() == fs::metadata(self.blob(id))?.ino();
        if !(same && clone_file(&blob, &tmp)?) {
            fs::write(&tmp, bytes)?;
        }
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))?;
        fs::rename(&tmp, dst)?;
        Ok(())
    }
    fn lists(&self, action: &str) -> Vec<(SystemTime, Vec<String>)> {
        let Ok(rd) = fs::read_dir(self.action_dir(action)) else { return vec![] };
        let mut v: Vec<_> = rd
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("list-"))
            .filter_map(|e| {
                let t = e.metadata().ok()?.modified().ok()?;
                let text = fs::read_to_string(e.path()).ok()?;
                Some((t, text.lines().map(String::from).collect()))
            })
            .collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.truncate(MAX_LISTS);
        v
    }
    /// Everything recorded for the action `from`, for `to` too. An entry's writer goes first:
    /// an entry without it is not served.
    fn adopt(&self, from: &str, to: &str) -> Result<()> {
        let dir = self.action_dir(to);
        fs::create_dir_all(&dir)?;
        let mut names: Vec<_> = fs::read_dir(self.action_dir(from))?.flatten().map(|e| e.file_name()).collect();
        names.sort(); // by-, entry-, list-
        for name in names {
            let kept = ["by-", "entry-", "list-"].iter().any(|k| name.to_string_lossy().starts_with(k));
            if kept && !dir.join(&name).exists() {
                write_replace(&dir.join(&name), &fs::read(self.action_dir(from).join(&name))?)?;
            }
        }
        Ok(())
    }
    /// The entry the inputs select: (output blobs in spec order, then `blob\tname` per C
    /// archive; local depfile text; its id and who built it). One that does not say who
    /// built it is a miss.
    fn lookup(&self, action: &str, spec: &Spec, roots: &Roots, scope: &Scope) -> Result<Option<(Vec<String>, String, String)>> {
        let mut memo = HashMap::new();
        for (_, list) in self.lists(action) {
            let (ik, _) = input_key(&list, roots, scope, &mut memo)?;
            let entry = self.action_dir(action).join(format!("entry-{ik}"));
            let Ok(text) = fs::read_to_string(&entry) else { continue };
            let Ok(by) = fs::read_to_string(self.action_dir(action).join(format!("by-{ik}"))) else { continue };
            let mut blobs: Vec<String> = text.lines().map(String::from).collect();
            let Some(dep) = blobs.pop() else { continue };
            if blobs.iter().chain([&dep]).map(|b| b.split('\t').next().unwrap_or(b)).all(|b| vibeos_build::artifact_store::key(b).is_ok() && self.blob(b).is_file()) {
                let bytes = self.read_blob(&dep)?;
                let text = roots.expand(std::str::from_utf8(&bytes)
                    .map_err(|_| Error::from("cell-cache: invalid depfile"))?);
                // A recorded list cannot predict new DEPENDS in another lane.
                // Reconstruct the union before accepting even a matching key.
                // This also lets valid v1 entries survive the rollout.
                if input_list(spec, &text, roots, scope) == list {
                    return Ok(Some((blobs, text, format!("entry {} by {}", &ik[..12], by.trim_end()))));
                }
            }
        }
        Ok(None)
    }
}

fn touch(p: &Path) {
    // Pruning ranks blobs, not entries. Avoid a metadata write on every hit.
    if fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d < Duration::from_secs(3600))) {
        return;
    }
    let now = SystemTime::now();
    if let Ok(f) = fs::File::options().append(true).open(p).or_else(|_| fs::File::open(p)) {
        let _ = f.set_modified(now);
    }
}

/// A new file `dst` that shares all disk blocks with `src` (a reflink). False, with the reason
/// said once, where the file system cannot: the caller writes the bytes instead. Cell outputs
/// lay on the disk once in the cache and once more in every tree (2026-12-25).
pub(crate) fn clone_file(src: &fs::File, dst: &Path) -> Result<bool> {
    use std::os::fd::AsRawFd;
    let _ = fs::remove_file(dst);
    let new = fs::File::options().write(true).create_new(true).open(dst)?;
    // SAFETY: FICLONE takes the source's descriptor by value; both files are open.
    if unsafe { libc::ioctl(new.as_raw_fd(), libc::FICLONE, src.as_raw_fd()) } == 0 {
        return Ok(true);
    }
    let why = std::io::Error::last_os_error();
    drop(new);
    fs::remove_file(dst)?;
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| eprintln!("{} cannot share disk blocks with its source ({why}): copied", dst.display()));
    Ok(false)
}

fn run_chain(spec: &Spec) -> Result<i32> {
    // A restored .exe that cargo never wrote: delete it, so cargo's fingerprint cannot
    // call an older build fresh and leave the restored bytes in place.
    for o in &spec.outs {
        let marker = restored_marker(o);
        if marker.try_exists()? {
            if let Err(e) = fs::remove_file(o) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    return Err(e.into());
                }
            }
            fs::remove_file(&marker)?;
        }
    }
    if let Some(dir) = restored_objs(spec).filter(|d| d.exists()) {
        fs::remove_dir_all(dir)?;
    }
    let c = &spec.cmd;
    let first = c.first().ok_or("cell-cache: no command after --")?;
    let st = Command::new(first).args(&c[1..]).status()
        .map_err(|e| Error::from(format!("cell-cache: cannot run {first}: {e}")))?;
    Ok(st.code().unwrap_or(1))
}

/// The crate the edge builds (`cargo build -p <crate>`).
fn cell_crate(spec: &Spec) -> Option<&str> {
    let at = spec.cmd.iter().position(|a| a == "-p")?;
    spec.cmd.get(at + 1).map(String::as_str)
}

/// Where a hit puts the cell's C archives: `<release>/<crate>.cell-objs`, outside cargo's own
/// OUT_DIR so cargo never mistakes them for its own. vibeos-lint's scan_dropped_shim_members
/// compares them with the linked PE.
fn restored_objs(spec: &Spec) -> Option<PathBuf> {
    Some(Path::new(&spec.outs[0]).parent()?.join(format!("{}.cell-objs", cell_crate(spec)?)))
}

/// The build-script units of `krate` whose OUT_DIR a depfile names.
fn named_units<'a>(dep_text: &'a str, krate: &str) -> BTreeSet<&'a str> {
    dep_text
        .split("/release/build/")
        .skip(1)
        .filter_map(|rest| cargo_unit::named_in(rest, krate))
        .collect()
}

/// In an entry whose depfile names no unit: its C archives are from the unit cargo's record
/// names. Tools before this one took the newest unit's, and a tree at an older commit still
/// runs such a tool, so an entry without the mark is not served (2026-12-23). An old tool
/// that serves a marked entry only leaves this file under `cell-objs`, where nothing reads it.
const BY_RECORD: &str = "linked-unit-by-record";

/// Whether this cell's archives can be told only by the mark.
fn needs_mark(spec: &Spec, dep_text: &str) -> bool {
    cell_crate(spec).is_some_and(|krate| named_units(dep_text, krate).is_empty())
}

/// The build-script unit this run linked the cell in, by the records of the run itself:
/// cargo's own (cargo_unit::linked_unit), checked against any OUT_DIR the depfile names. Err
/// when they name none or disagree: the newest unit is not evidence, since a tree that went
/// back to an older profile reuses the older unit (2026-12-23).
///
/// Returns the unit's dir and the file that holds what the script printed.
fn linked_unit(
    spec: &Spec,
    krate: &str,
    release: &Path,
    dep_text: &str,
) -> std::result::Result<(PathBuf, PathBuf), String> {
    let image = Path::new(&spec.outs[0]);
    let bin = image.file_stem().unwrap_or_default().to_string_lossy();
    let named = named_units(dep_text, krate);
    let unit = match cargo_unit::linked_unit(release, krate, &bin, image)? {
        Some(u) if named.is_empty() || named.contains(u.as_str()) => u,
        Some(u) => return Err(format!("cargo linked it in {u}, but its depfile names another unit")),
        None if named.len() == 1 => named.into_iter().collect(),
        None => return Err("nothing records which build-script unit it was linked in".into()),
    };
    let dir = release.join("build").join(&unit);
    match cargo_unit::script_runs(release)
        .into_iter()
        .find(|(_, id, _)| *id == unit)
    {
        Some((_, _, output)) => Ok((dir, output)),
        None => Err(format!("{} has no build-script output", dir.display())),
    }
}

/// The `out/objs/lib*.a` this run linked from. The inner Err says why that is not known: the
/// caller then records nothing, as a hit would hand the archives to every lane.
fn linked_objs(spec: &Spec, dep_text: &str) -> Result<std::result::Result<Vec<PathBuf>, String>> {
    let (Some(krate), Some(release)) = (cell_crate(spec), Path::new(&spec.outs[0]).parent()) else {
        return Ok(Ok(vec![]));
    };
    let objs = match linked_unit(spec, krate, release, dep_text) {
        Ok((unit, _)) => unit.join("out/objs"),
        Err(why) => return Ok(Err(why)),
    };
    if !objs.is_dir() {
        return Ok(Ok(vec![]));
    }
    let mut found = vec![];
    for e in fs::read_dir(objs)? {
        let p = e?.path();
        let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if name.starts_with("lib") && name.ends_with(".a") && p.is_file() {
            found.push(p);
        }
    }
    found.sort();
    Ok(Ok(found))
}

/// The extract scan_import_shadows judges a restored cell by, from the archives this link read
/// (vibeos-build's link_facts). Err says why there is none: the cell is recorded without it,
/// and a tree that restores it cannot judge that rule.
fn import_facts(spec: &Spec, roots: &Roots, dep_text: &str) -> std::result::Result<String, String> {
    let (Some(krate), Some(release)) = (cell_crate(spec), Path::new(&spec.outs[0]).parent()) else {
        return Err("no crate named".into());
    };
    let (_, output) = linked_unit(spec, krate, release, dep_text)?;
    let line = fs::read_to_string(&output).map_err(|e| format!("{}: {e}", output.display()))?;
    let archives: Vec<PathBuf> =
        link_facts::link_archives(&line).map(|a| roots.expand(&roots.norm(a)).into()).collect();
    let nm = Path::new(&roots.canon).join(".build-tools/llvm-mingw/bin/llvm-nm");
    let defs = link_facts::of_archives(&nm, &archives)?;
    let image = fs::read(&spec.outs[0]).map_err(|e| e.to_string())?;
    Ok(link_facts::write(&defs, &image))
}

/// The rustc warnings of the bodies a cell built privately, under `cell-objs`.
const PRIVATE_WARNINGS: &str = "private-warnings.jsonl";

/// The store actions a cell's bodies came from, one `{consumer, action_key}` row each.
const STORE_REFS: &str = "store-refs.jsonl";

/// The rows for every store archive this cell's link read: the refs its build scripts'
/// store requests left in their OUT_DIRs (vibeos-build's artifact_runtime.rs remember_ref).
/// None when the link read no store archive; an error when one has no row, since a hit
/// could not then pin it.
fn store_refs(dep_text: &str, scope: &Scope) -> Result<Option<Vec<u8>>> {
    let stored: BTreeSet<String> = depfile_inputs(dep_text).into_iter().filter(|p| under(p, &scope.store)).collect();
    if stored.is_empty() {
        return Ok(None);
    }
    let cell = scope.cell_dir.as_deref().ok_or("store archives without CARGO_TARGET_DIR")?;
    let list = |d: PathBuf| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let mut rows = BTreeSet::new();
    let mut named = BTreeSet::new();
    // <cell>/<triple>/release/build/<unit>/out/body-storage/refs/<ref>.json
    for triple in list(cell.into()) {
        let release = triple.join("release");
        let own = cargo_unit::unit_dirs(&release)
            .into_iter()
            .map(|(_, dir)| dir);
        for unit in list(release.join("build")).into_iter().chain(own) {
            for f in list(unit.join("out/body-storage/refs")).into_iter().filter(|f| f.extension().is_some_and(|x| x == "json")) {
                let v: serde_json::Value = serde_json::from_slice(&fs::read(&f)?)?;
                let (Some(consumer), Some(action), Some(archive)) =
                    (v["consumer"].as_str(), v["action_key"].as_str(), v["archive"].as_str()) else {
                    return Err(format!("store ref {}: not a consumer/action_key/archive row", f.display()).into());
                };
                if stored.contains(archive) {
                    named.insert(archive.to_owned());
                    rows.insert(serde_json::json!({"consumer":consumer,"action_key":action}).to_string());
                }
            }
        }
    }
    let missing: Vec<&String> = stored.difference(&named).collect();
    if !missing.is_empty() {
        return Err(format!("{} store archive(s) with no ref in the cell's build scripts: {}", missing.len(),
            missing.iter().map(|m| m.as_str()).collect::<Vec<_>>().join(" ")).into());
    }
    Ok(Some(rows.into_iter().map(|r| r + "\n").collect::<String>().into_bytes()))
}

/// Bind this lane to each recorded action, as the build scripts a hit skips would have,
/// so store GC keeps the bodies the restored cell links. The consumer is the script's,
/// renamed `cell-cache:`: its OUT_DIR may not exist in this lane, and a `cargo:` ref whose
/// OUT_DIR is gone counts as dead. False when an action is gone or no longer verifies: the
/// cell builds instead. Without a build supervisor (a raw ninja) there is no session to
/// pin with; the blob check above stands alone, as before.
fn bind_store_refs(rows: &[u8], env: &BTreeMap<String, String>) -> Result<bool> {
    let Some(sup) = env.get("VIBEOS_ARTIFACT_SUPERVISOR").filter(|s| !s.is_empty()) else {
        return Ok(true);
    };
    let state: serde_json::Value = serde_json::from_slice(&fs::read(sup)?)?;
    let field = |k: &str| state[k].as_str().ok_or_else(|| Error::from(format!("supervisor {sup}: no {k}")));
    let store = vibeos_build::artifact_store::Store::new(Path::new(field("store_root")?)).map_err(|e| Error::from(e.to_string()))?;
    let session = store.attach_session(field("session_token")?).map_err(|e| Error::from(e.to_string()))?;
    let lane = field("repo")?;
    let mut wanted = Vec::new();
    for line in std::str::from_utf8(rows).map_err(|e| Error::from(e.to_string()))?.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line)?;
        let (Some(consumer), Some(action)) = (v["consumer"].as_str(), v["action_key"].as_str()) else {
            return Err(format!("store refs row: {line}").into());
        };
        let consumer = format!("cell-cache:{}", consumer.strip_prefix("cargo:").unwrap_or(consumer));
        wanted.push((consumer, action.to_owned()));
    }
    let wanted: Vec<(&str, &str)> = wanted.iter().map(|(c, a)| (c.as_str(), a.as_str())).collect();
    Ok(store.bind_all(lane, &wanted, &session).is_ok())
}
const PRIVATE_BODY: &str = "/out/body-storage/";

/// Whether nothing a cargo unit compiled from changed since, by its own dep-info as cargo
/// judges it. The cell's depfile cannot say: it also names `<crate>/../cnt-rust/Cargo.toml`
/// and source dirs, and one touched long after the body was built refused user32 for good.
fn unit_is_current(unit: &cargo_unit::Unit, release: &Path, workspace: &Path) -> bool {
    let modified = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    let Some(built) = modified(&unit.fingerprint.join("invoked.timestamp")) else {
        return false;
    };
    let Some(text) = unit
        .dep_info(release)
        .and_then(|p| fs::read_to_string(p).ok())
    else {
        return false;
    };
    // A relative source is relative to the workspace cargo ran in.
    depfile_inputs(text.lines().next().unwrap_or_default()).iter()
        .all(|d| modified(&workspace.join(d)).is_some_and(|t| t <= built))
}

/// The warnings of every crate compiled for this cell's private bodies, one row per cargo unit
/// in the artifact store's diagnostics form, or None when it has no such body. They compile in
/// `target/body-storage-v1-<arch>-*`, which a lane that hits never fills; vibeos-lint's
/// rust_ub_deny reads this instead. A private body with no current unit is an error, so the
/// cell is not recorded.
fn private_warnings(spec: &Spec, dep_text: &str, scope: &Scope) -> Result<Option<Vec<u8>>> {
    if !dep_text.contains(PRIVATE_BODY) {
        return Ok(None);
    }
    let target = scope.target_dir.as_deref().ok_or("a private body without CARGO_TARGET_DIR")?;
    let arch = spec.outs[0].split_once("/cell-link-v1-").and_then(|(_, r)| r.split('-').next())
        .ok_or("a private body outside a cell-link dir")?;
    let deps = depfile_inputs(dep_text);
    let mut bodies: BTreeMap<String, bool> = BTreeMap::new();
    let mut crates: BTreeSet<&str> = BTreeSet::new();
    for d in &deps {
        if let Some((_, rest)) = d.split_once(PRIVATE_BODY) {
            let name = Path::new(rest).file_stem().unwrap_or_default().to_string_lossy().into_owned();
            bodies.insert(name.strip_prefix("lib").unwrap_or(&name).to_string(), false);
        } else if let Some((krate, _)) = d.split_once("/sdk/lib/rust/").and_then(|(_, r)| r.split_once('/')) {
            if krate != "target" {
                crates.insert(krate);
            }
        }
    }
    let list = |d: PathBuf| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let shard = format!("body-storage-v1-{arch}-");
    let mut rows = BTreeMap::new();
    for dir in list(target.into()).into_iter().filter(|d| name(d).starts_with(&shard)) {
        let releases = list(dir).into_iter().map(|triple| triple.join("release"));
        let units = releases
            .map(|r| Ok((cargo_unit::units(&r)?, r)))
            .collect::<Result<Vec<_>>>()?;
        for (unit, release) in units
            .iter()
            .flat_map(|(units, r)| units.iter().map(move |u| (u, r)))
        {
            let (id, krate) = (unit.id(), unit.pkg.as_str());
            if !crates.contains(krate)
                || !unit_is_current(unit, release, Path::new(target).parent().unwrap())
            {
                continue; // not this cell's, or left over from an earlier edit
            }
            let files = list(unit.fingerprint.clone());
            if !files.iter().any(|f| name(f).starts_with("lib-") && name(f).ends_with(".json")) {
                continue; // a build script's unit
            }
            let mut messages = vec![];
            for f in files.iter().filter(|f| name(f).starts_with("output-lib-")) {
                for line in fs::read_to_string(f)?.lines().filter(|l| !l.trim().is_empty()) {
                    messages.push(serde_json::from_str::<serde_json::Value>(line)?);
                }
            }
            if let Some(seen) = bodies.get_mut(&krate.replace('-', "_")) {
                *seen = true;
            }
            rows.insert(id, messages);
        }
    }
    if let Some((body, _)) = bodies.iter().find(|(_, seen)| !**seen) {
        return Err(format!("no current cargo unit for the private body {body}").into());
    }
    let mut out = String::new();
    for (unit, messages) in rows {
        out += &format!("{}\n", serde_json::json!({"unit": unit, "messages": messages}));
    }
    Ok(Some(out.into_bytes()))
}

fn restored_marker(out: &str) -> PathBuf {
    PathBuf::from(format!("{out}.cell-cache"))
}

fn cap_bytes(env: &BTreeMap<String, String>) -> u64 {
    env.get("VIBEOS_CELL_CACHE_MAX_GIB").and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_CAP_GIB) << 30
}

/// Drop least-recently-used blobs past the cap, at most hourly. An entry whose blob is
/// gone is a miss, so this never needs to touch entries.
fn prune(cache: &Cache, cap: u64) {
    let stamp = cache.dir.join("last-prune");
    if fs::metadata(&stamp).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().unwrap_or_default() < Duration::from_secs(3600)) {
        return;
    }
    let _ = fs::write(&stamp, b"");
    let mut blobs = vec![];
    for shard in fs::read_dir(cache.dir.join("blobs")).into_iter().flatten().flatten() {
        for b in fs::read_dir(shard.path()).into_iter().flatten().flatten() {
            if let Ok(m) = b.metadata() {
                blobs.push((m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len(), b.path()));
            }
        }
    }
    let mut total: u64 = blobs.iter().map(|b| b.1).sum();
    blobs.sort();
    for (_, len, p) in blobs {
        if total <= cap {
            break;
        }
        if fs::remove_file(&p).is_ok() {
            total -= len;
        }
    }
}

pub struct Outcome {
    pub hit: bool,
    pub rc: i32,
    pub note: String,
}

/// Serve the edge from the cache or run it and record it.
pub fn serve(spec: &Spec, cache: &Cache, roots: &Roots, env: &BTreeMap<String, String>) -> Result<Outcome> {
    let started = SystemTime::now();
    let mut o = serve_with(spec, cache, roots, env, &toolchain_identity(Path::new(&roots.canon)))?;
    if spec.body_archives && o.rc == 0 {
        // Never the cell's failure: without it the coverage check goes by dates, as it did.
        let why = record_body_sources(spec, roots, env, o.hit, started).unwrap_or_else(|e| Some(e.to_string()));
        if let Some(why) = why {
            o.note.push_str(&format!("; body sources not recorded: {why}"));
        }
    }
    Ok(o)
}

/// First line of `<exe>.body-sources`. vibeos-lint's binary/cohab.rs reads the file.
const BODY_SOURCES: &str = "vibeos-body-sources-v1";

/// Say beside the .exe which source contents its body archive was built from: the archive's
/// hash, then the hash of every Rust source the depfile names. An archive whose bytes a
/// rebuild did not change keeps its old mtime, and git re-dates files it does not change, so
/// comparing dates calls a current archive stale (gate 20261222-044110).
///
/// The record is a fact about one archive hash, so it stays true when a later run cannot
/// write a new one. Some(why) when this run proves nothing: an input changed during it, or
/// cargo cannot have seen a change because the changed file is dated before the last record.
fn record_body_sources(spec: &Spec, roots: &Roots, env: &BTreeMap<String, String>, hit: bool, started: SystemTime) -> Result<Option<String>> {
    let dep_text = fs::read_to_string(&spec.depfile)?;
    let cell_dir = spec.env.iter().find_map(|e| e.strip_prefix("CARGO_TARGET_DIR="))
        .or_else(|| env.get("CARGO_TARGET_DIR").map(String::as_str))
        .map(|d| roots.expand(&roots.norm(d)));
    let scope = Scope { target_dir: cell_dir.map(cargo_tree), ..Scope::default() };
    // A hit's depfile names no archive: its copy is under cell-objs.
    let archives = if hit {
        let dir = restored_objs(spec).ok_or("no crate in the cell's command")?.join(BODY_DIR);
        let mut v = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<std::io::Result<Vec<_>>>()?;
        v.retain(|p| p.extension().is_some_and(|e| e == "a"));
        v.sort();
        v
    } else {
        body_archives(&dep_text)
    };
    if archives.is_empty() {
        return Ok(Some("no body archive".into()));
    }
    let list = input_list(spec, &dep_text, roots, &scope);
    if !hit && seeded_with_old_fingerprints(&list, roots, &scope) {
        return Ok(Some("this tree was seeded with old cargo fingerprints".into()));
    }
    let mut dirs = BTreeSet::new();
    let mut files = BTreeMap::new();
    for p in depfile_inputs(&dep_text) {
        let p = roots.norm(&p);
        let real = PathBuf::from(roots.expand(&p));
        let Some(rel) = p.strip_prefix(&format!("{TOKEN}/")) else { continue };
        if under(&real.to_string_lossy(), &scope.target_dir) || !rel.starts_with("sdk/lib/rust/") {
            continue;
        }
        let mut found = vec![];
        if real.is_dir() {
            walk(&real, &real, &mut found)?;
            dirs.insert(rel.to_owned());
        } else {
            files.insert(rel.to_owned(), real);
            continue;
        }
        files.extend(found.into_iter().filter(|(_, f)| f.is_file()).map(|(sub, f)| (format!("{rel}/{sub}"), f)));
    }
    let path = PathBuf::from(format!("{}.body-sources", spec.outs[0]));
    let last = fs::read_to_string(&path).unwrap_or_default();
    let last_at = fs::metadata(&path).and_then(|m| m.modified()).ok();
    let last: BTreeMap<&str, &str> = last.lines().filter_map(|l| l.split_once('\t').map(|(id, rel)| (rel, id))).collect();
    let mut text = format!("{BODY_SOURCES}\n");
    for a in &archives {
        text.push_str(&format!("archive\t{}\n", hash_file(a)?));
    }
    for d in &dirs {
        text.push_str(&format!("dir\t{d}\n"));
    }
    for (rel, f) in &files {
        let id = hash_file(f)?;
        let when = fs::metadata(f)?.modified()?;
        if when + MTIME_SLACK >= started {
            return Ok(Some(format!("{rel} changed during the build")));
        }
        if !hit && last_at.is_some_and(|t| when <= t) && last.get(rel.as_str()).is_some_and(|old| *old != id) {
            return Ok(Some(format!("{rel} changed but is dated before the last build, so cargo did not see it; touch it")));
        }
        text.push_str(&format!("{id}\t{rel}\n"));
    }
    write_replace(&path, text.as_bytes())?;
    Ok(None)
}

fn serve_with(spec: &Spec, cache: &Cache, roots: &Roots, env: &BTreeMap<String, String>, toolchain: &BTreeMap<String, String>) -> Result<Outcome> {
    let cell_dir = spec.env.iter().find_map(|e| e.strip_prefix("CARGO_TARGET_DIR="))
        .or_else(|| env.get("CARGO_TARGET_DIR").map(String::as_str))
        .map(|d| roots.expand(&roots.norm(d)));
    let scope = Scope {
        target_dir: cell_dir.clone().map(cargo_tree),
        store: cache.dir.parent().map(|p| p.to_string_lossy().into_owned()),
        cell_dir,
    };
    if let Some(why) = bypass_reason(spec, env) {
        return Ok(Outcome { hit: false, rc: run_chain(spec)?, note: format!("bypass: {why}") });
    }
    let mut tools = match arg_files(spec, roots) {
        Ok(t) => t,
        Err(e) => return Ok(Outcome { hit: false, rc: run_chain(spec)?, note: format!("bypass: {e}") }),
    };
    tools.extend(toolchain.iter().map(|(k, v)| (k.clone(), v.clone())));
    let action = action_key(spec, roots, env, &tools);
    let before = action_with_whole_manifest(spec, roots, env, &tools);
    let from = std::cell::RefCell::new(String::new());
    let lookup = || -> Result<bool> {
        let mut found = cache.lookup(&action, spec, roots, &scope)?;
        if let (None, Some(before)) = (&found, &before) {
            // The same check of every input's content as under its own key.
            found = cache.lookup(before, spec, roots, &scope)?;
            if let Some((_, _, by)) = &mut found {
                cache.adopt(before, &action)?;
                by.push_str(", from the old key");
            }
        }
        let Some((blobs, text, by)) = found else {
            return Ok(false);
        };
        let (objs, outs): (Vec<_>, Vec<_>) = blobs.into_iter().partition(|b| b.contains('\t'));
        if outs.len() != spec.outs.len() {
            return Ok(false);
        }
        // Recorded before this cell asked for its body archives: build it once more.
        if spec.body_archives && !objs.iter().any(|o| o.split_once('\t').is_some_and(|(_, n)| n.starts_with(BODY_DIR))) {
            return Ok(false);
        }
        // Recorded by a tool that chose the archives' unit by date: build it once more.
        if needs_mark(spec, &text) && !objs.iter().any(|o| o.ends_with(&format!("\t{BY_RECORD}"))) {
            return Ok(false);
        }
        // Recorded before entries carried these warnings: build it once more.
        if text.contains(PRIVATE_BODY) && !objs.iter().any(|o| o.ends_with(&format!("\t{PRIVATE_WARNINGS}"))) {
            return Ok(false);
        }
        // rust_ub_deny reads each store-served body's warnings through its blob, so a hit
        // whose bodies the store has since collected would be one nobody can check.
        let stored: Vec<String> = depfile_inputs(&text).into_iter().filter(|p| under(p, &scope.store)).collect();
        if stored.iter().any(|p| !Path::new(p).exists()) {
            return Ok(false);
        }
        if !stored.is_empty() {
            // Recorded before entries carried their store refs: build it once more.
            let Some(refs) = objs.iter().find_map(|o| o.strip_suffix(&format!("\t{STORE_REFS}"))) else {
                return Ok(false);
            };
            // Bound before anything is restored, so GC cannot take a body in between.
            if !bind_store_refs(&cache.read_blob(refs)?, env)? {
                return Ok(false);
            }
        }
        for (o, b) in spec.outs.iter().zip(&outs) {
            fs::create_dir_all(Path::new(o).parent().unwrap())?;
            // The marker holds the depfile as recorded, so a check can still see what the
            // restored one leaves out (vibeos-lint's rust_ub_deny reads the store blobs).
            fs::write(restored_marker(o), &text)?;
            cache.restore(Path::new(o), b)?;
        }
        if let Some(dir) = restored_objs(spec) {
            if dir.exists() {
                fs::remove_dir_all(&dir)?;
            }
            // Made even when empty: "this cell built no such archive" is an answer.
            fs::create_dir_all(&dir)?;
            for (id, name) in objs.iter().filter_map(|o| o.split_once('\t')) {
                cache.restore(&dir.join(name), id)?;
            }
        }
        // A fresh consumer has neither the producer's Cargo intermediates
        // nor its store pins. Keep the same external inputs as record().
        let text = without_dir(&text, scope.store.as_deref());
        fs::write(&spec.depfile, without_dir(&text, scope.target_dir.as_deref()))?;
        from.replace(by);
        Ok(true)
    };
    let hit = |why: &str| Outcome {
        hit: true, rc: 0, note: format!("hit {}{why}, {}", &action[..12], from.borrow()),
    };
    if matches!(lookup(), Ok(true)) {
        return Ok(hit(""));
    }
    // This runs before host-jobs acquires a CPU slot. Never use another
    // lane's return code: rehash our own inputs after obtaining ownership,
    // even when the previous producer finished just before try_lock().
    let me = writer(roots);
    let say = |what: &str| say_wait(spec, env, what);
    let mut waits = Duration::ZERO;
    let guard = loop {
        let key = cache.building_key(&action, roots, &scope);
        let turn = match cache.producer(&action, key.as_deref(), &me, &say) {
            Ok(turn) => turn,
            Err(e) => return Ok(Outcome {
                hit: false, rc: run_chain(spec)?, note: format!("bypass: cell lock: {e}"),
            }),
        };
        if let Some(t) = turn.waited {
            waits += t;
            let current = arg_files(spec, roots).map(|mut files| {
                files.extend(toolchain_identity(Path::new(&roots.canon)));
                files
            });
            if current.as_ref().ok() != Some(&tools) {
                drop(turn);
                return Ok(Outcome {
                    hit: false, rc: run_chain(spec)?, note: "bypass: tools changed while waiting".into(),
                });
            }
        }
        match lookup() {
            Ok(true) if waits.is_zero() => return Ok(hit(" after recheck")),
            Ok(true) => return Ok(hit(&format!(" after a wait of {:.0} s", waits.as_secs_f64()))),
            Ok(false) => {}
            Err(e) => eprintln!("cell-cache: restore failed, building: {e}"),
        }
        // The first build of this cell is recorded now, so its inputs are known: queue again
        // with those that share ours, not behind everyone who waited for that one.
        if key.is_none() && turn.lock.is_some() && cache.building_key(&action, roots, &scope).is_some() {
            continue;
        }
        break turn.lock;
    };
    let started = SystemTime::now();
    let rc = run_chain(spec)?;
    if rc != 0 {
        return Ok(Outcome { hit: false, rc, note: "miss (failed)".into() });
    }
    let mut note = match record(spec, cache, roots, &scope, &action, started) {
        Ok(n) => n,
        Err(e) => format!("miss, not recorded: {e}"),
    };
    if !waits.is_zero() {
        note.push_str(&format!("; built after a wait of {:.0} s", waits.as_secs_f64()));
    }
    drop(guard);
    prune(cache, cap_bytes(env));
    Ok(Outcome { hit: false, rc: 0, note })
}

/// The file in a run's folder where its cells say that they wait. Ninja holds an edge's own
/// output back until the edge ends, so the build prints these lines as they come.
pub const WAITS: &str = "cell-waits.log";

fn say_wait(spec: &Spec, env: &BTreeMap<String, String>, what: &str) {
    let line = format!("cell-cache: {} {what}\n", cell_name(spec));
    eprint!("{line}");
    if let Some(run) = env.get("VIBEOS_JOB_RUN").filter(|r| !r.is_empty()) {
        // One write per line: cells of the same run append at the same time.
        let _ = fs::File::options().create(true).append(true).open(Path::new(run).join(WAITS))
            .and_then(|mut f| f.write_all(line.as_bytes()));
    }
}

fn cell_name(spec: &Spec) -> String {
    Path::new(&spec.outs[0]).file_name().map_or_else(|| spec.outs[0].clone(), |n| n.to_string_lossy().into_owned())
}

/// A depfile with every path under `dir` dropped. A hit restores the depfile without the
/// artifact store's blobs: the build script that normally binds them to the lane (and so
/// keeps GC off them) did not run, and a blob GC then removed would be a missing input
/// ninja reruns the edge for on every build. The bodies' source watches stay, so a body
/// change still reaches the edge.
pub fn without_dir(text: &str, dir: Option<&str>) -> String {
    let Some(dir) = dir else { return text.to_string() };
    let prefix = format!("{}/", dir.trim_end_matches('/'));
    let mut out = String::with_capacity(text.len());
    let joined = text.replace("\\\r\n", " ").replace("\\\n", " ");
    for line in joined.split_inclusive('\n') {
        let Some(colon) = find_rule_colon(line.trim_end()) else {
            out.push_str(line);
            continue;
        };
        // Cargo also writes the actual output under target. Preserve its rule.
        let mut rest = &line[colon + 1..];
        if line.starts_with(&prefix) && rest.trim().is_empty() {
            continue; // phony prerequisite
        }
        let mut kept = String::from(&line[..=colon]);
        while let Some(i) = rest.find(&prefix) {
            let boundary = i == 0 || rest[..i].ends_with(|c: char| c == ' ' || c == '\t');
            if !boundary {
                kept.push_str(&rest[..i + prefix.len()]);
                rest = &rest[i + prefix.len()..];
                continue;
            }
            kept.push_str(rest[..i].trim_end_matches([' ', '\t']));
            let mut escaped = false;
            let end = rest[i..].find(|c: char| {
                let boundary = !escaped && c.is_whitespace();
                escaped = !escaped && c == '\\';
                boundary
            }).map_or(rest.len(), |e| i + e);
            rest = &rest[end..];
        }
        kept.push_str(rest);
        out.push_str(&kept);
    }
    out
}

fn input_list(spec: &Spec, dep_text: &str, roots: &Roots, scope: &Scope) -> Vec<String> {
    let outs: BTreeSet<String> = spec.outs.iter().map(|o| roots.norm(o)).collect();
    let list = spec.inputs.iter().cloned().chain(depfile_inputs(dep_text))
        .map(|p| roots.norm(&p))
        .filter(|p| !outs.contains(p) && !under(&roots.expand(p), &scope.target_dir))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    vibeos_build::ccdb_shards::without_covered_shards(list)
}

/// Clock lag between a file's mtime and `started`, the cell's own stamp from
/// SystemTime::now(). Mtimes come from the kernel's coarse clock, at most one tick behind:
/// 4 ms at HZ=250 (5 ms worst over 20,000 XFS writes), 10 ms at HZ=100.
/// - Written after the start: its mtime is at most a tick before `started`, so it is
///   always refused. This is the direction correctness needs.
/// - Written just before the start: refused if within the margin, which costs a miss and
///   never a wrong entry. One second was too wide: ninja starts a cell right after the
///   edge that made its last input (a .tlb), and those cells were never recorded.
/// - Not caught at any margin: a change during the run that keeps an old mtime (`cp -p`,
///   an older file renamed into place). Ninja finishes the build's own producers first.
const MTIME_SLACK: Duration = Duration::from_millis(20);

/// `<worktree> @ <commit>`: who built an entry. The commit is HEAD, for finding the build;
/// the entry's key already covers what the sources held.
fn writer(roots: &Roots) -> String {
    let tree = roots.real.as_ref().unwrap_or(&roots.canon);
    let head = Command::new("git").args(["-C", tree, "rev-parse", "--short=12", "HEAD"]).output().ok()
        .filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned());
    format!("{tree} @ {}", head.as_deref().unwrap_or("unknown"))
}

/// Whether a source here carries a seed's 2001 date without the marker that the seed dropped
/// cargo's fingerprints first. Cargo judges path crates by date, so such a tree can link a
/// unit built from older sources, and recording it would serve that to every lane under the
/// current sources' key (2026-12-21).
fn seeded_with_old_fingerprints(list: &[String], roots: &Roots, scope: &Scope) -> bool {
    !Path::new(&roots.canon).join(crate::cli_seed::FORGOTTEN).is_file()
        && list.iter().map(|p| roots.expand(p)).filter(|p| !under(p, &scope.store)).any(|p| {
            fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t == SystemTime::UNIX_EPOCH + crate::cli_seed::OLD)
        })
}

fn record(spec: &Spec, cache: &Cache, roots: &Roots, scope: &Scope, action: &str, started: SystemTime) -> Result<String> {
    let dep_text = fs::read_to_string(&spec.depfile)?;
    let list = input_list(spec, &dep_text, roots, scope);
    let mut memo = HashMap::new();
    let (ik, newest) = input_key(&list, roots, scope, &mut memo)?;
    // An input written during the run may not be what the run read: don't record.
    if newest + MTIME_SLACK >= started {
        return Ok("miss, not recorded: an input changed during the build".into());
    }
    if seeded_with_old_fingerprints(&list, roots, scope) {
        return Ok("miss, not recorded: this tree was seeded by a tool that kept old cargo \
                   fingerprints, so cargo may have linked old code".into());
    }
    let objs = match linked_objs(spec, &dep_text)? {
        Ok(objs) => objs,
        Err(why) => return Ok(format!("miss, not recorded: {why}")),
    };
    let mut blobs = vec![];
    for o in &spec.outs {
        blobs.push(cache.put_file(Path::new(o))?);
    }
    for a in objs {
        let name = a.file_name().unwrap().to_string_lossy().into_owned();
        blobs.push(format!("{}\t{name}", cache.put_file(&a)?));
    }
    if needs_mark(spec, &dep_text) {
        blobs.push(format!("{}\t{BY_RECORD}", cache.put_blob(b"cargo\n")?));
    }
    if spec.body_archives {
        let found = body_archives(&dep_text);
        if found.is_empty() {
            // Recording it anyway would make every later lookup miss without a word.
            return Ok("miss, not recorded: body-archives asked for, but the depfile names no \
                       out/body-storage archive".into());
        }
        if let Some(stubs) = stubs_object(&found[0]) {
            blobs.push(format!("{}\t{STUBS_OBJECT}", cache.put_file(Path::new(&stubs))?));
        }
        for a in found {
            let name = a.file_name().unwrap().to_string_lossy().into_owned();
            blobs.push(format!("{}\t{BODY_DIR}{name}", cache.put_file(&a)?));
        }
    }
    if let Some(rows) = private_warnings(spec, &dep_text, scope)? {
        blobs.push(format!("{}\t{PRIVATE_WARNINGS}", cache.put_blob(&rows)?));
    }
    if let Some(rows) = store_refs(&dep_text, scope)? {
        blobs.push(format!("{}\t{STORE_REFS}", cache.put_blob(&rows)?));
    }
    let no_facts = match import_facts(spec, roots, &dep_text) {
        Ok(facts) => {
            blobs.push(format!("{}\t{}", cache.put_blob(facts.as_bytes())?, link_facts::FILE));
            String::new()
        }
        Err(why) => format!(", without link facts: {why}"),
    };
    blobs.push(cache.put_blob(roots.norm(&dep_text).as_bytes())?);
    let dir = cache.action_dir(action);
    fs::create_dir_all(&dir)?;
    let list_text = list.join("\n") + "\n";
    write_replace(&dir.join(format!("list-{}", &sha(list_text.as_bytes())[..16])), list_text.as_bytes())?;
    let by = writer(roots);
    // Before the entry: an entry without it is not served.
    write_replace(&dir.join(format!("by-{ik}")), format!("{by}\n").as_bytes())?;
    write_replace(&dir.join(format!("entry-{ik}")), (blobs.join("\n") + "\n").as_bytes())?;
    Ok(format!("miss, recorded {} ({} inputs), entry {} by {by}{no_facts}", &action[..12], list.len(), &ik[..12]))
}

fn write_replace(p: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = p.with_extension(format!("tmp.{}", std::process::id()));
    let mut f = fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    fs::rename(&tmp, p)?;
    Ok(())
}

/// `test-infra cell-cache --spec FILE -- LAUNCHER... cargo build ...`.
pub fn execute(root: &Path, argv: &[String]) -> Result<i32> {
    const USAGE: &str = "usage: test-infra cell-cache --spec FILE -- COMMAND...";
    let (flag, spec_path, dashes) = (argv.first(), argv.get(1), argv.get(2));
    if flag.map(String::as_str) != Some("--spec") || dashes.map(String::as_str) != Some("--") || argv.len() < 4 {
        return Err(USAGE.into());
    }
    let mut spec = parse_spec(&fs::read_to_string(spec_path.unwrap())?)?;
    spec.cmd = argv[3..].to_vec();
    let env: BTreeMap<String, String> = std::env::vars().collect();
    let canon = root.to_string_lossy().into_owned();
    let roots = Roots { real: real_root(&canon), canon };
    let store = env.get("VIBEOS_ARTIFACT_STORE_ROOT").filter(|v| !v.is_empty()).map(PathBuf::from)
        .or_else(|| env.get("HOME").map(|h| Path::new(h).join("vibeos-artifact-store")));
    let Some(store) = store else {
        return run_chain(&spec);
    };
    let cache = Cache { dir: store.join(DIR), blind_wait: BLIND_WAIT };
    let started = std::time::Instant::now();
    let o = serve(&spec, &cache, &roots, &env)?;
    // One line per cell, always: a lane sees what missed and why without opting in.
    eprintln!("cell-cache: {} {} ({:.1}s)", cell_name(&spec), o.note, started.elapsed().as_secs_f64());
    Ok(o.rc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(canon: &Path, real: Option<&Path>) -> Roots {
        Roots { canon: canon.to_string_lossy().into(), real: real.map(|r| r.to_string_lossy().into()) }
    }

    /// The physical start of each extent of `p`.
    fn extents(p: &Path) -> Vec<u64> {
        use std::os::fd::AsRawFd;
        let f = fs::File::open(p).unwrap();
        f.sync_all().unwrap();
        // struct fiemap (32 bytes) and room for 64 struct fiemap_extent (56 bytes each).
        let mut b = vec![0u64; 4 + 7 * 64];
        b[1] = u64::MAX;
        b[3] = 64;
        const FS_IOC_FIEMAP: u64 = 0xC020_660B;
        let rc = unsafe { libc::ioctl(f.as_raw_fd(), FS_IOC_FIEMAP as _, b.as_mut_ptr()) };
        assert_eq!(rc, 0, "{}", std::io::Error::last_os_error());
        let n = (b[2] >> 32) as usize;
        (0..n).map(|i| b[4 + 7 * i + 1]).collect()
    }

    #[test]
    fn tree_and_cache_share_disk_blocks_and_a_write_to_one_leaves_the_other() {
        let t = tempfile::tempdir().unwrap();
        let cache = Cache { dir: t.path().join("cells"), blind_wait: BLIND_WAIT };
        let (made, back) = (t.path().join("made.exe"), t.path().join("deep/back.exe"));
        let bytes: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        fs::write(&made, &bytes).unwrap();
        let can = clone_file(&fs::File::open(&made).unwrap(), &t.path().join("probe")).unwrap();
        let id = cache.put_file(&made).unwrap();
        // As old as can be: a restored file is dated now, not with the blob's date, or ninja
        // would find it older than its inputs.
        let blob = cache.blob(&id);
        fs::File::open(&blob).unwrap().set_modified(SystemTime::UNIX_EPOCH).unwrap();
        let started = SystemTime::now() - Duration::from_secs(2);
        cache.restore(&back, &id).unwrap();
        assert!(fs::metadata(&back).unwrap().modified().unwrap() >= started);
        assert_eq!((fs::read(&blob).unwrap(), fs::read(&back).unwrap()), (bytes.clone(), bytes.clone()));
        assert_eq!(fs::metadata(&blob).unwrap().permissions().mode() & 0o777, 0o444);
        assert_eq!(fs::metadata(&back).unwrap().permissions().mode() & 0o777, 0o755);
        assert_ne!(fs::metadata(&blob).unwrap().ino(), fs::metadata(&back).unwrap().ino());
        if can {
            assert_eq!(extents(&made), extents(&blob));
            assert_eq!(extents(&blob), extents(&back));
        } else {
            eprintln!("no shared blocks on {}: only the copies were tested", t.path().display());
        }
        // Linking steps rewrite the output in place.
        use std::io::{Seek, Write};
        let mut f = fs::File::options().write(true).open(&back).unwrap();
        f.seek(std::io::SeekFrom::Start(5000)).unwrap();
        f.write_all(b"patched").unwrap();
        assert!(cache.read_blob(&id).unwrap() == bytes, "the blob is untouched");
        // A damaged blob is refused, not handed on.
        fs::set_permissions(&blob, fs::Permissions::from_mode(0o644)).unwrap();
        fs::write(&blob, "other").unwrap();
        assert!(cache.restore(&back, &id).is_err());
    }

    #[test]
    fn spec_round_trip_and_errors() {
        let s = parse_spec(&format!("{SCHEMA}\nout\t/w/a.exe\ndepfile\t/w/a.d\ninput\t/w/x\nenv\tRUSTFLAGS=-C a b\n")).unwrap();
        assert_eq!(s.env, vec!["RUSTFLAGS=-C a b".to_string()]);
        assert_eq!(s.inputs, vec!["/w/x".to_string()]);
        assert!(parse_spec("nope\n").is_err());
        assert!(parse_spec(&format!("{SCHEMA}\nout\t/o\n")).is_err(), "no depfile");
        assert!(parse_spec(&format!("{SCHEMA}\nout\t/o\ndepfile\t/d\nbogus\tx\n")).is_err());
    }

    #[test]
    fn both_roots_map_to_one_token_at_path_boundaries_only() {
        let r = Roots { canon: "/tmp/vibeos".into(), real: Some("/home/u/wt".into()) };
        assert_eq!(r.norm("/tmp/vibeos/a /home/u/wt/b: X=/tmp/vibeos"), format!("{TOKEN}/a {TOKEN}/b: X={TOKEN}"));
        assert_eq!(r.norm("/tmp/vibeos-other/a /home/u/wt2/b"), "/tmp/vibeos-other/a /home/u/wt2/b");
        assert_eq!(r.expand(&r.norm("/home/u/wt/c")), "/tmp/vibeos/c");
    }

    #[test]
    fn depfile_parsing_handles_continuations_and_escapes() {
        let d = "/o/a.dll: /s/x.rs \\\n  /s/with\\ space.rs /s/y.a\n/s/x.rs:\n";
        assert_eq!(depfile_inputs(d), vec!["/s/x.rs", "/s/with space.rs", "/s/y.a"]);
    }

    /// A fake cell: a chain that "links" out.dll from two sources, one only in the
    /// depfile (like a crate source) and one only in DEPENDS (like an import library).
    struct Fixture {
        _t: tempfile::TempDir,
        root: PathBuf,
        cache: Cache,
        spec: Spec,
        runs: PathBuf,
    }

    /// Through a rename: a write fd that a parallel test's fork inherits makes the exec
    /// fail with ETXTBSY.
    fn write_script(p: &Path, text: &str) {
        let tmp = p.with_extension("tmp");
        fs::write(&tmp, text).unwrap();
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)).unwrap();
        fs::rename(&tmp, p).unwrap();
    }

    fn fixture() -> Fixture {
        let t = tempfile::tempdir().unwrap();
        let (root, spec, runs) = lane(t.path(), "wt", "launcher v1");
        let cache = Cache { dir: t.path().join("store").join(DIR), blind_wait: BLIND_WAIT };
        Fixture { root, cache, spec, runs, _t: t }
    }

    /// A lane: a worktree at `base/name` with the cell's sources, its own host-jobs
    /// launcher (`launcher` varies it, as per-lane binaries do) and a `cargo` that
    /// "links" out.dll from a depfile input (crate source) and a DEPENDS-only input
    /// (import library).
    fn lane(base: &Path, name: &str, launcher: &str) -> (PathBuf, Spec, PathBuf) {
        let root = base.join(name);
        fs::create_dir_all(root.join("src/dir")).unwrap();
        fs::write(root.join("src/body.rs"), "fn body() {}").unwrap();
        fs::write(root.join("src/dir/m.rs"), "mod m;").unwrap();
        fs::write(root.join("libimp.a"), "imports").unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        let tool = root.join("bin/cargo");
        write_script(&tool, "#!/bin/sh\nexec sh -c \"$1\"\n");
        let host_jobs = root.join("host-jobs");
        write_script(&host_jobs, &format!("#!/bin/sh\n# {launcher}\nexec /bin/sh \"$@\"\n"));
        let runs = root.join("runs");
        let out = root.join("out.dll");
        let dep = root.join("out.dll.d");
        let r = root.display();
        let script = format!(
            "if [ -e {out} ]; then echo kept >> {runs}; else echo absent >> {runs}; fi; \
             cat {r}/src/body.rs {r}/src/dir/m.rs {r}/libimp.a > {out}; \
             printf '%s: %s %s\\n' {out} {r}/src/body.rs {r}/src/dir > {dep}",
            runs = runs.display(), out = out.display(), dep = dep.display());
        let spec = Spec {
            outs: vec![out.to_string_lossy().into()],
            uncached: String::new(),
            body_archives: false,
            depfile: dep.to_string_lossy().into(),
            inputs: vec![root.join("libimp.a").to_string_lossy().into()],
            env: vec!["CARGO_BUILD_JOBS=1".into()],
            // Scripts run through sh, never exec'd: a parallel test's fork can hold a
            // script's write fd open across our exec (ETXTBSY). `cargo` still keys.
            cmd: vec!["/bin/sh".into(), host_jobs.to_string_lossy().into(), tool.to_string_lossy().into(), script],
        };
        (root, spec, runs)
    }

    fn age(root: &Path) {
        // Inputs older than the run, as in any real build (the race check).
        let old = SystemTime::now() - Duration::from_secs(60);
        let mut all = vec![];
        walk(root, root, &mut all).unwrap();
        for (rel, p) in all {
            if rel.starts_with("out.dll") || rel == "runs" || rel.ends_with(".cell-cache") {
                continue;
            }
            let _ = fs::File::open(p).and_then(|f| f.set_modified(old));
        }
    }

    fn go(f: &Fixture, env: &BTreeMap<String, String>) -> Outcome {
        age(&f.root);
        let r = roots(&f.root, None);
        serve(&f.spec, &f.cache, &r, env).unwrap()
    }

    fn runs(f: &Fixture) -> usize {
        fs::read_to_string(&f.runs).map(|s| s.lines().count()).unwrap_or(0)
    }

    #[test]
    fn a_hit_restores_identical_bytes_without_running_the_chain() {
        let f = fixture();
        let env = BTreeMap::new();
        let first = go(&f, &env);
        assert!(!first.hit && first.rc == 0, "{}", first.note);
        assert!(first.note.contains("recorded"), "{}", first.note);
        let fresh = fs::read(&f.spec.outs[0]).unwrap();
        let dep = fs::read_to_string(&f.spec.depfile).unwrap();
        fs::remove_file(&f.spec.outs[0]).unwrap();
        fs::remove_file(&f.spec.depfile).unwrap();
        let second = go(&f, &env);
        assert!(second.hit, "{}", second.note);
        assert_eq!(runs(&f), 1, "a hit must not run the chain");
        assert_eq!(fs::read(&f.spec.outs[0]).unwrap(), fresh, "byte-identical to the fresh build");
        assert_eq!(fs::read_to_string(&f.spec.depfile).unwrap(), dep);
    }

    #[test]
    fn a_hit_leaves_an_identical_output_untouched_for_restat() {
        let f = fixture();
        let env = BTreeMap::new();
        go(&f, &env);
        let old = SystemTime::now() - Duration::from_secs(3600);
        fs::File::options().append(true).open(&f.spec.outs[0]).unwrap().set_modified(old).unwrap();
        assert!(go(&f, &env).hit);
        assert_eq!(fs::metadata(&f.spec.outs[0]).unwrap().modified().unwrap(), old);
    }

    #[test]
    fn every_kind_of_input_change_misses() {
        let f = fixture();
        let env = BTreeMap::new();
        go(&f, &env);
        // A depfile input (crate source).
        fs::write(f.root.join("src/body.rs"), "fn body() { 1; }").unwrap();
        assert!(!go(&f, &env).hit);
        assert!(go(&f, &env).hit);
        // A DEPENDS-only input (import library), absent from the depfile.
        fs::write(f.root.join("libimp.a"), "imports v2").unwrap();
        assert!(!go(&f, &env).hit);
        assert!(go(&f, &env).hit);
        // A file added to a directory the depfile lists.
        fs::write(f.root.join("src/dir/new.rs"), "").unwrap();
        assert!(!go(&f, &env).hit);
        assert!(go(&f, &env).hit);
        // A tool named on the command line.
        write_script(&f.root.join("bin/cargo"), "#!/bin/sh\n# v2\nexec sh -c \"$1\"\n");
        assert!(!go(&f, &env).hit);
        assert!(go(&f, &env).hit);
        // The keyed environment.
        let env2 = BTreeMap::from([("RUSTFLAGS".to_string(), "-C opt-level=2".to_string())]);
        assert!(!go(&f, &env2).hit);
        assert!(go(&f, &env2).hit);
        assert_eq!(runs(&f), 6);
    }

    /// sfc_shims and advpack_apitest share bucket 0a8: the tree next door builds the API tests.
    #[test]
    fn a_neighbour_in_the_compile_command_shard_does_not_miss() {
        let mut f = fixture();
        let dir = f.root.join("build-amd64/CMakeFiles/reactos-link-ccdb");
        let (shard, own) = (dir.join("0a8.json"), dir.join("by-target/sfc_shims.json"));
        fs::create_dir_all(own.parent().unwrap()).unwrap();
        fs::write(&shard, "[sfc]").unwrap();
        fs::write(&own, "[sfc]").unwrap();
        f.spec.inputs.extend([&shard, &own].map(|p| p.to_string_lossy().into_owned()));
        let env = BTreeMap::new();
        assert!(!go(&f, &env).hit);
        fs::write(&shard, "[sfc,advpack_apitest]").unwrap();
        assert!(go(&f, &env).hit, "only the neighbour changed");
        fs::write(&own, "[sfc v2]").unwrap();
        assert!(!go(&f, &env).hit, "the target's own command changed");
        // Without the target's file, as a tree from before it, the shard decides.
        f.spec.inputs.pop();
        assert!(!go(&f, &env).hit);
        fs::write(&shard, "[sfc]").unwrap();
        assert!(!go(&f, &env).hit);
    }

    #[test]
    fn going_back_to_old_inputs_hits_the_old_entry() {
        let f = fixture();
        let env = BTreeMap::new();
        go(&f, &env);
        let v1 = fs::read(&f.spec.outs[0]).unwrap();
        fs::write(f.root.join("src/body.rs"), "changed").unwrap();
        go(&f, &env);
        fs::write(f.root.join("src/body.rs"), "fn body() {}").unwrap();
        assert!(go(&f, &env).hit);
        assert_eq!(fs::read(&f.spec.outs[0]).unwrap(), v1);
    }

    /// A cell of a workspace, built through its manifest: (workspace, the projection's place).
    fn workspace_fixture() -> (Fixture, PathBuf, PathBuf) {
        let mut f = fixture();
        let (ws, at) = (f.root.join("ws"), f.root.join("build/rust-workspace-inputs"));
        fs::create_dir_all(ws.join("a")).unwrap();
        fs::write(ws.join("a/Cargo.toml"), "").unwrap();
        fs::write(ws.join("Cargo.toml"), "[workspace]\nmembers = [\"a\"]\n[profile.release]\nopt-level = 2\n").unwrap();
        fs::write(ws.join("Cargo.lock"), "version = 4\n").unwrap();
        vibeos_build::workspace_inputs::refresh(&ws, &at).unwrap();
        f.spec.cmd.extend(["--manifest-path".into(), ws.join("Cargo.toml").to_string_lossy().into()]);
        f.spec.inputs.push(at.join("inputs.json").to_string_lossy().into());
        (f, ws, at)
    }

    #[test]
    fn a_new_workspace_member_changes_no_cell_and_a_profile_changes_each() {
        let (f, ws, at) = workspace_fixture();
        let env = BTreeMap::new();
        let edit = |from: &str, to: &str| {
            let text = fs::read_to_string(ws.join("Cargo.toml")).unwrap();
            assert!(text.contains(from));
            fs::write(ws.join("Cargo.toml"), text.replace(from, to)).unwrap();
            vibeos_build::workspace_inputs::refresh(&ws, &at).unwrap();
        };
        assert!(go(&f, &env).note.contains("recorded"));
        fs::create_dir_all(ws.join("b")).unwrap();
        fs::write(ws.join("b/Cargo.toml"), "").unwrap();
        edit("[\"a\"]", "[\"a\", \"b\"]");
        assert!(go(&f, &env).hit, "a new member");
        for (from, to) in [("opt-level = 2", "opt-level = 1"), ("[profile", "something_new = 1\n[profile")] {
            edit(from, to);
            assert!(!go(&f, &env).hit, "{to}");
            assert!(go(&f, &env).hit, "{to}, again");
        }
    }

    #[test]
    fn a_projection_of_another_manifest_is_not_trusted() {
        let (f, ws, _) = workspace_fixture();
        let env = BTreeMap::new();
        go(&f, &env);
        // Edited, and not projected anew: the whole file counts.
        let text = fs::read_to_string(ws.join("Cargo.toml")).unwrap();
        fs::write(ws.join("Cargo.toml"), text.replace("= 2", "= 1")).unwrap();
        assert!(!go(&f, &env).hit);
    }

    #[test]
    fn a_cell_that_does_not_depend_on_the_projection_keeps_the_whole_manifest() {
        let (mut f, ws, at) = workspace_fixture();
        let env = BTreeMap::new();
        assert!(f.spec.inputs.pop().unwrap().ends_with("inputs.json"));
        assert!(at.join("inputs.json").is_file() && at.join("raw").is_file());
        go(&f, &env);
        let list = walked(&f.cache.dir.join("actions")).into_iter().find(|p| p.contains("list-")).unwrap();
        let list = fs::read_to_string(f.cache.dir.join("actions").join(list)).unwrap();
        assert!(!list.contains("inputs.json"), "{list}");
        assert!(go(&f, &env).hit);
        // Only the member list changes, so the projection would not tell.
        let text = fs::read_to_string(ws.join("Cargo.toml")).unwrap();
        fs::write(ws.join("Cargo.toml"), text.replace("[\"a\"]", "[\"a\", \"b\"]")).unwrap();
        vibeos_build::workspace_inputs::refresh(&ws, &at).unwrap();
        assert!(!go(&f, &env).hit);
    }

    #[test]
    fn an_entry_under_the_key_with_the_whole_manifest_still_serves() {
        let (f, _, at) = workspace_fixture();
        let env = BTreeMap::new();
        // Without `raw` the key takes in the whole manifest, as it did for every cell.
        let raw = fs::read(at.join("raw")).unwrap();
        fs::remove_file(at.join("raw")).unwrap();
        assert!(go(&f, &env).note.contains("recorded"));
        fs::write(at.join("raw"), raw).unwrap();
        // Not with other inputs than it was recorded with.
        fs::write(f.root.join("src/body.rs"), "changed").unwrap();
        assert!(!go(&f, &env).hit);
        fs::write(f.root.join("src/body.rs"), "fn body() {}").unwrap();
        let first = go(&f, &env);
        assert!(first.hit && first.note.contains("from the old key"), "{}", first.note);
        assert_eq!(runs(&f), 2);
        let actions = || walked(&f.cache.dir.join("actions"));
        let entries = actions().iter().filter(|p| p.contains("entry-")).count();
        assert_eq!(entries, 3, "one under the old key, that one and the changed one under the new");
        let next = go(&f, &env);
        assert!(next.hit && !next.note.contains("old key"), "{}", next.note);
    }
    fn walked(dir: &Path) -> Vec<String> {
        let mut all = vec![];
        walk(dir, dir, &mut all).unwrap();
        all.into_iter().map(|(rel, _)| rel).collect()
    }

    #[test]
    fn side_outputs_and_verify_runs_bypass() {
        let f = fixture();
        go(&f, &BTreeMap::new());
        for k in ["VIBEOS_LINK_MAP", "VIBEOS_EMIT_LLVM_IR", "VIBEOS_ARTIFACT_VERIFY_NONCE"] {
            let env = BTreeMap::from([(k.to_string(), "1".to_string())]);
            let o = go(&f, &env);
            assert!(!o.hit && o.note.starts_with("bypass"), "{k}: {}", o.note);
        }
        let off = BTreeMap::from([("VIBEOS_CELL_CACHE".to_string(), "0".to_string())]);
        assert!(!go(&f, &off).hit);
    }

    #[test]
    fn an_entry_says_who_built_it_and_is_not_served_without_that() {
        let f = fixture();
        let env = BTreeMap::new();
        let by = format!("by {} @ unknown", f.root.display());
        let o = go(&f, &env);
        assert!(!o.hit && o.note.contains("miss, recorded") && o.note.contains(&by), "{}", o.note);
        let o = go(&f, &env);
        assert!(o.hit && o.note.contains(&by), "{}", o.note);
        let mut files = vec![];
        walk(&f.cache.dir, &f.cache.dir, &mut files).unwrap();
        for (_, p) in files.iter().filter(|(n, _)| n.contains("/by-")) {
            fs::remove_file(p).unwrap();
        }
        assert!(!go(&f, &env).hit);
        assert!(go(&f, &env).hit, "and that miss recorded it again");
    }

    #[test]
    fn a_tree_seeded_with_old_fingerprints_records_nothing() {
        let f = fixture();
        age(&f.root);
        let body = fs::File::open(f.root.join("src/body.rs")).unwrap();
        body.set_modified(SystemTime::UNIX_EPOCH + crate::cli_seed::OLD).unwrap();
        let run = || serve(&f.spec, &f.cache, &roots(&f.root, None), &BTreeMap::new()).unwrap();
        let o = run();
        assert!(!o.hit && o.rc == 0 && o.note.contains("not recorded: this tree was seeded"), "{}", o.note);
        let marker = f.root.join(crate::cli_seed::FORGOTTEN);
        fs::create_dir_all(marker.parent().unwrap()).unwrap();
        fs::write(marker, "x").unwrap();
        let o = run();
        assert!(!o.hit && o.note.contains("miss, recorded"), "{}", o.note);
        assert!(run().hit);
    }

    #[test]
    fn an_input_written_during_the_run_is_not_recorded() {
        let f = fixture();
        let r = roots(&f.root, None);
        age(&f.root);
        // A fixed stamp past the run's start: "written just now" raced MTIME_SLACK under load.
        let late = SystemTime::now() + Duration::from_secs(60);
        fs::File::open(f.root.join("libimp.a")).unwrap().set_modified(late).unwrap();
        let o = serve(&f.spec, &f.cache, &r, &BTreeMap::new()).unwrap();
        assert!(o.note.contains("not recorded"), "{}", o.note);
        assert!(!serve(&f.spec, &f.cache, &r, &BTreeMap::new()).unwrap().hit);
    }

    #[test]
    fn an_input_finished_just_before_the_run_is_recorded() {
        let f = fixture();
        age(&f.root);
        let just = SystemTime::now() - Duration::from_millis(200);
        fs::File::open(f.root.join("libimp.a")).unwrap().set_modified(just).unwrap();
        let o = serve(&f.spec, &f.cache, &roots(&f.root, None), &BTreeMap::new()).unwrap();
        assert!(o.note.contains("miss, recorded"), "{}", o.note);
    }

    #[test]
    fn an_input_rewritten_by_the_run_is_not_recorded() {
        let mut f = fixture();
        f.spec.cmd[3] = format!("{}; echo new > {}", f.spec.cmd[3], f.root.join("libimp.a").display());
        let o = go(&f, &BTreeMap::new());
        assert!(o.note.contains("not recorded"), "{}", o.note);
    }

    #[test]
    fn a_source_generated_in_a_sibling_body_storage_dir_is_not_an_input() {
        let f = fixture();
        let env = BTreeMap::new();
        // The run generates a stub under target/body-storage-v1-* and cargo lists it.
        let stub = |root: &Path, spec: &mut Spec| {
            let own = root.join("target/cell-link-v1-i386-1");
            let dir = root.join("target/body-storage-v1-i386-0123456789abcdef-0-rustlib/out");
            spec.env.push(format!("CARGO_TARGET_DIR={}", own.display()));
            spec.cmd[3] = format!(
                "{}; mkdir -p {dir}; date +%N > {dir}/svc_s.rs; \
                 printf '%s: %s %s\\n%s:\\n' {out} {r}/src/body.rs {dir}/svc_s.rs {dir}/svc_s.rs >> {dep}",
                spec.cmd[3], dir = dir.display(), out = spec.outs[0], r = root.display(), dep = spec.depfile);
            dir.join("svc_s.rs")
        };
        let mut spec = f.spec.clone();
        stub(&f.root, &mut spec);
        age(&f.root);
        let o = serve(&spec, &f.cache, &roots(&f.root, None), &env).unwrap();
        assert!(o.note.contains("miss, recorded"), "{}", o.note);
        // Another lane never generated it: it hits, and ninja sees no missing input.
        let (root2, mut spec2, runs2) = lane(f._t.path(), "lane2", "launcher v1");
        let gen2 = stub(&root2, &mut spec2);
        age(&root2);
        let o = serve(&spec2, &f.cache, &roots(&root2, None), &env).unwrap();
        assert!(o.hit, "{}", o.note);
        assert!(!runs2.exists() && !gen2.exists());
        let dep = fs::read_to_string(&spec2.depfile).unwrap();
        assert!(!dep.contains("body-storage"), "{dep}");
        assert!(dep.contains("src/body.rs"), "{dep}");
    }

    /// The cell's link reads `blob`, and its build script left the lane ref the store
    /// runtime writes (remember_ref) for `action`.
    fn links_a_store_body(f: &mut Fixture, blob: &Path, action: &str) {
        let cell = f.root.join("target/cell-link-v1-i386-0");
        let out = cell.join("i686-pc-windows-gnu/release/build/x-cargo-1/out");
        let refs = out.join("body-storage/refs");
        fs::create_dir_all(&refs).unwrap();
        let consumer = format!("cargo:x-cargo|{}|x-rust|[]|true|false", out.display());
        fs::write(refs.join("r.json"),
            serde_json::json!({"consumer":consumer,"action_key":action,"archive":blob}).to_string()).unwrap();
        f.spec.env.push(format!("CARGO_TARGET_DIR={}", cell.display()));
        f.spec.cmd[3] = format!("{}; cat {} >> {}; printf '%s: %s %s\\n' {} {} {} > {}", f.spec.cmd[3],
            blob.display(), f.spec.outs[0], f.spec.outs[0], f.root.join("src/body.rs").display(),
            blob.display(), f.spec.depfile);
    }

    #[test]
    fn a_hit_keeps_the_recorded_depfile_in_its_marker_and_needs_the_store_blobs() {
        let mut f = fixture();
        let blob = f.cache.dir.parent().unwrap().join("v1/blobs/sha256/ab/abcd");
        fs::create_dir_all(blob.parent().unwrap()).unwrap();
        fs::write(&blob, "body").unwrap();
        links_a_store_body(&mut f, &blob, "00");
        assert!(go(&f, &BTreeMap::new()).note.contains("miss, recorded"));
        assert!(go(&f, &BTreeMap::new()).hit);
        let marker = fs::read_to_string(restored_marker(&f.spec.outs[0])).unwrap();
        assert!(marker.contains(blob.to_str().unwrap()), "{marker}");
        assert!(!fs::read_to_string(&f.spec.depfile).unwrap().contains(blob.to_str().unwrap()));
        fs::remove_file(&blob).unwrap();
        assert!(!go(&f, &BTreeMap::new()).hit, "its body is gone from the store");
    }

    #[test]
    fn a_store_archive_without_a_ref_is_not_recorded() {
        let mut f = fixture();
        let blob = f.cache.dir.parent().unwrap().join("v1/blobs/sha256/ab/abcd");
        fs::create_dir_all(blob.parent().unwrap()).unwrap();
        fs::write(&blob, "body").unwrap();
        links_a_store_body(&mut f, &blob, "00");
        fs::remove_dir_all(f.root.join("target/cell-link-v1-i386-0/i686-pc-windows-gnu/release/build/x-cargo-1/out/body-storage/refs")).unwrap();
        let note = go(&f, &BTreeMap::new()).note;
        assert!(note.contains("not recorded") && note.contains("no ref"), "{note}");
    }

    /// The fix for a restored cell whose body GC collected (2026-12-21, vibeos-measure:
    /// rust_ub_deny "2 store bodies ... have no action left"): a hit binds the lane to the
    /// actions its bodies came from, so GC keeps them, and one whose action is gone builds.
    #[test]
    fn a_hit_binds_its_store_bodies_so_gc_keeps_them_and_a_lost_action_builds() {
        use vibeos_build::artifact_store::{BuildOptions, BuildResult, Output, Store};
        let mut f = fixture();
        let store = Store::new(f.cache.dir.parent().unwrap()).unwrap();
        let mut producer = store.session().unwrap();
        let handle = store.lookup_or_build(&serde_json::json!({"fixture":"body"}), |p| {
            fs::write(p.join("body.a"), "body bytes")?;
            Ok(BuildResult {
                outputs: BTreeMap::from([("body.a".into(), Output::archive(p.join("body.a")))]),
                provenance: serde_json::json!({"fixture":true}), dependency_actions: vec![], input_inventory: serde_json::Value::Null,
            })
        }, &producer, &BuildOptions::default()).unwrap();
        let blob = handle.blob_path().unwrap();
        links_a_store_body(&mut f, &blob, &handle.action_key);
        let lane = f.root.to_string_lossy().into_owned();
        let supervisor = f.root.join("supervisor.json");
        let env = |s: &vibeos_build::artifact_store::Session| {
            fs::write(&supervisor, serde_json::json!({"store_root":store.root,"session_token":s.token,"repo":lane}).to_string()).unwrap();
            BTreeMap::from([("VIBEOS_ARTIFACT_SUPERVISOR".to_string(), supervisor.to_string_lossy().into_owned())])
        };
        assert!(go(&f, &env(&producer)).note.contains("miss, recorded"));
        producer.close().unwrap();

        // A second build: the cell hits, nothing ran its build script, and the lane holds
        // no other ref and no live lease. GC must keep the body all the same.
        let mut s = store.session().unwrap();
        assert!(go(&f, &env(&s)).hit);
        let refs = store.list_refs(&lane).unwrap();
        assert_eq!(refs.len(), 1, "{refs:?}");
        assert!(refs[0]["consumer"].as_str().unwrap().starts_with("cell-cache:x-cargo|"), "{refs:?}");
        assert_eq!(refs[0]["action_key"], handle.action_key.as_str());
        s.close().unwrap();
        store.gc(true, 0.0, None).unwrap();
        assert!(store.action_path(&handle.action_key).unwrap().exists(), "GC collected a body the lane links");
        let mut s = store.session().unwrap();
        assert!(go(&f, &env(&s)).hit, "the lane still links after GC");
        let ran = runs(&f);

        // The action is gone but its blob is not: the hit cannot pin it, so the cell builds.
        fs::remove_file(store.manifest_path(&handle.action_key).unwrap()).unwrap();
        let o = go(&f, &env(&s));
        assert!(!o.hit, "{}", o.note);
        assert_eq!(runs(&f), ran + 1);
        s.close().unwrap();
    }

    /// A cell with several build-script units, each leaving `libx_shims.a` holding its number.
    /// `link` makes the next real build one that links in unit `n`, with cargo's records of it.
    fn units_fixture() -> Fixture {
        let mut f = fixture();
        let script = f.spec.cmd[3].clone();
        f.spec.cmd[3] = format!("{script}; . {}", f.root.join("link").display());
        f.spec.cmd.extend(["-p".into(), "x-cargo".into()]);
        fs::write(f.root.join("link"), "").unwrap();
        f
    }
    fn unit(f: &Fixture, n: u64, age: u64) {
        let at = |rel: String, text: &str| {
            let p = f.root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        };
        at(format!("build/x-cargo-{n:016x}/out/objs/libx_shims.a"), &n.to_string());
        let out = at(format!("build/x-cargo-{n:016x}/output"), "");
        fs::File::open(out).unwrap().set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
        // Cargo writes a fingerprint as the hex of its bytes, lowest first.
        at(format!(".fingerprint/x-cargo-{n:016x}/run-build-script-build-script-build"), &format!("{n:02x}00000000000000"));
        at(format!(".fingerprint/x-cargo-{:016x}/bin-out.json", n + 0xb0),
            &format!("{{\"deps\":[[1,\"build_script_build\",false,{n}]]}}"));
    }
    fn link(f: &Fixture, n: u64) {
        let r = f.root.display();
        fs::write(f.root.join("link"), format!(
            "mkdir -p {r}/deps; rm -f {r}/deps/*; ln {r}/out.dll {r}/deps/out-{:016x}.dll", n + 0xb0)).unwrap();
    }
    /// A changed input, so the next run is a miss.
    fn edit(f: &Fixture, text: &str) {
        fs::write(f.root.join("src/body.rs"), text).unwrap();
        fs::File::open(f.root.join("src/body.rs")).unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(60)).unwrap();
    }

    #[test]
    fn a_hit_restores_the_c_archives_of_the_unit_cargo_linked_whatever_their_dates() {
        let f = units_fixture();
        age(&f.root); // before the units: it would give them all one mtime
        unit(&f, 3, 1);
        fs::rename(f.root.join("build/x-cargo-0000000000000003"), f.root.join("build/xx-cargo-0000000000000003")).unwrap();
        let objs = restored_objs(&f.spec).unwrap();
        // The second round is a tree that went back to an older profile: unit 1 is reused.
        for (n, ages) in [(2, (90, 30)), (1, (90, 30)), (1, (30, 90)), (2, (30, 90))] {
            unit(&f, 1, ages.0);
            unit(&f, 2, ages.1);
            link(&f, n);
            edit(&f, &format!("fn body() {{ {n} + {} }}", ages.0));
            let first = go(&f, &BTreeMap::new());
            assert!(first.note.contains("miss, recorded"), "{}", first.note);
            assert!(!objs.exists(), "a real build leaves its own OUT_DIR");
            assert!(go(&f, &BTreeMap::new()).hit);
            assert_eq!(fs::read_to_string(objs.join("libx_shims.a")).unwrap(), n.to_string());
        }
        go(&f, &BTreeMap::from([("VIBEOS_CELL_CACHE".into(), "0".into())]));
        assert!(!objs.exists(), "a real build replaces the restored archives");
    }

    #[test]
    fn a_hit_restores_the_link_facts_of_its_image_or_the_record_says_why_not() {
        let f = units_fixture();
        age(&f.root);
        unit(&f, 1, 30);
        fs::write(f.root.join("build/x-cargo-0000000000000001/output"), "cargo:rustc-link-arg=/k/libk.a\n").unwrap();
        link(&f, 1);
        let o = go(&f, &BTreeMap::new());
        assert!(o.note.contains("miss, recorded") && o.note.contains("without link facts: "), "{}", o.note);
        let nm = f.root.join(".build-tools/llvm-mingw/bin/llvm-nm");
        fs::create_dir_all(nm.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink("/bin/true", nm).unwrap();
        edit(&f, "fn body() { 2 }");
        let o = go(&f, &BTreeMap::new());
        assert!(o.note.contains("miss, recorded") && !o.note.contains("link facts"), "{}", o.note);
        assert!(go(&f, &BTreeMap::new()).hit);
        let text = fs::read_to_string(restored_objs(&f.spec).unwrap().join(link_facts::FILE)).unwrap();
        assert!(link_facts::read(&text, &fs::read(&f.spec.outs[0]).unwrap()).is_ok());
    }

    #[test]
    fn an_entry_that_only_a_date_tied_to_its_unit_is_built_once_more() {
        // Drops the mark from every entry, as an older tool would have recorded them.
        let unmark = |f: &Fixture| {
            let mut n = 0;
            for a in fs::read_dir(f.cache.dir.join("actions")).unwrap().flatten() {
                for d in fs::read_dir(a.path()).unwrap().flatten() {
                    for e in fs::read_dir(d.path()).unwrap().flatten().map(|e| e.path()) {
                        let text = fs::read_to_string(&e).unwrap_or_default();
                        let kept: String = text.lines().filter(|l| !l.ends_with(BY_RECORD)).map(|l| format!("{l}\n")).collect();
                        n += usize::from(kept != text);
                        fs::write(&e, kept).unwrap();
                    }
                }
            }
            n
        };
        let f = units_fixture();
        age(&f.root);
        unit(&f, 1, 30);
        link(&f, 1);
        assert!(go(&f, &BTreeMap::new()).note.contains("miss, recorded"));
        assert!(go(&f, &BTreeMap::new()).hit, "marked: served");
        assert_eq!(unmark(&f), 1);
        let o = go(&f, &BTreeMap::new());
        assert!(!o.hit && o.note.contains("miss, recorded"), "unmarked: built, and recorded again: {}", o.note);
        assert!(go(&f, &BTreeMap::new()).hit, "and served from then on");

        // A cell whose depfile names its unit needs no mark and gets none.
        let mut f = units_fixture();
        let named = f.root.join("build/x-cargo-0000000000000001/out/objs/a.o").display().to_string().replace("/build/", "/release/build/");
        f.spec.cmd[3] = format!("{}; sed -i 's|$| {named}|' {}", f.spec.cmd[3], f.spec.depfile);
        fs::create_dir_all(Path::new(&named).parent().unwrap()).unwrap();
        fs::write(&named, "").unwrap();
        age(&f.root);
        unit(&f, 1, 30);
        link(&f, 1);
        let o = go(&f, &BTreeMap::new());
        assert!(o.note.contains("miss, recorded"), "{}", o.note);
        assert_eq!(unmark(&f), 0);
        assert!(go(&f, &BTreeMap::new()).hit);
    }

    #[test]
    fn a_cell_whose_unit_nothing_records_is_built_and_not_stored() {
        let f = units_fixture();
        age(&f.root);
        unit(&f, 1, 90);
        unit(&f, 2, 30);
        let refused = |why: &str| {
            for _ in 0..2 {
                let o = go(&f, &BTreeMap::new());
                assert!(!o.hit && o.rc == 0, "{}", o.note);
                assert!(o.note.contains("miss, not recorded") && o.note.contains(why), "{}", o.note);
            }
        };
        refused("nothing records which build-script unit");
        // The run cargo linked is gone: the other unit is not a stand-in.
        link(&f, 2);
        fs::remove_dir_all(f.root.join(".fingerprint/x-cargo-0000000000000002")).unwrap();
        refused("is gone");
        // Cargo and the depfile disagree.
        unit(&f, 2, 30);
        let named = |n: u64| format!("out.dll: /t/release/build/x-cargo-{n:016x}/out/objs/a.o /t/release/build/xx-cargo-{n:016x}/out/b\n");
        assert!(linked_objs(&f.spec, &named(1)).unwrap().unwrap_err().contains("names another unit"));
        assert!(linked_objs(&f.spec, &named(2)).unwrap().is_ok());
        assert!(go(&f, &BTreeMap::new()).note.contains("miss, recorded"));
        // Without cargo's record, one unit the depfile names is enough.
        fs::remove_dir_all(f.root.join("deps")).unwrap();
        let one = linked_objs(&f.spec, &named(1)).unwrap().unwrap();
        assert_eq!(fs::read_to_string(&one[0]).unwrap(), "1");
    }

    #[test]
    fn a_hit_restores_the_warnings_of_privately_built_bodies() {
        let mut f = fixture();
        let target = f.root.join("target");
        let release = target.join("cell-link-v1-i386-1/i686-pc-windows-gnu/release");
        fs::create_dir_all(&release).unwrap();
        let source = f.root.join("sdk/lib/rust/uuid-rust/src/lib.rs");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, "").unwrap();
        let own = target.join("cell-link-v1-i386-1");
        let body = release.join("build/x-cargo-0000000000000001/out/body-storage/ab/libuuid_rust.a");
        fs::create_dir_all(release.join("build/x-cargo-0000000000000001")).unwrap();
        fs::write(release.join("build/x-cargo-0000000000000001/output"), "").unwrap();
        let old = f.spec.outs[0].clone();
        let new = release.join("x.exe").to_string_lossy().into_owned();
        f.spec.cmd[3] = format!("{}; cp {old} {new}; printf '%s: %s %s %s\\n' {new} {} {}/../Cargo.toml {} > {}",
            f.spec.cmd[3], source.display(), source.parent().unwrap().display(), body.display(), f.spec.depfile);
        f.spec.outs[0] = new;
        f.spec.env.push(format!("CARGO_TARGET_DIR={}", own.display()));
        f.spec.cmd.extend(["-p".into(), "x-cargo".into()]);
        age(&f.root);
        let r = roots(&f.root, None);
        let run = || serve(&f.spec, &f.cache, &r, &BTreeMap::new()).unwrap();
        let o = run();
        assert!(o.note.contains("not recorded") && o.note.contains("uuid_rust"), "{}", o.note);
        let unit = |hash: &str, line: u32, age: u64| {
            let u = target.join(format!("body-storage-v1-i386-ab-0-rustlib/t/release/.fingerprint/uuid-rust-{hash}"));
            fs::create_dir_all(&u).unwrap();
            fs::write(u.join("lib-uuid_rust.json"), "{}").unwrap();
            fs::write(u.join("output-lib-uuid_rust"), format!("{{\"line\":{line}}}\n")).unwrap();
            fs::write(u.join("invoked.timestamp"), "").unwrap();
            let t = SystemTime::now() - Duration::from_secs(age);
            fs::File::open(u.join("invoked.timestamp")).unwrap().set_modified(t).unwrap();
            let deps = u.parent().unwrap().with_file_name("deps");
            fs::create_dir_all(&deps).unwrap();
            fs::write(deps.join(format!("uuid_rust-{hash}.d")),
                "/t/libuuid_rust.rlib: sdk/lib/rust/uuid-rust/src/lib.rs\n\nsdk/lib/rust/uuid-rust/src/lib.rs:\n").unwrap();
        };
        // Named by the cell's depfile as this crate's and newer than its unit, but not
        // something the unit compiled from.
        let manifest = f.root.join("sdk/lib/rust/uuid-rust/Cargo.toml");
        fs::write(&manifest, "").unwrap();
        fs::File::open(&manifest).unwrap().set_modified(SystemTime::now() - Duration::from_secs(2)).unwrap();
        unit("0000000000000001", 1, 5);
        unit("0000000000000002", 2, 900); // compiled before the source's last edit
        assert!(run().note.contains("miss, recorded"));
        assert!(run().hit);
        let kept = fs::read_to_string(restored_objs(&f.spec).unwrap().join(PRIVATE_WARNINGS)).unwrap();
        assert_eq!(kept, "{\"messages\":[{\"line\":1}],\"unit\":\"uuid-rust-0000000000000001\"}\n");
    }

    #[test]
    fn a_body_archives_cell_restores_the_body_archive_its_link_read() {
        let mut f = fixture();
        let target = f.root.join("target");
        let release = target.join("cell-link-v1-i386-1/i686-pc-windows-gnu/release");
        fs::create_dir_all(&release).unwrap();
        let source = f.root.join("sdk/lib/rust/uuid-rust/src/lib.rs");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, "").unwrap();
        let own = target.join("cell-link-v1-i386-1");
        let body = release.join("build/x-cargo-0000000000000001/out/body-storage/ab/libuuid_rust.a");
        fs::create_dir_all(release.join("build/x-cargo-0000000000000001")).unwrap();
        fs::write(release.join("build/x-cargo-0000000000000001/output"), "").unwrap();
        let old = f.spec.outs[0].clone();
        let new = release.join("x.exe").to_string_lossy().into_owned();
        f.spec.body_archives = true;
        f.spec.cmd[3] = format!("{}; mkdir -p {bd}; printf archive > {b}; \
            echo x: /spec-gen/module_stubs.c > {bd}/../../native-1.d; printf stubs > {bd}/../../native-1.o; cp {old} {new}; printf '%s: %s %s %s\\n' {new} {} {}/../Cargo.toml {} > {}",
            f.spec.cmd[3], source.display(), source.parent().unwrap().display(), body.display(), f.spec.depfile,
            bd = body.parent().unwrap().display(), b = body.display());
        f.spec.outs[0] = new;
        f.spec.env.push(format!("CARGO_TARGET_DIR={}", own.display()));
        f.spec.cmd.extend(["-p".into(), "x-cargo".into()]);
        age(&f.root);
        let r = roots(&f.root, None);
        let run = || serve(&f.spec, &f.cache, &r, &BTreeMap::new()).unwrap();
        let o = run();
        assert!(o.note.contains("not recorded") && o.note.contains("uuid_rust"), "{}", o.note);
        let unit = |hash: &str, line: u32, age: u64| {
            let u = target.join(format!("body-storage-v1-i386-ab-0-rustlib/t/release/.fingerprint/uuid-rust-{hash}"));
            fs::create_dir_all(&u).unwrap();
            fs::write(u.join("lib-uuid_rust.json"), "{}").unwrap();
            fs::write(u.join("output-lib-uuid_rust"), format!("{{\"line\":{line}}}\n")).unwrap();
            fs::write(u.join("invoked.timestamp"), "").unwrap();
            let t = SystemTime::now() - Duration::from_secs(age);
            fs::File::open(u.join("invoked.timestamp")).unwrap().set_modified(t).unwrap();
            let deps = u.parent().unwrap().with_file_name("deps");
            fs::create_dir_all(&deps).unwrap();
            fs::write(deps.join(format!("uuid_rust-{hash}.d")),
                "/t/libuuid_rust.rlib: sdk/lib/rust/uuid-rust/src/lib.rs\n\nsdk/lib/rust/uuid-rust/src/lib.rs:\n").unwrap();
        };
        // Named by the cell's depfile as this crate's and newer than its unit, but not
        // something the unit compiled from.
        let manifest = f.root.join("sdk/lib/rust/uuid-rust/Cargo.toml");
        fs::write(&manifest, "").unwrap();
        fs::File::open(&manifest).unwrap().set_modified(SystemTime::now() - Duration::from_secs(2)).unwrap();
        unit("0000000000000001", 1, 5);
        unit("0000000000000002", 2, 900); // compiled before the source's last edit
        assert!(run().note.contains("miss, recorded"));
        assert!(run().hit);
        let objs = restored_objs(&f.spec).unwrap();
        assert_eq!(fs::read_to_string(objs.join("body/libuuid_rust.a")).unwrap(), "archive");
        assert_eq!(fs::read_to_string(objs.join(STUBS_OBJECT)).unwrap(), "stubs");
        // Not where the dropped-shim lint looks for a member archive (lib<shims>.a).
        assert!(!objs.join("libuuid_rust.a").exists());
        // Both the run and the hit say which sources the archive holds.
        let record = PathBuf::from(format!("{}.body-sources", f.spec.outs[0]));
        let rel = "sdk/lib/rust/uuid-rust/src/lib.rs";
        let row = |text: &str| format!("{}\t{rel}\n", sha(text.as_bytes()));
        let recorded = || fs::read_to_string(&record).unwrap_or_default();
        let archive = format!("archive\t{}\n", sha(b"archive"));
        assert!(recorded().starts_with(BODY_SOURCES) && recorded().contains(&archive) && recorded().contains(&row("")), "{}", recorded());
        fs::remove_file(&record).unwrap();
        assert!(run().hit && recorded().contains(&archive) && recorded().contains(&row("")), "{}", recorded());
        let off = BTreeMap::from([("VIBEOS_CELL_CACHE".to_string(), "0".to_string())]);
        let uncached = || serve(&f.spec, &f.cache, &r, &off).unwrap();
        let date = |t: SystemTime| fs::File::open(&source).unwrap().set_modified(t).unwrap();
        // Changed, but dated before the last record: cargo would not have rebuilt for it.
        fs::write(&source, "// v2").unwrap();
        date(SystemTime::now() - Duration::from_secs(60));
        let o = uncached();
        assert!(o.rc == 0 && o.note.contains("dated before the last build"), "{}", o.note);
        assert!(recorded().contains(&row("")), "the old record stands");
        // Changed since the record and before the run: recorded, cache or no cache.
        fs::File::open(&record).unwrap().set_modified(SystemTime::now() - Duration::from_secs(90)).unwrap();
        let o = uncached();
        assert!(!o.note.contains("not recorded") && recorded().contains(&row("// v2")), "{}", o.note);
        // Written during the run: it proves nothing.
        fs::write(&source, "// v3").unwrap();
        date(SystemTime::now() + Duration::from_secs(5));
        assert!(uncached().note.contains("changed during the build"));
        assert!(recorded().contains(&row("// v2")));
        fs::write(&source, "").unwrap();
        date(SystemTime::now() - Duration::from_secs(60));
        // A cell that does not ask is served by the same entry.
        let mut plain = f.spec.clone();
        plain.body_archives = false;
        assert!(serve(&plain, &f.cache, &r, &BTreeMap::new()).unwrap().hit);
    }

    #[test]
    fn body_archives_is_a_fact_and_names_only_private_body_libraries() {
        let s = parse_spec(&format!("{SCHEMA}\nfacts\tobjs,private-warnings,body-archives\nout\t/w/a.exe\ndepfile\t/w/a.d\n")).unwrap();
        assert!(s.body_archives);
        let s = parse_spec(&format!("{SCHEMA}\nfacts\tobjs,private-warnings\nout\t/w/a.exe\ndepfile\t/w/a.d\n")).unwrap();
        assert!(!s.body_archives);
        let dep = "x.exe: /r/build/x-cargo-1/out/body-storage/ab/libmsvcrt_crt_cargo.a \
                   /r/build/x-cargo-1/out/body-storage/ab/stub.o /r/build/x-cargo-1/out/objs/libx_shims.a \
                   /r/build/x-cargo-1/out/body-storage/ab/libmsvcrt_crt_cargo.a\n";
        assert_eq!(body_archives(dep), vec![PathBuf::from("/r/build/x-cargo-1/out/body-storage/ab/libmsvcrt_crt_cargo.a")]);
    }

    #[test]
    fn an_uncached_cell_always_runs_and_replaces_a_restored_output() {
        let mut f = fixture();
        go(&f, &BTreeMap::new());
        assert!(go(&f, &BTreeMap::new()).hit);
        f.spec.uncached = "its archive is read after the build".into();
        let before = runs(&f);
        let o = go(&f, &BTreeMap::new());
        assert!(!o.hit && o.note.contains("bypass: its archive"), "{}", o.note);
        assert_eq!(runs(&f), before + 1);
        assert!(!restored_marker(&f.spec.outs[0]).exists());
    }

    #[test]
    fn a_failed_chain_is_not_recorded() {
        let mut f = fixture();
        f.spec.cmd = vec!["false".into()];
        let o = go(&f, &BTreeMap::new());
        assert_ne!(o.rc, 0);
        assert!(!go(&f, &BTreeMap::new()).hit);
    }

    #[test]
    fn a_miss_after_a_hit_deletes_the_restored_output_so_cargo_relinks() {
        let f = fixture();
        let env = BTreeMap::new();
        go(&f, &env);
        assert!(go(&f, &env).hit);
        assert!(restored_marker(&f.spec.outs[0]).exists());
        fs::write(f.root.join("src/body.rs"), "changed").unwrap();
        assert!(!go(&f, &env).hit);
        let log = fs::read_to_string(&f.runs).unwrap();
        assert_eq!(log.lines().last(), Some("absent"), "the restored .exe must be gone before cargo runs: {log}");
        assert!(!restored_marker(&f.spec.outs[0]).exists());
    }

    #[test]
    fn cargo_intermediates_in_the_depfile_neither_key_nor_block_recording() {
        let mut f = fixture();
        let tdir = f.root.join("target");
        fs::create_dir_all(&tdir).unwrap();
        // build.rs rewrites its body-storage archive every run and cargo lists it.
        let arch = tdir.join("body.a");
        f.spec.cmd[3] = format!("{}; date +%N > {a}; printf ' %s\\n' {a} >> {d}", f.spec.cmd[3], a = arch.display(), d = f.spec.depfile);
        f.spec.env.push(format!("CARGO_TARGET_DIR={}", tdir.display()));
        let o = go(&f, &BTreeMap::new());
        assert!(o.note.contains("recorded"), "{}", o.note);
        assert!(go(&f, &BTreeMap::new()).hit);
    }

    #[test]
    fn a_toolchain_or_linker_change_misses() {
        let f = fixture();
        let env = BTreeMap::new();
        let r = roots(&f.root, None);
        let tc = |rustc: &str, lld: &str| BTreeMap::from([("@toolchain".to_string(), rustc.to_string()), ("@linker:x".to_string(), lld.to_string())]);
        age(&f.root);
        serve_with(&f.spec, &f.cache, &r, &env, &tc("rustc-1", "lld-1")).unwrap();
        assert!(serve_with(&f.spec, &f.cache, &r, &env, &tc("rustc-1", "lld-1")).unwrap().hit);
        assert!(!serve_with(&f.spec, &f.cache, &r, &env, &tc("rustc-2", "lld-1")).unwrap().hit);
        assert!(!serve_with(&f.spec, &f.cache, &r, &env, &tc("rustc-1", "lld-2")).unwrap().hit);
    }

    #[test]
    fn the_toolchain_identity_reads_the_manifest_and_resolves_linkers() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        fs::create_dir_all(root.join(".cache/vibeos-build")).unwrap();
        fs::create_dir_all(root.join("sdk/lib/rust/.cargo")).unwrap();
        fs::create_dir_all(root.join("unpack-v1/bin")).unwrap();
        fs::write(root.join("unpack-v1/bin/clang"), "v1").unwrap();
        std::os::unix::fs::symlink(root.join("unpack-v1"), root.join("tools")).unwrap();
        fs::write(root.join(".cache/vibeos-build/artifact-toolchain.json"), "{}").unwrap();
        let linker = root.join("tools/bin/clang");
        fs::write(root.join("sdk/lib/rust/.cargo/config.toml"), format!("[target.x]\nlinker = \"{}\"\n", linker.display())).unwrap();
        let a = toolchain_identity(root);
        assert!(a[&format!("@linker:{}", linker.display())].contains("unpack-v1"), "{a:?}");
        fs::create_dir_all(root.join("unpack-v2/bin")).unwrap();
        fs::write(root.join("unpack-v2/bin/clang"), "v2").unwrap();
        fs::remove_file(root.join("tools")).unwrap();
        std::os::unix::fs::symlink(root.join("unpack-v2"), root.join("tools")).unwrap();
        assert_ne!(toolchain_identity(root), a, "a repointed toolchain symlink changes the key");
    }

    #[test]
    fn simultaneous_lanes_build_once_per_distinct_input() {
        let f = fixture();
        let lanes: Vec<_> = (0..6).map(|n| {
            let (root, mut spec, runs) = lane(f._t.path(), &format!("lane-{n}"), "local");
            let body = if n % 2 == 0 { "even" } else { "odd" };
            fs::write(root.join("src/body.rs"), body).unwrap();
            let target = root.join("target");
            spec.env.push(format!("CARGO_TARGET_DIR={}", target.display()));
            spec.cmd[3] = format!(
                "mkdir -p {t}; echo generated > {t}/body.a; {}; printf '%s: %s %s %s\\n' {out} {r}/src/body.rs {r}/src/dir {t}/body.a > {d}",
                spec.cmd[3], t = target.display(), d = spec.depfile, out = spec.outs[0], r = root.display(),
            );
            age(&root);
            (root, spec, runs, body)
        }).collect();
        let ready = std::sync::Barrier::new(lanes.len());
        let outcomes = std::thread::scope(|threads| {
            let workers: Vec<_> = lanes.iter().map(|(root, spec, _, _)| {
                threads.spawn(|| {
                    ready.wait();
                    serve(spec, &f.cache, &roots(root, None), &BTreeMap::new()).unwrap()
                })
            }).collect();
            workers.into_iter().map(|w| w.join().unwrap()).collect::<Vec<_>>()
        });
        assert_eq!(outcomes.iter().filter(|o| o.hit).count(), 4);
        assert_eq!(lanes.iter().filter(|(_, _, runs, _)| runs.exists()).count(), 2);
        for ((root, spec, runs, body), outcome) in lanes.iter().zip(outcomes) {
            assert_eq!(outcome.rc, 0);
            assert_eq!(fs::read_to_string(&spec.outs[0]).unwrap(), format!("{body}mod m;imports"));
            if !runs.exists() {
                let dep = fs::read_to_string(&spec.depfile).unwrap();
                assert!(dep.contains(&format!("{}/src/body.rs", root.display())));
                assert!(!dep.contains("target/body.a"));
                assert!(!root.join("target").exists());
            }
        }
    }

    /// Two lanes whose builds stop until their own `hold` file is gone, and a third that
    /// records the cell first when `known`.
    fn held_lanes(f: &Fixture, known: bool, bodies: [&str; 2]) -> Vec<(PathBuf, Spec, PathBuf)> {
        let lanes: Vec<_> = ["first", "a", "b"].iter().zip(["seed", bodies[0], bodies[1]]).map(|(name, body)| {
            let (root, mut spec, runs) = lane(f._t.path(), name, "local");
            fs::write(root.join("src/body.rs"), body).unwrap();
            spec.cmd[3] = format!("{}; while [ -e {}/hold ]; do sleep 0.05; done", spec.cmd[3], root.display());
            age(&root);
            (root, spec, runs)
        }).collect();
        if known {
            let (root, spec, _) = &lanes[0];
            assert!(serve(spec, &f.cache, &roots(root, None), &BTreeMap::new()).unwrap().note.contains("miss, recorded"));
        }
        lanes[1..].to_vec()
    }
    fn until(what: &str, done: impl Fn() -> bool) {
        let mut budget = test_budget::fixed(Duration::from_secs(30));
        while !done() {
            budget.check(|| what.to_owned());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Lane a builds and is held; lane b then asks. Returns b's outcome, whether a was still
    /// building when b ended, and what b said meanwhile.
    fn ask_while_another_builds(known: bool, bodies: [&str; 2], let_go: bool) -> (Outcome, Outcome, bool, String) {
        let mut f = fixture();
        if !let_go {
            f.cache.blind_wait = Duration::from_secs(1);
        }
        let lanes = held_lanes(&f, known, bodies);
        let (a, b) = (&lanes[0], &lanes[1]);
        let hold = a.0.join("hold");
        fs::write(&hold, "").unwrap();
        let run = f._t.path().join("run");
        fs::create_dir_all(&run).unwrap();
        let env = BTreeMap::from([("VIBEOS_JOB_RUN".to_string(), run.to_string_lossy().into_owned())]);
        let said = || fs::read_to_string(run.join(WAITS)).unwrap_or_default();
        std::thread::scope(|s| {
            let first = s.spawn(|| serve(&a.1, &f.cache, &roots(&a.0, None), &BTreeMap::new()).unwrap());
            until("lane a never started", || a.2.exists());
            let second = s.spawn(|| serve(&b.1, &f.cache, &roots(&b.0, None), &env).unwrap());
            if let_go {
                until("lane b never said that it waits", || !said().is_empty());
                assert!(!b.2.exists(), "it built while it said that it waits");
                fs::remove_file(&hold).unwrap();
            }
            let got = second.join().unwrap();
            let still = hold.exists() && !first.is_finished();
            let _ = fs::remove_file(&hold);
            assert_eq!(fs::read_to_string(&b.1.outs[0]).unwrap(), format!("{}mod m;imports", bodies[1]));
            (got, first.join().unwrap(), still, said())
        })
    }

    #[test]
    fn a_lane_with_the_same_inputs_waits_and_uses_the_result() {
        let (b, a, _, said) = ask_while_another_builds(true, ["same", "same"], true);
        assert!(b.hit && b.note.contains("after a wait of") && a.note.contains("miss, recorded"), "{} | {}", b.note, a.note);
        assert!(said.starts_with("cell-cache: out.dll waits for ") && said.contains("/a @ ") && said.contains("same inputs"), "{said}");
        assert_eq!(said.lines().count(), 1, "said once");
    }

    #[test]
    fn a_lane_with_other_inputs_builds_at_once() {
        let (b, a, still, said) = ask_while_another_builds(true, ["one", "two"], false);
        assert!(still, "it ended only after the other build did");
        assert!(!b.hit && b.note.contains("miss, recorded") && !b.note.contains("wait") && said.is_empty(), "{} | {said}", b.note);
        assert!(a.note.contains("miss, recorded"), "{}", a.note);
    }

    #[test]
    fn an_unknown_build_is_waited_for_only_so_long() {
        // It ends in time: its result is used.
        let (b, _, _, said) = ask_while_another_builds(false, ["same", "same"], true);
        assert!(b.hit && said.contains("waits up to 120 s for") && said.contains("no record says"), "{} | {said}", b.note);
        // It does not: build beside it.
        let (b, _, still, _) = ask_while_another_builds(false, ["same", "same"], false);
        assert!(still && !b.hit && b.note.contains("built after a wait of 1 s"), "{}", b.note);
    }

    #[test]
    fn a_waiter_builds_when_the_other_build_dies() {
        let f = fixture();
        let lanes = held_lanes(&f, true, ["same", "same"]);
        let (root, spec, runs) = &lanes[1];
        let r = roots(root, None);
        // Another process holds this very lock, as a killed lane's tool would.
        let action = fs::read_dir(f.cache.dir.join("actions")).unwrap().flatten()
            .flat_map(|d| fs::read_dir(d.path()).unwrap().flatten()).map(|e| e.file_name().to_string_lossy().into_owned()).next().unwrap();
        let key = f.cache.building_key(&action, &r, &Scope { store: f.cache.dir.parent().map(|p| p.to_string_lossy().into()), ..Scope::default() }).unwrap();
        let lock = f.cache.action_dir(&action).join(format!("building-{key}"));
        let ready = f._t.path().join("ready");
        let mut other = Command::new("sh")
            .args(["-c", &format!("exec 9>>{l}; flock 9; echo dead-lane >&9; : > {r}; exec sleep 60", l = lock.display(), r = ready.display())])
            .spawn().unwrap();
        until("the other process never took the lock", || ready.exists());
        std::thread::scope(|s| {
            let waiter = s.spawn(|| serve(spec, &f.cache, &r, &BTreeMap::new()).unwrap());
            std::thread::sleep(Duration::from_millis(500));
            assert!(!waiter.is_finished() && !runs.exists(), "it did not wait");
            other.kill().unwrap();
            other.wait().unwrap();
            let o = waiter.join().unwrap();
            assert!(!o.hit && o.rc == 0 && o.note.contains("miss, recorded") && o.note.contains("built after a wait"), "{}", o.note);
        });
        assert!(runs.exists() && !lock.exists());
    }

    #[test]
    fn changed_declared_membership_cannot_hit_an_older_closure() {
        let mut f = fixture();
        assert!(!go(&f, &BTreeMap::new()).hit);
        f.spec.inputs.push(f.root.join("new.a").to_string_lossy().into());
        assert!(!go(&f, &BTreeMap::new()).hit);
        assert!(go(&f, &BTreeMap::new()).hit);
        f.spec.inputs.pop();
        assert!(go(&f, &BTreeMap::new()).hit);
        assert_eq!(runs(&f), 2);
    }

    #[test]
    fn a_second_lane_with_its_own_launcher_hits_the_first_lanes_entry() {
        let f = fixture();
        let env = BTreeMap::new();
        assert!(go(&f, &env).note.contains("recorded"));
        let fresh = fs::read(&f.spec.outs[0]).unwrap();
        let (root2, spec2, runs2) = lane(f._t.path(), "other-lane", "launcher v2 (another build of it)");
        assert_ne!(fs::read(root2.join("host-jobs")).unwrap(), fs::read(f.root.join("host-jobs")).unwrap());
        age(&root2);
        let o = serve(&spec2, &f.cache, &roots(&root2, None), &env).unwrap();
        assert!(o.hit, "{}", o.note);
        assert!(!runs2.exists(), "the second lane ran nothing");
        assert_eq!(fs::read(&spec2.outs[0]).unwrap(), fresh);
        let dep = fs::read_to_string(&spec2.depfile).unwrap();
        assert!(dep.contains(&root2.display().to_string()) && !dep.contains(&format!("{}/", f.root.display())),
            "the restored depfile names the second lane's paths: {dep}");
    }

    #[test]
    fn restored_rule_keeps_the_cargo_output_and_external_inputs() {
        let d = "/w/target/a.dll: /w/lib.rs \\\n  /w/target/build/a\\ b.a /w/imp.a\n/w/target/build/a\\ b.a:\n/w/lib.rs:\n";
        let out = without_dir(d, Some("/w/target"));
        assert!(out.starts_with("/w/target/a.dll: "), "{out}");
        assert!(!out.contains("build/"), "{out}");
        assert_eq!(depfile_inputs(&out), vec!["/w/lib.rs", "/w/imp.a"]);
        assert!(out.ends_with("/w/lib.rs:\n"));
    }

    #[test]
    fn a_hit_restores_the_depfile_without_store_blobs() {
        let d = "/w/a.exe: /w/src/a.rs /store/v1/blobs/ab/abc/lib.a /w/src/b.rs \\\n  /store/v1/blobs/cd/x.a\n/store/v1/blobs/ab/abc/lib.a:\n/w/src/a.rs:\n";
        let out = without_dir(d, Some("/store"));
        assert!(!out.contains("/store/"), "{out}");
        assert_eq!(depfile_inputs(&out), vec!["/w/src/a.rs", "/w/src/b.rs"]);
        assert!(out.contains("/w/src/a.rs:\n"));
        assert_eq!(without_dir(d, None), d);
        assert_eq!(without_dir("/w/a: /storex/y\n", Some("/store")), "/w/a: /storex/y\n");
    }

    #[test]
    fn corrupt_output_or_depfile_is_rebuilt_then_reusable() {
        for index in 0..2 {
            let f = fixture();
            let env = BTreeMap::new();
            assert!(!go(&f, &env).hit);
            let mut files = vec![];
            walk(&f.cache.dir, &f.cache.dir, &mut files).unwrap();
            let entry = files.iter().find(|(name, _)| name.contains("/entry-")).unwrap();
            let ids = fs::read_to_string(&entry.1).unwrap();
            let blob = f.cache.blob(ids.lines().nth(index).unwrap());
            fs::remove_file(&blob).unwrap();
            fs::write(&blob, b"damaged").unwrap();
            assert!(!go(&f, &env).hit);
            assert!(go(&f, &env).hit);
            assert_eq!(runs(&f), 2);
        }
    }

    #[test]
    fn a_missing_blob_is_a_miss_not_an_error() {
        let f = fixture();
        go(&f, &BTreeMap::new());
        fs::remove_dir_all(f.cache.dir.join("blobs")).unwrap();
        let o = go(&f, &BTreeMap::new());
        assert!(!o.hit && o.rc == 0, "{}", o.note);
    }
}
