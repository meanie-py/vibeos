//! `vibeos-cli winref` in the native front door (`tests/qemu/cli/winref.py`): a real
//! Windows 11 VM as the conformance ORACLE.
//!
//! Every decision was already native (`winref.rs`: the QEMU command line, the reading of the
//! guest's COM1 protocol, the reference column and its grading, the disk arithmetic). This
//! is the VM itself — the console socket, QMP, the power-off watch — and the file work
//! around it. The VM runs on the WINDOWS host's QEMU (TCG by default), never KVM inside WSL.
//!
//! The console log is `guest-console.log`, deliberately not `*serial*.log`: a reference-VM
//! failure is not a vibeos boot failure and must not reach the flake farm.

use std::collections::BTreeSet;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use vibeos_build::{build_policy::Environment, Error, Result};

use crate::admission::{host_dir, on};
use crate::backend::{kill_by_uid, win_path};
use crate::cli_run::{Run, Stage};
use crate::protocol::QmpClient;
use crate::vm_memory;

const OVMF_CODE: &str = "/usr/share/OVMF/OVMF_CODE_4M.fd"; // non-secure: test signing needs SB off
const OVMF_VARS: &str = "/usr/share/OVMF/OVMF_VARS_4M.fd";
const DEFAULT_CPU: &str = "EPYC";
const RUN_TIMEOUT: f64 = 1800.0;
const POST_INSTALL: &str = "post-install";
const WIN_BASELINE: &str = "win11-amd64";
const MAINT_COMMAND: &str = "powershell -ExecutionPolicy Bypass -File D:\\maint.ps1";
/// What `logs` pulls off the Windows partition: Setup's record of every unattend pass, the
/// runner task as Task Scheduler stored it, and the runner's working tree.
const LOG_PATHS: [&str; 4] = [
    "Windows/Panther/UnattendGC/setupact.log",
    "Windows/Panther/setupact.log",
    "Windows/System32/Tasks/winref-boot",
    "winref",
];

fn env_path(key: &str, default: &str) -> PathBuf {
    PathBuf::from(std::env::var(key).unwrap_or_else(|_| default.to_owned()))
}

fn winref_dir() -> PathBuf {
    env_path("VIBEOS_WINREF_DIR", "/mnt/d/vibeos-winref")
}

fn qemu_dir() -> PathBuf {
    env_path("VIBEOS_WINREF_QEMU_DIR", "/mnt/c/Program Files/qemu")
}

fn seven_zip() -> PathBuf {
    env_path("VIBEOS_WINREF_7Z", "/mnt/c/Program Files/7-Zip/7z.exe")
}

fn shot_interval() -> f64 {
    std::env::var("VIBEOS_WINREF_SHOT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30.0)
}

/// An install refuses to start above this 5-minute load: the 2026-11-29 reinstall ran at
/// load ~25 on 24 CPUs, took 5 h instead of ~2, and came out broken.
fn install_max_load() -> f64 {
    std::thread::available_parallelism().map_or(1, |n| n.get()) as f64 / 3.0
}

struct Paths {
    base: PathBuf,
    vars: PathBuf,
    code: PathBuf,
    state: PathBuf,
    runs: PathBuf,
    snapshots: PathBuf,
}

fn paths() -> Paths {
    let d = winref_dir();
    Paths {
        base: d.join("base.qcow2"),
        vars: d.join("base-vars.fd"),
        code: d.join("OVMF_CODE.fd"),
        state: d.join("state.json"),
        runs: d.join("runs"),
        snapshots: d.join("snapshots"),
    }
}

fn native(op: &str, kwargs: Value) -> Result<Value> {
    crate::winref::dispatch(&json!({"op": format!("winref_{op}"), "kwargs": kwargs}))
}

fn s<'a>(args: &'a Value, key: &str) -> &'a str {
    args[key].as_str().unwrap_or("")
}

fn f(args: &Value, key: &str, default: f64) -> f64 {
    args[key].as_f64().unwrap_or(default)
}

/// `time.strftime(fmt, time.localtime(t))`.
fn local_time(fmt: &str, t: i64) -> String {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let t = t as libc::time_t;
    let mut buf = [0u8; 64];
    let cfmt = std::ffi::CString::new(fmt).unwrap_or_default();
    // SAFETY: localtime_r and strftime write only into the buffers we own.
    let n = unsafe {
        libc::localtime_r(&t, &mut tm);
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), cfmt.as_ptr(), &tm)
    };
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn loadavg() -> [f64; 3] {
    let mut l = [0f64; 3];
    // SAFETY: getloadavg writes at most 3 doubles into the array we own.
    unsafe { libc::getloadavg(l.as_mut_ptr(), 3) };
    l
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// A JSON object in the given key order, as Python's `json.dumps(dict, indent=2)` writes
/// it (serde sorts maps).
pub(crate) fn ordered_json(fields: &[(&str, Value)]) -> String {
    let body: Vec<String> = fields
        .iter()
        .map(|(k, v)| {
            format!(
                "  \"{k}\": {}",
                crate::cli_front::py_json_indent(v).replace('\n', "\n  ")
            )
        })
        .collect();
    format!("{{\n{}\n}}", body.join(",\n"))
}

/// A JSON object's top-level entries in FILE order, which `status` prints.
fn object_in_order(text: &str) -> Result<Vec<(String, Value)>> {
    use serde::de::{Deserializer, MapAccess, Visitor};
    struct Ordered;
    impl<'de> Visitor<'de> for Ordered {
        type Value = Vec<(String, Value)>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<Self::Value, A::Error> {
            let mut out = Vec::new();
            while let Some((k, v)) = map.next_entry::<String, Value>()? {
                out.push((k, v));
            }
            Ok(out)
        }
    }
    let mut de = serde_json::Deserializer::from_str(text);
    de.deserialize_map(Ordered).map_err(|e| Error::new(e.to_string()))
}

/// Python's `str(value)` for a state.json value.
fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        other => other.to_string(),
    }
}

/// `shutil.copy2`: contents, permission bits and the modification time.
fn copy2(src: &Path, dst: &Path) -> Result<()> {
    fs::copy(src, dst)?;
    if let Ok(m) = fs::metadata(src).and_then(|m| m.modified()) {
        fs::File::options().write(true).open(dst)?.set_modified(m)?;
    }
    Ok(())
}

fn bounded(argv: Vec<String>, timeout: Option<u64>) -> Result<Value> {
    let cwd = std::env::current_dir()?;
    let r = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "cwd": cwd,
        "argv": argv, "env": null, "timeout": timeout}))?;
    if let Some(e) = r["launch_error"].as_str() {
        return Err(Error::new(e.to_owned()));
    }
    if r["timed_out"] == true {
        return Err(Error::new(format!("{} timed out", argv[0])));
    }
    Ok(r)
}

