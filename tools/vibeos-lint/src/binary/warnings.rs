use crate::binary::{BinaryContext, CheckOutput};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const DENIED: &[&str] = &[
    "invalid_value",
    "deref_nullptr",
    "static_mut_refs",
    "improper_ctypes_definitions",
    "improper_ctypes",
];
const CANON: &str = "/tmp/vibeos/";
/// The cargo target dirs beyond build-<arch> that hold this arch's units, shared with
/// tools/rust_warning_census.py so the deny gate and the census read the same tree.
/// Privately built bodies compile in body-storage-v1-<arch>-*: before this, the gate read
/// only build-<arch> and passed while freeldr-rust carried 132 static_mut_refs.
const UNIT_DIRS_JSON: &str = include_str!("cargo_unit_dirs.json");

/// Every existing dir matching the shared patterns for `arch`, sorted.
pub fn unit_dirs(repo: &Path, arch: &str) -> Result<Vec<PathBuf>, String> {
    let spec: Value =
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
        let Ok(entries) = fs::read_dir(parent) else {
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
struct Site {
    path: String,
    line: u64,
    col: u64,
    lint: String,
    msg: String,
}
impl Site {
    fn key(&self) -> (String, u64, u64, String) {
        (self.path.clone(), self.line, self.col, template(&self.msg))
    }
}
#[derive(Clone, Debug)]
struct Unit {
    crate_name: String,
    fpdir: PathBuf,
    stale: String,
    sites: Vec<Site>,
}

fn regexes() -> &'static (Regex, Regex, Regex, Regex) {
    static R: OnceLock<(Regex, Regex, Regex, Regex)> = OnceLock::new();
    R.get_or_init(|| {
        (
            Regex::new(r"^(?P<crate>.+)-(?P<hash>[0-9a-f]{16})$").unwrap(),
            Regex::new(r#"(?m)^\[package\][^\[]*?^name\s*=\s*"([^"]+)""#).unwrap(),
            Regex::new(r"`[^`]*`").unwrap(),
            Regex::new(r"\b\d+\b").unwrap(),
        )
    })
}
fn template(msg: &str) -> String {
    let (_, _, backtick, number) = regexes();
    let no_ticks = backtick.replace_all(msg, "`_`");
    let no_nums = number.replace_all(&no_ticks, "N");
    let list = list_regex().replace_all(&no_nums, "`_`");
    let plural = plural_regex().replace_all(&list, "$1");
    plural.trim().to_string()
}
fn list_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"`_`(?:(?:, | and |, and | or |, or )`_`)+").unwrap())
}
fn plural_regex() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"\b(import|variant|field|function|method|constant|associated item|macro|label)s\b",
        )
        .unwrap()
    })
}
fn denied(lint: &str) -> bool {
    DENIED.contains(&lint)
}

