//! `tools/codegen apply-dead-assignments`: remove the `unused_assignments` sites the C
//! proves harmless.
//!
//! INPUT is `tools/codegen rank-unused-assignments --json`. Only rows whose verdict says the
//! C has the same dead write (C_DEAD) or no initializer at all (C_NO_INIT) are touched;
//! everything the ranker could not clear is left for a human.
//!
//! WHAT IT DOES, per shape:
//!
//! - DEAD_INIT `let mut x: T = <pure>;` -> `let mut x: T;`. rustc's definite-initialization
//!   check then proves it -- `x`, `&x` and `&mut x` before a write are E0381 -- on every
//!   arch that still compiles, EXCEPT through a raw borrow: `addr_of_mut!(x)` / `&raw mut x`
//!   of an uninitialized local COMPILES, and the callee it is handed to may read the initial
//!   value (an in/out size like samsrv's `&raw mut Length`). So a variable raw-borrowed
//!   before it is written keeps its initializer (SKIP). "Written" means a plain `x = ..;`
//!   statement in the `let`'s own block ahead of every raw borrow: straight-line code there
//!   runs before anything after it on every path, so no borrow can see the initial value. A
//!   write inside a branch or loop does not count (acpi's `old_status`, scsiport's
//!   `UlongData` were removable by this rule and refused by the older fn-wide one). A site
//!   that no longer compiles goes back by hand (or `--skip`).
//! - DEAD_STORE `x = <pure>;` -> deleted.
//! - LOST_CALL `x = f(..);` -> `f(..);` (the call stays; only the dead store goes, along with
//!   any cast of the result). A pure-looking DEAD_STORE whose rhs is a call is treated the
//!   same way.
//!
//! DEAD_STORE / LOST_CALL are NOT proven by the compiler: rustc's liveness cannot see a read
//! through a raw pointer that already exists (cdfs's SEH cleanup flags are read as
//! `*p_UnlockVcb` from a finally block; cdrom's `fourByte = &allocationLength as *mut _` is
//! read after the write it calls dead). So a store is only removed when no pointer to the
//! variable can be live at it: none taken earlier in the fn, none anywhere in a loop around
//! it. A borrow AFTER the write needs no guard -- rustc counts it as the read. The rest are
//! SKIP for a human, never guessed; in practice they are where to look for aliasing UB (a
//! direct write to a local while a raw pointer to it is live).
//!
//! Only PURE right-hand sides are removed -- literals, paths, casts/negations of those,
//! `null[_mut]()`, `zeroed()`, struct/array/tuple literals of pure parts. A call's side
//! effect is never dropped.
//!
//! ```text
//! tools/codegen rank-unused-assignments <full.log x3> --json > rank.json
//! tools/codegen apply-dead-assignments rank.json [--dry-run] [--skip path:line ...]
//! ```
//!
//! Ported from tools/apply_dead_assignments.py (now a facade) and proven byte-identical
//! against it on stdout, stderr, exit code and the rewritten tree.

use regex::Regex;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser, Tree};

const HARMLESS: [&str; 2] = ["C_DEAD", "C_NO_INIT"];
const LOOPS: [&str; 3] = ["loop_expression", "while_expression", "for_expression"];
const PURE_METHODS: [&str; 11] = [
    "add",
    "sub",
    "offset",
    "byte_add",
    "byte_sub",
    "wrapping_add",
    "wrapping_sub",
    "wrapping_offset",
    "cast",
    "cast_mut",
    "cast_const",
];
const TYPE_NODES: [&str; 8] = [
    "primitive_type",
    "type_identifier",
    "scoped_type_identifier",
    "pointer_type",
    "generic_type",
    "reference_type",
    "array_type",
    "tuple_type",
];

/// One rewrite: replace `src[start..end]` with `rep`. `row` indexes the plan's rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub rep: Vec<u8>,
    pub row: usize,
}

/// A ranked site, the fields the plan reads.
#[derive(Debug, Clone)]
pub struct Row {
    pub path: String,
    pub line: i64,
    pub var: String,
    pub shape: String,
}

fn parse(src: &[u8]) -> Tree {
    let mut p = Parser::new();
    p.set_language(&tree_sitter_rust::LANGUAGE.into())
        .expect("tree-sitter-rust grammar");
    p.parse(src, None).expect("tree-sitter parse")
}

