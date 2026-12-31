//! Build preparation and finishing mechanisms. External handles and facts cross
//! the host interface; all reconciliation and acceptance decisions remain native.
use crate::{build_policy, cli_build::Host, Error, Result};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v[k].as_str().unwrap_or(d)
}
fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}
struct Context<'a> {
    host: &'a mut dyn Host,
    repo: &'a Path,
    build: PathBuf,
    env: Value,
}
impl Context<'_> {
    fn fact(&mut self, kind: &str, a: Value) -> Result<Value> {
        self.host
            .call("build_fact", json!({"kind":kind,"arguments":a}))
    }
    fn stage(
        &mut self,
        name: &str,
        status: &str,
        detail: impl Into<String>,
        code: i64,
        salient: Value,
    ) -> Result<()> {
        self.host.call("stage",json!({"name":name,"status":status,"detail":detail.into(),"exit":code,"seconds":0.,"salient":salient}))?;
        Ok(())
    }
    fn classify(&mut self, class: &str) -> Result<()> {
        self.host.call("set_run", json!({"classification":class}))?;
        Ok(())
    }
    fn command(
        &mut self,
        argv: Vec<String>,
        stage: &str,
        timeout: u64,
        cwd: &Path,
        env: Value,
        wrapped: bool,
    ) -> Result<Value> {
        let argv = if wrapped {
            strings(&self.fact("wrap", json!({"cmd":argv}))?)
        } else {
            argv
        };
        self.host.call(
            "command",
            json!({"argv":argv,"stage":stage,"timeout":timeout,"cwd":cwd,"env":env}),
        )
    }
    fn cmake(&mut self, argv: Vec<String>, stage: &str, timeout: u64) -> Result<Value> {
        self.command(argv, stage, timeout, &self.build.clone(), Value::Null, true)
    }
}
/// The salient lines of a failed cmake run.
///
/// A `message(FATAL_ERROR ...)` prints only `CMake Error at <file>:<line> (message):` on the
/// line that says "Error"; the reason is the indented body after it. Keeping just that header
/// hid wow64cpu's "SysWOW64 import closure INCOMPLETE ... Build the missing i386 module
/// first" and its `UNRESOLVED import usp10.dll` list, so an amd64 configured before
/// build-i386 had the module surfaced as a bare CMAKE_CONFIGURE_FAIL (2026-12-17).
fn errors(cp: &Value) -> Vec<String> {
    let out = format!("{}{}", s(cp, "stdout", ""), s(cp, "stderr", ""));
    let lines: Vec<&str> = out.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() && found.len() < 3 {
        let line = lines[i];
        i += 1;
        if !line.contains("Error") {
            continue;
        }
        let mut entry = line.trim().to_string();
        if line.trim_end().ends_with("(message):") {
            // The FATAL_ERROR body: the indented lines up to the next unindented one.
            while i < lines.len() && (lines[i].starts_with(' ') || lines[i].trim().is_empty()) {
                let body = lines[i].trim();
                if !body.is_empty() && entry.len() < 1200 {
                    entry.push(' ');
                    entry.push_str(body);
                }
                i += 1;
            }
        }
        found.push(entry);
    }
    if out.contains("WOW64 E4") {
        found.insert(0, "fix: ./vibeos-cli build --arch i386 first: this arch stages SysWOW64 from build-i386, which lacks a module the closure needs".to_string());
    }
    found
}
fn canonize(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let flags = a["flags"].as_object().ok_or("missing canonical flags")?;
    let values = a.get("values").and_then(Value::as_object);
    let sticky = strings(&a["sticky"]);
    // The toolchain link first, whatever this build dir's state: an already-configured dir
    // (copied, or configured by an older tool) and a legacy no-userns build both returned
    // before reaching it, and the WoW64 guest builder that runs next compiles with it, so
    // a fresh worktree needed `.build-tools/llvm-mingw` made by hand (control-plane,
    // 2026-12-06). ensure_toolchain is idempotent and links the sibling llvm-mingw-* dir.
    let toolchain = match c.fact("toolchain", json!({})) {
        Ok(v) if v == true => None,
        // ensure_toolchain names every directory it searched; keep that in the stage.
        Ok(_) => Some("no llvm-mingw toolchain found".to_string()),
        Err(e) => Some(e.to_string()),
    };
    if let Some(why) = toolchain {
        c.classify("CMAKE_CONFIGURE_FAIL")?;
        c.stage("canonize", "fail", "no llvm-mingw toolchain found", 0, json!([why]))?;
        return Ok(Value::Null);
    }
    if c.fact("canonical", json!({}))? == true {
        let mut stale = BTreeMap::new();
        for (k, on) in flags {
            let cached = c.fact("cache_value", json!({"key":k}))?;
            let cached = matches!(cached.as_str(), Some("ON" | "1" | "TRUE"));
            if (*on == true) != cached {
                stale.insert(k.clone(), *on == true);
            }
        }
        // A sticky opt-in an EARLIER build left ON, which this one did not ask for. Kept by
        // design for a hand build (conformance wants the corpus to stay), but named, because
        // a build that silently carries one is not the default build: rustconv-speedrun's
        // --apitests made `check` refuse a later plain build. `--reconcile-sticky` (the
        // gate's builds) turns them back OFF, so a gate grades exactly what it asked for.
        let mut carried = Vec::new();
        for key in strings(&a["unrequested_sticky"]) {
            let cached = c.fact("cache_value", json!({"key":key}))?;
            if matches!(cached.as_str(), Some("ON" | "1" | "TRUE")) {
                if a["reconcile_sticky"] == true {
                    stale.insert(key, false);
                } else {
                    carried.push(key);
                }
            }
        }
        if !carried.is_empty() {
            c.stage(
                "sticky",
                "warn",
                format!("carried from an earlier build: {}", carried.join(", ")),
                0,
                json!([format!(
                    "reset: ./vibeos-cli build --arch <arch> --reconcile-sticky (or cmake {} .)",
                    carried.iter().map(|k| format!("-D{k}=OFF")).collect::<Vec<_>>().join(" ")
                )]),
            )?;
        }
        for key in sticky {
            let cached = c.fact("cache_value", json!({"key":key}))?;
            if !matches!(cached.as_str(), Some("ON" | "1" | "TRUE")) {
                stale.insert(key, true);
            }
        }
        let mut defs = stale
            .into_iter()
            .map(|(k, on)| format!("-D{k}={}", if on { "ON" } else { "OFF" }))
            .collect::<Vec<_>>();
        if let Some(values) = values {
            for (k, v) in values {
                if c.fact("cache_value", json!({"key":k}))? != *v {
                    defs.push(format!(
                        "-D{k}={}",
                        v.as_str().ok_or("invalid string instrumentation")?
                    ));
                }
            }
        }
        if !defs.is_empty() || !c.build.join("build.ninja").is_file() {
            let mut cmd = vec!["cmake".into()];
            cmd.extend(defs.clone());
            cmd.push(".".into());
            let cp = c.cmake(cmd, "instr-config", 600)?;
            if cp["returncode"] != 0 {
                c.classify("CMAKE_CONFIGURE_FAIL")?;
                c.stage(
                    "instr-config",
                    "fail",
                    format!("cmake {} reconfigure failed", defs.join(" ")),
                    cp["returncode"].as_i64().unwrap_or(1),
                    json!(errors(&cp)),
                )?;
                return Ok(Value::Null);
            }
            if !c.build.join("build.ninja").is_file() {
                c.classify("CMAKE_CONFIGURE_FAIL")?;
                c.stage(
                    "instr-config",
                    "fail",
                    "cmake produced no build.ninja",
                    0,
                    json!([]),
                )?;
                return Ok(Value::Null);
            }
            c.stage(
                "instr-config",
                "ok",
                if defs.is_empty() {
                    "recovered incomplete configure".into()
                } else {
                    defs.join(" ")
                },
                0,
                json!([]),
            )?;
        }
        return Ok(json!(true));
    }
    if c.fact("canon_available", json!({}))? != true {
        c.stage(
            "canon",
            "warn",
            "userns unavailable — legacy real-path build (no cross-worktree cache)",
            0,
            json!([]),
        )?;
        return Ok(json!(false));
    }
    let mut carried = strings(&c.fact("carried", json!({}))?);
    for (k, on) in flags {
        if *on == true {
            carried.push(format!("-D{k}=ON"))
        }
    }
    if let Some(values) = values {
        for (k, v) in values {
            if let Some(value) = v.as_str().filter(|s| !s.is_empty()) {
                carried.push(format!("-D{k}={value}"))
            }
        }
    }
    for key in sticky {
        let def = format!("-D{key}=ON");
        if !carried.contains(&def) {
            carried.push(def)
        }
    }
    let fresh = !c.build.join("CMakeCache.txt").is_file();
    if c.build.exists() {
        let root = c.repo.canonicalize()?;
        let build = c.build.canonicalize()?;
        if build == root || !build.starts_with(root) {
            return Err(
                "canonical migration refuses a build directory outside its checkout".into(),
            );
        }
        fs::remove_dir_all(&c.build)?;
    }
    fs::create_dir_all(&c.build)?;
    let cmd = strings(&c.fact("configure_cmd", json!({"extra":carried}))?);
    let cp = c.cmake(cmd, "canonize", 1800)?;
    if cp["returncode"] != 0 {
        c.classify("CMAKE_CONFIGURE_FAIL")?;
        c.stage(
            "canonize",
            "fail",
            "fresh canonical configure failed",
            cp["returncode"].as_i64().unwrap_or(1),
            json!(errors(&cp)),
        )?;
        return Ok(Value::Null);
    }
    let path = c.fact("canon_path", json!({}))?;
    c.stage(
        "canonize",
        "ok",
        format!(
            "{} @ {}{}",
            if fresh {
                "fresh configure"
            } else {
                "migrated legacy dir"
            },
            path.as_str().unwrap_or("/tmp/vibeos"),
            if fresh {
                ""
            } else {
                " (one-time full rebuild)"
            }
        ),
        0,
        json!([]),
    )?;
    Ok(json!(true))
}
fn setup_cache(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let cache: build_policy::CacheEnv = serde_json::from_value(a["cache"].clone())?;
    fs::create_dir_all(&cache.ccache_dir)?;
    fs::create_dir_all(&cache.sccache_dir)?;
    let mut env = c
        .env
        .as_object()
        .ok_or("missing cache environment")?
        .clone();
    env.extend(
        serde_json::to_value(build_policy::cache_environment(&cache))?
            .as_object()
            .unwrap()
            .clone(),
    );
    if cache.ccache_bin.is_some()
        && !matches!(
            c.fact("cache_value", json!({"key":"ENABLE_CCACHE"}))?
                .as_str(),
            Some("ON" | "1" | "TRUE")
        )
    {
        let cp = c.command(
            vec!["cmake".into(), "-DENABLE_CCACHE=1".into(), ".".into()],
            "ccache-config",
            600,
            &c.build.clone(),
            Value::Null,
            a["wrapped"] == true,
        )?;
        if cp["returncode"] != 0 {
            c.classify("CMAKE_CONFIGURE_FAIL")?;
            let salient = s(&cp, "stderr", "")
                .lines()
                .filter(|l| l.contains("Error"))
                .map(str::trim)
                .take(3)
                .collect::<Vec<_>>();
            c.stage(
                "ccache-config",
                "fail",
                "reconfigure for ENABLE_CCACHE failed",
                cp["returncode"].as_i64().unwrap_or(1),
                json!(salient),
            )?;
            return Ok(Value::Null);
        }
        c.stage("ccache-config", "ok", "ENABLE_CCACHE=1", 0, json!([]))?;
    }
    let summary = format!(
        "root={}  {}  {}",
        cache.root.display(),
        if cache.ccache_bin.is_some() {
            format!("ccache→{}", cache.ccache_dir.display())
        } else {
            "ccache(absent)".into()
        },
        if cache.sccache_bin.is_some() {
            format!("sccache→{}", cache.sccache_dir.display())
        } else {
            "sccache(absent)".into()
        }
    );
    c.stage("cache", "ok", summary, 0, json!([]))?;
    Ok(json!(env))
}
fn cache_stats(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let cache: build_policy::CacheEnv = serde_json::from_value(a["cache"].clone())?;
    c.host.call("set_run",json!({"extra":{"cache_stats_scope":"shared cumulative snapshots; not per-build attribution"}}))?;
    let state = c.host.call("get_run", json!({}))?;
    let dir = PathBuf::from(s(&state, "dir", "."));
    for (name, cmd, cwd, wrapped) in [
        (
            "ccache",
            cache.ccache_bin.as_ref().map(|bin| {
                vec![
                    if bin.is_empty() {
                        "ccache".into()
                    } else {
                        bin.clone()
                    },
                    "--print-stats".into(),
                ]
            }),
            dir.clone(),
            false,
        ),
        (
            "sccache",
            cache.sccache_bin.as_ref().map(|bin| {
                vec![
                    if bin.is_empty() {
                        "sccache".into()
                    } else {
                        bin.clone()
                    },
                    "--show-stats".into(),
                    "--stats-format=json".into(),
                ]
            }),
            if a["wrapped"] == true {
                c.repo.into()
            } else {
                dir.clone()
            },
            a["wrapped"] == true,
        ),
    ] {
        let Some(cmd) = cmd else { continue };
        let cp = c.command(
            cmd,
            &format!("{name}-stats"),
            60,
            &cwd,
            a["env"].clone(),
            wrapped,
        )?;
        let stats = build_policy::dispatch(
            &json!({"op":if name=="ccache"{"build_policy_ccache_stats"}else{"build_policy_sccache_stats"},"kwargs":{"text":cp["stdout"]}}),
        )?;
        let mut extra = json!({});
        extra[name] = stats.clone();
        c.host.call("set_run", json!({"extra":extra}))?;
        if name == "ccache" || stats.as_object().is_some_and(|s| !s.is_empty()) {
            c.stage(
                &format!("{name}-stats"),
                "ok",
                format!(
                    "{}h/{}m  {:.0}% hit",
                    stats["hits"],
                    stats["misses"],
                    stats["hit_rate"].as_f64().unwrap_or(0.) * 100.
                ),
                0,
                json!([]),
            )?;
        }
    }
    Ok(Value::Null)
}
fn refresh_guests(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let stage = s(a, "stage", "wow64-guests");
    let todo = strings(&c.fact("guests_to_refresh", json!({}))?);
    if todo.is_empty() {
        c.stage(stage, "ok", "current", 0, json!([]))?;
        return Ok(json!(true));
    }
    let blocker = c.fact("refresh_blocker", json!({}))?;
    // A HARD failure, not a skip: skipping produced amd64/arm64 media without the WoW64
    // guests, which then smoked green with less coverage than the lane believed. Opting out
    // is `--no-wow64-stage`, explicit in the command line and in summary.json.
    if let Some(blocker) = blocker.as_str().filter(|s| !s.is_empty()) {
        c.classify("GUEST_BUILD_FAIL")?;
        c.stage(
            stage,
            "fail",
            format!(
                "{} guest(s) need building but {blocker} (or opt out explicitly: --no-wow64-stage)",
                todo.len()
            ),
            0,
            json!([]),
        )?;
        return Ok(json!(false));
    }
    let deferred = strings(&c.fact("guests_deferred", json!({"todo":todo}))?);
    let builder = c.fact("guest_builder", json!({}))?;
    let script = builder.as_str().ok_or("missing guest builder")?;
    let cp = c.command(
        vec![
            "bash".into(),
            c.repo.join(script).to_string_lossy().into_owned(),
        ],
        stage,
        900,
        c.repo,
        Value::Null,
        false,
    )?;
    let left = strings(&c.fact("guests_to_refresh", json!({}))?)
        .into_iter()
        .filter(|g| !deferred.contains(g))
        .collect::<Vec<_>>();
    if cp["returncode"] != 0 || !left.is_empty() {
        c.classify("GUEST_BUILD_FAIL")?;
        let mut salient = s(&cp, "stdout", "")
            .lines()
            .filter(|s| s.starts_with("[!]"))
            .rev()
            .take(8)
            .collect::<Vec<_>>();
        salient.reverse();
        if salient.is_empty() {
            salient.push("see full log")
        }
        c.stage(
            stage,
            "fail",
            format!(
                "{script} left: {}",
                if left.is_empty() {
                    "nothing (script failed)".into()
                } else {
                    left.join(", ")
                }
            ),
            cp["returncode"].as_i64().unwrap_or(1),
            json!(salient),
        )?;
        return Ok(json!(false));
    }
    let built = todo
        .iter()
        .filter(|g| !deferred.contains(g))
        .cloned()
        .collect::<Vec<_>>();
    let mut detail = if built.is_empty() {
        "nothing buildable yet".into()
    } else {
        format!("built: {}", built.join(", "))
    };
    if !deferred.is_empty() {
        detail.push_str(&format!(
            "; deferred until build-amd64 has importlibs: {}",
            deferred.join(", ")
        ));
        c.stage(stage, "ok", detail, 0, json!([]))?;
        Ok(json!(deferred))
    } else {
        c.stage(stage, "ok", detail, 0, json!([]))?;
        Ok(json!(true))
    }
}
pub const FEX_OUT_OF_TREE: &[(&str, &str, &[&str], &str)] = &[
    ("fex", "build-fex-arm64", &[], "tools/fex/build-fex.sh"),
    (
        "wowx64-cpu",
        "build-fex-hello/wowx64fex",
        &[],
        "tools/fex/build-hello-compute.sh",
    ),
    (
        "fex-probes",
        "build-fex-hello",
        &["fexprobe", "wow64probe"],
        "tools/fex/build-hello-compute.sh",
    ),
];
pub const CPU_SOURCES: &[&str] = &[
    "tools/fex/wowx64fex",
    "sdk/include/reactos/wowx64/btcpu64.h",
];
pub const CPU_DLL: &str = "build-fex-hello/wowx64fex/libwowx64fex.dll";
fn newer(repo: &Path) -> Vec<String> {
    let dll = repo.join(CPU_DLL);
    let Ok(built) = fs::metadata(dll).and_then(|m| m.modified()) else {
        return vec![];
    };
    // A CMake input is consumed by RECONFIGURING, which rewrites build.ninja,
    // not by relinking: a comment-only CMakeLists.txt edit regenerates and
    // leaves the DLL alone, so judging it against the DLL fails forever.
    let configured = repo.join(CPU_DLL).parent().and_then(|d| {
        fs::metadata(d.join("build.ninja"))
            .and_then(|m| m.modified())
            .ok()
    });
    let mut newer = vec![];
    let mut stack = CPU_SOURCES.iter().map(|s| repo.join(s)).collect::<Vec<_>>();
    while let Some(p) = stack.pop() {
        if fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
            if let Ok(entries) = fs::read_dir(p) {
                stack.extend(entries.flatten().map(|e| e.path()))
            }
        } else if p.is_file()
            && fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|t| {
                let cmake_input = p.file_name().is_some_and(|n| n == "CMakeLists.txt")
                    || p.extension().is_some_and(|e| e == "cmake");
                let reference = match configured {
                    Some(c) if cmake_input => c,
                    _ => built,
                };
                t > reference
            })
        {
            newer.push(p.strip_prefix(repo).unwrap().to_string_lossy().into_owned())
        }
    }
    newer.sort();
    newer
}
fn prerequisites(repo: &Path, env: &Value) -> Vec<String> {
    let mut missing = vec![];
    for (_, tree, _, script) in FEX_OUT_OF_TREE {
        if !repo.join(tree).join("build.ninja").is_file() {
            missing.push(format!("{tree} not configured: run {script}"))
        }
    }
    let ntdll = env["VIBEOS_NTDLL32"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join("build-i386/dll/ntdll/ntdll.dll"));
    if !ntdll.is_file() {
        missing.push(format!(
            "{} absent (the i386 guests' SysWOW64 set): ./vibeos-cli build --arch i386",
            ntdll.display()
        ))
    }
    let gui = env["VIBEOS_TESTGUI64_EXE"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join("build-amd64/base/applications/testgui/testgui.exe"));
    if !gui.is_file() {
        missing.push(format!("{} absent (anchors the x86-64 guests' sysamd64 set): ./vibeos-cli build --arch amd64 (after i386)",gui.display()))
    }
    missing
}
fn refresh_cpu(c: &mut Context<'_>) -> Result<Value> {
    let mut env = c.env.clone();
    env["PATH"] = json!(format!(
        "{}:{}",
        c.repo.join(".build-tools/llvm-mingw/bin").display(),
        s(&env, "PATH", "")
    ));
    for (stage, tree, targets, script) in FEX_OUT_OF_TREE {
        if !c.repo.join(tree).join("build.ninja").is_file() {
            c.stage(
                stage,
                "skip",
                format!("{tree} not configured (run: {script})"),
                0,
                json!([]),
            )?;
            continue;
        }
        let mut cmd = vec![
            "ninja".into(),
            "-C".into(),
            c.repo.join(tree).to_string_lossy().into_owned(),
        ];
        cmd.extend(targets.iter().map(|s| s.to_string()));
        let cp = c.command(cmd, stage, 1800, c.repo, env.clone(), false)?;
        if cp["returncode"] != 0 {
            c.classify("CPU_LAYER_BUILD_FAIL")?;
            c.stage(
                stage,
                "fail",
                format!("ninja in {tree} failed"),
                cp["returncode"].as_i64().unwrap_or(1),
                json!([format!("run: {script}")]),
            )?;
            return Ok(json!(false));
        }
        c.stage(stage, "ok", "current", 0, json!([]))?;
    }
    let left = newer(c.repo);
    if !left.is_empty() {
        c.classify("CPU_LAYER_BUILD_FAIL")?;
        let mut salient = left.into_iter().take(4).collect::<Vec<_>>();
        salient.push("run: tools/fex/build-hello-compute.sh".into());
        c.stage(
            "wowx64-cpu",
            "fail",
            format!("{CPU_DLL} older than its sources after ninja"),
            0,
            json!(salient),
        )?;
        return Ok(json!(false));
    }
    Ok(json!(true))
}
/// A requested build feature must PROVE itself in the output binary, and must be
/// ABSENT when not requested: --lockdep was silently dead for 3 builds (a canonize
/// early return) and only a manual `llvm-nm` caught it.
fn verify_flags(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let nm = c.repo.join(".build-tools/llvm-mingw/bin/llvm-nm");
    let artifact = c.build.join("ntoskrnl/ntoskrnl.exe");
    if !nm.is_file() || !artifact.is_file() {
        return Ok(json!(true));
    }
    let mut ok = true;
    for (flag, wanted) in [
        (
            "VIBEOS_LOCKDEP",
            a["args"]["lockdep"] == true || a["args"]["cswitchdep"] == true,
        ),
        ("VIBEOS_CSWITCHDEP", a["args"]["cswitchdep"] == true),
    ] {
        let cp = c.host.call(
            "build_external",
            json!({"argv":[nm,artifact],"timeout":120}),
        )?;
        if cp["error"].is_string() {
            c.stage(
                "flag-verify",
                "warn",
                "llvm-nm failed for ntoskrnl/ntoskrnl.exe",
                0,
                json!([]),
            )?;
            continue;
        }
        let present = s(&cp, "stdout", "").lines().any(|line| {
            line.ends_with(&format!(" {flag}")) || line.ends_with(&format!(" _{flag}"))
        });
        if present == wanted {
            c.stage(
                "flag-verify",
                "ok",
                format!(
                    "{flag}={} ↔ {flag} {} in ntoskrnl.exe",
                    if wanted { "ON" } else { "OFF" },
                    if present { "present" } else { "absent" }
                ),
                0,
                json!([]),
            )?;
        } else {
            ok = false;
            let state = c.host.call("get_run", json!({}))?;
            if s(&state, "classification", "").is_empty() {
                c.classify("FLAG_VERIFY_FAIL")?;
            }
            c.stage("flag-verify","fail",if wanted{format!("{flag} requested but {flag} ABSENT from ntoskrnl/ntoskrnl.exe — the flag is silently dead (plumbing broke somewhere between cmake and cargo)")}else{format!("{flag} OFF but {flag} PRESENT in ntoskrnl/ntoskrnl.exe — instrumentation leaked into a production build")},0,json!([format!("artifact: {}",artifact.display())]))?;
        }
    }
    Ok(json!(ok))
}
/// Every PE image under `dir`, whatever step made it and whatever it is called.
fn images(dir: &Path) -> Result<Vec<PathBuf>> {
    let (mut found, mut todo) = (vec![], vec![dir.to_owned()]);
    while let Some(d) = todo.pop() {
        for e in fs::read_dir(&d)? {
            let e = e?;
            let kind = e.file_type()?;
            if kind.is_dir() {
                todo.push(e.path());
            } else if kind.is_file() {
                let mut head = [0; 2];
                if std::io::Read::read_exact(&mut fs::File::open(e.path())?, &mut head).is_ok() && head == *b"MZ" {
                    found.push(e.path());
                }
            }
        }
    }
    Ok(found)
}
/// Refuse `paths`, read from build.ninja and about to be deleted, unless each one that exists
/// lies inside `build`, links in its folders followed.
fn inside(build: &Path, paths: impl IntoIterator<Item = PathBuf>) -> Result<()> {
    let root = fs::canonicalize(build)?;
    for p in paths {
        if fs::symlink_metadata(&p).is_err() {
            continue;
        }
        // The path itself may be a link, which is deleted and not followed. One with no file
        // name ends in `..`.
        let real = match (p.parent(), p.file_name()) {
            (Some(dir), Some(name)) => fs::canonicalize(dir)?.join(name),
            _ => fs::canonicalize(&p)?,
        };
        if real == root || !real.starts_with(&root) {
            return Err(format!(
                "--clean: build.ninja names {} as cargo's output, which is not inside {}; nothing was deleted",
                p.display(),
                root.display()
            )
            .into());
        }
    }
    Ok(())
}

