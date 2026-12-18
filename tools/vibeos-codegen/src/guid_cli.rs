//! `tools/codegen guid-lib --all (--write | --check) [--root DIR] [--arches A,B,C]`: every
//! generated GUID crate in vibeos_codegen::guidlib::CRATES, from its C `_c` reference archives.
//! `--check` is what the `guid_libs_fresh` lint runs; exit 1 on any finding.
//!
//! `tools/codegen guid-lib SPEC... (--out FILE | --check FILE | --dump) [--per-object]
//! [--members SUBSTR] [--root DIR] [--arches A,B,C]`: one ad-hoc output. A SPEC is a bare LIB
//! (build-<arch>/sdk/lib/LIB/libLIB.a) or a build-relative DIR/TARGET (libTARGET.a in DIR).
//! Several SPECs merge into one output. Every arch must have the archive and agree byte for byte
//! with the others: GUID data has no reason to differ by arch, so a difference is a bug in a
//! source, never something to choose between.
//!
//! `tools/codegen guid-port (--survey | CELL... [--write]) [--root DIR] [--arches A,B,C]`: retire
//! a cargo cell's `guid.c` (vibeos_codegen::guid_port). Without `--write` it prints the plan.
//!
//! `tools/codegen version-port CELL... [--write] [--root DIR] [--arches A,B,C]`: retire a
//! versioned cell's `sdk_version.c` / `compiler_version.c` into its own `src/version_data.rs`
//! (vibeos_codegen::version_port). Without `--write` it prints each version's data.
use std::path::PathBuf;
use vibeos_codegen::guidlib::{
    defs_path, drift, format_guid, generate, read, render, Layout, CRATES,
};