/// `n.text.decode("utf8", "replace")`: every node here comes from a tree whose source has
/// the file's own bytes at the node's offsets (see `reparse`).
fn text(n: Node, src: &[u8]) -> String {
    String::from_utf8_lossy(&src[n.start_byte()..n.end_byte()]).into_owned()
}

fn children(n: Node) -> Vec<Node> {
    let mut c = n.walk();
    n.children(&mut c).collect()
}

fn named(n: Node) -> Vec<Node> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}

fn pure(n: Node, src: &[u8]) -> bool {
    match n.kind() {
        "integer_literal" | "float_literal" | "boolean_literal" | "char_literal"
        | "string_literal" | "identifier" | "scoped_identifier" | "field_identifier"
        | "unit_expression" => true,
        // `-x` / `!x` / `(x)` / `x as T` / `a + b`: the operands decide (`*p` is a deref -- a
        // read, but a read has no side effect, so it is still safe to drop).
        "parenthesized_expression"
        | "unary_expression"
        | "type_cast_expression"
        | "binary_expression" => named(n)
            .into_iter()
            .filter(|c| !TYPE_NODES.contains(&c.kind()))
            .all(|c| pure(c, src)),
        "field_expression" => n.child_by_field_name("value").is_some_and(|v| pure(v, src)),
        "call_expression" => {
            let f = n.child_by_field_name("function");
            let argl = n
                .child_by_field_name("arguments")
                .map(named)
                .unwrap_or_default();
            if let Some(f) = f.filter(|f| f.kind() == "field_expression") {
                // `p.wrapping_add(n)` / `(p as usize).add(..)`: pointer arithmetic, no effect.
                let meth = f.child_by_field_name("field");
                let recv = f.child_by_field_name("value");
                return meth.is_some_and(|m| PURE_METHODS.contains(&text(m, src).as_str()))
                    && recv.is_some_and(|r| pure(r, src))
                    && argl.iter().all(|a| pure(*a, src));
            }
            static GENERIC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"::<.*>$").unwrap());
            static CALLS: LazyLock<Regex> =
                LazyLock::new(|| Regex::new(r"(^|::)(null|null_mut|zeroed|uninit)$").unwrap());
            f.is_some_and(|f| CALLS.is_match(&GENERIC.replace(&text(f, src), "")))
                && argl.is_empty()
        }
        "array_expression" | "tuple_expression" => named(n).into_iter().all(|c| pure(c, src)),
        "struct_expression" => n
            .child_by_field_name("body")
            .is_some_and(|b| named(b).into_iter().all(|c| pure(c, src))),
        "field_initializer" => n.child_by_field_name("value").is_some_and(|v| pure(v, src)),
        "shorthand_field_initializer" => true,
        "base_field_initializer" => named(n).into_iter().all(|c| pure(c, src)),
        "unsafe_block" => named(n)
            .last()
            .is_some_and(|b| b.kind() == "block" && pure_block(*b, src)),
        "block" => pure_block(n, src),
        _ => false,
    }
}

fn pure_block(b: Node, src: &[u8]) -> bool {
    let kids: Vec<Node> = named(b)
        .into_iter()
        .filter(|c| !matches!(c.kind(), "line_comment" | "block_comment"))
        .collect();
    kids.len() == 1 && pure(kids[0], src)
}

fn spans(n: Node, line: i64) -> bool {
    n.start_position().row as i64 <= line - 1 && line - 1 <= n.end_position().row as i64
}

/// A macro's token tree as Rust, PADDED so byte offsets and lines are the file's own:
/// `stdmethod! { fn f(..) { .. } }` hides a whole COM method from tree-sitter. None when the
/// body is not plain Rust (a `macro_rules!` body with `$x` metavariables).
fn reparse(src: &[u8], tt: Node) -> Option<Tree> {
    let (s, e) = (tt.start_byte() + 1, tt.end_byte() - 1);
    let mut padded: Vec<u8> = src[..s]
        .iter()
        .map(|&b| if b == b'\n' { b'\n' } else { b' ' })
        .collect();
    padded.extend_from_slice(&src[s..e]);
    let tree = parse(&padded);
    (!tree.root_node().has_error()).then_some(tree)
}

