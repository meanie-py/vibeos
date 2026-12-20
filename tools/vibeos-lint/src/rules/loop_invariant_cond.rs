//! A `while` comparison whose operands the loop body can never change.
//!
//! C's `for (i = 0; i < count; ++i)` lowered to `while i < count { .. }` without the `++i`
//! leaves a condition no iteration can move: strmbase's enum_media_types_Next re-filled
//! `mts[0]` forever whenever the pin had media types to give (the quartz winetest's avidec
//! and filesource suites hung). A `break` inside does not excuse it -- that loop had one.
//!
//! Precise by construction: the condition must be a comparison built only from plain
//! identifiers, literals, casts and arithmetic (no calls, derefs or fields, which another
//! thread or callee could move), every identifier must be a local of the enclosing function
//! (`let mut` or a `mut` parameter, so a `static mut` changed by a callee never lands here),
//! and the body must neither assign nor mutably borrow any of them, nor name one inside a
//! macro (whose tokens tree-sitter does not parse).
use crate::{Corpus, Rule};
use tree_sitter::Node;

pub struct LoopInvariantCond;

impl Rule for LoopInvariantCond {
    fn name(&self) -> &'static str {
        "scan_loop_invariant_cond"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        crate::file_local::direct(corpus, scan_local_file)
    }
    fn local_rust(&self) -> Option<crate::file_local::Scanner> {
        Some(scan_local_file)
    }
}

fn scan_local_file(file: &crate::SourceFile) -> Result<Vec<String>, String> {
    if !file.text.contains("while ") {
        return Ok(vec![]);
    }
    let shown = file.resolved_path().display().to_string();
    let tree = file.rust_tree()?;
    Ok(scan(&file.text, tree.root_node(), &shown))
}

fn text<'a>(node: Node<'_>, src: &'a str) -> &'a str {
    &src[node.byte_range()]
}

/// The identifiers of a condition made only of identifiers, literals, casts, parentheses and
/// unary/binary operators; None when anything else (a call, deref, field, index) appears.
fn pure_idents<'a>(node: Node<'_>, src: &'a str, out: &mut Vec<&'a str>) -> bool {
    match node.kind() {
        "identifier" => {
            out.push(text(node, src));
            true
        }
        "integer_literal" | "float_literal" | "boolean_literal" | "char_literal" => true,
        "type_cast_expression" => node
            .child_by_field_name("value")
            .is_some_and(|v| pure_idents(v, src, out)),
        "parenthesized_expression" | "binary_expression" => {
            let mut cursor = node.walk();
            let ok = node
                .named_children(&mut cursor)
                .all(|c| pure_idents(c, src, out));
            ok
        }
        "unary_expression" => {
            // `-x`, `!x` -- but not `*p`, which reads through a pointer.
            !text(node, src).starts_with('*') && {
                let mut cursor = node.walk();
                let ok = node
                    .named_children(&mut cursor)
                    .all(|c| pure_idents(c, src, out));
                ok
            }
        }
        _ => false,
    }
}

const COMPARE: &[&str] = &["<", "<=", ">", ">=", "!="];

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `name` occurs in `hay` as a whole identifier.
fn names(hay: &str, name: &str) -> bool {
    hay.match_indices(name).any(|(i, _)| {
        let before = hay[..i].chars().next_back();
        let after = hay[i + name.len()..].chars().next();
        !before.is_some_and(is_ident_char) && !after.is_some_and(is_ident_char)
    })
}

/// The body changes `name`: an assignment to it, a `&mut`/`&raw mut` of it, or a macro whose
/// tokens name it.
fn touches(body: Node<'_>, src: &str, name: &str) -> bool {
    crate::syntax::preorder(body).any(|n| match n.kind() {
        "assignment_expression" | "compound_assignment_expr" => n
            .child_by_field_name("left")
            .is_some_and(|l| text(l, src) == name),
        "reference_expression" => {
            let t = text(n, src);
            (t.starts_with("&mut") || t.starts_with("&raw mut"))
                && n.child_by_field_name("value")
                    .is_some_and(|v| text(v, src) == name)
        }
        "macro_invocation" => names(text(n, src), name),
        _ => false,
    })
}

