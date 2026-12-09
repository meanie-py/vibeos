//! Cargo's per-unit build state under a build dir: every LIBRARY unit's fingerprint dir,
//! and whether it is FRESH (nothing it was compiled from changed since). Shared by the
//! `rust_warnings_deny` gate (vibeos-lint), which reads each unit's cached diagnostics,
//! and `tools/codegen apply-rustc-suggestions`, which applies their fixes; both must
//! refuse a stale unit, and both must agree on which units exist.
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The canonical build mount, as it appears in rustc's paths.
pub const CANON: &str = "/tmp/vibeos/";

/// `<crate>-<16 hex>` fingerprint dir names, and a manifest's `[package] name`.
pub fn regexes() -> &'static (Regex, Regex) {
    static R: OnceLock<(Regex, Regex)> = OnceLock::new();
    R.get_or_init(|| {
        (
            Regex::new(r"^(?P<crate>.+)-(?P<hash>[0-9a-f]{16})$").unwrap(),
            Regex::new(r#"(?m)^\[package\][^\[]*?^name\s*=\s*"([^"]+)""#).unwrap(),
        )
    })
}

/// The cargo target dirs beyond build-<arch> that hold this arch's units, shared with
/// `tools/codegen warning-census`, so the deny gate and the census read the same tree.
/// Privately built bodies compile in body-storage-v1-<arch>-*: before this, the gate read
/// only build-<arch> and passed while freeldr-rust carried 132 static_mut_refs.
const UNIT_DIRS_JSON: &str = include_str!("cargo_unit_dirs.json");

/// Every existing dir matching the shared patterns for `arch`, sorted.
pub fn unit_dirs(repo: &Path, arch: &str) -> Result<Vec<PathBuf>, String> {
    let spec: serde_json::Value =
        serde_json::from_str(UNIT_DIRS_JSON).map_err(|e| format!("cargo_unit_dirs.json: {e}"))?;
    let patterns = spec["patterns"]
        .as_array()
        .ok_or("cargo_unit_dirs.json: no `patterns` array")?;
    let mut dirs = Vec::new();
    for pattern in patterns {
        let pattern = pattern
            .as_str()
            .ok_or("cargo_unit_dirs.json: a pattern is not a string")?
            .replace("{arch}", arch);
        let prefix = pattern
            .strip_suffix('*')
            .ok_or_else(|| format!("cargo_unit_dirs.json: `{pattern}` must end in `*`"))?;
        let full = repo.join(prefix);
        let (Some(parent), Some(stem)) = (full.parent(), full.file_name()) else {
            return Err(format!("cargo_unit_dirs.json: bad pattern `{pattern}`"));
        };
        let stem = stem.to_string_lossy().into_owned();
        let Ok(entries) = std::fs::read_dir(parent) else {
            continue; // no workspace target dir yet: nothing built privately
        };
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with(&stem) && entry.path().is_dir() {
                dirs.push(entry.path());
            }
        }
    }
    dirs.sort();
    Ok(dirs)
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub crate_name: String,
    pub fpdir: PathBuf,
    /// Empty when fresh; otherwise why not.
    pub stale: String,
}

