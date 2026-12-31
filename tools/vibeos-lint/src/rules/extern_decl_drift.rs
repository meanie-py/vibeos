use crate::{Corpus, Rule, SourceFile, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::LazyLock,
};

pub struct ExternDeclDrift;
static SOURCES: &[SourceSet] = &[
    SourceSet::tree("drift_rust", &["sdk/lib/rust"], &["rs"], &[]).with_inputs(),
    SourceSet::tree("drift_manifests", &["sdk/lib/rust"], &[], &["Cargo.toml"]).with_inputs(),
    SourceSet::tracked("drift_c", &["c"], &[]),
    SourceSet::tracked("drift_specs", &["spec"], &[]),
];
const PTR: &str = "ptr";
const ARCHES: &[(&str, usize)] = &[("i386", 4), ("amd64", 8), ("arm64", 8)];
static PATH_QUAL: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\b(?:[A-Za-z_]\w*::)+([A-Za-z_]\w*)").unwrap());
static PTR_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"^(?:\*\s*(?:mut|const)|&\s*(?:mut\s+)?)\s*(.*)$").unwrap()
});
static OPTION: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"^(?:::)?(?:core::)?(?:option::)?Option\s*<(.*)>$").unwrap()
});
static FN_PTR: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached(r"\bfn\s*\(").unwrap());
static IDENT: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"^[A-Za-z_]\w*$").unwrap());
static NOLINT_HEAD: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"//\s*nolint\b").unwrap());
static C_FN: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?m)^(?:(?:extern|inline|__inline|FORCEINLINE)\s+)*([A-Za-z_]\w*)((?:\s*\*)*)\s+(?:(?:NTAPI|WINAPI|__stdcall|__cdecl|__fastcall|FASTCALL|CALLBACK|APIENTRY|NTSYSAPI)\s+)*(\**)?\s*([A-Za-z_]\w*)\s*\(([^;{}()]*)\)\s*\{").unwrap()
});

#[derive(Clone, Debug)]
struct Sig {
    params: Vec<String>,
    variadic: bool,
}
#[derive(Default)]
struct Facts {
    aliases: BTreeMap<String, BTreeSet<String>>,
    aggregates: BTreeSet<String>,
    defs: BTreeMap<String, Vec<(String, String, Sig, String)>>,
    decls: BTreeMap<String, Vec<(String, usize, Sig, bool, String)>>,
    called: BTreeMap<String, BTreeSet<String>>,
    /// The called names whose result some call in the file reads.
    read: BTreeMap<String, BTreeSet<String>>,
    /// Declarations (path, line) that hold on 32-bit only, where a pointer has 4 bytes.
    only_32: BTreeSet<(String, usize)>,
    statics_def: BTreeMap<String, Vec<(String, String, String)>>,
    statics_decl: BTreeMap<String, Vec<(String, usize, String)>>,
    ret_def: BTreeMap<String, Vec<(String, String, String)>>,
    ret_decl: BTreeMap<String, Vec<(String, usize, String, String)>>,
}
fn merge_facts(dst: &mut Facts, src: Facts) {
    for (name, values) in src.aliases {
        dst.aliases.entry(name).or_default().extend(values);
    }
    dst.aggregates.extend(src.aggregates);
    for (name, values) in src.defs {
        dst.defs.entry(name).or_default().extend(values);
    }
    for (name, values) in src.decls {
        dst.decls.entry(name).or_default().extend(values);
    }
    for (path, values) in src.called {
        dst.called.entry(path).or_default().extend(values);
    }
    dst.only_32.extend(src.only_32);
    for (path, values) in src.read {
        dst.read.entry(path).or_default().extend(values);
    }
    for (name, values) in src.statics_def {
        dst.statics_def.entry(name).or_default().extend(values);
    }
    for (name, values) in src.statics_decl {
        dst.statics_decl.entry(name).or_default().extend(values);
    }
    for (name, values) in src.ret_def {
        dst.ret_def.entry(name).or_default().extend(values);
    }
    for (name, values) in src.ret_decl {
        dst.ret_decl.entry(name).or_default().extend(values);
    }
}
/// Of an island only the names of its types and its declarations count.
fn island_facts(all: Facts) -> Facts {
    Facts {
        aliases: all.aliases,
        aggregates: all.aggregates,
        decls: all.decls,
        ..Facts::default()
    }
}
type SigRow = (Vec<String>, bool);
/// `Facts` as its record in the store holds it.
type Record = (
    BTreeMap<String, BTreeSet<String>>,
    BTreeSet<String>,
    BTreeMap<String, Vec<(String, String, SigRow, String)>>,
    BTreeMap<String, Vec<(String, usize, SigRow, bool, String)>>,
    BTreeMap<String, BTreeSet<String>>,
    BTreeMap<String, BTreeSet<String>>,
    BTreeSet<(String, usize)>,
    BTreeMap<String, Vec<(String, String, String)>>,
    BTreeMap<String, Vec<(String, usize, String)>>,
    BTreeMap<String, Vec<(String, String, String)>>,
    BTreeMap<String, Vec<(String, usize, String, String)>>,
);
impl Facts {
    fn record(&self) -> serde_json::Value {
        let sig = |s: &Sig| (s.params.clone(), s.variadic);
        let defs = self.defs.iter().map(|(name, rows)| {
            let rows = rows.iter().map(|(a, b, s, c)| (a, b, sig(s), c));
            (name, rows.collect::<Vec<_>>())
        });
        let decls = self.decls.iter().map(|(name, rows)| {
            let rows = rows.iter().map(|(a, b, s, c, d)| (a, b, sig(s), c, d));
            (name, rows.collect::<Vec<_>>())
        });
        serde_json::json!([
            self.aliases,
            self.aggregates,
            defs.collect::<BTreeMap<_, _>>(),
            decls.collect::<BTreeMap<_, _>>(),
            self.called,
            self.read,
            self.only_32,
            self.statics_def,
            self.statics_decl,
            self.ret_def,
            self.ret_decl,
        ])
    }
    fn from_record(record: serde_json::Value) -> Option<Self> {
        let (
            aliases,
            aggregates,
            defs,
            decls,
            called,
            read,
            only_32,
            statics_def,
            statics_decl,
            ret_def,
            ret_decl,
        ): Record = serde_json::from_value(record).ok()?;
        let sig = |(params, variadic): SigRow| Sig { params, variadic };
        let defs = defs.into_iter().map(|(name, rows)| {
            let rows = rows.into_iter().map(|(a, b, s, c)| (a, b, sig(s), c));
            (name, rows.collect())
        });
        let decls = decls.into_iter().map(|(name, rows)| {
            let rows = rows.into_iter().map(|(a, b, s, c, d)| (a, b, sig(s), c, d));
            (name, rows.collect())
        });
        Some(Self {
            aliases,
            aggregates,
            defs: defs.collect(),
            decls: decls.collect(),
            called,
            read,
            only_32,
            statics_def,
            statics_decl,
            ret_def,
            ret_decl,
        })
    }
}
#[derive(Default)]
struct Types {
    aliases: BTreeMap<String, BTreeSet<String>>,
    aggregates: BTreeSet<String>,
    cache: BTreeMap<String, Option<(Option<usize>, Option<String>)>>,
}