fn qemu_img(args: &[String]) -> Result<Value> {
    let mut argv = vec![qemu_dir().join("qemu-img.exe").display().to_string()];
    argv.extend(args.iter().cloned());
    bounded(argv, Some(600))
}

fn stderr_head(cp: &Value, n: usize) -> String {
    cp["stderr"].as_str().unwrap_or("").trim().chars().take(n).collect()
}

fn make_iso(src: &Path, out: &Path, label: &str) -> Result<()> {
    let cp = bounded(
        vec!["genisoimage".into(), "-quiet".into(), "-J".into(), "-R".into(), "-V".into(),
             label.into(), "-o".into(), out.display().to_string(), src.display().to_string()],
        None,
    )?;
    if cp["returncode"] != 0 {
        return Err(Error::new(format!("genisoimage failed: {}", cp["stderr"].as_str().unwrap_or("").trim())));
    }
    Ok(())
}

/// The guest's COM1, over a socket the Windows QEMU dials back to (WSL listens on 0.0.0.0,
/// QEMU connects to 127.0.0.1). Bytes go to the log as they arrive; lines accumulate.
/// It listens until `close`: on a busy host QEMU can need minutes to connect, and a guest whose
/// console is gone still runs its whole payload.
struct Console {
    port: u16,
    connected: Arc<AtomicBool>,
    lines: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    pump: Option<JoinHandle<()>>,
}

impl Console {
    fn new(path: &Path) -> Result<Self> {
        let srv = TcpListener::bind("0.0.0.0:0")?;
        let port = srv.local_addr()?.port();
        srv.set_nonblocking(true)?;
        let lines = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let connected = Arc::new(AtomicBool::new(false));
        let (l, st, up, path) = (lines.clone(), stop.clone(), connected.clone(), path.to_path_buf());
        let pump = thread::spawn(move || {
            let mut conn = loop {
                match srv.accept() {
                    Ok((c, _)) => break c,
                    Err(_) if !st.load(Ordering::SeqCst) => {
                        thread::sleep(Duration::from_millis(100));
                    }
                    Err(_) => return,
                }
            };
            up.store(true, Ordering::SeqCst);
            drop(srv);
            let _ = conn.set_nonblocking(false);
            let _ = conn.set_read_timeout(Some(Duration::from_secs(1)));
            let Ok(mut fh) = fs::OpenOptions::new().create(true).append(true).open(&path) else {
                return;
            };
            let mut buf: Vec<u8> = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                match conn.read(&mut chunk) {
                    Ok(0) => return,
                    Ok(n) => {
                        let _ = fh.write_all(&chunk[..n]);
                        let _ = fh.flush();
                        buf.extend_from_slice(&chunk[..n]);
                        while let Some(i) = buf.iter().position(|b| *b == b'\n') {
                            let line: Vec<u8> = buf.drain(..=i).collect();
                            let text = String::from_utf8_lossy(&line[..line.len() - 1]);
                            l.lock().unwrap().push(text.trim_end_matches('\r').to_owned());
                        }
                    }
                    Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                        if st.load(Ordering::SeqCst) {
                            return;
                        }
                    }
                    Err(_) => return,
                }
            }
        });
        Ok(Self { port, connected, lines, stop, pump: Some(pump) })
    }

    fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }

    fn close(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(p) = self.pump.take() {
            let deadline = Instant::now() + Duration::from_secs(5);
            while !p.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(50));
            }
            if p.is_finished() {
                let _ = p.join();
            }
        }
    }
}

/// The VM's options shared by every booting verb.
struct VmOpts {
    cpus: i64,
    mem: String,
    cpu: String,
    irqchip: String,
    accel: String,
    show: bool,
    net: bool,
    sound: bool,
}

impl VmOpts {
    fn from(args: &Value) -> Self {
        let or = |k: &str, d: &str| args[k].as_str().filter(|v| !v.is_empty()).unwrap_or(d).to_owned();
        Self {
            cpus: args["cpus"].as_i64().unwrap_or(4),
            mem: or("mem", "6G"),
            cpu: or("cpu", DEFAULT_CPU),
            irqchip: or("irqchip", "on"),
            accel: or("accel", "tcg"),
            show: args["show"] == true,
            net: args["net"] == true,
            sound: args["sound"] == true,
        }
    }
}

/// `screendump` writes on the WINDOWS side, so it lands in the winref dir and moves over.
/// Nudge the mouse first: Windows blanks an idle display, and a black screenshot of a stuck
/// VM is no evidence at all. Best-effort, like every QMP extra.
fn screenshot(qmp: &mut QmpClient, uid: &str, dst: &Path) {
    let tmp = winref_dir().join(format!("{uid}.ppm"));
    let attempt = |qmp: &mut QmpClient| -> Result<()> {
        for dx in [1, -1] {
            qmp.execute("input-send-event",
                json!({"events": [{"type": "rel", "data": {"axis": "x", "value": dx}}]}))?;
        }
        qmp.execute("screendump", json!({"filename": win_path(&tmp)?}))?;
        thread::sleep(Duration::from_secs(1));
        if fs::rename(&tmp, dst).is_err() {
            fs::copy(&tmp, dst)?;
            fs::remove_file(&tmp)?;
        }
        Ok(())
    };
    if attempt(qmp).is_ok() {
        timeline(dst);
    }
}

/// A small timestamped PNG of every screenshot, in shots/: one final frame cannot say
/// where typed keystrokes went or when the desktop came up; a timeline can. Best-effort.
fn timeline(shot: &Path) {
    let attempt = || -> Result<()> {
        let (w, h, px) = crate::screenshot::load_rgb(shot)?;
        // PIL's thumbnail((640, 400)): fit inside, keep the aspect ratio, never upscale.
        let scale = (640.0 / w as f64).min(400.0 / h as f64).min(1.0);
        let (tw, th) = (((w as f64 * scale).round() as u32).max(1), ((h as f64 * scale).round() as u32).max(1));
        let mut out = Vec::with_capacity((tw * th * 3) as usize);
        for y in 0..th {
            let (y0, y1) = ((y * h / th), (((y + 1) * h / th).max(y * h / th + 1)).min(h));
            for x in 0..tw {
                let (x0, x1) = ((x * w / tw), (((x + 1) * w / tw).max(x * w / tw + 1)).min(w));
                let mut sum = [0u64; 3];
                for yy in y0..y1 {
                    for xx in x0..x1 {
                        let i = ((yy * w + xx) * 3) as usize;
                        for c in 0..3 {
                            sum[c] += px[i + c] as u64;
                        }
                    }
                }
                let n = ((y1 - y0) * (x1 - x0)) as u64;
                out.extend(sum.iter().map(|v| (v / n) as u8));
            }
        }
        let dir = shot.parent().ok_or("shot has no parent")?.join("shots");
        fs::create_dir_all(&dir)?;
        let stem = shot.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let file = fs::File::create(dir.join(format!("{}-{stem}.png", local_time("%H%M%S", now()))))?;
        let mut enc = png::Encoder::new(file, tw, th);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|e| Error::new(e.to_string()))?;
        wr.write_image_data(&out).map_err(|e| Error::new(e.to_string()))?;
        Ok(())
    };
    let _ = attempt();
}