fn canonical_site_path(raw: &str) -> String {
    let path = raw.strip_prefix(CANON).unwrap_or(raw);
    let path = path.strip_prefix("sdk/lib/rust/").unwrap_or(path);
    normalize_path(path)
}
fn normalize_path(raw: &str) -> String {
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
fn site_of(diag: &Value) -> Option<Site> {
    if diag["level"].as_str()? != "warning" {
        return None;
    }
    let spans = diag["spans"].as_array()?;
    let span = spans.iter().find(|s| s["is_primary"] == true)?;
    let code = diag["code"]["code"].as_str()?;
    if !denied(code) {
        return None;
    }
    let path = canonical_site_path(span["file_name"].as_str()?);
    let line = span["line_start"].as_u64()?;
    let col = span["column_start"].as_u64()?;
    let msg = diag["message"].as_str()?.to_string();
    Some(Site {
        path,
        line,
        col,
        lint: code.to_string(),
        msg,
    })
}

fn dep_paths(dfile: &Path) -> Result<Vec<String>, String> {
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

fn package_dirs(repo: &Path) -> BTreeMap<String, PathBuf> {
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
fn resolve_dep(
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
fn dep_info(fpdir: &Path, crate_name: &str, hash: &str) -> PathBuf {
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
fn unit_staleness(fpdir: &Path, repo: &Path, packages: &BTreeMap<String, PathBuf>) -> String {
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
fn parse_unit_sites(fpdir: &Path) -> Vec<Site> {
    let mut sites = Vec::new();
    let Ok(entries) = fs::read_dir(fpdir) else {
        return sites;
    };
    let mut outputs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("output-lib-"))
        })
        .collect();
    outputs.sort();
    for output in outputs {
        let Ok(text) = fs::read_to_string(output) else {
            continue;
        };
        for line in text.lines() {
            let Ok(value) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if let Some(site) = site_of(&value) {
                sites.push(site)
            }
        }
    }
    sites
}
fn read_units(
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
            let sites = parse_unit_sites(&fp);
            units.push(Unit {
                crate_name,
                fpdir: fp,
                stale,
                sites,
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
fn coverage(units: &[Unit]) -> (BTreeSet<String>, BTreeMap<String, String>) {
    let fresh: BTreeSet<String> = units
        .iter()
        .filter(|u| u.stale.is_empty())
        .map(|u| u.crate_name.clone())
        .collect();
    let mut stale = BTreeMap::new();
    let mut ordered: Vec<&Unit> = units.iter().filter(|u| !u.stale.is_empty()).collect();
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
fn merge_sites(units: &[Unit]) -> Vec<Site> {
    let mut merged: Vec<Site> = Vec::new();
    let mut indices: HashMap<(String, u64, u64, String), usize> = HashMap::new();
    for unit in units.iter().filter(|u| u.stale.is_empty()) {
        for site in &unit.sites {
            let key = site.key();
            if let Some(index) = indices.get(&key).copied() {
                if merged[index].lint.is_empty() && !site.lint.is_empty() {
                    merged[index].lint = site.lint.clone();
                }
            } else {
                indices.insert(key, merged.len());
                merged.push(site.clone());
            }
        }
    }
    // Python's stable sort orders only path/line/column; template ties retain first-seen order.
    merged.sort_by_key(|s| (s.path.clone(), s.line, s.col));
    merged
}
/// The artifact store root, as vibeos-build's cargo_orchestrate and the census resolve it.
fn store_root() -> PathBuf {
    std::env::var_os("VIBEOS_ARTIFACT_STORE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("vibeos-artifact-store")
        })
}

/// A store-served unit's site path: a worker compiles a workspace SNAPSHOT, so an absolute
/// span names `<staging>/.../sdk/lib/rust/<crate>/...`; map it to the lane's form.
fn store_site_path(path: String) -> String {
    match path.rfind("/sdk/lib/rust/") {
        Some(i) if path.starts_with('/') => path[i + "/sdk/lib/rust/".len()..].to_string(),
        _ => path,
    }
}

/// The consumer OUT_DIRs this arch's CURRENT links read: every `/out/` prefix a linked
/// output's depfile (`<pe>.d`, `<pe>.cargo.d`) names, in the canonical spelling refs use.
fn linked_out_dirs(build: &Path) -> BTreeSet<String> {
    fn go(dir: &Path, out: &mut BTreeSet<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for p in rd.flatten().map(|e| e.path()) {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if p.is_dir() && !p.is_symlink() {
                if name != "CMakeFiles" {
                    go(&p, out);
                }
                continue;
            }
            let pe = name
                .strip_suffix(".cargo.d")
                .or_else(|| name.strip_suffix(".d"));
            if !pe.is_some_and(|pe| pe.contains('.')) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&p) else {
                continue;
            };
            for tok in text.split_whitespace() {
                let tok = tok.trim_end_matches(':').trim_end_matches('\\');
                if let Some(i) = tok.find("/out/") {
                    out.insert(tok[..i + "/out".len()].to_string());
                }
            }
        }
    }
    let mut out = BTreeSet::new();
    go(build, &mut out);
    out
}

/// What the store served this lane on `arch`: (sites, units, actions) from the
/// `diagnostics.jsonl` each served action published. A body served from the store never
/// compiles in the lane, so without this its warnings were invisible here (115 UB sites
/// after a cold build, 2026-11-29). A ref counts when it is this lane's and its consumer
/// OUT_DIR is one this arch's current links read: stricter than the store's GC liveness
/// (the OUT_DIR merely exists), so a not-yet-trimmed old shard's ref cannot fail the gate.
/// A counted ref whose action has no diagnostics record is an error, never "0 warnings".
///
/// A body with a FRESH local unit on this arch is not read from the store, as the census
/// does (it consults the store only for crates no fresh unit covers): a body can flip
/// between store-served and privately built, and a private build leaves the consumer's old
/// ref in place at the same OUT_DIR. Live case, 2026-11-29: rtl-vista-rust built privately
/// in body-storage while its 11-28 ref (pre-diagnostics action) still named ntdll_vista's
/// OUT_DIR, and failed the gate for an action this build never linked.
fn store_served(
    lane: &Path,
    build: &Path,
    arch: &str,
    store: &Path,
    local: &BTreeSet<String>,
) -> Result<(Vec<Site>, usize, usize), String> {
    let linked = linked_out_dirs(build);
    let refs = store.join("v1/refs");
    let Ok(entries) = fs::read_dir(&refs) else {
        return Ok((vec![], 0, 0)); // this host has no store: nothing was served
    };
    let lane_s = lane.to_string_lossy().into_owned();
    let marks = [
        format!("/cell-link-v1-{arch}-"),
        format!("-{arch}-cargo-link/"),
    ];
    let mut actions: BTreeMap<String, String> = BTreeMap::new(); // key -> body
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let text = fs::read_to_string(&p).map_err(|e| format!("store ref {}: {e}", p.display()))?;
        if !text.contains(&lane_s) {
            continue; // cheap pre-filter: most of the fleet's refs are other lanes'
        }
        let r: Value =
            serde_json::from_str(&text).map_err(|e| format!("store ref {}: {e}", p.display()))?;
        if r["lane"].as_str() != Some(lane_s.as_str()) {
            continue;
        }
        let consumer = r["consumer"].as_str().unwrap_or("");
        let Some(rest) = consumer.strip_prefix("cargo:") else {
            continue;
        };
        let fields: Vec<&str> = rest.split('|').collect();
        if fields.len() < 3 || !marks.iter().any(|m| fields[1].contains(m.as_str())) {
            continue;
        }
        if !linked.contains(fields[1].trim_end_matches('/')) {
            continue; // not what this arch's current build links
        }
        if local.contains(fields[2]) {
            continue; // built in the lane this time: its fresh unit is read locally
        }
        let key = r["action_key"]
            .as_str()
            .ok_or_else(|| format!("store ref {} has no action_key", p.display()))?;
        actions.insert(key.to_string(), fields[2].to_string());
    }
    let (mut sites, mut units, mut missing) = (vec![], 0, vec![]);
    for (key, body) in &actions {
        let path = store.join("v1/actions").join(format!("{key}.json"));
        let action: Value = serde_json::from_str(
            &fs::read_to_string(&path)
                .map_err(|e| format!("store action {}: {e}", path.display()))?,
        )
        .map_err(|e| format!("store action {}: {e}", path.display()))?;
        let record = action["outputs"]
            .as_array()
            .and_then(|o| o.iter().find(|o| o["role"] == "diagnostics"));
        let Some(sha) = record.and_then(|r| r["sha256"].as_str()) else {
            missing.push(format!("{body} (action {})", &key[..12]));
            continue;
        };
        let blob = store.join("v1/blobs/sha256").join(&sha[..2]).join(sha);
        let text = fs::read_to_string(&blob)
            .map_err(|e| format!("store diagnostics {} for {body}: {e}", blob.display()))?;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let row: Value = serde_json::from_str(line)
                .map_err(|e| format!("store diagnostics {} for {body}: {e}", blob.display()))?;
            units += 1;
            for m in row["messages"].as_array().into_iter().flatten() {
                if let Some(mut site) = site_of(m) {
                    site.path = store_site_path(site.path);
                    sites.push(site);
                }
            }
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "{} store-served bod{} carry no diagnostics record, so their warnings cannot be read \
             (served before the store published diagnostics): {}; fix: rebuild this lane \
             (./vibeos-cli build --arch {arch}) so the store re-publishes them",
            missing.len(),
            if missing.len() == 1 { "y" } else { "ies" },
            missing.join(", ")
        ));
    }
    Ok((sites, units, actions.len()))
}

/// The ratchet: tools/lint-baseline/rust_ub_deny.txt, one `<arch>\t<path>\t<lint>` line
/// per accepted site, repeats meaning a count. LOCATION-INSENSITIVE on purpose: fixing one
/// site shifts its neighbours' lines, and an exact-line baseline would then report them NEW.
/// Binary lints are judged by their own exit code (verdict.rs by_exit_code reads no
/// baseline), so the rule applies its own, as scan_self_recursive does.
const BASELINE: &str = "tools/lint-baseline/rust_ub_deny.txt";
const BASELINE_HEADER: &str = "\
# rust_ub_deny baseline: PRE-EXISTING denied-lint sites, per arch, by (path, lint) count.
# Owed, not accepted: the gate fails when any (arch, path, lint) count rises above this.
# Seeded 2026-11-29 when the deny gate first saw store-served bodies (the artifact store
# publishes their rustc diagnostics). Regenerate one arch with
#   ./vibeos-cli lint --arch <arch> --rules rust_ub_deny --update-baseline
# which rewrites only that arch's lines.
";

type Budget = BTreeMap<(String, String), usize>; // (path, lint) -> count

fn read_baseline(path: &Path) -> Result<(Vec<String>, BTreeMap<String, Budget>), String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let (mut header, mut by_arch) = (Vec::new(), BTreeMap::<String, Budget>::new());
    for line in text.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            header.push(line.to_string());
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let [arch, site, lint] = f[..] else {
            return Err(format!("{}: malformed line {line:?}", path.display()));
        };
        *by_arch
            .entry(arch.to_string())
            .or_default()
            .entry((site.to_string(), lint.to_string()))
            .or_default() += 1;
    }
    Ok((header, by_arch))
}

