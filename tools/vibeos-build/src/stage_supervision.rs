//! Running a build stage under a wall-clock budget that a loaded or queued host extends.
//!
//! Split from artifact_executor.rs, which is part of the artifact store's identity: edits here
//! used to rebuild all the cells of all three arches, and no artifact action runs through it.
use crate::{
    artifact_executor::{check_interrupted, fail, OwnedWorker, SignalGuard},
    Result,
};
use serde_json::Value;
use std::{
    fs::{self, File},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// Capture an owned-command CONTROLLER to files without retaining its output in
/// RAM. The controller/runner protocol pins the command session until all
/// descendants close their inherited output descriptors, including on failure.
/// Never extend a load-scaled deadline past this multiple of the configured one: a host at
/// 10x is not one a verdict should wait on. Mirrors tools/pytest_plugins/host_budget.py.
pub const MAX_LOAD_FACTOR: f64 = 4.0;

/// Runnable work per CPU right now (1-minute load average over online CPUs); 1.0 or less
/// means the host is not the bottleneck.
pub fn oversubscription() -> f64 {
    let mut load = [0f64; 3];
    // SAFETY: getloadavg writes at most 3 doubles into the array we own.
    if unsafe { libc::getloadavg(load.as_mut_ptr(), 1) } < 1 {
        return 1.0;
    }
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    load[0] / cpus as f64
}

/// CPU demand on the host-jobs broker per slot: the CPU weight of its running AND waiting
/// tickets over its CPU slots, from `host-jobs --status` (the repo's built broker; `None`
/// when it is absent, errors, or reports no slots).
///
/// Load average alone cannot see a queue: the broker caps what runs, so the host reads
/// about 1.0 while 50-120 tickets wait. That is how three builds that were making progress
/// hit their stage budgets on 2026-12-13 (an upstream-sync gate at 3600 s, an amd64
/// `--lockdep` build twice at ninja 390/430, a cold i386 build): `oversubscription` said
/// the host was fine, so nothing was granted.
pub fn broker_demand(root: &Path) -> Option<f64> {
    let broker = root.join(".cache/host-jobs/host-jobs");
    let out = Command::new(broker).arg("--status").output().ok()?;
    out.status.success().then_some(())?;
    demand_of(&serde_json::from_slice(&out.stdout).ok()?)
}

/// `broker_demand` over a parsed `--status` document.
pub fn demand_of(status: &Value) -> Option<f64> {
    let slots = status["cpu_slots"].as_u64().filter(|n| *n > 0)?;
    let weight: u64 = status["jobs"]
        .as_array()?
        .iter()
        .filter(|j| matches!(j["state"].as_str(), Some("active" | "granted" | "waiting")))
        .map(|j| j["cpu_weight"].as_u64().unwrap_or(1).max(1))
        .sum();
    Some(weight as f64 / slots as f64)
}

/// The share (0 to 1) of this run's brokered work that is waiting for a slot rather than
/// running, by CPU weight; `None` when the run has no ticket. `jobs` is the broker's ticket
/// directory, `run_dir` the run whose `VIBEOS_JOB_RUN` the tickets carry.
///
/// Read from the ticket files, not `host-jobs --status`: that takes the queue mutex, and
/// every building stage samples this every few seconds. A ticket whose process is gone is
/// skipped, or a killed job's leftover would stop a hung stage's clock for good.
pub fn waiting_share(jobs: &Path, run_dir: &str) -> Option<f64> {
    let (mut waiting, mut all) = (0u64, 0u64);
    for entry in fs::read_dir(jobs).ok()?.flatten() {
        // A ticket is rewritten in place: one caught half-written is skipped this time.
        let Some(t) = fs::read(entry.path())
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        else {
            continue;
        };
        let alive = |pid: u64| Path::new(&format!("/proc/{pid}")).exists();
        if t["run_dir"].as_str() != Some(run_dir) || !t["pid"].as_u64().is_some_and(alive) {
            continue;
        }
        let weight = t["cpu_weight"].as_u64().unwrap_or(1).max(1);
        all += weight;
        if t["state"] == "waiting" {
            waiting += weight;
        }
    }
    (all > 0).then(|| waiting as f64 / all as f64)
}

/// Extra time to grant a deadline of `limit` that expired at `factor` oversubscription.
pub fn load_extension(limit: Duration, factor: f64) -> Duration {
    if factor.is_finite() && factor > 1.0 {
        limit.mul_f64(factor.min(MAX_LOAD_FACTOR) - 1.0)
    } else {
        Duration::ZERO
    }
}

/// How often a running stage reads its share of waiting work.
const QUEUE_SAMPLE: Duration = Duration::from_secs(2);

/// A load-scaled deadline's one re-measure: the factor it read and the time it granted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extension {
    pub factor: f64,
    pub granted: Duration,
}

