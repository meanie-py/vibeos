//! `vibeos-cli checkpoint capture|run|inspect|verify` in the native front door
//! (`tests/qemu/cli/checkpoint.py` + `checkpoint_verify.py`): durable VM snapshots, distinct
//! from deterministic record/replay.
//!
//! The bundle format, media validation, the QEMU-side snapshot operations and the watch were
//! already native (`checkpoint.rs`); this drives one VM through an in-process `VmManager`,
//! so launches keep the native admission, transport, process ownership and cleanup. Bundles
//! own their media; attempts only write private copies. No restore path consults today's
//! boot images or silently boots from scratch after a load error.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Error, Result};

use crate::cli_run::{Run, Stage};

const FAIL_PATTERN: &str = r"(?i)BUGCHECK|KeBugCheckEx|panicked at|RUST_PANIC";
const REFUSED_ENV: [&str; 13] = [
    "VIBEOS_QEMU_RR", "VIBEOS_QEMU_GIC", "VIBEOS_QEMU_SMMU", "VIBEOS_QEMU_USB_DISK",
    "VIBEOS_QEMU_NVME", "VIBEOS_QEMU_NVME_BRIDGE", "VIBEOS_QEMU_XHCI", "VIBEOS_QEMU_XHCI_MSI",
    "VIBEOS_QEMU_CPU", "VIBEOS_QEMU_HEADLESS", "VIBEOS_QEMU_BOOT_NVME", "VIBEOS_QEMU_EXTRA_ARGS",
    "VIBEOS_QEMU_NO_SCRATCH",
];

fn err(m: impl Into<String>) -> Error {
    Error::new(m.into())
}

fn expanduser(p: &str) -> PathBuf {
    match p.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(rest.trim_start_matches('/'))
        }
        _ => PathBuf::from(p),
    }
}

/// `Path.expanduser().resolve()` (non-strict): absolute, symlinks resolved as far as the
/// path exists.
pub(crate) fn py_resolve(p: &str) -> PathBuf {
    let expanded = expanduser(p);
    let abs = if expanded.is_absolute() {
        expanded
    } else {
        std::env::current_dir().unwrap_or_default().join(expanded)
    };
    let mut tail = Vec::new();
    let mut head = abs.as_path();
    loop {
        if let Ok(c) = std::fs::canonicalize(head) {
            return tail.iter().rev().fold(c, |acc: PathBuf, part| acc.join(part));
        }
        match (head.parent(), head.file_name()) {
            (Some(parent), Some(name)) => {
                tail.push(name.to_owned());
                head = parent;
            }
            _ => return abs,
        }
    }
}

fn inside(path: &Path, root: &Path) -> bool {
    path == root || path.starts_with(root)
}

/// `QemuVM(get_arch_config(variant), work_dir)`'s request: the native arch config, with its
/// timeouts as overrides read as UP timeouts, owned by this process. The caller adds the
/// backend, windows config and the launch options.
pub(crate) fn arch_request(repo: &Path, variant: &str, work: &Path, env: &Environment) -> Result<Value> {
    let td = tempfile::Builder::new().prefix("vibeos-config-").tempdir()?;
    let mut vms = crate::vm::VmManager::default();
    let cfg = vms.handle(repo, &json!({"op": "vm_arch_config",
        "kwargs": {"arch": variant, "work_dir": td.path(), "env": env}}))?;
    let keys = ["boot_marker", "boot_timeout", "qmp_timeout", "min_boot_bytes",
                "desktop_settle_seconds", "hang_silence_seconds", "required_milestones"];
    let overrides: serde_json::Map<String, Value> = keys.iter().map(|k| ((*k).to_owned(), cfg[*k].clone())).collect();
    Ok(json!({
        "arch": variant, "work_dir": work, "env": env, "memory": cfg["memory"],
        "temp_disk": cfg.get("temp_disk").cloned().unwrap_or(json!(true)), "overrides": overrides,
        "timeout_is_up": true, "owner_pid": std::process::id(),
    }))
}

