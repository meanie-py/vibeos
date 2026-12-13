//! The fleet-shared store of derived lint FACTS, keyed by content.
//!
//! A lint fact that is a pure function of file bytes (a probe's compiler diagnostics, say)
//! is the same in every worktree that holds those bytes, so it is computed once anywhere
//! (usually the integrator's gate) and read everywhere. Only facts live here, never build
//! state: no cargo target dir, no compiler output a later step builds on (the fleet
//! isolation law: shared bytes live only in content-addressed caches).
//!
//! Keys are content, never mtimes. An mtime key is the false-green shape: a file rewritten
//! at the same size and mtime (a checkout, a `touch -r`, a copy) keeps its stale verdict.
//! Some inputs are only DISCOVERED while the computation runs (a build script's
//! `rerun-if-changed` files and `rerun-if-env-changed` vars), so they cannot be in the key.
//! As in ccache's manifests, the key's entry lists the NAMES of those inputs (one list per
//! distinct set seen), and the facts live under hash(key, the inputs' values then). A
//! lookup digests the named inputs now and reads that entry, so facts for different
//! values (an env var set and unset) live side by side instead of overwriting each other.
//!
//! Layout: `<fleet root>/lint-facts/<namespace>/<h[..2]>/<h>.json`, next to the sccache
//! dir. Entries are written whole (tmp + rename) and left 0444; a hit only bumps the
//! mtimes, which is what `vibeos-cli prune --trim` evicts by (LRU under a size cap).
//! `VIBEOS_LINT_FACTS_CACHE=0` neither reads nor writes it; `VIBEOS_LINT_FACTS_DIR`
//! moves it (tests).
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn enabled() -> bool {
    std::env::var("VIBEOS_LINT_FACTS_CACHE").map_or(true, |v| v != "0")
}

/// The fleet root of `root`: `$VIBEOS_ROOT`, else the parent of the lane checkout (the
/// same rule as `vibeos_build::build_policy::fleet_root`, which prune and disk-status use).
pub fn fleet_root(root: &Path) -> PathBuf {
    if let Some(r) = std::env::var_os("VIBEOS_ROOT").filter(|s| !s.is_empty()) {
        return PathBuf::from(r);
    }
    let path = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let parts: Vec<_> = path.components().collect();
    let cut = parts
        .iter()
        .position(|c| c.as_os_str() == ".claude")
        .or_else(|| parts.iter().position(|c| c.as_os_str() == ".git"));
    let lane: PathBuf = match cut {
        Some(c) => parts[..c].iter().collect(),
        None => path,
    };
    lane.parent().map_or(lane.clone(), Path::to_path_buf)
}

pub fn dir(root: &Path) -> PathBuf {
    match std::env::var_os("VIBEOS_LINT_FACTS_DIR").filter(|s| !s.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => fleet_root(root).join("lint-facts"),
    }
}

pub fn hex(d: impl AsRef<[u8]>) -> String {
    d.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// A path as a record stores it: `<root>/rel` for one under `root`, else absolute.
pub fn portable(root: &Path, p: &Path) -> String {
    match p.strip_prefix(root) {
        Ok(rel) => format!("<root>/{}", rel.display()),
        Err(_) => p.display().to_string(),
    }
}

fn local(root: &Path, s: &str) -> PathBuf {
    match s.strip_prefix("<root>/") {
        Some(rel) => root.join(rel),
        None => PathBuf::from(s),
    }
}

/// sha256 of a file's bytes, or of a directory's sorted (name, digest) list (dot entries
/// and `target` skipped); `None` when it does not exist.
pub fn digest(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    if m.is_dir() {
        let mut names: Vec<_> = std::fs::read_dir(p).ok()?.flatten().collect();
        names.sort_by_key(|e| e.file_name());
        let mut h = Sha256::new();
        for e in names {
            let n = e.file_name();
            let n = n.to_string_lossy();
            if n.starts_with('.') || n == "target" {
                continue;
            }
            h.update(n.as_bytes());
            h.update([0]);
            h.update(digest(&e.path()).unwrap_or_default().as_bytes());
            h.update([0]);
        }
        Some(hex(h.finalize()))
    } else {
        Some(hex(Sha256::digest(std::fs::read(p).ok()?)))
    }
}

/// The sorted names in a directory (not their contents): what a "file not found" answer
/// depends on. `None` when it is not a directory.
pub fn listing(dir: &Path) -> Option<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    Some(hex(Sha256::digest(names.join("\0"))))
}

/// Digests memoised for one run (one header is shared by thousands of probes). Only for a
/// process whose inputs do not change while it runs, like a lint.
#[derive(Default)]
pub struct Memo(std::sync::Mutex<std::collections::HashMap<String, Option<String>>>);