/// `timeout` is a wall-clock budget. With `load_scaled` it is the budget on an idle host:
/// at expiry the host is re-measured ONCE, and an oversubscribed one (load per CPU above 1)
/// extends the deadline by that factor, capped at MAX_LOAD_FACTOR in all. A real hang never
/// finishes, so it still fails, only later; a build that is merely slow because 70 lanes
/// share the CPUs passes.
///
/// `waiting` reads `waiting_share`: that share of each interval is queue time and does not
/// count against the budget. A limit that counted it killed an i386 build at 14,400 s on
/// 2026-12-19 whose one-slot compiles had waited 27 minutes each. A hung stage has nothing
/// waiting, so its clock runs.
pub fn supervised_spool(
    command: &mut Command,
    stdout: File,
    stderr: File,
    timeout: Option<Duration>,
) -> Result<(i32, bool)> {
    supervised_spool_scaled(command, stdout, stderr, timeout, None, None).map(|r| (r.0, r.1))
}

pub fn supervised_spool_scaled(
    command: &mut Command,
    mut stdout: File,
    mut stderr: File,
    timeout: Option<Duration>,
    load: Option<&dyn Fn() -> f64>,
    waiting: Option<&dyn Fn() -> f64>,
) -> Result<(i32, bool, Option<Extension>, Duration)> {
    let _signals = SignalGuard::install()?;
    let mut worker = OwnedWorker::spawn_command(command, Stdio::piped(), Stdio::piped())?;
    let mut out = worker.child.stdout.take().ok_or("missing command stdout")?;
    let mut err = worker.child.stderr.take().ok_or("missing command stderr")?;
    let out_thread = std::thread::spawn(move || std::io::copy(&mut out, &mut stdout));
    let err_thread = std::thread::spawn(move || std::io::copy(&mut err, &mut stderr));
    let started = Instant::now();
    let mut timed_out = false;
    let mut limit = timeout;
    let mut extension: Option<Extension> = None;
    let mut queued = Duration::ZERO;
    let mut sampled = started;
    let every = timeout.map_or(QUEUE_SAMPLE, |t| QUEUE_SAMPLE.min(t / 20));
    let result = (|| -> Result<i32> {
        loop {
            check_interrupted()?;
            if let Some(code) = worker.code()? {
                return Ok(code);
            }
            if let Some(share) = waiting.filter(|_| sampled.elapsed() >= every) {
                let now = Instant::now();
                queued += (now - sampled).mul_f64(share().clamp(0.0, 1.0));
                sampled = now;
            }
            if limit.is_some_and(|l| started.elapsed().saturating_sub(queued) >= l) {
                if let (Some(measure), None, Some(base)) = (load, extension, timeout) {
                    let factor = measure();
                    let granted = load_extension(base, factor);
                    extension = Some(Extension { factor, granted });
                    if !granted.is_zero() {
                        limit = Some(base + granted);
                        continue;
                    }
                }
                timed_out = true;
                return Ok(124);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    })();
    // Signal only before reaping this private controller PID. The runner in its
    // separate pinned session receives parent death and performs group cleanup.
    if timed_out || result.is_err() {
        worker.signal_group(libc::SIGTERM);
        worker.stop()?;
    }
    let out_result = out_thread
        .join()
        .map_err(|_| fail("command stdout spooler failed"))?;
    let err_result = err_thread
        .join()
        .map_err(|_| fail("command stderr spooler failed"))?;
    out_result?;
    err_result?;
    Ok((result?, timed_out, extension, queued))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sleep(seconds: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", &format!("sleep {seconds}")]);
        command
    }

    fn spool(
        mut command: Command,
        limit_ms: u64,
        load: Option<f64>,
    ) -> (i32, bool, Option<super::Extension>) {
        let dir = tempfile::tempdir().unwrap();
        let measure = move || load.unwrap();
        super::supervised_spool_scaled(
            &mut command,
            File::create(dir.path().join("out")).unwrap(),
            File::create(dir.path().join("err")).unwrap(),
            Some(Duration::from_millis(limit_ms)),
            load.is_some().then_some(&measure as &dyn Fn() -> f64),
            None,
        )
        .map(|(code, timed_out, ext, _)| (code, timed_out, ext))
        .unwrap()
    }

    #[test]
    fn queue_time_does_not_count_against_the_budget_but_a_hang_still_dies() {
        let run = |seconds: &str, share: f64| {
            let dir = tempfile::tempdir().unwrap();
            let waiting = move || share;
            super::supervised_spool_scaled(
                &mut sleep(seconds),
                File::create(dir.path().join("out")).unwrap(),
                File::create(dir.path().join("err")).unwrap(),
                Some(Duration::from_millis(300)),
                None,
                Some(&waiting),
            )
            .unwrap()
        };
        // 0.9 s of wall time, 90% of it queued: about 0.1 s of the 0.3 s budget is used.
        let (code, timed_out, _, queued) = run("0.9", 0.9);
        assert_eq!((code, timed_out), (0, false));
        assert!(queued >= Duration::from_millis(600), "{queued:?}");
        // Nothing waiting: the same stage is killed at its budget.
        let (code, timed_out, _, queued) = run("5", 0.0);
        assert_eq!((code, timed_out, queued), (124, true, Duration::ZERO));
    }

    #[test]
    fn waiting_share_counts_only_this_runs_live_tickets() {
        let dir = tempfile::tempdir().unwrap();
        let me = std::process::id();
        let mut gone = Command::new("true").spawn().unwrap();
        let dead = gone.id();
        gone.wait().unwrap();
        let put = |name: &str, body: serde_json::Value| {
            std::fs::write(dir.path().join(name), body.to_string()).unwrap()
        };
        assert_eq!(super::waiting_share(dir.path(), "/r"), None);
        put("a", json!({"pid": me, "run_dir": "/r", "state": "active"}));
        put(
            "b",
            json!({"pid": me, "run_dir": "/r", "state": "waiting", "cpu_weight": 3}),
        );
        put(
            "c",
            json!({"pid": me, "run_dir": "/other", "state": "waiting"}),
        );
        put(
            "d",
            json!({"pid": dead, "run_dir": "/r", "state": "waiting", "cpu_weight": 8}),
        );
        std::fs::write(dir.path().join("e"), "{\"pid\":").unwrap();
        assert_eq!(super::waiting_share(dir.path(), "/r"), Some(0.75));
    }

    #[test]
    fn broker_demand_counts_running_and_waiting_weight_per_slot() {
        let status = json!({"cpu_slots": 18, "jobs": [
            {"state": "active", "cpu_weight": 4},
            {"state": "granted"},
            {"state": "waiting", "cpu_weight": 8},
            {"state": "waiting"},
            {"state": "exited", "cpu_weight": 8},
        ]});
        // 4 + 1 + 8 + 1 = 14 of 18; an exited row is no demand.
        assert_eq!(demand_of(&status), Some(14.0 / 18.0));
        assert_eq!(demand_of(&json!({"cpu_slots": 0, "jobs": []})), None);
        assert_eq!(demand_of(&json!({"jobs": []})), None);
    }

    #[test]
    fn a_load_scaled_deadline_extends_once_by_the_load_it_measures() {
        // 0.3s budget, 0.7s of work, host at 4x: extended to 1.2s, so it finishes.
        let (code, timed_out, ext) = spool(sleep("0.7"), 300, Some(4.0));
        assert_eq!((code, timed_out), (0, false));
        let ext = ext.unwrap();
        assert_eq!((ext.factor, ext.granted), (4.0, Duration::from_millis(900)));
    }

    #[test]
    fn an_idle_host_or_an_unscaled_budget_still_times_out() {
        let (code, timed_out, ext) = spool(sleep("5"), 200, Some(0.5));
        assert_eq!((code, timed_out), (124, true));
        assert_eq!(
            ext.unwrap().granted,
            Duration::ZERO,
            "re-measured, nothing granted"
        );
        let (code, timed_out, ext) = spool(sleep("5"), 200, None);
        assert_eq!((code, timed_out, ext), (124, true, None));
    }

    #[test]
    fn a_hang_still_fails_and_the_factor_is_capped() {
        // 10x is capped at 4x: 0.2s + 0.6s, then killed (well before the 5 s sleep ends).
        let mut budget = test_budget::fixed(Duration::from_secs(3));
        let (code, timed_out, ext) = spool(sleep("5"), 200, Some(10.0));
        assert_eq!((code, timed_out), (124, true));
        assert_eq!(ext.unwrap().granted, Duration::from_millis(600));
        budget.check(|| "the capped extension did not kill the hang".into());
        assert_eq!(
            super::load_extension(Duration::from_secs(10), f64::NAN),
            Duration::ZERO
        );
    }
}
