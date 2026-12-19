//! Source-side evidence for work that E0133 cannot see. A call site is a
//! review obligation, even if the called function has a safe signature.
//! This is conservative name matching, not a safety score or a call graph
//! resolved by rustc. Keep compiler diagnostics separate.
use crate::unsafe_census;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
};
use tree_sitter::{Node, Parser};

#[derive(Default, Serialize)]
pub(crate) struct Boundaries {
    functions: Vec<Row>,
    deref_assignments: usize,
    write_calls: usize,
    explicit_blocks: usize,
    explicit_derefs: usize,
    explicit_calls: usize,
    closure_calls: usize,
    wrapper_calls: usize,
}

#[derive(Default, Serialize, Clone)]
struct Row {
    file: String,
    line: usize,
    name: String,
    unsafe_fn: bool,
    deref_assignments: usize,
    write_calls: usize,
    explicit_blocks: usize,
    // Syntactic candidates only. E.g. a dereference can be of a reference.
    explicit_derefs: usize,
    explicit_calls: usize,
    suspect_closures: usize,
    closure_calls: usize,
    wrapper_calls: usize,
    via: BTreeMap<String, usize>,
}

#[derive(Default)]
struct Item {
    row: Row,
    // Resolve local closure bindings separately from named functions.
    calls: BTreeMap<String, usize>,
    closures: BTreeSet<String>,
}

fn text<'s>(n: Node, s: &'s str) -> &'s str {
    &s[n.byte_range()]
}
fn deref_place(mut n: Node, s: &str) -> bool {
    loop {
        match n.kind() {
            "unary_expression" => return text(n, s).starts_with('*'),
            "field_expression" | "parenthesized_expression" | "index_expression" => {
                let Some(base) = n.named_child(0) else {
                    return false;
                };
                n = base;
            }
            _ => return false,
        }
    }
}

pub(crate) fn callee<'s>(mut f: Node, s: &'s str) -> Option<&'s str> {
    loop {
        match f.kind() {
            "generic_function" => f = f.child_by_field_name("function")?,
            "parenthesized_expression" => f = f.named_child(0)?,
            "field_expression" => return Some(text(f.child_by_field_name("field")?, s)),
            "scoped_identifier" => return Some(text(f.child_by_field_name("name")?, s)),
            "identifier" => return Some(text(f, s)),
            _ => return None,
        }
    }
}

impl Item {
    fn visit(&mut self, n: Node, s: &str, explicit: bool) {
        let explicit = explicit || n.kind() == "unsafe_block";
        let before = self.row.explicit_blocks;
        let stores = self.row.deref_assignments;
        let enclosing = (n.kind() == "block").then(|| self.closures.clone());
        match n.kind() {
            "function_item" | "macro_definition" | "token_tree" => return,
            "assignment_expression" | "compound_assignment_expr" => {
                if n.child_by_field_name("left")
                    .is_some_and(|lhs| deref_place(lhs, s))
                {
                    self.row.deref_assignments += 1;
                }
            }
            "let_declaration" | "let_condition" => {
                // Common optional-writer pattern: let writer = ...map(...);
                // if let Some(write) = writer { write(value) }
                if let (Some(rhs), Some(lhs)) = (
                    n.child_by_field_name("value"),
                    n.child_by_field_name("pattern"),
                ) {
                    if self.closures.contains(text(rhs, s)) {
                        let binding = if lhs.kind() == "tuple_struct_pattern"
                            && text(lhs, s).starts_with("Some(")
                        {
                            lhs.named_child(1)
                        } else {
                            Some(lhs)
                        };
                        if let Some(id) = binding.filter(|id| id.kind() == "identifier") {
                            self.closures.insert(text(id, s).to_owned());
                        }
                    }
                }
            }
            "unsafe_block" => self.row.explicit_blocks += 1,
            "unary_expression" if explicit && text(n, s).starts_with('*') => {
                self.row.explicit_derefs += 1
            }
            "call_expression" => {
                if explicit {
                    self.row.explicit_calls += 1;
                }
                if let Some(mut f) = n.child_by_field_name("function") {
                    while f.kind() == "parenthesized_expression" {
                        let Some(inner) = f.named_child(0) else { break };
                        f = inner;
                    }
                    if f.kind() == "identifier" && self.closures.contains(text(f, s)) {
                        self.row.closure_calls += 1;
                        *self.row.via.entry(text(f, s).to_owned()).or_default() += 1;
                    } else if let Some(name) = callee(f, s) {
                        if matches!(
                            name,
                            "write" | "write_unaligned" | "write_volatile" | "write_bytes"
                        ) {
                            self.row.write_calls += 1;
                        }
                        *self.calls.entry(name.to_owned()).or_default() += 1;
                    }
                }
            }
            _ => {}
        }
        let mut cursor = n.walk();
        for child in n.named_children(&mut cursor) {
            self.visit(child, s, explicit);
        }
        if let Some(previous) = enclosing {
            self.closures = previous;
        }
        // A closure inside an unsafe fn can also inherit permission for
        // implicit stores. Deref assignment is only a syntactic candidate.
        if n.kind() == "closure_expression"
            && (explicit
                || self.row.explicit_blocks > before
                || (self.row.unsafe_fn && self.row.deref_assignments > stores))
        {
            self.row.suspect_closures += 1;
            let mut parent = n.parent();
            while let Some(p) = parent {
                if p.kind() == "let_declaration" {
                    if let Some(pattern) = p
                        .child_by_field_name("pattern")
                        .filter(|x| x.kind() == "identifier")
                    {
                        self.closures.insert(text(pattern, s).to_owned());
                    }
                    break;
                }
                if matches!(p.kind(), "function_item" | "expression_statement" | "block") {
                    break;
                }
                parent = p.parent();
            }
        }
    }
}

