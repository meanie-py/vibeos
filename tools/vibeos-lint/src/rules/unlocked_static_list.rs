//! A `static mut` list head (LIST_ENTRY / SINGLE_LIST_ENTRY) mutated by a function that
//! holds no lock, and none of whose in-crate callers do either.
//!
//! The class behind the arm64 0x19 in pnpmgr's plugplay.rs: under SMP two CPUs insert and
//! remove on the same global list and tear its links. Per function (nested `fn` items are
//! their own functions) the rule asks three things: does it name the static (an alias such
//! as `let head = &raw mut X;` still names it), does it call a list mutator, and does it
//! contain a lock primitive? A function that fails only the last is then excused when
//! every in-crate caller is covered, transitively. That is the caller-held-lock idiom.
//! Boot-phase init functions (`...Init<X>`, `Phase<N>`, `DriverEntry`) run before a second
//! CPU or thread can reach the list, so they count as covered. A deliberate exception is
//! marked `// nolint: unlocked-list (why)` on the function's line, the line above it, or in
//! its body.
//!
//! Struct-field heads (device extensions) are deliberately out of scope: there the lock is
//! routinely held by a framework (IoCsq, KeSynchronizeExecution, usbport) that calls the
//! function by pointer, which no in-crate call graph can see.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use tree_sitter::Node;

pub struct UnlockedStaticList;

const HEAD_TYPES: &[&str] = &["LIST_ENTRY", "SINGLE_LIST_ENTRY"];
const MUTATORS: &[&str] = &[
    "InsertHeadList",
    "InsertTailList",
    "RemoveHeadList",
    "RemoveTailList",
    "RemoveEntryList",
    "AppendTailList",
    "PushEntryList",
    "PopEntryList",
];

/// Any identifier containing one of these is a lock primitive (or an interlocked list
/// operation, which is its own lock).
static LOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"Acquire|EnterCritical|CriticalRegion|SpinLock|Guard|RaiseIrql|Interlocked|KeSynchronizeExecution|WaitFor|Semaphore|Mutex|UserEnter|^lock$|^Lock",
    )
    .unwrap()
});
/// A shared hold keeps writers out but lets another inserter in beside this one: samsrv filled its
/// display cache that way.
static SHARED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Shared|_shared$").unwrap());
/// User mode's guards over a closure, the last argument: `ntdll_sys::seh::with_critsec` and
/// `with_resource_exclusive`, and the wrappers the RPC servers build on them.
static CLOSURE_GUARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^with_(?:critsec|\w+_exclusive|\w+_lock)$").unwrap());
/// Boot-phase init: `IopInitPlugPlayEvents`, `PnpInitPhase0`, `IoInitSystem`, `DriverEntry`.
/// NOT `Initialize`: `PiInitializeDevNode` initializes an object at runtime, under SMP, and
/// excusing it hid one of plugplay.rs's five real inserters.
static INIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Init(?:[A-Z_0-9]|$)|Phase\d|^DriverEntry$|InitializeSystem").unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"//\s*nolint:\s*unlocked-list\s*\(").unwrap());

struct Function {
    name: String,
    file: String,
    statics: BTreeSet<String>, // static list heads it names
    mutates: bool,
    locks: bool,
    exempt: bool,
    calls: BTreeMap<String, bool>, // true if every call is inside a known exclusive scope
}

fn text<'a>(node: Node<'_>, src: &'a str) -> &'a str {
    &src[node.byte_range()]
}

/// Every node under `root`, not descending into nested function items.
fn own_nodes(root: Node<'_>) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        out.push(n);
        let mut cursor = n.walk();
        for child in n.children(&mut cursor) {
            if child.kind() != "function_item" {
                stack.push(child);
            }
        }
    }
    out
}

/// `static mut NAME: [path::]LIST_ENTRY` items anywhere in the file.
fn static_heads(root: Node<'_>, src: &str) -> Vec<String> {
    crate::syntax::preorder(root)
        .filter(|n| n.kind() == "static_item")
        .filter(|n| {
            let mut c = n.walk();
            let mutable = n.children(&mut c).any(|k| k.kind() == "mutable_specifier");
            let ty = n
                .child_by_field_name("type")
                .map(|t| text(t, src).rsplit("::").next().unwrap_or("").trim())
                .unwrap_or("");
            mutable && HEAD_TYPES.contains(&ty)
        })
        .filter_map(|n| {
            n.child_by_field_name("name")
                .map(|x| text(x, src).to_owned())
        })
        .collect()
}

