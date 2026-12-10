//! `tools/codegen export-census` and `tools/codegen msvcrt-export-coverage`: for every
//! export a DLL declares, say what actually backs it (Rust, C, or neither), measured from
//! the BINARIES.
//!
//! Ported from tools/export_census.py and tools/msvcrt_export_coverage.py, and proven
//! byte-identical against them on real build trees. The reasoning those files carried is
//! kept here because it is the tool's contract.
//!
//! WHY: "how far along is msvcrt?" was answered from prose for months, and the prose was
//! wrong twice in two days: once because the headline counted only the Wine-derived `.c`
//! and skipped `reactos/`, once because the build tree was three days stale, so three
//! landed waves still read as C. So: no prose, no allowlist, no source scanning. The
//! `.spec` says what the DLL exports; the build tree says who defines each symbol; the
//! linker's own command line says in what ORDER it would pick.
//!
//! WHAT "BACKS AN EXPORT" MEANS is link order, and nothing else:
//!   1. the MODULE's own objects: always linked, never lazily, so they win outright. The
//!      `va_start` trampolines live here (stable Rust cannot define a C-variadic function).
//!   2. any archive inside `--whole-archive`: every member is linked, so it beats every
//!      lazy archive after it. This is how the Rust cohab wins.
//!   3. the remaining archives, in command-line order, pulled member by member.
//! A cohab flip is exactly "the Rust archive got to a name first", and
//! `--allow-multiple-definition` makes the loser silent. That silence is why we ask the
//! binaries instead of the sources.
//!
//! NOT A PORT CANDIDATE, counted apart so "still C" is not overstated nor "done" inflated:
//! `stub` (spec2def's failing body), `forward` (the export table names another DLL), a
//! module object (the trampolines), and an archive that is not this module's own C
//! (`libcrtmath.a`; or an import library: msvcrt's `memmove` resolves through
//! `libntdll.a`, a `jmp *__imp_memmove` into ntdll, where it is already Rust).
//!
//! STALENESS: a census off an old build tree is not a weaker answer, it is a wrong one
//! that looks identical to a right one. If any workspace `.rs` is newer than the DLL this
//! refuses and says to rebuild.
//!
//! FLEET ISOLATION: reads THIS worktree's build-<arch> only.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use regex::Regex;

use crate::win10_surface::{path_key, py_space, py_split, rglob_match, splitlines, PyJson};

/// A DLL whose exports we can account for. `own_c` names the archive holding the module's
/// OWN C bodies, the only thing that tells "not ported yet" from "another lane's".
pub struct Module {
    pub spec: String,
    pub dll: String,
    /// No DLL links msvcrt_static since 2026-10-04; kept so a relink would be named rather
    /// than misfiled as some other archive.
    pub own_c: &'static str,
    pub rust: &'static str,
    /// spec2def's object holding NOTHING but stub bodies. An export backed by it is a stub
    /// whatever its spec line says: msvcrt's `_cprintf_p` family reaches it through
    /// `@ stub _cprintf_p(str)`, whose argument list reads as a normal entry.
    pub stubs_obj: String,
}

/// `--module` choices, in the order argparse lists them (sorted).
pub const MODULE_NAMES: &[&str] = &["crtdll", "msvcrt", "msvcrt20", "msvcrt40"];

/// The i386-only legacy CRTs are cargo cells over msvcrt's body crate; their own behaviour
/// is in it too, under CRTDLL_/MSVCRT20_ names their specs map.
pub fn module(name: &str) -> Option<Module> {
    MODULE_NAMES.contains(&name).then(|| Module {
        spec: format!("dll/win32/{name}/{name}.spec"),
        dll: format!("dll/win32/{name}/{name}.dll"),
        own_c: "libmsvcrt_static.a",
        rust: "libmsvcrt_crt_cargo.a",
        stubs_obj: format!("{name}_stubs.rs.obj"),
    })
}

/// The arches a `-arch=` spec filter can name, per build. A name absent here (and from
/// [`UNBUILT_ARCH_TAGS`]) is a spec typo, refused rather than passed through.
fn arch_tags(arch: &str) -> &'static [&'static str] {
    match arch {
        "i386" => &["i386", "win32"],
        "amd64" => &["x86_64", "win64"],
        _ => &["arm64", "win64"],
    }
}

/// Real spec2def arches with no build here. `arm` is 32-bit ARM; msvcrt.spec carries a full
/// set of `-arch=arm` C++ ABI thunks. Named rather than tolerated, because the alternative
/// is accepting any tag, and a typo'd one would drop its export from every census unseen.
const UNBUILT_ARCH_TAGS: &[&str] = &["arm"];

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("static regex"))
}

