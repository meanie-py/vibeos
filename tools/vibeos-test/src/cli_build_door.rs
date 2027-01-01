//! `vibeos-cli build` in the native front door. The build controller (entry, supervision,
//! the locked build and its mechanisms) was already native in vibeos-build; in the Python
//! door it calls back into Python for its run, facts, helpers, resources and external
//! commands. Every one of those callbacks is either a native operation behind a thin Python
//! facade (answered here by the same operation, through `vibeos_build::ops::api`, with the
//! same arguments) or a resource this door now holds itself: the build-dir lock under the
//! shared policy session, the i386 source read lock, the disk reservation and the
//! artifact-store supervisor. The Python door and the tests that monkeypatch its facts stay
//! as the fallback (`VIBEOS_BUILD_DOOR=python`).

use std::fs;
use std::io::{Seek, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use vibeos_build::artifact_runtime as rt;
use vibeos_build::{build_policy::Environment, cli_build::Host, Error, Result};

use crate::callback::Host as RunHost;
use crate::cli_controller::Bindings;
use crate::cli_run::Run;

/// `vibeos-cli build`, the native door (`tests/qemu/cli/build.py:build`).
pub fn build(repo: &Path, _env: &Environment, args: &Value) -> Result<u8> {
    let arch = crate::smoke_run::base_arch(args["arch"].as_str().unwrap_or(""));
    let headers = args["headers_only"] == true;
    // `--test-tree`: the named Wine suites (`--winetests`) built in their own per-worktree
    // dir, build-<arch>-tests, and nothing else: no media, no stamp. A payload that stages a
    // test exe takes it from there, so the canonical build-<arch> and its media never carry
    // the sticky ROSTESTS_WINETESTS (vibeos_build::cli_build::test_tree_dir).
    let tests = args["test_tree"] == true;
    let run = Run::new(
        if headers {
            "build-headers"
        } else if tests {
            "build-tests"
        } else if args["usermode"] == true {
            "build-usermode"
        } else {
            "build"
        },
        &arch,
    )?;
    let options: serde_json::Map<String, Value> = args
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.get("callable").is_none())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let mut door = Door {
        bindings: Bindings { repo, run: Some(run) },
        args: Value::Object(options),
        cfg: crate::cli_controller::arch_build(&arch)?,
        build_dir: if tests {
            vibeos_build::cli_build::test_tree_dir(repo, &arch)
        } else {
            repo.join(format!("build-{arch}"))
        },
        cold: args["clean"] == true,
        arch,
        hooks: Vec::new(),
        policy_lock: None,
        dir_lock: None,
        source_locks: Vec::new(),
        reservation: None,
        growth: None,
        supervisor: None,
        supervisor_settled: false,
    };
    let request = door.entry_kwargs();
    let result = vibeos_build::cli_build_entry::dispatch(
        repo,
        &json!({"op": "cli_build_entry_run", "kwargs": request}),
        &mut door,
    );
    door.close_supervisor();
    door.close_resources();
    let rc = result?;
    Ok(rc.as_i64().or_else(|| rc.as_u64().map(|v| v as i64)).unwrap_or(1).clamp(0, 255) as u8)
}

struct Door<'a> {
    bindings: Bindings<'a>,
    args: Value,
    arch: String,
    cfg: Value,
    build_dir: PathBuf,
    cold: bool,
    /// `failure_hook` trees: `_failure_over_moved_tree` runs for each at finalize.
    hooks: Vec<Value>,
    policy_lock: Option<fs::File>,
    dir_lock: Option<fs::File>,
    source_locks: Vec<fs::File>,
    reservation: Option<vibeos_build::diskspace::Lease>,
    /// What the build dir has grown by since the reservation, recorded on the lease so
    /// admission stops charging it twice (diskspace::reserved_on).
    growth: Option<Growth>,
    supervisor: Option<rt::Supervisor>,
    /// The supervisor was recorded and closed by `finalize` (see `settle_supervisor`); the
    /// entry's own `build_supervisor_record` that follows is then a no-op.
    supervisor_settled: bool,
}

fn environ() -> Value {
    json!(std::env::vars().collect::<std::collections::BTreeMap<_, _>>())
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

/// `build_hold::place` for this process.
fn in_no_hold<T>(take: &mut dyn FnMut() -> Result<T>) -> Result<T> {
    let env: Environment = std::env::vars().collect();
    let say = &mut |line: String| {
        println!("[build] {line}");
        let _ = std::io::stdout().flush();
    };
    crate::build_hold::place(&env, &mut |d| std::thread::sleep(d), say, take)
}

/// `hostlock.acquire_build_dir`: the build dir's exclusive lock, keyed by its real path;
/// None on timeout. A wait is announced once, and its end, as Python's `_acquire_one`.
pub(crate) fn acquire_build_dir(build: &Path, timeout: f64, extra: Value) -> Result<Option<fs::File>> {
    use sha1::Digest as _;
    let key = build.canonicalize().unwrap_or_else(|_| build.to_path_buf()).display().to_string();
    let env: Environment = std::env::vars().collect();
    let dir = crate::cli_front::hostlock_dir(&env);
    fs::create_dir_all(&dir)?;
    let slug = format!("{:x}", sha1::Sha1::digest(key.as_bytes()));
    let path = dir.join(format!("builddir-{}", &slug[..16]));
    let t0 = Instant::now();
    let deadline = t0 + Duration::from_secs_f64(timeout.max(0.0));
    let mut announced = false;
    loop {
        let mut file = fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path)?;
        if flock(&file, libc::LOCK_EX | libc::LOCK_NB) {
            let argv: String = std::env::args().collect::<Vec<_>>().join(" ").chars().take(200).collect();
            let mut meta = json!({"v": 1, "kind": "builddir", "pid": std::process::id(), "argv": argv,
                "cwd": std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default(),
                "job_class": crate::hostlock::job_class(env.get("VIBEOS_JOB_CLASS").map(String::as_str)),
                "build_dir": key});
            for (k, v) in extra.as_object().into_iter().flatten() {
                meta[k] = v.clone();
            }
            meta["wait_seconds"] = json!(t0.elapsed().as_secs_f64());
            let _ = file.set_len(0).and_then(|_| file.rewind()).and_then(|_| {
                file.write_all(meta.to_string().as_bytes())?;
                file.sync_all()
            });
            if announced {
                println!("[hostlock] lease acquired (builddir) after {:.0}s queued", t0.elapsed().as_secs_f64());
            }
            return Ok(Some(file));
        }
        drop(file);
        if Instant::now() >= deadline {
            return Ok(None);
        }
        if !announced {
            println!("[hostlock] waiting for host CPU lease (builddir; waiting on an unqueued lock)...");
            announced = true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn flock(file: &fs::File, mode: libc::c_int) -> bool {
    // SAFETY: flock on a descriptor we own for the duration of the call.
    unsafe { libc::flock(file.as_raw_fd(), mode) == 0 }
}

/// Python's `repr()` of a list of str, as `CalledProcessError` prints its command.
fn py_list(argv: &Value) -> String {
    let items: Vec<String> = argv
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            let s = v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string());
            if s.contains('\'') && !s.contains('"') {
                format!("\"{s}\"")
            } else {
                format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
            }
        })
        .collect();
    format!("[{}]", items.join(", "))
}