fn press(qmp: &mut QmpClient, chords: &[Vec<String>]) -> Result<()> {
    for chord in chords {
        let keys: Vec<Value> = chord.iter().map(|k| json!({"type": "qcode", "data": k})).collect();
        qmp.execute("send-key", json!({"keys": keys}))?;
        thread::sleep(Duration::from_millis(150));
    }
    Ok(())
}

fn chord(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

type Action = (f64, &'static str, Box<dyn Fn(&mut QmpClient) -> Result<()>>);

struct Boot<'a> {
    timeout: f64,
    press_keys: f64,
    finish: Option<&'a str>,
    actions: Vec<Action>,
    no_reboot: bool,
}

/// Boot, wait for QEMU to exit (the guest powers itself off), return (outcome, lines):
/// outcome is "exited" or "timeout". `press_keys` seconds of Enter presses get past the
/// ISO's "Press any key to boot from CD"; `no_reboot` makes a guest restart end QEMU.
fn boot(
    run: &mut Run,
    disk: &Path,
    vars_fd: &Path,
    cds: &[String],
    vm: &VmOpts,
    b: Boot,
    mut load_samples: Option<&mut Vec<f64>>,
) -> Result<(String, Vec<String>)> {
    let env: Environment = std::env::vars().collect();
    let (keep, said) = vm_memory::keep_winref(&env)?;
    if let Some(line) = said {
        eprintln!("[memory] {line}");
        let _ = run.log(&line, Some("winref memory"));
    }
    let asked = vm_memory::Asked {
        need: vm_memory::need(&[], &vm.mem, &vm.accel),
        landing: false,
        winref: true,
        keep,
        fair: on(&env, "VIBEOS_HOSTLOCK_FAIR"),
        meta: json!({"v": 1, "pid": std::process::id(), "kind": "boot:winref", "work_dir": run.dir}),
        timeout: Duration::from_secs(3600),
        hold: vm_memory::boot_hold(&env),
    };
    let mut memory = vm_memory::take(&host_dir(&env), &asked, &vm_memory::ask, &mut |line| {
        eprintln!("[memory] {line}");
        let _ = run.log(&line, Some("winref memory"));
    })?;
    let mut console = Console::new(&run.dir.join("guest-console.log"))?;
    let mut qmp = QmpClient::new();
    let qmp_port = qmp.listen_tcp("0.0.0.0", 0)?;
    let uid = format!("winref-{}-{}", std::process::id(), console.port);
    let p = paths();
    let argv: Vec<String> = serde_json::from_value(native("launch_argv", json!({
        "qemu": qemu_dir().join("qemu-system-x86_64.exe"),
        "uid": uid, "code": win_path(&p.code)?, "vars": win_path(vars_fd)?,
        "disk": win_path(disk)?, "cds": cds, "qmp_port": qmp_port, "console_port": console.port,
        "cpus": vm.cpus, "mem": vm.mem, "cpu": vm.cpu, "irqchip": vm.irqchip, "accel": vm.accel,
                "show": vm.show, "no_reboot": b.no_reboot, "net": vm.net, "sound": vm.sound,
    }))?)?;
    // stdout and stderr share one pipe, drained as it fills (Python read it only at exit).
    let mut fds = [0 as libc::c_int; 2];
    // SAFETY: pipe2 fills the two descriptors we then own.
    if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    use std::os::fd::FromRawFd;
    // SAFETY: both descriptors were just created and are owned here exactly once.
    let (mut reader, writer) = unsafe { (fs::File::from_raw_fd(fds[0]), std::os::fd::OwnedFd::from_raw_fd(fds[1])) };
    let mut proc: Child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::from(writer.try_clone()?))
        .stderr(Stdio::from(writer))
        .spawn()?;
    let output = thread::spawn(move || {
        let mut s = Vec::new();
        let _ = reader.read_to_end(&mut s);
        String::from_utf8_lossy(&s).into_owned()
    });
    let running = |proc: &mut Child| proc.try_wait().ok().flatten().is_none();
    let result = (|| -> Result<String> {
        if qmp.accept(Duration::from_secs(120)).is_err() {
            // Not fatal: QMP only drives the extras, each of which tolerates a dead monitor.
            // A run that missed the connection still booted, ran its payload and powered
            // off; the verdict comes from the console.
            run.log("QMP never connected; continuing without it", Some("winref qmp"))?;
        } else {
            // It has answered from its main loop, so Windows' figures have all its memory. Without
            // an answer it goes on counting as one that starts.
            vm_memory::running(&mut memory)?;
        }
        let t0 = Instant::now();
        while t0.elapsed().as_secs_f64() < b.press_keys && running(&mut proc) {
            if qmp.execute("send-key", json!({"keys": [{"type": "qcode", "data": "ret"}]})).is_err() {
                break;
            }
            thread::sleep(Duration::from_millis(500));
        }
        let mut deadline = Instant::now() + Duration::from_secs_f64(b.timeout.max(0.0));
        let booted = Instant::now();
        let mut pending = b.actions;
        pending.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut pending = std::collections::VecDeque::from(pending);
        let mut next_shot = Instant::now();
        let mut finished_at: Option<Instant> = None;
        let mut powered_down = false;
        while running(&mut proc) && Instant::now() < deadline {
            // The guest asking to power off is not enough: a shutdown requested from
            // FirstLogonCommands came back as a RESTART. Once the guest says it is done,
            // press the power button.
            while pending.front().is_some_and(|a| booted.elapsed().as_secs_f64() >= a.0) {
                let (_, name, act) = pending.pop_front().unwrap();
                if let Err(e) = act(&mut qmp) {
                    run.log(&format!("action failed: {}", e.message), Some("winref action"))?;
                }
                thread::sleep(Duration::from_secs(5));
                screenshot(&mut qmp, &uid, &run.dir.join(format!("after-{name}.ppm")));
            }
            if let Some(fin) = b.finish {
                if finished_at.is_none() && console.lines().iter().any(|l| l.starts_with(fin)) {
                    finished_at = Some(Instant::now());
                }
            }
            if let Some(at) = finished_at {
                if !powered_down && Instant::now() > at + Duration::from_secs(60) {
                    let _ = qmp.execute("system_powerdown", json!({}));
                    powered_down = true;
                    deadline = deadline.min(Instant::now() + Duration::from_secs(600));
                }
            }
            // The last screen is the only evidence of a crash QEMU does not survive.
            if Instant::now() >= next_shot {
                screenshot(&mut qmp, &uid, &run.dir.join("last-screen.ppm"));
                next_shot = Instant::now() + Duration::from_secs_f64(shot_interval());
                if let Some(samples) = load_samples.as_deref_mut() {
                    samples.push(round1(loadavg()[0]));
                }
            }
            thread::sleep(Duration::from_secs(5));
        }
        if running(&mut proc) {
            screenshot(&mut qmp, &uid, &run.dir.join("last-screen.ppm"));
            kill_by_uid(&uid)?;
            return Ok("timeout".into());
        }
        Ok("exited".into())
    })();
    if running(&mut proc) {
        let _ = kill_by_uid(&uid);
    }
    let exited = result.as_ref().is_ok_and(|o| o == "exited");
    let _ = proc.wait();
    let out = output.join().unwrap_or_default();
    if exited {
        run.log(&out, Some("qemu output"))?;
    }
    console.close();
    if !console.connected.load(Ordering::SeqCst) {
        run.log("the guest's console never connected: this boot's output is not in guest-console.log, \
                 whatever the payload did", Some("winref console"))?;
        run.extra["silent_boots"] = json!(run.extra["silent_boots"].as_u64().unwrap_or(0) + 1);
    }
    Ok((result?, console.lines()))
}

