//! The native front door: `vibeos-cli` commands that run with no Python at all.
//!
//! `vibeos-cli` routes exactly the commands in [`NATIVE`] here (`tools/test-infra cli
//! <argv>`); every other command still enters `python -m tests.qemu.cli`. A command
//! joins the list only when its whole body is native, so a run of one never imports
//! the Python CLI. The contract a caller sees stays the Python front door's: the same
//! grammar (`cli_arguments.json`), the same preamble (seed a missing host build
//! policy), and the same reserved last line, `vibeos-cli: exit=N`.
use crate::hostlock;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use vibeos_build::{
    build_policy::{self, capacity, Environment},
    Error, Result,
};

/// This door takes the maintenance activity lock (interlock protocol 1, with the worktree
/// lock) for every command outside UNLOCKED: see [`activity`]. Retention and `prune --only`
/// read this exact line from each lane's checkout (`retention::doors_take_lock`), the way
/// they read `with maintenance.activity(REPO):` in the Python `__main__.py`; a lane whose
/// native door lacks it is refused, since commands routed here would run unlocked.
pub const ACTIVITY_INTERLOCK: u32 = 1;
/// The maintenance interlock protocol this door implements, and that it holds its own
/// worktree's lock shared for every command (so `prune --only <lane>` can lock just that
/// one). Scheduled retention reads both from every lane's copy of this file
/// (`retention::native_protocol` / `worktree_locks`); they replace `maintenance.py`'s
/// `INTERLOCK_PROTOCOL` / `WORKTREE_LOCKS` when the Python door is retired. Literals, since
/// they are read as TEXT from other lanes' checkouts; a test pins them to this binary's.
pub const INTERLOCK_PROTOCOL: u32 = 1;
pub const WORKTREE_LOCKS: u32 = 1;

/// Commands whose body is fully native. The wrapper's routing `case` lists the same names.
pub const NATIVE: &[&str] = &[
    "host-status",
    "disk-status",
    "land-status",
    "ps",
    "kill",
    "farm-report",
    "health",
    "conformance",
    "check-tooling",
    "flake-report",
    "farm",
    "fex-cache",
    "fmt",
    "pin",
    // VIBEOS_<CMD>_DOOR=python sends each of these back to the Python door.
    "gate",
    "check",
    "lint",
    "reap",
    "windows-cleanup",
    "repro",
    "host-clock",
    "prune",
    "retention",
    "artifact-store",
    "winref",
    "checkpoint",
    "gdb",
    "stress",
    "install-smoke",
    "difftest",
    "sym",
    "debug",
    "build-bench",
    "host-policy",
    "rr",
    "build",
    // VIBEOS_SMOKE_DOOR=python sends both back to the Python door.
    "smoke",
    "boot",
    // `land`, `--direct` (the integrator's landing) included; VIBEOS_LAND_DOOR=python sends
    // `--direct` back to the Python door.
    "land",
];

/// Commands that run without the maintenance activity lock: `maintenance.UNLOCKED` (a test
/// holds the two equal). Everything else holds it shared, so a fleet cleanup cannot start
/// underneath a command that reads generated artifacts.
const UNLOCKED: &[&str] = &[
    "prune",
    "host-status",
    "disk-status",
    "land-status",
    "ps",
    "kill",
];

const POLICY_NAME: &str = "build-policy.json";
const EXAMPLE_NAME: &str = "build-policy.example.json";

/// Where the host broker's flock state lives. EPHEMERAL by design: flock state dies with
/// its holder, so /tmp losing it on reboot is correct (the policy is durable, elsewhere).
pub(crate) fn hostlock_dir(env: &Environment) -> PathBuf {
    env.get("VIBEOS_HOSTLOCK_DIR")
        .map_or("/tmp/vibeos-qemu-locks/host".into(), PathBuf::from)
}

/// Seed a missing host build policy from the tracked, deliberately conservative example,
/// so a fresh clone or a lost policy file builds CAPPED rather than silently uncapped. It
/// seeds the example, never the trial: an unattended box that lost its policy should come
/// back slow, not fast. Silent when it can do nothing — a missing or wrong-version example
/// or an unwritable root leaves the pre-existing no-policy behaviour.
fn heal(repo: &Path, policy_dir: &Path, hostlock_dir: &Path) {
    let target = policy_dir.join(POLICY_NAME);
    if target.exists() {
        return;
    }
    let Ok(raw) = fs::read_to_string(repo.join(EXAMPLE_NAME)) else {
        return;
    };
    let Ok(seed) = serde_json::from_str::<Value>(&raw) else {
        return;
    };
    if !seed.is_object() || seed["version"].as_u64() != Some(capacity::VERSION as u64) {
        return;
    }
    let text = seed_text(&raw, &seed);
    if replace(policy_dir, &target, &text, "tmp").is_ok() {
        mirror(&text, policy_dir, hostlock_dir);
    }
}

/// The seed as Python's `json.dumps(json.loads(raw), indent=2)` writes it: the EXAMPLE's key
/// order, not serde's sorted one, so a policy healed by either door is the same bytes.
fn seed_text(raw: &str, seed: &Value) -> String {
    let map = seed.as_object().cloned().unwrap_or_default();
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_by_key(|k| raw.find(&format!("\"{k}\"")).unwrap_or(usize::MAX));
    let body: Vec<String> = keys
        .iter()
        .map(|k| format!("  {}: {}", py_json_indent(&json!(k)), py_json_indent(&map[*k]).replace('\n', "\n  ")))
        .collect();
    format!("{{\n{}\n}}\n", body.join(",\n"))
}

/// Copy the active policy into the OLD /tmp location for lanes still on v1 tooling, which
/// read only the hostlock dir and would otherwise fall through to UNCAPPED. Old clients only
/// ever read this path, so an extra writer cannot confuse them. Delete once `host-policy`
/// reports no stale worktrees.
fn mirror(text: &str, policy_dir: &Path, hostlock_dir: &Path) {
    if policy_dir == hostlock_dir {
        return;
    }
    let _ = replace(
        hostlock_dir,
        &hostlock_dir.join(POLICY_NAME),
        text,
        "mirror",
    );
}

/// True when `argv` is a vibeos-cli front-door process, of either door: the Python one
/// (`python -m tests.qemu.cli ...`) or the native one (`vibeos-test ... cli <cmd>`).
fn is_cli_process(argv: &[&[u8]]) -> bool {
    let python = argv.iter().any(|a| *a == b"tests.qemu.cli");
    let native = argv.first().is_some_and(|a0| a0.ends_with(b"vibeos-test"))
        && argv.iter().any(|a| *a == b"cli");
    python || native
}

/// `buildpolicy.blockers`: HARD cutover blockers only, live work a capacity change would
/// race. The Python door matched front-door processes by `tests.qemu.cli` in the command
/// line, which no native-door process carries, so once smoke went native a running smoke
/// was invisible to it; both doors now match both.
fn policy_blockers() -> Vec<String> {
    const TOOLS: [&str; 8] = ["ninja", "cargo", "rustc", "clang", "clang++", "ld.lld", "cmake", "make"];
    let me = std::process::id().to_string();
    let mut reasons = Vec::new();
    for e in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.bytes().all(|b| b.is_ascii_digit()) || name == me {
            continue;
        }
        let (Ok(cmd), Ok(comm)) = (fs::read(e.path().join("cmdline")), fs::read_to_string(e.path().join("comm"))) else {
            continue;
        };
        let argv: Vec<&[u8]> = cmd.split(|b| *b == 0).collect();
        let comm = comm.trim();
        if is_cli_process(&argv) || TOOLS.contains(&comm) {
            reasons.push(format!("drain artifact process: pid={name} ({comm})"));
        }
    }
    reasons
}

/// `buildpolicy.stale_worktrees`: worktrees whose tooling predates the durable policy.
/// ADVISORY, reported so the staleness stays visible.
fn stale_worktrees(repo: &Path) -> Result<Vec<String>> {
    let out = std::process::Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(repo)
        .output()?;
    if !out.status.success() {
        return Err(Error::new(format!(
            "git worktree list exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .filter(|tree| {
            !fs::read_to_string(Path::new(tree).join("tests/qemu/cli/hostlock.py"))
                .is_ok_and(|s| s.contains("HOST_POLICY_VERSION = 2"))
        })
        .map(str::to_owned)
        .collect())
}

fn flock_fd(file: &fs::File, mode: libc::c_int) -> bool {
    use std::os::fd::AsRawFd;
    // SAFETY: flock on a descriptor we own for the duration of the call.
    unsafe { libc::flock(file.as_raw_fd(), mode) == 0 }
}

/// `buildpolicy.activate`: cut the host over to the trial capacity (or roll back), only
/// with no CPU client active or queued and no blocking process.
fn policy_activate(root: &Path, hostlock_dir: &Path, rollback: bool) -> Result<()> {
    let refuse = |m: &str| Error::new(m.to_owned());
    fs::create_dir_all(root)?;
    let lock = fs::OpenOptions::new().read(true).append(true).create(true).open(root.join("build-policy.lock"))?;
    let mut slots = Vec::new();
    let busy = "policy cutover refused: active or queued CPU clients";
    if !flock_fd(&lock, libc::LOCK_EX | libc::LOCK_NB) {
        return Err(refuse(busy));
    }
    for e in fs::read_dir(root)?.flatten() {
        if e.file_name().to_string_lossy().starts_with("cpuheavy-") {
            let held = fs::OpenOptions::new().read(true).append(true).create(true).open(e.path())?;
            if !flock_fd(&held, libc::LOCK_EX | libc::LOCK_NB) {
                return Err(refuse(busy));
            }
            slots.push(held);
        }
    }
    let reasons = policy_blockers();
    if !reasons.is_empty() {
        return Err(refuse(&format!("policy cutover refused:\n{}", reasons.join("\n"))));
    }
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    let value = build_policy::dispatch(&json!({"op": "build_policy_trial",
        "kwargs": {"rollback": rollback, "cpus": cpus}}))?;
    let mut text = py_json_indent(&value);
    text.push('\n');
    let result = replace(root, &root.join(POLICY_NAME), &text, "tmp");
    if result.is_ok() {
        mirror(&text, root, hostlock_dir);
    }
    drop(slots);
    result.map_err(Error::from)
}

/// `vibeos-cli host-policy [--pause|--resume] [--apply|--rollback]`: preview or change the
/// host build policy; always ends with the JSON status Python printed.
fn host_policy(repo: &Path, env: &Environment, policy_dir: &Path, args: &Value) -> Result<u8> {
    let root = policy_dir;
    if args["pause"] == true || args["resume"] == true {
        fs::create_dir_all(root)?;
        let control = fs::OpenOptions::new().read(true).append(true).create(true)
            .open(root.join("build-policy-control.lock"))?;
        flock_fd(&control, libc::LOCK_EX);
        let paused = root.join("build-policy.paused");
        if args["pause"] == true {
            fs::OpenOptions::new().create(true).append(true).open(&paused)?;
        } else if let Err(e) = fs::remove_file(&paused) {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(e.into());
            }
        }
    }
    if args["apply"] == true || args["rollback"] == true {
        if let Err(e) = policy_activate(root, &hostlock_dir(env), args["rollback"] == true) {
            println!("BUILD_POLICY_REFUSED: {}", e.message);
            return Ok(1);
        }
    }
    let active = build_policy::dispatch(&json!({"op": "build_policy_read", "kwargs": {"root": root}}))?;
    let trial = build_policy::dispatch(&json!({"op": "build_policy_constants", "kwargs": {}}))?["trial"].clone();
    // Python's dict order, which serde's sorted maps do not keep at the top level.
    let fields = [
        ("active", active),
        ("trial", trial),
        ("paused", json!(root.join("build-policy.paused").exists())),
        ("blockers", json!(policy_blockers())),
        ("stale_worktrees", json!(stale_worktrees(repo)?)),
    ];
    let body: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("  \"{k}\": {}", py_json_indent(v).replace('\n', "\n  ")))
        .collect();
    println!("{{\n{}\n}}", body.join(",\n"));
    Ok(0)
}

fn replace(dir: &Path, target: &Path, text: &str, suffix: &str) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!("{POLICY_NAME}.{}.{suffix}", std::process::id()));
    fs::write(&temp, text)?;
    fs::rename(&temp, target)
}

/// Python's `int()` on an environment knob: surrounding whitespace and a sign are fine.
fn env_int(env: &Environment, key: &str, default: i64) -> Result<i64> {
    env.get(key).map_or(Ok(default), |raw| {
        raw.trim()
            .parse::<i64>()
            .map_err(|_| Error::new(format!("{key} must be an integer, got {raw:?}")))
    })
}

/// The `bootcpu` pool's default size: cpu/3, floored at the historical 4 and ceilinged at
/// 12 (24 vCPU → 8, which fits two concurrent full gates). Online CPUs, as `os.cpu_count()`.
fn derived_boot_leases() -> i64 {
    let cpus = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) }.max(0) as i64;
    (cpus / 3).clamp(4, 12)
}

/// Whether the broker is on (`VIBEOS_HOST_BROKER=0` turns it off). Off is refused while a
/// host build policy is active or paused: the policy is enforced BY the broker.
fn broker_enabled(env: &Environment, policy_dir: &Path) -> Result<bool> {
    let on = !matches!(
        env.get("VIBEOS_HOST_BROKER")
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("0" | "false" | "no" | "")
    );
    if !on
        && (build_policy::read(policy_dir)?.is_some()
            || policy_dir.join("build-policy.paused").exists())
    {
        return Err(Error::new(
            "active host build policy requires the CPU broker",
        ));
    }
    Ok(on)
}

