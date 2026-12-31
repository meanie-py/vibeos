//! Who has the code of one of our C files now: the question `upstream pending` asks for every
//! file an upstream change touches. Four answers: Rust (and which), a target that still compiles
//! the C, a reason why we don't take the file, or nobody we could find. The last one is said,
//! never guessed: a file called "still compiled" that is not makes a change look like a merge.
//!
//! Sources, in order: tools/upstream-c-map.toml (kept by hand), tools/cohab-registry.json,
//! `<stem>.rs` in a crate the registry or the C's directory names, and last the files of such a
//! crate that define the C's functions.
use crate::upstream::Owner;
use regex::Regex;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Rust(Owner),
    /// A CMake line that isn't a comment names it, outside the test-only oracle targets.
    Compiled,
    LeftOut(String),
    /// Not compiled, and no Rust found. With the crate the registry names, if it names one.
    Unknown(Option<String>),
}

/// The functions with a body in one `.rs`, and the types it has an `impl` for.
#[derive(Debug, Default)]
struct Defs {
    fns: BTreeSet<String>,
    impls: BTreeSet<String>,
}

type CrateDefs = Rc<Vec<(String, Defs)>>;

struct Entry {
    crate_name: Option<String>,
    files: Vec<String>,
    /// Crates that the comment in the CMake file names.
    named: Vec<String>,
}

pub struct Locator {
    root: PathBuf,
    registry: BTreeMap<String, Entry>,
    located: BTreeMap<String, String>,
    left_out: BTreeMap<String, String>,
    compiled: BTreeSet<String>,
    /// (CMake file's directory, path) where we can't tell what the path starts from.
    compiled_somewhere: BTreeSet<(String, String)>,
    /// What CMake comments say, by the name of the C file.
    notes: BTreeMap<String, Vec<Note>>,
    /// Directory -> the one crate its CMake file links as a body.
    bodies: BTreeMap<String, String>,
    crates: RefCell<HashMap<String, CrateDefs>>,
}

/// A CMake comment that names a C file, and the crates it says have the code.
struct Note {
    dir: String,
    crates: Vec<String>,
    /// The crates stand in the comment's heading, not beside the file.
    heading: bool,
}

const C_MAP: &str = "tools/upstream-c-map.toml";
const RUST: &str = "sdk/lib/rust";

pub fn is_c_source(path: &str) -> bool {
    [".c", ".cpp", ".cc", ".cxx", ".s", ".S"].iter().any(|e| path.ends_with(e))
}

impl Locator {
    pub fn new(root: &Path) -> Result<Locator, String> {
        let read = |p: &str| std::fs::read_to_string(root.join(p)).map_err(|e| format!("{p}: {e}"));
        let (located, left_out) = parse_c_map(&read(C_MAP)?).map_err(|e| format!("{C_MAP}: {e}"))?;
        if let Some((c, rs)) = located.iter().find(|(_, rs)| !root.join(rs).is_file()) {
            return Err(format!("{C_MAP}: {c} names {rs}, which isn't there"));
        }
        let registry = registry(&read("tools/cohab-registry.json")?)?;
        let (mut compiled, mut compiled_somewhere) = (BTreeSet::new(), BTreeSet::new());
        let (mut notes, mut bodies) = (BTreeMap::<String, Vec<Note>>::new(), BTreeMap::new());
        let mut lists: Vec<(String, bool, String)> = Vec::new();
        for cm in crate::cohab_census::cmake_files(root) {
            let name = cm.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            // `<t>_c` test targets: they build the old C to compare the Rust with
            if name == "c_oracle.cmake" {
                continue;
            }
            let bytes = std::fs::read(&cm).map_err(|e| format!("{}: {e}", cm.display()))?;
            let dir = cm.parent().and_then(|d| d.strip_prefix(root).ok()).unwrap_or(Path::new(""));
            let text = String::from_utf8_lossy(&bytes).into_owned();
            lists.push((dir.to_string_lossy().into_owned(), name == "CMakeLists.txt", text));
        }
        let built = built_dirs(&lists);
        for (dir_name, is_list, text) in &lists {
            let dir = Path::new(dir_name);
            for (name, crates, heading) in comment_crates(text) {
                notes.entry(name).or_default().push(Note { dir: dir_name.clone(), crates, heading });
            }
            let linked: BTreeSet<&str> =
                BODY_CRATE.captures_iter(text).filter_map(|m| m.get(1)).map(|m| m.as_str()).collect();
            if let (1, Some(b)) = (linked.len(), linked.first()) {
                bodies.insert(dir_name.clone(), b.to_string());
            }
            // a directory nobody adds: drivers/bus/acpi_new, dll/win32/kernelbase/wine
            if *is_list && !built.contains(dir_name) {
                continue;
            }
            for (path, whole) in cmake_sources(dir, text) {
                // an included float/float.cmake writes its paths from the directory above
                let above = || {
                    let rest = Path::new(&path).strip_prefix(dir).ok()?;
                    dir.ancestors().skip(1).map(|d| d.join(rest)).find(|p| root.join(p).is_file())
                };
                if whole && root.join(&path).is_file() {
                    compiled.insert(path);
                } else if let Some(p) = (whole && !is_list).then(above).flatten() {
                    compiled.insert(p.to_string_lossy().into_owned());
                } else {
                    compiled_somewhere.insert((dir_name.clone(), path));
                }
            }
        }
        Ok(Locator {
            root: root.to_path_buf(),
            registry,
            located,
            left_out,
            compiled,
            compiled_somewhere,
            notes,
            bodies,
            crates: RefCell::default(),
        })
    }

