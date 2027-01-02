//! Build entry, resource sequencing and immutable-body supervision policy.
use crate::{cli_build::Host, Error, Result};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v[k].as_str().unwrap_or(d)
}
fn stage(
    host: &mut dyn Host,
    name: &str,
    status: &str,
    detail: impl Into<String>,
    salient: Value,
) -> Result<()> {
    host.call("stage",json!({"name":name,"status":status,"detail":detail.into(),"exit":0,"seconds":0.,"salient":salient}))?;
    Ok(())
}
fn fail(
    host: &mut dyn Host,
    class: &str,
    name: &str,
    detail: impl Into<String>,
    salient: Value,
) -> Result<Value> {
    host.call("set_run", json!({"classification":class}))?;
    stage(host, name, "fail", detail, salient)?;
    host.call("finalize", json!({}))
}
fn fact(host: &mut dyn Host, name: &str, args: Value) -> Result<Value> {
    host.call("build_entry_fact", json!({"name":name,"arguments":args}))
}
fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
fn source_fail(
    host: &mut dyn Host,
    class: &str,
    name: &str,
    detail: impl Into<String>,
    salient: Value,
) -> Result<Value> {
    host.call("set_run", json!({"classification":class}))?;
    stage(host, name, "fail", detail, salient)?;
    Ok(json!(false))
}
/// Why this build's media will read `build-i386`, or None. Every reader must hold the i386
/// tree's lock, or a concurrent i386 build rewrites the DLLs mid-copy. amd64 stages SysWOW64
/// from it; arm64 under VIBEOS_FEX=1 stages the same 32-bit guests; and any selected payload
/// whose binaries or guest sets name build-i386 copies from it on any arch. This used to be
/// amd64 only, so `VIBEOS_FEX=1 build --arch arm64` and `VIBEOS_PAYLOAD=appstorm32 build
/// --arch arm64` read build-i386 unlocked.
pub fn i386_reader(repo: &Path, arch: &str, args: &Value, env: &Value) -> Option<String> {
    if arch == "i386" {
        return None;
    }
    if arch == "amd64" && args["no_wow64_stage"] != true {
        return Some("this amd64 media stages SysWOW64 from it".into());
    }
    if arch == "arm64" && env["VIBEOS_FEX"] == "1" {
        return Some("VIBEOS_FEX=1 stages its 32-bit guests from it".into());
    }
    crate::payload_build::resolve_env(env)
        .into_iter()
        .find(|name| {
            // An unknown or invalid payload is refused loudly by the payload stage; here it
            // just reads nothing.
            crate::payload_spec::load(repo, name).is_ok_and(|spec| payload_reads_i386(&spec, arch))
        })
        .map(|name| format!("payload {name} copies from it"))
}
fn payload_reads_i386(spec: &Value, arch: &str) -> bool {
    let list = |k: &str| spec[k].as_array().cloned().unwrap_or_default();
    if spec["arches"]
        .as_array()
        .is_some_and(|a| !a.iter().any(|x| x == arch))
    {
        return false;
    }
    let in_i386 = |p: &str| p == "build-i386" || p.starts_with("build-i386/");
    list("binaries").iter().any(|b| {
        let src = b["src"].as_str().unwrap_or("");
        in_i386(&src.replace("{arch}", b["build_arch"].as_str().unwrap_or(arch)))
    }) || list("guest_sets")
        .iter()
        .any(|g| in_i386(g["build_dir"].as_str().unwrap_or("")))
}
/// The selected payload whose programs come from an i386 tree (`build-i386` or the test tree
/// `build-i386-tests`), or None. Its verdict is about the 32-bit DLLs `build-i386` supplies.
fn i386_payload(repo: &Path, arch: &str, env: &Value) -> Option<String> {
    crate::payload_build::resolve_env(env).into_iter().find(|name| {
        crate::payload_spec::load(repo, name).is_ok_and(|spec| {
            let mut spec = spec;
            for list in ["binaries", "guest_sets"] {
                for entry in spec[list].as_array_mut().into_iter().flatten() {
                    for key in ["src", "build_dir"] {
                        if let Some(rest) = entry[key]
                            .as_str()
                            .and_then(|p| p.strip_prefix("build-i386-tests"))
                        {
                            entry[key] = json!(format!("build-i386{rest}"));
                        }
                    }
                }
            }
            payload_reads_i386(&spec, arch)
        })
    })
}
/// Why `source` (build-i386) isn't this tree's build, or None. The stamp describes this very
/// dir, so it decides when there is one; a `--usermode` build leaves none, and its receipt does.
fn source_behind(repo: &Path, source: &Path) -> Result<Option<String>> {
    if source.join(crate::provenance::STAMP_NAME).is_file() {
        return crate::provenance::sources_moved_since(repo, source);
    }
    Ok(crate::payload_build::guest_current(repo, "build-i386", source)
        .err()
        .map(|_| "has no stamp, and no i386 build of this tree is on record".into()))
}
pub fn hold_source(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let args = &a["args"];
    let arch = s(a, "arch", "");
    let Some(why) = i386_reader(repo, arch, args, &a["env"]) else {
        return Ok(json!(true));
    };
    let source = repo.join("build-i386");
    let start = Instant::now();
    let mut acquired = host.call(
        "build_source_acquire",
        json!({"build":source,"nonblocking":true}),
    )? == true;
    if !acquired {
        host.call("print",json!({"text":format!("[build] an i386 build holds build-i386, and {why}: waiting for it"),"flush":true}))?;
        acquired = host.call(
            "build_source_acquire",
            json!({"build":source,"nonblocking":false}),
        )? == true;
    }
    if !acquired {
        return source_fail(
            host,
            "BUILD_POLICY_REFUSED",
            "wow64-source",
            format!("timed out waiting for the i386 build: {why}"),
            json!(["wait for the i386 build; on amd64, --no-wow64-stage builds beside it and restages after"]),
        );
    }
    if !source.is_dir() {
        return source_fail(host,"NO_BUILD_DIR","wow64-source",format!("build-i386 missing, and {why}"),json!(["build i386 first (`vibeos-cli build --arch i386`); on amd64, --no-wow64-stage and restage after it also works; `gate` orders this itself"]));
    }
    let elapsed = start.elapsed().as_secs_f64();
    let held = if elapsed >= 1. {
        format!("build-i386 held (waited {elapsed:.0}s for an i386 build)")
    } else {
        "build-i386 held".to_owned()
    };
    // A payload that runs 32-bit programs grades the DLLs staged from build-i386, so an older
    // build there tests code this tree no longer has (one lane went red on an imagehlp bug
    // that was already fixed). Other media only carry those DLLs: say so and go on, or every
    // amd64 build would need an i386 build first.
    let fix = "./vibeos-cli build --arch i386";
    match source_behind(repo, &source) {
        Ok(None) => stage(host, "wow64-source", "ok", held, json!([]))?,
        Ok(Some(behind)) => {
            if let Some(name) = i386_payload(repo, arch, &a["env"]) {
                return source_fail(
                    host,
                    "WOW64_SOURCE_STALE",
                    "wow64-source",
                    format!("build-i386 {behind}, and payload {name} tests its 32-bit DLLs"),
                    json!([format!("fix: {fix}, then this build again")]),
                );
            }
            stage(
                host,
                "wow64-source",
                "warn",
                format!("{held}, but it {behind}: this media's 32-bit DLLs are older than the tree"),
                json!([format!("to refresh them: {fix}, then this build again")]),
            )?;
        }
        Err(error) => stage(
            host,
            "wow64-source",
            "warn",
            format!("{held}; could not tell whether it matches this tree: {error}"),
            json!([]),
        )?,
    }
    amd64_guests(repo, arch, &a["env"], host)?;
    Ok(json!(true))
}
/// arm64 media under VIBEOS_FEX=1 take their x86-64 DLLs (sysamd64) from build-amd64. The kernel
/// is this tree's, so an older set may not run on it: a kernel32.dll from before the product suite
/// followed the registry ended every x86-64 program with C0000002 at its start, and the payload
/// looked hung. Say so; the other programs of such media are fine. A missing build-amd64 is
/// refused where the DLLs are staged.
fn amd64_guests(repo: &Path, arch: &str, env: &Value, host: &mut dyn Host) -> Result<()> {
    let source = repo.join("build-amd64");
    if arch != "arm64" || env["VIBEOS_FEX"] != "1" || !source.is_dir() {
        return Ok(());
    }
    let (status, detail, salient) = match crate::provenance::sources_moved_since(repo, &source) {
        Ok(None) => ("ok", "build-amd64 matches this tree".to_owned(), json!([])),
        Ok(Some(behind)) => (
            "warn",
            format!("build-amd64 {behind}: x86-64 programs may not start on this media"),
            json!([
                "to refresh their DLLs: ./vibeos-cli build --arch amd64, then this build again"
            ]),
        ),
        Err(error) => (
            "warn",
            format!("could not tell whether build-amd64 matches this tree: {error}"),
            json!([]),
        ),
    };
    stage(host, "amd64-guests", status, detail, salient)
}
/// In a build dir that only ever ran `--headers-only`. Minutes to remake, so `--seed` may
/// discard the dir; any other build removes the mark before it writes there.
pub const HEADERS_ONLY_MARK: &str = ".vibeos-headers-only";
/// What `check` and `check-tooling` read of a build dir: its configure, an SDK header, and an RPC
/// client header, which `--headers-only` did not make before 2026-12-20. A full build makes them all.
pub const GENERATED_HEADERS: [&str; 4] = [
    "compile_commands.json",
    "build.ninja",
    "sdk/include/psdk/winnt.h",
    "dll/win32/advapi32/winreg_c.h",
];

