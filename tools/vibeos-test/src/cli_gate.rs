//! `vibeos-cli gate` from the native front door: the host the native coordinator
//! (`gate_run.rs`) and its children (`gate_child.rs`) already run under, which
//! `tests/qemu/cli/gate.py` + `gate_bindings.py` provide in Python.
//!
//! Children run on threads, as Python's pool does. Build children report their commands
//! into the gate's own run, so the run sits behind a mutex. That lock is never held across
//! a command: three arch builds run concurrently and must not queue behind one another.
//!
//! Three callbacks are facts that live in Python today. The host asks the interpreter the
//! Python door would have used, with PYTHONPATH=repo, and gets byte-identical inputs:
//! - the source-lint inventory (`lints.source_partition_specs`);
//! - the WoW64 ladder's config (`ladder._config`);
//! - the vibeos-lint binary's provisioning (`rustlints.ensure`).
//! Everything else is the native operation the Python facade itself calls.
use crate::{
    callback::Host,
    cli_run::{Run, Stage},
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use vibeos_build::{build_policy::Environment, cli_artifacts, cli_build_entry, warmth, Error, Result};

/// What every host (the coordinator's and each child's) shares.
struct Shared {
    repo: PathBuf,
    python: String,
    env: Environment,
    run: Mutex<Option<Run>>,
    /// The artifact store its builds use, and when the gate started.
    store: PathBuf,
    started: std::time::SystemTime,
}

impl Shared {
    fn with_run<T>(&self, f: impl FnOnce(&mut Run) -> Result<T>) -> Result<T> {
        let mut guard = self
            .run
            .lock()
            .map_err(|_| Error::new("gate run lock poisoned"))?;
        let run = guard
            .as_mut()
            .ok_or_else(|| Error::new("gate operation after its run was finalized"))?;
        f(run)
    }

    /// Run a snippet in the Python door's interpreter; its last stdout line is the JSON value.
    fn python_fact(&self, what: &str, code: &str, args: &[&str]) -> Result<Value> {
        let out = Command::new(&self.python)
            .arg("-c")
            .arg(code)
            .args(args)
            .current_dir(&self.repo)
            .env("PYTHONPATH", &self.repo)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Error::new(format!("{what}: cannot run {}: {e}", self.python)))?;
        if !out.status.success() {
            return Err(Error::new(format!(
                "{what} failed in {}: {}",
                self.python,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let line = text.lines().last().unwrap_or_default();
        serde_json::from_str(line)
            .map_err(|e| Error::new(format!("{what} printed no JSON value ({e}): {line}")))
    }

    /// `rustlints.ensure`: the vibeos-lint binary built from THIS checkout.
    fn lint_runner(&self) -> Result<String> {
        let v = self.python_fact(
            "vibeos-lint provisioning",
            "import json, sys\nfrom pathlib import Path\nfrom tests.qemu.cli.rustlints import ensure\n\
             print(json.dumps(str(ensure(Path(sys.argv[1])))))\n",
            &[&self.repo.to_string_lossy()],
        )?;
        Ok(v.as_str().unwrap_or_default().to_owned())
    }

    /// `run.run(...)` from a child: the command executes OUTSIDE the run lock.
    fn parent_command(&self, a: &Value) -> Result<Value> {
        let (dir, start) = self.with_run(|r| Ok((r.dir.clone(), r.run_start())))?;
        let mut request = json!({"dir": dir, "repo": self.repo, "argv": a["argv"],
            "cwd": self.repo, "env": a["env"], "stage": a["stage"],
            "timeout": Value::Null, "run_start": start});
        if request["env"].is_null() {
            request.as_object_mut().unwrap().remove("env");
        }
        let result = cli_artifacts::command(&request)?;
        let timing = result["timing"].clone();
        self.with_run(|r| {
            r.add_timings(vec![timing]);
            Ok(())
        })?;
        Ok(
            json!({"returncode": result["returncode"], "stdout": result["stdout"],
                  "stderr": result["stderr"], "timed_out": result["timed_out"]}),
        )
    }
}

/// `gate._execute`: one child command, its complete output under `<root>/.command-output`
/// when the child has its own root.
fn gate_command(a: &Value) -> Result<Value> {
    let cwd = a["cwd"].as_str().unwrap_or(".");
    let root = a["root"].as_str().unwrap_or(cwd);
    let dir = (Path::new(root) != Path::new(cwd)).then(|| Path::new(root).join(".command-output"));
    let (hold, note) = crate::vm_memory::command_hold(&a["env"]).unzip();
    let result = cli_artifacts::command(&json!({"dir": dir, "repo": cwd, "argv": a["argv"],
        "cwd": cwd, "env": a["env"], "timeout": a["timeout"],
        "hold": hold, "slot_note": note.flatten()}))?;
    if let Some(e) = result["launch_error"].as_str().filter(|e| !e.is_empty()) {
        return Err(Error::new(e));
    }
    Ok(
        json!({"returncode": result["returncode"], "stdout": result["stdout"],
              "stderr": result["stderr"], "timed_out": result["timed_out"] == true}),
    )
}

/// The host a child (`gate_child_*`) runs under.
struct ChildHost {
    shared: Arc<Shared>,
    root: PathBuf,
    /// Build children report into the gate's run; the others must not (Python's run=None).
    reports: bool,
}

impl ChildHost {
    fn scanner_error(&self, a: &Value) -> Result<Value> {
        let runner = self.shared.lint_runner()?;
        let item = json!({"returncode": a["returncode"], "stdout": a["stdout"],
                          "stderr": a["stderr"], "findings_from": "stdout"});
        let mut child = Command::new(&runner)
            .args(["--root", &self.shared.repo.to_string_lossy(), "--verdicts"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::new(format!("vibeos-lint --verdicts: {e}")))?;
        use std::io::Write;
        child.stdin.take().ok_or("no stdin")?.write_all(
            json!({"op": "scanner_error", "items": [item]})
                .to_string()
                .as_bytes(),
        )?;
        let out = child.wait_with_output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let err = err.trim().trim_start_matches("FATAL: ");
            return Err(Error::new(if err.is_empty() {
                format!("vibeos-lint --verdicts exited {}", out.status)
            } else {
                err.to_owned()
            }));
        }
        let v: Value = serde_json::from_slice(&out.stdout)?;
        let first = &v[0];
        Ok(json!(
            !matches!(first, Value::Null | Value::Bool(false)) && first.as_i64() != Some(0)
        ))
    }

    /// `rustlints.run_binary(repo, arch, ["verify_cohab_coverage"], ...)`: any failure to
    /// produce a complete record is itself the record (exit 2, FATAL), as in Python.
    fn binary_cohab(&self, a: &Value) -> Value {
        const NAME: &str = "verify_cohab_coverage";
        let attempt = || -> Result<Value> {
            let runner = self.shared.lint_runner()?;
            let repo = self.shared.repo.to_string_lossy().into_owned();
            let argv = crate::cli_check::brokered_lint(
                &self.shared.repo,
                vec![
                    runner,
                    "--root".into(),
                    repo.clone(),
                    "--binary-rules".into(),
                    NAME.into(),
                    "--arch".into(),
                    a["arch"].as_str().unwrap_or("").into(),
                    "--python".into(),
                    self.shared.python.clone(),
                ],
            )?;
            let cp = gate_command(&json!({
                "argv": argv,
                "cwd": repo, "root": self.root, "env": Value::Null, "timeout": Value::Null,
            }))?;
            if cp["returncode"] != 0 {
                let e = [&cp["stderr"], &cp["stdout"]]
                    .into_iter()
                    .filter_map(Value::as_str)
                    .find(|s| !s.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("shared scanner exited {}", cp["returncode"]));
                return Err(Error::new(e));
            }
            let records: Value = serde_json::from_str(cp["stdout"].as_str().unwrap_or(""))
                .map_err(|e| Error::new(e.to_string()))?;
            let only_ours = records
                .as_object()
                .is_some_and(|m| m.len() == 1 && m.contains_key(NAME));
            if !only_ours {
                return Err(Error::new(
                    "binary scanner returned incomplete or unexpected coverage",
                ));
            }
            let r = &records[NAME];
            let valid = r.as_object().is_some_and(|m| {
                m.len() == 3
                    && r["stdout"].is_string()
                    && r["stderr"].is_string()
                    && r["returncode"]
                        .as_i64()
                        .is_some_and(|c| (0..=3).contains(&c))
            });
            if !valid {
                return Err(Error::new(format!(
                    "invalid binary scanner record for {NAME}"
                )));
            }
            Ok(json!({"returncode": r["returncode"], "stdout": r["stdout"],
                      "stderr": r["stderr"], "timed_out": false}))
        };
        attempt().unwrap_or_else(|e| {
            json!({"returncode": 2, "stdout": "",
                   "stderr": format!("FATAL: vibeos-lint: {}", e.message), "timed_out": false})
        })
    }
}

impl Host for ChildHost {
    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
        match op {
            "gate_command" => gate_command(&a),
            "command" if self.reports => self.shared.parent_command(&a),
            "command" => Err(Error::new("gate build callback requires a reporter")),
            "gate_triage" => Ok(crate::verdict::classify(
                a["text"].as_str().unwrap_or(""),
                false,
                None,
                None,
                "",
                &crate::verdict::known_flakes(),
            )),
            "gate_scanner_error" => self.scanner_error(&a),
            "gate_source_inventory" => self.shared.python_fact(
                "source-lint inventory",
                "import json, sys\nfrom pathlib import Path\nfrom tests.qemu.cli import lints\n\
                 print(json.dumps([n for n, _, _ in lints.source_partition_specs(Path(sys.argv[1]), sys.argv[2])]))\n",
                &[&self.shared.repo.to_string_lossy(), a["arch"].as_str().unwrap_or("")],
            ),
            "gate_binary_cohab" => Ok(self.binary_cohab(&a)),
            other => Err(Error::new(format!("gate child has no host callback `{other}`"))),
        }
    }
}

/// Run one `gate_child_<operation>` on the calling thread: `gate._child`.
fn child(shared: &Arc<Shared>, operation: &str, reports: bool, arguments: Value) -> Result<Value> {
    let mut kwargs = json!({"env": shared.env, "python": shared.python});
    for (k, v) in arguments.as_object().into_iter().flatten() {
        kwargs[k] = v.clone();
    }
    let root = PathBuf::from(kwargs["root"].as_str().unwrap_or_default());
    let mut host = ChildHost {
        shared: shared.clone(),
        root,
        reports,
    };
    crate::gate_child::dispatch(
        &shared.repo,
        &json!({"op": format!("gate_child_{operation}"), "kwargs": kwargs}),
        &mut host,
    )
}

/// The gate's own `check` child (a lint partition, check-tooling or difftest), run once
/// outside a gate: `land`'s preflights (`gate._lint_once` / `_difftest_once`). Sharing the
/// call is what keeps a preflight from ever being stricter than the gate.
pub(crate) fn check_once(
    repo: &Path,
    env: &Environment,
    kind: &str,
    arch: &str,
    root: &Path,
) -> Result<Value> {
    let shared = Arc::new(Shared {
        repo: repo.to_owned(),
        python: crate::cli_tooling::wrapper_python(repo, env),
        env: env.clone(),
        run: Mutex::new(None),
        // `finalize` alone reads these two, and a check of its own has none.
        store: PathBuf::new(),
        started: std::time::SystemTime::now(),
    });
    child(
        &shared,
        "check",
        false,
        json!({"kind": kind, "arch": arch, "root": root}),
    )
}

/// The child a submitted task DTO names: `GateBindings.submit`'s table.
fn task(a: &Value) -> Result<(String, bool, Value)> {
    let kind = a["kind"].as_str().unwrap_or("");
    let lane = a["lane"].as_str().unwrap_or("");
    let root = &a["root"];
    let extra = a.get("extra").cloned().unwrap_or(Value::Null);
    let list = || match &extra {
        Value::Array(v) => json!(v),
        Value::Object(m) => json!(m.keys().collect::<Vec<_>>()),
        _ => json!([]),
    };
    Ok(match kind {
        "build" | "restage" => {
            let mut args = json!({"args": a["args"], "arch": lane,
                                  "defer_wow64": false, "restage": false});
            for (k, v) in extra.as_object().into_iter().flatten() {
                args[k] = v.clone();
            }
            ("build".into(), true, args)
        }
        "lane" | "retry" => match lane {
            "net" => ("net".into(), false, json!({"root": root})),
            l if l.starts_with("conf:") => (
                "conformance".into(),
                false,
                json!({"arch": &l[5..], "root": root}),
            ),
            l if l.starts_with("stor:") => (
                "stortest".into(),
                false,
                json!({"arch": &l[5..], "root": root}),
            ),
            crate::gate_child::LOADER_FAT_LANE => {
                ("loader_fat".into(), false, json!({"root": root}))
            }
            "arm64-fex" => (
                "fex_ladder".into(),
                false,
                json!({"root": root, "extra": list()}),
            ),
            l if crate::gate_run::payload_lane(l).is_some() => (
                "payload_lane".into(),
                false,
                json!({"root": root, "extra": list(), "lane": l,
                       "payload": crate::gate_run::payload_lane(l).map(|p| p.payload)}),
            ),
            l => (
                "smoke".into(),
                false,
                json!({"arch": l, "root": root, "extra": list()}),
            ),
        },
        "fexmedia" => ("fex_media".into(), false, json!({"root": root})),
        "payloadmedia" => (
            "payload_media".into(),
            false,
            json!({"root": root, "lane": lane,
                   "payload": crate::gate_run::payload_lane(lane)
                       .ok_or_else(|| Error::new(format!("payloadmedia for unknown lane {lane:?}")))?
                       .payload}),
        ),
        // `extra` carries the deferred stage's `unbuilt` arches (gate_run), which the lint
        // child hands to `check` so it can tell an unbuilt tree from a stale one.
        "lint" => (
            "check".into(),
            false,
            json!({"kind": "lint", "arch": lane, "root": root, "extra": extra}),
        ),
        "cohab" => ("cohab".into(), false, json!({"arch": lane, "root": root})),
        "tooling" => (
            "check".into(),
            false,
            json!({"kind": "tooling", "root": root}),
        ),
        "difftest" => (
            "check".into(),
            false,
            json!({"kind": "difftest", "root": root}),
        ),
        other => return Err(Error::new(format!("unknown gate task {other}"))),
    })
}

/// The coordinator's host: `GateBindings`.
struct GateHost {
    shared: Arc<Shared>,
    next: u64,
    tx: mpsc::Sender<(u64, std::result::Result<Value, String>)>,
    rx: mpsc::Receiver<(u64, std::result::Result<Value, String>)>,
    finished: BTreeMap<u64, std::result::Result<Value, String>>,
    threads: Vec<std::thread::JoinHandle<()>>,
    ladder_config: Option<Value>,
}

impl GateHost {
    fn submit(&mut self, a: &Value) -> Result<Value> {
        let (operation, reports, arguments) = task(a)?;
        self.next += 1;
        let token = self.next;
        let (shared, tx) = (self.shared.clone(), self.tx.clone());
        self.threads.push(std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                child(&shared, &operation, reports, arguments)
            }));
            let result = match result {
                Ok(Ok(v)) => Ok(v),
                Ok(Err(e)) => Err(format!("NativeError: {}", e.message)),
                Err(_) => Err("PanicException: gate child panicked".into()),
            };
            let _ = tx.send((token, result));
        }));
        Ok(json!(token))
    }

    /// Block until at least one of `tokens` is done; return every one that is.
    fn poll(&mut self, a: &Value) -> Result<Value> {
        let tokens: Vec<u64> = serde_json::from_value(a["tokens"].clone())?;
        loop {
            while let Ok((t, r)) = self.rx.try_recv() {
                self.finished.insert(t, r);
            }
            let ready: Vec<u64> = tokens
                .iter()
                .copied()
                .filter(|t| self.finished.contains_key(t))
                .collect();
            if !ready.is_empty() {
                return Ok(json!(ready
                    .into_iter()
                    .map(|t| match self.finished.remove(&t).unwrap() {
                        Ok(v) => json!({"token": t, "result": v}),
                        Err(e) => json!({"token": t, "error": e}),
                    })
                    .collect::<Vec<_>>()));
            }
            let (t, r) = self
                .rx
                .recv()
                .map_err(|_| Error::new("gate task channel closed"))?;
            self.finished.insert(t, r);
        }
    }

    /// `hostdisk.preflight`: refuse a gate on a host short of space, before any verdict.
    fn preflight(&mut self, a: &Value) -> Result<Value> {
        use vibeos_build::diskspace;
        let arches: Vec<String> = serde_json::from_value(a["arches"].clone()).unwrap_or_default();
        let repo = self.shared.repo.clone();
        let env = self.shared.env.clone();
        let rep = diskspace::probe(
            &diskspace::gate_paths(&repo, &arches),
            diskspace::MIN_FREE_BYTES,
        );
        let status = (|| -> Result<Value> {
            let hostlock = crate::cli_front::hostlock_dir(&env);
            let backing = Path::new(diskspace::BACKING_FILE);
            let paths =
                diskspace::volume_paths(&repo, &env, &crate::cli_front::temp_dir(&env), backing)?;
            diskspace::status(
                &hostlock.join("disk"),
                &hostlock,
                &diskspace::filesystems(&paths)?,
                &diskspace::backing_mounts(backing, &env)?,
                backing,
                None,
            )
        })();
        let status = status.map_err(|e| Error::new(format!("NativeError: {}", e.message)));
        let admission = diskspace::admission_lines(status, arches.len());
        let stale = stale_hooks(&repo);
        self.shared.with_run(|run| {
            if !stale.is_empty() {
                let detail = format!(
                    "installed git hooks differ from this tree's: {}",
                    stale.join(", ")
                );
                run.log(
                    &format!(
                        "WARNING: {detail}. Unless this batch changes them, install master's: \
                         `bash tools/install-git-hooks.sh` in a tree at master\n"
                    ),
                    None,
                )?;
                run.add(Stage::new("git-hooks", "warn", detail));
            }
            for line in &admission {
                run.log(&format!("{line}\n"), None)?;
            }
            if rep["ok"] == true {
                let smallest = rep["free"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(_, v)| v.as_u64())
                    .min()
                    .unwrap_or(0);
                let mut detail = format!("{} free", diskspace::human(smallest));
                if admission.iter().any(|l| l.contains("<< SHORT")) {
                    detail += "; admission headroom SHORT";
                }
                run.add(Stage::new("host-disk", "ok", detail));
                return Ok(json!(true));
            }
            let lines: Vec<String> =
                serde_json::from_value(rep["lines"].clone()).unwrap_or_default();
            for line in &lines {
                run.log(&format!("{line}\n"), None)?;
            }
            run.classification = "DISK_FULL".into();
            run.add(Stage::new(
                "host-disk",
                "fail",
                lines.first().cloned().unwrap_or_default(),
            ));
            run.log(
                "fix: reclaim space, then re-run. Note sccache evicts only entries in ITS OWN \
                 index, so a directory grown by an earlier server generation is invisible to it \
                 and is never reclaimed at any cap -- check the dir size against the cap the \
                 running server reports.\n",
                None,
            )?;
            Ok(json!(false))
        })
    }

    fn ladder(&mut self, a: &Value) -> Result<Value> {
        if self.ladder_config.is_none() {
            self.ladder_config = Some(self.shared.python_fact(
                "ladder config",
                "import json\nfrom tests.qemu.cli import ladder\nprint(json.dumps(ladder._config()))\n",
                &[],
            )?);
        }
        let lane = a["lane"].as_str().unwrap_or("");
        let mut kwargs = json!({"arch": lane, "config": self.ladder_config});
        if matches!(lane, "i386" | "amd64" | "arm64") {
            kwargs["media_rel"] =
                crate::cli_controller::arch_build(lane)?["boot_media_rel"].clone();
        }
        crate::ladder::dispatch(
            &self.shared.repo,
            &json!({"op": "ladder_gate_decision", "kwargs": kwargs}),
        )
    }

    fn tooling_waits(&self, a: &Value) -> Result<Value> {
        let arches: Vec<String> = serde_json::from_value(a["arches"].clone()).unwrap_or_default();
        for arch in arches {
            let canonical = vibeos_build::cli_canon::dispatch(
                &self.shared.repo,
                &json!({"op": "cli_canon_is_canonical", "kwargs": {
                    "env": self.shared.env,
                    "build": self.shared.repo.join(format!("build-{arch}")),
                }}),
            )?;
            if canonical != true {
                return Ok(json!(true));
            }
        }
        Ok(json!(false))
    }

    fn known_signatures(&mut self, a: &Value) -> Result<Value> {
        crate::first_attempt::known_context(&self.shared.repo, &self.shared.env, a)
    }
    fn stamp(&mut self, a: &Value) -> Result<Value> {
        let result = crate::gate_stamp::dispatch(
            &self.shared.repo,
            &json!({"op": "gate_stamp_write", "kwargs": {"arches": a["arches"], "built": a["built"], "gated": a["gated"],
                "named": self.shared.env.get(warmth::GATE_TREE)}}),
        )?;
        self.shared.with_run(|run| {
            if let Some(log) = result["log"].as_str().filter(|l| !l.is_empty()) {
                run.log(log, Some("stamp"))?;
            }
            if result["stage"].is_object() {
                run.add_value(result["stage"].clone());
            }
            Ok(Value::Null)
        })
    }
}