    pub fn place(&self, c: &str) -> Result<Place, String> {
        if let Some((_, why)) =
            self.left_out.iter().find(|(p, _)| c == *p || (p.ends_with('/') && c.starts_with(p.as_str())))
        {
            return Ok(Place::LeftOut(why.clone()));
        }
        if let Some(rs) = self.located.get(c) {
            return Ok(Place::Rust(owner(vec![rs.clone()])));
        }
        let entry = self.registry.get(c);
        if let Some(e) = entry {
            let files: Vec<String> =
                e.files.iter().filter(|f| self.root.join(f).is_file()).cloned().collect();
            if !files.is_empty() {
                return Ok(Place::Rust(owner(files)));
            }
        }
        let compiled = self.compiled.contains(c)
            || (self.root.join(c).is_file()
                && self.compiled_somewhere.iter().any(|(dir, path)| could_be(c, dir, path)));
        if compiled && entry.is_none() {
            return Ok(Place::Compiled);
        }
        let crates = self.candidates(c, entry);
        let mut wanted: Option<BTreeSet<String>> = None;
        let mut symbols = || -> Result<BTreeSet<String>, String> {
            if wanted.is_none() {
                wanted = Some(match std::fs::read(self.root.join(c)) {
                    Ok(b) => c_functions(&String::from_utf8_lossy(&b)),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
                    Err(e) => return Err(format!("{c}: {e}")),
                });
            }
            Ok(wanted.clone().unwrap_or_default())
        };
        // By name, and with the C's functions in it: win32k has an input.rs too. A translation
        // may have renamed all of them, so without any the first file of that name will do.
        let mut by_name = None;
        for name in &crates {
            let defs = self.crate_defs(name)?;
            let same = same_name(c, defs.iter().map(|(p, _)| p.as_str()));
            if same.is_empty() {
                continue;
            }
            let few: Vec<&(String, Defs)> = defs.iter().filter(|(p, _)| same.contains(p)).collect();
            let hit = defining(&symbols()?, &few);
            if !hit.is_empty() {
                return Ok(Place::Rust(owner(hit)));
            }
            by_name.get_or_insert(same);
        }
        if let Some(files) = by_name {
            return Ok(Place::Rust(owner(files)));
        }
        for name in &crates {
            let defs = self.crate_defs(name)?;
            let hit = defining(&symbols()?, &defs.iter().collect::<Vec<_>>());
            if !hit.is_empty() {
                return Ok(Place::Rust(owner(hit)));
            }
        }
        Ok(if compiled {
            Place::Compiled
        } else {
            Place::Unknown(entry.and_then(|e| e.crate_name.clone()))
        })
    }

