//! On-demand audit: C shim objects a cargo cell's ARCHIVE link dropped.
//!
//! A cell whose build.rs has `c_from_compile_db("<t>_shims", ..)` links those C objects as
//! a static archive, so the linker loads only the members something references. cmake
//! linked every one of them, so a member nothing references (netapi32's netdfs_c.o, pcix's
//! usage.o, both found 2026-11-22) silently leaves the PE. Usually that is harmless, but it
//! is a divergence from the module cmake built, and a member that matters for a side
//! effect (a constructor, a registration table) would vanish without a link error. The
//! fix is `.whole_c_objects("<t>_shims")`; cells that already have it are skipped.
//!
//! A member counts as loaded iff one of its defined external symbols is in the linked PE's
//! COFF symbol table. Members that define none (an empty TU, a .rdata-only stub) carry
//! nothing an archive could drop. The PE and its archive come from the build dir's own
//! ninja depfiles: `add_cargo_module` writes `<output>.d` (or `.cargo.d`) beside each
//! linked output, naming files inside the cell's build-script `out/objs` dir, which is
//! where `lib<t>_shims.a` is built. So no cargo target dir is globbed and no CMakeLists
//! is parsed (cells declared in a loop, `d3dx9_${ver}`, resolve
//! like any other). It needs a LINKED tree (`vibeos-cli build --arch <a>`; `--headers-only`
//! links nothing) and exits 1 when a member was dropped.
//!
//! ```text
//! ./vibeos-cli lint --arch amd64 --rules scan_dropped_shim_members
//! ```
use super::{BinaryContext, CheckOutput};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The `<t>_shims` archives a build.rs links as an archive (not whole).
pub(crate) fn archive_shims(build_rs: &str) -> Vec<String> {
    // A call in a `//` comment is not a call: ntoskrnl-cargo's comment naming the
    // dropped c_from_compile_db("rtl") path once invented an "rtl" set.
    let code: String = build_rs
        .lines()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let build_rs = code.as_str();
    let c = Regex::new(r#"c_from_compile_db\(\s*"([A-Za-z0-9_]+)""#).unwrap();
    c.captures_iter(build_rs)
        .map(|m| m[1].to_string())
        .filter(|t| !build_rs.contains(&format!(".whole_c_objects(\"{t}\")")))
        .collect()
}

const CANON: &str = "/tmp/vibeos"; // builds run at the canonical bind-mount path

/// The cargo crate and its build-script `out/objs` dir, from a depfile token inside it
/// (`.../release/build/pcix-cargo-e24f0b832a465f9a/out/objs/libmemcmp.a`). The depfile
/// names the C sources and the other archives there, not `lib<t>_shims.a` itself, but
/// the shims archive is built into that same dir.
fn objs_dir(root: &Path, tok: &str) -> Option<(String, PathBuf)> {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"^(.*/release/build/([A-Za-z0-9_.-]+)-[0-9a-f]{16}/out)/").unwrap()
    });
    let c = r.captures(tok.trim_end_matches(':').trim_end_matches('\\'))?;
    // Any file under the cell's OUT_DIR names it: kernel cells' depfiles reach it only via
    // out/body-storage/..., never out/objs/. The shims archive is built into out/objs.
    let dir = format!("{}/objs", &c[1]);
    let dir = dir.as_str();
    let real = match dir.strip_prefix(CANON) {
        Some(rest) if rest.starts_with('/') => root.join(&rest[1..]),
        _ => PathBuf::from(dir),
    };
    Some((c[2].to_string(), real))
}

/// Every linked output's cargo crate(s): crate -> [(output, out/objs dir)]. Only depfiles
/// beside outputs (`<pe>.d`, `<pe>.cargo.d`); CMakeFiles holds the per-object ones.
/// Key prefix in depfile_index for "this output is <crate>'s link, OUT_DIR unnamed".
const PE_ONLY: &str = "pe-only:";

