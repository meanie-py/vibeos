//! Convert ordinary handle lookups to scoped ownership. The output slot
//! stays raw across the FFI call. Success shadows the slot with
//! an ObRef. A named drop preserves the original unlock / write-back order.
//! Review the native contracts and indirect callees before accepting edits.
use std::{collections::BTreeSet, fs, ops::Range, path::Path};
use tree_sitter::{Node, Parser};

type Edit = (Range<usize>, String);

fn text<'a>(n: Node, src: &'a str) -> &'a str {
    &src[n.byte_range()]
}

fn children(n: Node) -> Vec<Node> {
    let mut c = n.walk();
    n.named_children(&mut c)
        .filter(|n| !matches!(n.kind(), "line_comment" | "block_comment"))
        .collect()
}

fn walk<'a>(n: Node<'a>, f: &mut impl FnMut(Node<'a>)) {
    f(n);
    let mut cursor = n.walk();
    for child in n.named_children(&mut cursor) {
        walk(child, f);
    }
}

fn direct<'a>(call: Node<'a>, src: &str, name: &str) -> Option<Vec<Node<'a>>> {
    (call.kind() == "call_expression" && text(call.child_by_field_name("function")?, src) == name)
        .then(|| children(call.child_by_field_name("arguments").unwrap()))
}

fn lookup<'a>(stmt: Node, src: &'a str) -> Option<(&'a str, &'a str)> {
    let (status, call) = match stmt.kind() {
        "let_declaration" => (
            stmt.child_by_field_name("pattern")?,
            stmt.child_by_field_name("value")?,
        ),
        "expression_statement" => {
            let assignment = stmt.named_child(0)?;
            if assignment.kind() != "assignment_expression" {
                return None;
            }
            (
                assignment.child_by_field_name("left")?,
                assignment.child_by_field_name("right")?,
            )
        }
        _ => return None,
    };
    if status.kind() != "identifier" {
        return None;
    }
    let args = direct(call, src, "ObReferenceObjectByHandle")?;
    if args.len() != 6 {
        return None;
    }
    let mut slot = args[4];
    while slot.kind() == "type_cast_expression" {
        slot = slot.child_by_field_name("value")?;
    }
    let var = match slot.kind() {
        "reference_expression" if text(slot, src).starts_with("&mut ") => {
            slot.child_by_field_name("value")?
        }
        "macro_invocation" => {
            let tree = slot.named_child(1)?;
            let id = tree.named_child(0)?;
            if text(slot, src) != format!("core::ptr::addr_of_mut!({})", text(id, src)) {
                return None;
            }
            id
        }
        _ => return None,
    };
    (var.kind() == "identifier").then(|| (text(status, src), text(var, src)))
}

fn release(stmt: Node, src: &str, var: &str) -> bool {
    if stmt.kind() != "expression_statement" || text(stmt, src).contains('/') {
        return false;
    }
    let Some(call) = stmt.named_child(0) else {
        return false;
    };
    // Both spellings release exactly one ordinary pointer reference.
    // The ntkrnl-sys wrapper selects the x86 fastcall ABI where needed.
    let Some(args) = direct(call, src, "ObDereferenceObject")
        .or_else(|| direct(call, src, "ObfDereferenceObject"))
    else {
        return false;
    };
    let [arg] = args.as_slice() else { return false };
    let value = text(*arg, src);
    value == var
        || value == format!("{var} as PVOID")
        || value == format!("{var} as *mut core::ffi::c_void")
}

fn sibling(mut n: Node, next: bool) -> Option<Node> {
    loop {
        n = if next {
            n.next_named_sibling()?
        } else {
            n.prev_named_sibling()?
        };
        if !matches!(n.kind(), "line_comment" | "block_comment") {
            return Some(n);
        }
    }
}

fn plain_return<'a>(stmt: Node, src: &'a str) -> Option<&'a str> {
    let ret = stmt.named_child(0)?;
    if stmt.kind() != "expression_statement" || ret.kind() != "return_expression" {
        return None;
    }
    let arg = ret.named_child(0)?;
    (arg.kind() == "identifier").then(|| text(arg, src))
}

