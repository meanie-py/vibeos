//! Gate child command policy and durable verdict recovery.
use crate::{callback::Host, gate_run, Error, Result};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Instant, UNIX_EPOCH},
};
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v[k].as_str().unwrap_or(d)
}
fn text_lines(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            s.as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| s.to_string())
        })
        .collect()
}
pub fn last_words(text: &str, limit: usize) -> String {
    text.lines()
        .rev()
        .map(str::trim)
        .find(|s| !s.is_empty())
        .map(|s| s.chars().take(limit).collect())
        .unwrap_or_else(|| "(no output at all)".into())
}
/// The `door` of the run whose rendered summary is `stdout` (its `full log:  <dir>/full.log`
/// line names the run dir), for a child that writes outside the gate's root.
fn run_door(stdout: &str) -> Value {
    stdout
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix("full log:"))
        .and_then(|p| Path::new(p.trim()).parent().map(|d| d.join("summary.json")))
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .map_or(Value::Null, |v| v["door"].clone())
}
pub fn summary(root: &Path) -> Value {
    let mut hits = fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path().join("summary.json")))
        .filter(|p| p.is_file())
        .collect::<Vec<_>>();
    hits.sort();
    let Some(p) = hits.last() else {
        return json!({});
    };
    let mut data = fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .unwrap_or(json!({}));
    if data["incomplete"] == true || !data.is_object() {
        return json!({});
    }
    data["_dir"] = json!(p.parent());
    data
}
pub fn salient(summary: &Value) -> String {
    for st in summary["stages"].as_array().into_iter().flatten() {
        if matches!(st["status"].as_str(), Some("warn" | "fail")) {
            if let Some(v) = st["salient"].as_array().and_then(|a| a.first()) {
                return v
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| v.to_string());
            }
        }
    }
    String::new()
}
pub fn classification(stdout: &str) -> String {
    if stdout
        .lines()
        .any(|s| s.starts_with("DISK_ADMISSION_FAIL:"))
    {
        return "DISK_ADMISSION_FAIL".into();
    }
    for line in stdout.lines() {
        if let Some(path) = line
            .strip_prefix("full log:")
            .map(str::trim)
            .and_then(|s| s.strip_suffix("/full.log"))
        {
            let file = Path::new(path).join("summary.json");
            return fs::read(file)
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .map(|v| s(&v, "classification", "").to_owned())
                .unwrap_or_default();
        }
    }
    String::new()
}
fn execute(
    host: &mut dyn Host,
    repo: &Path,
    root: &Path,
    cmd: Value,
    env: Value,
    timeout: Value,
) -> Result<Value> {
    host.call(
        "gate_command",
        json!({"argv":cmd,"cwd":repo,"root":root,"env":env,"timeout":timeout}),
    )
}
fn console(cp: &Value) -> String {
    format!(
        "{}{}",
        s(cp, "stdout", ""),
        if s(cp, "stderr", "").is_empty() {
            String::new()
        } else {
            format!("\n--- stderr ---\n{}", s(cp, "stderr", ""))
        }
    )
}
fn env(a: &Value) -> Value {
    a.get("env")
        .cloned()
        .unwrap_or_else(|| json!(std::env::vars().collect::<BTreeMap<_, _>>()))
}
/// Every boot serial a smoke run under `root` wrote (`<run>/serial.log`, `<run>/boot*/serial.log`).
fn run_serials(root: &Path) -> Vec<String> {
    let mut out = vec![];
    let Ok(runs) = fs::read_dir(root) else {
        return out;
    };
    for run in runs.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        let mut paths = vec![run.join("serial.log")];
        if let Ok(boots) = fs::read_dir(&run) {
            paths.extend(boots.flatten().map(|e| e.path().join("serial.log")));
        }
        out.extend(
            paths
                .into_iter()
                .filter_map(|p| fs::read(p).ok())
                .map(|b| String::from_utf8_lossy(&b).into_owned()),
        );
    }
    out
}
/// The amd64 live CD booted with /NOLOGON: the way to a desktop when the logon is what is broken,
/// which no other lane takes.
pub const NOLOGON_LANE: &str = "amd64-nologon";
/// The boot sectors for hard disks; every gate that includes amd64 runs it (`loader_fat`).
pub const LOADER_FAT_LANE: &str = "loader-fat:amd64-bios";
pub fn smoke(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let lane = s(a, "arch", "");
    let arch = if lane == NOLOGON_LANE { "amd64" } else { lane };
    let mut cmd = vec![
        repo.join("vibeos-cli").to_string_lossy().into_owned(),
        "smoke".into(),
        "--arch".into(),
        arch.into(),
    ];
    cmd.extend(text_lines(&a["extra"]));
    let mut env = env(a);
    env["VIBEOS_ARTIFACT_ROOT"] = json!(root);
    if lane == NOLOGON_LANE {
        env["VIBEOS_QEMU_NOLOGON"] = json!("1");
    } else if arch == "amd64" {
        // The gate's i386 build carries user32_winetest (build(), below), so its absence
        // here is a red ladder, not a quiet skip.
        env["VIBEOS_LADDER_REQUIRE_WINETEST"] = json!("1");
    }
    let start = Instant::now();
    let cp = execute(host, repo, &root, json!(cmd), env, Value::Null)?;
    let seconds = start.elapsed().as_secs_f64();
    let console = console(&cp);
    let log = root.join("smoke-console.log");
    fs::write(&log, &console)?;
    let summary = summary(&root);
    let rc = cp["returncode"].as_i64().unwrap_or(1);
    if summary.as_object().is_none_or(|s| s.is_empty()) {
        // No verdict is not proof of a flake. A boot that died fatally and then outran its
        // VM lifetime looks exactly like this, and retrying it washed a real arm64 BUGCHECK
        // 0x19 out as "recovered-after-flake" (batch 214). Read the serial first.
        if let Some((class, line)) = run_serials(&root)
            .iter()
            .find_map(|s| crate::verdict::fatal_detail(s))
        {
            return Ok(
                json!({"arch":lane,"verdict":"FAIL","classification":class,"ok":false,"retryable":false,"exit":rc,"seconds":seconds,"run_dir":root,"salient":format!("{line}; smoke --arch {arch} then exited {rc} without a verdict: {}  (full: {})",last_words(&console,240),log.display())}),
            );
        }
        if console.contains("(lifetime exceeded)") {
            return Ok(
                json!({"arch":lane,"verdict":"FAIL","classification":"LIFETIME_EXCEEDED","ok":false,"retryable":true,"exit":rc,"seconds":seconds,"run_dir":root,"salient":format!("smoke --arch {arch}: the VM outran VIBEOS_QEMU_MAX_LIFETIME and was stopped, with no fatal stop in its serial  (full: {})",log.display())}),
            );
        }
        return Ok(
            json!({"arch":lane,"verdict":"FAIL","classification":"SMOKE_NO_SUMMARY","ok":false,"retryable":true,"exit":rc,"seconds":seconds,"run_dir":root,"salient":format!("smoke --arch {arch} exited {rc} after {seconds:.1}s without recording a verdict — it died before the boot could return one. Last output: {}  (full: {})",last_words(&console,240),log.display())}),
        );
    }
    let verdict = s(&summary, "verdict", if rc == 0 { "OK" } else { "FAIL" });
    let class = s(
        &summary,
        "classification",
        if rc == 0 { "" } else { "FAIL" },
    );
    let mut said = salient(&summary);
    if !matches!(verdict, "OK" | "WARN") {
        // The natural next command after a red lane is a re-run, and a plain one drops the
        // lane's knobs: `--repeat 6` of an `--smp 2` 0x19 booted one vcpu and went green.
        said = format!(
            "{said}  repro: ./vibeos-cli smoke --arch {arch} --like {} --repeat 3",
            root.display()
        );
    }
    Ok(
        json!({"arch":lane,"verdict":verdict,"classification":class,"ok":matches!(verdict,"OK"|"WARN"),"retryable":gate_run::retryable(class,&summary),"hang_kind":summary["hang_kind"],"wedge_confirmed":summary["wedge_confirmed"]==true,"census_stuck":summary.get("census_stuck").cloned().unwrap_or(json!(0)),"exit":rc,"seconds":seconds,"run_dir":summary.get("_dir").cloned().unwrap_or(json!(root)),"flake_rate":summary["flake_rate"],"screenshot":summary["screenshot"],"salient":said,"door":summary["door"]}),
    )
}
/// Where the gate masters the arm64 FEX media, repo-relative. Plain `qemu/{boot,ramdisk}.img`
/// stays what smoke:arm64, cohab and tooling read while this stage runs beside them.
pub const FEX_MEDIA_DIR: &str = "qemu/fex";
/// The media half of the arm64 FEX ladder (gate stage `ladder:arm64-fex`). VIBEOS_FEX=1 changes
/// no ninja output, only what mkramdisk stages, so this masters the gate's own build-arm64
/// binaries a second time, with the FEX guests, into FEX_MEDIA_DIR, instead of a second arm64
/// build of identical binaries. The gate schedules it as a BUILD: it writes build-fex-arm64/ and
/// build-fex-hello/ at the repo root, which the deferred source lint walks, so that lint waits
/// for it like any build (batch 210's first try ran them together and the walk tripped over a
/// CMake TryCompile dir being deleted under it). Each step that cannot do its job is a red
/// result naming the step, and mkramdisk's `--fex-out-dir` mode fails on every CPU layer,
/// guest or closure it would otherwise leave out.
pub fn fex_media(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let start = Instant::now();
    let ambient = env(a);
    let script = |rel: &str| repo.join(rel).to_string_lossy().into_owned();
    let mut steps: Vec<(&str, &str, Vec<String>)> = vec![(
        "FEX_BUILD_FAIL",
        "build-fex",
        // refresh_cpu keeps build-fex-arm64 current on every arm64 build once it is
        // configured; this provisions it in a tree that never had one. Incremental.
        vec!["bash".into(), script("tools/fex/build-fex.sh")],
    )];
    // Likewise the x86-64 CPU layer: refresh_cpu rebuilds it when its sources move, but never
    // creates it, and the strict master refuses media without it (batch 210, first try).
    if !repo
        .join(vibeos_build::cli_build_helpers::CPU_DLL)
        .is_file()
    {
        steps.push((
            "FEX_BUILD_FAIL",
            "build-hello-compute",
            vec!["bash".into(), script("tools/fex/build-hello-compute.sh")],
        ));
    }
    steps.push((
        "FEX_MEDIA_FAIL",
        "fex-media",
        vec![
            "bash".into(),
            script("qemu/mkramdisk.sh"),
            "--fex-out-dir".into(),
            FEX_MEDIA_DIR.into(),
        ],
    ));
    for (class, step, cmd) in steps {
        let cp = execute(host, repo, &root, json!(cmd), ambient.clone(), Value::Null)?;
        let rc = cp["returncode"].as_i64().unwrap_or(1);
        let out = console(&cp);
        let log = root.join(format!("{step}.log"));
        fs::write(&log, &out)?;
        if rc != 0 {
            return Ok(json!({
                "arch":"arm64-fex","verdict":"FAIL","classification":class,"ok":false,
                "retryable":false,"exit":rc,"seconds":start.elapsed().as_secs_f64(),
                "run_dir":root,
                "salient":format!("{step}: `{}` exited {rc}: {}  (full: {})",
                    cmd.join(" "),last_words(&out,240),log.display()),
            }));
        }
    }
    Ok(
        json!({"arch":"arm64-fex","ok":true,"exit":0,"seconds":start.elapsed().as_secs_f64(),"run_dir":root}),
    )
}
/// What fex_ladder's one-CPU boot grades: an x86 guest, an x64 guest and one with threads.
const ONE_CPU_GUESTS: &str = "hello32,hello64,thread32";
/// The boot half of `ladder:arm64-fex`: the ordinary `smoke --arch arm64 --ladder` pointed at
/// the media fex_media mastered. It never skips: the plain gate's arm64 ladder reports "skip"
/// on media without guests, which is how an arm64 FEX x64 regression (536a9761765) landed green
/// in batch 179.
///
/// It boots twice, on the lane's CPU count and then on one: the CPU layers configure themselves
/// by processor count (TSO emulation is off on one), and from 2026-12-04 to 2026-12-21 every
/// guest died at start on one processor while this lane, at two, stayed green. The second boot
/// grades one x86 guest, one x64 guest and one with threads, then stops: it asks whether guests
/// run at all on one processor.
pub fn fex_ladder(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let mut smoke_args = a.clone();
    smoke_args["arch"] = json!("arm64");
    let mut smoke_env = env(a);
    smoke_env["VIBEOS_ARM64_MEDIA_DIR"] = json!(FEX_MEDIA_DIR);
    smoke_args["env"] = smoke_env;
    let mut r = smoke(repo, &smoke_args, host)?;
    if r["ok"] == true {
        let first = r["seconds"].as_f64().unwrap_or(0.0);
        let mut extra = text_lines(&a["extra"]);
        match extra.iter().position(|f| f == "--smp") {
            Some(at) if at + 1 < extra.len() => extra[at + 1] = "1".into(),
            _ => extra.extend(["--smp".to_string(), "1".to_string()]),
        }
        smoke_args["extra"] = json!(extra);
        smoke_args["root"] = json!(PathBuf::from(s(a, "root", "")).join("smp1"));
        smoke_args["env"]["VIBEOS_LADDER_ONLY"] = json!(ONE_CPU_GUESTS);
        let mut one = smoke(repo, &smoke_args, host)?;
        one["seconds"] = json!(first + one["seconds"].as_f64().unwrap_or(0.0));
        if one["ok"] != true {
            one["salient"] = json!(format!("on one CPU: {}", s(&one, "salient", "")));
        }
        r = one;
    }
    r["arch"] = json!("arm64-fex");
    Ok(r)
}
/// Where the gate masters a payload lane's media (gate_run::PAYLOAD_LANES), repo-relative.
/// Inside build-amd64 because the payload compiler infers the media arch from the list's path
/// (payload_build::media_manifest); plain build-amd64/livecd.iso stays what smoke:amd64 boots
/// while these stages run beside it.
pub fn payload_media_dir(payload: &str) -> String {
    format!("build-amd64/media-{payload}")
}
/// `build-amd64/build.ninja`'s livecd mastering command, rewritten to write the stripped list
/// and the ISO into payload_media_dir. Every rewrite must land: a command that still names the
/// stock outputs would overwrite the media smoke:amd64 is booting.
pub fn payload_master_command(ninja: &str, payload: &str) -> Result<String> {
    let mut lines = ninja.lines();
    lines
        .find(|l| l.starts_with("build boot/CMakeFiles/livecd ") || l.starts_with("build boot/CMakeFiles/livecd:"))
        .ok_or("build.ninja has no `build boot/CMakeFiles/livecd` edge")?;
    let command = lines
        .take_while(|l| l.starts_with("  "))
        .find_map(|l| l.trim_start().strip_prefix("COMMAND = "))
        .ok_or("build.ninja's livecd edge has no COMMAND")?;
    let dir = payload_media_dir(payload);
    let mut out = command.to_owned();
    for (from, to) in [
        ("/build-amd64/boot/livecd.stripped.lst".to_owned(), format!("/{dir}/livecd.stripped.lst")),
        ("/build-amd64/livecd.iso".to_owned(), format!("/{dir}/livecd.iso")),
    ] {
        if !out.contains(&from) {
            return Err(Error::new(format!("the livecd command never names {from}; its shape changed, so the {payload} remaster cannot redirect it")));
        }
        out = out.replace(&from, &to);
    }
    if !out.contains("strip-cd-media") || !out.contains("mkisofs") {
        return Err(Error::new("the livecd command no longer runs strip-cd-media + mkisofs"));
    }
    Ok(out)
}
/// The media half of a payload lane (`appstorm32:amd64`, `wow64-wine:amd64`). A payload
/// autostarts from the Startup folder, so it cannot share smoke:amd64's media, and a second
/// amd64 build of identical binaries would double the gate. Like fex_media this masters the
/// gate's own build a second time: the payload's binaries (the payload compiler's own
/// ensure_built, so every payload builds the way `build` builds it), then build-amd64's own
/// livecd command with VIBEOS_PAYLOAD=<payload>, redirected into payload_media_dir.
pub fn payload_media(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let lane = s(a, "lane", "").to_owned();
    let payload = s(a, "payload", "").to_owned();
    let start = Instant::now();
    let fail = |class: &str, step: &str, rc: i64, why: String| {
        json!({"arch":lane,"verdict":"FAIL","classification":class,"ok":false,
               "retryable":false,"exit":rc,"seconds":start.elapsed().as_secs_f64(),
               "run_dir":root,"salient":format!("{step}: {why}")})
    };
    if payload.is_empty() {
        return Ok(fail("PAYLOAD_MEDIA_FAIL", "payload-media", 1, "no payload named".into()));
    }
    if let Some((arch, dir)) = payload_test_tree(&payload) {
        // Its binaries come from a test tree. `build` makes the i386 one in a building gate, but
        // not under --no-build, and a later `--test-tree --winetests user32` narrows it: the
        // lane then failed on a stale tree (20261221-173857-2O6OD5). A no-op when current.
        let suites = match payload_suites(repo, dir) {
            Ok(s) => s,
            Err(e) => return Ok(fail("PAYLOAD_BUILD_FAIL", "the payload's suite list", 1, e.to_string())),
        };
        let tests = test_tree_command(repo, arch, &suites);
        let cp = execute(host, repo, &root, json!(tests), env(a), Value::Null)?;
        let rc = cp["returncode"].as_i64().unwrap_or(1);
        if rc != 0 {
            let why = format!("`{}` exited {rc}: {}", tests[1..].join(" "), last_words(&console(&cp), 240));
            return Ok(fail("PAYLOAD_BUILD_FAIL", "test tree", rc, why));
        }
    }
    if let Err(e) = vibeos_build::ops::api(
        repo,
        &json!({"op":"payload_build_ensure_built","kwargs":{"names":[payload],"arch":"amd64"}}),
    ) {
        return Ok(fail("PAYLOAD_BUILD_FAIL", "payload-build", 1, e.to_string()));
    }
    let master = match fs::read_to_string(repo.join("build-amd64/build.ninja"))
        .map_err(Error::from)
        .and_then(|n| payload_master_command(&n, &payload))
    {
        Ok(c) => c,
        Err(e) => return Ok(fail("PAYLOAD_MEDIA_FAIL", "payload-media", 1, e.to_string())),
    };
    let dir = repo.join(payload_media_dir(&payload));
    fs::create_dir_all(&dir)?;
    let iso = dir.join("livecd.iso");
    let _ = fs::remove_file(&iso);
    let _ = fs::remove_file(dir.join("payload-selection.json"));
    let mut ambient = env(a);
    ambient["VIBEOS_PAYLOAD"] = json!(payload);
    let cmd: Vec<String> = vec![
        "bash".into(),
        repo.join("tools/canon-run.sh").to_string_lossy().into_owned(),
        "bash".into(),
        "-c".into(),
        master,
    ];
    let cp = execute(host, repo, &root, json!(cmd), ambient, Value::Null)?;
    let rc = cp["returncode"].as_i64().unwrap_or(1);
    let out = console(&cp);
    let log = root.join("payload-media.log");
    fs::write(&log, &out)?;
    if rc != 0 {
        return Ok(fail("PAYLOAD_MEDIA_FAIL", "payload-media", rc, format!("exited {rc}: {}  (full: {})", last_words(&out, 240), log.display())));
    }
    if !iso.is_file() {
        return Ok(fail("PAYLOAD_MEDIA_FAIL", "payload-media", 0, format!("the remaster exited 0 but wrote no {}", iso.display())));
    }
    // The payload stamp smoke's payload-check reads beside supplied media (payload_stamp).
    fs::write(
        dir.join("payload-selection.json"),
        serde_json::to_vec(&json!({"payloads":[payload]}))?,
    )?;
    Ok(json!({"arch":lane,"ok":true,"exit":0,"seconds":start.elapsed().as_secs_f64(),"run_dir":root}))
}
/// The boot half of a payload lane: `smoke --arch amd64 --payload <payload> --payload-only` on the media
/// payload_media mastered, graded by the payload's own ratchet-amd64.txt (payload.rs).
pub fn payload_lane(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let lane = s(a, "lane", "").to_owned();
    let payload = s(a, "payload", "").to_owned();
    let mut smoke_args = a.clone();
    smoke_args["arch"] = json!("amd64");
    let mut extra = text_lines(&a["extra"]);
    // One boot: the payload's own, held to every check the smoke boot makes (payload_boot.rs).
    extra.extend(["--payload".into(), payload.clone(), "--payload-only".into()]);
    smoke_args["extra"] = json!(extra);
    let mut smoke_env = env(a);
    smoke_env["VIBEOS_BOOT_MEDIA"] = json!(repo.join(payload_media_dir(&payload)).join("livecd.iso"));
    // A writable root remasters build-amd64/livecd.iso; it cannot boot supplied media.
    if let Some(m) = smoke_env.as_object_mut() {
        m.remove("VIBEOS_WRITABLE_ROOT");
    }
    smoke_args["env"] = smoke_env;
    let mut r = smoke(repo, &smoke_args, host)?;
    r["arch"] = json!(lane);
    if r["ok"] == true {
        // The schedule's record (gate_run::payload_due).
        let ledger = repo.join(gate_run::payload_ledger(&lane));
        if let Some(dir) = ledger.parent() {
            fs::create_dir_all(dir)?;
        }
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        fs::write(&ledger, serde_json::to_vec(&json!({"at":at,"run":s(a, "root", "")}))?)?;
    }
    Ok(r)
}
/// CPUs the gate's conformance lanes boot with (the smoke lanes' `--smp 2`, gate_run.rs submit).
pub const CONFORMANCE_SMP: &str = "2";
pub fn conformance(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let arch = s(a, "arch", "");
    let start = Instant::now();
    // The gate runs conformance at --smp 2 on every arch, like every smoke lane: at one CPU an
    // arm64 0x19 under the kmtest sweep was invisible to every gate stage (batch 214), and an
    // smp>1 run ratchets against kmtest-smp2.txt, not kmtest.txt.
    let baseline = repo.join(format!(
        "tools/conformance-baseline/{arch}/kmtest-smp{CONFORMANCE_SMP}.txt"
    ));
    if !baseline.is_file() {
        return Ok(
            json!({"arch":format!("conf:{arch}"),"verdict":"FAIL","classification":"CONFORMANCE_NO_BASELINE","ok":false,"retryable":false,"seconds":0.,"run_dir":root,"salient":format!("no baseline at {}",baseline.display())}),
        );
    }
    let cp = execute(
        host,
        repo,
        &root,
        json!([
            repo.join("vibeos-cli"),
            "conformance",
            "--arch",
            arch,
            "--gate",
            "--no-build",
            "--smp",
            CONFORMANCE_SMP
        ]),
        env(a),
        Value::Null,
    )?;
    let output = format!("{}{}", s(&cp, "stdout", ""), s(&cp, "stderr", ""));
    fs::write(root.join("conformance.log"), &output)?;
    let ok = cp["returncode"] == 0;
    let mut salient = output
        .lines()
        .filter(|s| s.contains("NEW failing assertion"))
        .map(str::trim)
        .take(6)
        .collect::<Vec<_>>();
    if !ok && salient.is_empty() {
        salient = output
            .lines()
            .filter(|s| s.contains("->") && s.contains(':'))
            .map(str::trim)
            .take(6)
            .collect()
    }
    let (detail_dir, signature) = if ok {
        (Value::Null, String::new())
    } else {
        conformance_signature(&output)
    };
    Ok(
        json!({"arch":format!("conf:{arch}"),"verdict":if ok{"PASS"}else{"RATCHET"},"classification":if ok{""}else{"CONFORMANCE_RED"},"ok":ok,"retryable":!ok,"seconds":start.elapsed().as_secs_f64(),"run_dir":root,"detail_dir":detail_dir,"signature":signature,"salient":if salient.is_empty(){if ok{String::new()}else{format!("conformance exited {}",cp["returncode"])}}else{salient.join("; ")}}),
    )
}
/// A red conformance round's run dir (its `summary:` line) and its signature: the ratchet
/// signatures conformance_run recorded in that summary.json (cli_report::
/// conformance_signatures), then each co-booted probe that went red. Two CONFORMANCE_REDs
/// with different causes (an MmMdl wedge, the tebswitch32 probe hang) must not read alike.
fn conformance_signature(output: &str) -> (Value, String) {
    let summary = output
        .lines()
        .find_map(|l| l.trim().strip_prefix("summary: "))
        .map(|p| PathBuf::from(p.trim()));
    let mut sigs: Vec<String> = summary
        .as_ref()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .map(|v| {
            v["sigs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    sigs.extend(
        output
            .lines()
            .filter_map(|l| l.trim().strip_prefix("CO-BOOTED PROBE RED: "))
            .map(|p| format!("probe {}", p.trim())),
    );
    let dir = summary
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .map_or(Value::Null, |d| json!(d));
    (dir, sigs.join("; "))
}
/// The net suite's failing tests, by name: a missing echo-back, a TDI self-test and a
/// winsock round trip are three different receive-path symptoms, all NET_FLAKE.
fn net_signature(output: &str) -> String {
    let rows: Vec<(&str, bool)> = output
        .lines()
        .filter_map(|l| {
            let (rest, error) = match l.strip_prefix("FAILED ") {
                Some(r) => (r, false),
                None => (l.strip_prefix("ERROR ")?, true),
            };
            let name = rest.split(" - ").next().unwrap_or(rest);
            let name = name.rsplit("::").next().unwrap_or(name).trim();
            Some((name, error && rest.contains("Timeout (>")))
        })
        .collect();
    // Every test erroring on the fixture timeout is one event: the VM never came up for the
    // suite (a host-side launch problem), not N network failures.
    if !rows.is_empty() && rows.iter().all(|(_, t)| *t) {
        return format!("fixture timeout ({} tests)", rows.len());
    }
    let mut names: Vec<&str> = rows.iter().map(|(n, _)| *n).collect();
    names.sort_unstable();
    names.dedup();
    names.join(", ")
}
pub fn stortest(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let arch = s(a, "arch", "");
    let vm_arch = if arch == "amd64" {
        "amd64-uefi"
    } else {
        arch
    };
    let start = Instant::now();
    let result = root.join("stortest.json");
    let mut env = env(a);
    env["VIBEOS_QEMU_STORTEST"] = json!("1");
    env["VIBEOS_STORTEST_RESULT"] = json!(result);
    env["VIBEOS_ARTIFACT_DIR"] = json!(root);
    let cp = execute(
        host,
        repo,
        &root,
        json!([
            s(a, "python", "python3"),
            "-m",
            "pytest",
            repo.join("tests/qemu/test_stortest.py"),
            "--arch",
            vm_arch,
            "--skip-clean-build",
            // This lane already owns a supervised 900s process-tree deadline.
            // Pytest's global 300s also counts bounded fixture launch retries,
            // so it can interrupt a healthy boot after port-lock contention.
            "--timeout=0",
            "-q",
            "-p",
            "no:cacheprovider"
        ]),
        env,
        json!(900),
    )?;
    let out = format!("{}{}", s(&cp, "stdout", ""), s(&cp, "stderr", ""));
    let rc = if cp["timed_out"] == true {
        -1
    } else {
        cp["returncode"].as_i64().unwrap_or(1)
    };
    let log = root.join("stortest.log");
    fs::write(&log, &out)?;
    let verdict = fs::read(&result)
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
    let (cls, sal) = if let Some(v) = &verdict {
        (
            s(v, "classification", "").to_string(),
            text_lines(&v["salient"])
                .into_iter()
                .take(4)
                .collect::<Vec<_>>()
                .join("; "),
        )
    } else if rc == 0 {
        (
            "STORTEST_NO_VERDICT".into(),
            "pytest passed but recorded no verdict".into(),
        )
    } else if out.contains("Boot failed") {
        let v = host.call("gate_triage", json!({"text":out}))?;
        (
            s(&v, "classification", "STORTEST_BOOT_FAIL").into(),
            if text_lines(&v["salient"]).is_empty() {
                last_words(&out, 240)
            } else {
                text_lines(&v["salient"])
                    .into_iter()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join("; ")
            },
        )
    } else {
        (
            "STORTEST_ERROR".into(),
            out.lines()
                .filter_map(|l| l.strip_prefix("E "))
                .map(str::trim)
                .find(|s| !s.is_empty())
                .map(|s| s.chars().take(300).collect())
                .unwrap_or_else(|| last_words(&out, 240)),
        )
    };
    let ok = rc == 0 && verdict.is_some() && cls.is_empty();
    Ok(
        json!({"arch":format!("stor:{arch}"),"verdict":if ok{"PASS"}else{"FAIL"},"classification":if ok{""}else{&cls},"ok":ok,"retryable":!ok&&verdict.is_none(),"exit":rc,"seconds":start.elapsed().as_secs_f64(),"run_dir":root,"salient":if ok{String::new()}else{format!("{sal}  (log: {})",log.display())}}),
    )
}
/// FreeLdr from a FAT12, a FAT16 and a FAT32 disk, each in a small TCG guest of the test's own,
/// so without a boot slot. Not retried: a disk that boots takes about 2 of its 60 seconds.
pub fn loader_fat(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let mut env = env(a);
    env["VIBEOS_QEMU_LOADER_FAT"] = json!("1");
    env["VIBEOS_ARTIFACT_DIR"] = json!(root);
    let start = Instant::now();
    let cp = execute(
        host,
        repo,
        &root,
        json!([
            s(a, "python", "python3"),
            "-m",
            "pytest",
            repo.join("tests/qemu/test_loader_fat.py"),
            "--arch",
            "amd64-bios",
            "--skip-clean-build",
            "--timeout=0",
            "-q",
            "-p",
            "no:cacheprovider"
        ]),
        env,
        json!(400),
    )?;
    let out = console(&cp);
    let log = root.join("pytest.out");
    fs::write(&log, &out)?;
    let ok = cp["timed_out"] != true && cp["returncode"] == 0;
    let failures: Vec<_> = out
        .lines()
        .filter_map(|l| l.strip_prefix("E "))
        .map(str::trim)
        .filter(|l| l.starts_with("AssertionError: "))
        .collect();
    let salient = if failures.is_empty() {
        last_words(&out, 240)
    } else {
        failures.join("; ")
    };
    Ok(
        json!({"arch":LOADER_FAT_LANE,"verdict":if ok{"PASS"}else{"FAIL"},"classification":if ok{""}else{"LOADER_FAT_FAIL"},"ok":ok,"retryable":false,"exit":cp["returncode"].as_i64().unwrap_or(1),"seconds":start.elapsed().as_secs_f64(),"run_dir":root,"salient":if ok{String::new()}else{format!("{salient}  (screens: {}, log: {})",root.display(),log.display())}}),
    )
}
pub fn net(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let test = repo.join("tests/qemu/test_net.py");
    if !test.exists() {
        return Ok(
            json!({"arch":"net","verdict":"FAIL","classification":"NET_UNAVAILABLE","ok":false,"retryable":false,"seconds":0.,"run_dir":root,"salient":"tests/qemu/test_net.py is missing"}),
        );
    }
    let mut env = env(a);
    env["VIBEOS_ARTIFACT_DIR"] = json!(root);
    // The wait for the VM's places is not the tests' time.
    let (limits, wait) = crate::vm::slot_wait(|name| env[name].as_str().map(str::to_owned));
    for (name, value) in limits {
        env[name] = json!(value);
    }
    let outer = 1200 + wait;
    let start = Instant::now();
    let cp = execute(
        host,
        repo,
        &root,
        json!([
            s(a, "python", "python3"),
            "-m",
            "pytest",
            test,
            "--arch",
            "amd64-uefi-net",
            "--timeout",
            "600",
            "-q",
            "-p",
            "no:cacheprovider",
            "--skip-clean-build"
        ]),
        env,
        json!(outer),
    )?;
    let no_slot = crate::vm::no_slot(&root).filter(|_| cp["returncode"] != 0);
    if cp["timed_out"] == true && no_slot.is_none() {
        return Ok(
            json!({"arch":"net","verdict":"FAIL","classification":"NET_HANG","ok":false,"retryable":false,"seconds":start.elapsed().as_secs_f64(),"run_dir":root,"salient":format!("tests/qemu/test_net.py hung > {outer}s")}),
        );
    }
    let output = format!("{}\n{}", s(&cp, "stdout", ""), s(&cp, "stderr", ""));
    fs::write(root.join("pytest.out"), &output)?;
    let ok = cp["returncode"] == 0;
    let summary = s(&cp, "stdout", "")
        .lines()
        .rev()
        .find(|s| s.contains(" passed") || s.contains(" failed") || s.contains(" error"))
        .or_else(|| s(&cp, "stdout", "").trim().lines().last())
        .unwrap_or("");
    let guestfwd = crate::vm::guestfwd_notes(&root);
    Ok(
        json!({"arch":"net","guestfwd":guestfwd,"verdict":if ok{"OK"}else{"FAIL"},"classification":if ok{""}else if no_slot.is_some(){"HOST_STARVED"}else{"NET_FLAKE"},"signature":if ok{String::new()}else{let n=net_signature(&output);if n.is_empty(){String::new()}else{format!("NET_FLAKE {n}")}},"ok":ok,"retryable":!ok,"seconds":start.elapsed().as_secs_f64(),"run_dir":root,"salient":if ok{""}else if let Some(why)=&no_slot{why}else{summary.trim_matches(['=',' '])}}),
    )
}
pub fn build(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let arch = s(a, "arch", "");
    let args = &a["args"];
    let mut cmd = vec![
        repo.join("vibeos-cli").to_string_lossy().into_owned(),
        "build".into(),
        "--arch".into(),
        arch.into(),
    ];
    let restage = a["restage"] == true;
    if args["no_lint"] != true {
        cmd.push("--no-check".into())
    }
    if args["clean"] == true && !restage {
        cmd.push("--clean".into())
    }
    if let Some(store) = args["artifact_store"].as_str().filter(|s| !s.is_empty()) {
        cmd.extend(["--artifact-store".into(), store.into()]);
        if args["artifact_store_verify"] == true && !restage {
            cmd.push("--artifact-store-verify".into())
        }
    }
    if a["defer_wow64"] == true {
        cmd.push("--no-wow64-stage".into())
    }
    // A gate grades the default build plus exactly what it asks for, never a sticky
    // opt-in (--apitests, or --kmtests under --no-conformance) an earlier build left ON.
    cmd.push("--reconcile-sticky".into());
    if args["keep_going"] == true {
        cmd.push("--keep-going".into())
    }
    let mut env = Value::Null;
    if crate::gate_run::boot_arches(&[arch.to_owned()]).is_empty() {
        // No kernel of this arch boots, so nothing runs the kmtests, and a payload named in
        // the caller's environment is for the arches that do.
        env = self::env(a);
        env["VIBEOS_PAYLOAD"] = json!("");
    } else if args["no_conformance"] != true {
        cmd.push("--kmtests".into());
        env = self::env(a);
        // kmtest plus the arch's co-booted probes (tebswitch32 on amd64), graded by
        // the conformance stage from the same boot: no extra boot for the guard.
        env["VIBEOS_PAYLOAD"] = json!(crate::conformance_run::conformance_payloads(arch));
    }
    let label = if restage {
        format!("build:{arch}:restage")
    } else {
        format!("build:{arch}")
    };
    let start = Instant::now();
    let cp=host.call("command",json!({"argv":cmd,"cwd":repo,"stage":label,"env":env}))?;
    if arch == "i386" && cp["returncode"] == 0 {
        // The WoW64 oracle suites in the i386 TEST TREE (build-i386-tests), so build-i386 never
        // carries a sticky winetest option. amd64's syswow64 stages user32's from there
        // (wow64cpu/CMakeLists.txt), smoke:amd64's ladder grades it against
        // tools/conformance-baseline/amd64/wow64-winetest.txt, and wow64-wine:amd64 runs every
        // suite in wow64winetest/suites.txt whole. 23 targets, not the corpus: ~5 min cold,
        // a no-op warm.
        let suites = wow64_suites(repo)?;
        let tests = test_tree_command(repo, "i386", &suites);
        let tp = host.call(
            "command",
            json!({"argv":tests,"cwd":repo,"stage":"build:i386:tests","env":self::env(a)}),
        )?;
        if tp["returncode"] != 0 {
            return Ok(
                json!({"arch":arch,"ok":false,"exit":tp["returncode"],"seconds":start.elapsed().as_secs_f64(),"classification":classification(s(&tp,"stdout","")),"door":run_door(s(&tp,"stdout","")),"salient":format!("build --arch i386 --test-tree --winetests {suites} failed: {}",last_words(s(&tp,"stdout",""),240))}),
            );
        }
    }
    Ok(
        json!({"arch":arch,"ok":cp["returncode"]==0,"exit":cp["returncode"],"seconds":start.elapsed().as_secs_f64(),"classification":classification(s(&cp,"stdout","")),"door":run_door(s(&cp,"stdout",""))}),
    )
}
pub fn check(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let kind = s(a, "kind", "");
    let arch = s(a, "arch", "");
    let mut cmd = vec![repo.join("vibeos-cli").to_string_lossy().into_owned()];
    match kind {
        "lint" => {
            cmd.extend(["check".into(), "--strict".into(), "--scope".into()]);
            if arch.starts_with("source") || arch == crate::gate_run::OWNERS_LANE {
                cmd.push(arch.into())
            } else {
                cmd.extend(["arch".into(), "--arch".into(), arch.into()]);
            }
        }
        "tooling" => cmd.push("check-tooling".into()),
        // host and the i686 port (i386 user mode under WoW64): one gate check, both ABIs.
        "difftest" => cmd.extend(["difftest".into(), "--arch".into(), "all".into()]),
        _ => return Err("unknown gate check kind".into()),
    }
    let mut env = env(a);
    env["VIBEOS_ARTIFACT_ROOT"] = json!(root);
    let unbuilt = text_lines(&a["extra"]["unbuilt"]);
    if kind == "lint" && !unbuilt.is_empty() {
        env["VIBEOS_GATE_UNBUILT"] = json!(unbuilt.join(","));
    }
    if kind == "lint" && arch.starts_with("source") {
        // The gate's run is the one that compares the lint facts store with fresh results, in
        // every part of the source rules: only 3 of the 51 one-file rules are in the early one.
        env["VIBEOS_LINT_FACTS_VERIFY"] = json!("daily");
    }
    if kind == "lint" && !arch.starts_with("source") && arch != crate::gate_run::OWNERS_LANE {
        // The gate proves the owners once, after all builds (gate_run::OWNERS_LANE).
        env["VIBEOS_REF_OWNERS"] = json!("gate");
    }
    let start = Instant::now();
    let cp = execute(host, repo, &root, json!(cmd), env, Value::Null)?;
    let console = console(&cp);
    let log = root.join(if kind == "tooling" {
        "check-tooling-console.log"
    } else if kind == "difftest" {
        "difftest-console.log"
    } else {
        "lint-console.log"
    });
    fs::write(&log, &console)?;
    let mut sal = s(&cp, "stdout", "")
        .lines()
        .find(|l| {
            if kind == "difftest" {
                l.trim().starts_with('>') || l.contains('✗')
            } else {
                l.contains('✗') || l.contains("FAIL")
            }
        })
        .map(|l| l.trim().trim_start_matches(['>', ' ']).to_owned())
        .unwrap_or_default();
    let mut cls = classification(s(&cp, "stdout", ""));
    let mut inventory = true;
    if kind == "lint" {
        let summary = summary(&root);
        cls = s(&summary, "classification", "").into();
        let error = host.call("gate_scanner_error", cp.clone())? == true;
        if error {
            cls = "SCANNER_ERROR".into()
        }
        if matches!(arch, "source-early" | "source-deferred") {
            let expected = host.call("gate_source_inventory", json!({"arch":arch}))?;
            inventory = summary["checked_source_checks"] == expected;
            if !inventory {
                sal = "missing or incorrect source-partition coverage inventory".into();
                cls = "SCANNER_ERROR".into();
            }
        }
    }
    if sal.is_empty() && cp["returncode"] != 0 {
        sal = format!(
            "exit {}: {}  (full: {})",
            cp["returncode"],
            last_words(&console, 240),
            log.display()
        )
    }
    Ok(
        json!({"arch":arch,"ok":cp["returncode"]==0&&inventory&&cls!="SCANNER_ERROR","seconds":start.elapsed().as_secs_f64(),"salient":sal,"exit":cp["returncode"],"classification":cls,"door":summary(&root)["door"]}),
    )
}
pub fn cohab(_repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let root = PathBuf::from(s(a, "root", ""));
    fs::create_dir_all(&root)?;
    let start = Instant::now();
    let cp = host.call("gate_binary_cohab", json!({"arch":a["arch"]}))?;
    let console = console(&cp);
    let log = root.join("cohab-console.log");
    fs::write(&log, &console)?;
    let mut sal = s(&cp, "stdout", "")
        .lines()
        .find(|s| s.contains(".rs:"))
        .map(|s| s.trim().to_owned())
        .unwrap_or_default();
    if sal.is_empty() && cp["returncode"] != 0 {
        sal = format!(
            "exit {}: {}  (full: {})",
            cp["returncode"],
            last_words(&console, 240),
            log.display()
        )
    }
    Ok(
        json!({"arch":a["arch"],"ok":cp["returncode"]==0,"seconds":start.elapsed().as_secs_f64(),"salient":sal,"exit":cp["returncode"]}),
    )
}
pub fn kmtest(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let dir = repo.join("tools/payloads/kmtest");
    let script = dir.join("build.sh");
    if !script.is_file() {
        return Ok(json!([false, format!("no {}", script.display())]));
    }
    let newest = [dir.join("sweep.c"), script.clone()]
        .into_iter()
        .filter_map(|p| fs::metadata(p).ok()?.modified().ok())
        .max()
        .unwrap_or(UNIX_EPOCH);
    let mut missing = vec![];
    for arch in text_lines(&a["arches"]) {
        let exe = dir.join(format!("kmtest-sweep-{arch}.exe"));
        if fs::metadata(exe)
            .and_then(|m| m.modified())
            .map_or(true, |t| t < newest)
        {
            missing.push(arch)
        }
    }
    if missing.is_empty() {
        return Ok(json!([true, ""]));
    }
    let tc = repo.join(".build-tools/llvm-mingw");
    let sibling = fs::read_dir(repo.parent().unwrap_or(repo))
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .any(|e| e.file_name().to_string_lossy().starts_with("llvm-mingw-"));
    if !tc.exists() && !sibling {
        return Ok(json!([
            false,
            format!(
                "missing {} (pinned clang), needed to build {}",
                tc.display(),
                missing.join(", ")
            )
        ]));
    }
    for arch in missing {
        let cp = execute(
            host,
            repo,
            repo,
            json!(["bash", script, arch]),
            Value::Null,
            Value::Null,
        )?;
        if cp["returncode"] != 0 {
            let output = if s(&cp, "stderr", "").is_empty() {
                s(&cp, "stdout", "")
            } else {
                s(&cp, "stderr", "")
            };
            return Ok(json!([
                false,
                format!("build.sh {arch} failed: {}", last_words(output, 10000))
            ]));
        }
    }
    Ok(json!([true, ""]))
}
pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    let a = &r["kwargs"];
    Ok(match r["op"].as_str().unwrap_or("") {
        "gate_child_smoke" => smoke(repo, a, host)?,
        "gate_child_fex_media" => fex_media(repo, a, host)?,
        "gate_child_fex_ladder" => fex_ladder(repo, a, host)?,
        "gate_child_payload_media" => payload_media(repo, a, host)?,
        "gate_child_payload_lane" => payload_lane(repo, a, host)?,
        "gate_child_conformance" => conformance(repo, a, host)?,
        "gate_child_stortest" => stortest(repo, a, host)?,
        "gate_child_net" => net(repo, a, host)?,
        "gate_child_loader_fat" => loader_fat(repo, a, host)?,
        "gate_child_build" => build(repo, a, host)?,
        "gate_child_check" => check(repo, a, host)?,
        "gate_child_cohab" => cohab(repo, a, host)?,
        "gate_child_kmtest" => kmtest(repo, a, host)?,
        "gate_child_summary" => summary(Path::new(s(a, "root", ""))),
        "gate_child_salient" => json!(salient(&a["summary"])),
        "gate_child_last_words" => json!(last_words(
            s(a, "console", ""),
            a["limit"].as_u64().unwrap_or(240) as usize
        )),
        "gate_child_classification" => json!(classification(s(a, "stdout", ""))),
        op => return Err(Error::new(format!("unknown gate child operation {op}"))),
    })
}
#[cfg(test)]
mod no_summary_tests {
    use super::*;
    struct Fake(&'static str);
    impl Host for Fake {
        fn call(&mut self, _op: &str, _a: Value) -> Result<Value> {
            Ok(json!({"returncode":1,"stdout":"","stderr":self.0}))
        }
    }
    fn run(serial: Option<&str>, stderr: &'static str) -> Value {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("smoke-arm64-a1");
        if let Some(s) = serial {
            let boot = root.join("20261129-055218-PMLdGC-smoke-arm64/boot0");
            fs::create_dir_all(&boot).unwrap();
            fs::write(boot.join("serial.log"), s).unwrap();
        }
        let a = json!({"root": root, "arch": "arm64", "extra": [], "env": {}});
        smoke(Path::new("/repo"), &a, &mut Fake(stderr)).unwrap()
    }
    #[test]
    fn a_fatal_serial_behind_a_missing_summary_is_red_and_never_retried() {
        let r = run(
            Some("[GUEST64] [FAULT32] rung3 ODS text\n*** BUGCHECK: 0x00000019 (0x0000000000000008, 0x0000000000000000, 0x00000000000000d5, 0xfffff8004243b000)\n"),
            "NativeError: QEMU exited with code -15 (lifetime exceeded)",
        );
        assert_eq!(r["classification"], "BUGCHECK");
        assert_eq!(r["retryable"], false);
    }
    #[test]
    fn a_lifetime_stop_without_a_fatal_stop_is_named_and_retryable() {
        let r = run(
            Some("[WINLOGON] still going\n"),
            "NativeError: QEMU exited with code -15 (lifetime exceeded)",
        );
        assert_eq!(r["classification"], "LIFETIME_EXCEEDED");
        assert_eq!(r["retryable"], true);
    }
    #[test]
    fn a_red_lane_names_its_like_repro_and_a_green_one_does_not() {
        let lane = |verdict: &str| {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("smoke-amd64-bios-a1");
            let run = root.join("20261204-095240-Qf9ow4-smoke-amd64-bios");
            fs::create_dir_all(&run).unwrap();
            fs::write(
                run.join("summary.json"),
                json!({"command":"smoke","verdict":verdict,"classification":"BUGCHECK","stages":[]})
                    .to_string(),
            )
            .unwrap();
            let a = json!({"root": root, "arch": "amd64-bios", "extra": [], "env": {}});
            let r = smoke(Path::new("/repo"), &a, &mut Fake("")).unwrap();
            (r["salient"].as_str().unwrap().to_owned(), root)
        };
        let (red, root) = lane("FAIL");
        let want = format!("smoke --arch amd64-bios --like {} --repeat 3", root.display());
        assert!(red.contains(&want), "{red}");
        assert!(!lane("OK").0.contains("--like"));
    }
    #[test]
    fn otherwise_it_stays_smoke_no_summary() {
        let r = run(None, "Traceback: something else");
        assert_eq!(r["classification"], "SMOKE_NO_SUMMARY");
    }
}
#[cfg(test)]
mod fex_ladder_tests {
    use super::*;
    /// Records every `gate_command`; a command whose argv mentions `fail_on` exits 1.
    struct Fake {
        calls: Vec<Value>,
        fail_on: &'static str,
    }
    impl Host for Fake {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            assert_eq!(op, "gate_command");
            let fail = !self.fail_on.is_empty() && a["argv"].to_string().contains(self.fail_on);
            self.calls.push(a);
            Ok(json!({"returncode": if fail {1} else {0}, "stdout": "out", "stderr": ""}))
        }
    }
    fn args(dir: &Path) -> Value {
        json!({"root": dir.join("run"), "extra": ["--ladder"], "env": {"PATH": "/bin"}})
    }
    #[test]
    fn media_provisions_fex_and_the_missing_cpu_layer_then_masters_its_own_dir() {
        let dir = tempfile::tempdir().unwrap();
        let mut host = Fake {
            calls: vec![],
            fail_on: "",
        };
        let r = fex_media(dir.path(), &args(dir.path()), &mut host).unwrap();
        let argv: Vec<String> = host.calls.iter().map(|c| c["argv"].to_string()).collect();
        assert!(argv[0].contains("tools/fex/build-fex.sh"), "{argv:?}");
        assert!(argv[1].contains("build-hello-compute.sh"), "{argv:?}");
        assert!(
            argv[2].contains("mkramdisk.sh")
                && argv[2].contains("--fex-out-dir")
                && argv[2].contains(FEX_MEDIA_DIR),
            "{argv:?}"
        );
        assert!(host
            .calls
            .iter()
            .all(|c| c["env"].get("VIBEOS_ARM64_MEDIA_DIR").is_none()));
        assert_eq!(r["ok"], true);
    }
    #[test]
    fn media_leaves_an_existing_cpu_layer_to_refresh_cpu() {
        let dir = tempfile::tempdir().unwrap();
        let dll = dir.path().join(vibeos_build::cli_build_helpers::CPU_DLL);
        fs::create_dir_all(dll.parent().unwrap()).unwrap();
        fs::write(&dll, "").unwrap();
        let mut host = Fake {
            calls: vec![],
            fail_on: "",
        };
        fex_media(dir.path(), &args(dir.path()), &mut host).unwrap();
        assert!(!host
            .calls
            .iter()
            .any(|c| c["argv"].to_string().contains("build-hello-compute")));
    }
    #[test]
    fn a_media_step_that_cannot_do_its_job_is_red_and_stops() {
        for (step, class) in [
            ("build-fex.sh", "FEX_BUILD_FAIL"),
            ("mkramdisk.sh", "FEX_MEDIA_FAIL"),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let mut host = Fake {
                calls: vec![],
                fail_on: step,
            };
            let r = fex_media(dir.path(), &args(dir.path()), &mut host).unwrap();
            assert_eq!(r["ok"], false);
            assert_eq!(r["classification"], class);
            assert_eq!(r["retryable"], false);
            assert!(host.calls.last().unwrap()["argv"]
                .to_string()
                .contains(step));
        }
    }
    #[test]
    fn a_payload_remaster_never_writes_the_stock_media() {
        let ninja = "build boot/CMakeFiles/livecd | ${cmake_ninja_workdir}boot/CMakeFiles/livecd: CUSTOM_COMMAND x\n  COMMAND = cd /tmp/vibeos/build-amd64/boot && /tmp/vibeos/tools/build-infra strip-cd-media --lst /tmp/vibeos/build-amd64/boot/livecd.Debug.lst --out /tmp/vibeos/build-amd64/boot/livecd.stripped.lst --cache /tmp/vibeos/build-amd64/boot/stripped && /tmp/vibeos/build-amd64/host-tools/bin/mkisofs -o /tmp/vibeos/build-amd64/livecd.iso -path-list /tmp/vibeos/build-amd64/boot/livecd.stripped.lst && isohybrid /tmp/vibeos/build-amd64/livecd.iso\n  DESC = x\n";
        let c = super::payload_master_command(ninja, "appstorm32").unwrap();
        assert!(!c.contains("/build-amd64/livecd.iso"), "{c}");
        assert!(!c.contains("/boot/livecd.stripped.lst"), "{c}");
        assert_eq!(c.matches("/build-amd64/media-appstorm32/livecd.iso").count(), 2);
        assert_eq!(c.matches("/build-amd64/media-appstorm32/livecd.stripped.lst").count(), 2);
        // The stock list it reads and the shared strip cache stay where they are.
        assert!(c.contains("--lst /tmp/vibeos/build-amd64/boot/livecd.Debug.lst"));
        assert!(c.contains("--cache /tmp/vibeos/build-amd64/boot/stripped"));
        // A command of another shape is refused, not run half-redirected.
        let other = ninja.replace("/tmp/vibeos/build-amd64/livecd.iso", "/tmp/vibeos/build-amd64/boot.iso");
        assert!(super::payload_master_command(&other, "appstorm32").is_err());
        assert!(super::payload_master_command("rule x\n", "appstorm32").is_err());
    }
    /// Keeps the environment of the first command.
    #[derive(Default)]
    struct FirstEnv(Value);
    impl Host for FirstEnv {
        fn call(&mut self, _: &str, a: Value) -> Result<Value> {
            if self.0.is_null() {
                self.0 = a["env"].clone();
            }
            Ok(json!({"returncode":0,"stdout":"","stderr":""}))
        }
    }
    #[test]
    fn every_part_of_the_source_lints_compares_the_facts_store_once_a_day() {
        let dir = tempfile::tempdir().unwrap();
        for (kind, arch, daily) in [
            ("lint", "source-early", true),
            ("lint", "source-deferred", true),
            ("lint", "source", true),
            ("lint", "amd64", false),
            ("tooling", "all", false),
        ] {
            let mut host = FirstEnv::default();
            let a = json!({"root":dir.path().join(arch),"kind":kind,"arch":arch,"extra":{},"env":{}});
            // What it makes of the empty answer does not matter here.
            let _ = check(Path::new("/repo"), &a, &mut host);
            assert!(host.0["VIBEOS_ARTIFACT_ROOT"].is_string(), "no command: {}", host.0);
            let verify = &host.0["VIBEOS_LINT_FACTS_VERIFY"];
            assert_eq!(*verify == "daily", daily, "{kind} {arch}: {verify}");
        }
    }
    #[test]
    fn the_ladder_boots_arm64_on_the_fex_media_only() {
        let dir = tempfile::tempdir().unwrap();
        let mut host = Fake {
            calls: vec![],
            fail_on: "",
        };
        let r = fex_ladder(Path::new("/repo"), &args(dir.path()), &mut host).unwrap();
        let argv = host.calls[0]["argv"].to_string();
        assert!(
            argv.contains("\"smoke\"") && argv.contains("\"arm64\"") && argv.contains("--ladder"),
            "{argv}"
        );
        assert_eq!(
            host.calls[0]["env"]["VIBEOS_ARM64_MEDIA_DIR"],
            FEX_MEDIA_DIR
        );
        assert_eq!(r["arch"], "arm64-fex");
    }
    /// A smoke that records an OK verdict in its artifact root, except on `red` CPUs.
    struct Smokes {
        cpus: Vec<String>,
        red: &'static str,
    }
    impl Host for Smokes {
        fn call(&mut self, _: &str, a: Value) -> Result<Value> {
            let argv = text_lines(&a["argv"]);
            let cpus = argv[argv.iter().position(|f| f == "--smp").unwrap() + 1].clone();
            let run = PathBuf::from(a["env"]["VIBEOS_ARTIFACT_ROOT"].as_str().unwrap()).join("run");
            let red = cpus == self.red;
            fs::create_dir_all(&run)?;
            let verdict = if red { "FAIL" } else { "OK" };
            fs::write(run.join("summary.json"), json!({"verdict":verdict,"command":"smoke"}).to_string())?;
            let only = &a["env"]["VIBEOS_LADDER_ONLY"];
            assert_eq!(only == ONE_CPU_GUESTS, cpus == "1", "{only}");
            self.cpus.push(cpus);
            Ok(json!({"returncode": i32::from(red), "stdout": "", "stderr": ""}))
        }
    }
    /// Records the one smoke it is asked for, which passes.
    struct Once(Value);
    impl Host for Once {
        fn call(&mut self, _: &str, a: Value) -> Result<Value> {
            let run = PathBuf::from(a["env"]["VIBEOS_ARTIFACT_ROOT"].as_str().unwrap()).join("run");
            fs::create_dir_all(&run)?;
            fs::write(
                run.join("summary.json"),
                r#"{"verdict":"OK","command":"smoke"}"#,
            )?;
            self.0 = a;
            Ok(json!({"returncode": 0, "stdout": "", "stderr": ""}))
        }
    }
    #[test]
    fn a_red_loader_fat_lane_names_the_disk_and_keeps_the_screens() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("loader");
        let a = json!({"root": root, "env": {}});
        struct Pytest(Value, Value);
        impl Host for Pytest {
            fn call(&mut self, _: &str, a: Value) -> Result<Value> {
                self.1 = a;
                Ok(self.0.clone())
            }
        }
        let mut host = Pytest(json!({"returncode":0,"stdout":"3 passed"}), Value::Null);
        let r = loader_fat(t.path(), &a, &mut host).unwrap();
        assert_eq!(
            (&r["ok"], &r["arch"]),
            (&json!(true), &json!(LOADER_FAT_LANE))
        );
        assert_eq!(host.1["env"]["VIBEOS_QEMU_LOADER_FAT"], "1");
        assert_eq!(host.1["env"]["VIBEOS_ARTIFACT_DIR"], json!(root));
        let red =
            "E       AssertionError: no boot menu from the FAT16 disk\nE         ERR\n1 failed";
        let mut host = Pytest(json!({"returncode":1,"stdout":red}), Value::Null);
        let r = loader_fat(t.path(), &a, &mut host).unwrap();
        assert_eq!((&r["ok"], &r["retryable"]), (&json!(false), &json!(false)));
        let salient = r["salient"].as_str().unwrap();
        assert!(salient.contains("FAT16 disk") && salient.contains("pytest.out"));
    }
    #[test]
    fn only_the_nologon_lane_boots_amd64_without_a_logon() {
        for (lane, nologon) in [(NOLOGON_LANE, json!("1")), ("amd64", Value::Null)] {
            let dir = tempfile::tempdir().unwrap();
            let mut host = Once(Value::Null);
            let mut a = args(dir.path());
            a["arch"] = json!(lane);
            a["extra"] = json!([]);
            let r = smoke(Path::new("/repo"), &a, &mut host).unwrap();
            assert!(
                host.0["argv"].to_string().contains("\"--arch\",\"amd64\""),
                "{}",
                host.0
            );
            assert_eq!(host.0["env"]["VIBEOS_QEMU_NOLOGON"], nologon, "{lane}");
            assert_eq!((r["arch"].as_str(), r["ok"] == true), (Some(lane), true));
        }
    }
    #[test]
    fn the_ladder_also_boots_one_cpu_and_either_boot_can_fail_it() {
        for (red, cpus, ok) in [("", vec!["2", "1"], true), ("1", vec!["2", "1"], false), ("2", vec!["2"], false)] {
            let dir = tempfile::tempdir().unwrap();
            let mut host = Smokes { cpus: vec![], red };
            let mut a = args(dir.path());
            a["extra"] = json!(["--no-net", "--smp", "2", "--ladder"]);
            let r = fex_ladder(Path::new("/repo"), &a, &mut host).unwrap();
            assert_eq!((host.cpus, r["ok"] == true), (cpus.iter().map(|c| c.to_string()).collect(), ok), "red on {red:?}: {r}");
        }
    }
}

