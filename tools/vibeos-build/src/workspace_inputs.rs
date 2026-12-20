//! What of the Rust workspace's Cargo.toml and Cargo.lock can change a build's output.
//!
//! Every cargo cell depended on both files whole. Adding one crate edits the member list and
//! the lock, so it rebuilt all ~707 cells of every arch in every lane that merged it: 24 of
//! master's 142 merges in the week to 2026-12-19 were wide for that reason alone, while the
//! parts projected here changed in one.
//!
//! Left out, and why that is safe:
//! - `workspace.members`. Cells build with `-p`, so a new member changes nothing for them.
//!   REMOVING one does: cargo refuses a package that is no longer a member. So crate
//!   directories the list does not name are recorded, and dropping a member whose directory
//!   stays moves the projection instead of leaving a warm build green on a broken tree.
//! - Lock entries of path crates: their name, version and dependencies are copied from
//!   manifests each cell already depends on. Kept is the one thing only the lock knows: which
//!   version an edge picks where several of one package are locked.
//!
//! Everything else is kept, unknown keys included: a new kind of entry rebuilds too much,
//! never too little.
use crate::{Error, Result};
use serde_json::{json, Map, Value};
use std::{collections::BTreeSet, fs, path::Path};

fn toml(path: &Path) -> Result<(String, Value)> {
    let text = fs::read_to_string(path)
        .map_err(|e| Error::new(format!("read {}: {e}", path.display())))?;
    let value = ::toml::from_str(&text)
        .map_err(|e| Error::new(format!("parse {}: {e}", path.display())))?;
    Ok((text, value))
}

/// The manifest without its plain member list, plus the crate directories it does not name.
fn manifest(mut value: Value, directories: &BTreeSet<String>) -> Value {
    let members: Vec<String> = value["workspace"]["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m.as_str())
        .map(|m| m.trim_start_matches("./").trim_end_matches('/').to_owned())
        .collect();
    // A glob or a nested path is not checked against `directories`, so it stays literal.
    let (plain, kept): (Vec<_>, Vec<_>) = members
        .into_iter()
        .partition(|m| !m.contains(['*', '?', '[', '/']));
    let plain: BTreeSet<String> = plain.into_iter().collect();
    if let Some(workspace) = value.get_mut("workspace").and_then(Value::as_object_mut) {
        workspace.insert("members".into(), json!(kept));
    }
    let unlisted: Vec<_> = directories.difference(&plain).collect();
    json!({"manifest": value, "unlisted_crates": unlisted})
}

/// The lock without what path crates' own manifests already say.
fn lock(mut value: Value) -> Value {
    let packages = value["package"].as_array().cloned().unwrap_or_default();
    let external: BTreeSet<String> = packages
        .iter()
        .filter(|p| p.get("source").is_some())
        .filter_map(|p| p["name"].as_str().map(String::from))
        .collect();
    let kept: Vec<Value> = packages
        .into_iter()
        .filter_map(|package| {
            if package.get("source").is_some() {
                return Some(package);
            }
            // An edge says something its manifest does not only where the lock holds several
            // versions of that package: cargo then writes `name version`, else just `name`.
            let edges: Vec<Value> = package["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|d| {
                    d.as_str()
                        .and_then(|d| d.split_once(' '))
                        .is_some_and(|(name, _)| external.contains(name))
                })
                .cloned()
                .collect();
            (!edges.is_empty()).then(|| json!({"name": package["name"], "dependencies": edges}))
        })
        .collect();
    if let Some(map) = value.as_object_mut() {
        map.insert("package".into(), Value::Array(kept));
    }
    value
}

