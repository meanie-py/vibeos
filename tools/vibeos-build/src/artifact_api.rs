//! Compatibility transport for native artifact projections; no fallback implementation.
use crate::{
    artifact_config as config, artifact_fs as af, artifact_inputs as inputs,
    artifact_worker as worker, Error, Result,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
struct Args<'a>(&'a Value);
impl Args<'_> {
    fn req<T: DeserializeOwned>(&self, key: &str) -> Result<T> {
        Ok(serde_json::from_value(
            self.0
                .get(key)
                .cloned()
                .ok_or_else(|| Error::new(format!("missing argument {key}")))?,
        )?)
    }
    fn opt<T: DeserializeOwned>(&self, key: &str, default: T) -> Result<T> {
        match self.0.get(key) {
            Some(v) if !v.is_null() => Ok(serde_json::from_value(v.clone())?),
            _ => Ok(default),
        }
    }
    fn path(&self, key: &str) -> Result<PathBuf> {
        self.req(key)
    }
    fn env(&self) -> Result<Option<BTreeMap<String, String>>> {
        self.opt("environment", None)
    }
    fn discovery(&self) -> Result<inputs::DiscoverOptions> {
        Ok(inputs::DiscoverOptions {
            features: self.opt("features", vec![])?,
            default_features: self.opt("default_features", true)?,
            profile: self.opt("profile", "release".into())?,
            force_staticlib: self.opt("force_staticlib", false)?,
            cargo: self.opt("cargo", "cargo".into())?,
            workspace: self.opt("workspace", None)?,
            scratch: self.opt("scratch", None)?,
        })
    }
}
pub fn dispatch(_root: &Path, request: &Value) -> Result<Value> {
    let op = request["op"]
        .as_str()
        .ok_or("artifact operation must be a string")?;
    let kw = &request["kwargs"];
    if !kw.is_object() {
        return Err("artifact kwargs must be an object".into());
    }
    let a = Args(kw);
    match op {
        s if s.starts_with("artifact_executor_") || s.starts_with("artifact_runtime_") => {
            crate::artifact_execution_api::dispatch(request)
        }
        s if s.starts_with("artifact_store_") => crate::artifact_store_api::stateless(request),
        "artifact_inputs_canonical" => {
            Ok(json!(crate::json::canonical(&a.req::<Value>("value")?)?))
        }
        "artifact_inputs_digest" => Ok(json!(inputs::digest(&a.req::<Value>("value")?)?)),
        "artifact_inputs__toml" => Ok(json!(inputs::toml_value(&a.req::<Value>("value")?)?)),
        "artifact_inputs__without_comments" => {
            Ok(json!(inputs::without_comments(&a.req::<String>("text")?)?))
        }
        "artifact_inputs_explain" => Ok(inputs::explain(
            &a.req::<Value>("before")?,
            &a.req::<Value>("after")?,
        )),
        "artifact_inputs_unchanged" => Ok(json!(inputs::unchanged(&a.req::<Value>("discovery")?))),
        "artifact_inputs_discover" => Ok(inputs::discover(
            &a.path("repo_root")?,
            &a.req::<String>("body")?,
            a.opt("context", json!({}))?,
            &a.discovery()?,
        )),
        "artifact_config_cargo_scope" => Ok(json!(config::cargo_scope(&a.path("repo")?)?)),
        "artifact_config_mapped_cwd" => Ok(json!(config::mapped_cwd(
            &a.path("repo")?,
            a.opt::<Option<PathBuf>>("cargo_cwd", None)?.as_deref(),
            a.opt("kernel", false)?,
            &a.opt("canonical", PathBuf::from(config::CANONICAL_ROOT))?
        )?)),
        "artifact_config__environment" => {
            config::environment(
                &a.req("environment")?,
                a.opt::<Option<PathBuf>>("broker", None)?.as_deref(),
            )?;
            Ok(Value::Null)
        }
        "artifact_config__config_bytes" => Ok(json!(af::verified_read(
            &a.path("path")?,
            "Cargo configuration"
        )?)),
        "artifact_config__allowed" => {
            config::allowed(
                &a.req("config")?,
                &a.path("path")?,
                a.opt::<Option<String>>("requested", None)?.as_deref(),
                a.opt("rustflags_set", false)?,
            )?;
            Ok(Value::Null)
        }
        "artifact_config_audit_scope"
        | "artifact_config_audit_request"
        | "artifact_config__audit" => {
            let repo = a.path("repo")?;
            let canonical = a.opt("canonical", PathBuf::from(config::CANONICAL_ROOT))?;
            let broker = a.opt::<Option<PathBuf>>("broker", None)?;
            let env = a.env()?;
            let scope = op.ends_with("audit_scope");
            let request = op.ends_with("audit_request");
            let cwd = if request {
                Some(config::mapped_cwd(
                    &repo,
                    a.opt::<Option<PathBuf>>("cargo_cwd", None)?.as_deref(),
                    a.opt("kernel", false)?,
                    &canonical,
                )?)
            } else {
                None
            };
            let cwds = if let Some(cwd) = &cwd {
                vec![cwd.clone()]
            } else if scope {
                config::cargo_scope(&repo)?
            } else {
                a.req("cwds")?
            };
            let target = if scope {
                Some(config::TARGET.to_owned())
            } else {
                a.opt(
                    "target",
                    a.opt(
                        "requested",
                        if request {
                            Some(config::TARGET.to_owned())
                        } else {
                            None
                        },
                    )?,
                )?
            };
            let mut report = config::audit(
                &repo,
                &cwds,
                env.as_ref(),
                broker.as_deref(),
                target.as_deref(),
                a.opt("rustflags_set", false)?,
                &canonical,
            )?;
            if let Some(cwd) = cwd {
                report["mapped_cwd"] = json!(cwd);
            }
            Ok(report)
        }
        "artifact_worker__verified_copy" => Ok(json!(worker::verified_copy(
            &a.path("source")?,
            &a.path("output")?,
            &a.req("expected")?
        )?)),
        "artifact_worker_capture" => {
            let options = worker::CaptureOptions {
                expected_projection_key: a.opt("expected_projection_key", None)?,
                discovery: a.discovery()?,
                additional_inputs: a.opt("additional_inputs", Default::default())?,
            };
            worker::capture(
                &a.path("repo_root")?,
                &a.req::<String>("body")?,
                a.req("context")?,
                &a.path("destination")?,
                &options,
            )
        }
        "artifact_worker_executor_requirements" => Ok(worker::executor_requirements()),
        "artifact_history_capture" => Ok(json!(crate::artifact_history::capture(
            &a.path("repo")?,
            &a.req::<String>("revision")?,
            &a.req::<String>("body")?,
            &a.path("destination")?
        )?)),
        "artifact_economics_stable_read" => Ok(json!(crate::artifact_economics::stable_read(
            &a.path("path")?,
            a.0.get("expected")
        )?)),
        "artifact_economics_marker_fields" => Ok(json!(crate::artifact_economics::marker_fields(
            &a.req::<Vec<u8>>("payload")?
        )?)),
        "artifact_economics_map_bodies" => {
            let (mapping, body_order) =
                crate::artifact_economics::map_bodies_ordered(&a.req("report")?, &a.path("repo")?)?;
            Ok(json!({"mapping":mapping,"body_order":body_order}))
        }
        "artifact_economics_size_model" => {
            crate::artifact_economics::size_model(&a.req::<Vec<Value>>("rows")?)
        }
        "artifact_economics_size_by_architecture" => {
            crate::artifact_economics::size_by_architecture(&a.req::<Vec<Value>>("rows")?)
        }
        "artifact_economics_summarize" | "artifact_economics_analyze" => {
            let options = crate::artifact_economics::EconomicsOptions {
                body_order: a.opt("body_order", None)?,
                eligibility_top: a.opt("eligibility_top", 0)?,
                cargo: a.opt("cargo", "cargo".into())?,
                scratch: a.opt("scratch", None)?,
            };
            if op.ends_with("summarize") {
                crate::artifact_economics::summarize(&a.req("mapping")?, &a.path("repo")?, &options)
            } else {
                crate::artifact_economics::analyze(&a.req("inventory")?, &a.path("repo")?, &options)
            }
        }
        "artifact_implementation_identity" => implementation_identity(),
        _ => Err(Error::new(format!("unknown artifact operation {op}"))),
    }
}
/// Identity changes deliberately invalidate old actions; old stored objects remain intact.
/// Each Rust source counts as code (`code_identity`): its tests and comments cannot change
/// what the store builds, and an edit to them used to rebuild every cell of every lane.
pub fn implementation_identity() -> Result<Value> {
    static HASHES: std::sync::OnceLock<BTreeMap<&'static str, String>> = std::sync::OnceLock::new();
    let hashes = HASHES.get_or_init(|| {
        identity_sources()
            .into_iter()
            .map(|(name, bytes)| (name, crate::code_identity::digest(name, bytes)))
            .collect()
    });
    Ok(
        json!({"schema":"vibeos-artifact-native-policy-v2","sources":hashes,"executable":std::env::current_exe()?}),
    )
}

