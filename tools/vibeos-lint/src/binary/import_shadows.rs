//! scan_import_shadows: a linked cell imports a function its own Rust also defines.
//!
//! lld takes the first definition it meets. When a cell's link line puts an import library
//! ahead of the Rust archive that defines the same symbol, the import thunk wins, the Rust
//! copy is dead, and every call leaves the module. The body-first link order
//! (`cell_body_before_imports`) fixes the order for `body`; this checks the RESULT, per
//! linked image, so a later archive (an `engine:*_rust` crate placed after the imports, a
//! sibling) or a reorder is caught too.
//!
//! Per live cell (a build-dir depfile names its `sdk/lib/rust/<cell>-cargo/build.rs`):
//!   - the link line is the build script's own `output` (`cargo:rustc-link-arg=` lines), in
//!     the arch's `cell-link-v1-<arch>-*` shard. A profile change leaves a cell's old unit
//!     beside its new one, so the unit is the one the image's own record names (`unit`);
//!   - the image is that shard's linked `<bin>.<ext>`, from the same cargo run, so line and
//!     image agree by construction. The build-dir copy is post-processed (checksum, build
//!     id), so it is never compared byte for byte; an exe older than its `output` (the
//!     script ran, the link did not finish) is reported, not scanned;
//!   - a cell that the cell cache restored has neither line nor archives. It is judged by the
//!     extract its real link recorded (vibeos-build's link_facts), bound to the image's hash;
//!   - Rust definitions are the strong (T/D/B/R) externals of archive members that rustc
//!     produced (`*.rcgu.o`), by the crate their member name carries, counted only for a
//!     member the link LOADED (one of its other symbols is in the image's symbol table);
//!   - import thunks are the `T` symbols of short-import members (a member named after its
//!     DLL), keyed by the EXACT decorated symbol. On i386 that is what makes a cdecl `_Foo`
//!     copy beside a stdcall `_Foo@8` export not a finding: it binds nothing.
//!
//! A finding is a thunk symbol a Rust member also defines, whose name the image's ORDINARY
//! import directory lists from that DLL: a short-import member is only loaded for a symbol
//! still undefined, so a listed import means the thunk won. Delay imports are not read: a
//! `lib<dll>_delayed.a` is one object holding every thunk, so its table lists the whole DLL
//! whether or not a thunk was used (shlwapi lists 493 shell32 names while its own
//! SHAllocShared is the one that runs).
//!
//! Fix a finding by deleting the copy (the import is meant), or by moving the archive ahead
//! of the import library (the copy is meant). A known finding is baselined per arch in
//! tools/lint-baseline/scan_import_shadows.txt; a crate whose copies are fallbacks by design
//! is in ALLOWED, with its reason.
//!
//! ```text
//! ./vibeos-cli lint --arch amd64 --rules scan_import_shadows
//! ```
use super::imports::Pe;
use super::{BinaryContext, CheckOutput};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use vibeos_build::cell_manifest::cargo_unit::{linked_unit, unit_hash};
use vibeos_build::cell_manifest::link_facts::{self, add_defs, Defs};

const RULE: &str = "scan_import_shadows";
const BASELINE: &str = "tools/lint-baseline/scan_import_shadows.txt";
const CANON: &str = "/tmp/vibeos"; // builds run at the canonical bind-mount path

/// Crates whose definitions are fallbacks for names the imported DLL normally provides, so
/// the import winning is the intended link.
const ALLOWED: &[(&str, &str)] = &[
    (
        "cnt_rust",
        "libcntpr, the kernel CRT: a fallback for names ntoskrnl does not export. The kernel \
         side imports mem*/str* from ntoskrnl (AGENTS.md), so ntoskrnl's export is meant to win",
    ),
    (
        "memcmp_op",
        "crt/mem/memcmp, the #![no_builtins] memcmp object linked into every cell; ntoskrnl's \
         (or ntdll's) export is the intended memcmp wherever one is imported",
    ),
];

fn re(slot: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    slot.get_or_init(|| Regex::new(pattern).expect("valid scanner regex"))
}

/// `<cell>-cargo` crates a depfile's `sdk/lib/rust/<crate>/build.rs` tokens name.
fn cells_named(depfile: &str) -> BTreeSet<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r"/sdk/lib/rust/([A-Za-z0-9_.-]+-cargo)/build\.rs")
        .captures_iter(depfile)
        .map(|c| c[1].to_string())
        .collect()
}

/// Live cells: crate -> the build-dir outputs whose depfile names its build script (exactly
/// one cell crate per depfile; CMakeFiles holds per-object depfiles, not outputs').
fn live_cells(build: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    fn go(dir: &Path, out: &mut BTreeMap<String, Vec<PathBuf>>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        let mut ents: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        ents.sort();
        for p in ents {
            let Some(name) = p.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
                continue;
            };
            if p.is_dir() && !p.is_symlink() {
                if name != "CMakeFiles" {
                    go(&p, out);
                }
                continue;
            }
            let Some(pe) = name
                .strip_suffix(".cargo.d")
                .or_else(|| name.strip_suffix(".d"))
                .filter(|pe| pe.contains('.'))
            else {
                continue;
            };
            let Ok(text) = fs::read_to_string(&p) else {
                continue;
            };
            let cells = cells_named(&text);
            // The image of a retired module goes, its depfile stays (libtirpc, 2026-12-24).
            if cells.len() == 1 && dir.join(pe).is_file() {
                let krate = cells.into_iter().next().unwrap();
                out.entry(krate).or_default().push(dir.join(pe));
            }
        }
    }
    let mut out = BTreeMap::new();
    go(build, &mut out);
    out
}

