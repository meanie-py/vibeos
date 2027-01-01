//! Native soak ownership, durable evidence and corpus aggregation.
//! VM algorithms execute in the native smoke worker; reporting stays a Host adapter.
use crate::{callback::Host, Error, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::{
        fs::PermissionsExt,
        process::{CommandExt, ExitStatusExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}
fn flag(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
fn integer(v: &Value, key: &str, default: i64) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(default)
}
fn say(host: &mut dyn Host, text: impl AsRef<str>) -> Result<()> {
    host.call("print", json!({"text":text.as_ref(),"flush":true}))?;
    Ok(())
}
fn text(path: &Path) -> Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(path)?).into_owned())
}
fn base_arch(arch: &str) -> String {
    arch.replace("-net", "")
        .replace("-uefi", "")
        .replace("-bios", "")
        .replace("-test", "")
}
/// The lane a farm worker boots. `amd64-bios` is a different boot of the amd64 build, and the
/// one lane whose name changes what boots, so it survives (as `smoke --arch amd64-bios` does);
/// every other spelling folds to its build arch. Folding it too made `--arches amd64-bios`
/// soak the UEFI boot and bank those runs as clean BIOS samples.
fn farm_lane(arch: &str) -> String {
    if arch == "amd64-bios" {
        arch.into()
    } else {
        base_arch(arch)
    }
}
/// The per-boot request for a lane: the build arch (media, staleness), the boot config, and
/// for amd64-bios smoke's NVMe default (`smoke_checks::nvme_default_on`), so a soak boots
/// what the gate's `smoke:amd64-bios` boots.
fn boot_request(lane: &str, env: &BTreeMap<String, String>) -> (String, Value, Value) {
    let arch = base_arch(lane);
    let boot_arch = match lane {
        "amd64-bios" => "amd64-bios",
        "amd64" => "amd64-uefi",
        other => other,
    };
    let mut extra = json!({});
    if lane == "amd64-bios" && env.get("VIBEOS_QEMU_NVME").map(|v| v.trim()) != Some("0") {
        extra["VIBEOS_QEMU_NVME"] = json!("1");
    }
    (arch, json!(boot_arch), extra)
}
fn env_map(a: &Value) -> Result<BTreeMap<String, String>> {
    a.get("env")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()
        .map(|v| v.unwrap_or_else(|| std::env::vars().collect()))
        .map_err(Into::into)
}
fn farm_dir(a: &Value, env: &BTreeMap<String, String>) -> PathBuf {
    a.get("farm_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm")
        })
}
pub(crate) fn now_tag() -> String {
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return t.to_string();
    }
    let mut buf = [0u8; 64];
    let f = b"%Y%m%d-%H%M%S\0";
    let n = unsafe { libc::strftime(buf.as_mut_ptr().cast(), buf.len(), f.as_ptr().cast(), &tm) };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
fn provenance(root: &Path, op: &str, args: Value) -> Result<Value> {
    vibeos_build::provenance::dispatch(
        root,
        &json!({"op":format!("provenance_{op}"),"kwargs":args}),
    )
}
pub(crate) fn git_state(repo: &Path, env: &BTreeMap<String, String>) -> Result<(String, bool)> {
    let run = |cmd: Vec<&str>| -> Result<Vec<u8>> {
        serde_json::from_value(provenance(
            repo,
            "run_bytes",
            json!({"cmd":cmd,"cwd":repo,"ok_codes":[0],"env":env}),
        )?)
        .map_err(Into::into)
    };
    let sha = run(vec!["git", "rev-parse", "--short", "HEAD"])?;
    let status = run(vec!["git", "status", "--porcelain"])?;
    Ok((
        String::from_utf8_lossy(&sha).trim().to_owned(),
        !status.is_empty(),
    ))
}

