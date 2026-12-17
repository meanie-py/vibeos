//! On-demand audit: mixed-sign `min`/`max` in the inert (cohab-flipped) C.
//!
//! C's usual arithmetic conversions make `min(int, UINT)` an UNSIGNED compare;
//! a translation that casts one side so Rust's `min` type-checks can flip it to
//! a signed one (rebar's 8 px taskbar, user32 listbox's `LB_SETCOUNT` clamp).
//! No source rule can see this without the C operand types, so this parses
//! every flipped `.c` that calls min/max with clang `-Wsign-compare`, borrowing
//! the flags of the nearest live TU in `build-<arch>/compile_commands.json`
//! (a flipped module usually has none of its own), and lists the warnings that
//! land on a min/max. It is a REVIEW list, not a gate: most hits are loop
//! bounds or operands guarded non-negative, so it always exits 0. Run all
//! three arches, since SIZE_T/LONG widths move which compares are mixed-sign.
//!
//! ```text
//! ./vibeos-cli lint --arch amd64 --rules scan_sign_compare_minmax
//! ```
//!
//! A TU the nearest donor cannot parse is retried under a driver and a
//! user-mode donor, keeping the parse with the fewest errors; `#ERR n file`
//! marks one that still only partly parsed: reduced coverage. One whose
//! missing header is a build OUTPUT not yet generated (an IDL header: a
//! `--headers-only` provision does not run widl) names the ninja target, and
//! the summary prints the one command that generates them all. A TU under
//! another arch's directory is skipped (its own arch's run parses it), and a
//! TU generated into the build dir lends its flags to the mirrored source dir,
//! which is how a fully-flipped module (gdi32/wine) still gets its own flags.
//! The TU's own CMakeLists' unconditional `add_definitions`/`remove_definitions`
//! are applied over whatever donor it borrows.
use super::{BinaryContext, CheckOutput};
use rayon::prelude::*;
use regex::Regex;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

const CANON: &str = "/tmp/vibeos"; // builds run at the canonical bind-mount path
pub(crate) const AREAS: &[&str] = &[
    "ntoskrnl",
    "hal",
    "win32ss",
    "dll",
    "base",
    "drivers",
    "boot",
    "sdk/lib",
    "subsystems",
];

fn minmax() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\b(min|max|MIN|MAX|min_c|max_c)\s*\(").unwrap())
}
fn macro_note() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"expanded from macro '(min|max|MIN|MAX|min_c|max_c)'").unwrap())
}

/// POSIX-shell word splitting for compile_commands `command` strings.
pub(crate) fn shell_split(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut have = false;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\'' => {
                have = true;
                for d in it.by_ref() {
                    if d == '\'' {
                        break;
                    }
                    cur.push(d);
                }
            }
            '"' => {
                have = true;
                while let Some(d) = it.next() {
                    match d {
                        '"' => break,
                        '\\' if matches!(it.peek(), Some('"' | '\\' | '$' | '`')) => {
                            cur.push(it.next().unwrap())
                        }
                        _ => cur.push(d),
                    }
                }
            }
            '\\' => {
                have = true;
                if let Some(d) = it.next() {
                    cur.push(d);
                }
            }
            c if c.is_whitespace() => {
                if have {
                    out.push(std::mem::take(&mut cur));
                    have = false;
                }
            }
            c => {
                have = true;
                cur.push(c);
            }
        }
    }
    if have {
        out.push(cur);
    }
    out
}

#[derive(Clone)]
struct Entry {
    dir: String,
    file: String,
    args: Vec<String>,
}

fn real(root: &Path, p: &str) -> String {
    // anywhere in the arg, not just as a prefix: `-I/tmp/vibeos/sdk/include`
    p.replacen(CANON, &root.display().to_string(), 1)
}