// A failed copy may exit without a manual release when it returns its own
// status directly. The guard then discharges the lookup on that exit.
// Require the check to be a direct statement in the success block, so
// no nested critical section or other cleanup protocol is inferred.
fn copy_error(ret: Node, body: Node, src: &str) -> Option<()> {
    let stmt = ret.parent()?;
    let block = stmt.parent()?;
    let test = block.parent()?;
    if stmt.kind() != "expression_statement"
        || children(block) != [stmt]
        || test.kind() != "if_expression"
        || test.child_by_field_name("consequence")? != block
        || test.child_by_field_name("alternative").is_some()
        || test.parent()?.kind() != "expression_statement"
        || !direct_or_optional_output(test.parent()?.parent()?, body, src)
    {
        return None;
    }
    let error = ret.named_child(0)?;
    let cond = test.child_by_field_name("condition")?;
    if error.kind() != "identifier"
        || cond.kind() != "let_condition"
        || text(cond.child_by_field_name("pattern")?, src) != format!("Err({})", text(error, src))
    {
        return None;
    }
    let call = cond.child_by_field_name("value")?;
    if call.kind() != "call_expression" {
        return None;
    }
    let mut f = call.child_by_field_name("function")?;
    if f.kind() == "generic_function" {
        f = f.child_by_field_name("function")?;
    }
    matches!(
        text(f, src),
        "probe_write_user" | "safe_copy_to_user" | "write_user"
    )
    .then_some(())
}