/// Python's `repr()` of a str, for messages that print a list.
pub(crate) fn py_repr(s: &str) -> String {
    if s.contains('\'') && !s.contains('"') {
        format!("\"{s}\"")
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}

fn read_text(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// `Path.name`.
fn name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `os.stat().st_mtime`, computed as CPython does, so ties compare the same.
fn mtime(p: &Path) -> Result<f64, String> {
    let m = fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(m.mtime() as f64 + m.mtime_nsec() as f64 * 1e-9)
}

fn nm(root: &Path) -> Result<PathBuf, String> {
    let nm = root.join(".build-tools/llvm-mingw/bin/llvm-nm");
    if !nm.is_file() {
        return Err(format!(
            "export_census: llvm-nm not found at {}",
            nm.display()
        ));
    }
    Ok(nm)
}

/// One symbol, every spelling it can be written as across arches: i386 PE prepends an
/// underscore and `__stdcall` appends `@<arg bytes>`; amd64/arm64 do neither.
fn spellings(name: &str) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = [
        name.to_owned(),
        name.split('@').next().unwrap_or("").to_owned(),
    ]
    .into();
    if name.starts_with('_') {
        let stripped: Vec<String> = out.iter().map(|n| n.chars().skip(1).collect()).collect();
        out.extend(stripped);
    }
    out
}

/// `export name -> (kind, backing symbol)` for one arch.
///
/// Three things here are easy to get wrong, and each silently moves the census:
///   * `extern` is the ONLY directive whose export name and backing symbol differ
///     (`@ extern _mbctype MSVCRT_mbctype`); otherwise the trailing word, when present, is
///     the implementation name.
///   * the backing symbol comes AFTER the argument list (`@ cdecl time(ptr) MSVCRT_time`).
///     A first-word regex finds `time`, misses it everywhere, and inflated one run by 22.
///   * `-arch=` restricts a line to some builds. Ignoring it counts i386's x87 and port-IO
///     surface against amd64, which inflated another run by 27.
pub fn parse_spec(path: &Path, arch: &str) -> Result<BTreeMap<String, (String, String)>, String> {
    static LINE: OnceLock<Regex> = OnceLock::new();
    static ARCH: OnceLock<Regex> = OnceLock::new();
    let line_re = re(
        &LINE,
        r"^\s*(?:@|\d+)\s+(\S+)((?:\s+-\S+)*)\s+(\S+?)\s*(\(.*\))?(?:\s+(\S+))?\s*$",
    );
    let arch_re = re(&ARCH, r"-arch=(\S+)");
    let text = read_text(path)?;
    let mut exports = BTreeMap::new();
    for raw in splitlines(&text, false) {
        let line = raw
            .split('#')
            .next()
            .unwrap_or("")
            .trim_end_matches(py_space);
        let Some(m) = line_re.captures(line) else {
            continue;
        };
        let directive = &m[1];
        let flags = m.get(2).map_or("", |g| g.as_str());
        let name = &m[3];
        if let Some(am) = arch_re.captures(flags) {
            let want = arch_tags(arch);
            let tags: Vec<&str> = am[1].split(',').collect();
            // spec2def accepts NEGATED tags: `-arch=!i386` is "every arch but i386", and
            // msvcrt.spec uses them for the C++ ABI thunks. Reading `!i386` as a positive
            // tag inverts the answer for that whole group.
            let yes: BTreeSet<&str> = tags
                .iter()
                .copied()
                .filter(|t| !t.starts_with('!'))
                .collect();
            let no: BTreeSet<&str> = tags.iter().filter_map(|t| t.strip_prefix('!')).collect();
            let known = |t: &&str| {
                ["i386", "amd64", "arm64"]
                    .iter()
                    .any(|a| arch_tags(a).contains(t))
                    || UNBUILT_ARCH_TAGS.contains(t)
            };
            let unknown: BTreeSet<&str> = yes
                .iter()
                .chain(no.iter())
                .copied()
                .filter(|t| !known(t))
                .collect();
            if !unknown.is_empty() {
                let list: Vec<String> = unknown.iter().map(|t| py_repr(t)).collect();
                return Err(format!(
                    "export_census: {}: unknown -arch= tag(s) [{}]",
                    name_of(path),
                    list.join(", ")
                ));
            }
            if no.iter().any(|t| want.contains(t)) {
                continue;
            }
            if !yes.is_empty() && !yes.iter().any(|t| want.contains(t)) {
                continue;
            }
        }
        let backing = m.get(5).map_or(name, |g| g.as_str());
        // `kernel32.GetLogicalDrives`: the export table names another DLL.
        let kind = if backing.contains('.') {
            "forward"
        } else {
            directive
        };
        exports.insert(name.to_owned(), (kind.to_owned(), backing.to_owned()));
    }
    Ok(exports)
}

/// `symbol -> member name` for every GLOBAL definition in an archive or object. Lowercase
/// nm codes are file-local: they cannot be what an export resolves to.
pub fn defined_in(nm: &Path, path: &Path) -> Result<HashMap<String, String>, String> {
    static LINE: OnceLock<Regex> = OnceLock::new();
    static STDCALL: OnceLock<Regex> = OnceLock::new();
    let line_re = re(&LINE, r"^(.*?):\s*([0-9a-fA-F]*)\s+(\w)\s+(\S+)$");
    let stdcall = re(&STDCALL, r"^[^@]+@\d+$");
    let r = Command::new(nm)
        .args(["--print-file-name", "--defined-only"])
        .arg(path)
        .output()
        .map_err(|e| format!("{}: {e}", nm.display()))?;
    let stdout = String::from_utf8_lossy(&r.stdout);
    let mut out = HashMap::new();
    for ln in splitlines(&stdout, false) {
        let Some(m) = line_re.captures(ln) else {
            continue;
        };
        let (who, kindc, sym) = (&m[1], &m[3], &m[4]);
        if !kindc.chars().all(char::is_uppercase) || sym == "@feat.00" {
            continue;
        }
        let last = who.rsplit(':').next().unwrap_or("");
        let member = name_of(Path::new(if last.is_empty() { who } else { last }));
        out.entry(sym.to_owned()).or_insert_with(|| member.clone());
        // i386 `__stdcall` decorates the DEFINITION (`__adj_fdiv_m16i@4`) while the spec
        // names the bare symbol, so key the undecorated spelling too, or every stdcall
        // export reads UNRESOLVED (12 of msvcrt's did).
        if stdcall.is_match(sym) {
            out.entry(sym.split('@').next().unwrap_or("").to_owned())
                .or_insert(member);
        }
    }
    Ok(out)
}

/// `(inputs, OUT_DIR)` of a cargo-cell link, from the depfile beside the PE; None if cmake.
///
/// A cell has no ninja link statement: reactos-link links it inside the cell's build script
/// and writes `<pe>.d` naming every input it read, under the canonical /tmp/vibeos path.
/// The import libraries it generated are not tracked inputs; they are read from implib-gen/.
fn cell_inputs(
    root: &Path,
    build: &Path,
    m: &Module,
) -> Result<Option<(Vec<PathBuf>, PathBuf)>, String> {
    let dep = build.join(format!("{}.d", m.dll));
    if !dep.is_file() {
        return Ok(None);
    }
    let text =
        String::from_utf8_lossy(&fs::read(&dep).map_err(|e| format!("{}: {e}", dep.display()))?)
            .into_owned();
    let mut inputs = vec![];
    let mut out_dir = None;
    for tok in py_split(&text) {
        let tok = tok.trim_end_matches(':');
        let p = match tok.strip_prefix("/tmp/vibeos/") {
            Some(rest) => root.join(rest),
            None => PathBuf::from(tok),
        };
        if tok.ends_with("/out/spec-gen/module_stubs.c") {
            out_dir = p.parent().and_then(Path::parent).map(Path::to_path_buf);
        }
        inputs.push(p);
    }
    match out_dir {
        Some(o) => Ok(Some((inputs, o))),
        None => Err(format!(
            "export_census: {} names no spec-gen/module_stubs.c — not a cell depfile",
            dep.display()
        )),
    }
}

fn dll_block(build: &Path, m: &Module) -> Result<String, String> {
    let ninja = build.join("build.ninja");
    if !ninja.is_file() {
        return Err(format!(
            "export_census: {} missing.\n  fix: ./vibeos-cli build --arch <a>",
            ninja.display()
        ));
    }
    let text = read_text(&ninja)?;
    let Some(at) = text.find(&format!("build {}:", m.dll)) else {
        return Err(format!(
            "export_census: no rule building {} in {}",
            m.dll,
            ninja.display()
        ));
    };
    // Python's `text[at : text.find(...)]`: a -1 end drops the final character.
    let end = text[at + 1..]
        .find("\nbuild ")
        .map_or(text.len().saturating_sub(1), |e| at + 1 + e);
    Ok(text[at..end.max(at)].to_owned())
}

/// Entries of `dir` whose name `matches`, sorted (`sorted(dir.glob(pat))`).
fn glob_sorted(dir: &Path, matches: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter(|e| matches(&e.file_name().to_string_lossy()))
                .map(|e| dir.join(e.file_name()))
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|p| path_key(p));
    out
}