pub const NAMES: &[&str] = &["guid-lib", "guid-port", "version-port"];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    if args.iter().any(|a| a == "version-port") {
        return run_version_port(args);
    }
    if args.iter().any(|a| a == "guid-port") {
        return run_port(args);
    }
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut arches = vec!["i386".to_string(), "amd64".to_string(), "arm64".to_string()];
    let (mut specs, mut out, mut check, mut dump) = (Vec::new(), None, None, false);
    let (mut all, mut write, mut check_all) = (false, false, false);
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
            "--all" => all = true,
            "--write" => write = true,
            "--out" => out = Some(PathBuf::from(it.next().ok_or("--out requires FILE")?)),
            "--check" if all => check_all = true,
            "--check" => match it.next() {
                Some(f) => check = Some(PathBuf::from(f)),
                None => check_all = true,
            },
            "--dump" => dump = true,
            "--per-object" => layout = Layout::PerObject,
            "--members" => members = Some(it.next().ok_or("--members requires SUBSTR")?),
            s if s.starts_with('-') => return Err(format!("unexpected guid-lib argument: {s}")),
            spec => specs.push(spec.to_string()),
        }
    }
    let arches: Vec<&str> = arches.iter().map(String::as_str).collect();
    if all {
        if !specs.is_empty() || write == check_all {
            return Err(
                "usage: guid-lib --all (--write | --check) [--root DIR] [--arches A,B]".into(),
            );
        }
        if check_all {
            let findings = drift(&root, &arches);
            for f in &findings {
                eprintln!("guid-lib: {f}");
            }
            if findings.is_empty() {
                println!("guid-lib: all {} GUID crates are current", CRATES.len());
            }
            return Ok(u8::from(!findings.is_empty()));
        }
        for c in CRATES {
            let text = generate(&root, &arches, c)?;
            let path = defs_path(&root, c);
            std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("guid-lib: wrote {}", path.display());
        }
        return Ok(0);
    }
    if specs.is_empty() || (out.is_some() as u8 + check.is_some() as u8 + dump as u8) != 1 {
        return Err(
            "usage: guid-lib SPEC... (--out FILE | --check FILE | --dump) [--per-object] \
                    [--members SUBSTR] [--root DIR] [--arches A,B]"
                .into(),
        );
    }
    let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
    let map = read(&root, &arches, &specs, members.as_deref())?;
    let label = specs.join(", ");
    if dump {
        for (name, g) in &map {
            println!("{name} {}", format_guid(&g.bytes));
        }
        eprintln!(
            "{} GUIDs in {label}, identical on {}",
            map.len(),
            arches.join("/")
        );
        return Ok(0);
    }
    let text = render(&label, &map, layout);
    if let Some(path) = check {
        let have =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if have == text {
            println!(
                "guid-lib: {} is current ({} GUIDs)",
                path.display(),
                map.len()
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
    println!("guid-lib: wrote {} ({} GUIDs)", path.display(), map.len());
    Ok(0)
}

fn run_port(args: Vec<String>) -> Result<u8, String> {
    use vibeos_codegen::guid_port;
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut arches = vec!["i386".to_string(), "amd64".to_string(), "arm64".to_string()];
    let (mut cells, mut write, mut survey) = (Vec::new(), false, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "guid-port" => {}
            "--root" => root = it.next().ok_or("--root requires DIR")?.into(),
            "--arches" => {
                arches = it
                    .next()
                    .ok_or("--arches requires a list")?
                    .split(',')
                    .map(String::from)
                    .collect()
            }
            "--write" => write = true,
            "--survey" => survey = true,
            s if s.starts_with('-') => return Err(format!("unexpected guid-port argument: {s}")),
            c => cells.push(c.to_string()),
        }
    }
    let arches: Vec<&str> = arches.iter().map(String::as_str).collect();
    if survey {
        if write || !cells.is_empty() {
            return Err("usage: guid-port --survey [--root DIR] [--arches A,B]".into());
        }
        cells = guid_port::survey(&root)?;
    } else if cells.is_empty() {
        return Err(
            "usage: guid-port (--survey | CELL... [--write]) [--root DIR] [--arches A,B]".into(),
        );
    }
    let mut failed = 0u8;
    for cell in &cells {
        match guid_port::plan(&root, &arches, cell) {
            Ok(p) => {
                let engine: Vec<String> = p
                    .engine
                    .iter()
                    .map(|(l, n)| format!("engine:{l} ({})", n.len()))
                    .collect();
                println!(
                    "{cell}: {} defines {} GUIDs; keeps {} via {} + {} already in {} + {} local{}{}",
                    p.tu,
                    p.defined,
                    p.engine.values().map(|n| n.len()).sum::<usize>()
                        + p.in_body.len()
                        + p.local.len(),
                    if engine.is_empty() {
                        "no engine library".into()
                    } else {
                        engine.join(", ")
                    },
                    p.in_body.len(),
                    p.body,
                    p.local.len(),
                    if p.local.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " ({})",
                            p.local.keys().cloned().collect::<Vec<_>>().join(", ")
                        )
                    },
                    if p.other_tus.is_empty() {
                        "; last TU of ".to_string() + &p.shims
                    } else {
                        format!("; {} keeps {}", p.shims, p.other_tus.join(", "))
                    }
                );
                if write {
                    // A cell the edits cannot read is reported and skipped; the rest still go.
                    match guid_port::write(&root, &p) {
                        Ok(files) => {
                            for f in files {
                                println!("  wrote {}", f.display());
                            }
                        }
                        Err(e) => {
                            eprintln!("{cell}: not written: {e}");
                            failed = 1;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("{cell}: {e}");
                failed = 1;
            }
        }
    }
    Ok(failed)
}

fn run_version_port(args: Vec<String>) -> Result<u8, String> {
    use vibeos_codegen::guidlib::format_guid;
    use vibeos_codegen::version_port;
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut arches = vec!["i386".to_string(), "amd64".to_string(), "arm64".to_string()];
    let (mut cells, mut write) = (Vec::new(), false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "version-port" => {}
            "--root" => root = it.next().ok_or("--root requires DIR")?.into(),
            "--arches" => {
                arches = it
                    .next()
                    .ok_or("--arches requires a list")?
                    .split(',')
                    .map(String::from)
                    .collect()
            }
            "--write" => write = true,
            s if s.starts_with('-') => {
                return Err(format!("unexpected version-port argument: {s}"))
            }
            c => cells.push(c.to_string()),
        }
    }
    if cells.is_empty() {
        return Err("usage: version-port CELL... [--write] [--root DIR] [--arches A,B,C]".into());
    }
    let arches: Vec<&str> = arches.iter().map(String::as_str).collect();
    // Plan every cell before writing any: the cells share one CMake template.
    let mut plans = Vec::new();
    for c in &cells {
        plans.push(version_port::plan(&root, &arches, c)?);
    }
    for p in &plans {
        let vals: Vec<String> = p
            .data
            .iter()
            .map(|(n, b)| match b.len() {
                4 => format!("{n}={}", u32::from_le_bytes([b[0], b[1], b[2], b[3]])),
                _ => format!("{n}={}", format_guid(b.as_slice().try_into().expect("16"))),
            })
            .collect();
        println!("{}: {} ({}): {}", p.cell, p.tu, p.arches.join("/"), vals.join(" "));
    }
    if write {
        for p in &plans {
            for t in version_port::write(&root, p)? {
                println!("  wrote {}", t.display());
            }
        }
    }
    Ok(0)
}