/// The new adapters have a visible end. Don't treat a lock closure as
/// covering mutations after it, or a loader guard as live after drop.
fn lock_ranges(nodes: &[Node<'_>], src: &str) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    for &n in nodes.iter().filter(|n| n.kind() == "call_expression") {
        let (Some(callee), Some(args)) = (
            n.child_by_field_name("function"),
            n.child_by_field_name("arguments"),
        ) else {
            continue;
        };
        if callee.kind() == "field_expression" {
            let Some(method) = callee.child_by_field_name("field") else {
                continue;
            };
            let index = match text(method, src) {
                "with_push_lock" => 2,
                "with_resource" => 3,
                "with_exclusive_resource" => 1,
                _ => continue,
            };
            let mut cursor = args.walk();
            let params: Vec<_> = args
                .named_children(&mut cursor)
                .filter(|p| !p.is_extra())
                .collect();
            if index > 1
                && !params
                    .get(1)
                    .is_some_and(|p| text(*p, src) == "Mode::Exclusive")
            {
                continue;
            }
            if let Some(body) = params
                .get(index)
                .filter(|p| p.kind() == "closure_expression")
            {
                ranges.push(body.byte_range());
            }
        } else if CLOSURE_GUARD.is_match(text(callee, src).rsplit("::").next().unwrap_or("")) {
            let mut cursor = args.walk();
            let last = args.named_children(&mut cursor).filter(|p| !p.is_extra()).last();
            ranges.extend(last.filter(|p| p.kind() == "closure_expression").map(|p| p.byte_range()));
        } else if text(callee, src).rsplit("::").next() == Some("enter_loader_section") {
            // Only the serialized loader initialization path can skip entry.
            if !args.named_child(0).is_some_and(|arg| {
                matches!(
                    text(arg, src),
                    "false" | "LdrpInLdrInit != 0" | "InInit != 0"
                )
            }) {
                continue;
            }
            // A named local owns this guard. Stop conservatively on the first
            // mention (move, drop or shadow) or the end of its enclosing block.
            let Some(parent) = n.parent() else { continue };
            let (binding, block) = match parent.kind() {
                "let_declaration" => (parent.child_by_field_name("pattern"), parent.parent()),
                "assignment_expression" => (
                    parent.child_by_field_name("left"),
                    parent.parent().and_then(|p| p.parent()),
                ),
                _ => continue,
            };
            let (Some(binding), Some(block)) = (binding, block) else {
                continue;
            };
            if binding.kind() != "identifier"
                || text(binding, src) == "_"
                || block.kind() != "block"
            {
                continue;
            }
            let end = nodes
                .iter()
                .filter(|p| {
                    p.start_byte() >= n.end_byte()
                        && p.kind() == "identifier"
                        && text(**p, src) == text(binding, src)
                })
                .map(|p| p.start_byte())
                .min()
                .unwrap_or(block.end_byte());
            ranges.push(n.end_byte()..end.min(block.end_byte()));
        }
    }
    ranges
}