    /// The crates that may have `c`, the surest first: the registry's, those a CMake comment
    /// gives beside the file or else in its heading, the one named after the C's directory
    /// (ps/ moved from ntoskrnl-rust to ps-rust, and the comment still says the old one), and
    /// the only one the CMake file links. Never the whole tree: four crates have a job.rs.
    fn candidates(&self, c: &str, entry: Option<&Entry>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if let Some(e) = entry {
            out.extend(e.crate_name.iter().chain(&e.named).cloned());
        }
        let notes = || {
            self.notes.get(file_name(c)).into_iter().flatten().filter(|n| {
                n.dir.is_empty() || c.strip_prefix(n.dir.as_str()).is_some_and(|r| r.starts_with('/'))
            })
        };
        out.extend(notes().filter(|n| !n.heading).flat_map(|n| n.crates.clone()));
        if out.is_empty() {
            out.extend(notes().flat_map(|n| n.crates.clone()));
        }
        let dir = c.rsplit_once('/').map_or("", |(d, _)| d);
        let parent = file_name(dir).to_lowercase();
        out.push(format!("{parent}-rust"));
        out.push(format!("{}-rust", parent.replace('_', "-")));
        // the nearest CMake file that links a crate
        let mut up = Some(dir);
        while let Some(d) = up {
            if let Some(b) = self.bodies.get(d) {
                out.push(b.clone());
                break;
            }
            up = d.rsplit_once('/').map(|(p, _)| p);
        }
        let mut seen = BTreeSet::new();
        out.retain(|k| seen.insert(k.clone()) && self.root.join(RUST).join(k).is_dir());
        out
    }

    fn crate_defs(&self, name: &str) -> Result<CrateDefs, String> {
        if let Some(d) = self.crates.borrow().get(name) {
            return Ok(d.clone());
        }
        let mut out = Vec::new();
        for p in crate::source_walk::files(&self.root.join(RUST).join(name))? {
            if p.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let rel = p.strip_prefix(&self.root).unwrap_or(&p).to_string_lossy().into_owned();
                out.push((rel, rust_functions(&String::from_utf8_lossy(&text))));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        let out = Rc::new(out);
        self.crates.borrow_mut().insert(name.to_string(), out.clone());
        Ok(out)
    }
}

/// The crate is the one the first file is in.
fn owner(rust_files: Vec<String>) -> Owner {
    let crate_name = rust_files
        .first()
        .and_then(|f| f.strip_prefix(RUST)?.strip_prefix('/')?.split('/').next())
        .unwrap_or("")
        .to_string();
    Owner { crate_name, rust_files }
}

fn file_name(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

type CMap = (BTreeMap<String, String>, BTreeMap<String, String>);

fn parse_c_map(text: &str) -> Result<CMap, String> {
    let v: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let table = |name: &str| -> Result<BTreeMap<String, String>, String> {
        v.get(name)
            .and_then(|t| t.as_table())
            .ok_or(format!("no [{name}]"))?
            .iter()
            .map(|(k, s)| Ok((k.clone(), s.as_str().ok_or(format!("{k}: not a string"))?.to_string())))
            .collect()
    };
    let located = table("located")?.into_iter().map(|(c, rs)| (c, format!("{RUST}/{rs}"))).collect();
    Ok((located, table("left_out")?))
}

static CRATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"sdk/lib/rust/([\w.-]+)|\b([\w-]+-rust)\b").unwrap());

fn registry(json: &str) -> Result<BTreeMap<String, Entry>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("cohab registry: {e}"))?;
    let mut out = BTreeMap::new();
    for (path, e) in v.as_object().ok_or("cohab registry: not a JSON object")? {
        let strings = |k: &str| -> Vec<String> {
            e.get(k)
                .and_then(|f| f.as_array())
                .map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect())
                .unwrap_or_default()
        };
        let mut named = Vec::new();
        for d in e.get("evidence").and_then(|x| x.as_array()).into_iter().flatten() {
            let text = d.get("detail").and_then(|t| t.as_str()).unwrap_or("");
            named.extend(crates_in(text));
        }
        let crate_name =
            e.get("rust_crate").and_then(|c| c.as_str()).filter(|c| !c.is_empty()).map(String::from);
        out.insert(path.clone(), Entry { crate_name, files: strings("rust_files"), named });
    }
    Ok(out)
}