/// The `[[bin]]` names of a cell's manifest: the first `name = "..."` after each `[[bin]]`
/// header, before the next table header.
fn bin_names(manifest: &str) -> Vec<String> {
    static NAME: OnceLock<Regex> = OnceLock::new();
    let name = re(&NAME, r#"^\s*name\s*=\s*"([^"]+)""#);
    let (mut out, mut in_bin) = (Vec::new(), false);
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_bin = t == "[[bin]]";
        } else if in_bin {
            if let Some(c) = name.captures(line) {
                out.push(c[1].to_string());
                in_bin = false;
            }
        }
    }
    out
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let list = fs::read_dir(dir).into_iter().flatten().flatten();
    list.map(|e| e.path()).collect()
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The unit a restored image was linked in, by the depfile its marker holds: the OUT_DIR it
/// names. Ok(None) when it names none.
fn restored_unit(marker: &str, krate: &str) -> Result<Option<String>, String> {
    let named: BTreeSet<&str> = marker
        .split_whitespace()
        .filter_map(|w| w.split_once("/release/build/"))
        .filter_map(|(_, rest)| rest.split('/').next())
        .filter(|name| unit_hash(name, krate).is_some())
        .collect();
    match named.len() {
        0 => Ok(None),
        1 => Ok(named.first().map(|s| s.to_string())),
        n => Err(format!(
            "restored by the cell cache, and its record names {n} units"
        )),
    }
}

/// A cell's link in this arch's shards: (build-script `output`, linked image). A crate can
/// have several units there, since a changed profile or cargo gives it a new hash and leaves
/// the old one, and their dates do not say which one the image came from (a cache hit runs
/// neither, a switch back reuses the older). So the record decides: cargo's for a linked
/// image, the marker's for a restored one. Without a record a lone unit is taken, as the
/// only link there was; several are an Err, never a guess.
pub(super) fn unit(root: &Path, arch: &str, krate: &str) -> Result<(PathBuf, PathBuf), String> {
    unit_of(root, arch, krate, &[])
}

/// `unit`, for a cell whose build-dir images are `pes`. A cell that moved to another target
/// triple leaves its old unit beside the new one, and the images' depfiles name the one in
/// use: lfbbvid on i386 was in both, and no gate had judged it until 2026-12-24.
fn unit_of(root: &Path, arch: &str, krate: &str, pes: &[PathBuf]) -> Result<(PathBuf, PathBuf), String> {
    let manifest = fs::read_to_string(root.join("sdk/lib/rust").join(krate).join("Cargo.toml"))
        .map_err(|e| format!("{krate}/Cargo.toml: {e}"))?;
    let bins = bin_names(&manifest);
    let target = root.join("sdk/lib/rust/target");
    fs::read_dir(&target).map_err(|e| format!("{}: {e}", target.display()))?;
    let shard = format!("cell-link-v1-{arch}-");
    let mut found: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    for s in entries(&target)
        .iter()
        .filter(|s| file_name(s).starts_with(&shard))
    {
        for release in entries(s).into_iter().map(|triple| triple.join("release")) {
            for u in entries(&release.join("build")) {
                let ran = fs::metadata(u.join("output")).is_ok_and(|m| m.len() > 0);
                if ran && unit_hash(&file_name(&u), krate).is_some() {
                    found
                        .entry(release.clone())
                        .or_default()
                        .insert(file_name(&u));
                }
            }
        }
    }
    if found.len() > 1 {
        // Beside an image: the depfiles name the unit of its link (not after a hit), and
        // cmake's spec of the cell names the .exe it builds now.
        let beside: String = pes
            .iter()
            .flat_map(|p| {
                let image = p.display();
                [format!("{image}.d"), format!("{image}.cargo.d"), format!("{}.cell-cache", p.with_extension("").display())]
            })
            .filter_map(|p| fs::read_to_string(p).ok())
            .collect();
        let named = |release: &Path| {
            let dir = release.strip_prefix(&target).unwrap_or(release).display();
            beside.contains(&format!("/{dir}/build/{krate}-"))
                || beside.lines().any(|l| l.starts_with("out\t") && l.contains(&format!("/{dir}/")))
        };
        if found.keys().filter(|r| named(r)).count() == 1 {
            found.retain(|r, _| named(r));
        }
    }
    if found.len() > 1 {
        return Err(format!("build-script units for {} targets, and nothing beside its image names one of them", found.len()));
    }
    let (release, units) = found
        .pop_first()
        .ok_or("no build-script output in any shard")?;
    let (bin, image) = bins
        .iter()
        .flat_map(|b| ["exe", "efi", "dll", "sys"].map(|x| (b, release.join(format!("{b}.{x}")))))
        .find(|(_, p)| p.is_file())
        .ok_or_else(|| format!("no linked image for bins {bins:?} in {}", release.display()))?;
    let named = match fs::read_to_string(format!("{}.cell-cache", image.display())) {
        // A lone unit stands in for one that is not here: `scan_cell` takes the restored
        // image's own bodies, and the rest of the line is the same files.
        Ok(marker) => {
            restored_unit(&marker, krate)?.filter(|u| units.len() > 1 || units.contains(u))
        }
        Err(_) => linked_unit(&release, krate, bin, &image)?,
    };
    let unit = match named {
        Some(u) if units.contains(&u) => u,
        Some(u) => {
            return Err(format!(
                "its image was linked in {u}, which has no output here"
            ))
        }
        None if units.len() == 1 => units.into_iter().next().unwrap_or_default(),
        None => {
            return Err(format!(
                "{} build-script units, and nothing records which one its image was linked in",
                units.len()
            ))
        }
    };
    Ok((release.join("build").join(unit).join("output"), image))
}

