//! Compile-based detector for Rust match patterns that silently bind unresolved constants.
use crate::binary::{BinaryContext, CheckOutput};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const DEFAULT_TARGET: &str = "x86_64-pc-windows-gnu";
const FORCE_WARN: &[&str] = &[
    "--force-warn",
    "unreachable_patterns",
    "--force-warn",
    "unused_variables",
    "--force-warn",
    "non_snake_case",
];
const ARM64_EXCLUDES: &[&str] = &["hal-rust"];

/// The workspace packages this scan checks: the library crates, where the translated code
/// lives. Not the `-cargo` cells (726 link shims, ~15 lines each, whose build scripts link
/// against this worktree's build dir: legide-cargo refuses x86_64, a stale
/// compile_commands entry panics reactos-link's replay), and not the host-side harnesses
/// (`-difftest`, `-test`, `-tests`, `-harness`, `-fuzz`, the convention the source rules
/// skip too) or anything nested in one (`rtl-sync-difftest/fake-nt`), whose build scripts
/// compile host C. `cargo check --workspace` ran all of those build scripts and never
/// completed in a lane (2026-12-13). Names come from `cargo metadata --no-deps` (package
/// names are not member paths), so a new crate needs no edit here.
fn scanned_packages(workspace: &Path, metadata: &str) -> Result<Vec<String>, String> {
    let v: Value = serde_json::from_str(metadata)
        .map_err(|e| format!("scan_bind_all_matches: cargo metadata: {e}"))?;
    let skip = regex(r"(-cargo|-difftest|-test|-tests|-harness|-fuzz)$");
    let mut out = Vec::new();
    for p in v["packages"]
        .as_array()
        .ok_or("cargo metadata: no packages")?
    {
        let (Some(name), Some(manifest)) = (p["name"].as_str(), p["manifest_path"].as_str()) else {
            return Err("cargo metadata: package without name or manifest_path".into());
        };
        let rel = Path::new(manifest)
            .parent()
            .and_then(|d| d.strip_prefix(workspace).ok())
            .ok_or_else(|| {
                format!(
                    "cargo metadata: {manifest} is outside {}",
                    workspace.display()
                )
            })?;
        let host_only = rel
            .components()
            .any(|c| skip.is_match(&c.as_os_str().to_string_lossy()));
        if !host_only {
            out.push(name.to_owned());
        }
    }
    out.sort();
    Ok(out)
}

