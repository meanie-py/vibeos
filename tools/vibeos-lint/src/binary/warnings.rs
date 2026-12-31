use crate::binary::{BinaryContext, CheckOutput};
use vibeos_build::artifact_ref_owners as ref_owners;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
pub use vibeos_codegen::cargo_units::unit_dirs;
use vibeos_codegen::cargo_units::{self, normalize_path, package_dirs, CANON};

const DENIED: &[&str] = &[
    "invalid_value",
    "deref_nullptr",
    "static_mut_refs",
    "improper_ctypes_definitions",
    "improper_ctypes",
];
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
/// A cargo unit (vibeos_codegen::cargo_units) with its cached deny-lint sites.
#[derive(Clone, Debug)]
struct Unit {
    unit: cargo_units::Unit,
    sites: Vec<Site>,
}
impl std::ops::Deref for Unit {
    type Target = cargo_units::Unit;
    fn deref(&self) -> &cargo_units::Unit {
        &self.unit
    }
}
fn read_units(
    build_dir: &Path,
    repo: &Path,
    packages: &BTreeMap<String, PathBuf>,
) -> Result<Vec<Unit>, String> {
    Ok(cargo_units::read_units(build_dir, repo, packages)?
        .into_iter()
        .map(|unit| Unit {
            sites: parse_unit_sites(&unit.fpdir),
            unit,
        })
        .collect())
}
/// How many files are read at once. A run over an unchanged build waits for the disk and hardly
/// computes (4 to 8 s of CPU in 6 to 36 s, 2026-12-28), so the reads go side by side; but every
/// build on the host waits for the same disk, hence not one per core, and never more than the job
/// slots this run was given.
const READERS: usize = 6;
fn readers<T: Send>(read: impl FnOnce() -> T + Send) -> Result<T, String> {
    let pool = crate::width::pool(READERS).build();
    Ok(pool.map_err(|e| e.to_string())?.install(read))
}
/// The units of all of `dirs`, in their order.
fn read_all_units(
    dirs: &[PathBuf],
    repo: &Path,
    packages: &BTreeMap<String, PathBuf>,
) -> Result<Vec<Unit>, String> {
    use rayon::prelude::*;
    let read = || dirs.par_iter().map(|d| read_units(d, repo, packages)).collect();
    let units: Result<Vec<_>, String> = readers(read)?;
    Ok(units?.into_iter().flatten().collect())
}
fn coverage(units: &[Unit]) -> (BTreeSet<String>, BTreeMap<String, String>) {
    cargo_units::coverage(units.iter().map(|u| &u.unit))
}

fn regexes() -> &'static (Regex, Regex) {
    static R: OnceLock<(Regex, Regex)> = OnceLock::new();
    R.get_or_init(|| {
        (
            Regex::new(r"`[^`]*`").unwrap(),
            Regex::new(r"\b\d+\b").unwrap(),
        )
    })
}
fn template(msg: &str) -> String {
    let (backtick, number) = regexes();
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
    if cfg!(test) {
        // A test that needs a store makes one; two read all of the host's, 150 s at load 30.
        return PathBuf::from("/nonexistent");
    }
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
fn linked_out_dirs(build: &Path) -> Result<BTreeSet<String>, String> {
    use rayon::prelude::*;
    fn go(dir: &Path) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut dirs = Vec::new();
        let Ok(rd) = fs::read_dir(dir) else { return out };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            // The listing says what it is; asking for each file again cost more than the reads.
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                if name != "CMakeFiles" {
                    dirs.push(e.path());
                }
                continue;
            }
            let pe = name
                .strip_suffix(".cargo.d")
                .or_else(|| name.strip_suffix(".d"));
            if !pe.is_some_and(|pe| pe.contains('.')) {
                continue;
            }
            let Ok(text) = fs::read_to_string(e.path()) else {
                continue;
            };
            for tok in text.split_whitespace() {
                let tok = tok.trim_end_matches(':').trim_end_matches('\\');
                if let Some(i) = tok.find("/out/") {
                    out.insert(tok[..i + "/out".len()].to_string());
                }
            }
        }
        out.par_extend(dirs.par_iter().flat_map_iter(|d| go(d)));
        out
    }
    readers(|| go(build))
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
///
/// A body that is not a package in this tree is not read either: the consumer cell can
/// outlive it at the same OUT_DIR. Live case, 2026-12-17: the integrator gated a branch
/// that made framedyn-cargo and schannel-cargo link new framedyn-rust/schannel-rust
/// bodies, bounced it, and gated the next batch on master, where both cells link C again.
/// Their OUT_DIRs were unchanged, so the bounced build's refs still counted and failed
/// that batch's gate on all three arches for crates its tree does not contain.
fn store_served(
    lane: &Path,
    build: &Path,
    arch: &str,
    store: &Path,
    local: &BTreeSet<String>,
    packages: &BTreeMap<String, PathBuf>,
) -> Result<(Vec<Site>, usize, usize), String> {
    store_served_indexed(lane, build, arch, store, local, packages, None)
}

/// What one ref says about `lane`: None when it is another lane's, else (consumer,
/// action_key). A pure function of the ref's bytes, so it is indexed by the ref's stamp.
type RefFacts = Option<(String, Option<String>)>;

/// The per-lane ref index `store_served` owed: each ref file's stamp and what it says about
/// this lane, kept in the lint facts store. A run then stats the refs (92,000 on 2026-12-20,
/// 706,000 eight days later) and reads only those whose stamp moved (8.1 of rust_ub_deny's
/// 14.6 s went to reading them all, 2026-12-20). A ref changed in the last two seconds is read and not indexed (`racy`).
fn ref_index_path(facts: &Path, store: &Path, lane: &str) -> PathBuf {
    let key = format!(
        "{:x}",
        <sha2::Sha256 as sha2::Digest>::digest(
            serde_json::json!(["store-refs-v1", store, lane]).to_string().as_bytes()
        )
    );
    facts.join("store-refs-v1").join(format!("{key}.json"))
}

/// The lint's own list of whose each reference is, one per store.
fn owners_path(facts: &Path, store: &Path) -> PathBuf {
    let key = <sha2::Sha256 as sha2::Digest>::digest(store.to_string_lossy().as_bytes());
    facts.join("ref-owners-v1").join(format!("{key:x}.bin"))
}

/// A ref's facts for `lane`, and its owner if `id`, the name it has in the store, proves it.
fn ref_facts(
    p: &Path,
    lane: &str,
    id: Option<&[u8; 32]>,
) -> Result<(RefFacts, Option<[u8; 16]>), String> {
    let text = fs::read_to_string(p).map_err(|e| format!("store ref {}: {e}", p.display()))?;
    let r: Value = match serde_json::from_str(&text) {
        Ok(r) => r,
        Err(_) if !text.contains(lane) => return Ok((None, None)), // another lane's to report
        Err(e) => return Err(format!("store ref {}: {e}", p.display())),
    };
    let consumer = r["consumer"].as_str().unwrap_or("");
    let theirs = r["lane"].as_str().unwrap_or("");
    let owner = id
        .filter(|id| ref_owners::names(id, theirs, consumer))
        .map(|_| ref_owners::lane_id(theirs));
    if theirs != lane {
        return Ok((None, owner));
    }
    let key = r["action_key"].as_str().map(str::to_owned);
    Ok((Some((consumer.to_owned(), key)), owner))
}