/// The sources that decide artifact bytes, as compiled into this binary.
fn identity_sources() -> Vec<(&'static str, &'static [u8])> {
    vec![
        (
            "tools/host-jobs/src/build_policy.rs",
            include_bytes!("../../host-jobs/src/build_policy.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/build_policy.rs",
            include_bytes!("build_policy.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_store.rs",
            include_bytes!("artifact_store.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_ref_owners.rs",
            include_bytes!("artifact_ref_owners.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_store_api.rs",
            include_bytes!("artifact_store_api.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_executor.rs",
            include_bytes!("artifact_executor.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_runtime.rs",
            include_bytes!("artifact_runtime.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_execution_api.rs",
            include_bytes!("artifact_execution_api.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_lifetime.rs",
            include_bytes!("artifact_lifetime.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_requirements.json",
            include_bytes!("artifact_requirements.json").as_slice(),
        ),
        (
            "tools/vibeos-build/src/lib.rs",
            include_bytes!("lib.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/main.rs",
            include_bytes!("main.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_inputs.rs",
            include_bytes!("artifact_inputs.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_worker.rs",
            include_bytes!("artifact_worker.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_config.rs",
            include_bytes!("artifact_config.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_fs.rs",
            include_bytes!("artifact_fs.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_api.rs",
            include_bytes!("artifact_api.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/json.rs",
            include_bytes!("json.rs").as_slice(),
        ),
        // Reached from the modules above through `crate::` (pinned by
        // identity_covers_the_artifact_module_closure).
        (
            "tools/vibeos-build/src/artifact_economics.rs",
            include_bytes!("artifact_economics.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/artifact_history.rs",
            include_bytes!("artifact_history.rs").as_slice(),
        ),
        (
            "tools/vibeos-build/src/process.rs",
            include_bytes!("process.rs").as_slice(),
        ),
        // The toolchain pin (artifact_executor::pin) is read from rust-toolchain.toml, so a
        // pin bump must move the identity as the old PIN literal in artifact_executor did.
        // Only the parsed channel counts: it picks the compiler, which is all of the file that
        // reaches artifact bytes. Hashing the raw file made a comment, a target or a component
        // added for a host tool rerun every cargo cell in every lane.
        (
            "tools/vibeos-build/src/toolchain_pin.rs",
            include_bytes!("toolchain_pin.rs").as_slice(),
        ),
        (
            "rust-toolchain.toml#channel",
            crate::toolchain_pin::channel().as_bytes(),
        ),
        (
            "tools/vibeos-build/Cargo.toml",
            include_bytes!("../Cargo.toml").as_slice(),
        ),
        (
            "tools/vibeos-build/Cargo.lock",
            include_bytes!("../Cargo.lock").as_slice(),
        ),
        (
            "tools/vibeos-build/src/code_identity.rs",
            include_bytes!("code_identity.rs").as_slice(),
        ),
    ]
}

/// Where a worktree keeps the artifact implementation identity that cargo cells watch.
pub fn identity_stamp_path(repo: &Path) -> PathBuf {
    repo.join(".cache/vibeos-build/artifact-identity.json")
}

/// Write the identity stamp, touching it only when its content changes.
///
/// Cells used to watch this tool's own binary (`current_exe`) and sources. Then ANY
/// tools/vibeos-build change, even a comment in a module the artifact path never reaches
/// (352's diskspace.rs), re-ran every store-eligible cell's build script and relinked every
/// cell DLL in every lane that merged it. They now watch this stamp, which changes exactly
/// when `implementation_identity` does: the sources that decide artifact bytes (recipe,
/// worker, executor, store) and the crate lockfile.
///
/// Cargo compares the stamp's mtime BEFORE it runs any build script, so the stamp must be
/// current before cargo starts, not only when a helper runs: every supervisor refreshes it
/// on open (`Supervisor::open_with_host`), and `tools/build-infra` re-provisions this binary
/// from changed sources before any supervisor exists. A stale stamp would be a false-fresh
/// cell, so failing to write it is an error.
pub fn refresh_identity_stamp(repo: &Path) -> Result<PathBuf> {
    let path = identity_stamp_path(repo);
    let identity = implementation_identity()?;
    write_stamp(
        &path,
        &json!({"schema": identity["schema"], "sources": identity["sources"]}),
    )?;
    Ok(path)
}

/// Where a worktree keeps the toolchain identity that cargo cells watch.
pub fn toolchain_stamp_path(repo: &Path) -> PathBuf {
    repo.join(".cache/vibeos-build/artifact-toolchain.json")
}

/// What of a provisioned worker toolchain can change a cell's bytes: the pinned rustc
/// version and the digest of every file under the mounted toolchain tree and the native
/// tools (llvm-dlltool, libLLVM). The host runtime libraries the provision also mounts
/// (libc, libgcc_s, libstdc++, ...) are left out.
///
/// The store still keys every action on the FULL provision (`toolchain_key`): that is the
/// conservative choice for immutable artifacts and costs only a store miss. But the full key
/// also reached every cargo link's command line (as VIBEOS_ARTIFACT_TOOLCHAIN_ID), so on
/// 2026-12-12 an unattended-upgrades bump of libgcc-s1/libstdc++6 relinked all ~700 cells in
/// every worktree. Measured in the store the same day: 1707 bodies built under both the old
/// and the new libgcc_s/libstdc++, otherwise identical actions, produced byte-identical
/// archives in all 1707 cases.
pub fn toolchain_output_identity(provision: &Value) -> Result<Value> {
    let mounted = provision["mounted_inputs"]
        .as_object()
        .ok_or("provision missing mounted inputs")?;
    let kept: serde_json::Map<String, Value> = mounted
        .iter()
        .filter(|(k, _)| k.starts_with("/toolchain/") || k.starts_with("/native-tools/"))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if !kept.keys().any(|k| k == "/toolchain/bin/rustc") {
        return Err("provision does not digest /toolchain/bin/rustc".into());
    }
    Ok(json!({
        "schema": "vibeos-artifact-toolchain-output-v1",
        "rustc": provision["rustc"],
        "mounted_inputs": kept,
    }))
}

/// Write the toolchain stamp for a provision, touching it only when its content changes.
/// Every supervisor calls this right after provisioning, before any cargo runs under it.
pub fn refresh_toolchain_stamp(repo: &Path, provision: &Value) -> Result<PathBuf> {
    let path = toolchain_stamp_path(repo);
    write_stamp(&path, &toolchain_output_identity(provision)?)?;
    Ok(path)
}

fn write_stamp(path: &Path, value: &Value) -> Result<()> {
    let mut text = crate::json::canonical(value)?;
    text.push('\n');
    if std::fs::read(path).ok().as_deref() == Some(text.as_bytes()) {
        return Ok(());
    }
    let dir = path
        .parent()
        .ok_or("identity stamp has no parent directory")?;
    std::fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    std::io::Write::write_all(&mut tmp, text.as_bytes())?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// What a cell must watch so that a change to this implementation reruns it: the identity
/// stamp (refreshed here too), plus the retired Python implementation where it still exists.
pub fn implementation_watches(repo: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = std::collections::BTreeSet::new();
    paths.insert(refresh_identity_stamp(repo)?);
    for name in [
        "artifact_runtime.py",
        "artifact_inputs.py",
        "artifact_executor.py",
        "artifact_worker.py",
        "artifact_store.py",
        "artifact_config.py",
        "build_infra_compat.py",
    ] {
        let path = repo.join("tools").join(name);
        if path.is_file() {
            paths.insert(path);
        }
    }
    Ok(paths.into_iter().collect())
}

#[cfg(test)]
mod identity_tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Modules a source file names through `crate::` or `super::` (outside its tests).
    fn referenced_modules(text: &str, modules: &BTreeSet<String>) -> BTreeSet<String> {
        let code = text.split("#[cfg(test)]").next().unwrap_or(text);
        let mut found = BTreeSet::new();
        for prefix in ["crate::", "super::"] {
            for (at, _) in code.match_indices(prefix) {
                let rest = &code[at + prefix.len()..];
                // `crate::x`, or a group `crate::{x, y::z}`: take each leading path segment.
                let names: Vec<&str> = match rest.strip_prefix('{') {
                    Some(group) => group[..group.find('}').unwrap_or(group.len())]
                        .split(',')
                        .map(|item| item.trim().split("::").next().unwrap_or(""))
                        .collect(),
                    None => vec![rest
                        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .next()
                        .unwrap_or("")],
                };
                found.extend(
                    names
                        .into_iter()
                        .filter(|n| modules.contains(*n))
                        .map(String::from),
                );
            }
        }
        found
    }

    /// Edges the scan sees that the artifact path never executes, each with its reason.
    /// Every entry must still exist, so a stale exclusion fails too.
    const NOT_ARTIFACT_PATH: [(&str, &str, &str); 3] = [
        (
            "build_policy",
            "cargo_orchestrate",
            "build_policy::dispatch's `build_policy_ensure_host_jobs` API entry provisions the \
             host-jobs binary for the build driver; no artifact request reaches it",
        ),
        (
            "build_policy",
            "build_reporting",
            "re-exported for the build driver's callers: broker status, ninja work counts and \
             cache statistics. It sets no option or environment of a compile",
        ),
        (
            "artifact_executor",
            "stage_supervision",
            "re-exported for the build driver's callers: how long a build stage may run. No \
             artifact action runs through it",
        ),
    ];

    /// A module the artifact path reaches but the identity omits changes artifact bytes
    /// without changing the stamp cells watch: a false-fresh cell. Dropping any entry from
    /// `implementation_identity` (or calling a new module from one) fails here.
    #[test]
    fn identity_covers_the_artifact_module_closure() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let modules: BTreeSet<String> = std::fs::read_dir(&src)
            .unwrap()
            .filter_map(|e| {
                let name = e.unwrap().file_name().into_string().unwrap();
                name.strip_suffix(".rs").map(String::from)
            })
            .collect();
        let identity = implementation_identity().unwrap();
        let covered: BTreeSet<String> = identity["sources"]
            .as_object()
            .unwrap()
            .keys()
            .filter_map(|k| k.strip_prefix("tools/vibeos-build/src/"))
            .filter_map(|k| k.strip_suffix(".rs"))
            .map(String::from)
            .collect();
        let mut seen = BTreeSet::new();
        let mut todo: Vec<String> = covered
            .iter()
            .filter(|m| *m != "main" && *m != "lib")
            .cloned()
            .collect();
        while let Some(module) = todo.pop() {
            if !seen.insert(module.clone()) {
                continue;
            }
            let text = std::fs::read_to_string(src.join(format!("{module}.rs"))).unwrap();
            let mut reached = referenced_modules(&text, &modules);
            for (from, to, _why) in NOT_ARTIFACT_PATH {
                if from == module {
                    assert!(reached.remove(to), "stale exclusion {from} -> {to}");
                }
            }
            todo.extend(reached.into_iter().filter(|m| !seen.contains(m)));
        }
        let missing: Vec<_> = seen.difference(&covered).collect();
        assert!(
            missing.is_empty(),
            "artifact path reaches modules outside the identity: {missing:?}"
        );
    }

    /// The identity with one source's text replaced: what a build of the edited tool reports.
    fn identity_with(name: &str, edit: impl Fn(&str) -> String) -> (String, String) {
        let (_, bytes) = identity_sources()
            .into_iter()
            .find(|(n, _)| *n == name)
            .unwrap();
        let text = std::str::from_utf8(bytes).unwrap();
        let edited = edit(text);
        assert_ne!(text, edited, "{name}: the edit did nothing");
        let recorded = implementation_identity().unwrap()["sources"][name].clone();
        (
            recorded.as_str().unwrap().to_owned(),
            crate::code_identity::digest(name, edited.as_bytes()),
        )
    }

    /// The case this must never miss: real edits to what the store's recipe gives rustc.
    #[test]
    fn an_edit_that_changes_stored_output_moves_the_identity() {
        let executor = "tools/vibeos-build/src/artifact_executor.rs";
        for (name, from, to) in [
            // Codegen flags of amd64/arm64 kernel bodies, then i386 user bodies.
            (
                executor,
                "true) => Ok(\"-C force-frame-pointers=yes\")",
                "true) => Ok(\"-C force-frame-pointers=no\")",
            ),
            (
                executor,
                "Ok(\"-C target-feature=-sse,-sse2\")",
                "Ok(\"-C target-feature=-sse\")",
            ),
            (
                "tools/vibeos-build/src/build_policy.rs",
                "(\"CARGO_INCREMENTAL\", \"0\".into())",
                "(\"CARGO_INCREMENTAL\", \"1\".into())",
            ),
        ] {
            let (before, after) = identity_with(name, |text| {
                assert!(text.contains(from), "{name} no longer holds {from}");
                text.replacen(from, to, 1)
            });
            assert_ne!(before, after, "{name}: {from} -> {to} was missed");
        }
        // And one more item of shipped code in any source at all.
        for (name, _) in identity_sources() {
            let (before, after) =
                identity_with(name, |text| format!("{text}\npub fn added() {{}}\n"));
            assert_ne!(before, after, "{name}");
        }
    }

    #[test]
    fn a_test_or_comment_edit_leaves_the_identity_alone() {
        for (name, bytes) in identity_sources() {
            let text = std::str::from_utf8(bytes).unwrap();
            if !name.ends_with(".rs") {
                continue;
            }
            let added = format!(
                "{text}\n// a note\n#[cfg(test)]\nmod more_tests {{\n    #[test]\n    fn t() {{}}\n}}\n"
            );
            let (before, after) = identity_with(name, |_| added.clone());
            assert_eq!(before, after, "{name}");
        }
    }

    #[test]
    fn the_module_scan_sees_paths_and_groups() {
        let modules: BTreeSet<String> = ["a", "b", "c", "d"].map(String::from).into();
        let text = "use crate::{a, b::X};\nfn f() { crate::c::go(); }\n#[cfg(test)]\nmod t { use crate::d; }";
        assert_eq!(
            referenced_modules(text, &modules),
            ["a", "b", "c"].map(String::from).into()
        );
    }

    fn provision(libgcc: &str, rustc: &str, dlltool: &str) -> Value {
        let d = |h: &str| json!({"sha256": h.repeat(64), "bytes": 1});
        json!({
            "rustc": format!("{}(ded5c06cf 2025-12-08)", crate::toolchain_pin::rustc_identity_prefix()),
            "mounted_inputs": {
                "/lib/x86_64-linux-gnu/libgcc_s.so.1": d(libgcc),
                "/lib/x86_64-linux-gnu/libstdc++.so.6": d(libgcc),
                "/toolchain/bin/rustc": d(rustc),
                "/native-tools/bin/llvm-dlltool": d(dlltool),
            },
            "runtime_libraries": ["/lib/x86_64-linux-gnu/libgcc_s.so.1"],
        })
    }

    /// A host-library upgrade (2026-12-12 06:06, libgcc-s1/libstdc++6) leaves the stamp
    /// cells watch unchanged; a change to the toolchain or the native tools moves it.
    #[test]
    fn the_toolchain_stamp_ignores_host_libraries_but_not_the_toolchain() {
        let id = |p: Value| toolchain_output_identity(&p).unwrap();
        let base = id(provision("a", "b", "c"));
        assert_eq!(
            base,
            id(provision("f", "b", "c")),
            "host libgcc/libstdc++ moved it"
        );
        assert_ne!(
            base,
            id(provision("a", "e", "c")),
            "a rustc change must move it"
        );
        assert_ne!(
            base,
            id(provision("a", "b", "e")),
            "an llvm-dlltool change must move it"
        );
        let mut renamed = provision("a", "b", "c");
        renamed["rustc"] = json!("rustc 1.93.0");
        assert_ne!(base, id(renamed), "a rustc version change must move it");
        let mut no_rustc = provision("a", "b", "c");
        no_rustc["mounted_inputs"]
            .as_object_mut()
            .unwrap()
            .remove("/toolchain/bin/rustc");
        assert!(toolchain_output_identity(&no_rustc).is_err());

        let repo = tempfile::tempdir().unwrap();
        let stamp = refresh_toolchain_stamp(repo.path(), &provision("a", "b", "c")).unwrap();
        let before = std::fs::metadata(&stamp).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        refresh_toolchain_stamp(repo.path(), &provision("f", "b", "c")).unwrap();
        assert_eq!(
            before,
            std::fs::metadata(&stamp).unwrap().modified().unwrap()
        );
        refresh_toolchain_stamp(repo.path(), &provision("a", "e", "c")).unwrap();
        assert_ne!(
            before,
            std::fs::metadata(&stamp).unwrap().modified().unwrap()
        );
    }

    /// Cells watch the stamp, never this binary or its individual sources, and the stamp is
    /// rewritten only when the identity changes, so an unrelated tool rebuild reruns nothing.
    #[test]
    fn cells_watch_a_stamp_that_moves_only_with_the_identity() {
        let repo = tempfile::tempdir().unwrap();
        let watches = implementation_watches(repo.path()).unwrap();
        let stamp = identity_stamp_path(repo.path());
        assert_eq!(watches, vec![stamp.clone()]);
        let exe = std::env::current_exe().unwrap();
        assert!(!watches.contains(&exe));
        let first = std::fs::metadata(&stamp).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        refresh_identity_stamp(repo.path()).unwrap();
        let again = std::fs::metadata(&stamp).unwrap();
        assert_eq!(
            first.modified().unwrap(),
            again.modified().unwrap(),
            "unchanged identity touched the stamp"
        );
        std::fs::write(&stamp, "{}\n").unwrap();
        refresh_identity_stamp(repo.path()).unwrap();
        let text = std::fs::read_to_string(&stamp).unwrap();
        assert!(
            text.contains("tools/vibeos-build/src/artifact_worker.rs"),
            "{text}"
        );
        assert!(
            !text.contains(exe.to_str().unwrap()),
            "the stamp must not name a per-tree executable"
        );
    }
}