// Within an SDK crate, also flag possible method or cfg-variant matches.
// Never infer that a pointer is checked from a callee's name.
fn scope(file: &str) -> &str {
    let path = file.strip_prefix("sdk/lib/rust/").unwrap_or(file);
    path.split_once("/src/").map_or(path, |(prefix, _)| prefix)
}

#[derive(Default)]
pub(crate) struct Index(Vec<Item>);
impl Index {
    pub(crate) fn add(&mut self, n: Node, src: &str, file: &str) {
        if matches!(n.kind(), "macro_definition" | "token_tree") {
            return;
        }
        let mut c = n.walk();
        if n.kind() == "function_item" {
            if let (Some(body), Some(name)) =
                (n.child_by_field_name("body"), n.child_by_field_name("name"))
            {
                let mut item = Item::default();
                item.row.file = file.to_owned();
                item.row.line = n.start_position().row + 1;
                item.row.name = text(name, src).to_owned();
                item.row.unsafe_fn = n.named_children(&mut c).any(|m| {
                    m.kind() == "function_modifiers"
                        && text(m, src).split_whitespace().any(|w| w == "unsafe")
                });
                item.visit(body, src, false);
                self.0.push(item);
            }
        }
        for child in n.named_children(&mut c) {
            self.add(child, src, file)
        }
    }

    pub(crate) fn finish(self) -> Boundaries {
        // Reverse reachability. Count an edge once per lexical call, even for
        // cycles or multiple matching impls. Never multiply by dynamic calls.
        let mut callers: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
        let mut work = VecDeque::new();
        for (id, item) in self.0.iter().enumerate() {
            let r = &item.row;
            for name in item.calls.keys() {
                callers.entry((scope(&r.file), name)).or_default().push(id);
            }
            if !r.unsafe_fn && r.explicit_blocks > 0 {
                work.push_back(id)
            }
        }
        let mut wrappers = BTreeSet::new();
        while let Some(id) = work.pop_front() {
            let r = &self.0[id].row;
            let key = (scope(&r.file), r.name.as_str());
            if wrappers.insert(key) {
                if let Some(ids) = callers.get(&key) {
                    work.extend(ids.iter().copied().filter(|&i| !self.0[i].row.unsafe_fn));
                }
            }
        }
        let mut out = Boundaries::default();
        for item in &self.0 {
            let r = &item.row;
            let names = item
                .calls
                .iter()
                .filter(|(name, _)| wrappers.contains(&(scope(&r.file), name.as_str())));
            let mut via = r.via.clone();
            let mut count = 0;
            for (name, n) in names {
                *via.entry(name.clone()).or_default() += *n;
                count += n;
            }
            out.deref_assignments += r.deref_assignments;
            out.write_calls += r.write_calls;
            if r.explicit_blocks == 0
                && count == 0
                && r.deref_assignments == 0
                && r.write_calls == 0
                && r.closure_calls == 0
            {
                continue;
            }
            out.explicit_blocks += r.explicit_blocks;
            out.explicit_calls += r.explicit_calls;
            out.explicit_derefs += r.explicit_derefs;
            out.closure_calls += r.closure_calls;
            out.wrapper_calls += count;
            out.functions.push(Row {
                via,
                wrapper_calls: count,
                ..r.clone()
            });
        }
        out
    }
}

impl Boundaries {
    pub(crate) fn print_summary(&self) {
        println!("Source review: {} dereference assignments, {} write-like calls, {} explicit unsafe blocks, {} suspected closure calls, {} possible wrapper calls. Counts overlap.", self.deref_assignments, self.write_calls, self.explicit_blocks, self.closure_calls, self.wrapper_calls);
    }