/// The spec2def stubs object(s) a cargo cell compiled into its OUT_DIR.
///
/// Two layouts, both live: reactos-link's native-object path writes `native-<hash>.o`
/// beside a `native-<hash>.d` naming the source (the hash is of the path, so only the
/// depfile says what it is), and the older path wrote `objs/<hash>-module_stubs.o`. A tree
/// built before the switch keeps the old file, which is how a checker that knew only
/// `objs/` passed on a warm lane tree and failed batch 249's clean gate build.
pub fn cell_stub_objects(out_dir: &Path) -> Vec<PathBuf> {
    let mut found = glob_sorted(&out_dir.join("objs"), |n| n.ends_with("-module_stubs.o"));
    for dep in glob_sorted(out_dir, |n| {
        n.starts_with("native-") && n.ends_with(".d") && n.len() >= 9
    }) {
        let obj = dep.with_extension("o");
        let names_stubs = fs::read(&dep)
            .is_ok_and(|b| String::from_utf8_lossy(&b).contains("/spec-gen/module_stubs.c"));
        if obj.is_file() && names_stubs {
            found.push(obj);
        }
    }
    found.sort_by_key(|p| path_key(p));
    found
}

/// The objects linked DIRECTLY into the DLL: the build statement's explicit inputs.
///
/// Not a glob of the target's `CMakeFiles/*.dir`: a deleted source leaves its object behind
/// there, and the glob counted msvcrt's five retired `rust_*_shim.c.obj` as live providers
/// of 113 exports for weeks after the shims became va_entry! thunks in the Rust archive.
pub fn module_objects(root: &Path, build: &Path, m: &Module) -> Result<Vec<PathBuf>, String> {
    if let Some((_, out_dir)) = cell_inputs(root, build, m)? {
        return Ok(cell_stub_objects(&out_dir));
    }
    let block = dll_block(build, m)?;
    let statement = block.split('\n').next().unwrap_or("");
    let after = statement.split_once(':').map_or("", |(_, r)| r);
    let explicit = after.split('|').next().unwrap_or("");
    Ok(py_split(explicit)
        .into_iter()
        .skip(1) // the rule
        .filter(|t| t.ends_with(".obj"))
        .map(|t| build.join(t))
        .collect())
}

/// `(whole_archive, lazy_archives)` straight out of the link, in command-line order.
///
/// Read from the generator's own output rather than restated, because a hand-kept list of
/// link inputs drifts the first time someone adds a library. `LINK_FLAGS` matters too:
/// msvcrt's `memmove` comes from a compiler-rt archive named only there.
pub fn link_inputs(
    root: &Path,
    build: &Path,
    m: &Module,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    if let Some((inputs, out_dir)) = cell_inputs(root, build, m)? {
        // The cell whole-archives its body crate; everything else it links is lazy: the
        // other archives it read, then the import libraries.
        let archives: Vec<PathBuf> = inputs
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "a") && p.is_file())
            .collect();
        let (whole, mut lazy): (Vec<PathBuf>, Vec<PathBuf>) =
            archives.into_iter().partition(|p| name_of(p) == m.rust);
        lazy.extend(glob_sorted(&out_dir.join("implib-gen"), |n| {
            n.ends_with(".a")
        }));
        return Ok((whole, lazy));
    }
    let block = dll_block(build, m)?;
    let (mut whole, mut lazy, mut in_whole) = (vec![], vec![], false);
    for var in ["LINK_LIBRARIES", "LINK_FLAGS"] {
        let r = Regex::new(&format!(r"(?m)^\s*{var} = (.*)$")).expect("static regex");
        let Some(c) = r.captures(&block) else {
            continue;
        };
        for tok in py_split(&c[1]) {
            if tok.ends_with("--whole-archive") {
                in_whole = true;
                continue;
            }
            if tok.ends_with("--no-whole-archive") {
                in_whole = false;
                continue;
            }
            if !tok.ends_with(".a") {
                continue;
            }
            let p = if Path::new(tok).is_absolute() {
                PathBuf::from(tok)
            } else {
                build.join(tok)
            };
            if p.is_file() {
                if in_whole {
                    whole.push(p)
                } else {
                    lazy.push(p)
                }
            }
        }
    }
    Ok((whole, lazy))
}

fn require_fresh(root: &Path, build: &Path, m: &Module, arch: &str) -> Result<(), String> {
    let dll = build.join(&m.dll);
    if !dll.is_file() {
        return Err(format!(
            "export_census: {} missing.\n  fix: ./vibeos-cli build --arch {arch}",
            dll.display()
        ));
    }
    let (mut newest, mut newest_rel) = (0.0f64, String::new());
    for src in rglob_match(&root.join("sdk/lib/rust"), |n| n.ends_with(".rs")) {
        if src.to_string_lossy().contains("/target") {
            continue;
        }
        let t = mtime(&src)?;
        if t > newest {
            newest = t;
            newest_rel = src.strip_prefix(root).unwrap_or(&src).display().to_string();
        }
    }
    if newest > mtime(&dll)? {
        return Err(format!(
            "export_census: build-{arch} is STALE — {newest_rel} is newer than {}. A census \
             off an old tree is not a weaker answer, it is a wrong one that looks exactly like \
             a right one; three landed waves once read as still-C this way.\n  fix: \
             ./vibeos-cli build --arch {arch}",
            m.dll
        ));
    }
    Ok(())
}

