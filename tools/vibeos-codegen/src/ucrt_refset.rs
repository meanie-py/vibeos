//! `tools/codegen ucrt-refset --arch A [--side S] [--out FILE]`: the Tier-2 ucrt difftest
//! REFERENCE SET, ported from tools/ucrt_tier2_refset.py.
//!
//! Tier 1 (`sdk/lib/rust/ucrt-difftest`) grades our Rust against the genuine UCRT C on the
//! HOST, and reaches only TUs that include nothing but public UCRT headers: everything
//! interesting includes `corecrt_internal.h`, hence <windows.h>, and the host's `long` is 64
//! bits where Windows' is 32. Tier 2 grades IN THE GUEST:
//!
//! ```text
//! test exe = [ ucrt objects, exports renamed ref_* ]  <- genuine Microsoft C
//!          + [ ucrtbase import lib ]                  <- OUR shipping DLL
//! ```
//!
//! Two properties are load-bearing: `llvm-objcopy --redefine-syms` renames UNDEFINED
//! references as well as definitions, so the reference set calls its own renamed copies;
//! and only EXPORTS are renamed, so internals resolve among the privately linked objects.
//!
//! The tree no longer holds Microsoft's C (the takeover deleted `sdk/lib/ucrt`), so the
//! objects are compiled from Tier 1's `REFERENCE_REV` in a tree of their own, with that
//! rev's own CMake flags, and the object list is ucrtbase's LINK LINE there, never a glob.
//! Local compile only: this source never goes to any model.
//!
//! Sides: `ucrt` (genuine C -> `ref_*`, the default), `msvcrt-rust` (our msvcrt Rust bodies
//! -> `rust_*`, a third side for "is our existing body UCRT-correct?"), and `ucrt-internals`
//! (our ucrtbase Rust, only for the internals the reference set calls but a takeover
//! deleted). The two Rust archives are built here from the cells' own crate and RUSTFLAGS:
//! since the cargo-cell cutover nothing else produces them. Every failure is an error,
//! never a degraded reference set.
use crate::export_census::parse_spec;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

type R<T> = Result<T, String>;

const SPEC: &str = "dll/win32/ucrtbase/ucrtbase.spec";
/// Object directory of the `ucrt` target, the genuine Microsoft C. Objects outside it on
/// ucrtbase's link line (spec2def stubs, every .a) are ours and deliberately excluded.
const UCRT_OBJ_MARKER: &str = "CMakeFiles/ucrt.dir/";
/// The cell whose body is msvcrt's Rust. Renamed `rust_*`, that body is the harness's third
/// side ("is our msvcrt body UCRT-correct?"); it is kept OFF ucrtbase's link line on purpose
/// (MSVCRT semantics, _MSVCR_VER 0, would silently replace UCRT's 140).
const MSVCRT_CELL: &str = "msvcrt-cargo";
/// The cell whose body is ucrtbase.dll's Rust, for the reference side's MISSING INTERNALS.
const UCRTBASE_CELL: &str = "ucrtbase-cargo";
/// COFF/linker bookkeeping, not code: renaming these breaks the object.
const BOOKKEEPING: &[&str] = &[".refptr.", "@feat.", ".weak.", "__imp_"];
/// Non-exported internals tools/payloads/ucrtdiff/ucrtdiff.c calls by plain name.
const HARNESS_INTERNALS: &[&str] = &["__acrt_initialize"];
const IMAGE_SYM_CLASS_EXTERNAL: u8 = 2;
const IMAGE_SCN_LNK_NRELOC_OVFL: u32 = 0x0100_0000;

/// Pinned llvm-mingw tool, else PATH. Hard-fails rather than silently skipping a step.
fn tool(root: &Path, name: &str) -> R<PathBuf> {
    let pinned = root.join(".build-tools/llvm-mingw/bin").join(name);
    if pinned.is_file() {
        return Ok(pinned);
    }
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|d| d.join(name))
        .find(|c| c.is_file())
        .ok_or_else(|| {
            format!(
                "{name} not found (looked in {} and on PATH). The reference set cannot be \
                 built without it; refusing to emit a partial one.",
                pinned.display()
            )
        })
}