/// Walk the nodes of `root` spanning `line`, stopping at macros: `on` sees each spanning
/// node, and each macro invocation's token tree (not descended into).
fn spanning<'t>(
    root: Node<'t>,
    line: i64,
    on: &mut dyn FnMut(Node<'t>),
    tt: &mut dyn FnMut(Node<'t>),
) {
    if !spans(root, line) {
        return;
    }
    on(root);
    match root.kind() {
        "macro_invocation" => {
            if let Some(t) = children(root)
                .into_iter()
                .find(|c| c.kind() == "token_tree")
            {
                tt(t);
            }
        }
        "macro_definition" => {}
        _ => {
            for c in children(root) {
                spanning(c, line, on, tt);
            }
        }
    }
}

/// Every macro token tree on `line`'s path that reparses as Rust, nested ones included.
fn macro_trees(src: &[u8], tree: &Tree, line: i64) -> Vec<Tree> {
    let mut trees: Vec<Tree> = vec![];
    let mut next = 0;
    let mut found = vec![];
    spanning(tree.root_node(), line, &mut |_| {}, &mut |t| {
        found.extend(reparse(src, t))
    });
    loop {
        trees.append(&mut found);
        if next == trees.len() {
            return trees;
        }
        let root = trees[next].root_node();
        spanning(root, line, &mut |_| {}, &mut |t| {
            found.extend(reparse(src, t))
        });
        next += 1;
    }
}

/// Nodes spanning `line` that satisfy `ok`, looking inside macro token trees too. Only ever
/// counted, so the order across trees does not matter.
fn find<'t>(
    tree: &'t Tree,
    extra: &'t [Tree],
    line: i64,
    ok: &dyn Fn(Node) -> bool,
) -> Vec<Node<'t>> {
    let mut out = vec![];
    for t in std::iter::once(tree).chain(extra) {
        spanning(
            t.root_node(),
            line,
            &mut |n| {
                if ok(n) {
                    out.push(n)
                }
            },
            &mut |_| {},
        );
    }
    out
}

fn enclosing_fn(n: Node) -> Option<Node> {
    let mut p = n.parent();
    while let Some(q) = p {
        if q.kind() == "function_item" {
            return Some(q);
        }
        p = q.parent();
    }
    None
}

/// `x = ..` or a field store into it, `x.a.b = ..` (rustc names the local).
fn lhs_is(mut lhs: Node, var: &str, src: &[u8]) -> bool {
    while lhs.kind() == "field_expression" {
        match lhs.child_by_field_name("value") {
            Some(v) => lhs = v,
            None => return false,
        }
    }
    lhs.kind() == "identifier" && text(lhs, src) == var
}

/// The call a store's rhs IS, through parens and an `as` cast: `(F)(..) as u8`.
fn call_of(mut n: Node) -> Option<Node> {
    while matches!(
        n.kind(),
        "parenthesized_expression" | "type_cast_expression"
    ) {
        n = *named(n).first()?;
    }
    (n.kind() == "call_expression").then_some(n)
}

/// Python's `re` on bytes: `\b` and `\s` are ASCII, and the lookahead backtracks.
/// fancy-regex takes no `(?-u)`, so the `\b` after an identifier is spelled as what it means
/// there: the next byte is not an ASCII word byte.
fn borrows(var: &str) -> Rc<fancy_regex::Regex> {
    const B: &str = "(?![A-Za-z0-9_])";
    thread_local!(static CACHE: RefCell<HashMap<String, Rc<fancy_regex::Regex>>> = Default::default());
    if let Some(re) = CACHE.with(|c| c.borrow().get(var).cloned()) {
        return re;
    }
    let v = fancy_regex::escape(var);
    let re = Rc::new(fancy_regex::Regex::new(&format!(
        r"&[ \t\n\r\x0b\x0c]*(mut[ \t\n\r\x0b\x0c]+|raw[ \t\n\r\x0b\x0c]+(const|mut)[ \t\n\r\x0b\x0c]+)?{v}{B}(?![ \t\n\r\x0b\x0c]*[(\[])|addr_of(_mut)?![ \t\n\r\x0b\x0c]*\([ \t\n\r\x0b\x0c]*{v}{B}"
    ))
    .unwrap());
    CACHE.with(|c| c.borrow_mut().insert(var.to_owned(), re.clone()));
    re
}