/// Python's `str()` of a JSON scalar, for the rows the job table prints verbatim.
pub(crate) fn py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// The host-jobs broker's half of `host-status`.
pub fn render_jobs(state: &Value) -> String {
    if !py_truthy(&state["cpu_slots"]) {
        return "host jobs: not provisioned in this worktree (run build)".into();
    }
    let empty = Vec::new();
    let rows = state["jobs"].as_array().unwrap_or(&empty);
    let count = |s: &str| rows.iter().filter(|r| r["state"] == s).count();
    let (active, granted) = (count("active"), count("granted"));
    // A `--cpus N` job holds N slots; one without the field holds one.
    let width = |r: &Value| r["cpu_weight"].as_u64().unwrap_or(1).max(1);
    let held: u64 = rows
        .iter()
        .filter(|r| r["state"] == "active" || r["state"] == "granted")
        .map(width)
        .sum();
    let gib = |k: &str| state[k].as_f64().unwrap_or(0.0) / 1_048_576.0;
    let mut lines = vec![format!(
        "host jobs: {}/{} CPU slots held by {active} running + {granted} granted jobs, \
         {} waiting; link cap {}; landing (integration) priority, half the slots reserved \
         while a gate is present, every class ages in after 120s",
        held,
        py_str(&state["cpu_slots"]),
        rows.len() - active - granted,
        py_str(&state["link_slots"]),
    )];
    if state["legacy_adjusted_cpu_slots"] != state["cpu_slots"] {
        lines.push(format!(
            "  old-lane reservations leave {} job slots",
            py_str(&state["legacy_adjusted_cpu_slots"])
        ));
    }
    if state.get("memory_budget_kib").is_some() {
        lines.push(format!(
            "  memory: {:.1}/{:.1} GiB reserved; {:.1} GiB available, {:.1} GiB headroom",
            gib("memory_reserved_kib"),
            gib("memory_budget_kib"),
            gib("memory_available_kib"),
            gib("memory_headroom_kib"),
        ));
        lines.push(format!(
            "  job observations: {}",
            py_str(&state["metrics_path"])
        ));
    }
    for slot in state["foreign_slots"].as_array().unwrap_or(&empty) {
        let who: Vec<String> = slot["holders"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .map(|h| format!("pid {} ({})", py_str(&h["pid"]), py_str(&h["comm"])))
            .collect();
        let who = if who.is_empty() {
            "an unreadable process".to_string()
        } else {
            who.join(", ")
        };
        lines.push(format!(
            "  LEAKED slot {} held by {who}, no ticket",
            py_str(&slot["slot"])
        ));
    }
    for row in rows.iter().take(12) {
        let place = if py_truthy(&row["repo"]) {
            &row["repo"]
        } else {
            &row["cwd"]
        };
        let cpus = match width(row) {
            1 => String::new(),
            n => format!(" cpus={n}"),
        };
        // The head the whole queue is draining for (host-jobs marks it), and a learned profile
        // discounted because a different build of the tool wrote it: the two facts that
        // explain a long stall without reading ticket files.
        let gib_of = |k: &str| row[k].as_f64().map(|v| v / 1_048_576.0);
        let mut why = String::new();
        if row["oversize_head"] == true {
            why.push_str(&format!(
                " OVERSIZE-HEAD {:.1}G, the fleet drains for it (profile {})",
                gib_of("memory_kib").unwrap_or(0.0),
                py_str(&row["profile"]),
            ));
        }
        if let Some(old) = gib_of("stale_profile_kib") {
            why.push_str(&format!(" stale-tool profile {old:.1}G discounted"));
        }
        lines.push(format!(
            "  {} {}{cpus} pid={} owner={} {} {}{why}",
            py_str(&row["state"]),
            py_str(&row["kind"]),
            py_str(&row["pid"]),
            py_str(&row["owner_pid"]),
            py_str(&row["job_class"]),
            py_str(place),
        ));
    }
    if rows.len() > 12 {
        lines.push(format!(
            "  +{} jobs; --json lists all owners and commands",
            rows.len() - 12
        ));
    }
    lines.join("\n")
}

/// `vibeos-cli host-status`: who holds the CPU lease and build-dir locks, fleet-wide, plus
/// the host-jobs broker's queue. `--json` feeds wait-for-quiet poll guards.
fn host_status(repo: &Path, env: &Environment, policy_dir: &Path, args: &Value) -> Result<u8> {
    let dir = hostlock_dir(env);
    let enabled = broker_enabled(env, policy_dir)?;
    let policy = build_policy::read(policy_dir)?.unwrap_or(Value::Null);
    let cpu_leases = env_int(env, "VIBEOS_HOST_CPU_LEASES", 4)?.max(1);
    let boot_leases = boot_leases(env)?;
    let mut st = hostlock::status(&hostlock::StatusFacts {
        dir: &dir,
        enabled,
        policy: &policy,
        cpu_leases,
        boot_leases,
        now: hostlock::Now::read(),
    });
    st["jobs"] = build_policy::host_jobs_status_at(repo, env, policy_dir)?;
    let mut out = std::io::stdout().lock();
    if args["json"] == true {
        writeln!(out, "{}", serde_json::to_string_pretty(&st)?)?;
    } else {
        let total = st["boot_leases_total"].as_i64().unwrap_or(0);
        let reserve = hostlock::land_boot_reserve(
            total,
            env.get("VIBEOS_LAND_BOOT_RESERVE").map(String::as_str),
        )?;
        writeln!(out, "{}", hostlock::render_status(&st, reserve))?;
        writeln!(out, "{}", render_jobs(&st["jobs"]))?;
    }
    Ok(0)
}

/// Python's `tempfile.gettempdir()`: the first of TMPDIR, TEMP, TMP, /tmp, /var/tmp,
/// /usr/tmp that is a writable directory, else the working directory.
pub(crate) fn temp_dir(env: &Environment) -> PathBuf {
    let named = ["TMPDIR", "TEMP", "TMP"]
        .iter()
        .filter_map(|k| env.get(*k).map(PathBuf::from));
    let fixed = ["/tmp", "/var/tmp", "/usr/tmp"].iter().map(PathBuf::from);
    named
        .chain(fixed)
        .find(|d| {
            d.is_dir()
                && std::ffi::CString::new(d.as_os_str().as_encoded_bytes())
                    .is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0)
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| ".".into()))
}

/// The mount point that shows all of the disk `path` lies on: /home and /tmp can be parts of one.
fn whole_disk(mountinfo: &str, dev: &str, path: &Path) -> Option<PathBuf> {
    let mounts = || {
        mountinfo.lines().filter_map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            (f.get(2) == Some(&dev) && f.len() > 4).then(|| (f[3], Path::new(f[4])))
        })
    };
    let part = || mounts().filter(|(_, at)| path.starts_with(at)).max_by_key(|(_, at)| at.as_os_str().len());
    mounts().find(|(root, _)| *root == "/").or_else(part).map(|(_, at)| at.to_owned())
}

/// `disk-status --map`: every worktree, cache and store with what it holds and what only it holds.
/// Reads the block map of every file on the disk, so it takes minutes, at the lowest priority.
fn disk_map(repo: &Path, env: &Environment, hours: f64) -> Result<u8> {
    use crate::disk_map::{report, table, Parts, Place};
    use std::os::unix::fs::MetadataExt;
    let dev = repo.metadata()?.dev();
    let dev = format!("{}:{}", libc::major(dev), libc::minor(dev));
    let root = whole_disk(&fs::read_to_string("/proc/self/mountinfo")?, &dev, repo)
        .ok_or("no mount point found for this worktree's disk")?;
    let home = PathBuf::from(env.get("HOME").cloned().unwrap_or_default());
    let cache = build_policy::cache_make(repo, env)?;
    let mut places = crate::cli_prune::known_places(repo, env)?;
    let mut add = |name: &str, at: PathBuf, levels| places.push(Place { name: name.into(), at, parts: Parts::Folders(levels) });
    add("ccache", cache.ccache_dir, 0);
    add("sccache", cache.sccache_dir, 0);
    add("lint facts", build_policy::lint_facts_dir(repo, env)?, 1);
    add("~/vibeos-rust-staging", home.join("vibeos-rust-staging"), 1);
    add("~/.cache", home.join(".cache"), 2);
    add("~, the rest", home, 2);
    add("/tmp", temp_dir(env), 1);
    // SAFETY: getuid only reads.
    add("session folders", temp_dir(env).join(format!("claude-{}/s", unsafe { libc::getuid() })), 1);
    // SAFETY: lowers this process's own priority, for the processor and for the disk.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
        libc::syscall(libc::SYS_ioprio_set, 1, 0, 2 << 13 | 7);
    }
    println!("[disk-map] reading the block maps of every file under {}; this takes minutes", root.display());
    let since = chrono::Local::now() - chrono::Duration::seconds((hours * 3600.) as i64);
    let r = report(&root, &places, since.timestamp(), 8)?;
    println!("{}", table(&r, &since.format("%Y-%m-%d %H:%M").to_string()));
    let out = PathBuf::from(env.get("VIBEOS_ARTIFACT_ROOT").map_or("/tmp/vibeos-cli", String::as_str)).join("disk-map.json");
    fs::write(&out, serde_json::to_string_pretty(&r)?)?;
    println!("[disk-map] all of it: {}", out.display());
    Ok(0)
}

/// `vibeos-cli disk-status`: headroom per backing volume, live reservations, and with
/// `--sizes` this lane's outputs and the shared caches. A refusal prints the same
/// `DISK_ADMISSION_FAIL:` line the conductor classifies as infrastructure, never code.
fn disk_status(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    use vibeos_build::diskspace;
    if args["map"] == true {
        return disk_map(repo, env, args["since_hours"].as_f64().unwrap_or(24.));
    }
    let report = || -> Result<Value> {
        let hostlock = hostlock_dir(env);
        let backing_file = Path::new(diskspace::BACKING_FILE);
        let paths = diskspace::volume_paths(repo, env, &temp_dir(env), backing_file)?;
        let footprints = if args["sizes"] == true {
            let cache = build_policy::cache_make(repo, env)?;
            let mut f = vec![
                cache.ccache_dir,
                cache.sccache_dir,
                build_policy::lint_facts_dir(repo, env)?,
                repo.join("sdk/lib/rust/target"),
            ];
            f.extend(["i386", "amd64", "arm64"].map(|a| repo.join(format!("build-{a}"))));
            Some(f)
        } else {
            None
        };
        diskspace::status(
            &hostlock.join("disk"),
            &hostlock,
            &diskspace::filesystems(&paths)?,
            &diskspace::backing_mounts(backing_file, env)?,
            backing_file,
            footprints.as_deref(),
        )
    };
    match report() {
        Ok(st) => {
            println!("{}", serde_json::to_string_pretty(&st)?);
            Ok(0)
        }
        Err(e) => {
            println!("DISK_ADMISSION_FAIL: {}", e.message);
            Ok(2)
        }
    }
}

/// The shared branch the integrator merges a batch into before gating it.
const INTEGRATION_BRANCH: &str = "integration";
/// A network blip, not an answer from the remote: one unresolved github.com in a fetch
/// killed a landing twice in one night (2026-10-15).
const TRANSIENT_NETWORK: &str = "Could not resolve hostname|Temporary failure in name resolution|\
Connection (timed out|reset|refused|closed)|Network is unreachable|Could not resolve host|\
Operation timed out|early EOF|unexpected disconnect";
const NETWORK_RETRY_DELAYS: [u64; 4] = [5, 15, 30, 60];

struct Git {
    ok: bool,
    stdout: String,
}

/// `git <args>` in `repo`, bounded at 600s. A fetch that fails on a TRANSIENT network
/// error is retried after each of NETWORK_RETRY_DELAYS; anything the remote actually said
/// comes back at once.
fn git(repo: &Path, args: &[&str]) -> Result<Git> {
    let transient = regex::Regex::new(TRANSIENT_NETWORK).map_err(|e| Error::new(e.to_string()))?;
    let mut delays = NETWORK_RETRY_DELAYS.iter();
    loop {
        let out = vibeos_build::artifact_executor::supervised_output(
            std::process::Command::new("git")
                .args(args)
                .current_dir(repo),
            Some(std::time::Duration::from_secs(600)),
        )?;
        let ok = out.code == 0;
        if ok || args.first() != Some(&"fetch") || !transient.is_match(&out.stderr) {
            return Ok(Git {
                ok,
                stdout: out.stdout.trim().to_owned(),
            });
        }
        match delays.next() {
            Some(d) => std::thread::sleep(std::time::Duration::from_secs(*d)),
            None => {
                return Ok(Git {
                    ok,
                    stdout: out.stdout.trim().to_owned(),
                })
            }
        }
    }
}

/// The integrator's current batch, name and commit: the `integration-<n>` with the highest
/// number. Before batches had numbers the branch was called `integration`.
fn integration_batch(repo: &Path) -> Result<Option<(String, String)>> {
    let refs = git(repo, &["for-each-ref", "--format=%(refname:short) %(objectname)", "refs/heads/integration*"])?;
    Ok(newest_batch(&refs.stdout))
}
fn newest_batch(refs: &str) -> Option<(String, String)> {
    refs.lines()
        .filter_map(|l| {
            let (name, sha) = l.split_once(' ')?;
            let n = match name.strip_prefix(INTEGRATION_BRANCH)? {
                "" => 0,
                rest => rest.strip_prefix('-')?.parse::<u32>().ok()?,
            };
            Some((n, name.to_owned(), sha.to_owned()))
        })
        .max()
        .map(|(_, name, sha)| (name, sha))
}

/// `land-status --tip <sha>`: where did THIS commit get to? Answers about one commit,
/// never "did this lane land anything recently": a lane that sent a newer sha has landed
/// something without landing the one it is asking about.
/// The grouping `land` names a change by: a top-level file or dir as itself, anything
/// deeper by its first two components (`tools/vibeos-lint`, `docs/engineering`).
fn land_top(path: &str) -> String {
    if path.matches('/').count() < 2 {
        path.split('/').next().unwrap_or(path).to_owned()
    } else {
        path.split('/').take(2).collect::<Vec<_>>().join("/")
    }
}

/// Rows a lane's diff ADDS to `tools/lint-baseline/*.txt`, as (rule, row), from a
/// `git diff` with `-U0`. An added baseline row declares a finding acceptable. The
/// integrator has to rule on each one, so the request must name them with a reason
/// rather than leave them for the integrator to find in the diff.
fn land_baseline_additions(diff: &str) -> Vec<(String, String)> {
    let mut file = String::new();
    let mut out = Vec::new();
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("+++ b/") {
            file = path
                .strip_prefix("tools/lint-baseline/")
                .and_then(|f| f.strip_suffix(".txt"))
                .unwrap_or("")
                .to_owned();
        } else if line.starts_with("+++ ") {
            file.clear();
        } else if let Some(row) = line.strip_prefix('+') {
            if !file.is_empty() && !row.trim().is_empty() {
                out.push((file.clone(), row.to_owned()));
            }
        }
    }
    out
}

/// The two ends of the diff that landing HEAD makes to origin/master: master and the merge of
/// both. `origin/master...HEAD` compares with ONE merge base, and a branch that merged another
/// lane has several, so it named what others had landed since as this lane's, baseline rows
/// included (trim-old-lints, 2026-12-23). A branch that conflicts has no merge to compare, so
/// it falls back to that.
fn land_range(repo: &Path) -> Result<Vec<String>> {
    let merged = git(repo, &["merge-tree", "--write-tree", "origin/master", "HEAD"])?;
    Ok(match merged.stdout.lines().next() {
        Some(tree) if merged.ok => vec!["origin/master".into(), tree.into()],
        _ => vec!["origin/master...HEAD".into()],
    })
}

