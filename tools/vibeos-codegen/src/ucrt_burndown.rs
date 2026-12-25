//! How much of ucrtbase.dll is still Microsoft's, by export and by defining source file
//! (port of tools/ucrt_burndown.py). Also the ONE implementation of the objects-and-nm
//! model the `verify_ucrtbase_cohab` lint rule uses, so its burn-down ratchet and this
//! report cannot count differently.
//!
//! Per arch, each ucrtbase.spec export is:
//!   MICROSOFT  defined by a `sdk/lib/ucrt` object on the link line and by nothing of ours
//!              (the burn-down target);
//!   OURS       defined by our side of the link line (whole-archived ahead of ucrt, so it
//!              answers whatever ucrt also contains);
//!   UNBACKED   defined by no object on the link line: a spec stub or forward.
//! A spec says what is EXPORTED, not whose body answers it, which is why this reads the
//! objects. Needs this tree's build-<arch> and says so rather than guessing.
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

pub const UCRT_OBJ_DIR: &str = "sdk/lib/ucrt/CMakeFiles/ucrt.dir";
pub const SPEC: &str = "dll/win32/ucrtbase/ucrtbase.spec";
/// Our CMake-built objects on ucrtbase's link line (the cell's own objects and its Rust
/// archive are found through the depfile: [cell_own_objects], [archive_path]).
pub const OURS_REFERENCE: &[(&str, &str)] = &[
    (
        "msvcrt_shared",
        "dll/win32/msvcrt/CMakeFiles/msvcrt_shared.dir",
    ),
    ("crtmath", "sdk/lib/crt/CMakeFiles/crtmath.dir"),
    ("vcruntime", "sdk/lib/vcruntime/CMakeFiles/vcruntime.dir"),
    ("vcstartup", "sdk/lib/vcstartup/CMakeFiles/vcstartup.dir"),
    ("chkstk", "sdk/lib/crt/CMakeFiles/chkstk.dir"),
    ("wine", "sdk/lib/libwine/CMakeFiles/wine.dir"),
    ("setjmp", "sdk/lib/vcruntime/CMakeFiles/setjmp.dir"),
    // The whole dir: dummy.c's globals are a Rust object in rust-objects/ (add_rust_object),
    // the i386 asm in CMakeFiles/pseh.dir; amd64/arm64 pseh.dir holds nothing now.
    ("pseh", "sdk/lib/pseh"),
];