static SUBDIR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\badd_subdirectory\s*\(\s*([^\s)]+)").unwrap());

/// The directories whose CMakeLists.txt the build reaches from the root. (directory, whether
/// it is a CMakeLists.txt, text) for each CMake file. A name with a variable in it may be any
/// directory below, so all of those count as reached.
fn built_dirs(lists: &[(String, bool, String)]) -> BTreeSet<String> {
    let mut texts: HashMap<&str, Vec<&str>> = HashMap::new();
    for (dir, _, text) in lists {
        texts.entry(dir).or_default().push(text);
    }
    let mut out = BTreeSet::new();
    let mut todo = vec![String::new()];
    while let Some(dir) = todo.pop() {
        if !out.insert(dir.clone()) {
            continue;
        }
        for text in texts.get(dir.as_str()).into_iter().flatten() {
            for line in text.lines() {
                let line = line.split('#').next().unwrap_or("");
                for m in SUBDIR.captures_iter(line) {
                    let name = m[1].trim_matches('"');
                    let (base, name) = match name.strip_prefix("${REACTOS_SOURCE_DIR}/") {
                        Some(n) => ("", n),
                        None => (dir.as_str(), name.trim_start_matches("${CMAKE_CURRENT_SOURCE_DIR}/")),
                    };
                    match name.split_once("${") {
                        None => todo.push(normal(&Path::new(base).join(name))),
                        Some((fixed, _)) => {
                            let below = normal(&Path::new(base).join(fixed));
                            todo.extend(
                                texts.keys().filter(|d| Path::new(d).starts_with(&below)).map(|d| d.to_string()),
                            );
                        }
                    }
                }
            }
        }
    }
    out
}

static CMAKE_SOURCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"((?:\$\{\w+\}/)?)([\w./+-]+\.(?:c|cpp|cc|cxx|s|S))\b").unwrap());

static CMAKE_SET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?im)^\s*set\s*\(\s*(\w+)\s+"?([^\s")]+)"?\s*\)"#).unwrap());

/// The C sources a CMake file names outside comments: (path from the repo's root, whether we
/// know the directory it starts from). Files under the build directory are generated: left out.
fn cmake_sources(dir: &Path, text: &str) -> Vec<(String, bool)> {
    let vars: HashMap<&str, &str> = CMAKE_SET
        .captures_iter(text)
        .filter_map(|m| Some((m.get(1)?.as_str(), m.get(2)?.as_str())))
        .collect();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("");
        for m in CMAKE_SOURCE.captures_iter(line) {
            let mut path = format!("{}{}", &m[1], &m[2]);
            // a variable may be set from another one; two steps are all we have
            for _ in 0..2 {
                let Some((name, rest)) = variable(&path) else { break };
                let Some(value) = vars.get(name) else { break };
                path = format!("{value}/{rest}");
            }
            let (base, rest) = match variable(&path) {
                None => (Some(dir), path.as_str()),
                Some(("CMAKE_CURRENT_SOURCE_DIR" | "CMAKE_CURRENT_LIST_DIR", rest)) => (Some(dir), rest),
                Some(("REACTOS_SOURCE_DIR" | "CMAKE_SOURCE_DIR", rest)) => (Some(Path::new("")), rest),
                Some((name, _)) if name.ends_with("BINARY_DIR") => continue,
                Some((_, rest)) => (None, rest),
            };
            out.push(match base {
                Some(b) if !rest.contains("${") => (normal(&b.join(rest)), true),
                _ => (rest.rsplit("}/").next().unwrap_or(rest).to_string(), false),
            });
        }
    }
    out
}

