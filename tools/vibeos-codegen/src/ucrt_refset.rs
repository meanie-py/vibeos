//! `tools/codegen ucrt-refset --arch A [--side S] [--out FILE]`: the Tier-2 ucrt difftest
//! REFERENCE SET, ported from tools/ucrt_tier2_refset.py.
//!
//! Tier 1 (`sdk/lib/rust/ucrt-difftest`) grades our Rust against the genuine UCRT C on the
//! HOST, and reaches only TUs that include nothing but public UCRT headers: everything
//! interesting includes `corecrt_internal.h`, hence <windows.h>, and the host's `long` is 64
//! bits where Windows' is 32. Tier 2 grades IN THE GUEST against binaries the normal build
//! already produced:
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
//! The object list comes from ucrtbase's LINK LINE, never a glob: `ucrt.dir` also holds
//! objects of files `sdk/lib/ucrt_reactos/` replaced, which ninja never deletes, and
//! globbing them fails the link with duplicate symbols.
//!
//! Sides: `ucrt` (genuine C -> `ref_*`, the default), `msvcrt-rust` (our msvcrt Rust bodies
//! -> `rust_*`, a third side for "is our existing body UCRT-correct?"), and `ucrt-internals`
//! (our ucrtbase Rust, only for the internals the reference set calls but a takeover
//! deleted). Every failure is an error, never a degraded reference set.
use crate::export_census::parse_spec;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

type R<T> = Result<T, String>;

const SPEC: &str = "dll/win32/ucrtbase/ucrtbase.spec";
/// Object directory of the `ucrt` target, the genuine Microsoft C. Objects outside it on
/// ucrtbase's link line (spec2def stubs, every .a) are ours and deliberately excluded.
const UCRT_OBJ_MARKER: &str = "CMakeFiles/ucrt.dir/";
/// The msvcrt Rust archive. Most exports ucrtbase still answers with Microsoft's C already
/// have a body here, kept OFF ucrtbase's link line on purpose (MSVCRT semantics, _MSVCR_VER
/// 0, would silently replace UCRT's 140). Renamed `rust_*`, it is the harness's third side.
const MSVCRT_RUST_ARCHIVE: &str = "dll/win32/msvcrt/libmsvcrt_crt_cargo.a";
/// Our ucrtbase Rust archive, for the reference side's MISSING INTERNALS.
const UCRT_RUST_ARCHIVE: &str = "dll/win32/ucrtbase/libcrt_shared_cargo.a";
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

/// A target's real link command, straight from ninja: the authority for which objects make
/// the shipping DLL.
fn link_line(root: &Path, build: &Path, target: &str) -> R<String> {
    if !build.is_dir() {
        return Err(format!("{} does not exist -- fix: ./vibeos-cli build --arch <arch>", build.display()));
    }
    let out = Command::new("bash")
        .arg(root.join("tools/canon-run.sh"))
        .args(["ninja", "-C"])
        .arg(build)
        .args(["-t", "commands", target])
        .current_dir(root)
        .output()
        .map_err(|e| format!("could not ask ninja for {target}'s link line: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "ninja -t commands {target} failed in {} (exit {}):\n{}",
            build.display(),
            out.status.code().unwrap_or(-1),
            clip(err.trim(), 2000)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .last()
        .map(str::to_owned)
        .ok_or_else(|| format!("ninja produced no commands for {target} in {}", build.display()))
}

/// The genuine-Microsoft-C objects on ucrtbase's link line, in link order.
fn ucrt_objects(root: &Path, build: &Path) -> R<Vec<PathBuf>> {
    let (mut objs, mut seen) = (Vec::new(), BTreeSet::new());
    for tok in link_line(root, build, "ucrtbase")?.split_whitespace() {
        if tok.ends_with(".obj") && tok.contains(UCRT_OBJ_MARKER) && seen.insert(tok.to_owned()) {
            let p = if Path::new(tok).is_absolute() { PathBuf::from(tok) } else { build.join(tok) };
            if !p.is_file() {
                return Err(format!("link line names {tok} but it is not on disk under {}", build.display()));
            }
            objs.push(p);
        }
    }
    if objs.is_empty() {
        return Err(format!(
            "no {UCRT_OBJ_MARKER} objects on ucrtbase's link line in {} -- the target layout \
             changed and this tool is now looking in the wrong place",
            build.display()
        ));
    }
    Ok(objs)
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
    let build = root.join(format!("build-{arch}"));
    let objs = ucrt_objects(root, &build)?;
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
    Ok((objs.len(), rules.len()))
}

fn build_rustset(root: &Path, arch: &str, out: &Path) -> R<(usize, usize)> {
    let src = root.join(format!("build-{arch}")).join(MSVCRT_RUST_ARCHIVE);
    if !src.is_file() {
        return Err(format!("{} not found -- fix: ./vibeos-cli build --arch {arch}", src.display()));
    }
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
    let src = root.join(format!("build-{arch}")).join(UCRT_RUST_ARCHIVE);
    if !src.is_file() {
        return Err(format!("{} not found -- fix: ./vibeos-cli build --arch {arch}", src.display()));
    }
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