fn add_stage(run: &mut Run, s: &Value) {
    let st = match s["status"].as_str().unwrap_or("ok") {
        "fail" => "fail",
        "skip" => "skip",
        "warn" => "warn",
        _ => "ok",
    };
    let salient = s["salient"].as_array().into_iter().flatten()
        .filter_map(|l| l.as_str().map(str::to_owned)).collect();
    run.add(Stage::new(s["name"].as_str().unwrap_or(""), st, s["detail"].as_str().unwrap_or("")).salient(salient));
}

fn fail(run: &mut Run, name: &str, detail: impl Into<String>) {
    run.add(Stage::new(name, "fail", detail));
}

fn install(repo: &Path, args: &Value) -> Result<u8> {
    let mut run = Run::new("winref-install", "x64")?;
    let p = paths();
    let wd = winref_dir();
    if let Some(adopt) = args["adopt"].as_str().filter(|a| !a.is_empty()) {
        return self::adopt(run, Path::new(adopt), repo);
    }
    let load = loadavg();
    run.extra["host_load_start"] = json!(load.iter().map(|x| round1(*x)).collect::<Vec<_>>());
    let max = install_max_load();
    if load[1] > max {
        let detail = format!("host 5-min load {:.1} > {max:.0}: an install under load came out broken \
                              (2026-11-29); wait for a quiet host", load[1]);
        if args["allow_busy"] != true {
            fail(&mut run, "host-load", detail);
            return run.finalize(repo);
        }
        run.log(&format!("WARNING --allow-busy: {detail}"), Some("winref host load"))?;
        println!("winref install: WARNING --allow-busy: {detail}");
    }
    let iso = PathBuf::from(s(args, "iso"));
    if s(args, "iso").is_empty() || !iso.is_file() {
        let shown = if s(args, "iso").is_empty() { ".".into() } else { iso.display().to_string() };
        fail(&mut run, "iso", format!("no ISO at {shown}"));
        return run.finalize(repo);
    }
    let disk = wd.join("install.qcow2");
    let work_vars = wd.join("install-vars.fd");
    let resume = args["resume"] == true && disk.is_file() && work_vars.is_file();
    if args["resume"] == true && !resume {
        fail(&mut run, "resume", format!("no install in progress at {}", disk.display()));
        return run.finalize(repo);
    }
    if p.base.exists() && args["force"] != true {
        fail(&mut run, "base", format!("{} exists; --force reinstalls over it", p.base.display()));
        return run.finalize(repo);
    }
    let disk_size = args["disk_size"].as_str().unwrap_or("80G");
    fs::create_dir_all(&wd)?;
    fs::copy(OVMF_CODE, &p.code)?;
    if !resume {
        fs::copy(OVMF_VARS, &work_vars)?;
        let _ = fs::remove_file(&disk);
        let cp = qemu_img(&["create".into(), "-f".into(), "qcow2".into(), win_path(&disk)?, disk_size.into()])?;
        if cp["returncode"] != 0 {
            fail(&mut run, "disk", stderr_head(&cp, 300));
            return run.finalize(repo);
        }
    }
    {
        let td = tempfile::tempdir()?;
        let stage = td.path().join("cd");
        let assets = repo.join("qemu/winref");
        fs::create_dir_all(stage.join("winref"))?;
        fs::copy(assets.join("autounattend.xml"), stage.join("autounattend.xml"))?;
        for f in ["setup.ps1", "boot.ps1"] {
            fs::copy(assets.join(f), stage.join("winref").join(f))?;
        }
        make_iso(&stage, &wd.join("unattend.iso"), "WINREF")?;
    }
    run.add(Stage::new("prepare", "ok", format!("{}{} ({disk_size}), answer-file CD",
        if resume { "resuming " } else { "" }, disk.display())));
    let vm = VmOpts::from(args);
    let mut samples = Vec::new();
    let (outcome, lines) = boot(&mut run, &disk, &work_vars,
        &[win_path(&iso)?, win_path(&wd.join("unattend.iso"))?], &vm,
        Boot {
            timeout: f(args, "timeout", 3.0 * 3600.0),
            // Only the FIRST boot must take the CD; TCG reaches the prompt far later.
            press_keys: if resume { 0.0 } else if vm.accel == "tcg" { 90.0 } else { 40.0 },
            finish: Some("WINREF-SETUP: done"),
            actions: Vec::new(),
            no_reboot: false,
        },
        Some(&mut samples))?;
    if !samples.is_empty() {
        run.extra["host_load_max"] = json!(samples.iter().cloned().fold(f64::MIN, f64::max));
        run.extra["host_load_mean"] = json!(round1(samples.iter().sum::<f64>() / samples.len() as f64));
    }
    let got = native("install_result", json!({"lines": lines, "outcome": outcome}))?;
    run.extra["setup_lines"] = got["setup_lines"].clone();
    if !got["stage"].is_null() {
        run.classification = got["classification"].as_str().unwrap_or("").into();
        add_stage(&mut run, &got["stage"]);
        return run.finalize(repo);
    }
    promote(&mut run, &disk, &work_vars, got["build"].as_str().unwrap_or(""), &iso.display().to_string(), &vm.cpu)?;
    run.finalize(repo)
}

