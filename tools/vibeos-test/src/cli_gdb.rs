//! `vibeos-cli gdb start|probe|status|wait-for|run-until|inspect|stop|ps` in the native
//! front door (`tests/qemu/cli/gdbengine.py`): the GDB engine for the windows-host (and
//! native) backend.
//!
//! `start` boots the SMOKE VM (native vm.rs, through an in-process VmManager) with a gdbstub
//! and serial to a file, then detaches it to the session that ran us and writes
//! qemu/runs/<run-id>/manifest.json, so `ps`, `kill` and the reaper see it. Every later verb
//! addresses the run by id and spawns one stateless `gdb-multiarch -batch` that sources the
//! transport-agnostic helpers in qemu/gdb-helpers/.
//!
//! Liveness is NEVER probed through the gdbstub: connecting to it HALTS the vCPUs.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Error, Result};

use crate::cli_checkpoint::{arch_request, Vm};
use crate::cli_winref::ordered_json;

const GDB_BIN: &str = "gdb-multiarch";
/// Sourced into every gdb batch, in dependency order (preamble first): the set the bash
/// inspect.sh/run-until.sh source.
const HELPER_FILES: [&str; 16] = [
    "preamble.gdb", "find-kbase.py", "bt-tagged.py", "decode-bugcheck.py", "dump-thread.py",
    "dump-trapframe.py", "pool-tag.py", "identify-object.py", "triage-bugcheck.py",
    "walk-waitlist.py", "list-threads.py",
    "who-holds.py", // after list-threads.py + dump-thread.py: uses their offset tables
    "sample-pc.py", "run-until-bp.py", "lm.py",
    "debug_block.py", // DWARF-free decoders over VIBEOS_DEBUG_BLOCK
];
const KRNLBASE: &str = r"\[KRNLBASE\] ntoskrnl runtime base=(?:0x)?([0-9a-fA-F]+)";
const PE_IMAGE_BASE: i128 = 0x400000;

fn err(m: impl Into<String>) -> Error {
    Error::new(m.into())
}

fn gdb_arch(arch: &str) -> &str {
    match arch {
        "i386" => "i386",
        "amd64" => "i386:x86-64",
        "arm64" => "aarch64",
        other => other,
    }
}

/// --then / inspect verb -> the gdb command the helpers register.
fn expand_verb(token: &str) -> Result<String> {
    let (head, rest) = token.split_once(' ').unwrap_or((token, ""));
    if head == "raw" {
        return Ok(rest.to_owned());
    }
    let template = match head {
        "bt" | "bt-all-cpus" => "bt-tagged {rest}",
        "regs" => "info registers",
        "decode-bugcheck" => "decode-bugcheck",
        "triage-bugcheck" => "triage-bugcheck",
        "walk-waitlist" => "walk-waitlist {rest}",
        "dump-thread" => "dump-thread {rest}",
        "dump-trapframe" => "dump-trapframe {rest}",
        "pool-tag" => "pool-tag {rest}",
        "identify-object" => "identify-object {rest}",
        "list-threads" => "list-threads {rest}",
        "who-holds" => "who-holds {rest}",
        "stack-scan" => "stack-scan {rest}",
        "sample-pc" => "sample-pc {rest}",
        "symbolicate-pc" => "info symbol {rest}",
        "regs-raw" => "info registers {rest}",
        "lm" => "lm {rest}",
        _ => return Err(err(format!("unknown verb: {head}")).with_kind("ValueError")),
    };
    Ok(template.replace("{rest}", rest).trim_end().to_owned())
}

/// Python's `repr(float)` for the values argparse hands us.
fn py_float(x: f64) -> String {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e16 {
        format!("{x:.1}")
    } else {
        format!("{x}")
    }
}

/// Python's `repr(str)`.
fn py_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::from(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn now_iso() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let t = t as libc::time_t;
    // SAFETY: gmtime_r writes into the tm we own.
    unsafe { libc::gmtime_r(&t, &mut tm) };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
}

fn utc_stamp() -> String {
    now_iso().replace(['-', ':'], "").replace('T', "-").trim_end_matches('Z').to_owned()
}

fn gdb_bin() -> Result<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|d| d.join(GDB_BIN))
        .find(|p| p.is_file())
        .ok_or_else(|| err(format!("{GDB_BIN} not found; install it: sudo apt-get install -y gdb-multiarch")))
}