/// How the enclosing function binds `name`: None when it does not (a static or const, which
/// a callee may change), else Some(is `mut`).
fn local(func: Node<'_>, src: &str, name: &str) -> Option<bool> {
    // `let mut i` is a mutable_specifier beside an identifier pattern; a parameter's
    // `mut n` is a mut_pattern. Both read the same as text.
    let binds = |t: &str, lead: &str| -> Option<bool> {
        let r = t.strip_prefix(lead)?.trim_start();
        let (is_mut, r) = match r.strip_prefix("mut") {
            Some(rest) if rest.starts_with(char::is_whitespace) => (true, rest.trim_start()),
            _ => (false, r),
        };
        let r = r.strip_prefix(name)?;
        (!r.starts_with(is_ident_char)).then_some(is_mut)
    };
    let mut found = None;
    for n in crate::syntax::preorder(func) {
        let b = match n.kind() {
            "let_declaration" => binds(text(n, src), "let"),
            "parameter" => binds(text(n, src), ""),
            _ => None,
        };
        if let Some(m) = b {
            found = Some(found.unwrap_or(false) || m);
        }
    }
    found
}

/// Control cannot reach the end of `node`: it returns or breaks on every path.
fn always_leaves(node: Node<'_>, src: &str) -> bool {
    match node.kind() {
        "return_expression" | "break_expression" => true,
        "expression_statement" => node.named_child(0).is_some_and(|c| always_leaves(c, src)),
        "block" => {
            let mut cursor = node.walk();
            let last = node
                .named_children(&mut cursor)
                .filter(|c| c.kind() != "line_comment" && c.kind() != "block_comment")
                .last();
            last.is_some_and(|c| always_leaves(c, src))
        }
        "if_expression" => {
            let cons = node.child_by_field_name("consequence");
            let alt = node.child_by_field_name("alternative").and_then(|a| a.named_child(0));
            cons.is_some_and(|c| always_leaves(c, src))
                && alt.is_some_and(|a| always_leaves(a, src))
        }
        _ => false,
    }
}

fn has_continue(body: Node<'_>) -> bool {
    crate::syntax::preorder(body).any(|n| n.kind() == "continue_expression")
}