fn budget_of(hits: &[&Site]) -> Budget {
    let mut b = Budget::new();
    for s in hits {
        *b.entry((s.path.clone(), s.lint.clone())).or_default() += 1;
    }
    b
}

fn write_baseline(
    path: &Path,
    header: &[String],
    by_arch: &BTreeMap<String, Budget>,
) -> Result<(), String> {
    let mut out = if header.iter().any(|l| l.starts_with('#')) {
        header.iter().map(|l| format!("{l}\n")).collect::<String>()
    } else {
        BASELINE_HEADER.to_string()
    };
    for (arch, budget) in by_arch {
        for ((site, lint), n) in budget {
            for _ in 0..*n {
                out.push_str(&format!("{arch}\t{site}\t{lint}\n"));
            }
        }
    }
    fs::write(path, out).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    run_with(ctx, &store_root())
}

fn run_with(ctx: &BinaryContext, store: &Path) -> Result<CheckOutput, String> {
    let packages = package_dirs(&ctx.root);
    let mut units = read_units(&ctx.build_dir, &ctx.root, &packages)?;
    let extra = unit_dirs(&ctx.root, &ctx.arch)?;
    for dir in &extra {
        units.extend(read_units(dir, &ctx.root, &packages)?);
    }
    if units.is_empty() {
        return Ok(CheckOutput {
            stdout: String::new(),
            stderr: format!(
                "NO CARGO UNITS under {}: not a build dir?\n",
                ctx.build_dir.display()
            ),
            returncode: 2,
        });
    }
    let (fresh, stale) = coverage(&units);
    let arch = ctx.arch.clone();
    let mut stderr = String::new();
    if !stale.is_empty() {
        stderr.push_str(&format!(
            "STALE: {} crate(s) edited since their build:\n",
            stale.len()
        ));
        for (crate_name, why) in &stale {
            stderr.push_str(&format!("   {arch}:{crate_name}: {why}\n"));
        }
    }
    let mut sites = merge_sites(&units);
    let (served, served_units, served_actions) =
        store_served(&ctx.root, &ctx.build_dir, &arch, store, &fresh)?;
    let seen: BTreeSet<_> = sites.iter().map(Site::key).collect();
    let mut extra_sites: Vec<Site> = served
        .into_iter()
        .filter(|s| !seen.contains(&s.key()))
        .collect();
    extra_sites.sort_by_key(Site::key);
    extra_sites.dedup_by_key(|s| s.key());
    sites.extend(extra_sites);
    let hits: Vec<&Site> = sites.iter().filter(|s| denied(&s.lint)).collect();
    let current = budget_of(&hits);
    let baseline_path = ctx.root.join(BASELINE);
    let (header, mut by_arch) = read_baseline(&baseline_path)?;
    if ctx.update_baseline {
        let before: usize = by_arch.get(&arch).map_or(0, |b| b.values().sum());
        if current.is_empty() {
            by_arch.remove(&arch);
        } else {
            by_arch.insert(arch.clone(), current.clone());
        }
        write_baseline(&baseline_path, &header, &by_arch)?;
        return Ok(CheckOutput {
            stdout: format!(
                "rust_ub_deny: {BASELINE}: {arch} now {} site(s) (was {before}); other arches untouched\n",
                hits.len()
            ),
            stderr,
            returncode: 0,
        });
    }
    let budget = by_arch.remove(&arch).unwrap_or_default();
    let over: BTreeSet<&(String, String)> = current
        .iter()
        .filter(|(k, n)| **n > budget.get(*k).copied().unwrap_or(0))
        .map(|(k, _)| k)
        .collect();
    let stale: usize = budget
        .iter()
        .map(|(k, n)| n.saturating_sub(current.get(k).copied().unwrap_or(0)))
        .sum();
    let mut stdout = String::new();
    for s in &hits {
        stdout.push_str(&format!(
            "{}:{}:{}: {}: {} [{}]\n",
            s.path, s.line, s.col, s.lint, s.msg, arch
        ));
    }
    for (site, lint) in &over {
        let k = (site.clone(), lint.clone());
        stderr.push_str(&format!(
            "NEW: {site}: {lint}: {} site(s), baseline allows {}\n",
            current[&k],
            budget.get(&k).copied().unwrap_or(0)
        ));
    }
    let new: usize = over
        .iter()
        .map(|k| current[*k] - budget.get(*k).copied().unwrap_or(0))
        .sum();
    let mut deny = DENIED.iter().copied().collect::<Vec<_>>();
    deny.sort();
    stderr.push_str(&format!(
        "{} site(s) of a denied lint ({}); {} fresh unit(s) read from {} and {} cell target dir(s), \
         {served_units} unit(s) from {served_actions} store-served bod(ies)\n",
        hits.len(),
        deny.join(", "),
        fresh.len(),
        ctx.build_dir.display(),
        extra.len()
    ));
    stderr.push_str(&format!(
        "ratchet ({BASELINE}): {new} NEW over the {arch} baseline in {} (path, lint) group(s){}\n",
        over.len(),
        if stale > 0 {
            format!("; {stale} baselined site(s) fixed (drop them: lint --arch {arch} --rules rust_ub_deny --update-baseline)")
        } else {
            String::new()
        }
    ));
    Ok(CheckOutput {
        stdout,
        stderr,
        returncode: if new > 0 { 1 } else { 0 },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn a_store_served_bodys_ub_is_read_from_its_diagnostics_and_a_missing_record_fails() {
        let root = temp();
        let (lane, build, store) = (
            root.join("lane"),
            root.join("lane/build-amd64"),
            root.join("store"),
        );
        for d in ["v1/refs", "v1/actions", "v1/blobs/sha256/ab"] {
            fs::create_dir_all(store.join(d)).unwrap();
        }
        let out = |n: u32, c: &str| {
            format!("/tmp/vibeos/sdk/lib/rust/target/cell-link-v1-amd64-{n}/x86_64-pc-windows-gnu/release/build/{c}-cargo-0123456789abcdef/out")
        };
        // the PE's depfile names files under cell 1's and cell 3's OUT_DIRs, not cell 2's
        write(
            &build.join("drivers/beep/beep.sys.d"),
            &format!(
                "drivers/beep/beep.sys: {}/objs/libmemcmp.a {}/libbody.a\n",
                out(1, "beep"),
                out(3, "nod")
            ),
        );
        let msg = r#"{"$message_type":"diagnostic","level":"warning","message":"creating a mutable reference to mutable static","code":{"code":"static_mut_refs"},"spans":[{"is_primary":true,"file_name":"beep-rust/src/lib.rs","line_start":7,"column_start":9}]}"#;
        let sha = format!("ab{}", "0".repeat(62));
        write(
            &store.join(format!("v1/blobs/sha256/ab/{sha}")),
            &format!("{{\"unit\":\"beep-rust-1\",\"messages\":[{msg}]}}\n{{\"unit\":\"dep-2\",\"messages\":[]}}\n"),
        );
        let key = |c: char| c.to_string().repeat(64);
        let action = |k: &str, with: bool| {
            let mut outputs =
                vec![serde_json::json!({"name":"body.a","role":"archive","sha256":"x"})];
            if with {
                outputs.push(serde_json::json!({"name":"diagnostics.jsonl","role":"diagnostics","sha256":sha}));
            }
            write(
                &store.join(format!("v1/actions/{k}.json")),
                &serde_json::json!({"outputs":outputs}).to_string(),
            );
        };
        action(&key('a'), true);
        action(&key('b'), true);
        let reference = |name: &str, lane: &Path, n: u32, c: &str, k: &str| {
            write(
                &store.join(format!("v1/refs/{name}.json")),
                &serde_json::json!({"lane":lane,"action_key":k,
                    "consumer":format!("cargo:{c}-cargo|{}|{c}-rust|[]|true|false", out(n, c))})
                .to_string(),
            );
        };
        reference("served", &lane, 1, "beep", &key('a'));
        reference("unlinked", &lane, 2, "old", &key('b')); // an old shard: not linked now
        reference("other-lane", &root.join("elsewhere"), 1, "beep", &key('b'));
        let (sites, units, actions) =
            store_served(&lane, &build, "amd64", &store, &BTreeSet::new()).unwrap();
        assert_eq!((units, actions), (2, 1));
        assert_eq!(sites.len(), 1);
        assert_eq!(
            (sites[0].path.as_str(), sites[0].line),
            ("beep-rust/src/lib.rs", 7)
        );
        assert_eq!(sites[0].lint, "static_mut_refs");
        assert!(
            store_served(&lane, &build, "i386", &store, &BTreeSet::new())
                .unwrap()
                .0
                .is_empty()
        );
        // a LINKED body served before diagnostics existed is an error, not "0 warnings"
        action(&key('c'), false);
        reference("pre-diagnostics", &lane, 3, "nod", &key('c'));
        let err = store_served(&lane, &build, "amd64", &store, &BTreeSet::new()).unwrap_err();
        assert!(
            err.contains("nod-rust") && err.contains("no diagnostics record"),
            "{err}"
        );
        // ...unless this build compiled nod-rust itself: then that old ref is superseded
        let local = BTreeSet::from(["nod-rust".to_string()]);
        assert_eq!(
            store_served(&lane, &build, "amd64", &store, &local)
                .unwrap()
                .2,
            1
        );
        assert!(
            store_site_path("/x/staging/k/snapshot/sdk/lib/rust/a/src/b.rs".into()) == "a/src/b.rs"
        );
        let _ = fs::remove_dir_all(root);
    }
    fn temp() -> PathBuf {
        // A counter, not just the clock: parallel test threads can read the same instant.
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "binary-warnings-{}-{seq}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn git_add(root: &Path, files: &[&str]) {
        let init = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(init.success());
        let add = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["add", "--"])
            .args(files)
            .status()
            .unwrap();
        assert!(add.success());
    }
    fn diag(path: &str, line: u64, lint: &str, msg: &str) -> String {
        serde_json::json!({"$message_type":"diagnostic","level":"warning","message":msg,"code":{"code":lint,"explanation":null},"spans":[{"file_name":path,"line_start":line,"column_start":5,"is_primary":true,"text":[{"text":"    x = 0;"}]}],"children":[]}).to_string()
    }
    fn unit(root: &Path, crate_name: &str, hash: &str, dep: &str, output: Option<&str>, time: u64) {
        let target = root.join("build-i386/t/i686/release");
        let fp = target
            .join(".fingerprint")
            .join(format!("{crate_name}-{hash}"));
        write(
            &fp.join(format!("lib-{}.json", crate_name.replace('-', "_"))),
            "{}",
        );
        if let Some(o) = output {
            write(
                &fp.join(format!("output-lib-{}", crate_name.replace('-', "_"))),
                &(o.to_string() + "\n"),
            );
        }
        write(
            &target
                .join("deps")
                .join(format!("{}-{hash}.d", crate_name.replace('-', "_"))),
            &format!("/tmp/vibeos/build-i386/x/deps/{crate_name}-{hash}.d: {dep}\n\n"),
        );
        write(&fp.join("invoked.timestamp"), "");
        let _ = time;
    }
    #[test]
    fn the_ratchet_fails_only_on_new_sites_and_update_rewrites_only_this_arch() {
        let root = temp();
        let store = root.join("no-store");
        write(&root.join("sdk/lib/rust/ub-rust/src/lib.rs"), "");
        let site = |line| {
            diag(
                "ub-rust/src/lib.rs",
                line,
                "static_mut_refs",
                "creating a reference",
            )
        };
        let one = |root: &Path, lines: &[u64]| {
            let _ = fs::remove_dir_all(root.join("build-i386"));
            let text = lines
                .iter()
                .map(|l| site(*l))
                .collect::<Vec<_>>()
                .join("\n");
            unit(
                root,
                "ub-rust",
                "2222222222222222",
                "ub-rust/src/lib.rs",
                Some(&text),
                2000,
            );
        };
        let base = root.join(BASELINE);
        write(
            &base,
            "# header kept\narm64\tother-rust/src/a.rs\tstatic_mut_refs\n",
        );
        let mut ctx = BinaryContext::new(root.clone(), root.join("build-i386"), "i386".into());
        one(&root, &[7]);
        let out = run_with(&ctx, &store).unwrap();
        assert_eq!(out.returncode, 1, "unbaselined is NEW: {}", out.stderr);
        assert!(out
            .stderr
            .contains("NEW: ub-rust/src/lib.rs: static_mut_refs: 1 site(s), baseline allows 0"));
        ctx.update_baseline = true;
        assert_eq!(run_with(&ctx, &store).unwrap().returncode, 0);
        let text = fs::read_to_string(&base).unwrap();
        assert!(text.starts_with("# header kept\n"), "{text}");
        assert!(
            text.contains("arm64\tother-rust/src/a.rs\tstatic_mut_refs\n"),
            "other arch kept"
        );
        assert!(text.contains("i386\tub-rust/src/lib.rs\tstatic_mut_refs\n"));
        ctx.update_baseline = false;
        assert_eq!(run_with(&ctx, &store).unwrap().returncode, 0, "baselined");
        one(&root, &[9]); // the same site after an edit above it: not new
        assert_eq!(run_with(&ctx, &store).unwrap().returncode, 0, "line drift");
        one(&root, &[9, 30]); // a second one in the same file IS new
        assert_eq!(
            run_with(&ctx, &store).unwrap().returncode,
            1,
            "extra occurrence"
        );
        one(&root, &[]); // fixed: green, and it says the baseline can shrink
        let out = run_with(&ctx, &store).unwrap();
        assert_eq!(out.returncode, 0);
        assert!(
            out.stderr.contains("1 baselined site(s) fixed"),
            "{}",
            out.stderr
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reads_json_primary_denials_and_sorts_deduplicated_sites() {
        let root = temp();
        let src = root.join("sdk/lib/rust/good-rust/src/lib.rs");
        write(&src, "");
        let d = diag(
            "/tmp/vibeos/sdk/lib/rust/good-rust/src/lib.rs",
            7,
            "invalid_value",
            "creating an uninitialized value of type `Thing` is undefined behavior",
        );
        unit(
            &root,
            "good-rust",
            "0000000000000000",
            "good-rust/src/lib.rs",
            Some(&d),
            2000,
        );
        unit(
            &root,
            "good-rust",
            "0000000000000001",
            "good-rust/src/lib.rs",
            Some(&d),
            2000,
        );
        let ctx = BinaryContext::new(root.clone(), root.join("build-i386"), "i386".into());
        let out = run(&ctx).unwrap();
        assert_eq!(out.returncode, 1);
        assert!(out
            .stdout
            .starts_with("good-rust/src/lib.rs:7:5: invalid_value:"));
        assert_eq!(out.stdout.lines().count(), 1);
        assert!(out.stderr.contains("1 fresh unit(s) read"));
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn ignores_non_denied_and_non_primary_diagnostics() {
        let root = temp();
        let src = root.join("sdk/lib/rust/clean-rust/src/lib.rs");
        write(&src, "");
        let mut d: Value =
            serde_json::from_str(&diag("clean-rust/src/lib.rs", 3, "dead_code", "unused")).unwrap();
        d["code"]["code"] = Value::String("dead_code".into());
        unit(
            &root,
            "clean-rust",
            "1111111111111111",
            "clean-rust/src/lib.rs",
            Some(&d.to_string()),
            2000,
        );
        let ctx = BinaryContext::new(root.clone(), root.join("build-i386"), "i386".into());
        let out = run(&ctx).unwrap();
        assert_eq!(out.returncode, 0);
        assert!(out.stdout.is_empty());
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn freshness_checks_manifest_and_make_escaped_paths_and_stale_latest_reason() {
        let root = temp();
        let crate_dir = root.join("sdk/lib/rust/crate-rust");
        write(
            &crate_dir.join("Cargo.toml"),
            "[package]\nname = \"crate-rust\"\n",
        );
        let src = crate_dir.join("src/file with space.rs");
        write(&src, "");
        let tool_crate = root.join("tools/spec-stubs-core");
        write(
            &tool_crate.join("Cargo.toml"),
            "[package]\nname = \"spec-stubs-core\"\n",
        );
        write(&tool_crate.join("src/lib.rs"), "");
        let untracked = root.join("untracked/Cargo.toml");
        write(&untracked, "[package]\nname = \"untracked-crate\"\n");
        git_add(
            &root,
            &[
                "sdk/lib/rust/crate-rust/Cargo.toml",
                "tools/spec-stubs-core/Cargo.toml",
            ],
        );
        unit(
            &root,
            "crate-rust",
            "2222222222222222",
            "crate-rust/src/file\\ with\\ space.rs",
            None,
            2000,
        );
        let target = root.join("build-i386/t/i686/release");
        let fp = target.join(".fingerprint/crate-rust-2222222222222222");
        let packages = package_dirs(&root);
        assert_eq!(packages.get("spec-stubs-core").unwrap(), &tool_crate);
        assert!(!packages.contains_key("untracked-crate"));
        assert_eq!(
            resolve_dep("src/lib.rs", &root, "spec-stubs-core", &packages).unwrap(),
            tool_crate.join("src/lib.rs")
        );
        assert!(unit_staleness(&fp, &root, &packages).is_empty());
        assert!(unit_staleness(&fp, &root, &packages).is_empty());
        std::thread::sleep(std::time::Duration::from_millis(5));
        write(
            &crate_dir.join("Cargo.toml"),
            "[package]\nname = \"crate-rust\"\n# changed\n",
        );
        assert!(
            unit_staleness(&fp, &root, &packages).contains("Cargo.toml changed since the build")
        );
        let renamed = target.join(".fingerprint/atlclasses-rust-3333333333333333");
        write(&renamed.join("lib-atl_rust.json"), "{}");
        write(&renamed.join("lib-atl_rust"), "");
        assert_eq!(
            dep_info(&renamed, "atlclasses-rust", "3333333333333333"),
            target.join("deps/atl_rust-3333333333333333.d")
        );
        let stale_old = target.join(".fingerprint/old-crate-4444444444444444");
        write(&stale_old.join("invoked.timestamp"), "");
        std::thread::sleep(std::time::Duration::from_millis(5));
        let missing_dep = root.join("build-i386/t/i686/release");
        let latest_fp = missing_dep.join(".fingerprint/old-crate-5555555555555555");
        write(&latest_fp.join("lib-old_crate.json"), "{}");
        write(&latest_fp.join("lib-old_crate"), "");
        write(&latest_fp.join("invoked.timestamp"), "");
        write(
            &missing_dep.join("deps/old_crate-5555555555555555.d"),
            "/tmp/vibeos/build-i386/out.d: gone.rs\n",
        );
        let units = read_units(&root.join("build-i386"), &root, &packages).unwrap();
        let (_, stale) = coverage(&units);
        assert_eq!(stale.get("old-crate").unwrap(), "source gone: gone.rs");
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn unit_dirs_are_this_arch_body_storage_and_cell_link_dirs() {
        let root = temp();
        let target = root.join("sdk/lib/rust/target");
        for d in [
            "body-storage-v1-amd64-64aded1bfa14ba8d-0-rustlib",
            "body-storage-v1-arm64-04a757b179417883-3-rustlib",
            "cell-link-v1-amd64-14",
            "cell-link-v1-amd64x-1",
            "release",
        ] {
            fs::create_dir_all(target.join(d)).unwrap();
        }
        write(&target.join("body-storage-v1-amd64-file"), "");
        let got = unit_dirs(&root, "amd64").unwrap();
        let names: Vec<String> = got
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        // `cell-link-v1-amd64x-1` is the prefix's only false friend; no arch is a prefix
        // of another, so the pattern's trailing `-` keeps it out.
        assert_eq!(
            names,
            [
                "body-storage-v1-amd64-64aded1bfa14ba8d-0-rustlib",
                "cell-link-v1-amd64-14"
            ]
        );
        assert!(unit_dirs(&temp(), "amd64").unwrap().is_empty());
        let _ = fs::remove_dir_all(root);
    }
}
