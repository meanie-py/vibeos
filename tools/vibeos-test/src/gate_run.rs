//! Gate composition. The transport owns external task handles; native code owns all
//! dependencies, retries, verdict aggregation and permission to publish a stamp.
use crate::{callback::Host, Error, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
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
        out = vibeos_build::gate_arches()
            .iter()
            .map(|s| s.to_string())
            .collect()
    }
    Ok(out)
}
pub const RETRYABLE: &[&str] = &[
    "KNOWN_FLAKE",
    "FLAKY",
    "LAUNCH_FAIL",
    "NET_FLAKE",
    "HOST_STARVED",
    "CONFORMANCE_RED",
    // The guest was graded; the harness could not prove its VM stopped.
    "VM_CLEANUP_FAIL",
];
/// The arm64 FEX ladder lane (gate_child::fex_ladder) and the builds its media is mastered from.
pub const FEX_LANE: &str = "arm64-fex";
/// `appstorm32:amd64`: appstorm's app sweep, every app the stock i386 build, under native WoW64 on
/// amd64, graded by tools/payloads/appstorm32/ratchet-amd64.txt. It is the coverage for 32-bit
/// user mode that replaces booting the i386 kernel (x64-primary-plan.md, Cut plan P1).
pub const APPSTORM32_LANE: &str = "amd64-appstorm32";
/// A gate lane that boots build-amd64 re-staged with one payload whose guests are i386 user
/// mode under WoW64 (x64-primary-plan.md, Cut plan P1-P2). They run in table order, after
/// every other task, each graded by its payload's ratchet-amd64.txt.
pub struct PayloadLane {
    pub lane: &'static str,
    pub payload: &'static str,
    pub stage: &'static str,
    /// Wine suites (`--winetests`) the payload stages from the i386 test tree
    /// (`build --test-tree`, build-i386-tests); built before the payload is staged. "" = none.
    pub test_tree: &'static str,
}
pub const PAYLOAD_LANES: &[PayloadLane] = &[PayloadLane {
    lane: APPSTORM32_LANE,
    payload: "appstorm32",
    stage: "appstorm32:amd64",
    test_tree: "",
}];
pub fn payload_lane(lane: &str) -> Option<&'static PayloadLane> {
    PAYLOAD_LANES.iter().find(|p| p.lane == lane)
}
pub const FEX_NEEDS: &[&str] = &["i386", "amd64", "arm64"];
pub fn retryable(cls: &str, summary: &Value) -> bool {
    RETRYABLE.contains(&cls)
        || (cls == "HANG_TIMEOUT"
            && summary["hang_kind"] == "slow"
            && summary["wedge_confirmed"] != true)
}
#[derive(Clone)]
struct Task {
    kind: String,
    lane: String,
    attempt: usize,
}
struct Gate<'a> {
    host: &'a mut dyn Host,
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
    // PAYLOAD_LANES: required whenever the gate builds amd64 and i386 (their guests come
    // from build-i386). Each boots build-amd64 re-staged with its payload, so they run LAST,
    // after every other amd64 lane and retry has booted the kmtest media.
    payload_lanes: bool,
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
                    if lane.starts_with("conf:") || lane.starts_with("stor:") {
                        format!("{}-a1", lane.replace(':', "-"))
                    } else {
                        format!("smoke-{lane}-a1")
                    }
                }
                "lint" => format!("lint-{lane}"),
                "cohab" => format!("cohab-{lane}"),
                other => other.into(),
            }
        };
        let extra = if matches!(kind, "lane" | "retry")
            && lane != "net"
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
    fn launch(&mut self, arch: &str) -> Result<()> {
        self.ready.insert(arch.into());
        if self.do_lint && !self.diff_started && self.dependencies.is_subset(&self.ready) {
            self.submit("difftest", "", 1, Value::Null)?;
            self.diff_started = true;
        }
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
        }
        if self.conf {
            self.submit("lane", &format!("conf:{arch}"), 1, json!([]))?;
        }
        if self.stor {
            self.submit("lane", &format!("stor:{arch}"), 1, json!([]))?;
        }
        if self.fex && !self.fex_started && FEX_NEEDS.iter().all(|a| self.ready.contains(*a)) {
            self.fex_started = true;
            self.fex_media_pending = true;
            self.ladder.insert(FEX_LANE.into(), json!(["--ladder"]));
            self.submit("fexmedia", FEX_LANE, 1, Value::Null)?;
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
/// selects any built kernel. Check before submitting builds in either CLI path.
fn tooling_inputs_ready(repo: &Path, arches: &[String]) -> bool {
    let mut kernel = false;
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
        kernel |= build.join("ntoskrnl/ntoskrnl.exe").is_file();
    }
    kernel
}