/// Why this seeded build would stop for want of build-i386 once the clone is made, minutes
/// later (`cli_build_entry::hold_source`).
fn seed_needs_i386(repo: &Path, arch: &str, args: &Value) -> Option<String> {
    if repo.join("build-i386").is_dir() {
        return None;
    }
    let env: Environment = std::env::vars().collect();
    let why = vibeos_build::cli_build_entry::i386_reader(repo, arch, args, &json!(env))?;
    Some(format!("--seed: build-i386 is missing, and {why}: seed i386 first (./vibeos-cli build --arch i386 --seed)"))
}

impl Door<'_> {
    fn repo(&self) -> &Path {
        self.bindings.repo
    }

    /// One native operation, exactly as a Python facade issues it over the build bridge.
    fn op(&self, op: &str, kwargs: Value) -> Result<Value> {
        vibeos_build::ops::api(self.repo(), &json!({"op": op, "kwargs": kwargs}))
    }

    fn canon(&self, op: &str, mut kwargs: Value) -> Result<Value> {
        kwargs["env"] = environ();
        self.op(&format!("cli_canon_{op}"), kwargs)
    }

    /// `provenance._call`: env and the artifact store root default in.
    fn provenance(&self, op: &str, mut kwargs: Value) -> Result<Value> {
        kwargs["env"] = environ();
        kwargs["store_root"] = json!(std::env::var("VIBEOS_ARTIFACT_STORE_ROOT")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| home().join("vibeos-artifact-store").display().to_string()));
        self.op(&format!("provenance_{op}"), kwargs)
    }

    fn ladder(&self, op: &str, kwargs: Value) -> Result<Value> {
        // ladder.rs's default tables; test_ladder holds them equal to ladder.py's.
        crate::ladder::dispatch(self.repo(), &json!({"op": format!("ladder_{op}"), "kwargs": kwargs}))
    }

    fn policy_dir(&self) -> Result<PathBuf> {
        vibeos_build::build_policy::policy_dir(self.repo())
    }

    fn policy(&self) -> Result<Value> {
        self.op("build_policy_read", json!({"root": self.policy_dir()?}))
    }

    fn run_dir(&self) -> Value {
        self.bindings.run.as_ref().map_or(Value::Null, |r| json!(r.dir))
    }

    /// `build._ninja_timeout`: an unparseable VIBEOS_BUILD_TIMEOUT is a usage error.
    fn ninja_timeout(&self) -> Result<Value> {
        let raw = std::env::var("VIBEOS_BUILD_TIMEOUT").unwrap_or_default();
        self.op("cli_build_check_timeout", json!({"raw": raw})).map_err(|e| {
            eprintln!("{}", e.message);
            e
        })
    }

    /// The artifact store this build uses, named as `cli_build_entry` names it.
    fn store_root(&self) -> PathBuf {
        match self.args["artifact_store"].as_str().filter(|s| !s.is_empty()) {
            Some(root) => root.into(),
            None => vibeos_build::cli_build_entry::default_store(&self.entry_kwargs()),
        }
    }

    fn entry_kwargs(&self) -> Value {
        json!({"args": self.args, "arch": self.arch, "cfg": self.cfg, "build": self.build_dir,
               "cold": self.cold, "env": environ(), "home": home()})
    }

    /// `build_mechanisms.call`: one mechanism outside the locked build, its own request.
    fn mechanism(&mut self, operation: &str, mut extra: Value) -> Result<Value> {
        let mut kwargs = json!({"arch": "", "build": self.repo().join("build-"), "args": {},
                                "env": environ()});
        if let Some(args) = extra.as_object_mut().and_then(|o| o.remove("args")) {
            kwargs["args"] = args;
        }
        for (k, v) in extra.as_object().into_iter().flatten() {
            kwargs[k] = v.clone();
        }
        let repo = self.repo().to_path_buf();
        vibeos_build::cli_build_helpers::dispatch(
            &repo,
            &json!({"op": format!("cli_build_helper_{operation}"), "kwargs": kwargs}),
            self,
        )
    }

    // ---- resources -----------------------------------------------------------------------

    /// `build_resources_open` = `hostlock.build_lock` + `hostjobs.ensure`.
    fn open_resources(&mut self, a: &Value) -> Result<Value> {
        let start = Instant::now();
        let refused = |this: &mut Self, message: String| -> Result<Value> {
            this.close_resources();
            Ok(json!({"error": message}))
        };
        // buildpolicy.session: a shared lock on the policy, read under it.
        let root = self.policy_dir()?;
        fs::create_dir_all(&root)?;
        let timeout = std::env::var("VIBEOS_HOST_LOCK_TIMEOUT").ok().and_then(|v| v.parse().ok()).unwrap_or(3600.0);
        let build = PathBuf::from(a["build"].as_str().unwrap_or(""));
        let got = in_no_hold(&mut || {
            let lock = fs::OpenOptions::new().read(true).append(true).create(true).open(root.join("build-policy.lock"))?;
            flock(&lock, libc::LOCK_SH);
            if let Err(e) = self.policy() {
                return Ok(Err(e.message));
            }
            Ok(match acquire_build_dir(&build, timeout, json!({"arch": a["arch"]}))? {
                Some(dir) => Ok((lock, dir)),
                None => Err("build-directory admission timed out; refusing unlocked work".into()),
            })
        })?;
        match got {
            Ok((lock, dir)) => (self.policy_lock, self.dir_lock) = (Some(lock), Some(dir)),
            Err(why) => return refused(self, why),
        }
        let arch = a["arch"].as_str().unwrap_or("").to_owned();
        match crate::cli_seed::discard_interrupted(self.repo(), &arch) {
            Ok(0) => {}
            Ok(n) => {
                println!("[seed] removed {n} trees of an {arch} --seed that was stopped halfway")
            }
            Err(e) => {
                return refused(
                    self,
                    format!("a --seed was stopped halfway, and its copy cannot be removed: {e}"),
                )
            }
        }
        if self.args["seed"] == true {
            if let Some(why) = seed_needs_i386(self.repo(), &arch, &self.args) {
                return refused(self, why);
            }
            // Under the build dir's lock, and before anything configures or compiles.
            let clock = Instant::now();
            match crate::cli_seed::root().and_then(|seeds| crate::cli_seed::provision(self.repo(), &arch, &seeds, &self.store_root())) {
                Ok(got) => println!("[seed] build-{arch} from {} in {:.0}s: {got}", got["commit"], clock.elapsed().as_secs_f64()),
                Err(e) => return refused(self, format!("--seed: {e}")),
            }
        }
        if root.join("build-policy.paused").exists() {
            return refused(
                self,
                "CPU admission paused for fleet drain; use host-policy --resume after cutover".into(),
            );
        }
        let env: Environment = std::env::vars().collect();
        let admission = json!({"enabled": true, "scheduler": "host-jobs",
            "job_class": crate::hostlock::job_class(env.get("VIBEOS_JOB_CLASS").map(String::as_str)),
            "cpu_wait_s": 0.0, "builddir_wait_s": start.elapsed().as_secs_f64(),
            "cpu_granted": false, "builddir_granted": true});
        vibeos_build::cargo_orchestrate::ensure_host_jobs(self.repo())?;
        // With the broker current and nothing compiled yet. A cleanup: it never stops a build.
        match vibeos_build::build_policy::release_leaked_sccache(self.repo()) {
            Ok(lines) => lines.iter().for_each(|l| println!("[host-jobs] {l}")),
            Err(e) => println!("[host-jobs] WARNING: could not check for a leaked CPU slot: {}", e.message),
        }
        Ok(json!({"admission": admission}))
    }

    fn close_resources(&mut self) {
        self.reservation = None;
        self.growth = None;
        self.source_locks.clear();
        self.dir_lock = None;
        self.policy_lock = None;
    }

    /// The scope `_build_supervised` runs in: a fresh EntryBindings sharing only the run and
    /// the args, so its own locks and supervisor, all closed on return. NOT its own disk
    /// reservation: the supervised build never opens one, it runs under the one
    /// `build_reservation_open` took just before it, so that lease and its growth stay in
    /// place for the nested commands and survive for the caller's `build_reservation_close`.
    /// Moving them out with the locks left every nested `command` unmeasured
    /// (`command_measured` saw None): a full build's lease never gained `consumed` and was
    /// charged its whole 12 GiB for its whole life (gate 20261208-130337: 8 live build
    /// leases, none with `consumed`; amd64 refused admission with 137 GiB free).
    fn supervised_scope<T>(&mut self, nested: impl FnOnce(&mut Self) -> T) -> T {
        let outer = (
            self.policy_lock.take(),
            self.dir_lock.take(),
            std::mem::take(&mut self.source_locks),
            self.supervisor.take(),
        );
        let result = nested(self);
        // close_resources also drops the reservation: keep it for the caller.
        let held = (self.reservation.take(), self.growth.take());
        self.close_supervisor();
        self.close_resources();
        (self.policy_lock, self.dir_lock, self.source_locks, self.supervisor) = outer;
        (self.reservation, self.growth) = held;
        result
    }

    /// `refresh` on the held lease, after a command and between the watcher's samples.
    fn refresh_growth(&mut self) {
        let (Some(lease), Some(g)) = (self.reservation.as_mut(), self.growth.as_mut()) else {
            return;
        };
        if let Some(detail) = refresh(lease, g, &self.build_dir, MEASURE_EVERY) {
            self.overrun(detail);
        }
    }

    /// Put what the build wrote in its summary, as `extra.disk`. The overrun warning names only
    /// the size at the crossing, so nine builds that passed 12 GiB on 2026-12-20 left no record
    /// of how far they went, and the budget could not be sized from them.
    fn record_disk(&mut self) {
        let (Some(lease), Some(g)) = (self.reservation.as_mut(), self.growth.as_mut()) else {
            return;
        };
        let warning = refresh(lease, g, &self.build_dir, Duration::ZERO);
        let disk = json!({"written_bytes": g.written,
            "reserved_bytes": lease.meta["reservations"][&g.device],
            "started_as": lease.meta["kind"], "planned_steps": g.steps, "raise_waited_s": g.waited});
        if let Some(detail) = warning {
            self.overrun(detail);
        }
        if let Ok(run) = self.bindings.run() {
            run.extra["disk"] = disk;
        }
    }

    /// While the store's last clean-up is one that failed, every build's summary says so.
    fn warn_of_store_gc(&mut self) {
        let store = self.store_root();
        if let (Some(why), Ok(run)) = (crate::store_gc::failing(&store), self.bindings.run()) {
            run.add(crate::cli_run::Stage::new("store-gc", "warn", why));
        }
    }

    fn overrun(&mut self, detail: String) {
        if let Ok(run) = self.bindings.run() {
            run.add(crate::cli_run::Stage::new("disk-overrun", "warn", detail));
        }
    }

    /// Run one door `command` (configure, a whole ninja step) while a thread re-measures the
    /// build dir every minute. Measuring only BETWEEN commands left the growth unrecorded
    /// for a build's whole ninja step, its entire life: on 2026-12-08, 11 of 12 live build
    /// leases (36 min to 2 h old) had no `consumed` at all, so each was charged its full
    /// 12 GiB and a gate's builds were refused admission with 172 GiB free.
    fn command_measured(&mut self, op: &str, a: Value) -> Result<Value> {
        let (Some(lease), Some(mut g)) = (self.reservation.take(), self.growth.take()) else {
            return self.bindings.call(op, a);
        };
        let full = a["stage"] == closing_ninja(&self.args);
        if full {
            g.progress.log = self.bindings.run().ok().map(|run| run.dir.join("commands"));
        }
        let dir = self.build_dir.clone();
        let waits = self.bindings.run().ok().map(|run| run.dir.join(crate::cell_cache::WAITS));
        let bindings = &mut self.bindings;
        let (result, lease, mut g, warnings) = relayed(waits.as_deref(), &mut |line| println!("{line}"), || {
            measured(lease, g, &dir, MEASURE_EVERY, || bindings.call(op, a))
        });
        if full {
            g.progress = Progress { left: Some(0), ..Progress::default() };
        }
        self.reservation = Some(lease);
        self.growth = Some(g);
        for w in warnings {
            self.overrun(w);
        }
        self.refresh_growth();
        result
    }

    /// `diskspace.reserve(repo, "build" | "build-tests")`, held until `build_reservation_close`.
    fn reserve(&mut self) -> Result<()> {
        use vibeos_build::diskspace;
        let env: Environment = std::env::vars().collect();
        let root = crate::cli_front::hostlock_dir(&env).join("disk");
        let paths = disk_volumes(self.repo(), &env)?;
        let wait = disk_wait(&env);
        if let Some(stale) = diskspace::stale_policy(&root) {
            println!("[disk] WARNING: {stale}");
        }
        // A test tree (`--test-tree`) writes host tools, import libs and the named suites,
        // not an OS: its own, smaller budget.
        // An existing build dir starts small: `resize_hold` sets the rest before ninja runs.
        let warm = !self.cold && self.build_dir.join("build.ninja").is_file() && self.build_dir.join(".ninja_log").is_file();
        let kind = if self.args["test_tree"] == true {
            "build-tests"
        } else if warm {
            "build-warm"
        } else {
            "build"
        };
        let lease = in_no_hold(&mut || diskspace::reserve(&root, kind, || diskspace::filesystems(&paths), self.repo(), wait, 15.0, &mut |m| {
            println!("{m}");
            let _ = std::io::stdout().flush();
        }))?;
        self.reservation = Some(lease);
        // The baseline, so a warm tree's existing bytes are not mistaken for this build's.
        let device = std::fs::metadata(self.repo()).map(|m| std::os::unix::fs::MetadataExt::dev(&m).to_string());
        if let Ok(device) = device {
            let baseline = vibeos_build::prune::disk_usage_bytes(&self.build_dir).unwrap_or(0);
            let last = Instant::now().checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
            self.growth = Some(Growth {
                root,
                device,
                baseline,
                wrote_before: diskspace::tree_writes(std::process::id()),
                written: 0,
                steps: None,
                waited: 0.0,
                progress: Progress::default(),
                last,
                warned: false,
            });
        }
        Ok(())
    }

    /// `build_reservation_size`: hold what `steps` planned ninja steps may write. A build dir
    /// that is new or was cleaned keeps the whole budget it started with.
    fn resize_hold(&mut self, steps: Option<u64>) -> Result<()> {
        use vibeos_build::diskspace;
        let (Some(lease), Some(g)) = (self.reservation.as_mut(), self.growth.as_mut()) else {
            return Ok(());
        };
        g.steps = steps;
        if lease.meta["kind"] != "build-warm" {
            return Ok(());
        }
        let env: Environment = std::env::vars().collect();
        let repo = self.bindings.repo.to_path_buf();
        let paths = disk_volumes(&repo, &env)?;
        // Measured now: the last sample may be a minute old.
        refresh(lease, g, &self.build_dir, Duration::ZERO);
        let total = diskspace::planned_bytes(diskspace::build_budget(&g.root)?, steps)
            .max(g.written.saturating_add(diskspace::TAIL_BYTES));
        let written = std::collections::BTreeMap::from([(g.device.clone(), g.written)]);
        g.waited = lease.resize(&g.root, total, &written, || diskspace::filesystems(&paths), disk_wait(&env), 15.0,
            diskspace::YIELD_SECONDS, &mut |m| {
                println!("[disk] {m}");
                let _ = std::io::stdout().flush();
            })?;
        Ok(())
    }

    fn open_supervisor(&mut self, a: &Value) -> Value {
        let path = |k: &str| PathBuf::from(a[k].as_str().unwrap_or(""));
        let options = rt::SupervisorOptions {
            clean: a["clean"] == true,
            verify: a["verify"] == true,
            repair_action: None,
            arch: a["arch"].as_str().map(str::to_owned),
        };
        match rt::Supervisor::open(self.repo(), &path("store"), &path("toolchain"), &path("output"), &options) {
            Ok(sup) => {
                let p = sup.path().to_owned();
                self.supervisor = Some(sup);
                json!({"path": p})
            }
            Err(e) => json!({"error": e.message}),
        }
    }

    fn close_supervisor(&mut self) -> Value {
        match self.supervisor.take() {
            None => json!({}),
            Some(mut sup) => match sup.close(None) {
                Ok(_) => json!({}),
                Err(e) => json!({"error": e.message}),
            },
        }
    }

    /// Record the outer result and close the artifact supervisor as the FIRST act of
    /// `finalize`, while the run can still take a stage. The entry used to do both after
    /// `build_locked` returned -- after the run was finalized and summary.json written -- so a
    /// close-time failure ("supervisor toolchain/runtime changed during outer build") went to
    /// `fail()`, whose `set_run` hit the finalized run: the build exited 1 saying only "native
    /// operation after its run was finalized", with a WARN summary (2026-12-12, vibeos-vbscript
    /// 20261212-043529-b3MZCe). Now that failure is the run's own ARTIFACT_STORE_FAIL stage.
    fn settle_supervisor(&mut self) -> Result<()> {
        let Some(mut sup) = self.supervisor.take() else {
            return Ok(());
        };
        self.supervisor_settled = true;
        let code = if matches!(self.bindings.run()?.verdict(), "OK" | "WARN") { 0 } else { 1 };
        let recorded = rt::record_outer_result(sup.path(), code);
        let closed = sup.close(None).map(|_| ());
        if let Err(error) = recorded.and(closed) {
            supervisor_failed(self.bindings.run()?, &self.build_dir, code, &error.message)?;
        }
        Ok(())
    }

    fn locked(&mut self, a: &Value) -> Result<Value> {
        let env: Environment = std::env::vars().collect();
        let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
        let policy = self.policy()?;
        let mut jobs = self.op("build_policy_ninja_jobs",
            json!({"policy": policy, "environment": env, "cpus": cpus}))?;
        let dir = self.policy_dir()?;
        let source = if let Some(steps) = ninja_steps(&dir, &policy)? {
            jobs = json!(["-j", steps.to_string()]);
            dir.join(NINJA_STEPS).display().to_string()
        } else if policy.is_null() {
            "no host policy; without -j ninja picks the count itself".into()
        } else {
            "ninja_jobs in build-policy.json".into()
        };
        eprintln!("vibeos-cli: ninja {} (from {source})", strings_joined(&jobs));
        let kwargs = json!({"args": self.args, "arch": self.arch, "cfg": self.cfg,
            "build_dir": self.build_dir, "cold": self.cold,
            "artifact_env": a.get("artifact_env").cloned().unwrap_or(Value::Null),
            "ninja_jobs": jobs, "ninja_timeout": self.ninja_timeout()?, "host_env": environ()});
        let repo = self.repo().to_path_buf();
        // Everything so far: the wait for the build folder (also in `admission`), the disk hold,
        // the artifact store. From here each stage counts from the one before.
        let run = self.bindings.run()?;
        let mut start = crate::cli_run::Stage::new("start", "ok", "until the build proper began");
        start.seconds = run.unassigned();
        run.add(start);
        let result = vibeos_build::cli_build::dispatch(&repo, &json!({"op": "cli_build_locked", "kwargs": kwargs}), self);
        match result {
            Err(e) if a["capture_errors"] == true => Ok(json!({"error": e.message})),
            other => other,
        }
    }

    // ---- facts, helpers, externals --------------------------------------------------------

    fn entry_fact(&mut self, name: &str) -> Result<Value> {
        let repo = self.repo().to_path_buf();
        match name {
            "canon_available" => self.canon("available", json!({"repo": repo})),
            "toolchain" => self.canon("toolchain", json!({"repo": repo})),
            "fex_prerequisites" => self.mechanism("fex_prerequisites", json!({})),
            "broker" => Ok(json!(vibeos_build::cargo_orchestrate::ensure_host_jobs(&repo)?)),
            "staleness" => {
                self.provenance("check_staleness", json!({"repo": repo, "arch": self.arch, "cfg": self.cfg}))
            }
            "store_gc" => {
                let args = self.args.clone();
                self.mechanism("store_gc", json!({"args": args}))
            }
            other => Err(Error::new(format!("unknown build entry fact {other}"))),
        }
    }

    fn fact(&mut self, kind: &str, a: &Value) -> Result<Value> {
        let repo = self.repo().to_path_buf();
        let bd = self.build_dir.clone();
        let arch = self.arch.clone();
        let env = environ();
        match kind {
            "canonical" => self.canon("is_canonical", json!({"build": bd})),
            "cache_value" => self.op("build_policy_cmake_value", json!({"build": bd, "key": a["key"]})),
            "canon_available" => self.canon("available", json!({"repo": repo})),
            "toolchain" => self.canon("toolchain", json!({"repo": repo})),
            "carried" => self.canon("carried", json!({"build": bd})),
            "configure_cmd" => self.canon("configure", json!({"arch": arch,
                "argv": if a["extra"].is_null() { json!([]) } else { a["extra"].clone() }})),
            "canon_path" => self.canon("path", json!({})),
            "wrap" => self.canon("wrap", json!({"repo": repo, "argv": a["cmd"]})),
            "guests_to_refresh" => self.ladder("guests_to_refresh", json!({})),
            "refresh_blocker" => self.ladder("refresh_blocker", json!({})),
            "guests_deferred" => self.ladder("x64_refresh_deferred", json!({"todo": a["todo"]})),
            "guest_builder" => Ok(self.ladder("constants", json!({}))?["config"]["guest_builder"].clone()),
            "source_epoch" => self.op("build_policy_source_date_epoch", json!({"repo": repo})),
            "cache_make" => self.op("build_policy_cache_make", json!({"repo": repo, "environment": env})),
            "cache_enabled" => {
                let flag = &self.args["cache"];
                let flag = if flag.is_null() { Value::Null } else { json!(flag.as_bool().unwrap_or(true) && flag != &json!(0)) };
                self.op("build_policy_cache_enabled", json!({"flag": flag, "environment": env}))
            }
            "policy" => self.policy(),
            "policy_environment" => self.op("build_policy_build_env",
                json!({"policy": self.policy()?, "env": a["env"], "environment": env})),
            "host_environment" => {
                let canonical = self.canon("is_canonical", json!({"build": bd}))? == true;
                let canon_path = if canonical { self.canon("path", json!({}))? } else { Value::Null };
                let jc = std::env::var("VIBEOS_JOB_CLASS").ok();
                self.op("build_policy_host_env", json!({"repo": repo,
                    "environment": if a["env"].is_null() { env } else { a["env"].clone() },
                    "canonical": canon_path, "run_dir": self.run_dir(), "owner": std::process::id(),
                    "class": crate::hostlock::job_class(jc.as_deref()), "policy": self.policy()?}))
            }
            "rust_targets" => self.provenance("discover_rust_targets", json!({"build_dir": bd})),
            "workspace_targets" => self.provenance("workspace_cargo_targets", json!({"repo": repo, "arch": arch})),
            "rust_archives" => self.provenance("discover_rust_archives", json!({"build_dir": bd})),
            "module_outputs" => self.provenance("discover_rust_module_outputs",
                json!({"repo": repo, "arch": arch, "cfg": self.cfg})),
            "payload_resolve" => self.op("payload_build_resolve_env_payloads", json!({"environ": payload_env()})),
            "payload_ensure" => match self.op("payload_build_ensure_built", json!({"names": a["wanted"], "arch": arch})) {
                Ok(rebuilt) => Ok(json!({"ok": true, "rebuilt": rebuilt})),
                Err(e) => Ok(json!({"ok": false, "why": [format!("payloads/compile.py: ERROR: {}", e.message)]})),
            },
            "payload_stamp" => self.op("payload_build_write_stamp", json!({"build_dir": bd, "environ": payload_env()})),
            "store_gc" => {
                let store = Path::new(a["store"].as_str().unwrap_or(""));
                let got = crate::store_gc::after_build(store);
                // This build's summary is written by now; the next ones carry it (`finalize`).
                if let Some(why) = crate::store_gc::failing(store) {
                    println!("[store-gc] WARNING: {why}");
                }
                crate::run_images::after_build(&repo, &std::env::vars().collect());
                Ok(got.map_or_else(|e| json!({"error": e.message}), |v| json!(v)))
            }
            other => Err(Error::new(format!("unknown build fact {other}"))),
        }
    }

    fn helper(&mut self, name: &str, a: &Value) -> Result<Value> {
        let repo = self.repo().to_path_buf();
        let arch = self.arch.clone();
        let python = crate::cli_controller::python(&repo, &std::env::vars().collect());
        match name {
            "failure_hook" => {
                self.hooks.push(a["tree"].clone());
                Ok(Value::Null)
            }
            "wrap" => self.canon("wrap", json!({"repo": repo, "argv": a["cmd"]})),
            "retire_build_refs" => {
                rt::retire_build_refs(Path::new(a["supervisor"].as_str().unwrap_or("")))?;
                Ok(Value::Null)
            }
            "classify" => {
                let out = a["stdout"].as_str().unwrap_or("");
                let err = a["stderr"].as_str().unwrap_or("");
                let disk = if self.op("cli_build_check_enospc", json!({"text": format!("{out}\n{err}")}))? == true {
                    self.op("disk_enospc_detail", json!({"repo": repo}))?
                } else {
                    json!([])
                };
                let found = self.op("cli_build_check_classify", json!({"stdout": out, "stderr": err, "rc": a["rc"],
                    "timeout": self.ninja_timeout()?, "disk": disk}))?;
                if let Some(said) = found[2].as_array() {
                    let said = said.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n");
                    self.bindings.run()?.log(&said, Some("what rustc said in the isolated compile"))?;
                }
                Ok(found)
            }
            "cohab_rels" => self.provenance("boot_set_cohab_rels", json!({"repo": repo, "arch": arch, "cfg": self.cfg})),
            "payload_roots" => {
                if a["stamped"].as_array().is_none_or(|v| v.is_empty()) {
                    return Ok(json!([]));
                }
                self.op("payload_build_ninja_targets", json!({"names": a["stamped"], "arch": arch}))
            }
            "prune" => {
                let bd = self.build_dir.clone();
                let canon = self.canon("path", json!({}))?;
                let name = bd.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                match self.op("ninja_prune", json!({"build": bd, "targets": a["roots"],
                    "canon_root": format!("{}/{name}", canon.as_str().unwrap_or("")), "optional": a["optional"]})) {
                    Ok(v) => Ok(json!({"victims": v})),
                    Err(e) => Ok(json!({"error": format!("<{}>", e.message)})),
                }
            }
            "binary_lints" => {
                let run = self.bindings.run()?;
                crate::cli_check::binary_lints(run, &repo, &arch, a["strict"] == true, &python)?;
                if let Some(line) = crate::land_lints::after_build(&run.state()["stages"]) {
                    let notes = run.extra["notes"].as_array().cloned().unwrap_or_default();
                    run.extra["notes"] = notes.into_iter().chain([json!(line)]).collect();
                }
                Ok(Value::Null)
            }
            "source_lints" => {
                let env: Environment = std::env::vars().collect();
                let runner = crate::cli_check::lint_binary(&repo)?;
                let order = crate::cli_check::registry_order(&runner)?;
                let specs = crate::cli_check::source_specs(&repo, &order, &python);
                let run = self.bindings.run()?;
                crate::cli_check::source_lints(run, &repo, &env, &specs, false, None, None, &python, false)?;
                Ok(Value::Null)
            }
            "stamp" => {
                let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                let stamp = self.provenance("make_stamp",
                    json!({"repo": repo, "arch": arch, "cold": a["cold"], "ts": ts, "cfg": self.cfg}))?;
                self.provenance("stamp_write", json!({"build_dir": self.build_dir, "stamp": stamp}))?;
                Ok(Value::Null)
            }
            "staleness" => self.provenance("check_staleness", json!({"repo": repo, "arch": arch, "cfg": self.cfg})),
            other => Err(Error::new(format!("Unknown native build adapter {other}"))),
        }
    }

    /// `Mechanisms.external` (`gate._execute`): one command, captured.
    fn external(&self, a: &Value) -> Value {
        let cwd = a["cwd"].as_str().filter(|s| !s.is_empty()).map_or(self.repo().to_path_buf(), PathBuf::from);
        let r = vibeos_build::cli_artifacts::command(&json!({"dir": null, "repo": cwd, "argv": a["argv"],
            "cwd": cwd, "env": null, "timeout": a["timeout"]}));
        match r {
            Err(e) => json!({"error": e.message}),
            Ok(r) => {
                if let Some(e) = r["launch_error"].as_str() {
                    return json!({"error": e});
                }
                let rc = r["returncode"].as_i64().unwrap_or(1);
                if a["check"] == true && rc != 0 {
                    return json!({"error": format!("Command '{}' returned non-zero exit status {rc}.", py_list(&a["argv"]))});
                }
                json!({"returncode": rc, "stdout": r["stdout"], "stderr": r["stderr"]})
            }
        }
    }
}

