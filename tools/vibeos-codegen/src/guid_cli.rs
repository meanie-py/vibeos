//! `tools/codegen guid-lib LIB|DIR/TARGET... (--out FILE | --check FILE | --dump) [--per-object]
//! [--members SUBSTR] [--root DIR] [--arches A,B,C]`:
//! Rust statics for GUID data libraries, read from their built archives
//! (`build-<arch>/sdk/lib/<LIB>/lib<LIB>.a`; see vibeos_codegen::guidlib).
//!
//! Several LIBs are merged into one output (a name in two libs must have one value). Every
//! arch named in --arches (default all three) must have the archive and must agree byte for
//! byte with the others: GUID data has no reason to differ by arch, so a difference is a bug
//! in a source, never something to choose between. `--check FILE` exits 1 when FILE is not
//! what would be generated, and 2 (never a pass) when an archive is missing.
use std::path::PathBuf;
use vibeos_codegen::guidlib::{archive_guids, format_guid, render, GuidMap, Layout};

pub const NAMES: &[&str] = &["guid-lib"];

fn union(into: &mut GuidMap, lib: &str, from: GuidMap) -> Result<(), String> {
    for (name, mut g) in from {
        g.sources = g.sources.iter().map(|s| format!("{lib}/{s}")).collect();
        match into.get_mut(&name) {
            Some(have) if have.bytes != g.bytes => {
                return Err(format!(
                    "{name} has two values across the libraries: {} ({}) and {} in {lib} ({})",
                    format_guid(&have.bytes),
                    have.sources.join(", "),
                    format_guid(&g.bytes),
                    g.sources.join(", ")
                ))
            }
            Some(have) => {
                for s in g.sources {
                    if !have.sources.contains(&s) {
                        have.sources.push(s);
                    }
                }
            }
            None => {
                into.insert(name, g);
            }
        }
    }
    Ok(())
}

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut arches = vec!["i386".to_string(), "amd64".to_string(), "arm64".to_string()];
    let (mut libs, mut out, mut check, mut dump) = (Vec::new(), None, None, false);
    let mut layout = Layout::Flat;
    let mut members: Option<String> = None;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "guid-lib" => {}
            "--root" => root = it.next().ok_or("--root requires DIR")?.into(),
            "--arches" => {
                arches = it
                    .next()
                    .ok_or("--arches requires a list")?
                    .split(',')
                    .map(String::from)
                    .collect()
            }
            "--out" => out = Some(PathBuf::from(it.next().ok_or("--out requires FILE")?)),
            "--check" => check = Some(PathBuf::from(it.next().ok_or("--check requires FILE")?)),
            "--dump" => dump = true,
            "--per-object" => layout = Layout::PerObject,
            "--members" => members = Some(it.next().ok_or("--members requires SUBSTR")?),
            s if s.starts_with('-') => return Err(format!("unexpected guid-lib argument: {s}")),
            lib => libs.push(lib.to_string()),
        }
    }
    if libs.is_empty() || (out.is_some() as u8 + check.is_some() as u8 + dump as u8) != 1 {
        return Err("usage: guid-lib LIB... (--out FILE | --check FILE | --dump) [--root DIR] [--arches A,B]".into());
    }
    let mut per_arch: Vec<(String, GuidMap)> = Vec::new();
    for arch in &arches {
        let mut merged = GuidMap::new();
        for lib in &libs {
            // `DIR/TARGET` reads the C reference target TARGET in sdk/lib/DIR (uuid/uuid_c, once
            // the `uuid` target is the Rust archive); a bare LIB is sdk/lib/LIB/libLIB.a.
            let (dir, target) = lib.split_once('/').unwrap_or((lib, lib));
            let a = root.join(format!("build-{arch}/sdk/lib/{dir}/lib{target}.a"));
            if !a.is_file() {
                return Err(format!(
                    "{} is missing, so {arch} cannot be judged: fix: (cd build-{arch} && bash \
                     ../tools/canon-run.sh ninja {target})",
                    a.display()
                ));
            }
            union(
                &mut merged,
                lib,
                archive_guids(&a, members.as_deref()).map_err(|e| format!("{arch}: {e}"))?,
            )?;
        }
        per_arch.push((arch.clone(), merged));
    }
    let (first_arch, first) = &per_arch[0];
    for (arch, map) in &per_arch[1..] {
        for name in first.keys().chain(map.keys()) {
            let (a, b) = (
                first.get(name).map(|g| g.bytes),
                map.get(name).map(|g| g.bytes),
            );
            if a != b {
                let show =
                    |v: Option<[u8; 16]>| v.map_or("absent".to_string(), |b| format_guid(&b));
                return Err(format!(
                    "{name}: {first_arch} {} but {arch} {}",
                    show(a),
                    show(b)
                ));
            }
        }
    }
    let lib_list = libs.join(", ");
    let text = render(
        &lib_list,
        first,
        &format!("agree on {}", arches.join("/")),
        layout,
    );
    if dump {
        for (name, g) in first {
            println!("{name} {}", format_guid(&g.bytes));
        }
        eprintln!(
            "{} GUIDs in {lib_list}, identical on {}",
            first.len(),
            arches.join("/")
        );
        return Ok(0);
    }
    if let Some(path) = check {
        let have =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if have == text {
            println!(
                "guid-lib: {} is current ({} GUIDs)",
                path.display(),
                first.len()
            );
            return Ok(0);
        }
        eprintln!(
            "guid-lib: {} is stale; regenerate with --out",
            path.display()
        );
        return Ok(1);
    }
    let path = out.expect("one mode is set");
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("guid-lib: wrote {} ({} GUIDs)", path.display(), first.len());
    Ok(0)
}