/// `vibeos-cli land` without `--direct`: print the merge request for this lane's tip and
/// refuse (exit 2). A lane that lands itself is the second pusher the integrator exists to
/// remove, so the lane gets the message to send, filled in from git (a sha typed by hand
/// before the commit printed it is how a request names the wrong tree).
fn land(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    if args["direct"] == true {
        // The integrator's landing, routed here since batch 278 (refusal parity in
        // tools/vibeos-test/parity/land_direct.sh); VIBEOS_LAND_DOOR=python is the fallback.
        return crate::cli_land::land_direct(repo, env, args);
    }
    let refuse = |why: String| -> Result<u8> {
        println!("LAND_REFUSED: {why}");
        Ok(2)
    };
    let branch = git(repo, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if !branch.ok {
        return refuse("git rev-parse --abbrev-ref HEAD failed".into());
    }
    if branch.stdout == "HEAD" {
        return refuse("detached HEAD — check out the lane branch you want to land".into());
    }
    let dirty = git(repo, &["status", "--porcelain", "--untracked-files=no"])?;
    if !dirty.ok {
        return refuse("git status --porcelain --untracked-files=no failed".into());
    }
    if !dirty.stdout.is_empty() {
        return refuse(format!(
            "{} uncommitted change(s) — commit (or `git stash push -m ...`) first; the gate \
             stamp must hash the exact content being pushed, so a dirty tree can never mint one",
            dirty.stdout.lines().count()
        ));
    }
    let head = git(repo, &["rev-parse", "HEAD"])?;
    if !head.ok {
        return refuse("git rev-parse HEAD failed".into());
    }
    let head = head.stdout;
    git(repo, &["fetch", "origin"])?;
    if git(
        repo,
        &["merge-base", "--is-ancestor", &head, "origin/master"],
    )?
    .ok
    {
        println!(
            "  nothing to land: {} is already on origin/master.",
            &head[..head.len().min(12)]
        );
        return Ok(0);
    }
    let runs = std::env::var("VIBEOS_ARTIFACT_ROOT").unwrap_or_else(|_| "/tmp/vibeos-cli".into());
    let lint_note = match crate::land_lints::lane(repo, Path::new(&runs), &|args| {
        let out = git(repo, args)?;
        if out.ok { Ok(out.stdout) } else { Err(Error::new(format!("git {} failed", args.join(" ")))) }
    })? {
        Ok(note) => note,
        Err(why) => return refuse(why),
    };
    let subjects = git(repo, &["log", "--format=%s", "origin/master..HEAD"])?.stdout;
    let subjects: Vec<&str> = subjects.lines().collect();
    let range = land_range(repo)?;
    let diff = |options: &[&str], paths: &[&str]| -> Result<String> {
        let ends = range.iter().map(String::as_str);
        let args: Vec<&str> = ["diff"].into_iter().chain(options.iter().copied()).chain(ends)
            .chain(["--"]).chain(paths.iter().copied()).collect();
        Ok(git(repo, &args)?.stdout)
    };
    let paths = diff(&["--name-only"], &[])?;
    let tops: std::collections::BTreeSet<String> = paths.lines().map(land_top).collect();
    let tops: Vec<&String> = tops.iter().collect();
    let mut what = subjects
        .first()
        .map_or("(no commits ahead of origin/master)".to_owned(), |s| {
            (*s).to_owned()
        });
    if subjects.len() > 1 {
        what += &format!(" (+{} more commit(s))", subjects.len() - 1);
    }
    let mut touches = tops
        .iter()
        .take(6)
        .map(|s| s.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    if tops.len() > 6 {
        touches += ", ...";
    }
    if touches.is_empty() {
        touches = "nothing".into();
    }
    let baseline_diff = diff(&["-U0"], &["tools/lint-baseline/"])?;
    let added = land_baseline_additions(&baseline_diff);
    let mut baseline_note = String::new();
    if !added.is_empty() {
        baseline_note = format!(
            "\n\nIt ADDS {} lint-baseline row(s). Append to the message why each finding is\n\
             acceptable (what changed, and why it is benign); the integrator rules on each:\n",
            added.len()
        );
        for (rule, row) in &added {
            baseline_note += &format!("    [{rule}] {row}\n");
        }
    }
    let lane_note = crate::land_lanes::note(
        repo,
        Path::new(&runs),
        &paths.lines().collect::<Vec<_>>(),
        &|args| {
            let out = git(repo, args)?;
            if out.ok { Ok(out.stdout) } else { Err(Error::new(format!("git {} failed", args.join(" ")))) }
        },
    )
    // A reminder: what stops it must not stop the request.
    .unwrap_or_else(|e| format!("\n\nCOULD NOT CHECK which lanes cover these files: {e}\n"));
    let unsafe_note = crate::land_lints::unrecorded(repo, Path::new(&runs), &head, &paths.lines().collect::<Vec<_>>());
    println!(
        "Lanes do not land themselves: the integration session merges, gates and pushes\n\
         (docs/engineering/active-lanes/integration.md). Send it this, via SendMessage to\n\
         the integrator in ListAgents:\n\n    merge {} @ {head} — {what}; touches {touches}\n\n\
         Then keep working. `./vibeos-cli land-status --tip <sha>` says when it is on master.{lint_note}{lane_note}{unsafe_note}{baseline_note}",
        branch.stdout
    );
    Ok(2)
}

fn explain_tip(repo: &Path, tip: &str) -> Result<u8> {
    let resolved = git(
        repo,
        &["rev-parse", "--verify", &format!("{tip}^{{commit}}")],
    )?;
    if !resolved.ok {
        println!("  UNKNOWN COMMIT: {tip} does not resolve in this worktree.");
        return Ok(2);
    }
    let tip = resolved.stdout;
    let short = &tip[..tip.len().min(12)];
    git(repo, &["fetch", "origin"])?;
    if git(
        repo,
        &["merge-base", "--is-ancestor", &tip, "origin/master"],
    )?
    .ok
    {
        println!("  LANDED: {short} is an ancestor of origin/master. The work is on mainline.");
        return Ok(0);
    }
    if let Some((branch, batch)) = integration_batch(repo)? {
        if git(repo, &["merge-base", "--is-ancestor", &tip, &batch])?.ok {
            println!(
                "  IN BATCH: {short} is merged into the integrator's `{branch}` @ \
                 {}, which is not on origin/master yet: gating, or about to.",
                &batch[..12.min(batch.len())]
            );
            return Ok(0);
        }
    }
    match crate::land_queue::read(repo) {
        Ok(Some(q)) => {
            if let Some((rc, line)) = crate::land_queue::explain(repo, &q, &tip) {
                println!("{line}");
                return Ok(rc);
            }
        }
        Ok(None) => {}
        Err(e) => println!("  (the accepted queue is unreadable: {e})"),
    }
    println!(
        "  NOT LANDED: {short} is not on origin/master, not in the integrator's current \
         batch, and not in its accepted queue. If you sent it, the integrator has not \
         accepted it yet (or bounced it: read its reply); if you did not, `./vibeos-cli \
         land` prints the message to send."
    );
    Ok(1)
}

/// Metadata of the current land-lock holder, `{}` when the lock is free.
pub(crate) fn land_holder(hostlock: &Path) -> Value {
    let lock = hostlock.join("land");
    if !(lock.is_file() && hostlock::is_held(&lock)) {
        return json!({});
    }
    fs::read_to_string(&lock)
        .ok()
        .map(|t| if t.is_empty() { "{}".into() } else { t })
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .unwrap_or_else(|| json!({}))
}

/// The `bootcpu` pool size: VIBEOS_BOOT_CPU_LEASES, else derived from the CPU count.
pub(crate) fn boot_leases(env: &Environment) -> Result<i64> {
    Ok(env_int(env, "VIBEOS_BOOT_CPU_LEASES", derived_boot_leases())?.max(1))
}

/// `vibeos-cli land-status`: who holds the land lock, who waits on it, and the
/// integrator's current batch. With `--tip <sha>`, answers about one commit instead.
fn land_status(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    if let Some(src) = args["set_queue"].as_str() {
        // The integrator's whole accepted queue, replaced atomically (land_queue.rs).
        let text = if src == "-" {
            let mut t = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut t)?;
            t
        } else {
            fs::read_to_string(src).map_err(|e| Error::new(format!("{src}: {e}")))?
        };
        return match crate::land_queue::set(repo, &text) {
            Ok(msg) => {
                println!("{msg}");
                Ok(0)
            }
            Err(e) => {
                eprintln!("land-status --set-queue: {e}");
                Ok(2)
            }
        };
    }
    if let Some(tip) = args["tip"].as_str() {
        return explain_tip(repo, tip);
    }
    let queue = crate::land_queue::read(repo).unwrap_or(None);
    let dir = hostlock_dir(env);
    let holder = land_holder(&dir);
    let waiters = hostlock::queue_status(&dir, "land", hostlock::Now::read());
    let batch = integration_batch(repo)?;
    if args["json"] == true {
        let report = json!({
            "lander": holder,
            "lock_queue": waiters,
            INTEGRATION_BRANCH: batch.map(|b| b.1),
            "accepted_queue": queue,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(0);
    }
    let field = |v: &Value, k: &str, missing: &str| match v.get(k) {
        Some(x) => py_str(x),
        None => missing.to_owned(),
    };
    if py_truthy(&holder) {
        println!(
            "LANDING: pid={} {} in {}",
            field(&holder, "pid", "None"),
            field(&holder, "kind", "?"),
            field(&holder, "cwd", "?")
        );
    } else {
        println!("LANDING: none (the land lock is free)");
    }
    for (i, w) in waiters.iter().enumerate() {
        println!(
            "  waiting #{}: pid={} {}",
            i + 1,
            field(w, "pid", "None"),
            field(w, "kind", "?")
        );
    }
    if let Some((branch, b)) = batch {
        println!(
            "  {branch}: {} (the integrator's current batch)",
            &b[..12.min(b.len())]
        );
    }
    for line in queue.iter().flat_map(crate::land_queue::listing) {
        println!("{line}");
    }
    Ok(0)
}

/// Whether `pid` is a process that is still RUNNING. A zombie is not: `kill(pid, 0)`
/// succeeds on one, and `qemu/ps` used exactly that, so an exited QEMU was listed live
/// with a growing AGE and an exited owner read as present (killvm's predicate had the
/// zombie check; the listing never got it). EPERM means it exists under another uid.
fn pid_running(pid: i64) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    let zombie = fs::read_to_string(format!("/proc/{pid}/status")).is_ok_and(|s| {
        s.lines()
            .find_map(|l| l.strip_prefix("State:"))
            .is_some_and(|st| st.split_whitespace().next() == Some("Z"))
    });
    if zombie {
        return false;
    }
    let sent = unsafe { libc::kill(pid, 0) } == 0;
    sent || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Seconds `pid` has been alive (`ps -o etimes`), from its start tick and the uptime.
fn proc_age_s(pid: i64) -> Option<i64> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // Field 22 (starttime), counted after the parenthesised comm, which may hold spaces.
    let start: f64 = stat
        .rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()?;
    let uptime: f64 = fs::read_to_string("/proc/uptime")
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
    (hz > 0.0).then(|| (uptime - start / hz) as i64)
}

fn human(s: i64) -> String {
    let (neg, s) = if s < 0 { ("-", -s) } else { ("", s) };
    if s >= 3600 {
        format!("{neg}{}h{:02}m", s / 3600, (s % 3600) / 60)
    } else if s >= 60 {
        format!("{neg}{}m{:02}s", s / 60, s % 60)
    } else {
        format!("{neg}{s}s")
    }
}

fn qemu_lock_dir(env: &Environment) -> PathBuf {
    env.get("VIBEOS_QEMU_LOCK_DIR")
        .map_or("/tmp/vibeos-qemu-locks".into(), PathBuf::from)
}

/// Slot files whose flock is held: the authoritative concurrency count.
fn slots_in_use(lock_dir: &Path) -> usize {
    use std::os::unix::{fs::OpenOptionsExt, io::AsRawFd};
    let Ok(rd) = fs::read_dir(lock_dir.join("slots")) else {
        return 0;
    };
    rd.filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with("slot-"))
        .filter(|e| {
            fs::OpenOptions::new()
                .append(true)
                .create(true)
                .mode(0o644)
                .open(e.path())
                .is_ok_and(|f| unsafe {
                    libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) != 0
                })
        })
        .count()
}

fn lock_manifests(lock_dir: &Path) -> Vec<std::result::Result<Value, ()>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(lock_dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| {
            fs::read_to_string(p)
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .filter(Value::is_object)
                .ok_or(())
        })
        .collect()
}

/// Running VMs from the lockfiles both launchers drop, across every worktree; a lockfile
/// whose QEMU is gone is counted as stale (the reaper purges it), never listed.
fn gather_vms(lock_dir: &Path) -> (Vec<Value>, usize) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let (mut vms, mut stale) = (Vec::new(), 0);
    for info in lock_manifests(lock_dir) {
        let Ok(info) = info else {
            stale += 1;
            continue;
        };
        let qpid = info["qemu_pid"].as_i64().unwrap_or(0);
        let is_qemu =
            fs::read_to_string(format!("/proc/{qpid}/comm")).is_ok_and(|c| c.contains("qemu"));
        if qpid == 0 || !pid_running(qpid) || !is_qemu {
            stale += 1;
            continue;
        }
        let lpid = info["launcher_pid"].as_i64().unwrap_or(0);
        let mut source = info["source"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("smoke");
        if source == "qemu/start.sh" {
            source = "start";
        }
        let watch = match info["live_log"].as_str().filter(|s| !s.is_empty()) {
            Some(w) => w.to_owned(),
            None if source == "smoke" => format!(
                "qemu/{}_smoke_live.log",
                info["arch"].as_str().unwrap_or("?")
            ),
            None => match info["run_id"].as_str().filter(|s| !s.is_empty()) {
                Some(id) => format!("tail.sh {id}"),
                None => "-".into(),
            },
        };
        let deadline = &info["deadline"];
        let ttl = deadline
            .as_f64()
            .filter(|d| *d != 0.0)
            .map(|d| d as i64 - now);
        vms.push(json!({
            "qemu_pid": qpid,
            "launcher_pid": info["launcher_pid"],
            "owner_alive": lpid != 0 && pid_running(lpid),
            "arch": info["arch"].as_str().filter(|s| !s.is_empty()).unwrap_or("?"),
            "source": source,
            "run_id": info["run_id"],
            "deadline": deadline,
            "ttl_s": ttl,
            "slot": info["slot"],
            "age_s": proc_age_s(qpid),
            "watch": watch,
        }));
    }
    (vms, stale)
}