fn direct_or_optional_output(block: Node, body: Node, src: &str) -> bool {
    if block == body {
        return true;
    }
    // Also handle one optional output guarded by if !out.is_null().
    let Some(branch) = block.parent() else {
        return false;
    };
    branch.kind() == "if_expression"
        && branch.child_by_field_name("alternative").is_none()
        && branch.child_by_field_name("consequence") == Some(block)
        && branch.parent().and_then(|stmt| stmt.parent()) == Some(body)
        && branch.child_by_field_name("condition").is_some_and(|cond| {
            text(cond, src)
                .strip_prefix('!')
                .and_then(|s| s.strip_suffix(".is_null()"))
                .is_some_and(|name| {
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
        })
}

// Either a positive arm, or the suffix after a direct failure return.
// Only accept the latter in the outer function block. An inner block
// might be one arm of a shared cleanup path.
fn region<'a>(
    stmt: Node<'a>,
    function: Node<'a>,
    src: &str,
    status: &str,
    prior: Option<&str>,
) -> Option<(Node<'a>, usize)> {
    let branch = if stmt.kind() == "expression_statement" {
        stmt.named_child(0)?
    } else {
        stmt
    };
    if branch.kind() != "if_expression" || branch.child_by_field_name("alternative").is_some() {
        return None;
    }
    let cond = text(branch.child_by_field_name("condition")?, src);
    let body = branch.child_by_field_name("consequence")?;
    if cond == format!("{status} >= 0") || cond == format!("NT_SUCCESS({status})") {
        return prior.is_none().then_some((body, body.start_byte() + 1));
    }
    if cond != format!("{status} < 0")
        && cond != format!("!NT_SUCCESS({status})")
        && cond != format!("{status} != STATUS_SUCCESS")
    {
        return None;
    }
    let items = children(body);
    let ret = match (prior, items.as_slice()) {
        (None, [ret]) => *ret,
        (Some(first), [undo, ret]) if release(*undo, src, first) => *ret,
        _ => return None,
    };
    let outer = function.child_by_field_name("body")?;
    if stmt.parent() != Some(outer) || plain_return(ret, src)? != status {
        return None;
    }
    Some((outer, stmt.end_byte()))
}

// For adjacent lookups both scopes must check out. The only extra
// operations admitted in one scope are the other slot's exact lookup
// and releases, which are independently checked in the other scope.
fn scoped_edits(
    body: Node,
    start: usize,
    src: &str,
    var: &str,
    peer: Option<(&str, Node)>,
) -> Option<Vec<Edit>> {
    let end = children(body)
        .into_iter()
        .find(|n| n.start_byte() >= start && release(*n, src, var))?;
    // Allow a conditional release only when the next statement returns
    // a plain status. Keep the exact release order relative to unlocks.
    let mut releases = vec![end];
    let mut exits = Vec::new();
    walk(body, &mut |n| {
        if n.start_byte() < start || n.start_byte() >= end.start_byte() || !release(n, src, var) {
            return;
        }
        if let Some(mut next) = sibling(n, true) {
            if peer.is_some_and(|(other, _)| release(next, src, other)) {
                let Some(ret) = sibling(next, true) else {
                    return;
                };
                next = ret;
            }
            if plain_return(next, src).is_some_and(|id| id != var)
                && n.parent().is_some_and(|p| p.kind() == "block")
            {
                releases.push(n);
                exits.push(next);
            }
        }
    });
    let mut edits = vec![];
    let mut skip = false;
    walk(body, &mut |n| {
        if n.start_byte() < start
            || releases
                .iter()
                .any(|stmt| stmt.byte_range().contains(&n.start_byte()))
        {
            return;
        }
        // The suffix after the terminal release can return or do unrelated
        // work. The old slot itself must stay dead through the end of scope.
        if n.start_byte() >= end.end_byte() {
            if matches!(
                n.kind(),
                "identifier" | "field_identifier" | "shorthand_field_identifier"
            ) && text(n, src).trim_start_matches("r#") == var
            {
                skip = true;
            }
            return;
        }
        match n.kind() {
            "return_expression" if n.parent().is_some_and(|stmt| exits.contains(&stmt)) => {}
            "return_expression"
                if n.start_byte() < end.start_byte() && copy_error(n, body, src).is_some() => {}
            "return_expression"
            | "break_expression"
            | "continue_expression"
            | "try_expression"
            | "closure_expression"
            | "async_block"
            | "function_item"
            | "attribute_item"
            | "yield_expression" => skip = true,
            "macro_invocation" => {
                if !n.child_by_field_name("macro").is_some_and(|m| {
                    matches!(
                        text(m, src),
                        "core::ptr::addr_of" | "core::ptr::addr_of_mut"
                    )
                }) {
                    skip = true;
                }
            }
            "identifier" | "field_identifier" | "shorthand_field_identifier" => {
                let name = text(n, src).trim_start_matches("r#");
                if let Some((other, lookup)) = peer {
                    if (name == "ObReferenceObjectByHandle"
                        && lookup.byte_range().contains(&n.start_byte()))
                        || (matches!(name, "ObDereferenceObject" | "ObfDereferenceObject")
                            && n.parent()
                                .and_then(|call| call.parent())
                                .is_some_and(|stmt| release(stmt, src, other)))
                    {
                        return;
                    }
                }
                if name.starts_with("ObDereference")
                    || name.starts_with("ObReference")
                    || name.starts_with("ObfDereference")
                    || name.starts_with("ObfReference")
                    || matches!(name, "forget" | "into_raw" | "adopt")
                {
                    skip = true;
                }
                if name != var {
                    return;
                }
                // No rebinding, taking the address of the slot, use after
                // the release, assignment, or rewriting a pattern.
                let parent = n.parent().unwrap();
                if n.start_byte() > end.start_byte()
                    || text(n, src) != var
                    || !(parent.kind() == "arguments"
                        || (parent.kind() == "binary_expression"
                            && peer.is_some_and(|(other, _)| {
                                children(parent)
                                    .into_iter()
                                    .any(|id| text(id, src) == other)
                            })
                            && parent
                                .child_by_field_name("operator")
                                .is_some_and(|op| matches!(text(op, src), "==" | "!=")))
                        || (parent.kind() == "type_cast_expression"
                            && parent.parent().is_some_and(|p| {
                                matches!(p.kind(), "let_declaration" | "arguments")
                                    || (p.kind() == "parenthesized_expression"
                                        && p.parent().is_some_and(|d| {
                                            d.kind() == "unary_expression"
                                                && text(d, src).starts_with('*')
                                        }))
                            }))
                        || (parent.kind() == "token_tree"
                            && text(parent, src) == format!("(*{var})")
                            && parent.parent().is_some_and(|tree| {
                                text(tree, src).starts_with(&format!("((*{var})."))
                            }))
                        || (parent.kind() == "unary_expression"
                            && text(parent, src).starts_with('*')))
                {
                    skip = true;
                }
                edits.push((n.byte_range(), format!("{var}.as_ptr()")));
            }
            _ => {}
        }
    });
    if skip || edits.is_empty() {
        return None;
    }
    let line = src[..end.start_byte()].rsplit('\n').next()?;
    if !line.trim().is_empty() {
        return None;
    }
    // Preserve the original release point even when another local has a
    // destructor. This consumes the guard, so an earlier exit also drops it.
    for stmt in releases {
        edits.push((stmt.byte_range(), format!("drop({var});")));
    }
    let guard = format!(
        "\n{line}// SAFETY: the successful handle lookup transferred one reference.\
         \n{line}let Some({var}) = crate::HANDLE_REFS.adopt({var}) else {{\
         \n{line}    return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;\
         \n{line}}};"
    );
    edits.push((start..start, guard));
    Some(edits)
}

#[derive(Default)]
struct Plan {
    edits: Vec<Edit>,
    sites: Vec<(usize, String, String)>,
}

fn parse(src: &str) -> Result<tree_sitter::Tree, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(src, None).ok_or("Rust parse failed")?;
    if tree.root_node().has_error() {
        return Err("Rust parser reported an error, refusing edits".into());
    }
    Ok(tree)
}