impl Host for GateHost {
    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
        match op {
            "gate_task_submit" => self.submit(&a),
            "gate_task_poll" => self.poll(&a),
            "gate_preflight" => self.preflight(&a),
            "gate_tree_state" => crate::gate_stamp::dispatch(
                &self.shared.repo,
                &json!({"op": "gate_stamp_state", "kwargs": {}}),
            ),
            "gate_kmtest" => child(
                &self.shared,
                "kmtest",
                false,
                json!({"arches": a["arches"]}),
            ),
            "gate_ladder" => self.ladder(&a),
            "gate_tooling_waits" => self.tooling_waits(&a),
            "gate_stamp" => self.stamp(&a),
            "gate_known_signatures" => self.known_signatures(&a),
            "print" => {
                let text = a["text"].as_str().unwrap_or("");
                if a["stderr"] == true {
                    eprintln!("{text}");
                } else {
                    println!("{text}");
                }
                Ok(Value::Null)
            }
            "stage" => self.shared.with_run(|r| {
                r.add_value(a);
                Ok(Value::Null)
            }),
            "log" => self.shared.with_run(|r| {
                r.log(a["text"].as_str().unwrap_or(""), a["header"].as_str())?;
                Ok(Value::Null)
            }),
            "get_run" => self.shared.with_run(|r| {
                let mut state = r.state();
                state["dir"] = json!(r.dir);
                Ok(state)
            }),
            "set_run" => self.shared.with_run(|r| {
                update(r, &a);
                let mut state = r.state();
                state["dir"] = json!(r.dir);
                Ok(state)
            }),
            "finalize" => {
                let mut guard = self
                    .shared
                    .run
                    .lock()
                    .map_err(|_| Error::new("gate run lock poisoned"))?;
                let mut run = guard.take().ok_or("run finalized twice")?;
                update(&mut run, &a);
                drop(guard);
                if crate::store_gc::collected_since(&self.shared.store, self.shared.started) {
                    run.add(Stage::new(
                        "store-gc",
                        "ok",
                        "the store was collected during this gate; its builds may have waited (their logs say why)",
                    ));
                } else {
                    run.add(crate::store_gc::stage(&self.shared.store));
                }
                Ok(json!(run.finalize(&self.shared.repo)?))
            }
            "command" => self.shared.parent_command(&a),
            other => Err(Error::new(format!("gate has no host callback `{other}`"))),
        }
    }
}