/// One label's exports, `(name, member)`, in the order they were filed.
pub type Buckets = Vec<(String, Vec<(String, String)>)>;

pub struct Census {
    pub module: String,
    pub arch: String,
    pub total: usize,
    pub buckets: Buckets,
}

impl Census {
    pub fn bucket(&self, label: &str) -> Option<&[(String, String)]> {
        self.buckets
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, v)| v.as_slice())
    }
}

fn file(buckets: &mut Buckets, label: String, row: (String, String)) {
    match buckets.iter_mut().find(|(l, _)| *l == label) {
        Some((_, v)) => v.push(row),
        None => buckets.push((label, vec![row])),
    }
}

pub fn census(root: &Path, module_name: &str, arch: &str) -> Result<Census, String> {
    let m = module(module_name).ok_or_else(|| format!("export_census: no module {module_name}"))?;
    let build = root.join(format!("build-{arch}"));
    if !build.is_dir() {
        return Err(format!(
            "export_census: no build-{arch} in THIS worktree — generated artifacts never come \
             from a sibling's.\n  fix: ./vibeos-cli build --arch {arch}"
        ));
    }
    require_fresh(root, &build, &m, arch)?;
    let nm = nm(root)?;

    let (whole, lazy) = link_inputs(root, &build, &m)?;
    // Resolution order, most-preferred first: module objects are neither lazy nor an
    // archive, so they precede everything; --whole-archive members precede every lazy one.
    let objs = module_objects(root, &build, &m)?;
    // A cell's only module objects ARE its spec2def stubs, whatever the file is called.
    let cell_stubs: BTreeSet<String> = if cell_inputs(root, &build, &m)?.is_some() {
        objs.iter().map(|o| name_of(o)).collect()
    } else {
        BTreeSet::new()
    };
    let mut mod_objs: HashMap<String, String> = HashMap::new();
    for obj in &objs {
        for sym in defined_in(&nm, obj)?.into_keys() {
            mod_objs.entry(sym).or_insert_with(|| name_of(obj));
        }
    }
    let mut providers: Vec<(String, HashMap<String, String>)> =
        vec![("module-obj".into(), mod_objs)];
    for a in whole.iter().chain(&lazy) {
        providers.push((name_of(a), defined_in(&nm, a)?));
    }

    let exports = parse_spec(&root.join(&m.spec), arch)?;
    let mut buckets: Buckets = vec![];
    for (name, (kind, backing)) in &exports {
        if kind == "stub" || kind == "forward" {
            file(&mut buckets, kind.clone(), (name.clone(), String::new()));
            continue;
        }
        // The spelling the spec writes comes first: it is the symbol the export binds. The
        // Python searched a hash-ordered set, so when two spellings were both defined it
        // named either member at random; vibeos-batch's `asin` came out as cnt_rust (the
        // `asin` the link really takes) or as msvcrt_crt_rust's `MSVCRT_asin` (a different
        // function), half the time each. The decorated variants follow, in a fixed order.
        let mut cands: Vec<String> = vec![backing.clone()];
        for base in [
            backing.clone(),
            format!("_{backing}"),
            format!("MSVCRT_{backing}"),
        ] {
            for c in spellings(&base) {
                if !cands.contains(&c) {
                    cands.push(c);
                }
            }
        }
        let mut found = false;
        for (who, table) in &providers {
            let Some(member) = cands.iter().find_map(|c| table.get(c)) else {
                continue;
            };
            let label = if who == m.rust {
                "rust".to_owned()
            } else if who == m.own_c {
                format!("C: {member}")
            } else if who == "module-obj" {
                if *member == m.stubs_obj || cell_stubs.contains(member) {
                    "stub".to_owned()
                } else {
                    format!("module-obj: {member}")
                }
            } else {
                format!("archive: {who}")
            };
            file(&mut buckets, label, (name.clone(), member.clone()));
            found = true;
            break;
        }
        if !found {
            file(
                &mut buckets,
                "UNRESOLVED".into(),
                (name.clone(), backing.clone()),
            );
        }
    }
    Ok(Census {
        module: module_name.into(),
        arch: arch.into(),
        total: exports.len(),
        buckets,
    })
}

// --- argparse ------------------------------------------------------------------------------

pub(crate) struct Opt {
    pub(crate) name: &'static str,
    pub(crate) value: bool,
    pub(crate) choices: &'static [&'static str],
}

pub(crate) enum Parsed {
    Run(HashMap<&'static str, String>),
    Help,
}

/// What argparse would take as an option string rather than a value.
fn is_option(arg: &str, opts: &[Opt]) -> bool {
    static NEG: OnceLock<Regex> = OnceLock::new();
    if !arg.starts_with('-') || arg == "-" || re(&NEG, r"^-\d+$|^-\d*\.\d+$").is_match(arg) {
        return false;
    }
    let flag = arg.split_once('=').map_or(arg, |(f, _)| f);
    !(arg.contains(' ')
        && !opts
            .iter()
            .any(|o| o.name == flag || o.name.starts_with(flag)))
}

/// argparse for a flat parser: options by unique prefix, `--opt=value`, choices, `-h`, and
/// every unrecognized word reported together at the end.
pub(crate) fn argparse(opts: &[Opt], argv: &[String]) -> Result<Parsed, String> {
    let mut got = HashMap::new();
    let mut extras: Vec<&str> = vec![];
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "--" {
            // 3.12 reports the `--` itself among the unrecognized arguments.
            extras.extend(argv[i..].iter().map(String::as_str));
            break;
        }
        if !is_option(arg, opts) {
            extras.push(arg);
            i += 1;
            continue;
        }
        if arg == "-h" || arg == "--help" {
            return Ok(Parsed::Help);
        }
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v)),
            _ => (arg, None),
        };
        let exact: Vec<&Opt> = opts.iter().filter(|o| o.name == flag).collect();
        let hits: Vec<&Opt> = if exact.is_empty() && flag.starts_with("--") {
            opts.iter().filter(|o| o.name.starts_with(flag)).collect()
        } else {
            exact
        };
        let o = match hits.as_slice() {
            [o] => *o,
            [] => {
                if "--help".starts_with(flag) && flag.len() > 2 {
                    return Ok(Parsed::Help);
                }
                extras.push(arg);
                i += 1;
                continue;
            }
            many => {
                let names: Vec<&str> = many.iter().map(|o| o.name).collect();
                return Err(format!(
                    "ambiguous option: {flag} could match {}",
                    names.join(", ")
                ));
            }
        };
        if !o.value {
            if let Some(v) = inline {
                return Err(format!(
                    "argument {}: ignored explicit argument '{v}'",
                    o.name
                ));
            }
            got.insert(o.name, String::new());
            i += 1;
            continue;
        }
        let v = match inline {
            Some(v) => v.to_owned(),
            None => {
                i += 1;
                match argv.get(i) {
                    Some(v) if !is_option(v, opts) => v.clone(),
                    _ => return Err(format!("argument {}: expected one argument", o.name)),
                }
            }
        };
        if !o.choices.is_empty() && !o.choices.contains(&v.as_str()) {
            let list: Vec<String> = o.choices.iter().map(|c| py_repr(c)).collect();
            return Err(format!(
                "argument {}: invalid choice: {} (choose from {})",
                o.name,
                py_repr(&v),
                list.join(", ")
            ));
        }
        got.insert(o.name, v);
        i += 1;
    }
    if !extras.is_empty() {
        return Err(format!("unrecognized arguments: {}", extras.join(" ")));
    }
    Ok(Parsed::Run(got))
}