fn plan(src: &str, only: &BTreeSet<String>) -> Result<Plan, String> {
    let tree = parse(src)?;
    let mut plan = Plan::default();
    for function in children(tree.root_node())
        .into_iter()
        .filter(|f| f.kind() == "function_item")
    {
        let name = text(function.child_by_field_name("name").unwrap(), src);
        if !name.starts_with("Nt")
            || (!only.is_empty() && !only.contains(name))
            || !function
                .child_by_field_name("return_type")
                .is_some_and(|n| text(n, src) == "NTSTATUS")
            || !children(function).iter().any(|n| {
                n.kind() == "function_modifiers" && text(*n, src) == "unsafe extern \"system\""
            })
        {
            continue;
        }
        walk(function, &mut |block| {
            if block.kind() != "block" {
                return;
            }
            let mut parent = block.parent();
            while let Some(p) = parent {
                if p == function {
                    break;
                }
                if matches!(
                    p.kind(),
                    "closure_expression" | "function_item" | "async_block" | "const_block"
                ) {
                    return;
                }
                parent = p.parent();
            }
            let items = children(block);
            for (i, pair) in items.windows(2).enumerate() {
                let Some((status, var)) = lookup(pair[0], src) else {
                    continue;
                };
                if sibling(pair[0], false).is_some_and(|n| n.kind() == "attribute_item") {
                    continue;
                }
                let Some((body, start)) = region(pair[1], function, src, status, None) else {
                    continue;
                };
                // A later lookup can be the second half of a failed pair.
                // Never rewrite it in isolation when an earlier lookup in
                // this block could still own a count.
                if items[..i].iter().any(|n| lookup(*n, src).is_some()) {
                    continue;
                }
                let site = (pair[0].start_position().row + 1, name.into(), var.into());
                if let Some(edits) = scoped_edits(body, start, src, var, None) {
                    plan.sites.push(site);
                    plan.edits.extend(edits);
                } else if body == block {
                    if let Some((second, other, edits)) =
                        paired(function, src, body, start, var, &items[i + 2..])
                    {
                        plan.sites.push(site);
                        plan.sites.push((second, name.into(), other.into()));
                        plan.edits.extend(edits);
                    }
                }
            }
        });
    }
    Ok(plan)
}

