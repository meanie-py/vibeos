//! Detect leaked Ob object references on early exits.
use crate::{Corpus, Rule, SourceFile};
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};
use tree_sitter::{Node, Tree};
pub struct ObRefcount;
impl Rule for ObRefcount {
    fn name(&self) -> &'static str {
        "scan_ob_refcount"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in c.rust_files().filter(|f| !skip(f)) {
            // Crate-qualified adoption is meaningful only with the real
            // callback pair. Use the loaded corpus, so a partial scan with
            // no crate root cannot silently assume the binding is good.
            let mut handle_refs = false;
            if f.text.contains("crate::HANDLE_REFS") {
                let base = std::path::Path::new("sdk/lib/rust");
                if let Ok(relative) = f.path.strip_prefix(base) {
                    if let Some(krate) = relative.iter().next() {
                        let lib = base.join(krate).join("src/lib.rs");
                        if let Some(root) = c.file(&lib) {
                            handle_refs =
                                vibeos_codegen::obref_codemod::has_handle_refs(&root.text)
                                    .map_err(|e| format!("{}: {e}", lib.display()))?;
                        }
                    }
                }
            }
            for (ln, k, _) in scan_source(f, handle_refs)? {
                out.push(format!("{}:{ln}: {k}", f.path.display()));
            }
        }
        out.sort();
        Ok(out)
    }
}
const OUT: &[(&str, usize)] = &[
    ("ObReferenceObjectByHandle", 4),
    ("ObReferenceObjectByName", 7),
    ("ObReferenceFileObjectForWrite", 2),
];
const ACQ: &[&str] = &[
    "ObReferenceObject",
    "ObfReferenceObject",
    "ObReferenceObjectByPointer",
    "ObReferenceObjectSafe",
];
const DEREF: &[&str] = &[
    "ObDereferenceObject",
    "ObfDereferenceObject",
    "ObDereferenceObjectEx",
    "ObDereferenceObjectDeferDelete",
    "ObDereferenceObjectDeferDeleteWithTag",
];
const NOISE: &[&str] = &[
    "core",
    "ptr",
    "addr_of_mut",
    "addr_of",
    "mut",
    "raw",
    "self",
    "crate",
];
static IDENT: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"[A-Za-z_][A-Za-z0-9_]*").unwrap());
static AS: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached(r"\bas\b").unwrap());
fn skip(f: &SourceFile) -> bool {
    let p = f.path.to_string_lossy();
    f.path
        .file_name()
        .is_some_and(|n| n.to_string_lossy().starts_with("bindgen_") || n == "build.rs")
        || p.contains("/.responses/")
        || f.path.components().any(|x| x.as_os_str() == "target")
}
fn walk<'a>(n: Node<'a>, v: &mut Vec<Node<'a>>) {
    v.extend(crate::syntax::preorder(n));
}
fn functions<'a>(t: &'a Tree) -> Vec<Node<'a>> {
    crate::syntax::preorder(t.root_node())
        .filter(|n| n.kind() == "function_item" && n.child_by_field_name("body").is_some())
        .collect()
}
fn text<'a>(n: Node<'_>, s: &'a str) -> &'a str {
    &s[n.start_byte()..n.end_byte()]
}
fn call<'a>(n: Node<'a>, s: &str) -> Option<(String, Option<Node<'a>>)> {
    if n.kind() != "call_expression" {
        return None;
    }
    let f = n.child_by_field_name("function")?;
    let name = match f.kind() {
        "identifier" => text(f, s),
        "scoped_identifier" => text(f.child_by_field_name("name")?, s),
        _ => return None,
    };
    Some((name.to_owned(), n.child_by_field_name("arguments")))
}
fn args<'a>(n: Option<Node<'a>>) -> Vec<Node<'a>> {
    let Some(a) = n else { return vec![] };
    let mut c = a.walk();
    a.children(&mut c)
        .filter(|x| {
            !matches!(
                x.kind(),
                "(" | ")" | "," | "line_comment" | "block_comment" | "comment"
            )
        })
        .collect()
}
fn identifiers(s: &str) -> HashSet<String> {
    IDENT
        .find_iter(s)
        .map(|m| m.as_str())
        .filter(|x| !NOISE.contains(x))
        .map(str::to_owned)
        .collect()
}
// For a simple output slot, follow the pointer expression rather than
// counting tokens. In (&raw mut raw).cast() the second raw is the slot,
// and cast is only a method name. Keep the old fallback for complex forms.
fn slot<'a>(n: Node<'_>, s: &'a str) -> Option<&'a str> {
    match n.kind() {
        "identifier" => Some(text(n, s)),
        "parenthesized_expression" => slot(n.named_child(0)?, s),
        "reference_expression" | "type_cast_expression" => slot(n.child_by_field_name("value")?, s),
        "call_expression" => {
            let f = n.child_by_field_name("function")?;
            if f.kind() != "field_expression" || text(f.child_by_field_name("field")?, s) != "cast"
            {
                return None;
            }
            slot(f.child_by_field_name("value")?, s)
        }
        _ => None,
    }
}

