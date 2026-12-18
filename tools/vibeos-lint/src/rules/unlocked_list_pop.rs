//! A shared `LIST_ENTRY` that one function inserts into under a spin lock, and another
//! pops from without taking that lock.
//!
//! The C this tree ports is often written for one CPU: a consumer raises to DISPATCH_LEVEL
//! and walks or pops a list, and on a uniprocessor that excludes every other thread. On SMP
//! it excludes nothing. usbport's `USBPORT_FlushMapTransfers` popped `MapTransferList` that
//! way while its producer inserted under `MapTransferSpinLock`; at `-smp 2` two CPUs mapped
//! the same transfer, it sat on `Endpoint->TransferList` twice and outlived its free (a
//! cross-linked hang, a garbage-Flink panic, then a SPECIALPOOL use-after-free).
//!
//! Per crate: a list FIELD is "locked" when a function inserts into it
//! (`InsertHeadList`/`InsertTailList`) and acquires a spin lock in the same body; that
//! function's lock fields are the list's locks. A function that pops the same field
//! (`RemoveHeadList`/`RemoveTailList`, directly or through a local bound to the field) and
//! acquires none of those locks is flagged. `ExInterlocked*` producers count as locked
//! under their lock argument. Known blind spot, deliberately accepted: a helper whose
//! CALLER holds the lock is flagged too -- the finding is then a line in the baseline,
//! and reading it confirms the caller.
//!
//! A pop proven safe some other way is waived IN the popping function, per list, with the
//! proof: `// nolint: unlocked-list-pop <Field>: <why>` (the caller holds the lock; an event
//! hands the list over; ...). A waiver with no reason, or naming a list the function does not
//! pop, is itself a finding -- a waiver must not outlive the pop it excuses.
//! For RunToken scopes, only operations inside the lock body count. A pop in
//! the same function after the closure returns is already outside the lock.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use tree_sitter::Node;

pub struct UnlockedListPop;

static INSERT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bInsert(?:Head|Tail)List\s*\(").unwrap());
static POP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bRemove(?:Head|Tail)List\s*\(").unwrap());
static ACQUIRE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:KeAcquire\w*SpinLock\w*|KefAcquireSpinLock\w*|KiAcquireSpinLock|KxAcquireSpinLock|ExAcquireSpinLock\w*|KeTryToAcquireSpinLock\w*|KeAcquireInStackQueuedSpinLock\w*|ExInterlocked(?:Insert|Remove|Pop|Push)\w*)\s*\(",
    )
    .unwrap()
});
/// The last `.Field` / `->Field` in a place expression: `addr_of_mut!((*fdo).MapTransferList)`.
static LAST_FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.(\w+)\s*\)*\s*$").unwrap());
/// `x = core::ptr::addr_of_mut!((*fdo).MapTransferList) as PLIST_ENTRY` (let or plain).
static BIND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:let\s+(?:mut\s+)?)?\b(\w+)\s*(?::[^=;]+)?=\s*(?:&mut\s*|&raw\s+mut\s*|core::ptr::addr_of_mut!\(|::core::ptr::addr_of_mut!\(|ptr::addr_of_mut!\(|addr_of_mut!\()\s*\(?\s*\*[^;]*?\)\s*\.(\w+)").unwrap()
});

fn text<'a>(node: Node<'_>, src: &'a str) -> &'a str {
    &src[node.byte_range()]
}

/// Body with comments blanked (a commented-out acquire holds no lock).
fn code(body: Node<'_>, src: &str) -> String {
    let base = body.start_byte();
    let mut out = text(body, src).as_bytes().to_vec();
    for n in crate::syntax::preorder(body) {
        if matches!(n.kind(), "line_comment" | "block_comment") {
            for b in &mut out[n.start_byte() - base..n.end_byte() - base] {
                if *b != b'\n' {
                    *b = b' ';
                }
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The text of the first argument of the call whose `(` ends at `open`.
fn first_arg(s: &str, open: usize) -> &str {
    let (mut depth, bytes) = (0i32, s.as_bytes());
    for (i, &b) in bytes.iter().enumerate().skip(open) {
        match b {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &s[open + 1..i];
                }
            }
            b',' if depth == 1 => return &s[open + 1..i],
            _ => {}
        }
    }
    ""
}

/// The list FIELD an argument names, through a local binding if it is a bare identifier.
fn field_of(arg: &str, binds: &BTreeMap<String, String>) -> Option<String> {
    let a = arg.trim();
    let a = a.split(" as ").next().unwrap_or(a).trim();
    if a.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return binds.get(a).cloned();
    }
    let a = a.trim_end_matches(|c: char| c == ')' || c.is_whitespace());
    LAST_FIELD
        .captures(&format!("{a})"))
        .map(|c| c[1].to_string())
}

/// Every lock FIELD this body acquires (the last `.Field` of each acquire's lock argument;
/// for `ExInterlocked*` the lock is the LAST argument, so take every field named).
fn locks(c: &str) -> BTreeSet<String> {
    let field = Regex::new(r"\.(\w*(?:Lock|lock)\w*)").unwrap();
    let mut out = BTreeSet::new();
    for m in ACQUIRE.find_iter(c) {
        let open = m.end() - 1;
        let mut depth = 0i32;
        let mut end = c.len();
        for (i, b) in c.bytes().enumerate().skip(open) {
            match b {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = i;
                        break;
                    }
                }
                _ => {}
            }
        }
        for f in field.captures_iter(&c[open..end]) {
            out.insert(f[1].to_string());
        }
        out.insert("*".into()); // "acquires SOME lock" -- an unnamed (local/param) lock
    }
    out
}

/// `// nolint: unlocked-list-pop <Field>: <reason>`; the reason may be empty (then flagged).
static WAIVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"//[ \t]*nolint:[ \t]*unlocked-list-pop\b[ \t]*(\w*)[ \t]*:?[ \t]*([^\n]*)")
        .unwrap()
});

