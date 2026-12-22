//! Content-based tooling receipts. The session owns its lock until publication or drop.
use crate::{Error, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::MetadataExt},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicUsize, Ordering},
        LazyLock, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};
static POLICY: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("tooling_policy.json")).unwrap());
pub const GENERATED_INPUT_CHECKS: &[&str] = &[
    "pytest:tools/rustconv/tests",
    "pytest:tools/test_compiler_codegen.py",
];
fn listed(key: &str, label: &str) -> bool {
    POLICY[key].as_array().unwrap().iter().any(|x| x == label)
}
pub fn eligibility(label: &str) -> bool {
    !listed("_LIVE", label)
        && (label.starts_with("ruff:")
            || label.starts_with("fmt:")
            || label.starts_with("pyright:")
            || label == "generated:ddk_enum_constants"
            || listed("_AUDITED_PYTEST", label))
}
fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
fn digest(v: &impl serde::Serialize) -> String {
    format!("{:x}", Sha256::digest(serde_json::to_vec(v).unwrap()))
}
pub fn file(path: &Path) -> Result<Value> {
    let m = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!([0, "missing"])),
        Err(e) => return Err(e.into()),
    };
    if m.is_symlink() {
        let target = match path.canonicalize() {
            Ok(target) => target,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => path.to_owned(),
            Err(error) => return Err(error.into()),
        };
        if target.is_dir() {
            return Err(format!("Tooling receipt input {} is a directory symlink. Use a real checkout-local input directory before caching tooling checks.",path.display()).into());
        }
        let link = fs::read_link(path)?;
        let resolved = if link.is_absolute() {
            link.clone()
        } else {
            path.parent().unwrap().join(&link)
        };
        return Ok(json!([m.mode(), digest(&json!([link, file(&resolved)?]))]));
    }
    if !m.is_file() {
        return Ok(json!([
            m.mode(),
            if m.is_dir() { "directory" } else { "special" }
        ]));
    }
    let mut hash = Sha256::new();
    let mut f = File::open(path)?;
    let mut buf = [0u8; 1024 * 64];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    Ok(json!([m.mode(), format!("{:x}", hash.finalize())]))
}
/// `file` of each path, in order, on several threads: one thread spent 14 s of
/// check-tooling's start waiting on the disk for 51,905 small files (2026-12-22).
fn files(paths: &[PathBuf]) -> Result<Vec<Value>> {
    const THREADS: usize = 16;
    if paths.len() < 2 * THREADS {
        return paths.iter().map(|p| file(p)).collect();
    }
    let next = AtomicUsize::new(0);
    // Small shares, so one large file holds up only its own thread.
    let shares: Vec<_> = paths.chunks(64).collect();
    let mut done = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = vec![];
                    while let Some((i, share)) = {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        shares.get(i).map(|s| (i, s))
                    } {
                        mine.push((i, share.iter().map(|p| file(p)).collect::<Result<Vec<_>>>()));
                    }
                    mine
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap()).collect::<Vec<_>>()
    });
    done.sort_by_key(|(i, _)| *i);
    let mut out = Vec::with_capacity(paths.len());
    for (_, share) in done {
        out.extend(share?);
    }
    Ok(out)
}
pub fn tree(root: &Path) -> Result<Value> {
    for p in root.ancestors().skip(1) {
        if p.is_symlink() {
            file(p)?;
        }
    }
    let first = file(root)?;
    let mut out = vec![json!([".", first])];
    if first[1] == "missing" {
        return Ok(json!(out));
    }
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
        let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
        entries.sort_by_key(|x| x.file_name());
        let mut dirs = vec![];
        for e in entries {
            let p = e.path();
            if p.is_dir() {
                if p.is_symlink() {
                    file(&p)?;
                }
                if e.file_name() != "__pycache__" {
                    dirs.push(p)
                }
            } else {
                let n = p.to_string_lossy();
                if !n.ends_with(".pyc") && !n.ends_with(".pyo") {
                    out.push(p)
                }
            }
        }
        for d in dirs {
            walk(&d, out)?
        }
        Ok(())
    }
    let mut paths = vec![];
    walk(root, &mut paths)?;
    for (path, row) in paths.iter().zip(files(&paths)?) {
        out.push(json!([path.strip_prefix(root).unwrap(), row]));
    }
    Ok(json!(out))
}
fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let p = Command::new("git").args(args).current_dir(repo).output()?;
    if !p.status.success() {
        return Err(String::from_utf8_lossy(&p.stderr).into_owned().into());
    }
    Ok(p.stdout)
}
pub fn source(repo: &Path) -> Result<String> {
    Ok(source_scopes(repo)?.0)
}