fn functions(root: Node<'_>, src: &str, file: &str, heads: &BTreeSet<String>) -> Vec<Function> {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    for f in crate::syntax::preorder(root).filter(|n| n.kind() == "function_item") {
        let (Some(name), Some(body)) =
            (f.child_by_field_name("name"), f.child_by_field_name("body"))
        else {
            continue;
        };
        let name = text(name, src).to_owned();
        let first = f.start_position().row;
        let last = f.end_position().row;
        let marked = (first.saturating_sub(1)..=last)
            .filter_map(|r| lines.get(r))
            .any(|l| NOLINT.is_match(l));
        let mut func = Function {
            exempt: marked || INIT.is_match(&name),
            name,
            file: file.to_owned(),
            statics: BTreeSet::new(),
            mutates: false,
            locks: false,
            calls: BTreeMap::new(),
        };
        let nodes = own_nodes(body);
        let ranges = lock_ranges(&nodes, src);
        for n in nodes {
            if !matches!(n.kind(), "identifier" | "field_identifier") {
                continue;
            }
            let id = text(n, src);
            if heads.contains(id) {
                func.statics.insert(id.to_owned());
            }
            let guarded = ranges.iter().any(|r| r.contains(&n.start_byte()));
            if MUTATORS.contains(&id) && !guarded {
                func.mutates = true;
            }
            if LOCK.is_match(id) && !SHARED.is_match(id) {
                func.locks = true;
            }
            // A call through a plain name or a path: `foo(..)`, `m::foo(..)`.
            if n.parent().is_some_and(|p| {
                p.kind() == "call_expression"
                    || (p.kind() == "scoped_identifier"
                        && p.parent().is_some_and(|q| q.kind() == "call_expression"))
            }) {
                func.calls
                    .entry(id.to_owned())
                    .and_modify(|v| *v &= guarded)
                    .or_insert(guarded);
            }
        }
        out.push(func);
    }
    out
}

/// The crate directory owning `path` (nearest ancestor with a Cargo.toml), relative.
fn crate_of(
    root: &Path,
    path: &Path,
    memo: &mut HashMap<PathBuf, Option<PathBuf>>,
) -> Option<PathBuf> {
    for dir in path.ancestors().skip(1) {
        if dir.as_os_str().is_empty() {
            break;
        }
        let hit = memo.entry(dir.to_owned()).or_insert_with(|| {
            root.join(dir)
                .join("Cargo.toml")
                .is_file()
                .then(|| dir.to_owned())
        });
        if hit.is_some() {
            return hit.clone();
        }
    }
    None
}

/// Is `name` lock-covered: it locks, is exempt, or every in-crate caller is covered.
fn covered(
    name: &str,
    by_name: &BTreeMap<&str, Vec<&Function>>,
    callers: &BTreeMap<&str, BTreeSet<&str>>,
    memo: &mut HashMap<String, bool>,
    stack: &mut Vec<String>,
) -> bool {
    if let Some(&v) = memo.get(name) {
        return v;
    }
    if stack.iter().any(|s| s == name) {
        return true; // a cycle adds no uncovered entry of its own
    }
    let own = by_name
        .get(name)
        .is_some_and(|fs| fs.iter().all(|f| f.locks || f.exempt));
    if own {
        memo.insert(name.to_owned(), true);
        return true;
    }
    let Some(cs) = callers.get(name) else {
        memo.insert(name.to_owned(), false);
        return false;
    };
    stack.push(name.to_owned());
    let r = cs.iter().all(|c| covered(c, by_name, callers, memo, stack));
    stack.pop();
    if stack.is_empty() {
        memo.insert(name.to_owned(), r);
    }
    r
}

/// Findings for one crate's functions.
fn crate_findings(funcs: &[Function]) -> Vec<String> {
    let mut by_name: BTreeMap<&str, Vec<&Function>> = BTreeMap::new();
    for f in funcs {
        by_name.entry(&f.name).or_default().push(f);
    }
    let mut callers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for f in funcs {
        for (c, guarded) in &f.calls {
            if c != &f.name {
                if let Some((k, _)) = by_name.get_key_value(c.as_str()) {
                    // An empty entry means there are callers but all these
                    // edges run under a guard. No entry means unknown callers.
                    let edges = callers.entry(k).or_default();
                    if !guarded {
                        edges.insert(&f.name);
                    }
                }
            }
        }
    }
    let mut memo = HashMap::new();
    let mut out = Vec::new();
    for f in funcs {
        if f.statics.is_empty() || !f.mutates || f.locks || f.exempt {
            continue;
        }
        let ok = callers.get(f.name.as_str()).is_some_and(|cs| {
            cs.iter()
                .all(|c| covered(c, &by_name, &callers, &mut memo, &mut vec![f.name.clone()]))
        });
        if !ok {
            let heads: Vec<&str> = f.statics.iter().map(String::as_str).collect();
            out.push(format!(
                "{}: {} mutates static list {} with no lock held on any path",
                f.file,
                f.name,
                heads.join(",")
            ));
        }
    }
    out
}