/// Make a finished install the base image, record it, and keep a pristine copy.
fn promote(run: &mut Run, disk: &Path, vars_fd: &Path, build: &str, iso: &str, cpu: &str) -> Result<()> {
    let p = paths();
    fs::rename(disk, &p.base)?;
    fs::rename(vars_fd, &p.vars)?;
    let fields = [
        ("installed", json!(local_time("%Y-%m-%d %H:%M:%S", now()))),
        ("iso", json!(iso)),
        ("setup", json!(build)),
        ("cpu", json!(cpu)),
    ];
    fs::write(&p.state, ordered_json(&fields))?;
    run.extra["winref"] = Value::Object(fields.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect());
    run.add(Stage::new("install", "ok", build));
    // An install costs ~2 h under TCG; keep the pristine result apart from the live base.
    let snap = snapshot(POST_INSTALL, false)?;
    run.add(Stage::new("snapshot", "ok", snap.display().to_string()));
    Ok(())
}

/// Promote install.qcow2 from an install run whose setup finished but whose VM never
/// exited. The evidence is that run's console, not anyone's say-so.
fn adopt(mut run: Run, install_run: &Path, repo: &Path) -> Result<u8> {
    let console = install_run.join("guest-console.log");
    let lines: Vec<String> = if console.is_file() {
        String::from_utf8_lossy(&fs::read(&console)?).lines().map(str::to_owned).collect()
    } else {
        Vec::new()
    };
    let got = native("install_result", json!({"lines": lines, "outcome": "exited"}))?;
    let disk = winref_dir().join("install.qcow2");
    let vars_fd = winref_dir().join("install-vars.fd");
    if got["done"] != true || !disk.is_file() || !vars_fd.is_file() {
        fail(&mut run, "adopt", format!("need `WINREF-SETUP: done` in {} and an install disk", console.display()));
        return run.finalize(repo);
    }
    let name = install_run.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    promote(&mut run, &disk, &vars_fd, got["build"].as_str().unwrap_or(""), &format!("adopted from {name}"), DEFAULT_CPU)?;
    run.finalize(repo)
}

/// Copy a (large) file, on the Windows side when both ends are Windows paths: a DrvFS
/// sendfile of a 20 GB qcow2 failed with ENOMEM, and a same-drive Copy-Item never crosses
/// the WSL boundary.
fn copy_big(src: &Path, dst: &Path) -> Result<()> {
    let (ws, wd) = match (win_path(src), win_path(dst)) {
        (Ok(a), Ok(b)) => (a, b),
        _ => (String::new(), String::new()),
    };
    let size = fs::metadata(src)?.len();
    if ws.is_empty() || wd.is_empty() || size < 64 << 20 {
        fs::copy(src, dst)?;
        return Ok(());
    }
    let mut err = String::new();
    // Twice: launching powershell.exe through interop itself fails now and then.
    for _ in 0..2 {
        let cp = bounded(vec!["powershell.exe".into(), "-NoProfile".into(), "-Command".into(),
            format!("Copy-Item -LiteralPath '{ws}' -Destination '{wd}' -Force -ErrorAction Stop")], None)?;
        if cp["returncode"] == 0 && fs::metadata(dst).is_ok_and(|m| m.is_file() && m.len() == size) {
            return Ok(());
        }
        let e = cp["stderr"].as_str().unwrap_or("").trim();
        err = e.chars().rev().take(300).collect::<Vec<_>>().into_iter().rev().collect();
    }
    Err(Error::new(format!("copy {} -> {} failed: {err}", src.display(), dst.display())))
}

/// Full copies of the base disk, its UEFI variables and state.json into snapshots/<name>:
/// copies, not qcow2 internal snapshots, which a reinstall would delete with base.qcow2.
fn snapshot(name: &str, overwrite: bool) -> Result<PathBuf> {
    let p = paths();
    let dst = p.snapshots.join(name);
    if dst.exists() && !overwrite {
        return Err(Error::new(format!("snapshot '{name}' exists at {}", dst.display())).with_kind("FileExistsError"));
    }
    let tmp = p.snapshots.join(format!(".{name}.partial"));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp)?;
    for f in [&p.base, &p.vars, &p.state] {
        if f.is_file() {
            copy_big(f, &tmp.join(f.file_name().unwrap()))?;
        }
    }
    if dst.exists() {
        fs::remove_dir_all(&dst)?;
    }
    fs::rename(&tmp, &dst)?;
    Ok(dst)
}

fn cmd_snapshot(args: &Value) -> Result<u8> {
    if !paths().base.is_file() {
        println!("winref snapshot: no base image to snapshot");
        return Ok(1);
    }
    let name = args["name"].as_str().unwrap_or(POST_INSTALL);
    match snapshot(name, args["force"] == true) {
        Ok(dst) => {
            println!("winref snapshot: {}", dst.display());
            Ok(0)
        }
        Err(e) if e.kind.as_deref() == Some("FileExistsError") => {
            println!("winref snapshot: {} (--force replaces it)", e.message);
            Ok(1)
        }
        Err(e) => Err(e),
    }
}

fn cmd_restore(args: &Value) -> Result<u8> {
    let p = paths();
    let name = args["name"].as_str().unwrap_or(POST_INSTALL);
    let src = p.snapshots.join(name);
    if !src.join(p.base.file_name().unwrap()).is_file() {
        let mut have: Vec<String> = fs::read_dir(&p.snapshots).into_iter().flatten().flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        have.sort();
        let have = if have.is_empty() { "none".into() } else { have.join(", ") };
        println!("winref restore: no snapshot '{name}' (have: {have})");
        return Ok(1);
    }
    for f in [&p.base, &p.vars, &p.state] {
        let from = src.join(f.file_name().unwrap());
        if from.is_file() {
            let tmp = f.with_file_name(format!("{}.restoring", f.file_name().unwrap().to_string_lossy()));
            copy_big(&from, &tmp)?;
            fs::rename(&tmp, f)?;
        }
    }
    println!("winref restore: base <- {}", src.display());
    Ok(0)
}

