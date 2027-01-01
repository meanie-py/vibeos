//! Gate composition. The transport owns external task handles; native code owns all
//! dependencies, retries, verdict aggregation and permission to publish a stamp.
use crate::{
    callback::Host,
    gate_child::{LOADER_FAT_LANE, NOLOGON_LANE},
    Error, Result,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v[k].as_str().unwrap_or(d)
}
pub fn arches(raw: &str) -> Result<Vec<String>> {
    let mut out = vec![];
    for a in raw.split(',').map(str::trim).filter(|a| !a.is_empty()) {
        let a = match a {
            "amd64-uefi" | "amd64-bios" => "amd64",
            "i386-uefi" => "i386",
            a => a,
        };
        vibeos_build::arch(a)?;
        if !out.iter().any(|s| s == a) {
            out.push(a.to_string())
        }
    }
    if out.is_empty() {
        // The gate BUILDS every arch (vibeos_build::ARCHES): build-i386 feeds amd64's
        // SysWOW64, the FEX media and the 32-bit payload lanes. It BOOTS only the gate arches
        // (`boot_arches`): i386 is a build arch, not a boot arch (x64-primary-plan.md, cut
        // step 4).
        out = vibeos_build::ARCHES.iter().map(|s| s.to_string()).collect()
    }
    Ok(out)
}
/// The requested arches the gate boots lanes for: those in `tools/gate-arches.txt`. The rest
/// are built (and linted) only.
pub fn boot_arches(requested: &[String]) -> Vec<String> {
    let boot = vibeos_build::gate_arches();
    requested
        .iter()
        .filter(|a| boot.contains(&a.as_str()))
        .cloned()
        .collect()
}
pub const RETRYABLE: &[&str] = &[
    "KNOWN_FLAKE",
    "FLAKY",
    "LAUNCH_FAIL",
    "NET_FLAKE",
    "HOST_STARVED",
    // The connection to the guest's serial port broke, and its serial shows no crash.
    "SERIAL_LOST",
    // A payload whose only extra failed checks have a `repeat` row (payload.rs, grade_lines).
    "KNOWN_FAULT",
    "CONFORMANCE_RED",
    // The guest was graded; the harness could not prove its VM stopped.
    "VM_CLEANUP_FAIL",
];
/// The arm64 FEX ladder lane (gate_child::fex_ladder) and the builds its media is mastered from.
pub const FEX_LANE: &str = "arm64-fex";
/// The lint lane (`check --scope store-owners`) that reads every store reference once, for all
/// arches, after the last build has written its own; the arch lints then go by the owners list.
pub const OWNERS_LANE: &str = "store-owners";
pub const FEX_NEEDS: &[&str] = &["i386", "amd64", "arm64"];
/// The 32-bit user-mode lanes that replace booting the i386 kernel (x64-primary-plan.md, Cut
/// plan P1/P2): each a payload on amd64 media remastered from the gate's own build
/// (gate_child::payload_media), booted IN PARALLEL with the other lanes (gate_child::
/// payload_lane). They need build-i386 (their guests) and build-amd64 (the image).
pub struct PayloadLane {
    /// The gate's lane key, and `VIBEOS_GATE_<KEY>` (upper case, `-` as `_`) overrides its
    /// schedule: `always` or `never`.
    pub lane: &'static str,
    pub stage: &'static str,
    pub payload: &'static str,
    /// How often it runs. appstorm32's sweep boots ~22 minutes against ~4 for every other lane
    /// (gate 20261220-172256-jE3pw8: 1308 s), far over the ~3 a gate may grow, so it is daily.
    pub period_secs: u64,
    /// A lane this one makes way for: due in the same gate, it waits for the next, so that one
    /// gate does not pay for both.
    pub after: Option<&'static str>,
}
pub const PAYLOAD_LANES: &[PayloadLane] = &[
    PayloadLane {
        lane: "appstorm32",
        stage: "appstorm32:amd64",
        payload: "appstorm32",
        period_secs: 24 * 3600,
        after: None,
    },
    PayloadLane {
        lane: "wow64-wine",
        stage: "wow64-wine:amd64",
        payload: "wow64winetest",
        period_secs: 24 * 3600,
        after: None,
    },
    // Its subtests that take minutes each: an 11-minute lane of their own.
    PayloadLane {
        lane: "wow64-wine-slow",
        stage: "wow64-wine-slow:amd64",
        payload: "wow64winetest-slow",
        period_secs: 24 * 3600,
        after: Some("wow64-wine"),
    },
    // Wine's 64-bit C runtime tests; wow64-wine runs the 32-bit ones.
    PayloadLane {
        lane: "crt-wine",
        stage: "crt-wine:amd64",
        payload: "crtwinetest",
        period_secs: 24 * 3600,
        after: None,
    },
];
pub const PAYLOAD_LANE_NEEDS: &[&str] = &["i386", "amd64"];
pub fn payload_lane(lane: &str) -> Option<&'static PayloadLane> {
    PAYLOAD_LANES.iter().find(|p| p.lane == lane)
}
/// Where gate_child::payload_lane records a lane's last green run, per worktree: a lane runs
/// when that is older than its period (a red run keeps it due).
pub fn payload_ledger(lane: &str) -> String {
    format!(".cache/{lane}-last-green.json")
}
pub fn payload_override_var(lane: &str) -> String {
    format!("VIBEOS_GATE_{}", lane.to_uppercase().replace('-', "_"))
}
/// Why a gate of `requested` cannot run `p` although its override says "always". Dropping the
/// lane quietly let a gate read as that lane's green verdict (wow64-wine, 2026-12-21).
pub fn payload_refused(p: &PayloadLane, mode: &str, requested: &[String]) -> Option<String> {
    let full = PAYLOAD_LANE_NEEDS.iter().all(|a| requested.iter().any(|r| r == a));
    (mode == "always" && !full).then(|| {
        format!(
            "{}=always, but this lane needs the media of {}: add --arch {}",
            payload_override_var(p.lane),
            PAYLOAD_LANE_NEEDS.join(" and "),
            PAYLOAD_LANE_NEEDS.join(",")
        )
    })
}
/// Whether this gate runs `p`, and why not when it doesn't.
pub fn payload_due(repo: &Path, p: &PayloadLane, mode: &str, now: u64) -> (bool, String) {
    let var = payload_override_var(p.lane);
    match mode {
        "always" => return (true, String::new()),
        "never" => return (false, format!("{var}=never")),
        _ => {}
    }
    let last = fs::read(repo.join(payload_ledger(p.lane)))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    let Some(at) = last.as_ref().and_then(|v| v["at"].as_u64()) else {
        return (true, String::new());
    };
    let age = now.saturating_sub(at);
    if age >= p.period_secs {
        return (true, String::new());
    }
    (
        false,
        format!(
            "scheduled lane: last green {:.1}h ago ({}); due again in {:.1}h, or now with {var}=always",
            age as f64 / 3600.,
            last.as_ref().and_then(|v| v["run"].as_str()).unwrap_or("?"),
            (p.period_secs - age) as f64 / 3600.
        ),
    )
}
/// Why `p`, though due, waits for the next gate: this one already runs the lane it comes after.
pub fn payload_waits(p: &PayloadLane, mode: &str, running: &[&PayloadLane]) -> Option<String> {
    let first = p.after.filter(|a| mode != "always" && running.iter().any(|r| r.lane == *a))?;
    Some(format!(
        "due, but {first} runs in this gate: next gate, or now with {}=always",
        payload_override_var(p.lane)
    ))
}
pub fn retryable(cls: &str, summary: &Value) -> bool {
    RETRYABLE.contains(&cls)
        || (cls == "HANG_TIMEOUT"
            && summary["hang_kind"] == "slow"
            && summary["wedge_confirmed"] != true)
}
/// Whether attempt `next` of a lane that failed as `cls` waits until the gate's other lanes are
/// done. A rerun used to always wait, so a lane failing early still added its whole length to
/// the end of the gate (conformance:i386, about 250 s, batch 513). It now starts at once, except
/// where a busy machine is itself the cause: a starved lane never got its slot, and a failure
/// under load (the net suite, a guest still printing at its deadline) keeps its last attempt for
/// a quiet machine.
pub fn retry_waits(cls: &str, next: usize, retries: usize) -> bool {
    cls == "HOST_STARVED" || (matches!(cls, "NET_FLAKE" | "HANG_TIMEOUT") && next > retries)
}
/// A lane whose serial line broke is repeated once. Broken again, it stays red: that is no
/// longer a rare accident of the host. Nor does a known fault get more than one repeat.
pub fn lost_again(first: &str, last: &str, next: usize) -> bool {
    next > 2 && (first == "SERIAL_LOST" && last == "SERIAL_LOST" || first == "KNOWN_FAULT")
}
#[derive(Clone)]
struct Task {
    kind: String,
    lane: String,
    attempt: usize,
}
struct Gate<'a> {
    host: &'a mut dyn Host,
    /// The requested arches that boot lanes (`boot_arches`).
    boot: BTreeSet<String>,
    args: Value,
    root: String,
    pending: BTreeMap<u64, Task>,
    class: String,
    failed: bool,
    stages: Vec<Value>,
    results: BTreeMap<String, Value>,
    built: BTreeSet<String>,
    ladder: BTreeMap<String, Value>,
    lint: BTreeMap<String, bool>,
    cohab: BTreeMap<String, bool>,
    tooling: bool,
    difftest: bool,
    do_lint: bool,
    do_build: bool,
    net: bool,
    conf: bool,
    stor: bool,
    diff_started: bool,
    dependencies: BTreeSet<String>,
    ready: BTreeSet<String>,
    // `ladder:arm64-fex`: required whenever the gate builds all three arches, because its
    // media takes guests from build-i386 and build-amd64 as well as build-arm64.
    fex: bool,
    fex_started: bool,
    // Its media step builds FEX at the repo root, so it holds the deferred source lint back
    // like a build does.
    fex_media_pending: bool,
    // PAYLOAD_LANES due in this gate (each required for the stamp). Their media steps build
    // payload binaries in the tree, so they hold the deferred source lint back too.
    payload_lanes: Vec<&'static PayloadLane>,
    payload_started: bool,
    payload_media_pending: usize,
}
impl Gate<'_> {
    fn stage(
        &mut self,
        name: &str,
        status: &str,
        detail: String,
        code: i64,
        seconds: f64,
        salient: Vec<String>,
    ) -> Result<()> {
        let st = json!({"name":name,"status":status,"detail":detail,"exit":code,"seconds":seconds,"salient":salient});
        if status == "fail" {
            self.failed = true;
        }
        self.host.call("stage", st.clone())?;
        self.stages.push(st);
        Ok(())
    }
    fn classification(&mut self, c: &str) -> Result<()> {
        if self.class.is_empty() && !c.is_empty() {
            self.class = c.to_owned();
            self.host.call("set_run", json!({"classification":c}))?;
        }
        Ok(())
    }
    fn submit(&mut self, kind: &str, lane: &str, attempt: usize, extra: Value) -> Result<()> {
        let folder = if attempt > 1 {
            format!("smoke-{}-r{}", lane.replace(':', "-"), attempt - 1)
        } else {
            match kind {
                "lane" => {
                    if lane.starts_with("conf:")
                        || lane.starts_with("stor:")
                        || lane == LOADER_FAT_LANE
                    {
                        format!("{}-a1", lane.replace(':', "-"))
                    } else {
                        format!("smoke-{lane}-a1")
                    }
                }
                "lint" => format!("lint-{lane}"),
                // One per payload lane: they run at once.
                "payloadmedia" => format!("payloadmedia-{lane}"),
                "cohab" => format!("cohab-{lane}"),
                other => other.into(),
            }
        };
        let extra = if matches!(kind, "lane" | "retry")
            && lane != "net"
            && lane != LOADER_FAT_LANE
            && !lane.starts_with("conf:")
            && !lane.starts_with("stor:")
        {
            let mut flags = vec![json!("--no-net"), json!("--smp"), json!("2")];
            flags.extend(extra.as_array().cloned().unwrap_or_default());
            json!(flags)
        } else {
            extra
        };
        let id=self.host.call("gate_task_submit",json!({"kind":kind,"lane":lane,"root":format!("{}/{folder}",self.root),"args":self.args,"extra":extra}))?.as_u64().ok_or("invalid gate task token")?;
        self.pending.insert(
            id,
            Task {
                kind: kind.into(),
                lane: lane.into(),
                attempt,
            },
        );
        Ok(())
    }
    /// Run `lane` again if its last attempt left it red and a retry may fix that. While the
    /// gate is `busy`, not when the retry is one that waits (`retry_waits`).
    fn retry(&mut self, lane: &str, retries: usize, busy: bool) -> Result<()> {
        let r = &self.results[lane];
        let next = r["attempts"].as_u64().unwrap_or(1) as usize + 1;
        let class = r["last_classification"].as_str().unwrap_or(s(r, "classification", ""));
        if r["ok"] == true
            || r["retryable"] != true
            || next > retries + 1
            || lost_again(s(r, "classification", ""), class, next)
            || (busy && retry_waits(class, next, retries))
        {
            return Ok(());
        }
        let extra = self.ladder.get(lane).cloned().unwrap_or(json!([]));
        self.submit("retry", lane, next, extra)
    }
    /// Record a retry's result. A lane red to the end reports its FIRST failure, and one that
    /// recovers or turns into a failure no retry may touch keeps the first beside the new.
    fn retried(&mut self, t: &Task, mut r: Value) -> Result<()> {
        let previous = self
            .results
            .get_mut(&t.lane)
            .ok_or("retry without first attempt")?;
        if previous.get("first_attempt").is_none() {
            previous["first_attempt"] = crate::first_attempt::record(previous);
        }
        if r["ok"] != true && r["retryable"] == true {
            previous["attempts"] = json!(t.attempt);
            previous["last_classification"] = r["classification"].clone();
            previous["last_run_dir"] = r["run_dir"].clone();
            return Ok(());
        }
        r["attempts"] = json!(t.attempt);
        r["arch"] = json!(t.lane);
        if r["ok"] == true {
            r["recovered"] = json!(true);
        }
        r["first_classification"] = previous["classification"].clone();
        r["first_attempt"] = previous["first_attempt"].clone();
        self.results.insert(t.lane.clone(), r);
        Ok(())
    }
    fn launch(&mut self, arch: &str) -> Result<()> {
        self.ready.insert(arch.into());
        if self.do_lint && !self.diff_started && self.dependencies.is_subset(&self.ready) {
            self.submit("difftest", "", 1, Value::Null)?;
            self.diff_started = true;
        }
        if !self.boot.contains(arch) {
            self.stage(
                &format!("smoke:{arch}"),
                "skip",
                "build-only arch: built for WoW64/FEX/payloads, not booted (x64-primary-plan.md D1, cut step 4)".into(),
                0,
                0.,
                vec![],
            )?;
        } else {
            self.boot_lanes(arch)?;
        }
        self.after_build(arch)
    }
    fn boot_lanes(&mut self, arch: &str) -> Result<()> {
        let (extra, staged, why) = if let Some(v) = self.ladder.get(arch) {
            (v.clone(), None, String::new())
        } else {
            let d = self.host.call("gate_ladder", json!({"lane":arch}))?;
            let v = d[0].clone();
            let staged = d[1].as_bool().unwrap_or(false);
            let why = d[2].as_str().unwrap_or("").into();
            self.ladder.insert(arch.into(), v.clone());
            (v, Some(staged), why)
        };
        if let Some(staged) = staged {
            self.stage(
                &format!("ladder:{arch}"),
                if staged { "ok" } else { "skip" },
                why,
                0,
                0.,
                vec![],
            )?;
        }
        self.submit("lane", arch, 1, extra)?;
        if arch == "amd64" {
            if self.net {
                self.submit("lane", "net", 1, json!([]))?;
            }
            self.submit("lane", "amd64-bios", 1, json!([]))?;
            self.submit("lane", NOLOGON_LANE, 1, json!([]))?;
            self.submit("lane", LOADER_FAT_LANE, 1, json!([]))?;
        }
        if self.conf {
            self.submit("lane", &format!("conf:{arch}"), 1, json!([]))?;
        }
        if self.stor {
            self.submit("lane", &format!("stor:{arch}"), 1, json!([]))?;
        }
        Ok(())
    }
    fn after_build(&mut self, arch: &str) -> Result<()> {
        if self.fex && !self.fex_started && FEX_NEEDS.iter().all(|a| self.ready.contains(*a)) {
            self.fex_started = true;
            self.fex_media_pending = true;
            self.ladder.insert(FEX_LANE.into(), json!(["--ladder"]));
            self.submit("fexmedia", FEX_LANE, 1, Value::Null)?;
        }
        if !self.payload_lanes.is_empty()
            && !self.payload_started
            && PAYLOAD_LANE_NEEDS.iter().all(|a| self.ready.contains(*a))
        {
            self.payload_started = true;
            for p in self.payload_lanes.clone() {
                self.payload_media_pending += 1;
                self.submit("payloadmedia", p.lane, 1, Value::Null)?;
            }
        }
        if self.do_lint {
            self.submit("lint", arch, 1, Value::Null)?;
            if self.do_build {
                self.submit("cohab", arch, 1, Value::Null)?;
            }
        }
        Ok(())
    }
    fn collect_check(&mut self, t: &Task, r: &Value) -> Result<()> {
        let ok = r["ok"] == true;
        let label = &t.kind;
        let cls = s(
            r,
            "classification",
            match label.as_str() {
                "lint" => "LINT_FAIL",
                "cohab" => "COHAB_FAIL",
                "tooling" => "TOOLING_FAIL",
                _ => "DIFFTEST_FAIL",
            },
        );
        let name = if matches!(label.as_str(), "lint" | "cohab") {
            format!("{label}:{}", t.lane)
        } else {
            label.clone()
        };
        let detail = if ok {
            match label.as_str() {
                "lint" => "check --strict clean",
                "cohab" => "flipped modules fully covered",
                "tooling" => "check-tooling clean",
                _ => "difftest clean",
            }
            .into()
        } else {
            format!("{label} failed (exit {})", r["exit"])
        };
        self.stage(
            &name,
            if ok { "ok" } else { "fail" },
            detail,
            r["exit"].as_i64().unwrap_or(0),
            r["seconds"].as_f64().unwrap_or(0.),
            if ok {
                vec![]
            } else {
                vec![s(r, "salient", &format!("{label} failed")).into()]
            },
        )?;
        match label.as_str() {
            "lint" => {
                self.lint.insert(t.lane.clone(), ok);
            }
            "cohab" => {
                self.cohab.insert(t.lane.clone(), ok);
            }
            "tooling" => self.tooling = ok,
            "difftest" => self.difftest = ok,
            _ => {}
        }
        if !ok {
            if cls == "SCANNER_ERROR" {
                self.class = cls.into();
                self.host.call("set_run", json!({"classification":cls}))?;
            } else {
                self.classification(if cls.is_empty() {
                    match label.as_str() {
                        "lint" => "LINT_FAIL",
                        "cohab" => "COHAB_FAIL",
                        "tooling" => "TOOLING_FAIL",
                        _ => "DIFFTEST_FAIL",
                    }
                } else {
                    cls
                })?;
            }
        }
        Ok(())
    }
    fn build_stage(&mut self, arch: &str, r: &Value, detail: &str, seconds: f64) -> Result<()> {
        let ok = r["ok"] == true;
        let cls = s(r, "classification", "");
        self.stage(
            &format!("build:{arch}"),
            if ok { "ok" } else { "fail" },
            if ok {
                detail.into()
            } else {
                format!("{detail} ({cls})")
            },
            r["exit"].as_i64().unwrap_or(0),
            seconds,
            if ok {
                vec![]
            } else {
                vec![format!(
                    "vibeos-cli build --arch {arch} exited {}",
                    r["exit"]
                )]
            },
        )?;
        if ok {
            self.built.insert(arch.into());
        } else {
            self.classification(cls)?;
        }
        Ok(())
    }
    fn poll(&mut self) -> Result<Vec<(Task, Value)>> {
        let ids = self.pending.keys().copied().collect::<Vec<_>>();
        let done = self.host.call("gate_task_poll", json!({"tokens":ids}))?;
        let mut out = vec![];
        for d in done.as_array().ok_or("invalid completed gate tasks")? {
            let id = d["token"].as_u64().ok_or("invalid completed task id")?;
            let task = self
                .pending
                .remove(&id)
                .ok_or("unknown completed gate task")?;
            if let Some(error) = d.get("error") {
                return Err(Error::new(format!(
                    "gate task {}:{} failed: {error}",
                    task.kind, task.lane
                )));
            }
            if let Some(door) = d["result"]["door"].as_str() {
                self.host.call(
                    "log",
                    json!({"text": format!("[gate] {}:{} served by the {door} door\n", task.kind, task.lane)}),
                )?;
            }
            out.push((task, d["result"].clone()))
        }
        if out.is_empty() {
            return Err("gate task poll returned no completion".into());
        }
        Ok(out)
    }
}
/// A canonical CMake cache can survive a headers-only or interrupted build. The
/// live SEH probe needs generated headers, and the binary findings comparison
/// selects any built arch. Check before submitting builds in either CLI path.
fn tooling_inputs_ready(repo: &Path, arches: &[String]) -> bool {
    let mut built = false;
    for arch in arches {
        let build = repo.join(format!("build-{arch}"));
        if !build.join(vibeos_build::provenance::STAMP_NAME).is_file()
            || !build.join("compile_commands.json").is_file()
            || vibeos_build::ninja::require_configured(&build, repo).is_err()
            || !build.join("sdk/include/psdk/winnt.h").is_file()
            || !build.join("sdk/include/dxsdk/mediaobj.h").is_file()
        {
            return false;
        }
        built |= build
            .join(vibeos_build::provenance::built_image(arch))
            .is_file();
    }
    built
}