/// `payloads/compile.py:_env`: the payload selection's inputs only.
fn payload_env() -> Value {
    let mut m = serde_json::Map::new();
    for k in ["VIBEOS_PAYLOAD", "VIBEOS_DOOM"] {
        if let Ok(v) = std::env::var(k) {
            m.insert(k.into(), json!(v));
        }
    }
    Value::Object(m)
}

/// The artifact store failed while the run is still open: the build's outputs cannot be
/// trusted, so a build that had succeeded loses its stamp (as the entry's own
/// ARTIFACT_STORE_FAIL path does) and the run fails with the store's reason.
fn supervisor_failed(run: &mut Run, build_dir: &Path, code: i64, error: &str) -> Result<()> {
    if code == 0 {
        match fs::remove_file(build_dir.join(vibeos_build::provenance::STAMP_NAME)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    run.classification = "ARTIFACT_STORE_FAIL".into();
    run.add(crate::cli_run::Stage::new("artifact-store", "fail", error.to_owned()));
    Ok(())
}

impl Host for Door<'_> {
    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
        match op {
            "build_arguments" => {
                for (k, v) in a["args"].as_object().into_iter().flatten() {
                    self.args[k] = v.clone();
                }
                Ok(Value::Null)
            }
            "build_entry_fact" => self.entry_fact(a["name"].as_str().unwrap_or("")),
            "build_resources_open" => self.open_resources(&a),
            "build_resources_close" => {
                self.close_resources();
                Ok(Value::Null)
            }
            "build_source_acquire" => {
                let timeout = if a["nonblocking"] == true {
                    0.0
                } else {
                    std::env::var("VIBEOS_HOST_LOCK_TIMEOUT").ok().and_then(|v| v.parse().ok()).unwrap_or(3600.0)
                };
                let build = PathBuf::from(a["build"].as_str().unwrap_or(""));
                match acquire_build_dir(&build, timeout,
                    json!({"arch": "i386", "reader": "amd64 SysWOW64 staging"}))? {
                    Some(f) => {
                        self.source_locks.push(f);
                        Ok(json!(true))
                    }
                    None => Ok(json!(false)),
                }
            }
            "build_reservation_open" => {
                self.reserve()?;
                Ok(Value::Null)
            }
            "build_reservation_size" => {
                self.resize_hold(a["steps"].as_u64())?;
                Ok(Value::Null)
            }
            "build_reservation_close" => {
                self.reservation = None;
                self.growth = None;
                Ok(Value::Null)
            }
            "build_locked" => self.locked(&a),
            "build_supervised" => {
                let repo = self.repo().to_path_buf();
                let kwargs = self.entry_kwargs();
                let arch = kwargs["arch"].as_str().unwrap_or("").to_owned();
                let store = self.store_root();
                let result = self.supervised_scope(|door| {
                    vibeos_build::cli_build_entry::dispatch(
                        &repo,
                        &json!({"op": "cli_build_entry_supervised", "kwargs": kwargs}),
                        door,
                    )
                })?;
                if self.args["publish_seed"] == true && result == 0 {
                    let record = crate::cli_seed::root()
                        .and_then(|seeds| crate::cli_seed::publish(&repo, &arch, &seeds, &store))
                        .map_err(|e| format!("the build is green, but --publish-seed failed: {e}"))?;
                    println!("[seed] published build-{arch} of {}", record["commit"]);
                }
                Ok(result)
            }
            "build_supervisor_open" => Ok(self.open_supervisor(&a)),
            "build_supervisor_close" => Ok(self.close_supervisor()),
            "build_supervisor_record" if self.supervisor_settled => Ok(Value::Null),
            "build_supervisor_record" => {
                rt::record_outer_result(Path::new(a["path"].as_str().unwrap_or("")), a["code"].as_i64().unwrap_or(1))?;
                Ok(Value::Null)
            }
            "build_fact" => {
                let kind = a["kind"].as_str().unwrap_or("").to_owned();
                self.fact(&kind, &a["arguments"])
            }
            "build_helper" => {
                let name = a["name"].as_str().unwrap_or("").to_owned();
                self.helper(&name, &a["arguments"])
            }
            "build_external" => Ok(self.external(&a)),
            "finalize" => {
                // Run.finalize runs its hooks first: `_failure_over_moved_tree` per tree.
                for tree in std::mem::take(&mut self.hooks) {
                    self.mechanism("failure_moved", json!({"tree": tree}))?;
                }
                self.settle_supervisor()?;
                self.record_disk();
                self.warn_of_store_gc();
                self.bindings.call(op, a)
            }
            "command" => self.command_measured(op, a),
            _ => self.bindings.call(op, a),
        }
    }
}

