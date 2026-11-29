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
//! linked output, naming the exact `lib<t>_shims.a` it consumed. So no cargo target dir is
//! globbed and no CMakeLists is parsed (cells declared in a loop, `d3dx9_${ver}`, resolve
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

/// The `<stem>` of a depfile token naming `lib<stem>_shims.a`, with the token as a path.
fn shim_token(tok: &str) -> Option<(String, PathBuf)> {
    let tok = tok.trim_end_matches(':').trim_end_matches('\\');
    let file = Path::new(tok).file_name()?.to_str()?;
    let stem = file.strip_prefix("lib")?.strip_suffix(".a")?;
    stem.ends_with("_shims")
        .then(|| (stem.to_string(), PathBuf::from(tok)))
}

/// Every `lib*_shims.a` a linked output's depfile names: stem -> [(output, archive)].
/// Only depfiles beside outputs (`<pe>.d`, `<pe>.cargo.d`); CMakeFiles holds per-object ones.
pub(crate) fn depfile_index(build: &Path) -> BTreeMap<String, Vec<(PathBuf, PathBuf)>> {
    fn go(dir: &Path, out: &mut BTreeMap<String, Vec<(PathBuf, PathBuf)>>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for p in rd.flatten().map(|e| e.path()) {
            let Some(name) = p.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
                continue;
            };
            if p.is_dir() && !p.is_symlink() {
                if name != "CMakeFiles" {
                    go(&p, out);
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
            for (stem, archive) in text.split_whitespace().filter_map(shim_token) {
                let e = out.entry(stem).or_default();
                let pair = (dir.join(pe), archive);
                if !e.contains(&pair) {
                    e.push(pair);
                }
            }
        }
    }
    let mut out = BTreeMap::new();
    go(build, &mut out);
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
    let linked = depfile_index(&ctx.build_dir);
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
        let Some(pairs) = linked.get(shims) else {
            missing += 1;
            out.push_str(&format!(
                "#NOT-LINKED {krate} {shims}: no output's depfile names it\n"
            ));
            continue;
        };
        for (pe, archive) in pairs {
            let output = pe.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if !pe.is_file() || !archive.is_file() {
                missing += 1;
                out.push_str(&format!(
                    "#NOT-LINKED {krate} {shims}: {} or its archive is gone\n",
                    pe.display()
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
    fn depfiles_beside_outputs_map_each_shim_archive_to_its_pe() {
        let dir = std::env::temp_dir().join(format!("vibeos-shim-members-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let b = dir.as_path();
        fs::create_dir_all(b.join("drivers/bus/pcix/CMakeFiles/x.dir")).unwrap();
        fs::write(
            b.join("drivers/bus/pcix/pcix.sys.d"),
            "drivers/bus/pcix/pcix.sys: /t/objs/libpcix_shims.a \\\n  /t/libpcix_rust.a\n",
        )
        .unwrap();
        fs::write(
            b.join("drivers/bus/pcix/CMakeFiles/x.dir/a.c.o.d"),
            "a.o: /t/objs/libother_shims.a\n",
        )
        .unwrap();
        let idx = depfile_index(b);
        assert_eq!(idx.keys().collect::<Vec<_>>(), vec!["pcix_shims"]);
        assert_eq!(
            idx["pcix_shims"],
            vec![(
                b.join("drivers/bus/pcix/pcix.sys"),
                PathBuf::from("/t/objs/libpcix_shims.a")
            )]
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
