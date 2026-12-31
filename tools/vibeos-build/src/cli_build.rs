//! Build command sequencing. Resource adapters keep leases and external tool handles;
//! this module owns stage ordering, early failure, reconciliation and stamping policy.
use crate::{Error, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
pub trait Host {
    fn call(&mut self, op: &str, a: Value) -> Result<Value>;
}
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
pub fn keep_going(args: &Value) -> Vec<String> {
    if args["keep_going"] == true {
        vec!["-k0".into()]
    } else {
        vec![]
    }
}
const PRIME: &[&str] = &["host-tools", "asm", "psdk", "xdk", "bugcodes", "errcodes"];
/// The RPC client headers widl writes beside the modules that include them (`*_c.h`). No PRIME
/// target makes them, and scan_struct_vs_clang compiles C that includes six (dnsapi's and
/// advapi32's), so a headers-only tree could not probe those structs.
/// The ninja target `build --usermode` builds (sdk/cmake/CMakeMacros.cmake).
pub const USERMODE_TARGET: &str = "usermode";
/// The receipt name a `--usermode` build records under (warmth::record's `arch`).
pub const USERMODE_RECEIPT_ARCH: &str = "i386-usermode";
fn client_headers(build_ninja: &str) -> Vec<String> {
    let mut out: Vec<String> = build_ninja
        .lines()
        .filter_map(|l| l.strip_prefix("build ")?.split_once(": CUSTOM_COMMAND"))
        .filter_map(|(outputs, _)| outputs.split(" | ").next())
        .flat_map(str::split_whitespace)
        .filter(|o| o.ends_with("_c.h"))
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}
/// Re-run the SysWOW64 closure that wow64cpu's CMakeLists computed at configure time and
/// recorded in `wow64-closure.snapshot` (argv, then the result, both `@SRC@`-relative). It
/// reads build-i386's binaries, which are not configure inputs, so an i386 rebuild that
/// changes an import or a LoadLibrary literal would otherwise leave this livecd staging the
/// old set (batch 257). Rewriting the snapshot, a configure dependency, re-configures; it is
/// rewritten only when the result differs, or when the closure now fails, so that the
/// re-configure's own FATAL names the missing module.
/// `name` is the set: `wow64-closure` (the live CD's, with its test programs) or
/// `wow64-closure-shipped` (reactos.cab's).
fn wow64_closure_check(b: &mut Build<'_>, name: &str) -> Result<()> {
    let path = b.dir.join(format!("{name}.snapshot"));
    let Ok(text) = std::fs::read_to_string(&path) else {
        // Said, not silent: a gate's restage follows a deferred configure, which records
        // no snapshot, and an absent stage line there read as a missing check.
        return b.stage(
            name,
            "skip",
            "no snapshot: the last configure staged no SysWOW64 set (deferred, or no guests); this configure records one",
            0,
            json!([]),
        );
    };
    let (head, body) = text.split_once('\n').unwrap_or((text.as_str(), ""));
    let Some(argv) = head.strip_prefix("argv\t") else {
        return Err(Error::new(format!("{}: no argv line", path.display())));
    };
    let src = format!("{}/", b.repo.display());
    let argv: Vec<String> = argv.split('\t').map(|a| a.replace("@SRC@/", &src)).collect();
    // Guests are opt-in roots, admitted by `if(EXISTS)` when the snapshot was written
    // (wow64cpu/CMakeLists.txt): a seed configured beside a build-i386-tests carries
    // user32_winetest.exe, and a tree without one drops it. Say that rather than "no
    // longer resolves", which reads as a broken closure; the re-configure drops the root,
    // so the next check is honestly "unchanged".
    let absent: Vec<&str> = argv
        .iter()
        .filter(|a| a.ends_with(".exe") && a.starts_with(&src) && !Path::new(a.as_str()).exists())
        .map(|a| a.strip_prefix(&src).unwrap_or(a))
        .collect();
    if !absent.is_empty() {
        let mut salient: Vec<String> = absent.iter().map(|a| format!("absent: {a}")).collect();
        salient.truncate(12);
        std::fs::write(&path, format!("{head}\n# re-run by build: opt-in root absent\n"))
            .map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
        return b.stage(
            name,
            "warn",
            format!(
                "{} guest root(s) the last configure saw are absent here (opt-in guests drop out; a missing ladder guest is named by the re-configure); re-configuring",
                absent.len()
            ),
            0,
            json!(salient),
        );
    }
    let out = std::process::Command::new("python3")
        .args(&argv)
        .current_dir(b.repo)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| Error::new(format!("wow64-closure: {e}")))?;
    let now = String::from_utf8_lossy(&out.stdout).trim().replace(&src, "@SRC@/");
    let was = body.trim();
    if out.status.success() && now == was {
        let n = now.lines().count();
        return b.stage(name, "ok", format!("unchanged ({n} modules)"), 0, json!([]));
    }
    let mut salient = vec![];
    let detail = if out.status.success() {
        let old: std::collections::BTreeSet<&str> = was.lines().collect();
        let new: std::collections::BTreeSet<&str> = now.lines().collect();
        let file = |l: &&str| l.split('\t').next().unwrap_or("").to_owned();
        salient.extend(new.difference(&old).map(|l| format!("+ {}", file(l))));
        salient.extend(old.difference(&new).map(|l| format!("- {}", file(l))));
        "build-i386 changed the SysWOW64 closure since configure; re-configuring".to_owned()
    } else {
        salient.push(String::from_utf8_lossy(&out.stderr).trim().to_owned());
        "the SysWOW64 closure no longer resolves; re-configuring to report it".to_owned()
    };
    std::fs::write(&path, format!("{head}\n{now}\n# re-run by build: {}\n", if out.status.success() { "changed" } else { "failed" }))
        .map_err(|e| Error::new(format!("{}: {e}", path.display())))?;
    salient.truncate(12);
    b.stage(name, "warn", detail, 0, json!(salient))
}