fn disk_volumes(repo: &Path, env: &Environment) -> Result<Vec<PathBuf>> {
    let tmp = env.get("TMPDIR").filter(|s| !s.is_empty()).map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
    vibeos_build::diskspace::volume_paths(repo, env, &tmp, Path::new("/etc/vibeos/disk-backing-mounts"))
}

/// How long a build waits for disk that others hold, in seconds.
fn disk_wait(env: &Environment) -> f64 {
    env.get("VIBEOS_DISK_WAIT_SECONDS")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(1800.0)
        .max(0.0)
}

const MEASURE_EVERY: Duration = Duration::from_secs(60);

/// Re-measure the build dir's growth and record it on the lease, at most once per `every`
/// (MEASURE_EVERY in a build: a du of a 100 GiB tree is seconds, and runs outside the admission lock).
/// Stale between measurements, which over-reserves: the safe direction. A failed
/// measurement keeps the last number for the same reason. Returns the overrun warning, once.
fn refresh(
    lease: &mut vibeos_build::diskspace::Lease,
    g: &mut Growth,
    build_dir: &Path,
    every: Duration,
) -> Option<String> {
    if g.last.elapsed() < every {
        return None;
    }
    g.last = Instant::now();
    let now = vibeos_build::prune::disk_usage_bytes(build_dir).ok()?;
    let wrote = vibeos_build::diskspace::tree_writes(std::process::id());
    // Never back down: a process that leaves the tree takes its count with it.
    g.written = g
        .written
        .max(now.saturating_sub(g.baseline))
        .max(wrote.saturating_sub(g.wrote_before));
    g.progress.sample();
    lease
        .record_progress(&g.root, &g.device, g.written, g.progress.left)
        .ok()?;
    if g.warned {
        return None;
    }
    let (device, used, budget) = vibeos_build::diskspace::overruns(&lease.meta).pop()?;
    g.warned = true;
    let gib = |n: u64| n as f64 / vibeos_build::diskspace::GIB;
    Some(format!(
        "this build has written {:.1} GiB to device {device}, past its {:.1} GiB \
         reservation: what diskspace.rs holds for this many steps is too small",
        gib(used),
        gib(budget)
    ))
}