/// The windows-host `-name <uid>` tag from a recorded argv (list or string), if any.
fn win_uid_of(info: &Value) -> String {
    let tokens: Vec<String> = match &info["cmd"] {
        Value::String(s) => s.split_whitespace().map(str::to_owned).collect(),
        Value::Array(a) => a.iter().map(py_str).collect(),
        _ => Vec::new(),
    };
    for (i, tok) in tokens.iter().enumerate() {
        if tok == "-name" && i + 1 < tokens.len() {
            return tokens[i + 1].clone();
        }
        if let Some(uid) = tok.strip_prefix("-name=").filter(|u| !u.is_empty()) {
            return uid.to_owned();
        }
    }
    String::new()
}

/// Windows-side QEMUs no lockfile accounts for, whose launcher is gone: they exist because
/// a stop() dropped the lock without confirming the kill, and burn a core each. Only the
/// harness's own `vibeos-<launcher pid>-<port>` tag qualifies, and only when that launcher
/// is dead and no lock with a live owner names the uid (a kept --attach-on-fail VM is
/// re-locked under its debugging session). `(orphans, error)`: when PowerShell cannot
/// answer, say so instead of reporting none.
fn untracked_windows(lock_dir: &Path) -> (Vec<Value>, String) {
    let on_path = std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("powershell.exe").is_file()));
    if !on_path {
        return (Vec::new(), String::new());
    }
    let procs = match crate::backend::windows_qemus() {
        Ok(Value::Array(p)) => p,
        Ok(_) => Vec::new(),
        Err(e) => {
            let first: String = e
                .message
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(120)
                .collect();
            return (Vec::new(), format!("could not list Windows QEMUs: {first}"));
        }
    };
    let owned: std::collections::BTreeSet<String> = lock_manifests(lock_dir)
        .into_iter()
        .flatten()
        .filter(|i| i["qemu_pid"].is_i64() && i["launcher_pid"].as_i64().is_some_and(pid_running))
        .map(|i| win_uid_of(&i))
        .collect();
    let tag = fancy_regex::Regex::new(r"(?:^|\s)-name\s+(vibeos-(\d+)-\d+)(?=\s|$)")
        .expect("static regex");
    let mut out = Vec::new();
    for p in procs {
        let cmd = py_str(&p["cmd"]);
        let Ok(Some(m)) = tag.captures(&cmd) else {
            continue;
        };
        let uid = m[1].to_owned();
        let launcher: i64 = m[2].parse().unwrap_or(0);
        if owned.contains(&uid) || pid_running(launcher) {
            continue;
        }
        let image = py_str(&p["name"]);
        let arch = image
            .strip_prefix("qemu-system-")
            .unwrap_or(&image)
            .strip_suffix(".exe")
            .unwrap_or(image.strip_prefix("qemu-system-").unwrap_or(&image));
        out.push(json!({
            "qemu_pid": null,
            "win_pid": p["pid"],
            "launcher_pid": launcher,
            "owner_alive": false,
            "arch": if arch.is_empty() { "?" } else { arch },
            "created": p["created"],
            "cmd": ["-name", uid],
            "untracked": true,
        }));
    }
    (out, String::new())
}

/// `vibeos-cli ps`: every tracked QEMU across all worktrees, the slot count, and the
/// Windows-side QEMUs no lockfile accounts for.
fn ps(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let lock_dir = qemu_lock_dir(env);
    let (mut vms, stale) = gather_vms(&lock_dir);
    for v in &mut vms {
        v["worktree"] = match vm_owner(v, repo) {
            VmOwner::Ours => json!("(this one)"),
            VmOwner::Foreign(name) => json!(name),
            VmOwner::Gone => json!("-"),
        };
    }
    let used = slots_in_use(&lock_dir);
    let total = env_int(env, "VIBEOS_QEMU_MAX_CONCURRENT", 16)?;
    let (orphans, err) = untracked_windows(&lock_dir);
    if args["json"] == true {
        let mut report = json!({
            "running": vms.len(),
            "stale_locks": stale,
            "slots": {"used": used, "total": total},
            "vms": vms,
            "untracked_windows": orphans,
        });
        if !err.is_empty() {
            report["untracked_windows_error"] = json!(err);
        }
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(0);
    }
    if vms.is_empty() {
        println!("no QEMUs running");
    } else {
        println!(
            "{:<7} {:<6} {:<7} {:<12} {:<8} {:<9} {:<5} {:<26} WATCH",
            "ARCH", "SRC", "QPID", "OWNER", "AGE", "TTL", "SLOT", "WORKTREE"
        );
        for v in &vms {
            let owner = format!(
                "{}{}",
                py_str(&v["launcher_pid"]),
                if v["owner_alive"] == true { "" } else { "!" }
            );
            let age = v["age_s"].as_i64().map_or("?".into(), human);
            let ttl = match v["ttl_s"].as_i64() {
                Some(t) if t < 0 => "OVERDUE".into(),
                Some(t) => human(t),
                None => "-".into(),
            };
            let slot = if v["slot"].is_null() {
                "-".into()
            } else {
                py_str(&v["slot"])
            };
            println!(
                "{:<7} {:<6} {:<7} {owner:<12} {age:<8} {ttl:<9} {slot:<5} {:<26} {}",
                py_str(&v["arch"]),
                py_str(&v["source"]),
                py_str(&v["qemu_pid"]),
                py_str(&v["worktree"]),
                py_str(&v["watch"])
            );
        }
    }
    let mut line = format!("slots: {used}/{total} in use");
    if stale > 0 {
        line += &format!("   ({stale} stale lock(s) — run reap.sh)");
    }
    println!("{line}");
    if !err.is_empty() {
        println!("untracked Windows QEMUs: UNKNOWN ({err})");
    } else if !orphans.is_empty() {
        println!(
            "untracked Windows QEMUs (no lockfile, launcher gone): {}",
            orphans.len()
        );
        for o in &orphans {
            println!(
                "  win_pid={:<7} {:<8} since {}  {}",
                py_str(&o["win_pid"]),
                py_str(&o["arch"]),
                py_str(&o["created"]),
                win_uid_of(o)
            );
        }
        println!("  stop them: vibeos-cli kill --stale");
    }
    Ok(0)
}

/// Every ancestor of this process, up to init. Killing one of these is the
/// self-immolation the never-broad-kill rule exists to prevent.
fn own_ancestors() -> std::collections::BTreeSet<i64> {
    let mut out = std::collections::BTreeSet::new();
    let mut cur = std::process::id() as i64;
    while cur > 1 && out.len() < 64 && out.insert(cur) {
        cur = fs::read_to_string(format!("/proc/{cur}/stat"))
            .ok()
            .and_then(|s| {
                s.rsplit_once(')')?
                    .1
                    .split_whitespace()
                    .nth(1)?
                    .parse()
                    .ok()
            })
            .unwrap_or(0);
    }
    out
}

/// Whose VM a lock describes, told from its launcher's working directory.
#[derive(Debug, PartialEq)]
enum VmOwner {
    /// Launched from this worktree.
    Ours,
    /// Another worktree is running it (its name, or "?" when the directory cannot be placed).
    Foreign(String),
    /// The launcher is gone, so nobody is using it.
    Gone,
}

/// Payload boots of different lanes look the same in `ps`, and one lane twice stopped
/// another's by pid (20261221-193535-PVqOUp, 20261222-002644-2LZ1fb). A launcher whose
/// directory is unreadable or outside any worktree counts as foreign: it is alive.
fn vm_owner(v: &Value, repo: &Path) -> VmOwner {
    use std::os::unix::fs::MetadataExt;
    let Some(pid) = v["launcher_pid"].as_i64().filter(|p| *p > 0 && pid_running(*p)) else {
        return VmOwner::Gone;
    };
    let cwd = PathBuf::from(format!("/proc/{pid}/cwd"));
    // By inode too: inside canon-run every worktree's directory is named /tmp/vibeos.
    let id = |p: &Path| fs::metadata(p).map(|m| (m.dev(), m.ino())).ok();
    let named = fs::read_link(&cwd).unwrap_or_default();
    let root = named.ancestors().find(|d| d.join(".git").exists());
    let here = fs::canonicalize(repo).unwrap_or_else(|_| repo.to_owned());
    if (id(&cwd).is_some() && id(&cwd) == id(repo)) || root == Some(here.as_path()) {
        return VmOwner::Ours;
    }
    let name = root.filter(|r| *r != Path::new("/tmp/vibeos")).and_then(Path::file_name);
    VmOwner::Foreign(name.map_or("?".into(), |n| n.to_string_lossy().into_owned()))
}

/// Live QEMU manifests: every lock with an integer qemu pid, marked alive/owner_alive.
fn running_vms(lock_dir: &Path) -> Vec<Value> {
    lock_manifests(lock_dir)
        .into_iter()
        .flatten()
        .filter(|i| i["qemu_pid"].is_i64())
        .map(|mut i| {
            i["alive"] = json!(pid_running(i["qemu_pid"].as_i64().unwrap_or(0)));
            let owner = i["launcher_pid"].as_i64().is_some_and(pid_running);
            i["owner_alive"] = json!(owner);
            i
        })
        .collect()
}