/// The archives on a link line, in order, with canonical paths mapped into `root`.
fn link_archives(output: &str, root: &Path) -> Vec<PathBuf> {
    link_facts::link_archives(output)
        .map(|a| match a.strip_prefix(CANON) {
            Some(rest) if rest.starts_with('/') => root.join(&rest[1..]),
            _ => PathBuf::from(a),
        })
        .collect()
}

/// A Rust body archive a cell's build script writes into its own out/ dir.
fn unit_local_body(a: &Path) -> bool {
    let s = a.to_string_lossy();
    s.contains("/out/body-storage/") && s.ends_with("_rust.a")
}

/// `archives` with its content-addressed blobs (`/blobs/`) replaced by the ones a cell-cache
/// marker's depfile names: the body archives of the link that produced the restored image.
fn with_restored_blobs(archives: Vec<PathBuf>, marker: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = archives
        .into_iter()
        .filter(|a| !a.to_string_lossy().contains("/blobs/"))
        .collect();
    let mut seen = BTreeSet::new();
    for word in marker.split_whitespace() {
        let word = word.trim_end_matches(':');
        if word.contains("/blobs/") && seen.insert(word.to_string()) {
            out.push(PathBuf::from(word));
        }
    }
    out
}

/// The import-table name of a thunk symbol: i386 drops the cdecl/stdcall `_` or fastcall
/// `@` prefix and a `@<bytes>` suffix; the 64-bit arches are undecorated.
fn import_name<'a>(sym: &'a str, arch: &str) -> &'a str {
    if arch != "i386" {
        return sym;
    }
    let s = sym
        .strip_prefix('_')
        .or_else(|| sym.strip_prefix('@'))
        .unwrap_or(sym);
    match s.rsplit_once('@') {
        Some((n, bytes)) if !n.is_empty() && bytes.bytes().all(|b| b.is_ascii_digit()) => n,
        _ => s,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Shadow {
    symbol: String,
    dll: String,
    crates: Vec<String>,
}

/// The crates whose LOADED members define `sym`. lld loads an archive member only for a
/// symbol still undefined, so a member is in the image iff one of its symbols other than
/// the thunk names (which the image's symbol table carries either way) is in the image's
/// COFF symbol table: scan_dropped_shim_members' test. A member that is never loaded holds a
/// fallback the link did not need (advapi32 imports MD4Init from ntdll, as its spec
/// forwards, while cryptlib_rust's MD4 member sits unloaded beside the RC4 one it uses).
/// `image` None (no symbol table) counts every member as loaded.
fn loaded_crates(defs: &Defs, sym: &str, image: Option<&BTreeSet<String>>) -> Vec<String> {
    let mut out = BTreeSet::new();
    for (krate, syms) in defs.members.values() {
        if !syms.contains(sym) {
            continue;
        }
        let loaded = image.is_none_or(|img| {
            syms.iter()
                .any(|s| !defs.thunks.contains_key(s) && img.contains(s))
        });
        if loaded {
            out.insert(krate.clone());
        }
    }
    out.into_iter().collect()
}

fn shadows(
    defs: &Defs,
    imports: &BTreeMap<String, Vec<String>>,
    image: Option<&BTreeSet<String>>,
    arch: &str,
) -> Vec<Shadow> {
    let imported: BTreeSet<(String, &str)> = imports
        .iter()
        .flat_map(|(dll, names)| {
            names
                .iter()
                .map(move |n| (dll.to_ascii_lowercase(), n.as_str()))
        })
        .collect();
    let mut out = Vec::new();
    for (sym, dll) in &defs.thunks {
        if !imported.contains(&(dll.to_ascii_lowercase(), import_name(sym, arch))) {
            continue;
        }
        let crates = loaded_crates(defs, sym, image);
        if !crates.is_empty() {
            out.push(Shadow {
                symbol: sym.clone(),
                dll: dll.clone(),
                crates,
            });
        }
    }
    out
}

fn allowed(crates: &[String]) -> bool {
    crates.iter().all(|c| ALLOWED.iter().any(|(a, _)| a == c))
}

enum Scan {
    Found(Vec<(String, Shadow)>),
    Skipped(String),
}

/// The images of `krate` that the cell cache restored with link facts, and what these say.
fn restored_facts(root: &Path, arch: &str, krate: &str) -> Vec<(PathBuf, Result<Defs, String>)> {
    let manifest = root.join("sdk/lib/rust").join(krate).join("Cargo.toml");
    let bins = bin_names(&fs::read_to_string(manifest).unwrap_or_default());
    let shard = format!("cell-link-v1-{arch}-");
    let shards = entries(&root.join("sdk/lib/rust/target"));
    let mut out = Vec::new();
    for triple in shards.iter().filter(|s| file_name(s).starts_with(&shard)).flat_map(|s| entries(s)) {
        let release = triple.join("release");
        let facts = release.join(format!("{krate}.cell-objs")).join(link_facts::FILE);
        let Ok(text) = fs::read_to_string(facts) else {
            continue;
        };
        let mut read: Vec<_> = bins
            .iter()
            .flat_map(|b| ["exe", "efi", "dll", "sys"].map(|x| release.join(format!("{b}.{x}"))))
            .filter(|p| p.is_file() && Path::new(&format!("{}.cell-cache", p.display())).is_file())
            .map(|image| {
                let defs = fs::read(&image)
                    .map_err(|e| e.to_string())
                    .and_then(|bytes| link_facts::read(&text, &bytes));
                (image, defs)
            })
            .collect();
        // A crate can have several images, and the facts are of one.
        read.sort_by_key(|(_, defs)| defs.is_err());
        out.extend(read.into_iter().next());
    }
    out
}

fn scan_cell(ctx: &BinaryContext, nm: &str, krate: &str, pes: &[PathBuf]) -> Result<Scan, String> {
    // What the cell cache recorded of the link that made the image it restored.
    let mut restored = restored_facts(&ctx.root, &ctx.arch, krate);
    if restored.len() == 1 {
        return match restored.remove(0) {
            (image, Ok(defs)) => judge_image(ctx, nm, krate, pes, &defs, &image),
            (_, Err(why)) => Ok(Scan::Skipped(format!("{krate}: {why}"))),
        };
    }
    let (output, image) = match unit_of(&ctx.root, &ctx.arch, krate, pes) {
        Ok(u) => u,
        Err(e) => return Ok(Scan::Skipped(format!("{krate}: {e}"))),
    };
    let mtime = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    if mtime(&image) < mtime(&output) {
        return Ok(Scan::Skipped(format!(
            "{krate}: {} is older than its build-script output (the link did not finish)",
            image.display()
        )));
    }
    let line = fs::read_to_string(&output).map_err(|e| format!("{}: {e}", output.display()))?;
    let mut archives = link_archives(&line, &ctx.root);
    // An image the cell cache restored after this unit's build script last ran was linked
    // somewhere else, from the archives its marker's depfile names. The shard's `output` is
    // the link line of an OLDER real link, and its content-addressed body blobs can be an
    // older Rust body: read against them, a hit-restored cdfs.exe "shadowed"
    // KeInitializeSpinLock with a cdfs_rust that no longer defines it on amd64 (20 false
    // NEW rows in one incremental tree, 20261221-010645-cvLdow). The import libraries and
    // the other paths in the unit are the same files either way, so only the blobs change.
    let marker = PathBuf::from(format!("{}.cell-cache", image.display()));
    if mtime(&marker) > mtime(&output) {
        // A body archive inside the unit's own out/ dir (body-storage/<hash>/lib<x>_rust.a) is
        // the one THIS unit's build script last wrote, at the same path whatever its content,
        // and the hit did not rewrite it: mountmgr's held a KeInitializeSpinLock that the
        // restored image's body no longer defines. Nothing here says which body that is, so
        // say so instead of judging the image against it.
        if let Some(local) = archives.iter().find(|a| unit_local_body(a)) {
            return Ok(Scan::Skipped(format!(
                "{krate}: restored by the cell cache after this unit's last link, and its body \
                 archive {} is unit-local, so it may predate the image (judged where it was linked)",
                local.display()
            )));
        }
        archives = with_restored_blobs(archives, &fs::read_to_string(&marker).unwrap_or_default());
    }
    let mut defs = Defs::default();
    for a in archives {
        if !a.is_file() {
            return Ok(Scan::Skipped(format!(
                "{krate}: linked archive {} is gone",
                a.display()
            )));
        }
        let arg = a.to_string_lossy().into_owned();
        let text = ctx.command(
            nm,
            &[
                "-A".into(),
                "--defined-only".into(),
                "--extern-only".into(),
                arg,
            ],
        )?;
        add_defs(&text, &mut defs);
    }
    judge_image(ctx, nm, krate, pes, &defs, &image)
}

fn judge_image(
    ctx: &BinaryContext,
    nm: &str,
    krate: &str,
    pes: &[PathBuf],
    defs: &Defs,
    image: &Path,
) -> Result<Scan, String> {
    let data = fs::read(image).map_err(|e| format!("{}: {e}", image.display()))?;
    let imports = Pe::new(&data)
        .and_then(|pe| pe.imports())
        .map_err(|e| format!("{}: {e}", image.display()))?;
    let symtab =
        super::shim_members::pe_symbols(&ctx.command(nm, &[image.to_string_lossy().into_owned()])?);
    let image_syms = (!symtab.is_empty()).then_some(&symtab);
    let shown = pes
        .first()
        .and_then(|p| p.strip_prefix(&ctx.build_dir).ok())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| krate.to_string());
    Ok(Scan::Found(
        shadows(defs, &imports, image_syms, &ctx.arch)
            .into_iter()
            .map(|s| (shown.clone(), s))
            .collect(),
    ))
}

