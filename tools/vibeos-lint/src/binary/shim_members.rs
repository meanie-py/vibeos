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
        Regex::new(r"^(.*/release/build/([A-Za-z0-9_.-]+)-[0-9a-f]{16}/out/objs)/").unwrap()
    });
    let c = r.captures(tok.trim_end_matches(':').trim_end_matches('\\'))?;
    let dir = &c[1];
    let real = match dir.strip_prefix(CANON) {
        Some(rest) if rest.starts_with('/') => root.join(&rest[1..]),
        _ => PathBuf::from(dir),
    };
    Some((c[2].to_string(), real))
}

/// Every linked output's cargo crate(s): crate -> [(output, out/objs dir)]. Only depfiles
/// beside outputs (`<pe>.d`, `<pe>.cargo.d`); CMakeFiles holds the per-object ones.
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
        }
    }
    let mut out = BTreeMap::new();
    go(root, build, &mut out);
    out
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
    for (krate, shims) in &cells {
        let Some(pairs) = linked.get(krate) else {
            missing += 1;
            out.push_str(&format!(
                "#NOT-LINKED {krate} {shims}: no output's depfile names its build dir\n"
            ));
            continue;
        };
        for (pe, objs) in pairs {
            let archive = &objs.join(format!("lib{shims}.a"));
            let output = pe.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if !pe.is_file() || !archive.is_file() {
                missing += 1;
                out.push_str(&format!(
                    "#NOT-LINKED {krate} {shims}: {} or {} is gone\n",
                    pe.display(),
                    archive.display()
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
        "# {}: {} archive-linked shim sets, {checked} links checked, {missing} not linked in \
         this tree, {found} dropped member(s)\n",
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