/// Resolve the selector to a concrete VM list, by pid or by STATE, never by pattern.
fn select_vms(vms: &[Value], args: &Value) -> (Vec<Value>, String) {
    let pick = |f: &dyn Fn(&Value) -> bool| vms.iter().filter(|v| f(v)).cloned().collect();
    let mut pids: Vec<i64> = args["pids"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_default();
    if !pids.is_empty() {
        pids.sort();
        pids.dedup();
        let shown = pids
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        return (
            pick(&|v| v["qemu_pid"].as_i64().is_some_and(|p| pids.contains(&p))),
            format!("pid(s) [{shown}]"),
        );
    }
    if args["stale"] == true {
        return (
            pick(&|v| v["owner_alive"] != true),
            "orphans (owner process gone)".into(),
        );
    }
    if args["overdue"] == true {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        return (
            pick(&|v| v["deadline"].as_f64().is_some_and(|d| d != 0.0 && now > d)),
            "past deadline".into(),
        );
    }
    if let Some(a) = args["arch"].as_str() {
        return (
            pick(&|v| py_str(&v["arch"]).starts_with(a)),
            format!("arch {a}"),
        );
    }
    if args["all"] == true {
        return (vms.to_vec(), "ALL running QEMUs".into());
    }
    (Vec::new(), String::new())
}

/// The process is gone from the table, or a zombie awaiting its parent's reap.
enum Gone {
    No,
    Exited,
    Zombie,
}

fn gone(pid: i32) -> Gone {
    if unsafe { libc::kill(pid, 0) } != 0
        && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
    {
        return Gone::Exited;
    }
    if !pid_running(pid as i64) {
        return Gone::Zombie;
    }
    Gone::No
}

/// Poll ~5s for `pid` to leave; `None` while it is still there.
fn await_exit(pid: i32) -> Option<Gone> {
    for _ in 0..25 {
        std::thread::sleep(std::time::Duration::from_millis(200));
        match gone(pid) {
            Gone::No => {}
            g => return Some(g),
        }
    }
    None
}

/// Stop one VM the precise way for its backend; a one-line outcome.
fn kill_one(info: &Value, dry_run: bool) -> String {
    let qpid = info["qemu_pid"].as_i64().unwrap_or(0) as i32;
    let uid = win_uid_of(info);
    let what = format!(
        "qemu_pid={} arch={}",
        py_str(&info["qemu_pid"]),
        info.get("arch").map_or("?".into(), py_str)
    );
    if dry_run {
        let how = if uid.is_empty() {
            " via SIGTERM".into()
        } else {
            format!(" via uid {uid}")
        };
        return format!("would kill {what}{how}");
    }
    if !uid.is_empty() {
        // windows-host: the uid tag is the only precise handle (the Linux-side pid is the
        // interop shim, not qemu.exe). The reaper keeps a VM's lock when this says FAILED or
        // STILL ALIVE, so it must never say "killed" without having looked.
        return match crate::backend::kill_by_uid(&uid) {
            Ok(Some(0)) => format!("killed {what} (uid {uid})"),
            Ok(Some(left)) => {
                format!("STILL ALIVE {what}: {left} process(es) with uid {uid} after Stop-Process")
            }
            _ => format!("FAILED {what}: PowerShell could not confirm uid {uid} is gone"),
        };
    }
    // Local, not inherited from the selection path: kill(0, sig) signals our own process
    // GROUP and kill(-1, sig) everything we may signal. Only a real pid is ever signalled.
    if qpid <= 0 {
        return format!("FAILED {what}: no Linux pid to signal");
    }
    let signal = |sig| {
        if unsafe { libc::kill(qpid, sig) } == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    };
    // SIGTERM is a REQUEST, and a QEMU can decline it: one under -icount with a wedged
    // replay survived two kills 29 minutes apart, each reported as success. So confirm,
    // and escalate to SIGKILL if it declines.
    match signal(libc::SIGTERM) {
        Err(e) if e.raw_os_error() == Some(libc::ESRCH) => return format!("already gone {what}"),
        Err(e) => return format!("FAILED {what}: {e}"),
        Ok(()) => {}
    }
    match await_exit(qpid) {
        Some(Gone::Zombie) => {
            return format!("SIGTERM {what} (exited; awaiting reap by its parent)")
        }
        Some(_) => return format!("SIGTERM {what}"),
        None => {}
    }
    match signal(libc::SIGKILL) {
        Err(e) if e.raw_os_error() == Some(libc::ESRCH) => return format!("SIGTERM {what}"),
        Err(e) => return format!("SIGTERM ignored, SIGKILL FAILED {what}: {e}"),
        Ok(()) => {}
    }
    match await_exit(qpid) {
        Some(Gone::Zombie) => {
            format!("SIGKILL {what} (declined SIGTERM; awaiting reap by its parent)")
        }
        Some(_) => format!("SIGKILL {what} (declined SIGTERM)"),
        None if !pid_running(qpid as i64) => {
            format!("SIGKILL {what} (exited; awaiting reap by its parent)")
        }
        None => format!("STILL ALIVE after SIGTERM+SIGKILL {what} — unkillable (D state?)"),
    }
}

/// `vibeos-cli kill`: stop a QEMU SAFELY. Two invariants are enforced here, not asked for:
/// selection is never by pattern (pid, arch or a state only), and a target that is one of
/// OUR OWN ancestors is refused — killing the tree you run inside is the real failure.
fn kill(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    use crate::cli_run::{Run, Stage};
    let arch = args["arch"]
        .as_str()
        .filter(|a| !a.is_empty())
        .unwrap_or("vms");
    let mut run = Run::new("kill", arch)?;
    if args["build"] == true {
        let mixed = ["stale", "overdue", "all"].iter().any(|k| args[*k] == true)
            || args["pids"].as_array().is_some_and(|p| !p.is_empty());
        if mixed {
            run.add(Stage::new("select", "fail", "--build takes only --arch and --dry-run; nothing was stopped"));
            return run.finalize(repo);
        }
        let only = args["arch"].as_str().filter(|a| !a.is_empty());
        let got = crate::kill_build::run(repo, only, args["dry_run"] == true, &own_ancestors());
        got.lines.iter().for_each(|l| println!("{l}"));
        let detail = got.failed.clone().or_else(|| got.lines.first().cloned()).unwrap_or_default();
        run.add(Stage::new("kill-build", if got.failed.is_some() { "fail" } else { "ok" }, detail).salient(got.lines));
        return run.finalize(repo);
    }
    let lock_dir = qemu_lock_dir(env);
    let mut vms: Vec<Value> = running_vms(&lock_dir)
        .into_iter()
        .filter(|v| v["alive"] == true)
        .collect();
    let pids: Vec<String> = args["pids"]
        .as_array()
        .map(|a| a.iter().map(py_str).collect())
        .unwrap_or_default();
    if args["stale"] == true {
        // The lock registry cannot see a qemu.exe whose lock was dropped without a confirmed
        // kill, so --stale also asks Windows. Not being able to ask is a failure: "no
        // orphans" would be a claim about processes nobody looked at.
        let (orphans, err) = untracked_windows(&lock_dir);
        vms.extend(orphans);
        if !err.is_empty() {
            run.add(Stage::new("windows", "fail", err));
        }
    }
    if vms.is_empty() {
        // "No QEMUs running" answers a sweep, and is WRONG for "kill these pids".
        if !pids.is_empty() {
            run.add(
                Stage::new(
                    "select",
                    "fail",
                    format!(
                        "no tracked QEMUs at all; pid(s) {} were NOT killed",
                        pids.join(", ")
                    ),
                )
                .salient(vec![
                    "a QEMU started outside qemu/start.sh or tests/qemu/vm.py has no lockfile \
                     and is invisible here"
                        .into(),
                    "confirm it is yours, then stop it by pid directly".into(),
                ]),
            );
        } else {
            run.add(Stage::new("select", "ok", "no QEMUs running"));
        }
        return run.finalize(repo);
    }
    let (mut chosen, how) = select_vms(&vms, args);
    if how.is_empty() {
        run.add(
            Stage::new(
                "select",
                "fail",
                "no selector — pass pids, --arch, --stale, --overdue, or --all",
            )
            .salient(vec![
                "refusing to guess which VM you meant; `vibeos-cli ps` lists them".into(),
            ]),
        );
        return run.finalize(repo);
    }
    if chosen.is_empty() {
        // A SWEEP matching nothing is success; explicit PIDS matching nothing is not — an
        // untracked QEMU reported OK twice, 29 minutes apart, while it held 94% of a core.
        if !pids.is_empty() {
            run.add(
                Stage::new(
                    "select",
                    "fail",
                    format!("no tracked VM for pid(s) {}", pids.join(", ")),
                )
                .salient(vec![
                    "these pids are not in the QEMU lockfile registry, so nothing was \
                     signalled — they were NOT killed"
                        .into(),
                    "a QEMU started outside qemu/start.sh or tests/qemu/vm.py is not \
                     tracked; stop it by pid yourself after confirming it is yours"
                        .into(),
                    "`vibeos-cli ps` lists exactly what this command can see".into(),
                ]),
            );
        } else {
            run.add(Stage::new("select", "ok", format!("nothing matched {how}")));
        }
        return run.finalize(repo);
    }
    // THE guard: never kill a process we are running inside.
    let mine = own_ancestors();
    let ours = |v: &Value| {
        [&v["qemu_pid"], &v["launcher_pid"]]
            .iter()
            .any(|p| p.as_i64().is_some_and(|p| mine.contains(&p)))
    };
    let suicidal: Vec<&Value> = chosen.iter().filter(|v| ours(v)).collect();
    if !suicidal.is_empty() {
        run.classification = "SELF_KILL_REFUSED".into();
        let lines = suicidal
            .iter()
            .map(|v| {
                format!(
                    "qemu_pid={} launcher_pid={} is in this process's ancestry; killing it \
                     would take out this agent",
                    py_str(&v["qemu_pid"]),
                    py_str(&v["launcher_pid"])
                )
            })
            .collect();
        run.add(
            Stage::new(
                "guard",
                "fail",
                format!(
                    "{} target(s) are OUR OWN ancestors — refusing",
                    suicidal.len()
                ),
            )
            .salient(lines),
        );
        return run.finalize(repo);
    }
    // --stale and --overdue select by state and --all says what it does; a pid or an arch may
    // be another lane's by mistake.
    if args["foreign"] != true && (!pids.is_empty() || args["arch"].is_string()) {
        let foreign = |v: &Value| match vm_owner(v, repo) {
            VmOwner::Foreign(w) => Some(format!(
                "qemu_pid={} belongs to worktree {w} (watch: {})",
                py_str(&v["qemu_pid"]),
                v["live_log"].as_str().unwrap_or("-")
            )),
            _ => None,
        };
        let lines: Vec<String> = chosen.iter().filter_map(foreign).collect();
        if !lines.is_empty() && !pids.is_empty() {
            run.classification = "FOREIGN_VM_REFUSED".into();
            run.add(
                Stage::new(
                    "guard",
                    "fail",
                    format!(
                        "{} target(s) belong to another worktree; nothing was stopped \
                         (--foreign stops them anyway, once their lane agrees)",
                        lines.len()
                    ),
                )
                .salient(lines),
            );
            return run.finalize(repo);
        }
        if !lines.is_empty() {
            chosen.retain(|v| foreign(v).is_none());
            run.add(
                Stage::new("guard", "ok", format!("left {} VM(s) of other worktrees running", lines.len()))
                    .salient(lines),
            );
        }
    }
    let dry = args["dry_run"] == true;
    let outcomes: Vec<String> = chosen.iter().map(|v| kill_one(v, dry)).collect();
    for line in &outcomes {
        println!("{line}");
    }
    let bad = |o: &String| {
        o.starts_with("FAILED") || o.starts_with("STILL ALIVE") || o.contains("SIGKILL FAILED")
    };
    let mut salient: Vec<String> = outcomes.iter().filter(|o| bad(o)).cloned().collect();
    let unconfirmed = !salient.is_empty();
    salient.extend(outcomes.iter().filter(|o| !bad(o)).cloned());
    salient.truncate(5);
    run.add(
        Stage::new(
            "kill",
            if unconfirmed { "fail" } else { "ok" },
            format!(
                "{} {} VM(s) — {how}",
                if dry { "would stop" } else { "stopped" },
                chosen.len()
            ),
        )
        .salient(salient),
    );
    run.extra["killed"] = json!(chosen
        .iter()
        .map(|v| v["qemu_pid"].clone())
        .collect::<Vec<_>>());
    run.finalize(repo)
}

/// Take one flock; `busy` is the refusal when someone else still holds it after a second. Not
/// after one try: a process its last holder was starting has a copy of it until its exec.
pub(crate) fn flock_nb(path: &Path, mode: libc::c_int, busy: &str) -> Result<fs::File> {
    use std::os::unix::io::AsRawFd;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let f = fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)?;
    let end = std::time::Instant::now() + std::time::Duration::from_secs(1);
    while unsafe { libc::flock(f.as_raw_fd(), mode | libc::LOCK_NB) } != 0 {
        if std::time::Instant::now() >= end {
            return Err(Error::classified("maintenance", busy));
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    Ok(f)
}

/// This worktree's activity lock, named for the tree and keyed by its resolved path.
pub(crate) fn worktree_lock(hostlock: &Path, repo: &Path) -> PathBuf {
    use sha2::Digest;
    let resolved = repo.canonicalize().unwrap_or_else(|_| repo.to_owned());
    let key = format!(
        "{:x}",
        sha2::Sha256::digest(resolved.to_string_lossy().as_bytes())
    );
    let name = resolved
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into());
    hostlock
        .join("worktrees")
        .join(format!("{name}-{}.lock", &key[..12]))
}

/// `maintenance.activity(REPO)` for an ordinary command: the host maintenance lock and this
/// worktree's lock, both SHARED, held for the life of the command (interlock protocol 1 with
/// WORKTREE_LOCKS). Cleanup takes them exclusively, and then this refuses at once.
fn activity(hostlock: &Path, repo: &Path) -> Result<Vec<fs::File>> {
    Ok(vec![
        flock_nb(
            &hostlock.join("maintenance.lock"),
            libc::LOCK_SH,
            "fleet activity/cleanup in progress; retry after it completes",
        )?,
        flock_nb(
            &worktree_lock(hostlock, repo),
            libc::LOCK_SH,
            &format!(
                "cleanup of {} in progress; retry after it completes",
                repo.file_name()
                    .map_or(String::new(), |n| n.to_string_lossy().into())
            ),
        )?,
    ])
}

/// `vibeos-cli farm-report`: cluster the flake-farm corpus into failure families (the
/// native farm controller, hosted natively).
fn farm_report(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let farm =
        PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm");
    crate::cli_controller::run_controller(
        repo,
        "farm_report",
        args,
        env,
        "farm-report",
        "all",
        json!({"farm_dir": farm, "corpus": farm.join("corpus.jsonl"), "env": env}),
    )
}

/// `vibeos-cli farm`: the flake-farm soak on the native controller host.
fn farm(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let farm =
        PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm");
    crate::cli_controller::run_controller(
        repo,
        "farm_run",
        args,
        env,
        "farm",
        "all",
        json!({"farm_dir": farm, "corpus": farm.join("corpus.jsonl"), "env": env}),
    )
}

/// Removes the disk images of an install run that passed, unless it is pinned or was asked to
/// keep them: what that freed, and what could not be removed.
fn drop_install_images(run: &Path, passed: bool, keep: bool) -> Option<(u64, Vec<String>)> {
    (passed && !keep && !run.join(".pin").exists())
        .then(|| vibeos_build::run_retention::remove_install_images(run))
}

/// `vibeos-cli install-smoke` (`tests/qemu/cli/installsmoke.py`): install from the bootcd
/// onto a blank disk, then boot the disk, by driving tests/qemu/test_install.py (two VMs
/// over one disk image). Setup itself runs in no other gate. Under TCG the install runs
/// 10-60 minutes, so it is its own verb, not a gate stage.
fn install_smoke(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    use crate::cli_run::{Run, Stage};
    // Two stages of up to an hour each (test_install.py's budgets) plus the ISO build.
    const TIMEOUT: u64 = 2 * 3600 + 900;
    let arch = crate::smoke_run::vm_arch(args["arch"].as_str().unwrap_or(""))?;
    if matches!(arch.as_str(), "amd64-bios" | "amd64-uefi") {
        crate::store_gc::before_install(repo, &crate::cli_gate::store_of(env, args));
    }
    let mut run = Run::new("install-smoke", &arch)?;
    if !matches!(arch.as_str(), "amd64-bios" | "amd64-uefi") {
        run.add(Stage::new(
            "install",
            "fail",
            "amd64-bios or amd64-uefi (arm64 has no IDE bus for the disks)",
        ));
        return run.finalize(repo);
    }
    // The target disk and input path (daily-driver plan D1): test_install.py reads them
    // from the environment, so the pytest run and a by-hand rerun see the same knobs.
    let target = args["target"].as_str().unwrap_or("ide");
    let input = args["input"].as_str().unwrap_or("ps2");
    let decoy = args["decoy"].as_str().unwrap_or("none");
    let memory = args["memory"].as_str().unwrap_or("1G");
    let smp = args["smp"].as_i64().unwrap_or(0);
    if (target == "usb" || target == "sata") && arch != "amd64-bios" {
        // OVMF boots a USB disk too, but only the SeaBIOS path is what D1 rehearses; say so
        // rather than run an untried layout under a passing-looking name. ("sata" swaps the
        // i440fx for a q35, whose AHCI routes INTx as the board's PCH does.)
        run.add(Stage::new(
            "install",
            "fail",
            &format!("--target {target} is wired for amd64-bios only (the daily-driver layout)"),
        ));
        return run.finalize(repo);
    }
    if decoy == target {
        run.add(Stage::new(
            "install",
            "fail",
            "--decoy cannot share --target's bus",
        ));
        return run.finalize(repo);
    }
    let mut child_env = env.clone();
    child_env.insert("VIBEOS_INSTALL_TARGET".into(), target.into());
    child_env.insert("VIBEOS_INSTALL_INPUT".into(), input.into());
    child_env.insert("VIBEOS_INSTALL_MEMORY".into(), memory.into());
    child_env.insert("VIBEOS_INSTALL_DECOY".into(), decoy.into());
    if smp > 0 {
        child_env.insert("VIBEOS_QEMU_SMP".into(), smp.to_string());
    }
    if target != "ide" || input != "ps2" || decoy != "none" {
        let mut stage = Stage::new(
            "layout",
            "ok",
            format!("target={target} input={input} decoy={decoy} memory={memory} smp={smp}"),
        );
        stage.exit = 0;
        run.add(stage);
    }
    // VIBEOS_INSTALL_PAGES=1: setup's questions on disks that already hold something, instead
    let pages = env.get("VIBEOS_INSTALL_PAGES").is_some_and(|v| v == "1");
    let test = if pages {
        "tests/qemu/test_setup_answers.py"
    } else {
        "tests/qemu/test_install.py"
    };
    let argv = json!([
        crate::cli_controller::python(repo, env),
        "-m",
        "pytest",
        test,
        "--arch",
        arch,
        // The page tests don't build on each other: one failure doesn't hide the next.
        if pages { "--maxfail=99" } else { "-x" },
        "-s",
        "-p",
        "no:cacheprovider",
        "--skip-clean-build",
        format!("--basetemp={}", run.dir.join("pytest").display())
    ]);
    let cp = run.command(
        repo,
        &json!({"argv": argv, "cwd": repo, "stage": "install", "timeout": TIMEOUT,
                "env": child_env}),
    )?;
    let rc = cp["returncode"].as_i64().unwrap_or(1);
    let ok = rc == 0;
    // The assertion lines and the live-serial pointers: what says where it stopped.
    let keep: Vec<String> = cp["stdout"]
        .as_str()
        .unwrap_or("")
        .lines()
        .filter(|l| l.starts_with("E  ") || l.contains("live serial"))
        .map(|l| l.trim().to_owned())
        .collect();
    // Every reader of the disks is in that pytest run. A failed run's are evidence, and so is
    // what else a passed one wrote (its serial logs, setup's pages).
    run.extra["keep_disk"] = json!(args["keep_disk"] == true);
    if let Some((freed, failures)) = drop_install_images(&run.dir, ok, args["keep_disk"] == true) {
        use vibeos_build::run_retention::IMAGES_REMOVED;
        if freed > 0 {
            run.extra["install_images"] = json!(IMAGES_REMOVED);
            println!("install-smoke: {IMAGES_REMOVED} ({:.1} GB)", freed as f64 / 1e9);
        }
        if !failures.is_empty() {
            run.add(Stage::new("disk-images", "warn", format!("not removed: {}", failures.join("; "))));
        }
    }
    let mut stage = Stage::new(
        "install",
        if ok { "ok" } else { "fail" },
        if ok && pages {
            "setup's questions answered, disks compared"
        } else if ok {
            "installed, rebooted, desktop reached"
        } else {
            "install or first boot failed"
        },
    )
    .salient(keep[keep.len().saturating_sub(8)..].to_vec());
    stage.exit = rc;
    run.add(stage);
    run.finalize(repo)
}

/// `vibeos-cli pi4` / `pi5` (`tests/qemu/cli/pi4.py`, `pi5.py`): every subcommand is a native
/// `bench_` operation, routed here as the Python door's sessions route it.
fn pi(repo: &Path, env: &Environment, args: &Value, board: &str) -> Result<u8> {
    use crate::cli_controller::{request_options, routed, run_controller, Bindings};
    let sub = args[format!("{board}_cmd")].as_str().unwrap_or("");
    let mut bindings = Bindings { repo, run: None };
    let mut call = |op: String, kwargs: Value| {
        routed(repo, &json!({"op": op, "kwargs": kwargs}), &mut bindings)
    };
    // The int a Python command returns is its exit status; None is 0.
    let code = |v: &Value| v.as_i64().unwrap_or(0).clamp(0, 255) as u8;
    // A refusal the Python door caught: its message on stderr, and an exit status by kind.
    let refused = |e: &Error, kind: &str, status: u8, otherwise: u8| {
        eprintln!("{}", e.message);
        if e.kind.as_deref() == Some(kind) {
            status
        } else {
            otherwise
        }
    };
    match sub {
        "status" | "lease" => {
            let mut options = request_options(repo, args, env, None)?;
            options["board"] = json!(board);
            Ok(code(&call(format!("bench_{sub}"), options)?))
        }
        "doctor" | "boot" => run_controller(
            repo,
            &format!("bench_{sub}"),
            args,
            env,
            &format!("{board}-{sub}"),
            "arm64",
            json!({"board": board}),
        ),
        "stage" if args["freeldr_ini"] == true => {
            match call("bench_stage_pi5_ini".into(), json!({"env": env})) {
                Ok(text) => {
                    print!("{}", text.as_str().unwrap_or(""));
                    Ok(0)
                }
                Err(e) => {
                    eprintln!("{}", e.message);
                    Ok(2)
                }
            }
        }
        "stage" => {
            let kwargs = json!({"env": env, "cfg": crate::cli_controller::arch_build("arm64")?,
                                "no_reboot": args["no_reboot"] == true,
                                "allow_stale": args["allow_stale"] == true});
            match call(format!("bench_stage_{board}"), kwargs) {
                Ok(Value::Null) => Ok(0),
                Ok(result) => {
                    println!("{}", py_json_indent(&result));
                    Ok(0)
                }
                Err(e) => Ok(refused(&e, "LEASE_REFUSED", 75, 1)),
            }
        }
        "services" | "serial" => {
            let service = args["service"].as_str().unwrap_or("").replace('-', "_");
            let (op, kwargs) = if sub == "services" {
                (
                    format!("bench_service_{service}"),
                    json!({"env": env, "pid": args["pid"], "started": args["started"]}),
                )
            } else {
                (
                    format!("bench_service_serial_{service}"),
                    json!({"env": env, "board": board}),
                )
            };
            match call(op, kwargs) {
                Ok(v) => Ok(code(&v)),
                Err(e) => Ok(refused(&e, "BENCH_BUSY", 75, 1)),
            }
        }
        other => Err(Error::new(format!("unknown {board} subcommand {other:?}"))),
    }
}

/// Python's `json.dumps(value, indent=2)`: serde's pretty layout, with non-ASCII escaped
/// as `ensure_ascii` does.
pub(crate) fn py_json_indent(value: &Value) -> String {
    let mut out = String::new();
    for c in serde_json::to_string_pretty(value).unwrap_or_default().chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for u in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{u:04x}"));
            }
        }
    }
    out
}

