//! Shared CLI artifact/reporting mechanisms. Compatibility callers exchange DTOs;
//! all filesystem publication and status/rendering decisions are native.
use crate::{Error, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
fn text<'a>(v: &'a Value, key: &str, default: &'a str) -> &'a str {
    v[key].as_str().unwrap_or(default)
}
fn mono() -> f64 {
    let mut t: libc::timespec = unsafe { std::mem::zeroed() };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
}
fn epoch() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
fn path(v: &Value, key: &str) -> Result<PathBuf> {
    v[key]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| format!("missing CLI {key} path").into())
}
fn pretty(path: &Path, value: &Value) -> Result<()> {
    let parent = path.parent().ok_or("summary has no directory")?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    file.write_all(b"\n")?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| Error::new(e.to_string()))?;
    Ok(())
}
fn locked_append(path: &Path, bytes: &[u8]) -> Result<()> {
    let shared = matches!(
        path.file_name().and_then(|s| s.to_str()),
        Some("full.log" | "commands.jsonl")
    );
    let guard = if shared {
        Some(
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(path.parent().unwrap().join("report.lock"))?,
        )
    } else {
        None
    };
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    let fd = guard.as_ref().map_or(file.as_raw_fd(), |f| f.as_raw_fd());
    if unsafe { libc::flock(fd, libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    file.write_all(bytes)?;
    file.flush()?;
    Ok(())
}

fn stamp(ts: i64) -> Result<String> {
    let t = ts as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return Err("cannot format run timestamp".into());
    }
    let mut out = [0u8; 64];
    let n = unsafe {
        libc::strftime(
            out.as_mut_ptr().cast(),
            out.len(),
            c"%Y%m%d-%H%M%S".as_ptr(),
            &tm,
        )
    };
    Ok(String::from_utf8_lossy(&out[..n]).into_owned())
}
/// Field 22 of `/proc/<pid>/stat`: the process's start time in clock ticks since boot. With
/// the pid it names one process for good, so a recycled pid cannot pass for the owner.
fn pid_start_ticks(pid: u32) -> Option<u64> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()
}