// Recognize the explicit transfer into a local guard. Do not give credit
// for unrelated adopt methods, a conditional call or a different argument.
// In a closure, only a slot of its own counts: nothing else can have filled it.
fn adopted<'a>(
    n: Node<'_>,
    body: Node<'_>,
    s: &'a str,
    bindings: &HashSet<&str>,
) -> Option<&'a str> {
    if n.kind() != "call_expression" || n.parent()?.kind() != "let_declaration" {
        return None;
    }
    let block = n.parent()?.parent()?;
    let closure = block.kind() == "block" && block.parent()?.kind() == "closure_expression";
    if block != body && !closure {
        return None;
    }
    let f = n.child_by_field_name("function")?;
    if f.kind() != "field_expression"
        || text(f.child_by_field_name("field")?, s) != "adopt"
        || !bindings.contains(text(f.child_by_field_name("value")?, s))
    {
        return None;
    }
    let arguments = args(n.child_by_field_name("arguments"));
    let [arg] = arguments.as_slice() else {
        return None;
    };
    if arg.kind() != "identifier" || (block != body && !declares(block, text(*arg, s), s)) {
        return None;
    }
    Some(text(*arg, s))
}

/// Does `block` itself declare the variable `name`?
fn declares(block: Node<'_>, name: &str, s: &str) -> bool {
    let mut cursor = block.walk();
    let declared = block
        .named_children(&mut cursor)
        .filter(|x| x.kind() == "let_declaration")
        .filter_map(|x| x.child_by_field_name("pattern"))
        .any(|pattern| pattern.kind() == "identifier" && text(pattern, s) == name);
    declared
}