fn load(ctx: &BinaryContext) -> Result<(HashSet<PathBuf>, BTreeMap<PathBuf, Entry>), String> {
    let db = ctx.build_dir.join("compile_commands.json");
    let text = fs::read_to_string(&db).map_err(|e| {
        format!(
            "{}: {e}\n  fix: ./vibeos-cli build --arch {}",
            db.display(),
            ctx.arch
        )
    })?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", db.display()))?;
    let mut live = HashSet::new();
    let mut by_dir = BTreeMap::new();
    for e in v
        .as_array()
        .ok_or("compile_commands.json is not an array")?
    {
        let file = real(&ctx.root, e["file"].as_str().unwrap_or_default());
        let p = PathBuf::from(&file);
        if file.ends_with(".c") {
            if let Some(d) = p.parent() {
                if !by_dir.contains_key(d) {
                    let args = match e.get("arguments").and_then(Value::as_array) {
                        Some(a) => a
                            .iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect(),
                        None => shell_split(e["command"].as_str().unwrap_or_default()),
                    };
                    let dir = real(&ctx.root, e["directory"].as_str().unwrap_or_default());
                    by_dir.insert(
                        d.to_path_buf(),
                        Entry {
                            dir,
                            file: file.clone(),
                            args,
                        },
                    );
                }
            }
        }
        live.insert(p);
    }
    // A TU generated into the build dir (a widl `_c.c` stub, a layout probe
    // such as gdi32_layout_probe.c) carries its module's exact flags, and is
    // often the only live TU a fully-flipped module has left: lend it to the
    // mirrored source dir, after any real source-dir TU had first claim.
    let mirrored: Vec<(PathBuf, Entry)> = by_dir
        .iter()
        .filter_map(|(d, e)| {
            let src = ctx.root.join(d.strip_prefix(&ctx.build_dir).ok()?);
            (!by_dir.contains_key(&src)).then(|| (src, e.clone()))
        })
        .collect();
    by_dir.extend(mirrored);
    Ok((live, by_dir))
}

/// The nearest live TU: same dir, then an ancestor, then the same area.
fn donor<'a>(root: &Path, d: &Path, by_dir: &'a BTreeMap<PathBuf, Entry>) -> Option<&'a Entry> {
    let mut x = d;
    while x.starts_with(root) && x != root {
        if let Some(e) = by_dir.get(x) {
            return Some(e);
        }
        x = x.parent()?;
    }
    let rel: Vec<_> = d.strip_prefix(root).ok()?.components().collect();
    for k in [2, 1] {
        let pre: PathBuf = root.join(rel.iter().take(k).collect::<PathBuf>());
        if let Some((_, e)) = by_dir.iter().find(|(dd, _)| dd.starts_with(&pre)) {
            return Some(e);
        }
    }
    None
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut ents: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    ents.sort();
    for p in ents {
        if p.is_dir() && !p.is_symlink() {
            walk(&p, out);
        } else if p.extension().is_some_and(|e| e == "c") {
            out.push(p);
        }
    }
}

/// The unconditional `add_definitions`/`remove_definitions` `-D` tokens of a
/// CMakeLists: (adds, removes). Only literal tokens at `if()`-depth 0, since a
/// donor from another module has none of them and a guessed branch is worse.
pub(crate) fn cmake_defs(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut adds, mut removes) = (Vec::new(), Vec::new());
    let mut depth = 0i32;
    let mut cur: Option<(bool, String)> = None; // (is_add, args so far)
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        let t = line.trim_start().to_ascii_lowercase();
        if cur.is_none() {
            let word = t
                .split(|c: char| c == '(' || c.is_whitespace())
                .next()
                .unwrap_or("");
            match word {
                "if" | "foreach" | "while" | "function" | "macro" => depth += 1,
                "endif" | "endforeach" | "endwhile" | "endfunction" | "endmacro" => depth -= 1,
                "add_definitions" | "remove_definitions" if depth == 0 => {
                    let body = line.split_once('(').map_or("", |x| x.1);
                    cur = Some((word == "add_definitions", body.to_string()));
                }
                _ => {}
            }
        } else if let Some((_, acc)) = cur.as_mut() {
            acc.push(' ');
            acc.push_str(line);
        }
        if let Some((add, acc)) = cur.take() {
            if let Some((args, _)) = acc.split_once(')') {
                let toks = args
                    .split_whitespace()
                    .filter(|t| t.starts_with("-D") && !t.contains('$'))
                    .map(String::from);
                if add {
                    adds.extend(toks)
                } else {
                    removes.extend(toks)
                }
            } else {
                cur = Some((add, acc));
            }
        }
    }
    (adds, removes)
}

