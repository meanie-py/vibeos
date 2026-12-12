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
pub fn implementation_identity() -> Result<Value> {
    use sha2::{Digest, Sha256};
    let sources = [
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
        (
            "tools/vibeos-build/Cargo.toml",
            include_bytes!("../Cargo.toml").as_slice(),
        ),
        (
            "tools/vibeos-build/Cargo.lock",
            include_bytes!("../Cargo.lock").as_slice(),
        ),
    ];
    let hashes: BTreeMap<_, _> = sources
        .into_iter()
        .map(|(name, bytes)| (name, format!("{:x}", Sha256::digest(bytes))))
        .collect();
    Ok(
        json!({"schema":"vibeos-artifact-native-policy-v1","sources":hashes,"executable":std::env::current_exe()?}),
    )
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
    let mut text = crate::json::canonical(&json!({
        "schema": identity["schema"],
        "sources": identity["sources"],
    }))?;
    text.push('\n');
    if std::fs::read(&path).ok().as_deref() == Some(text.as_bytes()) {
        return Ok(path);
    }
    let dir = path
        .parent()
        .ok_or("identity stamp has no parent directory")?;
    std::fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    std::io::Write::write_all(&mut tmp, text.as_bytes())?;
    tmp.persist(&path).map_err(|e| e.error)?;
    Ok(path)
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
    const NOT_ARTIFACT_PATH: [(&str, &str, &str); 1] = [(
        "build_policy",
        "cargo_orchestrate",
        "build_policy::dispatch's `build_policy_ensure_host_jobs` API entry provisions the \
         host-jobs binary for the build driver; no artifact request reaches it",
    )];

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

    #[test]
    fn the_module_scan_sees_paths_and_groups() {
        let modules: BTreeSet<String> = ["a", "b", "c", "d"].map(String::from).into();
        let text = "use crate::{a, b::X};\nfn f() { crate::c::go(); }\n#[cfg(test)]\nmod t { use crate::d; }";
        assert_eq!(
            referenced_modules(text, &modules),
            ["a", "b", "c"].map(String::from).into()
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