fn raw_borrows(var: &str) -> Rc<Regex> {
    thread_local!(static CACHE: RefCell<HashMap<String, Rc<Regex>>> = Default::default());
    if let Some(re) = CACHE.with(|c| c.borrow().get(var).cloned()) {
        return re;
    }
    let v = regex::escape(var);
    let re = Rc::new(Regex::new(&format!(
        r"(?-u)&raw[ \t\n\r\x0b\x0c]+(const|mut)[ \t\n\r\x0b\x0c]+{v}\b|addr_of(_mut)?![ \t\n\r\x0b\x0c]*\([ \t\n\r\x0b\x0c]*{v}\b"
    ))
    .unwrap());
    CACHE.with(|c| c.borrow_mut().insert(var.to_owned(), re.clone()));
    re
}

/// Match starts in `fn_`'s source, as file offsets. The source is text (`str`) because the
/// patterns are ASCII; a non-UTF-8 file decodes lossily, which only matters if a borrow
/// spells the variable with invalid bytes -- it cannot.
fn starts_fancy(re: &fancy_regex::Regex, hay: &str, base: usize) -> Vec<usize> {
    re.find_iter(hay)
        .filter_map(|m| m.ok())
        .map(|m| base + m.start())
        .collect()
}

/// Does `fn_src` take `var`'s address in any spelling?
pub fn address_taken(fn_src: &str, var: &str) -> bool {
    borrows(var).is_match(fn_src).unwrap_or(false)
}

fn fn_text<'s>(f: Node, src: &'s [u8]) -> Option<&'s str> {
    std::str::from_utf8(&src[f.start_byte()..f.end_byte()]).ok()
}

/// Could a raw borrow of `var` observe the value its `let` initialized it with? Not if a
/// plain `var = ..;` statement in the `let`'s own block precedes every raw borrow in the fn:
/// that statement dominates everything after it.
fn raw_borrow_sees_init(f: Node, let_: Node, var: &str, src: &[u8]) -> bool {
    let hay = String::from_utf8_lossy(&src[f.start_byte()..f.end_byte()]);
    let Some(first) = raw_borrows(var)
        .find_iter(&hay)
        .map(|m| f.start_byte() + m.start())
        .min()
    else {
        return false;
    };
    for st in let_.parent().map(named).unwrap_or_default() {
        if st.start_byte() <= let_.end_byte() {
            continue;
        }
        if st.start_byte() >= first {
            break;
        }
        let e = if st.kind() == "expression_statement" {
            named(st).first().copied()
        } else {
            None
        };
        let lhs = e
            .filter(|e| e.kind() == "assignment_expression")
            .and_then(|e| e.child_by_field_name("left"));
        if lhs.is_some_and(|l| text(l, src) == var) {
            return false;
        }
    }
    true
}

/// Can a raw pointer to `var` exist when `write` runs? Only if one was taken BEFORE it in the
/// source, or anywhere in a loop around it (taken on an earlier iteration). A borrow after
/// the write is itself a read rustc counts -- it would not have warned.
fn pointer_live_at(f: Node, write: Node, var: &str, src: &[u8]) -> bool {
    let hay = match fn_text(f, src) {
        Some(h) => std::borrow::Cow::Borrowed(h),
        None => String::from_utf8_lossy(&src[f.start_byte()..f.end_byte()]),
    };
    let starts = starts_fancy(&borrows(var), &hay, f.start_byte());
    if starts.iter().any(|&s| s < write.start_byte()) {
        return true;
    }
    let mut p = write.parent();
    while let Some(q) = p {
        if q.id() == f.id() {
            break;
        }
        if LOOPS.contains(&q.kind())
            && starts
                .iter()
                .any(|&s| q.start_byte() <= s && s < q.end_byte())
        {
            return true;
        }
        p = q.parent();
    }
    false
}

fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn blank(b: &[u8]) -> bool {
    b.iter().all(|c| b" \t\n\r\x0b\x0c".contains(c))
}