/// `vibeos-cli smoke` and `boot`: the native smoke controller, hosted here with its VMs in
/// this process. The run dir is named for the boot arch when it is `amd64-bios`, else the
/// base arch, as smoke.py's Run is.
fn smoke(repo: &Path, env: &Environment, args: &Value, op: &str, command: &str) -> Result<u8> {
    let given = args["arch"].as_str().unwrap_or("");
    let boot = crate::smoke_run::vm_arch(given)?;
    let arch = if boot == "amd64-bios" {
        boot
    } else {
        crate::smoke_run::base_arch(given)
    };
    crate::cli_controller::run_controller(repo, op, args, env, command, &arch, json!({}))
}

/// `vibeos-cli conformance`: the kmtest sweep, on the native controller host. The arch is
/// the base arch (`amd64-bios` -> `amd64`), as the run dir and ledger name it.
fn conformance(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let farm =
        PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm");
    let arch = args["arch"]
        .as_str()
        .unwrap_or("")
        .split('-')
        .next()
        .unwrap_or("");
    crate::cli_controller::run_controller(
        repo,
        "conformance_run",
        args,
        env,
        "conformance",
        arch,
        json!({"suite": "kmtest", "farm_dir": farm, "ledger": farm.join("conformance.jsonl"),
               "baseline_dir": repo.join("tools/conformance-baseline"), "rounds": [],
               "env": env}),
    )
}

/// Python's `{x:g}` for the day counts `health` prints: no trailing `.0`.
/// `vibeos-cli flake-report`: the fleet's failures clustered by signature and graded.
fn flake_report(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    use crate::flake_report as fr;
    let days = fr::days_arg(&args["days"]);
    let farm =
        PathBuf::from(env.get("HOME").cloned().unwrap_or_default()).join("vibeos-flake-farm");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let samples = fr::collect(
        &build_policy::fleet_root(repo, env)?.join("vibeos-ledger.jsonl"),
        &farm.join("fails/auto"),
        &farm.join("conformance.jsonl"),
        now - days * 86400.0,
    );
    let rows = fr::grade(&samples);
    print!(
        "{}",
        fr::render(
            &samples,
            &rows,
            days,
            args["arch"].as_str(),
            args["source"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("all"),
            args["min"].as_i64().unwrap_or(2),
            args["json"] == true,
        )
    );
    Ok(0)
}

/// (passes, runs, rate) — an empty window reads as healthy, as in Python.
fn pass_rate(rows: &[&Value]) -> (usize, usize, f64) {
    let ok = rows
        .iter()
        .filter(|r| matches!(r["verdict"].as_str(), Some("OK" | "WARN")))
        .count();
    let n = rows.len();
    (ok, n, if n > 0 { ok as f64 / n as f64 } else { 1.0 })
}

/// `vibeos-cli health`: trailing per-arch smoke pass rates from the durable outcome ledger.
/// A gate is a point sample of a stochastic system; an arch at 20% still rolls a green gate
/// one time in five, so the RATE over a window is the truth, not the last gate.
fn health(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    const RECENT_N: usize = 10;
    const ALERT_RATE: f64 = 0.8;
    let days = args["days"].as_f64().filter(|d| *d != 0.0).unwrap_or(7.0);
    let ledger = build_policy::fleet_root(repo, env)?.join("vibeos-ledger.jsonl");
    let cutoff = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
        - days * 86400.0;
    let rows: Vec<Value> = fs::read(&ledger)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok()) // torn/foreign lines skipped
        .filter(|r| r["ts"].as_f64().unwrap_or(0.0) >= cutoff)
        .collect();
    if args["json"] == true {
        println!("{}", serde_json::to_string(&rows)?);
        return Ok(0);
    }
    if rows.is_empty() {
        println!(
            "health: no ledger rows in the last {}d ({})",
            crate::flake_report::py_g(days),
            ledger.display()
        );
        return Ok(0);
    }
    let of = |cmd: &str| -> Vec<&Value> { rows.iter().filter(|r| r["cmd"] == cmd).collect() };
    let (smokes, builds, gates) = (of("smoke"), of("build"), of("gate"));
    println!(
        "health (trailing {}d, {} runs across all worktrees)",
        crate::flake_report::py_g(days),
        rows.len()
    );
    let arch_of = |r: &Value| r.get("arch").map_or("?".into(), py_str);
    let arches: std::collections::BTreeSet<String> = smokes.iter().map(|r| arch_of(r)).collect();
    let mut alerts = Vec::new();
    for arch in arches {
        let mut arows: Vec<&Value> = smokes
            .iter()
            .copied()
            .filter(|r| arch_of(r) == arch)
            .collect();
        arows.sort_by(|a, b| {
            let ts = |r: &Value| r["ts"].as_f64().unwrap_or(0.0);
            ts(a).total_cmp(&ts(b))
        });
        let (ok, n, rate) = pass_rate(&arows);
        let (rok, rn, rrate) = pass_rate(&arows[arows.len().saturating_sub(RECENT_N)..]);
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for r in arows
            .iter()
            .filter(|r| !matches!(r["verdict"].as_str(), Some("OK" | "WARN")))
        {
            let c = r["classification"]
                .as_str()
                .filter(|c| !c.is_empty())
                .unwrap_or("FAIL");
            *counts.entry(c.into()).or_default() += 1;
        }
        // Most frequent; a tie goes to the alphabetically first (Python's set order made
        // the tie-break vary run to run).
        let top = counts
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
            .map_or(String::new(), |(k, _)| k.clone());
        let mut flag = "";
        if rn >= 3 && rrate < ALERT_RATE {
            flag = "  ⚠ UNHEALTHY";
            alerts.push(format!(
                "{arch}: last-{rn} smoke rate {rok}/{rn} ({:.0}%) — dominant failure: {}",
                rrate * 100.0,
                if top.is_empty() { "n/a" } else { &top }
            ));
        }
        let extra = if top.is_empty() {
            String::new()
        } else {
            format!("  dominant-fail={top}")
        };
        println!(
            "  smoke {arch:<14} {ok:>3}/{n:<3} ({:3.0}%)  last-{}: {rok}/{rn} ({:3.0}%){extra}{flag}",
            rate * 100.0,
            rn.min(RECENT_N),
            rrate * 100.0
        );
    }
    if !builds.is_empty() {
        let (ok, n, rate) = pass_rate(&builds);
        println!(
            "  build (all arches)  {ok:>3}/{n:<3} ({:3.0}%)",
            rate * 100.0
        );
    }
    if !gates.is_empty() {
        let (ok, n, rate) = pass_rate(&gates);
        println!(
            "  gate  (full)        {ok:>3}/{n:<3} ({:3.0}%)",
            rate * 100.0
        );
    }
    if !alerts.is_empty() {
        println!("alerts:");
        for a in &alerts {
            println!("  ⚠ {a}");
        }
        println!(
            "  (an arch can still roll a green gate at these rates — treat the RATE as the \
             truth, not the last gate)"
        );
    }
    Ok(0)
}

/// Kinds that claim their disk budget inside the command, once it actually runs
/// (`diskspace.DEFERRED`): a build the CPU broker never admits is never billed.
const DISK_DEFERRED: [&str; 1] = ["build"];

/// `/etc/vibeos/disk-backing-mounts`: host volumes backing our filesystem that `df /`
/// cannot see (diskspace.rs `backing_mounts`).
const DISK_BACKING_FILE: &str = "/etc/vibeos/disk-backing-mounts";

/// The disk admission `cmd` needs before it runs: None, a fail-fast check, or a held lease.
pub(crate) fn disk_admission(
    repo: &Path,
    env: &Environment,
    cmd: &str,
) -> Result<Option<vibeos_build::diskspace::Lease>> {
    use vibeos_build::diskspace;
    let deferred = DISK_DEFERRED.contains(&cmd);
    if !deferred && !diskspace::REQUESTS.iter().any(|(k, _)| *k == cmd) {
        return Ok(None);
    }
    let classify = |e: Error| match e.kind {
        Some(_) => e,
        None => e.with_kind("admission"),
    };
    let root = hostlock_dir(env).join("disk");
    let paths = diskspace::volume_paths(repo, env, &temp_dir(env), Path::new(DISK_BACKING_FILE))
        .map_err(classify)?;
    if deferred {
        let volumes = diskspace::filesystems(&paths).map_err(classify)?;
        diskspace::refuse_if_hopeless(&root, cmd, &volumes).map_err(classify)?;
        return Ok(None);
    }
    let wait = match env.get("VIBEOS_DISK_WAIT_SECONDS") {
        None => 1800.0,
        Some(raw) => raw
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|w| !w.is_nan())
            .ok_or_else(|| {
                Error::new(format!(
                    "VIBEOS_DISK_WAIT_SECONDS={} is not a number",
                    py_repr(raw)
                ))
            })?
            .max(0.0),
    };
    let lease = diskspace::reserve(&root, cmd, || diskspace::filesystems(&paths), repo, wait, 15.0, &mut |m| {
        println!("{m}");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    })
    .map_err(classify)?;
    Ok(Some(lease))
}

