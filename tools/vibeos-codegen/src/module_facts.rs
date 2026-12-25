//! One owner for a C module's build facts: where its CMake target lives, how far its flip to
//! Rust has got, and which crates carry it. rustconv re-derived these in ~30 places from
//! different inputs, and at least 66 of 176 defects since 2026-11 were two of those places
//! disagreeing (docs/engineering/rustconv-module-facts-design.md). This module reads the
//! artifacts the build itself reads, CMakeLists.txt and the cell's `build.rs`/Cargo.toml,
//! and REFUSES a fact they cannot settle instead of guessing one.
//!
//! v1 covers flip state and crates (design steps 0 and 1). Source lists and per-TU flags
//! come later.
use crate::cells::graph::{args, branches, statements};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// `# x.c  # replaced by Rust (path)` (port, cargo_cell_gen) and `# x.c — replaced by Rust
/// (path)` (assembler's HAL spelling): both mean the same thing, recognised in ONE place.
fn replaced() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            // One line only: a path whose `)` wraps onto the next line must not swallow
            // that line's comment (shell32's CFileSysBindData ate CDefView's this way).
            r"(?m)^[ \t]*#[ \t]*(\S+\.(?:c|cc|cpp|cxx))[ \t]*(?:#|—)[ \t]*replaced by Rust(?:[ \t]*\(([^)\n]*)\)?)?",
        )
        .unwrap()
    })
}
fn staticlib() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r#"\.rust_(?:staticlib|lib)\(\s*"([^"]+)""#).unwrap())
}
fn sys_dep() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?m)^\s*([A-Za-z0-9_-]+-sys)\s*=").unwrap())
}

const DEFINERS: &[&str] = &[
    "add_library",
    "add_executable",
    "add_cargo_module",
    "add_cargo_kernel_dll",
];

/// A statement whose first argument names `target`, in one CMakeLists.
struct Found {
    cmake: PathBuf,
    text: String,
}

fn cmake_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = crate::source_walk::files(root)?
        .into_iter()
        .filter(|p| p.file_name().is_some_and(|n| n == "CMakeLists.txt"))
        .collect();
    files.sort();
    Ok(files)
}

fn defines(text: &str, target: &str) -> bool {
    statements(text).iter().any(|(_, _, cmd, raw)| {
        DEFINERS.contains(&cmd.as_str()) && args(raw).first().is_some_and(|a| a == target)
    })
}