/// The edits for one file's rows, and a SKIP line for each row it will not touch.
pub fn plan_file(src: &[u8], rows: &[Row]) -> (Vec<Edit>, Vec<String>) {
    let tree = parse(src);
    let mut edits = vec![];
    let mut skips = vec![];
    for (i, r) in rows.iter().enumerate() {
        let (var, line) = (r.var.as_str(), r.line);
        let mut skip = |why: String| {
            skips.push(format!(
                "SKIP {}:{} `{var}` {}: {why}",
                r.path, r.line, r.shape
            ))
        };
        let extra = macro_trees(src, &tree, line);
        match r.shape.as_str() {
            "DEAD_INIT" => {
                let pat_re =
                    Regex::new(&format!(r"^(?:(mut\s+)?{})$", regex::escape(var))).unwrap();
                let is_let = |n: Node| {
                    let p = if n.kind() == "let_declaration" {
                        n.child_by_field_name("pattern")
                    } else {
                        None
                    };
                    let v = p.and_then(|_| n.child_by_field_name("value"));
                    p.is_some_and(|p| pat_re.is_match(&text(p, src)))
                        // rustc points into the VALUE; a `let` whose value is a block holding
                        // an inner `let` of the same name must not match the inner line.
                        && (n.start_position().row as i64 == line - 1
                            || v.is_some_and(|v| v.start_position().row as i64 == line - 1))
                };
                let lets = find(&tree, &extra, line, &is_let);
                if lets.len() != 1 {
                    skip(format!("{} matching `let`s at the line", lets.len()));
                    continue;
                }
                let n = lets[0];
                let val = n.child_by_field_name("value");
                let Some(val) = val.filter(|_| n.child_by_field_name("alternative").is_none())
                else {
                    skip("no initializer / let-else".into());
                    continue;
                };
                if !pure(val, src) {
                    skip(format!(
                        "initializer not pure: {}",
                        head(&text(val, src), 60)
                    ));
                    continue;
                }
                if enclosing_fn(n).is_some_and(|f| raw_borrow_sees_init(f, n, var, src)) {
                    skip("raw-borrowed before any write -- `addr_of_mut!` of an uninit local compiles".into());
                    continue;
                }
                // Cut from the end of the pattern/type to the end of the value: ` = <init>`.
                let cut = n
                    .child_by_field_name("type")
                    .or_else(|| n.child_by_field_name("pattern"))
                    .expect("a let with a value has a pattern");
                edits.push(Edit {
                    start: cut.end_byte(),
                    end: val.end_byte(),
                    rep: vec![],
                    row: i,
                });
            }
            "DEAD_STORE" | "LOST_CALL" => {
                let is_store = |n: Node| {
                    if n.kind() != "expression_statement" || n.named_child_count() == 0 {
                        return false;
                    }
                    let a = named(n)[0];
                    let lhs = if a.kind() == "assignment_expression" {
                        a.child_by_field_name("left")
                    } else {
                        None
                    };
                    lhs.is_some_and(|l| {
                        a.start_position().row as i64 == line - 1 && lhs_is(l, var, src)
                    })
                };
                let stmts = find(&tree, &extra, line, &is_store);
                if stmts.len() != 1 {
                    skip(format!("{} matching assignments at the line", stmts.len()));
                    continue;
                }
                let st = stmts[0];
                let Some(f) = enclosing_fn(st) else {
                    skip("no enclosing fn".into());
                    continue;
                };
                if pointer_live_at(f, st, var, src) {
                    skip(
                        "a pointer to it may be live -- rustc cannot see a read through it".into(),
                    );
                    continue;
                }
                let a = named(st)[0];
                let rhs = a
                    .child_by_field_name("right")
                    .expect("an assignment has a right side");
                if pure(rhs, src) {
                    let (mut s, mut e) = (st.start_byte(), st.end_byte());
                    // Take the whole line when the statement is alone on it.
                    let ls = src[..s]
                        .iter()
                        .rposition(|&b| b == b'\n')
                        .map_or(0, |p| p + 1);
                    let le = src[e..]
                        .iter()
                        .position(|&b| b == b'\n')
                        .map_or(src.len(), |p| e + p);
                    if blank(&src[ls..s]) && blank(&src[e..le]) {
                        (s, e) = (ls, (le + 1).min(src.len()));
                    }
                    edits.push(Edit {
                        start: s,
                        end: e,
                        rep: vec![],
                        row: i,
                    });
                } else if let Some(call) = call_of(rhs) {
                    // Keep the call, drop the store (and any cast of its result).
                    edits.push(Edit {
                        start: a.start_byte(),
                        end: a.end_byte(),
                        rep: src[call.start_byte()..call.end_byte()].to_vec(),
                        row: i,
                    });
                } else {
                    skip(format!(
                        "rhs neither pure nor a call: {}",
                        head(&text(rhs, src), 60)
                    ));
                }
            }
            _ => skip(format!("shape {} is done by hand", r.shape)),
        }
    }
    (edits, skips)
}