/// `${NAME}/rest`
fn variable(path: &str) -> Option<(&str, &str)> {
    path.strip_prefix("${")?.split_once("}/")
}

/// Whether `c` can be the source `path` that a CMake file in `dir` names: it ends that way and
/// lies in the same part of the tree. A file.c elsewhere is not it.
fn could_be(c: &str, dir: &str, path: &str) -> bool {
    let part = |p: &str| p.split('/').take(2).map(String::from).collect::<Vec<_>>();
    c.strip_suffix(path).is_some_and(|r| r.is_empty() || r.ends_with('/')) && part(c) == part(dir)
}

static BODY_CRATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*BODY_CRATE\s+([\w-]+)").unwrap());
static FILE_IN_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([\w.+-]+\.(?:c|cpp|cc|cxx|s|S))\b").unwrap());

fn crates_in(line: &str) -> Vec<String> {
    CRATE.captures_iter(line).filter_map(|m| m.get(1).or(m.get(2)).map(|n| n.as_str().to_string())).collect()
}

/// (C file, crates, whether they come from the heading) for each file a comment names. The
/// heading is the nearest line above in the same comment block that names a crate:
/// `# ke/i386/: replaced by Rust (ntoskrnl-rust/src/ke/i386/)`, then a file a line.
fn comment_crates(text: &str) -> Vec<(String, Vec<String>, bool)> {
    let mut out = Vec::new();
    let mut heading: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('#') {
            heading.clear();
            // `a.c  # replaced by Rust (...)` is a file that is still compiled
            continue;
        }
        let own = crates_in(line);
        for m in FILE_IN_COMMENT.captures_iter(line) {
            let (crates, from_heading) = if own.is_empty() { (&heading, true) } else { (&own, false) };
            if !crates.is_empty() {
                out.push((m[1].to_string(), crates.clone(), from_heading));
            }
        }
        if !own.is_empty() {
            heading = own;
        }
    }
    out
}

fn normal(p: &Path) -> String {
    let mut out: Vec<String> = Vec::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::Normal(s) => out.push(s.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    out.join("/")
}

/// The files named after `c`, `foo.rs` or `foo_c.rs` for `foo.c`. With several, those in a
/// directory of the same name as the C's: ex/init.c is ex/init.rs, not ke/init.rs.
fn same_name<'a>(c: &str, files: impl Iterator<Item = &'a str>) -> Vec<String> {
    let name = file_name(c).to_lowercase();
    let (stem, ext) = name.rsplit_once('.').unwrap_or((&name, ""));
    let names = [format!("{stem}.rs"), format!("{stem}_{ext}.rs"), format!("{stem}_{ext}_h.rs")];
    let hits: Vec<&str> = files.filter(|f| names.contains(&file_name(f).to_lowercase())).collect();
    let dir = |p: &str| p.rsplit('/').nth(1).map(str::to_lowercase);
    let near: Vec<&str> = hits.iter().copied().filter(|f| dir(f) == dir(c)).collect();
    let kept = if near.is_empty() { hits } else { near };
    kept.into_iter().map(String::from).collect()
}

/// The files with a real share of `wanted`: at least a quarter of what the best file has, and
/// two functions unless the C has fewer than four, so that one helper of the same name
/// elsewhere in the crate doesn't count.
fn defining(wanted: &BTreeSet<String>, files: &[&(String, Defs)]) -> Vec<String> {
    let hits: Vec<(usize, &str)> = files
        .iter()
        .map(|(p, d)| (wanted.iter().filter(|s| defines(s, d)).count(), p.as_str()))
        .collect();
    let best = hits.iter().map(|h| h.0).max().unwrap_or(0);
    let least = if wanted.len() < 4 { 1 } else { 2 };
    hits.into_iter().filter(|(n, _)| *n >= least && *n * 4 >= best).map(|(_, p)| p.to_string()).collect()
}