/// Run `f` while a thread `refresh`es the lease every `every`; hands both back with any
/// overrun warnings once `f` returns.
fn measured<T>(
    mut lease: vibeos_build::diskspace::Lease,
    mut g: Growth,
    dir: &Path,
    every: Duration,
    f: impl FnOnce() -> T,
) -> (T, vibeos_build::diskspace::Lease, Growth, Vec<String>) {
    let (done, wait) = std::sync::mpsc::channel::<()>();
    std::thread::scope(|s| {
        let watcher = s.spawn(move || {
            let mut warnings = vec![];
            while let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = wait.recv_timeout(every) {
                warnings.extend(refresh(&mut lease, &mut g, dir, every));
            }
            (lease, g, warnings)
        });
        let result = f();
        let _ = done.send(());
        let (lease, g, warnings) = watcher.join().expect("disk growth watcher panicked");
        (result, lease, g, warnings)
    })
}

/// Run `f` and hand `print` every line that is added to `file` meanwhile, within a second.
fn relayed<T: Send>(file: Option<&Path>, print: &mut (dyn FnMut(&str) + Send), f: impl FnOnce() -> T) -> T {
    use std::io::{Read, Seek, SeekFrom};
    let Some(file) = file else { return f() };
    let mut at = fs::metadata(file).map_or(0, |m| m.len());
    let (done, wait) = std::sync::mpsc::channel::<()>();
    std::thread::scope(|s| {
        s.spawn(move || loop {
            let last = !matches!(wait.recv_timeout(Duration::from_secs(1)), Err(std::sync::mpsc::RecvTimeoutError::Timeout));
            let mut new = String::new();
            if let Ok(mut from) = fs::File::open(file) {
                let _ = from.seek(SeekFrom::Start(at)).and_then(|_| from.read_to_string(&mut new));
            }
            // A line still being written waits for its end.
            let whole = new.rfind('\n').map_or(0, |i| i + 1);
            new[..whole].lines().for_each(&mut *print);
            at += whole as u64;
            if last {
                return;
            }
        });
        let result = f();
        drop(done);
        result
    })
}