fn run(cmd: &mut Command, what: &str, limit: usize) -> R<String> {
    let out = cmd.output().map_err(|e| format!("{what}: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{what}: {}", clip(err.trim(), limit)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn clip(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

fn stem(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn parent(p: &Path) -> PathBuf {
    p.parent().map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn redefine(objcopy: &Path, map: &Path, src: &Path, dst: &Path) -> R<()> {
    let out = Command::new(objcopy)
        .arg(format!("--redefine-syms={}", map.display()))
        .arg(src)
        .arg(dst)
        .output()
        .map_err(|e| format!("llvm-objcopy failed on {}: {e}", src.display()))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("llvm-objcopy failed on {}: {}", src.display(), clip(err.trim(), 500)));
    }
    Ok(())
}

fn write_map(path: &Path, rules: &[(String, String)]) -> R<()> {
    let text: String = rules.iter().map(|(a, b)| format!("{a} {b}\n")).collect();
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Where the reference revision is pinned: Tier 1's build script, so both tiers grade
/// against the SAME Microsoft C and a bump moves both at once.
const REFERENCE_PIN: &str = "sdk/lib/rust/ucrt-difftest/build.rs";

/// `REFERENCE_REV` read out of Tier 1's build script. Restating the hash here is how the
/// two tiers would drift apart without anyone noticing.
fn reference_rev(root: &Path) -> R<String> {
    let text = std::fs::read_to_string(root.join(REFERENCE_PIN)).map_err(|e| format!("{REFERENCE_PIN}: {e}"))?;
    text.lines()
        .find_map(|l| {
            let rest = l.trim().strip_prefix("const REFERENCE_REV: &str = \"")?;
            rest.strip_suffix("\";").map(str::to_owned)
        })
        .filter(|r| r.len() == 40 && r.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| format!("no `const REFERENCE_REV: &str = \"<40-hex>\";` line in {REFERENCE_PIN}"))
}

/// Upstream ReactOS fixes laid over the pinned reference, each a whole file taken from the
/// commit that fixed it. Not a fallback to another rev: each is named here, and applies only
/// over the exact bytes that commit fixed, or the run fails.
///
/// 6c5d21c83d0 (Timo Kreuzer, "[UCRT] Adjust flags in __acrt_MultiByteToWideChar /
/// __acrt_WideCharToMultiByte") postdates the pin. Without it the reference's wrappers pass
/// MB_PRECOMPOSED through for CP_UTF8, which Windows rejects (ERROR_INVALID_FLAGS), so
/// initctype's LCMapStringA/GetStringTypeA failed and LC_CTYPE never took a UTF-8 locale:
/// 11 locale rows graded the shipping DLL against a ReactOS shim bug Microsoft's UCRT lacks.
/// The files moved from ucrt_reactos/ to ucrt/ before that commit, hence two paths.
struct ReferenceFix {
    /// Path in the pinned tree.
    dest: &'static str,
    /// The fixing commit, full hash.
    rev: &'static str,
    /// The file's path at `rev`.
    src: &'static str,
}
const REFERENCE_FIXES: &[ReferenceFix] = &[
    ReferenceFix {
        dest: "sdk/lib/ucrt_reactos/locale/MultiByteToWideChar.c",
        rev: "6c5d21c83d0f362a65f5504f9b12abf18e237e17",
        src: "sdk/lib/ucrt/locale/MultiByteToWideChar.c",
    },
    ReferenceFix {
        dest: "sdk/lib/ucrt_reactos/locale/WideCharToMultiByte.c",
        rev: "6c5d21c83d0f362a65f5504f9b12abf18e237e17",
        src: "sdk/lib/ucrt/locale/WideCharToMultiByte.c",
    },
];

fn git_blob(root: &Path, spec: &str) -> R<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "blob", spec])
        .output()
        .map_err(|e| format!("git cat-file {spec}: {e}"))?;
    if !out.status.success() {
        return Err(format!("git cat-file blob {spec}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

/// Lay `fixes` over the reference tree for `pin`. Idempotent: a file already fixed is left
/// alone; one holding the pin's bytes is replaced; anything else fails, as does a fix whose
/// parent's file is not byte-identical to the pin's (it would not fix what the pin has).
fn apply_reference_fixes(root: &Path, tree: &Path, pin: &str, fixes: &[ReferenceFix]) -> R<()> {
    for f in fixes {
        let pinned = git_blob(root, &format!("{pin}:{}", f.dest))?;
        let parent = git_blob(root, &format!("{}^:{}", f.rev, f.src))?;
        if parent != pinned {
            return Err(format!(
                "reference fix {} -> {}: the pin's file is not what {} fixed ({}^:{} differs); \
                 re-derive the fix for this pin",
                f.src, f.dest, f.rev, f.rev, f.src
            ));
        }
        let fixed = git_blob(root, &format!("{}:{}", f.rev, f.src))?;
        let path = tree.join(f.dest);
        let now = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if now == fixed {
            continue;
        }
        if now != pinned {
            return Err(format!(
                "{}: neither the pinned bytes nor {}'s fix -- the reference tree was edited",
                path.display(),
                f.rev
            ));
        }
        let tmp = path.with_extension("fix-new");
        std::fs::write(&tmp, &fixed).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// The reference revision as a source tree of its own: `.cache/ucrt-ref/<rev>/`, `git
/// archive` of the whole rev plus an empty `git init` (the rev's canon-run.sh needs a
/// toplevel). NOT a `git worktree`: fleet tools enumerate those as lanes. Extracted once,
/// atomically, and never written by anything but this tool's configure and ninja runs.
fn reference_tree(root: &Path, rev: &str) -> R<PathBuf> {
    let tree = root.join(".cache/ucrt-ref").join(rev);
    if !tree.join("CMakeLists.txt").is_file() {
        let tmp = root.join(".cache/ucrt-ref").join(format!(".{rev}.{}", std::process::id()));
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        }
        std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        let st = Command::new("bash")
            .arg("-c")
            .arg("set -o pipefail; git -C \"$1\" archive --format=tar \"$2\" | tar -x -C \"$3\"")
            .args(["sh"])
            .arg(root)
            .arg(rev)
            .arg(&tmp)
            .status()
            .map_err(|e| format!("git archive {rev}: {e}"))?;
        if !st.success() {
            return Err(format!("git archive {rev} | tar failed (is the rev in this clone's history?)"));
        }
        run(Command::new("git").args(["init", "-q"]).current_dir(&tmp), "git init in the reference tree", 500)?;
        if std::fs::rename(&tmp, &tree).is_err() {
            // A concurrent run won the race; its tree is the same bytes.
            let _ = std::fs::remove_dir_all(&tmp);
            if !tree.join("CMakeLists.txt").is_file() {
                return Err(format!("could not move the extracted reference tree to {}", tree.display()));
            }
        }
    }
    apply_reference_fixes(root, &tree, rev, REFERENCE_FIXES)?;
    // The pinned toolchain, by ABSOLUTE link (a relative one dangles under the canonical mount).
    let ours = root.join(".build-tools/llvm-mingw");
    let target = std::fs::canonicalize(&ours)
        .map_err(|e| format!("{}: {e} -- the pinned llvm-mingw is missing from this worktree", ours.display()))?;
    let link = tree.join(".build-tools/llvm-mingw");
    if std::fs::canonicalize(&link).ok().as_deref() != Some(target.as_path()) {
        std::fs::create_dir_all(parent(&link)).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).map_err(|e| format!("{}: {e}", link.display()))?;
    }
    // The rev's compile rules run every compile through `.cache/host-jobs/host-jobs`; give it
    // THIS tree's broker client, so the reference compiles are admitted like any other.
    let hj = vibeos_build::cargo_orchestrate::ensure_host_jobs(root).map_err(|e| format!("host-jobs: {e}"))?;
    let dst = tree.join(".cache/host-jobs/host-jobs");
    if std::fs::read(&hj).ok() != std::fs::read(&dst).ok() {
        std::fs::create_dir_all(parent(&dst)).map_err(|e| e.to_string())?;
        let tmp = dst.with_extension("new");
        std::fs::copy(&hj, &tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    }
    Ok(tree)
}

/// Run `args` inside `dir` of the reference tree under ITS canon-run.sh (the rev's own
/// canonical-path mount), returning stdout; stderr+stdout tail on failure.
fn in_reference(tree: &Path, dir: &Path, args: &[&str], what: &str) -> R<String> {
    let out = Command::new("bash")
        .arg(tree.join("tools/canon-run.sh"))
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("{what}: {e}"))?;
    if !out.status.success() {
        let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return Err(format!("{what} (exit {}):\n{}", out.status.code().unwrap_or(-1), tail(&all, 40)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn tail(s: &str, lines: usize) -> String {
    let v: Vec<&str> = s.lines().collect();
    v[v.len().saturating_sub(lines)..].join("\n")
}

/// The genuine Microsoft C objects, compiled from the reference revision with exactly the
/// flags that rev's build gave ucrtbase. The object list is ucrtbase's LINK LINE there, never
/// a glob (`ucrt.dir` can hold objects of files `ucrt_reactos` replaced). Only those objects
/// are built, never the tree. A family that does not compile fails the run BY NAME.
fn reference_objects(root: &Path, arch: &str) -> R<(String, Vec<PathBuf>)> {
    let rev = reference_rev(root)?;
    let tree = reference_tree(root, &rev)?;
    let build = tree.join(format!("build-{arch}"));
    if !build.join("build.ninja").is_file() {
        std::fs::create_dir_all(&build).map_err(|e| format!("{}: {e}", build.display()))?;
        in_reference(
            &tree,
            &build,
            &[
                "cmake",
                "-G",
                "Ninja",
                "-DCMAKE_TOOLCHAIN_FILE=/tmp/vibeos/toolchain-llvm-mingw.cmake",
                &format!("-DARCH:STRING={arch}"),
                "-DCMAKE_BUILD_TYPE=Debug",
                "/tmp/vibeos",
            ],
            &format!("configuring the reference revision {} for {arch}", &rev[..12]),
        )?;
    }
    let line = in_reference(&tree, &build, &["ninja", "-t", "commands", "ucrtbase"], "ninja -t commands ucrtbase")?;
    let line = line.lines().rfind(|l| !l.trim().is_empty()).unwrap_or_default().to_owned();
    let mut rel = Vec::new();
    let mut seen = BTreeSet::new();
    for tok in line.split_whitespace() {
        if tok.ends_with(".obj") && tok.contains(UCRT_OBJ_MARKER) && seen.insert(tok.to_owned()) {
            rel.push(tok.to_owned());
        }
    }
    if rel.is_empty() {
        return Err(format!(
            "no {UCRT_OBJ_MARKER} objects on ucrtbase's link line at {} ({arch}) -- the reference \
             revision's layout is not what this tool expects",
            &rev[..12]
        ));
    }
    let jobs = std::thread::available_parallelism().map_or(4, |n| n.get()).to_string();
    let mut args = vec!["ninja", "-k", "0", "-j", jobs.as_str()];
    args.extend(rel.iter().map(String::as_str));
    if let Err(e) = in_reference(&tree, &build, &args, "compiling the reference objects") {
        // Name every family that failed: `CMakeFiles/ucrt.dir/<family>/<file>.obj`.
        let mut failed = BTreeMap::<String, Vec<String>>::new();
        for l in e.lines().filter_map(|l| l.strip_prefix("FAILED: ")) {
            let obj = l.split_whitespace().next().unwrap_or(l);
            let after = obj.split(UCRT_OBJ_MARKER).nth(1).unwrap_or(obj);
            let mut parts = after.rsplitn(2, '/');
            let file = parts.next().unwrap_or(after).to_owned();
            let family = parts.next().unwrap_or("(top)").to_owned();
            failed.entry(family).or_default().push(file);
        }
        let named: Vec<String> = failed.iter().map(|(f, v)| format!("  {f}: {}", v.join(", "))).collect();
        return Err(format!(
            "the reference C did not compile for {arch} -- these families would be absent from \
             the reference set, so nothing is emitted:\n{}\n{}",
            if named.is_empty() { "  (no FAILED: lines; see below)".to_owned() } else { named.join("\n") },
            e
        ));
    }
    let objs: Vec<PathBuf> = rel.iter().map(|r| build.join(r)).collect();
    if let Some(missing) = objs.iter().find(|p| !p.is_file()) {
        return Err(format!("ninja succeeded but {} is not on disk", missing.display()));
    }
    Ok((rev, objs))
}

/// The cell that links `dll` names its body staticlib (`.rust_staticlib("X")`) and, per
/// arch, the RUSTFLAGS the body is built with (`body_rustflags`). Both are read from the
/// cell's build.rs, so this archive is built the way the shipping DLL's body is, and the two
/// cannot drift.
fn cell_body(root: &Path, cell: &str, arch: &str) -> R<(String, Option<String>)> {
    let path = root.join("sdk/lib/rust").join(cell).join("build.rs");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let quoted = |s: &str| -> Option<String> {
        let a = s.find('"')? + 1;
        let b = a + s[a..].find('"')?;
        Some(s[a..b].to_owned())
    };
    let krate = text
        .lines()
        .find_map(|l| l.split(".rust_staticlib(").nth(1).and_then(quoted))
        .ok_or_else(|| format!("{}: no `.rust_staticlib(\"...\")`", path.display()))?;
    let cargo_arch = match arch {
        "i386" => "x86",
        "amd64" => "x86_64",
        _ => "aarch64",
    };
    let start = text
        .find("let body_rustflags = match")
        .ok_or_else(|| format!("{}: no `let body_rustflags = match` block", path.display()))?;
    let block = &text[start..start + text[start..].find("};").unwrap_or(text.len() - start)];
    let mut flags = None;
    let mut found = false;
    for l in block.lines().map(str::trim) {
        let arm = l.starts_with(&format!("\"{cargo_arch}\" =>")) || (!found && l.starts_with("_ =>"));
        if arm {
            found = true;
            flags = if l.contains("None") {
                None
            } else {
                Some(quoted(l.split("=>").nth(1).unwrap_or_default()).ok_or_else(|| {
                    format!("{}: cannot read the body_rustflags arm `{l}`", path.display())
                })?)
            };
            if !l.starts_with("_ =>") {
                break;
            }
        }
    }
    if !found {
        return Err(format!("{}: body_rustflags has no arm for {cargo_arch} and no `_ =>`", path.display()));
    }
    Ok((krate, flags))
}

/// Build `cell`'s body staticlib for the harness, exactly as reactos-link builds it on the
/// user-mode path: outer-compiler env scrubbed, cwd in build-<arch> (so the workspace
/// `.cargo/config.toml` does not apply), `--release`, the cell's RUSTFLAGS. Its own target
/// dir, so cargo keeps it current and nothing shares the cell's. Since the cargo-cell cutover
/// nothing else produces this archive, and a copy left over from before it is stale.
fn cell_staticlib(root: &Path, arch: &str, cell: &str) -> R<PathBuf> {
    let (krate, flags) = cell_body(root, cell, arch)?;
    let triple = match arch {
        "i386" => "i686-pc-windows-gnu",
        "amd64" => "x86_64-pc-windows-gnu",
        _ => "aarch64-pc-windows-gnullvm",
    };
    let build = root.join(format!("build-{arch}"));
    if !build.is_dir() {
        return Err(format!("{} does not exist -- fix: ./vibeos-cli build --arch {arch}", build.display()));
    }
    let target_dir = build.join("ucrtdiff-rust").join(&krate);
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "--release", "--target", triple, "-p", &krate, "--manifest-path"])
        .arg(root.join("sdk/lib/rust/Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target_dir)
        .current_dir(&build);
    for v in [
        "RUSTC",
        "RUSTC_WORKSPACE_WRAPPER",
        "RUSTDOC",
        "RUSTUP_TOOLCHAIN",
        "CARGO",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_TARGET",
        "CARGO_BUILD_RUSTFLAGS",
        "CARGO_BUILD_RUSTC",
        "CARGO_UNSTABLE_BUILD_STD",
        "CARGO_UNSTABLE_BUILD_STD_FEATURES",
        "CARGO_INCREMENTAL",
    ] {
        cmd.env_remove(v);
    }
    if let Some(f) = &flags {
        cmd.env("RUSTFLAGS", f);
    }
    let out = cmd.output().map_err(|e| format!("cargo build -p {krate}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo build -p {krate} ({triple}) failed:\n{}",
            tail(&String::from_utf8_lossy(&out.stderr), 40)
        ));
    }
    let lib = target_dir.join(triple).join("release").join(format!("lib{}.a", krate.replace('-', "_")));
    if !lib.is_file() {
        return Err(format!("cargo built {krate} but {} is not there", lib.display()));
    }
    Ok(lib)
}

/// Every globally defined symbol across the objects.
fn defined_symbols(root: &Path, objs: &[PathBuf]) -> R<BTreeSet<String>> {
    let text = run(
        Command::new(tool(root, "llvm-nm")?).arg("--defined-only").args(objs),
        "llvm-nm failed over the ucrt objects",
        1000,
    )?;
    Ok(text
        .lines()
        .filter_map(|l| l.split_whitespace().nth(2).map(str::to_owned))
        .collect())
}

/// Every symbol the objects reference but do not themselves define.
fn undefined_symbols(root: &Path, objs: &[PathBuf]) -> R<BTreeSet<String>> {
    let text = run(
        Command::new(tool(root, "llvm-nm")?).arg("--undefined-only").args(objs),
        "llvm-nm --undefined-only failed",
        1000,
    )?;
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && matches!(parts[parts.len() - 2], "U" | "w" | "v") {
            out.insert(parts[parts.len() - 1].to_owned());
        }
    }
    let defined = defined_symbols(root, objs)?;
    Ok(out.difference(&defined).cloned().collect())
}

fn exports(root: &Path, arch: &str) -> R<BTreeSet<String>> {
    Ok(parse_spec(&root.join(SPEC), arch)?.into_keys().collect())
}

/// (from, to) for every export genuine C actually DEFINES, decoration settled ONCE per arch.
/// i386 decorates cdecl with `_` and the others do not, and the two conventions OVERLAP
/// (`tolower` and `_tolower` are both exports): probing per symbol hands `_tolower` to export
/// `tolower` on amd64, stealing one body and leaving the other unrenamed. Counting which
/// convention the objects use, then applying only that one, cannot collide.
fn rename_rules(root: &Path, arch: &str, defined: &BTreeSet<String>, prefix: &str) -> R<Vec<(String, String)>> {
    let exports = exports(root, arch)?;
    if exports.is_empty() {
        return Err(format!("{} declares no exports for {arch}", root.join(SPEC).display()));
    }
    let n_under = exports.iter().filter(|e| defined.contains(&format!("_{e}"))).count();
    let n_plain = exports.iter().filter(|e| defined.contains(*e)).count();
    if n_under.max(n_plain) == 0 {
        return Err(format!(
            "not one of the {} {arch} exports is defined by the ucrt objects -- the object set \
             is wrong; refusing to emit an empty reference set",
            exports.len()
        ));
    }
    let dec = if n_under > n_plain { "_" } else { "" };
    let rules: Vec<(String, String)> = exports
        .iter()
        .filter(|e| defined.contains(&format!("{dec}{e}")))
        .map(|e| (format!("{dec}{e}"), format!("{dec}{prefix}{e}")))
        .collect();
    // A rename map: objcopy would silently apply whichever duplicate rule it read last.
    let mut counts = BTreeMap::<&str, usize>::new();
    for (a, _) in &rules {
        *counts.entry(a).or_default() += 1;
    }
    let dupes: Vec<&str> = counts.iter().filter(|(_, n)| **n > 1).map(|(a, _)| *a).take(10).collect();
    if !dupes.is_empty() {
        return Err(format!("{arch}: rename map is ambiguous, symbols claimed twice: {dupes:?}"));
    }
    Ok(rules)
}

fn build_refset(root: &Path, arch: &str, out: &Path) -> R<(usize, usize)> {
    let (rev, objs) = reference_objects(root, arch)?;
    let rules = rename_rules(root, arch, &defined_symbols(root, &objs)?, "ref_")?;
    let (objcopy, ar) = (tool(root, "llvm-objcopy")?, tool(root, "llvm-ar")?);
    let work = parent(out).join(format!(".{}-objs", stem(out)));
    if work.exists() {
        std::fs::remove_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    }
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let map = work.join("redefine.txt");
    write_map(&map, &rules)?;
    let mut renamed = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        // Index-prefixed: link order survives, and same-named objects from different source
        // directories cannot collide in one flat directory.
        let dst = work.join(format!("{i:04}_{}", o.file_name().unwrap().to_string_lossy()));
        redefine(&objcopy, &map, o, &dst)?;
        renamed.push(dst);
    }
    std::fs::create_dir_all(parent(out)).map_err(|e| e.to_string())?;
    if out.exists() {
        std::fs::remove_file(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    run(
        Command::new(ar).arg("crs").arg(out).args(&renamed),
        &format!("llvm-ar failed building {}", out.display()),
        500,
    )?;
    write_manifests(root, arch, &rev, &objs, &rules, out)?;
    Ok((objs.len(), rules.len()))
}

/// Strip the one leading `_` i386 cdecl decoration, when the export set says it is there.
fn undecorated<'a>(sym: &'a str, dec: &str) -> &'a str {
    sym.strip_prefix(dec).unwrap_or(sym)
}

/// `<out>.exports`: every export the reference GRADES, with the source file (relative to the
/// ucrt tree, `convert/strtox`) that defines it -- the case generator's input, so it never
/// consults the burn-down (empty by design once the takeover finished). `<out>.ungraded`:
/// every export the reference does NOT define, i.e. that Tier 2 cannot grade. Both are
/// printed in summary here so a shrinking case list is visible in the run's own output.
fn write_manifests(
    root: &Path,
    arch: &str,
    rev: &str,
    objs: &[PathBuf],
    rules: &[(String, String)],
    out: &Path,
) -> R<()> {
    let text = run(
        Command::new(tool(root, "llvm-nm")?).args(["--defined-only", "-A"]).args(objs),
        "llvm-nm -A over the reference objects",
        1000,
    )?;
    let marker = format!("/{UCRT_OBJ_MARKER}");
    let mut file_of = BTreeMap::<String, String>::new();
    for line in text.lines() {
        // `<path>: <addr> <T> <sym>` -- the path has no spaces (the build dir does not).
        let Some((path, rest)) = line.split_once(": ") else { continue };
        let Some(sym) = rest.split_whitespace().nth(2) else { continue };
        let Some(rel) = path.split(marker.as_str()).nth(1) else { continue };
        file_of.entry(sym.to_owned()).or_insert_with(|| rel.trim_end_matches(".obj").to_owned());
    }
    let dec = if rules.first().is_some_and(|(a, b)| b.starts_with("_ref_") && a.starts_with('_')) { "_" } else { "" };
    let mut graded = String::new();
    let mut have = BTreeSet::new();
    for (from, _) in rules {
        let file = file_of.get(from).ok_or_else(|| format!("{from}: renamed but no reference object defines it"))?;
        let e = undecorated(from, dec);
        have.insert(e.to_owned());
        graded.push_str(&format!("{e}\t{file}\n"));
    }
    let ungraded: Vec<String> = exports(root, arch)?.into_iter().filter(|e| !have.contains(e)).collect();
    let head = format!(
        "# ucrt Tier 2, {arch}: reference = Microsoft's UCRT C at {rev} ({REFERENCE_PIN}).\n"
    );
    let graded_path = out.with_extension("exports");
    let ungraded_path = out.with_extension("ungraded");
    std::fs::write(&graded_path, format!("{head}# export\tsource file (sdk/lib/ucrt at that rev)\n{graded}"))
        .map_err(|e| format!("{}: {e}", graded_path.display()))?;
    std::fs::write(
        &ungraded_path,
        format!(
            "{head}# ucrtbase.spec exports the reference does not define: NOT graded by Tier 2.\n{}",
            ungraded.iter().map(|e| format!("{e}\n")).collect::<String>()
        ),
    )
    .map_err(|e| format!("{}: {e}", ungraded_path.display()))?;
    println!(
        "ucrt-tier2-refset {arch}: reference {} defines {} of ucrtbase's exports; {} are \
         UNGRADED by Tier 2 (listed in {}):",
        &rev[..12],
        have.len(),
        ungraded.len(),
        ungraded_path.display()
    );
    for chunk in ungraded.chunks(8) {
        println!("  {}", chunk.join(" "));
    }
    Ok(())
}

fn build_rustset(root: &Path, arch: &str, out: &Path) -> R<(usize, usize)> {
    let src = cell_staticlib(root, arch, MSVCRT_CELL)?;
    let mine = defined_symbols(root, std::slice::from_ref(&src))?;
    let mut rules = rename_rules(root, arch, &mine, "rust_")?;
    // The two private sides must share NOTHING. Where internals coincide
    // (`__invoke_matherr`, `__p___mb_cur_max`) the link silently keeps ONE under
    // --allow-multiple-definition, and the oracle grades our code against itself. Rename
    // every collision on the RUST side, so Microsoft's objects stay untouched.
    let reference = parent(out).join("libucrt_ref.a");
    if reference.is_file() {
        let claimed: BTreeSet<&str> = rules.iter().map(|(a, _)| a.as_str()).collect();
        let theirs = defined_symbols(root, std::slice::from_ref(&reference))?;
        let collisions: Vec<String> = mine
            .intersection(&theirs)
            .filter(|c| !claimed.contains(c.as_str()))
            .filter(|c| !c.starts_with(".refptr.") && !c.starts_with("@feat."))
            .cloned()
            .collect();
        for c in collisions {
            let to = format!("rust_collide_{}", c.trim_start_matches('_'));
            rules.push((c, to));
        }
    }
    let objcopy = tool(root, "llvm-objcopy")?;
    std::fs::create_dir_all(parent(out)).map_err(|e| e.to_string())?;
    let map = parent(out).join(format!(".{}-redefine.txt", stem(out)));
    write_map(&map, &rules)?;
    if out.exists() {
        std::fs::remove_file(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    redefine(&objcopy, &map, &src, out)?;
    Ok((1, rules.len()))
}

fn u16_at(b: &[u8], at: usize) -> R<u16> {
    b.get(at..at + 2).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or_else(|| "truncated COFF member".into())
}
fn u32_at(b: &[u8], at: usize) -> R<u32> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| "truncated COFF member".into())
}

/// Make every EXTERNAL definition of `names` in the archive's COFF members answer nothing, so
/// each reference (in the same object too) binds to whoever else defines it; then rebuild the
/// index. Not by turning the definition undefined in place: Rust puts each function in its
/// own COMDAT section LED by that symbol, and a leaderless COMDAT is a link error. So the old
/// entry keeps leading its section under a dead name, a NEW undefined symbol takes the real
/// name, and every relocation naming the old entry is pointed at the new one. Refuses
/// anything it does not fully understand rather than writing a half-patched archive.
fn undefine_symbols(root: &Path, archive: &Path, names: &BTreeSet<String>) -> R<()> {
    let data = std::fs::read(archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    if !data.starts_with(b"!<arch>\n") {
        return Err(format!("{}: not an ar archive", archive.display()));
    }
    let mut out = b"!<arch>\n".to_vec();
    let (mut patched, mut pos) = (0usize, 8usize);
    while pos + 60 <= data.len() {
        let mut hdr = data[pos..pos + 60].to_vec();
        let size: usize = String::from_utf8_lossy(&hdr[48..58])
            .trim()
            .parse()
            .map_err(|e| format!("{}: bad member size: {e}", archive.display()))?;
        let name = String::from_utf8_lossy(&hdr[0..16]).trim().to_owned();
        let end = (pos + 60 + size).min(data.len());
        let mut body = data[pos + 60..end].to_vec();
        if name == "/" || name == "/SYM64/" {
            // The old index: its offsets die with the resize. llvm-ranlib rebuilds it.
            pos += 60 + size + (size & 1);
            continue;
        }
        if name != "//" && size >= 20 {
            let (b, n) = undefine_in_coff(&body, names, archive)?;
            body = b;
            patched += n;
            hdr[48..58].copy_from_slice(format!("{:<10}", body.len()).as_bytes());
        }
        out.extend_from_slice(&hdr);
        out.extend_from_slice(&body);
        if body.len() & 1 == 1 {
            out.push(b'\n');
        }
        pos += 60 + size + (size & 1);
    }
    std::fs::write(archive, &out).map_err(|e| format!("{}: {e}", archive.display()))?;
    run(
        Command::new(tool(root, "llvm-ranlib")?).arg(archive),
        &format!("llvm-ranlib failed on {}", archive.display()),
        500,
    )?;
    if patched == 0 {
        return Err(format!("{}: none of {} deferred symbols found to undefine", archive.display(), names.len()));
    }
    Ok(())
}

fn undefine_in_coff(obj: &[u8], names: &BTreeSet<String>, archive: &Path) -> R<(Vec<u8>, usize)> {
    let a = archive.display();
    let (machine, nsec) = (u16_at(obj, 0)?, u16_at(obj, 2)?);
    if machine == 0 && nsec == 0xFFFF {
        return Err(format!("{a}: bigobj member; _undefine_symbols does not handle it"));
    }
    let (symtab, nsyms) = (u32_at(obj, 8)? as usize, u32_at(obj, 12)? as usize);
    let opt_size = u16_at(obj, 16)? as usize;
    if symtab == 0 || nsyms == 0 {
        return Ok((obj.to_vec(), 0));
    }
    let strtab = symtab + nsyms * 18;
    let strtab_size = u32_at(obj, strtab)? as usize;
    if strtab + strtab_size != obj.len() {
        return Err(format!("{a}: a COFF member has data after its string table; refusing"));
    }
    let sym_name = |rec: usize| -> String {
        let raw = &obj[rec..rec + 8];
        if raw[..4] == [0, 0, 0, 0] {
            let soff = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
            let start = strtab + soff;
            let end = obj[start..].iter().position(|&c| c == 0).map_or(obj.len(), |n| start + n);
            return String::from_utf8_lossy(&obj[start..end]).into_owned();
        }
        let len = raw.iter().rposition(|&c| c != 0).map_or(0, |n| n + 1);
        String::from_utf8_lossy(&raw[..len]).into_owned()
    };
    let mut retarget = BTreeMap::<u32, u32>::new();
    let (mut new_syms, mut new_strs) = (Vec::new(), Vec::new());
    let mut body = obj[..strtab].to_vec();
    let mut i = 0usize;
    while i < nsyms {
        let rec = symtab + i * 18;
        let secnum = i16::from_le_bytes([obj[rec + 12], obj[rec + 13]]);
        let typ = u16_at(obj, rec + 14)?;
        let (sclass, naux) = (obj[rec + 16], obj[rec + 17] as usize);
        let name = sym_name(rec);
        if names.contains(&name) && sclass == IMAGE_SYM_CLASS_EXTERNAL && secnum > 0 {
            // Old entry: renamed dead, still defines (and leads) its section.
            body[rec..rec + 4].copy_from_slice(&0u32.to_le_bytes());
            body[rec + 4..rec + 8].copy_from_slice(&((strtab_size + new_strs.len()) as u32).to_le_bytes());
            new_strs.extend_from_slice(format!("__ucrtdiff_deferred_{name}").as_bytes());
            new_strs.push(0);
            // New entry: the real name, undefined.
            retarget.insert(i as u32, (nsyms + retarget.len()) as u32);
            new_syms.extend_from_slice(&obj[rec..rec + 8]);
            new_syms.extend_from_slice(&0u32.to_le_bytes());
            new_syms.extend_from_slice(&0i16.to_le_bytes());
            new_syms.extend_from_slice(&typ.to_le_bytes());
            new_syms.push(IMAGE_SYM_CLASS_EXTERNAL);
            new_syms.push(0);
        }
        i += 1 + naux;
    }
    if retarget.is_empty() {
        return Ok((obj.to_vec(), 0));
    }
    for s in 0..nsec as usize {
        let sh = 20 + opt_size + s * 40;
        let raw_ptr = u32_at(obj, sh + 20)? as usize;
        let reloc_ptr = u32_at(obj, sh + 24)? as usize;
        let mut nreloc = u16_at(obj, sh + 32)? as usize;
        let chars = u32_at(obj, sh + 36)?;
        if reloc_ptr >= symtab || raw_ptr >= symtab {
            return Err(format!("{a}: section data after the symbol table; refusing"));
        }
        let mut first = 0;
        if chars & IMAGE_SCN_LNK_NRELOC_OVFL != 0 {
            nreloc = u32_at(obj, reloc_ptr)? as usize;
            first = 1;
        }
        for r in first..nreloc {
            let at = reloc_ptr + r * 10 + 4;
            if let Some(to) = retarget.get(&u32_at(obj, at)?) {
                body[at..at + 4].copy_from_slice(&to.to_le_bytes());
            }
        }
    }
    body[12..16].copy_from_slice(&((nsyms + retarget.len()) as u32).to_le_bytes());
    let n = retarget.len();
    body.extend_from_slice(&new_syms);
    body.extend_from_slice(&((strtab_size + new_strs.len()) as u32).to_le_bytes());
    body.extend_from_slice(&obj[strtab + 4..]);
    body.extend_from_slice(&new_strs);
    Ok((body, n))
}

fn bookkeeping(sym: &str) -> bool {
    BOOKKEEPING.iter().any(|p| sym.starts_with(p)) || sym.starts_with('$')
}

/// Our Rust's copies of the INTERNALS the reference set calls but no longer has: a takeover
/// deletes a Microsoft file whose internals other Microsoft files still call. The reference
/// side gets ONLY those from our archive; everything else it defines is renamed `ours_*`, and
/// every export it calls is pointed at the reference instance's `ref_*` copy where
/// Microsoft's C defines one, so our internals run inside the reference CRT instance.
fn build_internals_set(root: &Path, arch: &str, out: &Path) -> R<(usize, usize)> {
    let src = cell_staticlib(root, arch, UCRTBASE_CELL)?;
    let reference = parent(out).join("libucrt_ref.a");
    if !reference.is_file() {
        return Err(format!("{} not found -- build the ucrt side first", reference.display()));
    }
    let one = |p: &PathBuf| std::slice::from_ref(p).to_vec();
    let ref_defined = defined_symbols(root, &one(&reference))?;
    let needed_by_ref = undefined_symbols(root, &one(&reference))?;
    let rust_defined = defined_symbols(root, &one(&src))?;
    let rust_undefined = undefined_symbols(root, &one(&src))?;

    // Exports the reference set defines as `ref_*`, read back out of it.
    let mut ref_exports: BTreeSet<String> =
        ref_defined.iter().filter_map(|d| d.strip_prefix("ref_").map(str::to_owned)).collect();
    ref_exports.extend(ref_defined.iter().filter_map(|d| d.strip_prefix("_ref_").map(|s| format!("_{s}"))));

    // Function EXPORTS stay out even when the reference set calls them by plain name: the
    // import library resolves those to the shipping DLL. DATA exports are the exception --
    // the import library carries only their `__imp_` slot.
    let exports = exports(root, arch)?;
    let spec_text = String::from_utf8_lossy(
        &std::fs::read(root.join(SPEC)).map_err(|e| format!("{SPEC}: {e}"))?,
    )
    .into_owned();
    let data_exports: BTreeSet<String> = spec_text
        .lines()
        .filter(|l| l.starts_with('@') && format!(" {l} ").contains(" extern "))
        .filter_map(|l| l.split_whitespace().last().map(str::to_owned))
        .collect();
    let under = exports.iter().filter(|e| rust_defined.contains(&format!("_{e}"))).count();
    let plain = exports.iter().filter(|e| rust_defined.contains(*e)).count();
    let dec = if under > plain { "_" } else { "" };
    let function_exports: BTreeSet<String> =
        exports.difference(&data_exports).map(|e| format!("{dec}{e}")).collect();

    let mut needed: BTreeSet<String> = needed_by_ref
        .intersection(&rust_defined)
        .filter(|s| !bookkeeping(s) && !function_exports.contains(*s))
        .cloned()
        .collect();
    // Internals the HARNESS calls by plain name to start the reference instance: once their
    // C is deleted no reference object asks for them, but the instance must still start.
    for s in HARNESS_INTERNALS {
        let d = format!("{dec}{s}");
        if rust_defined.contains(&d) && !ref_defined.contains(&d) {
            needed.insert(d);
        }
    }
    let ref_name = |sym: &str| -> Option<String> {
        // i386 decorates: `_strlen` -> `_ref_strlen`.
        let to = match sym.strip_prefix('_') {
            Some(rest) if ref_defined.contains(&format!("_ref_{rest}")) => format!("_ref_{rest}"),
            _ => format!("ref_{sym}"),
        };
        ref_defined.contains(&to).then_some(to)
    };
    // DEFERRED: what the reference set defines ITSELF, our archive defines too, and our copy
    // must therefore not answer. Renaming ours `ours_*` made a SECOND instance (our `_errno`
    // read our per-thread block while Microsoft's lowio set errno in its own, so every errno
    // row read 0); instead our definitions become undefined references (undefine_symbols).
    let deferred_plain: BTreeSet<String> =
        rust_defined.intersection(&ref_defined).filter(|s| !bookkeeping(s)).cloned().collect();
    let deferred_exports: BTreeMap<String, String> = rust_defined
        .iter()
        .filter(|s| !bookkeeping(s) && !deferred_plain.contains(*s))
        .filter_map(|s| ref_name(s).map(|to| (s.clone(), to)))
        .collect();

    let mut rules = Vec::new();
    for sym in &rust_defined {
        if needed.contains(sym) || bookkeeping(sym) || deferred_plain.contains(sym) {
            continue;
        }
        if let Some(to) = deferred_exports.get(sym) {
            rules.push((sym.clone(), to.clone()));
            continue;
        }
        rules.push((sym.clone(), format!("ours_{sym}")));
        // `.refptr.X` is a link-once cell holding &X and Microsoft's objects carry their own:
        // left plain, the linker kept ONE, and our renamed heap read Microsoft's `__acrt_heap`
        // through it. (`__imp_X` stays: lld's auto-import resolves our `/include:X` with it.)
        if rust_defined.contains(&format!(".refptr.{sym}")) {
            rules.push((format!(".refptr.{sym}"), format!(".refptr.ours_{sym}")));
        }
    }
    for sym in &rust_undefined {
        if bookkeeping(sym) || !ref_exports.contains(sym) {
            continue;
        }
        if let Some(to) = ref_name(sym) {
            rules.push((sym.clone(), to));
        }
    }

    let objcopy = tool(root, "llvm-objcopy")?;
    std::fs::create_dir_all(parent(out)).map_err(|e| e.to_string())?;
    let map = parent(out).join(format!(".{}-redefine.txt", stem(out)));
    write_map(&map, &rules)?;
    if out.exists() {
        std::fs::remove_file(out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    redefine(&objcopy, &map, &src, out)?;
    let mut undefine = deferred_plain.clone();
    undefine.extend(deferred_exports.values().cloned());
    if !undefine.is_empty() {
        undefine_symbols(root, out, &undefine)?;
    }

    // Function exports a takeover REMOVED from the reference set: rebind the reference
    // objects' plain-name calls to `ours_X` (else they reach the DLL, and every row's iph
    // count was charged to the wrong side), and give the harness `ref_X` as an alias of it
    // (build.sh reads the alias file).
    let ours_defined: BTreeSet<&str> = rules.iter().map(|(_, b)| b.as_str()).collect();
    let reroute: Vec<&String> = needed_by_ref
        .iter()
        .filter(|s| {
            function_exports.contains(*s)
                && !ref_defined.contains(*s)
                && ours_defined.contains(format!("ours_{s}").as_str())
        })
        .collect();
    if !reroute.is_empty() {
        let map = parent(out).join(format!(".{}-reroute.txt", stem(&reference)));
        let text: String = reroute.iter().map(|s| format!("{s} ours_{s}\n")).collect();
        std::fs::write(&map, text).map_err(|e| format!("{}: {e}", map.display()))?;
        let tmp = reference.with_extension("rerouted.a");
        redefine(&objcopy, &map, &reference, &tmp)?;
        std::fs::rename(&tmp, &reference).map_err(|e| format!("{}: {e}", reference.display()))?;
    }
    let aliases: BTreeSet<(String, String)> = exports
        .difference(&data_exports)
        .filter(|e| {
            !ref_exports.contains(&format!("{dec}{e}")) && ours_defined.contains(format!("ours_{dec}{e}").as_str())
        })
        .map(|e| (format!("{dec}ref_{e}"), format!("ours_{dec}{e}")))
        .collect();
    let alias_file = parent(out).join(format!("{}.refalias", stem(out)));
    let text: String = aliases.iter().map(|(a, b)| format!("{a}={b}\n")).collect();
    std::fs::write(&alias_file, text).map_err(|e| format!("{}: {e}", alias_file.display()))?;
    Ok((needed.len(), rules.len()))
}

/// `tools/codegen ucrt-refset --arch A [--side ucrt|msvcrt-rust|ucrt-internals] [--out FILE]`.
pub fn cli(root: &Path, argv: &[String]) -> u8 {
    let usage = "usage: tools/codegen ucrt-refset --arch {i386,amd64,arm64} \
                 [--side {ucrt,msvcrt-rust,ucrt-internals}] [--out OUT]";
    let (mut arch, mut side, mut out) = (None, "ucrt".to_string(), None);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned();
        match a.as_str() {
            "--arch" => arch = val(),
            "--side" => side = val().unwrap_or_default(),
            "--out" => out = val().map(PathBuf::from),
            "-h" | "--help" => {
                println!("{usage}\n\nBuild the Tier-2 ucrt difftest REFERENCE SET: genuine Microsoft C, exports renamed ref_*.");
                return 0;
            }
            _ => {
                eprintln!("{usage}\nucrt-refset: unexpected argument: {a}");
                return 2;
            }
        }
    }
    let Some(arch) = arch.filter(|a| ["i386", "amd64", "arm64"].contains(&a.as_str())) else {
        eprintln!("{usage}\nucrt-refset: --arch is required: i386, amd64 or arm64");
        return 2;
    };
    let default_name = match side.as_str() {
        "ucrt" => "libucrt_ref.a",
        "msvcrt-rust" => "libucrt_rust.a",
        "ucrt-internals" => "libucrt_ours.a",
        _ => {
            eprintln!("{usage}\nucrt-refset: --side must be ucrt, msvcrt-rust or ucrt-internals, not {side}");
            return 2;
        }
    };
    let out = out.unwrap_or_else(|| root.join(format!("build-{arch}")).join(default_name));
    let result = match side.as_str() {
        "ucrt" => build_refset(root, &arch, &out),
        "msvcrt-rust" => build_rustset(root, &arch, &out),
        _ => build_internals_set(root, &arch, &out),
    };
    match result {
        Err(e) => {
            eprintln!("ucrt-tier2-refset: FAIL ({arch}): {e}");
            1
        }
        Ok((n, nsym)) if side == "ucrt-internals" => {
            println!(
                "ucrt-tier2-refset {arch} [ucrt-internals]: {n} internal(s) the reference set \
                 lacks, {nsym} symbols renamed -> {}",
                out.display()
            );
            0
        }
        Ok((nobj, nsym)) => {
            let prefix = if side == "ucrt" { "ref_" } else { "rust_" };
            println!(
                "ucrt-tier2-refset {arch} [{side}]: {nobj} object(s), {nsym} exports renamed \
                 {prefix}* -> {}",
                out.display()
            );
            0
        }
    }
}

#[cfg(test)]
mod tests {
    /// The reference fixes against this clone's real history: they apply over the pin's
    /// bytes, are idempotent, and refuse an edited tree or a fix that does not match the pin.
    #[test]
    fn reference_fixes_apply_over_the_pin_and_refuse_anything_else() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let pin = "af738a3b14e77b84c536c73f2ea48fa9ba5ce754";
        let tmp = std::env::temp_dir().join(format!("refset-fixes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        for f in REFERENCE_FIXES {
            let p = tmp.join(f.dest);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, git_blob(&root, &format!("{pin}:{}", f.dest)).unwrap()).unwrap();
        }
        apply_reference_fixes(&root, &tmp, pin, REFERENCE_FIXES).unwrap();
        for f in REFERENCE_FIXES {
            let now = std::fs::read(tmp.join(f.dest)).unwrap();
            assert_eq!(now, git_blob(&root, &format!("{}:{}", f.rev, f.src)).unwrap());
        }
        // Idempotent.
        apply_reference_fixes(&root, &tmp, pin, REFERENCE_FIXES).unwrap();
        // An edited tree is refused, not overwritten.
        let edited = tmp.join(REFERENCE_FIXES[0].dest);
        std::fs::write(&edited, b"edited").unwrap();
        let e = apply_reference_fixes(&root, &tmp, pin, REFERENCE_FIXES).unwrap_err();
        assert!(e.contains("was edited"), "{e}");
        assert_eq!(std::fs::read(&edited).unwrap(), b"edited");
        // A fix whose parent is not the pin's file is refused.
        let wrong = [ReferenceFix { dest: REFERENCE_FIXES[1].dest, ..REFERENCE_FIXES[0] }];
        let e = apply_reference_fixes(&root, &tmp, pin, &wrong).unwrap_err();
        assert!(e.contains("is not what"), "{e}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    use super::*;

    /// A one-section COFF object: `name` defined EXTERNAL in section 1, `other` undefined,
    /// and one relocation naming `name`'s symbol index.
    fn coff(name: &str, other: &str) -> Vec<u8> {
        let mut o = vec![0u8; 20 + 40];
        o[0..2].copy_from_slice(&0x8664u16.to_le_bytes());
        o[2..4].copy_from_slice(&1u16.to_le_bytes());
        let raw = o.len();
        o.extend_from_slice(&[0xc3; 4]);
        let reloc = o.len();
        o.extend_from_slice(&0u32.to_le_bytes());
        o.extend_from_slice(&0u32.to_le_bytes()); // symbol index 0 = `name`
        o.extend_from_slice(&4u16.to_le_bytes());
        let symtab = o.len();
        let mut strs = Vec::new();
        for (n, sec) in [(name, 1i16), (other, 0)] {
            strs.extend_from_slice(n.as_bytes());
            strs.push(0);
            o.extend_from_slice(&0u32.to_le_bytes());
            o.extend_from_slice(&((4 + strs.len() - n.len() - 1) as u32).to_le_bytes());
            o.extend_from_slice(&0u32.to_le_bytes());
            o.extend_from_slice(&sec.to_le_bytes());
            o.extend_from_slice(&0x20u16.to_le_bytes());
            o.push(IMAGE_SYM_CLASS_EXTERNAL);
            o.push(0);
        }
        o.extend_from_slice(&((4 + strs.len()) as u32).to_le_bytes());
        o.extend_from_slice(&strs);
        o[8..12].copy_from_slice(&(symtab as u32).to_le_bytes());
        o[12..16].copy_from_slice(&2u32.to_le_bytes());
        o[20 + 16..20 + 20].copy_from_slice(&4u32.to_le_bytes());
        o[20 + 20..20 + 24].copy_from_slice(&(raw as u32).to_le_bytes());
        o[20 + 24..20 + 28].copy_from_slice(&(reloc as u32).to_le_bytes());
        o[20 + 32..20 + 34].copy_from_slice(&1u16.to_le_bytes());
        o
    }

    /// A throwaway root holding just the files a test writes.
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!("ucrt-refset-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Scratch(p)
        }
        fn write(&self, rel: &str, text: &str) {
            let p = self.0.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
    }

    /// The overlap that once corrupted 9 amd64 and 9 arm64 exports: `tolower` and `_tolower`
    /// are BOTH exports, so a per-symbol `_name` probe hands `_tolower`'s body to `tolower`.
    /// Settling the decoration once per arch makes that unrepresentable.
    #[test]
    fn decoration_is_settled_per_arch_not_per_symbol() {
        let s = Scratch::new("dec");
        s.write(SPEC, "@ cdecl tolower(long)\n@ cdecl _tolower(long)\n@ cdecl strtol(str ptr long)\n@ cdecl atol(str)\n");
        let defined: BTreeSet<String> = ["tolower", "_tolower", "strtol", "atol"].map(String::from).into();
        let rules: BTreeMap<_, _> = rename_rules(&s.0, "amd64", &defined, "ref_").unwrap().into_iter().collect();
        assert_eq!(rules["tolower"], "ref_tolower");
        assert_eq!(rules["_tolower"], "ref__tolower");
        assert!(!rules.values().any(|v| v == "_ref_tolower"));
        // i386: every export decorated, so `_tolower` is `tolower` and `__tolower` is `_tolower`.
        let defined: BTreeSet<String> = ["_tolower", "__tolower", "_strtol", "_atol"].map(String::from).into();
        let rules: BTreeMap<_, _> = rename_rules(&s.0, "i386", &defined, "ref_").unwrap().into_iter().collect();
        assert_eq!(rules["_tolower"], "_ref_tolower");
        assert_eq!(rules["__tolower"], "_ref__tolower");
    }

    #[test]
    fn an_object_set_defining_no_export_is_refused() {
        let s = Scratch::new("none");
        s.write(SPEC, "@ cdecl strtol(str ptr long)\n");
        let defined: BTreeSet<String> = ["unrelated"].map(String::from).into();
        assert!(rename_rules(&s.0, "amd64", &defined, "ref_").is_err());
    }

    /// Tier 1 and Tier 2 grade against the same Microsoft C because there is ONE pin.
    #[test]
    fn the_reference_rev_is_tier_ones_pin() {
        let rev = reference_rev(&repo()).unwrap();
        let pin = std::fs::read_to_string(repo().join(REFERENCE_PIN)).unwrap();
        assert!(pin.contains(&format!("const REFERENCE_REV: &str = \"{rev}\";")));
        let s = Scratch::new("pin");
        s.write(REFERENCE_PIN, "const REFERENCE_REV: &str = \"abc\";\n");
        assert!(reference_rev(&s.0).is_err(), "a malformed pin must fail, not pass through");
    }

    /// The Rust sides are built the way the cells build the shipping bodies, read from the
    /// cells themselves.
    #[test]
    fn cell_bodies_and_rustflags_come_from_the_cells() {
        let root = repo();
        for (cell, krate) in [(UCRTBASE_CELL, "crt-shared-cargo"), (MSVCRT_CELL, "msvcrt-crt-cargo")] {
            let (k, i386) = cell_body(&root, cell, "i386").unwrap();
            assert_eq!(k, krate);
            assert_eq!(i386.as_deref(), Some("-C target-feature=+sse,+sse2"), "{cell}");
            assert_eq!(cell_body(&root, cell, "amd64").unwrap().1, None, "{cell}");
            assert_eq!(cell_body(&root, cell, "arm64").unwrap().1, None, "{cell}");
        }
        let s = Scratch::new("cell");
        s.write(
            "sdk/lib/rust/x-cargo/build.rs",
            "let body_rustflags = match arch.as_str() {\n    \"aarch64\" => Some(\"-C a\"),\n    _ => None,\n};\nlink.rust_staticlib(\"x-body\");\n",
        );
        assert_eq!(cell_body(&s.0, "x-cargo", "arm64").unwrap(), ("x-body".into(), Some("-C a".into())));
        assert_eq!(cell_body(&s.0, "x-cargo", "i386").unwrap().1, None);
        s.write("sdk/lib/rust/y-cargo/build.rs", "link.rust_staticlib(\"y\");\n");
        assert!(cell_body(&s.0, "y-cargo", "i386").is_err(), "no body_rustflags block must fail loud");
    }

    #[test]
    fn undefine_keeps_the_leader_and_retargets_the_relocation() {
        let obj = coff("_errno_long_name", "memcpy_long_name");
        let names = BTreeSet::from(["_errno_long_name".to_string()]);
        let (out, n) = undefine_in_coff(&obj, &names, Path::new("t.a")).unwrap();
        assert_eq!(n, 1);
        assert_eq!(u32_at(&out, 12).unwrap(), 3, "one symbol appended");
        let symtab = u32_at(&out, 8).unwrap() as usize;
        // The relocation now names the NEW (undefined) entry, index 2.
        let reloc = u32_at(&out, 20 + 24).unwrap() as usize;
        assert_eq!(u32_at(&out, reloc + 4).unwrap(), 2);
        // The new entry is undefined (section 0) and EXTERNAL; the old one still leads sec 1.
        let new = symtab + 2 * 18;
        assert_eq!(i16::from_le_bytes([out[new + 12], out[new + 13]]), 0);
        assert_eq!(out[new + 16], IMAGE_SYM_CLASS_EXTERNAL);
        assert_eq!(i16::from_le_bytes([out[symtab + 12], out[symtab + 13]]), 1);
        let strtab = symtab + 3 * 18;
        let size = u32_at(&out, strtab).unwrap() as usize;
        assert_eq!(strtab + size, out.len(), "string table size covers the appended name");
        assert!(out.ends_with(b"__ucrtdiff_deferred__errno_long_name\0"));
    }

    #[test]
    fn undefine_refuses_bigobj_and_leaves_unnamed_objects_alone() {
        let mut big = coff("a_long_symbol", "b_long_symbol");
        big[0..2].copy_from_slice(&0u16.to_le_bytes());
        big[2..4].copy_from_slice(&0xFFFFu16.to_le_bytes());
        assert!(undefine_in_coff(&big, &BTreeSet::new(), Path::new("t.a")).is_err());
        let obj = coff("a_long_symbol", "b_long_symbol");
        let (same, n) = undefine_in_coff(&obj, &BTreeSet::from(["zzz".into()]), Path::new("t.a")).unwrap();
        assert_eq!((same, n), (obj, 0));
    }
}