/// Use one inventory and read each file once per validation boundary. Keep the
/// full digest as the publication guard even when reusing a narrower receipt.
pub fn source_scopes(repo: &Path) -> Result<(String, String)> {
    let mut names = BTreeSet::new();
    for (args, untracked) in [
        (vec!["ls-files", "-z"], false),
        (
            vec!["ls-files", "--others", "--exclude-standard", "-z"],
            true,
        ),
    ] {
        for b in git(repo, &args)?.split(|b| *b == 0) {
            if b.is_empty() {
                continue;
            }
            let n = String::from_utf8_lossy(b).into_owned();
            if !untracked || !n.ends_with(".md") {
                names.insert(n);
            }
        }
    }
    let paths: Vec<_> = names.iter().map(|n| repo.join(n)).collect();
    let mut rows: Vec<_> =
        names.iter().zip(files(&paths)?).map(|(n, row)| json!([n, row])).collect();
    let all = digest(&rows);
    // The audited checks use tools and tests. Keep configs, package layout, ignore files
    // and their symlink identities, excluding only OS Rust implementation files.
    rows.retain(|row| tools_input(row[0].as_str().unwrap()));
    Ok((all, digest(&rows)))
}

fn tools_input(path: &str) -> bool {
    !(path.starts_with("sdk/lib/rust/") && path.ends_with(".rs"))
}

