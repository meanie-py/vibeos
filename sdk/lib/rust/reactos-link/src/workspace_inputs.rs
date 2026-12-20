//! Which files stand for the workspace's Cargo.toml and Cargo.lock as build-script inputs.
//!
//! Ninja's `vibeos_rust_workspace_inputs` edge (vibeos-build `workspace-inputs`) writes what of
//! the two can change a cell's output to `inputs.json`, only when that changes. Watching the
//! files whole relinked every cell whenever any crate was added to the workspace. Standalone
//! (no crate imports) so tools/test_nested_cargo_deps.py can build it with `#[path]`.
use std::path::{Path, PathBuf};

/// The projection, when this tree has one made from the files as they are now; else the two
/// files themselves (a tree configured before it, or Cargo run outside Ninja after an edit):
/// correct, only coarser.
pub fn files(build_dir: &Path, workspace: &Path) -> Vec<PathBuf> {
    let dir = build_dir.join("CMakeFiles/rust-workspace-inputs");
    let projection = dir.join("inputs.json");
    let whole = ["Cargo.toml", "Cargo.lock"].map(|name| workspace.join(name));
    let fresh = || {
        let raw = std::fs::read(dir.join("raw")).ok()?;
        let [manifest, lock] = [std::fs::read(&whole[0]).ok()?, std::fs::read(&whole[1]).ok()?];
        Some(projection.is_file() && raw == [manifest, lock].join(&0))
    };
    if fresh() == Some(true) { vec![projection] } else { whole.to_vec() }
}

pub fn watch(build_dir: &Path, workspace: &Path) {
    for file in files(build_dir, workspace) {
        println!("cargo:rerun-if-changed={}", file.display());
    }
}

/// Whether `path` is the workspace's own manifest or lock, under any spelling of the repo
/// (the artifact store names the worktree, cells the canonical mount).
#[allow(dead_code)]
pub fn is_workspace_file(path: &Path) -> bool {
    path.ends_with("sdk/lib/rust/Cargo.toml") || path.ends_with("sdk/lib/rust/Cargo.lock")
}
