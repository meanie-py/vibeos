//! Review direct calls in the same files on both sides of a migration.
//! A hit is a source location, never evidence that a contract was satisfied.
//! No macro expansion, alias resolution or folding of ABI variants.
mod compare;

use crate::{unsafe_boundaries::callee_node, rust_syntax::parse};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use tree_sitter::{Node, Parser};

#[derive(Default, Serialize)]
struct Report {
    files: usize,
    counts: BTreeMap<&'static str, usize>,
    sites: Vec<Site>,
}

#[derive(Serialize)]
struct Site {
    file: String,
    line: usize,
    column: usize,
    caller: String,
    operation: &'static str,
    callee: String,
}

// Keep acquisitions and releases distinct. One owner may replace many
// cleanup paths. Summing them would reward adding extra error returns.
fn marker(name: &str, path: &str) -> Option<&'static str> {
    Some(match name {
        "ObDereferenceObject" | "ObfDereferenceObject" => "native.object_release",
        "ZwClose" => "native.handle_close",
        "ExFreePool" | "ExFreePoolWithTag" => "native.pool_free",
        "KeAcquireSpinLock" | "KfAcquireSpinLock" | "KeAcquireInStackQueuedSpinLock" => {
            "native.spin"
        }
        "ExAcquirePushLockShared" | "ExAcquirePushLockExclusive" => "native.push",
        "ExAcquireResourceSharedLite"
        | "ExAcquireResourceExclusiveLite"
        | "ExEnterCriticalRegionAndAcquireResourceExclusive" => "native.resource",
        "KeAcquireGuardedMutex" | "ExAcquireFastMutex" => "native.mutex",
        "KeWaitForSingleObject" => "native.wait",
        "IoSkipCurrentIrpStackLocation" => "native.skip_stack",
        "UserRefObjectCo" => "native.window",
        "UserLeaveCo" => "native.leave_user",
        "capture_from_user" | "publish_to_user" => "native.user_copy",
        "with_user_ptr" | "with_user_slice"
            if path
                .rsplit_once('.')
                .is_some_and(|(target, _)| target.trim() == "CALLER") =>
        {
            "typed.user_buffer"
        }
        "call_and_probe_callback_reply" => "typed.callback_reply",
        "array" | "new" if path.contains("ByteLen::") => "typed.byte_len",
        "open"
            if matches!(
                path,
                "crate::kernel_handles().open" | "kernel_handles().open"
            ) =>
        {
            "typed.kernel_handle"
        }
        "try_buffer" => "typed.pool_buffer",
        "adopt" if path.ends_with("PoolBuffer::adopt") => "typed.pool_buffer",
        "adopt" | "acquire"
            if ["HANDLE_REFS", "DRIVER_REFS", "OBJECTS"].iter().any(|v| {
                path.rsplit_once('.')
                    .is_some_and(|(p, _)| p.rsplit("::").next() == Some(*v))
            }) =>
        {
            "typed.object"
        }
        "with_spin_lock" | "with_queued_spin_lock" => "typed.spin",
        "with_guarded_mutex" | "with_fast_mutex" => "typed.mutex",
        "with_push_lock" => "typed.push",
        "with_resource" | "with_exclusive_resource" | "with_deferred_vcb" => "typed.resource",
        "wait_event" | "with_permit" | "with_mutant" => "typed.wait",
        "with_lower" if path.ends_with("forward::with_lower") => "typed.forward",
        "dispatch" if path.ends_with("irp::dispatch") => "typed.irp",
        "with_window" => "typed.window",
        "outside_user" => "typed.leave_user",
        "lock_dc" | "try_lock_dc" | "share_bitmap" => "typed.gdi",
        "with_units" => "typed.unicode",
        "probe_capture_bytes" | "probe_write_bytes" => "typed.caller_buffer",
        "capture_args" => "typed.guest_args",
        "enter_loader_section" => "typed.loader_section",
        "acquire" if path.ends_with("LoaderLock::acquire") => "typed.loader",
        "allocate" if path.ends_with("HeapBlock::allocate") => "typed.heap",
        "increment" | "sample" if path.contains("CpuCounter::") => "typed.cpu_counter",
        "current_number" | "current_activity" | "current_mhz" | "current_fault_activity"
            if path.contains("cpu::") =>
        {
            "typed.cpu_snapshot"
        }
        _ => return None,
    })
}

// Explicit host-only items in shipping source share code with the kernel.
// Ignore their calls. Other cfg expressions are retained for review.
fn host_only(s: &str) -> bool {
    matches!(
        s.split_whitespace().collect::<String>().as_str(),
        "#[test]"
            | "#[kani::proof]"
            | "#[cfg(test)]"
            | "#[cfg(kani)]"
            | "#[cfg(any(test,kani))]"
            | "#[cfg(any(kani,test))]"
    )
}