/// Python's `repr()` of a str, for messages that quote an environment value as Python did.
pub(crate) fn py_repr(s: &str) -> String {
    if s.contains('\'') && !s.contains('"') {
        format!("\"{s}\"")
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}

/// The parser tags an argparse `type=Path` value `{"path": s}`, which the Python door's
/// `__main__` decodes (recursively) back into a `Path`. Every native door reads it with `.as_str()`, so it
/// arrives here as its plain string: tagged, `gate --artifact-store X` passed gate's null
/// check and then dropped the store, and `build --artifact-store-verify --artifact-store X`
/// refused for want of one.
fn untag_paths(args: &Value) -> Value {
    match args {
        Value::Object(map) if map.len() == 1 && map.get("path").is_some_and(Value::is_string) => map["path"].clone(),
        Value::Object(map) => Value::Object(map.iter().map(|(k, v)| (k.clone(), untag_paths(v))).collect()),
        // `action="append"` of Paths (`plan --worktree`, `inventory --build-root`).
        Value::Array(items) => Value::Array(items.iter().map(untag_paths).collect()),
        other => other.clone(),
    }
}

/// The job class a command run in `repo` defaults to when the caller set none. The
/// integration worktree is the one session that lands on master, so everything it runs is
/// integration work. Before this, `land`'s children got the class from cli_land but the
/// integrator's own standalone `check` ran as "interactive": on 2026-12-10 it queued 30
/// min for admission behind lane jobs (job-metrics-kept.jsonl, 06:15:08) where the same
/// check inside a land queued about 1 min.
fn default_job_class(repo: &Path, current: Option<&str>) -> Option<&'static str> {
    let integration = repo.file_name().is_some_and(|n| n == "vibeos-integration");
    (current.is_none() && integration).then_some("integration")
}

fn dispatch(repo: &Path, argv: &[String]) -> Result<u8> {
    // Set in the process env, so every child (host-jobs tickets, boot permits, the build
    // door) inherits it exactly as if the caller had exported it.
    if let Some(class) = default_job_class(repo, std::env::var("VIBEOS_JOB_CLASS").ok().as_deref()) {
        std::env::set_var("VIBEOS_JOB_CLASS", class);
    }
    let env: Environment = std::env::vars().collect();
    let policy_dir = build_policy::policy_dir(repo)?;
    heal(repo, &policy_dir, &hostlock_dir(&env));
    let parsed = vibeos_build::cli_arguments::dispatch(&json!({
        "op": "cli_arguments_parse",
        "kwargs": {"argv": argv},
    }));
    let parsed = match parsed {
        Ok(p) => p,
        Err(e) if e.kind.as_deref() == Some("UsageError") => {
            eprintln!("{}", e.message);
            return Ok(2);
        }
        Err(e) => return Err(e),
    };
    if let Some(help) = parsed["help"].as_str() {
        print!("{help}");
        return Ok(0);
    }
    let args = &untag_paths(&parsed["arguments"]);
    let cmd = args["cmd"].as_str().unwrap_or("");
    // `retention` takes the host lock EXCLUSIVE itself (`--run`), as `__main__` exempts it.
    let _activity = if UNLOCKED.contains(&cmd) || cmd == "retention" {
        Vec::new()
    } else {
        match activity(&hostlock_dir(&env), repo) {
            Ok(locks) => locks,
            Err(e) => {
                // Infrastructure, never a code regression: the conductor's classifier keys
                // on this exact line, as it does for the Python front door's.
                println!("DISK_ADMISSION_FAIL: maintenance: {}", e.message);
                return Ok(2);
            }
        }
    };
    // Disk admission, as `__main__._dispatch`: a DEFERRED kind (build) only fails fast
    // here and claims its budget once the CPU broker admits it; a REQUESTS kind holds its
    // reservation for the whole command. Any refusal is this one stdout line and exit 2,
    // which the conductor classifies as infrastructure, never a source regression.
    let _reservation = match disk_admission(repo, &env, cmd) {
        Ok(lease) => lease,
        Err(e) => {
            println!("DISK_ADMISSION_FAIL: {}", e.message);
            return Ok(2);
        }
    };
    match cmd {
        "build" => crate::cli_build_door::build(repo, &env, args),
        "check" => crate::cli_check::check(repo, &env, args),
        "check-tooling" => crate::cli_tooling::check_tooling(repo, &env, args),
        "flake-report" => flake_report(repo, &env, args),
        "fex-cache" => crate::fex_cache::fex_cache(repo, &env, args),
        "host-status" => host_status(repo, &env, &policy_dir, args),
        "disk-status" => disk_status(repo, &env, args),
        "land-status" => land_status(repo, &env, args),
        "ps" => ps(repo, &env, args),
        "kill" => kill(repo, &env, args),
        "fmt" => crate::cli_fmt::fmt(repo, &env, args),
        "pin" => crate::run_images::pin(repo, &env, args),
        "farm-report" => farm_report(repo, &env, args),
        "farm" => farm(repo, &env, args),
        "gate" => crate::cli_gate::gate(repo, &env, args),
        "land" => land(repo, &env, args),
        "conformance" => conformance(repo, &env, args),
        "smoke" => smoke(repo, &env, args, "smoke_run", "smoke"),
        "boot" => smoke(repo, &env, args, "smoke_boot", "boot"),
        "difftest" => crate::cli_difftest::difftest(repo, &env, args),
        "install-smoke" => install_smoke(repo, &env, args),
        "stress" => crate::cli_stress::stress(repo, &env, args),
        "lint" => crate::cli_misc::lint(repo, &env, args),
        "reap" => crate::cli_misc::reap(repo, &env, args),
        "windows-cleanup" => crate::cli_misc::windows_cleanup(repo, &env, args),
        "build-bench" => crate::cli_misc::build_bench(repo, args),
        "sym" => crate::cli_misc::sym(repo, args),
        "repro" => crate::cli_misc::repro(repo, args),
        "host-policy" => host_policy(repo, &env, &policy_dir, args),
        "host-clock" => crate::cli_misc::host_clock(repo, args),
        "rr" => crate::cli_misc::rr(repo, args),
        "debug" => crate::cli_misc::debug(repo, args),
        "winref" => crate::cli_winref::winref(repo, &env, args),
        "checkpoint" => crate::cli_checkpoint::checkpoint(repo, &env, args),
        "gdb" => crate::cli_gdb::gdb(repo, &env, args),
        "prune" => crate::cli_prune::prune(repo, &env, args),
        "retention" => crate::cli_prune::retention(repo, &env, args),
        "artifact-store" => crate::cli_artifact_store::artifact_store(repo, &env, args),
        "pi4" => pi(repo, &env, args, "pi4"),
        "pi5" => pi(repo, &env, args, "pi5"),
        "health" => health(repo, &env, args),
        other => Err(Error::new(format!(
            "`{other}` is not a native command; vibeos-cli routes only {NATIVE:?} here"
        ))),
    }
}