/// The macro name of a `-DNAME[=value]` token.
fn def_name(t: &str) -> &str {
    t.trim_start_matches("-D").split('=').next().unwrap_or("")
}

fn command(ctx: &BinaryContext, p: &Path, e: &Entry, tail: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in e.args.iter().map(|a| real(&ctx.root, a)) {
        if skip {
            skip = false;
            continue;
        }
        if matches!(a.as_str(), "-o" | "-MF" | "-MT" | "-MQ") {
            skip = true;
            continue;
        }
        if matches!(a.as_str(), "-c" | "-MD" | "-MMD")
            || a == e.file
            || (a.starts_with("-W") && a.contains("error"))
        {
            continue;
        }
        out.push(a);
    }
    // the TU's OWN module's definition edits, which a borrowed donor lacks
    // (mfplat's _WIN32_WINNT=0x0A00, crt's _CRTBLD): nearest CMakeLists only
    let own = p
        .ancestors()
        .skip(1)
        .take_while(|d| d.starts_with(&ctx.root) && *d != ctx.root)
        .find_map(|d| fs::read_to_string(d.join("CMakeLists.txt")).ok());
    if let Some(text) = own {
        let (adds, removes) = cmake_defs(&text);
        out.retain(|a| {
            !removes.contains(a)
                && !adds
                    .iter()
                    .any(|d| a.starts_with("-D") && def_name(a) == def_name(d))
        });
        let at = out.len().min(1);
        for (i, d) in adds.into_iter().enumerate() {
            out.insert(at + i, d);
        }
    }
    let mut x = p.parent().unwrap_or(p).to_path_buf();
    for _ in 0..4 {
        let rel = x.strip_prefix(&ctx.root).unwrap_or(&x).to_path_buf();
        for i in [
            x.clone(),
            x.join("include"),
            x.join("include/internal"),
            ctx.build_dir.join(rel),
        ] {
            out.push(format!("-I{}", i.display()));
        }
        match x.parent() {
            Some(parent) if parent != ctx.root => x = parent.to_path_buf(),
            _ => break,
        }
    }
    let rel = p.strip_prefix(&ctx.root).unwrap_or(p);
    if rel.starts_with("ntoskrnl") || rel.starts_with("hal") {
        // no live TU of their own: ntoskrnl/ntos.cmake's include set
        for d in [
            "ntoskrnl",
            "ntoskrnl/include",
            "sdk/lib/cmlib",
            "sdk/lib/drivers/arbiter",
            "sdk/lib/pseh/include",
            "sdk/include/reactos/libs",
            "sdk/include/reactos/drivers",
            "sdk/lib/rtl",
        ] {
            out.push(format!("-I{}", ctx.root.join(d).display()));
        }
        for d in ["ntoskrnl", "ntoskrnl/include", "ntoskrnl/include/internal"] {
            out.push(format!("-I{}", ctx.build_dir.join(d).display()));
        }
    }
    if rel.starts_with("boot/freeldr/freeldr") {
        // all Rust now, so no live freeldr TU to borrow: boot/freeldr/freeldr's CMake
        // BEFORE the donor's dirs, as its CMake's `include_directories(BEFORE include)`:
        // freeldr's own debug.h (DBG_DEFAULT_CHANNEL) must shadow sdk/include/reactos's.
        // The parent dir is for freeldr.h's `<include/ntldr/winldr.h>`.
        for (i, d) in ["boot/freeldr/freeldr/include", "boot/freeldr/freeldr"]
            .iter()
            .enumerate()
        {
            out.insert(1 + i, format!("-I{}", ctx.root.join(d).display()));
        }
        for d in ["-D_NTHAL_", "-D_BLDR_", "-D_NTSYSTEM_"] {
            out.push(d.into());
        }
    }
    if rel.starts_with("ntoskrnl") {
        for d in [
            "-D_NTOSKRNL_",
            "-D__NTOSKRNL__",
            "-D_NTSYSTEM_",
            "-DNTDDI_VERSION=0x05020400",
            "-include",
            "ntoskrnl.h",
        ] {
            out.push(d.into());
        }
    }
    out.extend(tail.iter().map(|f| f.to_string()));
    out.push(p.display().to_string());
    out
}

