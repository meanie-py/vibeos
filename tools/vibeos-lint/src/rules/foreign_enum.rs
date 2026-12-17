//! A fieldless Rust enum whose value comes from memory Rust does not control.
//!
//! A C enum is an `int`: any value fits, and a `default:` catches the ones nobody named.
//! A Rust enum holding a value it does not list is undefined behaviour, so rustc assumes
//! it cannot happen and deletes the code that would catch it. kernel32's FindClose read
//! `Type` out of a caller's handle into `enum _FIND_DATA_TYPE { FindFile = 1,
//! FindStream = 2 }`, and its `_ =>` (ERROR_INVALID_HANDLE) arm was compiled out
//! (scan_bind_all_matches, 2026-12-13).
//!
//! Reported, per crate (a private enum is visible only in its own file), where a foreign
//! party supplies the value:
//! - `param`: a parameter (or pointer parameter) of an `extern "..." fn` DEFINITION, an
//!   export or a callback, so the caller chooses it;
//! - `import`: the return type or an out-pointer of a fn in an `extern {}` block;
//! - `field`: a field of a `#[repr(C)]` struct or union (handles, device extensions and
//!   caller buffers are laid out this way);
//! - `cast`: `transmute` or a raw-pointer cast into the enum.
//!
//! Fix: what C has, the integer type plus consts (`pub type E = c_int; pub const A: E =
//! 1;`), or keep the enum and convert with `TryFrom` and an error path at the boundary. An
//! enum Rust invented, in a struct no foreign code writes, is marked on the site's line with
//! `// foreign-enum: rust-only` (reviewed; the rule skips it).
use crate::twins::{blank_rust, match_brace};
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub struct ForeignEnum;
impl Rule for ForeignEnum {
    fn name(&self) -> &'static str {
        "scan_foreign_enum"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let files: Vec<(String, String)> = corpus
            .rust_files()
            .filter(|f| f.text.contains("enum"))
            .map(|f| (f.path.display().to_string(), blank_rust(&f.text)))
            .collect();
        // crate -> (name -> defining file) for pub enums; (file -> names) for private ones.
        let mut public: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        let mut private: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (path, blank) in &files {
            for (name, is_pub) in enums(blank) {
                if is_pub {
                    public
                        .entry(krate(path))
                        .or_default()
                        .insert(name, path.clone());
                } else {
                    private.entry(path.clone()).or_default().insert(name);
                }
            }
        }
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            let path = file.path.display().to_string();
            let pubs = public.get(&krate(&path));
            let privs = private.get(&path);
            if pubs.is_none() && privs.is_none() {
                continue;
            }
            let blank = blank_rust(&file.text);
            let visible: BTreeSet<&str> = privs
                .into_iter()
                .flatten()
                .map(String::as_str)
                .chain(
                    pubs.into_iter()
                        .flatten()
                        .filter(|(n, def)| **def == path || imports_local(&blank, n))
                        .map(|(n, _)| n.as_str()),
                )
                .filter(|n| !shadowed(&blank, n))
                .collect();
            if visible.is_empty() {
                continue;
            }
            let lines: Vec<&str> = file.text.lines().collect();
            for (line, kind, name, what) in sites(&blank, &visible) {
                if lines.get(line - 1).is_some_and(|l| l.contains(RUST_ONLY)) {
                    continue;
                }
                out.push(format!(
                    "{path}:{line}: [{kind}] enum `{name}` {what}: a value it does not list is \
                     UB and rustc deletes the default/error path; use the C integer type + \
                     consts, or TryFrom with an error path"
                ));
            }
        }
        Ok(out)
    }
}

/// A reviewed exception, written on the site's line: an enum Rust invented (no C
/// counterpart) in a struct only Rust ever writes, such as menuband's vtable-substitute
/// `ToolbarKind` tag. There the exhaustive `match` is the point, and an integer would lose it.
pub const RUST_ONLY: &str = "foreign-enum: rust-only";

/// `sdk/lib/rust/<crate>/...` -> `<crate>`; anything else is its own top directory pair.
fn krate(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.iter().position(|p| *p == "rust") {
        Some(i) if i + 1 < parts.len() => parts[..=i + 1].join("/"),
        _ => parts[..parts.len().saturating_sub(1)].join("/"),
    }
}