/// One VM in an in-process manager: Python's `QemuVM` over its native session.
pub(crate) struct Vm {
    repo: PathBuf,
    vms: crate::vm::VmManager,
    id: u64,
    pub(crate) handles: Value,
    backend: String,
    work_dir: PathBuf,
    arch: String,
    stopped: bool,
}

impl Vm {
    pub(crate) fn create(repo: &Path, request: Value, backend: &str, work_dir: &Path, arch: &str) -> Result<Self> {
        let mut vms = crate::vm::VmManager::default();
        let created = vms.handle(repo, &json!({"op": "vm_create", "kwargs": request}))?;
        Ok(Self {
            repo: repo.to_path_buf(),
            id: created["id"].as_u64().ok_or("vm_create returned no id")?,
            handles: created["handles"].clone(),
            vms,
            backend: backend.into(),
            work_dir: work_dir.to_path_buf(),
            arch: arch.into(),
            stopped: false,
        })
    }

    pub(crate) fn call(&mut self, op: &str, mut kwargs: Value) -> Result<Value> {
        if !kwargs.is_object() {
            kwargs = json!({});
        }
        kwargs["id"] = json!(self.id);
        self.vms.handle(&self.repo, &json!({"op": format!("vm_{op}"), "kwargs": kwargs}))
    }

    pub(crate) fn start(&mut self) -> Result<()> {
        self.handles = self.call("start", json!({}))?;
        Ok(())
    }

    fn qmp(&mut self, command: &str, arguments: Value) -> Result<Value> {
        self.call("qmp_execute", json!({"command": command, "arguments": arguments}))
    }

    fn staging_or_work(&self) -> PathBuf {
        self.handles["staging"].as_str().filter(|s| !s.is_empty()).map_or_else(|| self.work_dir.clone(), PathBuf::from)
    }

    pub(crate) fn stop(&mut self) -> Result<()> {
        if self.stopped {
            return Ok(());
        }
        self.stopped = true;
        let r = self.call("stop", json!({}));
        let _ = self.vms.handle(&self.repo, &json!({"op": "vm_close", "kwargs": {"id": self.id}}));
        r.map(|_| ())
    }
}

impl Drop for Vm {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// A small GDB remote client for stopped physical-memory probes only.
struct Probe(TcpStream);

impl Probe {
    fn open(vm: &Vm) -> Result<Self> {
        let port = vm.handles["gdb_port"].as_u64().ok_or_else(|| err("Verification requires a GDB port"))?;
        let host = vm.handles["gdb_host"].as_str().unwrap_or("127.0.0.1");
        let addr = std::net::ToSocketAddrs::to_socket_addrs(&(host, port as u16))?
            .next()
            .ok_or_else(|| err(format!("cannot resolve GDB host {host}")))?;
        let s = TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
        s.set_read_timeout(Some(Duration::from_secs(10)))?;
        s.set_write_timeout(Some(Duration::from_secs(10)))?;
        Ok(Self(s))
    }

    fn byte(&mut self) -> Result<Option<u8>> {
        let mut b = [0u8; 1];
        Ok(match self.0.read(&mut b)? {
            0 => None,
            _ => Some(b[0]),
        })
    }

    fn packet(&mut self, text: &str) -> Result<String> {
        let sum: u32 = text.bytes().map(u32::from).sum();
        self.0.write_all(format!("${text}#{:02x}", sum % 256).as_bytes())?;
        if self.byte()? != Some(b'+') {
            return Err(err("GDB probe packet was not acknowledged"));
        }
        if self.byte()? != Some(b'$') {
            return Err(err("GDB probe reply is malformed"));
        }
        let mut reply = Vec::new();
        loop {
            match self.byte()? {
                Some(b'#') => break,
                None => return Err(err("GDB probe connection closed")),
                Some(b) => reply.push(b),
            }
        }
        let mut checksum = Vec::new();
        while checksum.len() < 2 {
            match self.byte()? {
                Some(b) => checksum.push(b),
                None => return Err(err("GDB checksum truncated")),
            }
        }
        let want = u32::from_str_radix(&String::from_utf8_lossy(&checksum), 16)
            .map_err(|e| err(format!("GDB checksum: {e}")))?;
        if want != reply.iter().map(|b| u32::from(*b)).sum::<u32>() % 256 {
            return Err(err("GDB probe checksum mismatch"));
        }
        self.0.write_all(b"+")?;
        String::from_utf8(reply).map_err(|e| err(format!("GDB reply: {e}")))
    }