/// `<crate>` from a depfile token naming `.../sdk/lib/rust/<crate>/build.rs`.
fn build_rs_crate(tok: &str) -> Option<String> {
    let tok = tok.trim_end_matches(':').trim_end_matches('\\');
    let rest = tok.strip_suffix("/build.rs")?;
    let (_, krate) = rest.rsplit_once("/sdk/lib/rust/")?;
    (!krate.contains('/')).then(|| krate.to_string())
}

/// For a cell whose depfiles name no file under its OUT_DIR: the `out/objs` dir of this
/// crate under this arch's cell-link shards whose `lib<t>.a` is the newest one NOT newer than
/// the linked PE (the copy that link could have read). None when no candidate qualifies.
fn objs_by_glob(root: &Path, arch: &str, krate: &str, shims: &str, pe: &Path) -> Option<PathBuf> {
    let modified = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    // A relink to the same bytes leaves the published PE's date alone and rewrites only its
    // depfile, so the link is as new as the newer of them.
    let beside = |ext: &str| PathBuf::from(format!("{}{ext}", pe.display()));
    let pe_mt = modified(pe)?
        .max(modified(&beside(".d")).unwrap_or(std::time::UNIX_EPOCH))
        .max(modified(&beside(".cargo.d")).unwrap_or(std::time::UNIX_EPOCH));
    let target = root.join("sdk/lib/rust/target");
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for shard in fs::read_dir(&target).ok()?.flatten() {
        let n = shard.file_name().to_string_lossy().into_owned();
        if !n.starts_with(&format!("cell-link-v1-{arch}-")) {
            continue;
        }
        for triple in fs::read_dir(shard.path()).into_iter().flatten().flatten() {
            let build = triple.path().join("release/build");
            for unit in fs::read_dir(&build).into_iter().flatten().flatten() {
                let un = unit.file_name().to_string_lossy().into_owned();
                if un.rsplit_once('-').map(|(c, _)| c) != Some(krate) {
                    continue;
                }
                let objs = unit.path().join("out/objs");
                let Ok(mt) =
                    fs::metadata(objs.join(format!("lib{shims}.a"))).and_then(|m| m.modified())
                else {
                    continue;
                };
                if mt <= pe_mt && best.as_ref().is_none_or(|(b, _)| mt > *b) {
                    best = Some((mt, objs));
                }
            }
        }
    }
    best.map(|(_, p)| p)
}

pub(crate) fn depfile_index(
    root: &Path,
    build: &Path,
) -> BTreeMap<String, Vec<(PathBuf, PathBuf)>> {
    fn go(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<(PathBuf, PathBuf)>>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for p in rd.flatten().map(|e| e.path()) {
            let Some(name) = p.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
                continue;
            };
            if p.is_dir() && !p.is_symlink() {
                if name != "CMakeFiles" {
                    go(root, &p, out);
                }
                continue;
            }
            let pe = name
                .strip_suffix(".cargo.d")
                .or_else(|| name.strip_suffix(".d"))
                .filter(|pe| pe.contains('.'));
            let Some(pe) = pe else { continue };
            let Ok(text) = fs::read_to_string(&p) else {
                continue;
            };
            for (krate, objs) in text.split_whitespace().filter_map(|t| objs_dir(root, t)) {
                let e = out.entry(krate).or_default();
                let pair = (dir.join(pe), objs);
                if !e.contains(&pair) {
                    e.push(pair);
                }
            }
            // The cell's build script names its crate: this output IS that crate's link,
            // even when (dxgthk, kdstub, kernelbase, wow64) nothing under its OUT_DIR is named.
            for krate in text.split_whitespace().filter_map(build_rs_crate) {
                out.entry(format!("{PE_ONLY}{krate}"))
                    .or_default()
                    .push((dir.join(pe), PathBuf::new()));
            }
        }
    }
    let mut out = BTreeMap::new();
    go(root, build, &mut out);
    out
}