fn re(p: &'static str) -> &'static Regex {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static Regex>>> = OnceLock::new();
    let mut m = CACHE.get_or_init(Default::default).lock().unwrap();
    m.entry(p)
        .or_insert_with(|| Box::leak(Box::new(Regex::new(p).unwrap())))
}

const ARCH_TAGS: &[(&str, &[&str])] = &[
    ("i386", &["i386", "win32"]),
    ("amd64", &["x86_64", "win64"]),
    ("arm64", &["arm64", "win64"]),
];

/// The Rust archive ucrtbase.dll's last link read, and the directory its own objects are in.
///
/// A cell-cache hit links nothing, and its depfile leaves out everything under the cell's own
/// target dir. Its copies are then in `<release>/ucrtbase-cargo.cell-objs/body/` (vibeos-test's
/// cell_cache.rs), beside the hit's `ucrtbase.exe.cell-cache` marker; a real build deletes both.
pub fn cell_link(root: &Path, build: &Path) -> Option<(PathBuf, PathBuf)> {
    real_link(root, build).or_else(|| restored_link(root, build))
}
fn restored_link(root: &Path, build: &Path) -> Option<(PathBuf, PathBuf)> {
    let arch = build.file_name()?.to_str()?.strip_prefix("build-")?;
    let shard = format!("cell-link-v1-{arch}-");
    let list = |d: &Path| {
        std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect::<Vec<_>>()
    };
    // Of several shards' markers, the newest is the last hit.
    list(&root.join("sdk/lib/rust/target"))
        .iter()
        .filter(|d| {
            d.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&shard))
        })
        .flat_map(|d| list(d))
        .map(|triple| triple.join("release"))
        .filter_map(|release| {
            let body = release.join("ucrtbase-cargo.cell-objs/body");
            let archive = body.join("libcrt_shared_cargo.a");
            let hit = std::fs::metadata(release.join("ucrtbase.exe.cell-cache"))
                .and_then(|m| m.modified())
                .ok()?;
            archive.is_file().then_some((hit, (archive, body)))
        })
        .max_by_key(|(hit, _)| *hit)
        .map(|(_, link)| link)
}
fn real_link(root: &Path, build: &Path) -> Option<(PathBuf, PathBuf)> {
    let dep = std::fs::read_to_string(build.join("dll/win32/ucrtbase/ucrtbase.dll.d")).ok()?;
    let real = |t: &str| match t.strip_prefix("/tmp/vibeos/") {
        Some(rest) => root.join(rest),
        None => PathBuf::from(t),
    };
    let toks: Vec<&str> = dep
        .split_whitespace()
        .map(|t| t.trim_end_matches(':'))
        .collect();
    let archive = toks
        .iter()
        .find(|t| t.ends_with("/libcrt_shared_cargo.a"))?;
    let stubs = toks
        .iter()
        .find(|t| t.ends_with("/out/spec-gen/module_stubs.c"))?;
    let out = Path::new(stubs).parent()?.parent()?.to_str()?;
    let archive = real(archive);
    archive.is_file().then(|| (archive, real(out)))
}
pub fn archive_path(root: &Path, build: &Path) -> Option<PathBuf> {
    cell_link(root, build).map(|(a, _)| a)
}
/// The cell's own objects: what spec2def generated for ucrtbase.spec (`*-module_stubs.o`).
pub fn cell_own_objects(root: &Path, build: &Path) -> Vec<PathBuf> {
    let Some((_, out)) = cell_link(root, build) else {
        return Vec::new();
    };
    let restored = out.join("module_stubs.o");
    if restored.is_file() {
        return vec![restored];
    }
    let mut found: Vec<PathBuf> = objects_under(&out.join("objs"))
        .into_iter()
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with("-module_stubs.o"))
        })
        .collect();
    // reactos-link's native-object path compiles the stubs as `native-<hash>.o` in the OUT_DIR
    // root instead, with a `native-<hash>.d` beside it naming the source it compiled.
    if let Ok(entries) = std::fs::read_dir(&out) {
        for dep in entries.flatten().map(|e| e.path()) {
            let is_native_d = dep
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("native-") && n.ends_with(".d"));
            if !is_native_d {
                continue;
            }
            let names_stubs =
                std::fs::read_to_string(&dep).is_ok_and(|t| t.contains("/spec-gen/module_stubs.c"));
            let obj = dep.with_extension("o");
            if names_stubs && obj.is_file() {
                found.push(obj);
            }
        }
    }
    found.sort();
    found
}

pub fn nm_defined(root: &Path, paths: &[PathBuf]) -> Option<BTreeSet<String>> {
    if paths.is_empty() {
        return Some(BTreeSet::new());
    }
    let mut commands = vec![
        root.join(".build-tools/llvm-mingw/bin/llvm-nm"),
        PathBuf::from("llvm-nm"),
        PathBuf::from("nm"),
    ];
    while let Some(nm) = commands.first().cloned() {
        commands.remove(0);
        let Ok(out) = Command::new(&nm).arg("--defined-only").args(paths).output() else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let mut syms = BTreeSet::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let p = line.split_whitespace().collect::<Vec<_>>();
            if p.len() == 3 && p[1].len() == 1 && "TDBR".contains(p[1]) {
                syms.insert(p[2].to_owned());
            }
        }
        return Some(syms);
    }
    None
}