impl Memo {
    /// Keyed by the LOCAL path: one portable name is a different file under each root.
    fn get(&self, name: &str, root: &Path) -> Option<String> {
        let at = match name.strip_prefix("ls:") {
            Some(p) => format!("ls:{}", local(root, p).display()),
            None => local(root, name).display().to_string(),
        };
        if let Some(v) = self.0.lock().unwrap().get(&at) {
            return v.clone();
        }
        let v = current(name, root);
        self.0.lock().unwrap().insert(at, v.clone());
        v
    }
}

/// A recorded input's value now: `ls:<path>` is a directory listing, else content.
fn current(name: &str, root: &Path) -> Option<String> {
    match name.strip_prefix("ls:") {
        Some(p) => listing(&local(root, p)),
        None => digest(&local(root, name)),
    }
}

/// What a computation read beyond its key, discovered while it ran.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Discovered {
    /// portable path (`ls:<path>` for a listing) -> digest (`None`: did not exist)
    pub files: BTreeMap<String, Option<String>>,
    /// env var -> value (`None`: unset)
    pub env: BTreeMap<String, Option<String>>,
}

impl Discovered {
    pub fn add_file(&mut self, root: &Path, p: &Path) {
        self.files.insert(portable(root, p), digest(p));
    }
    pub fn add_file_memo(&mut self, root: &Path, p: &Path, memo: &Memo) {
        let name = portable(root, p);
        let v = memo.get(&name, root);
        self.files.insert(name, v);
    }
    /// A directory whose LISTING (not contents) the computation depended on.
    pub fn add_listing(&mut self, root: &Path, dir: &Path, memo: &Memo) {
        let name = format!("ls:{}", portable(root, dir));
        let v = memo.get(&name, root);
        self.files.insert(name, v);
    }
    pub fn add_env(&mut self, name: &str) {
        self.env.insert(name.to_owned(), std::env::var(name).ok());
    }
    /// The same names, with the values they have now.
    fn now(names: &serde_json::Value, root: &Path, memo: Option<&Memo>) -> Option<Self> {
        let mut d = Discovered::default();
        for p in names["files"].as_array()? {
            let p = p.as_str()?;
            let v = match memo {
                Some(m) => m.get(p, root),
                None => current(p, root),
            };
            d.files.insert(p.to_owned(), v);
        }
        for k in names["env"].as_array()? {
            d.add_env(k.as_str()?);
        }
        Some(d)
    }
    fn names(&self) -> serde_json::Value {
        serde_json::json!({
            "files": self.files.keys().collect::<Vec<_>>(),
            "env": self.env.keys().collect::<Vec<_>>(),
        })
    }
    /// Where the facts for `key` with these input values live.
    fn entry_key(&self, key: &str) -> String {
        let v = serde_json::json!(["inputs-v1", key, self.files, self.env]);
        hex(Sha256::digest(v.to_string()))
    }
}

/// Entries are zstd-compressed JSON: clang diagnostics are ~15x smaller that way (a
/// sampled 7.1 MB compressed to 477 KB), and a full tree's probes were 1.1 GB raw.
fn entry(store: &Path, ns: &str, key: &str) -> PathBuf {
    store.join(ns).join(&key[..2]).join(format!("{key}.zst"))
}

/// An entry's JSON; a `.json` sibling is the uncompressed format the first version wrote.
fn read(path: &Path) -> Option<serde_json::Value> {
    match std::fs::read(path) {
        Ok(z) => serde_json::from_slice(&zstd::stream::decode_all(&z[..]).ok()?).ok(),
        Err(_) => serde_json::from_slice(&std::fs::read(path.with_extension("json")).ok()?).ok(),
    }
}

/// The file `read` found, for the LRU touch.
fn found(path: &Path) -> PathBuf {
    if path.exists() {
        path.to_path_buf()
    } else {
        path.with_extension("json")
    }
}

/// Last use, for LRU eviction. futimens on a read-only fd works for the owner.
fn touch(path: &Path) {
    if let Ok(f) = std::fs::File::open(path) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// The facts stored for `key` and the current values of its discovered inputs.
pub fn get(store: &Path, ns: &str, key: &str, root: &Path) -> Option<serde_json::Value> {
    get_memo(store, ns, key, root, None)
}

/// `get`, digesting discovered inputs through a run's `Memo`.
pub fn get_memo(
    store: &Path,
    ns: &str,
    key: &str,
    root: &Path,
    memo: Option<&Memo>,
) -> Option<serde_json::Value> {
    let manifest = entry(store, ns, key);
    let m = read(&manifest)?;
    if m["key"] != key {
        return None;
    }
    for names in m["inputs"].as_array()? {
        let Some(now) = Discovered::now(names, root, memo) else {
            continue;
        };
        let k2 = now.entry_key(key);
        let path = entry(store, ns, &k2);
        if let Some(v) = read(&path).filter(|v| v["key"] == k2.as_str()) {
            touch(&found(&manifest));
            touch(&found(&path));
            return Some(v["facts"].clone());
        }
    }
    None
}

/// Write `body` whole at `path` (tmp + rename), 0444.
fn write(path: &Path, body: &serde_json::Value) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let parent = path.parent().unwrap();
    std::fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(
        ".{}.{}.tmp",
        path.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    std::fs::write(
        &tmp,
        zstd::stream::encode_all(body.to_string().as_bytes(), 3)?,
    )?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o444))?;
    std::fs::rename(&tmp, path)
}

