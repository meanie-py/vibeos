//! `tools/codegen layout-checks [--arch A,B] [--output-dir DIR | --check]`: ntkrnl-sys's
//! `size_check_<arch>.rs` and `offset_check_<arch>.rs` from THIS tree's C headers
//! (vibeos_codegen::layout_checks; it replaced verify_sizes.py and verify_offsets.py).
//! Default writes into sdk/lib/rust/ntkrnl-sys/src; `--check` compares and exits 1 on drift.
//! Every arch is generated before anything is written, and a failed arch fails the run.
//! With every arch selected it also renders the kernel crates' "BEGIN OFFSET CHECKS" blocks
//! (vibeos_codegen::module_offsets, which replaced ntoskrnl-rust/verify_offsets.py).
use std::path::PathBuf;
use vibeos_codegen::layout_checks::{arch, offset_checks, size_checks, ARCHES};
use vibeos_codegen::module_offsets;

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
    // The kernel crates' own marker blocks need every arch at once (one 64-bit block holds
    // arm64 and amd64), and are edited in place, so not with --arch or --output-dir.
    if arches.is_empty() && out_dir.is_none() {
        stale += module_blocks(&root, check)?;
    } else {
        eprintln!("module offset blocks: skipped (they need every arch, written in place)");
    }
    Ok(u8::from(stale > 0))
}

fn module_blocks(root: &std::path::Path, check: bool) -> Result<usize, String> {
    let mut log = vec![];
    let blocks = module_offsets::blocks(root, &mut log);
    for line in &log {
        eprintln!("{line}");
    }
    let blocks = blocks?;
    let mut stale = 0;
    for path in module_offsets::unmanaged(root, &blocks)? {
        eprintln!("UNMANAGED {}: a marker block no manifest entry generates (module_offsets.toml)", path.display());
        stale += 1;
    }
    for (rel, block) in &blocks {
        let path = root.join(rel);
        let content = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if check {
            if module_offsets::committed(&content) != Some(block.as_str()) {
                eprintln!("STALE {}: regenerate with tools/codegen layout-checks", rel.display());
                stale += 1;
            }
            continue;
        }
        let spliced = module_offsets::splice(&content, block);
        if spliced != content {
            std::fs::write(&path, spliced).map_err(|e| format!("{}: {e}", path.display()))?;
            eprintln!("wrote {}", rel.display());
        }
    }
    Ok(stale)
}
