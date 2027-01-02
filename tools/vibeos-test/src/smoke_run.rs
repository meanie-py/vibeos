//! Smoke control flow, admission boundaries, and external suite verdict aggregation.
use crate::smoke_checks::{self, Env};
use crate::verdict::{args, py_lines, re};
use crate::{callback::Host, Error, Result};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn flag(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}
pub fn base_arch(s: &str) -> String {
    s.replace("-net", "")
        .replace("-uefi", "")
        .replace("-bios", "")
        .replace("-test", "")
}
pub fn vm_arch(s: &str) -> Result<String> {
    if s == "amd64-bios" {
        return Ok(s.into());
    }
    Ok(match base_arch(s).as_str() {
        // i386 is a build arch only (x64-primary-plan.md D1, cut step 5).
        "i386" => return Err(Error::new("i386 no longer boots (native i386 retired, x64-primary-plan.md D1); its user mode runs under WoW64 on amd64")),
        "amd64" => "amd64-uefi",
        "arm64" => "arm64",
        _ => return Err(Error::new(format!("unknown smoke arch {s}"))),
    }
    .into())
}
fn summary(output: &str) -> String {
    let lines = py_lines(output.trim());
    lines
        .iter()
        .rev()
        .find(|l| l.contains(" passed") || l.contains(" failed") || l.contains(" error"))
        .or_else(|| lines.last())
        .map(|s| s.trim_matches(['=', ' ']).to_owned())
        .unwrap_or_default()
}
pub(crate) fn logfiles(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let p = entry?.path();
        if p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with("_serial.log"))
        {
            files.push(p)
        }
    }
    files.sort();
    Ok(files)
}
fn read_lossy(p: &Path) -> Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(p)?).into_owned())
}
/// What a payload could not check yet: its `[TAG] TODO <what>` lines. A pass shows them in the
/// result, where a line in the serial log would be missed.
fn todo_lines(serial: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in serial.lines() {
        let Some((tag, what)) = line.trim().split_once("] TODO ") else {
            continue;
        };
        let known = tag.strip_prefix('[').is_some_and(|t| {
            !t.is_empty() && t.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
        });
        if known && !found.iter().any(|f| f == what) {
            found.push(what.to_string());
        }
    }
    found
}
struct Context<'a> {
    root: &'a Path,
    a: &'a Value,
    host: &'a mut dyn Host,
    env: Env,
    run_dir: PathBuf,
}
impl<'a> Context<'a> {
    fn new(root: &'a Path, a: &'a Value, host: &'a mut dyn Host) -> Result<Self> {
        let env = serde_json::from_value(a.get("env").cloned().unwrap_or(json!({})))?;
        let dir = if text(a, "run_dir").is_empty() {
            let run = host.call("get_run", json!({}))?;
            PathBuf::from(text(&run, "dir"))
        } else {
            PathBuf::from(text(a, "run_dir"))
        };
        Ok(Self {
            root,
            a,
            host,
            env,
            run_dir: dir,
        })
    }
    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
        self.host.call(op, a)
    }
    fn state(&mut self) -> Result<Value> {
        self.call("get_run", json!({}))
    }
    fn update(&mut self, update: Value) -> Result<()> {
        self.call("set_run", update)?;
        Ok(())
    }
    fn classification(&mut self) -> Result<String> {
        Ok(text(&self.state()?, "classification").to_owned())
    }
    fn class(&mut self, class: &str) -> Result<()> {
        self.update(json!({"classification":class}))
    }
    fn stage(
        &mut self,
        name: &str,
        status: &str,
        detail: impl AsRef<str>,
        salient: Value,
    ) -> Result<()> {
        self.call(
            "stage",
            json!({"name":name,"status":status,"detail":detail.as_ref(),"salient":salient}),
        )?;
        Ok(())
    }
    fn log(&mut self, header: &str, message: &str) -> Result<()> {
        self.call("log", json!({"header":header,"text":message}))?;
        Ok(())
    }
    fn set_env(&mut self, key: &str, value: impl Into<String>) -> Result<()> {
        let value = value.into();
        self.env.insert(key.into(), value.clone());
        self.call("env", json!({"overlay":{key:value}}))?;
        Ok(())
    }
    fn token(&mut self, token: &str) -> Result<()> {
        let mut ts: Vec<_> = self
            .env
            .get("VIBEOS_TRIPWIRE")
            .map(|s| s.split_whitespace().map(str::to_owned).collect())
            .unwrap_or_default();
        if !ts.iter().any(|t| t == token) {
            ts.push(token.into());
            self.set_env("VIBEOS_TRIPWIRE", ts.join(" "))?
        }
        Ok(())
    }
    fn command(
        &mut self,
        argv: Vec<String>,
        env: &Env,
        timeout: u64,
        stage: &str,
    ) -> Result<Value> {
        self.call(
            "command",
            json!({"argv":argv,"cwd":self.root,"env":env,"timeout":timeout,"stage":stage}),
        )
    }
    fn provenance(&mut self, op: &str, arch: &str, extra: Value) -> Result<Value> {
        let mut a = extra.as_object().cloned().unwrap_or_default();
        a.insert("arch".into(), json!(arch));
        a.insert("env".into(), json!(self.env));
        if let Some(cfg) = self.a.get("cfgs").and_then(|v| v.get(arch)) {
            a.insert("cfg".into(), cfg.clone());
        }
        if let Some(store) = self.a.get("store_root") {
            a.insert("store_root".into(), store.clone());
        }
        self.call(op, Value::Object(a))
    }
    /// One warning per VM whose serial line broke and was read on from QEMU's copy: nothing is
    /// missing, but the count shows how often the connection fails.
    fn serial_copy_stage(&mut self) -> Result<()> {
        let mut notes = Vec::new();
        let mut dirs = vec![self.run_dir.clone()];
        for entry in fs::read_dir(&self.run_dir)? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            }
        }
        for dir in dirs {
            for entry in fs::read_dir(dir)? {
                let path = entry?.path();
                if path.to_string_lossy().ends_with("_serial-copy.json") {
                    let note: Value = serde_json::from_slice(&fs::read(&path)?)?;
                    notes.push(json!(format!("{}: {}; {}", text(&note, "arch"), text(&note, "why"), text(&note, "qemu"))));
                }
            }
        }
        if notes.is_empty() {
            return Ok(());
        }
        self.stage("serial-copy", "warn", "serial connection lost, continued from QEMU's copy", json!(notes))
    }
    fn finish(&mut self) -> Result<Value> {
        self.serial_copy_stage()?;
        let run = self.state()?;
        let red = || run["stages"].as_array().into_iter().flatten().filter(|s| s["status"] == "fail");
        if red().next().is_some() && red().all(|s| text(s, "detail").ends_with(NOTHING_TESTED)) {
            self.update(json!({"verdict":"NOT_RUN"}))?;
        }
        self.call("finalize", json!({}))
    }
    fn python(&self) -> String {
        let p = text(self.a, "python");
        if p.is_empty() {
            "python3".into()
        } else {
            p.into()
        }
    }
}
/// The media's source as the build stamp gives it, plus the media's SHA-256 from the same stamp:
/// two runs can then be shown to have booted the same image. The staleness check compares that
/// hash with the file before a boot.
fn media_source(root: &Path, arch: &str, media: &Path) -> Value {
    use vibeos_build::provenance;
    let mut source = provenance::media_source(root, arch, media);
    if source["commit"].is_string() {
        let build = root.join(format!("build-{}", base_arch(arch)));
        if let Some(stamp) = provenance::Stamp::read(&build) {
            source["sha256"] = json!(stamp.boot_media_sha);
        }
    }
    source
}
pub fn payload_build_flags(root: &Path, names: &[String]) -> Result<String> {
    for name in names {
        let spec = root.join("tools/payloads").join(name).join("payload.yaml");
        if spec.is_file()
            && re(r"modules/rostests/(?:winetests|apitests)/").is_match(&read_lossy(&spec)?)
        {
            return Ok(" --rostests --keep-going".into());
        }
    }
    if !kmtest_payloads(root, names)?.is_empty() {
        return Ok(" --kmtests".into());
    }
    Ok(String::new())
}
/// The payloads among `names` that start the kmtest sweep, and so need the kmtest programs.
fn kmtest_payloads(root: &Path, names: &[String]) -> Result<Vec<String>> {
    let mut found = vec![];
    for name in names {
        let spec = root.join("tools/payloads").join(name).join("payload.yaml");
        if spec.is_file()
            && re(r"(?m)^[ \t-]*src:[ \t]*tools/payloads/kmtest/kmtest-sweep-")
                .is_match(&read_lossy(&spec)?)
        {
            found.push(name.clone())
        }
    }
    Ok(found)
}
/// The kmtest programs are staged only by a build with --kmtests (or --rostests). Without them
/// every launch fails with error 2, which a boot shows only after a minute and a half.
fn missing_kmtests(root: &Path, build_dir: &Path, names: &[String]) -> Result<Option<String>> {
    let cache = crate::conformance::cmake_cache_bools(&build_dir.join("CMakeCache.txt"));
    let on = |n: &str| cache.get(n).copied().unwrap_or(false);
    if cache.is_empty() || on("ENABLE_ROSTESTS_KMTESTS") || on("ENABLE_ROSTESTS") {
        return Ok(None);
    }
    let need = kmtest_payloads(root, names)?;
    Ok((!need.is_empty()).then(|| {
        format!(
            "{} needs the kmtest programs, and this media was built without --kmtests",
            need.join(",")
        )
    }))
}
/// The payload stamp is written at the build's `payloads` stage, BEFORE ninja and the media
/// steps, because env-less rebuilds read the selection back from it. So it names what the
/// last build was ASKED to stage, not what the media carries: a build that then fails (an
/// arm64 ramdisk restage refusing, ninja failing) leaves a stamp naming payloads its media
/// never got. The provenance stamp is written only once a build succeeds, so a selection
/// newer than it was staged by a build that did not finish. Booting anyway waits out the
/// whole drain budget for a marker nothing can print (an hour, 20261106-160817-z7q5baq2).
fn unfinished_payload_build(build_dir: &Path) -> Option<String> {
    let mtime = |n: &str| {
        std::fs::metadata(build_dir.join(n))
            .and_then(|m| m.modified())
            .ok()
    };
    let selection = mtime("payload-selection.json")?;
    match mtime(".vibeos-build-stamp.json") {
        Some(built) if built >= selection => None,
        Some(_) => Some("the payload selection was staged by a build that did not finish (payload-selection.json is newer than .vibeos-build-stamp.json), so the media predates it".into()),
        None => Some("the payload selection was staged but no build of this dir has finished (no .vibeos-build-stamp.json)".into()),
    }
}
pub fn guest_reached_desktop(results: &[Value]) -> bool {
    results.iter().any(|r| flag(r, "ok"))
        && results
            .iter()
            .all(|r| flag(r, "ok") || text(r, "classification") == "LAUNCH_FAIL")
}
pub fn payload_crash(root: &Path, arch: &str, dir: &Path, catalog: &Value) -> Result<Value> {
    for p in logfiles(dir)? {
        let serial = read_lossy(&p)?;
        let mut tri = crate::verdict::classify(&serial, true, None, None, "", catalog);
        if matches!(
            text(&tri, "classification"),
            "BUGCHECK" | "RUST_PANIC" | "KNOWN_FLAKE"
        ) {
            if let Some(sym) = crate::verdict::symbolicate_pc(root, arch, &serial) {
                tri["salient"]
                    .as_array_mut()
                    .ok_or("triage salient is not an array")?
                    .push(json!(sym))
            }
            return Ok(tri);
        }
    }
    Ok(Value::Null)
}
fn net_stage(c: &mut Context<'_>) -> Result<()> {
    let test = c.root.join("tests/qemu/test_net.py");
    if !test.exists() {
        return c.stage("net", "skip", "no test_net.py", json!([]));
    }
    let cmd = vec![
        c.python(),
        "-m".into(),
        "pytest".into(),
        test.to_string_lossy().into_owned(),
        "--arch".into(),
        "amd64-uefi-net".into(),
        "--timeout".into(),
        "600".into(),
        "-q".into(),
        "-p".into(),
        "no:cacheprovider".into(),
        "--skip-clean-build".into(),
    ];
    let dir = c.run_dir.join("net");
    let mut env = smoke_checks::net_suite_env(&c.env, &dir.to_string_lossy());
    let outer = 1200 + crate::vm::allow_slot_wait(&mut env);
    let proc = c.command(cmd, &env, outer, "net")?;
    let no_slot = crate::vm::no_slot(&dir).filter(|_| proc["returncode"].as_i64() != Some(0));
    if let Some(why) = no_slot {
        let log = format!("{}{}", text(&proc, "stdout"), text(&proc, "stderr"));
        c.log("network pytest", &log)?;
        return never_booted(c, "net", why);
    }
    if proc
        .get("timed_out")
        .and_then(Value::as_bool)
        .unwrap_or(proc["returncode"].as_i64() == Some(124))
    {
        return c.stage(
            "net",
            "fail",
            "net suite timed out",
            json!([format!("tests/qemu/test_net.py hung > {outer}s")]),
        );
    }
    let stdout = text(&proc, "stdout");
    let stderr = text(&proc, "stderr");
    c.log("network pytest", &format!("{stdout}{stderr}"))?;
    let mut summary = summary(stdout).to_string();
    for note in crate::vm::guestfwd_notes(&c.run_dir.join("net")) {
        summary.push_str(&format!("; {note}"));
    }
    if proc["returncode"].as_i64() == Some(0) {
        return c.stage("net", "ok", summary, json!([]));
    }
    let run = c.state()?;
    let stages: Vec<_> = run["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| text(s, "name") == "boot" || text(s, "name").starts_with("run"))
        .collect();
    let green = !stages.is_empty() && stages.iter().all(|s| text(s, "status") == "ok");
    if text(&run, "classification").is_empty() && green {
        c.class("NET_FLAKE")?
    }
    c.stage("net","fail","net suite FAILED",json!([summary,"repro: pytest tests/qemu/test_net.py --arch amd64-uefi-net"]))
}
/// How a stage ends its detail when its VM never got a place. If no other stage is red, the run's
/// verdict is NOT_RUN: not green for anybody, and no failure of what it was to test.
const NOTHING_TESTED: &str = "; nothing was tested";
/// Nothing was tested, so nothing is said about the tests: net and a payload once read as
/// NET_FLAKE after 600 and 720 s in the queue (20261228-092403-wpkxrO).
fn never_booted(c: &mut Context<'_>, stage: &str, why: String) -> Result<()> {
    if matches!(c.classification()?.as_str(), "" | "NET_FLAKE") {
        c.class("HOST_STARVED")?
    }
    let hint = "`vibeos-cli ps` names the VMs that hold the places";
    c.stage(stage, "fail", format!("{why}{NOTHING_TESTED}"), json!([why, hint]))
}
#[derive(Debug)]
struct PayloadPlan {
    pytest_arch: String,
    drain: f64,
    memory: String,
    extra: Vec<String>,
    refusal: Option<String>,
    quiet: bool,
    also_without_logon: bool,
}
fn spec_number(v: &Value) -> Result<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        .ok_or_else(|| Error::new("payload launch_drain_secs is not numeric"))
}
fn spec_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        _ => v.to_string(),
    }
}
fn spec_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}
fn payload_plan(
    root: &Path,
    payloads: &str,
    arch: &str,
    boot_arch: Option<&str>,
    memory_override: &str,
) -> Result<PayloadPlan> {
    let mut p = PayloadPlan {
        pytest_arch: boot_arch
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or(vm_arch(arch)?),
        drain: 0.,
        memory: String::new(),
        extra: Vec::new(),
        refusal: None,
        quiet: false,
        also_without_logon: false,
    };
    for name in payloads.split(',') {
        let name = name.trim();
        let path = root.join("tools/payloads").join(name).join("payload.yaml");
        if !path.is_file() {
            continue;
        }
        let doc = vibeos_build::payload_spec::parse_file(&path)?;
        if !doc.is_null() && !doc.is_object() {
            return Err(Error::new(format!(
                "{} must contain a mapping",
                path.display()
            )));
        }
        let test = &doc["test"];
        if !test.is_null() && !test.is_object() {
            return Err(Error::new(format!(
                "{}.test must contain a mapping",
                path.display()
            )));
        }
        let drain = match test.get("launch_drain_secs") {
            Some(v) => spec_number(v)?,
            None => 30.,
        };
        if !drain.is_finite() || drain < 0. {
            return Err("payload launch_drain_secs must be finite and non-negative".into());
        }
        p.drain = p.drain.max(drain);
        let memory = test.get("vm_memory").map(spec_string).unwrap_or_default();
        if smoke_checks::mem_mb(&memory)? > smoke_checks::mem_mb(&p.memory)? {
            p.memory = memory
        }
        // `quiet: true` boots with the QUIET tripwire token, so winlogon skips its test
        // ladder (WoW64 guests, stock i386 applets left running, native winetests). On the
        // smoke's one vCPU those applets take most of the CPU for the whole boot (osk and
        // magnify blitting in win32k), which a long payload measures as its own slowness.
        p.quiet |= spec_truthy(&test["quiet"]);
        // `also_without_logon: true`: part of the payload needs SYSTEM, so a second boot with
        // /NOLOGON runs it again. As Administrator that part does not run.
        p.also_without_logon |= spec_truthy(&test["also_without_logon"]);
        // `{root}` is this tree: QEMU needs an absolute path to a payload's own disk image.
        if spec_truthy(&test["qemu_extra_args"]) {
            let extra = spec_string(&test["qemu_extra_args"]);
            p.extra.push(extra.replace("{root}", &root.to_string_lossy()))
        }
        if spec_truthy(&test["net"]) && !p.pytest_arch.ends_with("-net") {
            if p.pytest_arch == "amd64-bios" {
                p.refusal=Some(format!("payload {name} declares net: true and there is no amd64-bios-net boot config; run it with --arch amd64"));
                return Ok(p);
            }
            p.pytest_arch += "-net"
        }
    }
    if !memory_override.is_empty() {
        p.memory = memory_override.into()
    }
    Ok(p)
}
fn payload_stage(
    c: &mut Context<'_>,
    arch: &str,
    payloads: &str,
    idx: u64,
    total: u64,
    memory_override: &str,
    boot_arch: Option<&str>,
) -> Result<()> {
    let plan = || payload_plan(c.root, payloads, arch, boot_arch, memory_override);
    let p = plan()?;
    // A run that boots without a logon anyway has nothing to add.
    let again = p.also_without_logon
        && p.refusal.is_none()
        && c.env.get("VIBEOS_QEMU_NOLOGON").is_none_or(|v| v != "1");
    let again = if again { Some(plan()?) } else { None };
    payload_boot_stage(c, arch, payloads, idx, total, p, "")?;
    match again {
        Some(p) => payload_boot_stage(c, arch, payloads, idx, total, p, "-nologon"),
        None => Ok(()),
    }
}
/// What a payload prints about a part of it that needs SYSTEM and ran as someone else.
const NOT_RUN: &str = "NOT RUN as this user";
/// Why a passing payload boot does not count. `nobody`: it was to run without a logon. `again`:
/// a second boot without a logon follows, so this one may leave a part to it.
fn logon_fault(serial: &str, nobody: bool, again: bool) -> Option<String> {
    if nobody && serial.contains("[WINLOGON] Init complete. Starting the logon") {
        return Some("booted with /NOLOGON and a user was logged on".into());
    }
    if nobody && !serial.contains("[WINLOGON] Init complete. Spawning explorer.exe") {
        return Some("nothing shows that the shell started without a logon".into());
    }
    let line = serial.lines().find(|l| l.contains(NOT_RUN))?;
    (!again).then(|| format!("no boot ran this part: {}", line.trim()))
}
/// One boot of the payload suite; `logon` is "" as the media boots or "-nologon".
fn payload_boot_stage(
    c: &mut Context<'_>,
    arch: &str,
    payloads: &str,
    idx: u64,
    total: u64,
    p: PayloadPlan,
    logon: &str,
) -> Result<()> {
    let stage = if total == 1 {
        format!("payload{logon}")
    } else {
        format!("payload{}{logon}", idx + 1)
    };
    if let Some(refusal) = p.refusal {
        return c.stage(&stage, "fail", refusal, json!([]));
    }
    let budget = 600. + p.drain;
    if budget > u64::MAX as f64 / 2. {
        return Err("payload timeout exceeds integer range".into());
    }
    let timeout = budget as u64;
    let nobody = !logon.is_empty() || c.env.get("VIBEOS_QEMU_NOLOGON").is_some_and(|v| v == "1");
    let again = p.also_without_logon && !nobody;
    let dir = c.run_dir.join(if idx == 0 {
        format!("payload{logon}")
    } else {
        format!("payload{}{logon}", idx + 1)
    });
    fs::create_dir_all(&dir)?;
    let cmd = vec![
        c.python(),
        "-m".into(),
        "pytest".into(),
        c.root
            .join("tests/qemu/test_payload.py")
            .to_string_lossy()
            .into_owned(),
        "--arch".into(),
        p.pytest_arch.clone(),
        "--payload".into(),
        payloads.into(),
        "--skip-clean-build".into(),
        "--timeout".into(),
        timeout.to_string(),
        "-q".into(),
        // A passing payload's notes ("better than N, lower its row") belong in the log too.
        "-rP".into(),
        "-p".into(),
        "no:cacheprovider".into(),
    ];
    let mut env = c.env.clone();
    env.insert(
        "VIBEOS_ARTIFACT_DIR".into(),
        dir.to_string_lossy().into_owned(),
    );
    env.insert(
        "VIBEOS_QEMU_MAX_LIFETIME".into(),
        smoke_checks::payload_vm_lifetime(600., p.drain, &c.env)?.to_string(),
    );
    if !logon.is_empty() {
        env.insert("VIBEOS_QEMU_NOLOGON".into(), "1".into());
    }
    if !p.memory.is_empty() {
        env.insert("VIBEOS_QEMU_MEMORY".into(), p.memory);
    }
    if !p.extra.is_empty() {
        let mut extra = vec![env
            .get("VIBEOS_QEMU_EXTRA_ARGS")
            .cloned()
            .unwrap_or_default()];
        extra.extend(p.extra);
        env.insert(
            "VIBEOS_QEMU_EXTRA_ARGS".into(),
            extra.join(" ").trim().into(),
        );
    }
    let outer = timeout.checked_mul(2).ok_or("payload timeout overflow")? + crate::vm::allow_slot_wait(&mut env);
    let proc = c.command(cmd, &env, outer, &stage)?;
    if let Some(why) = crate::vm::no_slot(&dir).filter(|_| proc["returncode"].as_i64() != Some(0)) {
        let log = format!("{}{}", text(&proc, "stdout"), text(&proc, "stderr"));
        fs::write(dir.join("pytest.log"), log)?;
        return never_booted(c, &stage, why);
    }
    if proc
        .get("timed_out")
        .and_then(Value::as_bool)
        .unwrap_or(proc["returncode"].as_i64() == Some(124))
    {
        return c.stage(
            &stage,
            "fail",
            format!("payload suite ({payloads}) timed out"),
            json!([format!("tests/qemu/test_payload.py hung > {outer}s")]),
        );
    }
    fs::write(
        dir.join("pytest.log"),
        format!("{}{}", text(&proc, "stdout"), text(&proc, "stderr")),
    )?;
    let mut summary = summary(text(&proc, "stdout"));
    if p.also_without_logon {
        summary = format!(
            "{}: {summary}",
            if nobody {
                "nobody logged on"
            } else {
                "logged on"
            }
        );
    }
    let mut assertion = Value::Null;
    for path in logfiles(&dir)? {
        let hit = smoke_checks::kernel_assert_check(&read_lossy(&path)?);
        if !hit.is_null() {
            assertion = hit;
            break;
        }
    }
    let passed = proc["returncode"].as_i64() == Some(0);
    if passed && !assertion.is_null() {
        if matches!(c.classification()?.as_str(), "" | "NET_FLAKE") {
            c.class(text(&assertion, "classification"))?
        }
        let mut salient = assertion["salient"].as_array().cloned().unwrap_or_default();
        salient.push(json!(format!("serial + pytest.log: {}", dir.display())));
        return c.stage(
            &stage,
            "fail",
            format!("payload suite ({payloads}) passed with a failed kernel assertion"),
            json!(salient),
        );
    }
    if passed && (nobody || p.also_without_logon) {
        let mut serial = String::new();
        for path in logfiles(&dir)? {
            serial += &read_lossy(&path)?;
        }
        if let Some(why) = logon_fault(&serial, nobody, again) {
            if matches!(c.classification()?.as_str(), "" | "NET_FLAKE") {
                c.class("WRONG_LOGON")?
            }
            let detail = format!("payload suite ({payloads}) passed, but {why}");
            return c.stage(
                &stage,
                "fail",
                detail,
                json!([format!("serial + pytest.log: {}", dir.display())]),
            );
        }
    }
    if passed {
        let mut todo = Vec::new();
        for path in logfiles(&dir)? {
            todo.extend(todo_lines(&read_lossy(&path)?));
        }
        if !todo.is_empty() {
            let detail = format!("{summary}; not checked yet: {}", todo.join("; "));
            return c.stage(&stage, "warn", detail, json!(todo));
        }
        return c.stage(&stage, "ok", summary, json!([]));
    }
    let catalog =
        c.a.get("known_flakes")
            .cloned()
            .unwrap_or_else(crate::verdict::known_flakes);
    let crash = payload_crash(c.root, arch, &dir, &catalog)?;
    let crash = if crash.is_null() { assertion } else { crash };
    if !crash.is_null() && matches!(c.classification()?.as_str(), "" | "NET_FLAKE") {
        c.class(text(&crash, "classification"))?
    }
    // Only now: a crash in the same run is a failure of its own.
    if crash.is_null()
        && c.classification()?.is_empty()
        && crate::payload::only_known_faults(text(&proc, "stdout"))
    {
        c.class("KNOWN_FAULT")?
    }
    let mut salient = crash["salient"].as_array().cloned().unwrap_or_default();
    // pytest prints it more than once; the exception's own line is enough.
    let lost = text(&proc, "stdout").lines().find_map(|l| l.find(crate::vm::SERIAL_LOST).map(|at| l[at..].to_owned()));
    if let Some(lost) = lost {
        if crash.is_null() && matches!(c.classification()?.as_str(), "" | "NET_FLAKE") {
            c.class("SERIAL_LOST")?
        }
        salient.push(json!(lost));
    }
    salient.extend([
        json!(summary),
        json!(format!(
            "repro: pytest tests/qemu/test_payload.py --arch {} --payload {payloads}",
            p.pytest_arch
        )),
        json!(format!("serial + pytest.log: {}", dir.display())),
    ]);
    c.stage(
        &stage,
        "fail",
        format!("payload suite ({payloads}) FAILED"),
        json!(salient),
    )
}
fn qemu_preflight(c: &mut Context<'_>, boot_arch: &str) -> Result<Value> {
    let cli = c.a.get("cli").cloned().unwrap_or(json!({}));
    if cli
        .pointer("/qemu/backend")
        .and_then(Value::as_str)
        .unwrap_or("native")
        != "windows-host"
    {
        return Ok(Value::Null);
    }
    let win = cli.pointer("/qemu/windows").cloned().unwrap_or(json!({}));
    let configured = win["accel"].as_str().unwrap_or("tcg");
    let accel = c.call(
        "backend_resolve_accel",
        json!({"arch":boot_arch,"configured":configured}),
    )?;
    let qemu = if boot_arch.starts_with("arm64") {
        "qemu-system-aarch64"
    } else {
        "qemu-system-x86_64"
    };
    let exe = c.call(
        "backend_windows_qemu_bin",
        json!({"native_bin":qemu,"qemu_dir":win["qemu_dir"].as_str().unwrap_or(""),"accel":accel}),
    )?;
    let version = c.call("backend_windows_qemu_version", json!({"exe":exe}))?;
    let version = version.as_str().unwrap_or("");
    let bad = crate::backend::known_bad_windows_qemu(version);
    let exe = exe.as_str().ok_or("QEMU executable was not a string")?;
    Ok(if let Some(bad) = bad {
        if c.env
            .get("VIBEOS_QEMU_ALLOW_KNOWN_BAD")
            .is_some_and(|v| v == "1")
        {
            json!({"name":"qemu","status":"warn","detail":format!("KNOWN-BAD {version} allowed by VIBEOS_QEMU_ALLOW_KNOWN_BAD=1 ({exe})"),"salient":[]})
        } else {
            json!({"name":"qemu","status":"fail","detail":format!("{version} ({bad})"),"salient":[format!("{exe} is a known-bad QEMU build. Point VIBEOS_QEMU_WINDOWS_DIR (or qemu.windows.qemu_dir) at a released build that passes the atodbl payload on i386.")]})
        }
    } else {
        json!({"name":"qemu","status":"ok","detail":format!("{} ({exe})",if version.is_empty(){"version unknown"}else{version}),"salient":[]})
    })
}
fn boot_evidence(c: &mut Context<'_>, results: &[Value]) -> Result<()> {
    let selected = results
        .iter()
        .find(|r| !flag(r, "ok"))
        .or_else(|| results.first())
        .ok_or("no boots were attempted")?;
    let mut extra = json!({"boots":results});
    if !text(selected, "serial_log").is_empty() {
        extra["live_log"] = selected["serial_log"].clone()
    }
    c.update(json!({"extra":extra}))
}
/// What `SPECIALPOOL=` covered in the VMs of these boots, payload ones too: the worst of their
/// `smoke_checks::special_pool_check` results, or null when it wasn't asked for.
pub fn special_pool_evidence(run_dir: &Path, results: &[Value], env: &Env) -> Result<Value> {
    worst_stage(run_dir, results, |log| smoke_checks::special_pool_check(log, env))
}
/// `smoke_checks::tripwire_check` over the same logs.
pub fn tripwire_evidence(root: &Path, run_dir: &Path, results: &[Value]) -> Result<Value> {
    worst_stage(run_dir, results, |log| smoke_checks::tripwire_check(log, root))
}
fn worst_stage(run_dir: &Path, results: &[Value], check: impl Fn(&str) -> Value) -> Result<Value> {
    let mut logs: Vec<PathBuf> = results
        .iter()
        .map(|r| text(r, "serial_log"))
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .collect();
    for idx in 1..=results.len() {
        let dir = run_dir.join(if idx == 1 {
            "payload".into()
        } else {
            format!("payload{idx}")
        });
        if dir.is_dir() {
            logs.extend(logfiles(&dir)?)
        }
    }
    let rank = |v: &Value| match v["status"].as_str() {
        Some("fail") => 3,
        Some("warn") => 2,
        Some(_) => 1,
        None => 0,
    };
    let mut worst = Value::Null;
    for path in logs.iter().filter(|p| p.is_file()) {
        let stage = check(&read_lossy(path)?);
        if rank(&stage) > rank(&worst) {
            worst = stage
        }
    }
    Ok(worst)
}
/// `KD=BREAK`: the kernel debugger's commands, `smoke_checks::debugger_check`.
fn debugger_stage(c: &mut Context<'_>, results: &[Value]) -> Result<()> {
    let env = c.env.clone();
    let stage = worst_stage(&c.run_dir, results, |log| smoke_checks::debugger_check(log, &env))?;
    if stage.is_null() {
        return Ok(());
    }
    if stage["status"] == "fail" && c.classification()?.is_empty() {
        c.class("DEBUGGER_FAILED")?
    }
    c.stage("debugger", text(&stage, "status"), text(&stage, "detail"), stage["salient"].clone())
}
fn tripwire_stage(c: &mut Context<'_>, root: &Path, results: &[Value]) -> Result<()> {
    let refused = tripwire_evidence(root, &c.run_dir, results)?;
    if refused.is_null() {
        return Ok(());
    }
    if c.classification()?.is_empty() {
        c.class("TRIPWIRE_REFUSED")?
    }
    c.stage(
        "tripwire",
        "fail",
        text(&refused, "detail"),
        refused["salient"].clone(),
    )
}
fn special_pool_stage(c: &mut Context<'_>, results: &[Value]) -> Result<()> {
    let worst = special_pool_evidence(&c.run_dir, results, &c.env)?;
    if worst.is_null() {
        return Ok(());
    }
    if worst["status"] == "fail" && c.classification()?.is_empty() {
        c.class("SPECIALPOOL_NOT_ARMED")?
    }
    c.stage(
        "special-pool",
        text(&worst, "status"),
        text(&worst, "detail"),
        worst["salient"].clone(),
    )
}
fn fail_preflight(
    c: &mut Context<'_>,
    class: &str,
    name: &str,
    detail: impl AsRef<str>,
    salient: Value,
) -> Result<Value> {
    c.class(class)?;
    c.stage(name, "fail", detail, salient)?;
    c.finish()
}
pub fn smoke(root: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let mut c = Context::new(root, a, host)?;
    let mut options = a.get("args").unwrap_or(a);
    let liked;
    if !text(options, "like").is_empty() {
        match crate::smoke_like::resolve(root, options, &c.env)? {
            Ok(l) => {
                c.stage(
                    "like",
                    "warn",
                    format!("booting like {}", l.run.display()),
                    json!(l.lines),
                )?;
                if let Some(media) = l.boot_media {
                    c.set_env("VIBEOS_BOOT_MEDIA", media.to_string_lossy())?;
                }
                liked = l.options;
                options = &liked;
            }
            Err((class, detail, salient)) => {
                return fail_preflight(&mut c, &class, "like", detail, json!(salient))
            }
        }
    }
    // What this boot looks like to the guest and which media it reads, for `smoke --like`.
    let media = crate::smoke_like::media_path(root, text(options, "arch"), &c.env);
    let media = if text(options, "media").is_empty() {
        media
    } else {
        let m = PathBuf::from(text(options, "media"));
        let m = if m.is_absolute() { m } else { root.join(m) };
        fs::canonicalize(&m).unwrap_or(m)
    };
    c.update(json!({"extra":{"invocation":{
        "args": crate::smoke_like::record(options),
        "media": crate::smoke_like::identity(&media),
    },
        "media_source": media_source(root, text(options, "arch"), &media),
    }}))?;
    let raw_arch = text(options, "arch");
    let arch = base_arch(raw_arch);
    let boot_arch = vm_arch(raw_arch)?;
    if flag(options, "timing") {
        c.set_env("VIBEOS_SERIAL_TIMESTAMPS", "1")?
    }
    let memory = text(options, "vm_memory");
    if !memory.is_empty() {
        if !re(r"^[1-9][0-9]*[MG]$").is_match(memory) {
            return fail_preflight(
                &mut c,
                "BAD_ARGS",
                "args",
                format!("--vm-memory {memory:?}"),
                json!(["give a qemu -m size such as 768M or 2G"]),
            );
        }
        c.set_env("VIBEOS_QEMU_MEMORY", memory)?;
        c.update(json!({"extra":{"vm_memory":memory}}))?
    }
    let payload_only = flag(options, "payload_only");
    if payload_only {
        let mut bad: Vec<_> = crate::payload_boot::EXCLUDED
            .iter()
            .filter(|k| options.get(**k).is_some_and(|v| flag(options, k) || v.as_str().is_some_and(|s| !s.is_empty())))
            .map(|k| format!("--{}", k.replace('_', "-")))
            .collect();
        if options["repeat"].as_i64().unwrap_or(1) > 1 {
            bad.push("--repeat".into())
        }
        let none = text(options, "payload").trim_matches([' ', ',']).is_empty() && !flag(options, "doom");
        if none || !bad.is_empty() {
            return fail_preflight(
                &mut c,
                "BAD_ARGS",
                "payload-only",
                if bad.is_empty() {
                    "--payload-only needs --payload".into()
                } else {
                    format!("--payload-only has no boot of its own for {}", bad.join(", "))
                },
                json!([]),
            );
        }
    }
    if !text(options, "media").is_empty() {
        let image = PathBuf::from(text(options, "media"));
        let image = if image.is_absolute() {
            image
        } else {
            root.join(image)
        };
        let image = fs::canonicalize(&image).unwrap_or(image);
        let bad: Vec<_> = ["payload", "doom", "ladder", "require_probe", "tripwire"]
            .into_iter()
            .filter(|key| {
                options.get(*key).is_some_and(|v| match v {
                    Value::Null => false,
                    Value::Bool(b) => *b,
                    Value::String(s) => !s.is_empty(),
                    Value::Array(a) => !a.is_empty(),
                    _ => true,
                })
            })
            .map(|key| format!("--media cannot combine with --{}", key.replace('_', "-")))
            .collect();
        let problems = if !bad.is_empty() {
            json!(bad)
        } else {
            c.provenance(
                "provenance_external_media_problems",
                &arch,
                json!({"image":image}),
            )?
        };
        if problems.as_array().is_some_and(|p| !p.is_empty()) {
            return fail_preflight(
                &mut c,
                if bad.is_empty() {
                    "STALE_MEDIA"
                } else {
                    "BAD_ARGS"
                },
                "media",
                image.to_string_lossy(),
                problems,
            );
        }
        c.set_env("VIBEOS_BOOT_MEDIA", image.to_string_lossy())?;
        c.update(json!({"extra":{"media":image}}))?;
        c.stage(
            "media",
            "ok",
            format!("{} (stamp matches this tree)", image.display()),
            json!([]),
        )?
    }
    // Its real time: 279 s of reading the store went unseen behind "0.0" (2026-12-25).
    let started = std::time::Instant::now();
    let st = c.provenance("provenance_check_staleness", &arch, json!({}))?;
    let seconds = started.elapsed().as_secs_f64();
    let stale = st["stale"].as_bool().unwrap_or(!flag(&st, "fresh"));
    let allow = flag(options, "allow_stale");
    let reasons = st["reasons"].as_array().cloned().unwrap_or_default();
    if stale && !allow {
        let mut salient = reasons;
        salient.push(json!("run `vibeos-cli build` (or --allow-stale)"));
        return fail_preflight(&mut c, "STALE_MEDIA", "staleness", "stale", json!(salient));
    }
    let (status, detail, salient) = if flag(&st, "warm") {
        ("warn", "WARM build", json!([]))
    } else if stale && allow {
        let first: Vec<_> = reasons.into_iter().take(2).collect();
        ("warn", "stale (--allow-stale)", json!(first))
    } else {
        ("ok", "current", json!([]))
    };
    c.call(
        "stage",
        json!({"name":"staleness","status":status,"detail":detail,"salient":salient,"seconds":seconds}),
    )?;
    // Media mastered by `mkramdisk --fex-out-dir` into VIBEOS_ARM64_MEDIA_DIR stages no
    // payloads by construction, and build-arm64's payload stamp describes the plain qemu/
    // media, not it. Judging the override by that stamp refused the FEX ladder whenever the
    // last build there was a payload build.
    let override_media = arch.starts_with("arm64")
        && c.env
            .get(vibeos_build::arm64_media::ENV)
            .map(|v| v.trim())
            .is_some_and(|v| {
                !v.is_empty() && !vibeos_build::arm64_media::is_default(v.trim_end_matches('/'))
            });
    if flag(options, "ladder")
        && text(options, "payload").trim().is_empty()
        && !flag(options, "doom")
        && !override_media
    {
        // Payload media runs its payload at every boot, so a ladder on it grades the rungs
        // under the payload's load, not on their own: an appstorm64 build's ladder lost apc32
        // to the commit limit (20261108-001052-6ydze5nk) beside 86 x64 processes.
        // Except the gate's own conformance payloads: every full gate stages its conformance
        // sweep (kmtest, plus the arch's co-booted probes such as amd64's tebswitch32) and runs
        // the amd64 ladder on that media (gate_child's --kmtests), so the ladder's whole pass
        // record is beside it. Refusing it failed every gate (batch 156 for kmtest, batch 473
        // once tebswitch32 joined amd64's conformance media).
        let gate_media = crate::conformance_run::conformance_payloads(&arch);
        let gate_media: Vec<&str> = gate_media.split(',').collect();
        let staged = c.call("payload_stamp", json!({"arch":arch}))?;
        let staged: Vec<String> = serde_json::from_value::<Vec<String>>(staged)?
            .into_iter()
            .filter(|p| !gate_media.contains(&p.as_str()))
            .collect();
        if !staged.is_empty() {
            return fail_preflight(
                &mut c,
                "LADDER_MEDIA_HAS_PAYLOAD",
                "ladder-media",
                format!("media also runs {}", staged.join(",")),
                json!([
                    format!(
                        "rebuild without VIBEOS_PAYLOAD: {}./vibeos-cli build --arch {arch}",
                        if arch == "arm64" { "VIBEOS_FEX=1 " } else { "" }
                    ),
                    "or pass --payload to grade both on purpose"
                ]),
            );
        }
    }
    if flag(options, "ladder") {
        let absent = c.call("ladder_media_missing_runtime", json!({"arch":arch}))?;
        if absent.as_array().is_some_and(|a| !a.is_empty()) {
            let mut salient = absent.as_array().cloned().unwrap();
            let count = salient.len();
            salient.push(json!(format!("build i386 and amd64 first, then the arch: ./vibeos-cli build --arch i386 && ./vibeos-cli build --arch amd64{}",if arch=="arm64"{" && VIBEOS_FEX=1 ./vibeos-cli build --arch arm64"}else{""})));
            return fail_preflight(
                &mut c,
                "LADDER_MEDIA_INCOMPLETE",
                "ladder-media",
                format!("{count} guest runtime file(s) not on the media"),
                json!(salient),
            );
        }
        // The guests are not in git and only some builds rebuild them, so media can carry
        // an exe older than its source and the ladder would grade code nobody wrote: an
        // arm64 build staged a 2-day-old fault32.exe and `smoke --ladder` graded it
        // silently. The gate already refuses this (ladder gate_decision); a direct ladder
        // smoke refuses it too, with --allow-stale as the same escape hatch as for media.
        let stale = c.call("ladder_stale_guests", json!({}))?;
        let stale = stale.as_array().cloned().unwrap_or_default();
        if !stale.is_empty() {
            let detail = format!("{} guest(s) older than their sources", stale.len());
            if allow {
                c.stage(
                    "ladder-guests",
                    "warn",
                    &format!("{detail} (--allow-stale)"),
                    json!(stale),
                )?;
            } else {
                let mut salient = stale;
                salient.push(json!("rebuild them: bash tools/fex/build-hello-compute.sh, then rebuild the arch so they are restaged"));
                return fail_preflight(
                    &mut c,
                    "LADDER_GUESTS_STALE",
                    "ladder-guests",
                    detail,
                    json!(salient),
                );
            }
        }
    }
    let require: Vec<_> = options["require_probe"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .collect();
    if !require.is_empty() {
        let missing = c.provenance(
            "provenance_probes_missing_from_media",
            &arch,
            json!({"literals":require}),
        )?;
        if missing.as_array().is_some_and(|a| !a.is_empty()) {
            let mut salient = missing.as_array().cloned().unwrap();
            let n = salient.len();
            salient.push(json!("rebuild so the probe reaches the media, then re-run"));
            return fail_preflight(
                &mut c,
                "PROBE_NOT_IN_MEDIA",
                "probe-check",
                format!("{n} of {} probe(s) absent", require.len()),
                json!(salient),
            );
        }
        c.stage(
            "probe-check",
            "ok",
            format!("{} probe(s) present in every boot image", require.len()),
            json!([]),
        )?
    }
    let qemu = qemu_preflight(&mut c, &boot_arch)?;
    if !qemu.is_null() {
        c.call("stage", qemu.clone())?;
        if text(&qemu, "status") == "fail" {
            c.class("QEMU_KNOWN_BAD")?;
            return c.finish();
        }
    }
    let mut wanted: Vec<String> = text(options, "payload")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    if flag(options, "doom") && !wanted.iter().any(|p| p == "doom") {
        wanted.push("doom".into())
    }
    if !wanted.is_empty() {
        // Supplied media (the gate's appstorm32 lane) carries its own stamp beside it;
        // build-<arch>'s describes build-<arch>/livecd.iso, not it.
        let media = c.env.get("VIBEOS_BOOT_MEDIA").cloned().unwrap_or_default();
        let staged = c.call("payload_stamp", json!({"arch":arch,"media":media}))?;
        let staged: Vec<String> = serde_json::from_value(staged)?;
        let absent: Vec<_> = wanted
            .iter()
            .filter(|p| !staged.contains(p))
            .cloned()
            .collect();
        if !absent.is_empty() {
            let flags = payload_build_flags(root, &wanted)?;
            return fail_preflight(
                &mut c,
                "PAYLOAD_NOT_IN_MEDIA",
                "payload-check",
                format!(
                    "media carries {}, not {}",
                    if staged.is_empty() {
                        "<none>".into()
                    } else {
                        staged.join(",")
                    },
                    absent.join(",")
                ),
                json!([
                    format!(
                        "VIBEOS_PAYLOAD={} ./vibeos-cli build --arch {arch}{flags}",
                        wanted.join(",")
                    ),
                    "then re-run this smoke"
                ]),
            );
        }
        let build_dir = root.join(format!("build-{arch}"));
        let mut unfit = unfinished_payload_build(&build_dir);
        if unfit.is_none() && media.is_empty() {
            unfit = missing_kmtests(root, &build_dir, &wanted)?;
        }
        if let Some(why) = unfit {
            let flags = payload_build_flags(root, &wanted)?;
            return fail_preflight(
                &mut c,
                "PAYLOAD_NOT_IN_MEDIA",
                "payload-check",
                why,
                json!([
                    format!(
                        "VIBEOS_PAYLOAD={} ./vibeos-cli build --arch {arch}{flags}",
                        wanted.join(",")
                    ),
                    "then re-run this smoke"
                ]),
            );
        }
        c.stage("payload-check", "ok", wanted.join(","), json!([]))?;
        // The smoke boot boots the payload media too, and arm64 loads its whole ramdisk into
        // RAM: appstorm64's 769 MB image left the kernel too little contiguous memory at the
        // default 1 GB for its PFN database (BUGCHECK 0x7D, 20261108-011848-i_16_8gj), while
        // the payload boot, given its declared 2G, was never reached. So the payloads'
        // memory is the smoke boot's too, unless --vm-memory says otherwise.
        if text(options, "vm_memory").is_empty() {
            let plan = payload_plan(root, &wanted.join(","), &arch, None, "")?;
            if !plan.memory.is_empty() {
                c.set_env("VIBEOS_QEMU_MEMORY", plan.memory.as_str())?;
                c.update(json!({"extra":{"vm_memory":plan.memory}}))?;
            }
        }
    }
    let total = options["repeat"].as_i64().unwrap_or(1).max(1) as u64;
    let mut actual_total = total;
    let until = text(options, "until");
    let fail_on = options.get("fail_on").cloned().unwrap_or(Value::Null);
    let tripwire = text(options, "tripwire").trim();
    if !tripwire.is_empty() {
        c.set_env("VIBEOS_TRIPWIRE", tripwire)?;
        c.stage("tripwire", "warn", tripwire, json!([]))?
    }
    if !wanted.is_empty() && payload_plan(root, &wanted.join(","), &arch, None, "")?.quiet {
        c.token("QUIET")?;
        c.stage(
            "quiet",
            "warn",
            "payload asked for QUIET: winlogon's test ladder is skipped",
            json!([]),
        )?
    }
    let smp = options["smp"].as_i64().unwrap_or(0);
    if smp != 0 {
        c.set_env("VIBEOS_QEMU_SMP", smp.to_string())?;
        c.stage("smp", "warn", format!("-smp {smp}"), json!([]))?
    }
    if flag(options, "ahci") {
        c.set_env("VIBEOS_AHCI_CD", "1")?;
        c.stage(
            "ahci",
            "warn",
            if arch == "arm64" {
                "disk + CD drive on ich9-ahci"
            } else {
                "boot CD on ich9-ahci"
            },
            json!([]),
        )?
    }
    if let Some(gic) = options.get("gic").filter(|v| !v.is_null()) {
        let gic = gic.as_i64().ok_or("gic must be an integer")?;
        if arch != "arm64" && gic != 2 {
            return fail_preflight(
                &mut c,
                "BAD_ARGS",
                "gic",
                "--gic 3 is arm64-only (x86 has no GIC)",
                json!([]),
            );
        }
        c.set_env("VIBEOS_QEMU_GIC", gic.to_string())?;
        if gic == 3 {
            c.stage("gic", "warn", "GICv3 + ITS", json!([]))?
        }
    }
    if flag(options, "smmu") {
        if arch != "arm64" {
            return fail_preflight(
                &mut c,
                "BAD_ARGS",
                "smmu",
                "--smmu is arm64-only",
                json!([]),
            );
        }
        c.set_env("VIBEOS_QEMU_SMMU", "1")?;
        c.stage("smmu", "warn", "SMMUv3 in front of PCI", json!([]))?
    }
    for (name, key, value) in [
        (
            "cpu",
            "VIBEOS_QEMU_CPU",
            options.get("cpu").and_then(Value::as_str),
        ),
        (
            "headless",
            "VIBEOS_QEMU_HEADLESS",
            flag(options, "headless").then_some("1"),
        ),
        (
            "boot-nvme",
            "VIBEOS_QEMU_BOOT_NVME",
            flag(options, "boot_nvme").then_some("1"),
        ),
    ] {
        if let Some(value) = value {
            if arch != "arm64" {
                return fail_preflight(
                    &mut c,
                    "BAD_ARGS",
                    name,
                    format!("--{name} is arm64-only"),
                    json!([]),
                );
            }
            c.set_env(key, value)?;
            c.stage(name, "warn", format!("{key}={value}"), json!([]))?
        }
    }
    if !text(options, "xhci").is_empty() {
        c.set_env("VIBEOS_QEMU_XHCI", "1")?;
        c.set_env("VIBEOS_QEMU_XHCI_MSI", text(options, "xhci"))?;
        c.stage(
            "xhci",
            "warn",
            format!("xHCI rig on {}", text(options, "xhci")),
            json!([]),
        )?
    }
    let bridge = flag(options, "nvme_bridge") || flag(options, "nvme_segment");
    if bridge {
        if arch != "arm64" {
            return fail_preflight(
                &mut c,
                "BAD_ARGS",
                "nvme",
                format!(
                    "{} is arm64-only",
                    if flag(options, "nvme_segment") {
                        "--nvme-segment"
                    } else {
                        "--nvme-bridge"
                    }
                ),
                json!([]),
            );
        }
        c.set_env("VIBEOS_QEMU_NVME_BRIDGE", "port")?
    }
    if flag(options, "nvme_segment") {
        c.set_env("VIBEOS_QEMU_NVME_BRIDGE", "segment")?;
        c.token("PCI_SEGMENT_SPLIT")?
    }
    if smoke_checks::nvme_default_on(flag(options, "nvme") || bridge, raw_arch, &c.env) {
        c.set_env("VIBEOS_QEMU_NVME", "1")?;
        c.stage("nvme", "warn", "NVMe controller attached", json!([]))?
    }
    let mut results = Vec::new();
    for idx in 0..total {
        let mut request = a.as_object().cloned().unwrap_or_default();
        request.extend(json!({"arch":arch,"boot_arch":boot_arch,"run_dir":c.run_dir,"env":c.env,"until":until,"fail_on":fail_on,"idx":idx,"total":total,"want_ladder":flag(options,"ladder"),"attach":flag(options,"attach_on_fail")}).as_object().unwrap().clone());
        let r = if payload_only {
            payload_stage(&mut c, &arch, &wanted.join(","), 0, 1, memory, Some(&boot_arch))?;
            let env = json!(c.env);
            crate::payload_boot::grade(c.host, &arch, &env, &c.run_dir.join("payload"))?
        } else {
            c.call("smoke_one_boot", json!(request))?
        };
        let ok = flag(&r, "ok");
        let name = if total > 1 {
            format!("run{}", idx + 1)
        } else {
            "boot".into()
        };
        c.call("stage",json!({"name":name,"status":if ok{"ok"}else{"fail"},"seconds":r.pointer("/timings/total_seconds").cloned().unwrap_or(json!(0)),"detail":if ok{"reached"}else{r.get("classification").and_then(Value::as_str).unwrap_or(text(&r,"outcome"))},"salient":r.get("salient").cloned().unwrap_or(json!([]))}))?;
        if !ok && c.classification()?.is_empty() {
            c.class(r["classification"].as_str().unwrap_or("FAIL"))?;
            let mut extra = serde_json::Map::new();
            for key in [
                "hang_kind",
                "wedge_confirmed",
                "census_stuck",
                "lockdep_hits",
                "cswitch_hits",
                "screenshot",
            ] {
                if let Some(value) = r.get(key) {
                    if key != "screenshot" || value.as_str().is_some_and(|s| !s.is_empty()) {
                        extra.insert(key.into(), value.clone());
                    }
                }
            }
            c.update(json!({"extra":extra}))?
        }
        results.push(r);
        if c.state()?
            .pointer("/extra/attach/kept")
            .and_then(Value::as_bool)
            == Some(true)
        {
            actual_total = idx + 1;
            break;
        }
    }
    let state = c.state()?;
    if state["extra"].get("screenshot").is_none() {
        if let Some(screen) = results
            .iter()
            .map(|r| text(r, "screenshot"))
            .find(|s| !s.is_empty())
        {
            c.update(json!({"extra":{"screenshot":screen}}))?
        }
    }
    let passes = results.iter().filter(|r| flag(r, "ok")).count() as u64;
    c.update(json!({"extra":{"passes":passes,"runs":actual_total}}))?;
    boot_evidence(&mut c, &results)?;
    let max = |key: &str| {
        results
            .iter()
            .filter_map(|r| r[key].as_u64())
            .max()
            .unwrap_or(0)
    };
    let stuck = max("census_stuck");
    let lockdep = max("lockdep_hits");
    let cswitch = max("cswitch_hits");
    if stuck != 0 || lockdep != 0 || cswitch != 0 {
        c.update(
            json!({"extra":{"census_stuck":stuck,"lockdep_hits":lockdep,"cswitch_hits":cswitch}}),
        )?;
        let lines = results
            .iter()
            .filter_map(|r| r["census_lines"].as_array())
            .find(|l| !l.is_empty())
            .map(|l| l.iter().take(2).cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        c.stage(
            "health",
            "warn",
            format!(
                "{stuck} [CENSUS] STUCK, {lockdep} [LOCKDEP], {cswitch} [CSWITCH] on a green boot"
            ),
            json!(lines),
        )?
    }
    if boot_arch == "amd64-uefi" && passes == actual_total && !flag(options, "no_net") {
        net_stage(&mut c)?
    }
    let mut payloads = text(options, "payload").to_owned();
    if flag(options, "doom") && !payloads.split(',').any(|p| p == "doom") {
        payloads = format!("{payloads},doom").trim_matches(',').into()
    }
    if !payload_only && !payloads.is_empty() && guest_reached_desktop(&results) {
        for idx in 0..actual_total {
            payload_stage(
                &mut c,
                &arch,
                &payloads,
                idx,
                actual_total,
                memory,
                Some(&boot_arch),
            )?
        }
    }
    tripwire_stage(&mut c, root, &results)?;
    debugger_stage(&mut c, &results)?;
    special_pool_stage(&mut c, &results)?;
    if actual_total > 1 {
        c.update(json!({"extra":{"flake_rate":format!("{passes}/{actual_total}")}}))?;
        if passes > 0 && passes < actual_total {
            if c.classification()?.is_empty() {
                c.class("FLAKY")?
            }
            c.update(json!({"verdict":"FAIL"}))?;
            c.stage(
                "flake",
                "fail",
                format!("{passes}/{actual_total} pass"),
                json!([]),
            )?
        }
    }
    if flag(options, "timing") {
        let state = c.state()?;
        let live = state
            .pointer("/extra/live_log")
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or(c.run_dir.join("serial.log"));
        let tool = root.join("tools/boot_phase_report.py");
        if live.is_file() && tool.is_file() {
            let cmd = vec![
                c.python(),
                tool.to_string_lossy().into_owned(),
                live.to_string_lossy().into_owned(),
                "--sizes".into(),
                root.join(format!("build-{arch}"))
                    .to_string_lossy()
                    .into_owned(),
            ];
            let env = c.env.clone();
            let proc = c.command(cmd, &env, 120, "boot-phase timing")?;
            let report = text(&proc, "stdout").trim();
            if !report.is_empty() {
                let report: String = report.chars().take(12000).collect();
                c.log("boot-phase timing", &report)?
            }
        }
    }
    c.finish()
}
pub fn boot(root: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let mut c = Context::new(root, a, host)?;
    let options = a.get("args").unwrap_or(a);
    let arch = base_arch(text(options, "arch"));
    let boot_arch = vm_arch(text(options, "arch"))?;
    let mut request = a.as_object().cloned().unwrap_or_default();
    request.extend(json!({"arch":arch,"boot_arch":boot_arch,"run_dir":c.run_dir,"env":c.env,"until":text(options,"until"),"fail_on":options.get("fail_on").cloned().unwrap_or(Value::Null),"idx":0,"total":1}).as_object().unwrap().clone());
    let r = c.call("smoke_one_boot", json!(request))?;
    let ok = flag(&r, "ok");
    c.stage(
        "boot",
        if ok { "ok" } else { "fail" },
        if ok {
            "reached"
        } else {
            r["classification"].as_str().unwrap_or(text(&r, "outcome"))
        },
        r.get("salient").cloned().unwrap_or(json!([])),
    )?;
    if !ok {
        c.class(r["classification"].as_str().unwrap_or("FAIL"))?
    }
    boot_evidence(&mut c, &[r])?;
    c.finish()
}
/// Can `payloads` run on `arch` at all? The refusal `payload_stage` would record on every
/// boot, asked once up front so a soak never spends hours banking the same refusal.
pub fn payload_refusal(root: &Path, payloads: &str, arch: &str) -> Result<Option<String>> {
    let base = arch.split('-').next().unwrap_or(arch);
    Ok(payload_plan(root, payloads, base, Some(&vm_arch(arch)?), "")?.refusal)
}

/// One farm boot that runs a payload suite: smoke's own `payload_stage` (the suite boots its
/// VM), driven over the farm worker's run, returned in `smoke_one_boot`'s result shape so the
/// farm corpus and farm-report classify a payload failure exactly as smoke classifies it.
fn payload_boot(root: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let arch = text(a, "arch").to_owned();
    let payloads = text(a, "payload").to_owned();
    if payloads.is_empty() {
        return Err("smoke_payload_boot needs a payload".into());
    }
    let base = arch.split('-').next().unwrap_or(&arch).to_owned();
    let mut c = Context::new(root, a, host)?;
    // test_payload.py's --arch is the VM arch (amd64-uefi), never the bare build arch.
    let boot_arch = vm_arch(&arch)?;
    payload_stage(&mut c, &base, &payloads, 0, 1, "", Some(&boot_arch))?;
    let state = c.state()?;
    let stage = state["stages"]
        .as_array()
        .and_then(|v| {
            // The boot without a logon counts too: a failure of either is the result.
            let ours = |s: &&Value| s["name"] == "payload" || s["name"] == "payload-nologon";
            v.iter()
                .filter(ours)
                .find(|s| s["status"] == "fail")
                .or_else(|| v.iter().find(ours))
        })
        .cloned()
        .ok_or("payload_stage recorded no payload stage")?;
    let ok = stage["status"] == "ok";
    let classification = match text(&state, "classification") {
        "" if !ok => "PAYLOAD_FAIL".to_owned(),
        c => c.to_owned(),
    };
    let mut salient = vec![json!(text(&stage, "detail"))];
    salient.extend(stage["salient"].as_array().cloned().unwrap_or_default());
    Ok(json!({
        "ok": ok,
        "outcome": if ok { "payload_ok" } else { "payload_fail" },
        "classification": if ok { String::new() } else { classification },
        "payload": payloads,
        "salient": salient,
    }))
}

pub fn dispatch(root: &Path, request: &Value, host: &mut dyn Host) -> Result<Value> {
    let a = args(request);
    Ok(match text(request, "op") {
        "smoke_payload_boot" => payload_boot(root, a, host)?,
        "smoke_run" => smoke(root, a, host)?,
        "smoke_boot" => boot(root, a, host)?,
        "smoke_run_guest_reached_desktop" => json!(guest_reached_desktop(
            a["results"].as_array().ok_or("missing boot results")?
        )),
        "smoke_run_payload_build_flags" => json!(payload_build_flags(
            root,
            &serde_json::from_value::<Vec<String>>(a["names"].clone())?
        )?),
        "smoke_run_payload_crash" => payload_crash(
            root,
            text(a, "arch"),
            Path::new(text(a, "payload_dir")),
            a.get("known_flakes")
                .unwrap_or(&crate::verdict::known_flakes()),
        )?,
        "smoke_run_payload_boot_grade" => crate::payload_boot::grade(
            host,
            text(a, "arch"),
            &a["env"],
            Path::new(text(a, "payload_dir")),
        )?,
        "smoke_run_payload_plan" => {
            let p = payload_plan(
                root,
                text(a, "payloads"),
                text(a, "arch"),
                a["boot_arch"].as_str(),
                text(a, "vm_memory_override"),
            )?;
            json!({"pytest_arch":p.pytest_arch,"drain":p.drain,"vm_memory":p.memory,"extra_args":p.extra,"refusal":p.refusal})
        }
        "smoke_run_boot_evidence" => {
            let mut c = Context::new(root, a, host)?;
            boot_evidence(
                &mut c,
                a["results"].as_array().ok_or("missing boot results")?,
            )?;
            Value::Null
        }
        "smoke_run_net_stage" => {
            let mut c = Context::new(root, a, host)?;
            net_stage(&mut c)?;
            Value::Null
        }
        "smoke_run_payload_stage" => {
            let mut c = Context::new(root, a, host)?;
            payload_stage(
                &mut c,
                text(a, "arch"),
                text(a, "payloads"),
                a["idx"].as_u64().unwrap_or(0),
                a["total"].as_u64().unwrap_or(1),
                text(a, "vm_memory_override"),
                a["boot_arch"].as_str(),
            )?;
            Value::Null
        }
        "smoke_run_qemu_preflight" => {
            let mut c = Context::new(root, a, host)?;
            qemu_preflight(&mut c, text(a, "boot_arch"))?
        }
        "smoke_run_staged_payloads" => {
            host.call("payload_stamp", json!({"arch":text(a,"arch")}))?
        }
        op => return Err(Error::new(format!("unknown outer smoke operation {op}"))),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_payloads_todo_lines_reach_the_result_once() {
        let serial = "[INHERIT] TODO 32-to-64: not checked\r\n[INHERIT] TODO 32-to-64: not checked\n\
                      [INHERIT] done PASS\nerr:[x] TODO no\n[a b] TODO no\n";
        assert_eq!(todo_lines(serial), ["32-to-64: not checked"]);
        assert!(todo_lines("[INHERIT] done PASS").is_empty());
    }
    #[test]
    fn launch_failures_do_not_discard_payload_coverage() {
        assert!(guest_reached_desktop(&[
            json!({"ok":true}),
            json!({"ok":false,"classification":"LAUNCH_FAIL"})
        ]));
        assert!(!guest_reached_desktop(&[
            json!({"ok":true}),
            json!({"ok":false,"classification":"BUGCHECK"})
        ]));
        assert!(!guest_reached_desktop(&[
            json!({"ok":false,"classification":"LAUNCH_FAIL"})
        ]));
    }
    #[test]
    fn payload_yamls_drive_memory_and_budgets() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("tools/payloads/load");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("payload.yaml"),"test:\n  launch_drain_secs: 7200\n  vm_memory: 2G\n  qemu_extra_args: '-device e1000 -drive file={root}/d.img'\n  net: true\n").unwrap();
        let plan = payload_plan(dir.path(), "load", "amd64", Some("amd64-bios"), "").unwrap();
        assert!(plan.refusal.is_some());
        let plan = payload_plan(dir.path(), "load", "amd64", None, "768M").unwrap();
        assert_eq!(plan.drain, 7200.);
        assert_eq!(plan.memory, "768M");
        assert_eq!(plan.pytest_arch, "amd64-uefi-net");
        assert_eq!(
            plan.extra,
            vec![format!("-device e1000 -drive file={}/d.img", dir.path().display())]
        );
    }
    #[test]
    fn payload_quiet_reaches_the_plan() {
        let dir = tempfile::tempdir().unwrap();
        for (name, yaml) in [
            ("loud", "test:\n  vm_memory: 2G\n"),
            ("calm", "test:\n  quiet: true\n"),
        ] {
            let p = dir.path().join("tools/payloads").join(name);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("payload.yaml"), yaml).unwrap();
        }
        assert!(
            !payload_plan(dir.path(), "loud", "amd64", None, "")
                .unwrap()
                .quiet
        );
        assert!(
            payload_plan(dir.path(), "calm", "amd64", None, "")
                .unwrap()
                .quiet
        );
        assert!(
            payload_plan(dir.path(), "loud,calm", "amd64", None, "")
                .unwrap()
                .quiet
        );
    }
    #[test]
    fn a_payload_can_ask_for_a_boot_without_a_logon_too() {
        let dir = tempfile::tempdir().unwrap();
        for (name, yaml) in [
            ("plain", "test:\n  quiet: true\n"),
            ("system", "test:\n  also_without_logon: true\n"),
        ] {
            let p = dir.path().join("tools/payloads").join(name);
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join("payload.yaml"), yaml).unwrap();
        }
        for (names, want) in [("plain", false), ("system", true), ("plain,system", true)] {
            let plan = payload_plan(dir.path(), names, "amd64", None, "").unwrap();
            assert_eq!(plan.also_without_logon, want, "{names}");
        }
    }
    /// Stands in for the payload boots: `fail` names the boot whose suite fails, `serial` what the
    /// boot without a logon prints.
    struct TwoBoots {
        state: Value,
        fail: &'static str,
        serial: &'static str,
    }
    impl Host for TwoBoots {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            Ok(match op {
                "get_run" => self.state.clone(),
                "set_run" => {
                    self.state["classification"] = a["classification"].clone();
                    Value::Null
                }
                "stage" => {
                    self.state["stages"].as_array_mut().unwrap().push(a);
                    Value::Null
                }
                "command" => {
                    let nobody = a["env"]["VIBEOS_QEMU_NOLOGON"] == "1";
                    let dir = Path::new(text(&a["env"], "VIBEOS_ARTIFACT_DIR"));
                    let logged_on =
                        "[WINLOGON] Init complete. Starting the logon\nNOT RUN as this user\n";
                    fs::write(
                        dir.join("a_serial.log"),
                        if nobody { self.serial } else { logged_on },
                    )?;
                    let failed = self.fail == if nobody { "nobody" } else { "user" };
                    json!({"returncode":i32::from(failed),"stdout":if failed {"1 failed"} else {"1 passed"},"stderr":""})
                }
                _ => return Err(Error::new(format!("unexpected callback {op}"))),
            })
        }
    }
    #[test]
    fn both_payload_boots_count() {
        const NOBODY: &str = "[WINLOGON] Init complete. Spawning explorer.exe...\n";
        const SKIPPED: &str =
            "[WINLOGON] Init complete. Spawning explorer.exe...\nNOT RUN as this user\n";
        const LOGGED_ON: &str = "[WINLOGON] Init complete. Starting the logon\n";
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("tools/payloads/system");
        fs::create_dir_all(&p).unwrap();
        fs::write(
            p.join("payload.yaml"),
            "test:\n  also_without_logon: true\n",
        )
        .unwrap();
        for (what, fail, serial, env, want) in [
            (
                "both pass",
                "",
                NOBODY,
                json!({}),
                vec![("payload", "ok"), ("payload-nologon", "ok")],
            ),
            (
                "first fails",
                "user",
                NOBODY,
                json!({}),
                vec![("payload", "fail"), ("payload-nologon", "ok")],
            ),
            (
                "second fails",
                "nobody",
                NOBODY,
                json!({}),
                vec![("payload", "ok"), ("payload-nologon", "fail")],
            ),
            (
                "second skips the part",
                "",
                SKIPPED,
                json!({}),
                vec![("payload", "ok"), ("payload-nologon", "fail")],
            ),
            (
                "second logs a user on",
                "",
                LOGGED_ON,
                json!({}),
                vec![("payload", "ok"), ("payload-nologon", "fail")],
            ),
            (
                "second left no log",
                "",
                "",
                json!({}),
                vec![("payload", "ok"), ("payload-nologon", "fail")],
            ),
            (
                "only without a logon",
                "",
                NOBODY,
                json!({"VIBEOS_QEMU_NOLOGON":"1"}),
                vec![("payload", "ok")],
            ),
            (
                "only without a logon, skips",
                "",
                SKIPPED,
                json!({"VIBEOS_QEMU_NOLOGON":"1"}),
                vec![("payload", "fail")],
            ),
        ] {
            let run = tempfile::tempdir().unwrap();
            let mut host = TwoBoots {
                state: json!({"stages":[],"classification":"","extra":{}}),
                fail,
                serial,
            };
            let a = json!({"run_dir":run.path(),"env":env});
            let mut c = Context::new(dir.path(), &a, &mut host).unwrap();
            payload_stage(&mut c, "amd64", "system", 0, 1, "", None).unwrap();
            let stages = host.state["stages"].as_array().unwrap();
            let got: Vec<_> = stages
                .iter()
                .map(|s| (text(s, "name"), text(s, "status")))
                .collect();
            assert_eq!(got, want, "{what}: {stages:?}");
            // A farm boot reports one result for both, so the worse one has to be it.
            let mut host = TwoBoots {
                state: json!({"stages":[],"classification":"","extra":{}}),
                fail,
                serial,
            };
            let run = tempfile::tempdir().unwrap();
            let a = json!({"run_dir":run.path(),"env":env,"arch":"amd64","payload":"system"});
            let farm = payload_boot(dir.path(), &a, &mut host).unwrap();
            assert_eq!(
                farm["ok"],
                want.iter().all(|(_, status)| *status == "ok"),
                "farm, {what}: {farm}"
            );
            for s in stages.iter().filter(|s| s["status"] == "ok") {
                assert!(
                    text(s, "detail").contains("logged on: 1 passed"),
                    "{what}: {s}"
                );
            }
        }
    }
    /// A suite whose VM left `note` about its wait for a place, and that then failed.
    struct SlotHost {
        state: Value,
        note: &'static str,
        timeout: u64,
    }
    impl Host for SlotHost {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            Ok(match op {
                "get_run" => self.state.clone(),
                "set_run" => {
                    for (key, value) in a.as_object().unwrap() {
                        self.state[key] = value.clone();
                    }
                    Value::Null
                }
                "stage" => {
                    self.state["stages"].as_array_mut().unwrap().push(a);
                    Value::Null
                }
                "log" | "finalize" => Value::Null,
                "command" => {
                    self.timeout = a["timeout"].as_u64().unwrap();
                    let dir = Path::new(text(&a["env"], "VIBEOS_ARTIFACT_DIR"));
                    fs::create_dir_all(dir)?;
                    fs::write(dir.join("vm-slot.json"), self.note)?;
                    json!({"returncode":1,"stdout":"1 error","stderr":""})
                }
                _ => return Err(Error::new(format!("unexpected callback {op}"))),
            })
        }
    }
    #[test]
    fn a_stage_that_got_no_slot_says_so_and_not_that_its_tests_failed() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("tests/qemu")).unwrap();
        fs::write(dir.path().join("tests/qemu/test_net.py"), "").unwrap();
        fs::create_dir_all(dir.path().join("tools/payloads/system")).unwrap();
        fs::write(dir.path().join("tools/payloads/system/payload.yaml"), "test:\n  launch_drain_secs: 100\n").unwrap();
        const REFUSED: &str = r#"{"state":"refused","seconds":7.2,"error":"no free QEMU slot"}"#;
        const WAITING: &str = r#"{"state":"waiting","seconds":0,"error":""}"#;
        const GRANTED: &str = r#"{"state":"granted","seconds":500,"error":""}"#;
        for (note, said) in [
            (REFUSED, Some("no VM slot after 7 s (no free QEMU slot)")),
            (WAITING, Some("no VM slot after ")),
            (GRANTED, None),
        ] {
            for stage in ["net", "payload"] {
                let run = tempfile::tempdir().unwrap();
                let boot = json!({"name":"boot","status":"ok"});
                let mut host = SlotHost {
                    state: json!({"stages":[boot],"classification":"","extra":{}}),
                    note,
                    timeout: 0,
                };
                let env = json!({"VIBEOS_QEMU_QUEUE_TIMEOUT":"50","VIBEOS_HOST_LOCK_TIMEOUT":"7"});
                let a = json!({"run_dir":run.path(),"env":env});
                let mut c = Context::new(dir.path(), &a, &mut host).unwrap();
                if stage == "net" {
                    net_stage(&mut c).unwrap();
                } else {
                    payload_stage(&mut c, "amd64", "system", 0, 1, "", None).unwrap();
                }
                let last = host.state["stages"].as_array().unwrap().last().unwrap();
                assert_eq!((text(last, "name"), text(last, "status")), (stage, "fail"), "{last}");
                assert_eq!(host.timeout % 100, 57, "{stage}: the wait has its own time");
                let class = text(&host.state, "classification");
                match said {
                    Some(said) => {
                        assert!(text(last, "detail").starts_with(said), "{last}");
                        assert_eq!(class, "HOST_STARVED", "{stage}, {note}");
                    }
                    None => {
                        assert!(!text(last, "detail").contains("no VM slot"), "{last}");
                        assert_ne!(class, "HOST_STARVED", "{stage}");
                    }
                }
            }
        }
    }
    #[test]
    fn a_run_whose_only_red_stages_never_booted_is_not_run() {
        let dir = tempfile::tempdir().unwrap();
        for (others, verdict) in [
            (vec![("boot", "ok"), ("staleness", "warn")], "NOT_RUN"),
            (vec![("boot", "fail")], "FAIL"),
        ] {
            let stages: Vec<_> = others.iter().map(|(n, s)| json!({"name":n,"status":s,"detail":"x"})).collect();
            let state = json!({"stages":stages,"classification":"","extra":{},"verdict":"FAIL"});
            let mut host = SlotHost { state, note: "", timeout: 0 };
            let a = json!({"run_dir":dir.path(),"env":{}});
            let mut c = Context::new(dir.path(), &a, &mut host).unwrap();
            never_booted(&mut c, "net", "no VM slot after 7 s".into()).unwrap();
            c.finish().unwrap();
            assert_eq!(host.state["verdict"], verdict);
        }
        // Nothing red: the verdict stays what the stages made it.
        let state = json!({"stages":[{"name":"boot","status":"ok"}],"extra":{},"verdict":"OK"});
        let mut host = SlotHost { state, note: "", timeout: 0 };
        let a = json!({"run_dir":dir.path(),"env":{}});
        Context::new(dir.path(), &a, &mut host).unwrap().finish().unwrap();
        assert_eq!(host.state["verdict"], "OK");
    }
    struct PreflightHost {
        state: Value,
        fresh: bool,
        boots: usize,
        staged: Vec<String>,
    }
    impl Host for PreflightHost {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            Ok(match op {
                "get_run" => self.state.clone(),
                "set_run" => {
                    for (k, v) in a.as_object().unwrap() {
                        self.state[k] = v.clone()
                    }
                    self.state.clone()
                }
                "stage" => {
                    self.state["stages"].as_array_mut().unwrap().push(a);
                    Value::Null
                }
                "provenance_check_staleness" => {
                    json!({"fresh":self.fresh,"reasons":["media is stale"],"warm":false})
                }
                "payload_stamp" => json!(self.staged),
                "finalize" => json!(if text(&self.state, "classification").is_empty() {
                    0
                } else {
                    1
                }),
                "smoke_one_boot" => {
                    self.boots += 1;
                    return Err("preflight admitted an unintended boot".into());
                }
                _ => return Err(Error::new(format!("unexpected callback {op}"))),
            })
        }
    }
    #[test]
    fn a_selection_staged_by_an_unfinished_build_is_not_in_the_media() {
        use std::time::{Duration, SystemTime};
        let dir = tempfile::tempdir().unwrap();
        let set = |n: &str, t: SystemTime| {
            let f = std::fs::File::create(dir.path().join(n)).unwrap();
            f.set_modified(t).unwrap();
        };
        let t0 = SystemTime::now() - Duration::from_secs(600);
        assert_eq!(
            unfinished_payload_build(dir.path()),
            None,
            "no selection: nothing to judge"
        );
        set("payload-selection.json", t0);
        assert!(unfinished_payload_build(dir.path())
            .unwrap()
            .contains("no build"));
        set(".vibeos-build-stamp.json", t0 + Duration::from_secs(60));
        assert_eq!(
            unfinished_payload_build(dir.path()),
            None,
            "selection then a finished build"
        );
        set("payload-selection.json", t0 + Duration::from_secs(120));
        assert!(unfinished_payload_build(dir.path())
            .unwrap()
            .contains("did not finish"));
    }
    #[test]
    fn the_staleness_check_records_its_time() {
        let dir = tempfile::tempdir().unwrap();
        let mut host = PreflightHost {
            state: json!({"classification":"","stages":[],"extra":{}}),
            fresh: true,
            boots: 0,
            staged: vec![],
        };
        let args = json!({"run_dir":dir.path(),"args":{"arch":"amd64","no_net":true},"env":{}});
        let _ = smoke(dir.path(), &args, &mut host);
        let stages = host.state["stages"].as_array().unwrap();
        let s = stages.iter().find(|s| s["name"] == "staleness").unwrap();
        assert!(s["seconds"].as_f64().unwrap() > 0.0, "{s}");
    }
    #[test]
    fn ladder_refuses_media_that_runs_a_payload() {
        let dir = tempfile::tempdir().unwrap();
        let mut host = PreflightHost {
            state: json!({"classification":"","stages":[],"extra":{}}),
            fresh: true,
            boots: 0,
            staged: vec!["appstorm64".into()],
        };
        let args = json!({"run_dir":dir.path(),"args":{"arch":"arm64","ladder":true,"no_net":true},"env":{}});
        assert_eq!(smoke(dir.path(), &args, &mut host).unwrap(), 1);
        assert_eq!(host.state["classification"], "LADDER_MEDIA_HAS_PAYLOAD");
        assert_eq!(host.boots, 0);
        // The gate's media: the kmtest sweep alone is the ladder's usual company.
        let mut host = PreflightHost {
            state: json!({"classification":"","stages":[],"extra":{}}),
            fresh: true,
            boots: 0,
            staged: vec!["kmtest".into()],
        };
        let _ = smoke(dir.path(), &args, &mut host);
        assert_ne!(host.state["classification"], "LADDER_MEDIA_HAS_PAYLOAD");
        // amd64's gate media also co-boots tebswitch32 (conformance_payloads): still gate media.
        let mut host = PreflightHost {
            state: json!({"classification":"","stages":[],"extra":{}}),
            fresh: true,
            boots: 0,
            staged: vec!["kmtest".into(), "tebswitch32".into()],
        };
        let amd64 = json!({"run_dir":dir.path(),"args":{"arch":"amd64","ladder":true,"no_net":true},"env":{}});
        let _ = smoke(dir.path(), &amd64, &mut host);
        assert_ne!(host.state["classification"], "LADDER_MEDIA_HAS_PAYLOAD");
        // ...but only on amd64: it isn't one of arm64's co-booted probes, so there it is a payload.
        let mut host = PreflightHost {
            state: json!({"classification":"","stages":[],"extra":{}}),
            fresh: true,
            boots: 0,
            staged: vec!["kmtest".into(), "tebswitch32".into()],
        };
        assert_eq!(smoke(dir.path(), &args, &mut host).unwrap(), 1);
        assert_eq!(host.state["classification"], "LADDER_MEDIA_HAS_PAYLOAD");
        // The FEX stage's media: --fex-out-dir stages no payloads, whatever the stamp says.
        let mut host = PreflightHost {
            state: json!({"classification":"","stages":[],"extra":{}}),
            fresh: true,
            boots: 0,
            staged: vec!["appstorm64".into()],
        };
        let args = json!({"run_dir":dir.path(),"args":{"arch":"arm64","ladder":true,"no_net":true},"env":{"VIBEOS_ARM64_MEDIA_DIR":"qemu/fex"}});
        let _ = smoke(dir.path(), &args, &mut host);
        assert_ne!(host.state["classification"], "LADDER_MEDIA_HAS_PAYLOAD");
    }
    #[test]
    fn the_summary_names_the_hash_of_stamped_media_only() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let build = root.join("build-amd64");
        std::fs::create_dir_all(&build).unwrap();
        let media = build.join("livecd.iso");
        std::fs::write(&media, "image").unwrap();
        assert!(
            media_source(root, "amd64", &media)["sha256"].is_null(),
            "no stamp"
        );
        let stamp = json!({"arch":"amd64","ts":1,"git_fingerprint":"f","rust_src_hash":"r",
            "boot_media":"build-amd64/livecd.iso","boot_media_sha":"abc","cold":false,"head_sha":"c0ffee"});
        std::fs::write(build.join(".vibeos-build-stamp.json"), stamp.to_string()).unwrap();
        let source = media_source(root, "amd64", &media);
        assert_eq!(
            (&source["commit"], &source["sha256"]),
            (&json!("c0ffee"), &json!("abc"))
        );
        let other = root.join("other.iso");
        std::fs::write(&other, "image").unwrap();
        assert!(
            media_source(root, "amd64", &other)["sha256"].is_null(),
            "not the stamped media"
        );
    }
    #[test]
    fn a_kmtest_payload_needs_a_build_with_the_kmtest_programs() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (name, src) in [
            ("low", "tools/payloads/kmtest/kmtest-sweep-{arch}.exe"),
            ("other", "tools/payloads/other/other-{arch}.exe"),
        ] {
            let d = root.join("tools/payloads").join(name);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(
                d.join("payload.yaml"),
                format!("binaries:\n  - src: {src}\n"),
            )
            .unwrap();
        }
        let build = root.join("build-amd64");
        std::fs::create_dir_all(&build).unwrap();
        let cache = |kmtests: &str| {
            let text =
                format!("ENABLE_ROSTESTS:BOOL=OFF\nENABLE_ROSTESTS_KMTESTS:BOOL={kmtests}\n");
            std::fs::write(build.join("CMakeCache.txt"), text).unwrap()
        };
        let (low, other) = (["low".to_string()], ["other".to_string()]);
        cache("OFF");
        let why = missing_kmtests(root, &build, &low).unwrap().unwrap();
        assert!(why.contains("--kmtests"), "{why}");
        assert_eq!(missing_kmtests(root, &build, &other).unwrap(), None);
        assert_eq!(payload_build_flags(root, &low).unwrap(), " --kmtests");
        assert_eq!(payload_build_flags(root, &other).unwrap(), "");
        cache("ON");
        assert_eq!(missing_kmtests(root, &build, &low).unwrap(), None);
    }
    #[test]
    fn missing_payload_and_stale_media_refuse_before_a_vm_exists() {
        let dir = tempfile::tempdir().unwrap();
        for (fresh, expected) in [(false, "STALE_MEDIA"), (true, "PAYLOAD_NOT_IN_MEDIA")] {
            let mut host = PreflightHost {
                state: json!({"classification":"","stages":[],"extra":{}}),
                fresh,
                boots: 0,
                staged: vec![],
            };
            let args = json!({"run_dir":dir.path(),"args":{"arch":"amd64","payload":"absent","no_net":true},"env":{}});
            assert_eq!(smoke(dir.path(), &args, &mut host).unwrap(), 1);
            assert_eq!(host.state["classification"], expected);
            assert_eq!(host.boots, 0);
        }
    }
}