fn text<'a>(n: tree_sitter::Node<'_>, src: &'a str) -> &'a str {
    &src[n.start_byte()..n.end_byte()]
}
#[derive(Default)]
struct SiblingAttrs {
    linkname: Option<String>,
    exported: bool,
    foreign: bool,
}
fn collect_tree<'a>(
    root: tree_sitter::Node<'a>,
    src: &str,
) -> (Vec<tree_sitter::Node<'a>>, HashMap<usize, SiblingAttrs>) {
    let mut cursor = root.walk();
    let mut nodes = Vec::new();
    let mut out = HashMap::new();
    // Each stack entry represents the preceding attribute run among the current
    // node's siblings. Parent-local runs are updated only as a node's subtree is
    // completed, preserving the old contiguous-sibling rule.
    let mut preceding: Vec<Vec<tree_sitter::Node<'a>>> = Vec::new();
    let mut inherited_foreign = vec![false];
    let mut depth = 0usize;
    loop {
        let n = cursor.node();
        if matches!(
            n.kind(),
            "type_item"
                | "use_as_clause"
                | "struct_item"
                | "enum_item"
                | "union_item"
                | "call_expression"
                | "function_signature_item"
                | "static_item"
                | "function_item"
        ) {
            nodes.push(n);
        }
        let foreign = inherited_foreign[depth];
        if matches!(
            n.kind(),
            "function_signature_item" | "static_item" | "function_item"
        ) {
            let mut facts = SiblingAttrs {
                foreign,
                ..SiblingAttrs::default()
            };
            if let Some(attrs) = depth.checked_sub(1).and_then(|d| preceding.get(d)) {
                for attr in attrs.iter().rev() {
                    let value = text(*attr, src);
                    if facts.linkname.is_none() {
                        facts.linkname = LINKNAME.captures(value).map(|c| c[1].to_owned());
                    }
                    facts.exported |= value.contains("no_mangle") || value.contains("export_name");
                }
            }
            out.insert(n.id(), facts);
        }

        if cursor.goto_first_child() {
            preceding.push(Vec::new());
            inherited_foreign.push(foreign || n.kind() == "foreign_mod_item");
            depth += 1;
            continue;
        }

        // Finish this node, then climb until a next sibling exists. This is a
        // single cursor traversal; no per-node TreeCursor construction or
        // sibling rescans are needed.
        loop {
            if depth == 0 {
                return (nodes, out);
            }
            let completed = cursor.node();
            let attrs = &mut preceding[depth - 1];
            if completed.kind() == "attribute_item" {
                attrs.push(completed);
            } else {
                attrs.clear();
            }
            if cursor.goto_next_sibling() {
                break;
            }
            cursor.goto_parent();
            preceding.pop();
            inherited_foreign.pop();
            depth -= 1;
        }
    }
}
fn walk<'a>(root: tree_sitter::Node<'a>, out: &mut Vec<tree_sitter::Node<'a>>) {
    fn visit<'a>(cursor: &mut tree_sitter::TreeCursor<'a>, out: &mut Vec<tree_sitter::Node<'a>>) {
        out.push(cursor.node());
        if cursor.goto_first_child() {
            loop {
                visit(cursor, out);
                if !cursor.goto_next_sibling() {
                    cursor.goto_parent();
                    break;
                }
            }
        }
    }
    let mut cursor = root.walk();
    visit(&mut cursor, out);
}
fn sibling_attrs(root: tree_sitter::Node<'_>, src: &str) -> HashMap<usize, SiblingAttrs> {
    collect_tree(root, src).1
}
fn symbol(
    n: tree_sitter::Node<'_>,
    src: &str,
    ident: &str,
    sibling: Option<&SiblingAttrs>,
) -> String {
    if let Some(name) = sibling.and_then(|a| a.linkname.as_ref()) {
        return name.clone();
    }
    for i in 0..n.child_count() {
        if let Some(a) = n.child(i) {
            if a.kind() == "attribute_item" {
                if let Some(c) = LINKNAME.captures(text(a, src)) {
                    return c[1].to_owned();
                }
            }
        }
    }
    ident.to_owned()
}
static LINKNAME: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"(?:link_name|export_name)\s*=\s*"([^"]+)""#).unwrap()
});
fn sig(n: tree_sitter::Node<'_>, src: &str) -> Sig {
    let mut out = Sig {
        params: vec![],
        variadic: false,
    };
    if let Some(ps) = n.child_by_field_name("parameters") {
        for i in 0..ps.named_child_count() {
            if let Some(p) = ps.named_child(i) {
                match p.kind() {
                    "parameter" => {
                        if let Some(t) = p.child_by_field_name("type") {
                            out.params.push(norm(text(t, src)));
                        } else {
                            out.variadic = true;
                        }
                    }
                    "variadic_parameter" => out.variadic = true,
                    _ => {}
                }
            }
        }
    }
    out
}
fn ret(n: tree_sitter::Node<'_>, src: &str) -> String {
    n.child_by_field_name("return_type")
        .map_or(String::new(), |r| norm(text(r, src)))
}
fn nolint(s: &str) -> bool {
    NOLINT_HEAD.find_iter(s).any(|m| {
        let tail = s[m.end()..].trim_start();
        if let Some(category) = tail.strip_prefix(':') {
            let category = category.trim_start();
            category.starts_with("decl-drift")
                && category["decl-drift".len()..]
                    .chars()
                    .next()
                    .map_or(true, |c| !c.is_alphanumeric() && c != '_')
        } else {
            true
        }
    })
}
fn file_facts(
    f: &SourceFile,
    tree: &tree_sitter::Tree,
    owner: Option<&str>,
    all: &mut Facts,
) -> Result<(), String> {
    let src = &f.text;
    let (nodes, sibling_attrs) = collect_tree(tree.root_node(), src);
    let p = f.path.to_string_lossy().replace('\\', "/");
    for n in nodes {
        match n.kind() {
            "type_item" => {
                if let (Some(name), Some(ty)) =
                    (n.child_by_field_name("name"), n.child_by_field_name("type"))
                {
                    let a = text(name, src).to_owned();
                    let b = norm(text(ty, src));
                    if a != b {
                        all.aliases.entry(a).or_default().insert(b);
                    }
                }
            }
            "use_as_clause" => {
                if let (Some(path), Some(alias)) = (
                    n.child_by_field_name("path"),
                    n.child_by_field_name("alias"),
                ) {
                    all.aliases
                        .entry(text(alias, src).to_owned())
                        .or_default()
                        .insert(norm(text(path, src)));
                }
            }
            "struct_item" | "enum_item" | "union_item" => {
                if let Some(name) = n.child_by_field_name("name") {
                    all.aggregates.insert(text(name, src).to_owned());
                }
            }
            _ => {}
        }
        if owner.is_none() {
            continue;
        }
        if n.kind() == "call_expression" {
            if let Some(fun) = n.child_by_field_name("function") {
                if fun.kind() == "identifier" {
                    all.called
                        .entry(p.clone())
                        .or_default()
                        .insert(text(fun, src).to_owned());
                    if result_read(n) {
                        all.read
                            .entry(p.clone())
                            .or_default()
                            .insert(text(fun, src).to_owned());
                    }
                }
            }
        }
        if n.kind() == "function_signature_item"
            && sibling_attrs.get(&n.id()).is_some_and(|a| a.foreign)
        {
            let ln = n.start_position().row;
            let line = f.source_line(ln).unwrap_or("");
            if nolint(line) {
                continue;
            }
            if let Some(nm) = n.child_by_field_name("name") {
                let ident = text(nm, src);
                let sym = symbol(n, src, ident, sibling_attrs.get(&n.id()));
                let s = sig(n, src);
                let r = ret(n, src);
                all.decls.entry(sym.clone()).or_default().push((
                    p.clone(),
                    ln + 1,
                    s.clone(),
                    s.variadic,
                    ident.to_owned(),
                ));
                if only_32(n, src) {
                    all.only_32.insert((p.clone(), ln + 1));
                }
                all.ret_decl.entry(sym.clone()).or_default().push((
                    p.clone(),
                    ln + 1,
                    r,
                    ident.to_owned(),
                ));
            }
        }
        if n.kind() == "static_item" {
            if let (Some(nm), Some(ty)) =
                (n.child_by_field_name("name"), n.child_by_field_name("type"))
            {
                let ln = n.start_position().row;
                let sib = sibling_attrs.get(&n.id());
                let sym = symbol(n, src, text(nm, src), sib);
                let t = norm(text(ty, src));
                if sibling_attrs.get(&n.id()).is_some_and(|a| a.foreign) {
                    if !nolint(f.source_line(ln).unwrap_or("")) {
                        all.statics_decl
                            .entry(sym)
                            .or_default()
                            .push((p.clone(), ln + 1, t));
                    }
                } else if has_export_attr(sib) {
                    all.statics_def.entry(sym).or_default().push((
                        owner.unwrap().to_owned(),
                        p.clone(),
                        t,
                    ));
                }
            }
        }
        if n.kind() == "function_item" && has_export_attr(sibling_attrs.get(&n.id())) {
            if let Some(nm) = n.child_by_field_name("name") {
                let sym = symbol(n, src, text(nm, src), sibling_attrs.get(&n.id()));
                all.defs.entry(sym.clone()).or_default().push((
                    owner.unwrap().to_owned(),
                    p.clone(),
                    sig(n, src),
                    ret(n, src),
                ));
                all.ret_def.entry(sym).or_default().push((
                    owner.unwrap().to_owned(),
                    p.clone(),
                    ret(n, src),
                ));
            }
        }
    }
    Ok(())
}
/// Whether this declaration, or its `extern` block, is compiled or gets this name on 32-bit
/// only: `cfg(target_pointer_width = "32")`, `cfg_attr(target_arch = "x86", link_name = ..)`.
fn only_32(decl: tree_sitter::Node<'_>, src: &str) -> bool {
    let mut at = Some(decl);
    while let Some(n) = at {
        let mut before = n.prev_named_sibling();
        while let Some(a) = before.filter(|a| {
            matches!(
                a.kind(),
                "attribute_item" | "line_comment" | "block_comment"
            )
        }) {
            let t = text(a, src);
            if a.kind() == "attribute_item"
                && !t.contains("not(")
                && (t.contains("target_arch = \"x86\"")
                    || t.contains("target_pointer_width = \"32\""))
            {
                return true;
            }
            before = a.prev_named_sibling();
        }
        at = n.parent();
    }
    false
}
/// Whether the value of this call goes anywhere: not for `f();`, `unsafe { f() };` or
/// `let _ = f();`.
fn result_read(call: tree_sitter::Node<'_>) -> bool {
    let mut n = call;
    while let Some(up) = n.parent() {
        match up.kind() {
            "expression_statement" => {
                // The tail expression of a block may stand here without its `;`.
                let ends = up.child(up.child_count().saturating_sub(1) as _);
                if ends.is_some_and(|c| c.kind() == ";") {
                    return false;
                }
                n = up;
            }
            // Only the last thing in a block is the block's value.
            "block" if up.named_child(up.named_child_count().saturating_sub(1) as _) != Some(n) => {
                return false;
            }
            "block" | "unsafe_block" | "parenthesized_expression" => n = up,
            "let_declaration" => {
                let to = up.child_by_field_name("pattern");
                return to.is_none_or(|p| p.kind() != "_");
            }
            _ => return true,
        }
    }
    true
}
fn has_export_attr(sibling: Option<&SiblingAttrs>) -> bool {
    sibling.is_some_and(|a| a.exported)
}
fn norm(s: &str) -> String {
    // Most Rust type spellings are already compact. Avoid constructing the
    // split/join buffer for those; replace_all borrows the input when no path
    // qualification needs rewriting.
    if !s.chars().any(char::is_whitespace) {
        return PATH_QUAL.replace_all(s, "$1").into_owned();
    }
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    PATH_QUAL.replace_all(&collapsed, "$1").trim().to_owned()
}
fn ptr_names(t: &str) -> bool {
    matches!(
        t,
        "usize"
            | "isize"
            | "ULONG_PTR"
            | "LONG_PTR"
            | "DWORD_PTR"
            | "SIZE_T"
            | "SSIZE_T"
            | "UINT_PTR"
            | "INT_PTR"
            | "KAFFINITY"
    )
}
fn base_width(t: &str) -> Option<usize> {
    Some(match t {
        "u8" | "i8" | "bool" | "c_char" | "c_uchar" | "c_schar" | "UCHAR" | "CHAR" | "BYTE"
        | "BOOLEAN" | "CCHAR" => 1,
        "u16" | "i16" | "c_short" | "c_ushort" | "USHORT" | "SHORT" | "WORD" | "WCHAR"
        | "LANGID" | "CSHORT" | "short" => 2,
        "u32" | "i32" | "f32" | "char" | "c_int" | "c_uint" | "c_long" | "c_ulong" | "ULONG"
        | "LONG" | "DWORD" | "ULONG32" | "LONG32" | "UINT" | "INT" | "NTSTATUS" | "HRESULT"
        | "BOOL" | "LOGICAL" | "int" => 4,
        "u64" | "i64" | "f64" | "c_longlong" | "c_ulonglong" | "ULONGLONG" | "LONGLONG"
        | "ULONG64" | "LONG64" | "DWORDLONG" | "DWORD64" | "LARGE_INTEGER" | "ULARGE_INTEGER" => 8,
        "u128" | "i128" => 16,
        _ => return None,
    })
}
fn resolve(t: &str, ty: &mut Types, stack: &mut Vec<String>) -> (Option<usize>, Option<String>) {
    let mut t = t.trim().to_owned();
    let mut d = 0usize;
    loop {
        if let Some(m) = PTR_HEAD.captures(&t) {
            d += 1;
            t = m[1].trim().to_owned();
            continue;
        }
        if let Some(m) = OPTION.captures(&t) {
            t = m[1].trim().to_owned();
            continue;
        }
        break;
    }
    if !IDENT.is_match(&t) {
        return if FN_PTR.is_match(&t) {
            (Some(d + 1), Some(PTR.into()))
        } else {
            (Some(d), None)
        };
    }
    if let Some(w) = base_width(&t) {
        return (Some(d), Some(w.to_string()));
    }
    if ptr_names(&t) {
        return (Some(d), Some(PTR.into()));
    }
    if stack.contains(&t) || stack.len() > 12 {
        return (None, None);
    }
    if let Some(c) = ty.cache.get(&t) {
        return c.as_ref().map_or((None, None), |(depth, width)| {
            (depth.map(|x| d + x), width.clone())
        });
    }
    if ty.aggregates.contains(&t) && ty.aliases.contains_key(&t) {
        return (None, None);
    }
    let Some(rhs) = ty.aliases.get(&t).cloned() else {
        return (if ty.aggregates.contains(&t) || matches!(t.as_str(), "c_void" | "void") {
            (Some(d), None)
        } else {
            (None, None)
        });
    };
    ty.cache.insert(t.clone(), None);
    stack.push(t.clone());
    let mut ds = BTreeSet::new();
    let mut ws = BTreeSet::new();
    for r in rhs {
        let (a, b) = resolve(&r, ty, stack);
        ds.insert(a);
        ws.insert(b);
    }
    stack.pop();
    let depth = if ds.len() == 1 {
        *ds.iter().next().unwrap()
    } else {
        None
    };
    let width = if ws.len() == 1 {
        ws.iter().next().unwrap().clone()
    } else {
        None
    };
    ty.cache.insert(t, Some((depth, width.clone())));
    (depth.map(|x| d + x), width)
}
fn bytes(w: &str) -> usize {
    if w == PTR {
        8
    } else {
        w.parse().unwrap_or(0)
    }
}
fn arch_ptr(path: &str) -> Option<usize> {
    let parts = Path::new(path)
        .components()
        .filter_map(|c| c.as_os_str().to_str());
    parts
        .into_iter()
        .find_map(|p| ARCHES.iter().find(|(a, _)| *a == p).map(|(_, w)| *w))
}
fn c_width(t: &str, ty: &mut Types) -> Option<String> {
    if t.ends_with('*') {
        return Some(PTR.into());
    }
    if let Some(w) = match t {
        "char" | "CHAR" | "UCHAR" | "BOOLEAN" | "CCHAR" | "BYTE" => Some(1),
        "short" | "SHORT" | "USHORT" | "WCHAR" | "CSHORT" | "WORD" => Some(2),
        "int" | "LONG" | "ULONG" | "DWORD" | "NTSTATUS" | "LOGICAL" | "BOOL" | "UINT" | "INT"
        | "ULONG32" | "LONG32" => Some(4),
        "LONGLONG" | "ULONGLONG" | "LONG64" | "ULONG64" | "DWORD64" | "LARGE_INTEGER"
        | "ULARGE_INTEGER" => Some(8),
        "ULONG_PTR" | "LONG_PTR" | "DWORD_PTR" | "SIZE_T" | "SSIZE_T" | "UINT_PTR" | "INT_PTR"
        | "KAFFINITY" | "PVOID" => return Some(PTR.into()),
        _ => None,
    } {
        return Some(w.to_string());
    }
    let (d, w) = resolve(t, ty, &mut vec![]);
    if d.is_none() {
        None
    } else if d.unwrap() > 0 {
        Some(PTR.into())
    } else {
        w
    }
}
fn read_undefined(decl: &str, def: &str) -> bool {
    bytes(def) > bytes(decl)
}
fn rust_owner(path: &str, dirs: &BTreeSet<PathBuf>) -> Option<String> {
    dirs.iter()
        .find(|d| Path::new(path).starts_with(d))
        .map(|d| d.to_string_lossy().to_string())
}
fn c_return_oracle(files: &[&SourceFile]) -> BTreeMap<String, (String, usize, String)> {
    let mut found = BTreeMap::new();
    let mut clash = BTreeSet::new();
    for f in files {
        let line_starts = line_starts(&f.text);
        let base = f.path.file_name().unwrap_or_default().to_string_lossy();
        if !base.to_ascii_lowercase().contains("cohab")
            && !base.to_ascii_lowercase().contains("rust")
        {
            continue;
        }
        for m in C_FN.captures_iter(&f.text) {
            let start = m.get(0).unwrap().start();
            let line_start = f.text[..start].rfind('\n').map_or(0, |at| at + 1);
            let prefix = f.text[line_start..start].trim_start();
            if ["static", "typedef", "return", "else"].iter().any(|word| {
                m.get(1).is_some_and(|ty| ty.as_str().trim() == *word)
                    || prefix.strip_prefix(word).is_some_and(|tail| {
                        tail.is_empty() || tail.chars().next().is_some_and(char::is_whitespace)
                    })
            }) {
                continue;
            }
            let ret_ty = format!(
                "{}{}",
                &m[1],
                if !m.get(2).unwrap().as_str().is_empty() || !m.get(3).unwrap().as_str().is_empty()
                {
                    "*"
                } else {
                    ""
                }
            );
            let name = m[4].to_owned();
            let line = line_number(&line_starts, start);
            if found
                .get(&name)
                .is_some_and(|(_, _, old): &(String, usize, String)| old != &ret_ty)
            {
                clash.insert(name.clone());
            }
            found.entry(name).or_insert((
                f.path.to_string_lossy().replace('\\', "/"),
                line,
                ret_ty,
            ));
        }
    }
    for n in clash {
        found.remove(&n);
    }
    found
}
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    starts
}
fn line_number(starts: &[usize], at: usize) -> usize {
    starts.partition_point(|&start| start <= at)
}
fn compare_statics(owner: &str, facts: &Facts, ty: &mut Types, out: &mut Vec<String>) {
    for (sym, defs) in &facts.statics_def {
        let local = defs
            .iter()
            .filter(|(o, _, _)| o == owner)
            .collect::<Vec<_>>();
        if local.is_empty() {
            continue;
        }
        let shapes = local
            .iter()
            .filter_map(|(_, _, t)| {
                let (d, w) = resolve(t, ty, &mut vec![]);
                d.map(|d| (d, if d > 0 { Some(PTR.to_owned()) } else { w }))
            })
            .collect::<BTreeSet<_>>();
        if shapes.len() != 1 {
            continue;
        }
        let (dd, dw) = shapes.iter().next().unwrap();
        let Some(ow_base) = dw.clone() else {
            continue;
        };
        let (dfile, dty) = (&local[0].1, &local[0].2);
        for (path, line, t) in facts.statics_decl.get(sym).into_iter().flatten() {
            if !Path::new(path).starts_with(owner) {
                continue;
            }
            let (Some(cd), Some(mut cw)) = ({
                let x = resolve(t, ty, &mut vec![]);
                (x.0, x.1)
            }) else {
                continue;
            };
            if cd > 0 {
                cw = PTR.to_owned();
            }
            let mut ow = ow_base.clone();
            let pointer = cw == PTR || ow == PTR;
            let ap = arch_ptr(path);
            if cw == PTR && ap.is_some() {
                cw = ap.unwrap().to_string();
            }
            if ow == PTR && ap.is_some() {
                ow = ap.unwrap().to_string();
            }
            if !read_undefined(&ow, &cw) {
                continue;
            }
            let pointer = if pointer {
                " [pointer-sized: i386 differs]"
            } else {
                ""
            };
            out.push(format!("{path}:{line}: {sym}: static WIDTH decl `{t}` ({cw}) wider than def `{dty}` ({ow}){pointer} ({})",Path::new(dfile).file_name().unwrap_or_default().to_string_lossy()));
        }
        let _ = dd;
    }
}
/// A return-declaration site in `Facts::ret_decl`: its symbol and (path, line, type, ident).
type RetSite<'a> = (&'a String, &'a (String, usize, String, String));
/// `facts.ret_decl` split by owning crate, each list in ret_decl's own (symbol, site)
/// order, for the owners in `owners`. A site belongs to every owner its path starts with
/// (`ancestors` matches `Path::starts_with` component-wise), exactly as the per-crate
/// `starts_with` filter decided. That filter ran once per crate over every site in the
/// tree: 605 crates x all sites was 48 of the rule's ~95 s (2026-12-12).
fn ret_sites_by_owner<'a>(
    facts: &'a Facts,
    owners: &BTreeSet<&Path>,
) -> HashMap<PathBuf, Vec<RetSite<'a>>> {
    let mut by = HashMap::<PathBuf, Vec<RetSite<'a>>>::new();
    for (sym, sites) in &facts.ret_decl {
        for site in sites {
            for dir in Path::new(&site.0).ancestors() {
                if owners.contains(dir) {
                    by.entry(dir.to_path_buf()).or_default().push((sym, site));
                }
            }
        }
    }
    by
}
fn compare_returns(
    owner: &str,
    sites: &[RetSite<'_>],
    facts: &Facts,
    c_rets: &BTreeMap<String, (String, usize, String)>,
    crt_rdefs: Option<&BTreeMap<String, Vec<(String, String)>>>,
    ty: &mut Types,
    out: &mut Vec<String>,
) {
    const BOOLS: &[&str] = &["BOOL", "BOOLEAN", "bool", "WINBOOL", "u8", "UCHAR", "BYTE"];
    for &(sym, (path, line, rty, ident)) in sites {
        if rty.is_empty() || !facts.called.get(path).is_some_and(|s| s.contains(ident)) {
            continue;
        }
        let local = facts
            .ret_def
            .get(sym)
            .into_iter()
            .flatten()
            .filter(|(o, _, _)| o == owner)
            .collect::<Vec<_>>();
        let (dw, authority, dty) = if !local.is_empty() {
            let shapes = local
                .iter()
                .map(|(_, _, t)| c_width(t, ty))
                .collect::<BTreeSet<_>>();
            if shapes.len() != 1 {
                continue;
            }
            let Some(w) = shapes.iter().next().unwrap().clone() else {
                continue;
            };
            (
                w,
                format!(
                    "def `-> {}` ({})",
                    local[0].2,
                    Path::new(&local[0].1)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ),
                local[0].2.clone(),
            )
        } else if let Some((cf, cl, ct)) = c_rets.get(sym) {
            if ct == "void" || ct == "VOID" {
                continue;
            }
            let Some(w) = c_width(ct, ty) else {
                continue;
            };
            (
                w,
                format!(
                    "C `{ct}` ({}:{cl})",
                    Path::new(cf)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ),
                ct.clone(),
            )
        } else if let Some(sites) = crt_rdefs.and_then(|defs| defs.get(sym)) {
            let shapes = sites
                .iter()
                .map(|(_, ret)| {
                    if ret.is_empty() {
                        None
                    } else {
                        c_width(ret, ty)
                    }
                })
                .collect::<BTreeSet<_>>();
            if shapes.len() != 1 {
                continue; // disagreeing CRT definitions are not an authority
            }
            let Some(width) = shapes.iter().next().unwrap().clone() else {
                continue;
            };
            let (def_path, def_ty) = &sites[0];
            (
                width,
                format!(
                    "CRT def `-> {def_ty}` ({})",
                    Path::new(def_path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ),
                def_ty.clone(),
            )
        } else {
            continue;
        };
        let Some(mut cw) = c_width(rty, ty) else {
            continue;
        };
        let mut ow = dw.clone();
        let pointer = cw == PTR || ow == PTR;
        let ap = arch_ptr(path);
        if cw == PTR && ap.is_some() {
            cw = ap.unwrap().to_string();
        }
        if ow == PTR && ap.is_some() {
            ow = ap.unwrap().to_string();
        }
        if read_undefined(&ow, &cw) {
            out.push(format!("{path}:{line}: {sym}: RETURN WIDTH decl `-> {rty}` ({cw}) wider than {authority} ({ow}){}",if pointer{" [pointer-sized: i386 differs]"}else{""}));
        } else if bytes(&cw) < bytes(&ow)
            && (ow == PTR
                || bytes(&ow) >= 8
                || (bytes(&cw) == 1 && !BOOLS.contains(&norm(&dty).as_str())))
        {
            out.push(format!("{path}:{line}: {sym}: RETURN NARROWED decl `-> {rty}` ({cw}) drops bits of {authority} ({ow})"));
        }
    }
}

/// For each crate, the crates it is linked into one image with: some library an image takes
/// whole (`crate-type` staticlib, such as kernel-rust) or image package (`*-cargo`) depends on
/// both, directly or not. An image's package itself names few crates: CMake hands it the library.
fn linked_with(manifests: &[&SourceFile]) -> BTreeMap<PathBuf, BTreeSet<PathBuf>> {
    let path_re = crate::regexes::cached(r#"(?m)\bpath\s*=\s*"\.\./([A-Za-z0-9_./-]+)""#).unwrap();
    let mut deps = BTreeMap::<PathBuf, BTreeSet<PathBuf>>::new();
    let mut whole = BTreeSet::new();
    for m in manifests {
        let dir = m.path.parent().unwrap();
        let on = path_re.captures_iter(&m.text);
        let on = on
            .map(|c| dir.parent().unwrap_or(dir).join(&c[1]))
            .collect();
        deps.insert(dir.to_path_buf(), on);
        let image = dir.to_string_lossy().ends_with("-cargo");
        if image || m.text.contains("\"staticlib\"") || m.text.contains("\"cdylib\"") {
            whole.insert(dir.to_path_buf());
        }
    }
    let mut out = BTreeMap::<PathBuf, BTreeSet<PathBuf>>::new();
    for image in &whole {
        let mut all = BTreeSet::new();
        let mut todo = vec![image.clone()];
        while let Some(dir) = todo.pop() {
            if all.insert(dir.clone()) {
                todo.extend(deps.get(&dir).into_iter().flatten().cloned());
            }
        }
        for dir in &all {
            out.entry(dir.clone())
                .or_default()
                .extend(all.iter().cloned());
        }
    }
    out
}
/// The names some DLL exports (`@ stdcall Name(...)`, `12 cdecl -arch=i386 Name(...)`).
fn spec_exports<'a>(specs: impl Iterator<Item = &'a SourceFile>) -> BTreeSet<&'a str> {
    let line = crate::regexes::cached(
        r"(?m)^\s*(?:@|\d+)\s+(?:stdcall|cdecl|fastcall|varargs|thiscall)\s+(?:-\S+\s+)*([A-Za-z_]\w*)\s*\(",
    )
    .unwrap();
    specs
        .flat_map(|f| {
            line.captures_iter(&f.text)
                .map(|c| c.get(1).unwrap().as_str())
        })
        .collect()
}
/// A declaration against the Rust definition in ANOTHER crate of the same image, or else of a
/// DLL that exports the name. rustc checks neither: `PspClearCrossThreadFlag` returned nothing in ntoskrnl-rust, ps-rust declared it
/// `-> LONG` and tested the result, which was whatever the register held.
fn compare_linked_returns(
    manifests: &[&SourceFile],
    exported: &BTreeSet<&str>,
    crate_dirs: &BTreeSet<PathBuf>,
    facts: &Facts,
    ty: &mut Types,
    out: &mut Vec<String>,
) {
    let linked = linked_with(manifests);
    let crate_of = |path: &str| {
        let dir = Path::new(path)
            .ancestors()
            .find(|d| crate_dirs.contains(*d));
        dir.map(Path::to_path_buf)
    };
    let by_crate = |of: &BTreeMap<String, BTreeSet<String>>| {
        let mut all = BTreeMap::<PathBuf, BTreeSet<String>>::new();
        for (path, names) in of {
            if let Some(dir) = crate_of(path) {
                all.entry(dir).or_default().extend(names.iter().cloned());
            }
        }
        all
    };
    let (called, read) = (by_crate(&facts.called), by_crate(&facts.read));
    for (sym, sites) in &facts.ret_decl {
        let Some(defs) = facts.ret_def.get(sym) else {
            continue;
        };
        for (path, line, rty, ident) in sites {
            let Some(owner) = crate_of(path) else {
                continue;
            };
            // `-> !` on a function that never returns is right, whatever its definition says.
            if matches!(rty.as_str(), "" | "()" | "!")
                || !called.get(&owner).is_some_and(|c| c.contains(ident))
            {
                continue;
            }
            if defs.iter().any(|(o, _, _)| Path::new(o) == owner) {
                continue; // compare_returns has the crate's own definition
            }
            let near = linked.get(&owner);
            let mut near = defs
                .iter()
                .filter(|(o, _, _)| near.is_some_and(|n| n.contains(Path::new(o))))
                .collect::<Vec<_>>();
            let is_read = read.get(&owner).is_some_and(|c| c.contains(ident));
            // Across DLLs only where it does harm: the generated type islands declare many
            // results after newer Windows headers, and no caller reads them.
            if near.is_empty() && is_read && exported.contains(sym.as_str()) {
                near.extend(defs);
            }
            let defs = near;
            let used = if is_read {
                "result read"
            } else {
                "result not read"
            };
            let widths = defs
                .iter()
                .map(|(_, _, t)| if t.is_empty() { None } else { c_width(t, ty) })
                .collect::<BTreeSet<_>>();
            let (Some((_, at, dty)), 1) = (defs.first(), widths.len()) else {
                continue;
            };
            if dty.is_empty() {
                out.push(format!("{path}:{line}: {sym}: RETURN OF NOTHING decl `-> {rty}`, but {at} returns nothing [{used}]"));
                continue;
            }
            let (Some(mut cw), Some(mut dw)) =
                (c_width(rty, ty), widths.into_iter().next().flatten())
            else {
                continue;
            };
            let ptr = if facts.only_32.contains(&(path.clone(), *line)) {
                Some(4)
            } else {
                arch_ptr(path)
            };
            if let Some(ptr) = ptr {
                for w in [&mut cw, &mut dw] {
                    if w == PTR {
                        *w = ptr.to_string();
                    }
                }
            }
            if read_undefined(&dw, &cw) {
                out.push(format!("{path}:{line}: {sym}: LINKED RETURN WIDTH decl `-> {rty}` ({cw}) wider than `-> {dty}` ({dw}) in {at} [{used}]"));
            }
        }
    }
}

impl Rule for ExternDeclDrift {
    fn name(&self) -> &'static str {
        "scan_extern_decl_drift"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        SOURCES
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let manifests = c
            .sources("drift_manifests")
            .filter(|f| f.path.file_name().is_some_and(|n| n == "Cargo.toml"))
            .collect::<Vec<_>>();
        let crate_dirs = manifests
            .iter()
            .map(|m| m.path.parent().unwrap().to_path_buf())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().ends_with("-rust"))
            })
            .collect::<BTreeSet<_>>();
        let mut sys_deps = BTreeMap::<PathBuf, BTreeSet<PathBuf>>::new();
        for m in &manifests {
            let dir = m.path.parent().unwrap();
            if !dir
                .file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with("-rust"))
            {
                continue;
            }
            let deps = crate::regexes::cached(r"(?m)^\s*([A-Za-z0-9_-]+)\s*=")
                .unwrap()
                .captures_iter(&m.text)
                .map(|x| x[1].to_owned())
                .filter(|n| n.ends_with("-sys"))
                .filter_map(|n| {
                    let p = dir.parent()?.join(n).join("src");
                    c.files.iter().any(|f| f.path.starts_with(&p)).then_some(p)
                })
                .collect();
            sys_deps.insert(dir.join("src"), deps);
        }
        let mut islands = BTreeMap::<PathBuf, BTreeMap<String, Vec<(usize, Sig, String)>>>::new();
        // Resolve each bindgen file's first sys-crate owner once. Iteration order
        // matches the legacy BTreeMap flatten/find selection exactly.
        let files = c
            .sources("drift_rust")
            .filter(|f| f.path.extension().is_some_and(|e| e == "rs"))
            .filter(|f| !f.declares_generic_externs())
            .collect::<Vec<_>>();
        // Each file is independent during AST fact extraction. A pool of at most 8
        // threads caps concurrent large bindgen parses (memory), as the 8 fixed
        // chunks did; the order-preserving parallel collect keeps the original source
        // iteration order for every Vec-valued fact. Fixed chunks of 1,252 files
        // balanced badly: the chunk holding the multi-MB bindgen/types files ran
        // alone at the end (26.6 s of extraction, 2026-12-12).
        let pool = crate::width::pool(8).build().map_err(|e| e.to_string())?;
        // What the file's own text doesn't tell: the crate that owns it, or that it is an
        // island, whose declarations count for the crates that depend on it.
        const ISLAND: &str = "island";
        let mut island_of = HashMap::new();
        let inputs: Vec<_> = files
            .iter()
            .enumerate()
            .map(|(at, f)| {
                let owner = f.path.ancestors().find(|d| crate_dirs.contains(*d));
                let bindgen = f
                    .path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().contains("bindgen"));
                let input = match owner {
                    Some(dir) => format!("owner {}", dir.to_string_lossy()),
                    None if bindgen => {
                        let mut sys = sys_deps.values().flatten();
                        match sys.find(|d| f.path.starts_with(d)) {
                            Some(dir) => {
                                island_of.insert(at, dir.clone());
                                ISLAND.to_owned()
                            }
                            None => String::new(),
                        }
                    }
                    None => String::new(),
                };
                (*f, input)
            })
            .collect();
        let extracted = pool.install(|| {
            crate::file_local::each(
                c.file_facts.get(),
                "extern-decl-drift-v1",
                &inputs,
                |f, input| {
                    let owner = input.strip_prefix("owner ");
                    let mut facts = Facts::default();
                    let island = (input == ISLAND).then_some(ISLAND);
                    let tree = f.rust_tree()?;
                    file_facts(f, &tree, owner.or(island), &mut facts)?;
                    Ok(match island {
                        Some(_) => island_facts(facts),
                        None => facts,
                    })
                },
                Facts::record,
                Facts::from_record,
            )
        })?;
        let mut facts = Facts::default();
        for (at, mut local) in extracted.into_iter().enumerate() {
            if let Some(dir) = island_of.remove(&at) {
                let entry = islands.entry(dir).or_default();
                for (name, rows) in std::mem::take(&mut local.decls) {
                    entry
                        .entry(name)
                        .or_default()
                        .extend(rows.into_iter().map(|(_, ln, sig, _, id)| (ln, sig, id)));
                }
            }
            merge_facts(&mut facts, local);
        }
        const CRT_CRATES: &[&str] = &["ucrt-rust", "msvcrt-crt-rust"];
        let crt_dirs = crate_dirs
            .iter()
            .filter(|dir| {
                dir.file_name()
                    .is_some_and(|n| CRT_CRATES.contains(&n.to_string_lossy().as_ref()))
            })
            .cloned()
            .collect::<BTreeSet<_>>();
        let key_re = crate::regexes::cached(r"(?m)^\s*([A-Za-z0-9_-]+)\s*=").unwrap();
        let kernel_dirs = manifests
            .iter()
            .filter_map(|m| {
                let dir = m.path.parent()?;
                (crate_dirs.contains(dir)
                    && key_re
                        .captures_iter(&m.text)
                        .any(|cap| &cap[1] == "ntkrnl-sys"))
                .then(|| dir.to_owned())
            })
            .collect::<BTreeSet<_>>();
        let mut crt_rdefs = BTreeMap::<String, Vec<(String, String)>>::new();
        for (sym, defs) in &facts.ret_def {
            for (owner, path, ret) in defs {
                if crt_dirs.contains(Path::new(owner)) {
                    crt_rdefs
                        .entry(sym.clone())
                        .or_default()
                        .push((path.clone(), ret.clone()));
                }
            }
        }
        let mut types = Types {
            aliases: facts.aliases.clone(),
            aggregates: facts.aggregates.clone(),
            cache: BTreeMap::new(),
        };
        let mut out = Vec::<String>::new();
        let cfiles = c
            .sources("drift_c")
            .filter(|f| f.path.extension().is_some_and(|e| e == "c"))
            .collect::<Vec<_>>();
        let c_rets = c_return_oracle(&cfiles);
        let owners = sys_deps
            .keys()
            .map(|src| src.parent().unwrap_or(src))
            .collect::<BTreeSet<_>>();
        let ret_sites = ret_sites_by_owner(&facts, &owners);
        // Which symbols each crate declares; the others need no comparison there. Working out
        // every island symbol for each of 600 crates took 10 s of the rule (2026-12-28).
        let mut declared = HashMap::<&Path, BTreeSet<&str>>::new();
        for (sym, sites) in &facts.decls {
            for (path, ..) in sites {
                for dir in Path::new(path).ancestors() {
                    declared.entry(dir).or_default().insert(sym);
                }
            }
        }
        for (crate_src, deps) in &sys_deps {
            let crate_owner = crate_src.parent().unwrap_or(crate_src).to_string_lossy();
            let owner_path = crate_src.parent().unwrap_or(crate_src);
            let use_crt = !kernel_dirs.contains(owner_path) && !crt_dirs.contains(owner_path);
            compare_statics(&crate_owner, &facts, &mut types, &mut out);
            compare_returns(
                &crate_owner,
                ret_sites.get(owner_path).map_or(&[][..], Vec::as_slice),
                &facts,
                &c_rets,
                use_crt.then_some(&crt_rdefs),
                &mut types,
                &mut out,
            );
            let Some(here) = declared.get(crate_src.as_path()) else {
                continue;
            };
            let mut oracle =
                BTreeMap::<String, (Vec<(Option<usize>, Option<String>)>, Vec<String>)>::new();
            let mut all_sites = BTreeMap::<String, Vec<&(usize, Sig, String)>>::new();
            for dep in deps {
                let sites = islands.get(dep).into_iter().flatten();
                for (sym, sites) in sites.filter(|(sym, _)| here.contains(sym.as_str())) {
                    all_sites.entry(sym.clone()).or_default().extend(sites);
                }
            }
            for (sym, sites) in all_sites {
                let mut shapes = BTreeSet::new();
                let mut pick = None;
                let mut valid = true;
                for (_line, s, _ident) in sites {
                    if s.variadic {
                        valid = false;
                        break;
                    }
                    let shape = s
                        .params
                        .iter()
                        .map(|t| resolve(t, &mut types, &mut vec![]))
                        .collect::<Vec<_>>();
                    shapes.insert(shape.clone());
                    pick = Some((shape, s.params.clone()));
                }
                if valid && shapes.len() == 1 {
                    if let Some(p) = pick {
                        oracle.insert(sym, p);
                    }
                }
            }
            for (sym, (shapes, params)) in oracle {
                if facts.defs.get(&sym).is_some_and(|defs| {
                    defs.iter()
                        .any(|(def_owner, _, _, _)| def_owner == crate_owner.as_ref())
                }) {
                    continue;
                }
                for (path, line, s, var, ident) in facts.decls.get(&sym).into_iter().flatten() {
                    if !Path::new(path).starts_with(crate_src)
                        || *var
                        || !facts.called.get(path).is_some_and(|x| x.contains(ident))
                    {
                        continue;
                    }
                    compare(
                        c, &mut types, &mut out, &sym, path, *line, s, &params, &shapes, "bindgen",
                    );
                }
            }
            for &sym in here {
                let Some(defs) = facts.defs.get(sym) else {
                    continue;
                };
                // Python's per-crate `defs[name] = ...` keeps the last
                // definition encountered for a symbol. Match that authority
                // selection instead of treating every duplicate as independent.
                let Some((_, dpath, ds, dr)) = defs
                    .iter()
                    .rev()
                    .find(|(def_owner, _, _, _)| def_owner == crate_owner.as_ref())
                else {
                    continue;
                };
                for (path, line, s, var, ident) in facts.decls.get(sym).into_iter().flatten() {
                    if !Path::new(path).starts_with(crate_src)
                        || *var
                        || ds.variadic
                        || !facts.called.get(path).is_some_and(|x| x.contains(ident))
                    {
                        continue;
                    }
                    if ds.params.len() != s.params.len() {
                        out.push(format!(
                            "{path}:{line}: {sym}: ARITY decl {} vs def {} ({})",
                            s.params.len(),
                            ds.params.len(),
                            Path::new(dpath).file_name().unwrap().to_string_lossy()
                        ));
                        continue;
                    }
                    for (i, (ct, dt)) in s.params.iter().zip(&ds.params).enumerate() {
                        let (cd, mut cw) = resolve(ct, &mut types, &mut vec![]);
                        let (dd, mut dw) = resolve(dt, &mut types, &mut vec![]);
                        let ptr = arch_ptr(path);
                        if let Some(ptr) = ptr {
                            if cw.as_deref() == Some(PTR) {
                                cw = Some(ptr.to_string());
                            }
                            if dw.as_deref() == Some(PTR) {
                                dw = Some(ptr.to_string());
                            }
                        }
                        if let Some(m) = compare_param(
                            &sym,
                            i,
                            ct,
                            dt,
                            cd,
                            cw,
                            dd,
                            dw,
                            "def",
                            Some(
                                Path::new(dpath)
                                    .file_name()
                                    .unwrap()
                                    .to_string_lossy()
                                    .as_ref(),
                            ),
                        ) {
                            out.push(format!("{path}:{line}: {m}"));
                        }
                    }
                    let _ = dr;
                }
            }
        }
        let exported = spec_exports(c.sources("drift_specs"));
        compare_linked_returns(
            &manifests,
            &exported,
            &crate_dirs,
            &facts,
            &mut types,
            &mut out,
        );
        out.sort();
        out.dedup();
        Ok(out)
    }
}
fn compare_param(
    sym: &str,
    i: usize,
    ct: &str,
    ot: &str,
    cd: Option<usize>,
    cw: Option<String>,
    od: Option<usize>,
    ow: Option<String>,
    oracle: &str,
    file: Option<&str>,
) -> Option<String> {
    let (Some(cd), Some(od)) = (cd, od) else {
        return None;
    };
    let shallow_w = if cd < od {
        cw.as_deref()
    } else {
        ow.as_deref()
    };
    if cd.abs_diff(od) == 1 && shallow_w == Some(PTR) {
        return None;
    }
    if cd != od {
        if cd.abs_diff(od) == 1
            && if cd < od {
                cw.as_deref()
            } else {
                ow.as_deref()
            } == Some(PTR)
        {
            return None;
        }
        return Some(format!(
            "{sym}: param {i} decl `{ct}` (*{cd}) vs {oracle} `{ot}` (*{od}){}",
            file.map_or(String::new(), |x| format!(" ({x})"))
        ));
    }
    let (Some(cw), Some(ow)) = (cw, ow) else {
        return None;
    };
    let bytes = |w: &str| if w == PTR { 8 } else { w.parse().unwrap_or(0) };
    if cw == ow || (cd == 0 && bytes(&ow) <= bytes(&cw)) {
        return None;
    }
    Some(format!(
        "{sym}: param {i} WIDTH decl `{ct}` ({cw}) vs {oracle} `{ot}` ({ow}){}",
        file.map_or(String::new(), |x| format!(" ({x})"))
    ))
}
fn compare(
    c: &Corpus,
    ty: &mut Types,
    out: &mut Vec<String>,
    sym: &str,
    path: &str,
    line: usize,
    s: &Sig,
    params: &[String],
    shapes: &[(Option<usize>, Option<String>)],
    oracle: &str,
) {
    if s.params.len() != shapes.len() {
        out.push(format!(
            "{path}:{line}: {sym}: ARITY decl {} vs {oracle} {}",
            s.params.len(),
            shapes.len()
        ));
        return;
    }
    let ptr = arch_ptr(path);
    for (i, (ct, (od, ow))) in s.params.iter().zip(shapes).enumerate() {
        let (cd, mut cw) = resolve(ct, ty, &mut vec![]);
        let mut ow = ow.clone();
        let pointer_sized = cw.as_deref() == Some(PTR) || ow.as_deref() == Some(PTR);
        if let Some(ptr) = ptr {
            if cw.as_deref() == Some(PTR) {
                cw = Some(ptr.to_string());
            }
            if ow.as_deref() == Some(PTR) {
                ow = Some(ptr.to_string());
            }
        }
        let msg = compare_param(sym, i, ct, &params[i], cd, cw, *od, ow, oracle, None);
        if let Some(m) = msg {
            let _ = pointer_sized;
            out.push(format!("{path}:{line}: {m}"));
        }
    }
    let _ = c;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_attributes_keep_nearest_link_name_and_foreign_context() {
        let src = r#"#[no_mangle]
#[export_name = "exported"]
fn outer() {}
extern "C" {
    #[link_name = "older"]
    #[link_name = "nearer"]
    fn probe();
    static VALUE: u32;
}"#;
        let tree = crate::syntax::parse(src).unwrap();
        let attrs = sibling_attrs(tree.root_node(), src);
        let mut nodes = Vec::new();
        walk(tree.root_node(), &mut nodes);
        let signature = nodes
            .iter()
            .find(|n| n.kind() == "function_signature_item")
            .unwrap();
        let facts = &attrs[&signature.id()];
        assert!(facts.foreign);
        assert_eq!(facts.linkname.as_deref(), Some("nearer"));
        let outer = nodes.iter().find(|n| n.kind() == "function_item").unwrap();
        let facts = &attrs[&outer.id()];
        assert!(!facts.foreign);
        assert!(facts.exported);
        assert_eq!(facts.linkname.as_deref(), Some("exported"));
        let value = nodes.iter().find(|n| n.kind() == "static_item").unwrap();
        let facts = &attrs[&value.id()];
        assert!(facts.foreign);
        assert!(facts.linkname.is_none());
        assert!(!facts.exported);
    }

    #[test]
    fn indexed_c_lines_match_prefix_counting_at_boundaries() {
        let src = "first\nsecond\n\nlast";
        let starts = line_starts(src);
        for at in [0, 5, 6, 12, 13, src.len()] {
            let old = src[..at].bytes().filter(|b| *b == b'\n').count() + 1;
            assert_eq!(line_number(&starts, at), old);
        }
    }

    fn run(items: &[(&str, &str)]) -> Vec<String> {
        let files = items
            .iter()
            .map(|(p, s)| SourceFile::new((*p).into(), (*s).into()))
            .collect();
        ExternDeclDrift
            .run(&Corpus::new(PathBuf::from("/repo"), files))
            .unwrap()
    }
    fn fixture(dep: bool, decl: &str, call: &str) -> Vec<(String, String)> {
        let dep_line = if dep {
            "bar-sys = { path = \"../bar-sys\" }\n"
        } else {
            ""
        };
        vec![
            ("bar-sys/Cargo.toml".into(), "[package]\nname = \"bar-sys\"\n".into()),
            ("bar-sys/src/bindgen_i386.rs".into(), "pub type SIZE_T = usize;\npub type ULONG = u32;\nextern \"C\" {\n pub fn ExAllocatePoolWithTag(PoolType: ULONG, NumberOfBytes: SIZE_T) -> *mut u8;\n}\n".into()),
            ("foo-rust/Cargo.toml".into(), format!("[package]\nname = \"foo-rust\"\n[dependencies]\n{dep_line}")),
            ("foo-rust/src/lib.rs".into(), format!("pub type SIZE_T = usize;\npub type ULONG = u32;\nextern \"C\" {{\n {decl}\n}}\npub unsafe fn go() {{ {call} }}\n")),
        ]
    }
    fn run_owned(items: Vec<(String, String)>) -> Vec<String> {
        let refs = items
            .iter()
            .map(|(p, s)| (p.as_str(), s.as_str()))
            .collect::<Vec<_>>();
        run(&refs)
    }

    /// ps-rust calls what ntoskrnl-rust defines; `image` says whether one package links both.
    fn two_crates(image: bool, def: &str, decl: &str, call: &str) -> Vec<String> {
        let both =
            "ps-rust = { path = \"../ps-rust\" }\nkernel-rust = { path = \"../kernel-rust\" }\n";
        run_owned(vec![
            ("ntoskrnl-cargo/Cargo.toml".into(), "[package]\n".into()),
            (
                "all-rust/Cargo.toml".into(),
                format!(
                    "[lib]\ncrate-type = [\"staticlib\"]\n[dependencies]\n{}",
                    if image { both } else { "" }
                ),
            ),
            (
                "kernel-rust/Cargo.toml".into(),
                "[dependencies]\nntoskrnl-rust = { path = \"../ntoskrnl-rust\" }\n".into(),
            ),
            ("ntoskrnl-rust/Cargo.toml".into(), "[package]\n".into()),
            ("ps-rust/Cargo.toml".into(), "[package]\n".into()),
            (
                "ntoskrnl-rust/src/a.rs".into(),
                format!(
                    "#[no_mangle]\npub unsafe extern \"C\" fn Flag(t: u32) {def} {{ loop {{}} }}\n"
                ),
            ),
            (
                "ps-rust/src/ffi.rs".into(),
                format!("pub type BOOL = i32;\nextern \"C\" {{ pub fn Flag(t: u32) {decl}; }}\n"),
            ),
            (
                "ps-rust/src/b.rs".into(),
                format!("use crate::ffi::*;\npub unsafe fn go() -> bool {{ {call} }}\n"),
            ),
        ])
    }
    #[test]
    fn a_result_from_a_function_that_returns_nothing_is_reported_across_crates() {
        let got = two_crates(true, "", "-> i32", "Flag(1) != 0");
        assert_eq!(got, ["ps-rust/src/ffi.rs:2: Flag: RETURN OF NOTHING decl `-> i32`, but ntoskrnl-rust/src/a.rs returns nothing [result read]"]);
        for dropped in [
            "Flag(1); true",
            "unsafe { Flag(1) }; true",
            "let _ = Flag(1); true",
            "unsafe { Flag(1); } true",
        ] {
            let got = two_crates(true, "", "-> i32", dropped);
            assert!(
                got.len() == 1 && got[0].ends_with("[result not read]"),
                "{dropped}: {got:?}"
            );
        }
        for read in [
            "let x = unsafe { Flag(1) }; x != 0",
            "if Flag(1) == 0 { return true } false",
            "Flag(1); Flag(2) == 1",
        ] {
            assert!(
                two_crates(true, "", "-> i32", read)[0].ends_with("[result read]"),
                "{read}"
            );
        }
        assert!(
            two_crates(false, "", "-> i32", "Flag(1) != 0").is_empty(),
            "never in one image"
        );
        assert!(
            two_crates(true, "", "", "Flag(1); true").is_empty(),
            "both return nothing"
        );
        assert!(two_crates(true, "-> i32", "-> i32", "Flag(1) != 0").is_empty());
        assert!(
            two_crates(true, "-> i32", "", "Flag(1); true").is_empty(),
            "a result nobody asked for"
        );
    }
    #[test]
    fn a_result_from_another_dll_is_checked_when_that_dll_exports_the_name() {
        let tree = |spec: &str| {
            run_owned(vec![
                ("gdi32-rust/Cargo.toml".into(), "[package]\n".into()),
                ("user32-rust/Cargo.toml".into(), "[package]\n".into()),
                ("gdi32-rust/src/a.rs".into(), "#[no_mangle]\npub extern \"C\" fn Setup() {}\n".into()),
                ("user32-rust/src/b.rs".into(), "extern \"C\" { fn Setup() -> i32; }\nfn go() -> bool { unsafe { Setup() != 0 } }\n".into()),
                ("win32ss/gdi32.spec".into(), spec.into()),
            ])
        };
        for spec in ["@ stdcall Setup()\n", "12 cdecl -arch=i386 Setup()"] {
            let got = tree(spec);
            assert!(
                got.len() == 1 && got[0].contains("RETURN OF NOTHING"),
                "{spec}: {got:?}"
            );
        }
        assert!(
            tree("@ stdcall SetupOther()\n@ stub Setup\n").is_empty(),
            "two programs, one name"
        );
    }
    #[test]
    fn a_pointer_sized_result_is_checked_only_where_the_declaration_holds() {
        let tree = |attr: &str, block: &str| {
            run_owned(vec![
                ("user32-rust/Cargo.toml".into(), "[package]\n".into()),
                ("rapps-rust/Cargo.toml".into(), "[package]\n".into()),
                ("user32-rust/src/a.rs".into(), "#[no_mangle]\npub extern \"C\" fn GetLong() -> i32 { 0 }\n".into()),
                ("rapps-rust/src/b.rs".into(), format!("{block}\nextern \"C\" {{\n    {attr}\n    fn GetLongPtr() -> isize;\n}}\nfn go() -> isize {{ unsafe {{ GetLongPtr() }} }}\n")),
                ("user32.spec".into(), "@ stdcall GetLong()\n".into()),
            ])
        };
        let named = "#[link_name = \"GetLong\"]";
        let got = tree(named, "");
        assert!(
            got.len() == 1 && got[0].contains("GetLong: LINKED RETURN WIDTH"),
            "{got:?}"
        );
        assert_eq!(tree(named, "#[cfg(not(target_arch = \"x86\"))]").len(), 1);
        assert!(tree(
            "#[cfg_attr(target_arch = \"x86\", link_name = \"GetLong\")]",
            ""
        )
        .is_empty());
        assert!(tree(named, "#[cfg(target_pointer_width = \"32\")]").is_empty());
    }
    #[test]
    fn a_byte_declared_as_a_bool_is_reported_across_crates() {
        let got = two_crates(true, "-> u8", "-> BOOL", "Flag(1) != 0");
        assert!(
            got.len() == 1
                && got[0].contains("LINKED RETURN WIDTH decl `-> BOOL` (4) wider than `-> u8` (1)"),
            "{got:?}"
        );
        assert!(two_crates(true, "-> u8", "-> u8", "Flag(1) != 0").is_empty());
    }
    #[test]
    fn substrate_width_drift_requires_dependency_and_call() {
        let bad = "fn ExAllocatePoolWithTag(PoolType: ULONG, NumberOfBytes: u32) -> *mut u8;";
        let call = "ExAllocatePoolWithTag(0, 8);";
        let got = run_owned(fixture(true, bad, call));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("ExAllocatePoolWithTag: param 1 WIDTH"));
        assert!(run_owned(fixture(
            true,
            "fn ExAllocatePoolWithTag(PoolType: ULONG, NumberOfBytes: SIZE_T) -> *mut u8;",
            call
        ))
        .is_empty());
        assert!(run_owned(fixture(false, bad, call)).is_empty());
        assert!(run_owned(fixture(true, bad, "")).is_empty());
    }

    #[test]
    fn arch_pointer_width_resolves_inside_arch_module() {
        let bad = "fn ExAllocatePoolWithTag(PoolType: ULONG, NumberOfBytes: u32) -> *mut u8;";
        let mut items = fixture(true, bad, "ExAllocatePoolWithTag(0, 8);");
        let src = items
            .iter_mut()
            .find(|(p, _)| p == "foo-rust/src/lib.rs")
            .unwrap();
        src.0 = "foo-rust/src/i386/lib.rs".into();
        assert!(run_owned(items).is_empty());
    }

    #[test]
    fn static_and_c_return_widths_are_reported_but_matching_width_is_clean() {
        let items = [
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            (
                "foo-rust/src/lib.rs",
                "pub type ULONG = u32;\npub type BOOLEAN = u8;\n#[no_mangle]\npub static mut Flag: BOOLEAN = 0;\nextern \"C\" { static Flag: ULONG; }\n",
            ),
            (
                "drv/rust_cohab.c",
                "UCHAR FatIndexBitSize(PBIOS_PARAMETER_BLOCK B){ return __c_FatIndexBitSize(B); }\n",
            ),
        ];
        let got = run(&items);
        assert!(
            got.iter().any(|x| x.contains("Flag: static WIDTH")),
            "{got:?}"
        );
    }

    #[test]
    fn per_arch_static_definitions_that_disagree_are_not_an_oracle() {
        let got = run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            ("foo-rust/src/lib.rs", "pub type ULONG = u32;\n#[no_mangle]\npub static mut Probe: ULONG = 0;\n#[no_mangle]\npub static mut Probe: usize = 0;\nextern \"C\" { static Probe: usize; }\n"),
        ]);
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn c_return_width_is_reported_and_matching_width_is_clean() {
        let c =
            "UCHAR FatIndexBitSize(PBIOS_PARAMETER_BLOCK B){ return __c_FatIndexBitSize(B); }\n";
        let decl = "extern \"C\" { fn FatIndexBitSize(b: *const u8) -> u32; }\npub unsafe fn go() { FatIndexBitSize(core::ptr::null()); }\n";
        let got = run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            ("foo-rust/src/lib.rs", decl),
            ("drv/rust_cohab.c", c),
        ]);
        assert!(
            got.iter().any(|x| x
                .contains("FatIndexBitSize: RETURN WIDTH decl `-> u32` (4) wider than C `UCHAR`")),
            "{got:?}"
        );
        let clean = decl.replace("-> u32", "-> u8");
        assert!(run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            ("foo-rust/src/lib.rs", &clean),
            ("drv/rust_cohab.c", c),
        ])
        .is_empty());
    }

    #[test]
    fn c_int_return_narrowed_to_byte_is_reported() {
        let got = run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n[dependencies]\nntdll-sys = { path = \"../ntdll-sys\" }\n"),
            ("foo-rust/src/lib.rs", "extern \"C\" { fn IsEqualGUID(a: *const u8, b: *const u8) -> u8; }\npub unsafe fn go() { IsEqualGUID(core::ptr::null(), core::ptr::null()); }\n"),
            ("ntdll-sys/src/bindgen.rs", "pub type ULONG = u32;\n"),
            ("drv/rust_cohab_stub.c", "int __stdcall IsEqualGUID(const void *a, const void *b) { return 1; }\n"),
        ]);
        assert!(
            got.iter()
                .any(|x| x.contains("IsEqualGUID: RETURN NARROWED")),
            "{got:?}"
        );
    }

    #[test]
    fn real_mlang_is_equal_guid_fixture() {
        let rust = include_str!("../../../../sdk/lib/rust/mlang-rust/src/mlang/mlang.rs");
        let c = include_str!("../../../../dll/win32/mlang/rust_cohab_stub.c");
        let manifest = include_str!("../../../../sdk/lib/rust/mlang-rust/Cargo.toml");
        let got = run(&[
            ("sdk/lib/rust/mlang-rust/Cargo.toml", manifest),
            ("sdk/lib/rust/mlang-rust/src/mlang/mlang.rs", rust),
            (
                "sdk/lib/rust/ntdll-sys/src/bindgen.rs",
                "pub type ULONG = u32;\n",
            ),
            (
                "sdk/lib/rust/other-rust/Cargo.toml",
                "[package]\nname = \"other-rust\"\n[dependencies]\nntdll-sys = { path = \"../ntdll-sys\" }\n",
            ),
            (
                "sdk/lib/rust/other-rust/src/lib.rs",
                "#[no_mangle]\npub extern \"C\" fn IsEqualGUID(a: *const u8, b: *const u8) -> bool { true }\n",
            ),
            ("dll/win32/mlang/rust_cohab_stub.c", c),
        ]);
        // The declaration's line, read from the file: any edit above it moves it.
        let line = 1 + rust
            .lines()
            .position(|l| l.contains("fn IsEqualGUID("))
            .expect("mlang.rs declares IsEqualGUID");
        let want = format!("mlang.rs:{line}: IsEqualGUID: RETURN NARROWED");
        assert!(got.iter().any(|x| x.contains(&want)), "{got:?}");
    }

    #[test]
    fn declaration_nolint_suppresses_only_that_declaration() {
        let decl = "extern \"C\" { fn Hit() -> ULONG; } // nolint: decl-drift (reviewed)\n";
        let source = "pub type ULONG = u32;\n#[no_mangle]\npub extern \"C\" fn Hit() -> u8 { 1 }\n"
            .to_owned()
            + decl
            + "pub unsafe fn go() { Hit(); }\n";
        let got = run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            ("foo-rust/src/lib.rs", &source),
        ]);
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn rust_definition_width_and_arity_are_checked_only_for_called_declarations() {
        let good = "#[no_mangle]\npub extern \"C\" fn Hit() -> u8 { 1 }\nextern \"C\" { fn Hit() -> ULONG; }\npub unsafe fn go() { Hit(); }\n";
        let got = run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            ("foo-rust/src/lib.rs", good),
        ]);
        assert!(got.iter().any(|x|x.contains("Hit: RETURN WIDTH decl `-> ULONG` (4) wider than def `-> u8`")),"{got:?}");
        let uncalled = good.replace("Hit();", "");
        assert!(run(&[
            ("foo-rust/Cargo.toml", "[package]\nname = \"foo-rust\"\n"),
            ("foo-rust/src/lib.rs", &uncalled)
        ])
        .is_empty());
    }

    fn crt_tree(kernel: bool, ret: &str) -> Vec<(String, String)> {
        let mut items = vec![
            (
                "ucrt-rust/Cargo.toml".into(),
                "[package]\nname = \"ucrt-rust\"\n".into(),
            ),
            (
                "ucrt-rust/src/lib.rs".into(),
                "#[no_mangle]\npub unsafe extern \"C\" fn towupper(c: u16) -> u16 { c }\n"
                    .into(),
            ),
            (
                "find-rust/Cargo.toml".into(),
                format!(
                    "[package]\nname = \"find-rust\"\n\n[dependencies]\n{}",
                    if kernel {
                        "ntkrnl-sys = { path = \"../ntkrnl-sys\" }\n"
                    } else {
                        ""
                    }
                ),
            ),
            (
                "find-rust/src/lib.rs".into(),
                format!(
                    "pub type c_int = i32;\nextern \"C\" {{ fn towupper(c: c_int) -> {ret}; }}\npub unsafe fn go() {{ towupper(97); }}\n"
                ),
            ),
        ];
        if kernel {
            // The scanner uses the manifest key to identify kernel crates; this
            // fixture mirrors that even though the dependency source is absent.
            items.push((
                "ntkrnl-sys/Cargo.toml".into(),
                "[package]\nname = \"ntkrnl-sys\"\n".into(),
            ));
        }
        items
    }

    #[test]
    fn crt_import_wider_than_definition_uses_crt_return_authority() {
        let got = run_owned(crt_tree(false, "c_int"));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains(
            "towupper: RETURN WIDTH decl `-> c_int` (4) wider than CRT def `-> u16` (lib.rs)"
        ));
    }

    #[test]
    fn crt_authority_skips_kernel_crates_and_matching_user_return_widths() {
        assert!(run_owned(crt_tree(true, "c_int")).is_empty());
        assert!(run_owned(crt_tree(false, "u16")).is_empty());
    }
    #[test]
    fn an_island_keeps_aliases_aggregates_and_declarations_only() {
        let src = r#"
pub type Handle = usize;
pub struct Token;
extern "C" {
    fn IslandCall(value: Handle);
    static EXTERNAL: Handle;
}
#[no_mangle]
pub extern "C" fn ExportedDefinition() -> u8 { 1 }
pub unsafe fn caller() { IslandCall(0); }
"#;
        let file = SourceFile::new("ntdll-sys/src/bindgen.rs".into(), src.into());
        let tree = file.rust_tree().unwrap();
        let mut extracted = Facts::default();
        file_facts(&file, &tree, Some("island"), &mut extracted).unwrap();

        // Verify the fixture really exercises facts that the split must discard.
        assert!(extracted.called.contains_key("ntdll-sys/src/bindgen.rs"));
        assert!(extracted.statics_decl.contains_key("EXTERNAL"));
        assert!(extracted.defs.contains_key("ExportedDefinition"));
        assert!(extracted.ret_def.contains_key("ExportedDefinition"));

        let island = island_facts(extracted);
        assert_eq!(island.aliases["Handle"], BTreeSet::from(["usize".into()]));
        assert!(island.aggregates.contains("Token"));
        assert!(island.decls.contains_key("IslandCall"));
        assert!(island.called.is_empty());
        assert!(island.statics_decl.is_empty());
        assert!(island.defs.is_empty());
        assert!(island.ret_def.is_empty());
    }
}