/// Every flipped TU's borrowed compile: the live TUs, the donor flag sets, and the header
/// index the missing-header retry draws on. Shared with `lost_fns`.
pub(crate) struct Flipped {
    pub live: HashSet<PathBuf>,
    by_dir: BTreeMap<PathBuf, Entry>,
    headers: HashMap<String, Vec<PathBuf>>,
}

impl Flipped {
    pub(crate) fn load(ctx: &BinaryContext) -> Result<Self, String> {
        let (live, by_dir) = load(ctx)?;
        Ok(Self {
            live,
            by_dir,
            headers: header_index(ctx),
        })
    }

    /// The nearest live TU's flags, then a driver's and a Win32 DLL's, for a TU the
    /// nearest cannot parse (a user-mode file beside kernel code, or ntoskrnl/hal, which
    /// have no live C left at all).
    fn donors(&self, ctx: &BinaryContext, p: &Path) -> Vec<&Entry> {
        let area_donor = |pre: &str| {
            let pre = ctx.root.join(pre);
            self.by_dir
                .iter()
                .find(|(d, _)| d.starts_with(&pre))
                .map(|(_, e)| e)
        };
        let mut donors: Vec<&Entry> = p
            .parent()
            .and_then(|d| donor(&ctx.root, d, &self.by_dir))
            .into_iter()
            .collect();
        for f in [area_donor("drivers"), area_donor("dll/win32")]
            .into_iter()
            .flatten()
        {
            if !donors.iter().any(|d| std::ptr::eq(*d, f)) {
                donors.push(f);
            }
        }
        donors
    }

    /// Run clang over `p` with `tail` (the mode flags), under each donor in turn, and keep
    /// the parse ranked best by (aborted, errors): a fatal error is one error that hides the
    /// rest of the TU, so it must not beat a full parse with a few. Returns (stdout, stderr,
    /// error count); a clean parse stops the search.
    /// `p` parsed under its donors' flags plus `tail`: (`reduce` of clang's stdout, its
    /// stderr, error count). Each clang run goes through [`invoke`]'s cache.
    pub(crate) fn clang(
        &self,
        ctx: &BinaryContext,
        p: &Path,
        tail: &[&str],
        reduce: &Reduce,
    ) -> Result<(Value, String, usize), String> {
        let mut best: Option<((bool, usize), (Value, String, usize))> = None;
        for e in self.donors(ctx, p) {
            // a borrowed flag set lacks the module's own include dirs: add
            // the dir that supplies each missing header and parse again
            let mut extra: Vec<String> = Vec::new();
            let (mut stdout, mut stderr) = (Value::Null, String::new());
            for _ in 0..8 {
                let mut args = command(ctx, p, e, tail);
                let tu = args.pop().unwrap_or_default();
                args.extend(extra.iter().cloned());
                args.push(tu);
                (stdout, stderr) = invoke(ctx, &args, Path::new(&e.dir), reduce)?;
                let add = missing_header()
                    .captures(&stderr)
                    .and_then(|c| resolve(&self.headers, &c[1], p))
                    .map(|d| format!("-I{}", d.display()));
                match add {
                    Some(flag) if !extra.contains(&flag) => extra.push(flag),
                    _ => break,
                }
            }
            let errs = stderr.lines().filter(|l| l.contains(" error: ")).count();
            let rank = (stderr.contains("fatal error: "), errs);
            if best.as_ref().is_none_or(|b| rank < b.0) {
                best = Some((rank, (stdout, stderr, errs)));
            }
            if errs == 0 {
                break;
            }
        }
        Ok(best.map(|b| b.1).unwrap_or_default())
    }
}

/// What a caller keeps of clang's stdout, and an identity that changes when that does.
/// Only the reduction is cached: a `-E` of every flipped TU would be gigabytes.
pub(crate) struct Reduce {
    pub identity: String,
    pub f: fn(&str, &Path) -> Value,
}
impl Reduce {
    /// Callers that read only stderr.
    pub fn none() -> Self {
        Self {
            identity: "none".into(),
            f: |_, _| Value::Null,
        }
    }
}

