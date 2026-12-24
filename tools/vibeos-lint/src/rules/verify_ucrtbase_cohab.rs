//! Keeps msvcrt's CRT out of ucrtbase (the native port of the retired
//! verify_ucrtbase_cohab.py). Its objects-and-nm model is shared with
//! `tools/codegen ucrt-burndown` (vibeos_codegen::ucrt_burndown).
use crate::{Corpus, Rule, SourceFile, SourceSet};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use vibeos_codegen::ucrt_burndown::{
    archive_path, cell_own_objects, nm_defined, objects_under, parse_spec_exports,
};

pub struct VerifyUcrtbaseCohab;
const INPUTS: &[SourceSet] = &[
    SourceSet::tree(
        "ucrt-rust",
        &["sdk/lib/rust"],
        &["rs"],
        &["Cargo.toml", "build.rs"],
    )
    .with_inputs(),
    SourceSet::tree("ucrt-cpp", &["sdk/lib/ucrt"], &["cpp", "h", "c"], &[]).with_inputs(),
    SourceSet::tree("ucrt-inc", &["sdk/lib/ucrt/inc"], &["h"], &[]).with_inputs(),
    SourceSet::tree(
        "ucrt-cmake",
        &["dll/win32/ucrtbase", "dll/win32/msvcrt"],
        &[],
        &["CMakeLists.txt"],
    )
    .with_inputs(),
    SourceSet::tree("ucrt-spec", &["dll/win32/ucrtbase"], &["spec"], &[]).with_inputs(),
    SourceSet::tracked("ucrt-control", &["yaml"], &["ucrt-takeover.yaml"]),
];
const ROOT_CRATE: &str = "crt-shared-cargo";
const FORBIDDEN: &str = "msvcrt-crt-rust";
const CRATES: &[&str] = &["crt-shared-cargo", "msvcrt-crt-cargo"];
const ARCHES: &[(&str, &str)] = &[
    ("i386", "i686-pc-windows-gnu"),
    ("amd64", "x86_64-pc-windows-gnu"),
    ("arm64", "aarch64-pc-windows-gnullvm"),
];
const OURS: &[(&str, &str)] = &[
    (
        "msvcrt_shared",
        "dll/win32/msvcrt/CMakeFiles/msvcrt_shared.dir",
    ),
    ("crtmath", "sdk/lib/crt/CMakeFiles/crtmath.dir"),
    ("vcruntime", "sdk/lib/vcruntime/CMakeFiles/vcruntime.dir"),
    ("vcstartup", "sdk/lib/vcstartup/CMakeFiles/vcstartup.dir"),
    ("chkstk", "sdk/lib/crt/CMakeFiles/chkstk.dir"),
    // libwine has no C objects since its varargs shim moved onto wine-rust thunks (va_entry!);
    // `wine` is an INTERFACE name over the Rust archive.
    ("setjmp", "sdk/lib/vcruntime/CMakeFiles/setjmp.dir"),
    // The whole dir: dummy.c's globals are a Rust object in rust-objects/ (add_rust_object),
    // the i386 asm in CMakeFiles/pseh.dir; amd64/arm64 pseh.dir holds nothing now.
    ("pseh", "sdk/lib/pseh"),
    // Resolved through the cell's depfile (cell_own_objects), not this path.
    ("ucrtbase-own", "dll/win32/ucrtbase"),
];
const REBUILD: &[(&str, &str, &str)] = &[
    (
        "dll/win32/ucrtbase/CMakeLists.txt",
        "UCRT_SHARED_RUST_SOURCES",
        "crt-shared-cargo",
    ),
    (
        "dll/win32/msvcrt/CMakeLists.txt",
        "MSVCRT_CRT_RUST_SOURCES",
        "msvcrt-crt-cargo",
    ),
];

fn re(p: &'static str) -> &'static Regex {
    static R: OnceLock<BTreeMap<&'static str, Regex>> = OnceLock::new();
    R.get_or_init(|| {
        [
            r"(?m)^\s*([A-Za-z0-9_-]+)\s*=(.*)$",
            r"^\s*([A-Za-z0-9_-]+)\s*=(.*)$",
            r#"\bpath\s*=\s*"([^"]+)""#,
            r"\bpath\s*=",
            r"(?m)^\s*extern\s+crate\s+([A-Za-z0-9_]+)\s*;",
            r#"(?s)extern\s+"C"\s*\{(.*?)\n\s*\}"#,
            r"\bfn\s+([A-Z][A-Za-z0-9]*)\s*\(",
            r"\bfn\s+(\w+)\s*\(",
            r"\b(?:WINAPI|APIENTRY|NTAPI|__stdcall)\s+(\w+)\s*\(",
            r#"_CRTALLOC\("\.CRT\$X[^\"]*"\)\s*\w+\s+const\s+(\w+)\s*="#,
            r"(_CRT_LINKER_FORCE_INCLUDE|force_include!)\(\s*([\w]+)\s*\)",
            r"rust_crate_sources\(\s*([A-Za-z0-9_]+)\s+\S+\s+(\S+)\s*\)",
            r"set\(\s*\w+_RUST_CRATES\b",
            r"add_cargo_module\([^)]*\bBODY_CRATE\s+(\S+)",
            r"(?m)^\s*(?:@|\d+)\s+(\S+)((?:\s+-\S+)*)\s+(\S+?)\s*(\(.*\))?(?:\s+(\S+))?\s*$",
            r"-arch=(\S+)",
            r"^[A-Za-z_?@$][\w?@$]*$",
            r"\s*DLL Name: (\S+)",
            r"\s+\d+\s+(\S+)$",
            r"\s+\d+\s+0x[0-9a-fA-F]+\s+(\S+)$",
            r"(?m)^\s*(?:#|//).*?$",
        ]
        .into_iter()
        .map(|p| (p, crate::regexes::cached(p).unwrap()))
        .collect()
    });
    R.get().unwrap().get(p).unwrap()
}

fn source_map<'a>(c: &'a Corpus) -> BTreeMap<PathBuf, &'a SourceFile> {
    INPUTS
        .iter()
        .flat_map(|s| c.sources(s.name))
        .map(|f| (f.path.clone(), f))
        .collect()
}
fn content<'a>(files: &'a BTreeMap<PathBuf, &'a SourceFile>, path: &str) -> Option<&'a str> {
    files.get(Path::new(path)).map(|f| f.text.as_str())
}
fn crate_path(ws: &Path, name: &str) -> PathBuf {
    ws.join(name)
}