/// Baseline rows for this arch: `<arch>\t<image>: <symbol> <- <dll>`.
fn row(arch: &str, image: &str, s: &Shadow) -> String {
    format!("{arch}\t{image}: {} <- {}", s.symbol, s.dll)
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    if !ctx.build_dir.is_dir() {
        return Err(format!("no such build dir: {}", ctx.build_dir.display()));
    }
    let nm = ctx.root.join(".build-tools/llvm-mingw/bin/llvm-nm");
    if !nm.is_file() {
        return Err(format!("llvm-nm not found at {}", nm.display()));
    }
    let nm = nm.to_string_lossy().into_owned();
    let cells = live_cells(&ctx.build_dir);
    if cells.is_empty() {
        return Err(format!(
            "no linked cell in {}; fix: ./vibeos-cli build --arch {}",
            ctx.build_dir.display(),
            ctx.arch
        ));
    }
    let scans: Vec<Result<Scan, String>> = cells
        .par_iter()
        .map(|(krate, pes)| scan_cell(ctx, &nm, krate, pes))
        .collect();
    let (mut found, mut skipped, mut scanned) = (Vec::new(), Vec::new(), 0usize);
    for s in scans {
        match s? {
            Scan::Found(f) => {
                scanned += 1;
                found.extend(f);
            }
            Scan::Skipped(why) => skipped.push(why),
        }
    }
    let base_text = fs::read_to_string(ctx.root.join(BASELINE)).unwrap_or_default();
    let base: BTreeSet<&str> = base_text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    let (mut out, mut new, mut known, mut allowed_n) = (String::new(), 0, 0, 0);
    found.sort();
    for (image, s) in &found {
        let r = row(&ctx.arch, image, s);
        let tag = if allowed(&s.crates) {
            allowed_n += 1;
            continue;
        } else if base.contains(r.as_str()) {
            known += 1;
            "known"
        } else {
            new += 1;
            "NEW  "
        };
        out.push_str(&format!(
            "  [{tag}] {r} (defined by {})\n",
            s.crates.join(", ")
        ));
    }
    let mut head = format!(
        "{RULE}: {}: {scanned} cell(s) scanned, {} skipped; {} shadowed import(s): {new} NEW, \
         {known} baselined, {allowed_n} allowed\n",
        ctx.arch,
        skipped.len(),
        new + known
    );
    for why in &skipped {
        head.push_str(&format!("  #SKIPPED {why}\n"));
    }
    if new > 0 {
        out.push_str(
            "\nA NEW row: this image imports a function its own Rust also defines, and the import \
             won. Delete the copy if the import is meant; move the archive ahead of the import \
             library if the copy is meant; baseline the row only with an owner and a reason.\n",
        );
    }
    if scanned == 0 {
        return Err(format!("{head}{RULE}: no cell could be scanned"));
    }
    if !skipped.is_empty() {
        head.push_str(&format!("JUDGED ONLY {scanned} of {} cells\n", scanned + skipped.len()));
        if too_few(scanned, skipped.len()) {
            head.push_str(
                "Nothing to do in a lane: the gate judges them. A cell the cell cache restored can be \
                 judged once it has been linked by a tool that records link facts.\n",
            );
        }
    }
    let out = CheckOutput::new(format!("{head}{out}"), if new > 0 { 1 } else { 0 });
    let missing = if too_few(scanned, skipped.len()) { skipped } else { vec![] };
    Ok(out.reading(scanned, missing))
}

