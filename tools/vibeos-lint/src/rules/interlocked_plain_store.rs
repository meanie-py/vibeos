//! A locally defined `Interlocked*` (or `IoSetCancelRoutine`) whose body is a plain store.
//!
//! The DDK's interlocked family is atomic by contract, and every caller relies on it: two
//! CPUs that both exchange a field must see exactly one old value between them. iomgr-rust
//! defined its own `IoSetCancelRoutine` (DDK: `InterlockedExchangePointer` on
//! `Irp->CancelRoutine`) as `let old = (*irp).CancelRoutine; (*irp).CancelRoutine = new;
//! old`. IoCancelIrp and a driver's clear on another CPU then both claimed the cancel
//! routine: afd completed the IRP twice, BUGCHECK 0x44 under cancelstorm.
//!
//! Flagged: a `fn` (not an extern declaration) named `Interlocked*`, `_Interlocked*`,
//! `Ex[f]Interlocked*` or `IoSetCancelRoutine`, whose body stores through a pointer
//! (`*p = `, `(*p).f = `, `(*p).f[i] = `, `ptr::write*`), and whose code (comments
//! excluded) names nothing atomic: `Atomic`, `asm!`, `compare_exchange`, `fetch_`,
//! `.swap(`, `intrinsics::atomic`, or a spin lock (`ExInterlocked*` legitimately do list
//! operations under one). A one-line delegation to an atomic implementation has no store
//! and is never flagged. Method measured by rpi-bringup over all 379 such definitions in
//! sdk/lib/rust: one hit, the bug.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;
use tree_sitter::Node;

pub struct InterlockedPlainStore;

static NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:_?Interlocked\w*|Exf?Interlocked\w*|IoSetCancelRoutine)$").unwrap()
});
static ATOMIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Atomic|asm!|compare_exchange|fetch_|\.swap\(|intrinsics::atomic|(?i:spin_?lock)")
        .unwrap()
});

fn text<'a>(node: Node<'_>, src: &'a str) -> &'a str {
    &src[node.byte_range()]
}

/// The function body's source with every comment blanked, so a comment saying "atomic"
/// excuses nothing.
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

/// `*p`, `(*p).f`, `(*p).f[i]`, `(*(*p).q).f`: a place reached through a raw deref.
fn through_pointer(place: Node<'_>, src: &str) -> bool {
    match place.kind() {
        "unary_expression" => text(place, src).starts_with('*'),
        "field_expression" => place
            .child_by_field_name("value")
            .is_some_and(|v| through_pointer(v, src)),
        "index_expression" => place
            .named_child(0)
            .is_some_and(|v| through_pointer(v, src)),
        "parenthesized_expression" => place
            .named_child(0)
            .is_some_and(|v| through_pointer(v, src)),
        _ => false,
    }
}

/// Does the body store through a pointer? Nested `fn` items are their own functions.
fn stores(body: Node<'_>, src: &str) -> bool {
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        match n.kind() {
            "assignment_expression" | "compound_assignment_expr" => {
                if n.child_by_field_name("left")
                    .is_some_and(|l| through_pointer(l, src))
                {
                    return true;
                }
            }
            "call_expression" => {
                let callee = n
                    .child_by_field_name("function")
                    .map(|f| text(f, src))
                    .unwrap_or("");
                let last = callee.rsplit("::").next().unwrap_or("");
                let last = last.rsplit('.').next().unwrap_or("");
                if matches!(last, "write" | "write_volatile" | "write_unaligned")
                    && (callee.contains("ptr::") || callee.contains('.'))
                {
                    return true;
                }
            }
            _ => {}
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c).filter(|k| k.kind() != "function_item"));
    }
    false
}