/// Whether a finished build of today's sources already made what `--headers-only` would. `check`
/// asks for headers in a tree whose first build is still running and gets the dir when that one is
/// done; it then dropped the stamp a second after the build had written it, and the next smoke
/// refused the new media as never built (2026-12-27). Not when `args` ask for an option the dir
/// is not configured with, such as `--winetests`: `args` as they were given, since `entry` adds
/// `no_wow64_stage` to its own on amd64.
fn headers_are_current(build: &Path, args: &Value, host: &mut dyn Host) -> Result<bool> {
    Ok(build.join(crate::provenance::STAMP_NAME).is_file()
        && !crate::cli_build::asks_for_more(build, args)
        && GENERATED_HEADERS.iter().all(|f| build.join(f).is_file())
        && fact(host, "staleness", json!({}))?["fresh"] == true)
}

pub fn entry(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let mut args = a["args"].clone();
    let arch = s(a, "arch", "");
    crate::arch(arch)?;
    let build = a["build"]
        .as_str()
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join(format!("build-{arch}")));
    let headers = args["headers_only"] == true;
    let tests = args["test_tree"] == true;
    let usermode = args["usermode"] == true;
    if tests {
        let suites = args["winetests"].as_str().unwrap_or("").trim();
        let why = if headers {
            Some("--test-tree and --headers-only are different partial builds; pick one".to_string())
        } else if usermode {
            // Different dirs and different targets: the test tree is build-<arch>-tests and
            // its suites only; --usermode is build-i386's `usermode` target.
            Some("--test-tree and --usermode are different partial builds (build-<arch>-tests vs build-i386's usermode target); run them one after the other".into())
        } else if suites.is_empty() || suites == "all" {
            Some("--test-tree needs --winetests naming the suites to build (e.g. --winetests user32)".into())
        } else {
            None
        };
        if let Some(why) = why {
            return fail(host, "TEST_TREE_OPTIONS_REFUSED", "preflight", why, json!([]));
        }
    }
    if usermode {
        let why = if arch != "i386" {
            Some(format!("--usermode is i386's user-mode-only build (what amd64/arm64 stage as SysWOW64); {arch} builds its own kernel"))
        } else if headers {
            Some("--usermode and --headers-only are different partial builds; pick one".into())
        } else if args["extra_target"].as_array().is_some_and(|v| !v.is_empty()) || args["publish_seed"] == true {
            Some("--usermode makes no boot media: it cannot honor --extra-target or --publish-seed".into())
        } else {
            None
        };
        if let Some(why) = why {
            return fail(host, "USERMODE_OPTIONS_REFUSED", "preflight", why, json!([]));
        }
        host.call("set_run", json!({"extra":{"partial":"usermode"}}))?;
    }
    if headers || tests {
        let mode = if headers { "headers-only" } else { "test-tree" };
        host.call("set_run", json!({"extra":{"partial":mode}}))?;
        if arch == "amd64" {
            args["no_wow64_stage"] = json!(true)
        }
        let ignored = [
            if tests { "" } else { "clean" },
            "extra_target",
            "check",
            "no_check",
            "strict",
            "keep_going",
            "artifact_store",
            "artifact_store_verify",
            "no_artifact_store",
            "rust_storage_shards",
            "rust_body_shards",
            "incremental",
            "seed",
            "publish_seed",
        ];
        let requested = ignored
            .into_iter()
            .filter(|k| {
                !k.is_empty()
                    && !args[*k].is_null()
                    && args[*k] != false
                    && args[*k] != json!(0)
                    && args[*k] != json!([])
            })
            .map(|k| format!("--{}", k.replace('_', "-")))
            .collect::<Vec<_>>();
        if !requested.is_empty() {
            return fail(
                host,
                if headers { "HEADERS_OPTIONS_REFUSED" } else { "TEST_TREE_OPTIONS_REFUSED" },
                "preflight",
                format!("--{mode} cannot honor {}", requested.join(", ")),
                json!([]),
            );
        }
    }
    host.call("build_arguments", json!({"args":args}))?;
    if !build.is_dir() && fact(host, "canon_available", json!({}))? != true {
        return fail(
            host,
            "NO_BUILD_DIR",
            "preflight",
            "build dir missing",
            json!([format!(
                "{} does not exist — configure it first",
                build.display()
            )]),
        );
    }
    // The override is smoke-side only: a build under it would stamp the other
    // directory's media sha, and judge qemu/'s freshly mastered images against it.
    let media_dir = a["env"][crate::arm64_media::ENV].as_str().unwrap_or("").trim();
    if !media_dir.is_empty() && media_dir != crate::arm64_media::DEFAULT_DIR {
        return fail(
            host,
            "BAD_ENV",
            "media-dir",
            format!(
                "{}={media_dir:?} is set: it moves where smoke boots arm64 media from, not where build writes it",
                crate::arm64_media::ENV
            ),
            json!([format!("unset {} for the build; master other media with qemu/mkramdisk.sh --fex-out-dir", crate::arm64_media::ENV)]),
        );
    }
    if arch == "arm64" && a["env"]["VIBEOS_FEX"] == "1" {
        let missing = fact(host, "fex_prerequisites", json!({}))?;
        if missing.as_array().is_some_and(|v| !v.is_empty()) {
            return fail(
                host,
                "FEX_PREREQ_MISSING",
                "fex-preflight",
                format!(
                    "VIBEOS_FEX=1 needs {} thing(s) this tree does not have",
                    missing.as_array().unwrap().len()
                ),
                missing,
            );
        }
    }
    let admission = host.call("build_resources_open", json!({"build":build,"arch":arch}))?;
    if let Some(error) = admission["error"].as_str() {
        return fail(host, "BUILD_POLICY_REFUSED", "admission", error, json!([]));
    }
    host.call(
        "set_run",
        json!({"extra":{"admission":admission["admission"]}}),
    )?;
    let body = (|| -> Result<Value> {
        // Asked under the dir's lock: a build that had it until now has written its stamp.
        if headers && headers_are_current(&build, &a["args"], host)? {
            host.call("set_run", json!({"extra":{"partial":"headers-only"}}))?;
            let why = "nothing to do: this dir's last build is of today's sources; its stamp stays";
            stage(host, "headers-only", "ok", why, json!([]))?;
            return host.call("finalize", json!({}));
        }
        if hold_source(repo, &json!({"args":args,"arch":arch,"env":a["env"]}), host)? != true {
            return host.call("finalize", json!({}));
        }
        host.call("build_reservation_open", json!({}))?;
        let mark = build.join(HEADERS_ONLY_MARK);
        let only_headers = headers && (mark.exists() || !build.join("build.ninja").exists());
        remove(&mark)?;
        // A partial build leaves the dir's boot media stale, so the stamp that vouched for it
        // goes first (a test tree has none to drop). A user-mode build still builds the whole
        // user mode (cargo cells, the artifact store), so it stays supervised; headers-only and
        // a test tree run locked.
        let result = if headers || tests || usermode {
            match remove(&build.join(crate::provenance::STAMP_NAME)) {
                Ok(()) if usermode => host.call("build_supervised", json!({})),
                Ok(()) => host.call("build_locked", json!({})),
                Err(error) => fail(
                    host,
                    "HEADERS_STAMP_INVALIDATION_FAIL",
                    "preflight",
                    error.to_string(),
                    json!([]),
                ),
            }
        } else {
            host.call("build_supervised", json!({}))
        };
        host.call("build_reservation_close", json!({}))?;
        let result = result?;
        if result == 0 && only_headers {
            fs::write(&mark, "")?;
        }
        if result == 0 && !headers && !tests {
            fact(host, "store_gc", json!({}))?;
        }
        Ok(result)
    })();
    let closed = host.call("build_resources_close", json!({}));
    match (body, closed) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(result), Ok(_)) => Ok(result),
    }
}
pub fn default_store(a: &Value) -> PathBuf {
    a["env"]["VIBEOS_ARTIFACT_STORE_ROOT"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(s(a, "home", ".")).join("vibeos-artifact-store"))
}
pub fn supervised(repo: &Path, a: &Value, host: &mut dyn Host) -> Result<Value> {
    let mut args = a["args"].clone();
    let verify = args["artifact_store_verify"] == true;
    let incremental = args["incremental"] == true
        || matches!(
            s(&a["env"], "VIBEOS_RUST_INCREMENTAL", "")
                .to_lowercase()
                .as_str(),
            "1" | "true" | "yes"
        );
    let mut store = args["artifact_store"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    if store.is_none() && !verify && !incremental && args["no_artifact_store"] != true {
        store = Some(default_store(a));
        args["artifact_store"] = json!(store);
        host.call("build_arguments", json!({"args":args}))?;
    }
    if store.is_none() && !verify {
        return host.call("build_locked", json!({}));
    }
    let mut completed = None;
    let result = (|| -> Result<Value> {
        let store = store.ok_or("--artifact-store-verify requires --artifact-store")?;
        if !store.is_absolute() {
            return Err("--artifact-store must name an absolute directory".into());
        }
        if incremental {
            return Err("immutable body store does not support incremental builds".into());
        }
        fs::create_dir_all(&store)?;
        if fact(host, "toolchain", json!({}))? != true {
            return Err("no llvm-mingw toolchain found".into());
        }
        fact(host, "broker", json!({}))?;
        let state = host.call("get_run", json!({}))?;
        let output = Path::new(s(&state, "dir", ".")).join("artifact-supervisor");
        let toolchain = Path::new(s(a, "home", "."))
            .join(".rustup/toolchains")
            .join(crate::artifact_executor::pin());
        host.call("set_run",json!({"extra":{"artifact_store":{"root":store,"report":output.join("summary.json"),"verify":verify,"clean":a["cold"]==true}}}))?;
        let opened=host.call("build_supervisor_open",json!({"store":store,"toolchain":toolchain,"output":output,"clean":a["cold"]==true,"verify":verify,"arch":a["arch"]}))?;
        if let Some(error) = opened["error"].as_str() {
            return Err(error.to_string().into());
        }
        let supervisor = opened["path"]
            .as_str()
            .ok_or("supervisor did not return a path")?;
        let body = (|| -> Result<Value> {
            let rc=host.call("build_locked",json!({"capture_errors":true,"artifact_env":{"VIBEOS_ARTIFACT_SUPERVISOR":supervisor,"VIBEOS_ARTIFACT_TOOL":repo.join("tools/build-infra")}}))?;
            if let Some(error) = rc["error"].as_str() {
                return Err(error.to_owned().into());
            }
            completed = rc.as_i64();
            host.call(
                "build_supervisor_record",
                json!({"path":supervisor,"code":rc}),
            )?;
            Ok(rc)
        })();
        let closed = host.call("build_supervisor_close", json!({}))?;
        if let Some(error) = closed["error"].as_str() {
            return Err(error.to_string().into());
        }
        body
    })();
    match result {
        Ok(value) => Ok(value),
        Err(error) => {
            if completed == Some(0) {
                let build = a["build"]
                    .as_str()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| repo.join(format!("build-{}", s(a, "arch", ""))));
                remove(&build.join(crate::provenance::STAMP_NAME))?;
            }
            let failed = fail(
                host,
                "ARTIFACT_STORE_FAIL",
                "artifact-store",
                error.to_string(),
                json!([]),
            );
            match failed {
                // `build_locked` already FINALIZED the run. A host whose run finalizes again
                // (Python's) takes the stage and rewrites summary.json; the native door's
                // run is gone, and its refusal used to REPLACE this error -- a passing build
                // exiting 1 saying only "native operation after its run was finalized". The
                // door settles the supervisor inside `finalize` now, so this is a backstop:
                // the store's reason is what is reported.
                Err(late) if completed.is_some() => Err(Error::new(format!(
                    "artifact store failed after the build's run was finalized, so summary.json \
                     does not show it: {error} (recording it failed: {late})"
                ))),
                other => other,
            }
        }
    }
}
pub fn dispatch(repo: &Path, r: &Value, host: &mut dyn Host) -> Result<Value> {
    match r["op"].as_str().unwrap_or("") {
        "cli_build_entry_run" => entry(repo, &r["kwargs"], host),
        "cli_build_entry_supervised" => supervised(repo, &r["kwargs"], host),
        "cli_build_entry_hold_source" => hold_source(repo, &r["kwargs"], host),
        "cli_build_entry_default_store" => Ok(json!(default_store(&r["kwargs"]))),
        op => Err(Error::new(format!("unknown build entry operation {op}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The entry tail after a finalized run: `build_locked` finalizes, then the supervisor's
    /// close fails, and this host (like the native door) refuses calls on the finalized run.
    /// The store's reason must be the error, not the late call's refusal.
    struct FinalizingHost {
        supervisor: PathBuf,
        finalized: bool,
        late: Vec<String>,
    }
    impl Host for FinalizingHost {
        fn call(&mut self, op: &str, _a: Value) -> Result<Value> {
            if self.finalized && matches!(op, "stage" | "set_run" | "get_run" | "log" | "finalize")
            {
                self.late.push(op.to_owned());
                return Err(Error::new("native operation after its run was finalized"));
            }
            Ok(match op {
                "build_entry_fact" => json!(true),
                "get_run" => json!({"dir": self.supervisor.parent().unwrap()}),
                "build_supervisor_open" => json!({"path": self.supervisor}),
                "build_locked" => {
                    self.finalized = true;
                    json!(0)
                }
                "build_supervisor_close" => {
                    json!({"error": "supervisor toolchain/runtime changed during outer build"})
                }
                _ => Value::Null,
            })
        }
    }

    #[test]
    fn a_stale_build_i386_stops_a_32bit_payload_and_warns_other_media() {
        #[derive(Default)]
        struct SourceHost(Vec<Value>);
        impl Host for SourceHost {
            fn call(&mut self, op: &str, a: Value) -> Result<Value> {
                if op == "stage" {
                    self.0.push(a);
                }
                Ok(json!(op == "build_source_acquire"))
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .current_dir(root)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap().trim().to_owned()
        };
        let suite = root.join("tools/payloads/suite32");
        fs::create_dir_all(&suite).unwrap();
        fs::write(suite.join("payload.yaml"), "name: suite32\narches: [amd64]\nbinaries:\n  - src: build-i386-tests/a.exe\n    dest: a.exe\n").unwrap();
        fs::write(root.join(".gitignore"), "build-*/\n").unwrap();
        fs::write(root.join("code.c"), "int x;\n").unwrap();
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&["commit", "-qm", "x"]);
        fs::create_dir_all(root.join("build-i386")).unwrap();
        let run = |env: Value| {
            let mut host = SourceHost::default();
            let go = hold_source(root, &json!({"args":{},"arch":"amd64","env":env}), &mut host);
            let last = host.0.pop().unwrap();
            (go.unwrap() == true, last["status"].as_str().unwrap().to_owned(), last.to_string())
        };
        let lane = || run(json!({"VIBEOS_PAYLOAD": "suite32"}));
        // Neither a stamp nor a receipt vouches for the dir.
        let (go, status, said) = lane();
        assert!(!go && status == "fail", "{said}");
        assert!(said.contains("suite32") && said.contains("build --arch i386"), "{said}");
        let (go, status, said) = run(json!({}));
        assert!(go && status == "warn", "{said}");
        // A user-mode build's receipt for this tree does.
        let receipts = root.join(".git/vibeos-build-receipts");
        fs::create_dir_all(&receipts).unwrap();
        let name = format!(
            "{}.{}.json",
            git(&["write-tree"]),
            crate::cli_build::USERMODE_RECEIPT_ARCH
        );
        fs::write(receipts.join(name), "{}").unwrap();
        assert_eq!((lane().0, lane().1.as_str()), (true, "ok"));
        // And stops doing so at the next source edit.
        fs::write(root.join("code.c"), "int yy;\n").unwrap();
        assert_eq!((lane().0, lane().1.as_str()), (false, "fail"));
    }
    #[test]
    fn arm64_media_say_when_their_x86_64_dlls_are_older_than_the_tree() {
        #[derive(Default)]
        struct StageHost(Vec<Value>);
        impl Host for StageHost {
            fn call(&mut self, _op: &str, a: Value) -> Result<Value> {
                self.0.push(a);
                Ok(json!(true))
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let said = |arch: &str, fex: &str| {
            let mut host = StageHost::default();
            amd64_guests(tmp.path(), arch, &json!({"VIBEOS_FEX": fex}), &mut host).unwrap();
            host.0
        };
        // Nothing to say about a missing dir: the staging refuses it.
        assert!(said("arm64", "1").is_empty());
        fs::create_dir(tmp.path().join("build-amd64")).unwrap();
        let old = said("arm64", "1");
        assert_eq!((old.len(), old[0]["status"].as_str()), (1, Some("warn")));
        assert!(old[0].to_string().contains("build --arch amd64"), "{old:?}");
        // Only media that carry x86-64 programs.
        assert!(said("arm64", "0").is_empty() && said("amd64", "1").is_empty());
    }
    #[test]
    fn every_media_that_reads_build_i386_holds_its_lock() {
        let tmp = tempfile::tempdir().unwrap();
        let payload = |name: &str, yaml: &str| {
            let d = tmp.path().join("tools/payloads").join(name);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("payload.yaml"), yaml).unwrap();
        };
        payload("guests", "name: guests\nbinaries:\n  - src: build-{arch}/b.exe\n    dest: b.exe\nguest_sets:\n  - build_dir: build-i386\n    roots: [a.exe]\n    dest: x\n");
        payload("pinned", "name: pinned\nbinaries:\n  - src: build-{arch}/a.exe\n    build_arch: i386\n    dest: a.exe\n");
        payload(
            "native",
            "name: native\nbinaries:\n  - src: build-{arch}/a.exe\n    dest: a.exe\n",
        );
        payload("amd64only", "name: amd64only\narches: [amd64]\nbinaries:\n  - src: build-i386/a.exe\n    dest: a.exe\n");
        let held = |arch: &str, args: Value, env: Value| i386_reader(tmp.path(), arch, &args, &env);
        let none = json!({});
        // amd64 SysWOW64, as before, and its opt-out.
        assert!(held("amd64", none.clone(), none.clone()).is_some());
        assert!(held("amd64", json!({"no_wow64_stage": true}), none.clone()).is_none());
        // The gaps: arm64 FEX, and payloads that copy from build-i386 on any arch.
        assert!(held("arm64", none.clone(), json!({"VIBEOS_FEX": "1"}))
            .unwrap()
            .contains("VIBEOS_FEX"));
        for p in ["guests", "pinned"] {
            let why = held(
                "arm64",
                none.clone(),
                json!({"VIBEOS_PAYLOAD": format!("native, {p}")}),
            );
            assert!(why.unwrap().contains(p));
            assert!(held(
                "amd64",
                json!({"no_wow64_stage": true}),
                json!({"VIBEOS_PAYLOAD": p})
            )
            .is_some());
        }
        // A plain arm64 build, a payload built per-arch, one not for this arch, an unknown
        // name, and i386 itself (it owns the tree) take no lock.
        assert!(held("arm64", none.clone(), none.clone()).is_none());
        assert!(held("arm64", none.clone(), json!({"VIBEOS_FEX": "0"})).is_none());
        for p in ["native", "amd64only", "nosuch"] {
            assert!(
                held("arm64", none.clone(), json!({"VIBEOS_PAYLOAD": p})).is_none(),
                "{p}"
            );
        }
        assert!(held("i386", none.clone(), json!({"VIBEOS_PAYLOAD": "guests"})).is_none());
    }
    #[test]
    fn a_supervisor_failure_after_finalize_is_reported_not_masked_by_a_late_call() {
        let tmp = tempfile::tempdir().unwrap();
        let supervisor = tmp.path().join("supervisor.json");
        fs::write(&supervisor, r#"{"toolchain_key":"k"}"#).unwrap();
        let mut host = FinalizingHost {
            supervisor,
            finalized: false,
            late: vec![],
        };
        let a = json!({"args": {"artifact_store": tmp.path().join("store")}, "home": tmp.path(),
                       "arch": "amd64", "build": tmp.path().join("build-amd64"), "env": {}});
        let error = supervised(tmp.path(), &a, &mut host).unwrap_err();
        assert_eq!(host.late, ["set_run"], "fail() is still tried, for a host that can take it");
        assert!(error.message.contains("after the build's run was finalized"), "{}", error.message);
        assert!(
            error
                .message
                .contains("supervisor toolchain/runtime changed during outer build"),
            "{}",
            error.message
        );
    }

    /// Records the classification a refused build reports, and fails the test on any call
    /// that means the build went past preflight.
    #[derive(Default)]
    struct Recorder {
        class: String,
    }
    impl Host for Recorder {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            if let Some(c) = a["classification"].as_str() {
                self.class = c.to_owned();
            }
            assert!(!op.starts_with("build_"), "got past preflight: {op}");
            Ok(Value::Null)
        }
    }

    #[test]
    fn usermode_is_i386_only_and_refuses_media_options() {
        let refused = |arch: &str, args: Value| {
            let mut h = Recorder::default();
            entry(Path::new("/repo"), &json!({"arch": arch, "args": args}), &mut h).unwrap();
            h.class
        };
        assert_eq!(refused("amd64", json!({"usermode": true})), "USERMODE_OPTIONS_REFUSED");
        assert_eq!(refused("arm64", json!({"usermode": true})), "USERMODE_OPTIONS_REFUSED");
        assert_eq!(
            refused("i386", json!({"usermode": true, "headers_only": true})),
            "USERMODE_OPTIONS_REFUSED"
        );
        assert_eq!(
            refused("i386", json!({"usermode": true, "extra_target": ["x"]})),
            "USERMODE_OPTIONS_REFUSED"
        );
    }

    #[test]
    fn a_test_tree_refuses_usermode_and_needs_named_suites() {
        let refused = |args: Value| {
            let mut h = Recorder::default();
            entry(Path::new("/repo"), &json!({"arch": "i386", "args": args}), &mut h).unwrap();
            h.class
        };
        assert_eq!(
            refused(json!({"test_tree": true, "usermode": true, "winetests": "user32"})),
            "TEST_TREE_OPTIONS_REFUSED"
        );
        assert_eq!(refused(json!({"test_tree": true})), "TEST_TREE_OPTIONS_REFUSED");
        assert_eq!(
            refused(json!({"test_tree": true, "headers_only": true, "winetests": "user32"})),
            "TEST_TREE_OPTIONS_REFUSED"
        );
    }

    /// Another build has the dir until `build_resources_open` returns, and leaves its stamp there.
    struct WaitedFor {
        build: PathBuf,
        lacks: &'static str,
        fresh: bool,
        ops: Vec<String>,
    }
    impl Host for WaitedFor {
        fn call(&mut self, op: &str, a: Value) -> Result<Value> {
            self.ops.push(op.to_owned());
            Ok(match op {
                "build_resources_open" => {
                    for f in GENERATED_HEADERS.into_iter().chain([crate::provenance::STAMP_NAME]) {
                        let f = self.build.join(f);
                        fs::create_dir_all(f.parent().unwrap())?;
                        fs::write(f, "written")?;
                    }
                    if !self.lacks.is_empty() {
                        fs::remove_file(self.build.join(self.lacks))?;
                    }
                    json!({"admission": "ok"})
                }
                "build_entry_fact" if a["name"] == "staleness" => json!({"fresh": self.fresh}),
                "build_entry_fact" | "build_source_acquire" => json!(true),
                "build_locked" | "finalize" => json!(0),
                _ => Value::Null,
            })
        }
    }

    #[test]
    fn a_headers_build_that_waited_for_a_whole_one_leaves_its_stamp() {
        let t = tempfile::tempdir().unwrap();
        let run_on = |arch: &str, name: &str, lacks: &'static str, fresh: bool, cache: &str, args: Value| {
            let build = t.path().join(format!("{name}-{arch}"));
            fs::create_dir(&build).unwrap();
            fs::write(build.join("CMakeCache.txt"), cache).unwrap();
            let mut h = WaitedFor { build: build.clone(), lacks, fresh, ops: Vec::new() };
            let rc = entry(t.path(), &json!({"arch": arch, "args": args, "build": build}), &mut h).unwrap();
            assert_eq!(rc, 0);
            let stamped = build.join(crate::provenance::STAMP_NAME).is_file();
            (stamped, h.ops.iter().any(|o| o == "build_locked"), h.ops)
        };
        let run_with = |name: &str, lacks: &'static str, fresh: bool, cache: &str, args: Value| {
            let amd64 = run_on("amd64", name, lacks, fresh, cache, args.clone());
            let arm64 = run_on("arm64", name, lacks, fresh, cache, args);
            assert_eq!((amd64.0, amd64.1), (arm64.0, arm64.1), "{name}: {:?}", amd64.2);
            arm64
        };
        let run = |name: &str, lacks: &'static str, fresh: bool| run_with(name, lacks, fresh, "", json!({"headers_only": true}));
        let (stamped, built, ops) = run("finished", "", true);
        assert!(stamped && !built, "{ops:?}");
        assert!(ops.iter().any(|o| o == "finalize") && ops.iter().any(|o| o == "build_resources_close"), "{ops:?}");
        // Sources changed since, or a header gone: it builds, and the media are vouched for no more.
        for (name, lacks, fresh) in [("edited", "", false), ("deleted", GENERATED_HEADERS[3], true)] {
            let (stamped, built, ops) = run(name, lacks, fresh);
            assert!(!stamped && built, "{name}: {ops:?}");
        }
        // An option the dir does not have is configured; one it has, asked for or not, is no reason to.
        let off = "ENABLE_ROSTESTS:BOOL=OFF\nENABLE_ROSTESTS_APITESTS:BOOL=OFF\nROSTESTS_WINETESTS:STRING=\n";
        let on = "ENABLE_ROSTESTS:BOOL=ON\nENABLE_ROSTESTS_APITESTS:BOOL=ON\nROSTESTS_WINETESTS:STRING=advpack\n";
        for (i, (option, value)) in
            [("rostests", json!(true)), ("apitests", json!(true)), ("winetests", json!("advpack"))].into_iter().enumerate()
        {
            let args = json!({"headers_only": true, option: value});
            let (stamped, built, ops) = run_with(&format!("off{i}"), "", true, off, args.clone());
            assert!(!stamped && built, "{option}: {ops:?}");
            let (stamped, built, ops) = run_with(&format!("on{i}"), "", true, on, args);
            assert!(stamped && !built, "{option}: {ops:?}");
        }
        for (i, (option, cache, builds)) in
            [("", on, false), ("reconcile_sticky", on, true), ("reconcile_sticky", off, false)].into_iter().enumerate()
        {
            let (stamped, built, ops) = run_with(&format!("other{i}"), "", true, cache, json!({"headers_only": true, option: true}));
            assert_eq!((stamped, built), (!builds, builds), "{option} {i}: {ops:?}");
        }
    }
}