fn dependencies(manifest: &str) -> BTreeSet<String> {
    let mut section = false;
    let mut out = BTreeSet::new();
    for line in manifest.lines() {
        let s = line.trim();
        if s.starts_with('[') {
            section = s.starts_with("[dependencies")
                || (s.starts_with("[target.") && s.contains("dependencies"));
            continue;
        }
        if !section || s.is_empty() || s.starts_with('#') {
            continue;
        }
        if let Some(m) = re(r"^\s*([A-Za-z0-9_-]+)\s*=(.*)$").captures(s) {
            if re(r"\bpath\s*=").is_match(&m[2]) {
                out.insert(m[1].to_owned());
            }
        }
    }
    out
}
fn dep_closure(start: &str, manifests: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let mut seen = vec![start.to_owned()];
    let mut i = 0;
    while i < seen.len() {
        let path = PathBuf::from("sdk/lib/rust")
            .join(&seen[i])
            .join("Cargo.toml");
        if let Some(m) = manifests.get(&path) {
            for d in dependencies(&m.text) {
                if !seen.contains(&d) {
                    seen.push(d);
                }
            }
        }
        i += 1;
    }
    seen
}
fn check_structure(files: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let mut out = Vec::new();
    let ws = Path::new("sdk/lib/rust");
    let start = ws.join(ROOT_CRATE);
    if !files.contains_key(&start.join("Cargo.toml")) {
        return vec![format!("sdk/lib/rust/{ROOT_CRATE}: crate is MISSING -- ucrtbase's Rust archive has no manifest. fix: restore the crate, or drop the cohab from dll/win32/ucrtbase/CMakeLists.txt")];
    }
    let manifests = files
        .iter()
        .filter(|(p, _)| p.file_name().is_some_and(|n| n == "Cargo.toml"))
        .map(|(p, f)| (p.clone(), *f))
        .collect::<BTreeMap<_, _>>();
    let mut parent = BTreeMap::<String, Option<String>>::from([(ROOT_CRATE.into(), None)]);
    let mut queue = VecDeque::from([ROOT_CRATE.to_owned()]);
    while let Some(cur) = queue.pop_front() {
        let path = Path::new("sdk/lib/rust").join(&cur).join("Cargo.toml");
        for dep in manifests
            .get(&path)
            .map(|m| dependencies(&m.text))
            .unwrap_or_default()
        {
            if !parent.contains_key(&dep) {
                parent.insert(dep.clone(), Some(cur.clone()));
                queue.push_back(dep);
            }
        }
    }
    if parent.contains_key(FORBIDDEN) {
        let mut chain = Vec::new();
        let mut node = FORBIDDEN.to_owned();
        loop {
            chain.push(node.clone());
            let Some(Some(prev)) = parent.get(&node) else {
                break;
            };
            node = prev.clone();
        }
        chain.reverse();
        out.push(format!("sdk/lib/rust/{ROOT_CRATE}/Cargo.toml: ucrtbase's Rust archive can reach {FORBIDDEN} via {} -- that pulls msvcrt's whole CRT floor into ucrtbase.dll, silently replacing genuine UCRT bodies under --allow-multiple-definition. fix: keep the shared surface in crt-shared-rust; msvcrt-crt-rust must depend on IT, never the reverse", chain.join(" -> ")));
    }
    out
}
fn check_extern(files: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let ws = Path::new("sdk/lib/rust");
    let manifest_path = ws.join(ROOT_CRATE).join("Cargo.toml");
    let lib_path = ws.join(ROOT_CRATE).join("src/lib.rs");
    let Some(lib) = content(files, lib_path.to_str().unwrap()) else {
        return vec![format!("sdk/lib/rust/{ROOT_CRATE}/src/lib.rs: MISSING")];
    };
    let Some(manifest) = content(files, manifest_path.to_str().unwrap()) else {
        return Vec::new();
    };
    let declared = re(r"(?m)^\s*extern\s+crate\s+([A-Za-z0-9_]+)\s*;")
        .captures_iter(lib)
        .map(|m| m[1].to_owned())
        .collect::<BTreeSet<_>>();
    dependencies(manifest).into_iter().filter(|d| d != "panic-common" && !declared.contains(&d.replace('-',"_"))).map(|dep|format!("sdk/lib/rust/{ROOT_CRATE}/src/lib.rs: depends on `{dep}` but never names it, so NONE of its objects reach libcrt_shared_cargo.a and whatever cohab that dependency was added for is silently not happening. fix: add `extern crate {};`",dep.replace('-',"_"))).collect()
}
fn check_rebuild(files: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let mut out = Vec::new();
    for (cmake, var, root) in REBUILD {
        let Some(text) = content(files, cmake) else {
            continue;
        };
        // A cargo cell: add_cargo_module walks BODY_CRATE's closure itself (gcc.cmake).
        if let Some(m) = re(r"add_cargo_module\([^)]*\bBODY_CRATE\s+(\S+)").captures(text) {
            if &m[1] != *root {
                out.push(format!("{cmake}: the cell's BODY_CRATE is `{}`, but this DLL's body is `{root}`. fix: BODY_CRATE {root}",&m[1]));
            }
        } else if let Some(m) = re(r"rust_crate_sources\(\s*([A-Za-z0-9_]+)\s+\S+\s+(\S+)\s*\)")
            .captures_iter(text)
            .find(|m| &m[1] == *var)
        {
            if &m[2] != *root {
                out.push(format!("{cmake}: {var} walks `{}`, but cargo builds `{root}`. fix: rust_crate_sources({var} <ws> {root})",&m[2]));
            }
        } else {
            out.push(format!("{cmake}: {var} is not derived by `rust_crate_sources({var} <ws> {root})` -- a hand-kept list drifts and ships a STALE archive. fix: derive it"));
        }
        if re(r"set\(\s*\w+_RUST_CRATES\b").is_match(text) {
            out.push(format!(
                "{cmake}: a hand-kept `*_RUST_CRATES` list is back. fix: remove it"
            ));
        }
    }
    out
}

impl Rule for VerifyUcrtbaseCohab {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "verify_ucrtbase_cohab"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let files = source_map(c);
        let mut out = check_structure(&files);
        out.extend(check_extern(&files));
        out.extend(check_rebuild(&files));
        // Build-dependent checks retain the original silent stdout skip when their
        // build tree or artifacts are absent; they never fabricate an archive verdict.
        out.extend(check_archive(c, &files)?);
        out.extend(check_force_includes(&files));
        out.extend(check_win32_abi(&files));
        out.extend(check_burndown(c, &files)?);
        out.extend(check_export_imports(c, &files)?);
        Ok(out)
    }
}

