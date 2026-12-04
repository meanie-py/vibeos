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
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use vibeos_build::{
    build_policy::{self, capacity, Environment},
    Error, Result,
};

/// Commands whose body is fully native. The wrapper's routing `case` lists the same names.
pub const NATIVE: &[&str] = &["host-status", "disk-status"];

const POLICY_NAME: &str = "build-policy.json";
const EXAMPLE_NAME: &str = "build-policy.example.json";

/// Where the host broker's flock state lives. EPHEMERAL by design: flock state dies with
/// its holder, so /tmp losing it on reboot is correct (the policy is durable, elsewhere).
fn hostlock_dir(env: &Environment) -> PathBuf {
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
    let Ok(mut text) = serde_json::to_string_pretty(&seed) else {
        return;
    };
    text.push('\n');
    if replace(policy_dir, &target, &text, "tmp").is_ok() {
        mirror(&text, policy_dir, hostlock_dir);
    }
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
fn py_str(v: &Value) -> String {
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
    let gib = |k: &str| state[k].as_f64().unwrap_or(0.0) / 1_048_576.0;
    let mut lines = vec![format!(
        "host jobs: {}/{} CPU slots ({active} running, {granted} granted), \
         {} waiting; link cap {}; landing (integration) priority, half the slots reserved \
         while a gate is present, every class ages in after 120s",
        active + granted,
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
    for row in rows.iter().take(12) {
        let place = if py_truthy(&row["repo"]) {
            &row["repo"]
        } else {
            &row["cwd"]
        };
        lines.push(format!(
            "  {} {} pid={} owner={} {} {}",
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
    let boot_leases = env_int(env, "VIBEOS_BOOT_CPU_LEASES", derived_boot_leases())?.max(1);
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
fn temp_dir(env: &Environment) -> PathBuf {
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

/// `vibeos-cli disk-status`: headroom per backing volume, live reservations, and with
/// `--sizes` this lane's outputs and the shared caches. A refusal prints the same
/// `DISK_ADMISSION_FAIL:` line the conductor classifies as infrastructure, never code.
fn disk_status(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    use vibeos_build::diskspace;
    let report = || -> Result<Value> {
        let hostlock = hostlock_dir(env);
        let backing_file = Path::new(diskspace::BACKING_FILE);
        let paths = diskspace::volume_paths(repo, env, &temp_dir(env), backing_file)?;
        let footprints = if args["sizes"] == true {
            let cache = build_policy::cache_make(repo, env)?;
            let mut f = vec![
                cache.ccache_dir,
                cache.sccache_dir,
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

fn dispatch(repo: &Path, argv: &[String]) -> Result<u8> {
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
    let args = &parsed["arguments"];
    match args["cmd"].as_str().unwrap_or("") {
        "host-status" => host_status(repo, &env, &policy_dir, args),
        "disk-status" => disk_status(repo, &env, args),
        other => Err(Error::new(format!(
            "`{other}` is not a native command; vibeos-cli routes only {NATIVE:?} here"
        ))),
    }
}

/// Run one `vibeos-cli` command natively and return its exit status. Like the Python front
/// door, the status is ALSO printed as the last line: a pipeline reports its last stage's
/// status, so `vibeos-cli ... | tail` would otherwise read green off a red command.
pub fn run(repo: &Path, argv: &[String]) -> u8 {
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
    use super::*;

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
            "jobs": [
                {"state":"active","kind":"build","pid":10,"owner_pid":9,
                 "job_class":"lane","repo":"/r","cwd":"/c"},
                {"state":"waiting","kind":"cargo","pid":11,"owner_pid":null,
                 "job_class":"integration","repo":null,"cwd":"/c"},
            ],
        });
        assert_eq!(
            render_jobs(&state),
            "host jobs: 1/8 CPU slots (1 running, 0 granted), 1 waiting; link cap 2; \
             landing (integration) priority, half the slots reserved while a gate is \
             present, every class ages in after 120s\n\
             \x20 old-lane reservations leave 6 job slots\n\
             \x20 memory: 1.0/2.0 GiB reserved; 3.0 GiB available, 0.5 GiB headroom\n\
             \x20 job observations: /x/metrics.jsonl\n\
             \x20 active build pid=10 owner=9 lane /r\n\
             \x20 waiting cargo pid=11 owner=None integration /c"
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