// The repo's fastcall_fn! macro wraps one Rust function in two cfg
// declarations. Expose the shared source body once, preserving every
// byte offset and newline. Other macro arguments stay opaque.
fn source_tree(parser: &mut Parser, src: &str) -> Option<tree_sitter::Tree> {
    let tree = parse(parser, src)?;
    let mut shadow = None;
    let mut cursor = tree.walk();
    for item in tree.root_node().named_children(&mut cursor) {
        if item.kind() != "macro_invocation"
            || !item
                .child_by_field_name("macro")
                .is_some_and(|m| &src[m.byte_range()] == "fastcall_fn")
        {
            continue;
        }
        let args = item.named_child(1)?;
        if args.kind() != "token_tree" || !src[args.byte_range()].starts_with('{') {
            continue;
        }
        let bytes = shadow.get_or_insert_with(|| src.as_bytes().to_owned());
        for b in &mut bytes[item.start_byte()..=args.start_byte()] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
        bytes[args.end_byte() - 1] = b' ';
    }
    drop(cursor);
    match shadow {
        None => Some(tree),
        Some(bytes) => parse(parser, std::str::from_utf8(&bytes).ok()?),
    }
}

impl Report {
    fn add_source(&mut self, parser: &mut Parser, file: &str, src: &str) -> Result<(), String> {
        let tree = source_tree(parser, src)
            .filter(|t| !t.root_node().has_error())
            .ok_or_else(|| format!("{file}: Rust parse failed"))?;
        self.visit(tree.root_node(), src, file, "");
        self.files += 1;
        Ok(())
    }

    fn visit<'a>(&mut self, n: Node, src: &'a str, file: &str, mut caller: &'a str) {
        let text = |x: Node| &src[x.byte_range()];
        match n.kind() {
            "token_tree" | "macro_definition" | "macro_invocation" => return,
            "function_item" | "mod_item" | "impl_item" => {
                let mut prev = n.prev_named_sibling();
                while let Some(attr) = prev {
                    match attr.kind() {
                        "attribute_item" if host_only(text(attr)) => return,
                        "attribute_item" | "line_comment" | "block_comment" => {
                            prev = attr.prev_named_sibling()
                        }
                        _ => break,
                    }
                }
                if n.kind() == "function_item" {
                    caller = text(n.child_by_field_name("name").unwrap());
                }
            }
            "call_expression" if !caller.is_empty() => {
                let f = n.child_by_field_name("function").unwrap();
                if let Some(ident) = callee_node(f) {
                    let name = text(ident);
                    // lock_dc delegates to try_lock_dc. Only the outer call
                    // represents an acquisition in a consumer.
                    if name == "try_lock_dc" && caller == "lock_dc" {
                        return;
                    }
                    if let Some(operation) = marker(name, text(f)) {
                        let point = ident.start_position();
                        *self.counts.entry(operation).or_default() += 1;
                        self.sites.push(Site {
                            file: file.into(),
                            line: point.row + 1,
                            column: point.column + 1,
                            caller: caller.into(),
                            operation,
                            callee: name.into(),
                        });
                    }
                }
            }
            _ => {}
        }
        let mut c = n.walk();
        for child in n.named_children(&mut c) {
            self.visit(child, src, file, caller);
        }
    }
}