/// Whether so few cells were judged that finding nothing means nothing: fewer than half.
///
/// The skipped ones are nearly all cells that the cell cache restored from an entry without
/// link facts, which real links record since 24 December 2026. Of those only the ones with a
/// unit-local body, up to about 230 an arch, cannot be judged in a tree that linked them once:
/// 45 of the 46 gates of 22 to 24 December judged 66 to 99% of the cells and one none, so a
/// stricter limit would stop good batches. A seeded tree passed with 4 of 708.
/// Planned end: once every entry has them (roadmap, "scan_import_shadows can't judge a cell
/// that an older cell-cache entry restored"), every skipped cell is missing, and this goes.
fn too_few(scanned: usize, skipped: usize) -> bool {
    scanned < skipped
}

#[cfg(test)]
mod tests {
    use super::*;

    const NM: &str = "\
/b/blob:advapi32_rust-1a2b3c4d5e6f7a8b.advapi32_rust.x-cgu.0.rcgu.o: 00000000 T RegOpenKeyExW
/b/blob:cryptlib_rust-1a2b3c4d5e6f7a8b.cryptlib_rust.y-cgu.0.rcgu.o: 00000000 T MD4Init
/b/blob:cryptlib_rust-1a2b3c4d5e6f7a8b.cryptlib_rust.y-cgu.0.rcgu.o: 00000010 W memcpy
/b/blob:cnt_rust-1a2b3c4d5e6f7a8b.cnt_rust.z-cgu.0.rcgu.o: 00000000 T memset
/b/libntdll.a:ntdll.dll: 00000000 T MD4Init
/b/libntdll.a:ntdll.dll: 00000000 I __imp_MD4Init
/b/libntdll.a:ntdll.dll: 00000000 T memset
/b/libntdll.a:ntdll.dll: 00000000 T memcpy
/b/libntdll.a:ntdll.dll: 00000000 T NtClose
/b/libshell32_delayed.a:libshell32_delayed.delay.o: 00000000 T SHAllocShared
";

    fn imports(rows: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
        rows.iter()
            .map(|(d, n)| (d.to_string(), n.iter().map(|s| s.to_string()).collect()))
            .collect()
    }

    #[test]
    fn a_rust_definition_whose_import_won_is_a_shadow() {
        let mut d = Defs::default();
        add_defs(NM, &mut d);
        let imp = imports(&[("ntdll.dll", &["MD4Init", "memset", "memcpy", "NtClose"])]);
        let got = shadows(&d, &imp, None, "amd64");
        let names: Vec<_> = got
            .iter()
            .map(|s| (s.symbol.as_str(), s.crates.join(",")))
            .collect();
        // memcpy is only a WEAK Rust definition and NtClose has none: neither is a copy.
        assert_eq!(
            names,
            [
                ("MD4Init", "cryptlib_rust".into()),
                ("memset", "cnt_rust".into())
            ]
        );
        assert!(!allowed(&got[0].crates) && allowed(&got[1].crates));
    }