/// Boot a throwaway overlay with `payload` as a CD, run its run.cmd, and grade the run.
/// Writes output.txt; returns the output lines, or None when the payload never finished.
/// `relaunch`: how many times to boot the SAME overlay again when QEMU dies under the
/// guest; the overlay keeps what a resumable payload recorded in C:\winref.
fn run_payload(run: &mut Run, payload: &Path, args: &Value, relaunch: u32) -> Result<Option<Vec<String>>> {
    let p = paths();
    if !p.base.is_file() {
        fail(run, "base", "no base image: vibeos-cli winref install --iso ...");
        return Ok(None);
    }
    if !payload.join("run.cmd").is_file() {
        fail(run, "payload", format!("no run.cmd in {}", payload.display()));
        return Ok(None);
    }
    let rd = p.runs.join(run.dir.file_name().unwrap());
    fs::create_dir_all(&rd)?;
    let vm = VmOpts::from(args);
    let booted = (|| -> Result<Option<(String, Vec<String>)>> {
        let overlay = rd.join("overlay.qcow2");
        let cp = qemu_img(&["create".into(), "-f".into(), "qcow2".into(), "-b".into(), win_path(&p.base)?,
                            "-F".into(), "qcow2".into(), win_path(&overlay)?])?;
        if cp["returncode"] != 0 {
            fail(run, "overlay", stderr_head(&cp, 300));
            return Ok(None);
        }
        let vars_fd = rd.join("vars.fd");
        fs::copy(&p.vars, &vars_fd)?;
        make_iso(payload, &rd.join("payload.iso"), "PAYLOAD")?;
        let mut lines = Vec::new();
        let deadline = Instant::now() + Duration::from_secs_f64(f(args, "timeout", RUN_TIMEOUT).max(0.0));
        let mut lost = 0;
        let outcome = loop {
            let left = deadline.saturating_duration_since(Instant::now()).as_secs_f64();
            let (outcome, got) = boot(run, &overlay, &vars_fd, &[win_path(&rd.join("payload.iso"))?], &vm,
                Boot {
                    timeout: left.max(60.0),
                    press_keys: 0.0,
                    finish: Some("WINREF: poweroff"),
                    actions: Vec::new(),
                    // Only a resumable payload (kmtest) may live through a reboot.
                    no_reboot: relaunch == 0,
                },
                None)?;
            let powered_off = got.iter().any(|l| l.starts_with("WINREF: poweroff"));
            lines.extend(got);
            if outcome != "exited" || powered_off || lost >= relaunch {
                break outcome;
            }
            lost += 1;
            run.log(&format!("QEMU exited and the payload's end was not seen; booting the same overlay again \
                              ({lost}/{relaunch})"), Some("winref relaunch"))?;
        };
        run.extra["vm_lost"] = json!(lost);
        Ok(Some((outcome, lines)))
    })();
    if args["keep"] != true {
        let _ = fs::remove_dir_all(&rd);
    }
    let Some((outcome, lines)) = booted? else {
        return Ok(None);
    };
    let got = native("payload_result", json!({"lines": lines, "outcome": outcome}))?;
    let out: Vec<String> = serde_json::from_value(got["output"].clone()).unwrap_or_default();
    let output = run.dir.join("output.txt");
    fs::write(&output, out.join("\n") + if out.is_empty() { "" } else { "\n" })?;
    run.extra["windows"] = got["windows"].clone();
    run.extra["payload"] = json!(payload);
    run.extra["payload_exit"] = got["payload_exit"].clone();
    run.extra["output"] = json!(output);
    run.extra["output_lines"] = json!(out.len());
    add_stage(run, &got["stage"]);
    if got["ok"] != true {
        run.classification = got["classification"].as_str().unwrap_or("").into();
        return Ok(None);
    }
    Ok(Some(out))
}

fn cmd_run(repo: &Path, args: &Value) -> Result<u8> {
    let mut run = Run::new("winref-run", "x64")?;
    run_payload(&mut run, Path::new(s(args, "payload")), args, 0)?;
    run.finalize(repo)
}

/// kmtest's own lists, read by the module the Python door loaded
/// (tools/payloads/kmtest/test_kmtest_lists.py) so there is one parser of the testlists.
fn kmtest_lists(repo: &Path, env: &Environment) -> Result<(Vec<String>, BTreeSet<String>)> {
    let code = "import json,sys; sys.path.insert(0, sys.argv[1]); import test_kmtest_lists as m; \
                print(json.dumps([m.listed('amd64'), sorted(m.built_tests('amd64'))]))";
    let dir = repo.join("tools/payloads/kmtest");
    let out = Command::new(crate::cli_controller::python(repo, env))
        .args(["-c", code]).arg(&dir).current_dir(repo).stdin(Stdio::null()).output()?;
    if !out.status.success() {
        return Err(Error::new(format!("kmtest lists: {}", String::from_utf8_lossy(&out.stderr).trim())));
    }
    let (listed, built): (Vec<String>, Vec<String>) = serde_json::from_slice(&out.stdout)?;
    Ok((listed, built.into_iter().collect()))
}

/// Ok(count) or Err(detail) for a "corpus" failure (Python's FileNotFoundError).
fn stage_kmtest(stage: &Path, repo: &Path, env: &Environment, only: &[String]) -> Result<std::result::Result<usize, String>> {
    let (listed, built) = kmtest_lists(repo, env)?;
    let mut tests = crate::winref::kmtest_order(&listed, &built);
    if !only.is_empty() {
        let mut unknown: Vec<&String> = only.iter().filter(|t| !tests.contains(t)).collect();
        unknown.sort();
        unknown.dedup();
        if !unknown.is_empty() {
            let shown: Vec<String> = unknown.iter().map(|t| format!("'{t}'")).collect();
            return Ok(Err(format!("--only names tests kmtest does not build: [{}]", shown.join(", "))));
        }
        tests.retain(|t| only.contains(t));
    }
    copy2(&repo.join("qemu/winref/kmtest-sweep.ps1"), &stage.join("kmtest-sweep.ps1"))?;
    fs::write(stage.join("bin/kmtest-tests.txt"), tests.join("\n") + "\n")?;
    fs::write(stage.join("run.cmd"),
        "@powershell -NoProfile -ExecutionPolicy Bypass -File \"%~dp0kmtest-sweep.ps1\" -Bin \"%~dp0bin\"\r\n")?;
    Ok(Ok(tests.len()))
}

/// The guest's own sweep, unmodified: every suite the build produced, with NO quarantine
/// (those protect the GUEST; Windows needs no protecting).
fn stage_apitest(stage: &Path, repo: &Path) -> Result<std::result::Result<usize, String>> {
    let sweep = repo.join("tools/payloads/apitest/apitest-sweep-amd64.exe");
    if !sweep.is_file() {
        return Ok(Err(format!("{}; fix: bash tools/payloads/apitest/build.sh amd64", sweep.display())));
    }
    let cp = bounded(vec![repo.join("tools/codegen").display().to_string(), "apitest-suites".into(),
                          "--arch".into(), "amd64".into(), "--discover-json".into()], Some(180))?;
    if cp["returncode"] != 0 {
        return Err(Error::new(format!("tools/codegen apitest-suites exited {}: {}",
            cp["returncode"], cp["stderr"].as_str().unwrap_or("").trim())));
    }
    let suites: Vec<String> = serde_json::from_str(cp["stdout"].as_str().unwrap_or(""))?;
    copy2(&sweep, &stage.join("bin/apitest-sweep.exe"))?;
    fs::write(stage.join("bin/apitest-suites.txt"), suites.join("\n") + "\n")?;
    fs::write(stage.join("run.cmd"),
        "@echo off\r\nxcopy /e /i /y /q \"%~dp0bin\" \"%SystemRoot%\\bin\" >nul\r\n\"%SystemRoot%\\bin\\apitest-sweep.exe\"\r\n")?;
    Ok(Ok(suites.len()))
}