fn update(run: &mut Run, a: &Value) {
    if let Some(c) = a.get("classification") {
        run.classification = c.as_str().unwrap_or("").into();
    }
    if let Some(v) = a.get("verdict").and_then(Value::as_str) {
        run.set_verdict(v);
    }
    for (k, v) in a
        .get("extra")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        run.extra[k] = v.clone();
    }
}

/// The store this gate's builds use, which is the one to collect after it.
pub(crate) fn store_of(env: &Environment, args: &Value) -> PathBuf {
    match args["artifact_store"].as_str().filter(|s| !s.is_empty()) {
        Some(named) => PathBuf::from(named),
        None => cli_build_entry::default_store(&json!({"env": env, "home": env.get("HOME")})),
    }
}

/// `vibeos-cli gate`.
pub fn gate(repo: &Path, env: &Environment, args: &Value) -> Result<u8> {
    let raw = args["arches"].as_str().unwrap_or("");
    let label = crate::gate_run::arches(raw)?.join("+");
    let run = Run::new("gate", &label)?;
    let run_dir = run.dir.clone();
    let store = store_of(env, args);
    let (tx, rx) = mpsc::channel();
    let mut env = env.clone();
    env.remove(warmth::GATE_TREE);
    match warmth::worktree_tree(repo) {
        Ok(tree) => {
            env.insert(warmth::GATE_TREE.into(), warmth::gate_tree(repo, &tree));
        }
        Err(e) => eprintln!("[gate] no name for the source tree, so each lane asks git itself: {e}"),
    }
    let env = &env;
    let shared = Arc::new(Shared {
        repo: repo.to_owned(),
        python: crate::cli_tooling::wrapper_python(repo, env),
        env: env.clone(),
        run: Mutex::new(Some(run)),
        store: store.clone(),
        started: std::time::SystemTime::now(),
    });
    let mut host = GateHost {
        shared: shared.clone(),
        next: 0,
        tx,
        rx,
        finished: BTreeMap::new(),
        threads: Vec::new(),
        ladder_config: None,
    };
    let options: serde_json::Map<String, Value> = args
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.get("callable").is_none())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let result = crate::gate_run::dispatch(
        repo,
        &json!({"op": "gate_run", "kwargs": {"args": options, "run_dir": run_dir}}),
        &mut host,
    );
    // The pool drains before the verdict returns (`pool.shutdown(wait=True)`).
    for t in std::mem::take(&mut host.threads) {
        let _ = t.join();
    }
    let verdict = match result {
        Ok(v) => Ok(v.as_u64().unwrap_or(1) as u8),
        Err(error) => {
            let unfinished = shared.run.lock().ok().and_then(|mut g| g.take());
            if let Some(mut run) = unfinished {
                run.classification = "GATE_ERROR".into();
                run.log(
                    &format!("{}\n", error.message),
                    Some("gate coordinator failed"),
                )?;
                let mut stage = Stage::new("gate-coordinator", "fail", error.message.clone());
                stage.exit = 1;
                run.add(stage);
                run.finalize(repo)?;
            }
            Err(error)
        }
    };
    // Green or red: the verdict and the stamp are written, and its builds started none.
    crate::store_gc::after_gate(repo, &store, &run_dir.join("full.log"));
    verdict
}

