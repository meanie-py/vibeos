//! Default vendor registry audit; the writers and reports are `tools/codegen vendored`.
use crate::{
    vendor_registry::{self, AuditSnapshot},
    Corpus, Rule,
};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};

pub struct VendoredRegistry;

fn read(c: &Corpus, path: &str) -> Result<String, String> {
    if let Some(file) = c.file(Path::new(path)) {
        return Ok(file.text.clone());
    }
    fs::read(c.root.join(path))
        .map(|bytes| {
            String::from_utf8_lossy(&bytes)
                .replace("\r\n", "\n")
                .replace('\r', "\n")
        })
        .map_err(|e| format!("{path}: {e}"))
}
impl Rule for VendoredRegistry {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "vendored_registry"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let registry = crate::yaml::parse(&read(c, "vendor.yaml")?)?;
        let started = std::time::Instant::now();
        let snapshot = vendor_registry::inventory(&c.root, &registry, &|p| read(c, p))?;
        if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
            eprintln!(
                "TIMING\tvendor_inventory\t{:.3}\t{} files",
                started.elapsed().as_secs_f64(),
                snapshot.files.len()
            );
        }
        let crates = snapshot
            .file("tools/rust-crates.yaml")
            .map(crate::yaml::parse)
            .transpose()?
            .unwrap_or(Value::Null);
        let problems = vendor_registry::audit(&registry, &crates, &snapshot)?;
        if problems.is_empty() {
            return Ok(vec![]);
        }
        let mut lines = vec![format!(
            "[vendored] {} disagrees with the tree ({} problem(s)):\n",
            c.root.join("vendor.yaml").display(),
            problems.len()
        )];
        lines.extend(problems.into_iter().map(|p| format!("  - {p}")));
        lines.push(
            "\n  vendor.yaml is the source of truth for which C is NOT ours to translate.".into(),
        );
        Ok(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_registry_fails_loudly() {
        let c = Corpus::new(
            Path::new("/nonexistent-vibeos-vendor-fixture").into(),
            vec![],
        );
        assert!(VendoredRegistry
            .run(&c)
            .unwrap_err()
            .contains("vendor.yaml"));
    }
    #[test]
    fn selected_paths_include_version_probes_and_licences() {
        let mut paths = BTreeSet::new();
        vendor_registry::named_inputs(
            &serde_json::json!({"trees":[{"license_file":"COPYING", "version":{"file":"version.h"}}]}),
            &mut paths,
        );
        assert_eq!(
            paths,
            ["COPYING".into(), "version.h".into()].into_iter().collect()
        );
    }
    #[test]
    fn committed_notices_regenerate_byte_for_byte() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let c = Corpus::new(root.into(), vec![]);
        let registry = crate::yaml::parse(&read(&c, "vendor.yaml").unwrap()).unwrap();
        let mut paths = BTreeSet::new();
        vendor_registry::named_inputs(&registry, &mut paths);
        let mut snapshot = AuditSnapshot::default();
        for path in paths {
            if root.join(&path).is_file() {
                snapshot
                    .files
                    .insert(path.clone(), read(&c, &path).unwrap());
            } else if root.join(&path).is_dir() {
                snapshot.directories.insert(path);
            }
        }
        let crates = crate::yaml::parse(&read(&c, "tools/rust-crates.yaml").unwrap()).unwrap();
        let actual = vendor_registry::render_notices(&registry, &snapshot, &crates).unwrap();
        let expected = read(&c, "THIRD-PARTY-NOTICES.md").unwrap();
        let a: Vec<_> = actual.lines().collect();
        let b: Vec<_> = expected.lines().collect();
        let first = a
            .iter()
            .zip(&b)
            .position(|(a, b)| a != b)
            .unwrap_or(a.len().min(b.len()));
        assert!(
            actual == expected,
            "notices first differ at line {}: generated {:?}; committed {:?}",
            first + 1,
            a.get(first..(first + 3).min(a.len())),
            b.get(first..(first + 3).min(b.len()))
        );
    }
    #[test]
    fn every_tree_has_a_reproducible_grant_or_says_why_not() {
        // Ported from tools/test_vendored.py: a registry that names a grant it cannot
        // quote would ship a notices file with a silent hole in it.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        let c = Corpus::new(root.into(), vec![]);
        let registry = crate::yaml::parse(&read(&c, "vendor.yaml").unwrap()).unwrap();
        let mut paths = BTreeSet::new();
        vendor_registry::named_inputs(&registry, &mut paths);
        let mut snapshot = AuditSnapshot::default();
        for path in paths {
            if root.join(&path).is_file() {
                snapshot.files.insert(path.clone(), read(&c, &path).unwrap());
            }
        }
        let reg = vibeos_codegen::vendor_registry::Registry::parse(&registry).unwrap();
        for t in &reg.trees {
            let (source, text) = vendor_registry::license_text(t, &snapshot).unwrap();
            assert!(!text.trim().is_empty(), "{}: empty licence text from {source}", t.name);
        }
    }
}