fn read_lossy(p: &Path) -> Option<String> {
    std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// A debug run's manifest (qemu/runs/<id>/manifest.json), the dataclass's fields in order.
#[derive(Clone, Debug)]
struct DebugRun {
    runs: PathBuf,
    run_id: String,
    arch: String,
    backend: String,
    gdb_host: String,
    gdb_port: Value,
    serial_log: String,
    kernel_image: String,
    win_uid: String,
    qemu_pid: i64,
    staging: String,
    start_time: String,
    kernel_runtime_base: String,
    accel: String,
}

impl DebugRun {
    fn dir(&self) -> PathBuf {
        self.runs.join(&self.run_id)
    }

    fn manifest_path(&self) -> PathBuf {
        self.dir().join("manifest.json")
    }

    fn save(&self) -> Result<()> {
        std::fs::create_dir_all(self.dir())?;
        let text = ordered_json(&[
            ("run_id", json!(self.run_id)), ("arch", json!(self.arch)), ("backend", json!(self.backend)),
            ("gdb_host", json!(self.gdb_host)), ("gdb_port", self.gdb_port.clone()),
            ("serial_log", json!(self.serial_log)), ("kernel_image", json!(self.kernel_image)),
            ("win_uid", json!(self.win_uid)), ("qemu_pid", json!(self.qemu_pid)), ("staging", json!(self.staging)),
            ("start_time", json!(self.start_time)), ("kernel_runtime_base", json!(self.kernel_runtime_base)),
            ("accel", json!(self.accel)),
        ]);
        std::fs::write(self.manifest_path(), text)?;
        Ok(())
    }

    /// qemu/runs/ is shared with the bash toolkit, whose manifests have another schema: a
    /// manifest without our required fields is a ValueError callers can skip.
    fn load(runs: &Path, run_id: &str) -> Result<Self> {
        let p = runs.join(run_id).join("manifest.json");
        if !p.is_file() {
            return Err(err(format!("no debug run '{run_id}' (looked at {})", p.display())).with_kind("FileNotFoundError"));
        }
        let d: Value = serde_json::from_slice(&std::fs::read(&p)?)?;
        let required = ["run_id", "arch", "backend", "gdb_host", "gdb_port", "serial_log", "kernel_image"];
        let missing: Vec<String> = required.iter().filter(|k| d.get(**k).is_none()).map(|k| format!("'{k}'")).collect();
        if !missing.is_empty() {
            let n = missing.len();
            let names = match n {
                1 => missing[0].clone(),
                2 => format!("{} and {}", missing[0], missing[1]),
                _ => format!("{}, and {}", missing[..n - 1].join(", "), missing[n - 1]),
            };
            let e = format!("DebugRun.__init__() missing {n} required positional argument{}: {names}", if n == 1 { "" } else { "s" });
            return Err(err(format!("'{run_id}' is not a gdbengine run manifest ({e})")).with_kind("ValueError"));
        }
        let s = |k: &str, dflt: &str| d[k].as_str().map_or_else(|| dflt.to_owned(), str::to_owned);
        Ok(Self {
            runs: runs.to_path_buf(),
            run_id: s("run_id", ""),
            arch: s("arch", ""),
            backend: s("backend", ""),
            gdb_host: s("gdb_host", ""),
            gdb_port: d["gdb_port"].clone(),
            serial_log: s("serial_log", ""),
            kernel_image: s("kernel_image", ""),
            win_uid: s("win_uid", ""),
            qemu_pid: d["qemu_pid"].as_i64().unwrap_or(0),
            staging: s("staging", ""),
            start_time: s("start_time", ""),
            kernel_runtime_base: s("kernel_runtime_base", ""),
            accel: s("accel", "tcg"),
        })
    }

    fn port(&self) -> String {
        self.gdb_port.as_i64().map_or_else(|| self.gdb_port.to_string(), |p| p.to_string())
    }
}

struct Engine {
    repo: PathBuf,
    runs: PathBuf,
    helpers: PathBuf,
}

impl Engine {
    fn new(repo: &Path) -> Self {
        Self { repo: repo.to_path_buf(), runs: repo.join("qemu/runs"), helpers: repo.join("qemu/gdb-helpers") }
    }

    /// Every media boots the MP kernel by default, so its DWARF is the one to load.
    fn kernel_image(&self, arch: &str) -> PathBuf {
        let dir = self.repo.join(format!("build-{}", crate::smoke_run::base_arch(arch))).join("ntoskrnl");
        let mp = dir.join("ntkrnlmp/ntkrnlmp.exe");
        if mp.is_file() { mp } else { dir.join("ntoskrnl.exe") }
    }

    fn helper_args(&self) -> Vec<String> {
        HELPER_FILES.iter().map(|h| self.helpers.join(h)).filter(|p| p.is_file())
            .flat_map(|p| ["-ex".to_owned(), format!("source {}", p.display())]).collect()
    }

    /// One `gdb-multiarch -batch`: connect, source helpers, relocate, the verbs, always
    /// detach+quit. Combined output; the host timeout is a hard safety net.
    fn run_gdb(&self, run: &mut DebugRun, verb_ex: &[String], timeout: f64, relocate: bool) -> Result<String> {
        // An i386 guest under whpx runs on the 64-bit emulator, whose gdbstub speaks x86-64.
        let arch = if run.arch == "i386" && run.accel == "whpx" { "i386:x86-64" } else { gdb_arch(&run.arch) };
        let mut ex: Vec<String> = vec![
            "-ex".into(), format!("set architecture {arch}"),
            "-ex".into(), format!("file {}", run.kernel_image),
            "-ex".into(), format!("target remote {}:{}", run.gdb_host, run.port()),
            // target remote may leave vCPUs running; force a stop so break/scan are stable.
            "-ex".into(), "interrupt".into(),
        ];
        ex.extend(self.helper_args());
        if relocate {
            let kbase = if run.kernel_runtime_base.is_empty() { self.serial_kernel_base(run)? } else { run.kernel_runtime_base.clone() };
            ex.extend(["-ex".into(), if kbase.is_empty() { "find-kbase".into() } else { format!("find-kbase {kbase}") }]);
        }
        ex.extend(verb_ex.iter().cloned());
        ex.extend(["-ex", "delete breakpoints", "-ex", "detach", "-ex", "quit"].map(String::from));
        let mut argv = vec![gdb_bin()?.display().to_string(), "-batch".into(), "-nx".into()];
        argv.extend(ex);
        let mut env: std::collections::BTreeMap<String, String> = std::env::vars().collect();
        env.insert("VIBEOS_ARCH".into(), run.arch.clone());
        env.insert("VIBEOS_KERNEL".into(), run.kernel_image.clone());
        let cwd = std::env::current_dir()?;
        let r = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "cwd": cwd,
            "argv": argv, "env": env, "timeout": timeout}))?;
        if let Some(e) = r["launch_error"].as_str() {
            return Err(err(e.to_owned()));
        }
        let out = format!("{}{}", r["stdout"].as_str().unwrap_or(""), r["stderr"].as_str().unwrap_or(""));
        if r["timed_out"] == true {
            return Ok(format!("{}\n=== gdb hard-timeout after {}s ===", r["stdout"].as_str().unwrap_or(""), py_float(timeout)));
        }
        Ok(out)
    }

    /// The base the kernel printed on serial (`[KRNLBASE]`), cached on the run; "" before
    /// it printed one. Without the hint, find-kbase scans guest memory over the gdbstub,
    /// which took longer than gdb's whole budget on windows-host.
    fn serial_kernel_base(&self, run: &mut DebugRun) -> Result<String> {
        let Some(text) = read_lossy(Path::new(&run.serial_log)) else { return Ok(String::new()) };
        let rx = regex::Regex::new(KRNLBASE).map_err(|e| err(e.to_string()))?;
        let Some(last) = rx.captures_iter(&text).last() else { return Ok(String::new()) };
        let base = u128::from_str_radix(&last[1], 16).map_err(|e| err(e.to_string()))?;
        run.kernel_runtime_base = format!("{base:#x}");
        run.save()?;
        Ok(run.kernel_runtime_base.clone())
    }

    fn wait_for(&self, run: &DebugRun, pattern: &str, timeout: f64) -> Result<bool> {
        let rx = fancy_regex::Regex::new(pattern).map_err(|e| err(e.to_string()))?;
        let deadline = Instant::now() + Duration::from_secs_f64(timeout.max(0.0));
        while Instant::now() < deadline {
            let text = read_lossy(Path::new(&run.serial_log)).unwrap_or_default();
            if rx.is_match(&text).unwrap_or(false) {
                return Ok(true);
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        Ok(false)
    }

    /// Cache the kernel's runtime base from its own [KRNLBASE] line, letting the guest boot
    /// until it prints one: a symbol breakpoint needs the kernel relocated, and a run fresh
    /// from `gdb start` is parked at reset.
    fn await_kernel_base(&self, run: &mut DebugRun, timeout: f64) -> Result<bool> {
        if !run.kernel_runtime_base.is_empty() {
            return Ok(true);
        }
        let rx = regex::Regex::new(KRNLBASE).map_err(|e| err(e.to_string()))?;
        let base = |run: &DebugRun| {
            read_lossy(Path::new(&run.serial_log))
                .and_then(|t| rx.captures_iter(&t).last().and_then(|c| u128::from_str_radix(&c[1], 16).ok()))
                .map(|b| format!("{b:#x}"))
        };
        let mut found = base(run);
        if found.is_none() {
            // Connecting halts the vCPUs; detaching resumes them, so the boot proceeds
            // while the serial log is polled.
            self.run_gdb(run, &[], 60.0, false)?;
            if self.wait_for(run, KRNLBASE, timeout)? {
                found = base(run);
            }
        }
        let Some(found) = found else { return Ok(false) };
        run.kernel_runtime_base = found;
        run.save()?;
        Ok(true)
    }

    /// i386 PE symbols are decorated (`_KeBugCheckEx@20`) and gdb does not load them, so a
    /// bare name never armed: resolve it from the image's own table and break on the
    /// relocated address (file VA - PE ImageBase + runtime base).
    fn decorated(&self, run: &DebugRun, brk: &str) -> String {
        let ident = brk.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && brk.chars().all(|c| c.is_alphanumeric() || c == '_');
        if !run.arch.starts_with("i386") || !ident {
            return brk.to_owned();
        }
        let nm = self.repo.join(".build-tools/llvm-mingw/bin/llvm-nm");
        let cwd = std::env::current_dir().unwrap_or_default();
        let Ok(r) = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "cwd": cwd,
            "argv": [nm, run.kernel_image], "env": null, "timeout": 60})) else { return brk.to_owned() };
        if r["launch_error"].is_string() || r["timed_out"] == true {
            return brk.to_owned();
        }
        let mut text = std::collections::BTreeMap::new();
        for line in r["stdout"].as_str().unwrap_or("").lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() == 3 && matches!(parts[1], "T" | "t") {
                if let Ok(v) = i128::from_str_radix(parts[0], 16) {
                    text.insert(parts[2].to_owned(), v);
                }
            }
        }
        let mut exact = vec![format!("_{brk}")];
        exact.extend(text.keys().filter(|n| n.starts_with(&format!("_{brk}@"))).cloned());
        let Some(hit) = exact.iter().find(|n| text.contains_key(*n)) else { return brk.to_owned() };
        let Ok(base) = i128::from_str_radix(run.kernel_runtime_base.trim_start_matches("0x"), 16) else {
            return brk.to_owned();
        };
        if run.kernel_runtime_base.is_empty() {
            return brk.to_owned();
        }
        format!("*{:#x}", text[hit] - PE_IMAGE_BASE + base)
    }

    fn run_until(&self, run: &mut DebugRun, brk: &str, timeout: f64, then: &[String]) -> Result<String> {
        if !self.await_kernel_base(run, timeout)? {
            return Ok(format!("=== BREAKPOINT NOT SET: the kernel never printed [KRNLBASE] within {timeout:.0}s, \
                               so a symbol would resolve to its unrelocated link address ==="));
        }
        let mut verb_ex = vec!["-ex".into(), format!("break {}", self.decorated(run, brk)),
                               "-ex".into(), format!("bounded-continue {}", py_float(timeout))];
        for t in then.iter().filter(|t| !t.is_empty()) {
            verb_ex.extend(["-ex".into(), format!("echo --- {t} ---\\n"), "-ex".into(), expand_verb(t)?]);
        }
        self.run_gdb(run, &verb_ex, timeout + 30.0, true)
    }

    fn start(&self, arch: &str, env: &Environment, backend: &str, windows: &Value, gdb_wait: bool) -> Result<DebugRun> {
        let variant = crate::smoke_run::vm_arch(arch)?;
        let mut run_id = format!("{arch}-{}", utc_stamp());
        if self.runs.join(&run_id).exists() {
            run_id = format!("{run_id}-{}", std::process::id());
        }
        let run_dir = self.runs.join(&run_id);
        let work = run_dir.join("work");
        std::fs::create_dir_all(&work)?;
        let owner = match env.get("VIBEOS_QEMU_OWNER_PID").filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())) {
            Some(p) => p.parse::<i64>().unwrap_or(0),
            // SAFETY: getppid has no preconditions.
            None => crate::debugcmd::session_owner(Path::new("/proc"), unsafe { libc::getppid() } as i64),
        };
        let mut vm_env = env.clone();
        vm_env.insert("VIBEOS_TEST_PYTHON".into(), crate::cli_controller::python(&self.repo, env));
        let mut request = arch_request(&self.repo, &variant, &work, &vm_env)?;
        for (k, v) in [("backend", json!(backend)), ("windows", windows.clone()), ("gdb", json!(true)),
                       ("gdb_wait", json!(gdb_wait)), ("serial_log", Value::Null), ("serial_file", json!(true)),
                       ("capture_restrict_network", json!(false)), ("retain_staging", json!(false))] {
            request[k] = v;
        }
        let mut vm = Vm::create(&self.repo, request, backend, &work, &variant)?;
        vm.start()?;
        let handles = vm.call("detach", json!({"owner_pid": owner, "run_id": run_id, "source": "gdb start"}))?;
        drop(vm); // a detached VM's stop is a no-op: it now belongs to `owner`
        let live = PathBuf::from(handles["live_log"].as_str().unwrap_or(""));
        let launch = live.with_file_name(format!("{}_launch.json", handles["config"]["arch"].as_str().unwrap_or("")));
        let accel = read_lossy(&launch)
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v["accel"].as_str().map(str::to_owned))
            .unwrap_or_else(|| "tcg".into());
        let run = DebugRun {
            runs: self.runs.clone(),
            run_id,
            arch: arch.into(),
            backend: backend.into(),
            gdb_host: handles["gdb_host"].as_str().unwrap_or("").into(),
            gdb_port: handles["gdb_port"].clone(),
            serial_log: handles["serial_file"].as_str().unwrap_or("").into(),
            kernel_image: self.kernel_image(arch).display().to_string(),
            win_uid: handles["win_uid"].as_str().unwrap_or("").into(),
            qemu_pid: handles["qemu_pid"].as_i64().unwrap_or(0),
            staging: handles["staging"].as_str().unwrap_or("").into(),
            start_time: now_iso(),
            kernel_runtime_base: String::new(),
            accel,
        };
        run.save()?;
        let argv: Vec<&str> = handles["argv"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        std::fs::write(run_dir.join("qemu_cmd.txt"), argv.join(" "))?;
        Ok(run)
    }

    /// Kill the debug QEMU and mark the run stopped. The serial is archived FIRST: the
    /// guardian deletes the staging (where a windows-host serial lives) as soon as QEMU exits.
    fn stop(&self, run: &mut DebugRun) -> Result<()> {
        let lock = read_lossy(&run.manifest_path())
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v["lock"].as_str().map(PathBuf::from));
        let archived = run.dir().join("serial.log");
        let archive = |run: &DebugRun| {
            let serial = PathBuf::from(&run.serial_log);
            let same = std::fs::canonicalize(&serial).ok() == std::fs::canonicalize(&archived).ok() && archived.exists();
            if serial.is_file() && !same {
                let _ = std::fs::create_dir_all(run.dir());
                if std::fs::copy(&serial, &archived).is_ok() {
                    if let Ok(m) = std::fs::metadata(&serial).and_then(|m| m.modified()) {
                        let _ = std::fs::File::options().write(true).open(&archived).and_then(|f| f.set_modified(m));
                    }
                }
            }
        };
        archive(run);
        if run.backend == "windows-host" && !run.win_uid.is_empty() {
            // Unconfirmed, leave the staging and lock: they are how a later stop, `kill
            // --stale` or the reaper find this qemu.exe again.
            let left = crate::backend::kill_by_uid(&run.win_uid)?;
            if left != Some(0) {
                let why = match left {
                    None => "PowerShell gave no answer".to_owned(),
                    Some(n) => format!("{n} still running"),
                };
                return Err(err(format!("could not confirm {} stopped ({why}); run left registered -- retry \
                    `vibeos-cli gdb stop {}`", run.win_uid, run.run_id)).with_kind("RuntimeError"));
            }
        } else if run.qemu_pid != 0 && pid_alive(run.qemu_pid) {
            // SAFETY: signalling a pid we recorded as our debug QEMU.
            unsafe { libc::kill(run.qemu_pid as libc::pid_t, libc::SIGTERM) };
            let deadline = Instant::now() + Duration::from_secs(15);
            while pid_alive(run.qemu_pid) {
                if Instant::now() >= deadline {
                    return Err(err(format!("qemu pid {} survived SIGTERM; retry `vibeos-cli gdb stop {}` or \
                        `vibeos-cli kill {}`", run.qemu_pid, run.run_id, run.qemu_pid)).with_kind("RuntimeError"));
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        archive(run);
        if archived.is_file() {
            run.serial_log = archived.display().to_string();
            run.save()?;
        }
        if !run.staging.is_empty() {
            let _ = std::fs::remove_dir_all(&run.staging);
        }
        if let Some(lock) = lock {
            let _ = std::fs::remove_file(lock);
        }
        Ok(())
    }

    /// Is the detached Windows QEMU with this -name uid still running? Asked of Windows,
    /// never of the gdbstub (a connect halts the guest).
    fn win_alive(uid: &str) -> bool {
        let ps = format!("@(Get-CimInstance Win32_Process -Filter \"Name like 'qemu-system-%'\" \
            | Where-Object {{ $_.CommandLine -like '*{uid}*' }}).Count");
        let cwd = std::env::current_dir().unwrap_or_default();
        let Ok(r) = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "cwd": cwd,
            "argv": ["powershell.exe", "-NoProfile", "-Command", ps], "env": null, "timeout": 15})) else { return false };
        let digits: String = r["stdout"].as_str().unwrap_or("").chars().filter(char::is_ascii_digit).collect();
        digits.parse::<u64>().unwrap_or(0) > 0
    }

    fn status(&self, run: &DebugRun, check_alive: bool) -> String {
        let log = Path::new(&run.serial_log);
        let bytes = std::fs::metadata(log).ok().filter(|m| m.is_file()).map_or(0, |m| m.len());
        let mut fields = vec![
            ("run_id", json!(run.run_id)), ("arch", json!(run.arch)), ("backend", json!(run.backend)),
            ("gdb", json!(format!("{}:{}", run.gdb_host, run.port()))), ("serial_bytes", json!(bytes)),
            ("serial_log", json!(run.serial_log)),
        ];
        if check_alive {
            let alive = if run.win_uid.is_empty() { run.qemu_pid != 0 && pid_alive(run.qemu_pid) } else { Self::win_alive(&run.win_uid) };
            fields.push(("alive", json!(alive)));
        }
        ordered_json(&fields)
    }
}