    #[test]
    fn a_member_the_link_never_loaded_is_not_a_shadow() {
        let nm = "\
/b/blob:cryptlib_rust-1a2b3c4d5e6f7a8b.cryptlib_rust.y-cgu.4.rcgu.o: 00000000 T MD4Init
/b/blob:cryptlib_rust-1a2b3c4d5e6f7a8b.cryptlib_rust.y-cgu.4.rcgu.o: 00000040 T MD4Final
/b/blob:cryptlib_rust-1a2b3c4d5e6f7a8b.cryptlib_rust.y-cgu.6.rcgu.o: 00000000 T rc4_init
/b/blob:body_rust-1a2b3c4d5e6f7a8b.body_rust.z-cgu.0.rcgu.o: 00000000 T SHAllocShared
/b/blob:body_rust-1a2b3c4d5e6f7a8b.body_rust.z-cgu.0.rcgu.o: 00000040 T DllMain
/b/libntdll.a:ntdll.dll: 00000000 T MD4Init
/b/libntdll.a:ntdll.dll: 00000000 T MD4Final
/b/libshell32.a:shell32.dll: 00000000 T SHAllocShared
";
        let mut d = Defs::default();
        add_defs(nm, &mut d);
        let imp = imports(&[
            ("ntdll.dll", &["MD4Init", "MD4Final"]),
            ("shell32.dll", &["SHAllocShared"]),
        ]);
        // The image's symbol table: the thunk names, rc4_init and DllMain, not cgu.4's code.
        let image: BTreeSet<String> = [
            "MD4Init",
            "MD4Final",
            "SHAllocShared",
            "rc4_init",
            "DllMain",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let got: Vec<_> = shadows(&d, &imp, Some(&image), "amd64")
            .into_iter()
            .map(|s| s.symbol)
            .collect();
        // cgu.4 was never loaded (only its own names, which the thunks also carry, are in the
        // image); the body member was, for DllMain, so its SHAllocShared copy lost.
        assert_eq!(got, ["SHAllocShared"]);
    }

    #[test]
    fn a_copy_the_image_does_not_import_won_the_link() {
        let mut d = Defs::default();
        add_defs(NM, &mut d);
        assert!(shadows(&d, &imports(&[("ntdll.dll", &["NtClose"])]), None, "amd64").is_empty());
    }

    #[test]
    fn a_delay_import_object_is_not_an_import_library() {
        let mut d = Defs::default();
        add_defs(NM, &mut d);
        assert!(!d.thunks.contains_key("SHAllocShared"));
    }

    #[test]
    fn i386_matches_the_exact_decorated_symbol() {
        let nm = "\
/b/blob:k_rust-1a2b3c4d5e6f7a8b.k_rust.x-cgu.0.rcgu.o: 00000000 T _KeInitializeSpinLock
/b/blob:k_rust-1a2b3c4d5e6f7a8b.k_rust.x-cgu.0.rcgu.o: 00000000 T @InterlockedIncrement@4
/b/libntoskrnl.a:ntoskrnl.exe: 00000000 T _KeInitializeSpinLock@4
/b/libntoskrnl.a:ntoskrnl.exe: 00000000 T @InterlockedIncrement@4
";
        let mut d = Defs::default();
        add_defs(nm, &mut d);
        let imp = imports(&[(
            "ntoskrnl.exe",
            &["KeInitializeSpinLock", "InterlockedIncrement"],
        )]);
        let got: Vec<_> = shadows(&d, &imp, None, "i386")
            .into_iter()
            .map(|s| s.symbol)
            .collect();
        // The cdecl `_KeInitializeSpinLock` binds nothing beside the stdcall export.
        assert_eq!(got, ["@InterlockedIncrement@4"]);
        assert_eq!(import_name("_MD4Update@12", "i386"), "MD4Update");
        assert_eq!(import_name("_strlen", "i386"), "strlen");
        assert_eq!(import_name("@Foo@8", "i386"), "Foo");
        assert_eq!(import_name("_Foo@8", "amd64"), "_Foo@8");
    }

    #[test]
    fn the_link_line_is_the_archives_in_order_mapped_from_the_canonical_root() {
        let out = "\
cargo:rustc-link-arg=-Wl,--whole-archive
cargo:rustc-link-arg=/tmp/vibeos/sdk/lib/rust/target/x/out/objs/libwine.a
cargo:rerun-if-changed=/tmp/vibeos/x.spec
cargo:rustc-link-arg=/home/u/store/v1/blobs/sha256/44/4496f7
cargo:rustc-link-arg=/tmp/vibeos/out/implib-gen/libntdll.a
cargo:rustc-link-arg=--entry=DllMain
";
        let got = link_archives(out, Path::new("/w"));
        assert_eq!(
            got,
            [
                PathBuf::from("/w/sdk/lib/rust/target/x/out/objs/libwine.a"),
                PathBuf::from("/home/u/store/v1/blobs/sha256/44/4496f7"),
                PathBuf::from("/w/out/implib-gen/libntdll.a"),
            ]
        );
    }

    #[test]
    fn a_restored_image_reads_its_own_body_blobs_not_the_stale_link_lines() {
        let stale = vec![
            PathBuf::from("/r/target/u/out/implib-gen/libntoskrnl.a"),
            PathBuf::from("/s/v1/blobs/sha256/63/63old"),
            PathBuf::from("/s/v1/blobs/sha256/1c/1cshared"),
        ];
        let marker = "/r/target/x/cdfs.exe: /r/src/a.rs /s/v1/blobs/sha256/1c/1cshared /s/v1/blobs/sha256/75/75new /r/b.a\n";
        let got = with_restored_blobs(stale, marker);
        assert_eq!(
            got,
            [
                PathBuf::from("/r/target/u/out/implib-gen/libntoskrnl.a"),
                PathBuf::from("/s/v1/blobs/sha256/1c/1cshared"),
                PathBuf::from("/s/v1/blobs/sha256/75/75new"),
            ]
        );
    }
    /// A tree with one cell, `x-cargo`; `link` is a real build in a unit, `hit` a cache hit.
    struct Tree(PathBuf, u64);
    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    impl Tree {
        const RELEASE: &'static str = "sdk/lib/rust/target/cell-link-v1-i386-3/t/release";
        fn new() -> Tree {
            static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let name = format!("import-shadows-{}-{n}", std::process::id());
            let t = Tree(std::env::temp_dir().join(name), 0);
            t.put(
                "sdk/lib/rust/x-cargo/Cargo.toml",
                "[[bin]]\nname = \"x-y\"\n",
            );
            t
        }
        fn put(&self, rel: &str, text: &str) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        }
        /// Unit `n`'s script run and the link that read it; the image is a hard link, as cargo's.
        fn link(&mut self, n: u64, image: &str) {
            self.1 += 1;
            let print = n * 0x0102_0304_0506_0708 + self.1;
            let hex: String = print
                .to_le_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let r = Self::RELEASE;
            self.put(&format!("{r}/build/x-cargo-{n:016x}/output"), "cargo:x\n");
            self.put(
                &format!("{r}/.fingerprint/x-cargo-{n:016x}/run-build-script-build-script-build"),
                &hex,
            );
            let bin = n + 0xb0;
            self.put(
                &format!("{r}/.fingerprint/x-cargo-{bin:016x}/bin-x-y.json"),
                &format!("{{\"deps\":[[1,\"panic_common\",false,7],[2,\"build_script_build\",false,{print}]]}}"),
            );
            let built = self.put(&format!("{r}/deps/x_y-{bin:016x}.exe"), image);
            let out = self.0.join(r).join("x-y.exe");
            let _ = fs::remove_file(&out);
            let _ = fs::remove_file(self.0.join(r).join("x-y.exe.cell-cache"));
            fs::hard_link(built, out).unwrap();
        }
        fn hit(&self, image: &str, marker: &str) {
            let r = self.0.join(Self::RELEASE);
            let _ = fs::remove_file(r.join("x-y.exe"));
            self.put(&format!("{}/x-y.exe", Self::RELEASE), image);
            self.put(&format!("{}/x-y.exe.cell-cache", Self::RELEASE), marker);
        }
        fn age(&self, n: u64, secs: u64) {
            let t = std::time::SystemTime::now() - std::time::Duration::from_secs(secs);
            let p = self
                .0
                .join(format!("{}/build/x-cargo-{n:016x}/output", Self::RELEASE));
            fs::File::options()
                .write(true)
                .open(p)
                .unwrap()
                .set_modified(t)
                .unwrap();
        }
        fn picked(&self) -> Result<u64, String> {
            let (output, image) = unit(&self.0, "i386", "x-cargo")?;
            assert!(image.ends_with("x-y.exe"));
            let dir = file_name(output.parent().unwrap());
            Ok(u64::from_str_radix(dir.rsplit_once('-').unwrap().1, 16).unwrap())
        }
    }