pub fn objects_under(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_owned()];
    }
    let mut out = Vec::new();
    let Ok(iter) = std::fs::read_dir(path) else {
        return out;
    };
    let mut entries = iter
        .filter_map(Result::ok)
        .map(|x| x.path())
        .collect::<Vec<_>>();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            out.extend(objects_under(&p));
        } else if p.extension().is_some_and(|e| e == "obj" || e == "o") {
            out.push(p);
        }
    }
    out
}
pub fn parse_spec_exports(text: &str, arch: &str) -> Result<BTreeSet<String>, String> {
    let tag_re = re(r"-arch=(\S+)");
    let spec_re = re(r"^\s*(?:@|\d+)\s+(\S+)((?:\s+-\S+)*)\s+(\S+?)\s*(\(.*\))?(?:\s+(\S+))?\s*$");
    let wanted = ARCH_TAGS
        .iter()
        .find(|(a, _)| *a == arch)
        .map(|(_, x)| *x)
        .ok_or_else(|| format!("unknown arch {arch}"))?;
    let known = ["i386", "win32", "x86_64", "win64", "arm64", "arm"];
    let mut out = BTreeSet::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim_end();
        let Some(m) = spec_re.captures(line) else {
            continue;
        };
        let flags = &m[2];
        if let Some(a) = tag_re.captures(flags) {
            let tags = a[1].split(',').collect::<Vec<_>>();
            let yes = tags
                .iter()
                .copied()
                .filter(|t| !t.starts_with('!'))
                .collect::<BTreeSet<_>>();
            let no = tags
                .iter()
                .filter_map(|t| t.strip_prefix('!'))
                .collect::<BTreeSet<_>>();
            for t in yes.union(&no) {
                if !known.contains(t) {
                    return Err(format!(
                        "export_census: ucrtbase.spec: unknown -arch= tag(s) {t}"
                    ));
                }
            }
            if no.iter().any(|t| wanted.contains(t))
                || (!yes.is_empty() && !yes.iter().any(|t| wanted.contains(t)))
            {
                continue;
            }
        }
        out.insert(m[3].to_owned());
    }
    Ok(out)
}

pub fn undecorate(s: &str) -> &str {
    s.trim_start_matches('_').split('@').next().unwrap_or(s)
}

#[derive(Debug, Default)]
pub struct Burndown {
    pub microsoft: BTreeSet<String>,
    pub ours: BTreeSet<String>,
    pub unbacked: BTreeSet<String>,
    /// Exports still owed, per ucrt source file (relative to UCRT_OBJ_DIR, no `.obj`).
    pub owed: BTreeMap<String, BTreeSet<String>>,
}

/// Classify every export of `spec` (ucrtbase.spec's text) for this tree's build-<arch>.
pub fn classify(root: &Path, arch: &str, spec: &str) -> Result<Burndown, String> {
    let build = root.join(format!("build-{arch}"));
    let fix = format!("fix: ./vibeos-cli build --arch {arch}");
    if !build.is_dir() {
        return Err(format!(
            "ucrt_burndown: no build tree at {}\n  {fix}",
            build.display()
        ));
    }
    let ninja = std::fs::read_to_string(build.join("build.ninja"))
        .map_err(|_| format!("ucrt_burndown: no {}/build.ninja\n  {fix}", build.display()))?;
    // The LINK LINE, not a glob of the object dir: a glob finds objects a past build left
    // behind -- Microsoft C counted as live that nothing links.
    let linked = Regex::new(&format!(r"{}/\S+?\.obj", regex::escape(UCRT_OBJ_DIR))).unwrap();
    let ucrt_objs: BTreeSet<PathBuf> = linked
        .find_iter(&ninja)
        .map(|m| build.join(m.as_str()))
        .filter(|p| p.is_file())
        .collect();
    let mut ours_paths = Vec::new();
    for (_, rel) in OURS_REFERENCE {
        ours_paths.extend(objects_under(&build.join(rel)));
    }
    ours_paths.extend(cell_own_objects(root, &build));
    ours_paths.extend(archive_path(root, &build));
    let ours: BTreeSet<String> = nm_defined(root, &ours_paths)
        .ok_or("ucrt_burndown: no usable nm; cannot read the archives")?
        .iter()
        .map(|s| undecorate(s).to_owned())
        .collect();
    let mut ms = BTreeSet::new();
    let mut by_file: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let obj_root = build.join(UCRT_OBJ_DIR);
    for obj in &ucrt_objs {
        let Some(syms) = nm_defined(root, std::slice::from_ref(obj)) else {
            continue;
        };
        let rel = obj.strip_prefix(&obj_root).unwrap_or(obj).to_string_lossy();
        let src = rel.strip_suffix(".obj").unwrap_or(&rel).to_owned();
        for s in syms.iter().map(|x| undecorate(x).to_owned()) {
            ms.insert(s.clone());
            by_file.entry(src.clone()).or_default().insert(s);
        }
    }
    let exported: BTreeSet<String> = parse_spec_exports(spec, arch)?
        .iter()
        .map(|s| undecorate(s).to_owned())
        .collect();
    let microsoft: BTreeSet<String> = exported
        .intersection(&ms)
        .filter(|x| !ours.contains(*x))
        .cloned()
        .collect();
    let owed = by_file
        .into_iter()
        .map(|(f, s)| {
            (
                f,
                s.intersection(&microsoft).cloned().collect::<BTreeSet<_>>(),
            )
        })
        .filter(|(_, s)| !s.is_empty())
        .collect();
    Ok(Burndown {
        unbacked: exported
            .iter()
            .filter(|x| !ms.contains(*x) && !ours.contains(*x))
            .cloned()
            .collect(),
        ours: exported.intersection(&ours).cloned().collect(),
        microsoft,
        owed,
    })
}