/// Find a lock enclosing this operation. Stop at any unrelated closure:
/// a callback created inside the critical section may execute later.
fn scoped_lock(
    body: Node,
    src: &str,
    offset: usize,
    binds: &BTreeMap<String, String>,
) -> Option<String> {
    let start = body.start_byte() + offset;
    let id = body.descendant_for_byte_range(start, start + 1)?;
    let closure = std::iter::successors(Some(id), |n| n.parent())
        .take_while(|n| *n != body)
        .find(|n| {
            matches!(
                n.kind(),
                "closure_expression" | "async_block" | "function_item"
            )
        })?;
    let args = closure.parent()?;
    if closure.kind() != "closure_expression" || args.kind() != "arguments" {
        return None;
    }
    let method = args.parent()?.child_by_field_name("function")?;
    let name = method.child_by_field_name("field")?;
    if !matches!(text(name, src), "with_spin_lock" | "with_queued_spin_lock") {
        return None;
    }
    let mut cursor = args.walk();
    let mut actual = args
        .named_children(&mut cursor)
        .filter(|n| !matches!(n.kind(), "line_comment" | "block_comment"));
    let lock = actual.next()?;
    if actual.next()? != closure || actual.next().is_some() {
        return None;
    }
    field_of(text(lock, src).trim_end_matches(".cast()"), binds)
}

struct Operation {
    field: String,
    scoped: Option<String>,
}

struct Fn {
    file: String,
    line: usize,
    name: String,
    /// list field -> the waiver's reason (possibly empty), from comments in the body.
    waivers: BTreeMap<String, String>,
    inserts: Vec<Operation>,
    pops: Vec<Operation>,
    locks: BTreeSet<String>,
}

fn functions(src: &str, root: Node<'_>, file: &str) -> Vec<Fn> {
    let mut out = Vec::new();
    for f in crate::syntax::preorder(root).filter(|n| n.kind() == "function_item") {
        let (Some(name), Some(body)) =
            (f.child_by_field_name("name"), f.child_by_field_name("body"))
        else {
            continue;
        };
        let c = code(body, src);
        if !(INSERT.is_match(&c) || POP.is_match(&c)) {
            continue;
        }
        let binds: BTreeMap<String, String> = BIND
            .captures_iter(&c)
            .map(|m| (m[1].to_string(), m[2].to_string()))
            .collect();
        let fields = |re: &Regex| -> Vec<Operation> {
            re.find_iter(&c)
                .filter_map(|m| {
                    Some(Operation {
                        field: field_of(first_arg(&c, m.end() - 1), &binds)?,
                        scoped: scoped_lock(body, src, m.start(), &binds),
                    })
                })
                .collect()
        };
        let waivers = WAIVER
            .captures_iter(text(body, src))
            .map(|m| (m[1].to_string(), m[2].trim().to_string()))
            .collect();
        out.push(Fn {
            file: file.to_string(),
            line: f.start_position().row + 1,
            name: text(name, src).to_string(),
            waivers,
            inserts: fields(&INSERT),
            pops: fields(&POP),
            locks: locks(&c),
        });
    }
    out
}