/// Shared-store namespace of these clang runs.
const NS_CLANG: &str = "flipped-clang-v1";
static DIGESTS: std::sync::LazyLock<crate::facts_store::Memo> =
    std::sync::LazyLock::new(Default::default);
static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// One clang run (`args`, last = the TU) in `cwd`: (`reduce` of stdout, stderr).
///
/// A no-op lint used to re-run all of them: 1,369 `-E` for scan_lost_functions and 379
/// `-fsyntax-only` for scan_sign_compare_minmax, ~340 CPU-s of a warm amd64 binary lint
/// (2026-12-13). Results live in the fleet facts store, keyed by the compiler's bytes, the
/// command, cwd and the reduction (root-normalised), and re-verified against the CONTENT
/// of every file clang read (its `-MD` list; after a fatal error, which writes none, the
/// TU and the include directories' listings), as `const_vs_clang`'s probes are.
/// `VIBEOS_BINARY_CACHE=0` or `VIBEOS_LINT_FACTS_CACHE=0` runs clang every time.
fn invoke(
    ctx: &BinaryContext,
    args: &[String],
    cwd: &Path,
    reduce: &Reduce,
) -> Result<(Value, String), String> {
    use crate::facts_store as fs_;
    use sha2::{Digest, Sha256};
    let root = &ctx.root;
    let here = root.display().to_string();
    let norm = |t: &str| t.replace(&here, "<root>");
    let share = fs_::enabled() && std::env::var("VIBEOS_BINARY_CACHE").map_or(true, |v| v != "0");
    let store = fs_::dir(root);
    let mut hasher = Sha256::new();
    for part in [
        NS_CLANG.to_owned(),
        crate::rules::const_vs_clang::compiler_id(&args[0]),
        norm(&cwd.display().to_string()),
        reduce.identity.clone(),
    ]
    .into_iter()
    .chain(args.iter().map(|a| norm(a)))
    {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    }
    let key = fs_::hex(hasher.finalize());
    if share {
        if let Some(hit) = fs_::get_memo(&store, NS_CLANG, &key, root, Some(&DIGESTS)) {
            if let Some(stderr) = hit["stderr"].as_str() {
                return Ok((hit["out"].clone(), stderr.replace("<root>", &here)));
            }
        }
    }
    let deps = std::env::temp_dir().join(format!(
        "vibeos-lint-flipped-{}-{}.d",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = fs::remove_file(&deps);
    let (tu, flags) = args[1..].split_last().ok_or("empty clang command")?;
    let deps_s = deps.to_string_lossy().into_owned();
    let o = Command::new(&args[0])
        .args(flags)
        .args(["-MD", "-MF", &deps_s])
        .arg(tu)
        .current_dir(cwd)
        .output()
        .map_err(|err| format!("{}: {err}", args[0]))?;
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
    let out = (reduce.f)(&stdout, Path::new(tu));
    let listed = fs::read_to_string(&deps);
    let _ = fs::remove_file(&deps);
    if share {
        let mut found = fs_::Discovered::default();
        let abs = |f: &str| crate::modules::normalize(&cwd.join(f));
        match listed {
            Ok(d) => {
                for f in crate::rules::const_vs_clang::make_deps(&d) {
                    found.add_file_memo(root, &abs(&f), &DIGESTS);
                }
            }
            Err(_) => {
                found.add_file_memo(root, &abs(tu), &DIGESTS);
                for a in flags {
                    if let Some(d) = a.strip_prefix("-I").or_else(|| a.strip_prefix("-isystem")) {
                        if !d.is_empty() {
                            found.add_listing(root, &abs(d), &DIGESTS);
                        }
                    }
                }
            }
        }
        let _ = fs_::put(
            &store,
            NS_CLANG,
            &key,
            &found,
            serde_json::json!({"stderr": norm(&stderr), "out": out}),
        );
    }
    Ok((out, stderr))
}

/// The diagnostics in clang's stderr that are `-Wsign-compare` on a min/max.
pub(crate) fn hits(path: &str, rel: &str, src: &str, stderr: &str) -> (Vec<String>, usize, String) {
    let lines: Vec<&str> = stderr.lines().collect();
    let src: Vec<&str> = src.lines().collect();
    let prefix = format!("{path}:");
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !line.contains("-Wsign-compare") || !line.starts_with(&prefix) {
            continue;
        }
        let Some(ln) = line[prefix.len()..]
            .split(':')
            .next()
            .and_then(|n| n.parse::<usize>().ok())
        else {
            continue;
        };
        let text = src.get(ln.wrapping_sub(1)).map_or("", |s| s.trim());
        // only this diagnostic's own notes, up to the next warning/error
        let notes = lines[i + 1..]
            .iter()
            .take_while(|l| !l.contains(": warning: ") && !l.contains(": error: "))
            .copied()
            .collect::<Vec<_>>()
            .join("\n");
        if minmax().is_match(text) || macro_note().is_match(&notes) {
            let why = line
                .split("warning: ")
                .last()
                .unwrap_or("")
                .replace(" [-Wsign-compare]", "");
            found.push(format!("{rel}:{ln}: {text}  || {why}"));
        }
    }
    let errors: Vec<&&str> = lines.iter().filter(|l| l.contains(" error: ")).collect();
    let first = errors.first().map_or(String::new(), |l| {
        l.split(" error: ").last().unwrap_or("").to_string()
    });
    (found, errors.len(), first)
}

fn missing_header() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"fatal error: '([^']+)' file not found").unwrap())
}