pub fn extract_evidence(run_dir: &Path, salient: &[String]) -> Value {
    let mut raw = text(&run_dir.join("full.log")).unwrap_or_default();
    // A payload boot's serial is under payload/, not in full.log; without it every payload
    // bugcheck would share one family with no stop code or faulting symbol.
    let mut serials: Vec<PathBuf> = fs::read_dir(run_dir.join("payload"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with("_serial.log"))
        .collect();
    serials.sort();
    for serial in serials {
        raw.push('\n');
        raw.push_str(&text(&serial).unwrap_or_default());
    }
    let hay = format!("{raw}\n{}", salient.join("\n"));
    let stop = Regex::new(r"BUGCHECK: 0x([0-9A-Fa-f]{8})")
        .expect("static stop regex")
        .captures(&hay)
        .map(|c| format!("0x{}", c[1].to_ascii_uppercase()));
    let mut symbols = Vec::<String>::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.starts_with("***") && line.contains('=') && !symbols.iter().any(|x| x == line) {
            symbols.push(line.to_owned());
        }
        if symbols.len() >= 12 {
            break;
        }
    }
    let top = symbols
        .iter()
        .find(|s| s.contains("TrapFrame.Rip"))
        .or_else(|| {
            symbols
                .iter()
                .find(|s| s.contains(".exe+") || s.contains(".sys+"))
        })
        .and_then(|s| s.rsplit('=').next())
        .map(str::trim)
        .map(str::to_owned);
    json!({"stop_code":stop,"symbols":symbols,"top_symbol":top})
}
fn safe_tag(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c == '/' || c == '\\' || c == '\0' {
                '_'
            } else {
                c
            }
        })
        .collect()
}
pub fn preserve_failure(farm: &Path, run_dir: &Path, record: &Value) -> Result<PathBuf> {
    let tag = if s(record, "classification").is_empty() {
        s(record, "outcome")
    } else {
        s(record, "classification")
    };
    let dst = farm.join("fails").join(format!(
        "{}-{}-{}",
        s(record, "ts"),
        safe_tag(s(record, "arch")),
        safe_tag(tag)
    ));
    fs::create_dir_all(&dst)?;
    for name in ["full.log", "summary.json"] {
        let src = run_dir.join(name);
        if src.is_file() {
            fs::copy(src, dst.join(name))?;
        }
    }
    if run_dir.is_dir() {
        for entry in fs::read_dir(run_dir)? {
            let src = entry?.path();
            let name = src.file_name().unwrap_or_default().to_string_lossy();
            if src.is_file() && name.contains("serial") && name.ends_with(".log") {
                fs::copy(&src, dst.join(name.as_ref()))?;
            }
        }
    }
    // A payload boot's serial and pytest log live under `payload/` (smoke points the payload
    // stage's VIBEOS_ARTIFACT_DIR there), which the loop above never enters either. Only
    // full.log was kept, which cuts off before the bugcheck parameter block: of ten usbstorm
    // 0xFE boots, six were kept with no P1 at all, so the double-map ones could not be told
    // from any other 0xFE once /tmp was pruned.
    let payload = run_dir.join("payload");
    if payload.is_dir() {
        for entry in fs::read_dir(&payload)? {
            let src = entry?.path();
            let name = src.file_name().unwrap_or_default().to_string_lossy();
            if src.is_file() && name.ends_with(".log") {
                fs::copy(&src, dst.join(format!("payload-{name}")))?;
            }
        }
    }
    // A hang's vCPU sample lives in the boot's own dir (`boot0/hang-cpustate.txt`), which
    // the loop above never enters. Left behind in /tmp it died with the run dir at the next
    // reboot, and a hang that recurs 1 in 19 is useless without it (the amd64-bios SMSS stall
    // was kept with serial only, and could not be triaged).
    if run_dir.is_dir() {
        for entry in fs::read_dir(run_dir)? {
            let boot = entry?.path();
            let state = boot.join("hang-cpustate.txt");
            if boot.is_dir() && state.is_file() {
                let name = boot.file_name().unwrap_or_default().to_string_lossy();
                fs::copy(&state, dst.join(format!("{name}-hang-cpustate.txt")))?;
            }
        }
    }
    if let Some(shot) = record["screenshot"].as_str() {
        let src = Path::new(shot);
        if src.is_file() {
            fs::copy(
                src,
                dst.join(src.file_name().ok_or("screenshot lacks filename")?),
            )?;
        }
    }
    if let Some(worker_log) = record["worker_log"].as_str() {
        let src = Path::new(worker_log);
        if src.is_file() {
            fs::copy(
                src,
                dst.join(src.file_name().ok_or("worker log lacks filename")?),
            )?;
        }
    }
    Ok(dst)
}
pub fn append_record(path: &Path, record: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    use std::os::fd::AsRawFd;
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let mut bytes = serde_json::to_vec(record)?;
    bytes.push(b'\n');
    file.write_all(&bytes)?;
    file.sync_data()?;
    Ok(())
}
struct Worker {
    child: Child,
    done: bool,
}
impl Worker {
    fn spawn(
        command: &[String],
        repo: &Path,
        env: &BTreeMap<String, String>,
        log: &Path,
    ) -> Result<Self> {
        let (program, args) = command.split_first().ok_or("empty farm worker command")?;
        let file = File::create(log)?;
        let mut cmd = Command::new(program);
        cmd.args(args)
            .current_dir(repo)
            .env_clear()
            .envs(env)
            .stdin(Stdio::null())
            .stdout(file.try_clone()?)
            .stderr(file);
        let parent = std::process::id();
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::getppid() != parent as i32 {
                    libc::_exit(125);
                }
                Ok(())
            });
        }
        Ok(Self {
            child: cmd.spawn()?,
            done: false,
        })
    }
    fn wait(&mut self, cancel: &AtomicBool) -> Result<i32> {
        loop {
            if let Some(status) = self.child.try_wait()? {
                self.done = true;
                return Ok(status
                    .code()
                    .unwrap_or_else(|| -status.signal().unwrap_or(1)));
            }
            if cancel.load(Ordering::SeqCst) {
                self.child.kill()?;
                let _ = self.child.wait();
                self.done = true;
                return Err(Error::classified("KeyboardInterrupt", "farm cancelled"));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        if !self.done {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
struct Boot {
    arch: String,
    /// Which of the arch's `--workers` booted it (1-based).
    worker: u64,
    index: u64,
    result: Value,
    run_dir: PathBuf,
    duration: f64,
    log: PathBuf,
}
enum Event {
    Quiet {
        reply: mpsc::SyncSender<Result<Option<String>>>,
    },
    Boot(Boot),
    Failed(String),
    Notice(String),
    Finished,
}
struct FarmConfig {
    repo: PathBuf,
    env: BTreeMap<String, String>,
    worker_prefix: Vec<String>,
    work: PathBuf,
    deadline: Instant,
    max_boots: u64,
    /// `--workers`: concurrent boot loops per arch, sharing that arch's `max_boots`.
    workers: u64,
    polite: bool,
    /// `--payload`: every boot runs this payload suite instead of a bare desktop boot.
    payload: String,
    cancel: Arc<AtomicBool>,
    owners: Arc<Mutex<BTreeSet<u32>>>,
}
/// One boot loop. An arch's `--workers` loops share `claimed`, its boot counter: the budget
/// is per arch whatever the worker count, and every boot's index (and so its request/result
/// file stem) is unique across them. Two workers numbering their own boots wrote the same
/// `amd64-1.request.json`, which is why a second soak used to need a second farm process.
fn arch_worker(
    cfg: Arc<FarmConfig>,
    arch: String,
    worker_id: u64,
    claimed: Arc<AtomicU64>,
    events: mpsc::SyncSender<Event>,
) {
    let label = if cfg.workers > 1 {
        format!("{arch}#{worker_id}")
    } else {
        arch.clone()
    };
    let result = (|| -> Result<()> {
        let mut announced = String::new();
        while Instant::now() < cfg.deadline
            && claimed.load(Ordering::SeqCst) < cfg.max_boots
            && !cfg.cancel.load(Ordering::SeqCst)
        {
            if cfg.polite {
                let (tx, rx) = mpsc::sync_channel(1);
                events
                    .send(Event::Quiet { reply: tx })
                    .map_err(|_| Error::new("farm reporting owner closed"))?;
                if let Some(why) = rx
                    .recv()
                    .map_err(|_| Error::new("farm quiet query owner closed"))??
                {
                    if why != announced {
                        events
                            .send(Event::Notice(format!(
                                "[farm {label}] polite: {why}"
                            )))
                            .map_err(|_| Error::new("farm reporting owner closed"))?;
                        announced = why;
                    }
                    let end = Instant::now() + Duration::from_secs(30);
                    while Instant::now() < end
                        && Instant::now() < cfg.deadline
                        && !cfg.cancel.load(Ordering::SeqCst)
                    {
                        thread::sleep(Duration::from_millis(100));
                    }
                    continue;
                }
            }
            let index = claimed.fetch_add(1, Ordering::SeqCst) + 1;
            if index > cfg.max_boots {
                break;
            }
            let stem = format!("{arch}-{index}");
            let request = cfg.work.join(format!("{stem}.request.json"));
            let output = cfg.work.join(format!("{stem}.result.json"));
            let log = cfg.work.join(format!("{stem}.worker.log"));
            fs::write(
                &request,
                serde_json::to_vec(&{
                    let (base, boot_arch, extra) = boot_request(&arch, &cfg.env);
                    if cfg.payload.is_empty() {
                        json!({"op":"smoke_one_boot","repo":cfg.repo,"command":"farm","arch":base,"env":extra,"owner_pid":std::process::id(),"kwargs":{"boot_arch":boot_arch,"until":"","fail_on":null,"idx":0,"total":1}})
                    } else {
                        // payload_boot resolves the lane itself (smoke_run::vm_arch keeps amd64-bios).
                        json!({"op":"smoke_payload_boot","repo":cfg.repo,"command":"farm","arch":arch,"env":extra,"owner_pid":std::process::id(),"kwargs":{"payload":cfg.payload}})
                    }
                })?,
            )?;
            let mut command = cfg.worker_prefix.clone();
            command.extend([
                "--request".into(),
                request.to_string_lossy().into_owned(),
                "--result".into(),
                output.to_string_lossy().into_owned(),
            ]);
            let start = Instant::now();
            let mut worker = Worker::spawn(&command, &cfg.repo, &cfg.env, &log)?;
            let pid = worker.child.id();
            cfg.owners
                .lock()
                .map_err(|_| Error::new("farm owner index poisoned"))?
                .insert(pid);
            let status = worker.wait(&cfg.cancel);
            cfg.owners
                .lock()
                .map_err(|_| Error::new("farm owner index poisoned"))?
                .remove(&pid);
            let status = status?;
            let value = fs::read(&output)
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            let (mut result, run_dir) = match value {
                Some(v) if v.get("result").is_some_and(Value::is_object) => (
                    v["result"].clone(),
                    v["run_dir"]
                        .as_str()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| cfg.work.clone()),
                ),
                _ => (
                    json!({"ok":false,"outcome":"farm_error","classification":"FARM_ERROR","salient":[format!("worker exited {status} without a valid result; see {}",log.display())]}),
                    cfg.work.clone(),
                ),
            };
            if status != 0 && flag(&result, "ok") {
                result["ok"] = json!(false);
                result["outcome"] = json!("farm_error");
                result["classification"] = json!("FARM_ERROR");
                result["salient"] = json!([format!(
                    "reporting worker exited {status} after a claimed success"
                )]);
            }
            events
                .send(Event::Boot(Boot {
                    arch: arch.clone(),
                    worker: worker_id,
                    index,
                    result,
                    run_dir,
                    duration: start.elapsed().as_secs_f64(),
                    log,
                }))
                .map_err(|_| Error::new("farm reporting owner closed"))?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = events.send(Event::Failed(format!("[farm {label}] worker failed: {e}")));
    }
    let _ = events.send(Event::Finished);
}
fn sample_record(root: &Path, boot: &Boot, sha: &str, dirty: bool, env: &BTreeMap<String, String>) -> Value {
    let r = &boot.result;
    let limited = |key: &str, n: usize| {
        r.get(key)
            .and_then(Value::as_array)
            .map(|v| v.iter().take(n).cloned().collect::<Vec<_>>())
            .unwrap_or_default()
    };
    let mut rec = json!({"ts":now_tag(),"arch":boot.arch,"sha":sha,"dirty":dirty,"tripwire":env.get("VIBEOS_TRIPWIRE").cloned().unwrap_or_default(),"smp":env.get("VIBEOS_QEMU_SMP").and_then(|s|s.parse::<u64>().ok()).unwrap_or(0),"ahci":env.get("VIBEOS_AHCI_CD").is_some_and(|s|s=="1"),"ok":flag(r,"ok"),"outcome":s(r,"outcome"),"classification":s(r,"classification"),"hang_kind":r.get("hang_kind"),"census_stuck":r.get("census_stuck"),"lockdep_hits":r.get("lockdep_hits"),"cswitch_hits":r.get("cswitch_hits"),"census_lines":limited("census_lines",6),"salient":limited("salient",8),"screenshot":r.get("screenshot"),"run_dir":boot.run_dir,"worker":boot.worker,"duration_s":(boot.duration*10.0).round()/10.0,"timings":r.get("timings").cloned().unwrap_or_else(||json!({})),"worker_log":boot.log});
    if let Some(payload) = r.get("payload").filter(|p| p.is_string()) {
        rec["payload"] = payload.clone(); // which suite this boot soaked
    }
    let salient: Vec<String> = rec["salient"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for (k, v) in extract_evidence(&boot.run_dir, &salient)
        .as_object()
        .unwrap()
    {
        rec[k] = v.clone();
    }
    // A green boot that special pool covered only in part, or not at all, must not read as clean.
    let results = std::slice::from_ref(r);
    let covered = crate::smoke_run::special_pool_evidence(&boot.run_dir, results, env)
        .unwrap_or_else(|e| json!({"status":"warn","detail":format!("special pool evidence unreadable: {e}")}));
    if !covered.is_null() {
        if covered["status"] == "fail" && flag(&rec, "ok") {
            rec["ok"] = json!(false);
            rec["classification"] = json!("SPECIALPOOL_NOT_ARMED");
        }
        rec["special_pool"] = covered;
    }
    let refused = crate::smoke_run::tripwire_evidence(root, &boot.run_dir, results)
        .unwrap_or_else(|e| json!({"status":"warn","detail":format!("serial log unreadable: {e}")}));
    if !refused.is_null() {
        if refused["status"] == "fail" && flag(&rec, "ok") {
            rec["ok"] = json!(false);
            rec["classification"] = json!("TRIPWIRE_REFUSED");
        }
        rec["tripwire_refused"] = refused["detail"].clone();
    }
    rec
}
pub fn run(root: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let args = a.get("args").unwrap_or(a);
    let mut env = env_map(a)?;
    let dir = farm_dir(a, &env);
    let corpus = a
        .get("corpus")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| dir.join("corpus.jsonl"));
    let arches: Vec<String> = s(args, "arches")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(farm_lane)
        .collect();
    let arches = if arches.is_empty() {
        vec!["amd64".into()]
    } else {
        arches
    };
    if arches.iter().any(|a| a == "i386") {
        return Err(crate::config::I386_NO_BOOT.into());
    }
    let minutes = args.get("minutes").and_then(Value::as_f64).unwrap_or(0.0);
    if !minutes.is_finite() || minutes < 0.0 {
        return Err("farm minutes must be finite and nonnegative".into());
    }
    let boots = integer(args, "boots", 0);
    if boots < 0 {
        return Err("farm boots must be nonnegative".into());
    }
    let max_boots = if boots > 0 {
        boots as u64
    } else if minutes > 0.0 {
        1_000_000_000
    } else {
        5
    };
    let seconds = if minutes > 0.0 { minutes * 60.0 } else { 1e9 };
    if !seconds.is_finite() || seconds > u64::MAX as f64 {
        return Err("farm duration is not representable".into());
    }
    let deadline = Instant::now()
        .checked_add(Duration::from_secs_f64(seconds))
        .ok_or("farm deadline is not representable")?;
    let workers = integer(args, "workers", 1);
    if workers < 1 {
        return Err("farm workers must be at least 1".into());
    }
    let workers = workers as u64;
    let tripwire = s(args, "tripwire").trim();
    if !tripwire.is_empty() {
        env.insert("VIBEOS_TRIPWIRE".into(), tripwire.into());
    }
    let smp = integer(args, "smp", 0);
    if smp < 0 {
        return Err("farm SMP must be nonnegative".into());
    }
    if smp > 0 {
        env.insert("VIBEOS_QEMU_SMP".into(), smp.to_string());
    }
    if flag(args, "ahci") {
        env.insert("VIBEOS_AHCI_CD".into(), "1".into());
    }
    for lane in &arches {
        let arch = &base_arch(lane);
        let cfg = a
            .get("cfgs")
            .and_then(|m| m.get(arch))
            .ok_or_else(|| Error::new(format!("missing architecture config for {arch}")))?;
        let st = provenance(
            root,
            "check_staleness",
            json!({"repo":root,"arch":arch,"cfg":cfg,"env":env}),
        )?;
        if (!flag(&st, "fresh") || flag(&st, "media_missing")) && !flag(args, "allow_stale") {
            say(
                host,
                format!("[farm] {arch}: STALE media — build first (or --allow-stale)"),
            )?;
            return Ok(json!(1));
        }
    }
    let payload = args["payload"].as_str().unwrap_or("").trim().to_owned();
    if !payload.is_empty() {
        for arch in &arches {
            if let Some(why) = crate::smoke_run::payload_refusal(root, &payload, arch)? {
                say(
                    host,
                    format!("[farm] {arch}: PAYLOAD {payload} cannot run here: {why}"),
                )?;
                return Ok(json!(1));
            }
            // Smoke's PAYLOAD_NOT_IN_MEDIA, asked once: media built without the payload
            // fails every boot identically, which a soak would bank for hours.
            let staged: Vec<String> =
                serde_json::from_value(host.call("payload_stamp", json!({"arch":base_arch(arch)}))?)?;
            let absent: Vec<String> = payload
                .split(',')
                .map(str::trim)
                .filter(|p| !p.is_empty() && !staged.iter().any(|s| s == p))
                .map(str::to_owned)
                .collect();
            if !absent.is_empty() {
                let wanted: Vec<String> = payload.split(',').map(|p| p.trim().to_owned()).collect();
                let flags = crate::smoke_run::payload_build_flags(root, &wanted)?;
                say(
                    host,
                    format!(
                        "[farm] {arch}: PAYLOAD NOT IN MEDIA — media carries {}, not {}; build with VIBEOS_PAYLOAD={payload} ./vibeos-cli build --arch {arch}{flags}",
                        if staged.is_empty() { "<none>".to_owned() } else { staged.join(",") },
                        absent.join(",")
                    ),
                )?;
                return Ok(json!(1));
            }
        }
    }
    let require: Vec<String> = args
        .get("require_probe")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
        .collect();
    if !require.is_empty() {
        for lane in &arches {
            let arch = &base_arch(lane);
            let missing = provenance(
                root,
                "probes_missing_from_media",
                json!({"repo":root,"arch":arch,"cfg":a["cfgs"][arch],"literals":require,"env":env}),
            )?;
            let missing = missing.as_array().ok_or("invalid probe response")?;
            if !missing.is_empty() {
                say(
                    host,
                    format!("[farm] {arch}: PROBE NOT IN MEDIA — refusing to spend the boots"),
                )?;
                for line in missing {
                    say(
                        host,
                        format!(
                            "[farm]   {}",
                            line.as_str().unwrap_or("invalid probe error")
                        ),
                    )?;
                }
                return Ok(json!(1));
            }
        }
        say(
            host,
            format!(
                "[farm] probe-check OK: {} literal(s) in every boot image",
                require.len()
            ),
        )?;
    }
    let (sha, dirty) = git_state(root, &env)?;
    say(
        host,
        format!(
            "[farm] arches={} sha={}{}{}{}{}{}{} budget={} -> {}",
            arches.join(","),
            sha,
            if dirty { " DIRTY" } else { "" },
            if !tripwire.is_empty() {
                format!(" tripwire={tripwire:?}")
            } else {
                String::new()
            },
            if smp > 0 {
                format!(" -smp {smp}")
            } else {
                String::new()
            },
            if flag(args, "ahci") { " ahci" } else { "" },
            if flag(args, "polite") { " polite" } else { "" },
            if workers > 1 {
                format!(" workers={workers}/arch")
            } else {
                String::new()
            },
            if minutes > 0.0 {
                format!("{minutes:.0}min")
            } else {
                format!("{max_boots} boots/arch")
            },
            corpus.display()
        ),
    )?;
    fs::create_dir_all(dir.join("workers"))?;
    let work = tempfile::Builder::new()
        .prefix(&format!("{}-", std::process::id()))
        .tempdir_in(dir.join("workers"))?;
    fs::set_permissions(work.path(), fs::Permissions::from_mode(0o700))?;
    let prefix: Vec<String> = a
        .get("worker_command")
        .map(|v| serde_json::from_value(v.clone()))
        .transpose()?
        .unwrap_or_else(|| {
            vec![
                a["python"].as_str().unwrap_or("python3").into(),
                "-m".into(),
                "tests.qemu.native_worker".into(),
            ]
        });
    let cancel = Arc::new(AtomicBool::new(false));
    let owners = Arc::new(Mutex::new(BTreeSet::from([std::process::id()])));
    let cfg = Arc::new(FarmConfig {
        repo: root.to_owned(),
        env: env.clone(),
        worker_prefix: prefix,
        work: work.path().to_owned(),
        deadline,
        max_boots,
        workers,
        polite: flag(args, "polite"),
        payload: payload.clone(),
        cancel: cancel.clone(),
        owners: owners.clone(),
    });
    let (tx, rx) = mpsc::sync_channel(16);
    let mut workers = Vec::new();
    // One boot counter per distinct lane: `--arches amd64,amd64` is two more workers on the
    // same budget, not two runs numbering the same files.
    let mut claimed: BTreeMap<&String, Arc<AtomicU64>> = BTreeMap::new();
    for arch in &arches {
        let counter = claimed.entry(arch).or_default().clone();
        for worker in 1..=cfg.workers {
            let (cfg, tx, arch, counter) = (cfg.clone(), tx.clone(), arch.clone(), counter.clone());
            workers.push(thread::spawn(move || {
                arch_worker(cfg, arch, worker, counter, tx)
            }));
        }
    }
    drop(tx);
    let (mut done, mut total, mut fails) = (0, 0u64, 0u64);
    let (mut uncovered, mut uncovered_why) = (0u64, String::new());
    let mut by: BTreeMap<String, u64> = BTreeMap::new();
    // Every polite check that said "wait", by reason (the text before its detail). A soak
    // that yields its whole budget must not finish reading like a clean empty run.
    let mut yielded: BTreeMap<String, u64> = BTreeMap::new();
    let mut fatal = None;
    while done < workers.len() {
        let event = rx
            .recv()
            .map_err(|_| Error::new("farm workers closed without completion"))?;
        let result = (|| -> Result<()> {
            match event {
                Event::Finished => done += 1,
                Event::Notice(message) => say(host, &message)?,
                Event::Failed(message) => {
                    say(host, &message)?;
                    fatal = Some(message);
                    cancel.store(true, Ordering::SeqCst);
                }
                Event::Quiet { reply } => {
                    let owner_pids: Vec<u32> = owners
                        .lock()
                        .map_err(|_| Error::new("farm owner index poisoned"))?
                        .iter()
                        .copied()
                        .collect();
                    let response = host.call(
                        "host_quiet",
                        json!({"owner_pid":std::process::id(),"owner_pids":owner_pids}),
                    );
                    let why = response.and_then(|v| {
                        Ok(quiet_reason(
                            &v,
                            &owner_pids.iter().copied().collect(),
                            std::process::id(),
                        ))
                    });
                    if let Ok(Some(reason)) = &why {
                        *yielded.entry(yield_kind(reason)).or_default() += 1;
                    }
                    let _ = reply.send(why);
                }
                Event::Boot(boot) => {
                    let mut rec = sample_record(root, &boot, &sha, dirty, &env);
                    if !flag(&rec, "ok") {
                        match preserve_failure(&dir, &boot.run_dir, &rec) {
                            Ok(path) => rec["preserved"] = json!(path),
                            Err(e) => {
                                rec["preserved"] = Value::Null;
                                rec["preservation_error"] = json!(e.to_string());
                                fatal = Some(format!("cannot preserve failed boot evidence: {e}"));
                                cancel.store(true, Ordering::SeqCst);
                            }
                        }
                    }
                    append_record(&corpus, &rec)?;
                    total += 1;
                    if !flag(&rec, "ok") {
                        fails += 1;
                    }
                    let state = if flag(&rec, "ok") {
                        "ok"
                    } else if !s(&rec, "classification").is_empty() {
                        s(&rec, "classification")
                    } else {
                        s(&rec, "outcome")
                    };
                    *by.entry(state.into()).or_default() += 1;
                    if matches!(rec["special_pool"]["status"].as_str(), Some("warn" | "fail")) {
                        uncovered += 1;
                        uncovered_why = s(&rec["special_pool"], "detail").to_owned();
                    }
                    say(
                        host,
                        format!(
                            "[farm {}] boot {}: {} ({:.0}s){}{}",
                            if cfg.workers > 1 {
                                format!("{}#{}", boot.arch, boot.worker)
                            } else {
                                boot.arch.clone()
                            },
                            boot.index,
                            state,
                            boot.duration,
                            rec["stop_code"]
                                .as_str()
                                .map(|v| format!(" stop={v}"))
                                .unwrap_or_default(),
                            rec["top_symbol"]
                                .as_str()
                                .map(|v| format!(" @ {v}"))
                                .unwrap_or_default()
                        ),
                    )?;
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            fatal = Some(e.to_string());
            cancel.store(true, Ordering::SeqCst);
        }
    }
    for worker in workers {
        if worker.join().is_err() {
            fatal = Some("farm worker panicked".into());
        }
    }
    say(
        host,
        format!(
            "[farm] done: {total} boots, {fails} failures — {}",
            serde_json::to_string(&by)?
        ),
    )?;
    if uncovered > 0 {
        say(
            host,
            format!("[farm] special pool: {uncovered} of {total} boots not fully covered; the last: {uncovered_why}"),
        )?;
    }
    let yields: u64 = yielded.values().sum();
    if yields > 0 {
        say(
            host,
            format!(
                "[farm] polite: yielded {yields} checks (about {} min) — {}",
                yields / 2,
                serde_json::to_string(&yielded)?
            ),
        )?;
    }
    say(host, "[farm] report: ./vibeos-cli farm-report")?;
    if let Some(error) = fatal {
        return Err(Error::new(error));
    }
    if let Some(why) = starved(total, &yielded) {
        say(host, &why)?;
        return Ok(json!(1));
    }
    Ok(json!(0))
}

/// A yield reason without its detail: "yielding: boot slots 9/16" -> "boot slots".
fn yield_kind(reason: &str) -> String {
    let r = reason.trim_start_matches("yielding: ");
    r.split(|c: char| c == '(' || c.is_ascii_digit())
        .next()
        .unwrap_or(r)
        .trim()
        .to_owned()
}

/// A run that booted nothing because it yielded is a FAILED run, named as such: with a
/// broker that errors forever, a polite soak used to end `done: 0 boots, 0 failures`.
fn starved(boots: u64, yielded: &BTreeMap<String, u64>) -> Option<String> {
    (boots == 0 && !yielded.is_empty()).then(|| {
        format!(
            "[farm] STARVED: 0 boots; every check yielded ({}). Nothing was soaked.",
            yielded
                .iter()
                .map(|(k, n)| format!("{k} x{n}"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}
pub fn report(a: &Value, host: &mut dyn Host) -> Result<Value> {
    let args = a.get("args").unwrap_or(a);
    let env = env_map(a)?;
    let corpus = a
        .get("corpus")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| farm_dir(a, &env).join("corpus.jsonl"));
    if !corpus.is_file() {
        say(
            host,
            format!(
                "no corpus at {} — run `vibeos-cli farm` first",
                corpus.display()
            ),
        )?;
        return Ok(json!(1));
    }
    let since = s(args, "since");
    let sha = s(args, "sha");
    let mut records = Vec::new();
    for line in text(&corpus)?.lines() {
        let Ok(r) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if !since.is_empty() && s(&r, "ts") < since {
            continue;
        }
        if !sha.is_empty() && s(&r, "sha") != sha {
            continue;
        }
        records.push(r);
    }
    if records.is_empty() {
        say(host, "no records match")?;
        return Ok(json!(1));
    }
    let fails: Vec<&Value> = records.iter().filter(|r| !flag(r, "ok")).collect();
    say(
        host,
        format!(
            "corpus: {} boots, {} failures ({:.1}%)",
            records.len(),
            fails.len(),
            100.0 * fails.len() as f64 / records.len() as f64
        ),
    )?;
    let mut per_arch: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for r in &records {
        per_arch
            .entry(
                if s(r, "arch").is_empty() {
                    "?"
                } else {
                    s(r, "arch")
                }
                .into(),
            )
            .or_default()
            .push(r);
    }
    for (arch, rs) in per_arch {
        let bad = rs.iter().filter(|r| !flag(r, "ok")).count();
        say(
            host,
            format!(
                "  {arch}: {} boots, {bad} failures ({:.1}%)",
                rs.len(),
                100.0 * bad as f64 / rs.len() as f64
            ),
        )?;
    }
    let mut families: Vec<((String, String, String, String), Vec<&Value>)> = Vec::new();
    for r in fails {
        let choose = |key: &str, default: &str| {
            if s(r, key).is_empty() {
                default.to_owned()
            } else {
                s(r, key).to_owned()
            }
        };
        let key = (
            choose("arch", "?"),
            choose("classification", &choose("outcome", "?")),
            choose("stop_code", "-"),
            choose("top_symbol", "-")
                .split('+')
                .next()
                .unwrap_or("-")
                .into(),
        );
        if let Some((_, rows)) = families.iter_mut().find(|(k, _)| k == &key) {
            rows.push(r);
        } else {
            families.push((key, vec![r]));
        }
    }
    families.sort_by_key(|(_, rs)| std::cmp::Reverse(rs.len()));
    if !families.is_empty() {
        say(host, "\nfailure families (most frequent first):")?;
        for ((arch, class, stop, symbol), rows) in families {
            let last = rows.last().unwrap();
            say(
                host,
                format!(
                    "  {:3}x  {arch:6} {class:14} stop={stop:12} {symbol}",
                    rows.len()
                ),
            )?;
            if let Some(symbols) = last["symbols"].as_array() {
                for value in symbols.iter().take(3) {
                    say(host, format!("          {}", value.as_str().unwrap_or("")))?;
                }
            }
            say(
                host,
                format!(
                    "          latest: {}",
                    last["preserved"]
                        .as_str()
                        .or_else(|| last["run_dir"].as_str())
                        .unwrap_or("None")
                ),
            )?;
        }
    }
    let mut trips: Vec<((String, String), Vec<&Value>)> = Vec::new();
    for r in &records {
        for kind in ["lockdep", "cswitch"] {
            if r[format!("{kind}_hits")].as_u64().unwrap_or(0) > 0 {
                let key = (
                    if s(r, "arch").is_empty() {
                        "?"
                    } else {
                        s(r, "arch")
                    }
                    .into(),
                    kind.into(),
                );
                if let Some((_, rows)) = trips.iter_mut().find(|(k, _)| k == &key) {
                    rows.push(r);
                } else {
                    trips.push((key, vec![r]));
                }
            }
        }
    }
    trips.sort_by_key(|(_, rows)| std::cmp::Reverse(rows.len()));
    if !trips.is_empty() {
        say(
            host,
            "\ntripwire hits (on green + failed boots — detector fired):",
        )?;
        for ((arch, kind), rows) in trips {
            let hits: u64 = rows
                .iter()
                .map(|r| r[format!("{kind}_hits")].as_u64().unwrap_or(0))
                .sum();
            let last = rows.last().unwrap();
            say(
                host,
                format!(
                    "  {:3} boots {arch:6} {kind:8} {hits} total hits",
                    rows.len()
                ),
            )?;
            if let Some(lines) = last["census_lines"].as_array() {
                for value in lines.iter().take(3) {
                    say(host, format!("          {}", value.as_str().unwrap_or("")))?;
                }
            }
            say(
                host,
                format!(
                    "          latest: {}",
                    last["preserved"]
                        .as_str()
                        .or_else(|| last["run_dir"].as_str())
                        .unwrap_or("None")
                ),
            )?;
        }
    }
    Ok(json!(0))
}
pub fn dispatch(root: &Path, request: &Value, host: &mut dyn Host) -> Result<Value> {
    let a = request.get("kwargs").unwrap_or(request);
    match s(request, "op") {
        "farm_run" => run(root, a, host),
        "farm_host_quiet" => host_quiet_facts(root, &env_map(a)?),
        "farm_report" => report(a, host),
        "farm_extract_evidence" => Ok(extract_evidence(
            Path::new(s(a, "run_dir")),
            &serde_json::from_value::<Vec<String>>(
                a.get("salient").cloned().unwrap_or_else(|| json!([])),
            )?,
        )),
        "farm_preserve_failure" => {
            let env = env_map(a)?;
            Ok(json!(preserve_failure(
                &farm_dir(a, &env),
                Path::new(s(a, "run_dir")),
                a.get("record").ok_or("missing farm record")?
            )?))
        }
        "farm_append" => {
            let env = env_map(a)?;
            append_record(
                &a.get("corpus")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| farm_dir(a, &env).join("corpus.jsonl")),
                a.get("record").ok_or("missing farm record")?,
            )?;
            Ok(Value::Null)
        }
        "farm_git_state" => Ok(json!(git_state(root, &env_map(a)?)?)),
        _ => Err(Error::new(format!(
            "unknown farm operation {}",
            s(request, "op")
        ))),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_kept_hang_keeps_its_cpu_sample() {
        let tmp = tempfile::tempdir().unwrap();
        let run = tmp.path().join("run");
        fs::create_dir_all(run.join("boot0")).unwrap();
        fs::write(run.join("full.log"), "log").unwrap();
        fs::write(run.join("boot0").join("hang-cpustate.txt"), "CPU0 pc=smss").unwrap();
        let rec = json!({"ts":"t","arch":"amd64-bios","classification":"HANG_TIMEOUT"});
        let dst = super::preserve_failure(&tmp.path().join("farm"), &run, &rec).unwrap();
        assert_eq!(fs::read_to_string(dst.join("boot0-hang-cpustate.txt")).unwrap(), "CPU0 pc=smss");
    }

    #[test]
    fn bios_lane_survives_and_boots_bios_with_nvme() {
        assert_eq!(super::farm_lane("amd64-bios"), "amd64-bios");
        assert_eq!(super::farm_lane("amd64-uefi"), "amd64");
        let env = BTreeMap::new();
        let (arch, boot, extra) = super::boot_request("amd64-bios", &env);
        assert_eq!((arch.as_str(), boot.as_str()), ("amd64", Some("amd64-bios")));
        assert_eq!(extra["VIBEOS_QEMU_NVME"], "1");
        let off = BTreeMap::from([("VIBEOS_QEMU_NVME".to_string(), "0".to_string())]);
        assert!(super::boot_request("amd64-bios", &off).2.get("VIBEOS_QEMU_NVME").is_none());
        let (arch, boot, extra) = super::boot_request("amd64", &env);
        assert_eq!((arch.as_str(), boot.as_str()), ("amd64", Some("amd64-uefi")));
        assert_eq!(extra, json!({}));
    }

    use super::*;
    #[test]
    fn i386_is_refused_before_any_boot() {
        let tmp = tempfile::tempdir().unwrap();
        for arches in ["i386", "amd64,i386-uefi"] {
            let args = json!({"args": {"arches": arches, "boots": 1}});
            let error = run(tmp.path(), &args, &mut Output(Vec::new())).unwrap_err();
            assert!(error.to_string().contains("i386 no longer boots"), "{error}");
        }
    }
    struct Output(Vec<String>);
    impl Host for Output {
        fn call(&mut self, op: &str, args: Value) -> Result<Value> {
            if op != "print" {
                return Err(format!("unexpected callback {op}").into());
            }
            self.0.push(s(&args, "text").into());
            Ok(Value::Null)
        }
    }
    #[test]
    fn a_payload_serial_names_the_stop_code_and_fault_symbol() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join("full.log"), "pytest ran\n").unwrap();
        fs::create_dir_all(t.path().join("payload")).unwrap();
        fs::write(
            t.path().join("payload/amd64_serial.log"),
            "x\nBUGCHECK: 0x0000000a\n*** TrapFrame.Rip = netstack!tcp_input+0x40\n",
        )
        .unwrap();
        let ev = extract_evidence(t.path(), &[]);
        assert_eq!(ev["stop_code"], "0x0000000A", "{ev}");
        assert!(
            ev["top_symbol"].as_str().unwrap_or("").contains("netstack"),
            "{ev}"
        );
    }

    #[test]
    fn evidence_prefers_faulting_instruction_and_is_durable() {
        let d = tempfile::tempdir().unwrap();
        let run = d.path().join("run");
        fs::create_dir(&run).unwrap();
        fs::write(run.join("full.log"),"*** BUGCHECK: 0x0000001e\n*** P3 = innocent.sys+0x20\n*** TrapFrame.Rip = culprit.sys+0x10\n").unwrap();
        fs::write(run.join("guest_serial.log"), "serial evidence").unwrap();
        let ev = extract_evidence(&run, &[]);
        assert_eq!(ev["stop_code"], "0x0000001E");
        assert_eq!(ev["top_symbol"], "culprit.sys+0x10");
        let record =
            json!({"classification":"BUGCHECK","outcome":"bugcheck","ts":"test","arch":"arm64"});
        let kept = preserve_failure(&d.path().join("farm"), &run, &record).unwrap();
        assert_eq!(
            fs::read(kept.join("guest_serial.log")).unwrap(),
            b"serial evidence"
        );
    }
    #[test]
    fn a_payload_boots_serial_is_preserved_with_its_failure() {
        let d = tempfile::tempdir().unwrap();
        let run = d.path().join("run");
        fs::create_dir_all(run.join("payload")).unwrap();
        fs::write(run.join("full.log"), "payload suite (usbstorm) FAILED\n").unwrap();
        fs::write(
            run.join("payload/amd64-bios_serial.log"),
            "*** BUGCHECK: 0x000000FE (0x00000000000d0b1e, ...)\n",
        )
        .unwrap();
        fs::write(run.join("payload/pytest.log"), "1 failed").unwrap();
        fs::write(run.join("payload/amd64-bios_launch.json"), "{}").unwrap();
        let record =
            json!({"classification":"BUGCHECK","outcome":"payload_fail","ts":"t","arch":"amd64-bios"});
        let kept = preserve_failure(&d.path().join("farm"), &run, &record).unwrap();
        assert!(fs::read_to_string(kept.join("payload-amd64-bios_serial.log"))
            .unwrap()
            .contains("0x00000000000d0b1e"));
        assert!(kept.join("payload-pytest.log").is_file());
        assert!(!kept.join("payload-amd64-bios_launch.json").exists());
    }
    #[test]
    fn a_green_boot_with_special_pool_unarmed_is_recorded_as_a_failure() {
        let d = tempfile::tempdir().unwrap();
        let log = d.path().join("serial.log");
        let env = BTreeMap::from([("VIBEOS_TRIPWIRE".to_string(), "SPECIALPOOL=*".to_string())]);
        let record = |serial: &str| {
            fs::write(&log, serial).unwrap();
            let boot = Boot {
                arch: "amd64".into(),
                worker: 0,
                index: 1,
                result: json!({"ok":true,"serial_log":log}),
                run_dir: d.path().into(),
                duration: 1.0,
                log: log.clone(),
            };
            sample_record(Path::new("/nonexistent"), &boot, "sha", false, &env)
        };
        let unarmed = record("shell ready\n");
        assert_eq!(unarmed["ok"], false);
        assert_eq!(unarmed["classification"], "SPECIALPOOL_NOT_ARMED");
        let partial = record(
            "[TRIPWIRE] special pool ACTIVE (routing verified)\n\
             [TRIPWIRE] special pool holds 80666 allocations\n\
             [TRIPWIRE] special pool MISS: memory low (4 so far; tag Desk, 64 bytes)\n",
        );
        assert_eq!(partial["ok"], true);
        assert_eq!(partial["special_pool"]["status"], "warn");
        let refused = record(
            "[TRIPWIRE] ERROR: unknown tripwire token 'NETSTACK=NDIS' (ignored)\n\
             [TRIPWIRE] special pool ACTIVE (routing verified)\n\
             [TRIPWIRE] special pool holds 80666 allocations\n",
        );
        assert_eq!(refused["ok"], false);
        assert_eq!(refused["classification"], "TRIPWIRE_REFUSED");
    }
    #[test]
    fn report_separates_tripwire_signals_from_red_boots() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("corpus.jsonl");
        append_record(&p,&json!({"arch":"amd64","ok":true,"lockdep_hits":2,"census_lines":["ABBA"],"run_dir":"good"})).unwrap();
        append_record(&p,&json!({"arch":"arm64","ok":false,"classification":"BUGCHECK","stop_code":"0x1E","top_symbol":"kernel+0x1","run_dir":"bad"})).unwrap();
        let mut host = Output(Vec::new());
        assert_eq!(
            report(&json!({"farm_dir":d.path(),"args":{}}), &mut host).unwrap(),
            0
        );
        let output = host.0.join("\n");
        assert!(output.contains("2 boots, 1 failures"));
        assert!(output.contains("tripwire hits"));
        assert!(output.contains("2 total hits"));
        assert!(output.contains("BUGCHECK"));
    }
}

/// `--polite` yields boot slots to another agent's boots only past this share of the pool
/// (percent). The intent is "give way to gates and builds", not "run only on an idle host":
/// yielding to ANY other boot starved a 480-minute amd64-bios soak to 0 boots in 77 minutes
/// on a day fleet that is never without one smoke (2026-12-04).
pub const POLITE_BOOT_SHARE_PCT: u64 = 50;

/// What a `farm --polite` worker reads before each boot, from one place for both hosts (the
/// native controller's `host_quiet` and the Python runner's): the land lock, boot permits
/// held by others and the pool size, and the host-jobs broker's queue (state and class of
/// each job). An unreadable broker is reported, not skipped: `quiet_reason` then yields.
pub fn host_quiet_facts(repo: &Path, env: &BTreeMap<String, String>) -> Result<Value> {
    let dir = crate::cli_front::hostlock_dir(env);
    let leases = crate::cli_front::boot_leases(env)?;
    let jobs = vibeos_build::build_policy::policy_dir(repo)
        .and_then(|policy| vibeos_build::build_policy::host_jobs_status_at(repo, env, &policy));
    let (jobs, jobs_error) = match jobs {
        Ok(state) => (
            state["jobs"]
                .as_array()
                .map(|rows| {
                    rows.iter()
                        .map(|r| json!({"state": r["state"], "job_class": r["job_class"]}))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
            Value::Null,
        ),
        Err(e) => (Vec::new(), json!(e.message)),
    };
    Ok(json!({
        "land_holder": crate::cli_front::land_holder(&dir),
        "foreign_boot_holders": crate::hostlock::foreign_boot_holders(&dir, 0, leases),
        "boot_leases": leases,
        "jobs": jobs,
        "jobs_error": jobs_error,
    }))
}

/// Why a polite worker must yield now, or None to boot. In order: a land holds the lock; a
/// gate is present (an `integration` job at the broker, or a boot permit marked `landing`);
/// the broker has waiters (someone's
/// build is queued for CPU); other agents hold more than POLITE_BOOT_SHARE_PCT of the boot
/// permits. One other smoke on the host is NOT a reason. Our own worker clients' permits
/// (`owners`, `owner_pid`) never count against us.
fn quiet_reason(response: &Value, owners: &BTreeSet<u32>, owner_pid: u32) -> Option<String> {
    let holder = &response["land_holder"];
    if !holder.is_null() && holder.as_object().is_some_and(|m| !m.is_empty()) {
        return Some(format!("yielding: a land is gating ({})", s(holder, "kind")));
    }
    if let Some(e) = response["jobs_error"].as_str() {
        return Some(format!("yielding: cannot read the host-jobs broker ({e})"));
    }
    let empty = Vec::new();
    let jobs = response["jobs"].as_array().unwrap_or(&empty);
    let gate_jobs = jobs.iter().filter(|j| j["job_class"] == "integration").count();
    let gate_boots = response["foreign_boot_holders"]
        .as_array()
        .map_or(0, |h| h.iter().filter(|m| m["landing"] == true).count());
    if gate_jobs + gate_boots > 0 {
        return Some(format!(
            "yielding: gate present ({gate_jobs} integration jobs, {gate_boots} landing boots)"
        ));
    }
    let waiting = jobs
        .iter()
        .filter(|j| !matches!(j["state"].as_str(), Some("active" | "granted")))
        .count();
    if waiting > 0 {
        return Some(format!("yielding: host-jobs broker queue ({waiting} waiting)"));
    }
    let other = response["foreign_boot_holders"]
        .as_array()
        .map(|holders| {
            holders
                .iter()
                .filter(|meta| {
                    let pid = meta
                        .get("client_pid")
                        .and_then(Value::as_u64)
                        .or_else(|| meta.get("pid").and_then(Value::as_u64));
                    pid != Some(owner_pid as u64)
                        && !pid.is_some_and(|p| owners.contains(&(p as u32)))
                })
                .count() as u64
        })
        .unwrap_or(0);
    let total = response["boot_leases"].as_u64().unwrap_or(0);
    if other * 100 > total * POLITE_BOOT_SHARE_PCT {
        return Some(format!("yielding: boot slots {other}/{total}"));
    }
    None
}
#[cfg(test)]
mod quiet_controls {
    use super::*;
    /// The facts host_quiet_facts reports, with a 16-permit pool and nothing else going on.
    fn facts(extra: Value) -> Value {
        let mut v = json!({"land_holder":{},"foreign_boot_holders":[],"boot_leases":16,"jobs":[],"jobs_error":null});
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    }
    fn boots(n: usize) -> Value {
        json!((0..n).map(|i| json!({"pid": 1000 + i})).collect::<Vec<_>>())
    }
    #[test]
    fn a_land_a_gate_or_a_queued_build_makes_a_polite_farm_yield() {
        let own = BTreeSet::from([12, 13]);
        let why = |extra| quiet_reason(&facts(extra), &own, 11);
        assert!(why(json!({"land_holder":{"kind":"land"}})).unwrap().contains("a land is gating"));
        assert_eq!(
            why(json!({"jobs":[{"state":"active","job_class":"integration"}]})).unwrap(),
            "yielding: gate present (1 integration jobs, 0 landing boots)"
        );
        assert_eq!(
            why(json!({"foreign_boot_holders":[{"pid":5,"landing":true}]})).unwrap(),
            "yielding: gate present (0 integration jobs, 1 landing boots)"
        );
        assert_eq!(
            why(json!({"jobs":[{"state":"active","job_class":"interactive"},{"state":"queued","job_class":"interactive"}]}))
                .unwrap(),
            "yielding: host-jobs broker queue (1 waiting)"
        );
        assert!(why(json!({"jobs_error":"host-jobs status failed"})).unwrap().contains("cannot read"));
    }
    #[test]
    fn other_boots_only_count_past_half_the_pool() {
        let own = BTreeSet::from([12, 13]);
        let why = |n| quiet_reason(&facts(json!({"foreign_boot_holders": boots(n)})), &own, 11);
        // The 2026-12-04 starvation: one other smoke used to be enough to wait forever.
        assert_eq!(why(1), None);
        assert_eq!(why(8), None);
        assert_eq!(why(9).unwrap(), "yielding: boot slots 9/16");
        // Active builds that nobody is queued behind are not a reason either.
        assert_eq!(
            quiet_reason(
                &facts(json!({"jobs":[{"state":"active","job_class":"interactive"},{"state":"granted","job_class":"background"}]})),
                &own,
                11
            ),
            None
        );
    }
    #[test]
    fn a_soak_that_only_yielded_is_starved_not_clean() {
        assert_eq!(yield_kind("yielding: boot slots 9/16"), "boot slots");
        assert_eq!(yield_kind("yielding: gate present (1 integration jobs, 0 landing boots)"), "gate present");
        assert_eq!(yield_kind("yielding: host-jobs broker queue (2 waiting)"), "host-jobs broker queue");
        let mut y = BTreeMap::new();
        assert_eq!(starved(0, &y), None);
        y.insert("cannot read the host-jobs broker".to_owned(), 960);
        assert!(starved(0, &y).unwrap().contains("STARVED: 0 boots"));
        assert_eq!(starved(3, &y), None);
    }
    #[test]
    fn our_own_worker_clients_never_count_against_us() {
        let own = BTreeSet::from([12]);
        // Nine permits, but one is our own worker's (client_pid 12): 8 of 16 foreign.
        let mut held: Vec<Value> = (0..8).map(|i| json!({"pid": 2000 + i})).collect();
        held.push(json!({"pid": 999, "client_pid": 12}));
        assert_eq!(quiet_reason(&facts(json!({"foreign_boot_holders": held})), &own, 11), None);
        // A permit with no owner metadata is someone else's.
        let mut held: Vec<Value> = (0..8).map(|i| json!({"pid": 2000 + i})).collect();
        held.push(json!({}));
        assert!(quiet_reason(&facts(json!({"foreign_boot_holders": held})), &own, 11).is_some());
    }
    #[test]
    fn a_payload_farm_asks_its_worker_for_a_payload_boot() {
        let d = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::sync_channel(8);
        // The "worker" keeps a copy of its request and publishes nothing.
        let cfg = Arc::new(FarmConfig {
            repo: d.path().into(),
            env: BTreeMap::new(),
            worker_prefix: vec![
                "sh".into(),
                "-c".into(),
                "cp \"$2\" \"$2.seen\"".into(),
                "sh".into(),
            ],
            work: d.path().into(),
            deadline: Instant::now() + Duration::from_secs(60),
            max_boots: 1,
            workers: 1,
            polite: false,
            payload: "chrome".into(),
            cancel: Arc::new(AtomicBool::new(false)),
            owners: Arc::new(Mutex::new(BTreeSet::new())),
        });
        arch_worker(cfg, "amd64".into(), 1, Arc::default(), tx);
        let seen: Value =
            serde_json::from_slice(&fs::read(d.path().join("amd64-1.request.json.seen")).unwrap())
                .unwrap();
        assert_eq!(seen["op"], "smoke_payload_boot");
        assert_eq!(seen["kwargs"]["payload"], "chrome");
        // No published result: the boot is a FARM_ERROR, never a silent pass.
        match rx.recv().unwrap() {
            Event::Boot(b) => assert_eq!(b.result["classification"], "FARM_ERROR"),
            _ => panic!("expected the boot's event first"),
        }
    }

    #[test]
    fn an_archs_workers_share_its_boot_budget_and_never_reuse_a_file_stem() {
        let d = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::sync_channel(64);
        let cfg = Arc::new(FarmConfig {
            repo: d.path().into(),
            env: BTreeMap::new(),
            // Keeps its request and publishes nothing: every boot is a FARM_ERROR record.
            worker_prefix: vec![
                "sh".into(),
                "-c".into(),
                "cp \"$2\" \"$2.seen\"".into(),
                "sh".into(),
            ],
            work: d.path().into(),
            deadline: Instant::now() + Duration::from_secs(60),
            max_boots: 7,
            workers: 3,
            polite: false,
            payload: String::new(),
            cancel: Arc::new(AtomicBool::new(false)),
            owners: Arc::new(Mutex::new(BTreeSet::new())),
        });
        let claimed = Arc::new(AtomicU64::new(0));
        let threads: Vec<_> = (1..=3)
            .map(|w| {
                let (cfg, tx, claimed) = (cfg.clone(), tx.clone(), claimed.clone());
                thread::spawn(move || arch_worker(cfg, "amd64".into(), w, claimed, tx))
            })
            .collect();
        drop(tx);
        for t in threads {
            t.join().unwrap();
        }
        let (mut indices, mut finished) = (Vec::new(), 0);
        for e in rx.iter() {
            match e {
                Event::Boot(b) => {
                    assert!((1..=3).contains(&b.worker));
                    indices.push(b.index);
                }
                Event::Finished => finished += 1,
                _ => {}
            }
        }
        indices.sort();
        assert_eq!(
            indices,
            (1..=7).collect::<Vec<u64>>(),
            "the arch's budget, once each"
        );
        assert_eq!(finished, 3);
        let seen = fs::read_dir(d.path())
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".seen")
            })
            .count();
        assert_eq!(seen, 7, "one request file per boot, none overwritten");
    }

    #[test]
    fn expired_worker_never_requests_permission_or_launches_a_boot() {
        let d = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::sync_channel(4);
        let cfg = Arc::new(FarmConfig {
            repo: d.path().into(),
            env: BTreeMap::new(),
            worker_prefix: vec!["/must-never-launch".into()],
            work: d.path().into(),
            deadline: Instant::now() - Duration::from_secs(1),
            max_boots: 5,
            workers: 1,
            polite: true,
            payload: String::new(),
            cancel: Arc::new(AtomicBool::new(false)),
            owners: Arc::new(Mutex::new(BTreeSet::new())),
        });
        arch_worker(cfg, "arm64".into(), 1, Arc::default(), tx);
        assert!(matches!(rx.recv().unwrap(), Event::Finished));
        assert!(rx.try_recv().is_err());
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
    }
}