/// `read` a file that other lanes' builds may replace meanwhile: again if its stamp moved under
/// the read, and an error only if it never holds still.
fn settled<T>(
    p: &Path,
    what: &str,
    mut read: impl FnMut(&crate::binary::Stamp) -> Result<T, String>,
) -> Result<T, String> {
    let mut before = crate::binary::stamp(p)?;
    for _ in 0..10 {
        let found = read(&before);
        // Removed meanwhile: what was read (or that it is gone) is the answer.
        let Ok(after) = crate::binary::stamp(p) else {
            return found;
        };
        if after == before {
            return found;
        }
        before = after;
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    Err(format!("{what} {} kept changing while it was read", p.display()))
}

fn store_served_indexed(
    lane: &Path,
    build: &Path,
    arch: &str,
    store: &Path,
    local: &BTreeSet<String>,
    packages: &BTreeMap<String, PathBuf>,
    facts: Option<&Path>,
) -> Result<(Vec<Site>, usize, usize), String> {
    let prove = proves_here(
        std::env::var_os("VIBEOS_GATE_TREE").is_some(),
        std::env::var("VIBEOS_REF_OWNERS").ok().as_deref(),
    );
    store_served_proving(lane, build, arch, store, local, packages, facts, prove)
}

/// Whether this run reads every ref and fails if one it would pass over is its own. In a gate it
/// does, unless the gate says that it runs `store_owners` once for all arches: each of the three
/// read all 638,000, 196 of the 233 s it took on one slot (2026-12-31).
fn proves_here(gate: bool, owners: Option<&str>) -> bool {
    owners == Some("check") || (gate && owners != Some("gate"))
}

/// Reads every ref of the store and compares it with what the lint has on file: the owners list,
/// and this lane's index. An arch's `rust_ub_deny` passes over a ref by those alone, so a gate runs
/// this once all its builds have written their refs (`check --scope store-owners`).
/// `errors` empty and `own` not 0 is the proof; no `v1/refs` at all is a host without a store.
fn store_owners(lane: &Path, store: &Path, facts: &Path) -> Result<Value, String> {
    use rayon::prelude::*;
    let refs = store.join("v1/refs");
    let entries = match fs::read_dir(&refs) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !store.exists() => {
            return Ok(serde_json::json!({"store": false, "read": 0, "own": 0, "errors": []}));
        }
        Err(e) => return Err(format!("{}: {e}", refs.display())),
    };
    let paths = entries
        .map(|e| e.map(|e| e.path()).map_err(|e| format!("{}: {e}", refs.display())))
        .filter(|p| p.as_ref().map_or(true, |p| p.extension().is_some_and(|x| x == "json")))
        .collect::<Result<Vec<PathBuf>, String>>()?;
    let lane_s = lane.to_string_lossy().into_owned();
    let owners = ref_owners::Owners::load(owners_path(facts, store));
    let index: HashMap<String, (Value, RefFacts)> = fs::read(ref_index_path(facts, store, &lane_s))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let me = ref_owners::lane_id(&lane_s);
    // Per ref: None if it was dropped meanwhile, else its consumer if it is this lane's, and what
    // is wrong with the files.
    type Judged = Option<(Option<String>, Option<String>)>;
    let judged: Vec<Judged> = readers(|| {
        paths
            .par_iter()
            .map(|p| {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                let id = ref_owners::name_id(&name);
                let read = settled(p, "store ref", |stamp| {
                    let (found, whose) = ref_facts(p, &lane_s, id.as_ref())?;
                    let listed = id.and_then(|id| owners.owner(&id));
                    let wrong = match listed {
                        Some(l) if found.is_some() && *l != me => {
                            Some("listed as another lane's, but it is this one's")
                        }
                        Some(l) if whose.is_some_and(|w| w != *l) => {
                            Some("listed under a lane that it does not belong to")
                        }
                        _ => index
                            .get(&name)
                            .filter(|(s, known)| *s == stamp.record() && *known != found)
                            .map(|_| "the index of this lane has something else for it"),
                    };
                    let wrong = wrong.map(|w| format!("store ref {}: {w}", p.display()));
                    Ok((found.map(|f| f.0), wrong))
                });
                match read {
                    Ok(r) => Ok(Some(r)),
                    Err(_)
                        if fs::metadata(p)
                            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
                    {
                        Ok(None)
                    }
                    Err(e) => Err(e),
                }
            })
            .collect::<Result<Vec<_>, String>>()
    })??;
    let judged: Vec<_> = judged.into_iter().flatten().collect();
    let own: Vec<&String> = judged.iter().filter_map(|(c, _)| c.as_ref()).collect();
    let of = |arch: &str| {
        let marks = [format!("/cell-link-v1-{arch}-"), format!("-{arch}-cargo-link/")];
        own.iter().filter(|c| marks.iter().any(|m| c.contains(m.as_str()))).count()
    };
    let errors: Vec<&String> = judged.iter().filter_map(|(_, wrong)| wrong.as_ref()).collect();
    Ok(serde_json::json!({
        "store": true, "read": judged.len(), "own": own.len(), "errors": errors,
        "arches": {"i386": of("i386"), "amd64": of("amd64"), "arm64": of("arm64")},
    }))
}

/// `store_owners` for the tree at `root`, with the host's store and facts.
pub fn prove_store_owners(root: &Path) -> Result<Value, String> {
    store_owners(root, &store_root(), &crate::binary::default_facts(root))
}