/// Store `facts` for `key` with the input values `discovered` recorded. Errors are the
/// caller's to ignore: the store is a cache. Two writers racing on one manifest can drop
/// a name list, which costs a later miss, never a wrong hit.
pub fn put(
    store: &Path,
    ns: &str,
    key: &str,
    discovered: &Discovered,
    facts: serde_json::Value,
) -> std::io::Result<()> {
    let k2 = discovered.entry_key(key);
    write(
        &entry(store, ns, &k2),
        &serde_json::json!({ "key": k2, "facts": facts }),
    )?;
    let manifest = entry(store, ns, key);
    let mut inputs: Vec<serde_json::Value> = read(&manifest)
        .filter(|m| m["key"] == key)
        .and_then(|m| m["inputs"].as_array().cloned())
        .unwrap_or_default();
    let names = discovered.names();
    if !inputs.contains(&names) {
        inputs.push(names);
        write(
            &manifest,
            &serde_json::json!({ "key": key, "inputs": inputs }),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_needs_the_key_and_every_discovered_input() {
        let t = std::env::temp_dir().join(format!("facts-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let (store, root) = (t.join("store"), t.join("lane"));
        // The first format (plain `.json`) still reads.
        let legacy = store.join("ns/ab/abcd-legacy.json");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(&legacy, r#"{"key":"x"}"#).unwrap();
        assert_eq!(
            read(&store.join("ns/ab/abcd-legacy.zst")).unwrap()["key"],
            "x"
        );
        std::fs::create_dir_all(root.join("inc")).unwrap();
        std::fs::write(root.join("inc/a.h"), "one").unwrap();
        let mut d = Discovered::default();
        d.add_file(&root, &root.join("inc"));
        d.add_file(&root, &root.join("gone.h"));
        put(&store, "ns", "abcd", &d, serde_json::json!(7)).unwrap();
        assert_eq!(get(&store, "ns", "abcd", &root), Some(serde_json::json!(7)));
        assert_eq!(get(&store, "ns", "abce", &root), None, "another key");
        // A second lane with the same bytes at another path hits: paths are root-relative.
        let other = t.join("lane2");
        std::fs::create_dir_all(other.join("inc")).unwrap();
        std::fs::write(other.join("inc/a.h"), "one").unwrap();
        assert_eq!(
            get(&store, "ns", "abcd", &other),
            Some(serde_json::json!(7))
        );
        // Same size, new bytes, mtime put back: still a miss.
        let mt = std::fs::metadata(root.join("inc/a.h"))
            .unwrap()
            .modified()
            .unwrap();
        std::fs::write(root.join("inc/a.h"), "two").unwrap();
        std::fs::File::options()
            .write(true)
            .open(root.join("inc/a.h"))
            .unwrap()
            .set_modified(mt)
            .unwrap();
        assert_eq!(get(&store, "ns", "abcd", &root), None);
        std::fs::write(root.join("inc/a.h"), "one").unwrap();
        // A file that was absent and now exists invalidates too.
        std::fs::write(root.join("gone.h"), "").unwrap();
        assert_eq!(get(&store, "ns", "abcd", &root), None);
        // Facts for both values of a discovered input coexist under one key.
        let mut with = d.clone();
        with.add_file(&root, &root.join("gone.h"));
        put(&store, "ns", "abcd", &with, serde_json::json!(8)).unwrap();
        assert_eq!(get(&store, "ns", "abcd", &root), Some(serde_json::json!(8)));
        std::fs::remove_file(root.join("gone.h")).unwrap();
        assert_eq!(get(&store, "ns", "abcd", &root), Some(serde_json::json!(7)));
        // A listing input: a new name in the directory misses; new bytes in a file do not.
        let memo = Memo::default();
        let mut ls = Discovered::default();
        ls.add_listing(&root, &root.join("inc"), &memo);
        put(&store, "ns", "ef01", &ls, serde_json::json!(9)).unwrap();
        std::fs::write(root.join("inc/a.h"), "three").unwrap();
        assert_eq!(get(&store, "ns", "ef01", &root), Some(serde_json::json!(9)));
        std::fs::write(root.join("inc/b.h"), "").unwrap();
        assert_eq!(get(&store, "ns", "ef01", &root), None);
        // A run's memo answers from its first look (the lint's inputs do not change mid-run).
        assert_eq!(
            get_memo(&store, "ns", "ef01", &root, Some(&memo)),
            Some(serde_json::json!(9))
        );
        let _ = std::fs::remove_dir_all(&t);
    }
}