pub fn run(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    run_with(repo, a, host, PAYLOAD_LANES)
}
fn run_with(
    repo: &Path,
    a: &Value,
    host: &mut dyn Host,
    payload_lanes: &[PayloadLane],
) -> Result<Value> {
    let args = a["args"].clone();
    let requested = arches(s(&args, "arches", ""))?;
    let do_build = args["no_build"] != true;
    let do_lint = args["no_lint"] != true;
    let retries = args["retries"].as_i64().unwrap_or(2).max(0) as usize;
    let mut g = Gate {
        host,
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
        payload_lanes: ["amd64", "i386"]
            .iter()
            .all(|a| requested.iter().any(|r| r == a)),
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
    if g.host.call("gate_preflight", json!({"arches":requested}))? != true {
        return g.host.call("finalize", json!({}));
    }
    let gated = g.host.call("gate_tree_state", json!({}))?;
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
        let provision = g.host.call("gate_kmtest", json!({"arches":requested}))?;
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
        if builds_left == 0 && !g.fex_media_pending && !deferred_started {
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
                "lane" => {
                    let mut r = r;
                    r["arch"] = json!(t.lane);
                    r["attempts"] = json!(t.attempt);
                    g.results.insert(t.lane, r);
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
    // Retrying lanes remain parallel; each lane has only one attempt alive at a time.
    let lanes = g.results.keys().cloned().collect::<Vec<_>>();
    for lane in &lanes {
        let r = &g.results[lane];
        if retries > 0 && r["ok"] != true && r["retryable"] == true {
            let extra = g.ladder.get(lane).cloned().unwrap_or(json!([]));
            g.submit("retry", lane, 2, extra)?;
        }
    }
    while !g.pending.is_empty() {
        for (t, mut r) in g.poll()? {
            let previous = g
                .results
                .get_mut(&t.lane)
                .ok_or("retry without first attempt")?;
            previous["attempts"] = json!(t.attempt);
            if r["ok"] == true {
                r["attempts"] = json!(t.attempt);
                r["arch"] = json!(t.lane);
                r["recovered"] = json!(true);
                r["first_classification"] = previous["classification"].clone();
                g.results.insert(t.lane.clone(), r);
            } else if r["retryable"] != true {
                r["attempts"] = json!(t.attempt);
                r["arch"] = json!(t.lane);
                r["first_classification"] = previous["classification"].clone();
                g.results.insert(t.lane.clone(), r);
            } else if t.attempt <= retries {
                let extra = g.ladder.get(&t.lane).cloned().unwrap_or(json!([]));
                g.submit("retry", &t.lane, t.attempt + 1, extra)?;
            }
        }
    }
    // The WoW64 payload lanes. Not in the main loop: smoke can only boot a payload from the
    // build dir's own media (--media refuses --payload, for provenance), and every other amd64
    // lane -- and each of their retries -- boots that same media with kmtest staged. Nothing
    // else is pending here, so a re-stage cannot race a lane, a lint walk or a retry; and the
    // lanes run one at a time, each re-staging before it boots.
    if g.payload_lanes {
        let missing = ["amd64", "i386"]
            .iter()
            .filter(|a| !g.ready.contains(**a))
            .map(|a| format!("build:{a}"))
            .collect::<Vec<_>>();
        for pl in payload_lanes {
            if !missing.is_empty() {
                g.results.insert(
                    pl.lane.into(),
                    json!({"arch":pl.lane,"ok":false,"verdict":"FAIL",
                           "classification":"NOT_RUN","attempts":0,
                           "salient":format!("not run: its media needs {}, which did not build",
                                             missing.join(", "))}),
                );
                continue;
            }
            g.submit(
                if pl.test_tree.is_empty() { "payloadmedia" } else { "testtree" },
                pl.lane,
                1,
                Value::Null,
            )?;
            while !g.pending.is_empty() {
                for (t, r) in g.poll()? {
                    let mut r = r;
                    r["arch"] = json!(pl.lane);
                    if t.kind == "testtree" {
                        if r["ok"] == true {
                            g.submit("payloadmedia", pl.lane, 1, Value::Null)?;
                        } else {
                            r["attempts"] = json!(1);
                            r["salient"] = json!(format!(
                                "building the i386 test tree ({}) failed: {}",
                                pl.test_tree,
                                s(&r, "classification", "build failed")
                            ));
                            g.results.insert(pl.lane.into(), r);
                        }
                        continue;
                    }
                    if t.kind == "payloadmedia" {
                        if r["ok"] == true {
                            g.submit("lane", pl.lane, 1, json!([]))?;
                        } else {
                            r["attempts"] = json!(1);
                            r["salient"] = json!(format!(
                                "re-staging build-amd64 with the {} payload failed: {}",
                                pl.payload,
                                s(&r, "classification", "build failed")
                            ));
                            g.results.insert(pl.lane.into(), r);
                        }
                        continue;
                    }
                    r["attempts"] = json!(t.attempt);
                    if r["ok"] == true && t.attempt > 1 {
                        r["recovered"] = json!(true);
                    }
                    if r["ok"] != true && r["retryable"] == true && t.attempt <= retries {
                        g.submit("retry", pl.lane, t.attempt + 1, json!([]))?;
                    }
                    g.results.insert(pl.lane.into(), r);
                }
            }
        }
    }
    let mut presentation = requested.clone();
    if requested.iter().any(|a| a == "amd64") {
        if g.net {
            presentation.push("net".into())
        }
        presentation.push("amd64-bios".into())
    }
    if g.conf {
        presentation.extend(requested.iter().map(|a| format!("conf:{a}")))
    }
    if g.stor {
        presentation.extend(requested.iter().map(|a| format!("stor:{a}")))
    }
    if g.fex {
        presentation.push(FEX_LANE.into())
    }
    if g.payload_lanes {
        presentation.extend(payload_lanes.iter().map(|p| p.lane.to_owned()))
    }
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
        let mut salient = vec![];
        if !ok && !s(&r, "salient", "").is_empty() {
            salient.push(s(&r, "salient", "").into())
        }
        if ok && r["recovered"] == true {
            salient.push(format!(
                "first pass was {}; passed on retry",
                s(&r, "first_classification", "a flake")
            ))
        }
        let name = if let Some(a) = lane.strip_prefix("conf:") {
            format!("conformance:{a}")
        } else if let Some(a) = lane.strip_prefix("stor:") {
            format!("stortest:{a}")
        } else if lane == FEX_LANE {
            format!("ladder:{lane}")
        } else if let Some(p) = payload_lanes.iter().find(|p| p.lane == lane) {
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
    let mut needed = requested.clone();
    if requested.iter().any(|s| s == "amd64") {
        if g.net {
            needed.push("net".into())
        }
        needed.push("amd64-bios".into())
    }
    for a in &requested {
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
    if g.payload_lanes {
        needed.extend(payload_lanes.iter().map(|p| p.lane.to_owned()))
    }
    let all_ok = !g.failed
        && !g.results.is_empty()
        && needed.len() == g.results.len()
        && needed
            .iter()
            .all(|a| g.results.get(a).is_some_and(|r| r["ok"] == true))
        && (!do_lint
            || ["source-early", "source-deferred"]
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
            .call("gate_stamp", json!({"arches":requested,"gated":gated}))?;
    }
    if g.built.is_empty() && do_build {
        g.classification("BUILD_FAIL")?;
    }
    let mut matrix = serde_json::Map::new();
    for (a, r) in &g.results {
        matrix.insert(a.clone(),json!({"verdict":r["verdict"],"classification":r["classification"],"attempts":r.get("attempts").cloned().unwrap_or(json!(1)),"recovered":r["recovered"]==true,"hang_kind":r["hang_kind"],"wedge_confirmed":r["wedge_confirmed"]==true,"census_stuck":r.get("census_stuck").cloned().unwrap_or(json!(0)),"run_dir":r["run_dir"]}));
    }
    let built = requested
        .iter()
        .filter(|a| g.built.contains(*a))
        .collect::<Vec<_>>();
    g.host.call(
        "finalize",
        json!({"extra":{"arches":built,"matrix":matrix}}),
    )
}
pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    let a = &r["kwargs"];
    match r["op"].as_str().unwrap_or("") {
        "gate_run" => run(repo, a, host),
        "gate_retry_policy" => Ok(json!(RETRYABLE)),
        "gate_arches" => Ok(json!(arches(s(a, "raw", ""))?)),
        "gate_retryable" => Ok(json!(retryable(s(a, "classification", ""), &a["summary"]))),
        op => Err(Error::new(format!("unknown gate operation {op}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// A gate host whose tasks finish one at a time, in the order they were submitted.
    #[derive(Default)]
    struct Fake {
        next: u64,
        queue: VecDeque<(u64, String, String)>,
        submitted: Vec<(String, String)>,
        stages: Vec<Value>,
        stamped: bool,
        /// Set when payloadmedia was submitted while another task was still pending.
        raced: bool,
        fail_payload_media: bool,
    }
    impl Host for Fake {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            Ok(match op {
                "gate_task_submit" => {
                    let (kind, lane) = (s(&a, "kind", "").to_owned(), s(&a, "lane", "").to_owned());
                    if kind == "payloadmedia" && !self.queue.is_empty() {
                        self.raced = true;
                    }
                    self.next += 1;
                    self.submitted.push((kind.clone(), lane.clone()));
                    self.queue.push_back((self.next, kind, lane));
                    json!(self.next)
                }
                "gate_task_poll" => {
                    let (id, kind, _) = self.queue.pop_front().expect("poll with nothing pending");
                    let ok = !(kind == "payloadmedia" && self.fail_payload_media);
                    json!([{"token": id, "result": {"ok": ok, "verdict": "PASS", "exit": 0}}])
                }
                "gate_ladder" => json!([[], true, ""]),
                "gate_preflight" => json!(true),
                "gate_kmtest" => json!([true]),
                "gate_tooling_waits" => json!(false),
                "gate_stamp" => {
                    self.stamped = true;
                    Value::Null
                }
                "stage" => {
                    self.stages.push(a);
                    Value::Null
                }
                _ => Value::Null,
            })
        }
    }
    fn gate(fail_payload_media: bool) -> Fake {
        let mut h = Fake {
            fail_payload_media,
            ..Fake::default()
        };
        let a = json!({"args": {"arches": ["i386", "amd64", "arm64"]}, "run_dir": "/r"});
        run(Path::new("/repo"), &a, &mut h).unwrap();
        h
    }
    fn stage<'a>(h: &'a Fake, name: &str) -> &'a Value {
        h.stages
            .iter()
            .find(|s| s["name"] == name)
            .unwrap_or_else(|| panic!("no {name} stage in {:?}", h.stages))
    }

    #[test]
    fn appstorm32_restages_amd64_only_after_every_other_task_and_is_required() {
        let h = gate(false);
        assert!(
            !h.raced,
            "payloadmedia submitted while other tasks were pending"
        );
        let media = h
            .submitted
            .iter()
            .position(|(k, _)| k == "payloadmedia")
            .expect("payloadmedia submitted");
        let lane = h
            .submitted
            .iter()
            .position(|(k, l)| k == "lane" && l == APPSTORM32_LANE)
            .expect("appstorm32 lane submitted");
        assert!(media < lane);
        assert_eq!(stage(&h, "appstorm32:amd64")["status"], "ok");
        assert!(
            h.stamped,
            "a green gate with appstorm32 green mints a stamp"
        );
    }

    #[test]
    fn a_failed_appstorm32_restage_fails_the_gate() {
        let h = gate(true);
        assert_eq!(stage(&h, "appstorm32:amd64")["status"], "fail");
        assert!(!h
            .submitted
            .iter()
            .any(|(k, l)| k == "lane" && l == APPSTORM32_LANE));
        assert!(!h.stamped);
    }

    #[test]
    fn a_lane_with_a_test_tree_builds_it_then_restages_then_boots_after_the_lane_before_it() {
        const LANES: &[PayloadLane] = &[
            PayloadLane { lane: "amd64-a", payload: "a", stage: "a:amd64", test_tree: "" },
            PayloadLane { lane: "amd64-b", payload: "b", stage: "b:amd64", test_tree: "user32" },
        ];
        let mut h = Fake::default();
        let a = json!({"args": {"arches": ["i386", "amd64", "arm64"]}, "run_dir": "/r"});
        run_with(Path::new("/repo"), &a, &mut h, LANES).unwrap();
        let at = |kind: &str, lane: &str| {
            h.submitted
                .iter()
                .position(|(k, l)| k == kind && l == lane)
                .unwrap_or_else(|| panic!("{kind} {lane} not submitted: {:?}", h.submitted))
        };
        assert!(!h.submitted.iter().any(|(k, l)| k == "testtree" && l == "amd64-a"));
        assert!(at("lane", "amd64-a") < at("testtree", "amd64-b"));
        assert!(at("testtree", "amd64-b") < at("payloadmedia", "amd64-b"));
        assert!(at("payloadmedia", "amd64-b") < at("lane", "amd64-b"));
        assert_eq!(stage(&h, "b:amd64")["status"], "ok");
        assert!(h.stamped, "both lanes green mints a stamp");
    }

}