/// A live, non-zombie process.
fn pid_alive(pid: i64) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { return false };
    let state = stat.rsplit_once(") ").map_or("", |(_, r)| r).split_whitespace().next().unwrap_or("");
    !matches!(state, "Z" | "X")
}

fn backend_and_windows(repo: &Path, env: &Environment) -> Result<(String, Value)> {
    let cli = vibeos_build::cli_artifacts::configuration(&json!({
        "action": "load", "repo": repo, "env": env, "defaults": vibeos_build::cli_artifacts::defaults(),
    }))?;
    Ok((cli["qemu"]["backend"].as_str().unwrap_or("native").to_owned(), cli["qemu"]["windows"].clone()))
}

/// `gdb probe`: repeat a GDB Python probe on fresh boots from reset; stop on hit or error.
fn probe_once(e: &Engine, run: &DebugRun, script: &Path, timeout: f64) -> Result<Value> {
    let dir = run.dir();
    let result_path = dir.join("probe-result.json");
    let saved = dir.join("probe.py");
    std::fs::copy(script, &saved)?;
    let pyrepr = |p: &Path| py_repr(&p.display().to_string());
    // One GDB Python command: `source` alone reports Python errors while batch GDB can
    // still exit zero. The result file is the success contract.
    let bootstrap = format!(
        "import json, pathlib\nscope = {{'VIBEOS_PROBE_DIR': {}, 'VIBEOS_PROBE_TIMEOUT': {}}}\n\
         path = pathlib.Path({})\nexec(compile(path.read_text(), str(path), 'exec'), scope)\n\
         result = scope['VIBEOS_PROBE_RESULT']\npathlib.Path({}).write_text(json.dumps(result))\n",
        pyrepr(&dir), py_float(timeout), pyrepr(&saved), pyrepr(&result_path));
    let arch = if run.arch.starts_with("i386") && run.accel == "whpx" { "i386:x86-64".to_owned() }
               else { gdb_arch(&crate::smoke_run::base_arch(&run.arch)).to_owned() };
    let command = vec![
        gdb_bin()?.display().to_string(), "-q".into(), "-nx".into(), "-batch".into(),
        "-ex".into(), format!("set architecture {arch}"),
        "-ex".into(), format!("target remote {}:{}", run.gdb_host, run.port()),
        "-ex".into(), format!("source {}", e.helpers.join("run-until-bp.py").display()),
        "-ex".into(), format!("python exec({})", py_repr(&bootstrap)),
        "-ex".into(), "delete breakpoints".into(), "-ex".into(), "detach".into(),
    ];
    std::fs::write(dir.join("probe-command.json"), crate::cli_front::py_json_indent(&json!(command)))?;
    let log = std::fs::File::create(dir.join("probe.log"))?;
    let mut child = Command::new(&command[0]).args(&command[1..]).stdin(Stdio::null())
        .stdout(log.try_clone()?).stderr(log).spawn()?;
    let deadline = Instant::now() + Duration::from_secs_f64(timeout + 30.0);
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(err(format!("Command '{command:?}' timed out after {} seconds", py_float(timeout + 30.0))).with_kind("TimeoutExpired"));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    if !status.success() || !result_path.is_file() {
        let code = status.code().map_or_else(|| "None".to_owned(), |c| c.to_string());
        return Err(err(format!("probe failed (gdb exit {code}); read {}", dir.join("probe.log").display())));
    }
    let result: Value = serde_json::from_slice(&std::fs::read(&result_path)?)?;
    let ok = result.is_object() && result["hit"].is_boolean() && result["checks"].as_i64().is_some_and(|c| c > 0);
    if !ok {
        return Err(err(format!("probe did not establish coverage: {result}")));
    }
    Ok(result)
}

