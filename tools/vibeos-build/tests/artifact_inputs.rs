use serde_json::json;
use std::{fs, path::Path};
use vibeos_build::artifact_inputs::{self as inputs, DiscoverOptions, Discovery};

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn real_locked_resolution_preserves_keys_under_unrelated_workspace_changes() {
    let root = tempfile::Builder::new()
        .prefix("artifact-native-projection-")
        .tempdir()
        .unwrap();
    let repo = root.path();
    put(
        repo,
        "Cargo.toml",
        "[workspace]\nresolver=\"2\"\nmembers=[\"body\",\"dep\",\"unrelated\"]\n",
    );
    for name in ["body", "dep", "unrelated"] {
        let extra = if name == "body" {
            "[dependencies]\ndep={path=\"../dep\"}\n"
        } else {
            ""
        };
        put(
            repo,
            &format!("{name}/Cargo.toml"),
            &format!("[package]\nname=\"{name}\"\nversion=\"0.1.0\"\nedition=\"2021\"\n{extra}"),
        );
        put(
            repo,
            &format!("{name}/src/lib.rs"),
            "pub fn value() -> u8 { 7 }\n",
        );
    }
    put(repo, "Cargo.lock", "version=4\n[[package]]\nname=\"body\"\nversion=\"0.1.0\"\ndependencies=[\"dep\"]\n[[package]]\nname=\"dep\"\nversion=\"0.1.0\"\n[[package]]\nname=\"unrelated\"\nversion=\"0.1.0\"\n");
    let options = DiscoverOptions {
        workspace: Some(repo.to_owned()),
        ..Default::default()
    };
    let context = json!({"target":{},"effective_flags":[],"effective_config":{},"toolchain":{},"environment":{},"execution_policy":"fixture"});
    let baseline = inputs::discover(repo, "body", context.clone(), &options);
    assert_eq!(baseline["eligible"], true, "{}", baseline);
    assert!(baseline["descriptor"]["packages"]
        .get("unrelated")
        .is_none());
    assert!(inputs::unchanged(&baseline));
    put(repo, "unrelated/src/lib.rs", "pub fn unrelated_edit() {}\n");
    assert!(inputs::unchanged(&baseline));
    put(repo, "body/Cargo.toml", "# Formatting is not a compiler input.\n[package]\nname=\"body\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[dependencies]\ndep={path=\"../dep\"}\n");
    assert!(!inputs::unchanged(&baseline));
    let formatted = inputs::discover(repo, "body", context.clone(), &options);
    assert_eq!(formatted["action_key"], baseline["action_key"]);
    assert_ne!(
        formatted["whole_manifest_key"],
        baseline["whole_manifest_key"]
    );
    put(repo, "dep/new-data.txt", "new dependency input\n");
    assert!(!inputs::unchanged(&formatted));
    let changed = inputs::discover(repo, "body", context, &options);
    assert_ne!(changed["action_key"], baseline["action_key"]);
    let missing = inputs::discover(repo, "body", json!({}), &options);
    assert_eq!(missing["eligible"], true);
    assert!(missing["action_key"].is_null());
    assert!(missing["source_projection_key"].is_string());
}

#[test]
fn rereading_a_changed_file_and_unsupported_native_inputs_fail_loudly() {
    let root = tempfile::tempdir().unwrap();
    put(root.path(), "body/src/lib.rs", "pub fn initial() {}\n");
    let mut state = Discovery::new(root.path(), root.path(), json!({})).unwrap();
    let source = root.path().join("body/src/lib.rs");
    state.read(&source).unwrap();
    fs::write(&source, "pub fn changed() {}\n").unwrap();
    assert!(state
        .read(&source)
        .unwrap_err()
        .message
        .contains("changed during discovery"));
    state.roots.insert("body".into(), root.path().join("body"));
    state
        .audit_source(
            "body",
            &source,
            b"#[link(name=\"absent\", kind=\"dylib\")] extern \"C\" {}\n",
        )
        .unwrap();
    assert!(state
        .audit_source(
            "body",
            &source,
            b"#[link(name=\"absent\", kind=\"static\")] extern \"C\" {}\n"
        )
        .unwrap_err()
        .message
        .contains("native library input unsupported"));
    assert!(state
        .audit_source(
            "body",
            &source,
            b"// include!(\"../../outside\")\npub fn safe() {}\n"
        )
        .is_ok());
    assert!(state
        .audit_source(
            "body",
            &source,
            b"pub const QUOTE:char='\"'; include!(\"../../outside\");"
        )
        .is_err());
}