/// Every header in the tree (and this build's generated ones), by file name.
fn header_index(ctx: &BinaryContext) -> HashMap<String, Vec<PathBuf>> {
    fn go(dir: &Path, idx: &mut HashMap<String, Vec<PathBuf>>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for p in rd.flatten().map(|e| e.path()) {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
            let Some(name) = name else { continue };
            if p.is_dir() && !p.is_symlink() {
                if !(name.starts_with('.') || name == "target" || name == "CMakeFiles") {
                    go(&p, idx);
                }
            } else if name.ends_with(".h") {
                idx.entry(name).or_default().push(p);
            }
        }
    }
    let mut idx = HashMap::new();
    for d in AREAS
        .iter()
        .copied()
        .chain(["sdk/include", "modules", "vendor"])
    {
        go(&ctx.root.join(d), &mut idx);
    }
    go(&ctx.build_dir, &mut idx);
    idx
}

/// The include dir that supplies `missing` (e.g. `afd/shared.h`), choosing the
/// candidate sharing the longest path prefix with the TU being parsed.
fn resolve(idx: &HashMap<String, Vec<PathBuf>>, missing: &str, tu: &Path) -> Option<PathBuf> {
    let want = Path::new(missing);
    let name = want.file_name()?.to_string_lossy();
    let depth = want.components().count();
    idx.get(name.as_ref())?
        .iter()
        .filter(|c| c.ends_with(want))
        .max_by_key(|c| {
            c.components()
                .zip(tu.components())
                .take_while(|(a, b)| a == b)
                .count()
        })
        .and_then(|c| c.ancestors().nth(depth).map(Path::to_path_buf))
}

/// A TU under another arch's directory (`ke/amd64/`, `arch/i386/`, `halx86/`)
/// never compiles for this one, and its own arch's run parses it: skipping it
/// keeps `#ERR` meaning lost coverage rather than "x86 code under arm64 flags".
pub(crate) fn foreign_arch(arch: &str, rel: &Path) -> bool {
    let own: &[&str] = match arch {
        "i386" => &["i386", "x86", "halx86"],
        "amd64" => &["amd64", "x64", "halx86"],
        "arm64" => &["arm64"],
        _ => return false,
    };
    rel.components()
        .filter_map(|c| c.as_os_str().to_str())
        .any(|c| {
            [
                "i386", "x86", "amd64", "x64", "arm64", "arm", "powerpc", "mips", "halx86",
            ]
            .contains(&c)
                && !own.contains(&c)
        })
}