/// The provisional summary.json a run writes before any work, so a killed run never reads
/// as a pass. It must not read as a DEAD run either while the owner is working: a live run
/// that said RUN_INTERRUPTED was relayed between sessions as killed (2026-12-04). So it
/// says RUNNING, names the owner, and tells the reader how to tell the two apart; only
/// finalize() writes a verdict. Tools key on `incomplete`, never on these words.
///
/// With `repo`, it also records the commit and tree state the run STARTED from: HEAD can
/// move under a long run, and finalize() compares against these.
pub fn marker(
    dir: &Path,
    command: &str,
    arch: &str,
    owner: u32,
    repo: Option<&Path>,
) -> Result<()> {
    let note = format!(
        "PROVISIONAL: written when the run started; finalize() replaces it with the verdict. \
         RUNNING is true only while pid {owner} (start ticks pid_start_ticks, /proc/<pid>/stat \
         field 22) is alive. If that process is gone, the run was killed: read it as \
         INCOMPLETE / RUN_INTERRUPTED, with no verdict."
    );
    let mut value = json!({"run_id":dir.file_name().unwrap().to_string_lossy(),"command":command,"arch":arch,"verdict":"RUNNING","classification":"","incomplete":true,"pid":owner,"pid_start_ticks":pid_start_ticks(owner),"started_epoch":epoch(),"note":note});
    if let Some(repo) = repo {
        value["worktree"] = json!(canonical(repo));
        value.as_object_mut().unwrap().extend(tree_state(repo));
    }
    pretty(&dir.join("summary.json"), &value)
}
fn canonical(repo: &Path) -> PathBuf {
    repo.canonicalize().unwrap_or_else(|_| repo.to_owned())
}
/// What this run's processes waited for the artifact store's one lock (`artifact_store::GcLock`):
/// how often, together and at most. None if the run never asked for it, or never had to wait.
fn store_lock_waits(dir: &Path) -> Option<Value> {
    let text = fs::read_to_string(dir.join(crate::artifact_store::WAITS)).ok()?;
    let ms: Vec<u64> = text.lines().filter_map(|l| l.parse().ok()).collect();
    let longest = *ms.iter().max()?;
    Some(json!({"waits":ms.len(),"total_ms":ms.iter().sum::<u64>(),"longest_ms":longest}))
}
/// How many uncommitted paths a summary names; the rest are only counted.
const DIRTY_PATHS: usize = 20;
/// `commit` (full HEAD SHA), `dirty` (anything uncommitted, untracked files included) and,
/// when dirty, which paths. Both null when git cannot say. One git call, so the commit and
/// the state belong together; no optional locks, so it never disturbs another git command.
fn tree_state(repo: &Path) -> serde_json::Map<String, Value> {
    let status = git(
        repo,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "--branch",
        ],
    );
    let Some(status) = status else {
        return json!({"commit":null,"dirty":null})
            .as_object()
            .unwrap()
            .clone();
    };
    let commit = status
        .lines()
        .find_map(|l| l.strip_prefix("# branch.oid "))
        .filter(|oid| *oid != "(initial)");
    let paths: Vec<&str> = status
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let fields = match l.as_bytes().first()? {
                b'1' => 9,
                b'2' => 10,
                b'u' => 11,
                _ => 2,
            };
            l.splitn(fields, ' ').last()?.split('\t').next()
        })
        .collect();
    let mut out = json!({"commit":commit,"dirty":!paths.is_empty()});
    if !paths.is_empty() {
        out["dirty_paths"] = json!(&paths[..paths.len().min(DIRTY_PATHS)]);
        out["dirty_count"] = json!(paths.len());
    }
    out.as_object().unwrap().clone()
}
/// The `worktree`, `commit` and `dirty` fields of a finished run in `dir`: the state it
/// started from (its marker), plus `commit_end` / `dirty_end` when that changed meanwhile.
/// A marker from another worktree, or none, does not speak for `repo`: then the state now.
pub fn tree_fields(dir: &Path, repo: Option<&Path>) -> serde_json::Map<String, Value> {
    let Some(repo) = repo else {
        return json!({"worktree":null,"commit":null,"dirty":null})
            .as_object()
            .unwrap()
            .clone();
    };
    let worktree = json!(canonical(repo));
    let now = tree_state(repo);
    let start: Option<Value> = fs::read(dir.join("summary.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .filter(|m: &Value| m["worktree"] == worktree && m["commit"].is_string());
    let mut out = match start {
        Some(m) => {
            let mut out = serde_json::Map::new();
            for key in ["commit", "dirty", "dirty_paths", "dirty_count"] {
                if let Some(v) = m.get(key) {
                    out.insert(key.into(), v.clone());
                }
            }
            for (key, end) in [("commit", "commit_end"), ("dirty", "dirty_end")] {
                if out.get(key) != now.get(key) {
                    out.insert(end.into(), now[key].clone());
                }
            }
            out
        }
        None => now,
    };
    out.insert("worktree".into(), worktree);
    out
}
pub fn create(a: &Value) -> Result<Value> {
    let root = path(a, "artifact_root")?;
    fs::create_dir_all(&root)?;
    let command = text(a, "command", "");
    let arch = text(a, "arch", "");
    for part in [command, arch] {
        if part.is_empty() || part.contains('/') || part.contains('\0') {
            return Err("invalid artifact command/architecture".into());
        }
    }
    let prefix = format!(
        "{}-",
        stamp(a["ts"].as_i64().unwrap_or_else(|| epoch() as i64))?
    );
    let suffix = format!("-{command}-{arch}");
    let dir = tempfile::Builder::new()
        .prefix(&prefix)
        .suffix(&suffix)
        .tempdir_in(root)?
        .keep();
    marker(
        &dir,
        command,
        arch,
        a["owner"].as_u64().unwrap_or(std::process::id() as u64) as u32,
        a["repo"].as_str().map(Path::new),
    )?;
    Ok(json!({"dir":dir,"start":mono()}))
}
fn copied(src: &Path, dst: &Path) -> Result<()> {
    fs::copy(src, dst)?;
    if let Ok(t) = fs::metadata(src).and_then(|m| m.modified()) {
        File::options().write(true).open(dst)?.set_modified(t)?;
    }
    Ok(())
}
pub fn archive_serial(dir: &Path, live: Option<&str>, extra: &mut Value) -> Result<()> {
    let Some(live) = live.filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    extra["live_log"] = json!(live);
    let src = Path::new(live);
    if !src.is_file() {
        return Ok(());
    }
    let dst = dir.join("serial.log");
    let bytes = fs::read(src)?;
    let mut out = tempfile::NamedTempFile::new_in(dir)?;
    out.write_all(&bytes)?;
    out.persist(&dst).map_err(|e| Error::new(e.to_string()))?;
    extra["serial_log"] = json!(dst);
    Ok(())
}
fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let out =
        crate::process::capture(Command::new("git").arg("-C").arg(repo).args(args), 30).ok()?;
    if out.code != 0 {
        None
    } else {
        Some(out.stdout.trim().into())
    }
}
pub fn head(repo: &Path) -> Option<String> {
    git(repo, &["rev-parse", "--short", "HEAD"])
}
pub fn dirty(repo: &Path) -> Option<bool> {
    git(repo, &["status", "--porcelain"]).map(|s| !s.is_empty())
}
fn sha(path: &Path) -> Result<String> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        let n = f.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        h.update(&buffer[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}
pub fn snapshot(repo: &Path, farm: &Path, arch: &str, mp: bool) -> Result<Value> {
    let base = repo.join(format!("build-{arch}/ntoskrnl"));
    let kernel = if mp {
        base.join("ntkrnlmp/ntkrnlmp.exe")
    } else {
        base.join("ntoskrnl.exe")
    };
    if !kernel.is_file() {
        return Ok(json!({"kernel_sha12":null,"kernels_dir":null}));
    }
    let digest = sha(&kernel)?;
    let key = &digest[..12];
    let dst = farm.join("kernels").join(key);
    if !dst.is_dir() {
        let parent = dst.parent().unwrap();
        fs::create_dir_all(parent)?;
        let tmp = tempfile::Builder::new()
            .prefix(&format!("{key}.partial-"))
            .tempdir_in(parent)?;
        let target = tmp.path().join(kernel.file_name().unwrap());
        copied(&kernel, &target)?;
        if sha(&target)? != digest {
            return Err("kernel changed while preserving failure evidence".into());
        }
        let index = repo.join(format!(
            "qemu/symbols-{arch}{}.tsv",
            if mp { "-mp" } else { "" }
        ));
        if index.is_file() {
            copied(&index, &tmp.path().join(index.file_name().unwrap()))?;
        }
        let hal = repo.join(format!(
            "build-{arch}/hal/{}/{}",
            if mp { "halmp" } else { "hal" },
            if mp { "halmp.dll" } else { "hal.dll" }
        ));
        if hal.is_file() {
            copied(&hal, &tmp.path().join(hal.file_name().unwrap()))?;
        }
        match fs::rename(tmp.path(), &dst) {
            Ok(()) => {}
            Err(_) if dst.is_dir() => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(json!({"kernel_sha12":key,"kernels_dir":dst}))
}
pub fn preserve(
    dir: &Path,
    farm: &Path,
    arch: &str,
    class: &str,
    repo: Option<&Path>,
) -> Result<Option<PathBuf>> {
    let mut serials = Vec::new();
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        let name = p.file_name().unwrap().to_string_lossy();
        if name.contains("serial") && name.ends_with(".log") && p.is_file() {
            serials.push(p)
        }
    }
    serials.sort();
    if serials.is_empty() {
        return Ok(None);
    }
    let mp = serials.iter().any(|p| {
        fs::read_to_string(p)
            .unwrap_or_default()
            .contains("ntkrnlmp.exe")
    });
    let tag = regex::Regex::new(r"[^A-Za-z0-9_.-]+")?
        .replace_all(if class.is_empty() { "FAIL" } else { class }, "_")
        .trim_matches('_')
        .to_owned();
    let dst = farm.join("fails/auto").join(format!(
        "{}-{tag}",
        dir.file_name().unwrap().to_string_lossy()
    ));
    fs::create_dir_all(&dst)?;
    for p in serials {
        copied(&p, &dst.join(p.file_name().unwrap()))?;
    }
    for entry in fs::read_dir(dir)? {
        let p = entry?.path();
        let n = p.file_name().unwrap().to_string_lossy();
        if p.is_file()
            && (matches!(
                n.as_ref(),
                "summary.json" | "full.log" | "hang-cpustate.txt"
            ) || n.ends_with("-results.txt")
                || n.ends_with(".png"))
        {
            copied(&p, &dst.join(p.file_name().unwrap()))?;
        }
    }
    let mut manifest = json!({"run_id":dir.file_name().unwrap().to_string_lossy(),"arch":arch,"classification":class,"mp_kernel":mp,"head":repo.and_then(head),"dirty":repo.and_then(dirty)});
    if let Some(repo) = repo {
        let snap = snapshot(repo, farm, arch, mp)?;
        manifest
            .as_object_mut()
            .unwrap()
            .extend(snap.as_object().unwrap().clone());
    }
    pretty(&dst.join("manifest.json"), &manifest)?;
    Ok(Some(dst))
}
pub fn ledger(repo: Option<&Path>, env: &BTreeMap<String, String>, a: &Value) -> Result<()> {
    let Some(repo) = repo else { return Ok(()) };
    let root = crate::build_policy::fleet_root(repo, env)?;
    if !root.is_dir() {
        return Ok(());
    }
    let mut row = json!({"ts":epoch()as u64,"cmd":a["cmd"],"arch":a["arch"],"verdict":a["verdict"],"classification":a.get("classification").cloned().unwrap_or(json!("")),"duration_ms":a.get("duration_ms").cloned().unwrap_or(json!(0)),"head":head(repo).unwrap_or_default(),"worktree":repo.file_name().unwrap_or_default().to_string_lossy()});
    if let Some(extra) = a["extra"].as_object() {
        row.as_object_mut().unwrap().extend(extra.clone());
    }
    locked_append(
        &root.join("vibeos-ledger.jsonl"),
        format!("{}\n", serde_json::to_string(&row)?).as_bytes(),
    )
}
pub fn render(state: &Value, dir: &Path, seconds: f64) -> String {
    let command = text(state, "command", "");
    let arch = text(state, "arch", "");
    let verdict = text(state, "verdict", "OK");
    let class = text(state, "classification", "");
    let time = if seconds >= 60. {
        format!("{}m{:02}s", seconds as u64 / 60, seconds as u64 % 60)
    } else {
        format!("{seconds:.0}s")
    };
    let mut output = format!(
        "{command} {arch}  —  {verdict}{}   ({time})\n",
        if class.is_empty() {
            String::new()
        } else {
            format!(": {class}")
        }
    );
    let stages = state["stages"].as_array();
    if let Some(stages) = stages.filter(|s| !s.is_empty()) {
        let rows = stages
            .iter()
            .map(|s| {
                let status = text(s, "status", "ok");
                let glyph = match status {
                    "ok" => "✓",
                    "warn" => "⚠",
                    "fail" => "✗",
                    "skip" => "·",
                    _ => "?",
                };
                let detail = text(s, "detail", "");
                format!(
                    "{glyph} {}{}",
                    text(s, "name", ""),
                    if !detail.is_empty() && matches!(status, "warn" | "fail") {
                        format!("({detail})")
                    } else {
                        String::new()
                    }
                )
            })
            .collect::<Vec<_>>();
        output.push_str(&format!("  {}\n", rows.join("   ")));
        for stage in stages {
            if let Some(lines) = stage["salient"].as_array() {
                for line in lines.iter().take(4) {
                    output.push_str(&format!(
                        "  > {}\n",
                        line.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| line.to_string())
                    ));
                }
            }
        }
    }
    output.push_str(&format!("full log:  {}\n", dir.join("full.log").display()));
    // What must not be missed, last.
    for note in state["extra"]["notes"].as_array().into_iter().flatten() {
        output.push_str(&format!("{}\n", note.as_str().unwrap_or("")));
    }
    for key in ["serial_log", "live_log", "screenshot"] {
        if let Some(value) = state["extra"].get(key) {
            output.push_str(&format!(
                "{:<10} {}\n",
                key.replace('_', " "),
                value
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| value.to_string())
            ));
        }
    }
    output
}
pub fn finalize(a: &Value) -> Result<Value> {
    let dir = path(a, "dir")?;
    let repo = a["repo"].as_str().map(Path::new);
    let mut state = a["state"].clone();
    let duration = a["elapsed"]
        .as_f64()
        .unwrap_or_else(|| mono() - a["start"].as_f64().unwrap_or_else(mono))
        .max(0.);
    let mut extra = state.get("extra").cloned().unwrap_or(json!({}));
    let live = extra["live_log"].as_str().map(str::to_owned);
    if let Err(e) = archive_serial(&dir, live.as_deref(), &mut extra) {
        extra["serial_archive_error"] = json!(e.to_string());
    }
    state["extra"] = extra.clone();
    let full = dir.join("full.log");
    if !full.exists() {
        locked_append(
            &full,
            b"(no stage ran a command; see summary.json for the stages)\n",
        )?;
    }
    let mut summary = json!({"run_id":dir.file_name().unwrap().to_string_lossy(),"command":state["command"],"arch":state["arch"],"verdict":state["verdict"],"classification":state["classification"],"duration_ms":(duration*1000.)as u64,"stages":state["stages"],"command_timings":a.get("command_timings").cloned().unwrap_or(json!([])),"artifacts":{"full_log":full}});
    summary.as_object_mut().unwrap().extend(
        extra
            .as_object()
            .ok_or("run extra must be an object")?
            .clone(),
    );
    // Before the marker is overwritten below: it holds the state the run started from.
    summary
        .as_object_mut()
        .unwrap()
        .extend(tree_fields(&dir, repo));
    // Which front door served the run. The two write identical summaries by design, so
    // without this "the first native-smoke gate" is an inference no artifact can settle.
    if let Some(door) = state.get("door").filter(|d| !d.is_null()) {
        summary["door"] = door.clone();
    }
    if let Some(waits) = store_lock_waits(&dir) {
        summary["store_lock"] = waits;
    }
    pretty(&dir.join("summary.json"), &summary)?;
    // A run that tested nothing has nothing to keep for the flake farm.
    if !matches!(text(&state, "verdict", "OK"), "OK" | "WARN" | "NOT_RUN") {
        if let Some(farm) = a["farm"].as_str() {
            match preserve(
                &dir,
                Path::new(farm),
                text(&state, "arch", ""),
                text(&state, "classification", ""),
                repo,
            ) {
                Ok(Some(path)) => {
                    summary["preserved"] = json!(path);
                    pretty(&dir.join("summary.json"), &summary)?;
                }
                Ok(None) => {}
                Err(error) => {
                    summary["preservation_error"] = json!(error.to_string());
                    pretty(&dir.join("summary.json"), &summary)?;
                }
            }
        }
    }
    Ok(
        json!({"code":if matches!(text(&state,"verdict","OK"),"OK"|"WARN"){0}else{1},"summary":summary,"extra":extra,"output":render(&state,&dir,duration),"seconds":duration}),
    )
}
fn merge(base: &Value, over: &Value) -> Value {
    if let (Some(base), Some(over)) = (base.as_object(), over.as_object()) {
        let mut out = base.clone();
        for (k, v) in over {
            out.insert(
                k.clone(),
                out.get(k).map(|b| merge(b, v)).unwrap_or_else(|| v.clone()),
            );
        }
        Value::Object(out)
    } else {
        over.clone()
    }
}
fn set(data: &mut Value, key: &str, value: Value) {
    let mut current = data;
    let mut keys = key.split('.').peekable();
    while let Some(k) = keys.next() {
        if !current.is_object() {
            *current = json!({})
        }
        if keys.peek().is_none() {
            current[k] = value;
            return;
        }
        if !current[k].is_object() {
            current[k] = json!({})
        }
        current = current.get_mut(k).unwrap();
    }
}
pub fn defaults() -> Value {
    json!({"qemu":{"backend":"windows-host","windows":{"qemu_dir":"/mnt/c/qemu-11.1.0","staging_dir":"/mnt/c/temp/vibeos-qemu","accel":"tcg","host_addr":"127.0.0.1"}}})
}
const ENV_MAP: &[(&str, &str)] = &[
    ("VIBEOS_QEMU_BACKEND", "qemu.backend"),
    ("VIBEOS_QEMU_WINDOWS_DIR", "qemu.windows.qemu_dir"),
    ("VIBEOS_QEMU_WINDOWS_STAGING", "qemu.windows.staging_dir"),
    ("VIBEOS_QEMU_WINDOWS_ACCEL", "qemu.windows.accel"),
    ("VIBEOS_QEMU_WINDOWS_HOST_ADDR", "qemu.windows.host_addr"),
];
pub fn configuration(a: &Value) -> Result<Value> {
    match text(a, "action", "") {
        "defaults" => Ok(defaults()),
        "merge" => Ok(merge(&a["base"], &a["over"])),
        "set" => {
            let mut data = a["data"].clone();
            set(&mut data, text(a, "key", ""), a["value"].clone());
            Ok(data)
        }
        "get" => {
            let mut value = &a["data"];
            for key in text(a, "key", "").split('.') {
                let Some(next) = value.get(key) else {
                    return Ok(a.get("default").cloned().unwrap_or(Value::Null));
                };
                value = next;
            }
            Ok(value.clone())
        }
        "env" => {
            let mut data = json!({});
            for (env, key) in ENV_MAP {
                if let Some(value) = a["env"]
                    .get(env)
                    .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
                {
                    set(&mut data, key, value.clone());
                }
            }
            Ok(data)
        }
        "local" => {
            let repo = path(a, "repo")?;
            Ok(fs::read(repo.join(".vibeos-cli.local.json"))
                .ok()
                .and_then(|v| serde_json::from_slice::<Value>(&v).ok())
                .filter(Value::is_object)
                .unwrap_or(json!({})))
        }
        "load" => {
            let repo = path(a, "repo")?;
            let over = fs::read(repo.join(".vibeos-cli.local.json"))
                .ok()
                .and_then(|v| serde_json::from_slice::<Value>(&v).ok())
                .filter(Value::is_object)
                .unwrap_or(json!({}));
            let mut data = merge(&a.get("defaults").cloned().unwrap_or_else(defaults), &over);
            for (env, key) in ENV_MAP {
                if let Some(value) = a["env"]
                    .get(env)
                    .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
                {
                    set(&mut data, key, value.clone());
                }
            }
            Ok(data)
        }
        _ => Err("unknown CLI configuration operation".into()),
    }
}
pub fn dispatch(_root: &Path, request: &Value) -> Result<Value> {
    let a = request.get("kwargs").unwrap_or(request);
    let op = text(request, "op", "").trim_start_matches("cli_artifacts_");
    match op {
        "create" => create(a),
        "marker" => {
            marker(
                &path(a, "dir")?,
                text(a, "command", ""),
                text(a, "arch", ""),
                a["owner"].as_u64().unwrap_or(std::process::id() as u64) as u32,
                a["repo"].as_str().map(Path::new),
            )?;
            Ok(Value::Null)
        }
        "log" => {
            let dir = path(a, "dir")?;
            let mut value = String::new();
            if let Some(h) = a["header"].as_str() {
                value.push_str(&format!("\n=== {h} ===\n"));
            }
            value.push_str(text(a, "text", ""));
            if !value.ends_with('\n') {
                value.push('\n')
            }
            locked_append(&dir.join("full.log"), value.as_bytes())?;
            Ok(Value::Null)
        }
        "finalize" => finalize(a),
        "render" => Ok(json!(render(
            &a["state"],
            &path(a, "dir")?,
            a["elapsed"].as_f64().unwrap_or(0.)
        ))),
        "archive_serial" => {
            let mut extra = a["extra"].clone();
            archive_serial(&path(a, "dir")?, a["live_log"].as_str(), &mut extra)?;
            Ok(extra)
        }
        "sha12" => Ok(sha(&path(a, "path")?)
            .ok()
            .map(|s| json!(&s[..12]))
            .unwrap_or(Value::Null)),
        "snapshot_kernel" => snapshot(
            &path(a, "repo")?,
            &path(a, "farm")?,
            text(a, "arch", ""),
            a["mp"] == true,
        ),
        "preserve_failure" => Ok(preserve(
            &path(a, "dir")?,
            &path(a, "farm")?,
            text(a, "arch", ""),
            text(a, "classification", ""),
            a["repo"].as_str().map(Path::new),
        )
        .ok()
        .flatten()
        .map(|p| json!(p))
        .unwrap_or(Value::Null)),
        "head" => Ok(a["repo"]
            .as_str()
            .and_then(|s| head(Path::new(s)))
            .map(|s| json!(s))
            .unwrap_or(Value::Null)),
        "dirty" => Ok(a["repo"]
            .as_str()
            .and_then(|s| dirty(Path::new(s)))
            .map(|s| json!(s))
            .unwrap_or(Value::Null)),
        "ledger" => {
            let env: BTreeMap<String, String> =
                serde_json::from_value(a.get("env").cloned().unwrap_or(json!({})))?;
            ledger(a["repo"].as_str().map(Path::new), &env, a)?;
            Ok(Value::Null)
        }
        "stage_verdict" => Ok(json!(if a["stage"]["status"] == "fail" {
            "FAIL"
        } else if a["stage"]["status"] == "warn" && a["verdict"] == "OK" {
            "WARN"
        } else {
            text(a, "verdict", "OK")
        })),
        "config" => configuration(a),
        "command" => command(a),
        _ => Err(format!("unknown CLI artifact operation {op}").into()),
    }
}

/// Outputs up to this size stay on the disk; `large_outputs` names the others.
const SMALL_OUTPUT: u64 = 64 << 10;

/// The large outputs of a successful command of no run: which to remove once the caller has
/// them, and what the journal says in their place. Nobody reads them again, and one lookup in
/// the kernel's symbol table is a megabyte.
fn large_outputs(entry: &mut Value, outputs: [(&str, &Path); 2]) -> Result<Vec<PathBuf>> {
    let mut large = vec![];
    for (name, path) in outputs {
        let bytes = fs::metadata(path)?.len();
        if bytes > SMALL_OUTPUT {
            entry[format!("{name}_removed")] = json!({"bytes": bytes, "sha256": sha(path)?});
            large.push(path.to_owned());
        }
    }
    Ok(large)
}
/// A command's output in its run's full.log. With `shared`, the log of all commands of no run,
/// it says only where the output is (that log had grown to 14 GB of copies), or that it is one
/// of those removed.
fn log_output(
    log: &mut dyn Write,
    out: &Path,
    err: &Path,
    shared: Option<&[PathBuf]>,
) -> Result<()> {
    if let Some(removed) = shared {
        for path in [out, err] {
            let bytes = fs::metadata(path)?.len();
            if removed.iter().any(|r| r == path) {
                writeln!(
                    log,
                    "{bytes} bytes, not kept: commands.jsonl has their sha256"
                )?;
            } else if bytes > 0 {
                writeln!(log, "{bytes} bytes in {}", path.display())?;
            }
        }
        return Ok(());
    }
    std::io::copy(&mut File::open(out)?, log)?;
    if fs::metadata(err)?.len() > 0 {
        log.write_all(b"\n--- stderr ---\n")?;
        std::io::copy(&mut File::open(err)?, log)?;
    }
    Ok(())
}
/// Whether the integrator's hold on new boots at `path` stops the clock of a run that waits for
/// its VM. One that somebody forgot does so no longer than a batch's boots and installs take.
pub fn hold_stops_clock(path: &Path) -> bool {
    const FORGOTTEN: Duration = Duration::from_secs(4 * 3600);
    let set = fs::metadata(path).and_then(|m| m.modified());
    set.is_ok_and(|t| t.elapsed().map_or(true, |age| age < FORGOTTEN))
}

pub fn command(a: &Value) -> Result<Value> {
    // A command of no run goes to a place that every lane shares and nothing prunes.
    let of_no_run = a["dir"].is_null();
    let dir = a["dir"].as_str().map(PathBuf::from).unwrap_or_else(|| {
        std::env::temp_dir()
            .join("vibeos-cli")
            .join("gate-commands")
    });
    let argv: Vec<String> = serde_json::from_value(a["argv"].clone())?;
    if argv.is_empty() {
        return Err("empty CLI command".into());
    }
    fs::create_dir_all(&dir)?;
    let commands = dir.join("commands");
    fs::create_dir_all(&commands)?;
    let sub = tempfile::Builder::new()
        .prefix("cmd-")
        .tempdir_in(&commands)?
        .keep();
    let out_path = sub.join("stdout.log");
    let err_path = sub.join("stderr.log");
    let receipt = sub.join("exit.json");
    let mut cmd = Command::new(crate::process::self_exe()?);
    cmd.arg("--root")
        .arg(a["repo"].as_str().unwrap_or("."))
        .arg("cli-command-worker")
        .arg(&receipt)
        .args(&argv);
    if let Some(cwd) = a["cwd"].as_str() {
        cmd.current_dir(cwd);
    }
    if let Some(env) = a["env"].as_object() {
        cmd.env_clear();
        for (k, v) in env {
            cmd.env(k, v.as_str().ok_or("invalid command environment")?);
        }
    }
    if !a["timeout"].is_null() && !a["timeout"].is_number() {
        return Err("command timeout must be numeric".into());
    }
    let timeout = a["timeout"]
        .as_f64()
        .map(|s| {
            if s.is_finite() && s >= 0. {
                Duration::try_from_secs_f64(s)
                    .map_err(|_| Error::new("command timeout exceeds supported duration"))
            } else {
                Err(Error::new("command timeout must be finite and nonnegative"))
            }
        })
        .transpose()?;
    let started = mono();
    // `load_scaled`: the timeout is an idle-host budget. Time the run's own jobs spend queued
    // in the broker does not count (`waiting_share`), and at expiry the host is re-measured
    // once: its load per CPU, or, for a run the broker never saw, its queued demand per slot.
    let env_of = |key: &str| a["env"][key].as_str().filter(|v| !v.is_empty());
    let jobs = Path::new(env_of("VIBEOS_HOSTLOCK_DIR").unwrap_or("/tmp/vibeos-qemu-locks/host"))
        .join("jobs");
    let job_run = env_of("VIBEOS_JOB_RUN").map(str::to_owned);
    let brokered = std::cell::Cell::new(false);
    let waiting = || {
        let share = job_run
            .as_deref()
            .and_then(|run| crate::artifact_executor::waiting_share(&jobs, run));
        brokered.set(brokered.get() || share.is_some());
        share.unwrap_or(0.0)
    };
    // `hold`: this command waits for a VM, which that file keeps back. `slot_note` is where the
    // VM says how its wait stands: one that has its places is held by nothing.
    let hold = a["hold"].as_str().map(Path::new);
    let granted = || {
        let note = a["slot_note"].as_str().and_then(|p| fs::read(p).ok());
        note.and_then(|n| serde_json::from_slice::<Value>(&n).ok()).is_some_and(|n| n["state"] == "granted")
    };
    let held = || if hold.is_some_and(hold_stops_clock) && !granted() { 1.0 } else { 0.0 };
    let waiting: Option<&dyn Fn() -> f64> = match hold {
        Some(_) => Some(&held),
        None => (a["load_scaled"] == true).then_some(&waiting),
    };
    let broker_root = PathBuf::from(a["repo"].as_str().unwrap_or("."));
    let measure = || {
        let load = crate::artifact_executor::oversubscription();
        if brokered.get() {
            return load;
        }
        crate::artifact_executor::broker_demand(&broker_root).map_or(load, |d| load.max(d))
    };
    let measure: &dyn Fn() -> f64 = &measure;
    let result = crate::artifact_executor::supervised_spool_scaled(
        &mut cmd,
        File::create(&out_path)?,
        File::create(&err_path)?,
        timeout,
        (a["load_scaled"] == true).then_some(measure),
        waiting,
    );
    let mut extension = None;
    let mut queue_wait = Duration::ZERO;
    let mut launch_error = None;
    let (mut code, timed_out) = match result {
        Ok((code, timed_out, ext, queued)) => {
            extension = ext;
            queue_wait = queued;
            (code, timed_out)
        }
        Err(error) if error.kind.as_deref() == Some("LaunchError") => {
            launch_error = Some(error.message.clone());
            fs::write(&err_path, error.message)?;
            (127, false)
        }
        Err(error) => return Err(error),
    };
    if timed_out {
        code = 124
    } else if let Ok(bytes) = fs::read(&receipt) {
        if let Ok(value) = serde_json::from_slice::<Value>(&bytes) {
            launch_error = value["launch_error"].as_str().map(str::to_owned);
            if let Some(raw) = value["exit_code"].as_i64() {
                code = i32::try_from(raw).map_err(|_| Error::new("invalid child exit code"))?;
            }
        }
    }
    let seconds = mono() - started;
    let label = a["stage"].as_str().unwrap_or(&argv[0]);
    let mut timing = json!({"stage":label,"start_seconds":started-a["run_start"].as_f64().unwrap_or(started),"seconds":seconds,"exit":code,"timed_out":timed_out});
    if a["load_scaled"] == true {
        // Not charged to the stage's limit: what its own jobs spent waiting in the broker.
        timing["queue_wait_seconds"] = json!((queue_wait.as_secs_f64() * 10.0).round() / 10.0);
    }
    if hold.is_some() && !queue_wait.is_zero() {
        timing["hold_seconds"] = json!((queue_wait.as_secs_f64() * 10.0).round() / 10.0);
    }
    if let Some(e) = extension {
        // Rounded, so the record reads as the measurement it is.
        timing["load_factor"] = json!((e.factor * 100.0).round() / 100.0);
        timing["load_extension_seconds"] = json!(e.granted.as_secs());
    }
    let capture = a["capture"] != false;
    let (stdout, stderr) = if capture {
        (crate::read(&out_path)?, crate::read(&err_path)?)
    } else {
        Default::default()
    };
    let mut entry = timing.clone();
    entry["cmd"] = json!(argv);
    entry["cwd"] = a.get("cwd").cloned().unwrap_or(json!(""));
    entry["stdout_path"] = json!(out_path);
    entry["stderr_path"] = json!(err_path);
    let large = if of_no_run && capture && code == 0 && !timed_out {
        large_outputs(&mut entry, [("stdout", &out_path), ("stderr", &err_path)])?
    } else {
        vec![]
    };
    let lock = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("report.lock"))?;
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("full.log"))?;
    writeln!(
        log,
        "\n=== {label}: {} — exit {code}, {seconds:.1}s ===",
        argv.join(" ")
    )?;
    log_output(
        &mut log,
        &out_path,
        &err_path,
        of_no_run.then_some(&large[..]),
    )?;
    log.flush()?;
    let mut journal = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("commands.jsonl"))?;
    writeln!(journal, "{}", serde_json::to_string(&entry)?)?;
    drop(journal);
    drop(log);
    drop(lock);
    for path in large {
        fs::remove_file(path)?;
    }
    Ok(
        json!({"returncode":code,"timed_out":timed_out,"launch_error":launch_error,"stdout":stdout,"stderr":stderr,"stdout_path":out_path,"stderr_path":err_path,"timing":timing}),
    )
}
pub fn worker(argv: &[String]) -> Result<u8> {
    let (receipt, command) = argv
        .split_first()
        .ok_or("CLI worker requires receipt and command")?;
    let mut receipt = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(receipt)?;
    crate::process_guard::controller(command, &mut receipt)
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    #[test]
    fn a_commands_output_is_copied_into_its_runs_log_and_only_named_in_the_shared_one() {
        let t = tempfile::tempdir().unwrap();
        let (out, err) = (t.path().join("stdout.log"), t.path().join("stderr.log"));
        fs::write(&out, "witness\n").unwrap();
        fs::write(&err, "").unwrap();
        let log = |shared: Option<&[PathBuf]>| {
            let mut log = vec![];
            log_output(&mut log, &out, &err, shared).unwrap();
            String::from_utf8(log).unwrap()
        };
        assert_eq!(log(None), "witness\n");
        assert_eq!(log(Some(&[])), format!("8 bytes in {}\n", out.display()));
        fs::write(&err, "oops").unwrap();
        assert_eq!(log(None), "witness\n\n--- stderr ---\noops");
        assert!(log(Some(&[])).ends_with(&format!("4 bytes in {}\n", err.display())));
        assert!(log(Some(&[out.clone()])).starts_with("8 bytes, not kept"));
    }
    #[test]
    fn only_large_outputs_are_removed_and_the_journal_says_what_they_were() {
        let t = tempfile::tempdir().unwrap();
        let (out, err) = (t.path().join("stdout.log"), t.path().join("stderr.log"));
        fs::write(&out, vec![b'x'; SMALL_OUTPUT as usize + 1]).unwrap();
        fs::write(&err, vec![b'x'; SMALL_OUTPUT as usize]).unwrap();
        let mut entry = json!({"exit": 0});
        let large = large_outputs(&mut entry, [("stdout", &out), ("stderr", &err)]).unwrap();
        assert_eq!(large, [out.clone()]);
        assert_eq!(entry["stdout_removed"]["bytes"], SMALL_OUTPUT + 1);
        assert_eq!(entry["stdout_removed"]["sha256"], sha(&out).unwrap());
        assert!(entry.get("stderr_removed").is_none());
    }
    fn sh(repo: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }
    fn repo() -> (tempfile::TempDir, String) {
        let t = tempfile::tempdir().unwrap();
        sh(t.path(), &["init", "-q"]);
        fs::write(t.path().join("a file"), "1").unwrap();
        sh(t.path(), &["add", "-A"]);
        sh(t.path(), &["commit", "-qm", "one"]);
        let head = sh(t.path(), &["rev-parse", "HEAD"]);
        (t, head)
    }
    fn start(root: &Path, repo: &Path) -> PathBuf {
        let made =
            create(&json!({"artifact_root":root,"command":"smoke","arch":"amd64","repo":repo}));
        PathBuf::from(made.unwrap()["dir"].as_str().unwrap())
    }
    fn finish(dir: &Path, repo: Option<&Path>) -> Value {
        finalize(&json!({"dir":dir,"repo":repo,"elapsed":1.0,
            "state":{"command":"smoke","arch":"amd64","verdict":"OK","classification":"","stages":[],"extra":{}}}))
        .unwrap();
        serde_json::from_slice(&fs::read(dir.join("summary.json")).unwrap()).unwrap()
    }
    #[test]
    fn a_summary_names_the_commit_from_start_to_finish() {
        let (t, head) = repo();
        let root = tempfile::tempdir().unwrap();
        let dir = start(root.path(), t.path());
        let running: Value =
            serde_json::from_slice(&fs::read(dir.join("summary.json")).unwrap()).unwrap();
        assert_eq!(running["commit"], json!(head));
        let s = finish(&dir, Some(t.path()));
        assert_eq!((&s["commit"], &s["dirty"]), (&json!(head), &json!(false)));
        assert_eq!(s["worktree"], json!(t.path().canonicalize().unwrap()));
        assert!(s.get("commit_end").is_none() && s.get("dirty_paths").is_none());
    }
    #[test]
    fn a_summary_says_what_the_run_waited_for_the_store_lock() {
        let (t, _) = repo();
        let root = tempfile::tempdir().unwrap();
        let dir = start(root.path(), t.path());
        assert!(finish(&dir, Some(t.path())).get("store_lock").is_none(), "it never waited");
        let dir = start(root.path(), t.path());
        // The last line is what a killed process may leave.
        fs::write(dir.join(crate::artifact_store::WAITS), "41\n7\n1200\n\n").unwrap();
        let s = finish(&dir, Some(t.path()));
        assert_eq!(s["store_lock"], json!({"waits":3,"total_ms":1248,"longest_ms":1200}));
    }
    #[test]
    fn a_commit_or_edit_during_the_run_is_recorded_as_the_end_state() {
        let (t, head) = repo();
        let root = tempfile::tempdir().unwrap();
        let dir = start(root.path(), t.path());
        sh(t.path(), &["commit", "-qm", "two", "--allow-empty"]);
        fs::write(t.path().join("new"), "x").unwrap();
        let s = finish(&dir, Some(t.path()));
        assert_eq!((&s["commit"], &s["dirty"]), (&json!(head), &json!(false)));
        assert_eq!(s["commit_end"], json!(sh(t.path(), &["rev-parse", "HEAD"])));
        assert_eq!(s["dirty_end"], true);
    }
    #[test]
    fn uncommitted_paths_are_named() {
        let (t, _) = repo();
        sh(t.path(), &["mv", "a file", "b file"]);
        fs::write(t.path().join("untracked one"), "x").unwrap();
        let state = tree_state(t.path());
        assert_eq!(state["dirty"], true);
        assert_eq!(state["dirty_paths"], json!(["b file", "untracked one"]));
    }
    #[test]
    fn another_worktrees_marker_or_no_repo_never_lends_its_commit() {
        let (t, _) = repo();
        let (other, other_head) = repo();
        let root = tempfile::tempdir().unwrap();
        sh(other.path(), &["commit", "-qm", "x", "--allow-empty"]);
        let other_now = sh(other.path(), &["rev-parse", "HEAD"]);
        assert_ne!(other_head, other_now);
        let s = finish(&start(root.path(), t.path()), Some(other.path()));
        assert_eq!(s["commit"], json!(other_now));
        let s = finish(&start(root.path(), t.path()), None);
        assert!(s["commit"].is_null() && s["worktree"].is_null());
        let plain = tempfile::tempdir().unwrap();
        let s = finish(&start(root.path(), plain.path()), Some(plain.path()));
        assert!(s["commit"].is_null() && s["dirty"].is_null());
    }
}