struct Build<'a> {
    host: &'a mut dyn Host,
    repo: &'a Path,
    dir: PathBuf,
    arch: String,
    args: Value,
    wrapped: bool,
    env: Value,
    /// `-j` cap and ninja timeout: host facts read once by the caller, which owns
    /// the policy dir and environment the tests point elsewhere.
    jobs: Vec<String>,
    /// The caller's environment, which the build mechanisms read their knobs from.
    host_env: Value,
    /// When the previous stage was recorded: each stage's `seconds` is the time since, so a
    /// summary shows where an unchanged build's tail goes (every stage said 0 until
    /// 2026-12-21, and a 13 s tail after build-index had no owner).
    lap: std::time::Instant,
}
impl Build<'_> {
    /// A build mechanism, run in this session against the same host: facts and
    /// external commands still cross it, the stages land on this build's run.
    fn mechanism(&mut self, op: &str, mut kw: Value) -> Result<Value> {
        kw["arch"] = json!(self.arch);
        kw["build"] = json!(self.dir);
        kw["args"] = self.args.clone();
        // An explicit env (cache stats takes the build's) is that call's alone.
        let own = kw.get("env").is_none();
        if own {
            kw["env"] = self.host_env.clone();
        }
        let (result, env) = crate::cli_build_helpers::dispatch_env(
            self.repo,
            &json!({"op":op,"kwargs":kw}),
            self.host,
        )?;
        if own {
            self.host_env = env;
        }
        Ok(result)
    }
    fn helper(&mut self, name: &str, a: Value) -> Result<Value> {
        self.host
            .call("build_helper", json!({"name":name,"arguments":a}))
    }
    fn stage(
        &mut self,
        name: &str,
        status: &str,
        detail: impl Into<String>,
        code: i64,
        salient: Value,
    ) -> Result<()> {
        let seconds = self.lap.elapsed().as_secs_f64();
        self.host.call("stage",json!({"name":name,"status":status,"detail":detail.into(),"exit":code,"seconds":seconds,"salient":salient}))?;
        self.lap = std::time::Instant::now();
        Ok(())
    }
    fn classify(&mut self, cls: &str) -> Result<()> {
        self.host.call("set_run", json!({"classification":cls}))?;
        Ok(())
    }
    fn command(
        &mut self,
        cmd: Vec<String>,
        stage: &str,
        timeout: u64,
        canonical: bool,
    ) -> Result<Value> {
        let cmd = if canonical && self.wrapped {
            strings(&self.helper("wrap", json!({"cmd":cmd}))?)
        } else {
            cmd
        };
        self.host.call("command",json!({"argv":cmd,"cwd":if canonical{self.dir.clone()}else{self.repo.to_owned()},"env":self.env,"stage":stage,"timeout":timeout,
            // A build's budget is an idle-host one: under fleet load ninja is slow, not hung.
            "load_scaled":true}))
    }
    fn fail_command(&mut self, name: &str, cp: &Value, detail: &str) -> Result<()> {
        let classified = self.helper(
            "classify",
            json!({"stdout":cp["stdout"],"stderr":cp["stderr"],"rc":cp["returncode"]}),
        )?;
        let cls = classified[0].as_str().unwrap_or("BUILD_FAIL");
        self.classify(cls)?;
        let salient = if classified[1].as_array().is_some_and(|s| !s.is_empty()) {
            classified[1].clone()
        } else {
            json!(["see full log"])
        };
        self.stage(
            name,
            "fail",
            if detail.is_empty() {
                cls.into()
            } else {
                format!("{detail} ({cls})")
            },
            cp["returncode"].as_i64().unwrap_or(1),
            salient,
        )
    }
    fn finish(&mut self) -> Result<Value> {
        self.host.call("finalize", json!({}))
    }
    fn ninja(
        &mut self,
        targets: Vec<String>,
        stage: &str,
        timeout: u64,
        keep: bool,
    ) -> Result<Value> {
        let mut cmd = vec!["ninja".into()];
        cmd.extend(self.jobs.iter().cloned());
        if keep {
            cmd.extend(keep_going(&self.args));
        }
        cmd.extend(targets);
        self.command(cmd, stage, timeout, true)
    }
}
impl Build<'_> {
    /// Size the disk hold from what ninja is about to run, before it writes anything. A dry run
    /// plans every step a restat might still spare, so it counts high, not low. Like the
    /// noop-check below it reads a manifest without the regenerate edge, or `-n` would stop
    /// there. Without a count the build holds the whole budget.
    fn size_disk_hold(&mut self, targets: &[String]) -> Result<()> {
        let copy = self.dir.join("CMakeFiles/disk-plan.ninja");
        let stripped = std::fs::read_to_string(self.dir.join("build.ninja"))
            .ok()
            .and_then(|text| crate::build_policy::without_regen_edge(&text));
        let mut steps = None;
        if let Some(text) = stripped {
            std::fs::write(&copy, text)?;
            let mut dry: Vec<String> =
                ["ninja", "-f", "CMakeFiles/disk-plan.ninja", "-n"].map(str::to_owned).into();
            dry.extend(targets.iter().cloned());
            let cp = self.command(dry, "disk-plan", 900, true);
            let _ = std::fs::remove_file(&copy);
            let cp = cp?;
            let out = s(&cp, "stdout", "");
            if cp["returncode"] == 0 {
                steps = if out.lines().any(|l| l.trim_end() == "ninja: no work to do.") {
                    Some(0)
                } else {
                    crate::diskspace::ninja_progress(out).map(|(_, total)| total)
                };
            }
        }
        self.host.call("build_reservation_size", json!({"steps": steps}))?;
        Ok(())
    }
}
/// Whether the main targets need a second ninja after the optional passes. Skipping takes
/// positive evidence: every optional pass said it had no work. Not .ninja_log mtimes: an
/// edge that ran and left an old mtime on its output logs that old mtime, and an unreadable
/// log would read as "nothing rewritten". Output without ninja's line (cut off, empty)
/// counts as work. Deferred x86-64 guests need the pass ahead of their restage.
fn needs_reaffirm(deferred_guests: bool, optional_output: &[String]) -> bool {
    deferred_guests
        || optional_output
            .iter()
            .any(|out| !out.lines().any(|l| l.trim_end() == "ninja: no work to do."))
}

#[cfg(test)]
mod reaffirm_tests {
    use super::needs_reaffirm;

    #[test]
    fn only_optional_passes_that_all_had_no_work_skip_the_reaffirm() {
        let idle = "[0/2] Re-checking globbed directories...\nninja: no work to do.\n".to_owned();
        let built = "[1/2] Cargo-linking ntkrnlmp.exe\n[2/2] Linking\n".to_owned();
        assert!(!needs_reaffirm(false, &[]), "no optional target");
        assert!(!needs_reaffirm(false, &[idle.clone(), idle.clone()]));
        assert!(needs_reaffirm(false, &[idle.clone(), built]), "one pass rebuilt something");
        assert!(needs_reaffirm(true, &[]), "deferred guests");
        assert!(needs_reaffirm(true, &[idle]), "deferred guests");
        assert!(needs_reaffirm(false, &[String::new()]), "no output is no evidence");
        assert!(needs_reaffirm(false, &["note: ninja: no work to do. (quoted)".into()]));
    }
}

/// The cmake options a build's arguments set: `(on or off, on or left alone, text)`.
fn cmake_options(args: &Value) -> (Value, [(&'static str, &'static str); 2], Value) {
    let flags = json!({"VIBEOS_LOCKDEP":args["lockdep"]==true,"VIBEOS_CSWITCHDEP":args["cswitchdep"]==true,"VIBEOS_UP_DEFAULT_BOOT":args["up_kernel"]==true,"VIBEOS_PIC_HAL":args["hal_pic"]==true,"VIBEOS_ATA_STACK":args["ata_stack"]==true,"ENABLE_ROSTESTS":args["rostests"]==true,"VIBEOS_WINETEST_SWEEP":args["winetest_sweep"]==true,"VIBEOS_WOW64_NO_STAGE":args["no_wow64_stage"]==true});
    let sticky = [
        ("ENABLE_ROSTESTS_KMTESTS", "kmtests"),
        ("ENABLE_ROSTESTS_APITESTS", "apitests"),
    ];
    let values = json!({"VIBEOS_WINETEST_SKIP":s(args,"winetest_skip","").trim(),"VIBEOS_WINETEST_ONLY":s(args,"winetest_only","").trim(),"ROSTESTS_WINETESTS":winetest_suites(&s(args,"winetests",""))});
    (flags, sticky, values)
}