/// The ninja stage whose edge count says what a build has left. In a full build ninja-prime's
/// edges do not; in a headers-only one they are all there is.
fn closing_ninja(args: &Value) -> &'static str {
    if args["headers_only"] == true {
        "ninja-prime"
    } else if args["test_tree"] == true {
        "ninja-tests"
    } else if args["usermode"] == true {
        "ninja-usermode"
    } else {
        "ninja"
    }
}

/// How many ninja edges the build has left, read from the running command's own log.
#[derive(Default)]
struct Progress {
    /// The run's `commands` dir while the full ninja step runs.
    log: Option<PathBuf>,
    total: Option<u64>,
    left: Option<u64>,
}

impl Progress {
    /// Believe a count only once a second sample agrees the total is not growing: room given
    /// back on a step's first few edges could not be taken back from whoever got it.
    fn sample(&mut self) {
        let Some((done, total)) = self.log.as_deref().and_then(running_progress) else {
            return;
        };
        self.left = self
            .total
            .is_some_and(|before| total <= before)
            .then(|| total.saturating_sub(done));
        self.total = Some(total);
    }
}

/// Ninja's progress in the one command under `commands` that has not exited. Its receipt
/// (`exit.json`) is there from the start, and empty until it exits.
fn running_progress(commands: &Path) -> Option<(u64, u64)> {
    use std::io::{Read, Seek, SeekFrom};
    let dir = fs::read_dir(commands)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|d| fs::metadata(d.join("exit.json")).map_or(true, |m| m.len() == 0))
        .max_by_key(|d| fs::metadata(d).and_then(|m| m.modified()).ok())?;
    let mut f = fs::File::open(dir.join("stdout.log")).ok()?;
    let size = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(size.saturating_sub(256 << 10))).ok()?;
    let mut tail = Vec::new();
    f.read_to_end(&mut tail).ok()?;
    vibeos_build::diskspace::ninja_progress(&String::from_utf8_lossy(&tail))
}