#[allow(clippy::too_many_arguments)]
fn store_served_proving(
    lane: &Path,
    build: &Path,
    arch: &str,
    store: &Path,
    local: &BTreeSet<String>,
    packages: &BTreeMap<String, PathBuf>,
    facts: Option<&Path>,
    prove: bool,
) -> Result<(Vec<Site>, usize, usize), String> {
    let timing = std::env::var("VIBEOS_LINT_TIMINGS").as_deref() == Ok("1");
    let mut last = std::time::Instant::now();
    let mut lap = |name: &str| {
        if timing {
            eprintln!("TIMING\tstore_served:{name}\t{:.3}", last.elapsed().as_secs_f64());
        }
        last = std::time::Instant::now();
    };
    let linked = linked_out_dirs(build)?;
    lap("linked");
    let refs = store.join("v1/refs");
    let Ok(entries) = fs::read_dir(&refs) else {
        return Ok((vec![], 0, 0)); // this host has no store: nothing was served
    };
    let lane_s = lane.to_string_lossy().into_owned();
    let marks = [
        format!("/cell-link-v1-{arch}-"),
        format!("-{arch}-cargo-link/"),
    ];
    // Every lane's refs share one directory, and the lane is only in the content. One whose
    // owner is known to be another lane is passed over by its name (ref_owners); this lane's
    // and new ones are read, in parallel. Owed: a folder per lane in the store.
    let paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    lap("list");
    let index_path = facts
        .filter(|_| crate::binary::findings_cache_enabled())
        .map(|f| ref_index_path(f, store, &lane_s));
    // name -> [stamp record, facts]; an unreadable index is only a cold one.
    let index: HashMap<String, (Value, RefFacts)> = index_path
        .as_ref()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let mut owners = index_path
        .as_ref()
        .and(facts)
        .map(|f| ref_owners::Owners::load(owners_path(f, store)));
    let me = ref_owners::lane_id(&lane_s);
    let foreign = |id: Option<[u8; 32]>| {
        id.and_then(|id| owners.as_ref()?.owner(&id)).is_some_and(|o| *o != me)
    };
    lap("owners");
    type Owner = Option<([u8; 32], [u8; 16])>;
    // Per ref: (name, the stamp to index it under, or None if racy, its facts), and its owner
    // if this run learned it.
    let (read, learned): (Vec<(String, Option<Value>, RefFacts)>, Vec<Owner>) = {
        use rayon::prelude::*;
        paths
            .par_iter()
            .filter_map(|p| {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                let id = ref_owners::name_id(&name);
                let foreign = foreign(id);
                (!foreign || prove).then_some((p, name, id, foreign))
            })
            .map(|(p, name, id, foreign)| {
                let mut owner = None;
                let read = settled(p, "store ref", |stamp| {
                    let record = stamp.record();
                    if let Some((s, known)) = index.get(&name) {
                        // "Not mine" under a store name is read once more, for whose it is.
                        if *s == record && !prove && (known.is_some() || id.is_none()) {
                            return Ok((name.clone(), Some(record), known.clone()));
                        }
                    }
                    let (found, whose) = ref_facts(p, &lane_s, id.as_ref())?;
                    owner = id.zip(whose);
                    Ok((name.clone(), (!stamp.racy()).then_some(record), found))
                });
                // Removed since the folder was listed: any lane's build or a clean-up does that.
                // Nothing refers to it any more, unless the index knows it as this lane's: then
                // its action is still read, and says so if it is gone too.
                if read.is_err()
                    && fs::metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
                {
                    let known = index.get(&name).and_then(|(_, known)| known.clone());
                    return Ok(((name, None, known), None));
                }
                if foreign && read.as_ref().is_ok_and(|r| r.2.is_some()) {
                    return Err(format!(
                        "store ref {}: listed as another lane's, but it is this one's; \
                         delete the ref-owners-v1 folder and report this",
                        p.display()
                    ));
                }
                read.map(|mut r| {
                    if owner.is_some() && r.2.is_none() {
                        r.1 = None; // the owners file answers for it from now on
                    }
                    (r, owner)
                })
            })
            .collect::<Result<Vec<_>, String>>()?
            .into_iter()
            .unzip()
    };
    if let Some(owners) = &mut owners {
        let new = learned.into_iter().flatten().filter(|(n, _)| owners.owner(n).is_none());
        let new = new.collect();
        let live = |n: &[u8; 32]| {
            let hex: String = n.iter().map(|b| format!("{b:02x}")).collect();
            refs.join(hex + ".json").exists()
        };
        owners.learn(new, paths.len(), live);
    }
    if let Some(path) = &index_path {
        let fresh: HashMap<&String, (&Value, &RefFacts)> = read
            .iter()
            .filter_map(|(n, s, f)| s.as_ref().map(|s| (n, (s, f))))
            .collect();
        let unchanged = fresh.len() == index.len()
            && fresh.iter().all(|(n, (s, f))| index.get(*n).is_some_and(|(is, i_f)| is == *s && i_f == *f));
        if !unchanged {
            let dir = path.parent().unwrap();
            let tmp = dir.join(format!(".index.{}.tmp", std::process::id()));
            let ok = fs::create_dir_all(dir).is_ok()
                && serde_json::to_vec(&fresh)
                    .ok()
                    .is_some_and(|b| fs::write(&tmp, b).is_ok());
            if ok {
                let _ = fs::rename(&tmp, path); // a lost write only costs a re-read
            }
            let _ = fs::remove_file(&tmp);
        }
    }
    lap("refs");
    let found: Vec<Option<(String, String)>> = read
        .into_iter()
        .map(|(name, _, facts)| -> Result<Option<(String, String)>, String> {
                let p = refs.join(&name);
                let Some((consumer, action_key)) = facts else {
                    return Ok(None);
                };
                let consumer = consumer.as_str();
                let Some(rest) = consumer.strip_prefix("cargo:") else {
                    return Ok(None);
                };
                let fields: Vec<&str> = rest.split('|').collect();
                if fields.len() < 3 || !marks.iter().any(|m| fields[1].contains(m.as_str())) {
                    return Ok(None);
                }
                if !linked.contains(fields[1].trim_end_matches('/')) {
                    return Ok(None); // not what this arch's current build links
                }
                if local.contains(fields[2]) {
                    return Ok(None); // built in the lane this time: its fresh unit is read locally
                }
                if !packages.contains_key(fields[2]) {
                    return Ok(None); // a body this tree no longer has: an old build's ref
                }
                let key = action_key
                    .ok_or_else(|| format!("store ref {} has no action_key", p.display()))?;
                Ok(Some((key, fields[2].to_string())))
            })
            .collect::<Result<_, String>>()?;
    let mut actions: BTreeMap<String, String> = found.into_iter().flatten().collect(); // key -> body
    lap("select");
    let mut restored = restored_actions(lane, arch, store, local, packages, facts)?;
    // One this lane's own ref names is its own, whatever else made the same bytes.
    restored.by_bytes.retain(|key, _| !actions.contains_key(key));
    actions.extend(std::mem::take(&mut restored.actions));
    lap("restored_actions");
    let (mut sites, mut units, mut missing) = (vec![], 0, vec![]);
    let mut source_hashes = HashMap::new();
    for (key, body) in &actions {
        let before = sites.len();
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
        if sites.len() > before && restored.is_foreign(key, lane, store, &mut source_hashes) {
            sites.truncate(before);
        }
    }
    lap("actions");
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

/// What `restored_actions` needs from one store action: its archive, its `-p <body>` and its
/// diagnostics blob, each by sha256 where it is a blob.
type ActionFacts = (Option<String>, Option<String>, Option<String>);

/// Every store action's facts, by action key. Reading all of v1/actions (25,562 files, 3.5 GB
/// on 2026-12-21) cost 10-11 s of every build's lint, unchanged tree or not, so each file's
/// facts are kept in the lint facts store under its stamp, for every lane: actions belong to
/// the store, not to a lane. A run stats them and reads, in parallel, only those whose stamp
/// moved; one changed in the last two seconds is read and not kept (`racy`). An action
/// collected meanwhile is left out, as the walk did before.
fn action_facts(store: &Path, facts: Option<&Path>) -> Result<Vec<(String, ActionFacts)>, String> {
    use rayon::prelude::*;
    let dir = store.join("v1/actions");
    let paths: Vec<PathBuf> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    let index_path = facts.filter(|_| crate::binary::findings_cache_enabled()).map(|f| {
        let key = format!(
            "{:x}",
            <sha2::Sha256 as sha2::Digest>::digest(
                serde_json::json!(["store-actions-v1", store]).to_string().as_bytes()
            )
        );
        f.join("store-actions-v1").join(format!("{key}.json"))
    });
    let index: HashMap<String, (Value, ActionFacts)> = index_path
        .as_ref()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let gone = |e: &std::io::Error| e.kind() == std::io::ErrorKind::NotFound;
    // Per action: (key, the stamp to keep it under, or None if racy, its facts).
    let read: Vec<(String, Option<Value>, ActionFacts)> = paths
        .par_iter()
        .map(|path| -> Result<Option<(String, Option<Value>, ActionFacts)>, String> {
            let key = path.file_stem().unwrap().to_string_lossy().into_owned();
            if fs::metadata(path).is_err_and(|e| gone(&e)) {
                return Ok(None); // collected meanwhile
            }
            settled(path, "store action", |stamp| {
                let record = stamp.record();
                if let Some((s, known)) = index.get(&key) {
                    if *s == record {
                        return Ok(Some((key.clone(), Some(record), known.clone())));
                    }
                }
                let text = match fs::read_to_string(path) {
                    Ok(t) => t,
                    Err(e) if gone(&e) => return Ok(None),
                    Err(e) => return Err(format!("store action {}: {e}", path.display())),
                };
                let action: Value = serde_json::from_str(&text)
                    .map_err(|e| format!("store action {}: {e}", path.display()))?;
                let sha = |role: &str| {
                    let o = action["outputs"].as_array()?.iter().find(|o| o["role"] == role)?;
                    Some(o["sha256"].as_str()?.to_string())
                };
                let body = action["configuration"]["effective_config"]["argv"]
                    .as_array()
                    .and_then(|a| {
                        let at = a.iter().position(|w| w == "-p")?;
                        Some(a.get(at + 1)?.as_str()?.to_string())
                    });
                let found = (sha("archive"), body, sha("diagnostics"));
                Ok(Some((key.clone(), (!stamp.racy()).then_some(record), found)))
            })
        })
        .collect::<Result<Vec<_>, String>>()?
        .into_iter()
        .flatten()
        .collect();
    if let Some(path) = &index_path {
        let fresh: HashMap<&String, (&Value, &ActionFacts)> = read
            .iter()
            .filter_map(|(k, s, f)| s.as_ref().map(|s| (k, (s, f))))
            .collect();
        let unchanged = fresh.len() == index.len()
            && fresh
                .iter()
                .all(|(k, (s, f))| index.get(*k).is_some_and(|(is, i_f)| is == *s && i_f == *f));
        if !unchanged {
            let dir = path.parent().unwrap();
            let tmp = dir.join(format!(".index.{}.tmp", std::process::id()));
            let ok = fs::create_dir_all(dir).is_ok()
                && serde_json::to_vec(&fresh).ok().is_some_and(|b| fs::write(&tmp, b).is_ok());
            if ok {
                let _ = fs::rename(&tmp, path); // a lost write only costs a re-read
            }
            let _ = fs::remove_file(&tmp);
        }
    }
    Ok(read.into_iter().map(|(k, _, f)| (k, f)).collect())
}

/// What `restored_actions` found.
#[derive(Default)]
struct Restored {
    /// Action key -> body: one action per distinct (archive, diagnostics).
    actions: BTreeMap<String, String>,
    /// The (archive, diagnostics) each of those stands for.
    by_bytes: BTreeMap<String, (String, String)>,
    /// Archive -> every action that made it, with its diagnostics.
    makers: BTreeMap<String, Vec<(String, String)>>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sources {
    Same,
    Differ,
    Unknown,
}

impl Restored {
    /// Whether the warnings of `key` belong to other sources than this tree's. The bytes alone
    /// do not say: on 2026-12-25 a line one lane had tried in ntkrnl-sys, in a function 92
    /// bodies did not use, turned every tree red that restored one of them. They are left out
    /// only if every action with them is proven to come from other source text, by each file's
    /// hash, and another action with these bytes and the same settings comes from exactly this
    /// tree's, so its warnings are the ones that count. Anything not proven keeps counting.
    fn is_foreign(
        &self,
        key: &str,
        lane: &Path,
        store: &Path,
        hashes: &mut HashMap<String, Option<String>>,
    ) -> bool {
        let Some((archive, record)) = self.by_bytes.get(key) else {
            return false;
        };
        let (with, others): (Vec<_>, Vec<_>) =
            self.makers[archive].iter().partition(|(_, r)| r == record);
        let ours: Vec<_> = others
            .iter()
            .map(|(k, _)| sources(k, lane, store, hashes))
            .filter(|(found, _)| *found == Sources::Same)
            .map(|(_, settings)| settings)
            .collect();
        with.iter().all(|(k, _)| {
            let (found, settings) = sources(k, lane, store, hashes);
            found == Sources::Differ && ours.contains(&settings)
        })
    }
}

/// The workspace's own two files change whenever any crate comes or goes. What a body takes from
/// them, its profiles and its part of the lock, is in the action's descriptor (the store
/// refuses crates that inherit anything else, lints too), so they alone make no other sources.
const WORKSPACE_FILES: [&str; 2] = ["sdk/lib/rust/Cargo.toml", "sdk/lib/rust/Cargo.lock"];

/// How the sources an action was compiled from compare with this tree's, and the settings it
/// was compiled with. `hashes` keeps this tree's files: Some(sha256), or None for one it does
/// not have.
fn sources(
    key: &str,
    lane: &Path,
    store: &Path,
    hashes: &mut HashMap<String, Option<String>>,
) -> (Sources, Value) {
    let unknown = (Sources::Unknown, Value::Null);
    let path = store.join("v1/actions").join(format!("{key}.json"));
    let action: Option<Value> =
        fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let Some(action) = action else {
        return unknown;
    };
    let Some(files) = action["input_inventory"].as_object() else {
        return unknown;
    };
    let mut verdict = if files.is_empty() { Sources::Unknown } else { Sources::Same };
    for (file, facts) in files {
        let Some(theirs) = facts["sha256"].as_str() else {
            return unknown;
        };
        if !hashes.contains_key(file) {
            let ours = match fs::read(lane.join(file)) {
                Ok(b) => Some(format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(b))),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(_) => return unknown,
            };
            hashes.insert(file.clone(), ours);
        }
        if hashes[file].as_deref() != Some(theirs) && !WORKSPACE_FILES.contains(&file.as_str()) {
            verdict = Sources::Differ;
        }
    }
    let of = &action["descriptor"];
    let settings = ["context", "lock", "profiles", "request", "resolver"];
    (verdict, settings.iter().map(|k| of[k].clone()).collect())
}

/// The store actions behind cells the whole-cell cache restored. A hit runs no build script,
/// so it binds no ref and its depfile names no OUT_DIR: without this a tree built from hits
/// read 6-12 units here instead of about 3,000, and passed. The cache keeps the recorded
/// depfile in `<exe>.cell-cache`; its store blobs are the bodies, and a blob's actions carry
/// the diagnostics. Where several actions made the same bytes with different diagnostics,
/// all of them count, but for those `Restored::is_foreign` proves to be another tree's.
fn restored_actions(
    lane: &Path,
    arch: &str,
    store: &Path,
    local: &BTreeSet<String>,
    packages: &BTreeMap<String, PathBuf>,
    facts: Option<&Path>,
) -> Result<Restored, String> {
    static BLOB: OnceLock<Regex> = OnceLock::new();
    let blob = BLOB.get_or_init(|| Regex::new(r"/v1/blobs/sha256/../([0-9a-f]{64})").unwrap());
    let subdirs = |d: &Path| -> Vec<PathBuf> {
        fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect()
    };
    let shard = format!("cell-link-v1-{arch}-");
    let mut blobs = BTreeSet::new();
    for dir in subdirs(&lane.join("sdk/lib/rust/target")) {
        if !dir
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with(&shard))
        {
            continue;
        }
        for marker in subdirs(&dir)
            .iter()
            .flat_map(|triple| subdirs(&triple.join("release")))
            .filter(|p| p.extension().is_some_and(|x| x == "cell-cache"))
        {
            let text = fs::read_to_string(&marker)
                .map_err(|e| format!("restored cell {}: {e}", marker.display()))?;
            blobs.extend(blob.captures_iter(&text).map(|c| c[1].to_string()));
        }
    }
    if blobs.is_empty() {
        return Ok(Restored::default());
    }
    // (blob, diagnostics) -> (action, body): one action per distinct record.
    let mut found: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    let mut named = BTreeSet::new();
    let mut makers: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (key, (archive, body, record)) in action_facts(store, facts)? {
        let Some(archive) = archive.filter(|a| blobs.contains(a)) else {
            continue;
        };
        let body = body.ok_or_else(|| {
            format!("store action {}: no -p <body>", store.join("v1/actions").join(format!("{key}.json")).display())
        })?;
        named.insert(archive.clone());
        if local.contains(&body) || !packages.contains_key(&body) {
            continue; // as for refs: built here this time, or not in this tree
        }
        let record = record.unwrap_or_default(); // empty: reported by the caller
        makers.entry(archive.clone()).or_default().push((key.clone(), record.clone()));
        let entry = found
            .entry((archive, record))
            .or_insert_with(|| (key.clone(), body.clone()));
        if key < entry.0 {
            *entry = (key, body);
        }
    }
    let lost: Vec<&str> = blobs.difference(&named).map(|b| &b[..12]).collect();
    if !lost.is_empty() {
        return Err(format!(
            "{} store bod{} in cells restored from the cell cache have no action left, so their \
             warnings cannot be read: {}; fix: VIBEOS_CELL_CACHE=0 ./vibeos-cli build --clean --arch {arch}",
            lost.len(),
            if lost.len() == 1 { "y" } else { "ies" },
            lost.join(", ")
        ));
    }
    let mut restored = Restored { makers, ..Restored::default() };
    for (bytes, (key, body)) in found {
        restored.by_bytes.insert(key.clone(), bytes);
        restored.actions.insert(key, body);
    }
    Ok(restored)
}