/// `winref kmtest|apitest`: the conformance lane's suites, graded by Windows 11 itself,
/// running the guest's own binaries from this tree's build-amd64.
fn cmd_suite(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let suite = s(args, "winref_cmd").to_owned();
    let mut run = Run::new(&format!("winref-{suite}"), "x64")?;
    if let Some(prev) = args["regrade"].as_str().filter(|r| !r.is_empty()) {
        // Grade a finished run's output again without booting Windows: the output is what
        // Windows did, and it does not go stale.
        let prev = PathBuf::from(prev);
        let summary: Value = serde_json::from_slice(&fs::read(prev.join("summary.json"))?)?;
        let extra = if summary.get("extra").is_some() { &summary["extra"] } else { &summary };
        for k in ["windows", "corpus_built", "corpus_files", "listed"] {
            run.extra[k] = extra.get(k).cloned().unwrap_or(Value::Null);
        }
        run.extra["regraded"] = json!(prev);
        let text = fs::read_to_string(prev.join("output.txt"))?;
        let out: Vec<String> = text.lines().map(str::to_owned).collect();
        let name = prev.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        run.add(Stage::new("run", "ok", format!("regrade of {name}: {} lines", out.len())));
        return grade(run, &suite, &out, args, repo);
    }
    let manifest = repo.join("build-amd64/boot/livecd.Debug.lst");
    let files: Vec<(String, PathBuf)> = if manifest.is_file() {
        crate::winref::staged_bin(&fs::read_to_string(&manifest)?, repo)
            .into_iter().map(|(n, p)| (n, PathBuf::from(p))).collect()
    } else {
        Vec::new()
    };
    let mut missing: Vec<&String> = files.iter().filter(|(_, p)| !p.is_file()).map(|(n, _)| n).collect();
    missing.sort();
    if files.is_empty() || !missing.is_empty() {
        let head = if missing.is_empty() {
            format!("no reactos/bin in {}; ", manifest.display())
        } else {
            let eg: Vec<String> = missing.iter().take(3).map(|n| format!("'{n}'")).collect();
            format!("{} staged file(s) missing, e.g. [{}]; ", missing.len(), eg.join(", "))
        };
        fail(&mut run, "corpus", head + "fix: ./vibeos-cli build --arch amd64 --kmtests --apitests --no-wow64-stage");
        return run.finalize(repo);
    }
    let stage = run.dir.join("payload");
    fs::create_dir_all(stage.join("bin"))?;
    for (name, src) in &files {
        let dst = stage.join("bin").join(name);
        fs::create_dir_all(dst.parent().unwrap())?;
        copy2(src, &dst)?;
    }
    let only: Vec<String> = args["only"].as_array().into_iter().flatten()
        .filter_map(|v| v.as_str().map(str::to_owned)).collect();
    let staged = if suite == "kmtest" {
        stage_kmtest(&stage, repo, env, &only)?
    } else {
        stage_apitest(&stage, repo)?
    };
    let count = match staged {
        Ok(n) => n,
        Err(detail) => {
            fail(&mut run, "corpus", detail);
            return run.finalize(repo);
        }
    };
    let newest = files.iter()
        .filter_map(|(_, p)| fs::metadata(p).ok()?.modified().ok())
        .max()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);
    run.extra["corpus_files"] = json!(files.len());
    run.extra["corpus_built"] = json!(local_time("%Y-%m-%d %H:%M:%S", newest));
    run.extra["listed"] = json!(count);
    // Only the kmtest sweep resumes (its progress lives on C:); each kmtest that bugchecks
    // Windows costs one relaunch.
    let out = run_payload(&mut run, &stage, args, if suite == "kmtest" { 10 } else { 0 })?;
    if args["keep"] != true {
        let _ = fs::remove_dir_all(&stage);
    }
    match out {
        None => run.finalize(repo),
        Some(out) => grade(run, &suite, &out, args, repo),
    }
}

fn grade(mut run: Run, suite: &str, out: &[String], args: &Value, repo: &Path) -> Result<u8> {
    let guest_path = repo.join("tools/conformance-baseline/amd64").join(format!("{suite}.txt"));
    let guest = if guest_path.is_file() { json!(fs::read_to_string(&guest_path)?) } else { Value::Null };
    let only = args["only"].as_array().is_some_and(|a| !a.is_empty());
    let got = native("grade", json!({
        "suite": suite, "out": out, "guest": guest, "guest_path": guest_path, "run_dir": run.dir,
        "windows": run.extra["windows"], "corpus_built": run.extra["corpus_built"],
        "regraded": run.extra["regraded"], "write_baseline": args["write_baseline"] == true,
        "only": only,
    }))?;
    fs::write(run.dir.join(format!("{suite}.txt")), got["table"].as_str().unwrap_or(""))?;
    let column: Vec<&str> = got["column"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    fs::write(run.dir.join("column.txt"), column.join("\n") + "\n")?;
    for (k, v) in got["extra"].as_object().into_iter().flatten() {
        run.extra[k] = v.clone();
    }
    for st in got["stages"].as_array().into_iter().flatten() {
        add_stage(&mut run, st);
    }
    if let Some(c) = got["classification"].as_str().filter(|c| !c.is_empty()) {
        run.classification = c.into();
    }
    if let Some(baseline) = got["baseline"].as_str() {
        let dst = repo.join("tools/conformance-baseline").join(WIN_BASELINE).join(format!("{suite}.txt"));
        fs::create_dir_all(dst.parent().unwrap())?;
        fs::write(&dst, baseline)?;
        run.extra["baseline"] = json!(dst);
    }
    run.finalize(repo)
}

/// Copy Setup's logs and C:\winref out of a STOPPED VM's disk without booting it: 7-Zip
/// reads the qcow2's GPT, qemu-img copies the Windows partition out raw, 7-Zip reads NTFS.
fn cmd_logs(args: &Value) -> Result<u8> {
    let p = paths();
    let wd = winref_dir();
    let mut image = match args["image"].as_str().filter(|i| !i.is_empty()) {
        Some(i) => PathBuf::from(i),
        None => wd.join("install.qcow2"),
    };
    if !image.is_file() {
        image = p.base.clone();
    }
    let out = match args["out"].as_str().filter(|o| !o.is_empty()) {
        Some(o) => PathBuf::from(o),
        None => wd.join("logs").join(local_time("%Y%m%d-%H%M%S", now())),
    };
    let listing = bounded(vec![seven_zip().display().to_string(), "l".into(), "-slt".into(), win_path(&image)?], None)?;
    let stdout = listing["stdout"].as_str().unwrap_or("");
    let (off, size) = crate::winref::largest_ntfs(stdout)?;
    if size == 0 {
        let tail = |t: &str| t.chars().rev().take(300).collect::<Vec<_>>().into_iter().rev().collect::<String>();
        return Err(Error::new(format!("no NTFS partition in {}: {} {}", image.display(), tail(stdout),
            tail(listing["stderr"].as_str().unwrap_or("")))));
    }
    let (skip, count) = crate::winref::dd_window(off, size)?;
    let raw = wd.join("logs-partition.ntfs");
    let extracted = (|| -> Result<()> {
        let cp = qemu_img(&["dd".into(), "-f".into(), "qcow2".into(), "-O".into(), "raw".into(), "bs=1M".into(),
            format!("skip={skip}"), format!("count={count}"), format!("if={}", win_path(&image)?),
            format!("of={}", win_path(&raw)?)])?;
        if cp["returncode"] != 0 {
            return Err(Error::new(format!("qemu-img dd: {}", cp["stderr"].as_str().unwrap_or("").trim())));
        }
        fs::create_dir_all(&out)?;
        let mut argv = vec![seven_zip().display().to_string(), "x".into(), "-tntfs".into(), win_path(&raw)?,
                            format!("-o{}", win_path(&out)?)];
        argv.extend(LOG_PATHS.iter().map(|s| (*s).to_owned()));
        argv.push("-y".into());
        bounded(argv, None)?;
        Ok(())
    })();
    let _ = fs::remove_file(&raw);
    extracted?;
    let mut got = Vec::new();
    let mut stack = vec![out.clone()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                got.push(path.strip_prefix(&out).unwrap_or(&path).display().to_string());
            }
        }
    }
    got.sort();
    println!("winref logs: {} -> {}", image.file_name().unwrap_or_default().to_string_lossy(), out.display());
    for f in &got {
        println!("  {f}");
    }
    if got.is_empty() {
        println!("  (nothing extracted)");
    }
    Ok(u8::from(got.is_empty()))
}