fn find(root: &Path, target: &str, dir: Option<&str>) -> Result<Found, String> {
    let mut hits = Vec::new();
    let files = match dir {
        // The caller knows the module's directory (port's state): only its CMakeLists.
        Some(d) => vec![root.join(d).join("CMakeLists.txt")],
        None => cmake_files(root)?,
    };
    for f in files {
        let p = if f.is_absolute() {
            f.clone()
        } else {
            root.join(&f)
        };
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        if text.contains(target) && defines(&text, target) {
            hits.push(Found { cmake: p, text });
        }
    }
    match hits.len() {
        1 => Ok(hits.pop().unwrap()),
        0 => Err(format!("no CMakeLists defines a target named `{target}`")),
        _ => Err(format!(
            "`{target}` is defined in {} CMakeLists ({}); name the directory",
            hits.len(),
            hits.iter()
                .map(|h| rel(root, &h.cmake))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

/// The raw body of the first `cmd(<name> ...)` statement.
fn body<'a>(stmts: &'a [(usize, usize, String, String)], cmd: &str, name: &str) -> Option<&'a str> {
    stmts
        .iter()
        .find(|(_, _, c, raw)| c == cmd && args(raw).first().is_some_and(|a| a == name))
        .map(|(_, _, _, raw)| raw.as_str())
}

/// `raw` with every `${VAR}` that a `set()`/`list(APPEND)` in `stmts` defines replaced by
/// the variable's value: its bodies (comments kept, so flipped lines stay visible) with
/// nested `${...}` resolved the same way, minus the items a `list(REMOVE_ITEM VAR ...)`
/// drops. cicero and vfatlib name only `${SOURCE}` in `add_library`; crt nests lists
/// (`CRTMATH_SOURCE` holds `${CRT_FLOAT_SOURCE}`) and takes 53 flipped files back out of
/// `LIBCNTPR_SOURCE` with one top-level REMOVE_ITEM.
///
/// Liveness means "live on SOME configuration", so every branch's append counts, and a
/// removal inside an `if()` drops an item only where the item's own conditions include all
/// of the removal's: crt appends `except/amd64/ehandler.c` under `elseif(ARCH STREQUAL
/// "amd64")`, splices that list into `LIBCNTPR_SOURCE`, and removes it again under
/// `if(ARCH STREQUAL "amd64")`. Conditions compare by their normalized text, accumulated
/// down the `${...}` chain; an else() branch is its own atom. That errs only toward "live".
/// File-local; an unset variable stays as written.
fn expand(stmts: &[(usize, usize, String, String)], raw: &str) -> String {
    // Parsed once per call: re-scanning every statement per variable per pass (with a
    // regex compiled per `args()` call) made one crt lookup take 18 s in the debug build.
    let atoms = gate_atoms(stmts);
    let mut bodies: BTreeMap<String, Vec<Part>> = BTreeMap::new();
    let mut removed: BTreeMap<String, Vec<Removal>> = BTreeMap::new();
    for ((_, _, cmd, body), gates) in stmts.iter().zip(branches(stmts)) {
        let a = args(body);
        let conds: BTreeSet<String> = gates.iter().filter_map(|g| atoms.get(g).cloned()).collect();
        let (name, skip) = match (
            cmd.as_str(),
            a.first().map(String::as_str),
            a.get(1).map(String::as_str),
        ) {
            ("set", Some(n), _) => (n.to_owned(), 1),
            ("list", Some("APPEND"), Some(n)) => (n.to_owned(), 2),
            ("list", Some("REMOVE_ITEM"), Some(n)) => {
                let items = a[2..]
                    .iter()
                    .map(|t| t.trim_matches('"').to_owned())
                    .collect();
                removed
                    .entry(n.to_owned())
                    .or_default()
                    .push(Removal { items, conds });
                continue;
            }
            _ => continue,
        };
        // Drop the leading keyword tokens but keep the comment lines that follow them.
        let mut rest = body.as_str();
        for _ in 0..skip {
            rest = rest.trim_start();
            rest = &rest[rest.find(char::is_whitespace).unwrap_or(rest.len())..];
        }
        bodies.entry(name).or_default().push(Part {
            text: rest.to_owned(),
            conds,
        });
    }
    let mut seen = Vec::new();
    substitute(&bodies, &removed, raw, &BTreeSet::new(), &[], &mut seen)
}

/// One `set()`/`list(APPEND)` body and the conditions of the branches enclosing it.
struct Part {
    text: String,
    conds: BTreeSet<String>,
}

/// One `list(REMOVE_ITEM)`: what it drops, and under which conditions.
#[derive(Clone)]
struct Removal {
    items: BTreeSet<String>,
    conds: BTreeSet<String>,
}

/// Each `(if-index, branch)` of `graph::branches` mapped to its condition atom: the if()'s or
/// elseif()'s own normalized condition, or a unique `else:<n>` (nothing else implies it).
fn gate_atoms(stmts: &[(usize, usize, String, String)]) -> BTreeMap<(usize, usize), String> {
    let norm = |raw: &str| raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let (mut out, mut stack, mut next) = (BTreeMap::new(), Vec::<(usize, usize)>::new(), 0);
    for (_, _, cmd, raw) in stmts {
        match cmd.as_str() {
            "if" => {
                stack.push((next, 0));
                out.insert((next, 0), norm(raw));
                next += 1;
            }
            "elseif" | "else" => {
                if let Some(x) = stack.last_mut() {
                    x.1 += 1;
                    let atom = if cmd == "else" {
                        format!("else:{}:{}", x.0, x.1)
                    } else {
                        norm(raw)
                    };
                    out.insert(*x, atom);
                }
            }
            "endif" => {
                stack.pop();
            }
            _ => {}
        }
    }
    out
}

/// `text` with each defined `${VAR}` replaced by its resolved value. `ctx` holds the
/// conditions accumulated so far, `pending` the removals of the variables being resolved.
/// `seen` is the chain of variables being resolved, so `list(APPEND X ${X} y)` and longer
/// cycles stop growing.
fn substitute(
    bodies: &BTreeMap<String, Vec<Part>>,
    removed: &BTreeMap<String, Vec<Removal>>,
    text: &str,
    ctx: &BTreeSet<String>,
    pending: &[Removal],
    seen: &mut Vec<String>,
) -> String {
    static VAR: OnceLock<Regex> = OnceLock::new();
    let var = VAR.get_or_init(|| Regex::new(r"\$\{([A-Za-z0-9_]+)\}").unwrap());
    var.replace_all(text, |c: &regex::Captures| {
        let name = &c[1];
        let Some(parts) = bodies.get(name) else {
            return c[0].to_owned();
        };
        if seen.iter().any(|s| s == name) || seen.len() >= 8 {
            return String::new();
        }
        seen.push(name.to_owned());
        let mut pending = pending.to_vec();
        pending.extend(removed.get(name).into_iter().flatten().cloned());
        let value = parts
            .iter()
            .map(|part| {
                let ctx: BTreeSet<String> = ctx.union(&part.conds).cloned().collect();
                let value = substitute(bodies, removed, &part.text, &ctx, &pending, seen);
                let drop: BTreeSet<String> = pending
                    .iter()
                    .filter(|r| r.conds.is_subset(&ctx))
                    .flat_map(|r| r.items.iter().cloned())
                    .collect();
                if drop.is_empty() {
                    value
                } else {
                    without_items(&value, &drop)
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        seen.pop();
        value
    })
    .into_owned()
}

/// `text` with every uncommented token in `drop` deleted; comments are left alone.
fn without_items(text: &str, drop: &BTreeSet<String>) -> String {
    text.lines()
        .map(|line| {
            let cut = line
                .char_indices()
                .find(|&(i, ch)| ch == '#' && (i == 0 || line[..i].ends_with(char::is_whitespace)))
                .map_or(line.len(), |(i, _)| i);
            let (code, comment) = line.split_at(cut);
            let kept: Vec<&str> = code
                .split_whitespace()
                .filter(|t| !drop.contains(t.trim_matches('"')))
                .collect();
            match (kept.is_empty(), comment.is_empty()) {
                (true, _) => comment.to_owned(),
                (false, true) => kept.join(" "),
                (false, false) => format!("{} {comment}", kept.join(" ")),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_source(tok: &str) -> bool {
    let t = tok.trim_matches('"');
    [".c", ".cc", ".cpp", ".cxx"].iter().any(|s| t.ends_with(s))
}

/// Live (uncommented) sources and translated (`replaced by Rust`) sources of a list body.
fn sources(raw: &str) -> (Vec<String>, Vec<(String, String)>) {
    let live = args(raw)
        .into_iter()
        .filter(|t| is_source(t))
        .map(|t| t.trim_matches('"').to_owned())
        .collect();
    let translated = replaced()
        .captures_iter(raw)
        .map(|c| {
            (
                c[1].to_owned(),
                c.get(2).map_or("", |m| m.as_str()).trim().to_owned(),
            )
        })
        .collect();
    (live, translated)
}

fn keyword(raw: &str, key: &str) -> Option<String> {
    let a = args(raw);
    a.iter()
        .position(|x| x == key)
        .and_then(|i| a.get(i + 1))
        .cloned()
}

/// The single `*-sys` crate `crate_dir`'s Cargo.toml declares, or why there is not one.
pub fn declared_sys(crate_dir: &Path) -> Result<String, String> {
    let toml = crate_dir.join("Cargo.toml");
    let text = std::fs::read_to_string(&toml).map_err(|e| format!("{}: {e}", toml.display()))?;
    let deps: BTreeSet<String> = sys_dep()
        .captures_iter(&text)
        .map(|c| c[1].to_owned())
        .collect();
    match deps.len() {
        1 => Ok(deps.into_iter().next().unwrap()),
        0 => Err(format!(
            "{}: declares no `*-sys` dependency",
            toml.display()
        )),
        _ => Err(format!(
            "{}: declares several `*-sys` dependencies ({}); refusing to guess",
            toml.display(),
            deps.into_iter().collect::<Vec<_>>().join(", ")
        )),
    }
}

fn fact(r: Result<String, String>) -> Value {
    match r {
        Ok(v) => json!(v),
        Err(why) => json!({ "unknown": why }),
    }
}

/// The target that owns `tu` (repo-relative), and its directory: the design's
/// `module-facts --tu`. Walks up from the file to the first CMakeLists that mentions it, and
/// there takes every target whose source list names it (live or `replaced by Rust`), or
/// whose `<t>_c` oracle does; a `_shims`/`_static` helper answers as its cell. Exactly one
/// owner, or a refusal naming the candidates: never the first match.
pub fn owner_of(root: &Path, tu: &str) -> Result<(String, String), String> {
    let path = Path::new(tu);
    let mut dir = path.parent();
    let mut history_failed: Option<String> = None;
    while let Some(d) = dir {
        let cml = root.join(d).join("CMakeLists.txt");
        if let Ok(text) = std::fs::read_to_string(&cml) {
            let text = with_includes(root, d, &text, 4);
            let names = |tok: &str| names_tu(tok, d, path);
            let stmts = statements(&text);
            let cells: BTreeSet<String> = stmts
                .iter()
                .filter(|(_, _, c, _)| c == "add_cargo_module" || c == "add_cargo_kernel_dll")
                .filter_map(|(_, _, _, raw)| args(raw).first().cloned())
                .collect();
            let as_owner = |name: &str| -> String {
                let stem = name.trim_end_matches("_shims").trim_end_matches("_static");
                if cells.contains(stem) {
                    stem.to_owned()
                } else {
                    name.to_owned()
                }
            };
            let mut owners = BTreeSet::new();
            for (_, _, c, raw) in &stmts {
                if !DEFINERS.contains(&c.as_str()) {
                    continue;
                }
                let a = args(raw);
                let Some(name) = a.first() else { continue };
                let body = expand(&stmts, raw);
                let (live, translated) = sources(&body);
                if live.iter().any(|t| names(t)) || translated.iter().any(|(c, _)| names(c)) {
                    owners.insert(as_owner(name));
                }
            }
            // Free-standing `replaced by Rust` comments (a fully flipped cell): the file's
            // one cell owns them.
            if owners.is_empty() && cells.len() == 1 {
                if replaced().captures_iter(&text).any(|c| names(&c[1])) {
                    owners.extend(cells.iter().cloned());
                }
            }
            if let Ok(oracle) = std::fs::read_to_string(root.join(d).join("c_oracle.cmake")) {
                for (_, _, c, raw) in statements(&oracle) {
                    let a = args(&raw);
                    if DEFINERS.contains(&c.as_str()) && a.iter().skip(1).any(|t| names(t)) {
                        if let Some(n) = a.first().and_then(|n| n.strip_suffix("_c")) {
                            owners.insert(n.to_owned());
                        }
                    }
                }
            }
            // A fully flipped cell often names its TUs only in prose comments (`# list(APPEND
            // SOURCE legide.c)`), which are not evidence. The CMakeLists just before the flip
            // is: the target that compiled the file then, if it is a cell of this file now.
            // Walked newest first, to the last revision in which some target still compiled it
            // (a cohab flip can precede the cargo conversion by many commits: legide).
            if owners.is_empty() && !cells.is_empty() {
                let revisions = history(root, &d.join("CMakeLists.txt").to_string_lossy(), 60)
                    .unwrap_or_else(|why| {
                        history_failed.get_or_insert(why);
                        Vec::new()
                    });
                for pre in revisions {
                    let pre_stmts = statements(&pre);
                    for (_, _, c, raw) in &pre_stmts {
                        if !DEFINERS.contains(&c.as_str()) {
                            continue;
                        }
                        let a = args(raw);
                        let Some(name) = a.first() else { continue };
                        let (live, _) = sources(&expand(&pre_stmts, raw));
                        let owner = as_owner(name);
                        if live.iter().any(|t| names(t)) && cells.contains(&owner) {
                            owners.insert(owner);
                        }
                    }
                    if !owners.is_empty() {
                        break;
                    }
                }
            }
            match owners.len() {
                0 => {}
                1 => {
                    let d = d.to_string_lossy().into_owned();
                    return Ok((owners.into_iter().next().unwrap_or_default(), d));
                }
                _ => {
                    return Err(format!(
                        "{tu} is named by several targets in {}: {}",
                        rel(root, &cml),
                        owners.into_iter().collect::<Vec<_>>().join(", ")
                    ))
                }
            }
        }
        dir = d.parent().filter(|p| !p.as_os_str().is_empty());
    }
    Err(match history_failed {
        Some(why) => {
            format!("no CMakeLists names {tu}, and the git-history fallback could not run: {why}")
        }
        None => match Path::new(tu)
            .ancestors()
            .skip(1)
            .map(|d| d.join("CMakeLists.txt"))
            .find(|c| root.join(c).is_file())
            .and_then(|c| {
                let name = Path::new(tu).file_name()?.to_string_lossy().into_owned();
                shallow_note(root, &c.to_string_lossy(), &name)
            }) {
            Some(note) => format!("no CMakeLists names {tu} in the history here; {note}"),
            None => format!("no CMakeLists names {tu}"),
        },
    })
}

/// `text` (the CMakeLists of `dir`) with each `include(<rel>.cmake)` spliced in where it
/// stands, recursively. CMake keeps CMAKE_CURRENT_SOURCE_DIR at the including directory, so
/// the paths an included list names are relative to `dir` (crt's `float/float.cmake` lists
/// `float/_controlfp_s.c`). Only literal relative paths; a `${VAR}` include is left as is.
fn with_includes(root: &Path, dir: &Path, text: &str, depth: u8) -> String {
    static R: OnceLock<Regex> = OnceLock::new();
    let re = R.get_or_init(|| {
        Regex::new(r"(?m)^[ \t]*include[ \t]*\([ \t]*([A-Za-z0-9_./-]+\.cmake)[ \t]*\)").unwrap()
    });
    if depth == 0 {
        return text.to_owned();
    }
    re.replace_all(text, |c: &regex::Captures| {
        // The C oracle's `<t>_c` targets are evidence about the pre-flip module, read on
        // their own; spliced in, they would read as the build (xinput1_3's main.c).
        if c[1].ends_with("c_oracle.cmake") {
            return c[0].to_owned();
        }
        match std::fs::read_to_string(root.join(dir).join(&c[1])) {
            Ok(inc) => with_includes(root, dir, &inc, depth - 1),
            Err(_) => c[0].to_owned(),
        }
    })
    .into_owned()
}

/// Is `tu` (repo-relative) compiled by some target? The nearest CMakeLists, walking up
/// from the file, that names it (live, `replaced by Rust`, or in an oracle) decides: live
/// when a target defined there lists it on an uncommented line, `${VAR}` lists expanded.
/// A file no CMakeLists names is not live. Unlike the old "an uncommented line ends in the
/// basename" test, a `set(...)` no target consumes, a sibling's `x/common.c` and prose all
/// say nothing.
pub fn tu_live(root: &Path, tu: &str) -> bool {
    let path = Path::new(tu);
    let mut dir = path.parent();
    while let Some(d) = dir {
        if let Ok(text) = std::fs::read_to_string(root.join(d).join("CMakeLists.txt")) {
            let text = with_includes(root, d, &text, 4);
            let names = |tok: &str| names_tu(tok, d, path);
            let stmts = statements(&text);
            let mut named = false;
            for (_, _, c, raw) in &stmts {
                if !DEFINERS.contains(&c.as_str()) {
                    continue;
                }
                let (live, translated) = sources(&expand(&stmts, raw));
                if live.iter().any(|t| names(t)) {
                    return true;
                }
                named |= translated.iter().any(|(c, _)| names(c));
            }
            named |= replaced().captures_iter(&text).any(|c| names(&c[1]));
            if named {
                return false;
            }
        }
        dir = d.parent().filter(|p| !p.as_os_str().is_empty());
    }
    false
}

/// Does a CMake source token, read in directory `dir`, name the repo-relative file `tu`?
/// `${REACTOS_SOURCE_DIR}/x` names x from the repo root (vfatlib's vendored
/// dosfstools/common.c is not its own common.c); anything else is relative to `dir`, with
/// `.`/`..` resolved: d3dx9.cmake lists `${CMAKE_CURRENT_SOURCE_DIR}/../d3dx9_36/animation.c`,
/// which IS d3dx9_36's own animation.c (20 files read dead without this).
fn names_tu(tok: &str, dir: &Path, tu: &Path) -> bool {
    let t = tok.trim_matches('"');
    let full = match t.strip_prefix("${REACTOS_SOURCE_DIR}/") {
        Some(abs) => PathBuf::from(abs),
        None => dir.join(t.strip_prefix("${CMAKE_CURRENT_SOURCE_DIR}/").unwrap_or(t)),
    };
    lexical(&full).is_some_and(|p| p == tu)
}

/// `p` with `.` and `..` collapsed lexically (no filesystem access); None if `..` would
/// climb above the repo root.
fn lexical(p: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            other => out.push(other),
        }
    }
    Some(out)
}

/// Does this compile command define UNICODE? (`-DUNICODE`, or `-D UNICODE` split.)
fn argv_unicode(e: &Value) -> bool {
    let toks: Vec<String> = match e["arguments"].as_array() {
        Some(a) => a
            .iter()
            .filter_map(|t| t.as_str().map(str::to_owned))
            .collect(),
        None => e["command"]
            .as_str()
            .unwrap_or("")
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
    };
    toks.iter().enumerate().any(|(i, t)| {
        t == "-DUNICODE"
            || t == "-DUNICODE=1"
            || (t == "-D" && toks.get(i + 1).is_some_and(|n| n == "UNICODE"))
    })
}

/// `set_module_type(<target> ...)`'s UNICODE in the CMakeLists as it was just before the
/// commit that first made `<dir>` a cargo cell; Ok(None) when there is no such commit or line,
/// Err when git itself could not answer (so the caller can say so instead of "no history").
fn preflip_module_type(
    root: &Path,
    dir: &str,
    target: &str,
    module_type: &dyn Fn(&[(usize, usize, String, String)], &str) -> Option<bool>,
) -> Result<Option<(String, bool)>, String> {
    let Some((commit, pre)) = preflip_cmakelists(root, dir)? else {
        return Ok(None);
    };
    Ok(module_type(&statements(&pre), target).map(|u| (commit, u)))
}

/// `git <args>` in `root`. Err carries git's own stderr (an index.lock, a bad object) or the
/// spawn failure (no git binary), so a refusal built on it names the real cause.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let o = std::process::Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(|e| format!("git could not run: {e}"))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    } else {
        Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&o.stderr).trim()
        ))
    }
}

/// `git log <args>`. A shallow clone is not refused here: this repo's single graft is the
/// fork point, so every project revision is present. Whether shallowness matters is decided
/// where a lookup comes back EMPTY (`shallow_note`), the only case it can explain.
fn git_log(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut full = vec!["log"];
    full.extend_from_slice(args);
    git(root, &full)
}

/// Why an empty history lookup of `file` for `token` may be wrong: the clone is shallow, the
/// file's oldest visible revision is a grafted commit, AND the file's text at that graft
/// already contains `token`, so what the lookup wanted may lie in the missing history. None
/// otherwise. This repo is grafted at the fork point, so a file that existed then has the
/// graft as its oldest revision; but `add_cargo_module` (vibeos-only) is in no graft text, so
/// its absence there proves the conversion is in visible history.
fn shallow_note(root: &Path, file: &str, token: &str) -> Option<String> {
    let shallow = git(root, &["rev-parse", "--is-shallow-repository"]).ok()?;
    if shallow.trim() != "true" {
        return None;
    }
    let grafts = git(root, &["rev-parse", "--git-path", "shallow"])
        .ok()
        .and_then(|p| std::fs::read_to_string(root.join(p.trim())).ok())?;
    let log = git(root, &["log", "--format=%H", "--", file]).ok()?;
    let oldest = log.split_whitespace().last()?;
    if !grafts.split_whitespace().any(|g| g == oldest) {
        return None;
    }
    let at_graft = git(root, &["show", &format!("{oldest}:{file}")]).ok()?;
    at_graft.contains(token).then(|| {
        format!(
            "the clone is shallow, and {file} already mentions `{token}` at its graft ({}): \
             the revision that answers may be older than this history",
            &oldest[..11.min(oldest.len())]
        )
    })
}

/// The texts `file` had in its last `limit` revisions that changed it, newest first. A
/// revision whose parent lacks the file (the one that created it, or a root commit) is
/// skipped: that is history, not a failure.
fn history(root: &Path, file: &str, limit: usize) -> Result<Vec<String>, String> {
    let n = format!("-{limit}");
    let log = git_log(root, &[&n, "--format=%H", "--", file])?;
    Ok(log
        .split_whitespace()
        .filter_map(|c| git(root, &["show", &format!("{c}~1:{file}")]).ok())
        .collect())
}

/// `<dir>/CMakeLists.txt` as it was just before the commit that first added
/// `add_cargo_module` to it, with that commit's short id; Ok(None) without such history.
fn preflip_cmakelists(root: &Path, dir: &str) -> Result<Option<(String, String)>, String> {
    let cml = format!("{dir}/CMakeLists.txt");
    let log = git_log(root, &["--format=%H", "-S", "add_cargo_module", "--", &cml])?;
    let Some(first) = log.split_whitespace().last() else {
        return match shallow_note(root, &cml, "add_cargo_module") {
            Some(note) => Err(note),
            None => Ok(None),
        };
    };
    Ok(git(root, &["show", &format!("{first}~1:{cml}")])
        .ok()
        .map(|pre| (first[..11.min(first.len())].to_owned(), pre)))
}

/// Whether `target` compiles with UNICODE, from every source that can say, which must agree.
///
/// Four readers answered this differently before (`port._module_is_unicode`, `cpp_com.
/// module_is_unicode`, `profile_derive`'s CMake parse, and the compile db itself), and on
/// the 340 port modules they disagreed for 150. The sources, most direct first:
/// - `compile_commands.json` (amd64): the real argv of the module's TUs. After a flip these
///   come from the `<target>_c` oracle, a faithful copy of the pre-flip target.
/// - `c_oracle.cmake`: `set_module_type(<target>_c ...)`, the pre-flip module type.
/// - the module's CMakeLists: `set_module_type(<target> ...)` for THIS target (the first one
///   in the file can be a sibling's: the namesake hazard), and UNICODE in
///   `target_compile_definitions(<target>|<target>_shims ...)` or `add_definitions(-DUNICODE)`.
///
/// - the PRE-FLIP CMakeLists, from git: the parent of the oldest commit that added
///   `add_cargo_module` to this file. A cell keeps no `set_module_type` and most cells have no
///   oracle, so for 168 of 340 port modules history is the only record (121 of them UNICODE).
///   Named with its commit; a tree without history simply has one source fewer.
///
/// NOT a source: a cell's build.rs. Its defines are the resource compile's, and six UNICODE
/// cells (certutil, schtasks, sdbinst, setup16, testgui, wing32) carry none there; reading
/// their absence as "ANSI" is how cpp_com bound the A half of the SDK's type names.
/// A stale or missing compile db drops out as a source (`db_unavailable` says why); the
/// CMake sources still answer. Sources that disagree are `unknown`, with every vote shown.
fn unicode(
    root: &Path,
    dir: &str,
    target: &str,
    stmts: &[(usize, usize, String, String)],
    files: &BTreeSet<String>,
) -> Value {
    let mut votes: Vec<(String, bool)> = Vec::new();
    let mut notes = serde_json::Map::new();
    match crate::cells::compile_db(root, "amd64") {
        Ok(db) => {
            let mut seen = Vec::new();
            for e in &db {
                let f = e["file"].as_str().unwrap_or("");
                let r = f
                    .strip_prefix("/tmp/vibeos/")
                    .or_else(|| f.strip_prefix(&format!("{}/", root.display())))
                    .unwrap_or(f);
                if files.contains(r)
                    && (r.ends_with(".c") || r.ends_with(".cpp") || r.ends_with(".cc"))
                {
                    seen.push(argv_unicode(e));
                }
            }
            match (seen.iter().all(|u| *u), seen.iter().any(|u| *u)) {
                _ if seen.is_empty() => {}
                (true, _) => votes.push(("compile_commands.json".into(), true)),
                (false, false) => votes.push(("compile_commands.json".into(), false)),
                (false, true) => {
                    notes.insert(
                        "db_mixed".into(),
                        json!("some of the module's TUs define UNICODE and some do not"),
                    );
                    votes.push(("compile_commands.json (mixed)".into(), false));
                    votes.push(("compile_commands.json (mixed)".into(), true));
                }
            }
        }
        Err(e) => {
            notes.insert("db_unavailable".into(), json!(e.to_string()));
        }
    }
    let module_type = |stmts: &[(usize, usize, String, String)], name: &str| -> Option<bool> {
        stmts
            .iter()
            .filter(|(_, _, c, _)| c == "set_module_type")
            .map(|(_, _, _, raw)| args(raw))
            .find(|a| a.first().is_some_and(|n| n == name))
            .map(|a| a.iter().any(|x| x == "UNICODE"))
    };
    let oracle = root.join(dir).join("c_oracle.cmake");
    if let Ok(text) = std::fs::read_to_string(&oracle) {
        if let Some(u) = module_type(&statements(&text), &format!("{target}_c")) {
            votes.push(("c_oracle.cmake".into(), u));
        }
    }
    if let Some(u) = module_type(stmts, target) {
        votes.push(("set_module_type".into(), u));
    }
    match preflip_module_type(root, dir, target, &module_type) {
        Ok(Some((commit, u))) => votes.push((format!("pre-flip CMakeLists @ {commit}"), u)),
        Ok(None) => {}
        Err(why) => {
            notes.insert("history_unavailable".into(), json!(why));
        }
    }
    let shims = format!("{target}_shims");
    let defines_unicode = stmts.iter().any(|(_, _, c, raw)| {
        let a = args(raw);
        (c == "target_compile_definitions"
            && a.first().is_some_and(|n| n == target || n == &shims)
            && a.iter().any(|x| x == "UNICODE"))
            || (c == "add_definitions" && a.iter().any(|x| x == "-DUNICODE"))
    });
    if defines_unicode {
        votes.push(("CMake definitions".into(), true));
    }
    let from: Vec<String> = votes.iter().map(|(s, _)| s.clone()).collect();
    let answer = match (votes.iter().all(|(_, u)| *u), votes.iter().any(|(_, u)| *u)) {
        _ if votes.is_empty() => {
            json!({"unknown": "no compile command, oracle or CMake declaration says"})
        }
        (true, _) => json!(true),
        (false, false) => json!(false),
        (false, true) => json!({"unknown": format!("sources disagree: {}",
            votes.iter().map(|(s, u)| format!("{s}={u}")).collect::<Vec<_>>().join(", "))}),
    };
    let mut out = serde_json::Map::new();
    out.insert("value".into(), answer);
    out.insert("from".into(), json!(from));
    out.extend(notes);
    Value::Object(out)
}

/// Everything v1 knows about `target`. `tus` is the caller's translation set (port's
/// `state["tus"]`): whether a live shim TU still has flip work depends on what is being
/// translated, which no build artifact records, so it is an input and never a guess.
pub fn facts(
    root: &Path,
    target: &str,
    dir: Option<&str>,
    output_crate: Option<&str>,
    tus: &[String],
) -> Value {
    let found = match find(root, target, dir) {
        Ok(f) => f,
        Err(why) => return json!({ "target": target, "unknown": why }),
    };
    let stmts = statements(&found.text);
    // A helper library port recorded as "the target" (`batt_shims`, `psapi_static`) is
    // answered as the cargo cell that owns it: the cell whose arguments name it, or whose
    // name is its stem. One rule, here, instead of each caller guessing.
    let queried = target;
    let owner = if body(&stmts, "add_cargo_module", target).is_some() {
        None
    } else {
        let stem = target
            .trim_end_matches("_shims")
            .trim_end_matches("_static");
        let cells: Vec<String> = stmts
            .iter()
            .filter(|(_, _, c, _)| c == "add_cargo_module" || c == "add_cargo_kernel_dll")
            .map(|(_, _, _, raw)| args(raw))
            .filter(|a| {
                a.first().is_some_and(|n| n == stem) || a.iter().skip(1).any(|x| x == target)
            })
            .filter_map(|a| a.first().cloned())
            .collect();
        match cells.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    };
    let target: &str = owner.as_deref().unwrap_or(target);
    let dir = rel(root, found.cmake.parent().unwrap_or(root));
    let rust = root.join("sdk/lib/rust");

    let cargo = body(&stmts, "add_cargo_module", target)
        .or_else(|| body(&stmts, "add_cargo_kernel_dll", target));
    let shims = body(&stmts, "add_library", &format!("{target}_shims"));
    let own =
        body(&stmts, "add_library", target).or_else(|| body(&stmts, "add_executable", target));
    let list = expand(&stmts, shims.or(own).unwrap_or(""));
    let (live, mut translated) = sources(&list);
    // A fully flipped classic module keeps its `replaced by Rust` lines as free-standing
    // comments above an INTERFACE library (apisets). They belong to the target when the
    // file defines no other one; with several targets they are not attributable, so they
    // are left out rather than guessed.
    let defined: BTreeSet<String> = stmts
        .iter()
        .filter(|(_, _, c, _)| DEFINERS.contains(&c.as_str()))
        .filter_map(|(_, _, _, raw)| args(raw).first().cloned())
        .filter(|n| n != &format!("{target}_shims"))
        .collect();
    // ...or, in a file with several targets, when the comment's Rust path names this
    // target's crate (winegdi, user32_optional_vista): the path is the attribution.
    if translated.is_empty() {
        let inside = |at: usize| stmts.iter().any(|(b, e, _, _)| (*b..*e).contains(&at));
        let mine = format!("/{target}-rust/");
        translated = replaced()
            .captures_iter(&found.text)
            .filter(|c| !inside(c.get(0).unwrap().start()))
            .filter(|c| {
                defined.len() == 1
                    || c.get(2).map_or("", |m| m.as_str()).contains(&mine)
                    || output_crate.is_some_and(|o| {
                        c.get(2)
                            .map_or("", |m| m.as_str())
                            .contains(&format!("/{o}/"))
                    })
            })
            .map(|c| {
                (
                    c[1].to_owned(),
                    c.get(2).map_or("", |m| m.as_str()).trim().to_owned(),
                )
            })
            .collect();
    }
    // Compare repo-relative PATHS, never basenames: vfatlib compiles the vendored
    // dosfstools/common.c beside its own translated common.c, and a basename match calls
    // the vendored one "a translated TU still compiled".
    let repo_rel = |tok: &str| -> String {
        let t = tok.trim_matches('"');
        if let Some(r) = t.strip_prefix("${REACTOS_SOURCE_DIR}/") {
            r.to_owned()
        } else if let Some(r) = t.strip_prefix("${CMAKE_CURRENT_SOURCE_DIR}/") {
            format!("{dir}/{r}")
        } else {
            format!("{dir}/{t}")
        }
    };
    let wanted: BTreeSet<String> = tus
        .iter()
        .map(|t| {
            if t.contains('/') {
                t.clone()
            } else {
                format!("{dir}/{t}")
            }
        })
        .collect();
    let live_translated: Vec<String> = live
        .iter()
        .filter(|p| wanted.contains(&repo_rel(p)))
        .cloned()
        .collect();

    let cell = cargo.and_then(|raw| args(raw).get(1).cloned());
    let cmake_body =
        cargo.and_then(|raw| keyword(raw, "BODY_CRATE").or_else(|| keyword(raw, "BODY_CRATES")));
    let build_rs_bodies: Vec<String> = cell
        .as_ref()
        .and_then(|c| std::fs::read_to_string(rust.join(c).join("build.rs")).ok())
        .map(|t| {
            staticlib()
                .captures_iter(&t)
                .map(|c| c[1].to_owned())
                .collect()
        })
        .unwrap_or_default();

    // The body crate this cell links, if exactly one: the fact (1) and (3) of the 2026-12-05
    // stage_flip collision both needed and neither had.
    let body_crate: Option<String> = match build_rs_bodies.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    };
    let state = if cargo.is_none() {
        match (translated.is_empty(), live.is_empty()) {
            (true, _) => "c",
            (false, false) => "partial",
            (false, true) => "flipped",
        }
    } else if build_rs_bodies.is_empty() && translated.is_empty() {
        // Converted to cargo BEFORE any translation (the body-less waves: dsound): the C
        // still lives in <target>_shims and nothing was flipped yet. Not an interruption.
        "bodyless"
    } else if build_rs_bodies.is_empty() {
        "interrupted"
    } else if output_crate.is_some_and(|o| !build_rs_bodies.iter().any(|b| b == o)) {
        "reported_elsewhere"
    } else if !live_translated.is_empty() {
        "cell_live_tus"
    } else {
        "cell"
    };

    let output = output_crate
        .map(str::to_owned)
        .or_else(|| body_crate.clone())
        .or_else(|| cmake_body.clone());
    let sys = match &output {
        Some(o) if rust.join(o).join("Cargo.toml").is_file() => declared_sys(&rust.join(o)),
        Some(o) => Err(format!(
            "output crate {o} does not exist yet; pass --sys-crate"
        )),
        None => Err("no output crate: not a cell, and none was named".into()),
    };

    let files: BTreeSet<String> = live
        .iter()
        .map(|p| repo_rel(p))
        .chain(translated.iter().map(|(c, _)| repo_rel(c)))
        .collect();
    let unicode = unicode(root, &dir, target, &stmts, &files);

    json!({
        "target": target,
        "queried": queried,
        "unicode": unicode,
        "dir": dir,
        "cmake": rel(root, &found.cmake),
        "flip": {
            "state": state,
            "cell_crate": cell,
            "cmake_body_crate": cmake_body,
            "build_rs_bodies": build_rs_bodies,
            "live_sources": live,
            "translated_sources": translated.iter().map(|(c, r)| json!({"c": c, "rust": r})).collect::<Vec<_>>(),
            "live_translated_tus": live_translated,
        },
        "crates": {
            "output": output,
            "sys": fact(sys),
            "sys_from": "the output crate's Cargo.toml",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A scratch tree that goes when the test ends, passed or not.
    struct Tree(PathBuf);
    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    impl std::ops::Deref for Tree {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }
    impl AsRef<Path> for Tree {
        fn as_ref(&self) -> &Path {
            &self.0
        }
    }

    fn tree(name: &str, cml: &str, crates: &[(&str, &str, Option<&str>)]) -> Tree {
        let root = std::env::temp_dir().join(format!("module-facts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("dll/win32/m")).unwrap();
        fs::write(root.join("dll/win32/m/CMakeLists.txt"), cml).unwrap();
        for (c, toml, build) in crates {
            let d = root.join("sdk/lib/rust").join(c);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("Cargo.toml"), toml).unwrap();
            if let Some(b) = build {
                fs::write(d.join("build.rs"), b).unwrap();
            }
        }
        Tree(root)
    }
    const CELL: &str = "add_library(m_shims OBJECT\n    # a.c  # replaced by Rust (sdk/lib/rust/m-rust/src/a.rs)\n    b.c\n    ${CMAKE_CURRENT_BINARY_DIR}/gen.c)\nadd_cargo_module(m m-cargo m.dll\n    BODY_CRATE m-rust\n    EXTRA_DEPENDS m_shims)\n";
    const LINKS_BODY: &str =
        "fn main() { b.rust_staticlib(\"m-rust\").c_from_compile_db(\"m_shims\", &[]); }";
    const SYS: &str = "[dependencies]\nntdll-sys = { path = \"../ntdll-sys\" }\n";

    #[test]
    fn the_stage_flip_collision_cases_each_get_one_state() {
        // (1) a finished cell: refuse a re-flip.
        let r = tree(
            "cell",
            CELL,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        let f = facts(&r, "m", None, None, &["a.c".into()]);
        assert_eq!(f["flip"]["state"], "cell");
        assert_eq!(f["crates"]["sys"], "ntdll-sys");
        // (4) a generated source keeps the shims list non-empty.
        assert!(f["flip"]["live_sources"].to_string().contains("gen.c"));
        // (2) a live shim TU that is being translated: flip work remains.
        assert_eq!(
            facts(&r, "m", None, None, &["b.c".into()])["flip"]["state"],
            "cell_live_tus"
        );
        // The wined3d hole: a re-port into ANOTHER crate is not "interrupted".
        assert_eq!(
            facts(&r, "m", None, Some("m2-rust"), &[])["flip"]["state"],
            "reported_elsewhere"
        );
        // A cell converted before translation: no body, nothing flipped yet.
        let pre = CELL.replace(
            "# a.c  # replaced by Rust (sdk/lib/rust/m-rust/src/a.rs)",
            "a.c",
        );
        let r = tree("bodyless", &pre, &[("m-cargo", "", Some("fn main() {}"))]);
        assert_eq!(facts(&r, "m", None, None, &[])["flip"]["state"], "bodyless");
        // (3) CMake flipped, build.rs links no body: resumable.
        let r = tree(
            "interrupted",
            CELL,
            &[("m-cargo", "", Some("fn main() {}")), ("m-rust", SYS, None)],
        );
        assert_eq!(
            facts(&r, "m", None, None, &[])["flip"]["state"],
            "interrupted"
        );
    }

    #[test]
    fn a_top_level_remove_item_takes_a_nested_file_out_and_a_gated_one_does_not() {
        // crt's shape: STRING_SOURCE nests into SOURCE, one unconditional REMOVE_ITEM flips
        // files out, and a removal under if(ARCH) leaves the file live on the other arches.
        let r = tree(
            "remove-item",
            "list(APPEND STRING_SOURCE\n    s/strlen.c\n    s/strcat.c\n)\n\
             list(APPEND SOURCE\n    ${STRING_SOURCE}\n    m/memset.c # kept\n    m/memcpy.c\n)\n\
             list(REMOVE_ITEM SOURCE\n    # Wave CORE-OPS: cnt-rust provides these\n    s/strlen.c\n    m/memset.c\n)\n\
             if(ARCH STREQUAL \"i386\")\n    list(REMOVE_ITEM SOURCE m/memcpy.c)\nendif()\n\
             add_library(m ${SOURCE})\n",
            &[],
        );
        let live = |f: &str| tu_live(&r, &format!("dll/win32/m/{f}"));
        assert!(!live("s/strlen.c"), "removed from the nested list's value");
        assert!(!live("m/memset.c"), "removed despite its trailing comment");
        assert!(live("s/strcat.c"));
        assert!(
            live("m/memcpy.c"),
            "an if(ARCH) removal leaves it live elsewhere"
        );
    }

    #[test]
    fn a_gated_removal_takes_out_an_item_appended_under_the_same_condition() {
        // crt's ehandler.c: appended under elseif(amd64), spliced into an ungated list,
        // removed again under if(amd64). Dead everywhere. An item appended under another
        // arch, or ungated, stays live; so does one only an else() appended.
        let r = tree(
            "gated-remove",
            "if(ARCH STREQUAL \"i386\")\n    list(APPEND EXC x86/a.c)\n\
             elseif(ARCH STREQUAL \"amd64\")\n    list(APPEND EXC amd64/eh.c amd64/keep.c)\n\
             else()\n    list(APPEND EXC other/e.c)\nendif()\n\
             list(APPEND SOURCE\n    ${EXC}\n    eh_common.c\n)\n\
             if(ARCH STREQUAL \"amd64\")\n    list(REMOVE_ITEM SOURCE amd64/eh.c eh_common.c x86/a.c)\nendif()\n\
             if(ARCH STREQUAL \"arm64\")\n    list(REMOVE_ITEM SOURCE other/e.c)\nendif()\n\
             add_library(m ${SOURCE})\n",
            &[],
        );
        let live = |f: &str| tu_live(&r, &format!("dll/win32/m/{f}"));
        assert!(
            !live("amd64/eh.c"),
            "appended and removed under the same condition"
        );
        assert!(live("amd64/keep.c"), "not named by the removal");
        assert!(live("eh_common.c"), "ungated: live on the other arches");
        assert!(live("x86/a.c"), "appended under i386, removed under amd64");
        assert!(
            live("other/e.c"),
            "an else() append is not implied by an arm64 removal"
        );
    }

    #[test]
    fn a_source_named_through_dotdot_resolves_to_the_file_it_reaches() {
        // d3dx9.cmake: `set(_srcdir ${CMAKE_CURRENT_SOURCE_DIR}/../d3dx9_36)` then
        // `${_srcdir}/animation.c`, which in d3dx9_36 itself is its own animation.c.
        let r = tree(
            "dotdot",
            "set(_s ${CMAKE_CURRENT_SOURCE_DIR}/../m)\n\
             add_library(m_shims OBJECT ${_s}/a.c ${CMAKE_CURRENT_SOURCE_DIR}/../other/b.c ./c.c)\n",
            &[],
        );
        let live = |f: &str| tu_live(&r, &format!("dll/win32/m/{f}"));
        assert!(live("a.c"), "../m/a.c from dll/win32/m is a.c");
        assert!(live("c.c"), "./c.c is c.c");
        assert!(!live("b.c"), "../other/b.c is another directory's b.c");
    }

    #[test]
    fn plain_c_and_partial_and_both_comment_spellings() {
        let r = tree("c", "add_library(m MODULE a.c b.c)\n", &[]);
        assert_eq!(facts(&r, "m", None, None, &[])["flip"]["state"], "c");
        let r = tree(
            "partial",
            "add_library(m MODULE\n    # a.c  # replaced by Rust (x/a.rs)\n    # d.c — replaced by Rust (x/d.rs)\n    b.c)\n",
            &[],
        );
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["flip"]["state"], "partial");
        assert_eq!(f["flip"]["translated_sources"].as_array().unwrap().len(), 2);
        assert_eq!(f["flip"]["live_sources"], json!(["b.c"]));
    }

    #[test]
    fn free_standing_flip_comments_belong_to_a_lone_target() {
        let r = tree(
            "iface",
            "# a.c  # replaced by Rust (x/a.rs)\n# b.c  # replaced by Rust (x/b.rs, generated: port data)\nadd_library(m INTERFACE)\n",
            &[],
        );
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["flip"]["state"], "flipped");
        assert_eq!(f["flip"]["translated_sources"].as_array().unwrap().len(), 2);
        // With a second target in the file only a comment naming this target's crate counts.
        let r = tree("two-targets", "# a.c  # replaced by Rust (x/a.rs)\n# b.c  # replaced by Rust (sdk/lib/rust/m-rust/src/b.rs)\nadd_library(m INTERFACE)\nadd_library(n STATIC c.c)\n", &[]);
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(
            f["flip"]["translated_sources"],
            json!([{"c": "b.c", "rust": "sdk/lib/rust/m-rust/src/b.rs"}])
        );
        assert_eq!(facts(&r, "n", None, None, &[])["flip"]["state"], "c");
    }

    #[test]
    fn sys_comes_from_the_output_crates_own_cargo_toml_or_is_refused() {
        // A crate NAMED like the module's -sys (hid-sys) is not evidence the module uses it;
        // nor is an unrelated crate sharing its stem (dbgprint-rust vs dbgprint_app-rust).
        let r = tree(
            "sys",
            "add_library(m MODULE a.c)\n",
            &[
                ("m-sys", "", None),
                ("m-rust", "[dependencies]\nk-sys = \"1\"\n", None),
                ("m_app-rust", SYS, None),
            ],
        );
        assert_eq!(
            facts(&r, "m", None, Some("m_app-rust"), &[])["crates"]["sys"],
            "ntdll-sys"
        );
        assert_eq!(
            facts(&r, "m", None, Some("m-rust"), &[])["crates"]["sys"],
            "k-sys"
        );
        assert!(facts(&r, "m", None, None, &[])["crates"]["sys"]["unknown"].is_string());
        let r = tree(
            "two",
            "add_library(m MODULE a.c)\n",
            &[("m-rust", "a-sys = 1\nb-sys = 2\n", None)],
        );
        assert!(
            facts(&r, "m", None, Some("m-rust"), &[])["crates"]["sys"]["unknown"]
                .as_str()
                .unwrap()
                .contains("several")
        );
    }

    #[test]
    fn a_source_variable_is_expanded_with_its_flip_comments() {
        let r = tree(
            "var",
            "list(APPEND SOURCE\n    # a.c  # replaced by Rust (x/a.rs)\n    b.c)\nlist(APPEND SOURCE c.c)\nadd_library(m STATIC ${SOURCE})\n",
            &[],
        );
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["flip"]["state"], "partial");
        assert_eq!(f["flip"]["live_sources"], json!(["b.c", "c.c"]));
        let r = tree("var2", "set(SOURCE\n    # a.c  # replaced by Rust (x/a.rs)\n)\nadd_library(m STATIC ${SOURCE})\n", &[]);
        assert_eq!(facts(&r, "m", None, None, &[])["flip"]["state"], "flipped");
    }

    #[test]
    fn a_vendored_tu_with_a_translated_basename_is_not_a_translated_tu() {
        let r = tree("vendored", "add_library(m STATIC\n    ${REACTOS_SOURCE_DIR}/vendor/x/common.c\n    # common.c  # replaced by Rust (sdk/lib/rust/m-rust/src/common.rs)\n)\n", &[]);
        let f = facts(&r, "m", None, None, &["dll/win32/m/common.c".into()]);
        assert_eq!(f["flip"]["live_translated_tus"], json!([]));
        let f = facts(&r, "m", None, None, &["vendor/x/common.c".into()]);
        assert_eq!(
            f["flip"]["live_translated_tus"].as_array().unwrap().len(),
            1
        );
    }

    #[test]
    fn a_body_linked_by_rust_lib_counts_like_rust_staticlib() {
        let r = tree(
            "rustlib",
            CELL,
            &[
                (
                    "m-cargo",
                    "",
                    Some("fn main() { b.rust_lib(\"m-rust\", &[\"dllmain\"], true); }"),
                ),
                ("m-rust", SYS, None),
            ],
        );
        assert_eq!(
            facts(&r, "m", None, None, &[])["flip"]["build_rs_bodies"],
            json!(["m-rust"])
        );
    }

    #[test]
    fn a_helper_library_is_answered_as_its_cell() {
        let r = tree(
            "helper",
            CELL,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        let f = facts(&r, "m_shims", None, None, &[]);
        assert_eq!(
            (f["target"].as_str(), f["queried"].as_str()),
            (Some("m"), Some("m_shims"))
        );
        assert_eq!(f["flip"]["state"], "cell");
    }

    #[test]
    fn an_unknown_or_ambiguous_target_is_refused() {
        let r = tree("none", "add_library(other MODULE a.c)\n", &[]);
        assert!(facts(&r, "m", None, None, &[])["unknown"]
            .as_str()
            .unwrap()
            .contains("no CMakeLists"));
    }

    #[test]
    fn unicode_ignores_a_cells_build_rs_and_refuses_when_its_sources_disagree() {
        // A UNICODE cell whose build.rs carries no UNICODE define (certutil and five more):
        // the oracle settles it, and build.rs's silence is not an ANSI vote.
        let r = tree(
            "uni-cell",
            CELL,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        fs::write(
            r.join("dll/win32/m/c_oracle.cmake"),
            "add_library(m_c EXCLUDE_FROM_ALL a.c)\nset_module_type(m_c win32dll UNICODE)\n",
        )
        .unwrap();
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["unicode"]["value"], true);
        assert_eq!(f["unicode"]["from"], json!(["c_oracle.cmake"]));
        assert!(f["unicode"]["db_unavailable"].is_string());

        // The oracle says UNICODE, the module's own CMake says ANSI: unknown, both votes named.
        let ansi = CELL.replace(
            "add_cargo_module",
            "set_module_type(m win32dll)\nadd_cargo_module",
        );
        fs::write(r.join("dll/win32/m/CMakeLists.txt"), ansi).unwrap();
        let f = facts(&r, "m", None, None, &[]);
        let why = f["unicode"]["value"]["unknown"].as_str().unwrap();
        assert!(
            why.contains("c_oracle.cmake=true") && why.contains("set_module_type=false"),
            "{why}"
        );

        // A SIBLING's set_module_type earlier in the file is not this target's.
        let sib = "add_executable(other o.c)\nset_module_type(other win32cui UNICODE)\nadd_library(m a.c)\nset_module_type(m win32dll)\n";
        fs::write(r.join("dll/win32/m/CMakeLists.txt"), sib).unwrap();
        fs::remove_file(r.join("dll/win32/m/c_oracle.cmake")).unwrap();
        let f = facts(&r, "m", None, None, &[]);
        assert_eq!(f["unicode"]["value"], false);
    }

    #[test]
    fn a_tu_answers_as_the_one_target_that_names_it_or_refuses() {
        let r = tree(
            "owner",
            CELL,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        // live in the shims list, and translated: both answer as the cell, not `m_shims`.
        assert_eq!(owner_of(&r, "dll/win32/m/b.c").unwrap().0, "m");
        assert_eq!(
            owner_of(&r, "dll/win32/m/a.c").unwrap(),
            ("m".into(), "dll/win32/m".into())
        );
        // a nested file still finds the directory's CMakeLists.
        fs::create_dir_all(r.join("dll/win32/m/sub")).unwrap();
        fs::write(
            r.join("dll/win32/m/CMakeLists.txt"),
            "add_library(m sub/x.c y.c)\nadd_library(n sub/x.c)\n",
        )
        .unwrap();
        let err = owner_of(&r, "dll/win32/m/sub/x.c").unwrap_err();
        assert!(err.contains("m, n"), "{err}");
        assert_eq!(owner_of(&r, "dll/win32/m/y.c").unwrap().0, "m");
        assert!(owner_of(&r, "dll/win32/m/z.c").is_err());
    }

    #[test]
    fn a_replaced_comment_whose_paren_wraps_does_not_swallow_the_next_one() {
        // shell32: `(…/CFileSysBindData.rs` closes on a later line, and the old `[^)]*`
        // ran across the newline and ate `# CDefView.cpp — replaced by Rust (...)`.
        let cml = "# a.cpp — replaced by Rust (m-rust/src/a.rs\n#   continued)\n# b.cpp — replaced by Rust (m-rust/src/b.rs); cohab\n# c.cpp — replaced by Rust; cohab via libm_rust.a\nadd_cargo_module(m m-cargo m.dll\n    BODY_CRATE m-rust)\n";
        let r = tree(
            "wrap",
            cml,
            &[("m-cargo", "", Some(LINKS_BODY)), ("m-rust", SYS, None)],
        );
        for f in ["a.cpp", "b.cpp", "c.cpp"] {
            assert_eq!(
                owner_of(&r, &format!("dll/win32/m/{f}")).unwrap().0,
                "m",
                "{f}"
            );
        }
    }

    #[test]
    fn a_tu_named_only_in_prose_is_owned_by_the_target_that_last_compiled_it() {
        // legide: the cohab flip commented `legide.c` into prose, then the cargo conversion
        // came commits later. Only history says who compiled it.
        let r = tree("hist", "add_library(m MODULE a.c)\n", &[]);
        let git = |a: &[&str]| {
            let ok = std::process::Command::new("git")
                .current_dir(&r)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(a)
                .output()
                .unwrap()
                .status
                .success();
            assert!(ok, "git {a:?}");
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&["commit", "-qm", "c"]);
        let cml = r.join("dll/win32/m/CMakeLists.txt");
        fs::write(
            &cml,
            "# a.c is Rust now, see m-rust\n# list(APPEND SOURCE a.c)\n",
        )
        .unwrap();
        git(&["commit", "-qam", "cohab"]);
        fs::write(
            &cml,
            "# list(APPEND SOURCE a.c)\nadd_cargo_module(m m-cargo m.dll)\n",
        )
        .unwrap();
        git(&["commit", "-qam", "cell"]);
        assert_eq!(
            owner_of(&r, "dll/win32/m/a.c").unwrap(),
            ("m".into(), "dll/win32/m".into())
        );
        // A file no revision ever compiled stays unowned.
        assert!(owner_of(&r, "dll/win32/m/b.c").is_err());
    }

    #[test]
    fn a_git_failure_is_named_in_the_refusal_not_reported_as_no_owner() {
        // The fixture is not a repository, so the history fallback cannot run: the refusal
        // must say so, with git's own words, instead of a bare "no CMakeLists names".
        let r = tree(
            "nogit",
            "# list(APPEND SOURCE a.c)\nadd_cargo_module(m m-cargo m.dll)\n",
            &[],
        );
        let err = owner_of(&r, "dll/win32/m/a.c").unwrap_err();
        assert!(err.contains("git-history fallback could not run"), "{err}");
        assert!(err.contains("not a git repository"), "{err}");
        let f = facts(&r, "m", None, None, &[]);
        assert!(f["unicode"]["history_unavailable"]
            .as_str()
            .is_some_and(|w| w.contains("not a git repository")));
    }
}