/// Each cmake library's TYPE (`add_library(<name> OBJECT|STATIC|SHARED|...)`, STATIC when no
/// keyword), from the tracked CMakeLists/.cmake files. The rule's premise holds only for an
/// OBJECT library: cmake linked its objects whole, so an archive dropping one diverges. A
/// STATIC one (libcntpr, win32k_residue, rtl) cmake linked as an archive too, so a member
/// nothing references is dropped by both links alike.
pub(crate) fn cmake_library_types(texts: &[String]) -> BTreeMap<String, String> {
    let r = Regex::new(
        r"(?m)add_library\(\s*([A-Za-z0-9_.-]+)(?:\s+(OBJECT|STATIC|SHARED|MODULE|INTERFACE)\b)?",
    )
    .unwrap();
    let mut out = BTreeMap::new();
    for t in texts {
        for c in r.captures_iter(t) {
            let kind = c.get(2).map_or("STATIC", |m| m.as_str());
            out.entry(c[1].to_string())
                .or_insert_with(|| kind.to_string());
        }
    }
    out
}

/// Cells the whole-cell cache restored: crate -> the copy of its `out/objs` archives the hit
/// put back (`<release>/<crate>.cell-objs`, vibeos-test's cell_cache.rs). Nothing was built
/// under the cell's own OUT_DIR, and the next real build deletes the copy.
fn restored_objs(root: &Path, arch: &str) -> BTreeMap<String, PathBuf> {
    let list = |d: PathBuf| {
        let entries = fs::read_dir(d).into_iter().flatten().flatten();
        entries.map(|e| e.path()).collect::<Vec<_>>()
    };
    let name = |p: &Path| {
        p.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let shard = format!("cell-link-v1-{arch}-");
    let mut out = BTreeMap::new();
    for dir in list(root.join("sdk/lib/rust/target")) {
        if !name(&dir).starts_with(&shard) {
            continue;
        }
        for p in list(dir).into_iter().flat_map(|t| list(t.join("release"))) {
            if let Some(krate) = name(&p).strip_suffix(".cell-objs") {
                out.insert(krate.to_string(), p.clone());
            }
        }
    }
    out
}

/// This crate's linked outputs, each with the directory holding the archives it linked.
fn located(
    root: &Path,
    arch: &str,
    krate: &str,
    shims: &str,
    linked: &BTreeMap<String, Vec<(PathBuf, PathBuf)>>,
    restored: &BTreeMap<String, PathBuf>,
) -> Vec<(PathBuf, PathBuf)> {
    let outputs = || {
        linked
            .get(&format!("{PE_ONLY}{krate}"))
            .into_iter()
            .flatten()
            .map(|(pe, _)| pe.clone())
    };
    if let Some(objs) = restored.get(krate) {
        return outputs().map(|pe| (pe, objs.clone())).collect();
    }
    match linked.get(krate) {
        Some(pairs) => pairs.clone(),
        None => outputs()
            .filter_map(|pe| objs_by_glob(root, arch, krate, shims, &pe).map(|o| (pe, o)))
            .collect(),
    }
}

fn tracked_cmake(root: &Path) -> Vec<String> {
    let out = std::process::Command::new("git")
        .args(["-C"])
        .arg(root)
        .args(["ls-files", "-z", "--", "*CMakeLists.txt", "*.cmake"])
        .output();
    let Ok(out) = out else { return vec![] };
    String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|s| !s.is_empty())
        .filter_map(|rel| fs::read_to_string(root.join(rel)).ok())
        .collect()
}