pub(crate) fn cli(root: &Path, files: &[String]) -> Result<u8, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    if files.first().is_some_and(|f| f == "--compare") {
        return compare::cli(root, &mut parser, &files[1..]);
    }
    if files.is_empty() {
        return Err("usage: tools/codegen unsafe-census --adoption FILE.rs ...".into());
    }
    let mut report = Report::default();
    for file in files.iter().collect::<BTreeSet<_>>() {
        let src = std::fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        report.add_source(&mut parser, file, &src)?;
    }
    serde_json::to_writer(std::io::stdout().lock(), &report).map_err(|e| e.to_string())?;
    println!();
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locations_distinguish_operations_and_omit_examples() {
        let src = r#"
            extern "C" {fn ExFreePool(x:*mut u8);}
            fn f(){
                // ObDereferenceObject(x);
                trace!("with_window()", ExFreePool(x));
                let _ = crate::HANDLE_REFS.adopt(x);
                other.adopt(x);
                let _ = PoolBuffer::adopt(y, tag, free);
                token.with_resource(x, mode, true, || { ExFreePool(z); });
                capture_args::<4>(args);
            }
            fastcall_fn! { unsafe fn wrapped(){ token.with_push_lock(lock, mode, f); } }
            #[cfg(any(test, kani))]
            mod tests { fn hidden() {ExFreePool(x);} }
            #[test]
            fn omitted(){ ExFreePool(x); }
        "#;
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let tree = source_tree(&mut p, src).unwrap();
        assert!(!tree.root_node().has_error());
        let mut r = Report::default();
        r.visit(tree.root_node(), src, "example.rs", "");
        assert_eq!(r.sites.len(), 6);
        assert_eq!(r.sites[5].caller, "wrapped");
        assert_eq!(r.sites[5].line, 12);
        assert!(r.sites[..5].iter().all(|s| s.caller == "f"));
        assert_eq!(r.sites[0].line, 6);
        assert_eq!(r.counts["native.pool_free"], 1);
        assert_eq!(r.counts["typed.object"], 1);
        assert_eq!(r.counts["typed.guest_args"], 1);
    }

    #[test]
    fn distinguish_kernel_handle_opens_from_unrelated_methods() {
        let src = "fn f() {
            ntkrnl_sys::ddk::ZwClose(h);
            crate::kernel_handles().open(token, opener);
            kernel_handles().open(token, opener);
            other_kernel_handles().open(token, opener);
            file.open();
        }";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut r = Report::default();
        r.add_source(&mut p, "example.rs", src).unwrap();
        assert_eq!(r.counts["native.handle_close"], 1);
        assert_eq!(r.counts["typed.kernel_handle"], 2);
        assert_eq!(r.sites.len(), 3);
    }

    #[test]
    fn count_protected_copies_and_typed_transfers_separately() {
        let src = "fn f() {
            crate::copy::capture_from_user(dst, src, n);
            crate::copy::publish_to_user(dst, src, n);
            CALLER.with_user_ptr(p, |out| out.write(x));
            CALLER.with_user_slice(p, 2, |src| src.read_into(dst));
            other.with_user_ptr(p, callback);
        }";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut r = Report::default();
        r.add_source(&mut p, "example.rs", src).unwrap();
        assert_eq!(r.counts["native.user_copy"], 2);
        assert_eq!(r.counts["typed.user_buffer"], 2);
        assert_eq!(r.sites.len(), 4);
    }

    #[test]
    fn track_consumer_calls_once_per_extent_and_reply() {
        let src = "fn f() {
            let n = kernel_safety::ByteLen::array::<Point>(count)?.checked_add(header)?;
            let other = ByteLen::new(width)?.checked_mul(count)?;
            let buf = pool.try_buffer::<Point>(n)?;
            call_and_probe_callback_reply(id, p, len, size, |r| r.copy::<4>());
            Other::array::<Point>(n);
        }";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut r = Report::default();
        r.add_source(&mut p, "example.rs", src).unwrap();
        assert_eq!(r.counts["typed.pool_buffer"], 1);
        assert_eq!(r.counts["typed.byte_len"], 2);
        assert_eq!(r.counts["typed.callback_reply"], 1);
        assert_eq!(r.sites.len(), 4);
    }

    #[test]
    fn count_both_sides_of_blocking_resource_adoption() {
        let src = "fn f() {
            ExEnterCriticalRegionAndAcquireResourceExclusive(r);
            token.with_exclusive_resource(r, body);
        }";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut r = Report::default();
        r.add_source(&mut p, "example.rs", src).unwrap();
        assert_eq!(r.counts["native.resource"], 1);
        assert_eq!(r.counts["typed.resource"], 1);
    }

    #[test]
    fn point_at_the_identifier_even_on_multiline_receivers() {
        let src = "fn f() {
    value
        .with_units(read);
    crate::HeapBlock::allocate(h, n, a, f);
}";
        let mut p = Parser::new();
        p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let mut r = Report::default();
        r.add_source(&mut p, "example.rs", src).unwrap();
        assert_eq!(r.sites.len(), 2);
        assert_eq!((r.sites[0].line, r.sites[0].column), (3, 10));
        for site in &r.sites {
            let line = src.lines().nth(site.line - 1).unwrap();
            assert!(line[site.column - 1..].starts_with(site.callee.as_str()));
        }
    }

    #[test]
    fn direct_loader_sections_are_distinct_from_cookie_locks() {
        assert_eq!(
            marker("enter_loader_section", "super::enter_loader_section"),
            Some("typed.loader_section")
        );
        assert_eq!(
            marker("acquire", "LoaderLock::acquire"),
            Some("typed.loader")
        );
        assert_eq!(marker("enter_section", "LoaderLock::enter_section"), None);
    }
}
