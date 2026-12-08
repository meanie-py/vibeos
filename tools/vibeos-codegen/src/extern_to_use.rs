//! Replace a crate's per-module `extern` redeclarations with `use` of ONE declaration
//! (port of tools/extern_to_use.py; `tools/codegen extern-to-use`).
//!
//! ```text
//! tools/codegen extern-to-use sdk/lib/rust/fastfat-rust/src FatRaiseStatus,FatIsFat32
//! tools/codegen extern-to-use <src> NAME,NAME --to externs [--dry-run]
//! ```
//!
//! Translated crates declare the same function in every module that calls it, each with its
//! own guess at the signature; `clashing_extern_declarations` counts the disagreements and
//! nothing checks them against the truth. Two cases, one move:
//!
//!   * the crate DEFINES the function (a `#[no_mangle] pub ... fn` in one module): every
//!     other module's declaration becomes `use crate::<that module>::<name>;`, so each call
//!     is checked against the real definition.
//!   * the function lives outside the crate: write one canonical declaration in a module
//!     (e.g. `externs.rs`) and pass `--to externs`.
//!
//! Then build: the type errors that appear are exactly the call sites that disagreed with
//! the truth. Run `rustconv crate-repair` for the mechanical ones and read the rest against
//! the C (fastfat, 2026-10-11: 311 redeclarations, 242 errors, a handful real). Only
//! declarations starting a line are removed; a one-line `} extern "C" { fn X(..); }`
//! fragment is reported by the build as a duplicate name and needs a hand edit.
//!
//! Text is read as Python's `read_text()` does (universal newlines), so offsets, line
//! numbers and the rewritten bytes are the Python's.
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}

/// A failure the Python raised as SystemExit(message): printed, exit 1.
#[derive(Debug)]
pub struct Exit(pub String);
type R<T> = Result<T, Exit>;

const PY_WS: &[char] = crate::warning_census::PY_WS;
fn py_split_join(s: &str) -> String {
    s.split(PY_WS)
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Python's `Path.read_text()`: universal newlines (`\r\n` and lone `\r` read as `\n`).
fn read_text(p: &Path, lossy: bool) -> std::io::Result<String> {
    let b = std::fs::read(p)?;
    let s = if lossy {
        String::from_utf8_lossy(&b).into_owned()
    } else {
        String::from_utf8(b).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?
    };
    Ok(s.replace("\r\n", "\n").replace('\r', "\n"))
}

fn def_re(name: &str) -> Regex {
    re(&format!(
        r#"(?m)^\s*(?:#\[[^\]\n]*\]\s*)*pub(?:\(crate\))?\s+(?:unsafe\s+)?(?:extern\s+"[^"]+"\s+)?fn\s+{name}\b"#
    ))
}
pub const MARK_OWN: &str = "// The crate's own functions: the definition is the declaration.";
pub const MARK_BRIDGE: &str =
    "// Renamed imports of each symbol's one declaration: a crate export or the island's.";
pub const MARK_CANON: &str =
    "// One declaration per external symbol: the variant matching the C prototype.";

/// A bodiless `fn NAME(..) [-> T];` starting a line, with nested parens, its newline, its
/// `///` docs (left behind they are a parse error before a `}`) and the attribute lines
/// above it (`attrs`: a `#[link_name]` makes it a different symbol).
pub fn decl_re(name: &str) -> Regex {
    re(&format!(
        r"(?m)^(?P<docs>(?:[ \t]*///[^\n]*\n)*)(?P<attrs>(?:[ \t]*#\[[^\n]*\][ \t]*\n)*(?:[ \t]*#\[[^\]\n]*\][ \t]*)*)[ \t]*(?P<vis>pub(?:\([^)]*\))?\s+)?fn\s+{name}\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\s*(?:->\s*[^;{{]+?)?\s*;[ \t]*\n?"
    ))
}

/// The signature starting at `at` reaches a `{` before a `;` at paren depth 0: a definition,
/// not a bindgen island's bodiless `pub fn X(..);`.
fn has_body(text: &str, at: usize) -> bool {
    let mut depth = 0i64;
    for c in text[at..].chars() {
        if "([<".contains(c) {
            depth += 1;
        } else if ")]>".contains(c) {
            depth -= 1;
        } else if depth <= 0 && (c == '{' || c == ';') {
            return c == '{';
        }
    }
    false
}

fn py_list(items: &[String]) -> String {
    format!(
        "[{}]",
        items
            .iter()
            .map(|s| format!("'{s}'"))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// name -> the module that defines it. Refuses a name defined zero or several times.
pub fn find_defs(files: &Files, names: &[String]) -> R<Vec<(String, String)>> {
    static CFG: LazyLock<Regex> = LazyLock::new(|| re(r"#\[cfg\("));
    let mut out: Vec<(String, String)> = vec![];
    for n in names {
        let rx = def_re(n);
        let mut mods = BTreeSet::new();
        let mut gated = false;
        for (m, t) in files.iter() {
            for d in rx.find_iter(t) {
                if has_body(t, d.end()) {
                    mods.insert(m.clone());
                    gated |= CFG.is_match(d.as_str());
                }
            }
        }
        let hits: Vec<String> = mods.into_iter().collect();
        if hits.len() != 1 {
            let which = if hits.is_empty() {
                "no module".to_string()
            } else {
                py_list(&hits)
            };
            return Err(Exit(format!("{n}: defined in {which}; pass --to <module>")));
        }
        // A cfg-gated definition does not exist on every target, so a `use` of it fails
        // where it is compiled out (cdrom's KeQueryTickCount, defined only off i386).
        if gated {
            return Err(Exit(format!(
                "{n}: its definition is cfg-gated; declare the other targets' path"
            )));
        }
        put(&mut out, n, &hits[0]);
    }
    Ok(out)
}

/// Python dict assignment: a repeated key keeps its first position, takes the new value.
fn put(v: &mut Vec<(String, String)>, k: &str, val: &str) {
    match v.iter_mut().find(|(x, _)| x == k) {
        Some(e) => e.1 = val.into(),
        None => v.push((k.into(), val.into())),
    }
}

/// After the first top-level `use` statement, or after the leading comments/attributes.
fn insert_uses(text: &str, uses: &[String], mark: &str) -> String {
    static USE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^use [^;]*;\n"));
    static LEAD: LazyLock<Regex> =
        LazyLock::new(|| re(r"^(?:(?://[^\n]*|#!\[[^\n]*\]|[ \t]*)\n)*"));
    let at = match USE.find(text) {
        Some(m) => m.end(),
        None => LEAD.find(text).map_or(0, |m| m.end()),
    };
    format!(
        "{}{mark}\n{}\n{}",
        &text[..at],
        uses.join("\n"),
        &text[at..]
    )
}

/// Case-insensitive: own_exports_decls.rs says "do not edit by hand", and missing it let the
/// own-definition pass rewrite a generated file that menuband path-includes.
pub static GENERATED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)do not edit by hand|automatically generated by rust-bindgen|@generated")
});
fn generated(text: &str) -> bool {
    let end = text.char_indices().nth(2048).map_or(text.len(), |(i, _)| i);
    GENERATED.is_match(&text[..end])
}