/// Whether `args` ask for something that `build` is not: an option it is not configured with, or
/// one to turn off by `--reconcile-sticky`. An option that it has and they do not name is no
/// reason to configure: what it adds does no harm to the headers.
pub(crate) fn asks_for_more(build: &Path, args: &Value) -> bool {
    let (flags, sticky, values) = cmake_options(args);
    let has = |key: &str, want: &str| crate::build_policy::cmake_value(build, key) == want;
    let on = |v: &Value| v == true;
    flags.as_object().into_iter().flatten().any(|(k, v)| on(v) && !has(k, "ON"))
        || sticky.iter().any(|(k, arg)| {
            if on(&args[*arg]) { !has(k, "ON") } else { on(&args["reconcile_sticky"]) && has(k, "ON") }
        })
        || values.as_object().into_iter().flatten()
            .any(|(k, v)| v.as_str().is_some_and(|v| !v.is_empty() && !has(k, v)))
}

pub fn locked(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let args = a["args"].clone();
    let arch = s(a, "arch", "").to_owned();
    crate::arch(&arch)?;
    if args["hal_pic"] == true {
        return Err(
            "--hal-pic built the i386 kernel's PIC HAL, and the i386 kernel is gone".into(),
        );
    }
    let dir = a["build_dir"]
        .as_str()
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join(format!("build-{arch}")));
    let mut b = Build {
        host,
        repo,
        dir,
        arch,
        args: args.clone(),
        wrapped: false,
        env: Value::Null,
        jobs: strings(&a["ninja_jobs"]),
        host_env: a["host_env"].clone(),
        lap: std::time::Instant::now(),
    };
    let cfg = &a["cfg"];
    let cold = a["cold"] == true;
    let headers = args["headers_only"] == true;
    let tests = args["test_tree"] == true;
    // Both partial builds skip everything that serves media: payload staging, WoW64 guests,
    // the arm64 CPU, and (after ninja-prime) the livecd pass and its stamp.
    let partial = headers || tests;
    // `--usermode` (i386 only): the `usermode` target (vibeos_add_usermode_target in
    // sdk/cmake/CMakeMacros.cmake) in place of livecd. Everything amd64's SysWOW64, the
    // ladder, the system32 twins and arm64's FEX staging read from build-i386, and no kernel,
    // HAL, driver, boot loader or boot media.
    let usermode = args["usermode"] == true;
    let artifact_env = &a["artifact_env"];
    // The tree `git add -A` would commit; None when git cannot say (never fatal here).
    let name = if tests { crate::warmth::test_tree_name } else { crate::warmth::worktree_tree };
    let start = match name(b.repo) {
        Ok(tree) => json!(tree),
        Err(e) => {
            eprintln!("[build] the source tree has no name: {e}");
            Value::Null
        }
    };
    b.helper("failure_hook", json!({"tree":start}))?;
    let iso = crate::cli_build_checks::isolation_verdict(b.repo, &b.dir);
    if iso["ok"] != true {
        let st = &iso["stage"];
        let (name, status, detail) = (s(st, "name", ""), s(st, "status", ""), s(st, "detail", ""));
        b.stage(name, status, detail, 0, st["salient"].clone())?;
        b.classify(s(&iso, "classification", ""))?;
        return b.finish();
    }
    let (flags, sticky_flags, values) = cmake_options(&args);
    let sticky = sticky_flags
        .into_iter()
        .filter(|(_, k)| args[*k] == true)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();
    let unrequested_sticky = sticky_flags
        .into_iter()
        .filter(|(_, k)| args[*k] != true)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();
    let wrapped = b.mechanism(
        "canonize",
        json!({"flags":flags,"sticky":sticky,"values":values,
               "unrequested_sticky":unrequested_sticky,"reconcile_sticky":args["reconcile_sticky"]==true}),
    )?;
    if wrapped.is_null() {
        return b.finish();
    }
    b.wrapped = wrapped == true;
    let mut stamped = json!([]);
    if !partial {
        let mut options = crate::build_policy::storage_options(
            &b.dir,
            &args["rust_storage_shards"],
            &args["rust_body_shards"],
        )?;
        let active = artifact_env.is_object();
        let state = b.host.call("get_run", json!({}))?;
        for (key, val) in [
            (
                "VIBEOS_ARTIFACT_STORE_MODE",
                if active { "ON".into() } else { "OFF".into() },
            ),
            (
                "VIBEOS_ARTIFACT_STORE_ROOT",
                if active {
                    s(&args, "artifact_store", "").into()
                } else {
                    String::new()
                },
            ),
            (
                "VIBEOS_ARTIFACT_VERIFY_NONCE",
                if active && args["artifact_store_verify"] == true {
                    s(&state, "dir", "").into()
                } else {
                    String::new()
                },
            ),
        ] {
            if crate::build_policy::cmake_value(&b.dir, key) != val {
                options.push(format!("-D{key}={val}"));
            }
        }
        if !options.is_empty() {
            let mut cmd = vec!["cmake".into()];
            cmd.extend(options);
            cmd.push(".".into());
            let cp = b.command(cmd, "storage-config", 600, true)?;
            if cp["returncode"] != 0 {
                b.classify("CMAKE_CONFIGURE_FAIL")?;
                b.stage(
                    "storage-config",
                    "fail",
                    "",
                    cp["returncode"].as_i64().unwrap_or(1),
                    json!([]),
                )?;
                return b.finish();
            }
        }
        // Payloads ride boot media; a user-mode build makes none.
        if !usermode {
            stamped = b.mechanism("stage_payloads", json!({}))?;
            if stamped.is_null() {
                return b.finish();
            }
        }
    }
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0., |t| t.as_secs_f64());
    if cold {
        b.mechanism("clean", json!({}))?;
        if artifact_env.is_object() {
            b.helper(
                "retire_build_refs",
                json!({"supervisor":artifact_env["VIBEOS_ARTIFACT_SUPERVISOR"]}),
            )?;
        }
    }
    // The adapter returns a complete environment. It reuses the existing native
    // cache policy and broker; the broker remains the only admission authority.
    let setup = b.mechanism(
        "environment",
        json!({"wrapped":b.wrapped,"artifact_env":artifact_env}),
    )?;
    if setup.is_null() {
        return b.finish();
    }
    b.env = setup["env"].clone();
    // A verifying body-store session only sees requests that reach Cargo, and a cell hit would
    // skip it. A plain clean build may take hits: their key covers every input. `repro verify`
    // must not, and passes VIBEOS_CELL_CACHE=0 itself.
    if args["artifact_store_verify"] == true {
        b.env["VIBEOS_CELL_CACHE"] = json!("0");
    }
    let cache = setup["cache"].clone();
    let caching = setup["caching"] == true;
    let mut deferred = vec![];
    // arm64 under VIBEOS_FEX=1 stages the same guests, so it refreshes them too: it used to
    // stage whatever build-fex-hello/ held, and an arm64 `smoke --ladder` graded a fault32.exe
    // two days older than Fault32.c. Its x86-64 guests link build-amd64's importlibs, which
    // an arm64 ninja never makes, so a deferral there stays deferred (and the ladder then
    // refuses those guests as stale, which names the fix).
    let stages_guests = b.arch == "amd64"
        || (b.arch == "arm64" && std::env::var("VIBEOS_FEX").as_deref() == Ok("1"));
    if stages_guests && !partial && args["no_wow64_stage"] != true {
        let r = b.mechanism("refresh_guests", json!({"stage":"wow64-guests"}))?;
        if r == false {
            return b.finish();
        }
        if b.arch == "amd64" {
            deferred = strings(&r);
        }
    }
    if b.arch == "amd64" && !partial && args["no_wow64_stage"] != true {
        b.stage("prepare", "ok", "source tree name, options, payloads, environment", 0, json!([]))?;
        for name in ["wow64-closure", "wow64-closure-shipped"] {
            wow64_closure_check(&mut b, name)?;
        }
    }
    if b.arch == "arm64" && !partial && b.mechanism("refresh_cpu", json!({}))? != true {
        return b.finish();
    }
    // VIBEOS_BUILD_TIMEOUT (default 3600 s) is the budget for EVERY ninja stage. prime,
    // reaffirm and restage each had a literal 1800 s that no override could reach. An amd64
    // build died at ninja-prime's 1800 s (upstream-sync, 20261208-080817-z53eL1-build-amd64);
    // a rerun of the same stage took 22 s.
    let timeout = a["ninja_timeout"].as_u64().ok_or("invalid ninja timeout")?;
    // A test tree builds ONLY its suites' own closure, and skips ninja-prime: prime links Rust
    // cells (genincdata...), and the link engine reads the canonical build-<arch>
    // (reactos-link's build_dir), not this one. A Wine suite's closure has no link cell; its
    // CRT staticlibs build with target dirs inside the test tree.
    if tests {
        let targets = test_tree_targets(&s(&args, "winetests", ""), args["apitests"] == true);
        let cp = b.ninja(targets.clone(), "ninja-tests", timeout, false)?;
        if cp["returncode"] != 0 {
            b.fail_command("ninja-tests", &cp, "")?;
            return b.finish();
        }
        b.stage("ninja-tests", "ok", targets.join("+"), 0, json!([]))?;
        // What a payload checks before staging from this dir: the source tree the suites
        // were built from (crate::warmth::test_tree_name, taken before the build started) and
        // which suites. Any later source change makes it stale; the payload refuses then.
        if let Some(tree) = start.as_str() {
            std::fs::write(
                b.dir.join(TEST_TREE_STAMP),
                json!({"tree": tree, "suites": winetest_suites(&s(&args, "winetests", ""))})
                    .to_string(),
            )?;
        } else {
            b.stage("test-tree", "fail", "git could not name the source tree to stamp", 1, json!([]))?;
            return b.finish();
        }
        b.stage(
            "test-tree",
            "warn",
            format!("partial build in {}; no boot media or stamp", b.dir.display()),
            0,
            json!([]),
        )?;
        return b.finish();
    }
    let mut prime: Vec<String> = PRIME.iter().map(|s| s.to_string()).collect();
    if headers {
        let ninja = std::fs::read_to_string(b.dir.join("build.ninja")).unwrap_or_default();
        prime.splice(0..0, client_headers(&ninja));
    }
    let cp = b.ninja(
        prime,
        "ninja-prime",
        timeout,
        false,
    )?;
    if cp["returncode"] != 0 {
        b.fail_command("ninja-prime", &cp, "")?;
        return b.finish();
    }
    b.stage("ninja-prime", "ok", "generated headers", 0, json!([]))?;
    if headers {
        b.host
            .call("set_run", json!({"extra":{"partial":"headers-only"}}))?;
        b.stage(
            "headers-only",
            "warn",
            "partial build; no boot media or stamp",
            0,
            json!([]),
        )?;
        return b.finish();
    }
    if usermode {
        b.size_disk_hold(&[USERMODE_TARGET.into()])?;
        let cp = b.ninja(vec![USERMODE_TARGET.into()], "ninja-usermode", timeout, false)?;
        if cp["returncode"] != 0 {
            b.fail_command("ninja-usermode", &cp, "")?;
            return b.finish();
        }
        b.stage("ninja-usermode", "ok", USERMODE_TARGET, 0, json!([]))?;
        b.host
            .call("set_run", json!({"extra":{"partial":"usermode"}}))?;
        // A receipt under its own name (`<tree>.i386-usermode.json`): a `build_arch: i386`
        // payload stages exactly the user-mode programs this built, so payload_build
        // accepts it, while every reader of `.i386.json` (warmth, land) still means a
        // full build. Same inputs-moved guard as the full flow: a tree edited mid-build
        // gets no receipt.
        let moved = b.mechanism("inputs_moved", json!({"tree":start}))?;
        if moved.as_array().is_some_and(|s| !s.is_empty()) {
            b.classify("BUILD_INPUTS_MOVED")?;
            let paths = strings(&moved);
            b.stage("inputs-moved","fail",format!("{} build input(s) changed while this build ran; no receipt written. Rebuild.",paths.len()),0,json!(paths.into_iter().take(8).collect::<Vec<_>>()))?;
            return b.finish();
        }
        match crate::warmth::record(b.repo, USERMODE_RECEIPT_ARCH, crate::trim::now()) {
            Ok(tree) => b.stage("warm-receipt", "ok", format!("{USERMODE_RECEIPT_ARCH} tree {}", tree.chars().take(12).collect::<String>()), 0, json!([]))?,
            Err(error) => b.stage("warm-receipt", "warn", format!("not recorded: {error}"), 0, json!([]))?,
        }
        b.stage(
            "usermode",
            "warn",
            "user mode only: no kernel, boot media or stamp (amd64/arm64 stage SysWOW64 from it)",
            0,
            json!([]),
        )?;
        return b.finish();
    }
    let cp = b.command(
        vec!["ninja".into(), "-t".into(), "cleandead".into()],
        "ninja-cleandead",
        300,
        true,
    )?;
    if cp["returncode"] != 0 {
        b.fail_command("cleandead", &cp, "ninja -t cleandead failed")?;
        return b.finish();
    }
    let re = regex::Regex::new(r"(\d+) files?\.")?;
    let n = re
        .captures(s(&cp, "stdout", ""))
        .map(|m| m[1].to_string())
        .unwrap_or("?".into());
    b.stage(
        "cleandead",
        "ok",
        format!("{n} dead output(s) removed"),
        0,
        json!([]),
    )?;
    let mut targets = strings(&cfg["ninja_targets"]);
    for t in strings(&args["extra_target"]) {
        if !targets.contains(&t) {
            targets.push(t)
        }
    }
    // Every link a shipped image carries, not just livecd's: bootcd's setup programs
    // (reactos.exe, usetup.exe, setuplib.dll, fdebug.exe) are outside the livecd target, so a
    // built tree never had their depfiles and port_audit could not say what they link.
    match shipped_image_links(&b.dir, &targets) {
        Ok(links) => {
            let extra: Vec<String> = links.into_iter().filter(|l| !targets.contains(l)).collect();
            b.host.call("log", json!({"header": "image-links", "text": format!(
                "{} link(s) a shipped image carries outside the targets:\n{}", extra.len(), extra.join("\n"))}))?;
            targets.extend(extra);
        }
        Err(e) => {
            b.stage("targets", "fail", e, 0, json!([]))?;
            return b.finish();
        }
    }
    if targets.iter().any(|t| t.is_empty() || t.starts_with('-')) {
        b.stage(
            "targets",
            "fail",
            "invalid extra Ninja target",
            0,
            json!([]),
        )?;
        return b.finish();
    }
    let cohab = strings(&b.helper("cohab_rels", json!({}))?)
        .into_iter()
        .filter(|r| !targets.contains(r))
        .collect::<Vec<_>>();
    if !cohab.is_empty() {
        b.host.call("log",json!({"header":"cohab","text":format!("force-building the boot-manifest set (self-heal):\n{}",cohab.join("\n"))}))?;
    }
    let mut full_targets = targets.clone();
    full_targets.extend(cohab.clone());
    b.size_disk_hold(&full_targets)?;
    let cp = b.ninja(full_targets.clone(), "ninja", timeout, true)?;
    if cp["returncode"] != 0 {
        b.fail_command("ninja", &cp, "")?;
        return b.finish();
    }
    b.stage("ninja", "ok", targets.join("+"), 0, json!([]))?;
    if b.mechanism("verify_flags", json!({}))? != true {
        return b.finish();
    }
    let mut optional_output: Vec<String> = Vec::new();
    for target in strings(&cfg["ninja_targets_optional"]) {
        let cp = b.ninja(
            vec![target.clone()],
            &format!("ninja-optional:{target}"),
            900,
            false,
        )?;
        let name = format!("opt:{target}");
        if cp["returncode"] == 0 {
            b.stage(&name, "ok", "", 0, json!([]))?;
            optional_output.push(s(&cp, "stdout", "").to_owned());
            continue;
        }
        let blob = format!("{}{}", s(&cp, "stdout", ""), s(&cp, "stderr", ""));
        if blob.to_lowercase().contains("unknown target") {
            b.stage(&name, "skip", "absent from ninja graph", 0, json!([]))?;
            continue;
        }
        b.fail_command(
            &name,
            &cp,
            "optional target FAILED to build — not absent, broken",
        )?;
        return b.finish();
    }
    // The re-affirm relinks what an optional pass's shared cells re-emitted after the main
    // pass (98a6588e396: `ninja ntkrnlmp` rebuilt libkernel_rust.a under a finished
    // ntoskrnl.exe). When none of them had work, a re-affirm is a second full no-op ninja:
    // 3.4 s of an unchanged i386 build, which has no optional targets at all (2026-12-21).
    let reaffirm = needs_reaffirm(!deferred.is_empty(), &optional_output);
    if !reaffirm {
        b.stage(
            "ninja-reaffirm",
            "ok",
            "skipped — no optional pass had work to do",
            0,
            json!([]),
        )?;
    }
    if reaffirm {
    // What the re-affirm rewrote comes from .ninja_log (build_policy::ninja_log_edges), not
    // from its progress lines, which also count the output-less utility edges (livecd
    // packaging) that run on every invocation, so an idle tree could never read no-op.
    let ninja_log = b.dir.join(".ninja_log");
    let since_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let cp = b.ninja(full_targets.clone(), "ninja-reaffirm", timeout, true)?;
    if cp["returncode"] != 0 {
        b.fail_command(
            "ninja-reaffirm",
            &cp,
            "relink after the optional passes failed",
        )?;
        return b.finish();
    }
    let log = std::fs::read_to_string(&ninja_log).unwrap_or_default();
    let relinked = crate::build_policy::ninja_log_edges(&log, &b.dir, since_ns);
    // Progress lines that rewrote no file: utility edges, and cmake's own regeneration.
    let always_run = crate::build_policy::ninja_work(s(&cp, "stdout", ""))?.saturating_sub(relinked);
    let relinked = relinked as u64;
    if !deferred.is_empty() {
        let r = b.mechanism("refresh_guests", json!({"stage":"wow64-guests-x64"}))?;
        if r != true {
            let state = b.host.call("get_run", json!({}))?;
            if s(&state, "classification", "").is_empty() {
                b.classify("GUEST_BUILD_FAIL")?;
                b.stage(
                    "wow64-guests-x64",
                    "fail",
                    format!(
                        "x86-64 guests still unbuildable after the first ninja: {}",
                        deferred.join(", ")
                    ),
                    0,
                    json!([]),
                )?;
            }
            return b.finish();
        }
        let cp = b.ninja(full_targets.clone(), "ninja-restage", timeout, true)?;
        if cp["returncode"] != 0 {
            b.fail_command(
                "ninja-restage",
                &cp,
                "restaging the deferred x86-64 guests failed",
            )?;
            return b.finish();
        }
        b.stage("ninja-restage", "ok", "x86-64 guests staged", 0, json!([]))?;
    }
    b.stage(
        "ninja-reaffirm",
        "ok",
        if relinked > 0 {
            format!("relinked {relinked} target(s) invalidated by the optional passes")
        } else if always_run > 0 {
            format!("no-op — optional passes invalidated nothing ({always_run} edge(s) ran that rewrote no file, e.g. livecd packaging)")
        } else {
            "no-op — optional passes invalidated nothing".into()
        },
        0,
        json!([]),
    )?;
    }
    // A build that has just finished must have nothing left to do. A target that is never up
    // to date (an absolute-path depfile, an output rewritten every run, a timestamp from the
    // future) otherwise costs every later build its rebuild in silence: 2bfd14cfd1c's widl
    // depfile relinked 182 targets per build, twice, for a day before anyone asked why.
    // First the regenerate, for REAL: `-n` cannot run VerifyGlobs, so only an actual pass can
    // say whether CMake would re-run. It is exactly what the next build would do first.
    let regen = vec!["ninja".to_owned(), "-d".into(), "explain".into(), "build.ninja".into()];
    let cp = b.command(regen, "noop-check", 900, true)?;
    if cp["returncode"] != 0 {
        b.fail_command("noop-check", &cp, "ninja build.ninja over the built tree failed")?;
        return b.finish();
    }
    if let Some(reasons) =
        crate::build_policy::regen_reasons(s(&cp, "stdout", ""), s(&cp, "stderr", ""))
    {
        b.classify("NOT_CONVERGED")?;
        let salient: Vec<String> =
            reasons.iter().take(20).map(|r| format!("ninja explain: {r}")).collect();
        b.stage(
            "noop-check",
            "fail",
            "CMake re-ran on an unchanged, just-built tree: a configure input is never up to \
             date (ninja's reasons below)",
            0,
            json!(salient),
        )?;
        return b.finish();
    }
    // Then the targets, dry, through a copy of the manifest WITHOUT its regenerate edge.
    // `-n` cannot run VerifyGlobs, so on the real manifest it always plans "Re-running
    // CMake", and ninja stops at a planned manifest rebuild: it never got as far as the
    // targets, and this check passed while rshell's POST_BUILD copy ran on every build.
    let manifest = b.dir.join("build.ninja");
    let text = std::fs::read_to_string(&manifest)
        .map_err(|e| Error::new(format!("noop-check: {}: {e}", manifest.display())))?;
    let stripped = crate::build_policy::without_regen_edge(&text).ok_or_else(|| {
        Error::new("noop-check: build.ninja has no `build build.ninja` regenerate edge")
    })?;
    let copy = b.dir.join("CMakeFiles/noop-check.ninja");
    std::fs::write(&copy, stripped)?;
    let mut dry = vec![
        "ninja".to_owned(),
        "-f".into(),
        "CMakeFiles/noop-check.ninja".into(),
        "-n".into(),
        "-d".into(),
        "explain".into(),
    ];
    dry.extend(full_targets.iter().cloned());
    let cp = b.command(dry, "noop-check", 900, true);
    let _ = std::fs::remove_file(&copy);
    let cp = cp?;
    if cp["returncode"] != 0 {
        b.fail_command("noop-check", &cp, "ninja -n over the built tree failed")?;
        return b.finish();
    }
    let (edges, reasons) =
        crate::build_policy::dry_run_work(s(&cp, "stdout", ""), s(&cp, "stderr", ""));
    if !edges.is_empty() && crate::build_policy::utility_only(&reasons) {
        let salient: Vec<String> = reasons.iter().take(20).map(|r| format!("ninja explain: {r}")).collect();
        b.stage(
            "noop-check",
            "ok",
            format!(
                "a rebuild would run only {} always-run utility edge(s) (by design)",
                edges.len()
            ),
            0,
            json!(salient),
        )?;
    } else if !edges.is_empty() {
        b.classify("NOT_CONVERGED")?;
        let mut salient: Vec<String> =
            edges.iter().take(20).map(|e| format!("would run: {e}")).collect();
        salient.extend(reasons.iter().take(20).map(|r| format!("ninja explain: {r}")));
        let detail = format!(
            "an unchanged tree would rebuild {} edge(s) right after this build: something is \
             never up to date (ninja's reasons below)",
            edges.len()
        );
        b.stage("noop-check", "fail", detail, 0, json!(salient))?;
        return b.finish();
    } else {
        b.stage("noop-check", "ok", "a rebuild would do nothing", 0, json!([]))?;
    }
    let mut roots = vec!["build.ninja".to_owned()];
    roots.extend(PRIME.iter().map(|s| s.to_string()));
    roots.extend(full_targets);
    roots.extend(strings(&cfg["ninja_targets_optional"]));
    roots.extend(strings(
        &b.helper("payload_roots", json!({"stamped":stamped}))?,
    ));
    let prune = b.helper(
        "prune",
        json!({"roots":roots,"optional":cfg["ninja_targets_optional"]}),
    )?;
    if prune["error"].is_string() {
        b.classify("BUILD_FAIL")?;
        b.stage(
            "closure-prune",
            "fail",
            format!(
                "cannot resolve root(s) in build.ninja: {}",
                s(&prune, "error", "")
            ),
            0,
            json!([]),
        )?;
        return b.finish();
    }
    let victims = strings(&prune["victims"]);
    if !victims.is_empty() {
        b.host.call(
            "log",
            json!({"header":"closure-prune","text":victims.join("\n")}),
        )?;
    }
    b.stage(
        "closure-prune",
        "ok",
        format!("{} output(s) outside the closure removed", victims.len()),
        0,
        json!([]),
    )?;
    if caching {
        let env = b.env.clone();
        b.mechanism(
            "cache_stats",
            json!({"cache":cache,"env":env,"wrapped":b.wrapped}),
        )?;
    }
    if cfg["needs_mkramdisk"] == true {
        let ramdisk = repo.join("qemu/ramdisk.img");
        let mut refresh = ramdisk.is_file() && !cold;
        let mut cmd = vec![
            "bash".into(),
            repo.join("qemu/mkramdisk.sh")
                .to_string_lossy()
                .into_owned(),
        ];
        if refresh {
            cmd.push("--refresh".into())
        }
        if args["up_kernel"] == true {
            cmd.push("--up".into())
        }
        // Deliberately use the ambient environment here, as the original staging path did.
        let env = b.env.clone();
        b.env = Value::Null;
        let mut cp = b.command(cmd.clone(), "mkramdisk", 900, false)?;
        if cp["returncode"] != 0
            && refresh
            && format!("{}{}", s(&cp, "stdout", ""), s(&cp, "stderr", "")).contains("Disk full")
        {
            b.stage(
                "mkramdisk-refresh",
                "warn",
                "refresh hit Disk full on a stale image; recreating it",
                cp["returncode"].as_i64().unwrap_or(1),
                json!([]),
            )?;
            for p in [ramdisk, repo.join("qemu/ramdisk.payloads")] {
                match std::fs::remove_file(p) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }
            refresh = false;
            cmd.retain(|s| s != "--refresh");
            cp = b.command(cmd, "mkramdisk", 900, false)?;
        }
        b.env = env;
        if cp["returncode"] != 0 {
            b.classify("RESTAGE_FAIL")?;
            let lines = s(&cp, "stderr", "")
                .lines()
                .rev()
                .take(3)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>();
            b.stage(
                "mkramdisk",
                "fail",
                "ramdisk re-stage",
                cp["returncode"].as_i64().unwrap_or(1),
                json!(lines),
            )?;
            return b.finish();
        }
        b.stage(
            "mkramdisk",
            "ok",
            if refresh { "--refresh" } else { "full" },
            0,
            json!([]),
        )?;
    }
    b.mechanism("cells_unrecorded", json!({}))?;
    if cold && !partial && b.mechanism("clean_check", json!({"since": since}))? != true {
        return b.finish();
    }
    if args["no_check"] == true {
        b.stage(
            "binary-lints",
            "skip",
            "--no-check: the caller's own lint lane (gate/land) runs them",
            0,
            json!([]),
        )?;
    } else {
        b.helper("binary_lints", json!({"strict":args["strict"]==true}))?;
        // Each lint adds its own stage, without a time: they run as one. Until 2026-12-27 theirs
        // was counted as `build-index`, a quarter of all build time.
        b.stage("binary-lints", "ok", "the time of all lints on built files", 0, json!([]))?;
    }
    let index = repo.join("qemu/build-index.sh");
    if index.is_file() {
        let env = b.env.clone();
        b.env = Value::Null;
        let cp = b.command(
            vec![
                "bash".into(),
                index.to_string_lossy().into_owned(),
                b.arch.clone(),
            ],
            "build-index",
            300,
            false,
        )?;
        b.env = env;
        b.stage(
            "build-index",
            if cp["returncode"] == 0 { "ok" } else { "warn" },
            "",
            cp["returncode"].as_i64().unwrap_or(1),
            json!([]),
        )?;
    }
    if args["check"] == true {
        b.helper("source_lints", json!({}))?;
    }
    let moved = b.mechanism("inputs_moved", json!({"tree":start}))?;
    if moved.as_array().is_some_and(|s| !s.is_empty()) {
        b.classify("BUILD_INPUTS_MOVED")?;
        let paths = strings(&moved);
        b.stage("inputs-moved","fail",format!("{} build input(s) changed while this build ran, so it built neither tree; no stamp or warm receipt written. Rebuild.",paths.len()),0,json!(paths.into_iter().take(8).collect::<Vec<_>>()))?;
        return b.finish();
    }
    let makes_media = !s(cfg, "boot_media_rel", "").is_empty();
    if !makes_media {
        // An image from when this arch still booted would pass for this build's.
        for iso in ["livecd.iso", "bootcd.iso"] {
            match std::fs::remove_file(b.dir.join(iso)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
    b.helper("stamp", json!({"cold":cold}))?;
    b.stage(
        "stamp",
        "ok",
        if cold { "cold" } else { "warm" },
        0,
        json!([]),
    )?;
    let st = b.helper("staleness", json!({}))?;
    if st["media_missing"] == true || st["stale"] == true {
        b.classify("BUILD_INCOMPLETE")?;
        b.stage(
            "artifact-check",
            "fail",
            "boot media missing or stale after a 'successful' build",
            0,
            json!(strings(&st["reasons"])
                .into_iter()
                .take(4)
                .collect::<Vec<_>>()),
        )?;
        return b.finish();
    }
    b.stage(
        "artifact-check",
        "ok",
        if makes_media {
            "media present + fresh"
        } else {
            "build fresh; this arch makes no boot media"
        },
        0,
        json!([]),
    )?;
    let receipt = match crate::warmth::record(b.repo, &b.arch, crate::trim::now()) {
        Ok(tree) => json!({"tree": tree}),
        Err(error) => json!({"error": error.to_string()}),
    };
    if let Some(tree) = receipt["tree"].as_str() {
        b.stage(
            "warm-receipt",
            "ok",
            format!("tree {}", tree.chars().take(12).collect::<String>()),
            0,
            json!([]),
        )?;
    } else {
        b.stage(
            "warm-receipt",
            "warn",
            format!("not recorded: {}", s(&receipt, "error", "unknown error")),
            0,
            json!([]),
        )?;
    }
    // Trim reports its outcome as a stage of THIS run, so it must run before finish():
    // a stage added after the run is finalized never reaches summary.json.
    // It records its own stage and time.
    b.mechanism("trim", json!({}))?;
    b.lap = std::time::Instant::now();
    let mut dedup = b.mechanism("dedup", json!({}))?;
    dedup["seconds"] = json!(b.lap.elapsed().as_secs_f64());
    b.host.call("stage", dedup)?;
    b.lap = std::time::Instant::now();
    if !cold {
        b.stage(
            "warm-build",
            "warn",
            "cargo incremental may mask; --clean to verify",
            0,
            json!([]),
        )?;
    }
    b.finish()
}
/// Answers, in this session, the `build_fact` kinds whose Python handler was only a
/// facade over a native operation, and passes every other call to the Python host.
/// Each one used to cost a callback round trip into Python and a second native
/// session. Kinds a Python test fakes by monkeypatching (canon `is_canonical`,
/// `available`, `toolchain`, `carried`, `wrap`; cachecfg; hostjobs; the build policy,
/// whose dir tests inject) stay with the host so the fakes keep working.
pub struct NativeFacts<'a> {
    pub inner: &'a mut dyn Host,
    pub repo: &'a Path,
    pub build: PathBuf,
    pub arch: String,
    pub env: Value,
}
impl NativeFacts<'_> {
    fn answer(&self, kind: &str, a: &Value) -> Option<Result<Value>> {
        let canon = |op: &str, extra: Value| {
            let mut kw = json!({"env": self.env});
            for (k, v) in extra.as_object().into_iter().flatten() {
                kw[k] = v.clone();
            }
            crate::cli_canon::dispatch(self.repo, &json!({"op": op, "kwargs": kw}))
        };
        let provenance = |op: &str, kw: Value| {
            let mut kw = kw;
            kw["env"] = self.env.clone();
            let store = self.env["VIBEOS_ARTIFACT_STORE_ROOT"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .or_else(|| {
                    std::env::var_os("HOME").map(|h| {
                        Path::new(&h).join("vibeos-artifact-store").to_string_lossy().into_owned()
                    })
                });
            kw["store_root"] = json!(store);
            crate::provenance::dispatch(self.repo, &json!({"op": op, "kwargs": kw}))
        };
        Some(match kind {
            "cache_value" => crate::build_policy::dispatch(&json!({"op":"build_policy_cmake_value",
                "kwargs":{"build":self.build,"key":a["key"]}})),
            "source_epoch" => crate::build_policy::dispatch(&json!({"op":"build_policy_source_date_epoch",
                "kwargs":{"repo":self.repo}})),
            "canon_path" => canon("cli_canon_path", json!({})),
            "configure_cmd" => canon("cli_canon_configure",
                json!({"arch": self.arch, "argv": if a["extra"].is_null() {json!([])} else {a["extra"].clone()}})),
            "rust_targets" => provenance("provenance_discover_rust_targets", json!({"build_dir": self.build})),
            "rust_archives" => provenance("provenance_discover_rust_archives", json!({"build_dir": self.build})),
            "workspace_targets" => provenance("provenance_workspace_cargo_targets",
                json!({"repo": self.repo, "arch": self.arch})),
            _ => return None,
        })
    }
}
impl Host for NativeFacts<'_> {
    fn call(&mut self, op: &str, a: Value) -> Result<Value> {
        if op == "build_fact" {
            if let Some(answer) = self.answer(a["kind"].as_str().unwrap_or(""), &a["arguments"]) {
                return answer;
            }
        }
        self.inner.call(op, a)
    }
}

pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    match r["op"].as_str().unwrap_or("") {
        "cli_build_locked" => {
            let kw = &r["kwargs"];
            let arch = kw["arch"].as_str().unwrap_or("").to_owned();
            let build = kw["build_dir"]
                .as_str()
                .map(PathBuf::from)
                .unwrap_or_else(|| repo.join(format!("build-{arch}")));
            let mut facts = NativeFacts { inner: host, repo, build, arch, env: kw["host_env"].clone() };
            locked(repo, kw, &mut facts)
        }
        op => Err(Error::new(format!(
            "unknown build coordinator operation {op}"
        ))),
    }
}

#[cfg(test)]
mod native_facts_tests {
    use super::*;
    struct Python(Vec<String>);
    impl Host for Python {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            self.0.push(format!("{op}:{}", a["kind"].as_str().unwrap_or("")));
            Ok(json!("python"))
        }
    }
    #[test]
    fn facade_facts_are_answered_here_and_faked_ones_still_reach_python() {
        let d = std::env::temp_dir().join(format!("native-facts-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("CMakeCache.txt"), "VIBEOS_X:STRING=seven\n").unwrap();
        let mut py = Python(Vec::new());
        let mut f = NativeFacts {
            inner: &mut py,
            repo: Path::new("/nonexistent-repo"),
            build: d.clone(),
            arch: "i386".into(),
            env: json!({"VIBEOS_CANON_ROOT": "/tmp/canon-test"}),
        };
        let fact = |kind: &str, a: Value| json!({"kind": kind, "arguments": a});
        assert_eq!(f.call("build_fact", fact("cache_value", json!({"key":"VIBEOS_X"}))).unwrap(), "seven");
        assert!(f.call("build_fact", fact("canon_path", json!({}))).unwrap().is_string());
        // Kinds Python tests fake by monkeypatching keep going to Python.
        for kind in ["canonical", "available", "toolchain", "carried", "wrap", "policy", "cache_enabled"] {
            assert_eq!(f.call("build_fact", fact(kind, json!({}))).unwrap(), "python");
        }
        assert_eq!(f.call("stage", json!({})).unwrap(), "python");
        drop(f);
        assert_eq!(py.0.len(), 8, "{:?}", py.0);
        assert!(!py.0.iter().any(|c| c == "build_fact:cache_value" || c == "build_fact:canon_path"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}

/// The images that ship (port_audit's SHIP_ROOTS in vibeos-codegen says the same).
const SHIPPED_IMAGES: &[&str] = &["livecd", "bootcd"];
/// What a linker writes, as opposed to the packaging outputs an image also carries
/// (reactos.cab, hives, .inf, boot sectors), which the image targets build themselves.
const LINK_EXTS: &[&str] = &["exe", "dll", "sys", "cpl", "ocx", "drv", "acm", "efi", "scr", "com", "ax", "msstyles"];

/// The build-dir-relative links a shipped image's manifest (`boot/<image>.Debug.lst`, written
/// at configure with generator expressions resolved) carries, less those of an image that is
/// itself a target (`livecd`'s ninja target builds its own). A missing manifest is an error:
/// the default build would silently skip the image's links again.
fn shipped_image_links(dir: &Path, targets: &[String]) -> std::result::Result<Vec<String>, String> {
    let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let prefixes = [format!("/tmp/vibeos/{name}/"), format!("{}/", dir.display())];
    let mut out: Vec<String> = Vec::new();
    let mut built: Vec<String> = Vec::new();
    for image in SHIPPED_IMAGES {
        let into = if targets.iter().any(|t| t == image) { &mut built } else { &mut out };
        let lst = dir.join(format!("boot/{image}.Debug.lst"));
        let txt = std::fs::read_to_string(&lst).map_err(|e| {
            format!("{}: {e}; the configure did not write the {image} manifest", lst.display())
        })?;
        for line in txt.lines() {
            let src = line.split_once('=').map_or(line, |x| x.1).trim();
            let Some(rel) = prefixes.iter().find_map(|p| src.strip_prefix(p.as_str())) else {
                continue;
            };
            let ext = rel.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
            if LINK_EXTS.contains(&ext.as_str()) && !into.iter().any(|o| o == rel) {
                into.push(rel.to_owned());
            }
        }
    }
    out.retain(|l| !built.contains(l));
    Ok(out)
}

#[cfg(test)]
mod client_headers_tests {
    #[test]
    fn every_widl_client_header_once_and_no_other_output() {
        let ninja = "build a/x_c.c a/x_c.h | ${cmake_ninja_workdir}a/x_c.h: CUSTOM_COMMAND /s/x.idl\n\
            build a/b_c.h: CUSTOM_COMMAND /s/b.idl\n\
            build a/x_s.c a/x_s.h: CUSTOM_COMMAND /s/x.idl\n\
            build a/x_c.c.obj: C_COMPILER a/x_c.c || a/y_c.h\n";
        assert_eq!(super::client_headers(ninja), ["a/b_c.h", "a/x_c.h"]);
    }
}

#[cfg(test)]
mod shipped_image_links_tests {
    #[test]
    fn links_of_every_image_and_nothing_else() {
        let d = std::env::temp_dir().join(format!("image-links-{}/build-x", std::process::id()));
        std::fs::create_dir_all(d.join("boot")).unwrap();
        std::fs::write(d.join("boot/livecd.Debug.lst"),
            "/tmp/vibeos/build-x/boot/empty\nreactos/system32/a.dll=/tmp/vibeos/build-x/dll/a/a.dll\n\
             reactos/txtsetup.sif=/tmp/vibeos/boot/bootdata/txtsetup.sif\n").unwrap();
        std::fs::write(d.join("boot/bootcd.Debug.lst"),
            "reactos/system32/a.dll=/tmp/vibeos/build-x/dll/a/a.dll\n\
             reactos/reactos.exe=/tmp/vibeos/build-x/base/setup/reactos/reactos.exe\n\
             reactos.cab=/tmp/vibeos/build-x/reactos.cab\nreactos/x.INF=/tmp/vibeos/build-x/x.inf\n").unwrap();
        assert_eq!(super::shipped_image_links(&d, &[]).unwrap(),
            vec!["dll/a/a.dll".to_string(), "base/setup/reactos/reactos.exe".to_string()]);
        // With livecd a target, only what bootcd carries beyond it.
        assert_eq!(super::shipped_image_links(&d, &["livecd".into()]).unwrap(),
            vec!["base/setup/reactos/reactos.exe".to_string()]);
        std::fs::remove_file(d.join("boot/bootcd.Debug.lst")).unwrap();
        assert!(super::shipped_image_links(&d, &[]).unwrap_err().contains("bootcd manifest"));
        std::fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}

/// `--winetests` as cmake's ROSTESTS_WINETESTS wants it: space separated. Commas are accepted
/// too, as every other list flag spells it; `winhttp,winmm` once reached cmake whole and the
/// configure failed on "no winetest suite 'winhttp,winmm'".
/// The receipt a successful `build --test-tree` leaves in its dir.
pub const TEST_TREE_STAMP: &str = "test-tree.json";
/// `build --test-tree`'s dir: per worktree, beside the canonical build-<arch>, and never
/// staged into media. Payloads that ship a Wine test exe stage it from here.
pub fn test_tree_dir(repo: &Path, arch: &str) -> PathBuf {
    repo.join(format!("build-{arch}-tests"))
}
/// The ninja targets a test tree builds: one `<suite>_winetest` per `--winetests` suite, and
/// with `--apitests` that module's `<suite>_apitest` too. A suite without one is ninja's
/// "unknown target": until 2026-12-22 the flag was accepted and the apitests never built.
pub fn test_tree_targets(raw: &str, apitests: bool) -> Vec<String> {
    let kinds: &[&str] = if apitests { &["winetest", "apitest"] } else { &["winetest"] };
    winetest_suites(raw)
        .split(' ')
        .filter(|x| !x.is_empty())
        .flat_map(|x| kinds.iter().map(move |k| format!("{x}_{k}")))
        .collect()
}
fn winetest_suites(raw: &str) -> String {
    raw.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod winetest_suites_tests {
    #[test]
    fn commas_and_spaces_both_separate_suites() {
        assert_eq!(super::winetest_suites("winhttp,winmm  itss, msxml3"), "winhttp winmm itss msxml3");
        assert_eq!(super::winetest_suites(""), "");
    }
    #[test]
    fn a_test_tree_builds_one_target_per_suite_in_its_own_dir() {
        assert_eq!(super::test_tree_targets("user32, msxml3", false), ["user32_winetest", "msxml3_winetest"]);
        assert_eq!(super::test_tree_targets("ntdll", true), ["ntdll_winetest", "ntdll_apitest"]);
        assert_eq!(
            super::test_tree_dir(std::path::Path::new("/w"), "i386"),
            std::path::Path::new("/w/build-i386-tests")
        );
    }

    /// A seed configured beside a build-i386-tests snapshots its winetest as a closure
    /// root; in a tree without one the check must name the absent opt-in root (not call
    /// the closure broken) and rewrite the snapshot so the re-configure drops it.
    #[test]
    fn an_absent_opt_in_root_is_named_and_reconfigures() {
        use super::{wow64_closure_check, Build, Host};
        use serde_json::{json, Value};
        struct Rec(Vec<Value>);
        impl Host for Rec {
            fn call(&mut self, op: &str, a: Value) -> crate::Result<Value> {
                assert_eq!(op, "stage");
                self.0.push(a);
                Ok(Value::Null)
            }
        }
        let repo = std::env::temp_dir().join(format!("closure-absent-{}", std::process::id()));
        let dir = repo.join("build-amd64");
        std::fs::create_dir_all(&dir).unwrap();
        let snap = dir.join("wow64-closure.snapshot");
        std::fs::write(
            &snap,
            "argv\t@SRC@/tools/fex/wow64-closure.py\t@SRC@/build-i386-tests/w/user32_winetest.exe\nkernel32.dll\tx\n",
        )
        .unwrap();
        let mut host = Rec(vec![]);
        let mut b = Build {
            host: &mut host,
            repo: &repo,
            dir,
            arch: "amd64".into(),
            args: json!({}),
            wrapped: false,
            env: Value::Null,
            jobs: vec![],
            host_env: Value::Null,
            lap: std::time::Instant::now(),
        };
        wow64_closure_check(&mut b, "wow64-closure").unwrap();
        let st = &host.0[0];
        assert_eq!(st["status"], "warn");
        assert!(st["detail"].as_str().unwrap().contains("absent"), "{st}");
        assert_eq!(st["salient"][0], "absent: build-i386-tests/w/user32_winetest.exe");
        let after = std::fs::read_to_string(&snap).unwrap();
        assert!(!after.contains("kernel32.dll"), "snapshot must change so configure re-runs");
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