/// Crate = the directory directly under `sdk/lib/rust/`.
fn crate_of(path: &str) -> &str {
    path.split("sdk/lib/rust/")
        .nth(1)
        .and_then(|r| r.split('/').next())
        .unwrap_or(path)
}

fn judge(fns: &[Fn]) -> Vec<String> {
    // field -> the named locks every locked producer of it takes
    let mut guarded: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for f in fns {
        for insert in &f.inserts {
            for lock in f.locks.iter().filter(|l| *l != "*").chain(&insert.scoped) {
                guarded.entry(&insert.field).or_default().insert(lock);
            }
        }
    }
    let mut out = Vec::new();
    for f in fns {
        for (field, why) in &f.waivers {
            if field.is_empty() || !f.pops.iter().any(|p| &p.field == field) {
                out.push(format!(
                    "{}:{}: {} waives unlocked-list-pop for `{}`, which it does not pop -- name \
                     the popped list's field, or delete the stale waiver",
                    f.file, f.line, f.name, field
                ));
            } else if why.is_empty() {
                out.push(format!(
                    "{}:{}: {} waives unlocked-list-pop for `{}` without a reason -- write the \
                     proof the pop is safe after the colon",
                    f.file, f.line, f.name, field
                ));
            }
        }
        let mut reported = BTreeSet::new();
        for Operation { field, scoped } in &f.pops {
            if f.waivers.get(field).is_some_and(|why| !why.is_empty()) {
                continue;
            }
            let Some(want) = guarded.get(field.as_str()) else {
                continue;
            };
            if f.locks
                .iter()
                .chain(scoped)
                .any(|l| want.contains(l.as_str()))
                || !reported.insert(field)
            {
                continue;
            }
            out.push(format!(
                "{}:{}: {} pops `{}` without the lock its producers insert under ({}): an \
                 IRQL raise is not a lock on SMP -- take it around the pop (or confirm every \
                 caller holds it)",
                f.file,
                f.line,
                f.name,
                field,
                want.iter().copied().collect::<Vec<_>>().join("/")
            ));
        }
    }
    out
}

