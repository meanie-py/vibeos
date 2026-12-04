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
    calls: BTreeSet<String>,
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
            calls: BTreeSet::new(),
        };
        for n in own_nodes(body) {
            if !matches!(n.kind(), "identifier" | "field_identifier") {
                continue;
            }
            let id = text(n, src);
            if heads.contains(id) {
                func.statics.insert(id.to_owned());
            }
            if MUTATORS.contains(&id) {
                func.mutates = true;
            }
            if LOCK.is_match(id) {
                func.locks = true;
            }
            // A call through a plain name or a path: `foo(..)`, `m::foo(..)`.
            if n.parent().is_some_and(|p| {
                p.kind() == "call_expression"
                    || (p.kind() == "scoped_identifier"
                        && p.parent().is_some_and(|q| q.kind() == "call_expression"))
            }) {
                func.calls.insert(id.to_owned());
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
    let Some(cs) = callers.get(name).filter(|c| !c.is_empty()) else {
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
        for c in &f.calls {
            if c != &f.name {
                if let Some((k, _)) = by_name.get_key_value(c.as_str()) {
                    callers.entry(k).or_default().insert(&f.name);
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
        let ok = callers
            .get(f.name.as_str())
            .filter(|c| !c.is_empty())
            .is_some_and(|cs| {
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