pub fn run(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let args = a["args"].clone();
    let requested = arches(s(&args, "arches", ""))?;
    let boot = boot_arches(&requested);
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let do_build = args["no_build"] != true;
    let do_lint = args["no_lint"] != true;
    let retries = args["retries"].as_i64().unwrap_or(2).max(0) as usize;
    let mut g = Gate {
        host,
        boot: boot.iter().cloned().collect(),
        args: args.clone(),
        root: s(a, "run_dir", "").into(),
        pending: BTreeMap::new(),
        class: String::new(),
        failed: false,
        stages: vec![],
        results: BTreeMap::new(),
        built: BTreeSet::new(),
        ladder: BTreeMap::new(),
        lint: BTreeMap::new(),
        cohab: BTreeMap::new(),
        tooling: true,
        difftest: true,
        do_build,
        do_lint,
        net: args["no_net"] != true,
        conf: args["no_conformance"] != true,
        stor: args["no_stortest"] != true,
        diff_started: false,
        dependencies: requested
            .iter()
            .filter(|s| matches!(s.as_str(), "amd64" | "i386"))
            .cloned()
            .collect(),
        ready: BTreeSet::new(),
        fex: FEX_NEEDS.iter().all(|a| requested.iter().any(|r| r == a)),
        fex_started: false,
        fex_media_pending: false,
        payload_lanes: vec![],
        payload_started: false,
        payload_media_pending: 0,
    };
    if (args["artifact_store_verify"] == true && args["artifact_store"].is_null())
        || (!args["artifact_store"].is_null() && !do_build)
    {
        g.classification("ARTIFACT_STORE_FAIL")?;
        g.stage(
            "artifact-store",
            "fail",
            "store verification requires --artifact-store; store gating requires a build".into(),
            0,
            0.,
            vec![],
        )?;
        return g.host.call("finalize", json!({}));
    }
    for p in PAYLOAD_LANES {
        let mode = std::env::var(payload_override_var(p.lane)).unwrap_or_default();
        if let Some(why) = payload_refused(p, &mode, &requested) {
            g.classification("PAYLOAD_LANE_REFUSED")?;
            g.stage(p.stage, "fail", why, 0, 0., vec![])?;
            return g.host.call("finalize", json!({}));
        }
    }
    if g.host.call("gate_preflight", json!({"arches":requested}))? != true {
        return g.host.call("finalize", json!({}));
    }
    let gated = g.host.call("gate_tree_state", json!({}))?;
    if PAYLOAD_LANE_NEEDS.iter().all(|a| requested.iter().any(|r| r == a)) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        for p in PAYLOAD_LANES {
            let mode = std::env::var(payload_override_var(p.lane)).unwrap_or_default();
            let (due, why) = payload_due(repo, p, &mode, now);
            let waits = payload_waits(p, &mode, &g.payload_lanes).filter(|_| due);
            if due && waits.is_none() {
                g.payload_lanes.push(p);
            } else {
                g.stage(p.stage, "skip", waits.unwrap_or(why), 0, 0., vec![])?;
            }
        }
    }
    if !g.fex && requested.iter().any(|a| a == "arm64") {
        // A partial gate never mints a push stamp, so this cannot let anything land.
        g.stage(
            &format!("ladder:{FEX_LANE}"),
            "skip",
            format!(
                "partial gate: the FEX media takes guests from build-{}, so it runs only when the gate builds {}",
                FEX_NEEDS.join(", build-"),
                FEX_NEEDS.join("+")
            ),
            0,
            0.,
            vec![],
        )?;
    }
    if g.conf {
        let provision = g.host.call("gate_kmtest", json!({"arches":boot}))?;
        if provision[0] != true {
            g.classification("CONFORMANCE_UNAVAILABLE")?;
            g.stage(
                "conformance",
                "fail",
                "requested ratchet could not be provisioned".into(),
                1,
                0.,
                vec![provision[1]
                    .as_str()
                    .unwrap_or("unknown provisioning failure")
                    .to_owned()],
            )?;
            return g.host.call("finalize", json!({}));
        }
    }
    let mut order = requested.clone();
    order.sort_by_key(|s| s != "amd64");
    // A clean build removes cargo-module outputs, including the kernel.
    let tooling_waits = do_lint
        && do_build
        && (args["clean"] == true
            || !tooling_inputs_ready(repo, &order)
            || g.host.call("gate_tooling_waits", json!({"arches":order}))? == true);
    if do_lint {
        g.submit("lint", "source-early", 1, Value::Null)?;
        if !tooling_waits {
            g.submit("tooling", "", 1, Value::Null)?;
        }
    }
    let defer =
        do_build && requested.iter().any(|s| s == "amd64") && requested.iter().any(|s| s == "i386");
    let mut amd = None;
    let mut i386 = None;
    let mut restage_submitted = false;
    let mut builds_left = if do_build { order.len() } else { 0 };
    let mut deferred_started = false;
    let mut owners_started = false;
    // Arches whose build this gate failed, plus amd64 when its WoW64 was never staged: the
    // deferred lints cannot judge those trees, and must not report that as a finding.
    let mut unbuilt: BTreeSet<String> = BTreeSet::new();
    if do_build {
        for arch in &order {
            g.submit(
                "build",
                arch,
                1,
                json!({"defer_wow64":defer&&arch=="amd64"}),
            )?;
        }
    } else {
        for arch in &order {
            g.built.insert(arch.clone());
            g.launch(arch)?;
        }
    }
    loop {
        if do_lint && builds_left == 0 && !owners_started {
            owners_started = true;
            g.submit("lint", OWNERS_LANE, 1, Value::Null)?;
        }
        if builds_left == 0
            && !g.fex_media_pending
            && g.payload_media_pending == 0
            && !deferred_started
        {
            deferred_started = true;
            if do_lint {
                g.submit("lint", "source-deferred", 1, json!({"unbuilt": unbuilt}))?;
                if tooling_waits && !unbuilt.is_empty() {
                    g.tooling = false;
                    let missing = unbuilt.iter().cloned().collect::<Vec<_>>().join(", ");
                    g.stage(
                        "tooling", "skip", format!("not ready: build failed for {missing}"),
                        0, 0., vec![],
                    )?;
                } else if tooling_waits {
                    g.submit("tooling", "", 1, Value::Null)?;
                }
            }
        }
        if g.pending.is_empty() {
            break;
        }
        for (t, r) in g.poll()? {
            match t.kind.as_str() {
                "build" => {
                    builds_left -= 1;
                    if defer && t.lane == "i386" {
                        i386 = Some(r.clone());
                    }
                    if r["ok"] != true {
                        unbuilt.insert(t.lane.clone());
                        g.build_stage(
                            &t.lane,
                            &r,
                            "build failed",
                            r["seconds"].as_f64().unwrap_or(0.),
                        )?;
                    } else if defer && t.lane == "amd64" {
                        amd = Some(r.clone());
                    } else {
                        g.build_stage(&t.lane, &r, "built", r["seconds"].as_f64().unwrap_or(0.))?;
                        g.launch(&t.lane)?;
                    }
                    if !restage_submitted {
                        if let (Some(amd), Some(i386)) = (&amd, &i386) {
                            restage_submitted = true;
                            if i386["ok"] == true {
                                builds_left += 1;
                                g.submit("restage", "amd64", 1, json!({"restage":true}))?;
                            } else {
                                unbuilt.insert("amd64".into());
                                g.build_stage(
                                    "amd64",
                                    amd,
                                    "built (WoW64 NOT staged: i386 failed)",
                                    amd["seconds"].as_f64().unwrap_or(0.),
                                )?;
                                g.launch("amd64")?;
                            }
                        }
                    }
                }
                "restage" => {
                    builds_left -= 1;
                    let seconds = r["seconds"].as_f64().unwrap_or(0.)
                        + amd
                            .as_ref()
                            .and_then(|r| r["seconds"].as_f64())
                            .unwrap_or(0.);
                    g.build_stage(
                        "amd64",
                        &r,
                        if r["ok"] == true {
                            "built + WoW64 restaged"
                        } else {
                            "WoW64 restage failed"
                        },
                        seconds,
                    )?;
                    if r["ok"] == true {
                        g.launch("amd64")?;
                    } else {
                        unbuilt.insert("amd64".into());
                    }
                }
                "fexmedia" => {
                    g.fex_media_pending = false;
                    if r["ok"] == true {
                        let extra = g.ladder[FEX_LANE].clone();
                        g.submit("lane", FEX_LANE, 1, extra)?;
                    } else {
                        let mut r = r;
                        r["arch"] = json!(FEX_LANE);
                        r["attempts"] = json!(1);
                        g.results.insert(FEX_LANE.into(), r);
                    }
                }
                "payloadmedia" => {
                    g.payload_media_pending -= 1;
                    if r["ok"] == true {
                        g.submit("lane", &t.lane, 1, json!([]))?;
                    } else {
                        let mut r = r;
                        r["arch"] = json!(t.lane);
                        r["attempts"] = json!(1);
                        g.results.insert(t.lane.clone(), r);
                    }
                }
                "lane" => {
                    let mut r = r;
                    r["arch"] = json!(t.lane);
                    r["attempts"] = json!(t.attempt);
                    g.results.insert(t.lane.clone(), r);
                    g.retry(&t.lane, retries, true)?;
                }
                "retry" => {
                    g.retried(&t, r)?;
                    g.retry(&t.lane, retries, true)?;
                }
                _ => g.collect_check(&t, &r)?,
            }
        }
    }
    if g.fex && !g.fex_started {
        let missing = FEX_NEEDS
            .iter()
            .filter(|a| !g.ready.contains(**a))
            .map(|a| format!("build:{a}"))
            .collect::<Vec<_>>();
        g.stage(
            &format!("ladder:{FEX_LANE}"),
            "fail",
            format!(
                "not run: its media is mastered from {}, which did not build",
                missing.join(", ")
            ),
            1,
            0.,
            vec![],
        )?;
    }
    if !g.payload_lanes.is_empty() && !g.payload_started {
        let missing = PAYLOAD_LANE_NEEDS
            .iter()
            .filter(|a| !g.ready.contains(**a))
            .map(|a| format!("build:{a}"))
            .collect::<Vec<_>>();
        for p in g.payload_lanes.clone() {
            g.stage(
                p.stage,
                "fail",
                format!(
                    "not run: its media is mastered from {}, which did not build",
                    missing.join(", ")
                ),
                1,
                0.,
                vec![],
            )?;
        }
    }
    // The reruns that waited for a quiet machine. They stay parallel; each lane has only one
    // attempt alive at a time.
    for lane in g.results.keys().cloned().collect::<Vec<_>>() {
        g.retry(&lane, retries, false)?;
    }
    while !g.pending.is_empty() {
        for (t, r) in g.poll()? {
            g.retried(&t, r)?;
            g.retry(&t.lane, retries, false)?;
        }
    }
    let mut presentation = boot.clone();
    if boot.iter().any(|a| a == "amd64") {
        if g.net {
            presentation.push("net".into())
        }
        presentation.push("amd64-bios".into());
        presentation.push(NOLOGON_LANE.into());
        presentation.push(LOADER_FAT_LANE.into())
    }
    if g.conf {
        presentation.extend(boot.iter().map(|a| format!("conf:{a}")))
    }
    if g.stor {
        presentation.extend(boot.iter().map(|a| format!("stor:{a}")))
    }
    if g.fex {
        presentation.push(FEX_LANE.into())
    }
    presentation.extend(g.payload_lanes.iter().map(|p| p.lane.to_owned()));
    for lane in &presentation {
        let Some(r) = g.results.get(lane).cloned() else {
            continue;
        };
        let ok = r["ok"] == true;
        let mut bits = vec![if ok {
            s(&r, "verdict", "OK")
        } else {
            s(&r, "classification", "FAIL")
        }
        .to_owned()];
        let att = r["attempts"].as_u64().unwrap_or(1);
        if att > 1 {
            bits.push(format!("{att} attempts"))
        }
        if r["recovered"] == true {
            bits.push("recovered-after-flake".into())
        }
        if let Some(rate) = r["flake_rate"].as_str().filter(|s| !s.is_empty()) {
            bits.push(format!("flake {rate}"))
        }
        // The net lane's guestfwd rescues, passing or not (vm::guestfwd_notes).
        for note in r["guestfwd"].as_array().into_iter().flatten() {
            bits.extend(note.as_str().map(str::to_owned))
        }
        let mut salient = vec![];
        if !ok && !s(&r, "salient", "").is_empty() {
            salient.push(s(&r, "salient", "").into())
        }
        if ok && r["recovered"] == true {
            let fa = &r["first_attempt"];
            salient.push(format!(
                "first pass: {} ({}), {}-side; passed on retry",
                s(fa, "signature", s(&r, "first_classification", "a flake")),
                s(fa, "run_dir", "?"),
                s(fa, "origin", "?")
            ))
        }
        let name = if let Some(a) = lane.strip_prefix("conf:") {
            format!("conformance:{a}")
        } else if let Some(a) = lane.strip_prefix("stor:") {
            format!("stortest:{a}")
        } else if lane == LOADER_FAT_LANE {
            lane.clone()
        } else if lane == FEX_LANE {
            format!("ladder:{lane}")
        } else if let Some(p) = payload_lane(lane) {
            p.stage.into()
        } else {
            format!("smoke:{lane}")
        };
        g.stage(
            &name,
            if ok { "ok" } else { "fail" },
            bits.join(", "),
            r["exit"].as_i64().unwrap_or(0),
            r["seconds"].as_f64().unwrap_or(0.),
            salient,
        )?;
        if !ok {
            g.classification(s(&r, "classification", "FAIL"))?;
        }
    }
    recovered_stage(&mut g, &presentation, started)?;
    let known_faults = known_faults_stage(&mut g, &presentation, started)?;
    let mut needed = boot.clone();
    if boot.iter().any(|s| s == "amd64") {
        if g.net {
            needed.push("net".into())
        }
        needed.push("amd64-bios".into());
        needed.push(NOLOGON_LANE.into());
        needed.push(LOADER_FAT_LANE.into())
    }
    for a in &boot {
        if g.conf {
            needed.push(format!("conf:{a}"))
        }
        if g.stor {
            needed.push(format!("stor:{a}"))
        }
    }
    if g.fex {
        needed.push(FEX_LANE.into())
    }
    needed.extend(g.payload_lanes.iter().map(|p| p.lane.to_owned()));
    let all_ok = !g.failed
        && !g.results.is_empty()
        && needed.len() == g.results.len()
        && needed
            .iter()
            .all(|a| g.results.get(a).is_some_and(|r| r["ok"] == true))
        && (!do_lint
            || ["source-early", "source-deferred", OWNERS_LANE]
                .into_iter()
                .chain(requested.iter().map(String::as_str))
                .all(|a| g.lint.get(a) == Some(&true)))
        && (!do_lint || !do_build || requested.iter().all(|a| g.cohab.get(a) == Some(&true)))
        && g.tooling
        && g.difftest;
    // Reduced gates are useful for diagnosis, but cannot authorize a push.
    // The stamp writer independently verifies the complete architecture set.
    if all_ok && do_lint && do_build && g.net && g.conf && g.stor && g.fex {
        g.host
            .call("gate_stamp", json!({"arches":boot,"built":requested,"gated":gated}))?;
    }
    if g.built.is_empty() && do_build {
        g.classification("BUILD_FAIL")?;
    }
    let mut matrix = serde_json::Map::new();
    for (a, r) in &g.results {
        matrix.insert(a.clone(),json!({"first_attempt":r["first_attempt"],"verdict":r["verdict"],"classification":r["classification"],"attempts":r.get("attempts").cloned().unwrap_or(json!(1)),"recovered":r["recovered"]==true,"hang_kind":r["hang_kind"],"wedge_confirmed":r["wedge_confirmed"]==true,"census_stuck":r.get("census_stuck").cloned().unwrap_or(json!(0)),"run_dir":r["run_dir"]}));
    }
    let built = requested
        .iter()
        .filter(|a| g.built.contains(*a))
        .collect::<Vec<_>>();
    let booted: Vec<_> = boot.iter().filter(|a| g.built.contains(*a)).collect();
    g.host.call(
        "finalize",
        json!({"extra":{"arches":built,"booted":booted,"matrix":matrix,"known_faults":known_faults}}),
    )
}
/// The batch report's list of every lane that passed only on a retry, with what its first
/// attempt was and whether that signature is NEW (in neither the flake ledger from before
/// this gate nor the roadmap's open-bug registry). A warn, not a failure: the retry policy
/// stands, but a new signature is a lead someone must own (integration.md, "Recovered cells").
fn recovered_stage(g: &mut Gate, lanes: &[String], started: f64) -> Result<()> {
    let cells: Vec<(String, Value)> = lanes
        .iter()
        .filter_map(|l| g.results.get(l).map(|r| (l.clone(), r.clone())))
        .filter(|(_, r)| r["recovered"] == true)
        .collect();
    if cells.is_empty() {
        return Ok(());
    }
    let ctx = g
        .host
        .call("gate_known_signatures", json!({"before": started}))?;
    let seen: Vec<String> = ctx["seen"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let registry = ctx["registry"].as_str().unwrap_or("");
    let mut lines = vec![];
    let mut new = 0;
    for (lane, r) in &cells {
        let fa = &r["first_attempt"];
        let sig = s(fa, "signature", "?");
        let tag = match crate::first_attempt::known(sig, &seen, registry) {
            Some(k) => format!("known: {k}"),
            None => {
                new += 1;
                "NEW".to_owned()
            }
        };
        lines.push(format!(
            "{lane}: {sig} [{}] ({}) {tag}; then green ({})",
            s(fa, "origin", "?"),
            s(fa, "run_dir", "?"),
            s(r, "run_dir", "?")
        ));
    }
    g.stage(
        "recovered",
        if new > 0 { "warn" } else { "ok" },
        format!(
            "{} lane(s) passed only on retry; {new} first-attempt signature(s) NEW",
            cells.len()
        ),
        0,
        0.,
        lines,
    )
}
/// The lanes repeated for a known fault, green or red in the end, with how often that check has
/// needed it before: a repeat must not hide a fault that gets more frequent. What this returns goes
/// into the gate's ledger line, where the next gates count it.
fn known_faults_stage(g: &mut Gate, lanes: &[String], started: f64) -> Result<Vec<Value>> {
    let now: Vec<Value> = lanes
        .iter()
        .filter_map(|lane| {
            let r = g.results.get(lane)?;
            let first = &r["first_attempt"];
            let check = (first["classification"] == "KNOWN_FAULT")
                .then(|| crate::first_attempt::named_check(s(first, "signature", "")))??;
            let last = if r["last_run_dir"].is_null() { &r["run_dir"] } else { &r["last_run_dir"] };
            Some(json!({"check": check, "lane": lane, "run_dir": first["run_dir"],
                        "then": if r["ok"] == true { "green" } else { "red" }, "then_run_dir": last}))
        })
        .collect();
    if now.is_empty() {
        return Ok(now);
    }
    let ctx = g.host.call("gate_known_signatures", json!({"before": started}))?;
    let before = ctx["repeats"].as_array().cloned().unwrap_or_default();
    let lines = now
        .iter()
        .map(|f| {
            let same: Vec<&Value> = before.iter().filter(|b| b["check"] == f["check"]).collect();
            let month = same.iter().filter(|b| b["ts"].as_f64().is_some_and(|t| t > started - 30. * 86400.)).count();
            let last = same.last().map_or(String::new(), |b| format!(", last in {}", s(b, "run_dir", "?")));
            format!(
                "{}: {} ({}), then {} ({}); before this gate {} time(s), {month} in 30 days{last}",
                s(f, "check", "?"), s(f, "lane", "?"), s(f, "run_dir", "?"), s(f, "then", "?"), s(f, "then_run_dir", "?"), same.len()
            )
        })
        .collect();
    g.stage("known-faults", "warn", format!("{} lane(s) repeated for a known fault", now.len()), 0, 0., lines)?;
    Ok(now)
}
pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    let a = &r["kwargs"];
    match r["op"].as_str().unwrap_or("") {
        "gate_run" => run(repo, a, host),
        "gate_retry_policy" => Ok(json!(RETRYABLE)),
        "gate_known_signatures" => crate::first_attempt::known_context(
            repo,
            &std::env::vars().collect(),
            a,
        ),
        "gate_arches" => Ok(json!(arches(s(a, "raw", ""))?)),
        "gate_retryable" => Ok(json!(retryable(s(a, "classification", ""), &a["summary"]))),
        op => Err(Error::new(format!("unknown gate operation {op}"))),
    }
}