fn scan(src: &str, root: Node<'_>, file: &str) -> Vec<String> {
    let mut out = Vec::new();
    for f in crate::syntax::preorder(root).filter(|n| n.kind() == "function_item") {
        let (Some(name), Some(body)) =
            (f.child_by_field_name("name"), f.child_by_field_name("body"))
        else {
            continue;
        };
        let name = text(name, src);
        if !NAME.is_match(name) || !stores(body, src) || ATOMIC.is_match(&code(body, src)) {
            continue;
        }
        out.push(format!(
            "{file}:{}: {name} is a plain store, not an atomic one: two CPUs can both see the \
             old value (use an Atomic*, compare_exchange/swap, or the ntkrnl_sys atomic \
             implementation)",
            f.start_position().row + 1
        ));
    }
    out
}

impl Rule for InterlockedPlainStore {
    fn name(&self) -> &'static str {
        "scan_interlocked_plain_store"
    }

    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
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
            if !(file.text.contains("Interlocked") || file.text.contains("IoSetCancelRoutine")) {
                continue;
            }
            let tree = file.rust_tree()?;
            out.extend(scan(&file.text, tree.root_node(), &s));
        }
        out.sort();
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hits(src: &str) -> Vec<String> {
        let tree = crate::syntax::parse(src).unwrap();
        scan(src, tree.root_node(), "x.rs")
    }

    #[test]
    fn the_iomgr_cancel_routine_exchange_is_flagged() {
        let src = "pub unsafe fn IoSetCancelRoutine(irp: PIRP, new: PDRIVER_CANCEL) -> PDRIVER_CANCEL {\n\
                   // InterlockedExchangePointer in the DDK; atomic by contract\n\
                   let old = (*irp).CancelRoutine;\n    (*irp).CancelRoutine = new;\n    old\n}\n";
        let h = hits(src);
        assert_eq!(h.len(), 1, "{h:?}");
        assert!(h[0].starts_with("x.rs:1: IoSetCancelRoutine"), "{h:?}");
        assert_eq!(
            hits("fn InterlockedIncrement(p: *mut i32) -> i32 { *p += 1; *p }").len(),
            1
        );
        assert_eq!(hits("fn _InterlockedOr(p: *mut i32, v: i32) -> i32 { let o = *p; (*p.cast::<[i32;1]>())[0] = o | v; o }").len(), 1);
        assert_eq!(hits("fn InterlockedExchange(p: *mut i32, v: i32) -> i32 { let o = *p; core::ptr::write_volatile(p, v); o }").len(), 1);
    }

    #[test]
    fn atomic_bodies_delegations_and_locked_list_ops_are_not() {
        for ok in [
            "fn InterlockedIncrement(p: *mut i32) -> i32 { (*(p as *const AtomicI32)).fetch_add(1, SeqCst) + 1 }",
            "fn InterlockedExchange(p: *mut i32, v: i32) -> i32 { let o: i32; asm!(\"xchg\"); *p = v; o }",
            "fn IoSetCancelRoutine(i: PIRP, n: PDRIVER_CANCEL) -> PDRIVER_CANCEL { ntkrnl_sys::inline::InterlockedExchangePointer(&raw mut (*i).CancelRoutine, n) }",
            "fn ExInterlockedInsertHeadList(h: *mut LIST_ENTRY, e: *mut LIST_ENTRY, l: PKSPIN_LOCK) -> *mut LIST_ENTRY { let i = KeAcquireSpinLockRaiseToDpc(l); (*e).Flink = (*h).Flink; KeReleaseSpinLock(l, i); e }",
            "fn ReadCancel(i: PIRP) -> PDRIVER_CANCEL { (*i).CancelRoutine = None; None }",
            "extern \"C\" { fn InterlockedIncrement(p: *mut i32) -> i32; }",
        ] {
            assert_eq!(hits(ok), Vec::<String>::new(), "{ok}");
        }
    }

    #[test]
    fn a_comment_saying_atomic_excuses_nothing() {
        let src = "fn InterlockedAnd(p: *mut i32, v: i32) -> i32 {\n    // Atomic: compare_exchange loop elided\n    let o = *p; *p = o & v; o\n}";
        assert_eq!(hits(src).len(), 1);
    }
}