pub fn generated(repo: &Path) -> Result<String> {
    Ok(digest(&json!(crate::ARCHES
        .iter()
        .map(|a| Ok(json!([
            a,
            tree(&repo.join(format!("build-{a}/sdk/include")))?
        ])))
        .collect::<Result<Vec<_>>>()?)))
}
/// Caller supplies runtime discovery facts, not fingerprints; file/tree bytes are read here.
pub fn runtime(a: &Value) -> Result<String> {
    let repo = a["repo"].as_str().ok_or("missing runtime repo")?;
    let mut env = a["env"]
        .as_object()
        .ok_or("missing runtime environment")?
        .clone();
    env.retain(|k, _| !listed("_VOLATILE_ENV", k));
    for v in env.values_mut() {
        if let Some(s) = v.as_str() {
            *v = json!(s.replace(repo, "<repo>"))
        }
    }
    // About 11,000 package files. Read one by one they took 95 s of a gate's check-tooling,
    // waiting on the disk three builds were using (batch 497), and 0.6 s from memory.
    let listed = a["files"].as_array().ok_or("missing runtime files")?;
    let paths: Vec<PathBuf> =
        listed.iter().filter_map(|p| p[1].as_str()).map(PathBuf::from).collect();
    let mut read = files(&paths)?.into_iter();
    let files: Vec<Value> = listed
        .iter()
        .map(|p| json!([p[0], p[1].as_str().and_then(|_| read.next())]))
        .collect();
    let mut trees = vec![];
    for p in a["trees"].as_array().ok_or("missing runtime trees")? {
        trees.push(json!([
            p[0],
            tree(Path::new(p[1].as_str().ok_or("invalid runtime tree")?))?
        ]))
    }
    Ok(digest(
        &json!({"env":env,"files":files,"trees":trees,"facts":a["facts"]}),
    ))
}
pub struct Session {
    repo: PathBuf,
    root: PathBuf,
    before: Value,
    generated_before: Option<String>,
    generated_checked: Option<String>,
    key: String,
    _lock: File,
    pending: BTreeMap<String, Value>,
    generated_keys: BTreeSet<String>,
    hits: BTreeSet<String>,
}
/// Variables that differ from run to run and that no check depends on.
pub fn volatile_env() -> Vec<String> {
    POLICY["_VOLATILE_ENV"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect()
}
/// Shared by every worktree.
pub fn root(repo: &Path) -> Result<PathBuf> {
    let common = String::from_utf8(git(repo, &["rev-parse", "--git-common-dir"])?)
        .map_err(|e| Error::new(e.to_string()))?;
    Ok(repo.join(common.trim()).canonicalize()?.join("vibeos-tooling-receipts"))
}
impl Session {
    pub fn new(repo: &Path, before: Value) -> Result<Self> {
        let root = root(repo)?;
        fs::create_dir_all(&root)?;

        let key = digest(&json!([1, before]));
        let lock = OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join(format!("{key}.lock")))?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(Self {
            repo: repo.into(),
            root,
            before,
            generated_before: None,
            generated_checked: None,
            key,
            _lock: lock,
            pending: BTreeMap::new(),
            generated_keys: BTreeSet::new(),
            hits: BTreeSet::new(),
        })
    }
    pub fn hits(&self) -> &BTreeSet<String> {
        &self.hits
    }
    pub fn mark_rerun(&mut self, label: &str) {
        self.hits.remove(label);
    }
    pub fn lookup(&mut self, a: &Value) -> Result<Value> {
        let label = a["label"].as_str().ok_or("missing receipt label")?;
        if !eligibility(label) {
            return Ok(json!({"eligible":false}));
        }
        let normalize = |s: &str| s.replace(&*self.repo.to_string_lossy(), "<repo>");
        let argv = a["cmd"]
            .as_array()
            .ok_or("missing receipt command")?
            .iter()
            .map(|v| normalize(v.as_str().unwrap_or("")))
            .collect::<Vec<_>>();
        let gen = if listed("GENERATED_INPUT_CHECKS", label) {
            // A live check never gets here. Plans without eligible generated
            // checks must not even traverse concurrently changing build trees.
            if self.generated_before.is_none() {
                self.generated_before = Some(generated(&self.repo)?);
            }
            self.generated_before.as_ref()
        } else {
            None
        };
        // Only the native planner sets this marker, on its known command
        // shapes. Generic clients and custom checks keep their global key.
        let scope = if a["receipt_scope"] == "tools-v1"
            && (label.starts_with("ruff:")
                || label.starts_with("fmt:")
                // Fixture-only pytest suites. Keep tools, tests, configs and
                // runtime in scope. None reads the checkout's OS Rust sources.
                || matches!(label,
                    "pytest:tools/test_case_patterns.py"
                    | "pytest:tools/test_hostdisk.py"
                    | "pytest:tools/test_link_guard.py"
                    | "pytest:tools/test_retarget_cargo_depfile.py"
                    | "pytest:tools/test_gate_source_partitions.py"
                ))
            && self.before["tools_scope"].is_string()
        {
            digest(&json!(["tools-v1", self.before["tools_scope"], self.before["runtime"]]))
        } else {
            self.key.clone()
        };
        let key = digest(&json!([
            scope,
            label,
            argv,
            normalize(a["cwd"].as_str().unwrap_or(&self.repo.to_string_lossy())),
            a["env_pp"],
            gen
        ]));
        if gen.is_some() {
            self.generated_keys.insert(key.clone());
        }
        let path = self.root.join(format!("{key}.json"));
        let mut out = json!({"eligible":true,"key":key});
        if path.exists() {
            let data = fs::read(&path)
                .and_then(|b| serde_json::from_slice::<Value>(&b).map_err(std::io::Error::other))
                .map_err(|e| {
                    Error::new(format!("Corrupt tooling receipt {}: {e}", path.display()))
                })?;
            if data["version"] != 1
                || data["key"] != key
                || data["label"] != label
                || data["ok"] != true
                || !data["output"].is_string()
                || !data["created"].is_number()
            {
                return Err(format!(
                    "Corrupt tooling receipt {}: invalid receipt fields",
                    path.display()
                )
                .into());
            }
            let age = now() - data["created"].as_f64().unwrap_or(0.);
            if (0. ..86400.).contains(&age) {
                self.hits.insert(label.into());
                out["result"] = json!([label, true, data["output"]]);
            }
        }
        Ok(out)
    }
    pub fn put(&mut self, a: &Value) -> Result<Value> {
        let result = &a["result"];
        if result[1] == true {
            self.pending.insert(
                a["key"].as_str().ok_or("missing receipt key")?.into(),
                result.clone(),
            );
        }
        Ok(Value::Null)
    }
    pub fn stale(&mut self) -> Result<Value> {
        let Some(before) = &self.generated_before else {
            return Ok(json!([]));
        };
        let current = generated(&self.repo)?;
        let changed = &current != before;
        self.generated_checked = Some(current);
        Ok(json!(self
            .hits
            .iter()
            .filter(|l| changed && listed("GENERATED_INPUT_CHECKS", l))
            .collect::<Vec<_>>()))
    }
    pub fn finish(&mut self, before: &Value) -> Result<Value> {
        if before != &self.before {
            return Err("Tooling inputs changed during checks; no receipts published. Rerun check-tooling. Usual cause: files were edited or committed WHILE these checks ran — run `land`/`check-tooling` in the foreground and make no edits until it returns.".into());
        }
        let changed = match &self.generated_before {
            Some(old) => &generated(&self.repo)? != old,
            None => false,
        };
        let validated = self.generated_checked == self.generated_before;
        if changed && !validated && self.hits.contains("pytest:tools/rustconv/tests") {
            return Err(
                "Generated tooling inputs changed after receipt reuse; rerun check-tooling.".into(),
            );
        }
        for (key, r) in &self.pending {
            if changed && self.generated_keys.contains(key) {
                continue;
            }
            let mut tmp = tempfile::NamedTempFile::new_in(&self.root)?;
            serde_json::to_writer(
                &mut tmp,
                &json!({"version":1,"key":key,"label":r[0],"ok":true,"output":r[2],"created":now()}),
            )?;
            tmp.flush()?;
            tmp.persist(self.root.join(format!("{key}.json")))
                .map_err(|e| Error::new(e.to_string()))?;
        }
        for e in fs::read_dir(&self.root)? {
            let p = e?.path();
            if p.extension().is_some_and(|s| s == "json")
                && fs::metadata(&p)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| SystemTime::now().duration_since(t).ok())
                    .is_some_and(|age| age.as_secs() > 86400)
            {
                let _ = fs::remove_file(p);
            }
        }
        Ok(json!({"hits":self.hits}))
    }
}
static SESSION: Mutex<Option<Session>> = Mutex::new(None);
pub fn dispatch(root: &Path, r: &Value) -> Result<Value> {
    let a = &r["kwargs"];
    let op = r["op"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches("tooling_receipts_");
    let repo = a["repo"].as_str().map(Path::new).unwrap_or(root);
    match op {
        "policy" => Ok(POLICY.clone()),
        "eligible" => Ok(json!(eligibility(a["label"].as_str().unwrap_or("")))),
        "file" => file(Path::new(a["path"].as_str().ok_or("missing receipt path")?)),
        "tree" => tree(Path::new(a["path"].as_str().ok_or("missing receipt path")?)),
        "source" => Ok(json!(source(repo)?)),
        "generated" => Ok(json!(generated(repo)?)),
        "runtime" => Ok(json!(runtime(a)?)),
        "begin" => {
            let s = Session::new(repo, a["identity"].clone())?;
            let info = json!({"root":s.root,"key":s.key});
            *SESSION.lock().unwrap() = Some(s);
            Ok(info)
        }
        _ => {
            let mut guard = SESSION.lock().unwrap();
            if op == "close" {
                *guard = None;
                return Ok(Value::Null);
            }
            let s = guard.as_mut().ok_or("tooling receipt session closed")?;
            match op {
                "lookup" => s.lookup(a),
                "put" => s.put(a),
                "stale" => s.stale(),
                "rerun" => {
                    s.hits.remove(a["label"].as_str().unwrap_or(""));
                    Ok(Value::Null)
                }
                "hits" => Ok(json!(s.hits)),
                "finish" => {
                    let v = s.finish(&a["identity"]);
                    *guard = None;
                    v
                }
                _ => Err(format!("unknown tooling receipt operation {op}").into()),
            }
        }
    }
}

#[cfg(test)]
mod scope_tests {
    use super::*;

    fn session(repo: &Path, before: Value) -> Session {
        Session {
            repo: repo.into(),
            root: repo.into(),
            key: digest(&before),
            before,
            generated_before: None,
            generated_checked: None,
            _lock: File::open(repo).unwrap(),
            pending: BTreeMap::new(),
            generated_keys: BTreeSet::new(),
            hits: BTreeSet::new(),
        }
    }

    #[test]
    fn generated_inputs_only_opened_for_an_eligible_generated_check() {
        let repo = tempfile::tempdir().unwrap();
        let mut s = session(repo.path(), Value::Null);
        // Any traversal of the generated tree must fail on this directory symlink.
        std::os::unix::fs::symlink(repo.path(), repo.path().join("build-amd64")).unwrap();
        s.lookup(&json!({"label":"pytest:tools/test_compiler_codegen.py","cmd":[]})).unwrap();
        s.lookup(&json!({"label":"fmt:tools/*.py","cmd":[]})).unwrap();
        assert_eq!(s.stale().unwrap(), json!([]));
        s.finish(&Value::Null).unwrap();
        assert!(s.lookup(&json!({"label":"pytest:tools/rustconv/tests","cmd":[]})).is_err());
    }

    #[test]
    fn scoped_checks_share_only_matching_tool_and_input_fingerprints() {
        let repo = tempfile::tempdir().unwrap();
        let mut check = json!({"label":"ruff:tests/qemu","cmd":["ruff","check","tests/qemu"],
                               "receipt_scope":"tools-v1"});
        let key = |c: &Value, source, ruff, runtime| {
            let before = json!({"source":source,"tools_scope":ruff,"runtime":runtime});
            session(repo.path(), before).lookup(c).unwrap()["key"].clone()
        };
        assert_eq!(key(&check, 1, "a", 1), key(&check, 2, "a", 1));
        assert_ne!(key(&check, 1, "a", 1), key(&check, 2, "b", 1));
        assert_ne!(key(&check, 1, "a", 1), key(&check, 1, "a", 2));
        check["label"] = json!("pytest:tools/test_link_guard.py");
        assert_eq!(key(&check, 1, "a", 1), key(&check, 2, "a", 1));
        check["label"] = json!("pytest:tests/qemu/cli");
        assert_ne!(key(&check, 1, "a", 1), key(&check, 2, "a", 1));
        check["label"] = json!("pyright:tests/qemu");
        assert_ne!(key(&check, 1, "a", 1), key(&check, 2, "a", 1));
    }

    #[test]
    fn scope_retains_tool_sources_configuration_and_membership() {
        assert!(!tools_input("sdk/lib/rust/kernel-rust/src/lib.rs"));
        for path in [
            "tools/example.py",
            "tests/qemu/.gitignore",
            "sdk/lib/rust/example.py",
            "tools/rustconv/pyproject.toml",
            "tools/vibeos-test/src/tooling.rs",
        ] {
            assert!(tools_input(path));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// The rows are hashed into the receipt key, so their order is part of it.
    #[test]
    fn files_read_on_several_threads_come_back_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut paths: Vec<_> = (0..1000).map(|i| dir.path().join(format!("f{i}"))).collect();
        for (i, p) in paths.iter().enumerate() {
            fs::write(p, vec![b'x'; (i * 37) % 5000]).unwrap();
        }
        paths.insert(500, dir.path().join("missing"));
        let one_by_one: Vec<_> = paths.iter().map(|p| file(p).unwrap()).collect();
        assert_eq!(files(&paths).unwrap(), one_by_one);
        // An error anywhere is an error, not a shorter list.
        std::os::unix::fs::symlink(dir.path(), dir.path().join("dir-link")).unwrap();
        paths.insert(700, dir.path().join("dir-link"));
        assert!(files(&paths).is_err());
    }
}