/// Rewrite `<dir>/inputs.json` if it changed, then `<dir>/raw`, the exact bytes it was made
/// from: reactos-link trusts the projection only while those match the files.
pub fn refresh(workspace: &Path, dir: &Path) -> Result<bool> {
    let (manifest_text, manifest_value) = toml(&workspace.join("Cargo.toml"))?;
    let (lock_text, lock_value) = toml(&workspace.join("Cargo.lock"))?;
    let mut directories = BTreeSet::new();
    for entry in fs::read_dir(workspace)? {
        let entry = entry?;
        if entry.path().join("Cargo.toml").is_file() {
            directories.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    let mut projection = Map::new();
    projection.insert("workspace".into(), manifest(manifest_value, &directories));
    projection.insert("lock".into(), lock(lock_value));
    let mut text = serde_json::to_string_pretty(&Value::Object(projection))?;
    text.push('\n');
    fs::create_dir_all(dir)?;
    let changed = crate::ccdb_shards::write_if_changed(&dir.join("inputs.json"), text.as_bytes())?;
    crate::ccdb_shards::write_if_changed(
        &dir.join("raw"),
        format!("{manifest_text}\0{lock_text}").as_bytes(),
    )?;
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n\
        [profile.release]\npanic = \"abort\"\n";
    const LOCK: &str = "version = 4\n\
        [[package]]\nname = \"a\"\nversion = \"0.1.0\"\ndependencies = [\"b\", \"bitflags 2.0.0\"]\n\
        [[package]]\nname = \"b\"\nversion = \"0.1.0\"\n\
        [[package]]\nname = \"bitflags\"\nversion = \"1.3.2\"\nsource = \"registry+x\"\nchecksum = \"11\"\n\
        [[package]]\nname = \"bitflags\"\nversion = \"2.0.0\"\nsource = \"registry+x\"\nchecksum = \"22\"\n";

    struct Fixture(tempfile::TempDir);
    impl Fixture {
        fn new() -> Self {
            let f = Self(tempfile::tempdir().unwrap());
            f.write("Cargo.toml", MANIFEST);
            f.write("Cargo.lock", LOCK);
            f.write("a/Cargo.toml", "");
            f.write("b/Cargo.toml", "");
            assert!(f.refresh());
            assert!(
                !f.refresh(),
                "an unchanged workspace rewrote the projection"
            );
            f
        }
        fn write(&self, path: &str, text: &str) {
            let path = self.0.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        fn refresh(&self) -> bool {
            refresh(self.0.path(), &self.0.path().join("out")).unwrap()
        }
        fn edit(&self, file: &str, from: &str, to: &str) -> bool {
            let text = fs::read_to_string(self.0.path().join(file)).unwrap();
            assert!(text.contains(from), "{from}");
            self.write(file, &text.replacen(from, to, 1));
            self.refresh()
        }
    }

    #[test]
    fn adding_a_crate_leaves_the_projection_alone() {
        let f = Fixture::new();
        f.write("c/Cargo.toml", "");
        let entry = "[[package]]\nname = \"c\"\nversion = \"0.1.0\"\ndependencies = [\"b\"]\n";
        f.write(
            "Cargo.lock",
            &LOCK.replacen("version = 4\n", &format!("version = 4\n{entry}"), 1),
        );
        f.write(
            "Cargo.toml",
            &MANIFEST.replace("\"b\"]", "\"b\", # why c\n \"c\"]"),
        );
        assert!(!f.refresh());
        let raw = fs::read_to_string(f.0.path().join("out/raw")).unwrap();
        assert!(
            raw.contains("# why c") && raw.contains(entry),
            "raw must follow the files"
        );
    }

    #[test]
    fn anything_that_can_change_output_moves_it() {
        for (file, from, to) in [
            (
                "Cargo.toml",
                "panic = \"abort\"",
                "panic = \"abort\"\nopt-level = 1",
            ),
            ("Cargo.toml", "resolver = \"2\"", "resolver = \"1\""),
            (
                "Cargo.toml",
                "[profile.release]",
                "[profile.release.package.a]\ndebug = 0\n[profile.release]",
            ),
            (
                "Cargo.toml",
                "[profile.release]",
                "[patch.crates-io]\nbitflags = { path = \"b\" }\n[profile.release]",
            ),
            // The crate stays on disk but cargo would refuse to build it.
            ("Cargo.toml", "\"a\", ", ""),
            ("Cargo.toml", "\"b\"]", "\"b\", \"nested/*\"]"),
            ("Cargo.lock", "checksum = \"22\"", "checksum = \"23\""),
            ("Cargo.lock", "version = \"1.3.2\"", "version = \"1.3.3\""),
            // The same two locked versions, but `a` now resolves to the other one.
            ("Cargo.lock", "\"bitflags 2.0.0\"", "\"bitflags 1.3.2\""),
            ("Cargo.lock", "version = 4", "version = 3"),
        ] {
            assert!(
                Fixture::new().edit(file, from, to),
                "{file}: {from} -> {to}"
            );
        }
    }

    #[test]
    fn a_file_it_cannot_read_is_an_error() {
        let f = Fixture::new();
        f.write("Cargo.lock", "version = [");
        assert!(refresh(f.0.path(), &f.0.path().join("out")).is_err());
        fs::remove_file(f.0.path().join("Cargo.lock")).unwrap();
        assert!(refresh(f.0.path(), &f.0.path().join("out")).is_err());
    }
}