/// The build dir's growth since its disk reservation: `device` is the lease key it is
/// recorded under (the build dir lives on the worktree's device).
struct Growth {
    root: PathBuf,
    device: String,
    baseline: u64,
    /// This process tree's writes before the reservation, and the most seen written since.
    wrote_before: u64,
    written: u64,
    /// Ninja's planned step count, which sized the hold, and the seconds the raise waited.
    steps: Option<u64>,
    waited: f64,
    progress: Progress,
    last: Instant,
    warned: bool,
}

/// Optional file beside `build-policy.json`: how many steps ninja may start in one build.
///
/// `ninja_jobs` in the policy means two things, the steps of one build and (times
/// `max_builds`) the host's job slots, so raising it raises both. This file sets the steps
/// alone; every compiler still waits for one of the unchanged slots. It is a file of its own
/// because a lane on older code refuses a policy with a sixth field.
const NINJA_STEPS: &str = "build-policy.ninja-steps";

fn strings_joined(v: &Value) -> String {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")
}

/// The steps set in [`NINJA_STEPS`]: `None` without the file or without a policy. More steps
/// than the host has slots, or anything but one positive number, is an error.
fn ninja_steps(dir: &Path, policy: &Value) -> Result<Option<u64>> {
    let path = dir.join(NINJA_STEPS);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !path.is_symlink() => return Ok(None),
        Err(e) => return Err(format!("unreadable {}: {e}", path.display()).into()),
    };
    let (Some(builds), Some(per)) = (policy["max_builds"].as_u64(), policy["ninja_jobs"].as_u64()) else {
        return Ok(None);
    };
    let slots = builds * per;
    match text.trim().parse::<u64>() {
        Ok(n) if (1..=slots).contains(&n) => Ok(Some(n)),
        _ => Err(format!("{}: want one number from 1 to {slots} (the host's job slots), found {:?}", path.display(), text.trim()).into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ninja_steps_come_from_their_own_file_and_never_exceed_the_slots() {
        let dir = tempfile::tempdir().unwrap();
        let policy = json!({"version": 1, "leases": 6, "max_builds": 3, "ninja_jobs": 6, "cargo_jobs": 1});
        let steps = |p: &Value| ninja_steps(dir.path(), p);
        assert_eq!(steps(&policy).unwrap(), None);
        for (text, want) in [("14\n", 14), ("1", 1), ("18", 18)] {
            fs::write(dir.path().join(NINJA_STEPS), text).unwrap();
            assert_eq!(steps(&policy).unwrap(), Some(want));
            assert_eq!(steps(&Value::Null).unwrap(), None);
        }
        for bad in ["", "0", "19", "-1", "14 6", "x"] {
            fs::write(dir.path().join(NINJA_STEPS), bad).unwrap();
            assert!(steps(&policy).unwrap_err().message.contains("from 1 to 18"), "{bad:?}");
        }
    }

    #[test]
    fn a_seeded_amd64_build_asks_for_i386_before_it_copies_anything() {
        let repo = tempfile::tempdir().unwrap();
        let why = |arch: &str, args: Value| seed_needs_i386(repo.path(), arch, &args);
        assert!(why("amd64", json!({})).unwrap().contains("build --arch i386 --seed"));
        assert!(why("amd64", json!({"no_wow64_stage": true})).is_none());
        assert!(why("i386", json!({})).is_none());
        std::fs::create_dir(repo.path().join("build-i386")).unwrap();
        assert!(why("amd64", json!({})).is_none());
    }

    #[test]
    fn a_cells_wait_is_printed_while_the_command_still_runs() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("cell-waits.log");
        fs::write(&file, "from an earlier command\n").unwrap();
        let add = |t: &str| {
            use std::io::Write;
            fs::File::options().append(true).open(&file).unwrap().write_all(t.as_bytes()).unwrap();
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let got = relayed(Some(&file), &mut |l| tx.send(l.to_owned()).unwrap(), || {
            add("msvcrt.exe waits\nhalf a");
            let first = rx.recv_timeout(Duration::from_secs(60)).unwrap();
            add(" line\n");
            first
        });
        assert_eq!(got, "msvcrt.exe waits");
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), ["half a line"]);
        assert_eq!(relayed(None, &mut |_| panic!(), || 7), 7);
    }

    #[test]
    fn growth_is_recorded_while_a_long_command_runs_not_only_after_it() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let build = tmp.path().join("build");
        fs::create_dir_all(&build).unwrap();
        let volumes = vec![json!({"device": "1", "path": "/fixture", "free_bytes": 100u64 << 30})];
        let lease = vibeos_build::diskspace::claim_lease(&root, "build", &volumes, tmp.path()).unwrap();
        let g = Growth {
            root: root.clone(),
            device: "1".into(),
            baseline: 0,
            wrote_before: vibeos_build::diskspace::tree_writes(std::process::id()),
            written: 0,
            steps: None,
            waited: 0.0,
            progress: Progress::default(),
            last: Instant::now() - Duration::from_secs(1),
            warned: false,
        };
        let seen = |p: &Path| -> u64 {
            let leases = vibeos_build::diskspace::live(p, false).unwrap();
            leases[0]["consumed"]["1"].as_u64().unwrap_or(0)
        };
        // A "ninja step": writes 4 MiB, then keeps running. The lease must show the bytes
        // DURING the step, which is what a concurrent admission reads.
        let (during, lease, _g, warnings) = measured(lease, g, &build, Duration::from_millis(20), || {
            fs::write(build.join("obj.o"), vec![1u8; 4 << 20]).unwrap();
            std::thread::sleep(Duration::from_millis(400));
            seen(&root)
        });
        assert!(during >= 4 << 20, "consumed during the command: {during}");
        assert!(warnings.is_empty());
        assert!(lease.meta["consumed"]["1"].as_u64().unwrap() >= 4 << 20);
    }

    #[test]
    fn a_headers_only_build_is_measured_by_its_prime_stage() {
        assert_eq!(closing_ninja(&json!({"headers_only": true})), "ninja-prime");
        assert_eq!(closing_ninja(&json!({"headers_only": false})), "ninja");
        assert_eq!(closing_ninja(&json!({})), "ninja");
    }

    #[test]
    fn edges_left_are_believed_on_the_second_sample_and_read_from_the_running_command() {
        let tmp = tempfile::tempdir().unwrap();
        let (old, live) = (tmp.path().join("cmd-old"), tmp.path().join("cmd-live"));
        for d in [&old, &live] {
            fs::create_dir_all(d).unwrap();
        }
        fs::write(old.join("exit.json"), "{}").unwrap();
        fs::write(old.join("stdout.log"), "[2/2] headers\n").unwrap();
        // The supervisor creates the receipt empty at the start and fills it in at the exit.
        fs::write(live.join("exit.json"), "").unwrap();
        let log = |text: &str| fs::write(live.join("stdout.log"), text).unwrap();
        let mut p = Progress { log: Some(tmp.path().into()), ..Progress::default() };
        let mut left = |text: &str| {
            log(text);
            p.sample();
            p.left
        };
        assert_eq!(left("[0/2] Re-checking globbed directories...\n"), None);
        assert_eq!(left("[1/9] a\n"), None, "one sample proves nothing");
        assert_eq!(left("[3/900] a\n"), None, "the total grew: not settled");
        assert_eq!(left("[10/880] a\n"), Some(870), "restat shrinks it");
        assert_eq!(left("[860/870] a\n"), Some(10));
    }

    /// The door's real `build_supervised` scope, the one the full-build path takes. The
    /// nested build must see the outer reservation (or none of its commands is measured),
    /// and the caller must still hold it afterwards; the locks are the nested scope's own.
    #[test]
    fn the_supervised_build_runs_under_the_outer_reservation() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("disk");
        let volumes = vec![json!({"device": "1", "path": "/fixture", "free_bytes": 100u64 << 30})];
        let lease = vibeos_build::diskspace::claim_lease(&root, "build", &volumes, tmp.path()).unwrap();
        let mut door = Door {
            bindings: Bindings { repo: tmp.path(), run: None },
            args: json!({}),
            arch: "amd64".into(),
            cfg: json!({}),
            build_dir: tmp.path().join("build-amd64"),
            cold: false,
            hooks: Vec::new(),
            policy_lock: Some(fs::File::open(tmp.path()).unwrap()),
            dir_lock: None,
            source_locks: Vec::new(),
            reservation: Some(lease),
            growth: Some(Growth {
                root: root.clone(),
                device: "1".into(),
                baseline: 0,
                wrote_before: 0,
                written: 0,
                steps: None,
                waited: 0.0,
                progress: Progress::default(),
                last: Instant::now(),
                warned: false,
            }),
            supervisor: None,
            supervisor_settled: false,
        };
        let inside = door.supervised_scope(|d| {
            (d.reservation.is_some(), d.growth.is_some(), d.policy_lock.is_some())
        });
        assert_eq!(inside, (true, true, false), "reservation, growth, outer lock");
        assert!(door.reservation.is_some() && door.growth.is_some());
        assert!(door.policy_lock.is_some(), "the outer lock comes back");
        assert_eq!(vibeos_build::diskspace::live(&root, false).unwrap().len(), 1);
    }

    /// A supervisor that fails at close, settled inside `finalize`: the failure reaches
    /// summary.json and the exit code, the build loses its stamp, and a call that still comes
    /// after finalize names itself instead of exiting 1 with a bare message.
    #[test]
    fn a_builds_summary_says_that_the_stores_last_clean_up_failed() {
        let tmp = tempfile::tempdir().unwrap();
        let store = tmp.path().join("store");
        fs::create_dir_all(store.join("v1")).unwrap();
        let summary = || {
            let run = Run::new("door-test", "amd64").unwrap();
            let dir = run.dir.clone();
            let mut door = Door {
                bindings: Bindings { repo: tmp.path(), run: Some(run) },
                args: json!({"artifact_store": store}),
                arch: "amd64".into(),
                cfg: json!({}),
                build_dir: tmp.path().join("build-amd64"),
                cold: false,
                hooks: Vec::new(),
                policy_lock: None,
                dir_lock: None,
                source_locks: Vec::new(),
                reservation: None,
                growth: None,
                supervisor: None,
                supervisor_settled: false,
            };
            door.call("finalize", json!({})).unwrap();
            let text = fs::read_to_string(dir.join("summary.json")).unwrap();
            let _ = fs::remove_dir_all(&dir);
            text
        };
        assert!(!summary().contains("store-gc"));
        fs::write(store.join("gc-failed"), "over its limit").unwrap();
        let text = summary();
        assert!(text.contains("store-gc") && text.contains("over its limit") && text.contains("\"WARN\""), "{text}");
    }

    #[test]
    fn a_supervisor_failure_settled_in_finalize_fails_the_run_it_belongs_to() {
        let tmp = tempfile::tempdir().unwrap();
        let build = tmp.path().join("build-amd64");
        fs::create_dir_all(&build).unwrap();
        let stamp = build.join(vibeos_build::provenance::STAMP_NAME);
        fs::write(&stamp, "{}").unwrap();
        let mut run = Run::new("door-test", "amd64").unwrap();
        let dir = run.dir.clone();
        run.add(crate::cli_run::Stage::new(
            "warm-build",
            "warn",
            "cargo incremental",
        ));
        supervisor_failed(
            &mut run,
            &build,
            0,
            "supervisor toolchain/runtime changed during outer build",
        )
        .unwrap();
        assert!(!stamp.exists(), "a build whose store failed keeps no stamp");

        let mut bindings = Bindings {
            repo: tmp.path(),
            run: Some(run),
        };
        let code = bindings.call("finalize", json!({})).unwrap();
        let summary: Value =
            serde_json::from_slice(&fs::read(dir.join("summary.json")).unwrap()).unwrap();
        let late = bindings
            .call("set_run", json!({"classification": "X"}))
            .unwrap_err();
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(code, json!(1));
        assert_eq!(summary["verdict"], "FAIL");
        assert_eq!(summary["classification"], "ARTIFACT_STORE_FAIL");
        let last = summary["stages"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .clone();
        assert_eq!(
            (last["name"].as_str(), last["status"].as_str()),
            (Some("artifact-store"), Some("fail"))
        );
        assert!(late.message.contains("`set_run`"), "{}", late.message);
    }
}