static ENUM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(pub(?:\s*\([^)]*\))?\s+)?enum\s+([A-Za-z_]\w*)\s*\{").unwrap()
});

/// Fieldless, non-empty enums: (name, is_pub).
fn enums(blank: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for c in ENUM.captures_iter(blank) {
        let open = c.get(0).unwrap().end() - 1;
        let Some(close) = match_brace(blank, open) else {
            continue;
        };
        let body = &blank[open + 1..close - 1];
        if body.contains('(') && !body.contains('=') || body.contains('{') {
            continue; // data-carrying (a `(` in a discriminant expression is fine)
        }
        if body.contains('(') && variant_has_tuple(body) {
            continue;
        }
        if !body.chars().any(|ch| ch.is_alphabetic()) {
            continue; // `enum Opaque {}`: an uninhabited handle type, never read
        }
        out.push((
            c[2].to_string(),
            c.get(1).is_some_and(|p| !p.as_str().contains("in ")),
        ));
    }
    out
}
fn variant_has_tuple(body: &str) -> bool {
    body.split(',').any(|v| {
        let v = v.trim();
        let name_end = v
            .find(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
            .unwrap_or(v.len());
        v[name_end..].trim_start().starts_with('(')
    })
}

/// The file reaches the crate's `name` through a local `use` (crate/super/self), by name
/// or by glob.
fn imports_local(blank: &str, name: &str) -> bool {
    blank.lines().any(|l| {
        let l = l.trim_start();
        let l = l.strip_prefix("pub ").unwrap_or(l);
        l.starts_with("use ")
            && (l.contains("crate::") || l.contains("super::") || l.contains("self::"))
            && (l.contains('*') || has_word(l, name))
    })
}

/// The file defines or imports `name` as something else (a typedef, a struct, a foreign
/// path), so the enum is not what it means there.
fn shadowed(blank: &str, name: &str) -> bool {
    blank.lines().any(|l| {
        let t = l.trim_start();
        let t = t.strip_prefix("pub ").unwrap_or(t);
        let t = t.strip_prefix("pub(crate) ").unwrap_or(t);
        (t.starts_with(&format!("type {name} ")) || t.starts_with(&format!("type {name}=")))
            || t.starts_with(&format!("struct {name} "))
            || t.starts_with(&format!("struct {name}{{"))
            || (t.starts_with("use ")
                && !(t.contains("crate::") || t.contains("super::") || t.contains("self::"))
                && imports_name(t, name))
    })
}

/// A `use` line that brings `name` itself into scope: as a leaf, not as a path prefix
/// (`pub use TRANSMIT_STATE::*;` re-exports the enum's variants; it is not another type).
fn imports_name(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let rest = &line[at + name.len()..];
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            && !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
            && !rest.trim_start().starts_with("::")
    })
}

fn has_word(hay: &str, word: &str) -> bool {
    hay.match_indices(word).any(|(at, _)| {
        let before = hay[..at].chars().next_back();
        let after = hay[at + word.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

static EXTERN_FN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\bextern\s+(?:"[^"\n]*"\s*)?fn\s+([A-Za-z_]\w*)\s*(?:<[^>(]*>)?\s*\("#).unwrap()
});
static EXTERN_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bextern\s+(?:"[^"\n]*"\s*)?\{"#).unwrap());
static IMPORT_FN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bfn\s+([A-Za-z_]\w*)\s*\(").unwrap());
static REPR_C: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"#\[repr\(C[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:struct|union)\s+(\w+)[^{;]*\{").unwrap()
});
static CAST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"transmute(?:_copy)?::<[^,<>]*(?:<[^<>]*>)?[^,<>]*,\s*([A-Za-z_]\w*)\s*>|\bas\s+\*(?:const|mut)\s+([A-Za-z_]\w*)\b|\bread(?:_unaligned|_volatile)?::<([A-Za-z_]\w*)>").unwrap()
});