fn check_force_includes(files: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let init = Path::new("sdk/lib/ucrt/initializers");
    let hooks = files
        .iter()
        .filter(|(p, _)| p.starts_with(init) && p.extension().is_some_and(|e| e == "cpp"))
        .flat_map(|(_, f)| {
            re(r#"_CRTALLOC\("\.CRT\$X[^\"]*"\)\s*\w+\s+const\s+(\w+)\s*="#)
                .captures_iter(&f.text)
                .map(|m| m[1].to_owned())
                .collect::<Vec<_>>()
        })
        .collect::<BTreeSet<_>>();
    if hooks.is_empty() {
        return Vec::new();
    }
    let blob = files
        .iter()
        .filter(|(p, _)| {
            (p.starts_with("sdk/lib/ucrt") || p.starts_with("sdk/lib/rust/ucrt-rust/src"))
                && !p.starts_with(init)
        })
        .map(|(_, f)| f.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    hooks.into_iter().filter(|sym|sym!="__acrt_tran_fma3_initializer"&&!re(r"(_CRT_LINKER_FORCE_INCLUDE|force_include!)\(\s*([\w]+)\s*\)").captures_iter(&blob).any(|m|m[2]==*sym))
        .map(|sym|format!("ucrt initializer `{sym}` is force-included by nothing: its archive member will not be linked and the hook will never run. A takeover deleted the C file that carried `_CRT_LINKER_FORCE_INCLUDE({sym})`. fix: add `crate::force_include!({sym});` to the Rust module that replaced it")).collect()
}
fn check_win32_abi(files: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let mut winapi = BTreeSet::new();
    for (p, f) in files.iter().filter(|(p, _)| {
        p.starts_with("sdk/lib/ucrt/inc") && p.extension().is_some_and(|e| e == "h")
    }) {
        let _ = p;
        winapi.extend(
            re(r"\b(?:WINAPI|APIENTRY|NTAPI|__stdcall)\s+(\w+)\s*\(")
                .captures_iter(&f.text)
                .map(|m| m[1].to_owned()),
        );
    }
    let mut out = Vec::new();
    for (p, f) in files.iter().filter(|(p, _)| {
        p.starts_with("sdk/lib/rust/ucrt-rust/src") && p.extension().is_some_and(|e| e == "rs")
    }) {
        for block in re(r#"(?s)extern\s+"C"\s*\{(.*?)\n\s*\}"#).captures_iter(&f.text) {
            let mut names = re(r"\bfn\s+([A-Z][A-Za-z0-9]*)\s*\(")
                .captures_iter(&block[1])
                .map(|m| m[1].to_owned())
                .collect::<BTreeSet<_>>();
            names.extend(
                re(r"\bfn\s+(\w+)\s*\(")
                    .captures_iter(&block[1])
                    .map(|m| m[1].to_owned())
                    .filter(|n| winapi.contains(n)),
            );
            for name in names {
                out.push(format!("{}: `{name}` is declared in an `extern \"C\"` block; a Win32 API is stdcall on i386. fix: move it to `extern \"system\"`",p.display()));
            }
        }
    }
    out
}

/// ucrtbase.dll is a cargo cell (sdk/lib/rust/ucrtbase-cargo): the depfile beside the PE
/// names every input its link read, under the canonical /tmp/vibeos path. Returns the body
/// archive it linked and the cell's OUT_DIR (whose objs/ holds the spec2def stubs it
/// compiled). Never a fixed path in the build dir: a tree that linked ucrtbase through cmake
/// left a libcrt_shared_cargo.a there that nothing rebuilds.
fn archive_crates(files: &BTreeMap<PathBuf, &SourceFile>) -> Vec<String> {
    let manifests = files
        .iter()
        .filter(|(p, _)| {
            p.starts_with("sdk/lib/rust") && p.file_name().is_some_and(|n| n == "Cargo.toml")
        })
        .map(|(p, f)| (p.clone(), *f))
        .collect();
    dep_closure(ROOT_CRATE, &manifests)
}
/// The files of the archive's crates that the DLL's link read, by the depfile beside it. The
/// crates' whole directories are too wide: crt-shared-cargo takes cnt-rust with `cabi-math` only,
/// so an edit to cnt-rust's cabi/generated.rs (`cabi`) leaves the archive as it is, and cargo
/// rightly keeps its date. A file that joins the build later needs an edit to one listed here.
/// Empty when the depfile is missing or names none of them.
fn linked_inputs(build: &Path, crates: &[String]) -> Vec<String> {
    let dep = std::fs::read_to_string(build.join("dll/win32/ucrtbase/ucrtbase.dll.d"))
        .unwrap_or_default();
    dep.split_whitespace()
        .filter_map(|t| t.trim_end_matches(':').strip_prefix("/tmp/vibeos/"))
        .filter(|t| {
            t.strip_prefix("sdk/lib/rust/")
                .and_then(|r| r.split_once('/'))
                .is_some_and(|(c, _)| crates.iter().any(|x| x == c))
        })
        .map(str::to_owned)
        .collect()
}
fn source_changed_at(
    root: &Path,
    build: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
) -> Option<(f64, String)> {
    let crates = archive_crates(files);
    let mut paths = linked_inputs(build, &crates);
    if paths.is_empty() {
        paths = crates.iter().map(|c| format!("sdk/lib/rust/{c}")).collect();
    }
    crate::freshness::content_changed_at(root, &paths)
}
/// Was `build`'s archive provably built from THIS tree's content? Judged by the build
/// stamp vibeos-cli writes (`head_sha`, the commit the build ran on), never by timestamps.
/// A time comparison can only say a build ran AFTER a change, not that its tree CONTAINED
/// it: vibeos-batch's build-arm64 ran at 08:15 from a branch without 65560ea1053 (05:48,
/// which declared `scalbf`), passed the time check, and was then judged — reporting a
/// takeover export "missing" that this tree's sources define. Returns why not, or None.
fn built_elsewhere(
    root: &Path,
    build: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
) -> Option<String> {
    let stamp = std::fs::read_to_string(build.join(".vibeos-build-stamp.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let Some(head) = stamp
        .as_ref()
        .and_then(|s| s["head_sha"].as_str())
        .filter(|h| !h.is_empty())
        .map(str::to_owned)
    else {
        return Some(
            "has no build stamp naming the commit it was built from (a headers-only or raw \
             ninja build since?), so which tree built it is unknown"
                .into(),
        );
    };
    let short = &head[..head.len().min(12)];
    let known = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "-e", &format!("{head}^{{commit}}")])
        .status()
        .is_ok_and(|s| s.success());
    if !known {
        return Some(format!(
            "was built from commit {short}, which this tree does not contain"
        ));
    }
    let mut paths: Vec<String> = archive_crates(files)
        .iter()
        .map(|c| format!("sdk/lib/rust/{c}"))
        .collect();
    paths.push("tools/ucrt-takeover.yaml".into());
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["diff", "--name-only", &head, "--"])
        .args(&paths)
        .output()
        .ok()?;
    if !out.status.success() {
        return Some(format!("git diff against its build commit {short} failed"));
    }
    let changed: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    if changed.is_empty() {
        return None;
    }
    Some(format!(
        "was built from commit {short}, and {} of its inputs differ in this tree ({}{})",
        changed.len(),
        changed[0],
        if changed.len() > 1 { ", ..." } else { "" }
    ))
}
/// Why `archive` cannot be judged against this tree, or None: by the contents its cell recorded,
/// and only for an archive without a record by the build stamp and dates. A rebuild that gives
/// the same bytes keeps an archive's old date, and no build can then make it newer.
fn unjudgeable(
    root: &Path,
    build: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
    archive: &Path,
) -> Result<Option<String>, String> {
    use crate::binary::cohab::{provenance, Provenance};
    let crates: Vec<String> = archive_crates(files)
        .iter()
        .map(|c| format!("sdk/lib/rust/{c}/"))
        .collect();
    Ok(match provenance(root, archive, "ucrtbase", &crates)? {
        Provenance::Current => None,
        Provenance::Differs(rel) => Some(format!("was built from other contents of {rel}")),
        Provenance::Unknown => built_elsewhere(root, build, files).or_else(|| {
            stale_against(root, build, files, archive)
                .map(|what| format!("is older than {what}, so it was built from a different tree"))
        }),
    })
}
fn stale_against(
    root: &Path,
    build: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
    archive: &Path,
) -> Option<String> {
    let archive_mtime = std::fs::metadata(archive)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    if let Some((when, what)) = source_changed_at(root, build, files) {
        return (when > archive_mtime).then_some(what);
    }
    for member in archive_crates(files) {
        let prefix = PathBuf::from("sdk/lib/rust").join(&member);
        let manifest = prefix.join("Cargo.toml");
        let build_script = prefix.join("build.rs");
        for (p, _) in files.iter().filter(|(p, _)| {
            p.starts_with(&prefix)
                && (p.starts_with(prefix.join("src"))
                    || p.as_path() == manifest.as_path()
                    || p.as_path() == build_script.as_path())
        }) {
            if let Ok(meta) = std::fs::metadata(root.join(p)) {
                if let Ok(t) = meta.modified().and_then(|x| {
                    x.duration_since(std::time::UNIX_EPOCH)
                        .map_err(std::io::Error::other)
                }) {
                    if t.as_secs_f64() > archive_mtime {
                        return Some(p.display().to_string());
                    }
                }
            }
        }
    }
    None
}
fn graph_objects(build: &Path) -> Option<BTreeSet<PathBuf>> {
    let text = std::fs::read_to_string(build.join("build.ninja")).ok()?;
    let mut out = BTreeSet::new();
    for line in text.lines() {
        if let Some(s) = line.strip_prefix("build ") {
            let target = s.split(':').next()?.split(" | ").next()?.trim();
            if target.ends_with(".obj") || target.ends_with(".o") {
                out.insert(build.join(target.replace("$ ", " ")));
            }
        }
    }
    Some(out)
}
fn takeovers(
    root: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
    arch: Option<&str>,
) -> Result<BTreeMap<String, String>, String> {
    let Some(text) = content(files, "tools/ucrt-takeover.yaml") else {
        return Ok(BTreeMap::new());
    };
    let doc = crate::yaml::parse(text)?;
    let mut out = BTreeMap::new();
    if let Some(fams) = doc.get("families").and_then(Value::as_object) {
        for (fam, body) in fams {
            if let Some(a) = arch {
                if let Some(arches) = body.get("arches").and_then(Value::as_array) {
                    if !arches.iter().any(|x| x.as_str() == Some(a)) {
                        continue;
                    }
                }
            }
            if let Some(exports) = body.get("exports").and_then(Value::as_array) {
                for sym in exports.iter().filter_map(Value::as_str) {
                    out.insert(sym.to_owned(), fam.clone());
                }
            }
        }
    }
    let _ = root;
    Ok(out)
}
fn check_archive(
    c: &Corpus,
    files: &BTreeMap<PathBuf, &SourceFile>,
) -> Result<Vec<String>, String> {
    let mut findings = Vec::new();
    let root = &c.root;
    for (arch, _) in ARCHES {
        let build = root.join(format!("build-{arch}"));
        if !build.is_dir() {
            continue;
        }
        // Refuse loudly instead of skipping (a silent skip is a green nobody earned: i386 and
        // amd64 went unjudged whenever ucrtbase came from the cell cache) or judging another
        // tree's archive (a false finding that sends someone hunting a phantom).
        let refuse = |why: String| {
            format!("build-{arch}: cannot judge: libcrt_shared_cargo.a {why}. fix: ./vibeos-cli build --arch {arch}")
        };
        let Some(archive) = archive_path(root, &build) else {
            if build.join("dll/win32/ucrtbase/ucrtbase.dll").is_file() {
                findings.push(refuse("is not here, though ucrtbase.dll is built".into()));
            }
            continue;
        };
        if let Some(why) = unjudgeable(root, &build, files, &archive)? {
            findings.push(refuse(why));
            continue;
        }
        let live = graph_objects(&build);
        let mut objects = Vec::new();
        let mut missing = Vec::new();
        for (target, rel) in OURS {
            let d = build.join(rel);
            let found = if *target == "ucrtbase-own" {
                cell_own_objects(root, &build)
            } else {
                objects_under(&d)
                    .into_iter()
                    .filter(|p| live.as_ref().is_none_or(|set| set.contains(p)))
                    .collect::<Vec<_>>()
            };
            if found.is_empty() {
                missing.push(format!("{target} ({})", d.display()));
            } else {
                objects.extend(found);
            }
        }
        if !missing.is_empty() {
            // Reconfiguration can replace the live object set before Ninja has built it.
            // The missing side of a comparison must never enter the findings baseline.
            findings.push(format!(
                "{}{arch} missing objects of {}. Run ./vibeos-cli build --arch {arch}",
                crate::verdict::NOT_READY,
                missing.join(", ")
            ));
            continue;
        }
        let Some(rust) = nm_defined(root, &[archive.clone()]) else {
            findings.push(format!("build-{arch}: no usable nm for {} -- the subset assertion could not run. fix: install llvm-nm (this check must not silently pass)",archive.file_name().unwrap().to_string_lossy()));
            continue;
        };
        let Some(csyms) = nm_defined(root, &objects) else {
            findings.push(format!(
                "build-{arch}: nm could not read the complete C object surface"
            ));
            continue;
        };
        let spec_path = PathBuf::from("dll/win32/ucrtbase/ucrtbase.spec");
        let Some(spec) = content(files, spec_path.to_str().unwrap()) else {
            findings.push(format!("dll/win32/ucrtbase/ucrtbase.spec: MISSING -- cannot tell which symbols ucrtbase exports, so the shadowing assertion for build-{arch} could not run"));
            continue;
        };
        let exported = parse_spec_exports(spec, arch)?;
        let strip = |s: &str| {
            if *arch == "i386" {
                s.strip_prefix('_').unwrap_or(s).to_owned()
            } else {
                s.to_owned()
            }
        };
        let c_norm = csyms
            .iter()
            .map(|s| strip(s).to_owned())
            .collect::<BTreeSet<_>>();
        let declared = takeovers(root, files, Some(arch))?;
        let declared_norm = declared
            .keys()
            .map(|x| x.trim_start_matches('_').to_owned())
            .collect::<BTreeSet<_>>();
        let rust_norm = rust
            .iter()
            .map(|s| strip(s).trim_start_matches('_').to_owned())
            .collect::<BTreeSet<_>>();
        let gone = declared_norm
            .difference(&rust_norm)
            .cloned()
            .collect::<Vec<_>>();
        if !gone.is_empty() {
            findings.push(format!("build-{arch}: tools/ucrt-takeover.yaml declares {} export(s) that libcrt_shared_cargo.a does not define: {}. Either the body was removed and the declaration is stale, or the family's cargo feature is not enabled in crt-shared-cargo -- in which case the takeover silently did not happen and the Microsoft body is still live",gone.len(),gone.iter().take(12).cloned().collect::<Vec<_>>().join(", ")));
        }
        let extra = rust
            .iter()
            .filter(|s| {
                let norm = strip(s);
                let internal = s.starts_with(".refptr.")
                    || s.starts_with("_ZN")
                    || s.starts_with("__rust")
                    || s.starts_with("anon.")
                    || s.starts_with(".L")
                    || s.starts_with(".weak.")
                    || s.contains("_ZN")
                    || !norm
                        .chars()
                        .next()
                        .is_some_and(|x| x.is_ascii_alphabetic() || "_?@$".contains(x))
                    || !norm
                        .chars()
                        .all(|x| x.is_ascii_alphanumeric() || "_?@$".contains(x));
                !c_norm.contains(&norm)
                    && exported.contains(&norm)
                    && !internal
                    && !declared_norm.contains(norm.trim_start_matches('_'))
            })
            .cloned()
            .collect::<Vec<_>>();
        if !extra.is_empty() {
            let shown = format!(
                "{}{}",
                extra
                    .iter()
                    .take(12)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", "),
                if extra.len() > 12 {
                    format!(", +{} more", extra.len() - 12)
                } else {
                    String::new()
                }
            );
            findings.push(format!("build-{arch}: libcrt_shared_cargo.a defines {} symbol(s) that ucrtbase EXPORTS but none of our own static libs on its link line ({}) defines, so each one silently replaces the genuine Microsoft UCRT body callers expect (--allow-multiple-definition raises nothing): {shown}. fix: move the body back to msvcrt-crt-rust; or, if this is a DELIBERATE takeover of the Microsoft body, implement it in ucrt-rust and declare it in tools/ucrt-takeover.yaml with the oracle that grades it; or -- if ucrtbase really does owe it to us -- add the C to SHARED_SOURCE so both sides agree on the surface",extra.len(),OURS.iter().take(8).map(|x|x.0).collect::<Vec<_>>().join(", ")));
        }
    }
    Ok(findings)
}
fn pe_exports_imports(
    objdump: &Path,
    dll: &Path,
) -> Option<(BTreeSet<String>, BTreeMap<String, String>)> {
    let output = Command::new(objdump).arg("-p").arg(dll).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let mut ex = BTreeSet::new();
    let mut imports = BTreeMap::new();
    let mut section = "";
    let mut dll_name = String::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(m) = re(r"\s*DLL Name: (\S+)").captures(line) {
            section = "imp";
            dll_name = m[1].to_owned();
            continue;
        }
        if line.starts_with("Export Table") {
            section = "exp";
            continue;
        }
        if section == "imp" && !dll_name.is_empty() {
            if let Some(m) = re(r"\s+\d+\s+(\S+)$").captures(line) {
                imports
                    .entry(m[1].to_owned())
                    .or_insert_with(|| dll_name.clone());
            }
        } else if section == "exp" {
            if let Some(m) = re(r"\s+\d+\s+0x[0-9a-fA-F]+\s+(\S+)$").captures(line) {
                ex.insert(m[1].to_owned());
            }
        }
    }
    Some((ex, imports))
}
fn check_export_imports(
    c: &Corpus,
    files: &BTreeMap<PathBuf, &SourceFile>,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let bundled = c.root.join(".build-tools/llvm-mingw/bin/llvm-objdump");
    for arch in ["i386", "amd64", "arm64"] {
        let dll = c
            .root
            .join(format!("build-{arch}/dll/win32/ucrtbase/ucrtbase.dll"));
        if !dll.is_file() {
            continue;
        }
        if burndown_stale(&c.root, files, arch).is_some() {
            continue;
        }
        let Some((exports, imports)) = pe_exports_imports(&bundled, &dll)
            .or_else(|| pe_exports_imports(Path::new("llvm-objdump"), &dll))
        else {
            out.push(format!(
                "ucrtbase {arch}: no usable llvm-objdump; cannot read {}",
                dll.display()
            ));
            continue;
        };
        out.extend(export_import_findings(arch, &exports, &imports));
    }
    Ok(out)
}

