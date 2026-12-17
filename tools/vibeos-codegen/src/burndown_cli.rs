//! Tree-maintenance commands:
//! - `tools/codegen obref-codemod [--write] [--only NtName] FILE.rs ...` scopes handle lookups.
//! - `tools/codegen pool-codemod [--write] [--only Function] FILE.rs ...` scopes tagged storage.
//! - `tools/codegen ucrt-burndown [--arch A] [--top N] [--file SRC]`: how much of
//!   ucrtbase.dll is still Microsoft's (vibeos_codegen::ucrt_burndown). A report: never
//!   writes.
//! - `tools/codegen strip-msvc-cmake --write [PATH...]`: resolve CMake's MSVC-only
//!   branches in place (vibeos_codegen::cmake_msvc), after an upstream merge.
//! - `tools/codegen cohab-census [--write] [--root DIR] [--census FILE]`: record (or diff
//!   against) tools/cohab-census.txt, every commented-out CMake source line
//!   (vibeos_codegen::cohab_census). The `cohab_census` lint is the diff half.
//! - `tools/codegen port-audit [--json|--check|--detail S|--rust|--write-doc|--sources-json]`:
//!   how much C the OS still compiles, by surface (vibeos_codegen::port_audit).
//! - `tools/codegen apply-rustc-suggestions BUILD_DIR... --lint L [--skip-crate G] [--dry-run]`:
//!   apply rustc's fixes for NOISE lints where every arch agrees
//!   (vibeos_codegen::rustc_suggestions).
//! - `tools/codegen ucrt-refset --arch A [--side S] [--out FILE]`: the Tier-2 ucrt difftest
//!   reference set (vibeos_codegen::ucrt_refset). Writes build-<arch>/libucrt_*.a.
use std::path::PathBuf;
use vibeos_codegen::ucrt_burndown::{classify, report, SPEC};

pub const NAMES: &[&str] = &[
    "ucrt-burndown",
    "strip-msvc-cmake",
    "cohab-census",
    "port-audit",
    "unsafe-census",
    "obref-codemod",
    "pool-codemod",
    "unsafe-lower",
    "trampoline",
    "apply-rustc-suggestions",
    "warning-census",
    "rank-unused-assignments",
    "extern-to-use",
    "apply-dead-assignments",
    "vendored",
    "export-census",
    "msvcrt-export-coverage",
    "win10-surface",
    "scan-sibling-drift",
    "ucrt-refset",
];

pub fn run(args: Vec<String>) -> Result<u8, String> {
    if let Some(at) = args.iter().position(|a| a == "pool-codemod") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        return vibeos_codegen::pool_codemod::cli(&root, &args[at + 1..]);
    }
    if let Some(at) = args.iter().position(|a| a == "obref-codemod") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        return vibeos_codegen::obref_codemod::cli(&root, &args[at + 1..]);
    }
    if let Some(at) = args.iter().position(|a| a == "unsafe-lower") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        return vibeos_codegen::unsafe_lower::cli(&root, &args[at + 1..]);
    }
    if let Some(at) = args.iter().position(|a| a == "trampoline") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        return vibeos_codegen::trampoline::cli(&root, &args[at + 1..]);
    }
    if let Some(at) = args.iter().position(|a| a == "unsafe-census") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        return vibeos_codegen::unsafe_census::cli(&root, &args[at + 1..]);
    }
    if args.iter().any(|a| a == "strip-msvc-cmake") {
        return strip(args);
    }
    if let Some(at) = args.iter().position(|a| a == "rank-unused-assignments") {
        let mut rest = args[at + 1..].to_vec();
        let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        if let Some(i) = rest.iter().position(|a| a == "--root") {
            root = rest.get(i + 1).ok_or("--root requires a directory")?.into();
            rest.drain(i..i + 2);
        }
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return vibeos_codegen::rank_unused::cli(&root, &rest);
    }
    if let Some(at) = args.iter().position(|a| a == "apply-dead-assignments") {
        let mut rest = args[at + 1..].to_vec();
        let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        if let Some(i) = rest.iter().position(|a| a == "--root") {
            root = rest.get(i + 1).ok_or("--root requires a directory")?.into();
            rest.drain(i..i + 2);
        }
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return vibeos_codegen::dead_assignments::cli(&root, &rest);
    }
    if let Some(at) = args.iter().position(|a| a == "extern-to-use") {
        return vibeos_codegen::extern_to_use::cli(&args[at + 1..]);
    }
    if let Some(at) = args.iter().position(|a| a == "warning-census") {
        return vibeos_codegen::warning_census::cli(&args[at + 1..]);
    }
    if let Some(at) = args.iter().position(|a| a == "apply-rustc-suggestions") {
        let mut rest = args[at + 1..].to_vec();
        let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        if let Some(i) = rest.iter().position(|a| a == "--root") {
            root = rest.get(i + 1).ok_or("--root requires a directory")?.into();
            rest.drain(i..i + 2);
        }
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return vibeos_codegen::rustc_suggestions::cli(&root, &rest);
    }
    if let Some(at) = args.iter().position(|a| a == "port-audit") {
        let mut rest = args[at + 1..].to_vec();
        let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        if let Some(i) = rest.iter().position(|a| a == "--root") {
            root = rest.get(i + 1).ok_or("--root requires a directory")?.into();
            rest.drain(i..i + 2);
        }
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return vibeos_codegen::port_audit::cli(&root, &rest);
    }
    if args.iter().any(|a| a == "cohab-census") {
        return census(args);
    }
    // Its own `--root` (default: cwd) is the tool's option, so the args pass through as-is.
    if let Some(at) = args.iter().position(|a| a == "scan-sibling-drift") {
        return Ok(vibeos_codegen::sibling_drift::cli(&args[at + 1..]));
    }
    type Cli = fn(&std::path::Path, &[String]) -> u8;
    let rooted: [(&str, Cli); 2] = [
        ("export-census", vibeos_codegen::export_census::census_cli),
        (
            "msvcrt-export-coverage",
            vibeos_codegen::export_census::coverage_cli,
        ),
    ];
    for (word, run) in rooted {
        if let Some(at) = args.iter().position(|a| a == word) {
            let mut rest = args[at + 1..].to_vec();
            let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            if let Some(i) = rest.iter().position(|a| a == "--root") {
                root = rest.get(i + 1).ok_or("--root requires a directory")?.into();
                rest.drain(i..i + 2);
            }
            let root = root
                .canonicalize()
                .map_err(|e| format!("{}: {e}", root.display()))?;
            return Ok(run(&root, &rest));
        }
    }
    // tools/codegen passes `--root <repo>` first; the command word follows it.
    if let Some(at) = args.iter().position(|a| a == "win10-surface") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return Ok(vibeos_codegen::win10_surface::cli(&root, &args[at + 1..]));
    }
    if let Some(at) = args.iter().position(|a| a == "ucrt-refset") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return Ok(vibeos_codegen::ucrt_refset::cli(&root, &args[at + 1..]));
    }
    // Last: a bare word, so no other command's argument may be routed here.
    if let Some(at) = args.iter().position(|a| a == "vendored") {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let root = root
            .canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?;
        return vibeos_codegen::vendored_cli::cli(&root, &args[at + 1..]);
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
