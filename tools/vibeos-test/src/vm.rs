//! Owned QEMU sessions and independent lifetime guardians.
use crate::{
    admission::{host_dir, on, port_handshake, Admission, HeldLock},
    backend,
    protocol::{QmpClient, SerialClient},
};
use crate::{vm_memory, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::{
        fd::FromRawFd,
        unix::process::{CommandExt, ExitStatusExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
fn dur(value: f64) -> Result<Duration> {
    if !value.is_finite() || value < 0.0 {
        return Err("timeout must be finite and nonnegative".into());
    }
    Ok(Duration::from_secs_f64(value))
}
fn tick(pid: u32) -> Option<u64> {
    let s = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    s.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()
}
fn alive(pid: u32, start: u64) -> bool {
    if tick(pid) != Some(start) {
        return false;
    }
    fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|s| {
            s.rsplit_once(')')
                .and_then(|(_, tail)| tail.split_whitespace().next())
                .map(|state| state != "Z" && state != "X")
        })
        .unwrap_or(false)
}
fn atomic_json(path: &Path, value: &Value) -> Result<()> {
    let parent = path.parent().ok_or("receipt has no parent")?;
    fs::create_dir_all(parent)?;
    let mut f = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut f, value)?;
    f.write_all(b"\n")?;
    f.flush()?;
    f.persist(path)
        .map_err(|e| Error::new(format!("publish {}: {}", path.display(), e.error)))?;
    Ok(())
}
fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn active_group(group: u32) -> Result<bool> {
    for e in fs::read_dir("/proc")? {
        let e = e?;
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        if pid == group {
            continue;
        }
        let s = match fs::read_to_string(e.path().join("stat")) {
            Ok(v) => v,
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    || e.raw_os_error() == Some(libc::ESRCH) =>
            {
                continue
            }
            Err(e) => return Err(e.into()),
        };
        let fields: Vec<_> = s
            .rsplit_once(')')
            .ok_or("invalid owned group process stat")?
            .1
            .split_whitespace()
            .collect();
        if fields.get(2).and_then(|s| s.parse::<u32>().ok()) == Some(group)
            && !matches!(fields.first(), Some(&"Z" | &"X"))
        {
            return Ok(true);
        }
    }
    Ok(false)
}
fn stop_group(group: u32) -> Result<()> {
    let start = Instant::now();
    loop {
        let signal = if start.elapsed() < Duration::from_secs(5) {
            libc::SIGTERM
        } else {
            libc::SIGKILL
        };
        if unsafe { libc::kill(-(group as i32), signal) } != 0
            && std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
        {
            return Err(std::io::Error::last_os_error().into());
        }
        if !active_group(group)? {
            break;
        }
        if start.elapsed() > Duration::from_secs(12) {
            return Err(Error::new(format!("owned QEMU group {group} did not stop")));
        }
        thread::sleep(Duration::from_millis(25));
    }
    Ok(())
}
fn child_exited(pid: u32) -> Result<bool> {
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let rc = unsafe {
        libc::waitid(
            libc::P_PID,
            pid,
            &mut info,
            libc::WEXITED | libc::WNOWAIT | libc::WNOHANG,
        )
    };
    if rc < 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(unsafe { info.si_pid() } != 0)
}

/// The variables the VM's guardian and QEMU are given, each for a reason:
/// - PATH and LD_LIBRARY_PATH find QEMU, its libraries and powershell.exe, which the guardian
///   runs to end a Windows QEMU; HOME and TMPDIR are where QEMU puts temporary overlays;
/// - G_MESSAGES_DEBUG and QEMU_* (QEMU_MODULE_DIR) are what the QEMU binaries name themselves;
/// - LANG and LC_* decide how Windows programs' output is decoded;
/// - WSL* (WSL_INTEROP, WSLENV) let a WSL process start a Windows one;
/// - VIBEOS_* are this repo's own.
///
/// No display or sound: every VM started here has `-display none` (`winref --show` opens a
/// window, but starts its QEMU itself). The owner file names what was
/// withheld, so that a VM that misses a variable can be told from one that fails otherwise.
fn guest_host_needs(name: &str) -> bool {
    let named = matches!(
        name,
        "PATH" | "LD_LIBRARY_PATH" | "HOME" | "TMPDIR" | "LANG" | "G_MESSAGES_DEBUG"
    ) || ["LC_", "QEMU_", "WSL", "VIBEOS_"].iter().any(|prefix| name.starts_with(prefix));
    // Whatever a later name is for, a secret is never a VM's business.
    named && !["TOKEN", "KEY", "SECRET", "PASS", "CREDENTIAL"].iter().any(|word| name.to_ascii_uppercase().contains(word))
}

/// Independent guardian survives API-server SIGTERM/SIGKILL. QEMU is its private
/// session leader and remains unreaped until group cleanup is complete, reserving
/// the numeric group identity through signals. Only the recorded UID is touched
/// on Windows; an unconfirmed stop retains the global lock/staging evidence.
pub fn guardian_worker(descriptor: &Path) -> Result<u8> {
    let mut config = read_json(descriptor)?;
    let mut admission_files = Vec::new();
    if let Some(fds) = config["lease_fds"].as_array() {
        for fd in fds {
            let fd = fd.as_i64().ok_or("invalid inherited lease fd")? as i32;
            if fd < 3 {
                return Err("lease fd must be >=3".into());
            }
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
            if flags < 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            if unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } < 0 {
                return Err(std::io::Error::last_os_error().into());
            }
            admission_files.push(unsafe { File::from_raw_fd(fd) });
        }
    }
    let argv: Vec<String> = serde_json::from_value(config["argv"].clone())?;
    if argv.is_empty() {
        return Err("guardian requires QEMU argv".into());
    }
    let status = PathBuf::from(
        config["status"]
            .as_str()
            .ok_or("guardian status path missing")?,
    );
    let stderr = PathBuf::from(
        config["stderr"]
            .as_str()
            .ok_or("guardian stderr path missing")?,
    );
    if let Some(p) = stderr.parent() {
        fs::create_dir_all(p)?;
    }
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create(&stderr)?);
    if let Some(cwd) = config["cwd"].as_str().filter(|s| !s.is_empty()) {
        command.current_dir(cwd);
    }
    let guardian = std::process::id();
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::getppid() != guardian as i32 {
                libc::_exit(125);
            }
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            atomic_json(
                &status,
                &json!({"state":"failed","error":format!("cannot launch {}: {e}",argv[0]),"exit_code":127}),
            )?;
            return Ok(127);
        }
    };
    let pid = child.id();
    let start = tick(pid).ok_or("cannot read launched QEMU start tick")?;
    atomic_json(
        &status,
        &json!({"state":"running","pid":pid,"start_tick":start,"guardian_pid":guardian,"started":now()}),
    )?;
    let mut reason = "exit";
    loop {
        if child_exited(pid)? {
            break;
        }
        config = match read_json(descriptor) {
            Ok(c) => c,
            Err(e) => {
                reason = "descriptor unavailable";
                let _ = atomic_json(
                    &status,
                    &json!({"state":"stopping","pid":pid,"start_tick":start,"error":e.message}),
                );
                break;
            }
        };
        if config["detached"].as_bool() == Some(true) {
            admission_files.clear();
        }
        let owner = config["owner_pid"].as_u64().unwrap_or(0) as u32;
        let owner_start = config["owner_tick"].as_u64().unwrap_or(0);
        let server = config["server_pid"].as_u64().unwrap_or(0) as u32;
        let server_start = config["server_tick"].as_u64().unwrap_or(0);
        if config["stop"].as_bool() == Some(true) {
            reason = "stop requested";
            break;
        }
        if !alive(owner, owner_start) {
            if read_json(descriptor).is_ok_and(|latest| latest != config) {
                continue;
            }
            reason = "owner exited";
            break;
        }
        if config["detached"].as_bool() != Some(true) && !alive(server, server_start) {
            if read_json(descriptor).is_ok_and(|latest| latest != config) {
                continue;
            }
            reason = "API server exited";
            break;
        }
        if now() >= config["deadline"].as_f64().unwrap_or(0.0) {
            if read_json(descriptor).is_ok_and(|latest| latest != config) {
                continue;
            }
            reason = "lifetime exceeded";
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    // Signal while child is live or an unreaped zombie: PID/group reuse is impossible.
    let cleanup = stop_group(pid);
    if cleanup.is_err() {
        unsafe { libc::kill(-(pid as i32), libc::SIGKILL) };
    }
    let state = child.wait()?;
    cleanup?;
    let uid = config["uid"].as_str().unwrap_or("");
    let mut left = if !uid.is_empty() {
        backend::kill_by_uid(uid).unwrap_or(None)
    } else {
        Some(0)
    };
    while left != Some(0) {
        atomic_json(
            &status,
            &json!({"state":"stopping","pid":pid,"start_tick":start,"reason":reason,"windows_left":left,"confirmed":false}),
        )?;
        thread::sleep(Duration::from_secs(2));
        left = backend::kill_by_uid(uid).unwrap_or(None);
    }
    if let Some(p) = config["lock_path"].as_str() {
        let _ = fs::remove_file(p);
    }
    let code = state.code().unwrap_or_else(|| -state.signal().unwrap_or(1));
    atomic_json(
        &status,
        &json!({"state":"stopped","pid":pid,"start_tick":start,"exit_code":code,"reason":reason,"windows_left":left,"confirmed":left==Some(0)}),
    )?;
    // QEMU is confirmed dead: release admission, but preserve capture media until
    // export explicitly releases it. The guardian still handles owner/API death.
    admission_files.clear();
    while reason == "exit" && config["retain_staging_until_release"].as_bool() == Some(true) {
        config = match read_json(descriptor) {
            Ok(c) => c,
            Err(_) => break,
        };
        if config["stop"].as_bool() == Some(true)
            || !alive(
                config["owner_pid"].as_u64().unwrap_or(0) as u32,
                config["owner_tick"].as_u64().unwrap_or(0),
            )
            || !alive(
                config["server_pid"].as_u64().unwrap_or(0) as u32,
                config["server_tick"].as_u64().unwrap_or(0),
            )
            || now() >= config["deadline"].as_f64().unwrap_or(0.0)
        {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    if let Some(p) = config["staging"].as_str() {
        let _ = fs::remove_dir_all(p);
    }
    Ok(if left == Some(0) { 0 } else { 1 })
}

fn default_boot_timeout() -> f64 {
    360.0
}
/// savevm/loadvm move the guest's whole RAM through QEMU; far past the interactive QMP deadline
/// on a large guest under host load, so they get their own.
pub const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(600);
/// A snapshot name no image holds; see `Vm::load_snapshot`.
const FLUSH_SNAPSHOT: &str = "vibeos-tb-flush";
/// How the error of a broken serial line starts; smoke finds a payload boot's class by it.
pub const SERIAL_LOST: &str = "serial reader stopped";

/// Where a VM notes in its run's folder (`VIBEOS_ARTIFACT_DIR`) how its wait for a place ended.
pub const SLOT_NOTE: &str = "vm-slot.json";

/// Why nothing in `dir` was tested: its last VM never got a place on the host.
pub fn no_slot(dir: &Path) -> Option<String> {
    let path = dir.join(SLOT_NOTE);
    let note: Value = serde_json::from_slice(&fs::read(&path).ok()?).ok()?;
    match note["state"].as_str()? {
        "refused" => Some(format!(
            "no VM slot after {:.0} s ({})",
            note["seconds"].as_f64()?,
            note["error"].as_str()?
        )),
        "waiting" => {
            let waited = fs::metadata(&path).ok()?.modified().ok()?.elapsed().unwrap_or_default();
            let seconds = note["seconds"].as_f64()? as u64 + waited.as_secs();
            let why = note["error"].as_str().filter(|e| !e.is_empty()).map(|e| format!(" ({e})")).unwrap_or_default();
            Some(format!("no VM slot after {seconds} s, still waiting when it was stopped{why}"))
        }
        _ => None,
    }
}

/// How long a test run may wait for its VM's places, beside the time its tests may take: the
/// variables that say so to the VM, 30 minutes each unless `env` has a value, and their sum.
pub fn slot_wait(env: impl Fn(&str) -> Option<String>) -> (Vec<(&'static str, String)>, u64) {
    let limits = ["VIBEOS_QEMU_QUEUE_TIMEOUT", "VIBEOS_HOST_LOCK_TIMEOUT"]
        .map(|name| (name, env(name).unwrap_or_else(|| "1800".into())));
    // One that does not parse stops the VM with its own error.
    let sum = limits.iter().filter_map(|(_, v)| v.parse::<f64>().ok()).sum::<f64>();
    (limits.to_vec(), sum.ceil() as u64)
}

/// `slot_wait` for a test run about to start with `env`: how much longer the run may take.
pub fn allow_slot_wait(env: &mut BTreeMap<String, String>) -> u64 {
    let (limits, seconds) = slot_wait(|name| env.get(name).cloned());
    env.extend(limits.into_iter().map(|(name, value)| (name.to_owned(), value)));
    seconds
}

/// Judge `info jit` taken on the stopped guest right after a loadvm: TCG must hold no
/// translated code, since all of it was made from the RAM that loadvm just replaced.
fn check_translations_discarded(info_jit: &str) -> Result<()> {
    // KVM and WHPX translate nothing, so there is nothing to go stale.
    if info_jit.contains("only available with accel=tcg") {
        return Ok(());
    }
    let count = info_jit
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("TB count")?.trim().parse::<u64>().ok());
    match count {
        Some(0) => Ok(()),
        Some(n) => Err(Error::new(format!(
            "loadvm left stale code: QEMU still holds {n} translated blocks of the RAM it replaced, \
             so the guest would execute old pages. See Vm::load_snapshot."
        ))),
        None => Err(Error::new(format!(
            "loadvm: cannot tell whether QEMU discarded its translated code; `info jit` said: {}",
            info_jit.trim()
        ))),
    }
}
fn default_qmp_timeout() -> f64 {
    10.0
}
fn default_marker() -> String {
    "[EXPLORER] _tWinMain entered".into()
}
fn default_backend() -> String {
    "native".into()
}
fn default_min_bytes() -> usize {
    1000
}
fn default_settle() -> f64 {
    15.0
}
fn default_lifetime() -> f64 {
    1800.0
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VmConfig {
    pub arch: String,
    pub qemu_bin: String,
    #[serde(default)]
    pub arch_args: Vec<String>,
    #[serde(default)]
    pub common_args: Vec<String>,
    #[serde(default)]
    pub disk_args: Vec<String>,
    /// VIBEOS_QEMU_EXTRA_ARGS, appended after everything else so they can name any bus the
    /// rig declared (see config.rs).
    #[serde(default)]
    pub extra_args: Vec<String>,
    #[serde(default)]
    pub network_args: Vec<String>,
    #[serde(default)]
    pub serial_args: Vec<String>,
    #[serde(default = "default_backend")]
    pub backend: String,
    #[serde(default)]
    pub windows: Value,
    pub work_dir: PathBuf,
    #[serde(default)]
    pub live_log: PathBuf,
    #[serde(default = "default_marker")]
    pub boot_marker: String,
    #[serde(default = "default_boot_timeout")]
    pub boot_timeout: f64,
    #[serde(default = "default_qmp_timeout")]
    pub qmp_timeout: f64,
    #[serde(default = "default_min_bytes")]
    pub min_boot_bytes: usize,
    #[serde(default = "default_settle")]
    pub desktop_settle_seconds: f64,
    /// The selected payloads' `shot_prefix`es: a picture asked for during the settle is taken then,
    /// beside the live log, where payload.rs `take_shots` finds it.
    #[serde(default)]
    pub shot_prefixes: Vec<String>,
    #[serde(default)]
    pub hang_silence_seconds: f64,
    #[serde(default = "default_lifetime")]
    pub max_lifetime: f64,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub owner_pid: u32,
    #[serde(default)]
    pub gdb: bool,
    #[serde(default)]
    pub gdb_wait: bool,
    #[serde(default)]
    pub gdb_port: u16,
    /// Serial to a file instead of the dial-back socket, for a VM that outlives this process
    /// (`vibeos-cli gdb start`): the socket closes when the VM is detached, and a debugger
    /// polls the log long after. See [`Vm::serial_file`].
    #[serde(default)]
    pub serial_file: bool,
    #[serde(default)]
    pub memory: String,
    #[serde(default)]
    pub required_milestones: Vec<String>,
}
/// The host side of one guestfwd. Windows' localhost relay sometimes accepts QEMU's connection
/// and drops it without it ever reaching the listener in WSL, or takes 100 s over it, so QEMU
/// gets this VM's own address (`backend::own_ip`). QEMU connects once, at launch, and a lost
/// connection left the guestfwd dead for the whole boot; `reconnect-ms` makes it try again. It
/// also makes the first connection in the background, and QEMU drops what the guest sends before
/// there is one:
/// `Vm::release_guest` keeps the guest paused until then.
///
/// Windows launches only: `reconnect-ms` needs QEMU 9.2, and the Linux QEMU here (8.2.2) refuses
/// it. The Linux launch keeps `cmd:cat`, which has no connection to lose.
fn guestfwd_chardev(id: &str, host: &str, port: u16) -> String {
    format!("socket,id={id},host={host},port={port},server=off,reconnect-ms=500")
}
/// How long the guest stays paused for its guestfwds' connections; the relay has stalled for 31 s.
const GUESTFWD_WAIT: Duration = Duration::from_secs(90);
/// What the echo logs in `dir` say about QEMU's own connections: empty on a clean run. A
/// connection Windows dropped never reached the server, so a rescue by `reconnect-ms` shows as a
/// first connection well after the other guestfwds', which QEMU opens together at launch.
pub fn guestfwd_notes(dir: &Path) -> Vec<String> {
    let mut logs: Vec<(String, Vec<f64>)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let id = name.split_once("_echo-")?.1.strip_suffix(".log")?.to_owned();
            let accepted = fs::read_to_string(e.path())
                .ok()?
                .lines()
                .filter(|l| l.contains(": accepted from "))
                .filter_map(|l| l.strip_prefix("[+")?.split_once(']')?.0.trim().parse().ok())
                .collect();
            Some((id, accepted))
        })
        .collect();
    logs.sort_by(|a, b| a.0.cmp(&b.0));
    let launch = logs
        .iter()
        .filter_map(|l| l.1.first())
        .copied()
        .fold(f64::INFINITY, f64::min);
    // QEMU opens them within about a second of its launch.
    let stalled = (launch.is_finite() && launch > 5.0)
        .then(|| format!("guestfwds: the first connection took {launch:.1} s"));
    stalled
        .into_iter()
        .chain(logs.iter().filter_map(|(id, accepted)| match accepted.as_slice() {
            [] => Some(format!("guestfwd {id}: never connected")),
            [first, ..] if first - launch > 0.3 => Some(format!(
                "guestfwd {id}: rescued by reconnect, {:.1} s after the others connected",
                first - launch
            )),
            [_] => None,
            many => Some(format!(
                "guestfwd {id}: {} connections, reconnected",
                many.len()
            )),
        }))
        .collect()
}
struct EchoServer {
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
    port: u16,
    connected: Arc<AtomicBool>,
}
/// Whether every server in `echo` has its connection, waiting up to `limit` for them.
fn all_connected(echo: &[EchoServer], limit: Duration) -> bool {
    let end = Instant::now() + limit;
    loop {
        if echo.iter().all(|e| e.connected.load(Ordering::Acquire)) {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        thread::sleep(Duration::from_millis(20));
    }
}
impl EchoServer {
    /// `log` records what reached the host side of a guestfwd and what went back. When the
    /// guest reports a lost echo, this is what tells a request that never left QEMU from a
    /// reply that never returned to the guest.
    fn new(log: &Path) -> Result<Self> {
        let log = Arc::new(fs::File::create(log)?);
        let start = Instant::now();
        let note = move |conn: usize, what: std::fmt::Arguments<'_>| {
            let line = format!(
                "[+{:9.3}] conn {conn}: {what}\n",
                start.elapsed().as_secs_f64()
            );
            let _ = (&*log).write_all(line.as_bytes());
        };
        let listener = std::net::TcpListener::bind(("0.0.0.0", 0))?;
        let port = listener.local_addr()?.port();
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let connected = Arc::new(AtomicBool::new(false));
        let seen = connected.clone();
        let h = thread::spawn(move || {
            let mut conn = 0usize;
            while !flag.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut stream, peer)) => {
                        conn += 1;
                        seen.store(true, Ordering::Release);
                        let closed = flag.clone();
                        let note = note.clone();
                        thread::spawn(move || {
                            note(conn, format_args!("accepted from {peer}"));
                            let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                            let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
                            let mut buf = [0u8; 65536];
                            while !closed.load(Ordering::Acquire) {
                                match stream.read(&mut buf) {
                                    Ok(0) => {
                                        note(conn, format_args!("peer closed"));
                                        break;
                                    }
                                    Ok(n) => {
                                        note(conn, format_args!("received {n} bytes"));
                                        if let Err(e) = stream.write_all(&buf[..n]) {
                                            note(conn, format_args!("write failed: {e}"));
                                            break;
                                        }
                                        note(conn, format_args!("echoed {n} bytes"));
                                    }
                                    Err(e)
                                        if matches!(
                                            e.kind(),
                                            std::io::ErrorKind::WouldBlock
                                                | std::io::ErrorKind::TimedOut
                                        ) => {}
                                    Err(e) => {
                                        note(conn, format_args!("read failed: {e}"));
                                        break;
                                    }
                                }
                            }
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(20))
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            stop,
            thread: Some(h),
            port,
            connected,
        })
    }
}
impl Drop for EchoServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

pub struct Vm {
    pub config: VmConfig,
    pub serial: SerialClient,
    pub qmp: QmpClient,
    pub boot_output: String,
    /// `wait_for_boot` ran, so `stop` keeps the debug console for its grader.
    booted: bool,
    pub launch_timings: BTreeMap<String, f64>,
    pub gdb_host: String,
    pub gdb_port: u16,
    pub net_host: String,
    pub pid: Option<u32>,
    pub uid: String,
    pub staging: Option<PathBuf>,
    repo: PathBuf,
    guardian: Option<Child>,
    descriptor: PathBuf,
    status: PathBuf,
    stderr: PathBuf,
    lock: Option<PathBuf>,
    admission: Option<Admission>,
    /// What counted so far of the wait for its places: not the time under a hold.
    places_waited: Duration,
    echo: Vec<EchoServer>,
    /// QEMU was started paused, for `release_guest` to let go.
    held: bool,
    sock_dir: tempfile::TempDir,
    detached: bool,
    pending_media: bool,
    network: Value,
    pub hang_cpu_state: String,
    diagnostics: Value,
    sidecars: Vec<Child>,
    capture_restrict_network: bool,
    retain_staging: bool,
    checkpoint: Value,
    capture_plan: Value,
    launch_ports: crate::config::LaunchPorts,
}
impl Vm {
    pub fn from_request(root: &Path, request: &Value) -> Result<Self> {
        let value = request
            .get("config")
            .or_else(|| request.get("kwargs").and_then(|a| a.get("config")))
            .unwrap_or(request);
        let pending_media = value.get("qemu_bin").is_none() && value.get("checkpoint").is_none();
        let mut config: VmConfig = if pending_media {
            crate::config::resolve(root, value)?
        } else {
            serde_json::from_value(value.clone())?
        };
        if let Some(overrides) = value.get("overrides").and_then(Value::as_object) {
            let mut merged = serde_json::to_value(&config)?;
            for key in [
                "boot_marker",
                "boot_timeout",
                "qmp_timeout",
                "min_boot_bytes",
                "desktop_settle_seconds",
                "shot_prefixes",
                "hang_silence_seconds",
                "required_milestones",
                "memory",
            ] {
                if let Some(value) = overrides.get(key) {
                    merged[key] = value.clone();
                }
            }
            config = serde_json::from_value(merged)?;
            if value["timeout_is_up"].as_bool() == Some(true) {
                let (boot, silence) = crate::config::timeout_policy(
                    config.boot_timeout,
                    config.hang_silence_seconds,
                    &config.env,
                )?;
                config.boot_timeout = boot;
                config.hang_silence_seconds = silence;
            }
        }
        if config.owner_pid == 0 {
            config.owner_pid = unsafe { libc::getppid() } as u32;
        }
        config.env.insert(
            "VIBEOS_QEMU_CLIENT_PID".into(),
            config.owner_pid.to_string(),
        );
        if config.backend != "native" && config.backend != "windows-host" {
            return Err("QEMU backend must be native or windows-host".into());
        }
        for n in [
            config.boot_timeout,
            config.qmp_timeout,
            config.desktop_settle_seconds,
            config.hang_silence_seconds,
            config.max_lifetime,
        ] {
            dur(n)?;
        }
        if config.work_dir.is_relative() {
            config.work_dir = root.join(&config.work_dir);
        }
        fs::create_dir_all(&config.work_dir)?;
        if config.live_log.as_os_str().is_empty() {
            config.live_log = config.work_dir.join(format!("{}_serial.log", config.arch));
        } else if config.live_log.is_relative() {
            config.live_log = root.join(&config.live_log);
        }
        let sock_dir = tempfile::Builder::new().prefix("vibeos-vm-").tempdir()?;
        let descriptor = config.work_dir.join("native-vm-owner.json");
        let status = config.work_dir.join("native-vm-status.json");
        let stderr = config
            .live_log
            .with_file_name(format!("{}_qemu.stderr.log", config.arch));
        let gdb_port = config.gdb_port;
        Ok(Self {
            config,
            serial: SerialClient::new(),
            qmp: QmpClient::new(),
            boot_output: String::new(),
            booted: false,
            launch_timings: BTreeMap::new(),
            gdb_host: "127.0.0.1".into(),
            gdb_port,
            net_host: "127.0.0.1".into(),
            pid: None,
            uid: String::new(),
            staging: None,
            repo: root.into(),
            guardian: None,
            descriptor,
            status,
            stderr,
            lock: None,
            admission: None,
            places_waited: Duration::ZERO,
            echo: Vec::new(),
            held: false,
            sock_dir,
            detached: false,
            pending_media,
            network: json!({}),
            hang_cpu_state: String::new(),
            diagnostics: json!({}),
            sidecars: Vec::new(),
            checkpoint: value.get("checkpoint").cloned().unwrap_or(Value::Null),
            capture_plan: Value::Null,
            launch_ports: crate::config::LaunchPorts::default(),
            capture_restrict_network: value["capture_restrict_network"].as_bool().unwrap_or(false),
            retain_staging: value["retain_staging"].as_bool().unwrap_or(false),
        })
    }
    fn env(&self, name: &str) -> Option<&str> {
        self.config.env.get(name).map(String::as_str)
    }
    fn serial_args(&self) -> Vec<String> {
        if self.config.serial_args.is_empty() {
            vec!["-serial".into(), "chardev:ser0".into()]
        } else {
            self.config.serial_args.clone()
        }
    }
    fn make_checkpoint_command(&mut self) -> Result<Vec<String>> {
        let checkpoint = self.checkpoint.clone();
        let bundle = PathBuf::from(
            checkpoint["bundle"]
                .as_str()
                .ok_or("checkpoint bundle missing")?,
        );
        let manifest = &checkpoint["manifest"];
        let windows = self.config.backend == "windows-host";
        let staging = if windows {
            self.staging
                .as_deref()
                .ok_or("checkpoint Windows staging missing")?
        } else {
            &self.config.work_dir
        };
        let guest = crate::checkpoint::prepare_guest(
            &self.repo,
            &bundle,
            manifest,
            Some(staging),
            windows,
        )?;
        let executable = manifest["emulator"]["path"]
            .as_str()
            .ok_or("checkpoint emulator path missing")?;
        let mut command = vec![executable.into(), "-S".into()];
        if windows {
            let host = self.config.windows["host_addr"]
                .as_str()
                .unwrap_or("127.0.0.1");
            let serial = self
                .launch_ports
                .choose(|| self.serial.listen_tcp("0.0.0.0", 0))?;
            let qmp = self
                .launch_ports
                .choose(|| self.qmp.listen_tcp("0.0.0.0", 0))?;
            self.uid = format!("vibeos-{}-{serial}", std::process::id());
            command.extend([
                "-name".into(),
                self.uid.clone(),
                "-chardev".into(),
                format!("socket,id=qmp0,host={host},port={qmp},server=off"),
                "-mon".into(),
                "chardev=qmp0,mode=control".into(),
                "-chardev".into(),
                format!("socket,id=ser0,host={host},port={serial},server=off"),
            ]);
            self.net_host = backend::gateway_ip()?;
        } else {
            let serial = self.sock_dir.path().join("serial.sock");
            self.serial.listen(&serial)?;
            command.extend([
                "-qmp".into(),
                format!(
                    "unix:{},server,nowait",
                    self.sock_dir.path().join("qmp.sock").display()
                ),
                "-chardev".into(),
                format!("socket,id=ser0,path={},server=off", serial.display()),
            ]);
        }
        command.extend([
            "-serial".into(),
            "chardev:ser0".into(),
            "-monitor".into(),
            "none".into(),
        ]);
        if self.config.gdb {
            self.gdb_port = if self.config.gdb_port != 0 {
                self.config.gdb_port
            } else if windows {
                self.launch_ports.choose(backend::windows_free_tcp_port)?
            } else {
                self.launch_ports.choose(|| {
                    Ok(std::net::TcpListener::bind(("127.0.0.1", 0))?
                        .local_addr()?
                        .port())
                })?
            };
            self.gdb_host = if windows {
                backend::gateway_ip()?
            } else {
                "127.0.0.1".into()
            };
            command.extend([
                "-gdb".into(),
                format!(
                    "tcp:{}:{}",
                    if windows { "0.0.0.0" } else { "127.0.0.1" },
                    self.gdb_port
                ),
            ]);
        }
        if manifest["debugcon"].as_bool().unwrap_or(false) {
            let log = staging.join("debugcon.bin");
            command.extend([
                "-debugcon".into(),
                format!(
                    "file:{}",
                    if windows {
                        backend::win_path(&log)?
                    } else {
                        log.to_string_lossy().into_owned()
                    }
                ),
            ]);
        }
        command.extend(guest);
        Ok(command)
    }
    pub fn wait_exit(&mut self, timeout: f64) -> Result<i32> {
        let deadline = Instant::now() + dur(timeout)?;
        loop {
            if let Some(code) = self.poll_exit()? {
                return Ok(code);
            }
            if Instant::now() >= deadline {
                return Err("QEMU exit wait timed out".into());
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
    fn make_command(
        &mut self,
        accel: &str,
        prepared: Option<backend::PreparedMedia>,
    ) -> Result<Vec<String>> {
        self.serial = SerialClient::new();
        self.qmp = QmpClient::new();
        self.echo.clear();
        self.gdb_port = self.config.gdb_port;
        if self.gdb_port != 0 {
            self.launch_ports.reserve(self.gdb_port);
        }
        self.serial.set_tee(
            &self.config.live_log,
            &format!("# vibeos {} native live serial\n", self.config.arch),
        )?;
        if !self.checkpoint.is_null() {
            return self.make_checkpoint_command();
        }
        let mut common = self.config.common_args.clone();
        if common.iter().any(|a| a.contains("vibeos.tripwire") && a.contains("KD=BREAK")) {
            self.serial
                .debugger_commands(crate::smoke_checks::DEBUGGER_COMMANDS.iter().map(|(c, _)| (*c).into()));
        }
        let serial = self.serial_args();
        let (mut arch, staged_disks) = match prepared {
            Some(media) => {
                media.validate()?;
                (media.arch, Some(media.disks))
            }
            None => (self.config.arch_args.clone(), None),
        };
        let (network, ports) = crate::config::network_args_with(
            &self.config.arch,
            self.config.backend == "windows-host",
            &mut self.launch_ports,
        )?;
        self.network = ports;
        arch.extend(network);
        arch.extend(self.config.network_args.clone());
        if self.capture_restrict_network {
            arch.extend(["-nic".into(), "user,restrict=on".into()]);
        }
        let is_arm = self.config.arch.starts_with("arm64");
        if self.config.backend == "native" {
            let qmp = self.sock_dir.path().join("qmp.sock");
            let chardev = match self.serial_file() {
                Some(file) => {
                    fs::write(&file, b"")?; // exists from launch, so a poller never misses it
                    format!("file,id=ser0,path={}", file.display())
                }
                None => {
                    let ser = self.sock_dir.path().join("serial.sock");
                    self.serial.listen(&ser)?;
                    let copy = self.serial_copy();
                    format!("socket,id=ser0,path={},server=off,logfile={},logappend=off", ser.display(), copy.display())
                }
            };
            let mut cmd = vec![
                self.config.qemu_bin.clone(),
                "-qmp".into(),
                format!("unix:{},server,nowait", qmp.display()),
                "-chardev".into(),
                chardev,
            ];
            cmd.extend(serial);
            cmd.extend(self.config.disk_args.clone());
            cmd.append(&mut common);
            cmd.extend(["-monitor".into(), "none".into()]);
            if self.config.gdb {
                if self.gdb_port == 0 {
                    self.gdb_port = self.launch_ports.choose(|| {
                        Ok(std::net::TcpListener::bind(("127.0.0.1", 0))?
                            .local_addr()?
                            .port())
                    })?;
                    if self.gdb_port == 0 {
                        return Err("cannot select distinct GDB port".into());
                    }
                }
                cmd.extend(["-gdb".into(), format!("tcp:127.0.0.1:{}", self.gdb_port)]);
                if self.config.gdb_wait {
                    cmd.push("-S".into());
                }
            }
            if !is_arm {
                cmd.extend([
                    "-debugcon".into(),
                    format!(
                        "file:{}",
                        self.config.work_dir.join("debugcon.bin").display()
                    ),
                ]);
            }
            cmd.extend(arch);
            cmd.extend(self.config.extra_args.clone());
            return crate::config::apply_stress_knobs(&cmd, &self.config.arch, &self.config.env);
        }
        let host = self.config.windows["host_addr"]
            .as_str()
            .unwrap_or("127.0.0.1")
            .to_owned();
        let ser = if self.config.serial_file {
            0 // no listener: the uid below takes the QMP port instead
        } else {
            self.launch_ports
                .choose(|| self.serial.listen_tcp("0.0.0.0", 0))?
        };
        let qmp = self
            .launch_ports
            .choose(|| self.qmp.listen_tcp("0.0.0.0", 0))?;
        self.uid = format!(
            "vibeos-{}-{}",
            std::process::id(),
            if ser != 0 { ser } else { qmp }
        );
        let dir = PathBuf::from(
            self.config.windows["qemu_dir"]
                .as_str()
                .unwrap_or("/mnt/c/qemu-11.1.0"),
        );
        let bin = backend::windows_qemu_bin(&self.config.qemu_bin, &dir, accel);
        let version = backend::windows_qemu_version(&bin);
        if let Some(bad) = backend::known_bad_windows_qemu(&version) {
            if self.env("VIBEOS_QEMU_ALLOW_KNOWN_BAD") != Some("1") {
                return Err(Error::new(format!("{bin} is a known-bad QEMU build: {bad}; select a released build via VIBEOS_QEMU_WINDOWS_DIR")));
            }
        }
        let staging = self
            .staging
            .as_ref()
            .ok_or("Windows staging is not prepared")?
            .clone();
        let disks = if let Some(disks) = staged_disks {
            disks
        } else {
            arch = backend::stage_media_paths(&arch, &staging)?;
            backend::stage_media_paths(&self.config.disk_args, &staging)?
        };
        arch = crate::config::acpitable_relative(&arch);
        if !is_arm {
            arch = backend::rewrite_accel(&arch, accel, &self.config.arch, &self.config.env);
        }
        let (arch, ids) = backend::rewrite_netdev(&arch, "gf")?;
        let mut echo = Vec::new();
        // Straight to this VM, not through the relay behind 127.0.0.1, which loses connections.
        let echo_host = if host == "127.0.0.1" {
            backend::own_ip()?
        } else {
            host.clone()
        };
        for id in ids {
            let log = self
                .config
                .live_log
                .with_file_name(format!("{}_echo-{id}.log", self.config.arch));
            let server = EchoServer::new(&log)?;
            echo.extend([
                "-chardev".into(),
                guestfwd_chardev(&id, &echo_host, server.port),
            ]);
            self.echo.push(server);
        }
        let mut cmd = vec![
            bin,
            "-name".into(),
            self.uid.clone(),
            "-chardev".into(),
            format!("socket,id=qmp0,host={host},port={qmp},server=off"),
            "-mon".into(),
            "chardev=qmp0,mode=control".into(),
            "-chardev".into(),
            match self.serial_file() {
                Some(file) => {
                    fs::write(&file, b"")?;
                    format!("file,id=ser0,path={}", backend::win_path(&file)?)
                }
                None => {
                    let copy = backend::win_path(&self.serial_copy())?;
                    format!("socket,id=ser0,host={host},port={ser},server=off,logfile={copy},logappend=off")
                }
            },
        ];
        cmd.extend(serial);
        cmd.extend(disks);
        cmd.extend(common);
        cmd.extend(["-monitor".into(), "none".into()]);
        if !is_arm {
            cmd.extend([
                "-debugcon".into(),
                format!("file:{}", backend::win_path(&staging.join("debugcon.bin"))?),
            ]);
        }
        if self.config.gdb {
            if self.gdb_port == 0 {
                self.gdb_port = self.launch_ports.choose(backend::windows_free_tcp_port)?;
                if self.gdb_port == 0 {
                    return Err("cannot select distinct Windows GDB port".into());
                }
            }
            self.gdb_host = backend::gateway_ip()?;
            cmd.extend(["-gdb".into(), format!("tcp:0.0.0.0:{}", self.gdb_port)]);
            if self.config.gdb_wait {
                cmd.push("-S".into());
            }
        }
        // A checkpoint capture and record/replay own the guest's start themselves.
        self.held = !echo.is_empty()
            && !(self.config.gdb && self.config.gdb_wait)
            && !self.capture_restrict_network
            && self.env("VIBEOS_QEMU_RR").is_none_or(|v| v.trim().is_empty());
        if self.held {
            cmd.push("-S".into());
        }
        cmd.extend(echo);
        cmd.extend(arch);
        cmd.extend(backend::stage_media_paths(&self.config.extra_args, &staging)?);
        self.net_host = backend::gateway_ip()?;
        crate::config::apply_stress_knobs(&cmd, &self.config.arch, &self.config.env)
    }
    fn diagnostic_process(&self, op: &str, payload: &Value) -> Result<Child> {
        let output_name = if op == "vm_diagnostic_sidecar" {
            let kind = payload["kind"]
                .as_str()
                .ok_or("missing diagnostic worker kind")?;
            if kind.is_empty()
                || !kind
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            {
                return Err("invalid diagnostic worker kind".into());
            }
            format!("{op}-{kind}.json")
        } else {
            format!("{op}.json")
        };
        let out = self.config.work_dir.join(output_name);
        // Keep the shared append-only diagnostic log; each worker owns its result file.
        let err = self.config.work_dir.join(format!("{op}.stderr.log"));
        let mut command =
            if let Some(authority) = self.config.env.get("VIBEOS_TEST_DIAGNOSTIC_AUTHORITY") {
                let mut c = Command::new(authority);
                c.arg(op);
                c
            } else {
                let mut c = Command::new(vibeos_build::process::self_exe()?);
                c.args(["--diagnostic-worker", op]);
                c
            };
        command
            .current_dir(&self.repo)
            .envs(&self.config.env)
            .stdin(Stdio::piped())
            .stdout(File::create(out)?)
            .stderr(OpenOptions::new().create(true).append(true).open(err)?);
        let owner = std::process::id();
        unsafe {
            command.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::getppid() != owner as i32 {
                    libc::_exit(125);
                }
                Ok(())
            });
        }
        let mut child = command.spawn()?;
        child
            .stdin
            .take()
            .ok_or("diagnostic stdin unavailable")?
            .write_all(&serde_json::to_vec(payload)?)?;
        Ok(child)
    }
    fn prepare_diagnostics(&mut self, mut argv: Vec<String>) -> Result<Vec<String>> {
        let requested = [
            "VIBEOS_QEMU_RR",
            "VIBEOS_QEMU_RR_SAMPLE",
            "VIBEOS_QEMU_PC_SAMPLE",
        ]
        .iter()
        .any(|key| self.env(key).is_some_and(|v| !v.trim().is_empty()));
        if !requested {
            return Ok(argv);
        }
        if self
            .env("VIBEOS_QEMU_RR")
            .is_some_and(|v| !v.trim().is_empty())
            && !self.config.arch.starts_with("arm64")
        {
            argv = backend::rewrite_accel(&argv, "tcg", &self.config.arch, &self.config.env);
        }
        let payload = json!({"root":self.repo,"argv":argv,"arch":self.config.arch,"backend":self.config.backend,"env":self.config.env,"sock_dir":self.sock_dir.path(),"live_log":self.config.live_log,"work_dir":self.config.work_dir,"reserved_ports":self.launch_ports.ports()});
        let mut child = self.diagnostic_process("vm_diagnostic_prepare", &payload)?;
        let deadline = Instant::now() + Duration::from_secs(1800);
        let state = loop {
            if let Some(s) = child.try_wait()? {
                break s;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err("diagnostic preparation timed out".into());
            }
            thread::sleep(Duration::from_millis(50));
        };
        let response = read_json(&self.config.work_dir.join("vm_diagnostic_prepare.json"))?;
        if !state.success() || response.get("error").is_some() {
            return Err(Error::new(format!(
                "diagnostic preparation failed: {}; see vm_diagnostic_prepare.stderr.log",
                response
            )));
        }
        self.diagnostics = response
            .get("ok")
            .cloned()
            .ok_or("diagnostic worker missing ok payload")?;
        if let Some(sidecars) = self.diagnostics["sidecars"].as_array() {
            for sidecar in sidecars {
                if let Some(port) = sidecar["port"].as_u64() {
                    if port > 65535 || !self.launch_ports.reserve(port as u16) {
                        return Err(
                            "diagnostic sidecar selected a duplicate/invalid launch port".into(),
                        );
                    }
                }
            }
        }
        if let Some(min) = self.diagnostics["boot_timeout_min"].as_f64() {
            self.config.boot_timeout = self.config.boot_timeout.max(min);
        }
        if let Some(min) = self.diagnostics["hang_silence_min"].as_f64() {
            if self.config.hang_silence_seconds > 0.0 {
                self.config.hang_silence_seconds = self.config.hang_silence_seconds.max(min);
            }
        }
        Ok(serde_json::from_value(self.diagnostics["argv"].clone())?)
    }
    fn diagnostics_ready(&mut self) -> Result<()> {
        if let Some(icount) = self.diagnostics["rr_break_icount"].as_u64() {
            self.qmp.execute("replay-break", json!({"icount":icount}))?;
        }
        let payloads = self.diagnostics["sidecars"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for payload in payloads {
            self.sidecars
                .push(self.diagnostic_process("vm_diagnostic_sidecar", &payload)?);
        }
        Ok(())
    }
    pub fn report_replay_break(&mut self) -> Result<Value> {
        let Some(icount) = self.diagnostics["rr_break_icount"].as_u64() else {
            return Ok(Value::Null);
        };
        let event = self.qmp.saw_event("STOP");
        Ok(json!({"icount":icount,"fired":event.is_some(),"event":event}))
    }
    /// Take the places on the host this VM needs, which can take as long as other VMs do. A
    /// caller with a time limit of its own calls this first and starts its limit afterwards.
    pub fn admit(&mut self) -> Result<()> {
        let accel = self.accel();
        self.admit_as(&accel)
    }
    fn admit_as(&mut self, accel: &str) -> Result<()> {
        if self.admission.is_some() {
            return Ok(());
        }
        let started = Instant::now();
        let say = |state: &str, error: &str| self.slot_note(started.elapsed(), state, error);
        say("waiting", "");
        let admitted = Admission::acquire(
            &self.repo,
            &self.config.arch,
            &self.config.backend,
            accel,
            &self.config.work_dir,
            &self.config.env,
        )
        .and_then(|mut a| {
            let (memory, counted) = self.clear_to_boot(accel, a.waited, &|why| say("waiting", why))?;
            a.memory = memory;
            a.waited += counted;
            Ok(a)
        });
        match &admitted {
            Ok(_) => say("granted", ""),
            Err(e) => say("refused", &e.message),
        }
        let admitted = admitted?;
        self.places_waited = admitted.waited;
        self.admission = Some(admitted);
        self.launch_timings
            .insert("admission_seconds".into(), started.elapsed().as_secs_f64());
        Ok(())
    }
    /// Note for `no_slot` how the wait for a place stands after `waited`.
    fn slot_note(&self, waited: Duration, state: &str, error: &str) {
        if let Some(dir) = self.config.env.get("VIBEOS_ARTIFACT_DIR") {
            let text = json!({"state":state,"seconds":waited.as_secs_f64(),"error":error}).to_string();
            // Only the reason a run gives is lost without it.
            let _ = fs::write(Path::new(dir).join(SLOT_NOTE), text);
        }
    }
    /// Waits out the integrator's hold and, where the VM takes its memory from Windows, for that
    /// too; for as long as is left, after `waited`, of what a VM may wait for its places. Also
    /// gives how much of this wait counts: a hold's time doesn't.
    fn clear_to_boot(&self, accel: &str, waited: Duration, note: &dyn Fn(&str)) -> Result<(Option<HeldLock>, Duration)> {
        let (_, limit) = slot_wait(|name| Some(self.env(name).unwrap_or("1800").to_owned()));
        let left = Duration::from_secs(limit).saturating_sub(waited);
        // A lock folder of its own is a test with a stand-in for QEMU: it takes nothing from Windows.
        if self.config.backend == "windows-host" && self.env("VIBEOS_HOSTLOCK_DIR").is_none() {
            return self.take_memory(accel, left, note).map(|(memory, counted)| (Some(memory), counted));
        }
        vm_memory::past_hold(&self.config.env, left, &mut |line| {
            eprintln!("[boot] {line}");
            note(&line);
        })?;
        Ok((None, Duration::ZERO))
    }
    /// The lock under which VMs start one by one, with no hold set. A hold may have come since
    /// `admit`, as preparing the media can take 40 s. While it lasts this VM keeps neither the lock
    /// nor memory from a landing's, and the wait counts as one for its places.
    fn launch_lock(&mut self, accel: &str) -> Result<HeldLock> {
        loop {
            let lock = port_handshake(&self.config.env, &self.repo, Duration::from_secs(120))?;
            if vm_memory::held_back(&self.config.env).is_none() {
                return Ok(lock);
            }
            drop(lock);
            let before = Duration::from_secs_f64(self.launch_timings.get("admission_seconds").copied().unwrap_or(0.0));
            let started = Instant::now();
            if let Some(a) = self.admission.as_mut() {
                a.memory = None;
            }
            let say = |state: &str, error: &str| self.slot_note(before + started.elapsed(), state, error);
            let got = self.clear_to_boot(accel, self.places_waited, &|why| say("waiting", why));
            match &got {
                Ok(_) => say("granted", ""),
                Err(e) => say("refused", &e.message),
            }
            let (memory, counted) = got?;
            self.places_waited += counted;
            if let Some(a) = self.admission.as_mut() {
                a.memory = memory;
            }
            self.launch_timings.insert("admission_seconds".into(), (before + started.elapsed()).as_secs_f64());
        }
    }
    fn take_memory(&self, accel: &str, timeout: Duration, note: &dyn Fn(&str)) -> Result<(HeldLock, Duration)> {
        let env = &self.config.env;
        let class = self.env("VIBEOS_JOB_CLASS").unwrap_or("interactive");
        let default = if self.config.arch.starts_with("arm64") { "1G" } else { "512M" };
        // Media that is still to be prepared has no arguments yet, and gets its size from here.
        let default = self.env("VIBEOS_QEMU_MEMORY").filter(|m| !m.is_empty()).unwrap_or(default);
        let args: Vec<String> =
            [&self.config.arch_args, &self.config.common_args, &self.config.extra_args].into_iter().flatten().cloned().collect();
        let asked = vm_memory::Asked {
            need: vm_memory::need(&args, default, accel),
            landing: class == "integration",
            winref: false,
            keep: vm_memory::KEEP,
            fair: on(env, "VIBEOS_HOSTLOCK_FAIR"),
            meta: json!({"v":1,"pid":std::process::id(),"kind":format!("boot:{}", self.config.arch),"cwd":self.repo,"work_dir":self.config.work_dir,"job_class":class}),
            timeout,
            hold: vm_memory::boot_hold(env),
        };
        let mut limit = vm_memory::Limit::of(env, timeout);
        let mut say = |line: String| {
            eprintln!("[memory] {line}");
            note(&line);
        };
        let memory = vm_memory::take_within(&host_dir(env), &asked, &vm_memory::ask, &mut say, &mut limit)?;
        Ok((memory, limit.counted()))
    }
    fn accel(&self) -> String {
        if !self.checkpoint.is_null() {
            return "tcg".into();
        }
        if self.config.backend == "windows-host" {
            let configured = self.config.windows["accel"].as_str().unwrap_or("tcg");
            let probe = configured == "whpx" && !self.config.arch.starts_with("arm64");
            let available = if probe { backend::whpx_available() } else { None };
            return backend::resolve_accel(&self.config.arch, configured, available);
        }
        if self.config.arch.starts_with("arm64") || !Path::new("/dev/kvm").exists() {
            "tcg".into()
        } else {
            "kvm".into()
        }
    }
    pub fn override_arch_args(&mut self, args: Vec<String>) -> Result<()> {
        if self.admission.is_none() {
            return Err("custom media preparation requires native admission first".into());
        }
        if self.guardian.is_some() {
            return Err("cannot replace running VM launch plan".into());
        }
        let (disk_args, common) =
            crate::config::devices(&self.config.arch, &self.config.work_dir, &self.config.env)?;
        self.config.arch_args = args;
        self.config.disk_args = disk_args;
        self.config.common_args.extend(common);
        self.pending_media = false;
        Ok(())
    }
    pub fn start(&mut self) -> Result<Value> {
        // Released outside start_inner, whose launch lock keeps every other VM from starting.
        let result = match self.start_inner() {
            Ok(_) if self.held => self.release_guest().and_then(|()| self.handles()),
            started => started,
        };
        if result.is_err() {
            let _ = self.stop();
        }
        result
    }
    /// Let a guest that was started paused run, once the echo servers have their connections. A
    /// guestfwd that never gets one is its tests' failure to report (and `guestfwd_notes`').
    fn release_guest(&mut self) -> Result<()> {
        let waiting = Instant::now();
        all_connected(&self.echo, GUESTFWD_WAIT);
        self.launch_timings
            .insert("guestfwd_wait_seconds".into(), waiting.elapsed().as_secs_f64());
        self.qmp.execute("cont", json!({}))?;
        self.held = false;
        Ok(())
    }
    fn start_inner(&mut self) -> Result<Value> {
        if self.guardian.is_some() {
            return Err("VM is already started".into());
        }
        let started = Instant::now();
        let accel = self.accel();
        self.launch_timings
            .insert("resolve_seconds".into(), started.elapsed().as_secs_f64());
        if accel == "whpx" {
            self.config.boot_timeout = self.config.boot_timeout.max(900.0);
            self.config.hang_silence_seconds = self.config.hang_silence_seconds.max(420.0);
        }
        self.admit_as(&accel)?;
        let preparation = Instant::now();
        if self.pending_media {
            let prepared = crate::config::prepare(&self.repo, &self.config)?;
            self.config.arch_args = prepared.arch_args;
            self.config.common_args = prepared.common_args;
            self.config.disk_args = prepared.disk_args;
            self.config.extra_args = prepared.extra_args;
            self.config.serial_args = prepared.serial_args;
            self.pending_media = false;
        }
        if self.config.backend == "windows-host" {
            let root = PathBuf::from(
                self.config.windows["staging_dir"]
                    .as_str()
                    .unwrap_or("/mnt/c/temp/vibeos-qemu"),
            );
            fs::create_dir_all(&root)?;
            let temp = tempfile::Builder::new()
                .prefix(&format!("{}-{}-", std::process::id(), self.config.arch))
                .tempdir_in(&root)?;
            self.staging = Some(temp.keep());
        }
        // No port selection outside the handshake. A checkpoint prepares its own
        // guest, and custom network arguments can introduce file paths between
        // arch and disk arguments, so keep those on the original path.
        let mut prepared = match &self.staging {
            Some(dir)
                if self.config.backend == "windows-host"
                    && self.checkpoint.is_null()
                    && self.config.network_args.is_empty() =>
            {
                Some(backend::PreparedMedia::stage(
                    &self.config.arch_args,
                    &self.config.disk_args,
                    dir,
                )?)
            }
            _ => None,
        };
        self.launch_timings.insert(
            "media_prepare_seconds".into(),
            preparation.elapsed().as_secs_f64(),
        );
        let waiting = Instant::now();
        let _handshake = self.launch_lock(&accel)?;
        self.launch_timings.insert(
            "launch_lock_seconds".into(),
            waiting.elapsed().as_secs_f64(),
        );
        if let Some(staging) = self.staging.as_ref() {
            let root = staging.parent().ok_or("staging lacks root")?;
            let controls = PathBuf::from(
                self.env("VIBEOS_HOSTLOCK_DIR")
                    .unwrap_or("/tmp/vibeos-qemu-locks/host"),
            );
            fs::create_dir_all(&controls)?;
            use sha2::{Digest, Sha256};
            let hash = format!(
                "{:x}",
                Sha256::digest(root.canonicalize()?.to_string_lossy().as_bytes())
            );
            let stamp = controls.join(format!("windows-cleanup-{}.stamp", &hash[..16]));
            let recent = fs::metadata(&stamp)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|age| age < Duration::from_secs(300));
            if !recent {
                backend::cleanup_staging(root, false, 3600.0)?;
                fs::write(stamp, b"")?;
            }
        }
        let attempts = crate::launch_policy::attempts(&self.config.backend, &self.config.env)?;
        let launch = Instant::now();
        for attempt in 0..attempts {
            let _ = fs::remove_file(self.sock_dir.path().join("qmp.sock"));
            // The guardian removes staging on stop. Even an all-readonly guest
            // needs its private directory back for serial and launch files.
            if attempt > 0 {
                if let Some(dir) = &self.staging {
                    fs::create_dir_all(dir)?;
                }
            }
            let raw_command = self.make_command(&accel, prepared.take())?;
            if self.capture_restrict_network {
                let (template, media) = crate::checkpoint::validate_template(&raw_command)?;
                self.capture_plan = json!({"argv":template,"media":media});
            }
            let command = if self.checkpoint.is_null() {
                self.prepare_diagnostics(raw_command)?
            } else {
                raw_command
            };
            let owner = self.config.owner_pid;
            let server = std::process::id();
            let mut given: BTreeMap<String, String> = std::env::vars().collect();
            given.extend(self.config.env.clone());
            let withheld: Vec<String> = given.keys().filter(|name| !guest_host_needs(name)).cloned().collect();
            given.retain(|name, _| guest_host_needs(name));
            let descriptor = json!({"env_withheld":withheld,"argv":command,"cwd":self.staging.as_ref().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default(),"owner_pid":owner,"owner_tick":tick(owner).ok_or("VM client owner is not alive")?,"server_pid":server,"server_tick":tick(server).ok_or("VM API owner is not alive")?,"deadline":now()+self.config.max_lifetime,"status":self.status,"stderr":self.stderr,"uid":self.uid,"stop":false,"detached":false,"retain_staging_until_release":self.capture_restrict_network || self.retain_staging || !self.checkpoint.is_null(),"staging":self.staging,"lease_fds":self.admission.as_ref().map(Admission::inherited_fds).unwrap_or_default()});
            atomic_json(&self.descriptor, &descriptor)?;
            let mut guard = Command::new(std::env::current_exe()?);
            guard
                .arg("vm-guardian")
                .arg(&self.descriptor)
                // Directly, and never through the descriptor: that file stays in the run
                // folder, and 3,002 of them held the session's messaging token (2026-12-22).
                .env_clear()
                .envs(&given)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(
                    OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(self.config.work_dir.join("guardian.stderr.log"))?,
                );
            let lease_fds = self
                .admission
                .as_ref()
                .map(Admission::inherited_fds)
                .unwrap_or_default();
            unsafe {
                guard.pre_exec(move || {
                    for fd in &lease_fds {
                        let flags = libc::fcntl(*fd, libc::F_GETFD);
                        if flags < 0
                            || libc::fcntl(*fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0
                        {
                            return Err(std::io::Error::last_os_error());
                        }
                    }
                    if libc::setsid() < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            let _ = fs::remove_file(&self.status);
            self.guardian = Some(guard.spawn()?);
            let deadline = Instant::now() + Duration::from_secs(10);
            let receipt = loop {
                if let Ok(v) = read_json(&self.status) {
                    if v["state"] == "running" || v["state"] == "failed" || v["state"] == "stopped"
                    {
                        break v;
                    }
                }
                if Instant::now() >= deadline {
                    return Err("QEMU guardian did not publish launch receipt".into());
                }
                thread::sleep(Duration::from_millis(10));
            };
            if receipt["state"] != "running" {
                let error = receipt["error"]
                    .as_str()
                    .unwrap_or("QEMU exited during launch")
                    .to_owned();
                if self.retry_launch(attempt, attempts) {
                    self.stop_attempt()?;
                    continue;
                }
                return Err(Error::new(format!(
                    "{error}\nQEMU stderr:\n{}",
                    self.stderr_tail()
                )));
            }
            self.pid = receipt["pid"].as_u64().map(|x| x as u32);
            self.record_lock(&command)?;
            let early = Instant::now()
                + Duration::from_secs(if self.config.backend == "windows-host" {
                    2
                } else {
                    0
                });
            while Instant::now() < early {
                if self.poll_exit()?.is_some() {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
            }
            if self.poll_exit()?.is_some() {
                if self.retry_launch(attempt, attempts) {
                    self.stop_attempt()?;
                    continue;
                }
                return Err(Error::new(format!(
                    "QEMU exited during launch\n{}",
                    self.stderr_tail()
                )));
            }
            let serial_deadline = Instant::now() + Duration::from_secs(15);
            while self.serial_file().is_none() {
                match self.serial.accept(Duration::from_millis(100)) {
                    Ok(()) => break,
                    Err(e) => {
                        if let Some(code) = self.poll_exit()? {
                            return Err(Error::new(format!(
                                "QEMU exited with code {code} before serial connection\n{}",
                                self.stderr_tail()
                            )));
                        }
                        if !e.message.contains("timed out") || Instant::now() >= serial_deadline {
                            return Err(e);
                        }
                    }
                }
            }

            if self.config.backend == "windows-host" {
                self.qmp.accept(dur(self.config.qmp_timeout)?)?;
            } else {
                let qmp = self.sock_dir.path().join("qmp.sock");
                let end = Instant::now() + Duration::from_secs(10);
                while !qmp.exists() {
                    if self.poll_exit()?.is_some() {
                        return Err(Error::new(format!(
                            "QEMU exited before QMP connection\n{}",
                            self.stderr_tail()
                        )));
                    }
                    if Instant::now() >= end {
                        return Err("QMP socket did not appear".into());
                    }
                    thread::sleep(Duration::from_millis(20));
                }
                self.qmp.connect(&qmp, dur(self.config.qmp_timeout)?)?;
            }
            self.diagnostics_ready()?;
            self.launch_timings
                .insert("launch_seconds".into(), launch.elapsed().as_secs_f64());
            self.launch_timings.insert(
                "prepare_seconds".into(),
                preparation.elapsed().as_secs_f64(),
            );
            let memory = self.admission.as_ref().and_then(|a| a.memory.as_ref()).map(vm_memory::started_on);
            atomic_json(
                &self
                    .config
                    .live_log
                    .with_file_name(format!("{}_launch.json", self.config.arch)),
                &json!({"arch":self.config.arch,"backend":self.config.backend,"accel":accel,"argv":command,"timings":self.launch_timings,"memory":memory}),
            )?;
            // The guest's memory is taken by the time QEMU answers.
            if let Some(memory) = self.admission.as_mut().and_then(|a| a.memory.as_mut()) {
                vm_memory::running(memory)?;
            }
            return self.handles();
        }
        Err("QEMU exhausted launch retries".into())
    }
    fn retry_launch(&self, attempt: usize, attempts: usize) -> bool {
        crate::launch_policy::should_retry(
            &self.config.backend,
            attempt,
            attempts,
            &self.stderr_tail(),
        )
    }
    fn record_lock(&mut self, command: &[String]) -> Result<()> {
        let owner = self.config.owner_pid;
        let pid = self.pid.ok_or("QEMU PID missing")?;
        let root = PathBuf::from(
            self.env("VIBEOS_QEMU_LOCK_DIR")
                .unwrap_or("/tmp/vibeos-qemu-locks"),
        );
        fs::create_dir_all(&root)?;
        let path = root.join(format!("{owner}-{pid}.json"));
        atomic_json(
            &path,
            &json!({"launcher_pid":owner,"launcher_start_tick":tick(owner),"qemu_pid":pid,"qemu_start_tick":tick(pid),"arch":self.config.arch,"work_dir":self.config.work_dir,"started":now(),"deadline":(now()+self.config.max_lifetime) as u64,"slot":self.admission.as_ref().map(|a|a.global_slot),"live_log":self.config.live_log,"cmd":command,"win_uid":self.uid,"guardian_pid":self.guardian.as_ref().map(Child::id)}),
        )?;
        let mut descriptor = read_json(&self.descriptor)?;
        descriptor["lock_path"] = json!(path);
        atomic_json(&self.descriptor, &descriptor)?;
        self.lock = Some(path);
        Ok(())
    }
    /// Where a `serial_file` VM's serial goes: beside the staged media on windows-host (a path
    /// both QEMU and this side can open), in the work dir natively.
    pub fn serial_file(&self) -> Option<PathBuf> {
        if !self.config.serial_file {
            return None;
        }
        Some(match &self.staging {
            Some(staging) if self.config.backend == "windows-host" => staging.join("serial.log"),
            _ => self.config.work_dir.join("serial.log"),
        })
    }
    /// QEMU's own log of the serial line. Read only when the connection breaks: QEMU goes on
    /// writing here what it then no longer sends.
    fn serial_copy(&self) -> PathBuf {
        let dir = match &self.staging {
            Some(staging) if self.config.backend == "windows-host" => staging,
            _ => &self.config.work_dir,
        };
        dir.join("serial.copy")
    }
    pub fn handles(&self) -> Result<Value> {
        Ok(
            json!({"serial_file":self.serial_file(),"argv":read_json(&self.descriptor).ok().and_then(|v|v.get("argv").cloned()).unwrap_or_else(||json!([])),"qemu_pid":self.pid,"gdb_host":self.gdb_host,"gdb_port":self.gdb_port,"net_host":self.net_host,"win_uid":self.uid,"staging":self.staging,"live_log":self.config.live_log,"launch_timings":self.launch_timings,"boot_output":self.boot_output,"config":self.config,"network":self.network,"capture_plan":self.capture_plan,"admission":self.admission.as_ref().map(Admission::receipt)}),
        )
    }

    /// Continuous samplers end with the VM. A requested replay comparison has
    /// finite work and must finish before a desktop verdict tears its VM down.
    pub fn finish_diagnostics(&mut self) -> Result<Value> {
        let checks: Vec<usize> = self.diagnostics["sidecars"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, p)| p["kind"] == "rr" && p["value"] == "check")
            .map(|(i, _)| i)
            .collect();
        if checks.is_empty() {
            if self.env("VIBEOS_QEMU_RR_SAMPLE") == Some("check") {
                return Err(Error::new("requested replay comparison has no worker")
                    .with_kind("DiagnosticError"));
            }
            return Ok(json!({"checkers":0}));
        }
        let deadline = read_json(&self.descriptor)?["deadline"]
            .as_f64()
            .ok_or("VM owner omitted lifetime deadline")?;
        for &index in &checks {
            let child = self
                .sidecars
                .get_mut(index)
                .ok_or("requested replay comparison worker missing")?;
            loop {
                if let Some(status) = child.try_wait()? {
                    if !status.success() {
                        return Err(Error::new(format!("requested replay comparison failed ({status}); see vm_diagnostic_sidecar-rr.json")).with_kind("DiagnosticError"));
                    }
                    break;
                }
                if now() >= deadline {
                    return Err(
                        Error::new("requested replay comparison exceeded VM lifetime")
                            .with_kind("DiagnosticError"),
                    );
                }
                thread::sleep(Duration::from_millis(50));
            }
        }
        Ok(json!({"checkers":checks.len()}))
    }
    pub fn poll_exit(&mut self) -> Result<Option<i32>> {
        for child in &mut self.sidecars {
            if let Some(state) = child.try_wait()? {
                if !state.success() {
                    return Err(Error::new(format!("requested VM diagnostic failed ({state}); see vm_diagnostic_sidecar-*.json and vm_diagnostic_sidecar.stderr.log")).with_kind("DiagnosticError"));
                }
            }
        }
        match read_json(&self.status) {
            Ok(v) if v["state"] == "stopped" => Ok(v["exit_code"].as_i64().map(|n| n as i32)),
            Ok(v) if v["state"] == "failed" => {
                Ok(Some(v["exit_code"].as_i64().unwrap_or(127) as i32))
            }
            Ok(_) => Ok(None),
            Err(_) if self.guardian.is_none() => Ok(None),
            Err(e) => Err(e),
        }
    }
    pub fn poll_serial(&mut self, timeout: f64) -> Result<String> {
        let mut out = self.serial.read_available(dur(timeout)?)?;
        if out.is_empty() {
            if let Some(code) = self.poll_exit()? {
                // The copy is looked at only now and then: take what QEMU wrote at its end.
                if self.serial.on_copy().is_some() {
                    self.serial.set_external_alive(false);
                    let mut ended = || Ok(false);
                    out = self.serial.read_available_with_probe(Duration::from_secs(5), Some(&mut ended))?;
                    if !out.is_empty() {
                        return Ok(out);
                    }
                }
                // The owner records WHY it stopped QEMU; a lifetime-cap SIGTERM otherwise reads
                // as a bare "-15" and nobody can tell it from a crash (batch 214).
                let reason = read_json(&self.status)
                    .ok()
                    .and_then(|v| v["reason"].as_str().map(str::to_owned))
                    .filter(|r| !r.is_empty() && r != "exit");
                return Err(match reason {
                    Some(r) => Error::new(format!("QEMU exited with code {code} ({r})")),
                    None => Error::new(format!("QEMU exited with code {code}")),
                });
            }
            if let Some(why) = self.serial.stopped() {
                self.serial_go_on(&why)?;
            }
        }
        Ok(out)
    }
    /// QEMU's own view of the serial line: `disconnected:tcp:...` once the connection is gone.
    fn serial_line(&mut self) -> Result<String> {
        let all = self.qmp.execute("query-chardev", json!({}))?;
        let line = all["return"].as_array().into_iter().flatten().find(|c| c["label"] == "ser0");
        Ok(line.and_then(|c| c["filename"].as_str()).unwrap_or("not listed").to_owned())
    }
    /// The reader ended: go on from QEMU's own copy, or say what is wrong. An exiting QEMU closes the serial line too, but its
    /// monitor first: one that still answers there runs on, and what its guest prints is lost
    /// on the line (QEMU drops it without a word). Batch 524's appstorm32 then looked like a hung guest for
    /// five minutes, while the sweep went on.
    fn serial_go_on(&mut self, why: &str) -> Result<()> {
        let line = self.serial_line();
        let deadline = Instant::now() + Duration::from_secs(5);
        while line.is_err() && Instant::now() < deadline {
            if let Some(code) = self.poll_exit()? {
                return Err(Error::new(format!("QEMU exited with code {code}")));
            }
            thread::sleep(Duration::from_millis(20));
        }
        let qemu = match line {
            Ok(line) => format!("QEMU still runs and has the line as {line}"),
            Err(e) => format!("QEMU has not exited, and its monitor does not answer ({})", e.message),
        };
        let copy = self.serial_copy();
        let windows = self.config.backend == "windows-host";
        if let Err(e) = self.serial.continue_from_copy(&copy, windows, why) {
            return Err(Error::new(format!("{SERIAL_LOST}: {why}; {qemu}. What the guest printed since is lost, so this says nothing about the guest (no going on from QEMU's own copy: {})", e.message))
                .with_kind("SerialLost"));
        }
        // Counted from these files: smoke turns each into a warning (`serial_copy_stage`).
        let note = json!({"arch":self.config.arch,"why":why,"qemu":qemu,"at":chrono::Local::now().to_rfc3339()});
        eprintln!("[serial] connection lost, continued from QEMU's copy: {why}; {qemu}");
        atomic_json(&self.beside_live_log("serial-copy.json"), &note)
    }
    /// Wait for the boot marker, and leave what a later grader needs beside the live log:
    /// `<arch>_boot.json` here and `<arch>_debugcon.bin` at `stop` (payload_boot.rs).
    pub fn wait_for_boot(&mut self) -> Result<String> {
        let started = Instant::now();
        let mut silent = None;
        let result = self.wait_for_boot_marker(&mut silent);
        let missing: Vec<_> = self
            .config
            .required_milestones
            .iter()
            .filter(|m| !self.boot_output.contains(m.as_str()))
            .collect();
        self.booted = true;
        // Not fatal here: a grader that finds no record fails the run itself.
        if let Err(e) = atomic_json(
            &self.beside_live_log("boot.json"),
            &json!({"arch":self.config.arch,"reached":result.is_ok(),"seconds":started.elapsed().as_secs_f64(),
                "silent_seconds":silent,"missing_milestones":missing,
                "error":result.as_ref().err().map(|e| e.message.clone())}),
        ) {
            eprintln!("cannot record the boot: {}", e.message);
        }
        result
    }
    fn beside_live_log(&self, name: &str) -> PathBuf {
        self.config
            .live_log
            .with_file_name(format!("{}_{name}", self.config.arch))
    }
    /// `silent`: how long the guest had printed nothing when the wait failed, read before the
    /// hang capture spends its own seconds.
    fn wait_for_boot_marker(&mut self, silent: &mut Option<f64>) -> Result<String> {
        let end = Instant::now() + dur(self.config.boot_timeout)?;
        let result = loop {
            let left = end.saturating_duration_since(Instant::now());
            let result = if self.config.boot_marker.is_empty() {
                self.serial.read_until_idle(
                    Duration::from_secs(5),
                    left,
                    self.config.min_boot_bytes,
                )
            } else {
                self.serial.read_until(&self.config.boot_marker, left)
            };
            // A failed wait has taken nothing, so the next one starts at the same place.
            match (&result, self.serial.ended()) {
                (Err(_), Some(why)) if self.poll_exit()?.is_none() => {
                    match self.serial_go_on(&why) {
                        Ok(()) => continue,
                        Err(e) if e.kind.as_deref() == Some("SerialLost") => {
                            self.boot_output = self.serial.partial_output.clone();
                            return Err(e);
                        }
                        Err(_) => break result,
                    }
                }
                _ => break result,
            }
        };
        match result {
            Ok(s) => self.boot_output = s,
            Err(e) => {
                *silent = Some(self.serial.snapshot().1.as_secs_f64());
                self.boot_output = self.serial.partial_output.clone();
                if e.message.to_ascii_lowercase().contains("closed") {
                    let deadline = Instant::now() + Duration::from_millis(250);
                    let exit = loop {
                        let exit = self.poll_exit()?;
                        if exit.is_some() || Instant::now() >= deadline {
                            break exit;
                        }
                        thread::sleep(Duration::from_millis(10));
                    };
                    let state = exit
                        .map(|code| format!("exited with code {code}"))
                        .unwrap_or_else(|| "still running".into());
                    return Err(Error::new(format!(
                        "{}; QEMU {state}\nQEMU stderr:\n{}",
                        e.message,
                        self.stderr_tail()
                    ))
                    .with_kind("ConnectionError"));
                }
                if e.message.to_ascii_lowercase().contains("timed out") {
                    let _ = self.save_hang_state("boot-wait timeout");
                }
                return Err(e);
            }
        }
        if self.config.desktop_settle_seconds > 0.0 && !self.config.shot_prefixes.is_empty() {
            self.settle_with_shots()?;
        } else if self.config.desktop_settle_seconds > 0.0 {
            match self.serial.read_until_idle(
                dur(self.config.desktop_settle_seconds)?,
                dur(self.config.desktop_settle_seconds + 10.0)?,
                0,
            ) {
                Ok(extra) => self.boot_output.push_str(&extra),
                Err(_) => self
                    .boot_output
                    .push_str(&self.serial.read_available(Duration::ZERO)?),
            }
        }
        Ok(self.boot_output.clone())
    }
    /// The settle of `read_until_idle`, reading in small steps so that a payload's picture is taken
    /// while what it shows is still on the screen.
    fn settle_with_shots(&mut self) -> Result<()> {
        let idle = dur(self.config.desktop_settle_seconds)?;
        let end = Instant::now() + dur(self.config.desktop_settle_seconds + 10.0)?;
        let mut last = Instant::now();
        // Requests from before the marker are as old as the boot wait; those stay late.
        let mut seen = self.asked_shots()?;
        while last.elapsed() < idle && Instant::now() < end {
            let text = self.serial.read_available(Duration::from_millis(200))?;
            if text.is_empty() {
                continue;
            }
            last = Instant::now();
            self.boot_output.push_str(&text);
            let asked = self.asked_shots()?;
            for name in asked.iter().filter(|n| !seen.contains(n)) {
                let path = self.config.live_log.with_file_name(format!("{name}.ppm"));
                if let Err(e) = self.screendump(&path) {
                    eprintln!(
                        "[payload] screenshot {name} FAILED during the boot wait: {}",
                        e.message
                    );
                }
            }
            seen = asked;
        }
        Ok(())
    }
    fn asked_shots(&self) -> Result<Vec<String>> {
        let mut names = Vec::new();
        for prefix in &self.config.shot_prefixes {
            names.extend(crate::payload::shot_names(prefix, &self.boot_output)?);
        }
        Ok(names)
    }
    fn drain_paused(&mut self) -> Result<String> {
        let mut out = String::new();
        let end = Instant::now() + Duration::from_secs(2);
        while Instant::now() < end {
            let s = self.serial.read_available(Duration::from_millis(50))?;
            if s.is_empty() {
                break;
            }
            out.push_str(&s);
        }
        Ok(out)
    }
    pub fn save_snapshot(&mut self, name: &str) -> Result<()> {
        validate_snapshot(name)?;
        self.qmp.hmp("stop")?;
        let result = (|| {
            let extra = self.drain_paused()?;
            self.boot_output.push_str(&extra);
            self.qmp.hmp_with_timeout(&format!("savevm {name}"), SNAPSHOT_TIMEOUT)
        })();
        let resumed = self.qmp.hmp("cont");
        let result = result?;
        resumed?;
        if result.contains("Error") {
            return Err(Error::new(format!("savevm failed: {result}")));
        }
        Ok(())
    }
    /// The only door to `loadvm`: load `name`, leave the guest STOPPED and return the reply.
    ///
    /// Never send `stop` and then `loadvm`. QEMU 10.2 and later discard TCG's translated code in
    /// a state-change hook that `loadvm` reaches only by stopping a RUNNING guest; on a stopped
    /// one the hook is skipped, and the vCPUs go on executing code translated from whatever each
    /// frame held before the load (services.exe ran a csrsrv.dll page that way).
    ///
    /// So a `loadvm` of a name that does not exist does the stopping: it fires the hook, fails,
    /// and leaves the guest stopped. That also lets the serial drain run on a quiet guest, and a
    /// checkpoint compare registers before anything executes. Older QEMU discards the code in
    /// the real load instead; the check after it holds for both.
    pub fn load_snapshot(&mut self, name: &str) -> Result<String> {
        // The hook needs a running guest; a caller may hand us a paused one (`-S`, a debugger).
        self.qmp.hmp("cont")?;
        let reply = self
            .qmp
            .hmp_with_timeout(&format!("loadvm {FLUSH_SNAPSHOT}"), SNAPSHOT_TIMEOUT)?;
        if reply.trim().is_empty() {
            return Err(Error::new(format!("a snapshot named {FLUSH_SNAPSHOT} exists; it must not")));
        }
        self.drain_paused()?;
        let reply = self.qmp.hmp_with_timeout(&format!("loadvm {name}"), SNAPSHOT_TIMEOUT)?;
        if !reply.contains("Error") {
            check_translations_discarded(&self.qmp.hmp("info jit")?)?;
        }
        Ok(reply)
    }
    pub fn restore_snapshot(&mut self, name: &str) -> Result<()> {
        validate_snapshot(name)?;
        let result = self.load_snapshot(name);
        let resumed = self.qmp.hmp("cont");
        let result = result?;
        resumed?;
        if result.contains("Error") {
            return Err(Error::new(format!("loadvm failed: {result}")));
        }
        Ok(())
    }
    pub fn screendump(&mut self, path: &Path) -> Result<PathBuf> {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p)?;
        }
        let actual = if self.config.backend == "windows-host" {
            self.staging
                .as_ref()
                .ok_or("Windows staging missing")?
                .join(format!(
                    "screen-{}",
                    path.file_name()
                        .ok_or("screenshot has no basename")?
                        .to_string_lossy()
                ))
        } else {
            path.into()
        };
        let filename = if self.config.backend == "windows-host" {
            backend::win_path(&actual)?
        } else {
            actual.to_string_lossy().into_owned()
        };
        let result = self
            .qmp
            .execute("screendump", json!({"filename":filename}))?;
        thread::sleep(Duration::from_millis(500));
        if !actual.is_file() {
            return Err(Error::new(format!("screendump failed: {result}")));
        }
        if actual != path {
            fs::copy(&actual, path)?;
        }
        Ok(path.into())
    }
    fn diagnostic_hmp(&mut self, command: &str) -> String {
        self.qmp
            .hmp(command)
            .unwrap_or_else(|e| format!("<unavailable: {}>", e.message))
            .trim()
            .into()
    }
    fn guest_clock(&mut self) -> String {
        let base: u64 = 0xfffff78000000000;
        let body = self.diagnostic_hmp(&format!("x /3wx 0x{:x}", base + 8));
        let words = monitor_words(&body);
        if words.len() < 3 {
            return format!("=== guest clock ===\n<unreadable: {body}>");
        }
        if words[1] != words[2] {
            return format!("=== guest clock ===\n<torn read {body}; the clock is mid-update>");
        }
        let value = (words[1] << 32) | words[0];
        let ticks = self.diagnostic_hmp(&format!("x /1wx 0x{:x}", base + 0x320));
        format!(
            "=== guest clock ===\nInterruptTime=0x{value:x} ({:.3}s since boot)\nTickCount={}",
            value as f64 / 1e7,
            ticks
                .split_once(':')
                .map(|(_, s)| s)
                .unwrap_or(&ticks)
                .trim()
        )
    }
    fn walk_frames(&mut self, cpu: u64, hex: &str) -> String {
        let _ = self.qmp.hmp(&format!("cpu {cpu}"));
        let unit = if hex.len() > 8 { "g" } else { "w" };
        let mut fp = u64::from_str_radix(hex, 16).unwrap_or(0);
        let mut lines = Vec::new();
        for depth in 0..32 {
            let body = self.diagnostic_hmp(&format!("x /2{unit}x 0x{fp:x}"));
            let words = monitor_words(&body);
            if words.len() < 2 {
                lines.push(format!("  (end: unreadable at 0x{fp:x}: {body})"));
                break;
            }
            let next = words[0];
            let ret = words[1];
            lines.push(format!("  #{depth} fp={fp:x} ret={ret:x}"));
            if next == 0 {
                lines.push("  (end: null frame pointer)".into());
                break;
            }
            if next <= fp || next - fp > 0x100000 {
                lines.push(format!("  (end: next fp {next:x} does not ascend)"));
                break;
            }
            fp = next;
            if depth == 31 {
                lines.push("  (stopped at 32 frames)".into());
            }
        }
        let _ = self.qmp.hmp("cpu 0");
        lines.join("\n")
    }
    pub fn capture_cpu_state(&mut self) -> Result<String> {
        let mut chunks = Vec::new();
        for command in ["info status", "info cpus", "info registers -a"] {
            chunks.push(format!(
                "=== {command} ===\n{}",
                self.diagnostic_hmp(command)
            ));
        }
        chunks.push(self.guest_clock());
        let registers = chunks.join("\n");
        for (cpu, pc) in crate::verdict::cpu_pcs(&registers) {
            let command = format!("x /6i 0x{pc}");
            chunks.push(format!(
                "=== CPU#{cpu} {command} ===\n{}",
                self.diagnostic_hmp(&command)
            ));
        }
        for (cpu, sp) in crate::verdict::cpu_sps(&registers) {
            let command = format!("x /23gx 0x{sp}");
            chunks.push(format!(
                "=== CPU#{cpu} stack {command} ===\n{}",
                self.diagnostic_hmp(&command)
            ));
        }
        // amd64 kernel: which thread is on the CPU. KPCR.Prcb.CurrentThread is gs:[0x188]
        // (ketypes.h); the KTHREAD's head (state, priority, wait fields, ApcState.Process)
        // decodes offline against the build's layout. A spinning real-time thread that
        // starves every other one leaves no serial trace, and the PC alone does not say
        // whose it is.
        if self.config.arch.starts_with("amd64") {
            for (cpu, gs) in crate::verdict::cpu_gs_bases(&registers) {
                let Ok(base) = u64::from_str_radix(&gs, 16) else {
                    continue;
                };
                if base < 0xffff_8000_0000_0000 {
                    continue; // a user GS: the vCPU was in user mode
                }
                let _ = self.qmp.hmp(&format!("cpu {cpu}"));
                let body = self.diagnostic_hmp(&format!("x /1gx 0x{:x}", base + 0x188));
                let thread = monitor_words(&body).first().copied().unwrap_or(0);
                let dump = if thread == 0 {
                    format!("<unreadable: {body}>")
                } else {
                    self.diagnostic_hmp(&format!("x /96gx 0x{thread:x}"))
                };
                let _ = self.qmp.hmp("cpu 0");
                chunks.push(format!(
                    "=== CPU#{cpu} current thread (KPCR 0x{base:x} +0x188) = 0x{thread:x} ===\n{dump}"
                ));
            }
        }
        for (cpu, fp) in crate::verdict::cpu_fps(&registers) {
            chunks.push(format!(
                "=== CPU#{cpu} frames (frame-pointer chain) ===\n{}",
                self.walk_frames(cpu, &fp)
            ));
        }
        Ok(chunks.join("\n\n") + "\n")
    }
    /// Every guest thread, for a hang whose thread is on no CPU (`thread_dump`); amd64 only.
    /// The VM is stopped for the walk, so the lists cannot move under it.
    fn capture_guest_threads(&mut self) -> String {
        if !self.config.arch.starts_with("amd64") {
            return String::new();
        }
        // A CPU caught in user mode shows the user GS, not its KPCR: let it run on and look again.
        let mut kpcrs = std::collections::BTreeMap::new();
        let mut cpus = 0;
        let mut stopped = false;
        for _ in 0..40 {
            if stopped {
                let _ = self.qmp.hmp("cont");
                thread::sleep(Duration::from_millis(50));
            }
            stopped = self.qmp.hmp("stop").is_ok();
            let registers = self.diagnostic_hmp("info registers -a");
            cpus = crate::verdict::cpu_pcs(&registers).len();
            for (cpu, gs) in crate::verdict::cpu_gs_bases(&registers) {
                if let Ok(base) = u64::from_str_radix(&gs, 16) {
                    if base >= 0xffff_8000_0000_0000 {
                        kpcrs.insert(cpu, base);
                    }
                }
            }
            if cpus == 0 || kpcrs.len() >= cpus {
                break;
            }
        }
        let clock = self.diagnostic_hmp("x /2wx 0xfffff78000000008");
        let now = match monitor_words(&clock)[..] {
            [low, high, ..] => Some(high << 32 | low),
            _ => None,
        };
        let kpcrs: Vec<(u64, u64)> = kpcrs.into_iter().collect();
        let report = crate::thread_dump::report(
            &mut |at, words| {
                let body = self.qmp.hmp(&format!("x /{words}gx 0x{at:x}")).ok()?;
                let read = monitor_words(&body);
                (read.len() == words).then_some(read)
            },
            &kpcrs,
            cpus,
            now,
        );
        if stopped {
            let _ = self.qmp.hmp("cont");
        }
        format!("\n{report}\n")
    }
    /// Save a stalled payload's guest RAM (the guest's RAM size, ~550 MB at the default) and
    /// return its path. A thread dump says who waits, not for whom: the event's owner and the
    /// user stacks are only in RAM, and a rare stall is gone once the VM stops.
    fn save_guest_ram(&mut self) -> Result<PathBuf> {
        let root = PathBuf::from(self.env("VIBEOS_HANG_RAM_DIR").unwrap_or(HANG_RAM_DIR));
        let dir = root.join(self.repo.file_name().unwrap_or_default());
        fs::create_dir_all(&dir)?;
        let free = vibeos_build::diskspace::free_bytes(&dir)?;
        if free < HANG_RAM_MIN_FREE {
            return Err(Error::new(format!(
                "{} has {} GiB free, under the {} GiB floor",
                dir.display(),
                free >> 30,
                HANG_RAM_MIN_FREE >> 30
            )));
        }
        prune_ram_images(&dir, HANG_RAM_KEEP - 1)?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let path = dir.join(format!("{}-{stamp}-{}.elf", self.config.arch, self.uid));
        let target = if self.config.backend == "windows-host" {
            crate::backend::win_path(&path)?
        } else {
            path.display().to_string()
        };
        // HMP reports a failed dump in its answer, not as an error.
        let answer = self
            .qmp
            .hmp_with_timeout(&format!("dump-guest-memory {target}"), Duration::from_secs(180));
        let problem = match answer {
            Ok(text) if text.trim().is_empty() => return Ok(path),
            Ok(text) => format!("QEMU: {}", text.trim()),
            Err(e) => e.message,
        };
        let _ = fs::remove_file(&path);
        Err(Error::new(problem))
    }
    /// `VIBEOS_HOLD_ON_HANG=<secs>`: keep the hung VM alive that long after its state is saved,
    /// answering monitor commands appended to `<dir>/hold.cmd` in `<dir>/hold.out`. Creating
    /// `<dir>/hold.release` ends it. The monitor belongs to this process, so a file is how
    /// anyone else reaches it, on every backend.
    fn hold_on_hang(&mut self, dir: &Path) {
        let Some(secs) = self
            .env("VIBEOS_HOLD_ON_HANG")
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|s| *s > 0)
        else {
            return;
        };
        let (cmd, out) = (dir.join("hold.cmd"), dir.join("hold.out"));
        eprintln!("[hold] hung VM kept for {secs}s: append monitor commands to {}, read {}, create hold.release to end", cmd.display(), out.display());
        let deadline = Instant::now() + Duration::from_secs(secs);
        let mut done = 0;
        while Instant::now() < deadline && !dir.join("hold.release").exists() {
            let text = fs::read_to_string(&cmd).unwrap_or_default();
            // Only whole lines: the last one may still be being written.
            let whole = text.rfind('\n').map_or("", |i| &text[..i]);
            for line in whole.lines().skip(done).map(str::to_owned).collect::<Vec<_>>() {
                done += 1;
                let answer = if line.trim() == "threads" {
                    self.capture_guest_threads()
                } else {
                    self.diagnostic_hmp(line.trim())
                };
                let written = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&out)
                    .and_then(|mut f| writeln!(f, "> {line}\n{answer}"));
                if let Err(e) = written {
                    eprintln!("[hold] cannot write {}: {e}", out.display());
                }
            }
            thread::sleep(Duration::from_millis(500));
        }
    }
    pub fn save_hang_state(&mut self, phase: &str) -> Result<String> {
        let first = self
            .capture_cpu_state()
            .unwrap_or_else(|e| format!("<capture failed: {}>\n", e.message));
        let threads1 = self.capture_guest_threads();
        thread::sleep(Duration::from_secs(5));
        let second = self
            .capture_cpu_state()
            .unwrap_or_else(|e| format!("<resample failed: {}>\n", e.message));
        let threads2 = self.capture_guest_threads();
        let pcs1 = crate::verdict::cpu_pcs(&first);
        let pcs2 = crate::verdict::cpu_pcs(&second);
        let clock = |s: &str| -> Option<u64> {
            let start = s.find("InterruptTime=0x")? + 16;
            let token = s[start..].split_whitespace().next()?;
            u64::from_str_radix(token, 16).ok()
        };
        let verdict = if pcs1.is_empty() || pcs2.is_empty() {
            "UNKNOWN — no monitor PC samples to compare".into()
        } else if pcs1 != pcs2 {
            "EXECUTING — vCPU PCs moved between samples".into()
        } else {
            match (clock(&first), clock(&second)) {
                (Some(a), Some(b)) if b > a => format!(
                    "IDLE-BLOCKED — PCs identical, clock advanced {:.0}ms",
                    (b - a) as f64 / 1e4
                ),
                (Some(a), Some(b)) if a == b => {
                    "FROZEN — PCs identical and guest clock did not advance".into()
                }
                _ => "FROZEN? — PCs identical, guest clock unreadable".into(),
            }
        };
        let faults = crate::verdict::cpu_kernel_at_user_pc(&second);
        let verdict = if faults.is_empty() {
            verdict
        } else {
            format!("FAULT-LOOP — kernel execution at user PC {faults:?}; {verdict}")
        };
        let serial = {
            let (text, age, _) = self.serial.snapshot();
            let reader = match (self.serial.ended(), self.serial.on_copy()) {
                (Some(why), _) => why,
                (None, Some(why)) => format!("on QEMU's copy, since {why}"),
                (None, None) => "running".into(),
            };
            let line = self.serial_line().unwrap_or_else(|e| format!("<{}>", e.message));
            format!("serial: reader {reader}; {} bytes, the last {:.0}s ago; QEMU has the line as {line}", text.chars().count(), age.as_secs_f64())
        };
        let text=format!("phase: {phase}\narch: {}\nsmp: {}\nboot_timeout: {}\n{serial}\n{verdict}\n\n=== first sample ===\n{first}{threads1}\n=== resample (5s later) ===\n{second}{threads2}",self.config.arch,self.env("VIBEOS_QEMU_SMP").unwrap_or("1"),self.config.boot_timeout);
        self.hang_cpu_state = format!("{serial}\n{first}");
        let mut dirs = vec![self.config.work_dir.clone()];
        if let Some(dir) = self.env("VIBEOS_ARTIFACT_DIR") {
            dirs.push(PathBuf::from(dir));
        }
        for dir in dirs {
            if let Err(e) = fs::create_dir_all(&dir)
                .and_then(|_| fs::write(dir.join("hang-cpustate.txt"), &text))
            {
                eprintln!("cannot persist hang CPU state: {e}");
            }
        }
        let dir = self
            .env("VIBEOS_ARTIFACT_DIR")
            .map_or_else(|| self.config.work_dir.clone(), PathBuf::from);
        if hang_wants_ram(phase, self.env("VIBEOS_HANG_RAM")) {
            let note = match self.save_guest_ram() {
                Ok(path) => format!("guest RAM saved: {}", path.display()),
                Err(e) => format!("guest RAM NOT saved: {}", e.message),
            };
            eprintln!("[hang] {note}");
            let _ = fs::write(dir.join("guest-ram.txt"), note + "\n");
        }
        self.hold_on_hang(&dir);
        Ok(self.hang_cpu_state.clone())
    }
    pub fn read_debugcon(&self) -> Result<Vec<u8>> {
        let path = if self.config.backend == "windows-host" {
            self.staging
                .as_ref()
                .unwrap_or(&self.config.work_dir)
                .join("debugcon.bin")
        } else {
            self.config.work_dir.join("debugcon.bin")
        };
        match fs::read(path) {
            Ok(v) => Ok(v),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.into()),
        }
    }
    pub fn stderr_tail(&self) -> String {
        let Ok(mut f) = File::open(&self.stderr) else {
            return String::new();
        };
        use std::io::{Seek, SeekFrom};
        let size = f.metadata().map(|m| m.len()).unwrap_or(0);
        let _ = f.seek(SeekFrom::Start(size.saturating_sub(65536)));
        let mut b = Vec::new();
        let _ = f.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    }
    fn stop_attempt(&mut self) -> Result<()> {
        for mut child in self.sidecars.drain(..) {
            if child.try_wait()?.is_none() {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
        self.serial.close();
        self.qmp.close();
        self.echo.clear();
        if self.guardian.is_some() {
            let mut d = read_json(&self.descriptor)?;
            d["stop"] = json!(true);
            atomic_json(&self.descriptor, &d)?;
            // The guardian's own stop path is longer than any one fixed budget: up to 12s of
            // SIGTERM->SIGKILL on the QEMU group, then (windows-host) a PowerShell kill by
            // UID retried every 2s, then staging removal on /mnt/c. A flat 20s failed a
            // loaded gate's arm64 smoke 3s before the guardian wrote `stopped, confirmed`
            // (batch 143+144, RUN_INTERRUPTED). Wait while the guardian is still making
            // progress; fail on silence, or at a hard cap well past its worst case.
            let start = Instant::now();
            let mut last = (
                fs::metadata(&self.status).and_then(|m| m.modified()).ok(),
                start,
            );
            loop {
                if self.guardian.as_mut().unwrap().try_wait()?.is_some() {
                    break;
                }
                let stamp = fs::metadata(&self.status).and_then(|m| m.modified()).ok();
                if stamp != last.0 {
                    last = (stamp, Instant::now());
                }
                let quiet = last.1.elapsed();
                if start.elapsed() > Duration::from_secs(180)
                    || (quiet > Duration::from_secs(45)
                        && start.elapsed() > Duration::from_secs(45))
                {
                    let state = read_json(&self.status).unwrap_or(Value::Null);
                    return Err(Error::new(format!(
                        "QEMU guardian did not confirm stop after {:.0}s (status {})",
                        start.elapsed().as_secs_f64(),
                        state
                    )));
                }
                thread::sleep(Duration::from_millis(50));
            }
            let status = read_json(&self.status)?;
            if status["confirmed"] != true {
                return Err(Error::new(format!(
                    "QEMU Windows stop unconfirmed: {}",
                    status["windows_left"]
                )));
            }
            self.guardian = None;
            self.pid = None;
            if let Some(p) = self.lock.take() {
                fs::remove_file(p).or_else(|e| {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        Ok(())
                    } else {
                        Err(e)
                    }
                })?;
            }
            let _ = fs::remove_file(&self.status);
        }
        Ok(())
    }
    /// `VIBEOS_QEMU_USB_STICK_KEEP=<dir>`: the stick the guest wrote (VIBEOS_QEMU_USB_DISK=1),
    /// copied to `<dir>/usbdisk.qcow2` as the VM stops. The copy is a shared read of the live
    /// image (`qemu-img -U`), after pausing the VM over QMP: `stop` drains and flushes every
    /// block device, and before it QEMU still held the qcow2 tables naming the clusters the
    /// guest wrote, so a read saw the stick as it was made (a training boot's 136 exported
    /// caches came back as an empty stick). A confirmed Windows stop removes the staging copy,
    /// so after the stop is too late.
    /// How a training boot's FEX caches leave the guest (`vibeos-cli fex-cache extract`).
    /// Asked for and not there is an error, not a silent skip: the caller reads the copy next.
    fn keep_usb_stick(&mut self) -> Result<()> {
        let Some(dir) = self.env("VIBEOS_QEMU_USB_STICK_KEEP").filter(|d| !d.is_empty()) else {
            return Ok(());
        };
        let base = match &self.staging {
            Some(staging) if self.config.backend == "windows-host" => staging.clone(),
            _ => self.config.work_dir.clone(),
        };
        let src = base.join("usbdisk.qcow2");
        if self.pid.is_none() {
            // QEMU never started (a failed launch the caller retries): nothing was written.
            return Ok(());
        }
        if !src.is_file() {
            return Err(Error::new(format!(
                "VIBEOS_QEMU_USB_STICK_KEEP: no stick at {} (set VIBEOS_QEMU_USB_DISK=1)",
                src.display()
            )));
        }
        let dir = dir.to_owned();
        // A QMP stop drains the guest's in-flight writes and flushes the drive's qcow2
        // tables, so the shared read below sees a settled image. (The writes survive to here
        // only because conftest runs a kept-stick VM without per-test `loadvm ready`.)
        self.qmp.execute("stop", json!({})).map_err(|e| {
            Error::new(format!("VIBEOS_QEMU_USB_STICK_KEEP: QMP stop (to flush the stick) failed: {e}"))
        })?;
        fs::create_dir_all(&dir)?;
        let out = Path::new(&dir).join("usbdisk.qcow2");
        let done = std::process::Command::new("qemu-img")
            .args(["convert", "-U", "-O", "qcow2"])
            .arg(&src)
            .arg(&out)
            .stdin(std::process::Stdio::null())
            .output()?;
        if !done.status.success() {
            // qemu-img's own words: a bare exit status lost them (gate MxMpvN, stor:i386).
            return Err(Error::new(format!(
                "VIBEOS_QEMU_USB_STICK_KEEP: qemu-img convert {} failed ({}): {}",
                src.display(),
                done.status,
                String::from_utf8_lossy(&done.stderr).trim()
            )));
        }
        Ok(())
    }
    pub fn stop(&mut self) -> Result<()> {
        if self.detached {
            return Ok(());
        }
        // Before the stop: a confirmed Windows stop removes the staging dir the stick lives in.
        let kept = self.keep_usb_stick();
        if std::mem::take(&mut self.booted) {
            // The kernel's last words when it panics are here and nowhere else.
            if let Err(e) = self
                .read_debugcon()
                .and_then(|raw| Ok(fs::write(self.beside_live_log("debugcon.bin"), raw)?))
            {
                eprintln!("cannot keep the debug console: {}", e.message);
            }
        }
        let result = self.stop_attempt();
        kept?;
        if result.is_ok() {
            if let Some(p) = self.staging.take() {
                for _ in 0..5 {
                    match fs::remove_dir_all(&p) {
                        Ok(()) => break,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                        Err(_) => thread::sleep(Duration::from_millis(300)),
                    }
                }
            }
        }
        self.admission = None;
        result
    }
    pub fn detach_for_debug(
        &mut self,
        owner_pid: u32,
        run_id: &str,
        source: &str,
    ) -> Result<Value> {
        if self.poll_exit()?.is_some() || self.pid.is_none() {
            return Err("cannot keep a VM whose QEMU has already exited".into());
        }
        let receipt = read_json(&self.status)?;
        let qemu_pid = self.pid.ok_or("QEMU has already exited")?;
        let qemu_tick = receipt["start_tick"]
            .as_u64()
            .ok_or("QEMU identity receipt missing")?;
        if !alive(qemu_pid, qemu_tick) {
            return Err("cannot keep a VM whose QEMU has already exited".into());
        }
        let start = tick(owner_pid).ok_or("debug owner is not alive")?;
        if !alive(owner_pid, start) {
            return Err("debug owner is not alive".into());
        }
        let mut d = read_json(&self.descriptor)?;
        d["owner_pid"] = json!(owner_pid);
        d["owner_tick"] = json!(start);
        d["detached"] = json!(true);
        d["deadline"] = json!(now() + self.config.max_lifetime);
        atomic_json(&self.descriptor, &d)?;
        if let Some(old) = self.lock.take() {
            let mut info = read_json(&old)?;
            info["launcher_pid"] = json!(owner_pid);
            info["launcher_start_tick"] = json!(start);
            info["deadline"] = json!((now() + self.config.max_lifetime) as u64);
            info["run_id"] = json!(run_id);
            info["source"] = json!(source);
            if let Some(file) = self.serial_file() {
                info["live_log"] = json!(file); // what `ps` shows as the run's WATCH path
            }
            let new = old
                .parent()
                .unwrap()
                .join(format!("{owner_pid}-{}.json", self.pid.unwrap()));
            atomic_json(&new, &info)?;
            if old != new {
                fs::remove_file(old)?;
            }
            d["lock_path"] = json!(new);
            atomic_json(&self.descriptor, &d)?;
            self.lock = Some(new);
        }
        let handles = self.handles()?;
        self.serial.close();
        self.qmp.close();
        self.echo.clear();
        self.admission = None;
        self.detached = true;
        self.guardian = None;
        Ok(handles)
    }
}
impl Drop for Vm {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
fn validate_snapshot(name: &str) -> Result<()> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(
            "snapshot name must contain only ASCII letters, digits, '-', '_' or '.'".into(),
        );
    }
    Ok(())
}

#[derive(Default)]
pub struct VmManager {
    port_leases: crate::portlease::PortLeases,
    sessions: HashMap<u64, Vm>,
    next: u64,
    serials: HashMap<u64, SerialClient>,
    qmps: HashMap<u64, QmpClient>,
    media_locks: HashMap<u64, backend::MediaLock>,
}
impl VmManager {
    // Add inside impl VmManager. Original protocol_handle and VM-owned file mode
    // remain unchanged; Runtime routes only explicit standalone alive_probe requests.
    pub fn serial_with_probe(
        &mut self,
        request: &Value,
        probe: &mut dyn FnMut() -> Result<bool>,
    ) -> Result<Value> {
        let a = request.get("kwargs").unwrap_or(request);
        let id = a["id"].as_u64().ok_or("missing protocol client id")?;
        let serial = self.serials.get_mut(&id).ok_or("unknown serial client")?;
        if let Some(alive) = a["alive"].as_bool() {
            serial.set_external_alive(alive);
        }
        let timeout = dur(a["timeout"].as_f64().unwrap_or(10.0))?;
        Ok(match request["op"].as_str().unwrap_or("") {
            "serial_accept" => {
                serial.accept_with_probe(timeout, Some(probe))?;
                Value::Null
            }
            "serial_read_until" => json!(serial.read_until_with_probe(
                a["marker"].as_str().ok_or("missing marker")?,
                timeout,
                Some(probe)
            )?),
            "serial_read_until_idle" => json!(serial.read_until_idle_with_probe(
                dur(a["idle_seconds"].as_f64().unwrap_or(5.0))?,
                timeout,
                a["min_bytes"].as_u64().unwrap_or(1024) as usize,
                Some(probe)
            )?),
            "serial_read_available" => {
                json!(serial.read_available_with_probe(timeout, Some(probe))?)
            }
            _ => {
                return Err(Error::new(
                    "alive probing is supported only for standalone serial waits",
                ))
            }
        })
    }

    pub fn new() -> Self {
        Self::default()
    }
    fn protocol_handle(&mut self, op: &str, a: &Value) -> Result<Value> {
        if op == "serial_create" || op == "qmp_create" {
            self.next += 1;
            let id = self.next;
            if op == "serial_create" {
                self.serials.insert(id, SerialClient::new());
            } else {
                self.qmps.insert(id, QmpClient::new());
            }
            return Ok(json!({"id":id}));
        }
        let id = a["id"].as_u64().ok_or("missing protocol client id")?;
        let text = |name: &str| -> Result<&str> {
            a[name]
                .as_str()
                .ok_or_else(|| Error::new(format!("missing {name}")))
        };
        let timeout = dur(a["timeout"].as_f64().unwrap_or(10.0))?;
        if op.starts_with("serial_") {
            if op == "serial_close" {
                if let Some(mut s) = self.serials.remove(&id) {
                    s.close();
                }
                return Ok(Value::Null);
            }
            let s = self.serials.get_mut(&id).ok_or("unknown serial client")?;
            if let Some(alive) = a["alive"].as_bool() {
                s.set_external_alive(alive);
            }
            return Ok(match op {
                "serial_listen" => {
                    s.listen(Path::new(text("path")?))?;
                    Value::Null
                }
                "serial_listen_tcp" => json!(s.listen_tcp(
                    a["host"].as_str().unwrap_or("0.0.0.0"),
                    a["port"].as_u64().unwrap_or(0) as u16
                )?),
                "serial_accept" => {
                    s.accept(timeout)?;
                    Value::Null
                }
                "serial_tee" => {
                    s.set_tee(Path::new(text("path")?), a["header"].as_str().unwrap_or(""))?;
                    Value::Null
                }
                "serial_follow_file" => {
                    let pid = a["owner_pid"].as_u64().unwrap_or(std::process::id() as u64) as u32;
                    let start = tick(pid);
                    s.follow_file(
                        Path::new(text("path")?),
                        Arc::new(move || start.map(|t| alive(pid, t)).unwrap_or(false)),
                    );
                    Value::Null
                }
                "serial_read_until" => json!(s.read_until(text("marker")?, timeout)?),
                "serial_read_until_idle" => json!(s.read_until_idle(
                    dur(a["idle_seconds"].as_f64().unwrap_or(5.0))?,
                    timeout,
                    a["min_bytes"].as_u64().unwrap_or(1024) as usize
                )?),
                "serial_read_available" => json!(s.read_available(timeout)?),
                "serial_send" => {
                    let bytes: Vec<u8> = serde_json::from_value(a["data"].clone())?;
                    s.send(&bytes)?;
                    Value::Null
                }
                "serial_set_position" => {
                    s.set_consumed_position(
                        a["position"].as_u64().ok_or("missing position")? as usize
                    )?;
                    Value::Null
                }
                "serial_snapshot" => {
                    let (text, age, dead) = s.snapshot();
                    json!({"text":text,"last_data_age":age.as_secs_f64(),"dead":dead,"position":s.consumed_position(),"partial_output":s.partial_output})
                }
                _ => return Err(Error::new(format!("unknown serial operation {op}"))),
            });
        }
        if op == "qmp_close" {
            if let Some(mut q) = self.qmps.remove(&id) {
                q.close();
            }
            return Ok(Value::Null);
        }
        let q = self.qmps.get_mut(&id).ok_or("unknown QMP client")?;
        Ok(match op {
            "qmp_connect_tcp" => q.connect_tcp(
                a["host"].as_str().ok_or("missing host")?,
                a["port"].as_u64().ok_or("missing port")? as u16,
                timeout,
            )?,
            "qmp_connect" => q.connect(Path::new(text("path")?), timeout)?,
            "qmp_listen_tcp" => json!(q.listen_tcp(
                a["host"].as_str().unwrap_or("0.0.0.0"),
                a["port"].as_u64().unwrap_or(0) as u16
            )?),
            "qmp_accept" => q.accept(timeout)?,
            "qmp_execute" => q.execute(
                text("command")?,
                a.get("arguments").cloned().unwrap_or_else(|| json!({})),
            )?,
            "qmp_hmp" => json!(q.hmp(text("command")?)?),
            "qmp_events" => q.events_snapshot(),
            "qmp_saw_event" => json!(q.saw_event(text("name")?)),
            "qmp_wait_event" => json!(q.wait_event(text("name")?, timeout)?),
            _ => return Err(Error::new(format!("unknown QMP operation {op}"))),
        })
    }

    pub fn handle(&mut self, root: &Path, request: &Value) -> Result<Value> {
        if request["op"]
            .as_str()
            .is_some_and(|op| op.starts_with("portlease_"))
        {
            return self.port_leases.handle(root, request);
        }
        let a = request.get("kwargs").unwrap_or(request);
        let op = request["op"].as_str().unwrap_or("");
        if op.starts_with("serial_") || op.starts_with("qmp_") {
            return self.protocol_handle(op, a);
        }
        if matches!(
            op,
            "vm_config"
                | "vm_arch_config"
                | "vm_prepare_config"
                | "vm_env_options"
                | "vm_echo_ports"
                | "vm_guestfwd_echo_opts"
                | "vm_smp_count"
                | "vm_smp_boot_timeout"
                | "vm_unique_ports"
                | "vm_smp_selected_iso"
                | "vm_stortest_selected_iso"
                | "vm_testkernel_boot_img"
                | "vm_make_temp_disk"
                | "vm_sparse_image"
                | "vm_temp_disk_args"
                | "vm_make_usb_stick_image"
                | "vm_tripwire_args"
                | "vm_hostile_hazards"
                | "vm_xhci_interrupts"
                | "vm_nvme_bridge"
                | "vm_boot_media_device_args"
                | "vm_apply_stress_knobs"
                | "vm_console_uart_args"
                | "vm_acpitable_relative"
                | "vm_make_spcr"
                | "vm_machine_args"
        ) {
            return crate::config::dispatch(root, request);
        }
        if op == "vm_media_cache_lock" {
            self.next += 1;
            let id = self.next;
            let root = a["root"].as_str().map(Path::new);
            let guard =
                backend::MediaLock::acquire(a["name"].as_str().unwrap_or("cache.lock"), root)?;
            self.media_locks.insert(id, guard);
            return Ok(json!({"id":id}));
        }
        if op == "vm_media_cache_unlock" {
            let id = a["id"].as_u64().ok_or("missing media lock id")?;
            self.media_locks.remove(&id);
            return Ok(Value::Null);
        }
        if op == "vm_create" {
            let vm = Vm::from_request(root, a)?;
            self.next += 1;
            let id = self.next;
            let result = vm.handles()?;
            self.sessions.insert(id, vm);
            return Ok(json!({"id":id,"config":result["config"],"handles":result}));
        }
        let id = a["id"].as_u64().ok_or("missing VM session id")?;
        if op == "vm_close" {
            if let Some(mut vm) = self.sessions.remove(&id) {
                vm.stop()?;
            }
            return Ok(Value::Null);
        }
        let vm = self.sessions.get_mut(&id).ok_or("unknown VM session")?;
        let text = |name: &str| -> Result<&str> {
            a[name]
                .as_str()
                .ok_or_else(|| Error::new(format!("missing {name}")))
        };
        let timeout = || a["timeout"].as_f64().unwrap_or(0.1);
        Ok(match op {
            "vm_admit" => {
                vm.admit()?;
                Value::Null
            }
            "vm_override_arch_args" => {
                vm.override_arch_args(serde_json::from_value(a["args"].clone())?)?;
                Value::Null
            }
            "vm_start" => vm.start()?,
            "vm_handles" => vm.handles()?,
            "vm_wait_for_boot" => json!(vm.wait_for_boot()?),
            "vm_serial_output" | "vm_poll_serial" | "vm_serial_read_available" => {
                json!(vm.poll_serial(timeout())?)
            }
            "vm_serial_read_until" => json!(vm
                .serial
                .read_until(text("marker")?, dur(a["timeout"].as_f64().unwrap_or(60.0))?)?),
            "vm_serial_read_until_idle" => json!(vm.serial.read_until_idle(
                dur(a["idle_seconds"].as_f64().unwrap_or(5.0))?,
                dur(a["timeout"].as_f64().unwrap_or(120.0))?,
                a["min_bytes"].as_u64().unwrap_or(1024) as usize
            )?),
            "vm_serial_send" => {
                let bytes: Vec<u8> = serde_json::from_value(a["data"].clone())?;
                vm.serial.send(&bytes)?;
                Value::Null
            }
            "vm_serial_snapshot" => {
                let (s, age, dead) = vm.serial.snapshot();
                json!({"text":s,"last_data_age":age.as_secs_f64(),"dead":dead,"position":vm.serial.consumed_position(),"partial_output":vm.serial.partial_output})
            }
            "vm_serial_set_position" => {
                vm.serial.set_consumed_position(
                    a["position"].as_u64().ok_or("missing serial position")? as usize,
                )?;
                Value::Null
            }
            "vm_qmp_execute" => vm.qmp.execute(
                text("command")?,
                a.get("arguments").cloned().unwrap_or_else(|| json!({})),
            )?,
            "vm_qmp_hmp" => json!(vm.qmp.hmp(text("command")?)?),
            "vm_qmp_events" => vm.qmp.events_snapshot(),
            "vm_qmp_saw_event" => json!(vm.qmp.saw_event(text("name")?)),
            "vm_qmp_wait_event" => json!(vm.qmp.wait_event(text("name")?, dur(timeout())?)?),
            "vm_save_snapshot" => {
                vm.save_snapshot(a["name"].as_str().unwrap_or("ready"))?;
                // The boot output AS OF the snapshot: save_snapshot drained what the guest
                // printed between the boot marker and `stop` into it. Every later loadvm
                // resumes after those bytes, so a caller holding the wait_for_boot copy has
                // lost them for good (6Lc7Fl: modrun's first case, printed in that window,
                // graded "not on the media" live and PASS from the saved serial).
                json!(vm.boot_output)
            }
            "vm_restore_snapshot" => {
                vm.restore_snapshot(a["name"].as_str().unwrap_or("ready"))?;
                Value::Null
            }
            "vm_screendump" => json!(vm.screendump(Path::new(text("path")?))?),
            "vm_report_replay_break" => vm.report_replay_break()?,
            "vm_nvme_enabled" => json!(read_json(&vm.descriptor)?
                .get("argv")
                .and_then(Value::as_array)
                .is_some_and(|args| args
                    .iter()
                    .any(|a| a.as_str().is_some_and(|s| s.starts_with("nvme,"))))),
            "vm_get_hang_cpu_state" => json!(vm.hang_cpu_state),
            "vm_capture_cpu_state" => json!(vm.capture_cpu_state()?),
            "vm_save_hang_state" | "vm_hang_cpu_state" => {
                json!(vm.save_hang_state(a["phase"].as_str().unwrap_or("boot wait"))?)
            }
            "vm_read_debugcon" => json!(vm.read_debugcon()?),
            "vm_wait_exit" => json!(vm.wait_exit(a["timeout"].as_f64().unwrap_or(20.0))?),
            op if op.starts_with("vm_checkpoint_") => crate::checkpoint::dispatch_vm(vm, op, a)?,
            "vm_poll_exit" => json!(vm.poll_exit()?),
            "vm_finish_diagnostics" => vm.finish_diagnostics()?,
            "vm_stderr_tail" | "vm_stderr" => json!(vm.stderr_tail()),
            "vm_stop" => {
                vm.stop()?;
                Value::Null
            }
            "vm_detach" => vm.detach_for_debug(
                a["owner_pid"].as_u64().ok_or("missing debug owner")? as u32,
                text("run_id")?,
                a["source"].as_str().unwrap_or("smoke --attach-on-fail"),
            )?,
            _ => return Err(Error::new(format!("unknown VM operation {op}"))),
        })
    }
    pub fn shutdown_all(&mut self) -> Result<()> {
        self.port_leases.close_all();
        let mut first = None;
        for (_, mut vm) in self.sessions.drain() {
            if let Err(e) = vm.stop() {
                if first.is_none() {
                    first = Some(e);
                }
            }
        }
        match first {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

/// Where stalls leave guest RAM, one directory per worktree: Windows QEMU can write there and
/// it is not the build disk. `VIBEOS_HANG_RAM_DIR` moves it, `VIBEOS_HANG_RAM=0` turns it off.
/// A bugcheck in a payload's run leaves one only with `VIBEOS_CRASH_RAM=1` (payload.rs).
const HANG_RAM_DIR: &str = "/mnt/c/temp/vibeos-hang-ram";
const HANG_RAM_KEEP: usize = 5;
const HANG_RAM_MIN_FREE: u64 = 50 << 30;
/// Delete all but the newest `keep` images in `dir`.
fn prune_ram_images(dir: &Path, keep: usize) -> Result<()> {
    let mut images = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "elf") {
            images.push((fs::metadata(&path)?.modified()?, path));
        }
    }
    images.sort();
    for (_, path) in images.iter().rev().skip(keep) {
        fs::remove_file(path)?;
    }
    Ok(())
}
/// Only a payload's stall: boot timeouts are common under load, and each image is ~550 MB.
fn hang_wants_ram(phase: &str, setting: Option<&str>) -> bool {
    phase.starts_with("payload ") && setting != Some("0")
}
fn monitor_words(body: &str) -> Vec<u64> {
    let body = body.split_once(':').map(|(_, s)| s).unwrap_or(body);
    regex::Regex::new(r"0x([0-9a-fA-F]+)")
        .unwrap()
        .captures_iter(body)
        .filter_map(|c| u64::from_str_radix(&c[1], 16).ok())
        .collect()
}

#[cfg(test)]
mod echo_log_tests {
    use super::*;

    #[test]
    fn only_the_newest_ram_images_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..7u64 {
            let f = File::create(dir.path().join(format!("{i}.elf"))).unwrap();
            f.set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1000 - i)).unwrap();
        }
        File::create(dir.path().join("note.txt")).unwrap();
        prune_ram_images(dir.path(), 4).unwrap();
        let mut left: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["0.elf", "1.elf", "2.elf", "3.elf", "note.txt"]);
    }
    #[test]
    fn only_a_payload_stall_saves_guest_ram() {
        let stall = "payload wow64winetest: no \"[APITEST-SWEEP] \" line for 300s";
        assert!(hang_wants_ram(stall, None));
        assert!(!hang_wants_ram(stall, Some("0")));
        assert!(!hang_wants_ram("boot-wait timeout", None));
    }

    #[test]
    fn a_vm_is_given_what_it_needs_and_never_a_secret() {
        for name in ["PATH", "TMPDIR", "WSL_INTEROP", "WSLENV", "LC_ALL", "QEMU_MODULE_DIR", "VIBEOS_QEMU_RR"] {
            assert!(guest_host_needs(name), "{name}");
        }
        for name in ["CLAUDE_CODE_MESSAGING_TOKEN", "CLAUDE_PID", "VIBEOS_X_TOKEN", "VIBEOS_API_KEY", "QEMU_SECRET", "WSL_PASSWORD", "VIBEOS_token", "LC_CREDENTIALS", "PATHS"] {
            assert!(!guest_host_needs(name), "{name}");
        }
    }

    #[test]
    fn a_guestfwd_reconnects_when_its_connection_is_dropped() {
        let arg = guestfwd_chardev("gf2", "127.0.0.1", 34369);
        assert!(arg.starts_with("socket,id=gf2,host=127.0.0.1,port=34369,server=off"), "{arg}");
        assert!(arg.contains(",reconnect-ms="), "{arg}");
    }

    #[test]
    fn an_echo_server_answers_on_the_address_windows_gets() {
        let Ok(ip) = backend::own_ip() else {
            return; // a host without a default route
        };
        assert!(!ip.starts_with("127."), "{ip}");
        let dir = tempfile::tempdir().unwrap();
        let echo = [EchoServer::new(&dir.path().join("echo.log")).unwrap()];
        let _client = std::net::TcpStream::connect((ip.as_str(), echo[0].port)).unwrap();
        assert!(all_connected(&echo, Duration::from_secs(20)));
    }

    #[test]
    fn the_echo_logs_tell_a_rescue_from_a_clean_run() {
        let dir = tempfile::tempdir().unwrap();
        let put = |id: &str, text: &str| {
            fs::write(dir.path().join(format!("amd64-uefi-net_echo-{id}.log")), text).unwrap()
        };
        let conn = |at: &str, n: u32| format!("[+{at:>9}] conn {n}: accepted from 127.0.0.1:44922\n");
        put("gf0", &(conn("1.107", 1) + "[+   23.974] conn 1: received 24 bytes\n"));
        put("gf1", &conn("1.108", 1));
        put("gf2", &conn("1.107", 1));
        assert!(guestfwd_notes(dir.path()).is_empty());
        put("gf0", "");
        put("gf1", &(conn("1.108", 1) + &conn("9.500", 2)));
        put("gf2", &conn("1.640", 1));
        assert_eq!(
            guestfwd_notes(dir.path()),
            [
                "guestfwd gf0: never connected",
                "guestfwd gf1: 2 connections, reconnected",
                "guestfwd gf2: rescued by reconnect, 0.5 s after the others connected",
            ]
        );
        // 20261222-113320-tmU141: all three were late, so none was later than the others.
        put("gf0", &conn("31.625", 1));
        put("gf1", &conn("31.634", 1));
        put("gf2", &conn("31.618", 1));
        assert_eq!(
            guestfwd_notes(dir.path()),
            ["guestfwds: the first connection took 31.6 s"]
        );
    }

    #[test]
    fn the_guest_waits_until_every_guestfwd_has_connected() {
        let dir = tempfile::tempdir().unwrap();
        let echo: Vec<EchoServer> = (0..2)
            .map(|i| EchoServer::new(&dir.path().join(format!("{i}.log"))).unwrap())
            .collect();
        let _first = std::net::TcpStream::connect(("127.0.0.1", echo[0].port)).unwrap();
        assert!(!all_connected(&echo, Duration::from_millis(300)));
        let port = echo[1].port;
        let late = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            std::net::TcpStream::connect(("127.0.0.1", port)).unwrap()
        });
        assert!(all_connected(&echo, Duration::from_secs(20)));
        late.join().unwrap();
        assert!(all_connected(&[], Duration::ZERO));
    }

    #[test]
    fn the_echo_log_records_both_directions_of_a_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("echo.log");
        let server = EchoServer::new(&log).unwrap();
        let mut client = std::net::TcpStream::connect(("127.0.0.1", server.port)).unwrap();
        client.write_all(b"probe").unwrap();
        let mut reply = [0u8; 5];
        client.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"probe");
        drop(client);
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut text = String::new();
        while !text.contains("peer closed") && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
            text = fs::read_to_string(&log).unwrap();
        }
        for want in ["conn 1: accepted", "received 5 bytes", "echoed 5 bytes", "peer closed"] {
            assert!(text.contains(want), "{want:?} missing from {text:?}");
        }
    }
}