fn metadata(workspace: &Path) -> Result<String, String> {
    let o = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
        ])
        .current_dir(workspace)
        .env_remove("RUSTC_BOOTSTRAP")
        .output()
        .map_err(|e| format!("scan_bind_all_matches: cannot run cargo metadata: {e}"))?;
    if !o.status.success() {
        return Err(format!(
            "scan_bind_all_matches: cargo metadata failed:\n{}",
            String::from_utf8_lossy(&o.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}
fn regex(pattern: &str) -> &'static regex::Regex {
    static MAP: OnceLock<
        std::sync::Mutex<std::collections::BTreeMap<String, &'static regex::Regex>>,
    > = OnceLock::new();
    let mut map = MAP
        .get_or_init(|| std::sync::Mutex::new(std::collections::BTreeMap::new()))
        .lock()
        .unwrap();
    *map.entry(pattern.to_owned())
        .or_insert_with(|| Box::leak(Box::new(regex::Regex::new(pattern).unwrap())))
}

fn primary_span(diag: &Value) -> String {
    diag.get("spans")
        .and_then(Value::as_array)
        .and_then(|spans| {
            spans
                .iter()
                .find(|s| s.get("is_primary").and_then(Value::as_bool) == Some(true))
        })
        .and_then(|s| {
            Some(format!(
                "{}:{}",
                s.get("file_name")?.as_str()?,
                s.get("line_start")?.as_u64()?
            ))
        })
        .unwrap_or_else(|| "?:?".into())
}
fn const_like(name: &str) -> bool {
    regex(r"^[A-Z][A-Z0-9_]{2,}$").is_match(name)
}
fn is_match_arm(workspace: &Path, location: &str) -> bool {
    let Some((filename, line)) = location.rsplit_once(':') else {
        return true;
    };
    let Ok(line) = line.parse::<usize>() else {
        return true;
    };
    if line == 0 {
        return true;
    }
    let path = if Path::new(filename).is_absolute() {
        PathBuf::from(filename)
    } else {
        workspace.join(filename)
    };
    let Ok(bytes) = std::fs::read(path) else {
        return true;
    };
    let contents = String::from_utf8_lossy(&bytes);
    contents
        .lines()
        .nth(line - 1)
        .map_or(true, |text| text.contains("=>"))
}
/// The source line of `location` and the lines above it, nearest first.
fn lines_at(workspace: &Path, location: &str) -> Vec<String> {
    let Some((filename, line)) = location.rsplit_once(':') else {
        return vec![];
    };
    let Ok(line) = line.parse::<usize>() else {
        return vec![];
    };
    let path = if Path::new(filename).is_absolute() {
        PathBuf::from(filename)
    } else {
        workspace.join(filename)
    };
    let Ok(bytes) = std::fs::read(path) else {
        return vec![];
    };
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.lines().take(line).collect();
    all.iter().rev().map(|l| l.to_string()).collect()
}

/// `--force-warn` exists to see through BLANKET allows (a translated crate's
/// `#![allow(unused)]`). An `#[allow(<lint>)]` written on the item itself is a reviewed
/// decision, and the scan honours it: netstack's sntp.rs `_ => None` arm is unreachable
/// only while proto-ipv6 is off.
fn allowed_here(workspace: &Path, location: &str, lint: &str) -> bool {
    let lines = lines_at(workspace, location);
    // The attribute lines directly above the span (outer attributes stack upward).
    lines
        .iter()
        .skip(1)
        .take_while(|l| l.trim_start().starts_with("#["))
        .any(|l| {
            let l = l.trim();
            l.starts_with("#[allow(") && l.contains(lint)
        })
}
fn warning_name(message: &str, pattern: &str) -> Option<String> {
    regex(pattern).captures(message).map(|c| c[1].to_owned())
}

/// The canonical build path (`tools/canon-run.sh`'s mountpoint).
fn canon() -> PathBuf {
    PathBuf::from(std::env::var_os("VIBEOS_CANON").unwrap_or_else(|| "/tmp/vibeos".into()))
}

/// The worktree's own cargo tree for this scan. One shared `/tmp/scan-bind-all-target`
/// served every worktree until 2026-12-13: lanes blocked on its lock and rebuilt over each
/// other's sources (the fleet isolation law). `prune --trim` reaps it when no cargo holds
/// it and it sat idle (trim.rs).
pub const TARGET_RELDIR: &str = ".cache/vibeos-lint/bindall-target";

/// `cargo check` of the workspace AT THE CANONICAL PATH. Build scripts (reactos-link's
/// `replay_c_archive`) replay `build-<arch>/compile_commands.json`, whose compiler and
/// paths are `/tmp/vibeos/...` because every build runs under canon-run; run from the
/// worktree path they found no compiler, so outside canon-run this scan failed every
/// time ("cargo check failed; scan coverage is incomplete").
fn cargo_command(
    ctx: &BinaryContext,
    workspace: &Path,
    packages: &[String],
) -> Result<std::process::Output, String> {
    let target = if ctx.target.is_empty() {
        DEFAULT_TARGET
    } else {
        ctx.target.as_str()
    };
    let canon = canon();
    // Already inside canon-run (the gate runs some lints there): run cargo directly.
    let mut cmd = if ctx.root == canon {
        Command::new("cargo")
    } else {
        let script = ctx.root.join("tools/canon-run.sh");
        if !script.is_file() {
            return Err(format!(
                "scan_bind_all_matches: {} is missing; this scan must run at the canonical path",
                script.display()
            ));
        }
        let mut c = Command::new("bash");
        c.arg(script).arg("cargo");
        c
    };
    // canon-run maps the cwd into the canonical tree; every path below is canonical.
    let workspace_c = canon.join(
        workspace
            .strip_prefix(&ctx.root)
            .unwrap_or(Path::new("sdk/lib/rust")),
    );
    cmd.current_dir(workspace)
        .arg("check")
        .arg("--release")
        .arg("--message-format=json")
        .arg("--target")
        .arg(target)
        .arg("--manifest-path")
        .arg(workspace_c.join("Cargo.toml"));
    for p in packages {
        cmd.arg("-p").arg(p);
    }
    let mut rustflags = std::env::var("RUSTFLAGS").unwrap_or_default();
    if !rustflags.is_empty() {
        rustflags.push(' ');
    }
    rustflags.push_str(&FORCE_WARN.join(" "));
    let target_dir = std::env::var_os("SCAN_BINDALL_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| canon.join(TARGET_RELDIR));
    cmd.env("RUSTFLAGS", rustflags)
        .env("CARGO_TARGET_DIR", target_dir);
    // This is a stable-toolchain lint. Never inherit or recreate the Python port's
    // RUSTC_BOOTSTRAP=1 escape hatch; remove it from cargo and all its children.
    cmd.env_remove("RUSTC_BOOTSTRAP");
    cmd.output()
        .map_err(|e| format!("scan_bind_all_matches: cannot run cargo check: {e}"))
}
/// A span path under the canonical mount, as the worktree path it is.
fn uncanon(loc: &str, root: &Path) -> String {
    let canon = canon();
    match Path::new(loc).strip_prefix(&canon) {
        Ok(rest) if root != canon => root.join(rest).display().to_string(),
        _ => loc.to_owned(),
    }
}
fn findings_from_json(workspace: &Path, root: &Path, stdout: &str) -> Vec<String> {
    let unused = r"unused variable: `([^`]+)`";
    let snake = r"variable `([^`]+)` should have a snake case name";
    let mut seen = BTreeSet::new();
    let mut findings = Vec::new();
    for line in stdout.lines() {
        let Ok(msg) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if msg.get("reason").and_then(Value::as_str) != Some("compiler-message") {
            continue;
        }
        let diag = &msg["message"];
        let code = diag
            .get("code")
            .and_then(|c| c.get("code"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let text = diag.get("message").and_then(Value::as_str).unwrap_or("");
        let loc = uncanon(&primary_span(diag), root);
        if loc.contains("/.cargo/registry/") {
            continue;
        }
        let finding = if code == "unreachable_patterns" {
            Some(format!("{loc}: [UNREACHABLE] {text}"))
        } else if code == "unused_variables" {
            warning_name(text,unused).filter(|n|const_like(n)&&is_match_arm(workspace,&loc))
                .map(|name|format!("{loc}: [BIND-ALL?] pattern binds `{name}` (const-like name, unused) — likely unresolved constant"))
        } else if code == "non_snake_case" {
            warning_name(text,snake).filter(|n|const_like(n)&&is_match_arm(workspace,&loc))
                .map(|name|format!("{loc}: [CONST-BINDING] variable `{name}` is SCREAMING_CASE — check for unresolved constant in pattern"))
        } else {
            None
        };
        // The allow check reads the source file, so it runs only on a FINDING, once: run
        // per diagnostic (force-warn yields millions) it re-read 400+ GB of source.
        if let Some(f) = finding {
            if seen.insert(f.clone()) && !allowed_here(workspace, &loc, code) {
                findings.push(f);
            }
        }
    }
    findings
}
/// The `cargo check` invocations: `--package`s as given, else the library crates in
/// groups whose standalone feature resolutions agree. One invocation of all ~700 unified
/// their features, which no real build does (each body crate builds alone): netstack-rust
/// turned on virtio-drivers' `alloc`, and vioblk-rust, which shares virtio-drivers, then
/// needed a global allocator it never has (2026-12-13). Within a group unification is a
/// no-op, so each crate is checked as it is built (struct_vs_clang's grouping).
fn groups(ctx: &BinaryContext, workspace: &Path, target: &str) -> Result<Vec<Vec<String>>, String> {
    use rayon::prelude::*;
    if !ctx.packages.is_empty() {
        return Ok(vec![ctx.packages.clone()]);
    }
    let arm64 = target == "aarch64-pc-windows-gnullvm";
    let meta = metadata(workspace)?;
    let names: Vec<String> = scanned_packages(workspace, &meta)?
        .into_iter()
        .filter(|p| !(arm64 && ARM64_EXCLUDES.contains(&p.as_str())))
        .collect();
    // Resolving the groups is one `cargo tree` per crate (711 x ~1.4 CPU-s, serialised on
    // cargo's package-cache lock: ~1,000 CPU-s of a warm scan, 2026-12-13). Feature
    // resolution is a pure function of the manifests, Cargo.lock, the cargo config,
    // cargo's version and the target, so the groups live in the facts store under the
    // content of exactly those. Every path package is a workspace member (checked: the
    // full metadata lists none outside it), so `--no-deps` names every manifest.
    let key = groups_key(workspace, &meta, target, &names)?;
    let store = crate::facts_store::dir(&ctx.root);
    let share = crate::facts_store::enabled();
    if share {
        if let Some(v) = crate::facts_store::get(&store, NS_GROUPS, &key, &ctx.root) {
            if let Ok(g) = serde_json::from_value::<Vec<Vec<String>>>(v) {
                return Ok(g);
            }
        }
    }
    let base = ctx.root.join(TARGET_RELDIR);
    let trees: Vec<Value> = names
        .par_iter()
        .map(|n| {
            crate::rules::struct_vs_clang::resolve_features(workspace, &base, &ctx.root, n, target)
        })
        .collect();
    if let Some((n, t)) = names
        .iter()
        .zip(&trees)
        .find(|(_, t)| t.get("error").is_some())
    {
        return Err(format!(
            "scan_bind_all_matches: cargo tree -p {n} failed; scan coverage is incomplete:\n{}",
            t["error"].as_str().unwrap_or("")
        ));
    }
    let all: Vec<usize> = (0..names.len()).collect();
    let groups: Vec<Vec<String>> = crate::rules::struct_vs_clang::feature_groups(&all, &trees)
        .into_iter()
        .map(|g| g.into_iter().map(|i| names[i].clone()).collect())
        .collect();
    if share {
        let _ = crate::facts_store::put(
            &store,
            NS_GROUPS,
            &key,
            &crate::facts_store::Discovered::default(),
            serde_json::json!(groups),
        );
    }
    Ok(groups)
}

const NS_GROUPS: &str = "bindall-groups-v1";

/// The content `cargo tree`'s feature resolution reads: every member manifest (path,
/// bytes), Cargo.lock, the workspace's cargo config, cargo's version, the target and the
/// selection.
fn groups_key(
    workspace: &Path,
    meta: &str,
    target: &str,
    names: &[String],
) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let v: Value = serde_json::from_str(meta).map_err(|e| e.to_string())?;
    let mut manifests: Vec<PathBuf> = v["packages"]
        .as_array()
        .ok_or("cargo metadata: no packages")?
        .iter()
        .filter_map(|p| p["manifest_path"].as_str().map(PathBuf::from))
        .collect();
    manifests.push(workspace.join("Cargo.toml"));
    manifests.sort();
    let version = Command::new("cargo")
        .arg("-V")
        .current_dir(workspace)
        .output()
        .map_err(|e| format!("cargo -V: {e}"))?;
    let mut h = Sha256::new();
    let mut part = |b: &[u8]| {
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
    };
    part(NS_GROUPS.as_bytes());
    part(target.as_bytes());
    part(&version.stdout);
    part(names.join(",").as_bytes());
    for f in [
        workspace.join("Cargo.lock"),
        workspace.join(".cargo/config.toml"),
    ] {
        part(
            f.strip_prefix(workspace)
                .unwrap()
                .to_string_lossy()
                .as_bytes(),
        );
        part(&std::fs::read(&f).unwrap_or_default());
    }
    for m in manifests {
        let rel = m.strip_prefix(workspace).unwrap_or(&m);
        part(rel.to_string_lossy().as_bytes());
        part(&std::fs::read(&m).map_err(|e| format!("{}: {e}", m.display()))?);
    }
    Ok(crate::facts_store::hex(h.finalize()))
}

fn run_inner(ctx: &BinaryContext, quiet: bool) -> Result<CheckOutput, String> {
    let workspace = ctx.root.join("sdk/lib/rust");
    let manifest = workspace.join("Cargo.toml");
    if !manifest.is_file() {
        return Err(format!(
            "scan_bind_all_matches: missing Rust workspace manifest {}",
            manifest.display()
        ));
    }
    let target = if ctx.target.is_empty() {
        DEFAULT_TARGET
    } else {
        ctx.target.as_str()
    };
    let mut stdout_all = String::new();
    let groups = groups(ctx, &workspace, target)?;
    let packages: usize = groups.iter().map(Vec::len).sum();
    for group in &groups {
        let output = cargo_command(ctx, &workspace, group)?;
        stdout_all.push_str(&String::from_utf8_lossy(&output.stdout));
        if output.status.success() {
            continue;
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail = stderr
            .lines()
            .rev()
            .take(15)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        // The old script reported interesting warnings and returned 1 even when cargo
        // later failed. That is incomplete coverage; fail hard rather than publish a
        // partial diagnostic set as a scan result.
        // rustc's own errors are JSON on stdout; stderr holds cargo's and build scripts'.
        let errors: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|m| m["reason"] == "compiler-message" && m["message"]["level"] == "error")
            .filter_map(|m| m["message"]["rendered"].as_str().map(str::to_owned))
            .take(5)
            .collect();
        return Err(format!(
            "ERROR: cargo check failed (target {target}) for a group of {} package(s); scan \
             coverage is incomplete:\n{}{tail}",
            group.len(),
            errors.join("")
        ));
    }
    let findings = findings_from_json(&workspace, &ctx.root, &stdout_all);
    let mut stdout = String::new();
    if !quiet {
        for f in &findings {
            stdout.push_str(f);
            stdout.push('\n');
        }
    }
    let stderr = format!(
        "\n{} finding(s) [{target}]; {packages} package(s) checked in {} feature group(s)\n",
        findings.len(),
        groups.len()
    );
    Ok(CheckOutput {
        coverage: None,
        stdout,
        stderr,
        returncode: if findings.is_empty() { 0 } else { 1 },
    })
}
/// Native gate behavior: compile the selected target/package scope and fail on findings.
pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    run_inner(ctx, false)
}
/// Optional CLI variant preserving `-q/--quiet` output behavior.
pub fn run_with_quiet(ctx: &BinaryContext, quiet: bool) -> Result<CheckOutput, String> {
    run_inner(ctx, quiet)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn diagnostic(code: &str, message: &str, file: &str, line: u64) -> String {
        serde_json::json!({"reason":"compiler-message","message":{"code":{"code":code},"message":message,"spans":[{"is_primary":true,"file_name":file,"line_start":line}]}}).to_string()
    }
    #[test]
    fn const_name_warnings_are_kept_only_on_match_arms() {
        let d = std::env::temp_dir().join(format!("bind-all-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("x.rs"),"fn f(x:u32) { match x { IRP_MN_QUERY_ID => {}, other => {} } }\nfn g(IRP_MN_UNUSED: u32) {}\n").unwrap();
        let input = [
            diagnostic(
                "unused_variables",
                "unused variable: `IRP_MN_QUERY_ID`",
                "x.rs",
                1,
            ),
            diagnostic(
                "non_snake_case",
                "variable `IRP_MN_QUERY_ID` should have a snake case name",
                "x.rs",
                1,
            ),
            diagnostic(
                "unused_variables",
                "unused variable: `IRP_MN_UNUSED`",
                "x.rs",
                2,
            ),
            diagnostic("unused_variables", "unused variable: `ordinary`", "x.rs", 1),
        ]
        .join("\n");
        let got = findings_from_json(&d, &d, &input);
        assert_eq!(got.len(), 2);
        assert!(got[0].contains("[BIND-ALL?]"));
        assert!(got[1].contains("[CONST-BINDING]"));
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn unreachable_warnings_are_kept_but_registry_noise_is_skipped() {
        let d = std::env::temp_dir();
        let input = [
            diagnostic(
                "unreachable_patterns",
                "unreachable pattern",
                "src/lib.rs",
                12,
            ),
            diagnostic(
                "unreachable_patterns",
                "external",
                "/x/.cargo/registry/src/pkg/lib.rs",
                3,
            ),
            "not json".into(),
        ]
        .join("\n");
        let got = findings_from_json(&d, &d, &input);
        assert_eq!(got.len(), 1);
        assert!(got[0].contains("[UNREACHABLE]"));
    }
    #[test]
    fn missing_source_line_is_kept_for_review() {
        assert!(is_match_arm(Path::new("/no/such/workspace"), "gone.rs:10"));
    }

    #[test]
    fn canonical_span_paths_map_back_to_the_worktree() {
        let root = Path::new("/home/u/lane");
        assert_eq!(
            uncanon("/tmp/vibeos/sdk/lib/rust/x-rust/src/a.rs:12", root),
            "/home/u/lane/sdk/lib/rust/x-rust/src/a.rs:12"
        );
        // Relative (workspace-member) and foreign paths are left alone.
        assert_eq!(uncanon("x-rust/src/a.rs:12", root), "x-rust/src/a.rs:12");
        assert_eq!(uncanon("/opt/other.rs:1", root), "/opt/other.rs:1");
        // Run at the canonical path itself, nothing to map.
        let canon = canon();
        let at = format!("{}/a.rs:1", canon.display());
        assert_eq!(uncanon(&at, &canon), at);
    }

    #[test]
    fn scanned_packages_are_the_library_crates() {
        let pkg = |name: &str, dir: &str| serde_json::json!({"name": name, "manifest_path": format!("/w/{dir}/Cargo.toml")});
        let meta = serde_json::json!({"packages": [
            pkg("ntdll-rust", "ntdll-rust"),
            pkg("netshell-rust", "netshell-rust"),
            pkg("legide-cargo", "legide-cargo"),
            pkg("rtl-difftest", "rtl-difftest"),
            pkg("rtl-sync-fake-nt", "rtl-sync-difftest/fake-nt"),
            pkg("delayimp-notify-hook", "delayimp-rust/hooks/notify"),
            pkg("x-fuzz", "x-fuzz"),
        ]})
        .to_string();
        assert_eq!(
            scanned_packages(Path::new("/w"), &meta).unwrap(),
            ["delayimp-notify-hook", "netshell-rust", "ntdll-rust"]
        );
        let outside = serde_json::json!({"packages": [pkg("a", "../elsewhere")]}).to_string();
        assert!(scanned_packages(Path::new("/w/x"), &outside).is_err());
    }

    #[test]
    fn the_group_key_moves_with_any_manifest_byte_and_the_target() {
        let t = std::env::temp_dir().join(format!("bindall-key-{}", std::process::id()));
        std::fs::create_dir_all(t.join("a-rust")).unwrap();
        std::fs::write(t.join("Cargo.toml"), "[workspace]\nmembers=[\"a-rust\"]\n").unwrap();
        std::fs::write(t.join("Cargo.lock"), "lock").unwrap();
        std::fs::write(t.join("a-rust/Cargo.toml"), "[package]\nname=\"a-rust\"\n").unwrap();
        let meta = serde_json::json!({"packages": [
            {"name": "a-rust", "manifest_path": t.join("a-rust/Cargo.toml")}
        ]})
        .to_string();
        let names = vec!["a-rust".to_owned()];
        let k = |target: &str| groups_key(&t, &meta, target, &names).unwrap();
        let base = k("x86_64-pc-windows-gnu");
        assert_eq!(base, k("x86_64-pc-windows-gnu"));
        assert_ne!(base, k("aarch64-pc-windows-gnullvm"));
        std::fs::write(t.join("a-rust/Cargo.toml"), "[package]\nname=\"a-rust\" \n").unwrap();
        let member = k("x86_64-pc-windows-gnu");
        assert_ne!(base, member);
        std::fs::write(t.join("Cargo.lock"), "lock2").unwrap();
        assert_ne!(member, k("x86_64-pc-windows-gnu"));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn an_allow_on_the_item_itself_is_honoured_and_a_blanket_one_is_not() {
        let d = std::env::temp_dir().join(format!("bindall-allow-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("lib.rs"),
            "#![allow(unreachable_patterns)]\nfn f(a: u8) -> u8 {\n    match a {\n        \
             0 => 1,\n        #[allow(unreachable_patterns)]\n        #[cfg(x)]\n        \
             0 => 2,\n        0 => 3,\n        _ => 4,\n    }\n}\n",
        )
        .unwrap();
        assert!(allowed_here(&d, "lib.rs:7", "unreachable_patterns"));
        // A crate-level `#![allow]` (line 1) and an attribute separated by code do not count.
        assert!(!allowed_here(&d, "lib.rs:8", "unreachable_patterns"));
        assert!(!allowed_here(&d, "lib.rs:7", "unused_variables"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
