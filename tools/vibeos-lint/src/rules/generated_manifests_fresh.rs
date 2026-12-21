//! The committed cell manifests (sdk/lib/rust/cells/<arch>.jsonl) and boot-media manifests
//! (boot/media/<arch>.json) are DERIVED from the configured build-<arch>, and a local build
//! never reads them: it derives both from build.ninja. So a cell conversion committed without
//! them builds, boots and gates green everywhere a build dir exists, and is stale only for the
//! consumers that have none. The CRT five went to the integrator that way (6c1d7cb13ff: the
//! CRT DLLs still `build:` in the media manifest), caught by hand. Each finding is a manifest
//! `tools/build-infra <kind> --check` reports stale. Fix: `tools/build-infra <kind> --write`.
use crate::{Corpus, Rule};
use std::process::Command;

pub struct GeneratedManifestsFresh;

const KINDS: &[&str] = &["cell-manifest", "media-manifest"];
const ARCHES: &[&str] = &["i386", "amd64", "arm64"];

/// One `--check` run: Ok(findings) on exit 0/1/2, Err on anything else (a tool failure
/// must never read as "fresh"). Exit 2 is "cannot judge": the build lacks a stage the
/// committed manifest fills. It is a finding, not a skip. The gate runs this after fresh
/// cold builds, where a missing stage is itself the regression, and nothing else catches
/// it there: the WoW64 ladder SKIPS when the guests are built but not staged.
fn check(root: &std::path::Path, kind: &str, arch: &str) -> Result<Vec<String>, String> {
    let out = Command::new("bash")
        .arg(root.join("tools/build-infra"))
        .args([kind, "--check", "--arch", arch])
        .current_dir(root)
        .output()
        .map_err(|e| format!("tools/build-infra {kind}: {e}"))?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stale = stderr
        .lines()
        .filter(|l| l.ends_with(&format!("(tools/build-infra {kind} --write)")))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let unjudged = stderr
        .lines()
        .filter(|l| l.contains(": cannot judge: "))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    match out.status.code() {
        Some(0) if stale.is_empty() => Ok(vec![]),
        Some(1) if !stale.is_empty() => Ok(stale),
        Some(2) if !unjudged.is_empty() => Ok(unjudged.into_iter().chain(stale).collect()),
        _ => Err(format!(
            "tools/build-infra {kind} --check --arch {arch} exited {}: {stderr}",
            out.status
        )),
    }
}

impl Rule for GeneratedManifestsFresh {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "generated_manifests_fresh"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut findings = Vec::new();
        for arch in ARCHES {
            // Derived from the configured build dir; with none there is nothing to compare.
            if !corpus
                .root
                .join(format!("build-{arch}/build.ninja"))
                .is_file()
            {
                continue;
            }
            // Nor in a dir that only ever ran `build --headers-only`, which `check` runs itself
            // in a worktree with no build: it stages no media (no SysWOW64 without a built
            // i386), so the derived amd64 list lost every syswow64 row and read "stale" in a
            // fresh worktree whose branch touched no media. A real build removes the mark
            // (vibeos-build HEADERS_ONLY_MARK) before it writes.
            if corpus
                .root
                .join(format!("build-{arch}/.vibeos-headers-only"))
                .exists()
            {
                continue;
            }
            for kind in KINDS {
                findings.extend(check(&corpus.root, kind, arch)?);
            }
        }
        Ok(findings)
    }
    fn source_sets(&self) -> &'static [crate::SourceSet] {
        &[]
    }
}