/// Python's `repr()` of a str.
fn py_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::from(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || (0x7f..0xa0).contains(&(c as u32)) => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn row(v: &Value) -> Result<Row, String> {
    let s = |k: &str| {
        v[k].as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("rank row lacks string {k:?}: {v}"))
    };
    Ok(Row {
        path: s("path")?,
        line: v["line"]
            .as_i64()
            .ok_or_else(|| format!("rank row lacks integer \"line\": {v}"))?,
        var: s("var")?,
        shape: s("shape")?,
    })
}

const USAGE: &str = "usage: apply-dead-assignments [-h] [--dry-run] [--skip [SKIP ...]] rank_json";

/// `tools/codegen apply-dead-assignments <rank.json> [--dry-run] [--skip path:line ...]`,
/// against `<root>/sdk/lib/rust`.
pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    let usage = |msg: &str| {
        eprintln!("{USAGE}\napply-dead-assignments: error: {msg}");
        Ok(2)
    };
    let (mut rank, mut dry, mut skip, mut in_skip) = (None::<String>, false, vec![], false);
    let long = |a: &str| -> Option<&'static str> {
        let hits: Vec<&str> = ["--dry-run", "--skip", "--help"]
            .into_iter()
            .filter(|o| a.len() > 2 && o.starts_with(a))
            .collect();
        (hits.len() == 1).then(|| hits[0])
    };
    for a in args {
        let (flag, value) = match a.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v)),
            _ => (a.as_str(), None),
        };
        if a == "-h" || (flag.starts_with("--") && long(flag) == Some("--help")) {
            println!("{USAGE}\n\nremove the `unused_assignments` sites the C proves harmless (see vibeos_codegen::dead_assignments)");
            return Ok(0);
        }
        if flag.starts_with('-') && flag.len() > 1 {
            match long(flag) {
                Some("--dry-run") if value.is_none() => {
                    dry = true;
                    in_skip = false;
                }
                Some("--skip") => match value {
                    Some(v) => {
                        skip.push(v.to_owned());
                        in_skip = false;
                    }
                    None => in_skip = true,
                },
                _ => return usage(&format!("unrecognized arguments: {a}")),
            }
        } else if in_skip {
            skip.push(a.clone());
        } else if rank.is_none() {
            rank = Some(a.clone());
        } else {
            return usage(&format!("unrecognized arguments: {a}"));
        }
    }
    let Some(rank) = rank else {
        return usage("the following arguments are required: rank_json");
    };
    let text = std::fs::read_to_string(&rank).map_err(|e| format!("{rank}: {e}"))?;
    let all: Value = serde_json::from_str(&text).map_err(|e| format!("{rank}: {e}"))?;
    let mut rows = vec![];
    for v in all
        .as_array()
        .ok_or_else(|| format!("{rank}: not a JSON list"))?
    {
        let verdict = v["verdict"]
            .as_str()
            .ok_or_else(|| format!("rank row lacks \"verdict\": {v}"))?;
        if HARMLESS.contains(&verdict) {
            rows.push(row(v)?);
        }
    }
    let mut by_file: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for r in &rows {
        if !skip.contains(&format!("{}:{}", r.path, r.line)) {
            by_file.entry(r.path.clone()).or_default().push(r.clone());
        }
    }
    let rust = root.join("sdk/lib/rust");
    let (mut applied, mut skips) = (0, vec![]);
    for (rel, rs) in &by_file {
        let path = rust.join(rel);
        let mut src = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (mut edits, sk) = plan_file(&src, rs);
        skips.extend(sk);
        // Overlapping edits would mean two rows matched the same node.
        edits.sort_by_key(|e| e.start);
        for w in edits.windows(2) {
            if w[0].end > w[1].start {
                eprintln!(
                    "OVERLAP in {rel}: {} / {}",
                    rs[w[0].row].line, rs[w[1].row].line
                );
                return Ok(1);
            }
        }
        for e in edits.iter().rev() {
            if dry {
                let r = &rs[e.row];
                println!(
                    "{rel}:{} {}: -{}",
                    r.line,
                    r.shape,
                    py_repr(&String::from_utf8_lossy(&src[e.start..e.end]))
                );
            }
            src.splice(e.start..e.end, e.rep.iter().copied());
        }
        if !dry && !edits.is_empty() {
            std::fs::write(&path, &src).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        applied += edits.len();
    }
    for s in &skips {
        println!("{s}");
    }
    let verb = if dry { "would apply" } else { "applied" };
    println!(
        "{verb} {applied}, skipped {} of {} harmless sites",
        skips.len(),
        rows.len()
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plan one row at the first line containing `marker`, apply it, return (src, skips).
    fn run(src: &str, marker: &str, shape: &str, var: &str) -> (String, Vec<String>) {
        let line = src.lines().position(|l| l.contains(marker)).unwrap() as i64 + 1;
        let row = Row {
            path: "x.rs".into(),
            line,
            var: var.into(),
            shape: shape.into(),
        };
        let (mut edits, skips) = plan_file(src.as_bytes(), &[row]);
        edits.sort_by_key(|e| std::cmp::Reverse(e.start));
        let mut b = src.as_bytes().to_vec();
        for e in edits {
            b.splice(e.start..e.end, e.rep);
        }
        (String::from_utf8(b).unwrap(), skips)
    }

    #[test]
    fn dead_init_drops_only_the_initializer() {
        let src = "fn f() -> i32 {\n    let mut s: i32 = STATUS_SUCCESS;\n    s = g();\n    s\n}\n";
        assert!(run(src, "let mut s", "DEAD_INIT", "s")
            .0
            .contains("    let mut s: i32;\n"));
    }

    #[test]
    fn multiline_let_matches_the_value_line() {
        // rustc points at the VALUE of `let mut p: *mut T =\n    core::ptr::null_mut();`.
        let src = "fn f() {\n    let mut p: *mut T =\n        core::ptr::null_mut::<T>();\n    p = g();\n}\n";
        assert!(run(src, "null_mut::<T>", "DEAD_INIT", "p")
            .0
            .contains("let mut p: *mut T;\n"));
    }

    #[test]
    fn initializer_with_a_call_is_never_dropped() {
        let src = "fn f() {\n    let mut s: i32 = g();\n    s = h();\n}\n";
        let (out, skips) = run(src, "let mut s", "DEAD_INIT", "s");
        assert!(out == src && skips[0].contains("not pure"));
    }

    #[test]
    fn inside_a_stdmethod_macro() {
        // ole32's COM methods live in `stdmethod! { fn .. }`: one opaque token tree.
        let src = "stdmethod! {\nfn f() -> i32 {\n    let mut hr: i32 = S_OK;\n    hr = g();\n    hr\n}\n}\n";
        assert!(run(src, "let mut hr", "DEAD_INIT", "hr")
            .0
            .contains("let mut hr: i32;\n"));
    }

    #[test]
    fn nested_macros_are_reparsed_too() {
        let src = "outer! {\ninner! {\nfn f() -> i32 {\n    let mut hr: i32 = S_OK;\n    hr = g();\n    hr\n}\n}\n}\n";
        assert!(run(src, "let mut hr", "DEAD_INIT", "hr")
            .0
            .contains("let mut hr: i32;\n"));
    }

    #[test]
    fn macro_rules_body_is_left_alone() {
        let src = "macro_rules! m {\n    ($x:expr) => {{\n        let mut s: i32 = 0;\n        s = $x;\n    }};\n}\n";
        let (out, skips) = run(src, "let mut s", "DEAD_INIT", "s");
        assert!(out == src && !skips.is_empty());
    }

    #[test]
    fn lost_call_keeps_the_call_and_drops_its_cast() {
        let src = "fn f() {\n    let mut w: i32;\n    w = Po(x, &mut y as *mut u32) as i32;\n    w = 1;\n    use_(w);\n}\n";
        assert!(run(src, "w = Po", "LOST_CALL", "w")
            .0
            .contains("    Po(x, &mut y as *mut u32);\n"));
    }

    #[test]
    fn store_whose_address_is_taken_is_skipped() {
        // cdfs's SEH cleanup flags: a finally block reads `*p_UnlockVcb`; rustc cannot see it.
        let src = "fn f() {\n    let mut UnlockVcb: u8 = 0;\n    let p = &mut UnlockVcb as *mut u8;\n    UnlockVcb = 1;\n    fin(p);\n}\n";
        let (out, skips) = run(src, "UnlockVcb = 1", "DEAD_STORE", "UnlockVcb");
        assert!(out == src && skips[0].contains("pointer"));
    }

    #[test]
    fn addr_of_in_any_spelling_counts() {
        assert!(address_taken("let p = core::ptr::addr_of_mut!(x);", "x"));
        assert!(address_taken("g(&raw mut x)", "x"));
        assert!(address_taken("g(&x)", "x"));
        assert!(!address_taken("g(&xy)", "x"));
        // The lookahead: `&x(..)` / `&x[..]` borrow a call's result or an element, not `x`.
        assert!(!address_taken("g(&x (1))", "x"));
        assert!(!address_taken("g(&x[0])", "x"));
    }

    #[test]
    fn pure_store_line_is_removed_whole() {
        let src = "fn f() {\n    let mut s: i32;\n    s = g();\n    s = STATUS_SUCCESS;\n    s = h();\n    s\n}\n";
        let (out, _) = run(src, "s = STATUS_SUCCESS", "DEAD_STORE", "s");
        assert!(!out.contains("STATUS_SUCCESS") && out.contains("    s = g();\n    s = h();\n"));
    }

    #[test]
    fn field_store() {
        let src = "fn f() {\n    let mut b: B = B { p: 0 };\n    b.p = core::ptr::null_mut();\n}\n";
        assert!(!run(src, "b.p =", "DEAD_STORE", "b").0.contains("b.p"));
    }

    #[test]
    fn borrow_after_the_write_is_not_a_hidden_read() {
        // scsiport's `Offset += CopyField(..)`: every `addr_of_mut!(Offset)` follows a fresh
        // `Offset = 0`, so no pointer exists at the dead store; rustc counts a later borrow.
        let src = "fn f() {\n    let mut o: u32 = 0;\n    o = 1;\n    o = 0;\n    g(core::ptr::addr_of_mut!(o));\n}\n";
        let (out, skips) = run(src, "o = 1", "DEAD_STORE", "o");
        assert!(!out.contains("o = 1"), "{skips:?}");
    }

    #[test]
    fn borrow_in_an_enclosing_loop_counts() {
        let src = "fn f() {\n    let mut a: u8;\n    loop {\n        a = 0;\n        g(&mut a);\n    }\n}\n";
        let (out, skips) = run(src, "a = 0", "DEAD_STORE", "a");
        assert!(out == src && skips[0].contains("pointer"));
    }

    #[test]
    fn raw_borrowed_init_is_kept() {
        // samsrv `let mut Length: ULONG = 0;` then `Query(.., &raw mut Length)`: an in/out
        // size. `addr_of_mut!` of an uninitialized local compiles, so rustc would not catch it.
        let src =
            "fn f() {\n    let mut Length: u32 = 0;\n    q(&raw mut Length);\n    Length = 4;\n}\n";
        let (out, skips) = run(src, "let mut Length", "DEAD_INIT", "Length");
        assert!(out == src && skips[0].contains("raw-borrowed"));
    }

    #[test]
    fn init_overwritten_before_any_raw_borrow_is_dropped() {
        // acpi `old_status`: written in straight-line code before its address is ever taken.
        let src = "fn f() {\n    let mut s: u32 = 0;\n    s = g();\n    q(&raw mut s);\n}\n";
        let (out, skips) = run(src, "let mut s", "DEAD_INIT", "s");
        assert!(out.contains("let mut s: u32;") && skips.is_empty());
    }

    #[test]
    fn a_write_in_a_branch_does_not_dominate_the_borrow() {
        let src = "fn f(c: bool) {\n    let mut s: u32 = 0;\n    if c {\n        s = g();\n    }\n    q(&raw mut s);\n}\n";
        let (out, skips) = run(src, "let mut s", "DEAD_INIT", "s");
        assert!(out == src && skips[0].contains("raw-borrowed"));
    }

    #[test]
    fn repr_matches_python() {
        assert_eq!(py_repr(" = 0"), "' = 0'");
        assert_eq!(py_repr("    s = 'a';\n"), "\"    s = 'a';\\n\"");
        assert_eq!(py_repr("'\""), "'\\'\"'");
    }
}