fn scan(src: &str, root: Node<'_>, file: &str) -> Vec<String> {
    let mut out = Vec::new();
    for func in crate::syntax::preorder(root).filter(|n| n.kind() == "function_item") {
        for w in crate::syntax::preorder(func).filter(|n| n.kind() == "while_expression") {
            let (Some(cond), Some(body)) = (
                w.child_by_field_name("condition"),
                w.child_by_field_name("body"),
            ) else {
                continue;
            };
            let cond = if cond.kind() == "parenthesized_expression" {
                cond.named_child(0).unwrap_or(cond)
            } else {
                cond
            };
            if cond.kind() != "binary_expression" {
                continue;
            }
            let op = cond
                .child_by_field_name("operator")
                .map(|o| text(o, src))
                .unwrap_or("");
            if !COMPARE.contains(&op) {
                continue;
            }
            let mut idents = Vec::new();
            if !pure_idents(cond, src, &mut idents) || idents.is_empty() {
                continue;
            }
            idents.sort_unstable();
            idents.dedup();
            let kinds: Vec<_> = idents.iter().map(|v| local(func, src, v)).collect();
            // Every operand a local, so nothing a callee could move. An all-immutable
            // comparison is the plainest case: ntobjshex's Skip(celt) never decremented celt.
            if kinds.contains(&None) {
                continue;
            }
            if idents.iter().any(|v| touches(body, src, v)) {
                continue;
            }
            // NOT "the body can break or return": strmbase's lost-step loop could do both.
            // Two narrower shapes are deliberate:
            // - every path through the body leaves, so it runs at most once (certutil's
            //   wmain: `for (n = 1; n < argc; ++n)` whose step is unreachable);
            // - a C `for (..; flag; ..)` flag loop, `x != 0`, left by a `break` (reg's
            //   run_copy: `for (i = 0; recurse; i++)`).
            if always_leaves(body, src) && !has_continue(body) {
                continue;
            }
            let flag = op == "!="
                && cond
                    .child_by_field_name("right")
                    .is_some_and(|r| text(r, src) == "0");
            if flag && crate::syntax::preorder(body).any(|n| n.kind() == "break_expression") {
                continue;
            }
            // Keyed by function, not line, so a baseline survives edits above it.
            let fname = func
                .child_by_field_name("name")
                .map(|n| text(n, src))
                .unwrap_or("?");
            out.push(format!(
                "{file}: fn {fname}: `while {}` -- nothing in the loop body changes {}; a C \
                 `for (..; ..; ++i)` lowered without its step?",
                text(cond, src),
                idents.join(", ")
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> Vec<String> {
        let tree = crate::syntax::parse(src).unwrap();
        scan(src, tree.root_node(), "x.rs")
    }

    #[test]
    fn flags_a_counted_loop_that_lost_its_step() {
        // strmbase enum_media_types_Next, as translated.
        let src = "unsafe fn next(count: u32) -> u32 {\n    let mut i: u32;\n    i = 0;\n    \
                   while i < count {\n        if get(i) != 0 { break; }\n        \
                   TRACE!(\"%u\", 1);\n    }\n    i\n}\n";
        assert_eq!(run(src).len(), 1);
    }

    #[test]
    fn a_body_that_always_leaves_or_a_flag_loop_is_deliberate() {
        // certutil wmain: every path returns, so the missing ++n is unreachable.
        let once = "fn wmain(argc: i32) -> i32 { let mut n = 1; while n < argc { \
                    if f(n) { return 0; } if g() { return 1; } else { return 2; } } 0 }";
        assert!(run(once).is_empty());
        // reg run_copy: `for (i = 0; recurse; i++)`, left by break.
        let flag = "fn run_copy(recurse: i32) { let mut i = 0u32; while recurse != 0 { \
                    if e(i) != 0 { break; } i = i.wrapping_add(1); } }";
        assert!(run(flag).is_empty());
        // ...but a counted comparison with a break is still flagged (the strmbase shape),
        // as is `> 0` with a break (ntobjshex's Skip).
        let skip = "fn skip(celt: u32) { while celt > 0 { if n() != 0 { break; } } }";
        assert_eq!(run(skip).len(), 1);
        // A body that always leaves but can `continue` loops again.
        let cont = "fn f(n: u32) { let mut i = 0; while i < n { if a() { continue; } return; } }";
        assert_eq!(run(cont).len(), 1);
    }

    #[test]
    fn a_step_a_borrow_or_a_macro_naming_it_is_progress() {
        for step in [
            "i += 1;",
            "i = i.wrapping_add(1);",
            "bump(&mut i);",
            "bump(&raw mut i);",
            "STEP!(i);",
        ] {
            let src = format!(
                "fn f(n: u32) {{ let mut i = 0u32; while i < n {{ g(); {step} }} }}"
            );
            assert!(run(&src).is_empty(), "{step}");
        }
        // The other operand moving is progress too.
        let src = "fn f(mut n: u32) { let mut i = 0u32; while i < n { n -= 1; } }";
        assert!(run(src).is_empty());
    }

    #[test]
    fn conditions_another_party_can_move_are_out_of_scope() {
        for cond in ["i < (*p).count", "i < n()", "*p != 0", "G < 3"] {
            let src = format!(
                "static mut G: u32 = 0; fn f(p: *mut S) {{ let mut i = 0u32; \
                 while {cond} {{ wait(); }} }}"
            );
            assert!(run(&src).is_empty(), "{cond}");
        }
        // An immutable parameter is a local too: ntobjshex's `Skip(celt)` loop never moves.
        let src = "fn skip(celt: u32) { while celt > 0 { if next() != 0 { break; } } }";
        assert_eq!(run(src).len(), 1);
    }
}
