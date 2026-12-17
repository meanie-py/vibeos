//! Convert one shape of handle reference to scoped ownership. The output
//! slot stays raw across the FFI call. Only the success arm shadows it with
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

fn walk(n: Node, f: &mut impl FnMut(Node)) {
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
    if slot.kind() != "reference_expression" || !text(slot, src).starts_with("&mut ") {
        return None;
    }
    let var = slot.child_by_field_name("value")?;
    (var.kind() == "identifier").then(|| (text(status, src), text(var, src)))
}

fn release(stmt: Node, src: &str, var: &str) -> Option<()> {
    if stmt.kind() != "expression_statement" {
        return None;
    }
    let args = direct(stmt.named_child(0)?, src, "ObDereferenceObject")?;
    let [arg] = args.as_slice() else { return None };
    let value = text(*arg, src);
    (value == var || value == format!("{var} as PVOID")).then_some(())
}

// The sole permitted early exit is a failed copy returning its own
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
        || test.parent()?.parent()? != body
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

fn arm_edits(stmt: Node, src: &str, status: &str, var: &str) -> Option<Vec<Edit>> {
    let branch = if stmt.kind() == "expression_statement" {
        stmt.named_child(0)?
    } else {
        stmt
    };
    if branch.kind() != "if_expression"
        || branch.child_by_field_name("alternative").is_some()
        || text(branch.child_by_field_name("condition")?, src) != format!("{status} >= 0")
    {
        return None;
    }
    let body = branch.child_by_field_name("consequence")?;
    let items = children(body);
    let end = *items.iter().find(|n| release(**n, src, var).is_some())?;
    // Decline attributes on the release, embedded comments that an edit
    // could swallow, or a conditional, deferred or second discharge.
    if text(end, src).contains('/')
        || end
            .prev_named_sibling()
            .is_some_and(|n| n.kind() == "attribute_item")
    {
        return None;
    }
    let mut edits = vec![];
    let mut skip = false;
    walk(body, &mut |n| {
        if end.byte_range().contains(&n.start_byte()) {
            return;
        }
        match n.kind() {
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
            "identifier" | "field_identifier" => {
                let name = text(n, src).trim_start_matches("r#");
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
                        || (parent.kind() == "type_cast_expression"
                            && parent.parent().is_some_and(|p| {
                                matches!(p.kind(), "let_declaration" | "arguments")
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
    let start = body.start_byte() + 1;
    let line = src[..end.start_byte()].rsplit('\n').next()?;
    if !line.trim().is_empty() {
        return None;
    }
    // Preserve the original release point even when another local has a
    // destructor. This consumes the guard, so an earlier exit also drops it.
    edits.push((end.byte_range(), format!("drop({var});")));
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
            for pair in children(block).windows(2) {
                let Some((status, var)) = lookup(pair[0], src) else {
                    continue;
                };
                if pair[0]
                    .prev_named_sibling()
                    .is_some_and(|n| n.kind() == "attribute_item")
                {
                    continue;
                }
                if let Some(edits) = arm_edits(pair[1], src, status, var) {
                    plan.sites
                        .push((pair[0].start_position().row + 1, name.into(), var.into()));
                    plan.edits.extend(edits);
                }
            }
        });
    }
    Ok(plan)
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

// Require a reviewed, untagged callback pair at the crate root. Matching
// through a type alias or a glob would require actual name resolution.
fn bound(lib: &str) -> Result<bool, String> {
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
            if !bound(&lib)? {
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
        assert!(bound(binding).unwrap());
        assert!(!bound(&binding.replace("ObDereferenceObject", "ObReferenceObject")).unwrap());
        assert!(!bound(&format!("/* {binding} */")).unwrap());
        assert!(!bound(&format!("mod m {{ {binding} }}")).unwrap());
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

    // Build and execute the generated code against the shipping owner.
    // The input deliberately has no manual release stub. A skipped edit
    // or a leftover raw release must not compile.
    #[test]
    fn generated_owner_releases_once_on_copy_failure() {
        use std::process::Command;
        let src = include_str!("obref_fixture.rs.in");
        let p = plan(src, &BTreeSet::new()).unwrap();
        assert_eq!(p.sites.len(), 1);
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