/// Run one `vibeos-cli` command natively and return its exit status. Like the Python front
/// door, the status is ALSO printed as the last line: a pipeline reports its last stage's
/// status, so `vibeos-cli ... | tail` would otherwise read green off a red command.
pub fn run(repo: &Path, argv: &[String]) -> u8 {
    // A reader that stops early (`| head`) must end us the Unix way, quietly. Rust ignores
    // SIGPIPE by default, which turns the next println! into a panic and a stack trace.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    crate::cli_run::serve(repo);
    let rc = match dispatch(repo, argv) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("vibeos-cli: {}", e.message);
            1
        }
    };
    let _ = std::io::stdout().flush();
    println!("vibeos-cli: exit={rc}");
    rc
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_current_batch_is_the_integration_branch_with_the_highest_number() {
        let name = |refs| newest_batch(refs).map(|b| b.0);
        assert_eq!(name(""), None);
        assert_eq!(name("integration aa\n").as_deref(), Some("integration"));
        let refs = "integration aa\nintegration-1000 bb\nintegration-531 cc\nintegration-notes dd\nintegrations-2000 ee\n";
        assert_eq!(newest_batch(refs), Some(("integration-1000".into(), "bb".into())));
    }

    #[test]
    fn only_a_passed_unpinned_install_not_asked_to_keep_its_disks_loses_them() {
        let dir = tempfile::tempdir().unwrap();
        let disk = dir.path().join("pytest/install0/finished.qcow2");
        fs::create_dir_all(disk.parent().unwrap()).unwrap();
        fs::write(&disk, "disk").unwrap();
        assert!(drop_install_images(dir.path(), false, false).is_none(), "failed");
        assert!(drop_install_images(dir.path(), true, true).is_none(), "--keep-disk");
        fs::write(dir.path().join(".pin"), "").unwrap();
        assert!(drop_install_images(dir.path(), true, false).is_none(), "pinned");
        assert!(disk.exists());
        fs::remove_file(dir.path().join(".pin")).unwrap();
        assert!(drop_install_images(dir.path(), true, false).unwrap().1.is_empty());
        assert!(!disk.exists());
    }

    #[test]
    fn land_names_only_what_the_branch_itself_brings() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let run = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
                .args(args).current_dir(repo).output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        };
        let commit = |file: &str| {
            fs::write(repo.join(file), file).unwrap();
            run(&["add", "-A"]);
            run(&["commit", "-qm", file]);
        };
        let names = |range: &[String]| {
            let args: Vec<&str> =
                ["diff", "--name-only"].into_iter().chain(range.iter().map(String::as_str)).collect();
            git(repo, &args).unwrap().stdout
        };
        run(&["init", "-q", "-b", "master"]);
        commit("base");
        run(&["checkout", "-qb", "other"]);
        commit("others-work");
        run(&["checkout", "-qb", "lane", "master"]);
        run(&["merge", "-q", "--no-ff", "-m", "m", "other"]);
        // Master moves on, lands `other`, and the lane picks up the master from before that.
        run(&["checkout", "-q", "master"]);
        commit("later");
        run(&["checkout", "-q", "lane"]);
        run(&["merge", "-q", "--no-ff", "-m", "m", "master"]);
        commit("own");
        run(&["checkout", "-q", "master"]);
        run(&["merge", "-q", "--no-ff", "-m", "m", "other"]);
        run(&["update-ref", "refs/remotes/origin/master", "master"]);
        run(&["checkout", "-q", "lane"]);
        assert_ne!(names(&["origin/master...HEAD".into()]), "own", "one merge base is enough here");
        assert_eq!(names(&land_range(repo).unwrap()), "own");
        // A branch that conflicts still gets an answer.
        run(&["checkout", "-q", "master"]);
        fs::write(repo.join("own"), "theirs").unwrap();
        run(&["add", "-A"]);
        run(&["commit", "-qm", "clash"]);
        run(&["update-ref", "refs/remotes/origin/master", "master"]);
        run(&["checkout", "-q", "lane"]);
        assert_eq!(land_range(repo).unwrap(), ["origin/master...HEAD"]);
    }
    #[test]
    fn land_names_the_baseline_rows_a_lane_adds() {
        let diff = "diff --git a/tools/lint-baseline/scan_x.txt b/tools/lint-baseline/scan_x.txt\n\
                    --- a/tools/lint-baseline/scan_x.txt\n\
                    +++ b/tools/lint-baseline/scan_x.txt\n\
                    @@ -3,0 +4 @@\n\
                    +a.rs:1: finding one\n\
                    -a.rs:9: a removed row is not an addition\n\
                    diff --git a/docs/x.md b/docs/x.md\n\
                    +++ b/docs/x.md\n\
                    +not a baseline row\n";
        assert_eq!(
            land_baseline_additions(diff),
            vec![("scan_x".to_owned(), "a.rs:1: finding one".to_owned())]
        );
        assert!(land_baseline_additions("").is_empty());
    }

    #[test]
    fn the_integration_worktree_defaults_to_the_integration_class() {
        let lane = Path::new("/home/x/vibeos-lint");
        let integ = Path::new("/home/x/vibeos-integration");
        assert_eq!(default_job_class(integ, None), Some("integration"));
        assert_eq!(default_job_class(integ, Some("background")), None, "an explicit class wins");
        assert_eq!(default_job_class(lane, None), None, "a lane keeps the broker's default");
        assert_eq!(default_job_class(Path::new("/home/x/vibeos-integration-old"), None), None);
    }

    #[test]
    fn policy_blockers_see_both_front_doors_by_exact_argv() {
        let a = |v: &[&'static str]| v.iter().map(|s| s.as_bytes()).collect::<Vec<&[u8]>>();
        assert!(is_cli_process(&a(&["python3", "-m", "tests.qemu.cli", "smoke"])));
        assert!(is_cli_process(&a(&["/x/.cache/vt-target/release/vibeos-test", "--root", "/r", "cli", "smoke"])));
        assert!(!is_cli_process(&a(&["grep", "tests.qemu.cli.foo"])));
        assert!(!is_cli_process(&a(&["vibeos-test", "serve"])));
    }

    use super::*;
    #[test]
    fn the_map_starts_where_the_whole_disk_is_mounted() {
        let info = "30 1 8:64 /home /home rw - xfs /dev/sde rw\n31 1 8:64 / /data rw - xfs /dev/sde rw\n32 1 8:16 / / rw - ext4 /dev/sdb rw\n";
        assert_eq!(whole_disk(info, "8:64", Path::new("/home/a/tree")), Some("/data".into()));
        let part = "30 1 8:64 /home /home rw - xfs /dev/sde rw\n31 1 8:64 /tmp /tmp rw - xfs /dev/sde rw\n";
        assert_eq!(whole_disk(part, "8:64", Path::new("/home/a/tree")), Some("/home".into()));
        assert_eq!(whole_disk(part, "8:16", Path::new("/home/a/tree")), None);
    }


    #[test]
    fn path_typed_arguments_reach_the_doors_as_strings() {
        let args = json!({"cmd": "gate", "artifact_store": {"path": "/s"}, "fn": {"callable": "x:y"},
                          "arches": ["i386"], "kept": {"path": "/a", "other": 1}});
        let out = untag_paths(&args);
        assert_eq!(out["artifact_store"], json!("/s"));
        assert_eq!(out["fn"], json!({"callable": "x:y"}));
        assert_eq!(out["kept"], json!({"path": "/a", "other": 1}));
        assert_eq!(out["arches"], json!(["i386"]));
        let listed = untag_paths(&json!({"worktree": [{"path": "/a"}, {"path": "/b"}]}));
        assert_eq!(listed["worktree"], json!(["/a", "/b"]));
    }

    #[test]
    fn an_oversize_head_and_a_discounted_profile_are_named() {
        let state = json!({
            "cpu_slots": 8, "link_slots": 2, "legacy_adjusted_cpu_slots": 8,
            "jobs": [
                {"state":"waiting","kind":"lint","pid":11,"owner_pid":9,"job_class":"integration",
                 "repo":"/r","memory_kib": 15_623_782,"profile":"5cb77dd9","oversize_head":true},
                {"state":"waiting","kind":"lint","pid":12,"owner_pid":9,"job_class":"integration",
                 "repo":"/r","memory_kib": 6_291_456,"stale_profile_kib": 15_623_782},
            ],
        });
        let text = render_jobs(&state);
        assert!(
            text.contains("OVERSIZE-HEAD 14.9G, the fleet drains for it (profile 5cb77dd9)"),
            "{text}"
        );
        assert!(text.contains("pid=12 owner=9 integration /r stale-tool profile 14.9G discounted"), "{text}");
    }

    #[test]
    fn an_unprovisioned_job_broker_says_so() {
        assert_eq!(
            render_jobs(&json!({"available": false})),
            "host jobs: not provisioned in this worktree (run build)"
        );
    }

    #[test]
    fn the_job_table_matches_the_python_renderer() {
        let state = json!({
            "cpu_slots": 8, "link_slots": 2, "legacy_adjusted_cpu_slots": 6,
            "memory_budget_kib": 2_097_152, "memory_reserved_kib": 1_048_576,
            "memory_available_kib": 3_145_728, "memory_headroom_kib": 524_288,
            "metrics_path": "/x/metrics.jsonl",
            "foreign_slots": [
                {"slot": 3, "holders": [{"pid": 77, "comm": "sccache"}]},
                {"slot": 5, "holders": []},
            ],
            "jobs": [
                {"state":"active","kind":"build","pid":10,"owner_pid":9,
                 "job_class":"lane","repo":"/r","cwd":"/c"},
                {"state":"waiting","kind":"cargo","pid":11,"owner_pid":null,
                 "job_class":"integration","repo":null,"cwd":"/c"},
                {"state":"active","kind":"lint","pid":12,"owner_pid":9,"cpu_weight":4,
                 "job_class":"lane","repo":"/r","cwd":"/c"},
            ],
        });
        assert_eq!(
            render_jobs(&state),
            "host jobs: 5/8 CPU slots held by 2 running + 0 granted jobs, 1 waiting; link cap 2; \
             landing (integration) priority, half the slots reserved while a gate is \
             present, every class ages in after 120s\n\
             \x20 old-lane reservations leave 6 job slots\n\
             \x20 memory: 1.0/2.0 GiB reserved; 3.0 GiB available, 0.5 GiB headroom\n\
             \x20 job observations: /x/metrics.jsonl\n\
             \x20 LEAKED slot 3 held by pid 77 (sccache), no ticket\n\
             \x20 LEAKED slot 5 held by an unreadable process, no ticket\n\
             \x20 active build pid=10 owner=9 lane /r\n\
             \x20 waiting cargo pid=11 owner=None integration /c\n\
             \x20 active lint cpus=4 pid=12 owner=9 lane /r"
        );
    }

    #[test]
    fn heal_seeds_the_example_once_and_mirrors_it() {
        let repo = tempfile::tempdir().unwrap();
        let policy = tempfile::tempdir().unwrap();
        let locks = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join(EXAMPLE_NAME),
            format!(r#"{{"version": {}, "leases": 2}}"#, capacity::VERSION),
        )
        .unwrap();
        heal(repo.path(), policy.path(), locks.path());
        let seeded = fs::read_to_string(policy.path().join(POLICY_NAME)).unwrap();
        assert_eq!(
            fs::read_to_string(locks.path().join(POLICY_NAME)).unwrap(),
            seeded
        );
        // An existing policy is never overwritten, however it differs from the example.
        fs::write(policy.path().join(POLICY_NAME), "custom").unwrap();
        heal(repo.path(), policy.path(), locks.path());
        assert_eq!(
            fs::read_to_string(policy.path().join(POLICY_NAME)).unwrap(),
            "custom"
        );
    }

    #[test]
    fn ages_and_ttls_render_as_the_old_table_did() {
        assert_eq!(human(5), "5s");
        assert_eq!(human(65), "1m05s");
        assert_eq!(human(3_725), "1h02m");
        assert_eq!(human(-90), "-1m30s");
    }

    #[test]
    fn the_windows_uid_comes_from_either_argv_form() {
        assert_eq!(
            win_uid_of(&json!({"cmd": ["qemu", "-name", "vibeos-1-2"]})),
            "vibeos-1-2"
        );
        assert_eq!(
            win_uid_of(&json!({"cmd": "qemu -name=vibeos-3-4 -m 1G"})),
            "vibeos-3-4"
        );
        assert_eq!(win_uid_of(&json!({"cmd": ["qemu", "-name"]})), "");
    }

    #[test]
    fn a_zombie_is_not_running() {
        let child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id() as i64;
        // Exited but unreaped: still in the process table, `kill(pid, 0)` succeeds.
        while !fs::read_to_string(format!("/proc/{pid}/status"))
            .unwrap()
            .contains("State:\tZ")
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(unsafe { libc::kill(pid as i32, 0) }, 0);
        assert!(!pid_running(pid));
        drop(child);
        assert!(pid_running(std::process::id() as i64));
    }

    fn python_set(file: &str, name: &str) -> Vec<String> {
        let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
        let line = text
            .lines()
            .find(|l| l.starts_with(&format!("{name} = ")))
            .unwrap_or_else(|| panic!("{name} not in {file}"));
        let mut items: Vec<String> = line
            .split(['{', '}', '(', ')', ','])
            .filter_map(|t| {
                t.trim()
                    .strip_prefix('"')?
                    .strip_suffix('"')
                    .map(str::to_owned)
            })
            .collect();
        items.sort();
        items
    }

    #[test]
    fn this_door_declares_the_interlock_retention_reads_from_it() {
        assert_eq!(INTERLOCK_PROTOCOL, vibeos_build::retention::INTERLOCK_PROTOCOL);
        let me = include_str!("cli_front.rs");
        assert_eq!(vibeos_build::retention::native_protocol(me), Some(INTERLOCK_PROTOCOL));
        // No Python door, no maintenance.py: still compatible, still per-worktree lockable.
        assert!(vibeos_build::retention::worktree_locks("", "", Some(me)));
        let lane = serde_json::json!([{"path": "/native-only", "front": me}]);
        assert!(vibeos_build::retention::incompatible(b"", lane.as_array().unwrap()).is_empty());
    }

    #[test]
    fn the_unlocked_set_matches_the_python_front_door() {
        let mut native: Vec<String> = UNLOCKED.iter().map(|s| s.to_string()).collect();
        native.sort();
        assert_eq!(
            native,
            python_set("../../tests/qemu/cli/maintenance.py", "UNLOCKED")
        );
    }

    /// The native door has no disk admission yet. A command that reserves disk
    /// (diskspace REQUESTS, or the DEFERRED `build`) must not be routed here until it does.
    #[test]
    fn the_door_admits_exactly_what_the_python_door_admits() {
        // diskspace.py takes REQUESTS from diskspace.rs and DEFERRED is `{"build"}`.
        let py = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/qemu/cli/diskspace.py"),
        )
        .unwrap();
        assert!(
            py.contains("DEFERRED = frozenset({\"build\"})"),
            "diskspace.DEFERRED moved"
        );
        assert!(py.contains("native.call(\"disk_requests\", {})"));
        assert_eq!(DISK_DEFERRED, ["build"]);
    }

    #[test]
    fn a_full_disk_refuses_a_requests_kind_with_the_classified_line() {
        let dir = tempfile::tempdir().unwrap();
        let mut env = Environment::new();
        env.insert(
            "VIBEOS_HOSTLOCK_DIR".into(),
            dir.path().display().to_string(),
        );
        // a headroom floor no real volume can meet
        fs::create_dir_all(dir.path().join("disk")).unwrap();
        let mut policy = vibeos_build::diskspace::policy(&dir.path().join("disk"), true).unwrap();
        policy["min_free_gib"] = json!(1u64 << 30);
        fs::write(dir.path().join("disk/policy.json"), policy.to_string()).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let refused = disk_admission(&repo, &env, "check-tooling");
        let error = refused.err().expect("refused");
        assert_eq!(
            error.kind.as_deref(),
            Some("admission"),
            "{}",
            error.message
        );
        // and a command outside REQUESTS/DEFERRED is never admitted at all
        assert!(disk_admission(&repo, &env, "health").unwrap().is_none());
        assert_eq!(py_repr("x y"), "'x y'");
        assert_eq!(py_repr("it's"), "\"it's\"");
    }

    #[test]
    fn the_worktree_lock_is_named_as_python_names_it() {
        let dir = tempfile::tempdir().unwrap();
        let tree = dir.path().join("lane-x");
        fs::create_dir(&tree).unwrap();
        let resolved = tree.canonicalize().unwrap();
        let python = std::process::Command::new("python3")
            .args([
                "-c",
                "import hashlib,sys;print(hashlib.sha256(sys.argv[1].encode()).hexdigest()[:12])",
            ])
            .arg(&resolved)
            .output()
            .unwrap();
        let key = String::from_utf8(python.stdout).unwrap();
        assert_eq!(
            worktree_lock(Path::new("/h"), &tree),
            Path::new("/h/worktrees").join(format!("lane-x-{}.lock", key.trim()))
        );
    }

    #[test]
    fn a_lock_that_is_let_go_within_the_second_is_taken_and_a_kept_one_is_refused() {
        let host = tempfile::tempdir().unwrap();
        let path = host.path().join("maintenance.lock");
        let brief = flock_nb(&path, libc::LOCK_EX, "x").unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            brief.unlock().unwrap();
        });
        let kept = flock_nb(&path, libc::LOCK_EX, "it was let go").unwrap();
        for mode in [libc::LOCK_SH, libc::LOCK_EX] {
            let began = std::time::Instant::now();
            let refused = flock_nb(&path, mode, "still held").unwrap_err();
            assert_eq!((refused.kind.as_deref(), refused.message.as_str()), (Some("maintenance"), "still held"));
            assert!(began.elapsed() >= std::time::Duration::from_secs(1));
        }
        drop(kept);
    }

    #[test]
    fn a_worktree_being_cleaned_refuses_a_command_there_and_a_busy_one_its_cleanup() {
        let (host, repo) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let cleaning = flock_nb(&worktree_lock(host.path(), repo.path()), libc::LOCK_EX, "x").unwrap();
        let refused = activity(host.path(), repo.path()).unwrap_err();
        assert!(refused.message.contains("cleanup of") && refused.message.contains("in progress"), "{}", refused.message);
        cleaning.unlock().unwrap();
        let _command = activity(host.path(), repo.path()).unwrap();
        assert!(flock_nb(&worktree_lock(host.path(), repo.path()), libc::LOCK_EX, "x").is_err());
        assert!(flock_nb(&host.path().join("maintenance.lock"), libc::LOCK_EX, "x").is_err());
    }

    #[test]
    fn a_held_exclusive_lock_refuses_the_command() {
        let host = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        let cleanup = flock_nb(&host.path().join("maintenance.lock"), libc::LOCK_EX, "x").unwrap();
        let err = activity(host.path(), repo.path()).unwrap_err();
        assert!(err.message.contains("fleet activity/cleanup in progress"));
        drop(cleanup);
        // A fresh host dir, not this one re-locked: a sibling test's fork, between its
        // fork and exec, can still hold a copy of the dropped descriptor (and with it the
        // exclusive flock). The door itself is single-threaded, so this is test-only.
        let host = tempfile::tempdir().unwrap();
        let held = activity(host.path(), repo.path()).unwrap();
        // Shared: a second command runs beside the first.
        assert!(activity(host.path(), repo.path()).is_ok());
        drop(held);
    }

    #[test]
    fn a_vm_belongs_to_the_worktree_its_launcher_runs_in() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("lane-a"), dir.path().join("lane-b"));
        for d in [&a, &b] {
            fs::create_dir_all(d.join("sub")).unwrap();
            fs::write(d.join(".git"), "gitdir: x").unwrap();
        }
        let mut child = std::process::Command::new("sleep").arg("600").current_dir(a.join("sub")).spawn().unwrap();
        let vm = json!({"launcher_pid": child.id()});
        let seen = (vm_owner(&vm, &a), vm_owner(&vm, &b));
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(seen, (VmOwner::Ours, VmOwner::Foreign("lane-a".into())));
        assert_eq!(vm_owner(&vm, &b), VmOwner::Gone);
        assert_eq!(vm_owner(&json!({"launcher_pid": null}), &a), VmOwner::Gone);
    }

    #[test]
    fn kill_one_never_signals_a_non_pid() {
        for pid in [json!(0), json!(-1), json!(null)] {
            let out = kill_one(&json!({"qemu_pid": pid, "arch": "amd64"}), false);
            assert!(out.starts_with("FAILED"), "{out}");
        }
    }

    #[test]
    fn heal_refuses_a_wrong_version_example() {
        let repo = tempfile::tempdir().unwrap();
        let policy = tempfile::tempdir().unwrap();
        fs::write(repo.path().join(EXAMPLE_NAME), r#"{"version": 999}"#).unwrap();
        heal(repo.path(), policy.path(), policy.path());
        assert!(!policy.path().join(POLICY_NAME).exists());
    }

    /// The wrapper's routing `case` and NATIVE must name the same commands: one routed
    /// but not native fails at run time, and one native but not routed silently stays on
    /// Python forever.
    #[test]
    fn a_healed_policy_keeps_the_example_key_order() {
        let raw = "{\n  \"version\": 1,\n  \"leases\": 2,\n  \"cargo_jobs\": 1\n}\n";
        let seed: Value = serde_json::from_str(raw).unwrap();
        assert_eq!(seed_text(raw, &seed), raw);
    }

    #[test]
    fn the_wrapper_routes_exactly_the_native_commands() {
        let wrapper =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vibeos-cli"))
                .unwrap();
        let routed: Vec<&str> = wrapper
            .lines()
            .filter(|l| l.contains("tools/test-infra\" cli"))
            .flat_map(|l| l.trim().split(')').next().unwrap_or("").split('|'))
            .map(str::trim)
            .collect();
        assert_eq!(routed, NATIVE);
    }

    #[test]
    fn every_native_command_is_in_the_grammar() {
        let schema =
            vibeos_build::cli_arguments::dispatch(&json!({"op":"cli_arguments_schema"})).unwrap();
        let choices = &schema["actions"][0]["choices"];
        for cmd in NATIVE {
            assert!(
                choices.get(*cmd).is_some(),
                "{cmd} missing from the grammar"
            );
        }
    }
}