pub fn normalize_path(raw: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let owned = raw.replace('\\', "/");
    let absolute = owned.starts_with('/');
    for p in owned.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                if !parts.is_empty() && parts.last() != Some(&"..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            _ => parts.push(p),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}
pub fn dep_paths(dfile: &Path) -> Result<Vec<String>, String> {
    let contents = fs::read_to_string(dfile).map_err(|e| format!("{}: {e}", dfile.display()))?;
    let first = contents.split('\n').next().unwrap_or("");
    let deps = first.split_once(": ").map(|(_, d)| d).unwrap_or("").trim();
    let mut out = Vec::new();
    let mut start = 0;
    for (index, ch) in deps.char_indices() {
        if ch == ' ' && (index == 0 || deps.as_bytes()[index - 1] != b'\\') {
            if index > start {
                out.push(deps[start..index].replace("\\ ", " "));
            }
            start = index + 1;
        }
    }
    if start < deps.len() {
        out.push(deps[start..].replace("\\ ", " "));
    }
    Ok(out)
}

pub fn package_dirs(repo: &Path) -> BTreeMap<String, PathBuf> {
    let mut found = BTreeMap::new();
    // Match the Python census authority exactly: only indexed Cargo.toml files, in git's
    // path order. An untracked manifest must not silently change dep resolution.
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["ls-files", "-z", "*Cargo.toml"])
        .output();
    let Ok(output) = output else { return found };
    if !output.status.success() {
        return found;
    }
    for raw in output.stdout.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let rel = PathBuf::from(String::from_utf8_lossy(raw).as_ref());
        let path = repo.join(&rel);
        let Ok(contents) = fs::read_to_string(&path) else {
            continue;
        };
        if let Some(m) = regexes().1.captures(&contents) {
            found
                .entry(m[1].to_string())
                .or_insert_with(|| path.parent().unwrap_or(repo).to_path_buf());
        }
    }
    found
}
pub fn resolve_dep(
    dep: &str,
    repo: &Path,
    crate_name: &str,
    packages: &BTreeMap<String, PathBuf>,
) -> Option<PathBuf> {
    if let Some(rest) = dep.strip_prefix(CANON) {
        return Some(repo.join(rest));
    }
    let p = Path::new(dep);
    if p.is_absolute() {
        return Some(p.to_path_buf());
    }
    let bases = [
        packages.get(crate_name).map(PathBuf::as_path),
        Some(&repo.join("sdk/lib/rust")),
        Some(repo),
    ];
    for base in bases.into_iter().flatten() {
        let candidate = base.join(dep);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}
pub fn dep_info(fpdir: &Path, crate_name: &str, hash: &str) -> PathBuf {
    let mut libs: Vec<String> = fs::read_dir(fpdir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with("lib-") && !name.ends_with(".json") {
                Some(name[4..].to_string())
            } else {
                None
            }
        })
        .collect();
    libs.sort();
    let stem = if libs.len() == 1 {
        libs[0].clone()
    } else {
        crate_name.replace('-', "_")
    };
    fpdir
        .parent()
        .unwrap_or(fpdir)
        .parent()
        .unwrap_or(fpdir)
        .join("deps")
        .join(format!("{stem}-{hash}.d"))
}
pub fn unit_staleness(fpdir: &Path, repo: &Path, packages: &BTreeMap<String, PathBuf>) -> String {
    let Some(stamp_meta) = fs::metadata(fpdir.join("invoked.timestamp")).ok() else {
        return "no invoked.timestamp".into();
    };
    let fpname = fpdir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let Some(m) = regexes().0.captures(&fpname) else {
        return "no invoked.timestamp".into();
    };
    let crate_name = m["crate"].to_string();
    let hash = m["hash"].to_string();
    let dfile = dep_info(fpdir, &crate_name, &hash);
    if !dfile.is_file() {
        return format!(
            "no dep-info {}",
            dfile.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    let Ok(built) = stamp_meta.modified() else {
        return "no invoked.timestamp".into();
    };
    if let Some(manifest_dir) = packages.get(&crate_name) {
        let toml = manifest_dir.join("Cargo.toml");
        if fs::metadata(&toml)
            .and_then(|m| m.modified())
            .is_ok_and(|t| t > built)
        {
            let display = toml
                .strip_prefix(repo)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| toml.to_string_lossy().into_owned());
            return format!("{display} changed since the build");
        }
    }
    let Ok(deps) = dep_paths(&dfile) else {
        return format!(
            "no dep-info {}",
            dfile.file_name().unwrap_or_default().to_string_lossy()
        );
    };
    for dep in deps {
        let Some(src) = resolve_dep(&dep, repo, &crate_name, packages) else {
            return format!("source gone: {dep}");
        };
        let Ok(meta) = fs::metadata(&src) else {
            return format!("source gone: {dep}");
        };
        if meta.modified().is_ok_and(|t| t > built) {
            return format!("{dep} changed since the build");
        }
    }
    String::new()
}
pub fn read_units(
    build_dir: &Path,
    repo: &Path,
    packages: &BTreeMap<String, PathBuf>,
) -> Result<Vec<Unit>, String> {
    if !build_dir.is_dir() {
        return Err(format!("no such build dir: {}", build_dir.display()));
    }
    fn read_fp(
        fp_root: &Path,
        repo: &Path,
        packages: &BTreeMap<String, PathBuf>,
        units: &mut Vec<Unit>,
    ) -> Result<(), String> {
        let mut fps: Vec<PathBuf> = fs::read_dir(fp_root)
            .map_err(|e| format!("{}: {e}", fp_root.display()))?
            .map(|e| e.map(|e| e.path()).map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?;
        fps.sort();
        for fp in fps {
            let Some(name) = fp.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            let Some(m) = regexes().0.captures(&name) else {
                continue;
            };
            if !fp.is_dir()
                || !fs::read_dir(&fp)
                    .map(|it| {
                        it.flatten().any(|e| {
                            e.file_name().to_string_lossy().starts_with("lib-")
                                && e.file_name().to_string_lossy().ends_with(".json")
                        })
                    })
                    .unwrap_or(false)
            {
                continue;
            }
            let crate_name = m["crate"].to_string();
            let stale = unit_staleness(&fp, repo, packages);
            units.push(Unit {
                crate_name,
                fpdir: fp,
                stale,
            });
        }
        Ok(())
    }
    fn walk(
        dir: &Path,
        repo: &Path,
        packages: &BTreeMap<String, PathBuf>,
        units: &mut Vec<Unit>,
    ) -> Result<(), String> {
        let entries: Vec<_> = fs::read_dir(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .map(|e| e.map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?;
        let mut children = Vec::new();
        let mut fingerprints = None;
        for entry in entries {
            let path = entry.path();
            if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                if entry.file_name() == ".fingerprint" {
                    fingerprints = Some(path);
                } else {
                    children.push(path);
                }
            }
        }
        // os.walk visits the current root's .fingerprint entries before descending.
        if let Some(fp) = fingerprints {
            read_fp(&fp, repo, packages, units)?;
        }
        for child in children {
            walk(&child, repo, packages, units)?;
        }
        Ok(())
    }
    let mut units = Vec::new();
    walk(build_dir, repo, packages, &mut units)?;
    Ok(units)
}
pub fn coverage<'a>(
    units: impl IntoIterator<Item = &'a Unit> + Clone,
) -> (BTreeSet<String>, BTreeMap<String, String>) {
    let fresh: BTreeSet<String> = units
        .clone()
        .into_iter()
        .filter(|u| u.stale.is_empty())
        .map(|u| u.crate_name.clone())
        .collect();
    let mut stale = BTreeMap::new();
    let mut ordered: Vec<&Unit> = units.into_iter().filter(|u| !u.stale.is_empty()).collect();
    ordered.sort_by_key(|u| {
        fs::metadata(u.fpdir.join("invoked.timestamp"))
            .and_then(|m| m.modified())
            .ok()
    });
    for u in ordered {
        if !fresh.contains(&u.crate_name) {
            stale.insert(u.crate_name.clone(), u.stale.clone());
        }
    }
    (fresh, stale)
}
