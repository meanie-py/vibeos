//! Propagate a nested Cargo build's actual inputs into its caller's depfile.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

pub fn inputs(raw: &str, artifact: &Path, workspace: &Path) -> Result<BTreeSet<PathBuf>, String> {
    // A crate emitting both staticlib and rlib gets ONE Cargo depfile; its
    // target may name the rlib even though this caller consumes the staticlib.
    // They come from the same rustc invocation and have the same source closure.
    let outputs = [artifact.to_path_buf(), artifact.with_extension("rlib")];
    let body = outputs
        .iter()
        .find_map(|output| {
            let prefix = format!("{}:", output.to_string_lossy().replace(' ', "\\ "));
            raw.strip_prefix(&prefix)
        })
        .ok_or("unexpected Cargo depfile target")?;
    let mut paths = BTreeSet::new();
    let mut token = String::new();
    let mut chars = body.trim_end().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('\n') => (),
                Some('\r') if chars.next() == Some('\n') => (),
                Some(c @ (' ' | '\t' | '#' | '\\')) => token.push(c),
                _ => return Err("unsupported Cargo depfile escape".into()),
            },
            '$' if chars.next() == Some('$') => token.push('$'),
            '$' | '#' | '\n' | '\r' | '\0' => return Err("unsupported Cargo depfile syntax".into()),
            ' ' | '\t' => {
                if !token.is_empty() {
                    paths.insert(workspace.join(std::mem::take(&mut token)));
                }
            }
            _ => token.push(c),
        }
    }
    if !token.is_empty() {
        paths.insert(workspace.join(token));
    }
    if paths.is_empty() {
        return Err("empty Cargo dependency closure".into());
    }
    // Cargo's .d includes compiler/build-script inputs, but Cargo.toml is tracked
    // internally by Cargo itself. The outer build must also notice a dependency's
    // manifest edit before deciding whether to invoke the nested Cargo at all.
    let mut manifests = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for input in &paths {
        if !input.exists() {
            return Err(format!("missing Cargo prerequisite: {}", input.display()));
        }
        for parent in input.ancestors().skip(1) {
            if !seen.insert(parent.to_path_buf()) {
                break;
            }
            // The workspace's own manifest is the caller's (workspace_inputs::watch): whole,
            // it would relink every cell whenever any crate is added.
            if parent == workspace {
                break;
            }
            // The same directory spelled `x-rust/src/../..`, as `#[path]` and `include!` leave it:
            // skip its manifest, but x-rust's own is still further up this path. Eleven cells
            // relinked on every added crate through it.
            if lexical(parent) == lexical(workspace) {
                continue;
            }
            let manifest = parent.join("Cargo.toml");
            if manifest.is_file() {
                manifests.insert(manifest);
            }
        }
    }
    paths.extend(manifests);
    Ok(paths)
}

/// `path` with `.` and `..` resolved by spelling alone.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            part => out.push(part),
        }
    }
    out
}

pub fn watch(depfile: &Path, artifact: &Path, workspace: &Path) {
    let raw = std::fs::read_to_string(depfile)
        .unwrap_or_else(|e| panic!("read nested Cargo depfile {}: {e}", depfile.display()));
    let inputs =
        inputs(&raw, artifact, workspace).unwrap_or_else(|e| panic!("{}: {e}", depfile.display()));
    for input in inputs {
        println!("cargo:rerun-if-changed={}", input.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `dmusicshared-rust/src/../../shared.rs` reaches the workspace by a spelling that is not
    /// the workspace's own, and its manifest must still be left to `workspace_inputs`.
    #[test]
    fn a_dotted_path_does_not_reach_the_workspace_manifest() {
        let ws = std::env::temp_dir().join(format!("cargo-deps-dotted-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&ws);
        for (file, text) in [
            ("Cargo.toml", ""),
            ("a-rust/Cargo.toml", ""),
            ("a-rust/src/lib.rs", ""),
            ("b-rust/Cargo.toml", ""),
            ("b-rust/src/x.rs", ""),
        ] {
            let p = ws.join(file);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        let out = ws.join("target/liba.a");
        let dotted = ws.join("a-rust/src/../../b-rust/src/x.rs");
        let raw = format!("{}: {}\n", out.display(), dotted.display());
        let got = inputs(&raw, &out, &ws).unwrap();
        let manifests: BTreeSet<PathBuf> = got
            .iter()
            .filter(|p| p.ends_with("Cargo.toml"))
            .map(|p| lexical(p))
            .collect();
        std::fs::remove_dir_all(&ws).unwrap();
        // Both crates' own manifests are inputs; the workspace's is not.
        assert_eq!(
            manifests,
            BTreeSet::from([ws.join("a-rust/Cargo.toml"), ws.join("b-rust/Cargo.toml")])
        );
    }
}