const CENSUS_USAGE: &str = "usage: export_census.py [-h] [--module {crtdll,msvcrt,msvcrt20,msvcrt40}]\n                        [--arch {i386,amd64,arm64,all}] [--detail DETAIL]\n                        [--json]";
const CENSUS_HELP: &str = r#"usage: export_census.py [-h] [--module {crtdll,msvcrt,msvcrt20,msvcrt40}]
                        [--arch {i386,amd64,arm64,all}] [--detail DETAIL]
                        [--json]

options:
  -h, --help            show this help message and exit
  --module {crtdll,msvcrt,msvcrt20,msvcrt40}
  --arch {i386,amd64,arm64,all}
  --detail DETAIL       list the exports in every bucket whose label contains
                        this
  --json
"#;

fn census_json(out: &[Census]) -> String {
    let list = out
        .iter()
        .map(|r| {
            PyJson::Obj(vec![
                ("module".into(), PyJson::Str(r.module.clone())),
                ("arch".into(), PyJson::Str(r.arch.clone())),
                ("total".into(), PyJson::Int(r.total as i64)),
                (
                    "buckets".into(),
                    PyJson::Obj(
                        r.buckets
                            .iter()
                            .map(|(label, rows)| {
                                let rows = rows
                                    .iter()
                                    .map(|(n, m)| {
                                        PyJson::List(vec![
                                            PyJson::Str(n.clone()),
                                            PyJson::Str(m.clone()),
                                        ])
                                    })
                                    .collect();
                                (label.clone(), PyJson::List(rows))
                            })
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();
    PyJson::List(list).dumps_indent(2, false)
}

/// `tools/codegen export-census [--module M] [--arch A|all] [--detail S] [--json]`.
pub fn census_cli(root: &Path, argv: &[String]) -> u8 {
    let opts = [
        Opt {
            name: "--module",
            value: true,
            choices: MODULE_NAMES,
        },
        Opt {
            name: "--arch",
            value: true,
            choices: &["i386", "amd64", "arm64", "all"],
        },
        Opt {
            name: "--detail",
            value: true,
            choices: &[],
        },
        Opt {
            name: "--json",
            value: false,
            choices: &[],
        },
    ];
    let a = match argparse(&opts, argv) {
        Ok(Parsed::Run(a)) => a,
        Ok(Parsed::Help) => {
            print!("{CENSUS_HELP}");
            return 0;
        }
        Err(e) => {
            eprintln!("{CENSUS_USAGE}\nexport_census.py: error: {e}");
            return 2;
        }
    };
    let module = a.get("--module").map_or("msvcrt", String::as_str);
    let arch = a.get("--arch").map_or("all", String::as_str);
    let json = a.contains_key("--json");
    // `if args.detail:`, so an empty `--detail ""` lists nothing.
    let detail = a.get("--detail").filter(|d| !d.is_empty());
    let arches: Vec<&str> = if arch == "all" {
        vec!["i386", "amd64", "arm64"]
    } else {
        vec![arch]
    };
    let arches: Vec<&str> = arches
        .into_iter()
        .filter(|a| root.join(format!("build-{a}")).is_dir())
        .collect();
    if arches.is_empty() {
        eprintln!("export_census: no build-<arch> in this worktree.\n  fix: ./vibeos-cli build --arch i386");
        return 1;
    }
    let mut out = vec![];
    for arch in arches {
        let r = match census(root, module, arch) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        };
        if !json {
            println!("=== {} [{arch}] — {} exports ===", r.module, r.total);
            let mut labels: Vec<&(String, Vec<(String, String)>)> = r.buckets.iter().collect();
            labels.sort_by(|x, y| y.1.len().cmp(&x.1.len()).then_with(|| x.0.cmp(&y.0)));
            for (label, rows) in labels {
                println!("{:6}  {label}", rows.len());
            }
            if let Some(d) = detail {
                let mut labels: Vec<&(String, Vec<(String, String)>)> = r.buckets.iter().collect();
                labels.sort_by(|x, y| x.0.cmp(&y.0));
                for (label, rows) in labels {
                    if !label.contains(d.as_str()) {
                        continue;
                    }
                    println!("  --- {label} ---");
                    for (name, member) in rows {
                        if member.is_empty() {
                            println!("      {name}");
                        } else {
                            println!("      {name}  <- {member}");
                        }
                    }
                }
            }
            println!();
        }
        out.push(r);
    }
    if json {
        println!("{}", census_json(&out));
    }
    // An UNRESOLVED export means the tool failed to account for something, not that the
    // DLL is broken (it links). Loud, so a parsing regression cannot pass as a finding.
    if out.iter().any(|r| r.bucket("UNRESOLVED").is_some()) {
        eprintln!("export_census: some exports could not be attributed — see UNRESOLVED");
        return 1;
    }
    0
}

// --- msvcrt-export-coverage ------------------------------------------------------------------
//
// How much of a CRT DLL's export table is Rust-backed. rust-port-status.md's figure was
// re-derived BY HAND three times and went stale within weeks each time (the last hand
// figure said 44% while the truth was 91%). A recipe you must remember rots; this is the
// command behind the rule. Excluded from the denominator: spec2def stubs, DLL forwards,
// and `?`-mangled C++ (a separate lane). Imported means another DLL's import library
// answers the name: `memmove` is that on purpose (LLVM folds a byte-copy loop back into a
// call to itself); anything else there is a misbinding to fix. It once resolved on its own
// and reported "still C: 83" that was entirely its own errors, so it asks the census.

/// Every CRT DLL whose cargo cell links msvcrt-crt-cargo; all but msvcrt are i386-only.
const COVERAGE_DLLS: &[&str] = &["msvcrt", "msvcrt20", "msvcrt40", "crtdll"];

/// Imported names that are deliberate, with why.
fn deliberate_import(name: &str) -> Option<&'static str> {
    (name == "memmove").then_some("deliberately NOT Rust — field manual §9.65")
}

/// One census bucket label -> rust / imported / excluded / C.
pub fn classify(label: &str) -> &'static str {
    if label == "rust" || (label.starts_with("archive: ") && label.contains("_rust")) {
        "rust"
    } else if label == "stub" || label == "forward" {
        "excluded"
    } else if label == "archive: libntdll.a" || label == "archive: libkernel32.a" {
        "imported"
    } else {
        "C"
    }
}

const COVERAGE_USAGE: &str = "usage: msvcrt_export_coverage.py [-h] [--arch {i386,amd64,arm64}] [--list]\n                                 [--dll {msvcrt,msvcrt20,msvcrt40,crtdll}]";
const COVERAGE_HELP: &str = r#"usage: msvcrt_export_coverage.py [-h] [--arch {i386,amd64,arm64}] [--list]
                                 [--dll {msvcrt,msvcrt20,msvcrt40,crtdll}]

How much of msvcrt.dll's export table is Rust-backed, measured from the
BINARIES. WHY THIS IS A TOOL AND NOT A NUMBER IN A DOC
-------------------------------------------- `docs/engineering/rust-port-
status.md` carries this figure in its summary table, and it has been re-
derived BY HAND three times (2026-07-14, 2026-07-26, 2026-08-07). Each time it
went stale within weeks — the last hand figure said 44% while the true value
was 91%, because eight waves landed in between and nobody re-ran the recipe
that was written out in prose beside it. A recipe you have to remember is a
recipe that rots; this is the command behind the rule. WHAT IT MEASURES
---------------- For each export the DLL builds on the arch, which input of
its REAL link line answers it: `export_census.census()`, which reads the link
line out of build.ninja and asks `llvm-nm` which of those inputs defines the
backing symbol, in resolution order. Rust-backed means a Rust archive answered
(msvcrt-crt-rust, or the pseh-rust / setjmp-rust user builds named ahead of
ntdll's import library). Excluded from the denominator: spec2def stubs (no
body anywhere), DLL forwards (another module answers), and `?`-mangled C++ (a
separate lane). Imported means another DLL's import library answers the name;
`memmove` is that on purpose (field manual §9.65: LLVM folds a byte-copy loop
back into a call to itself), anything else there is a misbinding to fix. This
tool used to resolve on its own: the spec without `-arch=` filtering (i386's
x87 and port-I/O surface counted as amd64 "still C") and only msvcrt-crt-
rust's archive counted as Rust. Once no C was linked at all (2026-10-04) its
"still C: 83" was entirely those two errors, so it now asks the census instead
of being a second resolver. FLEET ISOLATION: reads THIS worktree's
build-<arch> only, and hard-fails if it is missing or older than the Rust
sources (the census's own checks). Usage: python3
tools/msvcrt_export_coverage.py [--arch amd64] [--list]

options:
  -h, --help            show this help message and exit
  --arch {i386,amd64,arm64}
  --list                print the names in each non-Rust group
  --dll {msvcrt,msvcrt20,msvcrt40,crtdll}
                        which CRT DLL to measure
"#;

/// `tools/codegen msvcrt-export-coverage [--arch A] [--list] [--dll D]`.
pub fn coverage_cli(root: &Path, argv: &[String]) -> u8 {
    let opts = [
        Opt {
            name: "--arch",
            value: true,
            choices: &["i386", "amd64", "arm64"],
        },
        Opt {
            name: "--list",
            value: false,
            choices: &[],
        },
        Opt {
            name: "--dll",
            value: true,
            choices: COVERAGE_DLLS,
        },
    ];
    let a = match argparse(&opts, argv) {
        Ok(Parsed::Run(a)) => a,
        Ok(Parsed::Help) => {
            print!("{COVERAGE_HELP}");
            return 0;
        }
        Err(e) => {
            eprintln!("{COVERAGE_USAGE}\nmsvcrt_export_coverage.py: error: {e}");
            return 2;
        }
    };
    let arch = a.get("--arch").map_or("amd64", String::as_str);
    let dll = a.get("--dll").map_or("msvcrt", String::as_str);
    if !root
        .join(format!("build-{arch}/dll/win32/{dll}/{dll}.dll"))
        .is_file()
    {
        eprintln!(
            "FAIL: {dll} is not built for {arch} (msvcrt20/msvcrt40/crtdll are i386-only).\nfix: ./vibeos-cli build --arch {arch}"
        );
        return 1;
    }
    let r = match census(root, dll, arch) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    let mut groups: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    let mut cxx = 0;
    for (label, rows) in &r.buckets {
        for (name, member) in rows {
            if name.starts_with('?') {
                cxx += 1;
                continue;
            }
            let where_ = format!("{label} {member}")
                .trim_matches(py_space)
                .to_owned();
            groups
                .entry(classify(label))
                .or_default()
                .push((name.clone(), where_));
        }
    }
    if r.bucket("UNRESOLVED").is_some() {
        eprintln!("FAIL: the census could not attribute every export — run tools/export_census.py");
        return 1;
    }
    let n = |g: &str| groups.get(g).map_or(0, Vec::len);
    let denom = n("rust") + n("imported") + n("C");
    if denom == 0 {
        eprintln!("FAIL: 0 implemented exports — the spec parser is broken");
        return 1;
    }
    println!("{dll}.dll export coverage ({arch})");
    println!(
        "  {} of {denom} implemented exports Rust-backed — {}%",
        n("rust"),
        100 * n("rust") / denom
    );
    println!(
        "  excluded: {} stubs/forwards, {cxx} C++-mangled",
        n("excluded")
    );
    let mut imported = groups.get("imported").cloned().unwrap_or_default();
    imported.sort();
    let misbound = imported.iter().any(|(n, _)| deliberate_import(n).is_none());
    for (name, _) in &imported {
        let why =
            deliberate_import(name).unwrap_or("MISBOUND: another DLL's import library answers it");
        println!("  imported: {name} ({why})");
    }
    println!("  still C: {}", n("C"));
    if a.contains_key("--list") {
        let mut c = groups.get("C").cloned().unwrap_or_default();
        c.sort();
        for (name, where_) in c {
            println!("    {name}  <- {where_}");
        }
    }
    // Loud on purpose: either one is a binding the Rust does not own and nobody chose.
    u8::from(misbound || n("C") > 0)
}

#[cfg(test)]
mod tests {
    //! Every case is a wrong number this tool once printed. Nothing about it crashes when it
    //! is wrong; it reports a different total, confidently. So these are not "does the
    //! parser work" but "does each specific miscount stay dead".
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    struct Tmp(PathBuf);
    impl Tmp {
        fn new() -> Tmp {
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!("ec-test-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
        fn write(&self, rel: &str, text: &str) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn parse(text: &str, arch: &str) -> Result<BTreeMap<String, (String, String)>, String> {
        let t = Tmp::new();
        parse_spec(&t.write("x.spec", text), arch)
    }

    fn one(text: &str) -> (String, (String, String)) {
        let got = parse(text, "amd64").unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        got.into_iter().next().unwrap()
    }

    fn row(name: &str, kind: &str, backing: &str) -> (String, (String, String)) {
        (name.into(), (kind.into(), backing.into()))
    }

    #[test]
    fn backing_symbol_after_the_argument_list() {
        // 22 real Rust exports once filed as unresolved: a first-word regex stopped at `time`.
        assert_eq!(
            one("@ cdecl time(ptr) MSVCRT_time\n"),
            row("time", "cdecl", "MSVCRT_time")
        );
    }

    #[test]
    fn extern_is_the_one_directive_whose_two_names_differ() {
        // The blind spot that let `_mbctype` ship as two arrays.
        assert_eq!(
            one("@ extern _mbctype MSVCRT_mbctype\n"),
            row("_mbctype", "extern", "MSVCRT_mbctype")
        );
    }

    #[test]
    fn extern_without_a_second_name_backs_itself() {
        assert_eq!(
            one("@ extern _mbcasemap\n"),
            row("_mbcasemap", "extern", "_mbcasemap")
        );
    }

    #[test]
    fn a_space_before_the_arg_list_does_not_become_the_backing_symbol() {
        assert_eq!(
            one("@ cdecl _endthread ()\n"),
            row("_endthread", "cdecl", "_endthread")
        );
    }

    fn names(text: &str, arch: &str) -> Vec<String> {
        parse(text, arch).unwrap().into_keys().collect()
    }

    #[test]
    fn arch_filter_selects() {
        // 27 i386-only exports were once counted against amd64.
        let text =
            "@ cdecl -arch=i386 _inp(long)\n@ cdecl -arch=x86_64 __C_specific_handler(ptr)\n";
        assert_eq!(names(text, "i386"), ["_inp"]);
        assert_eq!(names(text, "amd64"), ["__C_specific_handler"]);
        assert!(names(text, "arm64").is_empty());
    }

    #[test]
    fn win64_covers_amd64_and_arm64_but_not_i386() {
        let text = "@ cdecl -arch=win64 ??0bad_cast@@QEAA@AEBV0@@Z(ptr ptr) bad_cast_copy_ctor\n";
        assert_eq!(names(text, "amd64").len(), 1);
        assert_eq!(names(text, "arm64").len(), 1);
        assert!(names(text, "i386").is_empty());
    }

    #[test]
    fn a_negated_tag_excludes_only_its_arch() {
        let text = "@ cdecl -arch=!i386 thunk()\n";
        assert!(names(text, "i386").is_empty());
        assert_eq!(names(text, "amd64"), ["thunk"]);
        assert_eq!(
            names("@ cdecl -arch=arm armonly()\n", "arm64"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_unknown_arch_tag_is_refused_not_skipped() {
        // Passing it through would silently drop the line from every arch.
        let e = parse("@ cdecl -arch=riscv64 something()\n", "amd64").unwrap_err();
        assert_eq!(
            e,
            "export_census: x.spec: unknown -arch= tag(s) ['riscv64']"
        );
    }

    #[test]
    fn forwarders_and_stubs_are_their_own_kinds() {
        let got = parse(
            "@ cdecl __threadid() kernel32.GetCurrentThreadId\n@ stub _CxxThrow\n",
            "amd64",
        )
        .unwrap();
        assert_eq!(got["__threadid"].0, "forward");
        assert_eq!(got["_CxxThrow"].0, "stub");
    }

    #[test]
    fn comments_and_blank_lines_are_not_exports() {
        let text = "# a comment\n\n@ cdecl real()\n@ extern _onexit # trailing note\n";
        assert_eq!(names(text, "amd64"), ["_onexit", "real"]);
        assert_eq!(
            parse(text, "amd64").unwrap()["_onexit"],
            ("extern".into(), "_onexit".into())
        );
    }

    fn m(dll: &str, rust: &'static str) -> Module {
        Module {
            spec: String::new(),
            dll: dll.into(),
            own_c: "own.a",
            rust,
            stubs_obj: String::new(),
        }
    }

    fn names_of(ps: &[PathBuf]) -> Vec<String> {
        ps.iter().map(|p| name_of(p)).collect()
    }

    #[test]
    fn link_inputs_reads_whole_archive_and_link_flags() {
        // `--whole-archive` is what makes the Rust cohab win, and msvcrt's `memmove` once
        // came from an archive named only in LINK_FLAGS.
        let t = Tmp::new();
        for a in ["rust.a", "own.a", "later.a", "builtins.a"] {
            t.write(a, "");
        }
        t.write(
            "build.ninja",
            "build dll/x.dll: LINKER file.obj\n  LINK_FLAGS = -nostdlib builtins.a -Wl,-entry,DllMain\n  LINK_LIBRARIES = -Wl,--whole-archive rust.a -Wl,--no-whole-archive own.a later.a\nbuild something/else: phony\n",
        );
        let (whole, lazy) = link_inputs(&t.0, &t.0, &m("dll/x.dll", "rust.a")).unwrap();
        assert_eq!(names_of(&whole), ["rust.a"]);
        assert_eq!(names_of(&lazy), ["own.a", "later.a", "builtins.a"]);
    }

    #[test]
    fn module_objects_are_the_build_statements_inputs_not_a_glob() {
        // A stale object left by a deleted source is not linked: the glob once counted five
        // retired shims as live providers of 113 exports.
        let t = Tmp::new();
        t.write("dll/CMakeFiles/x.dir/live.c.obj", "");
        t.write("dll/CMakeFiles/x.dir/deleted_shim.c.obj", "");
        t.write(
            "build.ninja",
            "build dll/x.dll: LINKER dll/CMakeFiles/x.dir/live.c.obj dll/x.res | lib/dep.a dll/CMakeFiles/x.dir/implicit.obj || order_only\n  LINK_LIBRARIES = lib/dep.a\nbuild something/else: phony\n",
        );
        assert_eq!(
            names_of(&module_objects(&t.0, &t.0, &m("dll/x.dll", "r.a")).unwrap()),
            ["live.c.obj"]
        );
    }

    #[test]
    fn a_missing_link_rule_is_named() {
        let t = Tmp::new();
        t.write("build.ninja", "build other.dll: LINKER a.obj\n");
        let e = module_objects(&t.0, &t.0, &m("dll/x.dll", "r.a")).unwrap_err();
        assert!(
            e.starts_with("export_census: no rule building dll/x.dll in "),
            "{e}"
        );
    }

    #[test]
    fn a_cargo_cell_is_read_from_the_depfile_beside_the_pe() {
        // No ninja link statement: the inputs are `<pe>.d` (canonical /tmp/vibeos paths),
        // the import libraries the OUT_DIR's implib-gen/, the only object the stubs.
        let t = Tmp::new();
        let out = "target/cell/build/x-cargo-0123456789abcdef/out";
        for rel in [
            "body-storage/1/librust.a",
            "body-storage/2/libdelayimp_rust.a",
            "implib-gen/libntdll.a",
            "objs/ab12-module_stubs.o",
            "spec-gen/module_stubs.c",
        ] {
            t.write(&format!("{out}/{rel}"), "");
        }
        let canon = format!("/tmp/vibeos/{out}");
        t.write(
            "dll/x.dll.d",
            &format!("dll/x.dll: {canon}/body-storage/1/librust.a {canon}/spec-gen/module_stubs.c \\\n  {canon}/body-storage/2/libdelayimp_rust.a\n"),
        );
        let md = m("dll/x.dll", "librust.a");
        let (whole, lazy) = link_inputs(&t.0, &t.0, &md).unwrap();
        assert_eq!(names_of(&whole), ["librust.a"]);
        assert_eq!(names_of(&lazy), ["libdelayimp_rust.a", "libntdll.a"]);
        assert_eq!(
            names_of(&module_objects(&t.0, &t.0, &md).unwrap()),
            ["ab12-module_stubs.o"]
        );
    }

    #[test]
    fn a_depfile_without_the_stubs_source_is_not_taken_for_a_cell() {
        let t = Tmp::new();
        t.write("dll/x.dll.d", "dll/x.dll: /tmp/vibeos/a/lib.a\n");
        let e = link_inputs(&t.0, &t.0, &m("dll/x.dll", "r.a")).unwrap_err();
        assert!(
            e.ends_with("names no spec-gen/module_stubs.c — not a cell depfile"),
            "{e}"
        );
    }

    #[test]
    fn cell_stubs_in_the_native_layout_are_found_by_their_depfile() {
        // reactos-link's native path names the stubs `native-<hash>.o`: only the depfile
        // says which source it compiled. A clean build has ONLY this layout (batch 249).
        let t = Tmp::new();
        t.write("native-00ff.o", "");
        t.write(
            "native-00ff.d",
            "native-00ff.o: /tmp/vibeos/x/out/spec-gen/module_stubs.c\n",
        );
        t.write("native-11aa.o", "");
        t.write(
            "native-11aa.d",
            "native-11aa.o: /tmp/vibeos/x/out/other.c\n",
        );
        assert_eq!(names_of(&cell_stub_objects(&t.0)), ["native-00ff.o"]);
    }

    #[test]
    fn spellings_cover_i386_decoration() {
        let s: Vec<String> = spellings("_f@8").into_iter().collect();
        assert_eq!(s, ["_f", "_f@8", "f", "f@8"], "as Python's _spellings");
    }

    #[test]
    fn coverage_classes() {
        assert_eq!(classify("rust"), "rust");
        assert_eq!(classify("archive: libpseh_rust.a"), "rust");
        assert_eq!(classify("stub"), "excluded");
        assert_eq!(classify("forward"), "excluded");
        assert_eq!(classify("archive: libntdll.a"), "imported");
        assert_eq!(classify("C: x.c.obj"), "C");
        assert_eq!(classify("module-obj: va.c.obj"), "C");
    }

    fn args(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn argparse_matches_python_wording() {
        let opts = [
            Opt {
                name: "--module",
                value: true,
                choices: &["a", "b"],
            },
            Opt {
                name: "--json",
                value: false,
                choices: &[],
            },
            Opt {
                name: "--jobs",
                value: true,
                choices: &[],
            },
        ];
        let err = |xs: &[&str]| match argparse(&opts, &args(xs)) {
            Err(e) => e,
            _ => panic!("{xs:?} parsed"),
        };
        assert_eq!(
            err(&["--module", "z"]),
            "argument --module: invalid choice: 'z' (choose from 'a', 'b')"
        );
        assert_eq!(
            err(&["--j"]),
            "ambiguous option: --j could match --json, --jobs"
        );
        assert_eq!(
            err(&["--json=1"]),
            "argument --json: ignored explicit argument '1'"
        );
        assert_eq!(
            err(&["--module"]),
            "argument --module: expected one argument"
        );
        assert_eq!(err(&["x", "--", "y"]), "unrecognized arguments: x -- y");
        let Ok(Parsed::Run(got)) = argparse(&opts, &args(&["--mod=b", "--jo", "-5"])) else {
            panic!()
        };
        assert_eq!(
            (got["--module"].as_str(), got["--jobs"].as_str()),
            ("b", "-5")
        );
    }
}