fn arg_ids_from(a: &[Node<'_>], s: &str, idx: usize) -> HashSet<String> {
    if idx >= a.len() {
        return HashSet::new();
    }
    if let Some(id) = slot(a[idx], s) {
        return HashSet::from([id.to_owned()]);
    }
    let mut v = text(a[idx], s);
    if let Some(m) = AS.find(v) {
        v = &v[..m.start()]
    }
    identifiers(v)
}
fn bound<'a>(n: Node<'a>, s: &str) -> Option<String> {
    let mut p = n.parent();
    while let Some(x) = p {
        if matches!(
            x.kind(),
            "let_declaration" | "assignment_expression" | "block" | "function_item"
        ) {
            return match x.kind() {
                "let_declaration" => {
                    let pat = x.child_by_field_name("pattern")?;
                    IDENT.find(text(pat, s)).map(|m| m.as_str().to_owned())
                }
                "assignment_expression" => {
                    let l = x.child_by_field_name("left")?;
                    let v = text(l, s).trim();
                    (IDENT.find_iter(v).count() == 1
                        && IDENT
                            .find(v)
                            .is_some_and(|m| m.start() == 0 && m.end() == v.len()))
                    .then(|| v.into())
                }
                _ => None,
            };
        }
        p = x.parent()
    }
    None
}
fn line_suppressed(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    let Some(at) = low.find("//") else {
        return false;
    };
    let Some(rest) = low[at + 2..].trim_start().strip_prefix("nolint") else {
        return false;
    };
    if let Some(label) = rest.strip_prefix(':') {
        let label = label.trim_start();
        label.starts_with("ob-refcount")
            && label["ob-refcount".len()..]
                .chars()
                .next()
                .map_or(true, |c| !c.is_ascii_alphanumeric() && c != '_')
    } else {
        !rest
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    }
}
fn enclosing_ids(n: Node<'_>, s: &str, stop: Node<'_>) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut p = n.parent();
    while let Some(x) = p {
        if x == stop {
            break;
        }
        match x.kind() {
            "if_expression" | "while_expression" => {
                if let Some(c) = x.child_by_field_name("condition") {
                    out.extend(identifiers(text(c, s)))
                }
            }
            "match_expression" => {
                if let Some(c) = x.child_by_field_name("value") {
                    out.extend(identifiers(text(c, s)))
                }
            }
            _ => (),
        }
        p = x.parent()
    }
    out
}
fn enclosing_guard<'a>(n: Node<'a>, body: Node<'a>) -> Option<Node<'a>> {
    let mut child = n;
    let mut p = n.parent();
    while let Some(x) = p {
        if matches!(x.kind(), "if_expression" | "while_expression") {
            if let Some(c) = x.child_by_field_name("condition") {
                if c.start_byte() <= child.start_byte() && child.end_byte() <= c.end_byte() {
                    return Some(x);
                }
            }
        }
        if x == body {
            break;
        }
        child = x;
        p = x.parent()
    }
    None
}
fn within(n: Node<'_>, c: Option<Node<'_>>) -> bool {
    c.is_some_and(|x| x.start_byte() <= n.start_byte() && n.end_byte() <= x.end_byte())
}
fn scan_body(
    body: Node<'_>,
    s: &str,
    lines: &[&str],
    bindings: &HashSet<&str>,
) -> Vec<(usize, String, String)> {
    let mut all = Vec::new();
    walk(body, &mut all);
    let mut held = HashMap::<String, (Option<String>, Option<Node<'_>>)>::new();
    let mut alias = HashMap::<String, String>::new();
    let mut findings = Vec::new();
    let mut did_deref = false;
    let canon = |v: &str, alias: &HashMap<String, String>| {
        alias.get(v).cloned().unwrap_or_else(|| v.into())
    };
    // AST preorder is exactly (start_byte asc, end_byte desc), so no per-body sort.
    for n in all {
        let row = n.start_position().row;
        let suppressed = lines.get(row).is_some_and(|x| line_suppressed(x));
        if matches!(n.kind(), "return_expression" | "try_expression") {
            if !held.is_empty() && !suppressed {
                let ret = identifiers(text(n, s));
                let guards = enclosing_ids(n, s, body);
                let mut leaked = Vec::new();
                for (v, (status, guard)) in &held {
                    if ret.iter().any(|x| canon(x, &alias) == *v) {
                        continue;
                    }
                    if status.as_ref().is_some_and(|x| guards.contains(x)) {
                        continue;
                    }
                    if within(n, *guard) {
                        continue;
                    }
                    leaked.push(v.clone())
                }
                if !leaked.is_empty() {
                    leaked.sort();
                    findings.push((row+1,if n.kind()=="return_expression"{"OBREF_LEAK_RETURN"}else{"OBREF_LEAK_TRY"}.into(),format!("early exit while holding Ob reference(s) {} — not dereferenced on this path (object + backing pool can never be freed)",leaked.join(", "))));
                }
            }
            continue;
        }
        if !held.is_empty() && !bindings.is_empty() {
            if let Some(id) = adopted(n, body, s, bindings) {
                let c = canon(id, &alias);
                if held.remove(&c).is_some() {
                    did_deref = true;
                    alias.retain(|_, v| *v != c);
                }
                continue;
            }
        }
        if let Some((name, a)) = call(n, s) {
            let call_args = args(a);
            if let Some((_, idx)) = OUT.iter().find(|(x, _)| *x == name) {
                let found = arg_ids_from(&call_args, s, *idx);
                let status = bound(n, s);
                let guard = enclosing_guard(n, body);
                if found.len() == 1 {
                    held.insert(found.into_iter().next().unwrap(), (status, guard));
                }
            } else if ACQ.contains(&name.as_str()) {
                let found = arg_ids_from(&call_args, s, 0);
                let status = if matches!(
                    name.as_str(),
                    "ObReferenceObjectByPointer" | "ObReferenceObjectSafe"
                ) {
                    bound(n, s)
                } else {
                    None
                };
                let guard = if matches!(
                    name.as_str(),
                    "ObReferenceObjectByPointer" | "ObReferenceObjectSafe"
                ) {
                    enclosing_guard(n, body)
                } else {
                    None
                };
                if found.len() == 1 {
                    held.insert(found.into_iter().next().unwrap(), (status, guard));
                }
            } else if DEREF.contains(&name.as_str()) {
                for id in arg_ids_from(&call_args, s, 0) {
                    let c = canon(&id, &alias);
                    held.remove(&id);
                    held.remove(&c);
                    alias.retain(|_, v| v != &id && v != &c);
                    alias.remove(&id);
                }
                did_deref = true;
            } else if !held.is_empty() {
                for i in 0..call_args.len() {
                    for id in arg_ids_from(&call_args, s, i) {
                        let c = canon(&id, &alias);
                        if held.contains_key(&c) {
                            held.remove(&c);
                            alias.retain(|_, v| v != &c);
                        }
                    }
                }
            }
        }
        if matches!(n.kind(), "assignment_expression" | "let_declaration") && !held.is_empty() {
            let (l, r) = if n.kind() == "assignment_expression" {
                (
                    n.child_by_field_name("left"),
                    n.child_by_field_name("right"),
                )
            } else {
                (
                    n.child_by_field_name("pattern"),
                    n.child_by_field_name("value"),
                )
            };
            if let (Some(l), Some(r)) = (l, r) {
                let lt = text(l, s)
                    .trim()
                    .strip_prefix("mut ")
                    .unwrap_or(text(l, s).trim())
                    .trim();
                let mut rt = text(r, s).trim();
                if let Some(m) = AS.find(rt) {
                    rt = rt[..m.start()].trim()
                }
                let lm = (IDENT.find_iter(lt).count() == 1
                    && IDENT
                        .find(lt)
                        .is_some_and(|m| m.start() == 0 && m.end() == lt.len()))
                .then_some(lt);
                if IDENT.find_iter(rt).count() == 1
                    && IDENT
                        .find(rt)
                        .is_some_and(|m| m.start() == 0 && m.end() == rt.len())
                    && held.contains_key(&canon(rt, &alias))
                {
                    if let Some(lm) = lm {
                        alias.insert(lm.to_owned(), canon(rt, &alias));
                    } else {
                        let c = canon(rt, &alias);
                        held.remove(&c);
                        alias.retain(|_, v| v != &c);
                    }
                } else if let Some(lm) = lm {
                    let c = canon(lm, &alias);
                    if held.contains_key(&c) {
                        held.remove(&c);
                        alias.retain(|_, v| v != &c);
                    }
                }
            }
        }
    }
    if did_deref {
        findings
    } else {
        Vec::new()
    }
}
fn scan_source(f: &SourceFile, handle_refs: bool) -> Result<Vec<(usize, String, String)>, String> {
    // A leaked reference requires one of these acquisition calls. The raw-text
    // test is conservative: comments and strings can only cause extra parsing.
    if !OUT.iter().any(|(name, _)| f.text.contains(name))
        && !ACQ.iter().any(|name| f.text.contains(name))
    {
        return Ok(Vec::new());
    }
    if skip(f) {
        return Ok(vec![]);
    }
    let t = f.rust_tree()?;
    let lines: Vec<_> = f.text.split('\n').collect();
    let mut out = Vec::new();
    let mut bindings = HashSet::new();
    if handle_refs {
        bindings.insert("crate::HANDLE_REFS");
    }
    if f.text.contains(".adopt") {
        for item in crate::syntax::preorder(t.root_node())
            .filter(|n| matches!(n.kind(), "const_item" | "static_item"))
        {
            if let (Some(ty), Some(name)) = (
                item.child_by_field_name("type"),
                item.child_by_field_name("name"),
            ) {
                if matches!(
                    text(ty, &f.text),
                    "ObjectReferences" | "kernel_safety::ObjectReferences"
                ) {
                    bindings.insert(text(name, &f.text));
                }
            }
        }
    }
    for fnn in functions(&t) {
        out.extend(scan_body(
            fnn.child_by_field_name("body").unwrap(),
            &f.text,
            &lines,
            &bindings,
        ));
    }
    out.sort();
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    fn scan_file(f: &SourceFile) -> Result<Vec<(usize, String, String)>, String> {
        scan_source(f, false)
    }
    #[test]
    fn qualified_adoption_checks_the_callers_crate() {
        let binding = r#"pub(crate) const HANDLE_REFS: kernel_safety::ObjectReferences =
            kernel_safety::ObjectReferences {
                reference: ntkrnl_sys::ob::ObReferenceObject,
                dereference: ntkrnl_sys::ob::ObDereferenceObject,
            };"#;
        let source = r#"unsafe fn complete() {
            let status=ObReferenceObjectByHandle(h,0,t,m,&mut port,info);
            if status < 0 {return status;}
            let Some(port) = crate::HANDLE_REFS.adopt(port) else {return -1;};
            if invalid(port.as_ptr()) {drop(port);return -2;}
            drop(port);
            ObDereferenceObject(thread);
        }"#;
        let check = |krate: &str, lib: &str, client: &str| {
            let c = Corpus::new(
                PathBuf::from("."),
                vec![
                    SourceFile::new(
                        format!("sdk/lib/rust/{krate}/src/lib.rs").into(),
                        lib.into(),
                    ),
                    SourceFile::new(
                        "sdk/lib/rust/lpc-rust/src/complete.rs".into(),
                        client.into(),
                    ),
                ],
            );
            ObRefcount.run(&c).unwrap()
        };
        assert!(check("lpc-rust", binding, source).is_empty());
        assert!(!check("other-rust", binding, source).is_empty());
        assert!(!check(
            "lpc-rust",
            &binding.replace("ObDereferenceObject", "other"),
            source
        )
        .is_empty());
        assert!(!check(
            "lpc-rust",
            binding,
            &source.replace("adopt(port)", "adopt(thread)")
        )
        .is_empty());
    }
    fn f(s: &str) -> SourceFile {
        SourceFile::new(PathBuf::from("sdk/lib/rust/test.rs"), s.into())
    }
    #[test]
    fn preorder_is_the_legacy_node_sort_order() {
        let source = "fn outer(){ if cond { inner(); } fn nested(){ leaf(); } }";
        let tree = crate::syntax::parse(source).unwrap();
        let mut preorder = Vec::new();
        walk(tree.root_node(), &mut preorder);
        let mut sorted = preorder.clone();
        sorted.sort_by_key(|n| (n.start_byte(), usize::MAX - n.end_byte()));
        let key = |nodes: &[Node<'_>]| {
            nodes
                .iter()
                .map(|n| (n.start_byte(), n.end_byte(), n.kind()))
                .collect::<Vec<_>>()
        };
        assert_eq!(key(&preorder), key(&sorted));
    }
    #[test]
    fn inline_conditional_safe_acquire_exempts_its_failure_return() {
        let source =
            f("unsafe fn f(){if ObReferenceObjectSafe(obj)==0{return;}ObDereferenceObject(obj);}");
        assert!(scan_file(&source).unwrap().is_empty());
    }
    #[test]
    fn control_leak_and_balanced() {
        let bad=f("pub unsafe fn leaky(cond:bool){ObReferenceObject(obj);if cond{return;}ObDereferenceObject(obj);}");
        let good = f("pub unsafe fn good(){ObReferenceObject(obj);ObDereferenceObject(obj);}");
        assert_eq!(scan_file(&bad).unwrap()[0].1, "OBREF_LEAK_RETURN");
        assert!(scan_file(&good).unwrap().is_empty());
    }
    #[test]
    fn fixed_argument_inline_comment_is_not_misread() {
        let src="pub unsafe fn good(h:HANDLE){let mut fo=ptr::null_mut();let status=ObReferenceObjectByHandle(h,0,IoFileObjectType as *mut _,1,/* UserMode */ &mut fo as *mut *mut FILE_OBJECT as *mut PVOID,null_mut());if !NT_SUCCESS(status){return;}ObDereferenceObject(fo as *mut _);}";
        assert!(scan_file(&f(src)).unwrap().is_empty());
    }
    #[test]
    fn preorder_walk_preserves_nested_leak_paths_across_many_functions() {
        let f=f("fn a(){ObReferenceObject(x);if cond{return;}ObDereferenceObject(x); }\nfn b(){ObReferenceObject(y);ObDereferenceObject(y);}");
        let found = scan_file(&f).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, "OBREF_LEAK_RETURN");
    }
    #[test]
    fn adoption_transfers_only_the_named_output() {
        let source = |before: &str, receiver: &str, arg: &str| {
            f(&format!(
                r#"
            const OBJECTS: ObjectReferences = bindings();
            unsafe fn driver() {{
                let status = ObReferenceObjectByName(a,b,c,d,e,f,g,(&raw mut raw).cast());
                if status < 0 {{ return status; }}
                {before}
                let Some(guard) = {receiver}.adopt({arg}) else {{ return -1; }};
                if early {{ return -2; }}
                ObDereferenceObject(other);
            }}"#
            ))
        };
        assert!(scan_file(&source("", "OBJECTS", "raw")).unwrap().is_empty());
        for (before, receiver, arg) in [
            ("if bad { return -3; }", "OBJECTS", "raw"),
            ("", "OBJECTS", "other"),
            ("", "unknown", "raw"),
        ] {
            let found = scan_file(&source(before, receiver, arg)).unwrap();
            assert!(found.iter().any(|(_, _, detail)| detail.contains("raw —")));
        }
    }

    #[test]
    fn conditional_adoption_does_not_discharge_other_paths() {
        let src = f(r#"
            const REFS: kernel_safety::ObjectReferences = bindings();
            unsafe fn driver() {
                ObReferenceObject(raw);
                if approved { let guard = REFS.adopt(raw); }
                if failed { return; }
                ObDereferenceObject(raw.cast());
                return;
            }"#);
        let found = scan_file(&src).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, 6);
    }

    #[test]
    fn a_closure_adopts_only_a_slot_of_its_own() {
        let source = |outside: &str, inside: &str, approved: &str| {
            f(&format!(
                r#"
            const REFS: kernel_safety::ObjectReferences = bindings();
            unsafe fn driver() {{
                {outside}
                let status = with_key(|key| {{
                    {inside}
                    let status = ObReferenceObjectByName(a,b,c,d,e,f,g,(&raw mut raw).cast());
                    if status < 0 {{ return status; }}
                    {approved} let Some(guard) = REFS.adopt(raw) else {{ return -1; }};
                    if early {{ return -2; }}
                    0
                }});
                ObDereferenceObject(other);
            }}"#
            ))
        };
        let slot = "let mut raw = null_mut();";
        assert!(scan_file(&source("", slot, "")).unwrap().is_empty());
        assert!(!scan_file(&source(slot, "", "")).unwrap().is_empty());
        let conditional = source("", slot, "if approved { REFS.adopt(raw); }");
        let conditional = f(&conditional
            .text
            .replace("let Some(guard) = REFS.adopt(raw) else { return -1; };", ""));
        assert!(!scan_file(&conditional).unwrap().is_empty());
    }

    #[test]
    fn control_output() {
        let c = Corpus::new(
            PathBuf::from("."),
            vec![SourceFile::new(
                "bad.rs".into(),
                "fn f(){ObReferenceObject(x);if c{return;}ObDereferenceObject(x);}".into(),
            )],
        );
        assert_eq!(
            ObRefcount.run(&c).unwrap(),
            vec!["bad.rs:1: OBREF_LEAK_RETURN"]
        );
    }
}