    pub(crate) fn annotate(&self, functions: &mut [serde_json::Value]) {
        let by_name: BTreeMap<_, _> = self
            .functions
            .iter()
            .map(|r| ((r.file.as_str(), r.line, r.name.as_str()), r))
            .collect();
        for f in functions {
            let key = (
                f["file"].as_str().unwrap(),
                f["line"].as_u64().unwrap() as usize,
                f["name"].as_str().unwrap(),
            );
            if let Some(row) = by_name.get(&key).copied() {
                f["explicit_blocks"] = row.explicit_blocks.into();
                f["closure_calls"] = row.closure_calls.into();
                f["wrapper_calls"] = row.wrapper_calls.into();
                if (row.explicit_blocks
                    + row.closure_calls
                    + row.wrapper_calls
                    + row.suspect_closures
                    > 0)
                    && !matches!(
                        f["class"].as_str(),
                        Some("parse_error" | "review_pointer" | "unobserved")
                    )
                {
                    f["class"] = "review_boundary".into();
                }
            }
        }
    }
}

// An independent source pass for small diffs, including rejected snapshots.
// Input paths are grouped by crate as in the full compiler-backed pass.
pub(crate) fn cli(root: &Path, files: &[String]) -> Result<u8, String> {
    if files.is_empty() {
        return Err("usage: tools/codegen unsafe-census --boundaries FILE.rs ...".into());
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let mut index = Index::default();
    for file in files.iter().collect::<BTreeSet<_>>() {
        let src = std::fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        let tree = unsafe_census::parse(&mut parser, &src)
            .filter(|t| !t.root_node().has_error())
            .ok_or_else(|| format!("{file}: Rust parse failed"))?;
        index.add(tree.root_node(), &src, file);
    }
    serde_json::to_writer(std::io::stdout().lock(), &index.finish()).map_err(|e| e.to_string())?;
    println!();
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn analyze(src: &str) -> Boundaries {
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let tree = p.parse(src, None).unwrap();
        assert!(!tree.root_node().has_error());
        let mut index = Index::default();
        index.add(tree.root_node(), src, "src/lib.rs");
        index.finish()
    }

    #[test]
    fn unchecked_writer_calls_stay_with_the_caller() {
        // Reduced from cdrom.rs on rejected/unsafe-pointer-stores. The check
        // does not dominate closure construction and supplies no proof to it.
        let report = analyze(
            r#"
            unsafe fn blocked(out: *mut u8) {
                let write = |value| unsafe { *out = value };
                if out.is_null(){return;}
                write(0);
                if ready(){write(1);}
            }
        "#,
        );
        let original = analyze(
            "unsafe fn blocked(out:*mut u8){if out.is_null(){return;} *out=0; if ready(){*out=1;}}",
        );
        assert_eq!(original.deref_assignments, 2);
        assert_eq!(report.deref_assignments, 1);
        assert_eq!(report.closure_calls, original.deref_assignments);
        let row = &report.functions[0];
        assert_eq!(
            (row.explicit_blocks, row.explicit_derefs, row.closure_calls),
            (1, 1, 2)
        );
        assert_eq!(row.via["write"], 2);
        let mut functions = [
            serde_json::json!({"file":"src/lib.rs","line":2,"name":"blocked","class":"scope_ops"}),
        ];
        report.annotate(&mut functions);
        assert_eq!(functions[0]["class"], "review_boundary");
    }
    #[test]
    fn implicit_writer_in_a_nested_block() {
        let report = analyze("unsafe fn f(out:*mut u8){{let send=|v| *out=v;(send)(1);}send(2);}");
        assert_eq!(report.closure_calls, 1);
    }
    #[test]
    fn optional_writer_and_method_calls_are_visible() {
        let report = analyze(
            r#"
        impl Out {fn set(&self, x:u32){unsafe{ self.ptr.write(x) }}}
        unsafe fn emit(p:*mut u32, o:Out) {
            let writer = NonNull::new(p).map(|q| move |x| unsafe { q.as_ptr().write(x) });
            if let Some(write) = writer { write(1); }
            o.set(2);
        }"#,
        );
        let caller = &report.functions[1];
        assert_eq!(caller.closure_calls, 1);
        assert_eq!(report.write_calls, 2);
        assert_eq!(caller.wrapper_calls, 1);
    }
    #[test]
    fn explicit_calls_and_forwarders_survive_cycles() {
        let report = analyze(
            r#"
            fn set(x:u32){unsafe { DEST.write(x) }}
            fn forward(x:u32) { if x>0 { bounce(x-1); } set(x); }
            fn bounce(x:u32) { forward(x); }
            unsafe fn caller(){bounce(1);bounce(2);}
            fn clean(){let add=|x|x+1;add(0);}
        "#,
        );
        assert_eq!(report.functions.len(), 4);
        assert_eq!(report.explicit_calls, 1);
        assert_eq!(report.functions.last().unwrap().wrapper_calls, 2);
        assert_eq!(report.wrapper_calls, 5);
        assert_eq!(report.closure_calls, 0);
    }
    #[test]
    fn nested_item_does_not_leak_its_body_into_parent() {
        let report = analyze("fn parent(){fn inner(){unsafe { raw() }} inner();}");
        assert_eq!(report.functions[0].explicit_blocks, 0);
        assert_eq!(report.functions[0].wrapper_calls, 1);
        assert_eq!(report.explicit_blocks, 1);
    }
}
