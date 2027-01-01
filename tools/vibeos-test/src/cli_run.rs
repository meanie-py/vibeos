//! A native `Run`: one command's artifact dir, stages, verdict, summary.json, ledger line
//! and rendered summary, for commands the native front door runs whole. It sequences the
//! same `cli_artifacts` operations the Python `Run` calls, so a native run's artifacts are
//! indistinguishable from a Python one's.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::Instant,
};
use vibeos_build::{cli_artifacts, Result};

/// One stage of a run, field for field the Python `Stage` dataclass.
pub struct Stage {
    pub name: String,
    pub exit: i64,
    pub seconds: f64,
    pub status: &'static str,
    pub detail: String,
    pub salient: Vec<String>,
}

impl Stage {
    pub fn new(name: &str, status: &'static str, detail: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            exit: 0,
            seconds: 0.0,
            status,
            detail: detail.into(),
            salient: Vec::new(),
        }
    }
    pub fn salient(mut self, lines: Vec<String>) -> Self {
        self.salient = lines;
        self
    }
    fn value(&self) -> Value {
        json!({"name": self.name, "exit": self.exit, "seconds": self.seconds,
               "status": self.status, "detail": self.detail, "salient": self.salient})
    }
}

/// The worktree this process serves, set once by the front door, so every run records the
/// commit it STARTED from. Unset (unit tests), a run records only the state it ended in.
static REPO: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
pub fn serve(repo: &Path) {
    let _ = REPO.set(repo.to_owned());
}

pub struct Run {
    command: String,
    arch: String,
    pub dir: PathBuf,
    start: Instant,
    verdict: String,
    pub classification: String,
    stages: Vec<Value>,
    pub extra: Value,
    command_timings: Vec<Value>,
    /// Until the verdict is written, a signal turns the marker into STOPPED.
    armed: crate::stopped::Armed,
}

impl Run {
    /// Create the artifact dir under VIBEOS_ARTIFACT_ROOT (default /tmp/vibeos-cli), with
    /// the INCOMPLETE marker a killed run leaves behind.
    pub fn new(command: &str, arch: &str) -> Result<Self> {
        let root =
            std::env::var("VIBEOS_ARTIFACT_ROOT").unwrap_or_else(|_| "/tmp/vibeos-cli".into());
        let created = cli_artifacts::create(&json!({
            "artifact_root": root, "command": command, "arch": arch,
            "owner": std::process::id(), "repo": REPO.get(),
        }))?;
        let dir = PathBuf::from(created["dir"].as_str().unwrap_or_default());
        Ok(Self {
            armed: crate::stopped::arm(&dir),
            command: command.into(),
            arch: arch.into(),
            dir,
            start: Instant::now(),
            verdict: "OK".into(),
            classification: String::new(),
            stages: Vec::new(),
            extra: json!({}),
            command_timings: Vec::new(),
        })
    }

    /// The seconds since the run began that no stage has.
    pub fn unassigned(&self) -> f64 {
        let had: f64 = self
            .stages
            .iter()
            .filter_map(|s| s["seconds"].as_f64())
            .sum();
        (self.start.elapsed().as_secs_f64() - had).max(0.0)
    }

    /// Record a stage; a `fail` makes the run FAIL, a `warn` makes an OK run WARN.
    pub fn add(&mut self, stage: Stage) {
        self.add_value(stage.value());
    }

    /// Record a stage sent as JSON (a controller's `stage` callback), with the Python
    /// dataclass's defaults for any field it leaves out.
    pub fn add_value(&mut self, mut value: Value) {
        let defaults = json!({"exit": 0, "seconds": 0.0, "status": "ok", "detail": "",
                              "salient": []});
        for (k, v) in defaults.as_object().into_iter().flatten() {
            if value.get(k).is_none() {
                value[k] = v.clone();
            }
        }
        self.verdict = cli_artifacts::dispatch(
            Path::new("."),
            &json!({"op": "cli_artifacts_stage_verdict",
                    "kwargs": {"verdict": self.verdict, "stage": value}}),
        )
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "FAIL".into());
        self.stages.push(value);
    }

    /// The run's start on the monotonic clock `Now` reads, which command timings are
    /// measured against (Python's `Run.start`).
    pub fn run_start(&self) -> f64 {
        crate::hostlock::Now::read().mono - self.start.elapsed().as_secs_f64()
    }

    /// Timing records from commands run elsewhere on the run's behalf (a native runner).
    pub fn add_timings(&mut self, timings: Vec<Value>) {
        self.command_timings.extend(timings);
    }

    pub fn verdict(&self) -> &str {
        &self.verdict
    }

    pub fn set_verdict(&mut self, verdict: &str) {
        self.verdict = verdict.into();
    }

    /// Append to full.log, under a `=== header ===` line when one is given.
    pub fn log(&self, text: &str, header: Option<&str>) -> Result<()> {
        cli_artifacts::dispatch(
            Path::new("."),
            &json!({"op": "cli_artifacts_log",
                    "kwargs": {"dir": self.dir, "text": text, "header": header}}),
        )?;
        Ok(())
    }

    /// Run one external command under the run: complete logs in the artifact dir, a timing
    /// record for the summary, and the result fields a controller's `command` callback gets.
    pub fn command(&mut self, repo: &Path, arguments: &Value) -> Result<Value> {
        let run_start = self.run_start();
        let mut request = json!({"dir": self.dir, "repo": repo, "argv": arguments["argv"],
            "cwd": arguments["cwd"].as_str().map_or(repo.display().to_string(), str::to_owned),
            "env": arguments["env"], "stage": arguments["stage"],
            "timeout": arguments["timeout"], "load_scaled": arguments["load_scaled"],
            "run_start": run_start});
        if let Some((hold, note)) = crate::vm_memory::command_hold(&request["env"]) {
            request["hold"] = json!(hold);
            request["slot_note"] = json!(note);
        }
        if request["env"].is_null() {
            request.as_object_mut().unwrap().remove("env");
        }
        let result = cli_artifacts::command(&request)?;
        self.command_timings.push(result["timing"].clone());
        Ok(
            json!({"returncode": result["returncode"], "stdout": result["stdout"],
                  "stderr": result["stderr"], "timed_out": result["timed_out"]}),
        )
    }

    pub fn state(&self) -> Value {
        json!({"command": self.command, "arch": self.arch, "verdict": self.verdict,
               "classification": self.classification, "stages": self.stages,
               "extra": self.extra, "door": "native"})
    }

    /// Write summary.json, append the outcome ledger (best effort, as in Python: telemetry
    /// may fail, publication may not), print the rendered summary, and return the exit code.
    pub fn finalize(self, repo: &Path) -> Result<u8> {
        let elapsed = self.start.elapsed().as_secs_f64();
        let farm = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("vibeos-flake-farm");
        let state = self.state();
        drop(self.armed);
        let result = cli_artifacts::finalize(&json!({
            "dir": self.dir, "repo": repo, "farm": farm, "state": state,
            "command_timings": self.command_timings, "elapsed": elapsed,
        }))?;
        let env: BTreeMap<String, String> = std::env::vars().collect();
        let context = crate::cli_report::ledger_context(Some(repo), &result["summary"]);
        let _ = cli_artifacts::ledger(
            Some(repo),
            &env,
            &json!({"cmd": self.command, "arch": self.arch, "verdict": self.verdict,
                    "classification": self.classification,
                    "duration_ms": (elapsed * 1000.0) as u64, "extra": context}),
        );
        print!("{}", result["output"].as_str().unwrap_or(""));
        Ok(result["code"].as_u64().unwrap_or(1) as u8)
    }
}