/// The enum named by a type, directly or behind raw pointers.
fn enum_in<'a>(ty: &str, visible: &BTreeSet<&'a str>) -> Option<&'a str> {
    let mut t = ty.trim();
    let mut pointer = false;
    loop {
        if let Some(r) = t
            .strip_prefix("*const ")
            .or_else(|| t.strip_prefix("*mut "))
        {
            t = r.trim_start();
            pointer = true;
        } else {
            break;
        }
    }
    let _ = pointer;
    let last = t.rsplit("::").next().unwrap_or(t).trim();
    visible.get(last).copied()
}

/// Top-level `,`-separated pieces of `s`.
fn split_top(s: &str) -> Vec<(usize, &str)> {
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '<' | '{' => depth += 1,
            ')' | ']' | '>' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push((start, &s[start..i]));
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push((start, &s[start..]));
    out
}
fn close_paren(b: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &c) in b.iter().enumerate().skip(open) {
        match c {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}
/// `-> T` after a signature's `)`, and whether a body `{` (not `;`) follows.
fn tail(blank: &str, after: usize) -> (Option<(usize, &str)>, bool) {
    let rest = &blank[after..];
    let end = rest.find(['{', ';']).unwrap_or(rest.len());
    let body = rest[end..].starts_with('{');
    let sig = &rest[..end];
    let ret = sig.find("->").map(|a| {
        let t = &sig[a + 2..];
        let t = t.split(" where").next().unwrap_or(t);
        (after + a + 2, t)
    });
    (ret, body)
}

/// (line, kind, enum, what) for every foreign entry point of a visible enum.
pub fn sites(blank: &str, visible: &BTreeSet<&str>) -> Vec<(usize, &'static str, String, String)> {
    let b = blank.as_bytes();
    let line_of = |at: usize| blank[..at].bytes().filter(|&c| c == b'\n').count() + 1;
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut push = |at: usize, kind: &'static str, name: &str, what: String| {
        if seen.insert((at, kind)) {
            out.push((line_of(at), kind, name.to_string(), what));
        }
    };
    let param_of = |open: usize, close: usize| {
        split_top(&blank[open + 1..close])
            .into_iter()
            .filter_map(|(off, p)| {
                let colon = p.find(':')?;
                Some((
                    open + 1 + off,
                    p[..colon].trim().to_string(),
                    p[colon + 1..].to_string(),
                ))
            })
            .collect::<Vec<_>>()
    };
    // Definitions: the caller supplies every parameter.
    for c in EXTERN_FN.captures_iter(blank) {
        let open = c.get(0).unwrap().end() - 1;
        let Some(close) = close_paren(b, open) else {
            continue;
        };
        let (_, body) = tail(blank, close + 1);
        if !body {
            continue;
        }
        for (at, pname, ty) in param_of(open, close) {
            if let Some(e) = enum_in(&ty, visible) {
                let at = at + blank[at..].len() - blank[at..].trim_start().len();
                push(
                    at,
                    "param",
                    e,
                    format!(
                        "is parameter `{pname}` of extern fn `{}`, so the caller chooses it",
                        &c[1]
                    ),
                );
            }
        }
    }
    // Imports: foreign code produces the return value and anything behind `*mut`.
    for m in EXTERN_BLOCK.find_iter(blank) {
        let open = m.end() - 1;
        let Some(end) = match_brace(blank, open) else {
            continue;
        };
        for c in IMPORT_FN.captures_iter(&blank[open..end]) {
            let fopen = open + c.get(0).unwrap().end() - 1;
            let Some(fclose) = close_paren(b, fopen) else {
                continue;
            };
            if let (Some((at, ret)), false) = tail(blank, fclose + 1) {
                if let Some(e) = enum_in(ret, visible) {
                    push(
                        at,
                        "import",
                        e,
                        format!("is returned by imported fn `{}`", &c[1]),
                    );
                }
            }
            for (at, pname, ty) in param_of(fopen, fclose) {
                if ty.trim_start().starts_with("*mut") {
                    if let Some(e) = enum_in(&ty, visible) {
                        let at = at + blank[at..].len() - blank[at..].trim_start().len();
                        push(
                            at,
                            "import",
                            e,
                            format!("is written through `{pname}` by imported fn `{}`", &c[1]),
                        );
                    }
                }
            }
        }
    }
    // #[repr(C)] fields.
    for c in REPR_C.captures_iter(blank) {
        let open = c.get(0).unwrap().end() - 1;
        let Some(end) = match_brace(blank, open) else {
            continue;
        };
        for (off, f) in split_top(&blank[open + 1..end - 1]) {
            let Some(colon) = f.find(':') else { continue };
            if let Some(e) = enum_in(&f[colon + 1..], visible) {
                let at = open + 1 + off;
                let at = at + blank[at..].len() - blank[at..].trim_start().len();
                let field = f[..colon].trim().trim_start_matches("pub ").trim();
                push(
                    at,
                    "field",
                    e,
                    format!("is field `{field}` of #[repr(C)] `{}`", &c[1]),
                );
            }
        }
    }
    // Casts into the enum.
    for c in CAST.captures_iter(blank) {
        let name = c.get(1).or(c.get(2)).or(c.get(3)).unwrap();
        if let Some(e) = visible.get(name.as_str()) {
            push(
                name.start(),
                "cast",
                e,
                "is the target of a transmute or raw-pointer read".into(),
            );
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<(usize, &'static str)> {
        let blank = blank_rust(text);
        let names: Vec<String> = enums(&blank).into_iter().map(|e| e.0).collect();
        let visible: BTreeSet<&str> = names.iter().map(String::as_str).collect();
        sites(&blank, &visible)
            .into_iter()
            .map(|s| (s.0, s.1))
            .collect()
    }

    #[test]
    fn the_find_close_shape_and_its_relatives_are_reported() {
        let text = "#[repr(C)]\npub enum KIND { A = 1, B = 2 }\n\
                    #[repr(C)]\npub struct HANDLE_DATA {\n    pub Lock: u32,\n    pub Type: KIND,\n}\n\
                    #[no_mangle]\npub unsafe extern \"system\" fn Close(\n    h: *mut u8,\n    k: KIND,\n) -> i32 { 0 }\n\
                    extern \"C\" {\n    fn Query(out: *mut KIND) -> KIND;\n    fn Set(k: KIND);\n}\n\
                    fn f(p: *const u8) { let k = core::mem::transmute::<u32, KIND>(3); let q = p as *const KIND; }\n";
        assert_eq!(
            kinds(text),
            vec![
                (6, "field"),
                (11, "param"),
                (14, "import"),
                (14, "import"),
                (17, "cast"),
                (17, "cast")
            ]
        );
    }

    #[test]
    fn rust_produced_values_and_other_types_are_not() {
        for text in [
            // An import PARAMETER is a value Rust produces.
            "enum K { A, B }\nextern \"C\" { fn Set(k: K); }",
            // A plain Rust fn, a non-repr(C) struct.
            "enum K { A, B }\nfn f(k: K) {}\nstruct S { k: K }",
            // Data-carrying and uninhabited enums.
            "enum K { A(u32), B }\n#[repr(C)] struct S { k: K }",
            "pub enum Opaque {}\nextern \"C\" fn f(p: *mut Opaque) {}",
            // A C int named like an enum elsewhere.
            "type K = i32;\n#[repr(C)] struct S { k: K }",
        ] {
            assert!(kinds(text).is_empty(), "{text}: {:?}", kinds(text));
        }
    }

    #[test]
    fn a_crate_enum_is_visible_only_where_it_is_imported_and_not_shadowed() {
        let using = "use crate::types::*;\n";
        assert!(imports_local(using, "KIND"));
        assert!(!imports_local("use ntkrnl_sys::ke::*;\n", "KIND"));
        assert!(shadowed(
            "use ntkrnl_sys::ke::KWAIT_REASON;\n",
            "KWAIT_REASON"
        ));
        assert!(shadowed("pub type KWAIT_REASON = i32;\n", "KWAIT_REASON"));
        assert!(!shadowed(using, "KWAIT_REASON"));
        assert!(!shadowed("pub use TRANSMIT_STATE::*;\n", "TRANSMIT_STATE"));
        assert!(shadowed(
            "use ntkrnl_sys::{ke::KWAIT_REASON, x};\n",
            "KWAIT_REASON"
        ));
        assert_eq!(
            krate("sdk/lib/rust/kernel32-rust/src/file/find.rs"),
            "sdk/lib/rust/kernel32-rust"
        );
    }
}
