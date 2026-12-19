//! Build plans and cache/environment decisions. The host-jobs broker owns admission.
use crate::{artifact_fs, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
#[path = "../../host-jobs/src/build_policy.rs"]
pub mod capacity;
use capacity::Capacity;
pub type Environment = BTreeMap<String, String>;
fn refused(message: impl Into<String>) -> Error {
    Error::classified("PolicyError", message)
}
fn capacity(value: &Value) -> Result<Capacity> {
    let map = value
        .as_object()
        .ok_or_else(|| refused("invalid host build policy"))?;
    if map.len() != capacity::FIELDS.len() || !capacity::FIELDS.iter().all(|k| map.contains_key(*k))
    {
        return Err(refused("invalid host build policy"));
    }
    let mut values = [0; 5];
    for (index, key) in capacity::FIELDS.iter().enumerate() {
        values[index] = map[*key]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| refused("invalid host build policy"))?;
    }
    Capacity::new(values).map_err(refused)
}
fn value(policy: Capacity) -> Value {
    Value::Object(
        capacity::FIELDS
            .into_iter()
            .zip(policy.values())
            .map(|(k, v)| (k.to_owned(), json!(v)))
            .collect(),
    )
}
pub fn read(root: &Path) -> Result<Option<Value>> {
    let path = root.join("build-policy.json");
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !path.is_symlink() => {
            return Ok(None)
        }
        Err(e) => {
            return Err(refused(format!(
                "unreadable host build policy: {}: {e}",
                path.display()
            )))
        }
    };
    let policy: Value = serde_json::from_slice(&bytes).map_err(|e| {
        refused(format!(
            "unreadable host build policy: {}: {e}",
            path.display()
        ))
    })?;
    capacity(&policy).map_err(|e| refused(format!("{}: {}", e.message, path.display())))?;
    Ok(Some(policy))
}
pub fn main_worktree(repo: &Path) -> Result<PathBuf> {
    let dot = repo.join(".git");
    if dot.is_dir() {
        return Ok(repo.to_owned());
    }
    let text = match fs::read_to_string(dot) {
        Ok(s) => s,
        Err(_) => return Ok(repo.to_owned()),
    };
    if let Some(gitdir) = text.trim().strip_prefix("gitdir:") {
        let path = PathBuf::from(gitdir.trim());
        for p in path.ancestors().skip(1) {
            if p.file_name().is_some_and(|n| n == ".git") {
                return Ok(p.parent().ok_or("git directory has no parent")?.to_owned());
            }
        }
    }
    Ok(repo.to_owned())
}
pub fn policy_dir(repo: &Path) -> Result<PathBuf> {
    match std::env::var_os("VIBEOS_BUILD_POLICY_DIR").filter(|s| !s.is_empty()) {
        Some(p) => Ok(p.into()),
        None => main_worktree(repo),
    }
}
pub(crate) fn expand_user(path: &str, env: &Environment) -> Result<PathBuf> {
    if !path.starts_with('~') {
        return Ok(path.into());
    }
    let (user, tail) = path[1..].split_once('/').unwrap_or((&path[1..], ""));
    let home = if user.is_empty() {
        env.get("HOME").cloned()
    } else {
        None
    };
    let home = if let Some(home) = home {
        PathBuf::from(home)
    } else {
        use std::ffi::{CStr, CString};
        let user = CString::new(user).map_err(|_| Error::new("invalid home-directory username"))?;
        let mut buffer = vec![0u8; 16384];
        loop {
            let mut record: libc::passwd = unsafe { std::mem::zeroed() };
            let mut result = std::ptr::null_mut();
            let rc = unsafe {
                if user.as_bytes().is_empty() {
                    libc::getpwuid_r(
                        libc::getuid(),
                        &mut record,
                        buffer.as_mut_ptr().cast(),
                        buffer.len(),
                        &mut result,
                    )
                } else {
                    libc::getpwnam_r(
                        user.as_ptr(),
                        &mut record,
                        buffer.as_mut_ptr().cast(),
                        buffer.len(),
                        &mut result,
                    )
                }
            };
            if rc == libc::ERANGE {
                buffer.resize(
                    buffer
                        .len()
                        .checked_mul(2)
                        .ok_or("passwd buffer overflow")?,
                    0,
                );
                continue;
            }
            if rc != 0 || result.is_null() {
                return Err(Error::new(format!(
                    "cannot resolve home directory for {path:?}"
                )));
            }
            let bytes = unsafe { CStr::from_ptr(record.pw_dir) }.to_bytes();
            use std::os::unix::ffi::OsStrExt;
            break PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
        }
    };
    Ok(if tail.is_empty() {
        home
    } else {
        home.join(tail)
    })
}
pub fn fleet_root(repo: &Path, env: &Environment) -> Result<PathBuf> {
    if let Some(root) = env.get("VIBEOS_ROOT").filter(|s| !s.is_empty()) {
        return artifact_fs::resolve(&expand_user(root, env)?);
    }
    let path = artifact_fs::resolve(repo)?;
    let parts: Vec<_> = path.components().collect();
    let cut = parts
        .iter()
        .position(|c| c.as_os_str() == ".claude")
        .or_else(|| parts.iter().position(|c| c.as_os_str() == ".git"));
    let lane = if let Some(cut) = cut {
        parts[..cut].iter().collect::<PathBuf>()
    } else {
        path
    };
    Ok(lane.parent().unwrap_or(&lane).to_owned())
}
fn which(name: &str, env: &Environment) -> Result<Option<String>> {
    use std::os::unix::ffi::OsStrExt;
    let path = env
        .get("PATH")
        .cloned()
        .unwrap_or_else(|| "/bin:/usr/bin".into());
    for dir in std::env::split_paths(&path) {
        let candidate = if dir.as_os_str().is_empty() {
            PathBuf::from(".").join(name)
        } else {
            dir.join(name)
        };
        let name = std::ffi::CString::new(candidate.as_os_str().as_bytes())
            .map_err(|_| Error::new("cache executable path contains NUL"))?;
        if fs::metadata(&candidate).is_ok_and(|m| m.is_file())
            && unsafe { libc::access(name.as_ptr(), libc::X_OK) } == 0
        {
            return Ok(Some(candidate.to_string_lossy().into_owned()));
        }
    }
    Ok(None)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CacheEnv {
    pub root: PathBuf,
    pub ccache_dir: PathBuf,
    pub sccache_dir: PathBuf,
    pub ccache_bin: Option<String>,
    pub sccache_bin: Option<String>,
}
pub fn cache_make(repo: &Path, env: &Environment) -> Result<CacheEnv> {
    let root = fleet_root(repo, env)?;
    Ok(CacheEnv {
        ccache_dir: root.join("ccache"),
        sccache_dir: root.join("sccache"),
        root,
        ccache_bin: which("ccache", env)?,
        sccache_bin: which("sccache", env)?,
    })
}
/// The fleet-shared lint facts store (`vibeos-lint` `facts_store::dir`: the same rule).
pub fn lint_facts_dir(repo: &Path, env: &Environment) -> Result<PathBuf> {
    match env.get("VIBEOS_LINT_FACTS_DIR").filter(|s| !s.is_empty()) {
        Some(d) => Ok(PathBuf::from(d)),
        None => Ok(fleet_root(repo, env)?.join("lint-facts")),
    }
}
pub fn cache_environment(cache: &CacheEnv) -> Environment {
    let mut e = Environment::new();
    if cache.ccache_bin.is_some() {
        for (k, v) in [
            ("CCACHE_DIR", cache.ccache_dir.display().to_string()),
            ("CCACHE_BASEDIR", cache.root.display().to_string()),
            ("CCACHE_NOHASHDIR", "true".into()),
            ("CCACHE_SLOPPINESS", "time_macros".into()),
            ("CCACHE_MAXSIZE", "50G".into()),
            (
                "CCACHE_TEMPDIR",
                cache.ccache_dir.join("tmp").display().to_string(),
            ),
        ] {
            e.insert(k.into(), v);
        }
    }
    if let Some(bin) = &cache.sccache_bin {
        for (k, v) in [
            (
                "RUSTC_WRAPPER",
                if bin.is_empty() {
                    "sccache".into()
                } else {
                    bin.clone()
                },
            ),
            ("SCCACHE_DIR", cache.sccache_dir.display().to_string()),
            ("SCCACHE_CACHE_SIZE", "150G".into()),
            ("CARGO_INCREMENTAL", "0".into()),
        ] {
            e.insert(k.into(), v);
        }
    }
    e
}
pub fn ninja_jobs(policy: Option<&Value>, env: &Environment, cpus: usize) -> Result<Vec<String>> {
    if let Some(policy) = policy {
        return Ok(vec!["-j".into(), capacity(policy)?.ninja_jobs.to_string()]);
    }
    let reserve: i64 = env
        .get("VIBEOS_BUILD_CORE_RESERVE")
        .map(String::as_str)
        .unwrap_or("0")
        .trim()
        .parse()
        .map_err(|_| Error::new("VIBEOS_BUILD_CORE_RESERVE must be an integer"))?;
    Ok(if reserve <= 0 || cpus as u64 <= reserve as u64 {
        vec![]
    } else {
        vec!["-j".into(), (cpus - reserve as usize).to_string()]
    })
}
pub fn build_environment(
    policy: Option<&Value>,
    env: Option<Environment>,
    ambient: &Environment,
) -> Result<Option<Environment>> {
    let Some(p) = policy else {
        return Ok(env);
    };
    let mut result = env.unwrap_or_else(|| ambient.clone());
    result.insert(
        "CARGO_BUILD_JOBS".into(),
        capacity(p)?.cargo_jobs.to_string(),
    );
    Ok(Some(result))
}
pub fn host_environment(
    repo: &Path,
    mut env: Environment,
    canonical: Option<&Path>,
    run_dir: Option<&Path>,
    owner: u32,
    class: &str,
    policy: Option<&Value>,
) -> Result<Environment> {
    let runner = canonical
        .unwrap_or(repo)
        .join(".cache/host-jobs/host-jobs")
        .display()
        .to_string();
    let inner = env
        .get("RUSTC_WRAPPER")
        .or_else(|| env.get("CARGO_BUILD_RUSTC_WRAPPER"))
        .cloned()
        .unwrap_or_default();
    if !inner.is_empty() && inner != runner {
        env.insert("VIBEOS_INNER_RUSTC_WRAPPER".into(), inner);
    } else {
        env.remove("VIBEOS_INNER_RUSTC_WRAPPER");
    }
    for (k, v) in [
        ("VIBEOS_HOST_JOBS", runner.clone()),
        ("RUSTC_WRAPPER", runner.clone()),
        ("CARGO_BUILD_RUSTC_WRAPPER", runner),
        ("CARGO_BUILD_JOBS", "1".into()),
        ("VIBEOS_JOB_REPO", repo.display().to_string()),
        ("VIBEOS_JOB_OWNER_PID", owner.to_string()),
        (
            "VIBEOS_JOB_RUN",
            run_dir.map(|p| p.display().to_string()).unwrap_or_default(),
        ),
        ("VIBEOS_JOB_CLASS", class.into()),
    ] {
        env.insert(k.into(), v);
    }
    policy_environment(&mut env, policy)?;
    Ok(env)
}
fn policy_environment(env: &mut Environment, policy: Option<&Value>) -> Result<()> {
    if let Some(p) = policy {
        let c = capacity(p)?;
        env.insert("VIBEOS_HOST_JOB_SLOTS".into(), c.slots().to_string());
        env.insert("VIBEOS_HOST_CPU_LEASES".into(), c.leases.to_string());
    }
    Ok(())
}
pub fn host_jobs_status(repo: &Path) -> Result<Value> {
    host_jobs_status_at(repo, &std::env::vars().collect(), &policy_dir(repo)?)
}
pub fn host_jobs_status_at(repo: &Path, ambient: &Environment, root: &Path) -> Result<Value> {
    let runner = repo.join(".cache/host-jobs/host-jobs");
    if !runner.exists() {
        return Ok(json!({"available":false}));
    }
    let mut env = ambient.clone();
    policy_environment(&mut env, read(root)?.as_ref())?;
    let result = crate::artifact_executor::supervised_output(
        Command::new(runner).arg("--status").env_clear().envs(env),
        Some(std::time::Duration::from_secs(30)),
    )?;
    if result.code != 0 {
        return Err(Error::new(format!(
            "host-jobs status failed: {}",
            result.stderr
        )));
    }
    Ok(serde_json::from_str(&result.stdout)?)
}
/// The sccache servers of THIS worktree that hold a CPU slot with no ticket, as (pid, port).
/// `env_of` reads a process's environment; `connected` says a client is talking to the port.
///
/// Empty while any job of the worktree is queued or running: builds of two arches share one
/// server, and the second to start must not stop it under the first.
fn leaked_servers(
    status: &Value,
    repo: &str,
    env_of: impl Fn(u32) -> Environment,
    connected: impl Fn(u16) -> bool,
) -> Vec<(u32, u16)> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    if list(&status["jobs"]).iter().any(|j| j["repo"] == repo) {
        return Vec::new();
    }
    let mut found = Vec::new();
    for slot in list(&status["foreign_slots"]) {
        for holder in list(&slot["holders"]) {
            let Some(pid) = holder["pid"].as_u64().and_then(|p| u32::try_from(p).ok()) else {
                continue;
            };
            if holder["comm"] != "sccache" {
                continue;
            }
            let env = env_of(pid);
            let port = env
                .get("SCCACHE_SERVER_PORT")
                .and_then(|p| p.parse::<u16>().ok());
            if let Some(port) = port {
                if env.get("VIBEOS_JOB_REPO").is_some_and(|r| r == repo) && !connected(port) {
                    found.push((pid, port));
                }
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}
fn process_environment(pid: u32) -> Environment {
    let bytes = fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
    String::from_utf8_lossy(&bytes)
        .split('\0')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}
/// Whether /proc/net/tcp text shows an ESTABLISHED (01) connection on local `port`.
fn established(tcp: &str, port: u16) -> bool {
    let local = format!(":{port:04X}");
    tcp.lines().skip(1).any(|line| {
        let mut fields = line.split_whitespace().skip(1);
        fields.next().is_some_and(|a| a.ends_with(&local)) && fields.nth(1) == Some("01")
    })
}
/// Stop this worktree's own idle sccache server if it holds a CPU slot; one line per server.
///
/// Until 2026-12-19 a server first started inside a job inherited the job's slot lock and kept
/// it for life. Merging the fix does not free a slot such a server already holds: only its exit
/// does, and it never idles out while the lane keeps building. So a build that is about to
/// start stops it; the next compile starts a clean one. The cache itself is on disk.
pub fn release_leaked_sccache(repo: &Path) -> Result<Vec<String>> {
    let status = host_jobs_status(repo)?;
    let connected = |port| {
        ["/proc/net/tcp", "/proc/net/tcp6"]
            .iter()
            .any(|f| established(&fs::read_to_string(f).unwrap_or_default(), port))
    };
    let repo = repo.display().to_string();
    leaked_servers(&status, &repo, process_environment, connected)
        .into_iter()
        .map(|(pid, port)| {
            let result = crate::artifact_executor::supervised_output(
                Command::new("sccache")
                    .arg("--stop-server")
                    .env_remove("SCCACHE_SERVER_UDS")
                    .env("SCCACHE_SERVER_PORT", port.to_string()),
                Some(std::time::Duration::from_secs(30)),
            )?;
            Ok(if result.code == 0 {
                format!("stopped this worktree's idle sccache server (pid {pid}, port {port}): it held a CPU slot")
            } else {
                format!(
                    "WARNING: this worktree's sccache server (pid {pid}, port {port}) holds a CPU slot and did not stop: {}",
                    result.stderr.trim()
                )
            })
        })
        .collect()
}
/// How many edges a ninja run executed, from its progress lines. `[0/n]` is the
/// CONFIGURE_DEPENDS glob re-check pseudo-edge, not work, and "no work to do" is
/// authoritative over anything printed above it: an always->=1 count would hide the
/// double-rebuilt cohab cell this number exists to expose.
pub fn ninja_work(text: &str) -> Result<usize> {
    Ok(if text.contains("ninja: no work to do.") {
        0
    } else {
        regex::Regex::new(r"(?m)^\[([1-9]\d*)/\d+\]")?
            .find_iter(text)
            .count()
    })
}
/// What a `ninja -n -d explain` over a just-built tree says it would still do: the planned
/// edges' descriptions and ninja's reasons. Both empty means the build converged. The glob
/// re-check (`[0/n] Re-checking globbed directories`, and its `VerifyGlobs.cmake_force` /
/// `cmake.verify_globs` explain lines) runs on every invocation by design and is not work.
/// The dry run reads a manifest with no regenerate edge (`without_regen_edge`), so a planned
/// "Re-running CMake" cannot appear; if it ever does, it is counted as work like any edge.
pub fn dry_run_work(stdout: &str, stderr: &str) -> (Vec<String>, Vec<String>) {
    let edge = regex::Regex::new(r"^\[([1-9]\d*)/\d+\] (.*)$").unwrap();
    let text = format!("{stdout}\n{stderr}");
    if text.contains("ninja: no work to do.") {
        return (vec![], vec![]);
    }
    let mut edges = Vec::new();
    let mut reasons = Vec::new();
    for line in text.lines() {
        if let Some(c) = edge.captures(line) {
            edges.push(c[2].trim().to_owned());
        } else if let Some(why) = line.strip_prefix("ninja explain: ") {
            if !(why.contains("VerifyGlobs.cmake_force") || why.contains("cmake.verify_globs")) {
                reasons.push(why.trim().to_owned());
            }
        }
    }
    if edges.is_empty() {
        reasons.clear();
    }
    (edges, reasons)
}
/// Whether a non-empty dry-run plan is only CMake utility targets (add_custom_target: x86's
/// livecd packaging), which run on every invocation BY DESIGN: their output is a symbolic
/// `<dir>/CMakeFiles/<target>` stamp that never exists. The same edges `ninja_log_edges`
/// already excludes from the reaffirm's relink count. True when every root reason is such
/// a stamp missing and the rest are "is dirty" cascades. Any other root (an input newer
/// than its output, a changed command line, a real output missing) is a target that is
/// never up to date, and stays a failure.
///
/// Every DIRTY node must be one of those stamps or the stamp's own phony alias
/// (`boot/livecd` for `boot/CMakeFiles/livecd`). A real output that is dirty only because
/// it hangs off an always-run stamp (a `services.exe` relinked every build) is drift, even
/// though its only root is a stamp, so it fails.
pub fn utility_only(reasons: &[String]) -> bool {
    let missing = regex::Regex::new(r"^output ((?:\S*/)?)CMakeFiles/([^/\s]+) doesn't exist$").unwrap();
    let mut stamps = std::collections::BTreeSet::new();
    let mut aliases = std::collections::BTreeSet::new();
    for r in reasons.iter().filter(|r| !r.ends_with(" is dirty")) {
        let Some(c) = missing.captures(r) else {
            return false;
        };
        stamps.insert(format!("{}CMakeFiles/{}", &c[1], &c[2]));
        aliases.insert(format!("{}{}", &c[1], &c[2]));
    }
    !stamps.is_empty()
        && reasons.iter().filter_map(|r| r.strip_suffix(" is dirty")).all(|node| {
            stamps.contains(node) || aliases.contains(node)
        })
}
/// `build.ninja` minus its `build build.ninja: RERUN_CMAKE ...` edge (the line and its
/// indented bindings), so `ninja -f <copy> -n` plans the targets instead of stopping at a
/// manifest rebuild it can never rule out. None when there is no such edge.
pub fn without_regen_edge(manifest: &str) -> Option<String> {
    let mut out = String::with_capacity(manifest.len());
    let (mut found, mut skipping) = (false, false);
    for line in manifest.split_inclusive('\n') {
        // The output exactly: `build build.ninja.d: phony` is another edge.
        if line.starts_with("build build.ninja:") || line.starts_with("build build.ninja |") {
            found = true;
            skipping = true;
            continue;
        }
        if skipping && line.starts_with(' ') {
            continue;
        }
        skipping = false;
        out.push_str(line);
    }
    found.then_some(out)
}
/// After a REAL `ninja -d explain build.ninja` on a just-built tree: ninja's reasons if it
/// re-ran CMake (a configure input that is never up to date), else None.
pub fn regen_reasons(stdout: &str, stderr: &str) -> Option<Vec<String>> {
    let text = format!("{stdout}\n{stderr}");
    if !text.contains("Re-running CMake") {
        return None;
    }
    Some(
        text.lines()
            .filter_map(|l| l.strip_prefix("ninja explain: "))
            .filter(|why| !why.contains("VerifyGlobs.cmake_force"))
            .map(|why| why.trim().to_owned())
            .collect(),
    )
}
/// How many edges a ninja run actually rewrote: `.ninja_log` entries whose output exists
/// under `build`, is not cmake's glob-check stamp, and was written at or after `since_ns`
/// (the log's third field is the output's mtime in ns since the epoch), one per edge
/// `(start, end, command hash)`.
///
/// Not ninja's [n/m] progress lines (`ninja_work`): those also count output-less utility
/// edges that run on EVERY invocation by design (x86 livecd packaging, arm64's rshell), so
/// a warm re-affirm on an idle tree read "relinked 1"/"relinked 2" forever. And not "the
/// lines appended since": a cmake re-run makes ninja recompact the log, rewriting it, so a
/// byte offset from before lands mid-file (it counted 4874 for a 36-edge re-affirm). An
/// output's mtime survives recompaction, and a restat'd output the edge left unchanged is
/// correctly not a relink.
pub fn ninja_log_edges(log: &str, build: &Path, since_ns: u128) -> usize {
    let marker = format!(
        "/{}/",
        build.file_name().unwrap_or_default().to_string_lossy()
    );
    let mut edges = std::collections::BTreeSet::new();
    for line in log.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if line.starts_with('#') || f.len() != 5 {
            continue;
        }
        if f[2].parse::<u128>().map_or(true, |mtime| mtime < since_ns) {
            continue;
        }
        let out = f[3];
        // `/tmp/vibeos/build-amd64/x` (canonical mount) -> `x`; relative paths as they are.
        let rel = match out.find(&marker) {
            Some(i) if out.starts_with('/') => &out[i + marker.len()..],
            _ => out,
        };
        if rel != "CMakeFiles/cmake.verify_globs" && build.join(rel).is_file() {
            edges.insert((f[0], f[1], f[4]));
        }
    }
    edges.len()
}
/// The `-D` options that move the cached Rust storage shard counts to the requested
/// ones; a null request leaves the cached value alone.
pub fn storage_options(build: &Path, shards: &Value, body_shards: &Value) -> Result<Vec<String>> {
    let mut result = Vec::new();
    for (key, number) in [
        ("VIBEOS_RUST_STORAGE_SHARDS", shards),
        ("VIBEOS_RUST_BODY_SHARDS", body_shards),
    ] {
        if number.is_null() {
            continue;
        }
        let value = number
            .as_i64()
            .ok_or("storage shards must be integers")?
            .to_string();
        if cmake_value(build, key) != value {
            result.push(format!("-D{key}={value}"));
        }
    }
    Ok(result)
}
pub fn cmake_value(build: &Path, key: &str) -> String {
    let Ok(bytes) = fs::read(build.join("CMakeCache.txt")) else {
        return String::new();
    };
    for line in String::from_utf8_lossy(&bytes).lines() {
        if line.starts_with(&format!("{key}:")) {
            return line
                .split_once('=')
                .map(|(_, v)| v.trim().to_owned())
                .unwrap_or_default();
        }
    }
    String::new()
}
pub fn source_date_epoch(repo: &Path) -> Result<Option<String>> {
    let mut cmd = Command::new("git");
    cmd.args(["log", "-1", "--format=%ct"]).current_dir(repo);
    let result = match crate::artifact_executor::supervised_output(
        &mut cmd,
        Some(std::time::Duration::from_secs(30)),
    ) {
        Ok(result) => result,
        Err(error)
            if matches!(
                error.kind.as_deref(),
                Some("KeyboardInterrupt" | "InterruptedError")
            ) =>
        {
            return Err(error)
        }
        Err(_) => return Ok(None),
    };
    let text = result.stdout.trim();
    Ok(
        if result.code == 0 && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
            Some(text.into())
        } else {
            None
        },
    )
}
fn sccache(text: &str) -> Value {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return json!({});
    };
    let stats = v.get("stats").unwrap_or(&v);
    if !stats.is_object() {
        return json!({});
    }
    fn total(v: &Value) -> i128 {
        let v = v.get("counts").unwrap_or(v);
        if let Some(m) = v.as_object() {
            return m
                .values()
                .filter_map(|v| {
                    v.as_number()
                        .and_then(|n| n.to_string().parse::<i128>().ok())
                })
                .sum();
        }
        v.as_number()
            .and_then(|n| n.to_string().parse().ok())
            .unwrap_or(0)
    }
    let hits = total(&stats["cache_hits"]);
    let misses = total(&stats["cache_misses"]);
    let denom = hits + misses;
    json!({"requests":total(&stats["compile_requests"]),"hits":hits,"misses":misses,"hit_rate":if denom==0 {0.0} else {hits as f64/denom as f64},
        "non_cacheable":total(&stats["requests_not_cacheable"]),"non_cacheable_reasons":stats.get("not_cached").cloned().unwrap_or_else(||json!({})),"cache_errors":total(&stats["cache_errors"]),"compilations":total(&stats["compilations"])})
}
fn ccache(text: &str) -> Value {
    let mut counts = BTreeMap::new();
    for line in text.lines() {
        let p: Vec<_> = line.split('\t').collect();
        if p.len() == 2 {
            if let Ok(n) = p[1].trim().parse::<u64>() {
                counts.insert(p[0].trim(), n as u128);
            }
        }
    }
    let hits = counts.get("direct_cache_hit").copied().unwrap_or(0)
        + counts.get("preprocessed_cache_hit").copied().unwrap_or(0);
    let misses = counts.get("cache_miss").copied().unwrap_or(0);
    json!({"hits":hits,"misses":misses,"hit_rate":if hits+misses==0 {0.0} else {hits as f64/(hits+misses) as f64}})
}
pub fn dispatch(request: &Value) -> Result<Value> {
    let a = &request["kwargs"];
    let path = |k: &str| -> Result<PathBuf> {
        Ok(serde_json::from_value(
            a.get(k)
                .cloned()
                .ok_or_else(|| Error::new(format!("missing {k}")))?,
        )?)
    };
    let env = || -> Result<Environment> { Ok(serde_json::from_value(a["environment"].clone())?) };
    match request["op"].as_str().ok_or("missing policy operation")? {
        "build_policy_constants" => Ok(
            json!({"version":capacity::VERSION,"trial":value(Capacity::trial(false)),"ccache_maxsize":"50G","sccache_maxsize":"150G"}),
        ),
        "build_policy_read" => Ok(read(&path("root")?)?.unwrap_or(Value::Null)),
        "build_policy_main_worktree" => Ok(json!(main_worktree(&path("repo")?)?)),
        "build_policy_cache_root" => Ok(json!(fleet_root(&path("repo")?, &env()?)?)),
        "build_policy_cache_make" => {
            Ok(serde_json::to_value(cache_make(&path("repo")?, &env()?)?)?)
        }
        "build_policy_cache_env" => Ok(json!(cache_environment(&serde_json::from_value(
            a["cache"].clone()
        )?))),
        "build_policy_cache_enabled" => {
            let enabled = if let Some(flag) = a["flag"].as_bool() {
                flag
            } else {
                !["0", "false", "no", "off"].contains(
                    &env()?
                        .get("VIBEOS_BUILD_CACHE")
                        .cloned()
                        .unwrap_or_default()
                        .to_lowercase()
                        .as_str(),
                )
            };
            Ok(json!(enabled))
        }
        "build_policy_sccache_stats" => {
            Ok(sccache(a["text"].as_str().ok_or("missing stats text")?))
        }
        "build_policy_ccache_stats" => Ok(ccache(a["text"].as_str().ok_or("missing stats text")?)),
        "build_policy_ninja_jobs" => Ok(json!(ninja_jobs(
            a.get("policy").filter(|v| !v.is_null()),
            &env()?,
            a["cpus"].as_u64().ok_or("missing CPU count")? as usize
        )?)),
        "build_policy_build_env" => Ok(json!(build_environment(
            a.get("policy").filter(|v| !v.is_null()),
            serde_json::from_value(a["env"].clone())?,
            &env()?
        )?)),
        "build_policy_host_env" => Ok(json!(host_environment(
            &path("repo")?,
            env()?,
            serde_json::from_value::<Option<PathBuf>>(a["canonical"].clone())?.as_deref(),
            serde_json::from_value::<Option<PathBuf>>(a["run_dir"].clone())?.as_deref(),
            a["owner"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or("invalid owner PID")?,
            a["class"].as_str().ok_or("missing job class")?,
            a.get("policy").filter(|v| !v.is_null())
        )?)),
        "build_policy_host_status" => host_jobs_status_at(&path("repo")?, &env()?, &path("root")?),
        "build_policy_ensure_host_jobs" => Ok(json!(crate::cargo_orchestrate::ensure_host_jobs(
            &path("repo")?
        )?)),
        "build_policy_cmake_value" => Ok(json!(cmake_value(
            &path("build")?,
            a["key"].as_str().ok_or("missing CMake key")?
        ))),
        "build_policy_source_date_epoch" => Ok(json!(source_date_epoch(&path("repo")?)?)),
        "build_policy_ninja_work" => Ok(json!(ninja_work(
            a["text"].as_str().ok_or("missing Ninja output")?
        )?)),
        "build_policy_admission" => {
            let c = capacity(&a["policy"])?;
            if a["has_override"] == true && a["leases_override"].as_u64() != Some(c.leases as u64) {
                return Err(refused(
                    "per-client lease override conflicts with host policy",
                ));
            }
            let mut result = json!({"leases": c.leases});
            if a["build_share"] == true {
                result["n"] = json!(c.build_leases());
            }
            Ok(result)
        }
        "build_policy_storage_options" => Ok(json!(storage_options(
            &path("build")?,
            &a["shards"],
            &a["body_shards"]
        )?)),
        "build_policy_trial" => {
            let c = Capacity::trial(a["rollback"].as_bool().unwrap_or(false));
            if c.slots() > a["cpus"].as_u64().ok_or("missing CPU count")? as usize {
                return Err(Error::new("trial job budget exceeds visible CPU count"));
            }
            Ok(value(c))
        }
        _ => Err(Error::new("unknown build policy operation")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_this_worktrees_idle_slot_holding_sccache_is_stopped() {
        let holder = |slot: u32, pid: u32, comm: &str| json!({"slot": slot, "holders": [{"pid": pid, "comm": comm}]});
        let foreign = json!([
            holder(0, 10, "sccache"),
            holder(1, 10, "sccache"),
            holder(2, 11, "sccache"),
            holder(3, 12, "rustc"),
            holder(4, 13, "sccache"),
        ]);
        let env_of = |pid: u32| -> Environment {
            let (repo, port) = match pid {
                10 => ("/w/mine", "7076"),
                11 => ("/w/mine-too", "4693"),
                12 => ("/w/mine", "7077"),
                _ => ("/w/mine", "7078"),
            };
            [("VIBEOS_JOB_REPO", repo), ("SCCACHE_SERVER_PORT", port)]
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .into()
        };
        let busy = |port: u16| port == 7078;
        let other = json!({"repo": "/w/mine-too", "state": "active"});
        let status = json!({"jobs": [other], "foreign_slots": foreign});
        assert_eq!(
            leaked_servers(&status, "/w/mine", env_of, busy),
            [(10, 7076)]
        );
        // Another build of this worktree is running: its compiles use that server.
        let mine = json!({"repo": "/w/mine", "state": "waiting"});
        let status = json!({"jobs": [mine], "foreign_slots": foreign});
        assert!(leaked_servers(&status, "/w/mine", env_of, busy).is_empty());
        // A broker from before `foreign_slots`.
        assert!(leaked_servers(&json!({"jobs": []}), "/w/mine", env_of, busy).is_empty());
    }
    #[test]
    fn an_established_connection_is_told_from_a_listener() {
        let tcp = "  sl  local_address rem_address   st tx_queue\n   \
            0: 0100007F:1BA4 00000000:0000 0A 0\n   \
            1: 0100007F:1BA5 0100007F:C350 01 0\n   \
            2: 0100007F:C351 0100007F:1BA4 01 0\n";
        assert!(!established(tcp, 7076));
        assert!(established(tcp, 7077));
    }
    #[test]
    fn frozen_python_policy_cache_and_wrapper_plans() {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/fixtures/build-policy-python.json"))
                .unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            assert_eq!(dispatch(row).unwrap(), row["expected"], "{}", row);
        }
    }
    #[test]
    fn policy_refusals_and_disposable_filesystem_boundaries() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert_eq!(read(root).unwrap(), None);
        for invalid in [
            json!({}),
            json!([1, 6, 3, 6, 1]),
            json!({"version":1,"leases":6,"max_builds":3,"ninja_jobs":6,"cargo_jobs":true}),
            json!({"version":1,"leases":6,"max_builds":3,"ninja_jobs":6,"cargo_jobs":1,"extra":1}),
        ] {
            fs::write(root.join("build-policy.json"), invalid.to_string()).unwrap();
            assert_eq!(read(root).unwrap_err().kind.as_deref(), Some("PolicyError"));
        }
        fs::write(
            root.join("build-policy.json"),
            value(Capacity::trial(false)).to_string(),
        )
        .unwrap();
        assert_eq!(read(root).unwrap().unwrap(), value(Capacity::trial(false)));
        let req = json!({"op":"build_policy_admission","kwargs":{"policy":value(Capacity::trial(false)),"has_override":true,"leases_override":4,"build_share":true}});
        assert!(dispatch(&req)
            .unwrap_err()
            .message
            .contains("override conflicts"));
        fs::write(
            root.join("CMakeCache.txt"),
            "VIBEOS_RUST_STORAGE_SHARDS:STRING=4\nVIBEOS_RUST_BODY_SHARDS:STRING=2\n",
        )
        .unwrap();
        let req = json!({"op":"build_policy_storage_options","kwargs":{"build":root,"shards":4,"body_shards":2}});
        assert_eq!(dispatch(&req).unwrap(), json!([]));
        // Repeating the cached settings must not reconfigure; null leaves a key alone.
        let opts = |a: Value, b: Value| storage_options(root, &a, &b).unwrap();
        assert_eq!(opts(json!(4), json!(2)), Vec::<String>::new());
        assert_eq!(opts(Value::Null, Value::Null), Vec::<String>::new());
        assert_eq!(opts(json!(4), json!(0)), ["-DVIBEOS_RUST_BODY_SHARDS=0"]);
        assert_eq!(
            opts(json!(0), Value::Null),
            ["-DVIBEOS_RUST_STORAGE_SHARDS=0"]
        );
        fs::remove_file(root.join("build-policy.json")).unwrap();
        std::os::unix::fs::symlink(root.join("missing"), root.join("build-policy.json")).unwrap();
        assert_eq!(read(root).unwrap_err().kind.as_deref(), Some("PolicyError"));
    }
    #[test]
    fn a_dry_run_counts_planned_edges_and_keeps_ninjas_reasons() {
        let glob = "[0/2] Re-checking globbed directories...\nninja: no work to do.\n";
        let why = "ninja explain: output /tmp/vibeos/build-amd64/CMakeFiles/VerifyGlobs.cmake_force of phony edge with no inputs doesn't exist\n";
        assert_eq!(dry_run_work(glob, why), (vec![], vec![]));
        // The 2026-12-05 widl depfile: every RPC stub planned again on an unchanged tree.
        let out = "[0/2] Re-checking globbed directories...\n[1/2] Generating browser_s.c, browser_s.h\n[2/2] Linking C shared library base/services/browser/browser.dll\n";
        let err = format!("{why}ninja explain: expected depfile 'base/services/browser/browser_s.c.d' to mention 'base/services/browser/browser_s.c', got '/tmp/vibeos/build-amd64/base/services/browser/browser_s.c'\n");
        let (edges, reasons) = dry_run_work(out, &err);
        assert_eq!(
            edges,
            [
                "Generating browser_s.c, browser_s.h",
                "Linking C shared library base/services/browser/browser.dll"
            ]
        );
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].starts_with("expected depfile"));
        // The dry run reads a manifest without the regenerate edge, so one planned there is
        // real work, never the `-n` artefact it used to be filtered as.
        let (edges, _) = dry_run_work(
            "[0/2] Re-checking globbed directories...\n[1/2] Re-running CMake...\n",
            why,
        );
        assert_eq!(edges, ["Re-running CMake..."]);
    }
    #[test]
    fn the_dry_run_manifest_drops_only_the_regenerate_edge() {
        let m = "include CMakeFiles/rules.ninja\n\nbuild a.obj: CXX a.cpp\n  FLAGS = -O2\n\n\
                 build build.ninja: RERUN_CMAKE /tmp/vibeos/build-amd64/CMakeFiles/cmake.verify_globs | x\n  \
                 pool = console\n\n\n# A missing CMake input file is not an error.\n\n\
                 build x: phony\nbuild build.ninja.d: phony\n";
        let out = without_regen_edge(m).unwrap();
        assert!(!out.contains("RERUN_CMAKE") && !out.contains("pool = console"), "{out}");
        assert!(out.contains("build a.obj: CXX a.cpp\n  FLAGS = -O2\n"));
        assert!(out.contains("# A missing CMake input file is not an error.\n"));
        assert!(out.contains("build x: phony\nbuild build.ninja.d: phony\n"), "{out}");
        assert_eq!(without_regen_edge("build a.obj: CXX a.cpp\n"), None);
    }
    #[test]
    fn only_symbolic_utility_stamps_count_as_by_design() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // i386, 2026-12-10: the whole plan after a converged build.
        assert!(utility_only(&r(&[
            "output boot/CMakeFiles/livecd doesn't exist",
            "boot/CMakeFiles/livecd is dirty",
            "boot/livecd is dirty",
        ])));
        // A real never-up-to-date cause beside it still fails.
        assert!(!utility_only(&r(&[
            "output boot/CMakeFiles/livecd doesn't exist",
            "output dll/x.dll older than most recent input dll/x.def (1 vs 2)",
        ])));
        assert!(!utility_only(&r(&["output dll/x.dll doesn't exist"])), "a real output");
        assert!(!utility_only(&r(&["output dll/CMakeFiles/x.dir/a.obj doesn't exist"])), "an object, not a stamp");
        assert!(!utility_only(&r(&["boot/livecd is dirty"])), "no root at all is not evidence");
        // ctail i386, 2026-12-10: a real binary dirty off a stamp is drift, not design.
        assert!(!utility_only(&r(&[
            "output base/system/services/CMakeFiles/services doesn't exist",
            "base/system/services/CMakeFiles/services is dirty",
            "base/system/services/services is dirty",
            "base/system/services/services.exe is dirty",
        ])), "a relinked .exe");
        assert!(!utility_only(&[]));
    }
    #[test]
    fn a_real_regen_pass_reports_why_cmake_reran() {
        let quiet = "[0/2] Re-checking globbed directories...\n";
        let force = "ninja explain: output /tmp/vibeos/build-amd64/CMakeFiles/VerifyGlobs.cmake_force of phony edge with no inputs doesn't exist\n";
        assert_eq!(regen_reasons(quiet, force), None);
        // 2026-12-06: wow64cpu's configure deps on build-i386 directories.
        let why = format!("{force}ninja explain: output build.ninja older than most recent input /tmp/vibeos/build-i386/base/applications/regedit (1 vs 2)\n");
        let reasons = regen_reasons("[1/2] Re-running CMake...\n", &why).unwrap();
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].contains("build-i386/base/applications/regedit"));
    }
    #[test]
    fn ninja_log_edges_counts_only_files_rewritten_since_the_stage() {
        let t = tempfile::tempdir().unwrap();
        let build = t.path().join("build-amd64");
        fs::create_dir_all(build.join("CMakeFiles")).unwrap();
        fs::create_dir_all(build.join("dll")).unwrap();
        fs::write(build.join("CMakeFiles/cmake.verify_globs"), "").unwrap();
        fs::write(build.join("dll/x.dll"), "").unwrap();
        fs::write(build.join("dll/old.dll"), "").unwrap();
        let since = 1_000;
        // The idle re-affirm of 2026-12-08: the glob check, then livecd's utility edge
        // (logged relative and canonical, mtime 0, output never exists).
        let idle = "1\t2\t5000\t/tmp/vibeos/build-amd64/CMakeFiles/cmake.verify_globs\th1\n\
                    3\t9\t0\tboot/CMakeFiles/livecd\th2\n\
                    3\t9\t0\t/tmp/vibeos/build-amd64/boot/CMakeFiles/livecd\th2\n";
        assert_eq!(ninja_log_edges(idle, &build, since), 0);
        // A relink (two outputs, one edge), an output last written before the stage, and
        // the same lines again as a recompacted log re-emits them: still one edge.
        let relink = format!(
            "# ninja log v5\n7\t8\t900\tdll/old.dll\th4\n{idle}\
             4\t8\t2000\t/tmp/vibeos/build-amd64/dll/x.dll\th3\n4\t8\t2000\tdll/x.pdb\th3\n"
        );
        assert_eq!(ninja_log_edges(&relink, &build, since), 1);
        assert_eq!(ninja_log_edges(&format!("{relink}{relink}"), &build, since), 1);
    }
    #[test]
    fn ninja_work_counts_executed_edges_only() {
        // "relinked N" is the signal: a re-affirm that relinks every build is a wiring bug.
        assert_eq!(ninja_work("ninja: no work to do.\n").unwrap(), 0);
        let three = "[1/3] Building kernel-rust\n[2/3] Linking ntoskrnl.exe\n[3/3] done\n";
        assert_eq!(ninja_work(three).unwrap(), 3);
        // only at line start: a diagnostic quoting a progress line must not count
        assert_eq!(ninja_work("note: see [1/3] in the log\n").unwrap(), 0);
        // VERBATIM no-op re-affirm: [0/n] is the glob re-check pseudo-edge
        let glob = "[0/2] Re-checking globbed directories...\nninja: no work to do.\n";
        assert_eq!(ninja_work(glob).unwrap(), 0);
        // "no work to do" is authoritative over earlier progress lines
        assert_eq!(
            ninja_work("[1/2] Building x\nninja: no work to do.\n").unwrap(),
            0
        );
        let real = "[0/2] Re-checking globbed directories...\n[1/1] Linking ntoskrnl.exe\n";
        assert_eq!(ninja_work(real).unwrap(), 1);
    }
}