/// Run a PowerShell script ELEVATED inside the BASE image, then power off. Success needs
/// the script's own `WINREF-MAINT: done`; `--keys` types it into Win+R over QMP for a base
/// whose runner does not work.
fn cmd_maint(repo: &Path, args: &Value) -> Result<u8> {
    let mut run = Run::new("winref-maint", "x64")?;
    let p = paths();
    let wd = winref_dir();
    let script = PathBuf::from(s(args, "script"));
    if !p.base.is_file() || !script.is_file() {
        fail(&mut run, "inputs", "need a base image and a script");
        return run.finalize(repo);
    }
    let keys = args["keys"] == true;
    {
        let td = tempfile::tempdir()?;
        let cd = td.path().join("cd");
        fs::create_dir(&cd)?;
        fs::copy(&script, cd.join("maint.ps1"))?;
        fs::copy(repo.join("qemu/winref/boot.ps1"), cd.join("boot.ps1"))?;
        if !keys {
            fs::write(cd.join("run.cmd"),
                "@set WINREF_RUNNER=1\r\n@powershell -NoProfile -ExecutionPolicy Bypass -File \"%~dp0maint.ps1\"\r\n")?;
        }
        make_iso(&cd, &wd.join("maint.iso"), "MAINT")?;
    }
    let vm = VmOpts::from(args);
    let settle = args["settle"].as_f64().unwrap_or(if vm.accel == "tcg" { 1800.0 } else { 300.0 });
    let actions: Vec<Action> = if keys {
        vec![
            (settle, "type_command", Box::new(|qmp: &mut QmpClient| {
                press(qmp, &[chord(&["meta_l", "r"])])?;
                thread::sleep(Duration::from_secs(3));
                press(qmp, &crate::winref::keys_for(MAINT_COMMAND)?)?;
                press(qmp, &[chord(&["ctrl", "shift", "ret"])])
            })),
            (settle + 30.0, "consent", Box::new(|qmp: &mut QmpClient| press(qmp, &[chord(&["alt", "y"])]))),
        ]
    } else {
        Vec::new()
    };
    let (outcome, lines) = boot(&mut run, &p.base, &p.vars, &[win_path(&wd.join("maint.iso"))?], &vm,
        Boot { timeout: f(args, "timeout", RUN_TIMEOUT * 2.0), press_keys: 0.0,
               finish: Some("WINREF: poweroff"), actions, no_reboot: true },
        None)?;
    let got = native("maint_result", json!({"lines": lines, "outcome": outcome}))?;
    run.extra["maint_lines"] = got["maint_lines"].clone();
    add_stage(&mut run, &got["stage"]);
    run.finalize(repo)
}

fn cmd_status() -> Result<u8> {
    let p = paths();
    if !p.base.is_file() {
        println!("winref: not installed ({} missing)", p.base.display());
        return Ok(1);
    }
    let state = if p.state.is_file() { object_in_order(&fs::read_to_string(&p.state)?)? } else { Vec::new() };
    let size = fs::metadata(&p.base)?.len() as f64 / 1e9;
    println!("winref: {} ({size:.1} GB on disk)", p.base.display());
    for (k, v) in state {
        println!("  {k}: {}", py_str(&v));
    }
    Ok(0)
}

/// `vibeos-cli winref <install|run|kmtest|apitest|status|logs|snapshot|maint|restore>`.
pub fn winref(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    match s(args, "winref_cmd") {
        "install" => install(repo, args),
        "run" => cmd_run(repo, args),
        "kmtest" | "apitest" => cmd_suite(repo, env, args),
        "status" => cmd_status(),
        "logs" => cmd_logs(args),
        "snapshot" => cmd_snapshot(args),
        "maint" => cmd_maint(repo, args),
        "restore" => cmd_restore(args),
        other => Err(Error::new(format!("unknown winref verb {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_json_keeps_pythons_key_order_both_ways() {
        let text = ordered_json(&[("installed", json!("t")), ("iso", json!("i")), ("setup", json!("s")), ("cpu", json!("c"))]);
        assert_eq!(text, "{\n  \"installed\": \"t\",\n  \"iso\": \"i\",\n  \"setup\": \"s\",\n  \"cpu\": \"c\"\n}");
        let keys: Vec<String> = object_in_order(&text).unwrap().into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["installed", "iso", "setup", "cpu"]);
    }

    #[test]
    fn a_console_collects_lines_without_their_carriage_returns() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("guest-console.log");
        let mut c = Console::new(&log).unwrap();
        let mut s = std::net::TcpStream::connect(("127.0.0.1", c.port)).unwrap();
        s.write_all(b"WINREF: ready\r\nOUT: a\npartial").unwrap();
        drop(s);
        let t = Instant::now();
        while c.lines().len() < 2 && t.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(20));
        }
        c.close();
        assert_eq!(c.lines(), ["WINREF: ready", "OUT: a"]);
        assert_eq!(fs::read(&log).unwrap(), b"WINREF: ready\r\nOUT: a\npartial");
        assert!(c.connected.load(Ordering::SeqCst));
    }

    #[test]
    fn a_console_nobody_connected_to_closes_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = Console::new(&dir.path().join("guest-console.log")).unwrap();
        c.close();
        assert!(!c.connected.load(Ordering::SeqCst));
        assert!(c.lines().is_empty());
    }
}