fn clean(c: &mut Context<'_>) -> Result<Value> {
    let mut targets = strings(&c.fact("rust_targets", json!({}))?);
    targets.extend(strings(&c.fact("workspace_targets", json!({}))?));
    let archives = strings(&c.fact("rust_archives", json!({}))?);
    // What those target dirs feed. Left in place, ninja takes it as current and never runs
    // cargo again: until 2026-12-24 a hand-kept list of names stood here, and a "clean" i386
    // build kept about 690 of its 711 cells' images (20261223-233844-LDNdz6).
    let (made, beside) = crate::cell_manifest::cargo_outputs(&c.build, c.repo)?;
    inside(&c.build, made.iter().map(|o| c.build.join(o)).chain(beside.iter().cloned()))?;
    let mut outputs = strings(&c.fact("module_outputs", json!({}))?);
    outputs.extend(made.iter().map(|o| c.build.join(o).to_string_lossy().into_owned()));
    // And every other image. A copy that only a target outside the boot media refreshes was 17
    // days older than its original (filebrowser/browseui.dll), and boot/stripped keeps a copy of
    // each image ever put on media.
    outputs.extend(images(&c.build)?.iter().map(|p| p.to_string_lossy().into_owned()));
    outputs.sort();
    outputs.dedup();
    outputs.retain(|p| Path::new(p).is_file());
    for p in &targets {
        if Path::new(p).exists() {
            fs::remove_dir_all(p)?;
        }
    }
    let beside: Vec<String> = beside.iter().filter(|p| p.exists()).map(|p| p.to_string_lossy().into_owned()).collect();
    for p in archives.iter().chain(&outputs).chain(&beside) {
        if Path::new(p).is_dir() {
            fs::remove_dir_all(p)?;
            continue;
        }
        match fs::remove_file(p) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    let mut paths = targets.clone();
    paths.extend(archives.clone());
    paths.extend(outputs.clone());
    c.host.call("log",json!({"header":"clean","text":format!("--clean removed {} rust target dirs + {} lib*_rust.a + {} images and cargo outputs:\n{}",targets.len(),archives.len(),outputs.len(),paths.join("\n"))}))?;
    c.stage(
        "clean",
        "ok",
        format!("{}t+{}a+{}o", targets.len(), archives.len(), outputs.len()),
        0,
        json!([]),
    )?;
    Ok(Value::Null)
}
/// The cells this build made but the cell cache did not keep, by reason: every lane builds
/// those again. A cell says so in one line of thousands, so a reason that hits them all, as a
/// new cargo's folders would, needs a stage of its own. An input written during the build is
/// no fault of the cache's.
fn cells_unrecorded(c: &mut Context<'_>) -> Result<Value> {
    let state = c.host.call("get_run", json!({}))?;
    let log = fs::read(Path::new(s(&state, "dir", "")).join("full.log")).unwrap_or_default();
    let mut why: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in String::from_utf8_lossy(&log).lines() {
        let Some((cell, note)) = line
            .split_once("cell-cache: ")
            .and_then(|(_, r)| r.split_once(' '))
        else {
            continue;
        };
        let Some(reason) = note.strip_prefix("miss, not recorded: ") else {
            continue;
        };
        if !reason.starts_with("an input changed during the build") {
            // Without the paths, units and times that differ from cell to cell.
            let words = reason
                .split_whitespace()
                .filter(|w| !w.contains(['/', '(', ')']) && !w.bytes().any(|b| b.is_ascii_digit()));
            why.entry(words.collect::<Vec<_>>().join(" "))
                .or_default()
                .push(cell.into());
        }
    }
    let cells: usize = why.values().map(Vec::len).sum();
    if cells > 0 {
        let mut rows: Vec<_> = why.into_iter().collect();
        rows.sort_by_key(|(_, cells)| std::cmp::Reverse(cells.len()));
        let rows: Vec<String> = rows
            .iter()
            .take(8)
            .map(|(why, cells)| format!("{} x {why} ({})", cells.len(), cells[0]))
            .collect();
        c.stage(
            "cell-cache",
            "warn",
            format!("{cells} cells built but not kept: every build makes them again"),
            0,
            json!(rows),
        )?;
    }
    Ok(json!(cells))
}
/// Why an image, or a file that cargo makes, may be older than the clean build that just ended: its path in
/// the build dir, and the reason.
const KEPT_BY_CLEAN: &[(&str, &str)] = &[];

/// After a clean build: how many cells were built and how many the cell cache restored, and
/// that no image and nothing cargo makes is older than the build's start (`a.since`, seconds).
fn clean_check(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let since = a["since"].as_f64().ok_or("clean_check needs the build's start")?;
    let state = c.host.call("get_run", json!({}))?;
    let log = fs::read(Path::new(s(&state, "dir", "")).join("full.log")).unwrap_or_default();
    let (mut built, mut restored) = (0, 0);
    for line in String::from_utf8_lossy(&log).lines() {
        let Some((_, note)) = line.split_once("cell-cache: ").and_then(|(_, r)| r.split_once(' ')) else { continue };
        match note.split([' ', ':', ',']).next() {
            Some("hit") => restored += 1,
            Some("miss" | "bypass") => built += 1,
            _ => {} // a cell saying that it waits
        }
    }
    let mut made = crate::cell_manifest::cargo_outputs(&c.build, c.repo)?.0;
    for p in images(&c.build)? {
        made.insert(p.strip_prefix(&c.build).map_err(|e| Error::new(e.to_string()))?.to_string_lossy().into_owned());
    }
    let old: Vec<String> = made.into_iter()
        .filter(|o| !KEPT_BY_CLEAN.iter().any(|(k, _)| k == o))
        .filter(|o| {
            let made = fs::metadata(c.build.join(o)).and_then(|m| m.modified());
            made.is_ok_and(|t| t.duration_since(std::time::UNIX_EPOCH).is_ok_and(|t| t.as_secs_f64() < since))
        })
        .collect();
    let detail = format!("{built} cells built, {restored} restored by the cell cache, {} files left from before", old.len());
    if !old.is_empty() {
        c.classify("CLEAN_INCOMPLETE")?;
    }
    c.stage("clean-check", if old.is_empty() { "ok" } else { "fail" }, detail, i64::from(!old.is_empty()),
        json!(old.iter().take(8).collect::<Vec<_>>()))?;
    Ok(json!(old.is_empty()))
}
fn stage_payloads(c: &mut Context<'_>) -> Result<Value> {
    let wanted = strings(&c.fact("payload_resolve", json!({}))?);
    if !wanted.is_empty() {
        let built = c.fact("payload_ensure", json!({"wanted":wanted}))?;
        if built["ok"] != true {
            c.classify("PAYLOAD_BUILD_FAIL")?;
            c.stage(
                "payloads",
                "fail",
                wanted.join(","),
                0,
                json!(strings(&built["why"])
                    .into_iter()
                    .take(6)
                    .collect::<Vec<_>>()),
            )?;
            return Ok(Value::Null);
        }
        let rebuilt = strings(&built["rebuilt"]);
        let detail = format!(
            "{}{}",
            wanted.join(","),
            if rebuilt.is_empty() {
                String::new()
            } else {
                format!(" (rebuilt {})", rebuilt.join(","))
            }
        );
        c.stage("payloads", "ok", detail, 0, json!([]))?;
    }
    c.fact("payload_stamp", json!({}))?;
    Ok(json!(wanted))
}
fn build_environment(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let epoch = c.fact("source_epoch", json!({}))?;
    if let Some(epoch) = epoch.as_str().filter(|s| !s.is_empty()) {
        if c.env.get("SOURCE_DATE_EPOCH").is_none() {
            c.env["SOURCE_DATE_EPOCH"] = json!(epoch);
            c.host
                .call("env", json!({"overlay":{"SOURCE_DATE_EPOCH":epoch}}))?;
        }
    }
    let cache = c.fact("cache_make", json!({}))?;
    let caching = c.fact("cache_enabled", json!({}))? == true;
    let mut env = Value::Null;
    if caching {
        let mut setup = a.clone();
        setup["cache"] = cache.clone();
        env = setup_cache(c, &setup)?;
        if env.is_null() {
            return Ok(Value::Null);
        }
    }
    let policy = c.fact("policy", json!({}))?;
    if policy.as_object().is_some_and(|p| !p.is_empty()) {
        env = c.fact("policy_environment", json!({"env":env}))?;
        c.host
            .call("set_run", json!({"extra":{"build_policy":policy}}))?;
    }
    let incremental = a["args"]["incremental"] == true
        || matches!(
            s(&c.env, "VIBEOS_RUST_INCREMENTAL", "")
                .to_lowercase()
                .as_str(),
            "1" | "true" | "yes"
        );
    if incremental && !env.is_null() {
        for (k, v) in [
            ("CARGO_INCREMENTAL", "1"),
            ("RUSTC_WRAPPER", ""),
            ("CARGO_BUILD_RUSTC_WRAPPER", ""),
        ] {
            env[k] = json!(v)
        }
        c.stage(
            "incremental",
            "warn",
            "rustc INCREMENTAL on, Rust sccache OFF (fast-iterate; non-reproducible)",
            0,
            json!([]),
        )?;
    }
    env = c.fact("host_environment", json!({"env":env}))?;
    if let Some(overlay) = a["artifact_env"].as_object() {
        env.as_object_mut()
            .ok_or("host environment must be an object")?
            .extend(overlay.clone());
    }
    Ok(json!({"env":env,"caching":caching,"cache":cache}))
}
fn inputs_moved(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let Some(start) = a["tree"].as_str() else {
        return Ok(json!([]));
    };
    let end = json!(crate::warmth::worktree_tree(c.repo).ok());
    let Some(end) = end.as_str() else {
        return Ok(json!([]));
    };
    if end == start {
        return Ok(json!([]));
    }
    let mut cmd = vec![
        "git".to_owned(),
        "diff-tree".into(),
        "-r".into(),
        "--name-only".into(),
        start.into(),
        end.into(),
        "--".into(),
        ".".into(),
    ];
    cmd.extend(
        crate::provenance::NON_BUILD_PATHSPEC
            .iter()
            .map(|s| s.to_string()),
    );
    let out = c.host.call(
        "build_external",
        json!({"argv":cmd,"cwd":c.repo,"check":true}),
    )?;
    if out["error"].is_string() || out["returncode"] != 0 {
        return Ok(json!([]));
    }
    Ok(json!(s(&out, "stdout", "")
        .lines()
        .filter(|s| !s.is_empty() && !s.ends_with("Cargo.lock"))
        .collect::<Vec<_>>()))
}
fn failure_moved(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    let run = c.host.call("get_run", json!({}))?;
    if matches!(run["verdict"].as_str(), Some("OK" | "WARN"))
        || run["classification"] == "BUILD_INPUTS_MOVED"
    {
        return Ok(Value::Null);
    }
    let paths = strings(&inputs_moved(c, a)?);
    if paths.is_empty() {
        return Ok(Value::Null);
    }
    let was = s(&run, "classification", s(&run, "verdict", "FAIL"));
    c.classify("BUILD_INPUTS_MOVED")?;
    c.stage("inputs-moved","fail",format!("{} build input(s) changed while this build ran, so its {was} may be the edit's, not the tree's. Rebuild before diagnosing.",paths.len()),0,json!(paths.into_iter().take(8).collect::<Vec<_>>()))?;
    Ok(Value::Null)
}
fn dedup(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    if !Path::new(s(a, "unit", "/etc/systemd/system/vibeos-dedup.service")).exists() {
        return Ok(
            json!({"name":"dedup","status":"skip","detail":"no vibeos-dedup.service on this host"}),
        );
    }
    let out=c.host.call("build_external",json!({"argv":["sudo","-n","systemctl","start","--no-block","vibeos-dedup.service"],"check":true,"timeout":30}))?;
    if out["error"].is_string() || out["returncode"] != 0 {
        let error = s(&out, "error", s(&out, "stderr", "command failed"));
        return Ok(
            json!({"name":"dedup","status":"warn","detail":format!("could not start vibeos-dedup: {error}")}),
        );
    }
    Ok(json!({"name":"dedup","status":"ok","detail":"vibeos-dedup.service started"}))
}

/// Print one `[trim]` line AND record it as the `trim` stage, so the outcome is in
/// summary.json and the rendered summary, not only on a stdout nobody keeps. Every outcome
/// says something: a silent trim reads the same as one that never ran, and lifting
/// VIBEOS_TRIM=0 fleet-wide waited on telling them apart (2026-12-04).
fn trim_report(
    c: &mut Context<'_>,
    started: std::time::Instant,
    status: &str,
    detail: String,
    salient: Vec<String>,
) -> Result<()> {
    let seconds = started.elapsed().as_secs_f64();
    c.host
        .call("print", json!({"text":format!("[trim] {detail} [{seconds:.1} s]")}))?;
    for line in &salient {
        c.host.call("print", json!({"text":format!("  {line}")}))?;
    }
    c.host.call("stage", json!({"name":"trim","status":status,"detail":detail,"exit":0,"seconds":seconds,"salient":salient}))?;
    Ok(())
}
/// Local wall-clock time of an epoch second, as `23 14:05` (day, hour, minute).
fn clock(t: f64) -> String {
    let (t, mut tm) = (t as libc::time_t, unsafe { std::mem::zeroed::<libc::tm>() });
    unsafe { libc::localtime_r(&t, &mut tm) };
    format!("{:02} {:02}:{:02}", tm.tm_mday, tm.tm_hour, tm.tm_min)
}
fn trim(c: &mut Context<'_>) -> Result<Value> {
    let free = crate::diskspace::free_bytes(c.repo).unwrap_or(u64::MAX);
    trim_at(c, crate::trim::now(), free)
}
fn trim_at(c: &mut Context<'_>, now: f64, free: u64) -> Result<Value> {
    let started = std::time::Instant::now();
    if c.env["VIBEOS_TRIM"] == "0" {
        trim_report(c, started, "ok", "disabled (VIBEOS_TRIM=0)".into(), vec![])?;
        return Ok(Value::Null);
    }
    // The host kill switch stops every fleet deleter from one stamp outside all worktrees,
    // the same one `prune --apply` honours.
    let hostlock = c.env["VIBEOS_HOSTLOCK_DIR"]
        .as_str()
        .filter(|d| !d.is_empty())
        .unwrap_or("/tmp/vibeos-qemu-locks/host");
    if Path::new(hostlock).join("maintenance-disabled").exists() {
        let why = "skipped: host maintenance-disabled kill switch is present";
        trim_report(c, started, "ok", why.into(), vec![])?;
        return Ok(Value::Null);
    }
    if let Some(last) = crate::trim::finished_lately(c.repo, now, free) {
        let why = format!(
            "skipped: this tree's last trim finished at {} ({:.1} h ago; a build trims every {:.0} h, or always under {} G free)",
            clock(last), (now - last) / 3600.0, crate::trim::EVERY_HOURS, crate::trim::EVERY_BUILD_FREE >> 30,
        );
        trim_report(c, started, "ok", why, vec![])?;
        return Ok(Value::Null);
    }
    c.host.call("print", json!({"text":"[trim] looking for replaced cargo output nothing has used for a while"}))?;
    // A trim that cannot plan or delete never fails the build: everything it would remove
    // is unreachable by the current configuration, so skipping it only costs disk.
    let idle = crate::trim::default_idle_hours(free);
    let plan = match crate::trim::plan_worktree(c.repo, now, idle) {
        Ok(plan) => plan,
        Err(error) => {
            trim_report(c, started, "warn", format!("skipped: {}", error.message), vec![])?;
            return Ok(Value::Null);
        }
    };
    let kept = if plan.kept_units > 0 {
        format!(
            "; kept {} superseded unit(s) a live unit still links",
            plan.kept_units
        )
    } else {
        String::new()
    };
    if plan.paths.is_empty() {
        crate::trim::record_finished(c.repo, now);
        trim_report(c, started, "ok", format!("nothing idle to remove{kept}"), vec![])?;
        return Ok(Value::Null);
    }
    match crate::trim::apply(c.repo, &plan) {
        Err(error) => trim_report(c, started, "warn", format!("skipped: {}", error.message), vec![])?,
        Ok(crate::trim::Applied {
            freed,
            failures,
            busy,
        }) => {
            // What failed or was busy is still there: the next build tries again.
            if failures.is_empty() && busy.is_empty() {
                crate::trim::record_finished(c.repo, now);
            }
            let mut salient: Vec<String> = failures.iter().map(|l| format!("FAILED {l}")).collect();
            salient.extend(
                busy.iter()
                    .map(|prof| format!("left {prof} alone: a cargo build holds it")),
            );
            let left = if busy.is_empty() {
                String::new()
            } else {
                format!("; {} busy profile(s) left alone", busy.len())
            };
            let detail = format!(
                "freed {:.1} G of superseded cargo output ({} units planned, {} idle ad-hoc dirs, {} paths from an older cargo){left}{kept}",
                freed as f64 / 1024f64.powi(3),
                plan.superseded_units,
                plan.adhoc_dirs,
                plan.older.len()
            );
            let status = if failures.is_empty() { "ok" } else { "warn" };
            trim_report(c, started, status, detail, salient)?;
        }
    }
    Ok(Value::Null)
}
fn store_gc(c: &mut Context<'_>, a: &Value) -> Result<Value> {
    if a["args"]["no_artifact_store"] == true || c.env["VIBEOS_STORE_GC"] == "0" {
        return Ok(Value::Null);
    }
    let store = a["args"]["artifact_store"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            crate::cli_build_entry::default_store(&json!({"env":c.env,"home":s(&c.env,"HOME",".")}))
        });
    let report = c.fact("store_gc", json!({"store":store}))?;
    if let Some(error) = report["error"].as_str() {
        c.host.call(
            "print",
            json!({"text":format!("[store-gc] skipped: {error}")}),
        )?;
    } else if !report.is_null() {
        let count = |k: &str| report[k].as_array().map_or(0, Vec::len);
        c.host.call("print",json!({"text":format!("[store-gc] dropped {} dead refs, {} actions, {} blobs, {} staging dirs",count("dead_refs"),count("actions"),count("blobs"),count("staging"))}))?;
    }
    Ok(Value::Null)
}

pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    Ok(dispatch_env(repo, r, host)?.0)
}
/// [`dispatch`], also returning the environment as the mechanism left it: the
/// build environment overlays SOURCE_DATE_EPOCH, and a caller that runs later
/// mechanisms in the same session must hand them that, as a Python caller's
/// `os.environ` would.
pub fn dispatch_env(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<(Value, Value)> {
    let a = &r["kwargs"];
    let arch = s(a, "arch", "").to_string();
    let build = a["build"]
        .as_str()
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join(format!("build-{arch}")));
    let env = a.get("env").cloned().unwrap_or(json!({}));
    let mut facts = crate::cli_build::NativeFacts {
        inner: host,
        repo,
        build: build.clone(),
        arch: arch.clone(),
        env: env.clone(),
    };
    let mut c = Context {
        host: &mut facts,
        repo,
        build,
        env,
    };
    let result = match r["op"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches("cli_build_helper_")
    {
        "canonize" => canonize(&mut c, a),
        "setup_cache" => setup_cache(&mut c, a),
        "cache_stats" => cache_stats(&mut c, a),
        "refresh_guests" => refresh_guests(&mut c, a),
        "refresh_cpu" => refresh_cpu(&mut c),
        "verify_flags" => verify_flags(&mut c, a),
        "fex_prerequisites" => Ok(json!(prerequisites(repo, &c.env))),
        "cpu_stale" => Ok(json!(newer(repo))),
        "trim" => trim(&mut c),
        "store_gc" => store_gc(&mut c, a),
        "clean" => clean(&mut c),
        "clean_check" => clean_check(&mut c, a),
        "cells_unrecorded" => cells_unrecorded(&mut c),
        "stage_payloads" => stage_payloads(&mut c),
        "environment" => build_environment(&mut c, a),
        "inputs_moved" => inputs_moved(&mut c, a),
        "failure_moved" => failure_moved(&mut c, a),
        "dedup" => dedup(&mut c, a),
        "constants" => Ok(
            json!({"fex_out_of_tree":FEX_OUT_OF_TREE,"cpu_dll":CPU_DLL,"cpu_sources":CPU_SOURCES}),
        ),
        op => Err(Error::new(format!("unknown build helper operation {op}"))),
    }?;
    Ok((result, c.env))
}

#[cfg(test)]
mod clean_tests {
    use super::*;

    struct Run(PathBuf, Vec<Value>);
    impl Host for Run {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            if op == "stage" {
                self.1.push(a);
            }
            Ok(if op == "get_run" { json!({"dir": self.0}) } else { Value::Null })
        }
    }

    /// A path in build.ninja that leads out of the build dir stops the clean before it deletes.
    #[test]
    fn a_clean_build_deletes_nothing_outside_the_build_dir() {
        let dir = tempfile::tempdir().unwrap();
        let (repo, build) = (dir.path(), dir.path().join("build-i386"));
        fs::create_dir_all(build.join("dll")).unwrap();
        fs::create_dir_all(repo.join("src/a.publish")).unwrap();
        fs::write(repo.join("src/a.dll"), "kept").unwrap();
        std::os::unix::fs::symlink(repo.join("src"), build.join("link")).unwrap();
        let mut host = Run(repo.join("run"), vec![]);
        for (out, publish) in [
            ("dll/a.dll", "/tmp/vibeos/src/a.publish"),
            ("dll/a.dll", "../src/a.publish"),
            ("dll/a.dll", "link/a.publish"),
            ("dll/a.dll", "/tmp/vibeos/build-i386"),
            ("dll/a.dll", "dll/.."),
            ("../src/a.dll", "dll/a.publish"),
        ] {
            fs::write(build.join("dll/a.dll"), "MZ").unwrap();
            fs::write(build.join("build.ninja"), format!("build {out}: CUSTOM_COMMAND\n  COMMAND = CARGO_TARGET_DIR=t cargo && t --publish-dir {publish} x\n")).unwrap();
            let mut c = Context { host: &mut host, repo, build: build.clone(), env: json!({}) };
            let e = clean(&mut c).unwrap_err().to_string();
            assert!(e.contains("not inside"), "{out} {publish}: {e}");
            assert!(build.join("dll/a.dll").is_file() && repo.join("src/a.dll").is_file() && repo.join("src/a.publish").is_dir());
        }
    }

    /// A cell, an archive, a spilled recipe with two images, a C image and copies, on a real tree.
    #[test]
    fn a_clean_build_leaves_no_image_and_nothing_that_cargo_makes() {
        let dir = tempfile::tempdir().unwrap();
        let (repo, build) = (dir.path(), dir.path().join("build-i386"));
        let put = |p: &str, text: &str| {
            let p = build.join(p);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        let cargo = "cd /tmp/vibeos/sdk/lib/rust && /usr/bin/cmake -E env CARGO_TARGET_DIR=/tmp/vibeos/t cargo build";
        put("build.ninja", &format!("rule X\n\
            build dll/a/a.dll | ${{cmake_ninja_workdir}}dll/a/a.dll: CUSTOM_COMMAND x\n  COMMAND = {cargo} && t --publish-dir /tmp/vibeos/build-i386/dll/a/CMakeFiles/a.publish /tmp/vibeos/build-i386/dll/a/a.dll\n  DESC = Cargo-linking a\n\
            build sdk/libb_rust.a: CUSTOM_COMMAND\n  COMMAND = {cargo}\n\
            build kbd/one.dll kbd/two.dll | ${{cmake_ninja_workdir}}kbd/one.dll: CUSTOM_COMMAND y\n  COMMAND = /bin/sh /tmp/vibeos/build-i386/CMakeFiles/k.sh 12ab\n\
            build c/c.dll: CUSTOM_COMMAND\n  COMMAND = cc -o c/c.dll\n"));
        put("CMakeFiles/k.sh", &format!("set -e\n\n{cargo}\n"));
        let made = ["dll/a/a.dll", "sdk/libb_rust.a", "kbd/one.dll", "kbd/two.dll"];
        let images = ["c/c.dll", "boot/stripped/12ab-a.dll", "base/copy/a.ime"];
        for p in images {
            put(p, "MZ old");
        }
        let kept = ["c/c.o", "dll/a/a.cell-cache"]; // the latter is cmake's, the cell's spec
        for p in made.iter().chain(&kept).chain(&["dll/a/a.dll.d", "dll/a/CMakeFiles/a.publish/a.dll"]) {
            put(p, "old");
        }
        let mut host = Run(repo.join("run"), vec![]);
        let mut c = Context { host: &mut host, repo, build: build.clone(), env: json!({}) };
        clean(&mut c).unwrap();
        for p in made.iter().chain(&images).chain(&["dll/a/a.dll.d", "dll/a/CMakeFiles/a.publish"]) {
            assert!(!build.join(p).exists(), "{p} was left");
        }
        assert!(kept.iter().all(|p| build.join(p).is_file()));

        // All of it made again but one, which a step put back with its old date.
        let since = 2_000_000_000.;
        let date = |p: &str, t: f64| {
            let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(t);
            fs::File::options().write(true).open(build.join(p)).unwrap().set_modified(t).unwrap();
        };
        for p in made {
            put(p, "new");
            date(p, since + 1.);
        }
        fs::create_dir_all(repo.join("run")).unwrap();
        fs::write(repo.join("run/full.log"), "cell-cache: a.dll hit 12 by x (0.1s)\ncell-cache: one.dll waits for the build in y\n\
            cell-cache: one.dll miss, recorded 34 (2.0s)\ncell-cache: b.dll bypass: VIBEOS_CELL_CACHE=0 (3.0s)\n").unwrap();
        assert_eq!(clean_check(&mut c, &json!({"since": since})).unwrap(), true);
        date("kbd/two.dll", since - 1.);
        assert_eq!(clean_check(&mut c, &json!({"since": since})).unwrap(), false);
        let said = &host.1[host.1.len() - 2..];
        assert_eq!(said[0]["detail"], "2 cells built, 1 restored by the cell cache, 0 files left from before");
        assert_eq!((&said[1]["status"], &said[1]["salient"]), (&json!("fail"), &json!(["kbd/two.dll"])));
        // An image of any step counts, under any name.
        date("kbd/two.dll", since + 1.);
        put("base/copy/a.ime", "MZ");
        date("base/copy/a.ime", since - 1.);
        let mut c = Context { host: &mut host, repo, build: build.clone(), env: json!({}) };
        assert_eq!(clean_check(&mut c, &json!({"since": since})).unwrap(), false);
        assert_eq!(host.1.last().unwrap()["salient"], json!(["base/copy/a.ime"]));

        // Cells the cache did not keep get a stage, by reason; a clean log gets none.
        let mut c = Context {
            host: &mut host,
            repo,
            build: build.clone(),
            env: json!({}),
        };
        assert_eq!(cells_unrecorded(&mut c).unwrap(), 0);
        fs::write(repo.join("run/full.log"), "cell-cache: a.dll miss, not recorded: /t/build/a-1 has no output (0.1s)\n\
            cell-cache: b.dll miss, not recorded: /t/build/b-2 has no output (2.0s)\n\
            cell-cache: c.dll miss, not recorded: an input changed during the build (2.0s)\n\
            cell-cache: d.dll miss, recorded 34 (2.0s)\ncell-cache: e.dll bypass: VIBEOS_CELL_CACHE=0 (3.0s)\n").unwrap();
        assert_eq!(cells_unrecorded(&mut c).unwrap(), 2);
        let said = host.1.last().unwrap();
        assert_eq!(
            (&said["status"], &said["salient"]),
            (&json!("warn"), &json!(["2 x has no output (a.dll)"]))
        );
    }
}
#[cfg(test)]
mod trim_tests {
    use super::*;

    #[derive(Default)]
    struct Rec {
        calls: Vec<(String, Value)>,
    }
    impl Host for Rec {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            self.calls.push((op.into(), a));
            Ok(Value::Null)
        }
    }
    /// One build's trim at `now`: its stage, and whether it announced itself first.
    fn trimmed(repo: &Path, now: f64, free: u64) -> (Value, bool) {
        let mut host = Rec::default();
        let env = json!({"VIBEOS_HOSTLOCK_DIR": repo});
        let mut c = Context { host: &mut host, repo, build: repo.join("build-i386"), env };
        trim_at(&mut c, now, free).unwrap();
        let stage = host.calls.iter().position(|(op, _)| op == "stage").unwrap();
        let said = host.calls[..stage].iter().any(|(_, a)| s(a, "text", "").starts_with("[trim] looking"));
        (host.calls[stage].1.clone(), said)
    }

    #[test]
    fn a_build_trims_every_six_hours_counting_from_one_that_finished() {
        let t = tempfile::tempdir().unwrap();
        let (now, h, plenty) = (crate::trim::now(), 3600.0, u64::MAX);
        let skipped = |(stage, said): &(Value, bool)| {
            assert_eq!(stage["name"], "trim");
            assert!(stage["seconds"].is_number());
            let skip = s(stage, "detail", "").contains("last trim finished at ");
            assert_ne!(skip, *said, "{stage}");
            skip
        };
        // A cargo dir whose fingerprints cannot be read: planning fails, so nothing finished.
        let fp = t.path().join("sdk/lib/rust/target/release/.fingerprint");
        fs::create_dir_all(fp.parent().unwrap()).unwrap();
        fs::create_dir_all(&fp).unwrap();
        fs::set_permissions(&fp, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
        let failed = trimmed(t.path(), now, plenty);
        assert_eq!(failed.0["status"], "warn", "{failed:?}");
        fs::set_permissions(&fp, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();

        assert!(!skipped(&trimmed(t.path(), now + 1.0, plenty)), "the failed one does not count");
        assert!(skipped(&trimmed(t.path(), now + h, plenty)));
        assert!(!skipped(&trimmed(t.path(), now + h, crate::trim::EVERY_BUILD_FREE - 1)), "short disk");
        assert!(skipped(&trimmed(t.path(), now + 6.5 * h, plenty)), "and that one counts");
        assert!(!skipped(&trimmed(t.path(), now + 7.1 * h, plenty)));
    }
}

#[cfg(test)]
mod sticky_tests {
    use super::*;

    #[test]
    fn a_fatal_error_keeps_its_message_body() {
        let cp = json!({"stdout": "", "stderr": "-- Configuring\nCMake Error at dll/win32/wow64cpu/CMakeLists.txt:203 (message):\n  WOW64 E4: SysWOW64 import closure INCOMPLETE\n\n    wow64-closure: UNRESOLVED import usp10.dll (wanted by riched20.dll)\n\n-- Configuring incomplete\n"});
        let e = super::errors(&cp);
        assert!(
            e[0].starts_with("fix: ./vibeos-cli build --arch i386"),
            "{e:?}"
        );
        assert!(
            e[1].contains("CMakeLists.txt:203") && e[1].contains("INCOMPLETE"),
            "{e:?}"
        );
        assert!(e[1].contains("UNRESOLVED import usp10.dll"), "{e:?}");
        let plain = json!({"stdout": "CMake Error: could not find X\n", "stderr": ""});
        assert_eq!(
            super::errors(&plain),
            vec!["CMake Error: could not find X".to_string()]
        );
    }
    /// A canonical build dir whose cache has APITESTS left ON by an earlier build.
    struct Fake {
        calls: Vec<(String, Value)>,
    }
    impl Host for Fake {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            self.calls.push((op.into(), a.clone()));
            Ok(match (op, a["kind"].as_str().unwrap_or("")) {
                ("build_fact", "canonical") => json!(true),
                // canonize now provisions the toolchain link before anything else.
                ("build_fact", "toolchain") => json!(true),
                ("build_fact", "cache_value") => {
                    json!(if a["arguments"]["key"] == "ENABLE_ROSTESTS_APITESTS" { "ON" } else { "OFF" })
                }
                ("build_fact", "wrap") => a["arguments"]["cmd"].clone(),
                ("command", _) => json!({"returncode":0,"stdout":"","stderr":""}),
                _ => Value::Null,
            })
        }
    }
    fn run(reconcile: bool) -> Vec<(String, Value)> {
        let d = std::env::temp_dir().join(format!("sticky-{}-{reconcile}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("build.ninja"), "").unwrap();
        let mut host = Fake { calls: Vec::new() };
        let mut c = Context { host: &mut host, repo: Path::new("/r"), build: d.clone(), env: json!({}) };
        canonize(
            &mut c,
            &json!({"flags":{}, "sticky":[], "values":{},
                    "unrequested_sticky":["ENABLE_ROSTESTS_KMTESTS","ENABLE_ROSTESTS_APITESTS"],
                    "reconcile_sticky":reconcile}),
        )
        .unwrap();
        fs::remove_dir_all(&d).unwrap();
        host.calls
    }
    #[test]
    fn a_carried_sticky_opt_in_is_named_and_the_gate_resets_it() {
        let plain = run(false);
        let warned = plain.iter().find(|(op, a)| op == "stage" && a["name"] == "sticky");
        let warned = warned.expect("a plain build names the carried opt-in");
        assert_eq!(warned.1["status"], "warn");
        assert!(warned.1["detail"].as_str().unwrap().contains("ENABLE_ROSTESTS_APITESTS"));
        assert!(!warned.1["detail"].as_str().unwrap().contains("KMTESTS"), "OFF is not carried");
        assert!(!plain.iter().any(|(op, _)| op == "command"), "a plain build keeps it");

        let gate = run(true);
        let cmd = gate.iter().find(|(op, _)| op == "command").expect("reconfigure");
        assert!(cmd.1["argv"].to_string().contains("-DENABLE_ROSTESTS_APITESTS=OFF"), "{}", cmd.1);
        assert!(!gate.iter().any(|(op, a)| op == "stage" && a["name"] == "sticky"));
    }
    struct Blocked {
        calls: Vec<(String, Value)>,
    }
    impl Host for Blocked {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            self.calls.push((op.into(), a.clone()));
            Ok(match (op, a["kind"].as_str().unwrap_or("")) {
                ("build_fact", "guests_to_refresh") => json!(["win32 (absent)"]),
                ("build_fact", "refresh_blocker") => json!("build i386 first: ./vibeos-cli build --arch i386"),
                _ => Value::Null,
            })
        }
    }
    #[test]
    fn an_unbuildable_wow64_stage_fails_the_build_rather_than_shipping_media_without_guests() {
        let mut host = Blocked { calls: Vec::new() };
        let mut c = Context { host: &mut host, repo: Path::new("/r"), build: "/b".into(), env: json!({}) };
        assert_eq!(refresh_guests(&mut c, &json!({})).unwrap(), json!(false));
        let st = host.calls.iter().find(|(op, a)| op == "stage" && a["name"] == "wow64-guests").unwrap();
        assert_eq!(st.1["status"], "fail");
        let d = st.1["detail"].as_str().unwrap();
        assert!(d.contains("--arch i386") && d.contains("--no-wow64-stage"), "{d}");
        assert!(host.calls.iter().any(|(op, a)| op == "set_run" && a["classification"] == "GUEST_BUILD_FAIL"));
        assert!(!host.calls.iter().any(|(op, _)| op == "command"), "never runs the builder");
    }
}