#[test]
fn nested_comments_preserve_raw_strings_and_descriptor_lists_stay_atomic() {
    let source = "r##\"/* text */\"## /* nested /* inner */ outer */ '\"' // ü\nend";
    let stripped = inputs::without_comments(source).unwrap();
    assert!(stripped.starts_with("r##\"/* text */\"## "));
    assert!(stripped.ends_with("\nend"));
    assert_eq!(stripped.chars().count(), source.chars().count());
    assert!(inputs::without_comments("/* unfinished").is_err());
    assert!(inputs::without_comments("r###\"unfinished").is_err());
    assert_eq!(
        inputs::explain(
            &json!({"ordered":[1,2],"null":null}),
            &json!({"ordered":[2,1]})
        ),
        json!([
            {"field":"/null","before":null,"after":null,"absent_before":false,"absent_after":true},
            {"field":"/ordered","before":[1,2],"after":[2,1]}
        ])
    );
}

#[test]
fn streaming_api_frames_errors_and_keeps_subsequent_requests_usable() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new(env!("CARGO_BIN_EXE_vibeos-build"))
        .arg("--api-jsonl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"malformed json\n{\"op\":\"artifact_inputs_canonical\",\"kwargs\":{\"value\":{\"b\":2,\"a\":1}}}\n").unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let lines: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].get("error").is_some());
    assert_eq!(lines[1]["ok"], "{\"a\":1,\"b\":2}");
}