static INLINE_MOD: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*\{"));

/// The inline `mod x { .. }` blocks enclosing `at`: (name, offset past its `{`), outermost
/// first. Python's `finditer(text, 0, at)` sees the text as ending at `at`.
fn inline_mods(text: &str, at: usize) -> Vec<(String, usize)> {
    let bytes = text.as_bytes();
    let mut out = vec![];
    for m in INLINE_MOD.captures_iter(&text[..at]) {
        let whole = m.get(0).unwrap();
        let (mut depth, mut k) = (0i64, whole.end() - 1);
        while k < bytes.len() {
            if bytes[k] == b'{' {
                depth += 1;
            } else if bytes[k] == b'}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            k += 1;
        }
        if whole.end() <= at && at < k {
            out.push((m[1].to_string(), whole.end()));
        }
    }
    out
}
fn inline_mod_at(text: &str, at: usize) -> Option<usize> {
    inline_mods(text, at).last().map(|x| x.1)
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

/// module path -> text, in the Python's dict order (insertion: the walk's order).
pub type Files = Vec<(String, String)>;
fn file<'a>(files: &'a Files, key: &str) -> Option<&'a String> {
    files.iter().find(|(k, _)| k == key).map(|(_, t)| t)
}
fn set_file(files: &mut Files, key: &str, text: String) {
    match files.iter_mut().find(|(k, _)| k == key) {
        Some(e) => e.1 = text,
        None => files.push((key.into(), text)),
    }
}

/// ({module: new text} for changed modules, report lines). A generated module is never
/// edited: its declarations are the C header's.
pub fn convert(
    files: &Files,
    home: &[(String, String)],
    mark: &str,
    attrs_of: &HashMap<String, String>,
) -> (Files, Vec<String>) {
    let (mut changed, mut report) = (Files::new(), vec![]);
    let rxs: Vec<Regex> = home.iter().map(|(n, _)| decl_re(n)).collect();
    for (module, text) in files {
        if generated(text) {
            continue;
        }
        let (mut new, mut uses) = (text.clone(), vec![]);
        for ((n, wher), r) in home.iter().zip(&rxs) {
            if wher == module {
                continue;
            }
            let (mut found, mut vis, mut inner) = (false, String::new(), None::<usize>);
            let want = attrs_of.get(n).cloned().unwrap_or_default();
            let mut pos = 0;
            while let Some(m) = r.captures_at(&new, pos) {
                let whole = m.get(0).unwrap();
                let (start, end) = (whole.start(), whole.end());
                if py_split_join(m.name("attrs").map_or("", |a| a.as_str())) != want {
                    // Same Rust name, different attributes: a `link_name` (or a cfg) can bind
                    // a different symbol on some arch. Never merged; left for a human.
                    report.push(format!(
                        "KEPT {module}.rs:{}: {n}: attributes differ from the one kept",
                        line_of(&new, start)
                    ));
                    pos = end;
                    continue;
                }
                report.push(format!(
                    "{module}.rs:{}: {}",
                    line_of(&new, start),
                    py_split_join(whole.as_str())
                ));
                if inner.is_none() {
                    inner = inline_mod_at(&new, start);
                }
                // A `pub` declaration may be what other modules import the name through.
                if vis.is_empty() {
                    vis = py_strip(m.name("vis").map_or("", |v| v.as_str())).to_string();
                }
                new = format!("{}{}", &new[..start], &new[end..]);
                found = true;
                // Python re-searches from `pos`, which stays where it was
            }
            if found {
                let prefix = if vis.is_empty() {
                    String::new()
                } else {
                    format!("{vis} ")
                };
                let path = if wher.is_empty() {
                    String::new()
                } else {
                    format!("{wher}::")
                };
                let line = format!("{prefix}use crate::{path}{n};");
                match inner {
                    Some(i) => new = format!("{}\n    {line}{}", &new[..i], &new[i..]),
                    None => uses.push(line),
                }
            }
        }
        if !uses.is_empty() {
            changed.push((module.clone(), insert_uses(&new, &uses, mark)));
        } else if &new != text {
            changed.push((module.clone(), new));
        }
    }
    (changed, report)
}