/// The hooks in `tools/git-hooks` whose installed copy is missing or different. The copies are
/// shared by every worktree and nothing refreshes them: a four-day-old pre-push refused a
/// green batch (2026-12-23). Only a warning, since a batch that changes a hook differs until
/// it has landed.
fn stale_hooks(repo: &Path) -> Vec<String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "hooks"])
        .current_dir(repo)
        .output();
    let installed = match out {
        Ok(o) if o.status.success() => repo.join(String::from_utf8_lossy(&o.stdout).trim()),
        _ => return Vec::new(),
    };
    let ours = std::fs::read_dir(repo.join("tools/git-hooks"));
    let mut stale: Vec<String> = ours
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            std::fs::read(e.path()).ok() != std::fs::read(installed.join(e.file_name())).ok()
        })
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    stale.sort();
    stale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_named_on_the_command_line_is_the_one_collected_after_the_gate() {
        let env = Environment::from([("HOME".into(), "/h".into()), ("VIBEOS_ARTIFACT_STORE_ROOT".into(), "/env".into())]);
        assert_eq!(store_of(&env, &json!({"artifact_store": "/named"})), Path::new("/named"));
        assert_eq!(store_of(&env, &json!({"artifact_store": null})), Path::new("/env"));
        let home = Environment::from([("HOME".into(), "/h".into())]);
        assert_eq!(store_of(&home, &json!({})), Path::new("/h/vibeos-artifact-store"));
    }

    #[test]
    fn hooks_that_are_missing_or_old_are_named() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let git = |args: &[&str]| {
            let mut c = std::process::Command::new("git");
            assert!(c.args(args).current_dir(repo).status().unwrap().success());
        };
        git(&["init", "-q"]);
        git(&["config", "core.hooksPath", "installed"]);
        assert!(
            stale_hooks(repo).is_empty(),
            "a tree without hooks of its own"
        );
        for d in ["tools/git-hooks", "installed"] {
            std::fs::create_dir_all(repo.join(d)).unwrap();
        }
        for (hook, copy) in [
            ("pre-push", Some("old")),
            ("pre-commit", Some("new")),
            ("post-checkout", None),
        ] {
            std::fs::write(repo.join("tools/git-hooks").join(hook), "new").unwrap();
            if let Some(text) = copy {
                std::fs::write(repo.join("installed").join(hook), text).unwrap();
            }
        }
        assert_eq!(stale_hooks(repo), ["post-checkout", "pre-push"]);
    }

    fn t(v: Value) -> (String, bool, Value) {
        task(&v).unwrap()
    }

    #[test]
    fn each_task_dto_names_the_child_python_would_have_run() {
        let r = json!("/r");
        let (op, reports, a) = t(
            json!({"kind":"build","lane":"amd64","root":r,"args":{"clean":true},
                                         "extra":{"defer_wow64":true}}),
        );
        assert_eq!((op.as_str(), reports), ("build", true));
        assert_eq!(a["defer_wow64"], true);
        assert_eq!(a["restage"], false);
        assert_eq!(a["args"]["clean"], true);
        assert_eq!(
            t(json!({"kind":"retry","lane":"conf:arm64","root":r})).2["arch"],
            "arm64"
        );
        assert_eq!(
            t(json!({"kind":"lane","lane":"stor:i386","root":r})).0,
            "stortest"
        );
        assert_eq!(t(json!({"kind":"lane","lane":"net","root":r})).0, "net");
        assert_eq!(
            t(json!({"kind":"lane","lane":"loader-fat:amd64-bios","root":r})).0,
            "loader_fat"
        );
        let (op, reports, a) = t(json!({"kind":"lane","lane":"i386","root":r,"extra":["--x"]}));
        assert_eq!(
            (op.as_str(), reports, a["extra"].clone()),
            ("smoke", false, json!(["--x"]))
        );
        // Python's `list(extra)` of a dict is its keys.
        assert_eq!(
            t(json!({"kind":"lane","lane":"arm64-fex","root":r,"extra":{"a":1}})).2["extra"],
            json!(["a"])
        );
        assert_eq!(
            t(json!({"kind":"tooling","lane":"","root":r})).2["kind"],
            "tooling"
        );
        let (op, _, a) = t(json!({"kind":"lint","lane":"source-deferred","root":r,
                                  "extra":{"unbuilt":["amd64"]}}));
        assert_eq!((op.as_str(), a["extra"]["unbuilt"].clone()), ("check", json!(["amd64"])));
        assert_eq!(
            t(json!({"kind":"difftest","lane":"","root":r})).2["kind"],
            "difftest"
        );
        assert_eq!(
            t(json!({"kind":"lint","lane":"amd64","root":r})).2["kind"],
            "lint"
        );
        assert_eq!(
            t(json!({"kind":"cohab","lane":"amd64","root":r})).0,
            "cohab"
        );
        assert_eq!(
            t(json!({"kind":"fexmedia","lane":"","root":r})).0,
            "fex_media"
        );
        assert!(task(&json!({"kind":"bogus"})).is_err());
    }
}