    fn physical(&mut self, enable: bool) -> Result<()> {
        if self.packet(&format!("Qqemu.PhyMemMode:{}", u8::from(enable)))? != "OK" {
            return Err(err("QEMU does not support physical-memory GDB probes"));
        }
        Ok(())
    }

    fn read(&mut self, address: u64) -> Result<String> {
        let r = self.packet(&format!("m{address:x},8"))?;
        if r.len() != 16 || !r.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(err(format!("Cannot read probe RAM at 0x{address:x}: {r}")));
        }
        Ok(r)
    }
}

/// The first scratch sector through a QMP backup, never by opening an active qcow2 behind
/// QEMU's caches.
fn disk(vm: &mut Vm) -> Result<Vec<u8>> {
    let target = vm.staging_or_work().join("verify-disk.raw");
    let blocks = vm.qmp("query-block", json!({}))?["return"].clone();
    let block = blocks.as_array().into_iter().flatten().find(|b| b["device"] == "scratch")
        .cloned().ok_or_else(|| err("Scratch block backend missing"))?;
    let size = block["inserted"]["image"]["virtual-size"].as_u64().unwrap_or(0);
    std::fs::File::create(&target)?.set_len(size)?;
    let path = if vm.backend == "windows-host" {
        crate::backend::win_path(&target)?
    } else {
        target.display().to_string()
    };
    vm.qmp("blockdev-add", json!({"node-name": "verify-target", "driver": "raw",
                                  "file": {"driver": "file", "filename": path}}))?;
    vm.qmp("blockdev-backup", json!({"job-id": "verify-copy", "device": "scratch",
        "target": "verify-target", "sync": "full", "auto-dismiss": false}))?;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let jobs = vm.qmp("query-jobs", json!({}))?["return"].clone();
        let job = jobs.as_array().into_iter().flatten().find(|j| j["id"] == "verify-copy").cloned()
            .ok_or_else(|| err("Disk verification job disappeared without a result"))?;
        if job["status"] == "concluded" {
            if let Some(e) = job.get("error").filter(|e| !e.is_null() && *e != "") {
                return Err(err(format!("Disk verification job failed: {}", e.as_str().map_or(e.to_string(), str::to_owned))));
            }
            break;
        }
        if Instant::now() >= deadline {
            return Err(err("Disk verification copy timed out"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    vm.qmp("job-dismiss", json!({"id": "verify-copy"}))?;
    vm.qmp("blockdev-del", json!({"node-name": "verify-target"}))?;
    let mut data = vec![0u8; 512];
    let n = std::fs::File::open(&target)?.read(&mut data)?;
    std::fs::remove_file(&target)?;
    if n != 512 {
        return Err(err("Disk verification copy is truncated"));
    }
    Ok(data)
}

fn stopped_wait(seconds: f64) {
    let deadline = Instant::now() + Duration::from_secs_f64(seconds);
    while Instant::now() < deadline {
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()).min(Duration::from_millis(250)));
    }
}

fn le_u64(hex: &str) -> i128 {
    (0..8).rev().fold(0i128, |acc, i| (acc << 8) | i128::from(u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap_or(0)))
}

/// Destructive round-trip proof on a PRIVATE checkpoint attempt, never the seed: RAM, the
/// writable disk, every vCPU's registers and the guest timer all roll back.
fn verify(vm: &mut Vm, manifest: &Value, pause_seconds: i64) -> Result<Value> {
    let restore = |vm: &mut Vm| vm.call("checkpoint_restore", json!({"manifest": manifest})).map(|_| ());
    restore(vm)?;
    let base_registers = vm.call("checkpoint_registers", json!({}))?;
    let base_disk = disk(vm)?;
    let shared: u64 = if vm.arch.starts_with("i386") { 0xFFDF_0000 } else { 0xFFFF_F780_0000_0000 };
    // A known data field (SharedSystemTime), never firmware code or page tables.
    let address = shared + 0x14;
    let mut probe = Probe::open(vm)?;
    probe.physical(false)?;
    let base_ram = probe.read(address)?;
    let poison = if base_ram != "a5".repeat(8) { "a5".repeat(8) } else { "5a".repeat(8) };
    if probe.packet(&format!("M{address:x},8:{poison}"))? != "OK" || probe.read(address)? != poison {
        return Err(err("RAM mutation did not take effect"));
    }
    let pattern = if base_disk == [0xa5u8; 512] { "0x5a" } else { "0xa5" };
    let reply = vm.call("qmp_hmp", json!({"command": format!("qemu-io scratch \"write -P {pattern} 0 512\"")}))?;
    if disk(vm)? == base_disk {
        return Err(err(format!("Disk mutation did not take effect: {}", reply.as_str().unwrap_or(""))));
    }
    // Keep the guest stopped while waiting.
    stopped_wait(pause_seconds as f64);
    drop(probe);
    restore(vm)?;
    let mut probe = Probe::open(vm)?;
    probe.physical(false)?;
    if probe.read(address)? != base_ram || disk(vm)? != base_disk {
        return Err(err("Snapshot did not roll back RAM and writable disk"));
    }
    if vm.call("checkpoint_registers", json!({}))? != base_registers {
        return Err(err("Snapshot did not roll back all-vCPU registers"));
    }
    // SharedUserData.InterruptTime is guest timer-maintained memory, not host wall time:
    // require a mapped, advancing value (ke.h SharedInterruptTime).
    probe.physical(false)?;
    let clock = shared + 8;
    let before = probe.read(clock)?;
    drop(probe);
    stopped_wait(pause_seconds as f64);
    let resumed = Instant::now();
    vm.qmp("cont", json!({}))?;
    std::thread::sleep(Duration::from_millis(500));
    vm.call("checkpoint_pause", json!({}))?;
    let ran = resumed.elapsed().as_secs_f64();
    let mut probe = Probe::open(vm)?;
    probe.physical(false)?;
    let after = probe.read(clock)?;
    if before == after {
        return Err(err("Guest InterruptTime did not advance; use a later capture marker"));
    }
    let guest = (le_u64(&after) - le_u64(&before)) as f64 / 10_000_000.0;
    if !(0.0 < guest && guest <= ran + 0.5) {
        return Err(err(format!("Guest interrupt time jumped {guest:.3}s during {ran:.3}s execution")));
    }
    drop(probe);
    restore(vm)?;
    let mut probe = Probe::open(vm)?;
    probe.physical(false)?;
    if probe.read(clock)? != before {
        return Err(err("Snapshot did not restore guest InterruptTime"));
    }
    Ok(json!({
        "ram_rollback": true, "disk_rollback": true, "all_vcpu_registers": true,
        "guest_interrupt_time_rollback": true, "host_pause_seconds": pause_seconds,
        "clock_before": before, "clock_after_run": after, "guest_elapsed_seconds": guest,
        "execution_seconds": ran,
    }))
}

fn finish(run: Run, repo: &Path) -> Result<u8> {
    let attempts = run.extra["attempts"].as_str().map(PathBuf::from);
    let summary = run.dir.join("summary.json");
    let rc = run.finalize(repo)?;
    if let Some(dest) = attempts {
        std::fs::copy(&summary, dest.join("summary.json"))?;
    }
    Ok(rc)
}

fn valid_name(name: &str) -> bool {
    let mut b = name.bytes();
    b.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && b.all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-'))
}

fn write_json(path: &Path, v: &Value) -> Result<()> {
    std::fs::write(path, crate::cli_front::py_json_indent(v) + "\n")?;
    Ok(())
}

/// The body of one checkpoint command; an Err becomes the failed `checkpoint` stage.
fn body(repo: &Path, env: &Environment, args: &Value, run: &mut Run, vm: &mut Option<Vm>) -> Result<Option<u8>> {
    let started = Instant::now();
    let verb = args["checkpoint_verb"].as_str().unwrap_or("");
    let root = py_resolve(args["root"].as_str().filter(|r| !r.is_empty()).unwrap_or("~/vibeos-checkpoints"));
    let cli = vibeos_build::cli_artifacts::configuration(&json!({
        "action": "load", "repo": repo, "env": env,
        "defaults": vibeos_build::cli_artifacts::defaults(),
    }))?;
    let mut windows = cli["qemu"]["windows"].clone();
    let until = args["until"].as_str().unwrap_or("");
    let fail_on = args["fail_on"].as_str().unwrap_or(FAIL_PATTERN);
    if matches!(verb, "capture" | "run") {
        if until.is_empty() {
            return Err(err("--until must not be empty"));
        }
        // The watch matches with fancy_regex, so that is the engine that must accept it.
        fancy_regex::Regex::new(fail_on).map_err(|e| err(format!("Invalid --fail-on regex: {e}")))?;
    }
    let staging_root = py_resolve(windows["staging_dir"].as_str().unwrap_or("/mnt/c/temp/vibeos-qemu"));
    if inside(&root, &staging_root) {
        return Err(err("Checkpoint store must be outside Windows temporary staging"));
    }
    if REFUSED_ENV.iter().any(|k| env.get(*k).is_some_and(|v| !v.is_empty())) {
        return Err(err("Unset RR, GIC, SMMU, USB_DISK, NVME, XHCI and EXTRA_ARGS for checkpoint commands"));
    }
    let backend = cli["qemu"]["backend"].as_str().unwrap_or("native").to_owned();
    let timeout = args["timeout"].as_f64().unwrap_or(180.0);
    let python = crate::cli_controller::python(repo, env);
    if verb == "capture" {
        let name = args["name"].as_str().unwrap_or("");
        if !valid_name(name) {
            return Err(err("Name must contain only letters, digits, _, . and -"));
        }
        let bundle = root.join(name);
        if bundle.exists() {
            return Err(err(format!("Checkpoint already exists: {}", bundle.display())));
        }
        let raw_arch = args["arch"].as_str().unwrap_or("");
        let arch = crate::smoke_run::base_arch(raw_arch);
        let stale = crate::cli_stress::staleness(repo, env, &arch)?;
        if stale["fresh"] != true || stale["media_missing"] == true {
            let reasons: Vec<&str> = stale["reasons"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            return Err(err(format!("Stale media; run vibeos-cli build: {}", reasons.join("; "))));
        }
        if (backend == "windows-host" && windows["accel"] != "tcg") || (backend == "native" && arch != "arm64") {
            return Err(err("Capture requires Windows TCG or native ARM64 TCG"));
        }
        let smp = args["smp"].as_i64().unwrap_or(1);
        let variant = crate::smoke_run::vm_arch(raw_arch)?;
        let work = run.dir.join("capture");
        let mut vm_env = env.clone();
        vm_env.insert("VIBEOS_QEMU_SMP".into(), smp.to_string());
        vm_env.insert("VIBEOS_TEST_PYTHON".into(), python.clone());
        let mut request = arch_request(repo, &variant, &work, &vm_env)?;
        for (k, v) in [("backend", json!(backend)), ("windows", windows.clone()), ("gdb", json!(false)),
                       ("gdb_wait", json!(false)), ("serial_log", json!(run.dir.join("serial.log"))),
                       ("serial_file", json!(false)), ("capture_restrict_network", json!(true)),
                       ("retain_staging", json!(false))] {
            request[k] = v;
        }
        let v = vm.insert(Vm::create(repo, request, &backend, &work, &variant)?);
        v.start()?;
        let outcome = v.call("checkpoint_watch", json!({"until": until, "fail": fail_on, "timeout": timeout,
                                                       "log": run.dir.join("window.log")}))?;
        if outcome != "reached-marker" {
            return Err(err(format!("Capture marker not reached: {}", outcome.as_str().unwrap_or(""))));
        }
        let head = vibeos_build::ops::api(repo, &json!({"op": "provenance_git_head", "kwargs": {"repo": repo}}))?;
        let metadata_path = run.dir.join("capture.json");
        std::fs::write(&metadata_path, crate::cli_winref::ordered_json(&[
            ("commit", head), ("capture_marker", json!(until)), ("smp", json!(smp)),
            ("source_run", json!(run.dir)),
        ]) + "\n")?;
        let mut extras = serde_json::Map::new();
        extras.insert("capture.json".into(), json!(metadata_path));
        extras.insert("capture-serial.log".into(), json!(run.dir.join("window.log")));
        let mut symbols: Vec<PathBuf> = std::fs::read_dir(repo.join("qemu")).into_iter().flatten().flatten()
            .map(|e| e.path())
            .filter(|p| p.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n.starts_with(&format!("symbols-{arch}")) && n.ends_with(".tsv")
            }))
            .collect();
        symbols.sort();
        for s in symbols {
            extras.insert(s.file_name().unwrap().to_string_lossy().into_owned(), json!(s));
        }
        for rel in ["ntoskrnl/ntoskrnl.exe", "ntoskrnl/ntkrnlmp/ntkrnlmp.exe", "hal/hal/hal.dll", "hal/halmp/halmp.dll"] {
            let source = repo.join(format!("build-{arch}")).join(rel);
            if source.is_file() {
                extras.insert(source.file_name().unwrap().to_string_lossy().into_owned(), json!(source));
            }
        }
        v.call("checkpoint_export", json!({"destination": bundle, "parent": null, "extras": extras}))?;
        run.extra["checkpoint"] = json!(bundle);
    } else {
        let gdb = args["gdb"] == true;
        let repeat = args["repeat"].as_i64().unwrap_or(1);
        if verb == "run" && gdb && repeat != 1 {
            return Err(err("Use one attempt per --gdb run; disconnect before starting another run. \
                Loading with an attached debugger crashed Windows ARM64 QEMU during verification."));
        }
        // `(raw if raw.is_dir() else root / raw).resolve()`, raw being the expanded argument.
        let given = expanduser(args["bundle"].as_str().unwrap_or(""));
        let bundle = if given.is_dir() { py_resolve(&given.display().to_string()) }
                     else { py_resolve(&root.join(&given).display().to_string()) };
        if inside(&bundle, &staging_root) {
            return Err(err("Checkpoint bundle is inside temporary Windows staging"));
        }
        let manifest = crate::checkpoint::dispatch(repo, &json!({"op": "checkpoint_load", "kwargs": {"bundle": bundle}}))?;
        run.extra["checkpoint"] = json!(bundle);
        if verb == "inspect" {
            run.extra["manifest"] = manifest.clone();
            let detail = format!("{}, {} vCPUs; media and QEMU identity verified",
                manifest["config"]["arch"].as_str().unwrap_or(""), manifest["vcpus"]);
            run.add(Stage::new("inspect", "ok", detail));
            return Ok(Some(0));
        }
        windows["accel"] = json!("tcg");
        let attempts = bundle.join("attempts");
        if let Err(e) = std::fs::create_dir(&attempts) {
            if e.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(e.into());
            }
        }
        let session = tempfile::Builder::new().prefix("run-").tempdir_in(&attempts)?.keep();
        run.extra["attempts"] = json!(session);
        let work = session.join("vm");
        let mut request = manifest["config"].clone();
        let mut vm_env = env.clone();
        vm_env.insert("VIBEOS_TEST_PYTHON".into(), python.clone());
        for (k, val) in [
            ("work_dir", json!(work)), ("backend", manifest["backend"].clone()), ("windows", windows.clone()),
            ("gdb", json!(gdb || verb == "verify")), ("gdb_wait", json!(false)),
            ("serial_log", json!(work.join("serial.log"))), ("env", json!(vm_env)),
            ("owner_pid", json!(std::process::id())), ("serial_file", json!(false)),
            ("capture_restrict_network", json!(false)), ("retain_staging", json!(false)),
            ("checkpoint", json!({"bundle": bundle, "manifest": manifest})),
            ("live_log", json!(work.join("serial.log"))),
        ] {
            request[k] = val;
        }
        let vm_backend = manifest["backend"].as_str().unwrap_or("native").to_owned();
        let arch = manifest["config"]["arch"].as_str().unwrap_or("").to_owned();
        let v = vm.insert(Vm::create(repo, request, &vm_backend, &work, &arch)?);
        v.start()?;
        if verb == "verify" {
            let proof = verify(v, &manifest, args["pause_seconds"].as_i64().unwrap_or(2))?;
            write_json(&session.join("proof.json"), &proof)?;
            run.extra["proof"] = proof;
            run.add(Stage::new("verify", "ok", "RAM, disk, all vCPUs and guest timer rolled back"));
            return Ok(Some(0));
        }
        for number in 0..repeat {
            let attempt = session.join(format!("{:04}", number + 1));
            std::fs::create_dir(&attempt)?;
            let before = Instant::now();
            v.call("checkpoint_restore", json!({"manifest": manifest}))?;
            let restored = Instant::now();
            if gdb {
                println!("[checkpoint] restored stopped; GDB {}:{}; attach and continue (timeout includes debugger time)",
                    v.handles["gdb_host"].as_str().unwrap_or(""), v.handles["gdb_port"]);
            } else {
                v.qmp("cont", json!({}))?;
            }
            let outcome = v.call("checkpoint_watch", json!({"until": until, "fail": fail_on, "timeout": timeout,
                                                           "log": attempt.join("serial.log")}))?;
            let outcome = outcome.as_str().unwrap_or("").to_owned();
            write_json(&attempt.join("result.json"), &json!({
                "outcome": outcome, "restore_seconds": (restored - before).as_secs_f64(),
                "run_seconds": restored.elapsed().as_secs_f64(), "seed": bundle,
            }))?;
            if outcome != "reached-marker" {
                let cpus = v.call("capture_cpu_state", json!({}))?;
                std::fs::write(attempt.join("cpus.txt"), cpus.as_str().unwrap_or(""))?;
                let extras: serde_json::Map<String, Value> = manifest["extras"].as_array().into_iter().flatten()
                    .filter_map(|e| e["name"].as_str())
                    .map(|n| (n.to_owned(), json!(bundle.join(n))))
                    .collect();
                if let Err(e) = v.call("checkpoint_export", json!({"destination": attempt.join("failure"),
                        "parent": bundle, "extras": extras})) {
                    return Err(err(format!("{outcome}; logs: {}; failure snapshot unavailable: {}",
                        attempt.display(), e.message)));
                }
                return Err(err(format!("{outcome}; failure checkpoint: {}", attempt.join("failure").display())));
            }
        }
        run.extra["completed_attempts"] = json!(repeat);
    }
    let mut s = Stage::new("checkpoint", "ok", "complete");
    s.seconds = started.elapsed().as_secs_f64();
    run.add(s);
    Ok(None)
}