fn py_strip(s: &str) -> &str {
    s.trim_matches(PY_WS)
}

/// Functions the bindgen island declares on EVERY arch (`<module>_<arch>.rs`); empty when
/// the crate has no island (a name on some arches only is no home for an every-target use).
pub fn island_fns(src: &Path, module: &str) -> BTreeSet<String> {
    static PUB_FN: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*pub fn (\w+)\s*\("));
    let found: Vec<BTreeSet<String>> = ["i386", "amd64", "arm64"]
        .iter()
        .map(|a| src.join(format!("{module}_{a}.rs")))
        .filter(|p| p.is_file())
        .map(|p| {
            let t = read_text(&p, true).unwrap_or_default();
            PUB_FN.captures_iter(&t).map(|c| c[1].to_string()).collect()
        })
        .collect();
    if found.len() != 3 {
        return BTreeSet::new();
    }
    found[0]
        .iter()
        .filter(|n| found[1].contains(*n) && found[2].contains(*n))
        .cloned()
        .collect()
}

static EXTERN_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"(?m)^(?P<attrs>(?:[ \t]*#\[[^\n]*\][ \t]*\n)*)[ \t]*(?:unsafe\s+)?extern\s+"[^"]+"\s*\{"#)
});
static LINK_NAME: LazyLock<Regex> = LazyLock::new(|| re(r#"^\s*#\[link_name\s*=\s*"(\w+)"\]\s*$"#));

/// Python `re.match(r'^\s*…\s*$', s)`: `$` also matches before a trailing newline.
fn link_name(attrs: &str) -> Option<String> {
    let a = attrs.trim_matches('\n');
    LINK_NAME
        .captures(a)
        .or_else(|| a.strip_suffix('\n').and_then(|b| LINK_NAME.captures(b)))
        .map(|c| c[1].to_string())
}

/// Every `#[link_name = "T"] fn N(..);` whose T the crate defines (exported) or its island
/// declares on every arch becomes `use crate::<home>::T as N;`. T's own module keeps its
/// declaration: binding N to T there makes the bridge call itself.
pub fn bridges(files: &Files, island: &BTreeSet<String>) -> (Files, Vec<String>) {
    let decl = decl_re(r"(?P<name>\w+)");
    let attrs_of = |c: &regex::Captures| {
        c.name("attrs")
            .map_or(String::new(), |a| a.as_str().to_string())
    };
    let mut targets = BTreeSet::new();
    for (_, t) in files {
        for d in decl.captures_iter(t) {
            let a = attrs_of(&d);
            if let Some(name) = link_name(&a) {
                if a.matches("#[").count() == 1 {
                    targets.insert(name);
                }
            }
        }
    }
    let mut home: BTreeMap<String, String> = BTreeMap::new();
    let mut report = vec![];
    for t in &targets {
        let wher = match find_defs(files, std::slice::from_ref(t)) {
            Ok(h) => h[0].1.clone(),
            Err(Exit(e)) => {
                if island.contains(t) {
                    home.insert(t.clone(), "island".into());
                } else {
                    report.push(format!("KEPT {e}"));
                }
                continue;
            }
        };
        // Only an exported definition IS the symbol: shell32's `cfs_folder::HeapAlloc` is a
        // generic Rust helper, and `link_name = "HeapAlloc"` binds kernel32's.
        let exported = Regex::new(&format!(r#"no_mangle|export_name\s*=\s*"{t}""#)).unwrap();
        let d = def_re(t).find(file(files, &wher).unwrap());
        if d.is_some_and(|d| exported.is_match(d.as_str())) {
            home.insert(t.clone(), wher);
        } else if island.contains(t) {
            home.insert(t.clone(), "island".into());
        } else {
            report.push(format!(
                "KEPT {t}: crate::{wher}::{t} is not exported under that symbol"
            ));
        }
    }
    let mut changed = Files::new();
    for (module, text) in files {
        if generated(text) {
            continue;
        }
        let (mut new, mut uses, mut pos, mut gone) =
            (text.clone(), Vec::<String>::new(), 0usize, 0usize);
        while let Some(d) = decl.captures_at(&new, pos) {
            let whole = d.get(0).unwrap();
            let (start, end) = (whole.start(), whole.end());
            let a = attrs_of(&d);
            let lt = link_name(&a);
            let Some(t) = lt.filter(|t| a.matches("#[").count() == 1 && home.contains_key(t))
            else {
                pos = end;
                continue;
            };
            let n = d["name"].to_string();
            let block = EXTERN_BLOCK.captures_iter(&new[..start]).last();
            if block.is_some_and(|b| b.name("attrs").is_some_and(|x| x.as_str().contains("cfg"))) {
                // A per-target block: an unconditional `use` would collide with the other's.
                pos = end;
                continue;
            }
            let line = line_of(&new, start) + gone;
            if home[&t] == *module {
                report.push(format!(
                    "KEPT {module}.rs:{line}: {n}: {t} is defined in this module"
                ));
                pos = end;
                continue;
            }
            let vis = py_strip(d.name("vis").map_or("", |v| v.as_str())).to_string();
            let mut u = format!(
                "{}use crate::{}{t}",
                if vis.is_empty() {
                    String::new()
                } else {
                    format!("{vis} ")
                },
                if home[&t].is_empty() {
                    String::new()
                } else {
                    format!("{}::", home[&t])
                }
            );
            if n != t {
                u += &format!(" as {n}");
            }
            let inner = inline_mod_at(&new, start);
            report.push(format!("{module}.rs:{line}: {n} -> {u}"));
            gone += whole.as_str().matches('\n').count();
            new = format!("{}{}", &new[..start], &new[end..]);
            match inner {
                Some(i) => {
                    new = format!("{}\n    {u};{}", &new[..i], &new[i..]);
                    pos = i;
                }
                None => {
                    uses.push(format!("{u};"));
                    pos = start;
                }
            }
        }
        if !uses.is_empty() {
            let set: BTreeSet<String> = uses.into_iter().collect();
            changed.push((
                module.clone(),
                insert_uses(&new, &set.into_iter().collect::<Vec<_>>(), MARK_BRIDGE),
            ));
        } else if &new != text {
            changed.push((module.clone(), new));
        }
    }
    (changed, report)
}

/// `windows/rect.rs` -> `windows::rect`; `windows/mod.rs` -> `windows`; `lib.rs` -> ``.
pub fn module_key(rel: &str) -> String {
    let mut parts: Vec<&str> = rel.strip_suffix(".rs").unwrap_or(rel).split('/').collect();
    if parts.last() == Some(&"mod")
        || (parts.len() == 1 && (parts[0] == "lib" || parts[0] == "main"))
    {
        parts.pop();
    }
    parts.join("::")
}

static MOD: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^[ \t]*((?:#\[[^\]\n]*\][ \t]*\n?[ \t]*)*)(?:pub\b(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;")
});
static PATH_ATTR: LazyLock<Regex> = LazyLock::new(|| re(r#"#\[path\s*=\s*"([^"]+)"\]"#));

/// The crate's modules and where each came from, walking the real `mod` tree from
/// lib.rs/main.rs, so `#[path = "reg/reg.rs"] mod reg;` is `crate::reg`. Files the tree
/// never reaches are left out; per-arch twins at one key: the later wins.
pub struct Crate {
    pub files: Files,
    pub paths: HashMap<String, PathBuf>,
}

pub fn module_files(src: &Path) -> R<Crate> {
    let mut c = Crate {
        files: Files::new(),
        paths: HashMap::new(),
    };
    let Some(root) = ["lib.rs", "main.rs"]
        .iter()
        .map(|n| src.join(n))
        .find(|p| p.is_file())
    else {
        return Ok(c);
    };
    fn walk(c: &mut Crate, path: &Path, key: &str, is_dir_owner: bool) -> R<()> {
        if !path.is_file()
            || (file(&c.files, key).is_some()
                && c.paths.get(key).map(PathBuf::as_path) == Some(path))
        {
            return Ok(());
        }
        let text = read_text(path, false).map_err(|e| Exit(format!("{}: {e}", path.display())))?;
        set_file(&mut c.files, key, text.clone());
        c.paths.insert(key.into(), path.to_path_buf());
        // Children of lib.rs / mod.rs live beside it; of foo.rs, in foo/.
        let parent = path.parent().unwrap_or(Path::new(""));
        let base = if is_dir_owner {
            parent.to_path_buf()
        } else {
            parent.join(path.file_stem().unwrap_or_default())
        };
        for m in MOD.captures_iter(&text) {
            let name = &m[2];
            let inline: Vec<String> = inline_mods(&text, m.get(2).unwrap().start())
                .into_iter()
                .map(|x| x.0)
                .collect();
            let mut parts: Vec<&str> = std::iter::once(key)
                .chain(inline.iter().map(String::as_str))
                .filter(|k| !k.is_empty())
                .collect();
            parts.push(name);
            let child = parts.join("::");
            let mut mbase = base.clone();
            for i in &inline {
                mbase.push(i);
            }
            if let Some(attr) = PATH_ATTR.captures(m.get(1).map_or("", |x| x.as_str())) {
                walk(
                    c,
                    &parent.join(&attr[1]),
                    &child,
                    attr[1].ends_with("mod.rs"),
                )?;
            } else if mbase.join(format!("{name}.rs")).is_file() {
                walk(c, &mbase.join(format!("{name}.rs")), &child, false)?;
            } else {
                walk(c, &mbase.join(name).join("mod.rs"), &child, true)?;
            }
        }
        Ok(())
    }
    walk(&mut c, &root, "", true)?;
    Ok(c)
}

/// The file a module key came from (recorded by module_files, else by layout).
pub fn module_path(src: &Path, c: &Crate, key: &str) -> R<PathBuf> {
    if let Some(p) = c.paths.get(key) {
        return Ok(p.clone());
    }
    let rel = key.replace("::", "/");
    let cands = if key.is_empty() {
        vec![src.join("lib.rs"), src.join("main.rs")]
    } else {
        vec![src.join(format!("{rel}.rs")), src.join(&rel).join("mod.rs")]
    };
    cands.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        Exit(format!(
            "no file for module `{key}` under {}",
            src.display()
        ))
    })
}

fn fn_line_matches(text: &str, m: &regex::Captures, line: usize) -> Option<usize> {
    let fn_at = m.get(0).unwrap().start() + m.name("attrs").map_or(0, |a| a.len());
    (text[..fn_at].matches('\n').count() + 1 == line).then_some(fn_at)
}

/// The normalized attributes on the declaration whose `fn` line is `line`.
pub fn canonical_attrs(text: &str, name: &str, line: usize) -> R<String> {
    for m in decl_re(name).captures_iter(text) {
        if fn_line_matches(text, &m, line).is_some() {
            return Ok(py_split_join(m.name("attrs").map_or("", |a| a.as_str())));
        }
    }
    Err(Exit(format!("{name}: no declaration at line {line}")))
}

/// Make the bodiless declaration of `name` whose `fn` is on `line` `pub`. Refuses if absent.
pub fn promote(text: &str, name: &str, line: usize) -> R<String> {
    for m in decl_re(name).captures_iter(text) {
        if let Some(fn_at) = fn_line_matches(text, &m, line) {
            if m.name("vis").is_some() {
                return Ok(text.to_string());
            }
            let seg = &text[fn_at..m.get(0).unwrap().end()];
            let at = fn_at + (seg.len() - seg.trim_start_matches(PY_WS).len());
            return Ok(format!("{}pub {}", &text[..at], &text[at..]));
        }
    }
    Err(Exit(format!("{name}: no declaration at line {line}")))
}

/// Graded rows (`{"name", "canonical": {"module", "line"}}`) -> ({module: text}, report).
pub fn apply_canonical(c: &mut Crate, rows: &[Value]) -> R<(Files, Vec<String>)> {
    let mut report = vec![];
    let mut home: Vec<(String, String)> = vec![];
    let mut attrs = HashMap::new();
    let mut canon_mods: Vec<String> = vec![];
    for r in rows {
        let name = r
            .get("name")
            .map(py_str)
            .ok_or_else(|| Exit("KeyError: 'name'".into()))?;
        let can = r.get("canonical").filter(|v| truthy(v));
        let Some(can) = can else {
            report.push(format!("SKIP {name}: no OK variant"));
            continue;
        };
        let module = can
            .get("module")
            .map(py_str)
            .ok_or_else(|| Exit("KeyError: 'module'".into()))?;
        let line = py_int(can.get("line")).ok_or_else(|| Exit("ValueError: line".into()))?;
        let text = file(&c.files, &module)
            .cloned()
            .ok_or_else(|| Exit(format!("KeyError: '{module}'")))?;
        let p = promote(&text, &name, line)?;
        set_file(&mut c.files, &module, p.clone());
        put(&mut home, &name, &module);
        attrs.insert(name.clone(), canonical_attrs(&p, &name, line)?);
        canon_mods.push(module);
    }
    let (mut changed, removed) = convert(&c.files, &home, MARK_CANON, &attrs);
    // Python: `for mod in {…}: changed.setdefault(mod, files[mod])` -- a set's order; the
    // caller only writes the files, so the order is unobservable.
    for m in canon_mods {
        if !changed.iter().any(|(k, _)| *k == m) {
            changed.push((m.clone(), file(&c.files, &m).unwrap().clone()));
        }
    }
    report.extend(removed);
    Ok((changed, report))
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}
fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
fn py_int(v: Option<&Value>) -> Option<usize> {
    match v? {
        Value::Number(n) => n.as_u64().map(|x| x as usize),
        Value::String(s) => py_strip(s).parse().ok(),
        _ => None,
    }
}

fn write_changed(src: &Path, c: &Crate, changed: &Files) -> R<()> {
    for (m, text) in changed {
        let p = module_path(src, c, m)?;
        std::fs::write(&p, text).map_err(|e| Exit(format!("{}: {e}", p.display())))?;
    }
    Ok(())
}

/// The crate-defined half of every clash the census names, per crate.
fn from_census(root: &Path, census: &Path, crates: &[String], dry_run: bool) -> R<()> {
    static NAME: LazyLock<Regex> = LazyLock::new(|| re(r"`(\w+)`"));
    let text = read_text(census, false).map_err(|e| Exit(format!("{}: {e}", census.display())))?;
    let rows: Value =
        serde_json::from_str(&text).map_err(|e| Exit(format!("{}: {e}", census.display())))?;
    let mut by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for x in rows.as_array().into_iter().flatten() {
        if x.get("lint").and_then(Value::as_str) != Some("clashing_extern_declarations") {
            continue;
        }
        let msg = x.get("msg").and_then(Value::as_str).unwrap_or("");
        if let Some(m) = NAME.captures(msg) {
            let path = x.get("path").and_then(Value::as_str).unwrap_or("");
            by.entry(path.split('/').next().unwrap_or("").to_string())
                .or_default()
                .insert(m[1].to_string());
        }
    }
    let list: Vec<String> = if crates.is_empty() {
        by.keys().cloned().collect()
    } else {
        crates.to_vec()
    };
    for krate in list {
        let src = root.join(&krate).join("src");
        if !src.join("lib.rs").is_file() && !src.join("main.rs").is_file() {
            // An empty crate defines nothing, so every name would read "external".
            return Err(Exit(format!(
                "extern_to_use: no crate at {}; with --census, src is sdk/lib/rust",
                src.display()
            )));
        }
        let c = module_files(&src)?;
        let mut home: Vec<(String, String)> = vec![];
        let mut ext = vec![];
        for n in by.get(&krate).into_iter().flatten() {
            match find_defs(&c.files, std::slice::from_ref(n)) {
                Ok(h) => home.extend(h),
                Err(_) => ext.push(n.clone()),
            }
        }
        let (changed, report) = if home.is_empty() {
            (Files::new(), vec![])
        } else {
            convert(&c.files, &home, MARK_OWN, &HashMap::new())
        };
        if !dry_run {
            write_changed(&src, &c, &changed)?;
        }
        println!(
            "{krate}: own {} ({} decls removed), external {}",
            home.len(),
            report.len(),
            ext.len()
        );
        for line in &report {
            println!("  {line}");
        }
        if !ext.is_empty() {
            println!("  external (grade, then --canonical): {}", ext.join(","));
        }
    }
    Ok(())
}

/// The command; returns the exit code (a refusal prints its message and exits 1).
pub fn cli(args: &[String]) -> Result<u8, String> {
    match run(args) {
        Ok(()) => Ok(0),
        Err(Exit(msg)) => {
            eprintln!("{msg}");
            Ok(1)
        }
    }
}

fn run(args: &[String]) -> R<()> {
    let (mut pos, mut canonical, mut to, mut census, mut crates, mut bridges_mode, mut dry_run) =
        (vec![], None, None, None, vec![], false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |f: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| Exit(format!("argument {f}: expected one argument")))
        };
        match a.as_str() {
            "--canonical" => canonical = Some(PathBuf::from(val("--canonical")?)),
            "--to" => to = Some(val("--to")?),
            "--census" => census = Some(PathBuf::from(val("--census")?)),
            "--crate" => crates.push(val("--crate")?),
            "--bridges" => bridges_mode = true,
            "--dry-run" => dry_run = true,
            _ if a.starts_with("--") => return Err(Exit(format!("unrecognized arguments: {a}"))),
            _ => pos.push(a.clone()),
        }
    }
    if pos.is_empty() || pos.len() > 2 {
        return Err(Exit("usage: extern-to-use SRC [NAMES] [--to MODULE | --canonical JSONL | --census JSON [--crate C]... | --bridges] [--dry-run]".into()));
    }
    let src = PathBuf::from(&pos[0]);
    let names = pos.get(1).cloned().unwrap_or_default();
    if let Some(cs) = census {
        return from_census(&src, &cs, &crates, dry_run);
    }
    if bridges_mode {
        let c = module_files(&src)?;
        let (changed, report) = bridges(&c.files, &island_fns(&src, "island"));
        println!("{}", report.join("\n"));
        eprintln!("{} module(s) changed", changed.len());
        if !dry_run {
            write_changed(&src, &c, &changed)?;
        }
        return Ok(());
    }
    if let Some(cp) = canonical {
        let text = read_text(&cp, false).map_err(|e| Exit(format!("{}: {e}", cp.display())))?;
        let mut rows = vec![];
        for x in crate::warning_census::python_lines(&text)
            .into_iter()
            .filter(|x| !py_strip(x).is_empty())
        {
            rows.push(
                serde_json::from_str::<Value>(x)
                    .map_err(|e| Exit(format!("{}: {e}", cp.display())))?,
            );
        }
        let mut c = module_files(&src)?;
        let (changed, report) = apply_canonical(&mut c, &rows)?;
        println!("{}", report.join("\n"));
        if !dry_run {
            write_changed(&src, &c, &changed)?;
        }
        return Ok(());
    }
    let c = module_files(&src)?;
    let names: Vec<String> = names
        .split(',')
        .filter(|n| !n.is_empty())
        .map(String::from)
        .collect();
    let home: Vec<(String, String)> = match &to {
        Some(t) => {
            let mut h = vec![];
            for n in &names {
                put(&mut h, n, t);
            }
            h
        }
        None => find_defs(&c.files, &names)?,
    };
    let mark = match &to {
        Some(t) => format!("// One declaration per external symbol: {t}.rs."),
        None => MARK_OWN.to_string(),
    };
    let (changed, report) = convert(&c.files, &home, &mark, &HashMap::new());
    println!("{}", report.join("\n"));
    eprintln!(
        "{} declaration(s) removed in {} module(s)",
        report.len(),
        changed.len()
    );
    if !dry_run {
        write_changed(&src, &c, &changed)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::TempDir;

    const DEFINING: &str = "#[no_mangle]\npub unsafe extern \"system\" fn FatRaiseStatus(c: *mut u8, s: i32) -> ! {\n}\n";
    const CALLER: &str = "use crate::types::*;\nextern \"system\" {\n    fn FatRaiseStatus(IrpContext: *mut u8,\n        Status: u32);\n    fn Other(x: u32);\n}\n";

    fn files(x: &[(&str, &str)]) -> Files {
        x.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    fn names(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }
    fn get<'a>(f: &'a Files, k: &str) -> &'a str {
        file(f, k).unwrap()
    }
    fn none() -> HashMap<String, String> {
        HashMap::new()
    }
    fn write(p: &Path, t: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }

    #[test]
    fn own_function_redeclaration_becomes_a_use_of_the_definition() {
        let f = files(&[("seh", DEFINING), ("allocsup", CALLER)]);
        let (changed, report) = convert(
            &f,
            &find_defs(&f, &names(&["FatRaiseStatus"])).unwrap(),
            MARK_OWN,
            &none(),
        );
        assert_eq!(
            changed.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            ["allocsup"]
        );
        let out = get(&changed, "allocsup");
        assert!(
            out.contains("use crate::seh::FatRaiseStatus;") && !out.contains("fn FatRaiseStatus")
        );
        assert!(out.contains("    fn Other(x: u32);\n}"));
        assert_eq!(
            report,
            ["allocsup.rs:3: fn FatRaiseStatus(IrpContext: *mut u8, Status: u32);"]
        );
    }

    #[test]
    fn refusals() {
        assert!(find_defs(
            &files(&[("a", DEFINING), ("b", DEFINING)]),
            &names(&["FatRaiseStatus"])
        )
        .is_err());
        assert!(find_defs(&files(&[("a", CALLER)]), &names(&["Nowhere"])).is_err());
        let gated = files(&[
            ("ddk_shims", "#[cfg(not(target_arch = \"x86\"))]\n#[no_mangle]\npub unsafe extern \"system\" fn KeQueryTickCount(c: *mut i64) {}\n"),
            ("common", "extern \"system\" {\n    fn KeQueryTickCount(c: *mut i64);\n}\n"),
        ]);
        assert!(find_defs(&gated, &names(&["KeQueryTickCount"]))
            .unwrap_err()
            .0
            .contains("cfg-gated"));
        // a bindgen island's bodiless `pub fn` is not a definition
        let island = "extern \"C\" {\n    pub fn FatRaiseStatus(c: *mut u8, s: i32) -> !;\n}\n";
        let h = find_defs(
            &files(&[("seh", DEFINING), ("types_i386", island)]),
            &names(&["FatRaiseStatus"]),
        )
        .unwrap();
        assert_eq!(h, [("FatRaiseStatus".to_string(), "seh".to_string())]);
    }

    #[test]
    fn external_symbols_go_to_the_named_module_and_islands_are_never_edited() {
        let island = "//! Generated by tools/rustconv/gen_driver_types.sh. Do not edit by hand.\nextern \"C\" {\n    pub fn Other(x: u32);\n}\n";
        let f = files(&[("allocsup", CALLER), ("types_i386", island)]);
        let (changed, _) = convert(
            &f,
            &[("Other".into(), "types".into())],
            "// One declaration per external symbol: types.rs.",
            &none(),
        );
        assert_eq!(changed.len(), 1);
        assert!(get(&changed, "allocsup").contains("use crate::types::Other;"));
    }

    #[test]
    fn inline_module_doc_comment_and_attributes() {
        let caller = "use x::y;\nmod k32 {\n    extern \"system\" {\n        pub fn FatRaiseStatus(c: *mut u8, s: u32);\n    }\n}\n";
        let f = files(&[("seh", DEFINING), ("winrt", caller)]);
        let (changed, _) = convert(
            &f,
            &find_defs(&f, &names(&["FatRaiseStatus"])).unwrap(),
            MARK_OWN,
            &none(),
        );
        let out = get(&changed, "winrt");
        assert!(out.contains("mod k32 {\n    pub use crate::seh::FatRaiseStatus;"));
        assert_eq!(out.matches("use crate::seh::FatRaiseStatus;").count(), 1);
        // a `///` left behind before `}` is a parse error
        let f = files(&[
            ("a", "pub fn X() {}\n"),
            (
                "b",
                "extern \"C\" {\n    fn Y();\n    /// why X is declared here\n    fn X();\n}\n",
            ),
        ]);
        let (changed, _) = convert(&f, &[("X".into(), "a".into())], MARK_OWN, &none());
        assert!(!get(&changed, "b").contains("///") && get(&changed, "b").contains("fn Y();"));
    }

    #[test]
    fn module_walk() {
        let t = TempDir::new().unwrap();
        let src = t.path().join("src");
        write(&src.join("lib.rs"), "pub mod misc;\npub mod caller;\n");
        write(&src.join("misc/mod.rs"), "pub mod ddemisc;\n");
        write(
            &src.join("misc/ddemisc.rs"),
            "#[no_mangle] pub unsafe extern \"C\" fn WDML_GetConv(h: u32) -> u32 { h }\n",
        );
        write(
            &src.join("caller.rs"),
            "use x::y;\nextern \"C\" {\n    fn WDML_GetConv(h: u64) -> u32;\n}\n",
        );
        let c = module_files(&src).unwrap();
        let keys: BTreeSet<&str> = c.files.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(
            keys,
            BTreeSet::from(["", "misc", "misc::ddemisc", "caller"])
        );
        let home = find_defs(&c.files, &names(&["WDML_GetConv"])).unwrap();
        assert_eq!(home[0].1, "misc::ddemisc");
        let (changed, _) = convert(&c.files, &home, MARK_OWN, &none());
        assert!(get(&changed, "caller").contains("use crate::misc::ddemisc::WDML_GetConv;"));
        assert_eq!(
            module_path(&src, &c, "misc").unwrap(),
            src.join("misc/mod.rs")
        );

        // #[path] mounts, and a `pub` declaration keeps being importable through
        let t = TempDir::new().unwrap();
        let src = t.path().join("src");
        write(
            &src.join("lib.rs"),
            "#[path = \"reg/reg.rs\"]\npub mod reg;\npub mod a;\n",
        );
        write(
            &src.join("reg/reg.rs"),
            "pub unsafe fn RegCloseKey(h: u32) -> u32 { h }\n",
        );
        write(
            &src.join("a.rs"),
            "use x::y;\nextern \"C\" {\n    pub fn RegCloseKey(h: u64) -> u32;\n}\n",
        );
        let c = module_files(&src).unwrap();
        assert_eq!(
            c.files
                .iter()
                .map(|x| x.0.as_str())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["", "reg", "a"])
        );
        let (changed, _) = convert(
            &c.files,
            &find_defs(&c.files, &names(&["RegCloseKey"])).unwrap(),
            MARK_OWN,
            &none(),
        );
        assert!(get(&changed, "a").contains("pub use crate::reg::RegCloseKey;"));

        // mspaint: `pub mod mspaint { pub mod cpp_classes; }` is mspaint/cpp_classes.rs
        let t = TempDir::new().unwrap();
        let src = t.path().join("src");
        write(
            &src.join("lib.rs"),
            "pub mod types;\npub mod mspaint {\n    pub mod cpp_classes;\n}\n",
        );
        write(&src.join("types.rs"), "");
        write(
            &src.join("mspaint/cpp_classes.rs"),
            "pub static mut X: u32 = 0;\n",
        );
        let keys: BTreeSet<String> = module_files(&src)
            .unwrap()
            .files
            .into_iter()
            .map(|x| x.0)
            .collect();
        assert_eq!(
            keys,
            BTreeSet::from([
                "".to_string(),
                "mspaint::cpp_classes".into(),
                "types".into()
            ])
        );
    }

    #[test]
    fn canonical_variants() {
        let t = TempDir::new().unwrap();
        let src = t.path().join("src");
        write(&src.join("lib.rs"), "pub mod a;\npub mod b;\n");
        write(&src.join("a.rs"), "use x::y;\nextern \"system\" {\n    fn HeapAlloc(h: HANDLE, f: u32, n: SIZE_T) -> LPVOID;\n}\n");
        write(&src.join("b.rs"), "use x::y;\nextern \"system\" {\n    fn HeapAlloc(h: HANDLE, f: u32, n: u32) -> LPVOID;\n}\n");
        let mut c = module_files(&src).unwrap();
        let rows =
            [serde_json::json!({"name": "HeapAlloc", "canonical": {"module": "a", "line": 3}})];
        let (changed, _) = apply_canonical(&mut c, &rows).unwrap();
        assert!(get(&changed, "a").contains("    pub fn HeapAlloc(h: HANDLE, f: u32, n: SIZE_T)"));
        assert!(
            get(&changed, "b").contains("use crate::a::HeapAlloc;")
                && !get(&changed, "b").contains("fn HeapAlloc")
        );

        // attributes go with their declaration, and differing ones are never merged
        let t = TempDir::new().unwrap();
        let src = t.path().join("src");
        let keep =
            "    #[cfg_attr(target_pointer_width = \"32\", link_name = \"GetWindowLongW\")]\n";
        write(&src.join("lib.rs"), "pub mod a;\npub mod b;\npub mod c;\n");
        write(&src.join("a.rs"), &format!("use x::y;\nextern \"system\" {{\n{keep}    fn GetWindowLongPtrW(w: HWND, i: INT) -> LONG_PTR;\n}}\n"));
        write(&src.join("b.rs"), &format!("use x::y;\nextern \"system\" {{\n{keep}    fn GetWindowLongPtrW(w: HWND, i: i32) -> isize;\n}}\n"));
        write(&src.join("c.rs"), "use x::y;\nextern \"system\" {\n    fn GetWindowLongPtrW(w: HWND, i: i32) -> isize;\n}\n");
        let mut c = module_files(&src).unwrap();
        let rows = [
            serde_json::json!({"name": "GetWindowLongPtrW", "canonical": {"module": "a", "line": 4}}),
        ];
        let (changed, report) = apply_canonical(&mut c, &rows).unwrap();
        assert!(
            get(&changed, "a").contains("    pub fn GetWindowLongPtrW")
                && get(&changed, "a").contains(keep)
        );
        assert!(
            get(&changed, "b").contains("use crate::a::GetWindowLongPtrW;")
                && !get(&changed, "b").contains("link_name")
        );
        assert!(file(&changed, "c").is_none()); // no link_name: a different symbol on 32-bit
        assert!(report.iter().any(|x| x.starts_with("KEPT c.rs")));
    }

    #[test]
    fn link_name_bridges() {
        let f = files(&[
            ("utils", "#[no_mangle]\npub unsafe extern \"system\" fn Foo_RustBridge(x: u32) -> u32 { Foo(x) }\nextern \"system\" {\n    #[link_name = \"Foo_RustBridge\"]\n    fn Foo(x: u32) -> u32;\n}\npub unsafe fn HeapAlloc<N>(h: *mut u8, n: N) -> *mut u8 { h }\n"),
            ("caller", "extern \"system\" {\n    #[link_name = \"Foo_RustBridge\"]\n    fn Foo(x: i32) -> u32;\n    #[link_name = \"HeapAlloc\"]\n    fn cpp_HeapAlloc(h: *mut u8, f: u32, n: usize) -> *mut u8;\n}\n"),
        ]);
        let (changed, report) = bridges(&f, &BTreeSet::new());
        let out = get(&changed, "caller");
        assert!(
            out.contains("use crate::utils::Foo_RustBridge as Foo;") && !out.contains("fn Foo(")
        );
        assert!(out.contains("link_name = \"HeapAlloc\""));
        // the bridge's own module keeps the REAL Foo it forwards to
        assert!(file(&changed, "utils").is_none());
        assert!(report.iter().any(|r| r.contains("defined in this module")));
        assert!(report
            .iter()
            .any(|r| r.contains("HeapAlloc") && r.contains("not exported")));

        let f = files(&[("a", "extern \"system\" {\n    #[link_name = \"HeapAlloc\"] fn cpp_HeapAlloc(h: *mut u8, n: usize) -> *mut u8;\n}\n#[cfg(target_pointer_width = \"32\")]\nextern \"system\" {\n    #[link_name = \"GetWindowLongW\"]\n    fn GetWindowLongPtr(h: *mut u8, i: i32) -> i32;\n}\n")]);
        let island = BTreeSet::from(["HeapAlloc".to_string(), "GetWindowLongW".to_string()]);
        let (changed, _) = bridges(&f, &island);
        let out = get(&changed, "a");
        assert!(out.contains("use crate::island::HeapAlloc as cpp_HeapAlloc;"));
        assert!(out.contains("link_name = \"GetWindowLongW\"")); // the i386-only block stays
    }

    #[test]
    fn crlf_reads_as_python_does() {
        let t = TempDir::new().unwrap();
        write(&t.path().join("x.rs"), "a\r\nb\rc\n");
        assert_eq!(
            read_text(&t.path().join("x.rs"), false).unwrap(),
            "a\nb\nc\n"
        );
    }
}