/// The warnings of bodies that restored cells built privately in the lane that recorded them
/// (`<crate>.cell-objs/private-warnings.jsonl`, vibeos-test's cell_cache.rs): (sites, units).
/// One unit serves many cells, so each row counts once; a crate built here this time is read
/// from its own unit, and one this tree does not have is not read.
fn restored_private(
    lane: &Path,
    arch: &str,
    local: &BTreeSet<String>,
    packages: &BTreeMap<String, PathBuf>,
) -> Result<(Vec<Site>, usize), String> {
    let subdirs = |d: &Path| -> Vec<PathBuf> {
        let entries = fs::read_dir(d).into_iter().flatten().flatten();
        entries.map(|e| e.path()).collect()
    };
    let shard = format!("cell-link-v1-{arch}-");
    let mut rows = BTreeSet::new();
    for dir in subdirs(&lane.join("sdk/lib/rust/target")) {
        if !dir
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with(&shard))
        {
            continue;
        }
        for objs in subdirs(&dir)
            .iter()
            .flat_map(|triple| subdirs(&triple.join("release")))
            .filter(|p| p.extension().is_some_and(|x| x == "cell-objs"))
        {
            match fs::read_to_string(objs.join("private-warnings.jsonl")) {
                Ok(t) => rows.extend(t.lines().map(str::to_string)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {} // no private body
                Err(e) => return Err(format!("restored cell {}: {e}", objs.display())),
            }
        }
    }
    let (mut sites, mut units) = (vec![], 0);
    for line in rows {
        let row: Value =
            serde_json::from_str(&line).map_err(|e| format!("private warnings row: {e}"))?;
        let unit = row["unit"].as_str().unwrap_or_default();
        let krate = unit.rsplit_once('-').map_or(unit, |(c, _)| c);
        if local.contains(krate) || !packages.contains_key(krate) {
            continue;
        }
        units += 1;
        sites.extend(
            row["messages"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(site_of),
        );
    }
    Ok((sites, units))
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

/// A seed carries no cargo records and a cache hit makes none, so a real build can have no units.
fn no_units(build: &Path) -> String {
    if build.join("build.ninja").is_file() {
        format!(
            "NOT JUDGED: cargo has compiled nothing in this tree yet, so there are no warnings to read \
             for {}; a crate is judged here once it is compiled here\n",
            build.display()
        )
    } else {
        format!("NO CARGO UNITS under {}: not a build dir?\n", build.display())
    }
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    run_with(ctx, &store_root())
}

fn run_with(ctx: &BinaryContext, store: &Path) -> Result<CheckOutput, String> {
    // Phase times under VIBEOS_LINT_TIMINGS=1, like the per-rule TIMING lines.
    let timing = std::env::var("VIBEOS_LINT_TIMINGS").as_deref() == Ok("1");
    let start = std::time::Instant::now();
    let mut last = start;
    let mut phase = |name: &str| {
        if timing {
            eprintln!("TIMING\trust_ub_deny:{name}\t{:.3}", last.elapsed().as_secs_f64());
        }
        last = std::time::Instant::now();
    };
    let packages = package_dirs(&ctx.root);
    phase("packages");
    let extra = unit_dirs(&ctx.root, &ctx.arch)?;
    let mut dirs = vec![ctx.build_dir.clone()];
    dirs.extend(extra.iter().cloned());
    let units = read_all_units(&dirs, &ctx.root, &packages)?;
    phase("units");
    // A tree served whole from the shared caches has no unit of its own; the store has them, and
    // the count at the end says so if it has none either.
    if units.is_empty() && !ctx.build_dir.join("build.ninja").is_file() {
        return Ok(CheckOutput {
            coverage: None,
            stdout: String::new(),
            stderr: no_units(&ctx.build_dir),
            returncode: 2,
        });
    }
    let (fresh, stale) = coverage(&units);
    phase("coverage");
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
    phase("merge");
    let (served, served_units, served_actions) =
        store_served_indexed(
            &ctx.root,
            &ctx.build_dir,
            &arch,
            store,
            &fresh,
            &packages,
            Some(&ctx.facts),
        )?;
    phase("store_served");
    let (private, private_units) = restored_private(&ctx.root, &arch, &fresh, &packages)?;
    phase("restored_private");
    let seen: BTreeSet<_> = sites.iter().map(Site::key).collect();
    let mut extra_sites: Vec<Site> = served
        .into_iter()
        .chain(private)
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
        return Ok(CheckOutput { coverage: None,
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
         {served_units} unit(s) from {served_actions} store-served bod(ies), {private_units} unit(s) \
         built privately by restored cells\n",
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
        coverage: None,
    }
    .reading(fresh.len() + served_units + private_units, vec![]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seeded_build_without_cargo_records_is_not_called_a_wrong_folder() {
        let root = temp();
        let build = root.join("build-i386");
        fs::create_dir_all(&build).unwrap();
        assert!(no_units(&build).contains("not a build dir?"));
        fs::write(build.join("build.ninja"), "").unwrap();
        let said = no_units(&build);
        assert!(said.starts_with("NOT JUDGED") && !said.contains("not a build dir"), "{said}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_file_replaced_under_the_read_is_read_again() {
        let dir = std::env::temp_dir().join(format!("vibeos-lint-settled-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("ref.json");
        fs::write(&p, "old").unwrap();
        let mut reads = 0;
        let got = settled(&p, "store ref", |_| {
            reads += 1;
            let text = fs::read_to_string(&p).unwrap();
            if reads == 1 {
                fs::write(&p, "newer").unwrap(); // another lane's build
                return Err("half a record".into());
            }
            Ok(text)
        });
        assert_eq!((got, reads), (Ok("newer".into()), 2));
        let mut n = 0;
        let never = settled(&p, "store ref", |_| {
            n += 1;
            fs::write(&p, "x".repeat(n)).unwrap();
            Ok(())
        });
        assert!(never.unwrap_err().contains("kept changing"));
        fs::remove_dir_all(&dir).unwrap();
    }
    use std::time::{SystemTime, UNIX_EPOCH};
    use vibeos_codegen::cargo_units::{dep_info, resolve_dep, unit_staleness};

    #[test]
    fn a_gate_that_proves_the_owners_once_says_so_and_nothing_else_turns_the_proof_off() {
        assert!(!proves_here(false, None) && !proves_here(false, Some("gate")));
        assert!(proves_here(true, None) && proves_here(true, Some("")));
        assert!(proves_here(false, Some("check")) && proves_here(true, Some("check")));
        assert!(!proves_here(true, Some("gate")));
    }

    /// The gate's one proof stands for all three arches: a wrong owner is found whichever arch's
    /// build wrote the ref, and so are another lane's and a wrong entry in this lane's index.
    #[test]
    fn one_proof_finds_a_wrong_owner_of_any_arch() {
        let root = temp();
        let (lane, store, facts) = (root.join("lane"), root.join("store"), root.join("facts"));
        let proof = || store_owners(&lane, &store, &facts);
        assert_eq!(proof().unwrap()["store"], false, "a host without a store");
        fs::create_dir_all(&store).unwrap();
        assert!(proof().is_err(), "a store without its refs is not a proof");
        fs::create_dir_all(store.join("v1/refs")).unwrap();
        assert_eq!(proof().unwrap()["own"], 0);
        let named = |lane: &Path, arch: &str| {
            let consumer = format!("cargo:a|/t/cell-link-v1-{arch}-1/out|a-rust|[]|true|false");
            let id = vibeos_build::artifact_store::canonical(&serde_json::json!([lane, consumer]));
            let name = format!("{:x}.json", <sha2::Sha256 as sha2::Digest>::digest(id.unwrap()));
            let text = serde_json::json!({"lane":lane,"action_key":"k","consumer":consumer});
            write(&store.join("v1/refs").join(&name), &text.to_string());
            name
        };
        let arches = ["i386", "amd64", "arm64"];
        let ours = arches.map(|a| named(&lane, a));
        let theirs = named(&root.join("elsewhere"), "amd64");
        let id = |name: &str| ref_owners::name_id(name).unwrap();
        let list = |entries: Vec<(&String, &str)>| {
            let _ = fs::remove_dir_all(&facts);
            let new = entries.iter().map(|(n, l)| (id(n), ref_owners::lane_id(l))).collect();
            ref_owners::Owners::load(owners_path(&facts, &store)).learn(new, 9, |_| true);
        };
        let me = lane.to_string_lossy().into_owned();
        list(ours.iter().map(|n| (n, me.as_str())).collect());
        let good = proof().unwrap();
        assert_eq!(
            good,
            serde_json::json!({"store": true, "read": 4, "own": 3, "errors": [],
                               "arches": {"i386": 1, "amd64": 1, "arm64": 1}})
        );
        for wrong in &ours {
            list(ours.iter().map(|n| (n, if n == wrong { "/x" } else { me.as_str() })).collect());
            let errors = proof().unwrap()["errors"].clone();
            let errors = errors.as_array().unwrap();
            assert_eq!(errors.len(), 1, "{errors:?}");
            let said = errors[0].as_str().unwrap();
            assert!(said.contains(wrong.as_str()) && said.contains("it is this one's"), "{said}");
        }
        list(vec![(&theirs, "/x")]);
        assert!(proof().unwrap()["errors"][0].as_str().unwrap().contains(&theirs));

        // The index answers for a ref while its stamp holds, so it is compared too.
        list(vec![]);
        let index = ref_index_path(&facts, &store, &me);
        let stamp = crate::binary::stamp(&store.join("v1/refs").join(&ours[1])).unwrap().record();
        let entry: (Value, RefFacts) = (stamp, None);
        write(&index, &serde_json::json!({ours[1].as_str(): entry}).to_string());
        assert!(proof().unwrap()["errors"][0].as_str().unwrap().contains("index of this lane"));
        fs::remove_dir_all(&root).unwrap();
    }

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
        let packages: BTreeMap<String, PathBuf> = ["beep-rust", "nod-rust", "old-rust"]
            .iter()
            .map(|p| (p.to_string(), lane.join(p)))
            .collect();
        let (sites, units, actions) =
            store_served(&lane, &build, "amd64", &store, &BTreeSet::new(), &packages).unwrap();
        assert_eq!((units, actions), (2, 1));

        // A ref that another lane drops between the listing and the read serves nothing; a
        // dangling link stands for it here.
        std::os::unix::fs::symlink("dropped", store.join("v1/refs/dropped.json")).unwrap();
        let served =
            store_served(&lane, &build, "amd64", &store, &BTreeSet::new(), &packages).unwrap();
        assert_eq!((served.1, served.2), (2, 1));
        fs::remove_file(store.join("v1/refs/dropped.json")).unwrap();

        // The ref index: refs newer than two seconds are read and not indexed; older ones
        // are answered from it while their stamp holds, and read again once it moves.
        let facts = root.join("facts");
        // Said outright, not taken from the environment: inside a gate everything is read.
        let indexed = |facts: &Path| {
            store_served_proving(
                &lane, &build, "amd64", &store, &BTreeSet::new(), &packages, Some(facts), false,
            )
            .unwrap()
            .2
        };
        assert_eq!(indexed(&facts), 1);
        let index = ref_index_path(&facts, &store, &lane.to_string_lossy());
        let entries = |p: &Path| -> usize {
            serde_json::from_slice::<HashMap<String, Value>>(&fs::read(p).unwrap_or_default())
                .map(|m| m.len())
                .unwrap_or(0)
        };
        assert_eq!(entries(&index), 0, "refs this new are racy");
        std::thread::sleep(std::time::Duration::from_millis(2100));
        assert_eq!(indexed(&facts), 1);
        assert_eq!(entries(&index), 3);
        // Poison the index: the served ref now "belongs to another lane". Trusting the index
        // means it no longer counts, which proves the index, not the file, answered.
        let mut m: HashMap<String, (Value, RefFacts)> =
            serde_json::from_slice(&fs::read(&index).unwrap()).unwrap();
        m.get_mut("served.json").unwrap().1 = None;
        fs::write(&index, serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(indexed(&facts), 0);
        // Rewriting the ref moves its stamp, so it is read again.
        reference("served", &lane, 1, "beep", &key('a'));
        assert_eq!(indexed(&facts), 1);
        // A ref that is listed and gone when it is read, as another lane's build leaves it (a
        // dangling link does the same): no error. One the index knows as this lane's still counts.
        reference("served", &lane, 1, "beep", &key('a'));
        let gone = store.join("v1/refs/gone.json");
        std::os::unix::fs::symlink(root.join("nowhere"), &gone).unwrap();
        assert_eq!(indexed(&facts), 1);
        let ours: RefFacts = Some((
            format!("cargo:nod-cargo|{}|nod-rust|[]|true|false", out(3, "nod")),
            Some(key('b')),
        ));
        fs::write(
            &index,
            serde_json::json!({"gone.json": (Value::Null, ours)}).to_string(),
        )
        .unwrap();
        assert_eq!(indexed(&facts), 2);
        fs::remove_file(&gone).unwrap();
        assert_eq!(indexed(&facts), 1);

        // Refs under the names the store gives: another lane's is read once and then passed over
        // by its name, unless `prove`; this lane's always counts, whatever became of the file.
        let named = |lane: &Path, n: u32, c: &str, k: &str| {
            let consumer = format!("cargo:{c}-cargo|{}|{c}-rust|[]|true|false", out(n, c));
            let id = vibeos_build::artifact_store::canonical(&serde_json::json!([lane, consumer]));
            let name = format!("{:x}.json", <sha2::Sha256 as sha2::Digest>::digest(id.unwrap()));
            let text = serde_json::json!({"lane":lane,"action_key":k,"consumer":consumer});
            write(&store.join("v1/refs").join(&name), &text.to_string());
            name
        };
        let facts = root.join("facts2");
        let go = |prove| {
            store_served_proving(
                &lane, &build, "amd64", &store, &BTreeSet::new(), &packages, Some(&facts), prove,
            )
            .map(|r| r.2)
        };
        let theirs = named(&root.join("elsewhere"), 3, "nod", &key('b'));
        assert_eq!(go(false), Ok(1));
        fs::write(store.join("v1/refs").join(&theirs), "{ not json").unwrap();
        assert_eq!((go(false), go(true)), (Ok(1), Ok(1)));
        let ours = named(&lane, 3, "nod", &key('b'));
        assert_eq!((go(false), go(true)), (Ok(2), Ok(2)));
        let owners = || ref_owners::Owners::load(owners_path(&facts, &store));
        let id = |name: &str| ref_owners::name_id(name).unwrap();
        let me = ref_owners::lane_id(&lane.to_string_lossy());
        assert_eq!(owners().owner(&id(&ours)), Some(&me));
        assert!(owners().owner(&id(&theirs)).is_some_and(|o| *o != me));
        for left in [&b"not this format"[..], b""] {
            for f in fs::read_dir(facts.join("ref-owners-v1")).unwrap().flatten() {
                fs::write(f.path(), left).unwrap();
            }
            assert_eq!(go(false), Ok(2));
        }
        // Nothing in the code can write a wrong owner; if one were there, `prove` finds it.
        fs::remove_dir_all(&facts).unwrap();
        owners().learn(vec![(id(&ours), ref_owners::lane_id("/x"))], 9, |_| true);
        assert_eq!(go(false), Ok(1));
        assert!(go(true).unwrap_err().contains("it is this one's"));
        fs::remove_file(store.join("v1/refs").join(ours)).unwrap();
        fs::remove_file(store.join("v1/refs").join(theirs)).unwrap();
        assert_eq!(sites.len(), 1);
        assert_eq!(
            (sites[0].path.as_str(), sites[0].line),
            ("beep-rust/src/lib.rs", 7)
        );
        assert_eq!(sites[0].lint, "static_mut_refs");
        assert!(
            store_served(&lane, &build, "i386", &store, &BTreeSet::new(), &packages)
                .unwrap()
                .0
                .is_empty()
        );
        // a LINKED body served before diagnostics existed is an error, not "0 warnings"
        action(&key('c'), false);
        reference("pre-diagnostics", &lane, 3, "nod", &key('c'));
        let err =
            store_served(&lane, &build, "amd64", &store, &BTreeSet::new(), &packages).unwrap_err();
        assert!(
            err.contains("nod-rust") && err.contains("no diagnostics record"),
            "{err}"
        );
        // ...unless this build compiled nod-rust itself: then that old ref is superseded
        let local = BTreeSet::from(["nod-rust".to_string()]);
        assert_eq!(
            store_served(&lane, &build, "amd64", &store, &local, &packages)
                .unwrap()
                .2,
            1
        );
        // ...and so it is when nod-rust is no longer in the tree: the consumer cell still
        // sits at the same linked OUT_DIR, but what it links now is not that body
        let without_nod: BTreeMap<String, PathBuf> = packages
            .iter()
            .filter(|(k, _)| k.as_str() != "nod-rust")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        assert_eq!(
            store_served(
                &lane,
                &build,
                "amd64",
                &store,
                &BTreeSet::new(),
                &without_nod
            )
            .unwrap()
            .2,
            1
        );
        // A cell restored from the cell cache has no ref here, only its marker's blobs.
        let restored = key('d');
        let body_sha = "e".repeat(64);
        write(
            &store.join(format!("v1/actions/{restored}.json")),
            &serde_json::json!({"outputs":[{"role":"archive","sha256":body_sha},
                {"role":"diagnostics","sha256":sha}],
                "configuration":{"effective_config":{"argv":["cargo","-p","old-rust"]}}})
            .to_string(),
        );
        let marker = lane.join(
            "sdk/lib/rust/target/cell-link-v1-amd64-5/x86_64-pc-windows-gnu/release/old.exe.cell-cache",
        );
        write(
            &marker,
            &format!("a.exe: /s/v1/blobs/sha256/ee/{body_sha}\n"),
        );
        let served = |arch| store_served(&lane, &build, arch, &store, &local, &packages);
        assert_eq!(served("amd64").unwrap().2, 2);
        assert_eq!(served("i386").unwrap().2, 0);
        write(
            &marker,
            &format!("a.exe: /s/v1/blobs/sha256/ff/{}\n", "f".repeat(64)),
        );
        let err = served("amd64").unwrap_err();
        assert!(err.contains("no action left"), "{err}");
        assert!(
            store_site_path("/x/staging/k/snapshot/sdk/lib/rust/a/src/b.rs".into()) == "a/src/b.rs"
        );
        let _ = fs::remove_dir_all(root);
    }
    /// The store's action facts are kept by stamp and shared: a second run answers from the
    /// index (a poisoned entry proves it), a rewritten action is read again, a removed one
    /// drops out, and a racy one is read but never kept.
    #[test]
    fn action_facts_are_kept_by_stamp_and_reread_when_an_action_changes() {
        use std::time::Duration;
        let root = temp();
        let (store, facts) = (root.join("store"), root.join("facts"));
        let action = |archive: &str, body: &str| {
            serde_json::json!({"outputs":[{"role":"archive","sha256":archive},{"role":"diagnostics","sha256":"d"}],
                "configuration":{"effective_config":{"argv":["cargo","-p",body]}}})
            .to_string()
        };
        let (a, b) = (store.join("v1/actions/a.json"), store.join("v1/actions/b.json"));
        write(&a, &action("aa", "a-rust"));
        write(&b, &action("bb", "b-rust"));
        let old = SystemTime::now() - Duration::from_secs(60);
        let age = |p: &Path| fs::File::options().write(true).open(p).unwrap().set_modified(old).unwrap();
        age(&a);
        age(&b);
        // Read while racy (ctime is now): read, and not kept.
        let racy = action_facts(&store, Some(&facts)).unwrap();
        assert_eq!(racy.len(), 2);
        let index_dir = facts.join("store-actions-v1");
        let kept = || -> Value {
            let f = fs::read_dir(&index_dir).unwrap().next().unwrap().unwrap().path();
            serde_json::from_slice(&fs::read(f).unwrap()).unwrap()
        };
        let none_kept = fs::read_dir(&index_dir).map_or(true, |d| d.count() == 0)
            || kept().as_object().unwrap().is_empty();
        assert!(none_kept, "racy entries are not kept");
        std::thread::sleep(Duration::from_millis(2100)); // past the racy window for ctime
        let mut got: BTreeMap<_, _> = action_facts(&store, Some(&facts)).unwrap().into_iter().collect();
        assert_eq!(got["a"], (Some("aa".into()), Some("a-rust".into()), Some("d".into())));
        assert_eq!(kept().as_object().unwrap().len(), 2);
        // Poison a's entry: an answer from the index returns it.
        let f = fs::read_dir(&index_dir).unwrap().next().unwrap().unwrap().path();
        let poisoned = fs::read_to_string(&f).unwrap().replace("a-rust", "poison");
        fs::write(&f, poisoned).unwrap();
        got = action_facts(&store, Some(&facts)).unwrap().into_iter().collect();
        assert_eq!(got["a"].1.as_deref(), Some("poison"), "the index answered");
        // Rewritten: its stamp moved, so it is read again; removed: it drops out.
        write(&a, &action("a2", "a-rust"));
        age(&a);
        fs::remove_file(&b).unwrap();
        got = action_facts(&store, Some(&facts)).unwrap().into_iter().collect();
        assert_eq!(got["a"], (Some("a2".into()), Some("a-rust".into()), Some("d".into())));
        assert!(!got.contains_key("b"));
        // Without a facts store every action is read.
        assert_eq!(action_facts(&store, None).unwrap().len(), 1);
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
    fn a_restored_bodys_warning_counts_unless_it_is_proven_to_be_another_trees() {
        let root = temp();
        let (lane, build, store) = (root.join("lane"), root.join("lane/build-amd64"), root.join("store"));
        fs::create_dir_all(store.join("v1/refs")).unwrap();
        fs::create_dir_all(&build).unwrap();
        let source = "sdk/lib/rust/shared/src/lib.rs";
        let sha = |t: &str| format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(t));
        write(&lane.join(source), "ours");
        // The cell is a hit: only its marker names the body's bytes.
        let bytes = "ab".repeat(32);
        write(
            &lane.join("sdk/lib/rust/target/cell-link-v1-amd64-5/t/release/a.exe.cell-cache"),
            &format!("a.exe: /s/v1/blobs/sha256/ab/{bytes}\n"),
        );
        let packages: BTreeMap<_, _> = [("body-rust".to_string(), lane.join("body"))].into();
        // An action with these bytes: its sources, and whether it carries the warning.
        let settings = std::cell::Cell::new("one");
        let action = |key: char, sources: Value, warns: bool| {
            let msg = r#"{"$message_type":"diagnostic","level":"warning","message":"x","code":{"code":"static_mut_refs"},"spans":[{"is_primary":true,"file_name":"shared/src/lib.rs","line_start":7,"column_start":9}]}"#;
            let text = format!("{{\"unit\":\"{key}\",\"messages\":[{}]}}\n", if warns { msg } else { "" });
            let id = sha(&text);
            write(&store.join(format!("v1/blobs/sha256/{}/{id}", &id[..2])), &text);
            write(
                &store.join(format!("v1/actions/{}.json", key.to_string().repeat(64))),
                &serde_json::json!({
                    "configuration":{"effective_config":{"argv":["-p","body-rust"]}},
                    "descriptor":{"profiles":settings.get()},
                    "input_inventory":sources,
                    "outputs":[{"role":"archive","sha256":bytes},{"role":"diagnostics","sha256":id}],
                })
                .to_string(),
            );
        };
        let from = |text: &str| serde_json::json!({source: {"bytes": 4, "sha256": sha(text)}});
        let sites = || {
            store_served(&lane, &build, "amd64", &store, &BTreeSet::new(), &packages).unwrap().0.len()
        };
        // Ours is clean, the other tree's warns: green.
        action('a', from("ours"), false);
        action('b', from("theirs"), true);
        assert_eq!(sites(), 0);
        // A file this tree does not have is other sources too.
        action('b', serde_json::json!({"sdk/lib/rust/shared/src/new.rs": {"sha256": sha("x")}}), true);
        assert_eq!(sites(), 0);
        // The workspace's crate list and lock are not a body's sources; its other files are.
        let with_workspace = |text: &str| {
            let mut files = from(text);
            for f in WORKSPACE_FILES {
                files[f] = serde_json::json!({"sha256": sha("another crate list")});
            }
            files
        };
        write(&lane.join(WORKSPACE_FILES[0]), "this tree's crate list");
        action('a', with_workspace("ours"), false);
        action('b', with_workspace("theirs"), true);
        assert_eq!(sites(), 0);
        action('b', with_workspace("ours"), true);
        assert_eq!(sites(), 1);
        // Ours is clean but was compiled with other settings: that may be why.
        settings.set("two");
        action('a', from("ours"), false);
        settings.set("one");
        action('b', from("theirs"), true);
        assert_eq!(sites(), 1);
        action('a', from("ours"), false);
        assert_eq!(sites(), 0);
        // Without the hash, or the list of sources, nothing is proven.
        action('b', serde_json::json!({source: {"bytes": 4}}), true);
        assert_eq!(sites(), 1);
        for nothing in [Value::Null, serde_json::json!({})] {
            action('b', nothing, true);
            assert_eq!(sites(), 1);
        }
        // Ours warns, the other tree fixed it: red.
        action('a', from("ours"), true);
        action('b', from("theirs"), false);
        assert_eq!(sites(), 1);
        // Both warn, in one record: red.
        action('b', from("theirs"), true);
        assert_eq!(sites(), 1);
        // No action left that is ours, so the other tree's is all there is: red.
        fs::remove_file(store.join(format!("v1/actions/{}.json", "a".repeat(64)))).unwrap();
        assert_eq!(sites(), 1);
        // Clean again beside ours, and red once this tree is edited: then neither is ours.
        action('a', from("ours"), false);
        assert_eq!(sites(), 0);
        write(&lane.join(source), "edited");
        assert_eq!(sites(), 1);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn warnings_of_bodies_restored_cells_built_privately_are_read_once() {
        let lane = temp();
        let site = diag(
            "ub-rust/src/lib.rs",
            7,
            "static_mut_refs",
            "creating a reference",
        );
        let row = format!("{{\"messages\":[{site}],\"unit\":\"ub-rust-0000000000000001\"}}\n");
        for cell in ["a", "b"] {
            write(
                &lane.join(format!(
                    "sdk/lib/rust/target/cell-link-v1-amd64-{cell}/t/release/{cell}-cargo.cell-objs/private-warnings.jsonl"
                )),
                &row,
            );
        }
        let packages = BTreeMap::from([("ub-rust".to_string(), lane.join("ub-rust"))]);
        let read = |arch, local: &[&str]| {
            let local = local.iter().map(|s| s.to_string()).collect();
            let (sites, units) = restored_private(&lane, arch, &local, &packages).unwrap();
            (sites.len(), units)
        };
        assert_eq!(read("amd64", &[]), (1, 1));
        assert_eq!(read("i386", &[]), (0, 0));
        assert_eq!(read("amd64", &["ub-rust"]), (0, 0), "built here this time");
        let _ = fs::remove_dir_all(lane);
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
        let tool_crate = root.join("tools/some-tool");
        write(
            &tool_crate.join("Cargo.toml"),
            "[package]\nname = \"some-tool\"\n",
        );
        write(&tool_crate.join("src/lib.rs"), "");
        let untracked = root.join("untracked/Cargo.toml");
        write(&untracked, "[package]\nname = \"untracked-crate\"\n");
        git_add(
            &root,
            &[
                "sdk/lib/rust/crate-rust/Cargo.toml",
                "tools/some-tool/Cargo.toml",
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
        assert_eq!(packages.get("some-tool").unwrap(), &tool_crate);
        assert!(!packages.contains_key("untracked-crate"));
        assert_eq!(
            resolve_dep("src/lib.rs", &root, "some-tool", &packages).unwrap(),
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