fn cmd_probe(e: &Engine, repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let arch = args["arch"].as_str().unwrap_or("");
    let script = crate::cli_checkpoint::py_resolve(args["script"].as_str().unwrap_or(""));
    let repeat = args["repeat"].as_i64().unwrap_or(1);
    let timeout = args["timeout"].as_f64().unwrap_or(180.0);
    if !script.is_file() || repeat < 1 || timeout <= 0.0 {
        return Err(err("probe needs an existing Python script, positive repeat and timeout").with_kind("ValueError"));
    }
    let (backend, windows) = backend_and_windows(repo, env)?;
    let kernel = e.kernel_image(arch);
    let sha = |p: &Path| -> Result<String> {
        use sha2::Digest;
        Ok(format!("{:x}", sha2::Sha256::digest(std::fs::read(p)?)))
    };
    let kernel_hash = sha(&kernel)?;
    let media = repo.join(crate::cli_controller::arch_build(arch)?["boot_media_rel"].as_str().unwrap_or(""));
    let identity = |m: &std::fs::Metadata| {
        use std::os::unix::fs::MetadataExt;
        (m.len(), m.mtime() as i128 * 1_000_000_000 + m.mtime_nsec() as i128)
    };
    let media_identity = identity(&std::fs::metadata(&media)?);
    for i in 0..repeat {
        if sha(&kernel)? != kernel_hash {
            return Err(err("kernel changed during probe soak; stop building and restart the probe"));
        }
        if identity(&std::fs::metadata(&media)?) != media_identity {
            return Err(err("boot media changed during probe soak; restart the probe"));
        }
        let mut run = e.start(arch, env, &backend, &windows, true)?;
        let mut verdict = json!({"round": i + 1, "kernel_sha256": kernel_hash, "verdict": "PROBE_ERROR"});
        match probe_once(e, &run, &script, timeout) {
            Ok(result) => {
                for (k, v) in result.as_object().into_iter().flatten() {
                    verdict[k] = v.clone();
                }
                verdict["verdict"] = json!(if result["hit"] == true { "HIT" } else { "NO_HIT" });
            }
            Err(x) => verdict["error"] = json!(x.message),
        }
        let stopped = e.stop(&mut run);
        std::fs::write(run.dir().join("probe-summary.json"), crate::cli_front::py_json_indent(&verdict))?;
        stopped?;
        println!("probe {}/{repeat}: {} {}", i + 1, verdict["verdict"].as_str().unwrap_or(""), run.dir().display());
        match verdict["verdict"].as_str() {
            Some("PROBE_ERROR") => {
                println!("{}", verdict["error"].as_str().unwrap_or("unknown probe error"));
                return Ok(2);
            }
            Some("HIT") => return Ok(0),
            _ => {}
        }
    }
    Ok(1)
}