    #[test]
    fn of_two_units_the_one_the_image_was_linked_in_counts_whatever_their_dates() {
        let mut t = Tree::new();
        t.link(1, "old");
        assert_eq!(t.picked(), Ok(1), "one unit");
        t.link(2, "new");
        for (one, two) in [(90, 10), (10, 90)] {
            t.age(1, one);
            t.age(2, two);
            assert_eq!(t.picked(), Ok(2));
        }
        // A switch back links in the first unit again; the second stays, newer.
        t.link(1, "old again");
        t.age(1, 90);
        t.age(2, 10);
        assert_eq!(t.picked(), Ok(1));
        // A copied tree has the bytes but not the hard link.
        let image = t.0.join(Tree::RELEASE).join("x-y.exe");
        let bytes = fs::read(&image).unwrap();
        fs::remove_file(&image).unwrap();
        fs::write(&image, bytes).unwrap();
        assert_eq!(t.picked(), Ok(1));
        // Bytes no unit here linked: nothing to go by.
        fs::write(&image, "elsewhere").unwrap();
        assert!(t
            .picked()
            .unwrap_err()
            .contains("2 build-script units, and nothing records"));
    }

    #[test]
    fn a_restored_cell_is_judged_by_its_facts_only_beside_their_image() {
        // A tree that never linked the cell: no build-script unit at all.
        let t = Tree::new();
        let nm = "/t/libk.a:k.dll: 0 T Foo\n/b/libx_rust.a:x_rust-1.x.0.rcgu.o: 0 T Foo\n\
                  /b/libx_rust.a:x_rust-1.x.0.rcgu.o: 1 T own\n";
        let mut linked = Defs::default();
        add_defs(nm, &mut linked);
        let facts = format!("{}/x-cargo.cell-objs/{}", Tree::RELEASE, link_facts::FILE);
        t.put(&facts, &link_facts::write(&linked, b"image"));
        t.hit("image", "x-y.exe: a\n");
        assert!(unit(&t.0, "i386", "x-cargo").is_err());
        let restored = |t: &Tree| restored_facts(&t.0, "i386", "x-cargo");
        let defs = restored(&t).remove(0).1.unwrap();
        let imports = BTreeMap::from([("k.dll".to_string(), vec!["Foo".to_string()])]);
        let symbols = BTreeSet::from(["own".to_string()]);
        let found = shadows(&defs, &imports, Some(&symbols), "i386");
        assert_eq!(found, shadows(&linked, &imports, Some(&symbols), "i386"));
        assert_eq!(found.len(), 1, "the planted duplicate");
        t.hit("another image", "x-y.exe: a\n");
        assert!(restored(&t).remove(0).1.unwrap_err().contains("another image"));
        // Linked since: the facts are not of this link, whatever is left of them.
        fs::remove_file(t.0.join(Tree::RELEASE).join("x-y.exe.cell-cache")).unwrap();
        assert!(restored(&t).is_empty());
    }