/// `llvm-nm -A --defined-only --extern-only` over an archive: member -> its symbols.
/// Lines look like `/p/libx_shims.a:usage.o: 0000000000000000 T PciUpdateDeviceUsage`.
pub(crate) fn members(nm: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in nm.lines() {
        let Some((head, rest)) = line.rsplit_once(": ") else {
            continue;
        };
        let member = head.rsplit_once(':').map_or(head, |(_, m)| m).to_string();
        let mut f = rest.split_whitespace();
        let (Some(_addr), Some(_kind), Some(sym)) = (f.next(), f.next(), f.next()) else {
            continue;
        };
        out.entry(member).or_default().insert(sym.to_string());
    }
    out
}

/// `llvm-nm <pe>`: every symbol name in the linked image's COFF table.
pub(crate) fn pe_symbols(nm: &str) -> BTreeSet<String> {
    nm.lines()
        .filter_map(|l| l.split_whitespace().last())
        .map(str::to_string)
        .collect()
}

/// The members none of whose globals reached the PE: (member, one of its globals).
pub(crate) fn dropped(
    members: &BTreeMap<String, BTreeSet<String>>,
    pe: &BTreeSet<String>,
) -> Vec<(String, String)> {
    members
        .iter()
        .filter(|(_, syms)| !syms.is_empty() && syms.is_disjoint(pe))
        .map(|(m, syms)| (m.clone(), syms.iter().next().cloned().unwrap_or_default()))
        .collect()
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let nm = ctx.root.join(".build-tools/llvm-mingw/bin/llvm-nm");
    if !nm.is_file() {
        return Err(format!(
            "scan_dropped_shim_members: llvm-nm not found at {}",
            nm.display()
        ));
    }
    let nm = nm.to_string_lossy().into_owned();
    let linked = depfile_index(&ctx.root, &ctx.build_dir);
    let restored = restored_objs(&ctx.root, &ctx.arch);
    let kinds = cmake_library_types(&tracked_cmake(&ctx.root));
    let mut cells: Vec<(String, String)> = Vec::new(); // (crate dir, shims)
    let rd = fs::read_dir(ctx.root.join("sdk/lib/rust")).map_err(|e| e.to_string())?;
    let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    dirs.sort();
    for d in dirs {
        let Some(name) = d.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
            continue;
        };
        if !name.ends_with("-cargo") {
            continue;
        }
        if let Ok(text) = fs::read_to_string(d.join("build.rs")) {
            cells.extend(archive_shims(&text).into_iter().map(|t| (name.clone(), t)));
        }
    }
    let arg = |p: &Path| p.to_string_lossy().into_owned();
    let (mut out, mut checked, mut missing, mut found) = (String::new(), 0, 0, 0);
    let mut not_built = 0;
    let mut archive_in_cmake = 0;
    for (krate, shims) in &cells {
        if let Some(kind) = kinds.get(shims).filter(|k| k.as_str() != "OBJECT") {
            archive_in_cmake += 1;
            out.push_str(&format!(
                "#ARCHIVE-IN-CMAKE {krate} {shims}: a {kind} library in cmake too, linked as an \
                 archive by both builds alike\n"
            ));
            continue;
        }
        let located = located(&ctx.root, &ctx.arch, krate, shims, &linked, &restored);
        if located.is_empty() {
            missing += 1;
            out.push_str(&format!(
                "#NOT-LINKED {krate} {shims}: no output's depfile names its build dir or build.rs\n"
            ));
            continue;
        }
        for (pe, objs) in &located {
            let archive = &objs.join(format!("lib{shims}.a"));
            let output = pe.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if !pe.is_file() {
                missing += 1;
                out.push_str(&format!(
                    "#NOT-LINKED {krate} {shims}: {} is gone\n",
                    pe.display()
                ));
                continue;
            }
            if !archive.is_file() {
                // The cell linked, but its build script built no such archive: a conditional
                // c_from_compile_db (ntoskrnl's libcntpr when its residue list is empty) that
                // compiled nothing in this configuration. Nothing to drop, not a gap.
                not_built += 1;
                out.push_str(&format!(
                    "#NOT-BUILT {krate} {shims}: {output} linked without lib{shims}.a (a call this \
                     configuration does not take)\n"
                ));
                continue;
            }
            let mem = members(&ctx.command(
                &nm,
                &[
                    "-A".into(),
                    "--defined-only".into(),
                    "--extern-only".into(),
                    arg(archive),
                ],
            )?);
            let syms = pe_symbols(&ctx.command(&nm, &[arg(pe)])?);
            if syms.is_empty() {
                out.push_str(&format!(
                    "#NO-SYMTAB {krate}: {} has no COFF symbol table\n",
                    pe.display()
                ));
                continue;
            }
            checked += 1;
            for (member, example) in dropped(&mem, &syms) {
                found += 1;
                out.push_str(&format!(
                    "DROPPED {krate} {shims}: {member} (none of its globals is in {output}, \
                     e.g. {example}); fix: .whole_c_objects(\"{shims}\")\n"
                ));
            }
        }
    }
    out.push_str(&format!(
        "# {}: {} archive-linked shim sets, {checked} links checked, {archive_in_cmake} archives \
         in cmake too, {not_built} not built in this configuration, {missing} not linked in this \
         tree, {found} dropped member(s)\n",
        ctx.arch,
        cells.len()
    ));
    if checked == 0 && !cells.is_empty() {
        return Err(format!(
            "{out}scan_dropped_shim_members: no cell is linked in {}; fix: ./vibeos-cli build --arch {}",
            ctx.build_dir.display(),
            ctx.arch
        ));
    }
    Ok(CheckOutput::new(out, i32::from(found > 0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relink_to_the_same_bytes_still_finds_its_archive() {
        let t = std::env::temp_dir().join(format!("shim-relink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&t);
        let objs = t.join(
            "sdk/lib/rust/target/cell-link-v1-i386-1/tr/release/build/x-cargo-0123456789abcdef/out/objs",
        );
        fs::create_dir_all(&objs).unwrap();
        let at = |p: &Path, age: u64| {
            fs::write(p, "").unwrap();
            let when = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
            fs::File::open(p).unwrap().set_modified(when).unwrap();
        };
        let pe = t.join("x.sys");
        let find = || objs_by_glob(&t, "i386", "x-cargo", "x_shims", &pe);
        at(&pe, 900);
        at(&objs.join("libx_shims.a"), 50);
        assert_eq!(find(), None, "built after the last link");
        at(&t.join("x.sys.d"), 40);
        assert_eq!(find(), Some(objs.clone()));
        fs::remove_dir_all(&t).unwrap();
    }
    #[test]
    fn a_depfile_naming_the_cells_build_script_names_its_crate() {
        assert_eq!(
            build_rs_crate("/tmp/vibeos/sdk/lib/rust/dxgthk-cargo/build.rs").as_deref(),
            Some("dxgthk-cargo")
        );
        assert_eq!(
            build_rs_crate("/tmp/vibeos/sdk/lib/rust/x-cargo/src/main.rs"),
            None
        );
        assert_eq!(
            build_rs_crate("/tmp/vibeos/sdk/lib/rust/a/b/build.rs"),
            None
        );
    }

    #[test]
    fn only_an_object_library_is_linked_whole_by_cmake() {
        let t = cmake_library_types(&[
            "add_library(x_shims OBJECT a.c)\nadd_library(libcntpr STATIC ${S})\nadd_library(rtl ${S})\n"
                .to_string(),
        ]);
        assert_eq!(t["x_shims"], "OBJECT");
        assert_eq!(t["libcntpr"], "STATIC");
        assert_eq!(t["rtl"], "STATIC", "no keyword is STATIC");
        // a commented call is not a set
        assert_eq!(
            archive_shims("// c_from_compile_db(\"rtl\")\n.c_from_compile_db(\"y_shims\", &[])\n"),
            vec!["y_shims"]
        );
    }

    #[test]
    fn whole_linked_shims_are_not_archive_linked() {
        let rs = r#"Linker::new(t)
            .c_from_compile_db("netapi32_shims", &["a.c"])
            .whole_c_objects("netapi32_shims")
            .c_from_compile_db("other_shims", &["b.c"])"#;
        assert_eq!(archive_shims(rs), vec!["other_shims"]);
    }

    #[test]
    fn depfiles_beside_outputs_map_each_crate_to_its_objs_dir() {
        let dir = std::env::temp_dir().join(format!("vibeos-shim-members-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let b = dir.join("build-amd64");
        fs::create_dir_all(b.join("drivers/bus/pcix/CMakeFiles/x.dir")).unwrap();
        let objs = "sdk/lib/rust/target/cell-link-v1-amd64-16/x86_64-pc-windows-gnu/release/\
                    build/pcix-cargo-e24f0b832a465f9a/out/objs";
        fs::write(
            b.join("drivers/bus/pcix/pcix.sys.d"),
            format!(
                "drivers/bus/pcix/pcix.sys: /tmp/vibeos/drivers/bus/pcix/usage.c \\\n  \
                 /tmp/vibeos/{objs}/libmemcmp.a /tmp/vibeos/{objs}/module.rc.res\n"
            ),
        )
        .unwrap();
        fs::write(
            b.join("drivers/bus/pcix/CMakeFiles/x.dir/a.c.o.d"),
            format!("a.o: /tmp/vibeos/{objs}/x.h\n"),
        )
        .unwrap();
        let idx = depfile_index(&dir, &b);
        assert_eq!(idx.keys().collect::<Vec<_>>(), vec!["pcix-cargo"]);
        assert_eq!(
            idx["pcix-cargo"],
            vec![(b.join("drivers/bus/pcix/pcix.sys"), dir.join(objs))]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_restored_cell_is_checked_against_the_archives_the_hit_put_back() {
        let dir = std::env::temp_dir().join(format!("vibeos-shim-restored-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let b = dir.join("build-amd64");
        fs::create_dir_all(b.join("drivers/bus/pcix")).unwrap();
        // A hit's depfile names the crate's build.rs and nothing under its OUT_DIR.
        fs::write(
            b.join("drivers/bus/pcix/pcix.sys.d"),
            "drivers/bus/pcix/pcix.sys: /tmp/vibeos/sdk/lib/rust/pcix-cargo/build.rs\n",
        )
        .unwrap();
        let objs = dir.join(
            "sdk/lib/rust/target/cell-link-v1-amd64-3/x86_64-pc-windows-gnu/release/pcix-cargo.cell-objs",
        );
        fs::create_dir_all(&objs).unwrap();
        let idx = depfile_index(&dir, &b);
        let find = |arch| {
            let restored = restored_objs(&dir, arch);
            located(&dir, arch, "pcix-cargo", "pcix_shims", &idx, &restored)
        };
        assert_eq!(
            find("amd64"),
            vec![(b.join("drivers/bus/pcix/pcix.sys"), objs)]
        );
        assert!(find("i386").is_empty(), "another arch's restored cell");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_member_is_dropped_only_when_it_has_globals_and_none_reached_the_pe() {
        let nm = "/o/libp_shims.a:usage.o: 0000000000000000 T PciUpdateDeviceUsage\n\
                  /o/libp_shims.a:usage.o: 0000000000000040 T PciSendDeviceUsageToParent\n\
                  /o/libp_shims.a:guid.o: 0000000000000000 R GUID_X\n\
                  /o/libp_shims.a:romimage.o: 0000000000000000 T PciReadRomImage\n";
        let m = members(nm);
        assert_eq!(m.len(), 3);
        let pe = pe_symbols("0000000140001000 T PciReadRomImage\n0000000140002000 R GUID_X\n");
        assert_eq!(
            dropped(&m, &pe),
            vec![(
                "usage.o".to_string(),
                "PciSendDeviceUsageToParent".to_string()
            )]
        );
    }
}
