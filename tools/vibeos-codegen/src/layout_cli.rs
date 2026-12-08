//! `tools/codegen layout-checks [--arch A,B] [--output-dir DIR | --check]`: ntkrnl-sys's
//! `size_check_<arch>.rs` and `offset_check_<arch>.rs` from THIS tree's C headers
//! (vibeos_codegen::layout_checks; it replaced verify_sizes.py and verify_offsets.py).
//! Default writes into sdk/lib/rust/ntkrnl-sys/src; `--check` compares and exits 1 on drift.
//! Every arch is generated before anything is written, and a failed arch fails the run.
use std::path::PathBuf;
use vibeos_codegen::layout_checks::{arch, offset_checks, size_checks, ARCHES};

pub const NAMES: &[&str] = &["layout-checks"];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut arches, mut out_dir, mut check) = (vec![], None, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "layout-checks" => {}
            "--root" => root = it.next().ok_or("--root requires DIR")?.into(),
            "--arch" => arches.extend(
                it.next()
                    .ok_or("--arch requires a value")?
                    .split(',')
                    .map(str::to_owned),
            ),
            "--output-dir" => {
                out_dir = Some(PathBuf::from(it.next().ok_or("--output-dir requires DIR")?))
            }
            "--check" => check = true,
            _ => return Err(format!("unexpected layout-checks argument: {a}")),
        }
    }
    if check && out_dir.is_some() {
        return Err("--check and --output-dir are mutually exclusive".into());
    }
    let selected = if arches.is_empty() {
        ARCHES.iter().collect::<Vec<_>>()
    } else {
        arches.iter().map(|a| arch(a)).collect::<Result<_, _>>()?
    };
    let src = root.join("sdk/lib/rust/ntkrnl-sys/src");
    let mut outputs = vec![];
    for a in selected {
        let mut log = vec![];
        eprintln!("--- {} ---", a.name);
        let sizes = size_checks(&root, a, &mut log);
        let offsets = offset_checks(&root, a, &mut log);
        for line in &log {
            eprintln!("{line}");
        }
        outputs.push((format!("size_check_{}.rs", a.name), sizes?));
        outputs.push((format!("offset_check_{}.rs", a.name), offsets?));
    }
    let mut stale = 0;
    for (name, text) in &outputs {
        if check {
            if std::fs::read_to_string(src.join(name)).ok().as_deref() != Some(text.as_str()) {
                eprintln!("STALE {name}: regenerate with tools/codegen layout-checks");
                stale += 1;
            }
            continue;
        }
        let dir = out_dir.as_ref().unwrap_or(&src);
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        std::fs::write(dir.join(name), text).map_err(|e| format!("{name}: {e}"))?;
        eprintln!("wrote {}", dir.join(name).display());
    }
    Ok(u8::from(stale > 0))
}