/// `vibeos-cli checkpoint <verb>`.
pub fn checkpoint(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let verb = args["checkpoint_verb"].as_str().unwrap_or("");
    let arch = args["arch"].as_str().unwrap_or("saved");
    let mut run = Run::new(&format!("checkpoint-{verb}"), arch)?;
    let mut vm: Option<Vm> = None;
    let outcome = body(repo, env, args, &mut run, &mut vm);
    let stopped = vm.as_mut().map_or(Ok(()), Vm::stop);
    match outcome {
        Ok(_) => {}
        Err(e) => run.add(Stage::new("checkpoint", "fail", e.message)),
    }
    if let Err(e) = stopped {
        run.add(Stage::new("checkpoint", "fail", e.message));
    }
    finish(run, repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_little_endian_clocks() {
        assert!(valid_name("seed-1.a_b"));
        assert!(!valid_name("-seed") && !valid_name("") && !valid_name("a/b"));
        assert_eq!(le_u64("0100000000000000"), 1);
        assert_eq!(le_u64("00000000000000ff"), 0xff << 56);
    }
    #[test]
    fn resolve_keeps_a_missing_tail() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("nope/deeper");
        assert_eq!(py_resolve(&p.display().to_string()), std::fs::canonicalize(d.path()).unwrap().join("nope/deeper"));
    }
}