/// `vibeos-cli gdb <verb> ...`.
pub fn gdb(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let e = Engine::new(repo);
    let run_id = args["run_id"].as_str().unwrap_or("");
    let timeout = |d: f64| args["timeout"].as_f64().unwrap_or(d);
    match args["gverb"].as_str().unwrap_or("") {
        "start" => {
            let (backend, windows) = backend_and_windows(repo, env)?;
            let mut env = env.clone();
            if let Some(t) = args["tripwire"].as_str().filter(|t| !t.is_empty()) {
                env.insert("VIBEOS_TRIPWIRE".into(), t.into());
            }
            let run = e.start(args["arch"].as_str().unwrap_or(""), &env, &backend, &windows, args["wait"] == true)?;
            println!("run-id : {}", run.run_id);
            println!("gdb    : {}:{}  (gdb-multiarch target remote)", run.gdb_host, run.port());
            println!("serial : {}", run.serial_log);
            println!("kernel : {}", run.kernel_image);
            println!("\nnext: vibeos-cli gdb wait-for {} --pattern '<marker>'", run.run_id);
            println!("      vibeos-cli gdb run-until {} --break KeBugCheckEx", run.run_id);
            println!("      vibeos-cli gdb stop {}", run.run_id);
            Ok(0)
        }
        "probe" => cmd_probe(&e, repo, env, args),
        "status" => {
            let run = DebugRun::load(&e.runs, run_id)?;
            println!("{}", e.status(&run, true));
            Ok(0)
        }
        "wait-for" => {
            let run = DebugRun::load(&e.runs, run_id)?;
            let pattern = args["pattern"].as_str().unwrap_or("");
            let t = timeout(120.0);
            let hit = e.wait_for(&run, pattern, t)?;
            println!("{}: {} (timeout={}s)", if hit { "HIT" } else { "MISS" }, py_repr(pattern), py_float(t));
            Ok(u8::from(!hit))
        }
        "run-until" => {
            let mut run = DebugRun::load(&e.runs, run_id)?;
            let then: Vec<String> = args["then"].as_array().into_iter().flatten()
                .filter_map(|v| v.as_str().map(str::to_owned)).collect();
            let out = e.run_until(&mut run, args["brk"].as_str().unwrap_or(""), timeout(180.0), &then)?;
            println!("{out}");
            Ok(u8::from(!out.contains("BREAKPOINT HIT")))
        }
        "inspect" => {
            let mut run = DebugRun::load(&e.runs, run_id)?;
            let verb: Vec<&str> = args["verb"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            let ex = ["-ex".to_owned(), expand_verb(&verb.join(" "))?];
            println!("{}", e.run_gdb(&mut run, &ex, timeout(60.0), true)?);
            Ok(0)
        }
        "stop" => {
            let mut run = DebugRun::load(&e.runs, run_id)?;
            match e.stop(&mut run) {
                Ok(()) => {
                    println!("stopped {} (uid={})", run.run_id, run.win_uid);
                    Ok(0)
                }
                Err(x) if x.kind.as_deref() == Some("RuntimeError") => {
                    println!("NOT stopped {}: {}", run.run_id, x.message);
                    Ok(1)
                }
                Err(x) => Err(x),
            }
        }
        "ps" => {
            let mut ids: Vec<String> = std::fs::read_dir(&e.runs).into_iter().flatten().flatten()
                .filter(|d| d.path().join("manifest.json").is_file())
                .map(|d| d.file_name().to_string_lossy().into_owned()).collect();
            ids.sort();
            for id in ids {
                let Ok(run) = DebugRun::load(&e.runs, &id) else { continue };
                let st: Value = serde_json::from_str(&e.status(&run, true)).unwrap_or_default();
                let live = if st["alive"] == true { "up" } else { "down" };
                println!("{id:32} {live:5} gdb={:24} serial={}B", st["gdb"].as_str().unwrap_or(""), st["serial_bytes"]);
            }
            Ok(0)
        }
        other => Err(err(format!("unknown gdb verb {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verbs_floats_and_reprs_match_python() {
        assert_eq!(expand_verb("bt 50").unwrap(), "bt-tagged 50");
        assert_eq!(expand_verb("regs").unwrap(), "info registers");
        assert_eq!(expand_verb("lm").unwrap(), "lm");
        assert_eq!(expand_verb("raw info frame").unwrap(), "info frame");
        assert!(expand_verb("nope").is_err());
        assert_eq!(py_float(120.0), "120.0");
        assert_eq!(py_float(0.5), "0.5");
        assert_eq!(py_repr("a'b"), "\"a'b\"");
        assert_eq!(py_repr(r"\[X\]"), r"'\\[X\\]'");
    }
    #[test]
    fn a_bash_toolkit_manifest_is_a_value_error() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("r1")).unwrap();
        std::fs::write(d.path().join("r1/manifest.json"), r#"{"run_id": "r1", "arch": "i386"}"#).unwrap();
        let e = DebugRun::load(d.path(), "r1").unwrap_err();
        assert_eq!(e.kind.as_deref(), Some("ValueError"));
        assert!(e.message.contains("missing 5 required positional arguments: 'backend', 'gdb_host', 'gdb_port', 'serial_log', and 'kernel_image'"));
    }
}