#[test]
fn cached_discovery_is_reused_only_while_settled_inputs_are_unchanged() {
    let root = tempfile::Builder::new()
        .prefix("artifact-discovery-cache-")
        .tempdir()
        .unwrap();
    let repo = root.path();
    put(
        repo,
        "Cargo.toml",
        "[workspace]\nresolver=\"2\"\nmembers=[\"body\",\"dep\"]\n",
    );
    put(
        repo,
        "body/Cargo.toml",
        "[package]\nname=\"body\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[dependencies]\ndep={path=\"../dep\"}\n",
    );
    put(
        repo,
        "dep/Cargo.toml",
        "[package]\nname=\"dep\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    );
    put(repo, "body/src/lib.rs", "pub fn value() -> u8 { 7 }\n");
    put(repo, "dep/src/lib.rs", "pub fn value() -> u8 { 7 }\n");
    put(repo, "Cargo.lock", "version=4\n[[package]]\nname=\"body\"\nversion=\"0.1.0\"\ndependencies=[\"dep\"]\n[[package]]\nname=\"dep\"\nversion=\"0.1.0\"\n");
    let cache = repo.join(".cache/artifact-discovery");
    fs::create_dir_all(cache.join("stale-identity")).unwrap();
    let options = DiscoverOptions {
        workspace: Some(repo.to_owned()),
        ..Default::default()
    };
    let context = json!({"target":{},"effective_flags":[],"effective_config":{},"toolchain":{},"environment":{},"execution_policy":"fixture"});
    let cached = |context: &serde_json::Value| {
        inputs::discover_cached(repo, "body", context.clone(), &options, &cache)
    };
    // Inputs written under 2 s ago are never recorded: an edit in the same timestamp tick
    // would keep their stamps.
    let racy = cached(&context);
    assert_eq!(racy["eligible"], true, "{racy}");
    assert!(racy["provenance"]["cache"]
        .as_str()
        .unwrap()
        .contains("not recorded"));
    std::thread::sleep(std::time::Duration::from_millis(2100));
    let first = cached(&context);
    assert_eq!(first["provenance"]["cache"], "miss (recorded)");
    assert!(!cache.join("stale-identity").exists());
    let hit = cached(&context);
    assert_eq!(hit["provenance"]["cache"], "hit");
    assert_eq!(hit["action_key"], first["action_key"]);
    assert_eq!(hit["descriptor"], first["descriptor"]);
    let fresh = inputs::discover(repo, "body", context.clone(), &options);
    assert_eq!(fresh["action_key"], hit["action_key"]);
    // Other key material is a different record.
    let mut other = context.clone();
    other["execution_policy"] = json!("other");
    assert_ne!(cached(&other)["provenance"]["cache"], "hit");
    // A same-size edit of a dependency's source is seen.
    put(repo, "dep/src/lib.rs", "pub fn value() -> u8 { 8 }\n");
    let edited = cached(&context);
    assert_ne!(edited["provenance"]["cache"], "hit");
    assert_ne!(edited["action_key"], first["action_key"]);
    // So is a new file in a package directory.
    std::thread::sleep(std::time::Duration::from_millis(2100));
    assert_eq!(cached(&context)["provenance"]["cache"], "miss (recorded)");
    put(repo, "dep/data.txt", "new input\n");
    assert_ne!(cached(&context)["provenance"]["cache"], "hit");
}

#[test]
fn target_dependency_tables_and_external_modules_are_projected() {
    let root = tempfile::Builder::new()
        .prefix("artifact-target-external-")
        .tempdir()
        .unwrap();
    let repo = root.path();
    put(
        repo,
        "Cargo.toml",
        "[workspace]\nresolver=\"2\"\nmembers=[\"body\",\"dep\",\"shared\"]\n",
    );
    let body_manifest = |cfg: &str| {
        format!("[package]\nname=\"body\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[target.'{cfg}'.dependencies]\ndep={{path=\"../dep\"}}\n")
    };
    put(repo, "body/Cargo.toml", &body_manifest("cfg(windows)"));
    put(
        repo,
        "dep/Cargo.toml",
        "[package]\nname=\"dep\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    );
    put(
        repo,
        "shared/Cargo.toml",
        "[package]\nname=\"shared\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    );
    put(repo, "shared/src/lib.rs", "pub fn shared() {}\n");
    put(
        repo,
        "shared/src/tables.rs",
        "pub const TABLE: [u8; 2] = [1, 2];\n",
    );
    put(
        repo,
        "body/src/lib.rs",
        "#[path = \"../../shared/src/tables.rs\"]\nmod tables;\npub fn value() -> u8 { tables::TABLE[0] }\n",
    );
    put(repo, "dep/src/lib.rs", "pub fn value() -> u8 { 7 }\n");
    put(repo, "Cargo.lock", "version=4\n[[package]]\nname=\"body\"\nversion=\"0.1.0\"\ndependencies=[\"dep\"]\n[[package]]\nname=\"dep\"\nversion=\"0.1.0\"\n[[package]]\nname=\"shared\"\nversion=\"0.1.0\"\n");
    let options = DiscoverOptions {
        workspace: Some(repo.to_owned()),
        ..Default::default()
    };
    let context = json!({"target":{},"effective_flags":[],"effective_config":{},"toolchain":{},"environment":{},"execution_policy":"fixture"});
    let first = inputs::discover(repo, "body", context.clone(), &options);
    assert_eq!(first["eligible"], true, "{first}");
    let packages = first["descriptor"]["packages"].as_object().unwrap();
    // The gated dependency is projected, sources and all.
    assert!(packages.contains_key("dep"));
    assert!(packages["body"]["target_dependencies"]["cfg(windows)"].is_object());
    // A package without a target table carries no new field, so its key is unchanged.
    assert!(packages["dep"].get("target_dependencies").is_none());
    // The external module is a data input, stamped like any read.
    assert!(first["descriptor"]["data_inputs"]
        .get("shared/src/tables.rs")
        .is_some());
    assert!(first["provenance"]["stamps"]
        .as_object()
        .unwrap()
        .keys()
        .any(|k| k.ends_with("shared/src/tables.rs")));
    // Cargo metadata reports the gated edge the same whatever the cfg says; the key must not.
    put(repo, "body/Cargo.toml", &body_manifest("cfg(unix)"));
    let recfg = inputs::discover(repo, "body", context.clone(), &options);
    assert_eq!(recfg["eligible"], true, "{recfg}");
    assert_ne!(recfg["action_key"], first["action_key"]);
    // An edit of the external module changes the key.
    put(
        repo,
        "shared/src/tables.rs",
        "pub const TABLE: [u8; 2] = [3, 4];\n",
    );
    let edited = inputs::discover(repo, "body", context.clone(), &options);
    assert_ne!(edited["action_key"], recfg["action_key"]);
    // An external module that declares modules of its own is refused.
    put(
        repo,
        "shared/src/tables.rs",
        "mod more;\npub const TABLE: [u8; 2] = [3, 4];\n",
    );
    let nested = inputs::discover(repo, "body", context.clone(), &options);
    assert_eq!(nested["eligible"], false);
    assert!(nested["reasons"][0]
        .as_str()
        .unwrap()
        .contains("declares modules of its own"));
    // A target table may hold only dependencies.
    put(
        repo,
        "shared/src/tables.rs",
        "pub const TABLE: [u8; 2] = [3, 4];\n",
    );
    put(repo, "body/Cargo.toml", "[package]\nname=\"body\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[target.'cfg(windows)'.build-dependencies]\ndep={path=\"../dep\"}\n");
    let build_deps = inputs::discover(repo, "body", context, &options);
    assert_eq!(build_deps["eligible"], false);
}