#[cfg(test)]
mod payload_schedule_tests {
    use super::*;
    #[test]
    fn a_payload_lane_runs_once_a_period_and_while_red() {
        let d = tempfile::tempdir().unwrap();
        let p = payload_lane("appstorm32").unwrap();
        let now = 10 * p.period_secs;
        // Never green here: due.
        assert!(payload_due(d.path(), p, "", now).0);
        fs::create_dir_all(d.path().join(".cache")).unwrap();
        let green = |at: u64| {
            fs::write(
                d.path().join(payload_ledger(p.lane)),
                serde_json::to_vec(&json!({"at":at,"run":"/tmp/x"})).unwrap(),
            )
            .unwrap()
        };
        green(now - 3600);
        let (due, why) = payload_due(d.path(), p, "", now);
        assert!(!due && why.contains("last green 1.0h ago (/tmp/x)"), "{why}");
        assert!(why.contains("VIBEOS_GATE_APPSTORM32=always"), "{why}");
        assert!(payload_due(d.path(), p, "always", now).0);
        // Each lane keeps its own record.
        assert!(payload_due(d.path(), payload_lane("wow64-wine").unwrap(), "", now).0);
        green(now - p.period_secs);
        assert!(payload_due(d.path(), p, "", now).0);
        assert!(!payload_due(d.path(), p, "never", now).0);
        // A corrupt record is not a green run.
        fs::write(d.path().join(payload_ledger(p.lane)), b"{").unwrap();
        assert!(payload_due(d.path(), p, "", now).0);
        assert_eq!(payload_override_var("wow64-wine"), "VIBEOS_GATE_WOW64_WINE");
    }
    #[test]
    fn the_slow_wine_lane_waits_for_a_gate_without_the_other_one() {
        let (wine, slow) = (payload_lane("wow64-wine").unwrap(), payload_lane("wow64-wine-slow").unwrap());
        let storm = payload_lane("appstorm32").unwrap();
        let why = payload_waits(slow, "", &[storm, wine]).unwrap();
        assert!(why.contains("wow64-wine runs") && why.contains("VIBEOS_GATE_WOW64_WINE_SLOW=always"), "{why}");
        assert_eq!(payload_waits(slow, "", &[storm]), None);
        assert_eq!(payload_waits(slow, "always", &[wine]), None);
        assert_eq!(payload_waits(wine, "", &[storm, slow]), None);
        // The gate looks at the lanes in order, so the one waited for has to come first.
        for (i, p) in PAYLOAD_LANES.iter().enumerate() {
            assert!(p.after.is_none_or(|a| PAYLOAD_LANES[..i].iter().any(|q| q.lane == a)));
        }
    }
    #[test]
    fn a_rerun_waits_for_a_quiet_machine_only_where_load_is_the_cause() {
        for class in ["KNOWN_FLAKE", "FLAKY", "LAUNCH_FAIL", "CONFORMANCE_RED", "VM_CLEANUP_FAIL"] {
            assert!(!retry_waits(class, 2, 2) && !retry_waits(class, 3, 2), "{class}");
        }
        assert!(retry_waits("HOST_STARVED", 2, 2));
        assert!(!lost_again("SERIAL_LOST", "SERIAL_LOST", 2), "the one repeat");
        assert!(lost_again("SERIAL_LOST", "SERIAL_LOST", 3));
        // A known fault gets one repeat, whatever that one ends with.
        assert!(retryable("KNOWN_FAULT", &Value::Null) && !retryable("PAYLOAD_TEST_FAIL", &Value::Null));
        assert!(!lost_again("KNOWN_FAULT", "KNOWN_FAULT", 2));
        assert!(lost_again("KNOWN_FAULT", "KNOWN_FAULT", 3) && lost_again("KNOWN_FAULT", "HOST_STARVED", 3));
        assert!(!lost_again("LAUNCH_FAIL", "SERIAL_LOST", 3) && !lost_again("SERIAL_LOST", "LAUNCH_FAIL", 3));
        for class in ["NET_FLAKE", "HANG_TIMEOUT"] {
            assert!(!retry_waits(class, 2, 2), "{class}: the first rerun starts at once");
            assert!(retry_waits(class, 3, 2) && retry_waits(class, 2, 1), "{class}: the last one waits");
        }
    }
    #[test]
    fn an_explicit_always_on_a_partial_gate_is_refused_not_dropped() {
        let p = payload_lane("wow64-wine").unwrap();
        let arches = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let why = payload_refused(p, "always", &arches(&["amd64"])).unwrap();
        assert!(why.contains("VIBEOS_GATE_WOW64_WINE=always") && why.contains("--arch i386,amd64"), "{why}");
        assert_eq!(payload_refused(p, "always", &arches(&["i386", "amd64"])), None);
        assert_eq!(payload_refused(p, "always", &arches(&["amd64", "arm64", "i386"])), None);
        // Unset or "never" asks for nothing, so a partial gate just goes without the lane.
        assert_eq!(payload_refused(p, "", &arches(&["amd64"])), None);
        assert_eq!(payload_refused(p, "never", &arches(&["amd64"])), None);
    }
}
