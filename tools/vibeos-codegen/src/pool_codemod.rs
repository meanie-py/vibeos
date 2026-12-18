//! Scope temporary native buffers. Require local storage, a null failure
//! exit and a matching unconditional free. This is a syntax filter:
//! review call contracts, aliases and IRQL before selecting a function.
use crate::ownership_codemod::*;
use std::{collections::BTreeSet, fs, path::Path};
use tree_sitter::Node;

fn allocation<'s>(stmt: Node, src: &'s str) -> Option<(&'s str, &'s str)> {
    let (slot, mut value) = match stmt.kind() {
        "let_declaration" => (
            stmt.child_by_field_name("pattern")?,
            stmt.child_by_field_name("value")?,
        ),
        "expression_statement" => {
            let a = stmt.named_child(0)?;
            if a.kind() != "assignment_expression" {
                return None;
            }
            let slot = a.child_by_field_name("left")?;
            // A global or an output parameter is not a local owner.
            let block = children(stmt.parent()?);
            let i = block.iter().position(|n| *n == stmt)?;
            let decl = block[..i].iter().rev().find(|n| {
                n.kind() == "let_declaration"
                    && n.child_by_field_name("pattern")
                        .is_some_and(|id| text(id, src) == text(slot, src))
            })?;
            let mut used = false;
            for n in &block[..i] {
                if n.start_byte() > decl.end_byte() {
                    walk(*n, &mut |id| {
                        used |= id.kind() == "identifier" && text(id, src) == text(slot, src);
                    });
                }
            }
            if used || decl.child_by_field_name("value").is_some() {
                return None;
            }
            (slot, a.child_by_field_name("right")?)
        }
        _ => return None,
    };
    if slot.kind() != "identifier"
        || sibling(stmt, false).is_some_and(|n| n.kind() == "attribute_item")
    {
        return None;
    }
    if value.kind() == "type_cast_expression" {
        value = value.child_by_field_name("value")?;
    }
    let args = direct(value, src, "ExAllocatePoolWithTag")?;
    let [_, _, tag] = args.as_slice() else {
        return None;
    };
    let name = text(*tag, src);
    let literal_bytes = direct(*tag, src, "u32::from_le_bytes").is_some_and(|args| {
        let [arg] = args.as_slice() else { return false };
        arg.kind() == "unary_expression"
            && text(*arg, src).starts_with("*b\"")
            && arg
                .named_child(0)
                .is_some_and(|n| n.kind() == "string_literal")
    });
    if !(tag.kind() == "integer_literal"
        || literal_bytes
        || (tag.kind() == "identifier"
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')))
    {
        return None;
    }
    Some((text(slot, src), name))
}

fn free(stmt: Node, src: &str, slot: &str, tag: &str) -> bool {
    if stmt.kind() != "expression_statement" || text(stmt, src).contains('/') {
        return false;
    }
    let Some(args) = stmt
        .named_child(0)
        .and_then(|n| direct(n, src, "ExFreePoolWithTag"))
    else {
        return false;
    };
    let [base, key] = args.as_slice() else {
        return false;
    };
    let p = text(*base, src);
    text(*key, src) == tag
        && (p == slot
            || p == format!("{slot} as *mut _")
            || p == format!("{slot} as PVOID")
            || p == format!("{slot} as *mut core::ffi::c_void"))
}

fn failure(stmt: Node) -> Option<Node> {
    let branch = stmt.named_child(0)?;
    if stmt.kind() != "expression_statement"
        || branch.kind() != "if_expression"
        || branch.child_by_field_name("alternative").is_some()
    {
        return None;
    }
    let body = branch.child_by_field_name("consequence")?;
    let last = *children(body).last()?;
    (last.kind() == "expression_statement" && last.named_child(0)?.kind() == "return_expression")
        .then_some(branch)
}

fn pointer_use(n: Node, src: &str) -> bool {
    let Some(mut p) = n.parent() else {
        return false;
    };
    while matches!(
        p.kind(),
        "type_cast_expression" | "parenthesized_expression"
    ) {
        let Some(next) = p.parent() else {
            return false;
        };
        p = next;
    }
    match p.kind() {
        "arguments" => p
            .parent()
            .and_then(|c| c.child_by_field_name("function"))
            .is_some_and(|f| {
                let callee = text(f, src);
                ![
                    "Free",
                    "free",
                    "drop",
                    "forget",
                    "adopt",
                    "into_raw",
                    "from_raw",
                    "QueueWorkItem",
                    "QueueDpc",
                    "QueueApc",
                    "SetCompletionRoutine",
                ]
                .iter()
                .any(|s| callee.contains(s))
            }),
        "unary_expression" => text(p, src).starts_with('*'),
        // A load/store through a computed address, never a saved offset.
        "field_expression" => {
            p.child_by_field_name("field")
                .is_some_and(|method| matches!(text(method, src), "offset" | "add" | "sub"))
                && p.parent()
                    .filter(|call| call.kind() == "call_expression")
                    .and_then(|call| call.parent())
                    .is_some_and(|d| {
                        d.kind() == "unary_expression" && text(d, src).starts_with('*')
                    })
        }
        "token_tree" => {
            text(p, src) == format!("(*{})", text(n, src))
                && p.parent().is_some_and(|tree| {
                    text(tree, src).starts_with(&format!("((*{}).", text(n, src)))
                })
        }
        _ => false,
    }
}

fn edits(items: &[Node], src: &str, slot: &str, tag: &str) -> Option<Vec<Edit>> {
    let check = failure(*items.first()?)?;
    let cond = check.child_by_field_name("condition")?;
    if text(cond, src) != format!("{slot}.is_null()")
        && text(cond, src) != format!("{slot} == core::ptr::null_mut()")
    {
        return None;
    }
    let end = *items.iter().find(|n| free(**n, src, slot, tag))?;
    let block = end.parent()?;
    let mut frees = vec![end];
    let mut exits = vec![];
    walk(block, &mut |n| {
        if n.start_byte() < check.end_byte()
            || n.start_byte() >= end.start_byte()
            || !free(n, src, slot, tag)
        {
            return;
        }
        if let Some(ret) = sibling(n, true).filter(|r| {
            r.kind() == "expression_statement"
                && r.named_child(0).is_some_and(|t| {
                    t.kind() == "return_expression"
                        && children(t).into_iter().all(|value| {
                            (matches!(value.kind(), "identifier" | "integer_literal")
                                && text(value, src) != slot)
                                || text(value, src) == "core::ptr::null_mut()"
                        })
                })
        }) {
            frees.push(n);
            exits.push(ret);
        }
    });
    let mut reject = false;
    let mut edits = vec![];
    walk(block, &mut |n| {
        if n.start_byte() < cond.end_byte()
            || frees
                .iter()
                .any(|f| f.byte_range().contains(&n.start_byte()))
        {
            return;
        }
        let active = n.start_byte() >= check.end_byte() && n.start_byte() < end.start_byte();
        if matches!(n.kind(), "identifier" | "shorthand_field_identifier")
            && text(n, src).trim_start_matches("r#") == slot
        {
            if !active || text(n, src) != slot || !pointer_use(n, src) {
                reject = true;
            }
            edits.push((n.byte_range(), format!("{slot}.as_ptr()")));
        }
        if !active {
            return;
        }
        // A reused tag name might no longer denote the allocation's tag.
        if n.kind() == "identifier"
            && text(n, src) == tag
            && n.parent().is_some_and(|p| {
                matches!(
                    p.kind(),
                    "let_declaration"
                        | "assignment_expression"
                        | "compound_assignment_expr"
                        | "reference_expression"
                        | "const_item"
                )
            })
        {
            reject = true;
        }
        match n.kind() {
            "return_expression" if n.parent().is_some_and(|s| exits.contains(&s)) => {}
            "break_expression" | "continue_expression"
                if n.named_child_count() == 0 && {
                    let mut parent = n.parent();
                    let mut inner = false;
                    while let Some(p) = parent {
                        if p == block {
                            break;
                        }
                        if matches!(
                            p.kind(),
                            "while_expression" | "for_expression" | "loop_expression"
                        ) {
                            inner = true;
                            break;
                        }
                        parent = p.parent();
                    }
                    inner
                } => {}
            "return_expression"
            | "break_expression"
            | "continue_expression"
            | "try_expression"
            | "yield_expression"
            | "function_item"
            | "closure_expression"
            | "async_block"
            | "attribute_item" => reject = true,
            "macro_invocation"
                if !n.child_by_field_name("macro").is_some_and(|m| {
                    matches!(
                        text(m, src),
                        "core::ptr::addr_of"
                            | "core::ptr::addr_of_mut"
                            | "core::mem::offset_of"
                            | "ntkrnl_sys::ASSERT"
                            | "crate::dbg_print"
                    )
                }) =>
            {
                reject = true
            }
            _ => {}
        }
    });
    if reject || edits.is_empty() {
        return None;
    }
    let indent = src[..check.start_byte()].rsplit('\n').next()?;
    if !indent.trim().is_empty() || src[check.start_byte()..cond.end_byte()].contains('/') {
        return None;
    }
    let guard = format!(
        "// SAFETY: local tagged storage, released after the last native use.\n\
         {indent}let Some({slot}) = kernel_safety::PoolBuffer::adopt({slot}, {tag}, ExFreePoolWithTag) else"
    );
    edits.push((check.start_byte()..cond.end_byte(), guard));
    edits.push((check.end_byte()..check.end_byte(), ";".into()));
    for f in frees {
        edits.push((f.byte_range(), format!("drop({slot});")));
    }
    Some(edits)
}

fn plan(src: &str, only: &BTreeSet<String>) -> Result<Plan, String> {
    let tree = parse(src)?;
    let mut result = Plan::default();
    for f in children(tree.root_node())
        .into_iter()
        .filter(|n| n.kind() == "function_item")
    {
        let name = text(f.child_by_field_name("name").unwrap(), src);
        if (!only.is_empty() && !only.contains(name))
            || !children(f)
                .iter()
                .any(|n| n.kind() == "function_modifiers" && text(*n, src).starts_with("unsafe"))
        {
            continue;
        }
        walk(f, &mut |b| {
            if b.kind() != "block" {
                return;
            }
            let mut parent = b.parent();
            while let Some(p) = parent {
                if p == f {
                    break;
                }
                if matches!(
                    p.kind(),
                    "function_item" | "closure_expression" | "async_block" | "const_block"
                ) {
                    return;
                }
                parent = p.parent();
            }
            let items = children(b);
            for (i, n) in items.iter().enumerate() {
                let Some((slot, tag)) = allocation(*n, src) else {
                    continue;
                };
                if let Some(changes) = edits(&items[i + 1..], src, slot, tag) {
                    result
                        .sites
                        .push((n.start_position().row + 1, name.into(), slot.into()));
                    result.edits.extend(changes);
                }
            }
        });
    }
    Ok(result)
}

pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    run(
        root,
        args,
        "pool-codemod",
        "tagged buffers",
        plan,
        |krate| {
            let manifest =
                fs::read_to_string(krate.join("Cargo.toml")).map_err(|e| e.to_string())?;
            let table = manifest.parse::<toml::Table>().map_err(|e| e.to_string())?;
            if table
                .get("dependencies")
                .and_then(|d| d.get("kernel-safety"))
                .and_then(|d| d.get("path"))
                .and_then(|s| s.as_str())
                != Some("../kernel-safety")
            {
                return Err("bind kernel-safety to ../kernel-safety first".into());
            }
            Ok(())
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIMPLE: &str = r#"unsafe fn send() -> i32 {
    let p = ExAllocatePoolWithTag(0, length, TAG) as PHEADER;
    if p.is_null() { return OOM; }
    // p is private.
    consume(p);
    ExFreePoolWithTag(p as PVOID, TAG);
    OK
}"#;

    #[test]
    fn scope_once_and_preserve_the_release_point() {
        let p = plan(SIMPLE, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites, [(2, "send".into(), "p".into())]);
        let out = render(SIMPLE, p.edits).unwrap();
        assert!(out.contains("PoolBuffer::adopt(p, TAG, ExFreePoolWithTag) else { return OOM; };"));
        assert!(out.contains("// p is private.\n    consume(p.as_ptr());\n    drop(p);\n    OK"));
        assert!(plan(&out, &BTreeSet::new()).unwrap().sites.is_empty());
        assert!(plan(SIMPLE, &BTreeSet::from(["other".into()]))
            .unwrap()
            .sites
            .is_empty());
    }

    #[test]
    fn keep_native_tags_and_loop_exits() {
        for tag in ["TAG", "0x1234u32", r#"u32::from_le_bytes(*b"rvnE")"#] {
            let src=SIMPLE.replace("TAG",tag)
                .replace("p.is_null()","p == core::ptr::null_mut()")
                .replace("consume(p);","while busy() { if retry() { continue; } consume(core::ptr::addr_of!((*p).field)); break; }");
            let p = plan(&src, &BTreeSet::new()).unwrap();
            assert_eq!(p.sites.len(), 1);
            let out = render(&src, p.edits).unwrap();
            assert!(out.contains(&format!("PoolBuffer::adopt(p, {tag},")));
            assert!(out.contains("(*p.as_ptr()).field"));
        }
    }

    #[test]
    fn refuse_ambiguous_or_escaping_storage() {
        for body in [
            "return p;",
            "return fail;",
            "if transfer() { *out = p; return OK; }",
            "let alias = p as PVOID;",
            "*slot = p;",
            "take(&mut p);",
            "let p = new();",
            "if ready() { ExFreePoolWithTag(p, TAG); }",
            "ExFreePoolWithTag(p, OTHER);",
            "ExFreePool(p);",
            "let later = || consume(p);",
            "macro_call!(p);",
            "IoQueueWorkItem(work, callback, 0, p);",
            "if invalid() { ExFreePoolWithTag(p, TAG); return read(p); }",
            "let TAG = OTHER;",
            "TAG = other();",
            "async { consume(p); };",
            "if b { break; }",
            "foo()?;",
            "#[cfg(a)] consume(p);",
        ] {
            let src = SIMPLE.replace("consume(p);", &format!("{body} consume(p);"));
            assert!(
                plan(&src, &BTreeSet::new()).unwrap().sites.is_empty(),
                "{body}"
            );
        }
        for src in [
            SIMPLE.replace("let p =", "p ="),
            SIMPLE.replace("let p =", "let mut p: PHEADER; p = other(); p ="),
            SIMPLE.replace("let p =", "let mut p = lookup(); p ="),
            SIMPLE.replace("if p.is_null()", "if !p.is_null()"),
            SIMPLE.replace("return OOM;", "warn();"),
            SIMPLE.replace("TAG", "next_tag()"),
            SIMPLE.replace("PVOID, TAG", "PVOID, OTHER"),
            SIMPLE.replace("    OK", "    consume(p); OK"),
            SIMPLE.replace(
                "ExFreePoolWithTag(p as PVOID, TAG);",
                "if done { ExFreePoolWithTag(p, TAG); }",
            ),
        ] {
            assert!(
                plan(&src, &BTreeSet::new()).unwrap().sites.is_empty(),
                "{src}"
            );
        }
        assert!(plan("unsafe fn bad(", &BTreeSet::new()).is_err());
    }

    #[test]
    fn execute_generated_null_early_and_normal_exits() {
        let src = include_str!("pool_fixture.rs.in");
        let p = plan(src, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites.len(), 1);
        let out = render(src, p.edits).unwrap();
        assert_eq!(out.matches("drop(slot);").count(), 2);
        run_fixture(&out);
        // Simulate a future return added without explicit cleanup.
        run_fixture(&out.replacen("drop(slot);", "", 1));
    }
}