// The second failure must return the first count. Do not infer
// transfers across arbitrary intervening statements or branches.
fn paired<'s>(
    function: Node,
    src: &'s str,
    body: Node,
    start: usize,
    first: &str,
    rest: &[Node],
) -> Option<(usize, &'s str, Vec<Edit>)> {
    let (init, second, check) = match rest {
        [second, check, ..] if lookup(*second, src).is_some() => (None, *second, *check),
        [init, second, check, ..] if init.kind() == "let_declaration" => {
            (Some(*init), *second, *check)
        }
        _ => return None,
    };
    let (status, other) = lookup(second, src)?;
    if first == other {
        return None;
    }
    if let Some(init) = init {
        if text(init.child_by_field_name("pattern")?, src) != other
            || text(init.child_by_field_name("value")?, src) != "core::ptr::null_mut()"
        {
            return None;
        }
    }
    let (_, resume) = region(check, function, src, status, Some(first))?;
    let mut edits = scoped_edits(body, start, src, first, Some((other, second)))?;
    edits.extend(scoped_edits(
        body,
        resume,
        src,
        other,
        Some((first, second)),
    )?);
    Some((second.start_position().row + 1, other, edits))
}

fn render(src: &str, mut edits: Vec<Edit>) -> Result<String, String> {
    edits.sort_by_key(|(r, _)| r.start);
    let mut out = src.to_owned();
    let mut limit = src.len();
    for (r, v) in edits.into_iter().rev() {
        if r.end > limit {
            return Err("overlapping handle scopes".into());
        }
        limit = r.start;
        out.replace_range(r, &v);
    }
    parse(&out)?;
    Ok(out)
}

/// Shared with scan_ob_refcount. Require the ordinary callback pair at the
/// crate root. Matching through aliases or globs needs name resolution.
pub fn has_handle_refs(lib: &str) -> Result<bool, String> {
    let tree = parse(lib)?;
    let mut found = false;
    for item in children(tree.root_node()) {
        if item.kind() != "const_item"
            || !item
                .child_by_field_name("name")
                .is_some_and(|n| text(n, lib) == "HANDLE_REFS")
        {
            continue;
        }
        let Some(value) = item.child_by_field_name("value") else {
            return Ok(false);
        };
        let pair = concat!(
            "kernel_safety::ObjectReferences{",
            "reference:ntkrnl_sys::ob::ObReferenceObject,",
            "dereference:ntkrnl_sys::ob::ObDereferenceObject,}",
        );
        let typed = item
            .child_by_field_name("type")
            .is_some_and(|ty| text(ty, lib) == "kernel_safety::ObjectReferences");
        if found || !typed || text(value, lib).split_whitespace().collect::<String>() != pair {
            return Ok(false);
        }
        found = true;
    }
    Ok(found)
}

pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    let usage = "usage: tools/codegen obref-codemod [--write] [--only NtFunction]... \
                 sdk/lib/rust/CRATE/src/FILE.rs ...";
    let mut write = false;
    let mut only = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut args = args.iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--write" => write = true,
            "--only" => {
                only.insert(args.next().ok_or(usage)?.clone());
            }
            _ if a.starts_with('-') => return Err(usage.into()),
            _ => {
                files.insert(a);
            }
        }
    }
    if files.is_empty() {
        return Err(usage.into());
    }
    let base = root
        .join("sdk/lib/rust")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let mut changes = vec![];
    let mut count = 0;
    let mut matched = BTreeSet::new();
    for file in files {
        let path = root
            .join(file)
            .canonicalize()
            .map_err(|e| format!("{file}: {e}"))?;
        let rel = path.strip_prefix(&base).map_err(|_| usage)?;
        let krate = base.join(rel.iter().next().ok_or(usage)?);
        if !path.starts_with(krate.join("src")) || !file.ends_with(".rs") {
            return Err(usage.into());
        }
        let src = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let plan = plan(&src, &only).map_err(|e| format!("{file}: {e}"))?;
        if plan.sites.is_empty() {
            continue;
        }
        for (line, name, var) in &plan.sites {
            println!("{file}:{line} {name} {var}");
            matched.insert(name.clone());
        }
        count += plan.sites.len();
        let out = render(&src, plan.edits)?;
        if write {
            let lib = fs::read_to_string(krate.join("src/lib.rs")).map_err(|e| e.to_string())?;
            if !has_handle_refs(&lib)? {
                return Err(format!(
                    "{file}: bind crate::HANDLE_REFS to the kernel ObjectReferences pair first"
                ));
            }
            changes.push((path, src, out));
        }
    }
    if !only.is_subset(&matched) {
        return Err(format!(
            "no eligible lookup for {:?}",
            only.difference(&matched).collect::<Vec<_>>()
        ));
    }
    for (path, src, out) in changes {
        if fs::read_to_string(&path).map_err(|e| e.to_string())? != src {
            return Err(format!("{} changed during review", path.display()));
        }
        fs::write(&path, out).map_err(|e| e.to_string())?;
    }
    println!(
        "{} {count} handle references",
        if write { "converted" } else { "would convert" }
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"pub unsafe extern "system" fn NtRead() -> NTSTATUS {
    let mut Event: PKEVENT = core::ptr::null_mut();
    let mut Status = ObReferenceObjectByHandle(h, a, t, m, &mut Event as *mut _ as *mut PVOID, info);
    if Status >= 0 {
        // Never rewrite Event in comments.
        let value = read(Event, (*Event).count, core::ptr::addr_of_mut!((*Event).count));
        ObDereferenceObject(Event as PVOID);
        Status = write_back(value);
    }
    Status
}"#;

    #[test]
    fn require_the_actual_kernel_pair() {
        let binding = "pub(crate) const HANDLE_REFS: kernel_safety::ObjectReferences =
        kernel_safety::ObjectReferences {
            reference: ntkrnl_sys::ob::ObReferenceObject,
            dereference: ntkrnl_sys::ob::ObDereferenceObject,
        };";
        assert!(has_handle_refs(binding).unwrap());
        assert!(
            !has_handle_refs(&binding.replace("ObDereferenceObject", "ObReferenceObject")).unwrap()
        );
        assert!(!has_handle_refs(&format!("/* {binding} */")).unwrap());
        assert!(!has_handle_refs(&format!("mod m {{ {binding} }}")).unwrap());
    }

    #[test]
    fn owner_shadow_exact_release_point_and_second_run() {
        let p = plan(INPUT, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites, vec![(3, "NtRead".into(), "Event".into())]);
        let out = render(INPUT, p.edits).unwrap();
        assert!(out.contains("let Some(Event) = crate::HANDLE_REFS.adopt(Event) else"));
        assert!(out.contains("return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;"));
        assert!(out.contains("// Never rewrite Event in comments."));
        assert!(out.contains("read(Event.as_ptr(), (*Event.as_ptr()).count, core::ptr::addr_of_mut!((*Event.as_ptr()).count))"));
        assert!(out.contains("drop(Event);\n        Status = write_back(value);"));
        assert!(!out.contains("ObDereferenceObject"));
        assert!(plan(&out, &BTreeSet::new()).unwrap().edits.is_empty());
    }

    #[test]
    fn assigned_status_nested_scopes_and_function_filter() {
        let s = INPUT
            .replace("let mut Status =", "Status =")
            .replace("&mut Event as *mut _ as *mut PVOID", "&mut Event")
            .replace("Event as PVOID", "Event")
            .replace("Status = ObReference", "if ready { Status = ObReference")
            .replace("    Status\n}", "    } Status\n}");
        let src = format!("{}\n{}", s, INPUT.replace("NtRead", "NtOther"));
        let p = plan(&src, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites.len(), 2);
        let out = render(&src, p.edits).unwrap();
        assert_eq!(out.matches("drop(Event)").count(), 2);
        let p = plan(&src, &BTreeSet::from(["NtRead".to_string()])).unwrap();
        assert_eq!(p.sites.len(), 1);
        assert_eq!(p.sites[0].1, "NtRead");
    }

    #[test]
    fn one_copy_error_can_return_with_owner_alive() {
        let src = INPUT.replace(
            "        ObDereferenceObject",
            "        if let Err(s) = probe_write_user::<ULONG>(out, value, mode) { return s; }
        ObDereferenceObject",
        );
        let plan_for = |s: &str| plan(s, &BTreeSet::new()).unwrap();
        let p = plan_for(&src);
        assert_eq!(p.sites.len(), 1);
        let out = render(&src, p.edits).unwrap();
        assert!(out.find("adopt(Event)").unwrap() < out.find("return s;").unwrap());
        assert!(out.find("return s;").unwrap() < out.find("drop(Event)").unwrap());
        for input in [
            src.replace("probe_write_user", "transfer"),
            src.replace("return s;", "return Event;"),
            src.replace("return s;", "release(); return s;"),
            src.replace("if let Err", "if guard { if let Err")
                .replace("return s; }", "return s; } }"),
        ] {
            assert!(plan_for(&input).sites.is_empty());
        }
    }

    #[test]
    fn decline_nonlocal_lifetimes_and_ambiguous_pairing() {
        for change in [
            "if cond { return Status; }",
            "let y = other()?;",
            "let shared = &mut Event;",
            "let Event = replacement;",
            "Event = replacement;",
            "stash!(Event);",
            "defer(|| consume(Event));",
            "other.adopt(Event);",
            "ObReferenceObject(Event);",
            "ObDereferenceObject(Event);",
            "ObDereferenceObjectEx(Event, 2);",
            "*out = Event as PVOID;",
            "#[cfg(test)]",
        ] {
            let src = INPUT.replace(
                "ObDereferenceObject(Event",
                &format!("{change}\n        ObDereferenceObject(Event"),
            );
            assert!(
                plan(&src, &BTreeSet::new()).unwrap().sites.is_empty(),
                "{change}"
            );
        }
        for (from, to) in [
            ("Status >= 0", "other >= 0"),
            ("Status >= 0", "Status < 0"),
            ("&mut Event", "&mut Other"),
            ("ObDereferenceObject(Event", "ObDereferenceObject(Other"),
            (
                "ObDereferenceObject(Event as PVOID);",
                "if ok { ObDereferenceObject(Event as PVOID); }",
            ),
            ("write_back(value)", "write_back(Event)"),
            ("if Status", "change(); if Status"),
            ("NtRead", "helper"),
            ("-> NTSTATUS", "-> BOOLEAN"),
            ("let mut Status", "#[cfg(test)] let mut Status"),
            (
                "ObReferenceObjectByHandle",
                "ObReferenceObjectByHandleWithTag",
            ),
        ] {
            let src = INPUT.replace(from, to);
            assert!(
                plan(&src, &BTreeSet::new()).unwrap().sites.is_empty(),
                "{to}"
            );
        }
        assert!(plan("fn unterminated(", &BTreeSet::new()).is_err());
    }

    const SINGLE: &str = r#"unsafe extern "system" fn NtCheck() -> NTSTATUS {
    let s = ObReferenceObjectByHandle(h, a, t, m, core::ptr::addr_of_mut!(obj) as *mut PVOID, info);
    if !NT_SUCCESS(s) { return s; }
    if invalid(obj) {
        unlock();
        ObfDereferenceObject(obj as PVOID);
        return INVALID;
    }
    read(obj);
    if !out.is_null() {
        if let Err(error) = write_user(out, value, mode) { return error; }
    }
    ObDereferenceObject(obj);
    finish()
}"#;

    #[test]
    fn failure_returns_and_multiple_release_paths() {
        for condition in ["!NT_SUCCESS(s)", "s < 0", "s != STATUS_SUCCESS"] {
            let src = SINGLE.replace("!NT_SUCCESS(s)", condition);
            let p = plan(&src, &BTreeSet::new()).unwrap();
            assert_eq!(p.sites.len(), 1);
            let out = render(&src, p.edits).unwrap();
            assert!(out.contains("return s; }\n    // SAFETY"));
            assert!(out.contains("unlock();\n        drop(obj);\n        return INVALID"));
            assert!(out.contains("drop(obj);\n    finish()"));
            assert!(plan(&out, &BTreeSet::new()).unwrap().sites.is_empty());
        }
        for (from, to) in [
            ("return s;", "return other;"),
            ("!NT_SUCCESS(s)", "!NT_SUCCESS(other)"),
            ("addr_of_mut!(obj)", "addr_of_mut!((*ptr).obj)"),
            ("return INVALID;", "use_again(obj); return INVALID;"),
            ("return INVALID;", "return publish(obj);"),
            ("return INVALID;", "continue;"),
            ("finish()", "finish(obj)"),
            ("!out.is_null()", "locked()"),
            ("ObfDereferenceObject", "ObDereferenceObjectDeferDelete"),
            ("read(obj);", "let obj = new_owner();"),
            ("read(obj);", "send!(obj);"),
            ("read(obj);", "let same = obj == other;"),
        ] {
            assert!(
                plan(&SINGLE.replace(from, to), &BTreeSet::new())
                    .unwrap()
                    .sites
                    .is_empty(),
                "{to}"
            );
        }
    }

    #[test]
    fn two_counts_or_no_edit() {
        let src = r#"unsafe extern "system" fn NtPair() -> NTSTATUS {
    let mut s = ObReferenceObjectByHandle(h, a, t, m, &mut first, info);
    if s < 0 { return s; }
    let mut second: PVOID = core::ptr::null_mut();
    s = ObReferenceObjectByHandle(g, a, t, m, &mut second, info);
    if s < 0 { ObDereferenceObject(first); return s; }
    let same = first == second;
    ObDereferenceObject(second);
    ObDereferenceObject(first);
    s
}"#;
        let p = plan(src, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites.len(), 2);
        let out = render(src, p.edits).unwrap();
        assert!(out.contains("if s < 0 { drop(first); return s; }"));
        assert!(out.contains("first.as_ptr() == second.as_ptr()"));
        assert!(out.contains("drop(second);\n    drop(first);"));
        assert!(plan(&out, &BTreeSet::new()).unwrap().sites.is_empty());
        for bad in [
            src.replace("ObDereferenceObject(first); return s;", "return s;"),
            src.replace(
                "ObDereferenceObject(first); return s;",
                "ObDereferenceObject(second); return s;",
            ),
            src.replace("&mut second", "&mut first"),
            src.replace("ObDereferenceObject(second);", "transfer(second);"),
            src.replace("first == second", "first == unrelated"),
            src.replace("core::ptr::null_mut()", "get_existing()"),
        ] {
            assert!(
                plan(&bad, &BTreeSet::new()).unwrap().sites.is_empty(),
                "{bad}"
            );
        }
    }

    // Build and execute the generated code against the shipping owner.
    // The input deliberately has no manual release stub. A skipped edit
    // or a leftover raw release must not compile.
    #[test]
    fn generated_owners_balance_success_and_failure_paths() {
        use std::process::Command;
        let src = include_str!("obref_fixture.rs.in");
        let p = plan(src, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites.len(), 4);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        let dir = std::env::temp_dir().join(format!(
            "vibeos-obref-test-{}-{}",
            std::process::id(),
            now.as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let lib = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../sdk/lib/rust/kernel-safety/src/lib.rs");
        fs::write(dir.join("fixture.rs"), render(src, p.edits).unwrap()).unwrap();
        let run = |command: &mut Command| {
            let output = command.current_dir(&dir).output().unwrap();
            assert!(
                output.status.success(),
                "{command:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        run(Command::new("rustc")
            .args([
                "--edition=2021",
                "--crate-name=kernel_safety",
                "--crate-type=rlib",
            ])
            .arg(lib));
        run(Command::new("rustc").args([
            "--edition=2021",
            "--extern",
            "kernel_safety=libkernel_safety.rlib",
            "fixture.rs",
        ]));
        run(&mut Command::new(dir.join("fixture")));
        fs::remove_dir_all(dir).unwrap();
    }
}