/// The report, formatted exactly as tools/ucrt_burndown.py printed it.
pub fn report(b: &Burndown, arch: &str, top: usize, file: Option<&str>) -> String {
    let mut out = String::new();
    if let Some(f) = file {
        let names = b.owed.get(f).cloned().unwrap_or_default();
        out += &format!("{f}: {} export(s) still Microsoft's\n", names.len());
        for n in names {
            out += &format!("    {n}\n");
        }
        return out;
    }
    let total = b.microsoft.len() + b.ours.len() + b.unbacked.len();
    out += &format!("ucrtbase.dll exports ({arch}): {total}\n");
    for (k, n) in [
        ("MICROSOFT", b.microsoft.len()),
        ("OURS", b.ours.len()),
        ("UNBACKED", b.unbacked.len()),
    ] {
        out += &format!(
            "  {k:<10} {n:>5}   {:5.1}%\n",
            100.0 * n as f64 / total as f64
        );
    }
    out += "\n";
    let owe: usize = b.owed.values().map(BTreeSet::len).sum();
    out += &format!(
        "{} source file(s) in sdk/lib/ucrt still own {owe} export(s):\n",
        b.owed.len()
    );
    let mut rows: Vec<(&String, usize)> = b.owed.iter().map(|(f, s)| (f, s.len())).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1)); // stable, like Python's sorted(key=-len)
    let shown = if top == 0 {
        rows.len()
    } else {
        top.min(rows.len())
    };
    let mut run = 0;
    for (f, n) in &rows[..shown] {
        run += n;
        out += &format!(
            "  {n:>4}  {:5.1}% cum   {f}\n",
            100.0 * run as f64 / owe.max(1) as f64
        );
    }
    if top != 0 && rows.len() > top {
        out += &format!("  ... and {} more file(s)\n", rows.len() - top);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_ranks_files_and_lists_one_on_request() {
        let set = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
        let b = Burndown {
            microsoft: set(&["a", "b", "c"]),
            ours: set(&["d"]),
            unbacked: set(&[]),
            owed: [
                ("x/one".to_string(), set(&["a"])),
                ("y/two".to_string(), set(&["b", "c"])),
            ]
            .into_iter()
            .collect(),
        };
        let r = report(&b, "i386", 1, None);
        assert!(
            r.starts_with("ucrtbase.dll exports (i386): 4\n  MICROSOFT      3    75.0%\n"),
            "{r}"
        );
        assert!(
            r.contains("     2   66.7% cum   y/two\n  ... and 1 more file(s)\n"),
            "{r}"
        );
        assert_eq!(
            report(&b, "i386", 0, Some("y/two")),
            "y/two: 2 export(s) still Microsoft's\n    b\n    c\n"
        );
    }

    #[test]
    fn no_build_is_an_error_naming_the_fix() {
        let e = classify(Path::new("/nonexistent-root"), "amd64", "").unwrap_err();
        assert!(e.contains("./vibeos-cli build --arch amd64"), "{e}");
    }
}