/// `.h` outputs `build.ninja` declares, as build-dir-relative ninja targets.
pub(crate) fn generated_headers(ninja: &str) -> Vec<String> {
    ninja
        .lines()
        .filter_map(|l| l.strip_prefix("build "))
        // explicit outputs: everything before the implicit `|` or the rule `:`
        .flat_map(|l| l.split([':', '|']).next().unwrap_or("").split_whitespace())
        .filter(|t| t.ends_with(".h"))
        .map(str::to_owned)
        .collect()
}

/// The not-yet-generated target that supplies `missing`, if any.
fn ungenerated<'a>(ctx: &BinaryContext, gen: &'a [String], missing: &str) -> Option<&'a str> {
    gen.iter()
        .map(String::as_str)
        .filter(|t| Path::new(t).ends_with(missing))
        .find(|t| !ctx.build_dir.join(t).exists())
}

pub fn run(ctx: &BinaryContext) -> Result<CheckOutput, String> {
    let flipped = Flipped::load(ctx)?;
    let gen = generated_headers(
        &fs::read_to_string(ctx.build_dir.join("build.ninja")).unwrap_or_default(),
    );
    let mut files = Vec::new();
    for area in AREAS {
        walk(&ctx.root.join(area), &mut files);
    }
    let mut scan = Vec::new();
    for p in files {
        if flipped.live.contains(&p)
            || foreign_arch(&ctx.arch, p.strip_prefix(&ctx.root).unwrap_or(&p))
        {
            continue;
        }
        let Ok(src) = fs::read_to_string(&p)
            .or_else(|_| fs::read(&p).map(|b| String::from_utf8_lossy(&b).into()))
        else {
            continue;
        };
        if !minmax().is_match(&src) {
            continue;
        }
        scan.push((p, src));
    }
    const TAIL: &[&str] = &[
        "-fsyntax-only",
        "-Wno-everything",
        "-Wsign-compare",
        "-ferror-limit=0",
    ];
    let results: Vec<_> = scan
        .par_iter()
        .map(|(p, src)| {
            let rel = p.strip_prefix(&ctx.root).unwrap_or(p).display().to_string();
            let (_, stderr, _) = flipped.clang(ctx, p, TAIL, &Reduce::none())?;
            let (h, errs, first) = hits(&p.display().to_string(), &rel, src, &stderr);
            Ok((rel, h, errs, first))
        })
        .collect::<Result<_, String>>()?;
    let mut stdout = String::new();
    let (mut n_hits, mut n_err) = (0, 0);
    let mut todo: Vec<&str> = Vec::new();
    let quoted = Regex::new(r"'([^']+)' file not found").unwrap();
    for (rel, h, errs, first) in &results {
        if *errs > 0 {
            n_err += 1;
            let t = quoted
                .captures(first)
                .and_then(|c| ungenerated(ctx, &gen, c.get(1).map_or("", |m| m.as_str())));
            let note = t.map_or(String::new(), |t| format!("  (generated: ninja {t})"));
            // a TU stops at its FIRST missing header, so name the module's
            // other ungenerated headers too, or each re-run reveals one more
            if let Some(dir) = t.and_then(|t| Path::new(t).parent()) {
                for g in &gen {
                    let g = g.as_str();
                    if Path::new(g).parent() == Some(dir)
                        && !todo.contains(&g)
                        && !ctx.build_dir.join(g).exists()
                    {
                        todo.push(g);
                    }
                }
            }
            stdout.push_str(&format!("#ERR {errs} {rel}  first: {first}{note}\n"));
        }
        for line in h {
            n_hits += 1;
            stdout.push_str(line);
            stdout.push('\n');
        }
    }
    stdout.push_str(&format!(
        "# {}: {} flipped .c scanned ({n_err} partly parsed), \
         {n_hits} mixed-sign min/max sites (review list, not a gate)\n",
        ctx.arch,
        results.len(),
    ));
    if !todo.is_empty() {
        stdout.push_str(&format!(
            "# some TUs partly parsed for want of {} generated headers; generate them and re-run:\n\
             #   (cd {} && bash ../tools/canon-run.sh ninja {})\n",
            todo.len(),
            ctx.build_dir.display(),
            todo.join(" "),
        ));
    }
    Ok(CheckOutput::new(stdout, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_split_handles_quotes_and_escapes() {
        assert_eq!(
            shell_split(r#"clang -DA="x y" -DB='\"q\"' a\ b  -c"#),
            ["clang", "-DA=x y", r#"-DB=\"q\""#, "a b", "-c"]
        );
    }

    #[test]
    fn keeps_only_sign_compare_on_a_minmax() {
        let src = "int f(void){\n x = min(a, b);\n if (i < n) {}\n y = CLAMP(a);\n}\n";
        let err = "\
/r/x.c:2:6: warning: comparison of integers of different signs: 'int' and 'UINT' [-Wsign-compare]
/r/x.c:3:7: warning: comparison of integers of different signs: 'int' and 'UINT' [-Wsign-compare]
/r/x.c:4:6: warning: comparison of integers of different signs: 'int' and 'UINT' [-Wsign-compare]
/r/h.h:9:1: note: expanded from macro 'max'
/r/x.c:5:1: error: boom
";
        let (h, errs, _) = hits("/r/x.c", "x.c", src, err);
        assert_eq!(errs, 1);
        assert_eq!(h.len(), 2, "{h:?}");
        assert!(h[0].starts_with("x.c:2: x = min(a, b);  || comparison"));
        assert!(
            h[1].starts_with("x.c:4: "),
            "macro note attributes line 4: {h:?}"
        );
    }
    #[test]
    fn generated_headers_reads_explicit_outputs_only() {
        let ninja = "build dll/win32/ole32/dcom.h | ${w}dll/win32/ole32/dcom.h: CUSTOM_COMMAND x.idl\n\
                     build dll/win32/ole32/dcom_p.c: CUSTOM_COMMAND x.idl\n\
                     build svc/svcctl_c.c svc/svcctl_c.h | ${w}svc/svcctl_c.c: CUSTOM_COMMAND y.idl\n\
                     rule CUSTOM_COMMAND\n";
        assert_eq!(
            generated_headers(ninja),
            vec!["dll/win32/ole32/dcom.h", "svc/svcctl_c.h"]
        );
    }

    #[test]
    fn foreign_arch_skips_other_arches_dirs_only() {
        let f = |a, p: &str| foreign_arch(a, Path::new(p));
        assert!(f("arm64", "hal/halx86/apic/apic.c"));
        assert!(f("arm64", "ntoskrnl/ke/amd64/xstate.c"));
        assert!(f("amd64", "ntoskrnl/ke/i386/cpu.c"));
        assert!(!f("amd64", "hal/halx86/generic/dma.c"));
        assert!(!f("i386", "boot/freeldr/freeldr/arch/i386/pc/pcmem.c"));
        assert!(!f("arm64", "ntoskrnl/mm/section.c"));
    }

    #[test]
    fn cmake_defs_takes_unconditional_literal_tokens_only() {
        let text = "remove_definitions(-D_WIN32_WINNT=0x502)\n\
                    add_definitions(-D_WIN32_WINNT=0x0A00 # comment\n    -D_CRTBLD -D${VAR})\n\
                    if(MSVC)\n    add_definitions(-DONLY_MSVC)\nendif()\n";
        let (adds, removes) = cmake_defs(text);
        assert_eq!(adds, vec!["-D_WIN32_WINNT=0x0A00", "-D_CRTBLD"]);
        assert_eq!(removes, vec!["-D_WIN32_WINNT=0x502"]);
    }

    #[test]
    fn resolve_picks_the_candidate_nearest_the_tu() {
        let mut idx = HashMap::new();
        idx.insert(
            "shared.h".to_string(),
            vec![
                PathBuf::from("/r/sdk/include/reactos/drivers/afd/shared.h"),
                PathBuf::from("/r/drivers/network/afd/include/afd/shared.h"),
                PathBuf::from("/r/dll/other/shared.h"),
            ],
        );
        let tu = Path::new("/r/drivers/network/afd/afd/main.c");
        assert_eq!(
            resolve(&idx, "afd/shared.h", tu),
            Some(PathBuf::from("/r/drivers/network/afd/include"))
        );
        assert_eq!(resolve(&idx, "nope.h", tu), None);
    }
}