impl Rule for UnlockedStaticList {
    fn name(&self) -> &'static str {
        "scan_unlocked_static_list"
    }

    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut memo = HashMap::new();
        let mut crates: BTreeMap<PathBuf, Vec<&crate::SourceFile>> = BTreeMap::new();
        for file in corpus.rust_files() {
            let path = file.resolved_path();
            let s = path.to_string_lossy();
            if s.contains("/target/") || s.contains("-sys/") || s.contains("bindgen") {
                continue;
            }
            if !file.text.contains("fn ") {
                continue; // every other file can be a caller, so crates stay whole
            }
            let key = crate_of(&corpus.root, path, &mut memo).unwrap_or_else(|| path.to_owned());
            crates.entry(key).or_default().push(file);
        }
        let mut out = Vec::new();
        for members in crates.values() {
            // Only a crate that declares a static head (and so says LIST_ENTRY) is parsed.
            let mut heads = BTreeSet::new();
            for file in members.iter().filter(|f| f.text.contains("LIST_ENTRY")) {
                heads.extend(static_heads(file.rust_tree()?.root_node(), &file.text));
            }
            if heads.is_empty() {
                continue;
            }
            let mut funcs = Vec::new();
            for file in members {
                let tree = file.rust_tree()?;
                let path = file.resolved_path().to_string_lossy().into_owned();
                funcs.extend(functions(tree.root_node(), &file.text, &path, &heads));
            }
            out.extend(crate_findings(&funcs));
        }
        out.sort();
        out.dedup();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(src: &str) -> Vec<String> {
        let tree = crate::syntax::parse(src).unwrap();
        let heads: BTreeSet<String> = static_heads(tree.root_node(), src).into_iter().collect();
        crate_findings(&functions(tree.root_node(), src, "x.rs", &heads))
    }

    #[test]
    fn an_unlocked_insert_on_a_static_head_is_flagged() {
        let src = "static mut PENDING: LIST_ENTRY = LIST_ENTRY::new();\n\
            unsafe fn queue(e: *mut LIST_ENTRY) { InsertTailList(&raw mut PENDING, e); }\n";
        assert_eq!(
            scan(src),
            ["x.rs: queue mutates static list PENDING with no lock held on any path"]
        );
    }

    #[test]
    fn an_alias_still_names_the_head() {
        let src = "static mut Q: ntdef::LIST_ENTRY = zeroed();\n\
            unsafe fn pop() { let head = &raw mut Q; RemoveHeadList(head); }\n";
        assert_eq!(scan(src).len(), 1);
    }

    #[test]
    fn a_lock_in_the_function_or_in_every_caller_covers_it() {
        let src = "static mut Q: LIST_ENTRY = zeroed();\n\
            unsafe fn locked() { let o = KeAcquireSpinLockRaiseToDpc(&L); InsertTailList(&raw mut Q, e); }\n\
            unsafe fn helper() { RemoveEntryList(&raw mut Q); }\n\
            unsafe fn a() { ExAcquireFastMutex(&M); helper(); }\n\
            unsafe fn b() { let _g = L.lock(); helper(); }\n";
        assert!(scan(src).is_empty(), "{:?}", scan(src));
    }

    #[test]
    fn the_rpc_servers_guards_cover_their_closure_only_when_exclusive() {
        let src = "static mut Q: LIST_ENTRY = zeroed();
            unsafe fn helper() { RemoveHeadList(&raw mut Q); }
            unsafe fn a() { ntdll_sys::seh::with_critsec(cs, || InsertTailList(&raw mut Q, e)); }
            unsafe fn b() { with_sam_exclusive(|| { helper(); }) }";
        assert!(scan(src).is_empty());
        // samsrv's display cache: two shared holders filled the list at once.
        assert_eq!(scan(&src.replace("_exclusive", "_shared")).len(), 1);
        assert_eq!(scan(&src.replace("helper(); })", "}); helper();")).len(), 1);
        let bare = "static mut Q: LIST_ENTRY = zeroed();
            unsafe fn a() { RtlAcquireResourceShared(r, 1); InsertTailList(&raw mut Q, e); }";
        assert_eq!(scan(bare).len(), 1);
        assert!(scan(&bare.replace("Shared", "Exclusive")).is_empty());
    }

    #[test]
    fn only_the_exclusive_body_covers_mutations_and_calls() {
        let src = "static mut Q: LIST_ENTRY = zeroed();
            unsafe fn helper() { RemoveHeadList(&raw mut Q); }
            unsafe fn run() {
                t.with_resource(r, Mode::Exclusive, true, || helper());
                t.with_push_lock(l, Mode::Exclusive, || InsertTailList(&raw mut Q, e));
                t.with_exclusive_resource(r, || RemoveHeadList(&raw mut Q));
            }";
        assert!(scan(src).is_empty());
        assert_eq!(
            scan(&src.replace("Mode::Exclusive", "Mode::Shared")).len(),
            2
        );
        assert_eq!(
            scan(&src.replace("|| helper());", "|| helper()); helper();")).len(),
            1
        );
        assert_eq!(
            scan(&src.replace("|| helper());", "|| helper()); RemoveHeadList(&raw mut Q);")).len(),
            1
        );
    }

    #[test]
    fn loader_guards_cover_only_their_live_region() {
        let src = "static mut Q: LIST_ENTRY = zeroed();
            unsafe fn helper() { RemoveHeadList(&raw mut Q); }
            unsafe fn inner() { helper(); }
            unsafe fn load() {
                let loader = super::enter_loader_section(false);
                inner();
                drop(loader);
            }";
        assert!(scan(src).is_empty());
        assert!(scan(&src.replace("let loader =", "let loader; loader =")).is_empty());
        assert_eq!(scan(&src.replace("false", "true")).len(), 1);
        assert_eq!(
            scan(&src.replace("drop(loader);", "drop(loader); inner();")).len(),
            1
        );
        assert_eq!(scan(&src.replace("let loader =", "let _ =")).len(), 1);
        assert_eq!(
            scan(&src.replace(
                "let loader = super::enter_loader_section(false);",
                "{ let loader = super::enter_loader_section(false); }"
            ))
            .len(),
            1
        );
    }

    #[test]
    fn one_unlocked_caller_is_enough_to_flag_the_helper() {
        let src = "static mut Q: LIST_ENTRY = zeroed();\n\
            unsafe fn helper() { RemoveEntryList(&raw mut Q); }\n\
            unsafe fn a() { ExAcquireFastMutex(&M); helper(); }\n\
            unsafe fn b() { helper(); }\n";
        assert_eq!(scan(src).len(), 1);
    }

    #[test]
    fn init_paths_interlocked_ops_nolint_and_other_lists_are_clean() {
        let src = "static mut Q: LIST_ENTRY = zeroed();\n\
            static mut S: SINGLE_LIST_ENTRY = zeroed();\n\
            static Q2: LIST_ENTRY = zeroed();\n\
            unsafe fn PnpInitPhase0() { helper(); }\n\
            unsafe fn helper() { InsertTailList(&raw mut Q, e); }\n\
            unsafe fn push() { ExInterlockedPushEntryList(&raw mut S, e, &L); }\n\
            // nolint: unlocked-list (single-threaded RPC worker)\n\
            unsafe fn rpc() { PushEntryList(&raw mut S, e); }\n\
            unsafe fn field(d: *mut Ext) { InsertTailList(&mut (*d).List, e); }\n\
            unsafe fn other() { InsertTailList(&raw mut Q2, e); }\n";
        assert!(scan(src).is_empty(), "{:?}", scan(src));
    }

    #[test]
    fn an_object_initializer_is_not_boot_init() {
        let src = "static mut Q: LIST_ENTRY = zeroed();\n\
            unsafe fn PiInitializeDevNode() { queue(); }\n\
            unsafe fn queue() { InsertHeadList(&raw mut Q, e); }\n";
        assert_eq!(scan(src).len(), 1, "{:?}", scan(src));
    }

    #[test]
    fn a_nested_fn_is_its_own_function() {
        let src = "static mut Q: LIST_ENTRY = zeroed();\n\
            unsafe fn outer() { let g = L.lock(); unsafe fn inner() { InsertTailList(&raw mut Q, e); } }\n";
        assert_eq!(scan(src).len(), 1, "{:?}", scan(src));
    }
}