impl Rule for UnlockedListPop {
    fn name(&self) -> &'static str {
        "scan_unlocked_list_pop"
    }

    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut by_crate: BTreeMap<String, Vec<Fn>> = BTreeMap::new();
        for file in corpus.rust_files() {
            let path = file.resolved_path();
            let s = path.to_string_lossy();
            let base = path
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default();
            if s.contains("/target/") || base.starts_with("bindgen_") || base.starts_with("types_")
            {
                continue;
            }
            if !(file.text.contains("InsertHeadList")
                || file.text.contains("InsertTailList")
                || file.text.contains("RemoveHeadList")
                || file.text.contains("RemoveTailList"))
            {
                continue;
            }
            let tree = file.rust_tree()?;
            by_crate
                .entry(crate_of(&s).to_string())
                .or_default()
                .extend(functions(&file.text, tree.root_node(), &s));
        }
        let mut out: Vec<String> = by_crate.values().flat_map(|f| judge(f)).collect();
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hits(src: &str) -> Vec<String> {
        let tree = crate::syntax::parse(src).unwrap();
        judge(&functions(src, tree.root_node(), "x.rs"))
    }

    const PRODUCER: &str = "unsafe fn Queue(fdo: P, t: T) {\n\
        KeAcquireSpinLock(core::ptr::addr_of_mut!((*fdo).MapTransferSpinLock) as *mut usize, &mut i);\n\
        InsertTailList(core::ptr::addr_of_mut!((*fdo).MapTransferList), core::ptr::addr_of_mut!((*t).TransferLink));\n\
        KeReleaseSpinLock(core::ptr::addr_of_mut!((*fdo).MapTransferSpinLock) as *mut usize, i);\n}\n";

    #[test]
    fn the_usbport_flush_is_flagged() {
        let pop = "unsafe fn Flush(fdo: P) {\n    KeRaiseIrql(DISPATCH_LEVEL as KIRQL, &mut o);\n\
            // KeAcquireSpinLock((*fdo).MapTransferSpinLock) -- a comment is no lock\n\
            MapTransferList = core::ptr::addr_of_mut!((*fdo).MapTransferList) as PLIST_ENTRY;\n\
            RemoveHeadList(MapTransferList);\n}\n";
        let h = hits(&format!("{PRODUCER}{pop}"));
        assert_eq!(h.len(), 1, "{h:?}");
        assert!(
            h[0].contains("Flush pops `MapTransferList`") && h[0].contains("MapTransferSpinLock"),
            "{h:?}"
        );
        // direct argument form too
        let pop2 = "unsafe fn Flush2(fdo: P) { RemoveHeadList(&mut (*fdo).MapTransferList); }";
        assert_eq!(hits(&format!("{PRODUCER}{pop2}")).len(), 1);
    }

    #[test]
    fn a_locked_pop_an_unguarded_list_and_another_lock_are_judged_right() {
        let fixed = "unsafe fn Flush(fdo: P) {\n\
            KeAcquireSpinLockAtDpcLevel(core::ptr::addr_of_mut!((*fdo).MapTransferSpinLock) as *mut usize);\n\
            let l = core::ptr::addr_of_mut!((*fdo).MapTransferList);\n    RemoveHeadList(l);\n}\n";
        assert_eq!(hits(&format!("{PRODUCER}{fixed}")), Vec::<String>::new());
        // a list nobody inserts under a lock is not judged (a local list, a UP-only list)
        let local = "unsafe fn F(fdo: P) { InsertTailList(&mut (*fdo).Other, e); RemoveHeadList(&mut (*fdo).Other); }";
        assert_eq!(hits(local), Vec::<String>::new());
        // popping under a DIFFERENT lock is still flagged
        let other = "unsafe fn Flush(fdo: P) { KeAcquireSpinLock(&mut (*fdo).EndpointSpinLock, &mut i); RemoveHeadList(&mut (*fdo).MapTransferList); }";
        assert_eq!(hits(&format!("{PRODUCER}{other}")).len(), 1);
    }

    #[test]
    fn scoped_lock_only_covers_the_matching_body() {
        let pop = "RemoveHeadList(&raw mut (*fdo).MapTransferList);";
        let scope = |lock: &str, body: &str| {
            format!("run.with_spin_lock((&raw mut (*fdo).{lock}).cast(), || {{ {body} }});")
        };
        let check = |body: &str| hits(&format!("{PRODUCER} unsafe fn Drain() {{ {body} }}"));
        let locked = scope("MapTransferSpinLock", pop);
        assert!(check(&locked).is_empty());
        assert_eq!(check(&scope("OtherLock", pop)).len(), 1);
        assert_eq!(check(&format!("{locked} {pop}")).len(), 1);
        assert_eq!(
            check(&scope(
                "MapTransferSpinLock",
                &format!("later(|| {{ {pop} }})")
            ))
            .len(),
            1
        );
        let producer = scope(
            "MapTransferSpinLock",
            "InsertTailList(&raw mut (*fdo).MapTransferList, e);",
        );
        assert_eq!(
            hits(&format!("fn Add() {{ {producer} }} fn Drain() {{ {pop} }}")).len(),
            1
        );
        assert!(hits(&format!(
            "fn Add() {{ {producer} }} fn Drain() {{ {locked} }}"
        ))
        .is_empty());
    }

    #[test]
    fn a_waiver_needs_the_popped_field_and_a_reason() {
        let pop = |w: &str| {
            format!("{PRODUCER}unsafe fn Flush(fdo: P) {{\n    {w}\n    RemoveHeadList(&mut (*fdo).MapTransferList);\n}}\n")
        };
        let ok = pop("// nolint: unlocked-list-pop MapTransferList: the only caller holds MapTransferSpinLock");
        assert_eq!(hits(&ok), Vec::<String>::new());
        let bare = hits(&pop("// nolint: unlocked-list-pop MapTransferList:"));
        assert!(
            bare.len() == 2 && bare.iter().any(|h| h.contains("without a reason")),
            "{bare:?}"
        );
        let wrong = hits(&pop("// nolint: unlocked-list-pop OtherList: reasons"));
        assert!(
            wrong.len() == 2 && wrong.iter().any(|h| h.contains("does not pop")),
            "{wrong:?}"
        );
    }
}
