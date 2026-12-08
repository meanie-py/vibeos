//! Two tree-maintenance commands:
//! - `tools/codegen ucrt-burndown [--arch A] [--top N] [--file SRC]`: how much of
//!   ucrtbase.dll is still Microsoft's (vibeos_codegen::ucrt_burndown). A report: never
//!   writes.
//! - `tools/codegen strip-msvc-cmake --write [PATH...]`: resolve CMake's MSVC-only
//!   branches in place (vibeos_codegen::cmake_msvc), after an upstream merge.
//! - `tools/codegen cohab-census [--write] [--root DIR] [--census FILE]`: record (or diff
//!   against) tools/cohab-census.txt, every commented-out CMake source line
//!   (vibeos_codegen::cohab_census). The `cohab_census` lint is the diff half.
use std::path::PathBuf;
use vibeos_codegen::ucrt_burndown::{classify, report, SPEC};

pub const NAMES: &[&str] = &["ucrt-burndown", "strip-msvc-cmake", "cohab-census"];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    if args.iter().any(|a| a == "strip-msvc-cmake") {
        return strip(args);
    }
    if args.iter().any(|a| a == "cohab-census") {
        return census(args);
    }
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut arch, mut top, mut file) = ("i386".to_string(), 20usize, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = |flag: &str| it.next().ok_or(format!("{flag} requires a value"));
        match a.as_str() {
            "ucrt-burndown" => {}
            "--root" => root = val("--root")?.into(),
            "--arch" => arch = val("--arch")?,
            "--top" => top = val("--top")?.parse().map_err(|e| format!("--top: {e}"))?,
            // An empty --file is no --file, as argparse's truthiness test made it.
            "--file" => file = Some(val("--file")?).filter(|f| !f.is_empty()),
            _ => return Err(format!("unexpected ucrt-burndown argument: {a}")),
        }
    }
    if !["i386", "amd64", "arm64"].contains(&arch.as_str()) {
        return Err(format!("--arch must be i386, amd64 or arm64, not {arch}"));
    }
    let spec = std::fs::read_to_string(root.join(SPEC)).map_err(|e| format!("{SPEC}: {e}"))?;
    let b = classify(&root, &arch, &spec)?;
    print!("{}", report(&b, &arch, top, file.as_deref()));
    Ok(0)
}

fn strip(args: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut write, mut paths) = (false, vec![]);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "strip-msvc-cmake" => {}
            "--write" => write = true,
            "--root" => root = it.next().ok_or("--root requires a directory")?.into(),
            _ if a.starts_with('-') => {
                return Err(format!("unexpected strip-msvc-cmake argument: {a}"))
            }
            _ => paths.push(a),
        }
    }
    if !write {
        // As the Python: --write is required; the read-only report is the lint rule.
        return Err(
            "strip-msvc-cmake requires --write (`./vibeos-cli check` reports what is left)".into(),
        );
    }
    let root = std::fs::canonicalize(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    vibeos_codegen::cmake_msvc::write_cli(&root, &paths)
}

fn census(args: Vec<String>) -> Result<u8, String> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut write, mut file) = (false, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "cohab-census" => {}
            "--write" => write = true,
            "--root" => root = it.next().ok_or("--root requires a directory")?.into(),
            "--census" => file = Some(PathBuf::from(it.next().ok_or("--census requires a file")?)),
            _ => return Err(format!("unexpected cohab-census argument: {a}")),
        }
    }
    let root = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    // As the Python: a fixture --root keeps its snapshot beside it, not in tools/.
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .ok();
    let file = file.or_else(|| {
        (repo.as_deref() != Some(root.as_path())).then(|| root.join("cohab-census.txt"))
    });
    vibeos_codegen::cohab_census::cli(&root, file, write)
}