    #[test]
    fn of_two_targets_the_one_the_images_depfile_names_counts() {
        let mut t = Tree::new();
        t.link(1, "new");
        let old = "sdk/lib/rust/target/cell-link-v1-i386-3/old/release/build/x-cargo-0000000000000009";
        t.put(&format!("{old}/output"), "cargo:x\n");
        let pe = t.put("build-i386/x.dll", "MZ");
        let picked = || unit_of(&t.0, "i386", "x-cargo", std::slice::from_ref(&pe)).map(|(o, _)| o);
        assert!(picked().unwrap_err().contains("for 2 targets"));
        let new = format!("{}/build/x-cargo-0000000000000001/output", Tree::RELEASE);
        t.put("build-i386/x.dll.d", &format!("x.dll: /tmp/vibeos/{new} /tmp/vibeos/sdk/lib/rust/x-cargo/build.rs\n"));
        assert_eq!(picked(), Ok(t.0.join(new)));
        // After a hit the depfile names no unit; cmake's spec still names the current target.
        t.put("build-i386/x.dll.d", "x.dll: /tmp/vibeos/sdk/lib/rust/x-cargo/build.rs\n");
        assert!(picked().is_err());
        t.put("build-i386/x.cell-cache", &format!("s\nout\t/tmp/vibeos/{}/x-y.exe\n", Tree::RELEASE));
        assert!(picked().unwrap().starts_with(t.0.join(Tree::RELEASE)));
        // A depfile without its image is what a retired module leaves.
        assert_eq!(live_cells(&t.0.join("build-i386")).len(), 1);
        fs::remove_file(&pe).unwrap();
        assert!(live_cells(&t.0.join("build-i386")).is_empty());
    }

    #[test]
    fn fewer_than_half_the_cells_is_too_few() {
        assert!(too_few(4, 704) && too_few(0, 708));
        assert!(!too_few(474, 234) && !too_few(709, 0) && !too_few(354, 354));
    }

    #[test]
    fn an_image_whose_script_run_is_gone_is_not_judged_by_another() {
        let mut t = Tree::new();
        t.link(1, "old");
        t.link(2, "new");
        let r = t.0.join(Tree::RELEASE);
        fs::remove_dir_all(r.join("build/x-cargo-0000000000000002")).unwrap();
        assert!(t.picked().unwrap_err().contains("which has no output here"));
        fs::remove_dir_all(r.join(".fingerprint/x-cargo-0000000000000002")).unwrap();
        assert!(t.picked().unwrap_err().contains("is gone"));
    }

    #[test]
    fn a_restored_image_is_judged_by_the_unit_its_marker_names() {
        let mut t = Tree::new();
        t.link(1, "old");
        let names = |n: u64| {
            format!("x.exe: /r/release/build/x-cargo-{n:016x}/out/objs/a.o /r/release/build/xx-cargo-{n:016x}/out/b\n")
        };
        // A lone unit stands in, whether the marker names it, another, or none.
        for marker in [names(1), names(7), "x.exe: /r/a.rs\n".into()] {
            t.hit("cached", &marker);
            assert_eq!(t.picked(), Ok(1));
        }
        t.link(2, "new");
        for (one, two) in [(90, 10), (10, 90)] {
            t.age(1, one);
            t.age(2, two);
            for n in [1, 2] {
                t.hit("cached", &names(n));
                assert_eq!(t.picked(), Ok(n));
            }
        }
        t.hit("cached", &names(7));
        assert!(t.picked().unwrap_err().contains("which has no output here"));
        t.hit("cached", "x.exe: /r/a.rs\n");
        assert!(t.picked().unwrap_err().contains("nothing records"));
    }

    #[test]
    fn a_depfile_names_its_cell_by_build_script() {
        let dep = "x.dll: /tmp/vibeos/sdk/lib/rust/cnt-rust/build.rs \
                   /tmp/vibeos/sdk/lib/rust/hdaudbus-cargo/build.rs";
        assert_eq!(
            cells_named(dep).into_iter().collect::<Vec<_>>(),
            ["hdaudbus-cargo"]
        );
        assert_eq!(
            bin_names("[[bin]]\nname = \"hdaudbus\"\npath = \"src/main.rs\"\n"),
            ["hdaudbus"]
        );
    }
}