/// Exports that the DLL answers by importing them. The deliberate forwards to ntdll are
/// allowed, but ONLY from ntdll.
fn export_import_findings(
    arch: &str,
    exports: &BTreeSet<String>,
    imports: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut out = Vec::new();
    for name in exports {
        if let Some(import) = imports.get(name) {
            let allowed = [
                "memchr", "memcmp", "memcpy", "memmove", "memset", "strchr", "strrchr", "strstr",
                "wcschr", "wcsrchr", "wcsstr",
            ]
            .contains(&name.as_str())
                && import.to_lowercase() == "ntdll.dll";
            if !allowed {
                out.push(format!("ucrtbase {arch}: `{name}` is exported but answered by an import from {import} -- no object on the link line defines it, so the import library did. A takeover deleted its body without porting it. fix: port it into ucrt-rust (or, if the forward is deliberate, add it to EXPORT_IMPORT_ALLOWED with the reason)"));
            }
        }
    }
    out
}

fn burndown_stale(
    root: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
    arch: &str,
) -> Option<String> {
    let build = root.join(format!("build-{arch}"));
    let Some(archive) = archive_path(root, &build) else {
        return Some("no libcrt_shared_cargo.a in the build".into());
    };
    if let Some(why) = unjudgeable(root, &build, files, &archive).unwrap_or_else(Some) {
        return Some(format!("libcrt_shared_cargo.a {why}"));
    }
    let Some(mut defs) = nm_defined(root, &[archive]) else {
        return Some("nm cannot read the archive".into());
    };
    if arch == "i386" {
        defs = defs
            .into_iter()
            .map(|x| x.strip_prefix('_').unwrap_or(&x).to_owned())
            .collect();
    }
    let declared = takeovers(root, files, Some(arch)).ok()?;
    let missing = declared
        .keys()
        .filter(|s| !defs.contains(*s))
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Some(format!(
            "the archive lacks {} export(s) this tree declares taken over (e.g. {}) -- it was built from a different tree",
            missing.len(),
            missing.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    None
}

/// MICROSOFT-bucket size from the shared model (tools/codegen ucrt-burndown), so the
/// ratchet and the report count the same thing.
fn burndown_count(
    root: &Path,
    files: &BTreeMap<PathBuf, &SourceFile>,
    arch: &str,
) -> Option<usize> {
    let spec = content(files, "dll/win32/ucrtbase/ucrtbase.spec")?;
    vibeos_codegen::ucrt_burndown::classify(root, arch, spec)
        .ok()
        .map(|b| b.microsoft.len())
}

fn check_burndown(
    c: &Corpus,
    files: &BTreeMap<PathBuf, &SourceFile>,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let Some(yaml) = content(files, "tools/ucrt-takeover.yaml") else {
        return Ok(out);
    };
    let doc = crate::yaml::parse(yaml)?;
    let Some(ceilings) = doc.get("burndown").and_then(Value::as_object) else {
        return Ok(out);
    };
    for (arch, value) in ceilings {
        let Some(ceiling) = value.as_u64().map(|x| x as usize) else {
            continue;
        };
        let build = c.root.join(format!("build-{arch}"));
        if !build.is_dir() || burndown_stale(&c.root, files, arch).is_some() {
            continue;
        }
        let Some(have) = burndown_count(&c.root, files, arch) else {
            continue;
        };
        out.extend(burndown_finding(arch, have, ceiling));
    }
    Ok(out)
}

/// The ratchet: more vendored-C answers than the recorded ceiling fails; fewer is fine
/// (the ceiling is re-recorded by hand, and only ever DOWN).
fn burndown_finding(arch: &str, have: usize, ceiling: usize) -> Option<String> {
    (have > ceiling).then(|| format!(
        "ucrt burn-down REGRESSED on {arch}: {have} exports are answered by vendored Microsoft C, up from the recorded {ceiling}. Something re-enabled a sdk/lib/ucrt body or dropped one of ours. Investigate before re-recording: the ceiling in tools/ucrt-takeover.yaml only ever goes DOWN. (tools/codegen ucrt-burndown --arch {arch})"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_export_answered_by_an_import_is_caught_and_only_ntdll_forwards_are_allowed() {
        let exports: BTreeSet<String> = ["memcpy", "strstr", "_wcsdup", "ceilf"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let imports: BTreeMap<String, String> = [
            ("memcpy", "NTDLL.dll"),   // allow-listed, from ntdll: fine
            ("strstr", "msvcrt.dll"),  // allow-listed NAME from the wrong DLL: caught
            ("_wcsdup", "msvcrt.dll"), // not allow-listed: caught
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        let found = export_import_findings("amd64", &exports, &imports);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found
            .iter()
            .any(|f| f.contains("`strstr`") && f.contains("msvcrt.dll")));
        assert!(found.iter().any(|f| f.contains("`_wcsdup`")));
        // ceilf is defined (not imported): nothing to say.
        assert!(!found.iter().any(|f| f.contains("ceilf")));
    }

    #[test]
    fn the_burndown_ratchet_fails_a_regression_and_accepts_an_improvement() {
        assert!(burndown_finding("i386", 101, 100)
            .unwrap()
            .contains("REGRESSED on i386: 101"));
        assert_eq!(burndown_finding("i386", 100, 100), None);
        assert_eq!(burndown_finding("i386", 42, 100), None);
    }

    #[test]
    fn a_missing_build_is_neither_a_pass_verdict_nor_a_finding() {
        // No build-<arch> at all: the build-dependent checks say nothing (the source checks
        // still run); they never invent an archive verdict.
        let t = std::env::temp_dir().join(format!("ucrt-cohab-nobuild-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        let c = Corpus::new(t.clone(), vec![]);
        let fs = files(&[(
            "tools/ucrt-takeover.yaml",
            "burndown:\n  i386: 1\n  amd64: 1\n  arm64: 1\n",
        )]);
        assert_eq!(check_archive(&c, &fs).unwrap(), Vec::<String>::new());
        assert_eq!(check_burndown(&c, &fs).unwrap(), Vec::<String>::new());
        assert_eq!(check_export_imports(&c, &fs).unwrap(), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_restored_archive_is_judged_by_its_recorded_contents_whatever_the_dates() {
        use sha2::{Digest, Sha256};
        let t = std::env::temp_dir().join(format!("ucrt-cohab-restored-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let write = |rel: &str, text: &str| {
            let p = t.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            p
        };
        let src = "sdk/lib/rust/crt-shared-cargo/src/lib.rs";
        let fs = files(&[(
            "sdk/lib/rust/crt-shared-cargo/Cargo.toml",
            "[package]\nname = \"crt-shared-cargo\"\n",
        )]);
        let c = Corpus::new(t.clone(), vec![]);
        // A hit's DLL: its depfile names no archive, and nothing was restored.
        write("build-amd64/dll/win32/ucrtbase/ucrtbase.dll", "MZ");
        write(
            "build-amd64/dll/win32/ucrtbase/ucrtbase.dll.d",
            "ucrtbase.dll: /tmp/vibeos/x.c\n",
        );
        let found = check_archive(&c, &fs).unwrap();
        assert!(
            matches!(&found[..], [f] if f.contains("cannot judge") && f.contains("is not here")),
            "{found:?}"
        );
        let release = "sdk/lib/rust/target/cell-link-v1-amd64-4/t/release";
        let archive = write(
            &format!("{release}/ucrtbase-cargo.cell-objs/body/libcrt_shared_cargo.a"),
            "archive",
        );
        let stubs = write(
            &format!("{release}/ucrtbase-cargo.cell-objs/body/module_stubs.o"),
            "o",
        );
        let build = t.join("build-amd64");
        assert_eq!(
            archive_path(&t, &build),
            None,
            "no marker: not a hit's copy"
        );
        write(&format!("{release}/ucrtbase.exe.cell-cache"), "");
        assert_eq!(archive_path(&t, &build), Some(archive.clone()));
        assert_eq!(cell_own_objects(&t, &build), vec![stubs]);
        assert_eq!(
            archive_path(&t, &t.join("build-i386")),
            None,
            "another arch's hit"
        );
        // The source is dated after the archive, with the contents it was built from.
        write(src, "// v1");
        let sha = |x: &str| format!("{:x}", Sha256::digest(x.as_bytes()));
        let record = format!(
            "vibeos-body-sources-v1\narchive\t{}\n{}\t{src}\n",
            sha("archive"),
            sha("// v1")
        );
        write(&format!("{release}/ucrtbase.exe.body-sources"), &record);
        std::fs::File::options()
            .write(true)
            .open(&archive)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1))
            .unwrap();
        assert_eq!(unjudgeable(&t, &build, &fs, &archive).unwrap(), None);
        write(src, "// v2");
        let why = unjudgeable(&t, &build, &fs, &archive).unwrap().unwrap();
        assert!(why.contains(src), "{why}");
        // No record of this archive: the stamp and the dates decide, and there is no stamp.
        write(
            &format!("{release}/ucrtbase.exe.body-sources"),
            &record.replace(&sha("archive"), "0"),
        );
        assert!(unjudgeable(&t, &build, &fs, &archive)
            .unwrap()
            .unwrap()
            .contains("no build stamp"));
        std::fs::remove_dir_all(&t).unwrap();
    }

    fn files(items: &[(&str, &str)]) -> BTreeMap<PathBuf, &'static SourceFile> {
        let owned = items
            .iter()
            .map(|(p, s)| {
                (
                    PathBuf::from(p),
                    SourceFile::new(PathBuf::from(p), (*s).into()),
                )
            })
            .collect::<BTreeMap<_, _>>();
        // Keep the helper straightforward while returning the same borrowed-file shape
        // used by the scanner.
        Box::leak(Box::new(owned))
            .iter()
            .map(|(p, f)| (p.clone(), f))
            .collect()
    }

    #[test]
    fn provenance_not_time_decides_which_tree_built_the_archive() {
        let t = std::env::temp_dir().join(format!("ucrt-cohab-prov-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let src = t.join("sdk/lib/rust/crt-shared-cargo/src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("../Cargo.toml"),
            "[package]\nname=\"crt-shared-cargo\"\n",
        )
        .unwrap();
        std::fs::write(src.join("lib.rs"), "// v1\n").unwrap();
        std::fs::create_dir_all(t.join("tools")).unwrap();
        std::fs::write(t.join("tools/ucrt-takeover.yaml"), "a: 1\n").unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .arg("-C")
                .arg(&t)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}");
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        let built = git(&["rev-parse", "HEAD"]);
        let build = t.join("build-arm64");
        std::fs::create_dir_all(&build).unwrap();
        let fs = files(&[(
            "sdk/lib/rust/crt-shared-cargo/Cargo.toml",
            "[package]\nname=\"crt-shared-cargo\"\n",
        )]);
        // No stamp: which tree built it is unknown.
        assert!(built_elsewhere(&t, &build, &fs)
            .unwrap()
            .contains("no build stamp"));
        let stamp = |head: &str| {
            std::fs::write(
                build.join(".vibeos-build-stamp.json"),
                format!("{{\"head_sha\":\"{head}\"}}"),
            )
            .unwrap()
        };
        stamp(&built);
        assert_eq!(
            built_elsewhere(&t, &build, &fs),
            None,
            "built from exactly this content"
        );
        // An unrelated commit after the build does not matter...
        std::fs::write(t.join("other.txt"), "x").unwrap();
        git(&["add", "other.txt"]);
        git(&["commit", "-qm", "unrelated"]);
        assert_eq!(built_elsewhere(&t, &build, &fs), None);
        // ...but a takeover declaration the build never saw does, whatever the clocks say.
        std::fs::write(t.join("tools/ucrt-takeover.yaml"), "a: 1\nscalbf: 2\n").unwrap();
        git(&["commit", "-qam", "declare scalbf"]);
        let why = built_elsewhere(&t, &build, &fs).unwrap();
        assert!(why.contains("tools/ucrt-takeover.yaml"), "{why}");
        // A stamp naming a commit this tree lacks (another lane's build).
        stamp("0123456789abcdef0123456789abcdef01234567");
        assert!(built_elsewhere(&t, &build, &fs)
            .unwrap()
            .contains("does not contain"));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_merge_that_brings_an_older_commit_still_makes_the_archive_stale() {
        // Batch 270: the archive was built at 05:23, a merge at 05:48 brought c99math.rs from
        // a commit dated 00:08, and the plain `log -1` time (00:08) passed the archive as fresh.
        let t = std::env::temp_dir().join(format!("ucrt-cohab-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        let root = t.as_path();
        let git = |args: &[&str], date: &str| {
            let ok = Command::new("git")
                .arg("-C")
                .arg(root)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .env("GIT_AUTHOR_DATE", date)
                .env("GIT_COMMITTER_DATE", date)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        };
        let src = root.join("sdk/lib/rust/crt-shared-cargo/src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("../Cargo.toml"),
            "[package]\nname=\"crt-shared-cargo\"\n",
        )
        .unwrap();
        std::fs::write(src.join("lib.rs"), "// v1\n").unwrap();
        git(&["init", "-q", "-b", "main"], "2026-12-05T00:00:00");
        git(&["add", "."], "2026-12-05T00:00:00");
        git(&["commit", "-qm", "base"], "2026-12-05T00:00:00");
        git(&["switch", "-qc", "lane"], "2026-12-05T00:00:00");
        std::fs::write(src.join("lib.rs"), "// v2: _scalbf on arm64\n").unwrap();
        git(&["commit", "-qam", "lane change"], "2026-12-05T00:08:00");
        git(&["switch", "-q", "main"], "2026-12-05T00:08:00");
        let other = root.join("other.txt");
        std::fs::write(&other, "x").unwrap();
        git(&["add", "other.txt"], "2026-12-05T01:00:00");
        git(&["commit", "-qm", "unrelated"], "2026-12-05T01:00:00");
        // The archive is built here (05:23), BEFORE the lane is merged in.
        let archive = root.join("libcrt_shared_cargo.a");
        let f = std::fs::File::create(&archive).unwrap();
        let built = chrono_like("2026-12-05T05:23:00");
        f.set_modified(built).unwrap();
        git(
            &["merge", "-q", "--no-ff", "-m", "merge lane", "lane"],
            "2026-12-05T05:48:00",
        );
        let fs = files(&[
            (
                "sdk/lib/rust/crt-shared-cargo/Cargo.toml",
                "[package]\nname=\"crt-shared-cargo\"\n",
            ),
            (
                "sdk/lib/rust/crt-shared-cargo/src/lib.rs",
                "// v2: _scalbf on arm64\n",
            ),
        ]);
        assert!(
            stale_against(root, &root.join("build-arm64"), &fs, &archive).is_some(),
            "the merge postdates the archive"
        );
        // Built after the merge, the same archive is current.
        let f = std::fs::File::options().write(true).open(&archive).unwrap();
        f.set_modified(chrono_like("2026-12-05T06:00:00")).unwrap();
        assert_eq!(
            stale_against(root, &root.join("build-arm64"), &fs, &archive),
            None
        );
        // A later change to a file the link did not read leaves it current; one it read does not.
        let dir = root.join("build-arm64/dll/win32/ucrtbase");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("ucrtbase.dll.d"),
            "/tmp/vibeos/build-arm64/dll/win32/ucrtbase/ucrtbase.dll: \\\n /tmp/vibeos/sdk/lib/rust/crt-shared-cargo/src/lib.rs\n",
        )
        .unwrap();
        std::fs::write(src.join("unused.rs"), "// feature off\n").unwrap();
        git(&["add", "sdk"], "2026-12-05T07:00:00");
        git(&["commit", "-qm", "unread file"], "2026-12-05T07:00:00");
        assert_eq!(
            stale_against(root, &root.join("build-arm64"), &fs, &archive),
            None
        );
        std::fs::write(src.join("lib.rs"), "// v3\n").unwrap();
        git(&["commit", "-qam", "read file"], "2026-12-05T08:00:00");
        assert!(stale_against(root, &root.join("build-arm64"), &fs, &archive).is_some());
        let _ = std::fs::remove_dir_all(&t);
    }

    /// A local-time ISO stamp as a SystemTime, the way git reads GIT_COMMITTER_DATE.
    fn chrono_like(iso: &str) -> std::time::SystemTime {
        let out = Command::new("date")
            .args(["-d", iso, "+%s"])
            .output()
            .unwrap();
        let secs: u64 = String::from_utf8(out.stdout)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs)
    }

    #[test]
    fn structure_walks_transitive_edges_but_ignores_features_and_registry_deps() {
        let clean = files(&[
            ("sdk/lib/rust/crt-shared-cargo/Cargo.toml", "[dependencies]\nhelper = { path = \"../helper\" }\nlibm = { version = \"0.2\" }\n[features]\nwrong = [\"msvcrt-crt-rust/cpp\"]\n"),
            ("sdk/lib/rust/helper/Cargo.toml", "[dependencies]\ncrt-shared-rust = { path = \"../crt-shared-rust\" }\n"),
            ("sdk/lib/rust/crt-shared-rust/Cargo.toml", "[package]\nname=\"crt-shared-rust\"\n"),
        ]);
        assert!(check_structure(&clean).is_empty());

        let bad = files(&[
            (
                "sdk/lib/rust/crt-shared-cargo/Cargo.toml",
                "[dependencies]\nhelper = { path = \"../helper\" }\n",
            ),
            (
                "sdk/lib/rust/helper/Cargo.toml",
                "[dependencies]\nmsvcrt-crt-rust = { path = \"../msvcrt-crt-rust\" }\n",
            ),
        ]);
        let f = check_structure(&bad);
        assert_eq!(f.len(), 1);
        assert!(f[0].contains("crt-shared-cargo -> helper -> msvcrt-crt-rust"));
    }

    #[test]
    fn missing_crate_and_extern_crate_reachability_are_reported() {
        assert!(check_structure(&files(&[]))[0].contains("MISSING"));
        let f = files(&[
            ("sdk/lib/rust/crt-shared-cargo/Cargo.toml", "[dependencies]\ncnt-rust = { path = \"../cnt-rust\" }\npanic-common = { path = \"../panic-common\" }\n"),
            ("sdk/lib/rust/crt-shared-cargo/src/lib.rs", "extern crate panic_common;\n"),
        ]);
        let got = check_extern(&f);
        assert_eq!(got.len(), 1);
        assert!(got[0].contains("extern crate cnt_rust;"));
    }

    #[test]
    fn rebuild_lists_reject_hand_lists_and_wrong_roots() {
        let f = files(&[
            ("dll/win32/ucrtbase/CMakeLists.txt", "set(UCRT_SHARED_RUST_CRATES a b)\nrust_crate_sources(UCRT_SHARED_RUST_SOURCES sdk/lib/rust msvcrt-crt-cargo)\n"),
            ("dll/win32/msvcrt/CMakeLists.txt", "set(MSVCRT_CRT_RUST_CRATES a b)\n"),
        ]);
        let got = check_rebuild(&f);
        assert_eq!(got.len(), 4);
        assert!(got.iter().any(|x| x.contains("walks `msvcrt-crt-cargo`")));
        assert!(got.iter().any(|x| x.contains("hand-kept")));
    }

    #[test]
    fn hook_retention_and_win32_abi_checks_have_positive_and_negative_controls() {
        let hook = files(&[
            (
                "sdk/lib/ucrt/initializers/hook.cpp",
                "_CRTALLOC(\".CRT$XIC\") _PIFV const hook = f;",
            ),
            ("sdk/lib/rust/ucrt-rust/src/hook.rs", "// nothing"),
        ]);
        assert_eq!(check_force_includes(&hook).len(), 1);
        let pass = files(&[
            (
                "sdk/lib/ucrt/initializers/hook.cpp",
                "_CRTALLOC(\".CRT$XIC\") _PIFV const hook = f;",
            ),
            (
                "sdk/lib/rust/ucrt-rust/src/hook.rs",
                "crate::force_include!(hook);",
            ),
        ]);
        assert!(check_force_includes(&pass).is_empty());

        let abi = files(&[
            ("sdk/lib/ucrt/inc/api.h", "BOOL WINAPI ReadFile(void);"),
            ("sdk/lib/rust/ucrt-rust/src/api.rs", "extern \"C\" { fn ReadFile(); fn malloc();\n}\nextern \"system\" { fn WriteFile(); }"),
        ]);
        let got = check_win32_abi(&abi);
        assert_eq!(got.len(), 1);
        assert!(got[0].contains("ReadFile"));
    }

    #[test]
    fn spec_arch_filters_and_unknown_tags_are_exact() {
        let spec = "@ stdcall -arch=!i386 sqrtf()\n@ stdcall -arch=i386 sqrt()\n";
        assert!(!parse_spec_exports(spec, "i386").unwrap().contains("sqrtf"));
        assert!(parse_spec_exports(spec, "amd64").unwrap().contains("sqrtf"));
        assert!(parse_spec_exports("@ stdcall -arch=madeup bad()\n", "amd64").is_err());
    }

    #[test]
    fn build_ninja_authority_excludes_objects_not_built_by_current_graph() {
        let t = std::env::temp_dir().join(format!("ucrt-cohab-{}", std::process::id()));
        let d = t.join("sdk/lib/vcruntime/CMakeFiles/vcruntime.dir/i386");
        std::fs::create_dir_all(&d).unwrap();
        let live = t.join("sdk/lib/vcruntime/CMakeFiles/vcruntime.dir/purecall.cpp.obj");
        let stale = d.join("_chkesp.s.obj");
        std::fs::write(&live, []).unwrap();
        std::fs::write(&stale, []).unwrap();
        std::fs::write(t.join("build.ninja"), "build sdk/lib/vcruntime/CMakeFiles/vcruntime.dir/purecall.cpp.obj: CXX_COMPILER x.cpp\nbuild sdk/lib/vcruntime/libvcruntime.a: C_STATIC_LIBRARY_LINKER x\n").unwrap();
        let graph = graph_objects(&t).unwrap();
        assert!(graph.contains(&live));
        assert!(!graph.contains(&stale));
        let _ = std::fs::remove_dir_all(t);
    }
}