#[cfg(test)]
mod run_door_tests {
    use super::*;
    #[test]
    fn a_build_lane_reads_the_door_from_the_run_its_stdout_names() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("summary.json"), r#"{"door":"native"}"#).unwrap();
        let out = format!("build i386 OK\nfull log:  {}\nexit 0\n", dir.path().join("full.log").display());
        assert_eq!(run_door(&out), json!("native"));
        assert_eq!(run_door("no run dir here\n"), Value::Null);
    }
}

/// The test tree a payload stages from: its arch, and the payload directory listing its suites.
fn payload_test_tree(payload: &str) -> Option<(&'static str, &'static str)> {
    match payload {
        "wow64winetest" | "wow64winetest-slow" => Some(("i386", "wow64winetest")),
        "crtwinetest" => Some(("amd64", "crtwinetest")),
        _ => None,
    }
}
/// The build of that test tree.
fn test_tree_command(repo: &Path, arch: &str, suites: &str) -> Vec<String> {
    let cli = repo.join("vibeos-cli").to_string_lossy().into_owned();
    [&cli, "build", "--arch", arch, "--test-tree", "--winetests", suites].map(String::from).to_vec()
}
/// wow64winetest/suites.txt, comma-joined: the suites the gate's i386 test tree builds.
pub fn wow64_suites(repo: &Path) -> Result<String> {
    payload_suites(repo, "wow64winetest")
}
/// tools/payloads/<payload>/suites.txt, comma-joined.
fn payload_suites(repo: &Path, payload: &str) -> Result<String> {
    let p = repo.join("tools/payloads").join(payload).join("suites.txt");
    let text = fs::read_to_string(&p).map_err(|e| Error::new(format!("{}: {e}", p.display())))?;
    let list = parse_suites(&text);
    if list.is_empty() {
        return Err(Error::new(format!("{}: lists no suites", p.display())));
    }
    Ok(list.join(","))
}
fn parse_suites(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}
#[cfg(test)]
mod wow64_suites_tests {
    #[test]
    fn comments_and_blanks_are_not_suites() {
        assert_eq!(super::parse_suites("# x\nuser32\n\n  msxml3 \n"), ["user32", "msxml3"]);
    }
    #[test]
    fn the_committed_list_starts_with_user32() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let suites = super::wow64_suites(&root).unwrap();
        assert!(suites.starts_with("user32,"));
        assert_eq!(super::payload_suites(&root, "crtwinetest").unwrap(), "msvcrt,ucrtbase");
        assert_eq!(super::test_tree_command(&root, "i386", &suites)[1..], ["build", "--arch", "i386", "--test-tree", "--winetests", &suites]);
    }
}
#[cfg(test)]
mod build_line_tests {
    use super::*;
    struct Lines(Vec<Value>);
    impl Host for Lines {
        fn call(&mut self, _: &str, a: Value) -> Result<Value> {
            self.0.push(a);
            Ok(json!({"returncode":0,"stdout":"","stderr":""}))
        }
    }
    fn lines(arch: &str) -> Vec<Value> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut host = Lines(vec![]);
        build(&root, &json!({"arch":arch,"args":{},"env":{"VIBEOS_PAYLOAD":"kmtest"}}), &mut host).unwrap();
        host.0
    }
    #[test]
    fn only_an_arch_that_boots_builds_the_kmtests_and_their_payload() {
        for arch in vibeos_build::ARCHES {
            let boots = vibeos_build::gate_arches().contains(&arch);
            let line = &lines(arch)[0];
            let argv = line["argv"].as_array().unwrap();
            assert_eq!(argv.contains(&json!("--kmtests")), boots, "{arch}: {line}");
            assert!(argv.contains(&json!("--reconcile-sticky")), "{arch}: {line}");
            assert_eq!(line["env"]["VIBEOS_PAYLOAD"] != json!(""), boots, "{arch}: {line}");
        }
    }
    #[test]
    fn i386_still_builds_the_test_tree_the_wow64_suites_come_from() {
        let all = lines("i386");
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!(all[1]["stage"], "build:i386:tests");
        assert!(all[1]["argv"].as_array().unwrap().contains(&json!("--test-tree")));
    }
}
#[cfg(test)]
mod first_attempt_signature_tests {
    use super::*;
    #[test]
    fn a_red_conformance_round_signs_with_its_ratchet_and_its_red_probes() {
        let d = tempfile::tempdir().unwrap();
        let summary = d.path().join("summary.json");
        fs::write(&summary, json!({"sigs":["MmMdl: OK -> TIMEOUT"]}).to_string()).unwrap();
        let out = format!(
            "conformance kmtest amd64 — launched=61\n  results: x\n  summary: {}\n  \
             CO-BOOTED PROBE RED: tebswitch32: PROBE_HUNG: started, never printed its done line\n",
            summary.display()
        );
        let (dir, sig) = conformance_signature(&out);
        assert_eq!(dir, json!(d.path()));
        assert_eq!(
            sig,
            "MmMdl: OK -> TIMEOUT; probe tebswitch32: PROBE_HUNG: started, never printed its done line"
        );
    }
    #[test]
    fn the_net_suite_signs_by_failing_test_and_a_dead_fixture_is_one_event() {
        let out = "FAILED tests/qemu/test_net.py::test_outbound_tcp_client - AssertionError: x\n\
                   FAILED tests/qemu/test_net.py::test_tdi_selftest_roundtrip - y\n";
        assert_eq!(net_signature(out), "test_outbound_tcp_client, test_tdi_selftest_roundtrip");
        let dead = "ERROR tests/qemu/test_net.py::test_boot_with_nic - Failed: Timeout (>600.0s) f\n\
                    ERROR tests/qemu/test_net.py::test_dns_resolve - Failed: Timeout (>600.0s) f\n";
        assert_eq!(net_signature(dead), "fixture timeout (2 tests)");
    }
}
