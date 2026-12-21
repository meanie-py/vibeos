//! Where a flipped TU's C twin is read from once the C leaves the repo.
//!
//! `VIBEOS_C_ORACLE_ROOT` names a tree laid out like the repo that holds our baseline C
//! (`tools/codegen upstream oracle` will materialize it; it is planned, not built: until then
//! export one from git by hand). For every TU in the cohab registry the oracle's copy wins over the repo's, and the corpus keeps the repo-relative path, so a rule
//! cannot tell where a twin came from. Anything else in that tree is ignored.
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const ENV: &str = "VIBEOS_C_ORACLE_ROOT";
pub const REGISTRY: &str = "tools/cohab-registry.json";

/// The oracle root, when set. Set but not a directory is an error: reading on without it
/// would leave every C comparison with nothing to compare.
pub fn from_env() -> Result<Option<PathBuf>, String> {
    let Some(root) = std::env::var_os(ENV).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let root = PathBuf::from(root);
    if !root.is_dir() {
        return Err(format!("{ENV}={}: not a directory", root.display()));
    }
    Ok(Some(root))
}

/// The registry's flipped TUs: `(repo-relative C path, owning crate)`, in path order.
pub fn flipped(root: &Path) -> Result<Vec<(PathBuf, String)>, String> {
    let path = root.join(REGISTRY);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let all: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(all
        .into_iter()
        .map(|(c, row)| {
            let krate = row["rust_crate"].as_str().unwrap_or("an unnamed crate");
            (PathBuf::from(c), krate.to_owned())
        })
        .collect())
}

/// Where to read the repo-relative C file `relative` from disk, for a rule that wants text
/// the corpus does not hold: the oracle's copy of a flipped TU, else the repo's.
pub fn source_path(root: &Path, relative: &Path) -> PathBuf {
    static FLIPPED: LazyLock<Option<(PathBuf, HashSet<PathBuf>)>> = LazyLock::new(|| {
        // Both errors already failed the corpus load, which reads the same two inputs.
        let oracle = from_env().ok()??;
        let rows = flipped(crate::twins::root()).ok()?;
        Some((oracle, rows.into_iter().map(|(c, _)| c).collect()))
    });
    FLIPPED
        .as_ref()
        .filter(|(_, rows)| rows.contains(relative))
        .map(|(oracle, _)| oracle.join(relative))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| root.join(relative))
}