/// A C++ method `Cls::M` is `Cls_M`, `Cls_M_body`, `Cls_<Iface>_M` or `impl Cls { fn M }`.
fn defines(symbol: &str, d: &Defs) -> bool {
    let Some((class, method)) = symbol.split_once("::") else { return d.fns.contains(symbol) };
    (d.impls.contains(class) && d.fns.contains(method.trim_start_matches('~')))
        || d.fns.iter().any(|f| {
            f.strip_prefix(class).is_some_and(|r| {
                r.starts_with('_') && (r.ends_with(&format!("_{method}")) || r.ends_with(&format!("_{method}_body")))
            })
        })
}

static C_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/|//[^\n]*").unwrap());
// A definition starts in column 0; its return type may be on the line above.
static C_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^(?:[^\s#;(){}=][^\n;(){}=]*?[\s*&])?((?:\w+::)?~?\w+)\s*\(").unwrap()
});
static RS_FN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bfn\s+(\w+)").unwrap());
static RS_IMPL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?(\w+)").unwrap());

/// The end of the parentheses that open just before `from`.
fn closing(text: &str, from: usize) -> Option<usize> {
    let mut depth = 1usize;
    for (i, b) in text.bytes().enumerate().skip(from) {
        match b {
            b'(' => depth += 1,
            b')' if depth == 1 => return Some(i + 1),
            b')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The functions a C or C++ file defines.
fn c_functions(text: &str) -> BTreeSet<String> {
    let text = C_COMMENT.replace_all(text, " ");
    let words = ["if", "for", "while", "switch", "return", "sizeof", "do", "else", "case", "defined"];
    let mut out = BTreeSet::new();
    for m in C_HEAD.captures_iter(&text) {
        let name = &m[1];
        if words.contains(&name) || name.starts_with("_SEH2_") || name.starts_with("__") {
            continue;
        }
        let end = m.get(0).map_or(0, |g| g.end());
        let Some(after) = closing(&text, end) else { continue };
        let rest = &text[after..];
        if let Some(stop) = rest.find([';', '{', '}', '=']) {
            if rest[stop..].starts_with('{') {
                out.insert(name.to_string());
            }
        }
    }
    out
}

/// The functions with a body in a Rust file (an `extern` block only declares), and its `impl`s.
fn rust_functions(text: &str) -> Defs {
    let mut fns = BTreeSet::new();
    for m in RS_FN.captures_iter(text) {
        let start = m.get(0).map_or(0, |g| g.end());
        let mut depth = 0i32;
        for b in text.bytes().skip(start) {
            match b {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth -= 1,
                b';' if depth == 0 => break,
                b'{' if depth == 0 => {
                    fns.insert(m[1].to_string());
                    break;
                }
                _ => {}
            }
        }
    }
    Defs { fns, impls: RS_IMPL.captures_iter(text).map(|m| m[1].to_string()).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn functions_of_a_c_file() {
        let c = "/* void Gone(void) {} */\nstatic int\nTwo(int a,\n    int (*f)(int))\n{\n    if (a) { }\n    Call(a);\n}\n\
                 void Proto(int);\nHRESULT WINAPI CFoo::Bar(int x)\n{\n}\nint table[] = { F(1) };\nBOOL One(void) { return 1; }\n";
        assert_eq!(c_functions(c).into_iter().collect::<Vec<_>>(), ["CFoo::Bar", "One", "Two"]);
    }

    #[test]
    fn functions_of_a_rust_file() {
        let d = rust_functions("extern \"C\" { fn Declared(x: [u8; 4]) -> i32; }\npub fn Has(x: [u8; 4]) -> i32 { 1 }\nimpl CFoo { fn Bar(&self) {} }\n");
        assert_eq!(d.fns.iter().collect::<Vec<_>>(), ["Bar", "Has"]);
        assert!(defines("CFoo::Bar", &d) && !defines("CFoo::Baz", &d) && !defines("Declared", &d));
    }

    #[test]
    fn a_name_that_is_there_twice_goes_by_directory() {
        let files = ["x/src/ke/init.rs", "x/src/ex/init.rs", "x/src/ex/other.rs"];
        assert_eq!(same_name("ntoskrnl/ex/init.c", files.into_iter()), ["x/src/ex/init.rs"]);
        assert_eq!(same_name("ntoskrnl/ps/init.c", files.into_iter()).len(), 2);
    }

    #[test]
    fn a_stray_helper_does_not_make_an_owner() {
        let f = |p: &str, names: &[&str]| {
            (p.to_string(), Defs { fns: names.iter().map(|s| s.to_string()).collect(), impls: BTreeSet::new() })
        };
        let wanted: BTreeSet<String> = ["A", "B", "C", "D", "E"].iter().map(|s| s.to_string()).collect();
        let (own, stray) = (f("own.rs", &["A", "B", "C", "D"]), f("stray.rs", &["E"]));
        assert_eq!(defining(&wanted, &[&own, &stray]), ["own.rs"]);
        assert!(defining(&wanted, &[&stray]).is_empty());
    }

    #[test]
    fn what_cmake_compiles() {
        let t = "set(HERE ${REACTOS_SOURCE_DIR}/k)\nadd_library(x\n    a.c # b.c\n    # c.c\n    ../y/d.cpp\n    \
                 ${REACTOS_SOURCE_DIR}/k/e.S\n    ${OTHER}/f.c ${HERE}/g.c ${CMAKE_CURRENT_BINARY_DIR}/h.c)\n";
        let got = cmake_sources(Path::new("dll/x"), t);
        let want =
            [("dll/x/a.c", true), ("dll/y/d.cpp", true), ("k/e.S", true), ("f.c", false), ("k/g.c", true)];
        assert_eq!(got, want.map(|(p, w)| (p.to_string(), w)));
        assert!(could_be("dll/x/sub/f.c", "dll/x", "f.c"));
        assert!(!could_be("dll/y/f.c", "dll/x", "f.c") && !could_be("dll/x/of.c", "dll/x", "f.c"));
    }

    #[test]
    fn directories_the_build_reaches() {
        let l = |d: &str, t: &str| (d.to_string(), true, t.to_string());
        let lists = [
            l("", "add_subdirectory(dll)\n#add_subdirectory(old)\nadd_subdirectory(kbd/${layout})"),
            l("dll", "if(X)\n  add_subdirectory( \"base\" )\nendif()"),
            l("dll/base", "#add_subdirectory(wine)"),
            l("dll/base/wine", "add_library(x a.c)"),
            l("old", "add_subdirectory(more)"),
            l("old/more", ""),
            l("kbd/us", ""),
        ];
        let got: Vec<String> = built_dirs(&lists).into_iter().collect();
        assert_eq!(got, ["", "dll", "dll/base", "kbd/us"]);
    }

    #[test]
    fn crates_a_comment_names() {
        let t = "# a.c is in one-rust\n# replaced (sdk/lib/rust/rtl-strings/):\n#   b.c\n#   c.c\nadd()\n# d.c\n";
        let got = comment_crates(t);
        let row = |f: &str, k: &str, h| (f.to_string(), vec![k.to_string()], h);
        assert_eq!(got, [row("a.c", "one-rust", false), row("b.c", "rtl-strings", true), row("c.c", "rtl-strings", true)]);
    }

    #[test]
    fn every_registered_file_gets_an_answer() {
        let root = crate::checkout();
        let l = Locator::new(&root).unwrap();
        // translated, but the registry doesn't name the file
        for c in ["ntoskrnl/ex/handle.c", "sdk/lib/rtl/path.c", "dll/win32/setupapi/query.c"] {
            assert!(matches!(l.place(c).unwrap(), Place::Rust(_)), "{c}: {:?}", l.place(c));
        }
        assert_eq!(l.place("modules/rostests/apitests/comdlg32/filedlg.c").unwrap(), Place::Compiled);
        // named in float/float.cmake, from the directory above it
        assert_eq!(l.place("sdk/lib/crt/float/chgsign.c").unwrap(), Place::Compiled);
        // its CMake file names it, but nobody adds the directory
        assert_ne!(l.place("drivers/bus/acpi_new/uacpiosl.c").unwrap(), Place::Compiled);
        assert!(matches!(l.place("hal/halarm/x.c").unwrap(), Place::LeftOut(_)));
    }
}
