//! Rank rustc's `unused_assignments` sites by whether the C READ them (port of
//! tools/rank_unused_assignments.py; `tools/codegen rank-unused-assignments`).
//!
//! `value assigned to `x` is never read` is a fact about the Rust only. Most sites are the
//! C's own habits carried over (`NTSTATUS Status = STATUS_SUCCESS;` then assigned on every
//! path); a few are the TRACE of a translation bug: the C read the value -- an
//! `if (!NT_SUCCESS(Status))`, a `goto Exit` with the error code -- and the Rust lost it.
//! So this asks the C the same question rustc asked the Rust: find the enclosing Rust fn
//! (tree-sitter-rust), the C function of that name outside sdk/lib/rust (tree-sitter-c /
//! -cpp), the C write that corresponds to the Rust one (same callee, same literal, else the
//! same ordinal), and run a structured backward liveness over the C from that write:
//! if/else, loops to a fixed point with break/continue, switch fall-through, goto, `#if`.
//!
//!   C_READS        the C reads the value on some path; the Rust lost that read. FIRST.
//!   C_READS_ADDR   only by passing `&x` somewhere (out-param or a real read).
//!   C_READS_DEBUG  only a DPRINT/ASSERT reads it: a lost diagnostic, not behaviour.
//!   C_DEAD         the C has the same dead store. C_NO_INIT: the C declares it bare.
//!   NO_MATCH / AMBIGUOUS / NO_C_FN / STALE   read by hand.
//!
//! The liveness is LEXICAL-STRUCTURAL: macros are opaque calls, an unparseable region that
//! names the variable is a read, `&x` is a read. Every approximation errs toward C_READS --
//! a false C_READS costs a reading, a false C_DEAD would bury a bug.
//!
//! The memoised `after()` / `label_live()` caches carry cycle guards, so their results
//! depend on EVALUATION ORDER: every `or`, `any` and argument list below evaluates in the
//! Python's order, or a verdict on a looping goto could differ.
use crate::warning_census::{self as census, first_chars, py_strip, PerArch, Site};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser, Point, Tree};

pub const LINT: &str = "unused_assignments";
pub const VERDICT_ORDER: &[&str] = &[
    "C_READS",
    "C_READS_ADDR",
    "NO_MATCH",
    "C_READS_DEBUG",
    "AMBIGUOUS",
    "NO_C_FN",
    "STALE",
    "C_DEAD",
    "C_NO_INIT",
];
pub const SHAPE_ORDER: &[&str] = &[
    "LOST_CALL",
    "DEAD_STORE",
    "DEAD_COMPOUND",
    "PARAM",
    "DEAD_INIT",
];

fn re(s: &str) -> Regex {
    Regex::new(s).unwrap()
}
macro_rules! rx {
    ($name:ident, $pat:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| re($pat));
    };
}
rx!(
    STATUS_LIKE,
    r"^(n?t?status|hr|hres|hresult|ret|retval|rc|result|res|err|error|success|bret|bresult|ok)$"
);
// Iteration macros that ASSIGN their first argument (the cursor) on every pass.
rx!(
    FOREACH_MACRO,
    r"^(?i:list_for_each\w*|for_each\w*|LIST_FOR_EACH\w*|FOR_EACH\w*)$"
);
// Debug output by naming convention, beyond the list: `AFD_DbgPrint`, `CdromDbgPrint`, `INFO`.
rx!(
    DEBUG_RE,
    r"(?i)(dbg_?print|debug_?print|dprint|^trace|^info$|^warn$|^err$|^fixme$|assert)"
);

/// `UNREFERENCED_PARAMETER(Status)` names a variable to SILENCE the C compiler: the
/// opposite of a read.
const UNREF_MACROS: &[&str] = &[
    "UNREFERENCED_PARAMETER",
    "UNREFERENCED_LOCAL_VARIABLE",
    "DBG_UNREFERENCED_PARAMETER",
    "DBG_UNREFERENCED_LOCAL_VARIABLE",
    "UNUSED",
    "UNUSED_PARAM",
    "UNUSED_VARIABLE",
];
/// A read that exists only to be printed or asserted: real on a checked build, but a Rust
/// that lost it lost a diagnostic -- ranked below C_READS.
const DEBUG_MACROS: &[&str] = &[
    "DPRINT",
    "DPRINT1",
    "DPRINTT",
    "DPRINT_ERR",
    "DbgPrint",
    "DbgPrintEx",
    "KdPrint",
    "KdPrintEx",
    "ASSERT",
    "ASSERTMSG",
    "NT_ASSERT",
    "NT_VERIFY",
    "assert",
    "ok",
    "TRACE",
    "WARN",
    "ERR",
    "FIXME",
    "TRACE_",
    "WARN_",
    "ERR_",
    "TraceLog",
    "TracePrint",
    "TraceEvents",
    "DebugPrint",
    "DBGPRINT",
    "DBGTRACE",
    "DPRINTF",
    "FsRtlDbgPrint",
    "ACPI_DEBUG_PRINT",
    "dprintf",
    "STUB",
    "UNIMPLEMENTED",
    "UNIMPLEMENTED_DBGBREAK",
    "DBG_PRINT",
    "TRACE_ON",
    "LOG",
    "ERROR_DBGBREAK",
    "VideoDebugPrint",
    "VideoPortDebugPrint",
];

pub fn is_debug(callee: &str) -> bool {
    DEBUG_MACROS.contains(&callee) || DEBUG_RE.is_match(callee)
}

// --------------------------------------------------------------------------- parsers

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    Rust,
    C,
    Cpp,
}
pub fn parse(lang: Lang, src: &[u8]) -> Tree {
    let mut p = Parser::new();
    let l: tree_sitter::Language = match lang {
        Lang::Rust => tree_sitter_rust::LANGUAGE.into(),
        Lang::C => tree_sitter_c::LANGUAGE.into(),
        Lang::Cpp => tree_sitter_cpp::LANGUAGE.into(),
    };
    p.set_language(&l).expect("tree-sitter grammar ABI");
    p.parse(src, None).expect("tree-sitter parse")
}

fn text(n: Node, src: &[u8]) -> String {
    String::from_utf8_lossy(&src[n.byte_range()]).into_owned()
}
fn kids<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.children(&mut c).collect()
}
fn named<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}
fn field<'t>(n: Node<'t>, f: &str) -> Option<Node<'t>> {
    n.child_by_field_name(f)
}

/// Spelling-insensitive key: `Status` == `status`, `list_count_index` == `ListCountIndex`.
pub fn canon(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

rx!(WS, r"\s+");
rx!(PTR_PUNCT, r"[()*&]");
/// `(*p).a.b` / `p->a.b` / `p.a.b` -> `p.a.b`, spelling kept EXACT. Comparing insensitively
/// here made the type `FEATURE_HEADER` (in a `sizeof`) a read of `featureHeader`; the
/// insensitive match is only `resolve_c_path`'s, once per function.
pub fn npath(expr: &str) -> String {
    let s = WS.replace_all(expr, "").replace("->", ".");
    let s = PTR_PUNCT.replace_all(&s, "");
    s.split('.')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(".")
}
pub fn canon_path(expr: &str) -> String {
    let s = WS.replace_all(expr, "").replace("->", ".");
    let s = PTR_PUNCT.replace_all(&s, "");
    s.split('.')
        .filter(|p| !p.is_empty())
        .map(canon)
        .collect::<Vec<_>>()
        .join(".")
}
fn lstrip_ptr(s: &str) -> &str {
    s.trim_start_matches(['*', '&'])
}
rx!(MUT_PREFIX, r"^mut\s+");
fn pat_path(s: &str) -> String {
    npath(&MUT_PREFIX.replace(s, ""))
}

// --------------------------------------------------------------------------- RHS keys

rx!(INT, r"^-?(0x[0-9a-fA-F]+|\d+)");
rx!(INT_FULL, r"^(?:-?(0x[0-9a-fA-F]+|\d+)[a-zA-Z0-9]*)$");
rx!(AS_CAST, r"\s+as\s+[\w:<>*\s]+$");
rx!(C_CAST, r"^\(\s*[A-Z_][\w\s*]*\)\s*");
rx!(
    NULL_CALL,
    r"^(?:(core::|std::)?(ptr::)?null(_mut)?(::<[^>]*>)?\(\))$"
);
rx!(BRACE_ZERO, r"^(?:\{\s*0?\s*\})$");
rx!(
    ZEROED,
    r"^(?:(core::|std::)?(mem::)?zeroed(::<[^>]*>)?\(\)|(\w+::)*[Dd]efault(::default)?\(\))$"
);
rx!(CALL, r"^([\w:]+?)(?:::<[^>]*>)?\s*\(");
rx!(METHOD, r"^.*\.(\w+)\s*\([^()]*\)\s*$");
rx!(
    PTR_ARITH,
    r"^(?:add|sub|offset|byte_add|byte_offset|wrapping_\w+)$"
);
rx!(IDENT_PATH, r"^(?:[\w:]+)$");
const ZERO_CONSTS: &[&str] = &[
    "STATUS_SUCCESS",
    "S_OK",
    "NO_ERROR",
    "ERROR_SUCCESS",
    "NOERROR",
    "AE_OK",
];
const NULLISH: &[&str] = &["null", "nullmut", "null_mut", "NULL", "nullptr"];

/// Drop parentheses that wrap the WHOLE expression, and only those.
fn strip_parens(s: &str) -> String {
    let mut s: Vec<char> = py_strip(s).chars().collect();
    while s.first() == Some(&'(') && s.last() == Some(&')') {
        let mut depth = 0i64;
        for (i, ch) in s.iter().enumerate() {
            depth += i64::from(*ch == '(');
            depth -= i64::from(*ch == ')');
            if depth == 0 && i != s.len() - 1 {
                return s.into_iter().collect();
            }
        }
        let inner: String = s[1..s.len() - 1].iter().collect();
        s = py_strip(&inner).chars().collect();
    }
    s.into_iter().collect()
}

/// Python's `int(v)` / `int(v, 16)` of a `-?(0x…|digits)` literal, as a decimal string, at
/// any size. None where Python's int() would accept a digit this cannot read (a non-ASCII
/// Unicode digit, which `\d` matches): Python then keeps the text, so do we.
fn py_int(v: &str) -> Option<String> {
    let (neg, body) = v.strip_prefix('-').map_or((false, v), |b| (true, b));
    let (base, digits) = match body.strip_prefix("0x") {
        Some(h) if v.to_lowercase().contains("0x") => (16u32, h),
        _ => (10u32, body),
    };
    // little-endian limbs of 1e9
    let mut limbs: Vec<u64> = vec![0];
    for c in digits.chars() {
        let d = u64::from(c.to_digit(base)?);
        let mut carry = d;
        for l in limbs.iter_mut() {
            let x = *l * u64::from(base) + carry;
            *l = x % 1_000_000_000;
            carry = x / 1_000_000_000;
        }
        while carry > 0 {
            limbs.push(carry % 1_000_000_000);
            carry /= 1_000_000_000;
        }
    }
    let mut out = limbs.last().unwrap().to_string();
    for l in limbs.iter().rev().skip(1) {
        out.push_str(&format!("{l:09}"));
    }
    Some(if neg && out != "0" {
        format!("-{out}")
    } else {
        out
    })
}

/// A spelling-insensitive key for what a write stores: a call's callee, a constant's name,
/// an integer's value. Equal keys are the same write.
pub fn rhs_key(expr: &str) -> String {
    let s = py_strip(py_strip(expr).trim_end_matches(';')).to_string();
    let s = AS_CAST.replace_all(&s, "").into_owned();
    let s = C_CAST.replace_all(&s, "").into_owned();
    let s = strip_parens(&s);
    if NULL_CALL.is_match(&s) || NULLISH.contains(&s.as_str()) {
        return "0".into();
    }
    if BRACE_ZERO.is_match(&s) || ZEROED.is_match(&s) {
        return "0".into(); // C `= {0}`; an all-zero default
    }
    if ZERO_CONSTS.contains(&s.rsplit("::").next().unwrap_or("")) {
        return "0".into(); // `= STATUS_SUCCESS` and `= 0 // STATUS_SUCCESS` are one write
    }
    if s == "TRUE" || s == "true" {
        return "1".into();
    }
    if s == "FALSE" || s == "false" {
        return "0".into();
    }
    if let Some(m) = INT.find(&s) {
        if INT_FULL.is_match(&s) {
            return py_int(m.as_str()).unwrap_or_else(|| m.as_str().to_string());
        }
    }
    if let Some(m) = CALL.captures(&s) {
        return format!("call:{}", canon(m[1].rsplit("::").next().unwrap_or("")));
    }
    if let Some(m) = METHOD.captures(&s) {
        if PTR_ARITH.is_match(&m[1]) {
            return "expr".into(); // pointer arithmetic, the C's `p + n`
        }
        return format!("call:{}", canon(&m[1]));
    }
    if IDENT_PATH.is_match(&s) {
        return format!("id:{}", canon(s.rsplit("::").next().unwrap_or("")));
    }
    "expr".into()
}

// --------------------------------------------------------------------------- Rust side

#[derive(Clone, Debug)]
pub struct RustWrite {
    pub shape: String,
    pub lhs: String,
    pub key: String,
    pub op: String,
    pub ordinal: i64,
    pub nwrites: usize,
    pub key_ordinal: usize,
    pub key_count: usize,
}

const WRITE_NODES: &[&str] = &[
    "let_declaration",
    "assignment_expression",
    "compound_assignment_expr",
    "parameter",
];

fn rust_writes<'t>(fnode: Node<'t>, lhs: &str, src: &[u8]) -> Vec<Node<'t>> {
    fn walk<'t>(n: Node<'t>, lhs: &str, src: &[u8], out: &mut Vec<Node<'t>>) {
        match n.kind() {
            "let_declaration" => {
                let named = field(n, "pattern").is_some_and(|p| pat_path(&text(p, src)) == lhs);
                if named && field(n, "value").is_some() {
                    out.push(n);
                }
            }
            "assignment_expression" | "compound_assignment_expr" => {
                if field(n, "left").is_some_and(|l| npath(&text(l, src)) == lhs) {
                    out.push(n);
                }
            }
            "parameter" => {
                if field(n, "pattern").is_some_and(|p| pat_path(&text(p, src)) == lhs) {
                    out.push(n);
                }
            }
            _ => {}
        }
        for c in kids(n) {
            if c.kind() != "function_item" && c.kind() != "closure_expression" {
                walk(c, lhs, src, out);
            }
        }
    }
    let mut out = vec![];
    walk(fnode, lhs, src, &mut out);
    out.sort_by_key(|n| n.start_byte());
    out
}

/// (the write node enclosing `pt`, the outermost macro body on the way, if any).
fn write_at(root: Node, pt: Point) -> (Option<Node>, Option<Node>) {
    let mut n = root.descendant_for_point_range(pt, pt);
    let mut macro_body = None;
    while let Some(x) = n {
        if WRITE_NODES.contains(&x.kind()) {
            break;
        }
        if x.kind() == "token_tree" && x.parent().is_some_and(|p| p.kind() == "macro_invocation") {
            macro_body = Some(x);
        }
        n = x.parent();
    }
    (n, macro_body)
}

fn rust_key(n: Node, src: &[u8]) -> String {
    match n.kind() {
        "let_declaration" => field(n, "value")
            .map(|v| rhs_key(&text(v, src)))
            .unwrap_or_default(),
        "parameter" => "param".into(),
        _ => {
            let k = field(n, "right")
                .map(|r| rhs_key(&text(r, src)))
                .unwrap_or_default();
            if n.kind() == "compound_assignment_expr" {
                field(n, "operator")
                    .map(|o| text(o, src))
                    .unwrap_or_default()
                    + &k
            } else {
                k
            }
        }
    }
}

rx!(ARITH_CALL, r"\.(add|sub|offset|wrapping_\w+)\s*\(");

fn rust_write_of(n: Node, src: &[u8]) -> Result<(String, RustWrite), String> {
    let mut f = Some(n);
    while let Some(x) = f {
        if x.kind() == "function_item" {
            break;
        }
        f = x.parent();
    }
    let Some(fnode) = f.filter(|f| field(*f, "name").is_some()) else {
        return Err("no enclosing fn".into());
    };
    let name = text(field(fnode, "name").unwrap(), src);
    let t = |x: Option<Node>| x.map(|x| text(x, src)).unwrap_or_default();
    let (lhs, op, key, shape);
    match n.kind() {
        "let_declaration" => {
            let (Some(pat), Some(val)) = (field(n, "pattern"), field(n, "value")) else {
                return Err("let without value".into());
            };
            lhs = pat_path(&text(pat, src));
            op = "init".to_string();
            key = rhs_key(&text(val, src));
            // `let mut status = RtlCreateAcl(..)` is a call's result dropped, not a default
            shape = if key.starts_with("call:") {
                "LOST_CALL"
            } else {
                "DEAD_INIT"
            };
        }
        "parameter" => {
            lhs = pat_path(&t(field(n, "pattern")));
            op = "param".into();
            key = "param".into();
            shape = "PARAM";
        }
        _ => {
            lhs = npath(&t(field(n, "left")));
            let right = t(field(n, "right"));
            op = if n.kind() == "assignment_expression" {
                "=".to_string()
            } else {
                t(field(n, "operator"))
            };
            let k = rhs_key(&right);
            if op != "=" {
                shape = "DEAD_COMPOUND";
                key = format!("{op}{k}");
            } else {
                shape = if k.starts_with("call:") && !ARITH_CALL.is_match(&right) {
                    "LOST_CALL"
                } else {
                    "DEAD_STORE"
                };
                key = k;
            }
        }
    }
    let writes = rust_writes(fnode, &lhs, src);
    let ordinal = writes
        .iter()
        .position(|w| w.start_byte() == n.start_byte())
        .map_or(-1, |i| i as i64);
    let same: Vec<_> = writes
        .iter()
        .filter(|w| rust_key(**w, src) == key)
        .collect();
    let k_ord = same
        .iter()
        .position(|w| w.start_byte() == n.start_byte())
        .unwrap_or(0);
    Ok((
        name,
        RustWrite {
            shape: shape.into(),
            lhs,
            key,
            op,
            ordinal,
            nwrites: writes.len(),
            key_ordinal: k_ord,
            key_count: same.len().max(1),
        },
    ))
}

/// (fn name, the write) for the warning at 1-based line:col, or why not.
pub fn rust_site(src: &[u8], line: usize, col: usize) -> Result<(String, RustWrite), String> {
    let pt = Point {
        row: line.saturating_sub(1),
        column: col.saturating_sub(1),
    };
    let tree = parse(Lang::Rust, src);
    let (n, macro_body) = write_at(tree.root_node(), pt);
    if let Some(n) = n {
        return rust_write_of(n, src);
    }
    let Some(mb) = macro_body else {
        return Err("no assignment at site".into());
    };
    // A fn defined inside a macro call (`com_vtbl! { fn .. }`) is one token tree to the
    // parser. Blank everything outside the macro's braces -- newlines kept, so every point
    // stays put -- and parse the body as items.
    let (lo, hi) = (mb.start_byte() + 1, mb.end_byte() - 1);
    let inner: Vec<u8> = src
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            if (lo <= i && i < hi) || b == b'\n' {
                b
            } else {
                b' '
            }
        })
        .collect();
    let tree2 = parse(Lang::Rust, &inner);
    match write_at(tree2.root_node(), pt).0 {
        Some(n) => rust_write_of(n, &inner),
        None => Err("no assignment at site".into()),
    }
}

// --------------------------------------------------------------------------- C side: liveness

#[derive(Clone, Copy)]
enum Cont<'t> {
    Fixed(bool),
    After(Node<'t>),
    LoopHead(Node<'t>),
}
#[derive(Clone, Copy, Default)]
pub struct Ctx<'t> {
    brk: Option<Cont<'t>>,
    cont: Option<Cont<'t>>,
}

const LOOPS: &[&str] = &[
    "while_statement",
    "for_statement",
    "do_statement",
    "for_range_loop",
];
#[derive(Clone, Copy, PartialEq)]
enum Scan {
    R,
    K,
}

/// Backward may-liveness of one lvalue path inside one C function body.
pub struct CLive<'t, 's> {
    fnode: Node<'t>,
    src: &'s [u8],
    ignore_debug: bool,
    ignore_addr: bool,
    path: String,
    base: String,
    labels: HashMap<String, Node<'t>>,
    after_cache: HashMap<usize, bool>,
    label_cache: HashMap<String, bool>,
}

impl<'t, 's> CLive<'t, 's> {
    pub fn new(
        fnode: Node<'t>,
        src: &'s [u8],
        path: &str,
        ignore_debug: bool,
        ignore_addr: bool,
    ) -> Self {
        let mut lv = CLive {
            fnode,
            src,
            ignore_debug,
            ignore_addr,
            path: path.into(),
            base: path.split('.').next().unwrap_or("").into(),
            labels: HashMap::new(),
            after_cache: HashMap::new(),
            label_cache: HashMap::new(),
        };
        lv.collect_labels(fnode);
        lv
    }
    fn t(&self, n: Node) -> String {
        text(n, self.src)
    }
    fn collect_labels(&mut self, n: Node<'t>) {
        if n.kind() == "labeled_statement" {
            if let Some(lab) = field(n, "label") {
                let l = self.t(lab);
                self.labels.insert(l, n);
            }
        }
        for c in kids(n) {
            self.collect_labels(c);
        }
    }

    // -- expressions

    fn is_target(&self, n: Node) -> bool {
        npath(&self.t(n)) == self.path
    }
    fn lhs_write(&self, n: Node) -> bool {
        n.kind() == "assignment_expression"
            && field(n, "operator").is_some_and(|o| self.t(o) == "=")
            && field(n, "left").is_some_and(|l| self.is_target(l))
    }
    fn callee(&self, n: Node) -> String {
        let Some(f) = field(n, "function") else {
            return String::new();
        };
        let t = self.t(f);
        let a = t.rsplit("::").next().unwrap_or("");
        let b = a.rsplit('.').next().unwrap_or("");
        b.rsplit("->").next().unwrap_or("").to_string()
    }
    fn hit(&self, n: Node) -> bool {
        if ![
            "identifier",
            "field_expression",
            "pointer_expression",
            "subscript_expression",
        ]
        .contains(&n.kind())
        {
            return false;
        }
        let t = npath(&self.t(n));
        if t == self.path || t.starts_with(&format!("{}.", self.path)) {
            return true;
        }
        if n.kind() == "identifier" && self.t(n) == self.base && self.base != self.path {
            // the base used whole reads every field -- unless it heads a field chain
            return !n.parent().is_some_and(|p| {
                p.kind() == "field_expression" && field(p, "argument") == Some(n)
            });
        }
        false
    }
    /// Evaluate `n` in order: R if the path is read before any kill, K if overwritten first.
    fn scan(&self, n: Option<Node>) -> Option<Scan> {
        let n = n?;
        let t = n.kind();
        if self.lhs_write(n) {
            return self.scan(field(n, "right")).or(Some(Scan::K));
        }
        if t == "call_expression" {
            let callee = self.callee(n);
            if UNREF_MACROS.contains(&callee.as_str()) {
                return None;
            }
            if self.ignore_debug && is_debug(&callee) {
                return None;
            }
            if FOREACH_MACRO.is_match(&callee) {
                // `list_for_each(entry, &head)` assigns its cursor: the first argument is a
                // write, the rest are reads
                let args: Vec<Node> = field(n, "arguments")
                    .map(named)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|c| c.kind() != "comment")
                    .collect();
                if !args.is_empty() && self.is_target(args[0]) {
                    return Some(
                        if args[1..]
                            .iter()
                            .any(|k| self.scan(Some(*k)) == Some(Scan::R))
                        {
                            Scan::R
                        } else {
                            Scan::K
                        },
                    );
                }
            }
        }
        if [
            "field_identifier",
            "comment",
            "string_literal",
            "char_literal",
        ]
        .contains(&t)
        {
            return None;
        }
        if [
            "sizeof_expression",
            "alignof_expression",
            "offsetof_expression",
        ]
        .contains(&t)
        {
            return None; // unevaluated
        }
        if self.ignore_addr && t == "pointer_expression" && py_lstrip(&self.t(n)).starts_with('&') {
            if let Some(arg) = field(n, "argument") {
                if npath(&self.t(arg)).starts_with(&self.path) {
                    return Some(Scan::K); // strict mode: `&x` is an out-param that overwrites it
                }
            }
        }
        if self.hit(n) {
            return Some(Scan::R);
        }
        if t == "binary_expression" {
            if let Some(op) = field(n, "operator") {
                let o = self.t(op);
                if o == "&&" || o == "||" {
                    if let Some(l) = self.scan(field(n, "left")) {
                        return Some(l);
                    }
                    return (self.scan(field(n, "right")) == Some(Scan::R)).then_some(Scan::R);
                }
            }
        }
        if t == "conditional_expression" {
            if let Some(c) = self.scan(field(n, "condition")) {
                return Some(c);
            }
            let a = self.scan(field(n, "consequence"));
            let b = self.scan(field(n, "alternative"));
            if a == Some(Scan::R) || b == Some(Scan::R) {
                return Some(Scan::R);
            }
            return (a == Some(Scan::K) && b == Some(Scan::K)).then_some(Scan::K);
        }
        if t == "field_expression" {
            let arg = field(n, "argument");
            return match arg {
                Some(a) if a.kind() != "identifier" => self.scan(Some(a)),
                _ => None,
            };
        }
        for c in kids(n) {
            if let Some(r) = self.scan(Some(c)) {
                return Some(r);
            }
        }
        None
    }
    fn reads(&self, n: Option<Node>) -> bool {
        self.scan(n) == Some(Scan::R)
    }
    fn eff(&self, expr: Option<Node>, out: bool) -> bool {
        match self.scan(expr) {
            Some(Scan::R) => true,
            Some(Scan::K) => false,
            None => out,
        }
    }

    // -- statements

    fn decl(&self, n: Node, mut out: bool) -> bool {
        let decls: Vec<Node> = named(n)
            .into_iter()
            .filter(|c| c.kind() == "init_declarator")
            .collect();
        for d in decls.into_iter().rev() {
            let val = field(d, "value");
            if field(d, "declarator").is_some_and(|nm| npath(lstrip_ptr(&self.t(nm))) == self.path)
            {
                out = self.reads(val);
            } else {
                out = self.eff(val, out);
            }
        }
        out
    }
    fn live_seq(&mut self, stmts: &[Node<'t>], mut out: bool, ctx: Ctx<'t>) -> bool {
        for s in stmts.iter().rev() {
            out = self.live_in(Some(*s), out, ctx);
        }
        out
    }
    fn stmts(n: Node<'t>) -> Vec<Node<'t>> {
        named(n)
            .into_iter()
            .filter(|c| c.kind() != "comment")
            .collect()
    }
    fn call(&mut self, c: Cont<'t>) -> bool {
        match c {
            Cont::Fixed(b) => b,
            Cont::After(n) => self.after(n),
            Cont::LoopHead(l) => {
                let o = self.after(l);
                let cx = self.ctx_at(l);
                self.loop_head(l, o, cx)
            }
        }
    }
    fn loop_head(&mut self, n: Node<'t>, out: bool, _ctx: Ctx<'t>) -> bool {
        let cond = field(n, "condition");
        let body = field(n, "body");
        let upd = field(n, "update");
        let konst = const_cond(cond, n.kind(), self.src);
        let mut h = false;
        for _ in 0..4 {
            let cont = if n.kind() == "for_statement" {
                self.eff(upd, h)
            } else {
                h
            };
            let inner = Ctx {
                brk: Some(Cont::Fixed(out)),
                cont: Some(Cont::Fixed(cont)),
            };
            let body_in = self.live_in(body, cont, inner);
            // `while (TRUE)` / `for (;;)` never leave through the condition, and
            // `do { } while (0)` never goes round again
            let exit_live = if konst == Some(true) { false } else { out };
            let again = if konst == Some(false) { false } else { body_in };
            let new = if n.kind() == "do_statement" {
                body_in
            } else {
                self.eff(cond, (if again { body_in } else { false }) || exit_live)
            };
            if n.kind() == "do_statement" {
                let cond_live = self.eff(cond, again || exit_live);
                if cond_live == h {
                    return new;
                }
                h = cond_live;
                continue;
            }
            if new == h {
                return h;
            }
            h = new;
        }
        true
    }

    pub fn live_in(&mut self, n: Option<Node<'t>>, out: bool, ctx: Ctx<'t>) -> bool {
        let Some(n) = n else { return out };
        let t = n.kind();
        match t {
            "compound_statement" => self.live_seq(&Self::stmts(n), out, ctx),
            "expression_statement" => self.eff(named(n).first().copied(), out),
            "declaration" => self.decl(n, out),
            "if_statement" => {
                let alt = else_body(field(n, "alternative"));
                let cons = field(n, "consequence");
                if self.ignore_debug && debug_only(cons, self.src) && debug_only(alt, self.src) {
                    return out; // `if (!x) ASSERT(FALSE);` is a diagnostic, its test included
                }
                let branches = self.live_in(cons, out, ctx)
                    || if alt.is_some() {
                        self.live_in(alt, out, ctx)
                    } else {
                        out
                    };
                self.eff(field(n, "condition"), branches)
            }
            _ if LOOPS.contains(&t) => {
                let init = field(n, "initializer");
                let head = self.loop_head(n, out, ctx);
                match init {
                    None => head,
                    Some(i) if i.kind() == "declaration" => self.decl(i, head),
                    Some(i) => self.eff(Some(i), head),
                }
            }
            "switch_statement" => {
                let body = field(n, "body");
                let inner = Ctx {
                    brk: Some(Cont::Fixed(out)),
                    ..ctx
                };
                let cases: Vec<Node> = body
                    .map(named)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|c| c.kind() == "case_statement")
                    .collect();
                let mut live_at_case = vec![];
                let mut o = out;
                let mut has_default = false;
                for c in cases.iter().rev() {
                    let value = field(*c, "value");
                    if value.is_none() {
                        has_default = true;
                    }
                    let stmts: Vec<Node> = named(*c)
                        .into_iter()
                        .filter(|s| Some(*s) != value && s.kind() != "comment")
                        .collect();
                    o = self.live_seq(&stmts, o, inner);
                    live_at_case.push(o);
                }
                let entry = live_at_case.iter().any(|&x| x) || (!has_default && out);
                self.eff(field(n, "condition"), entry)
            }
            "return_statement" => named(n).into_iter().any(|c| self.reads(Some(c))),
            "break_statement" => match ctx.brk {
                Some(c) => self.call(c),
                None => out,
            },
            "continue_statement" => match ctx.cont {
                Some(c) => self.call(c),
                None => out,
            },
            "goto_statement" => match field(n, "label") {
                Some(l) => {
                    let l = self.t(l);
                    self.label_live(&l)
                }
                None => true,
            },
            "labeled_statement" => {
                let ks: Vec<Node> = named(n)
                    .into_iter()
                    .filter(|c| c.kind() != "statement_identifier")
                    .collect();
                self.live_seq(&ks, out, ctx)
            }
            "preproc_if" | "preproc_ifdef" | "preproc_elif" | "preproc_else"
            | "preproc_elifdef" => {
                let alt = field(n, "alternative");
                let (cond, name) = (field(n, "condition"), field(n, "name"));
                let ks: Vec<Node> = named(n)
                    .into_iter()
                    .filter(|c| {
                        Some(*c) != alt
                            && Some(*c) != cond
                            && Some(*c) != name
                            && c.kind() != "comment"
                            && c.kind() != "preproc_arg"
                    })
                    .collect();
                let arm = pp_arm(n, self.src);
                let here = self.live_seq(&ks, out, ctx);
                let other = if alt.is_some() {
                    self.live_in(alt, out, ctx)
                } else {
                    out
                };
                match arm {
                    Some("this") => here,
                    Some("other") => other,
                    _ => here || other,
                }
            }
            "comment"
            | ";"
            | "empty_statement"
            | "preproc_call"
            | "preproc_def"
            | "preproc_function_def" => out,
            // anything else (ERROR, SEH macro soup, try/catch...): opaque, read if it names us
            _ => self.eff(Some(n), out),
        }
    }

    // -- continuations

    fn ctx_at(&self, n: Node<'t>) -> Ctx<'t> {
        let mut ctx = Ctx::default();
        let mut p = n.parent();
        while let Some(x) = p {
            if x == self.fnode {
                break;
            }
            if LOOPS.contains(&x.kind()) && ctx.cont.is_none() {
                if ctx.brk.is_none() {
                    ctx.brk = Some(Cont::After(x));
                }
                ctx.cont = Some(Cont::LoopHead(x));
            } else if x.kind() == "switch_statement" && ctx.brk.is_none() {
                ctx.brk = Some(Cont::After(x));
            }
            p = x.parent();
        }
        ctx
    }

    pub fn label_live(&mut self, label: &str) -> bool {
        if let Some(&v) = self.label_cache.get(label) {
            return v;
        }
        let Some(&node) = self.labels.get(label) else {
            return true;
        };
        self.label_cache.insert(label.into(), false); // cycle guard
        let a = self.after(node);
        let cx = self.ctx_at(node);
        let v = self.live_in(Some(node), a, cx);
        self.label_cache.insert(label.into(), v);
        v
    }

    pub fn after(&mut self, n: Node<'t>) -> bool {
        if let Some(&v) = self.after_cache.get(&n.id()) {
            return v;
        }
        self.after_cache.insert(n.id(), false); // cycle guard
        let v = self.after_uncached(n);
        self.after_cache.insert(n.id(), v);
        v
    }

    fn after_uncached(&mut self, n: Node<'t>) -> bool {
        let Some(p) = n.parent() else { return false };
        if n == self.fnode || p == self.fnode {
            return false;
        }
        let pk = p.kind();
        if pk == "compound_statement" && p.parent() == Some(self.fnode) {
            let f = following(p, n);
            let cx = self.ctx_at(n);
            return self.live_seq(&f, false, cx);
        }
        if [
            "compound_statement",
            "labeled_statement",
            "translation_unit",
        ]
        .contains(&pk)
            || pk.starts_with("preproc_")
        {
            let f = following(p, n);
            let a = self.after(p);
            let cx = self.ctx_at(n);
            return self.live_seq(&f, a, cx);
        }
        if pk == "case_statement" {
            let mut rest = following(p, n);
            let sw_body = p.parent();
            if let Some(sb) = sw_body {
                let cs: Vec<Node> = named(sb)
                    .into_iter()
                    .filter(|c| c.kind() == "case_statement")
                    .collect();
                if let Some(i) = cs.iter().position(|c| *c == p) {
                    for c in &cs[i + 1..] {
                        let value = field(*c, "value");
                        rest.extend(named(*c).into_iter().filter(|s| Some(*s) != value));
                    }
                }
            }
            let sw = sw_body.and_then(|b| b.parent());
            let a = match sw {
                Some(s) => self.after(s),
                None => false,
            };
            let cx = self.ctx_at(n);
            return self.live_seq(&rest, a, cx);
        }
        if pk == "else_clause" {
            return match p.parent() {
                Some(pp) => self.after(pp),
                None => false,
            };
        }
        if pk == "if_statement" {
            if Some(n) == field(p, "condition") {
                let alt = else_body(field(p, "alternative"));
                let out = self.after(p);
                let ctx = self.ctx_at(p);
                return self.live_in(field(p, "consequence"), out, ctx)
                    || if alt.is_some() {
                        self.live_in(alt, out, ctx)
                    } else {
                        out
                    };
            }
            return self.after(p);
        }
        if LOOPS.contains(&pk) {
            let out = self.after(p);
            let body = field(p, "body");
            let ctx = self.ctx_at(p);
            let head = self.loop_head(p, out, ctx);
            if Some(n) == body {
                if pk == "for_statement" {
                    return self.eff(field(p, "update"), head);
                }
                if pk == "do_statement" {
                    return self.eff(field(p, "condition"), head || out);
                }
                return head;
            }
            if Some(n) == field(p, "condition") {
                let inner = Ctx {
                    brk: Some(Cont::Fixed(out)),
                    cont: Some(Cont::Fixed(head)),
                };
                return self.live_in(body, head, inner) || out;
            }
            return head;
        }
        if pk == "switch_statement" {
            if Some(n) == field(p, "condition") {
                let a = self.after(p);
                let cx = self.ctx_at(p);
                return self.live_in(Some(p), a, cx) || self.after(p);
            }
            return self.after(p);
        }
        // the rest of the enclosing expression, then the statement's continuation
        let tail = if pk == "return_statement" {
            Some(false)
        } else {
            None
        };
        self.later(p, n, tail)
    }

    fn later(&mut self, p: Node<'t>, n: Node<'t>, tail: Option<bool>) -> bool {
        for c in kids(p) {
            if c.start_byte() >= n.end_byte() {
                if let Some(r) = self.scan(Some(c)) {
                    return r == Scan::R;
                }
            }
        }
        match tail {
            None => self.after(p),
            Some(t) => t,
        }
    }
}

fn py_lstrip(s: &str) -> &str {
    s.trim_start_matches(census::PY_WS)
}

fn else_body(alt: Option<Node>) -> Option<Node> {
    match alt {
        Some(a) if a.kind() == "else_clause" => named(a).first().copied(),
        other => other,
    }
}

fn following<'t>(parent: Node<'t>, child: Node<'t>) -> Vec<Node<'t>> {
    let ks: Vec<Node> = named(parent)
        .into_iter()
        .filter(|c| c.kind() != "comment")
        .collect();
    // child may be nested deeper than a direct kid only via ERROR recovery
    for (i, k) in ks.iter().enumerate() {
        if k.start_byte() <= child.start_byte() && child.end_byte() <= k.end_byte() {
            return ks[i + 1..].to_vec();
        }
    }
    vec![]
}

rx!(WS_PARENS, r"[\s()]");
/// A constant loop condition: true for `TRUE`/`1`/absent (`for (;;)`), false for
/// `FALSE`/`0`; None when it depends on anything.
fn const_cond(cond: Option<Node>, loop_kind: &str, src: &[u8]) -> Option<bool> {
    let Some(c) = cond else {
        return (loop_kind == "for_statement").then_some(true);
    };
    let t = WS_PARENS.replace_all(&text(c, src), "").into_owned();
    match t.as_str() {
        "TRUE" | "1" | "true" => Some(true),
        "FALSE" | "0" | "false" => Some(false),
        _ => None,
    }
}

/// `n` does nothing but debug output / asserts (or nothing at all).
fn debug_only(n: Option<Node>, src: &[u8]) -> bool {
    let Some(n) = n else { return true };
    match n.kind() {
        "comment" | "empty_statement" | ";" => true,
        "compound_statement" => named(n).into_iter().all(|c| debug_only(Some(c), src)),
        "expression_statement" => match named(n).first() {
            None => true,
            Some(e) if e.kind() == "call_expression" => {
                field(*e, "function").is_some_and(|f| is_debug(&text(f, src)))
            }
            Some(_) => false,
        },
        _ => false,
    }
}

/// The build always defines __REACTOS__: an `#ifdef __REACTOS__` arm is the code, its
/// `#else` is Wine's, and `#if 0` is nobody's.
fn pp_arm(n: Node, src: &[u8]) -> Option<&'static str> {
    let whole = text(n, src);
    let head = py_lstrip(&whole);
    if n.kind() == "preproc_ifdef"
        && field(n, "name").is_some_and(|nm| text(nm, src) == "__REACTOS__")
    {
        return Some(if head.starts_with("#ifndef") {
            "other"
        } else {
            "this"
        });
    }
    if n.kind() == "preproc_if" || n.kind() == "preproc_elif" {
        if let Some(cond) = field(n, "condition") {
            let c = WS.replace_all(&text(cond, src), "").into_owned();
            if [
                "0",
                "defined(__REACTOS__)==0",
                "!defined(__REACTOS__)",
                "!defined__REACTOS__",
            ]
            .contains(&c.as_str())
            {
                return Some("other");
            }
            if ["1", "defined(__REACTOS__)", "defined__REACTOS__"].contains(&c.as_str()) {
                return Some("this");
            }
        }
    }
    None
}

pub fn c_fn_name(fnode: Node, src: &[u8]) -> Option<String> {
    let mut d = field(fnode, "declarator");
    while let Some(x) = d {
        if x.kind() == "function_declarator" {
            break;
        }
        d = field(x, "declarator");
    }
    let nm = field(d?, "declarator")?;
    Some(py_strip(text(nm, src).rsplit("::").next().unwrap_or("")).to_string())
}

type CWrite<'t> = (Node<'t>, String, String);

/// (node, op, rhs_key) for every write to `path` in source order.
pub fn c_writes<'t>(fnode: Node<'t>, path: &str, src: &[u8]) -> Vec<CWrite<'t>> {
    fn walk<'t>(n: Node<'t>, path: &str, src: &[u8], out: &mut Vec<CWrite<'t>>) {
        match n.kind() {
            "assignment_expression" => {
                let (l, op, r) = (field(n, "left"), field(n, "operator"), field(n, "right"));
                if let (Some(l), Some(op)) = (l, op) {
                    if npath(&text(l, src)) == path {
                        let o = text(op, src);
                        let k = r.map_or("expr".to_string(), |r| rhs_key(&text(r, src)));
                        let k = if o == "=" { k } else { format!("{o}{k}") };
                        out.push((n, o, k));
                    }
                }
            }
            "init_declarator" => {
                if field(n, "declarator")
                    .is_some_and(|nm| npath(lstrip_ptr(&text(nm, src))) == path)
                {
                    let k =
                        field(n, "value").map_or("expr".to_string(), |v| rhs_key(&text(v, src)));
                    out.push((n, "init".into(), k));
                }
            }
            "update_expression" => {
                if field(n, "argument").is_some_and(|a| npath(&text(a, src)) == path) {
                    let o = if text(n, src).contains("++") {
                        "+="
                    } else {
                        "-="
                    };
                    out.push((n, o.into(), format!("{o}1")));
                }
            }
            _ => {}
        }
        for c in kids(n) {
            walk(c, path, src, out);
        }
    }
    let mut out = vec![];
    walk(field(fnode, "body").unwrap_or(fnode), path, src, &mut out);
    out
}

/// The variable is declared in this function without an initializer.
pub fn c_declared_uninit(fnode: Node, path: &str, src: &[u8]) -> bool {
    fn walk(n: Node, path: &str, src: &[u8]) -> bool {
        let mut found = false;
        if n.kind() == "declaration" {
            for c in named(n) {
                if ["identifier", "pointer_declarator", "array_declarator"].contains(&c.kind())
                    && npath(lstrip_ptr(&text(c, src))) == path
                {
                    found = true;
                }
            }
        }
        for c in kids(n) {
            found |= walk(c, path, src);
        }
        found
    }
    walk(fnode, path, src)
}

/// C_READS if the C reads it outright; C_READS_ADDR if only by passing `&x`; C_READS_DEBUG
/// if only a DPRINT/ASSERT reads it; else C_DEAD.
fn graded<'t>(
    fnode: Node<'t>,
    src: &[u8],
    path: &str,
    probe: &dyn Fn(&mut CLive<'t, '_>) -> bool,
) -> &'static str {
    if probe(&mut CLive::new(fnode, src, path, true, true)) {
        return "C_READS";
    }
    if probe(&mut CLive::new(fnode, src, path, true, false)) {
        return "C_READS_ADDR";
    }
    if probe(&mut CLive::new(fnode, src, path, false, false)) {
        "C_READS_DEBUG"
    } else {
        "C_DEAD"
    }
}

/// The C spelling of a Rust lvalue: itself if the C names it, else the ONE C spelling equal
/// to it case- and underscore-insensitively; None when several would fit.
pub fn resolve_c_path(fnode: Node, rust_path: &str, src: &[u8]) -> Option<String> {
    fn walk(n: Node, src: &[u8], seen: &mut BTreeSet<String>) {
        if n.kind() == "identifier" || n.kind() == "field_expression" {
            seen.insert(npath(&text(n, src)));
        }
        for c in kids(n) {
            walk(c, src, seen);
        }
    }
    let mut seen = BTreeSet::new();
    walk(fnode, src, &mut seen);
    if seen.contains(rust_path) {
        return Some(rust_path.into());
    }
    let want = canon_path(rust_path);
    let fits: Vec<&String> = seen.iter().filter(|c| canon_path(c) == want).collect();
    match fits.len() {
        1 => Some(fits[0].clone()),
        0 => Some(rust_path.into()),
        _ => None,
    }
}

/// (verdict, 1-based C line of the matched write or 0).
pub fn c_verdict(fnode: Node, src: &[u8], w: &RustWrite) -> (&'static str, usize) {
    let Some(lhs) = resolve_c_path(fnode, &w.lhs, src) else {
        return ("NO_MATCH", 0);
    };
    let line = |n: Node| n.start_position().row + 1;
    if w.op == "param" {
        let Some(body) = field(fnode, "body") else {
            return ("NO_MATCH", 0);
        };
        return (
            graded(fnode, src, &lhs, &|lv| {
                lv.live_in(Some(body), false, Ctx::default())
            }),
            line(fnode),
        );
    }
    let writes = c_writes(fnode, &lhs, src);
    let node;
    if w.op == "init" && !w.key.starts_with("call:") {
        let cands: Vec<&CWrite> = writes.iter().filter(|x| x.1 == "init").collect();
        if cands.is_empty() {
            return if c_declared_uninit(fnode, &lhs, src) {
                ("C_NO_INIT", 0)
            } else {
                ("NO_MATCH", 0)
            };
        }
        let same: Vec<&&CWrite> = cands.iter().filter(|x| x.2 == w.key).collect();
        if same.is_empty() {
            // the C initializes it to something else: typically a C99 declaration further
            // down that the Rust hoisted with a default. But `= STATUS_SUCCESS` against `= 0`
            // is one value spelled two ways, so only a DEAD C initializer is harmless.
            if cands
                .iter()
                .any(|x| graded(fnode, src, &lhs, &|lv| lv.after(x.0)) != "C_DEAD")
            {
                return ("NO_MATCH", line(cands[0].0));
            }
            return ("C_NO_INIT", 0);
        }
        node = same[0].0;
    } else {
        let keyed: Vec<&CWrite> = writes.iter().filter(|x| x.2 == w.key).collect();
        if !keyed.is_empty() && keyed.len() == w.key_count {
            node = keyed[w.key_ordinal].0; // the same write as often on both sides: by ordinal
        } else if !keyed.is_empty() {
            // the counts differ (a hoisted or merged write): a pairing would be a guess,
            // unless every candidate gives the same answer
            let vs: BTreeSet<&str> = keyed
                .iter()
                .map(|x| graded(fnode, src, &lhs, &|lv| lv.after(x.0)))
                .collect();
            if vs.len() == 1 && w.key_count <= keyed.len() {
                return (vs.into_iter().next().unwrap(), line(keyed[0].0));
            }
            return ("NO_MATCH", 0);
        } else if w.key == "expr"
            && w.nwrites == writes.len()
            && w.ordinal >= 0
            && (w.ordinal as usize) < writes.len()
        {
            node = writes[w.ordinal as usize].0;
        } else {
            return ("NO_MATCH", 0);
        }
    }
    (graded(fnode, src, &lhs, &|lv| lv.after(node)), line(node))
}

// --------------------------------------------------------------------------- C function index

rx!(WORD, r"^(?:\w+)$");
/// name -> C/C++ files (outside sdk/lib/rust) containing `name(`.
pub fn c_candidates(
    repo: &Path,
    names: &BTreeSet<String>,
) -> Result<BTreeMap<String, BTreeSet<PathBuf>>, String> {
    let mut hits: BTreeMap<String, BTreeSet<PathBuf>> = BTreeMap::new();
    let list: Vec<&String> = names.iter().filter(|n| WORD.is_match(n)).collect();
    for chunk in list.chunks(200) {
        let pat = format!(
            r"\b({})\s*\(",
            chunk
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("|")
        );
        let out = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args([
                "grep",
                "-n",
                "-I",
                "-E",
                &pat,
                "--",
                "*.c",
                "*.cpp",
                "*.cxx",
                "*.cc",
                "*.h",
                "*.hpp",
                "*.inl",
                ":!sdk/lib/rust/",
            ])
            .output()
            .map_err(|e| format!("git grep failed: {e}"))?;
        let code = out.status.code().unwrap_or(-1);
        if code != 0 && code != 1 {
            return Err(format!(
                "git grep failed: {}",
                py_strip(&String::from_utf8_lossy(&out.stderr))
            ));
        }
        let rx = re(&pat);
        let stdout = String::from_utf8_lossy(&out.stdout);
        for ln in census::python_lines(&stdout) {
            let mut parts = ln.splitn(3, ':');
            let (Some(path), Some(_), Some(rest)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            for m in rx.captures_iter(rest) {
                hits.entry(m[1].to_string())
                    .or_default()
                    .insert(repo.join(path));
            }
        }
    }
    Ok(hits)
}

/// name -> its definitions in a parsed C/C++ file, in traversal order.
fn c_functions<'t>(root: Node<'t>, src: &[u8]) -> HashMap<String, Vec<Node<'t>>> {
    const DESCEND: &[&str] = &[
        "translation_unit",
        "declaration_list",
        "namespace_definition",
        "class_specifier",
        "field_declaration_list",
        "linkage_specification",
        "preproc_if",
        "preproc_ifdef",
        "preproc_else",
        "preproc_elif",
        "function_definition",
        "template_declaration",
    ];
    fn walk<'t>(n: Node<'t>, src: &[u8], out: &mut HashMap<String, Vec<Node<'t>>>) {
        if n.kind() == "function_definition" {
            if let Some(nm) = c_fn_name(n, src).filter(|s| !s.is_empty()) {
                out.entry(nm).or_default().push(n);
            }
        }
        for c in kids(n) {
            if DESCEND.contains(&c.kind()) || n.kind() == "translation_unit" {
                walk(c, src, out);
            }
        }
    }
    let mut out = HashMap::new();
    walk(root, src, &mut out);
    out
}

fn affinity(rust_path: &str, c_path: &Path, repo: &Path) -> i64 {
    static SEP: LazyLock<Regex> = LazyLock::new(|| re(r"[-_]"));
    let krate = rust_path.split('/').next().unwrap_or("").to_lowercase();
    let toks: BTreeSet<&str> = SEP
        .split(&krate)
        .filter(|t| !["rust", "legacy", "lib", ""].contains(t))
        .collect();
    let rel = c_path.strip_prefix(repo).unwrap_or(c_path);
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    let mut score: i64 = toks
        .iter()
        .filter(|t| parts.iter().any(|p| p == *t))
        .count() as i64
        * 2;
    score += toks
        .iter()
        .filter(|t| parts.iter().any(|p| p.contains(*t)))
        .count() as i64;
    let stem = |p: &Path| {
        p.file_stem()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    if stem(c_path) == stem(Path::new(rust_path)) {
        score += 3;
    }
    score
}

// --------------------------------------------------------------------------- driver

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub path: String,
    pub line: usize,
    pub var: String,
    pub arches: Vec<String>,
    pub fn_name: String,
    pub shape: String,
    pub verdict: String,
    pub c_loc: String,
    pub stmt: String,
    pub note: String,
}
impl Row {
    fn rank_key(&self) -> (usize, usize, u8, i64, String, usize) {
        (
            VERDICT_ORDER
                .iter()
                .position(|v| *v == self.verdict)
                .unwrap_or(99),
            SHAPE_ORDER
                .iter()
                .position(|v| *v == self.shape)
                .unwrap_or(99),
            u8::from(!STATUS_LIKE.is_match(&canon(&self.var))),
            -(self.arches.len() as i64),
            self.path.clone(),
            self.line,
        )
    }
}

/// rustc's display line minus its gutter (`/` or `|` of a multi-line span, and the `...` it
/// puts on an end of a line too long to show whole).
pub fn snip(snippet: &str) -> String {
    let s = py_strip(py_strip(snippet).trim_start_matches(['/', '|']));
    let s = s.strip_prefix("...").unwrap_or(s);
    let s = s.strip_suffix("...").unwrap_or(s);
    py_strip(s).to_string()
}

/// The current line of a site the log put at `line`. `exact`: `line` was mapped through
/// `git diff <built tree>`, so the snippet must be ON it. Otherwise a guess by text, taken
/// only when unique: in a file shifted by k lines the k-th `hRes = IStream_Write(` below a
/// site matches its OLD number, and a nearest match would hand one site's verdict to its
/// neighbour.
pub fn relocate(lines: &[&str], line: usize, snippet: &str, exact: bool) -> Option<usize> {
    let s = snip(snippet);
    if s.is_empty() {
        return Some(line);
    }
    let here = line > 0 && line <= lines.len() && lines[line - 1].contains(&s);
    if exact {
        return here.then_some(line);
    }
    let lo = line.saturating_sub(400);
    let hi = lines.len().min(line + 399);
    let hits: Vec<usize> = (lo..hi.max(lo))
        .filter(|&i| lines[i].contains(&s))
        .map(|i| i + 1)
        .collect();
    if hits.len() == 1 {
        return Some(hits[0]);
    }
    (here && hits.is_empty()).then_some(line)
}

/// The tree the build that wrote `log` compiled: its summary.json `warm-receipt` stage.
pub fn built_tree(repo: &Path, log: &Path) -> Option<String> {
    static TREE: LazyLock<Regex> = LazyLock::new(|| re(r"^tree ([0-9a-f]{7,40})\n?$"));
    let summary = log.parent()?.join("summary.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(summary).ok()?).ok()?;
    for st in v.get("stages")?.as_array()? {
        let detail = st.get("detail").and_then(Value::as_str).unwrap_or("");
        let Some(m) = TREE.captures(detail) else {
            continue;
        };
        if st.get("name").and_then(Value::as_str) == Some("warm-receipt")
            && st.get("status").and_then(Value::as_str) == Some("ok")
        {
            let out = Command::new("git")
                .arg("-C")
                .arg(repo)
                .args([
                    "rev-parse",
                    "--verify",
                    "-q",
                    &format!("{}^{{tree}}", &m[1]),
                ])
                .output()
                .ok()?;
            let t = py_strip(&String::from_utf8_lossy(&out.stdout)).to_string();
            return (!t.is_empty()).then_some(t);
        }
    }
    None
}

/// old line (in `tree`) -> line in the working tree, or None if the line itself changed.
pub fn line_map(repo: &Path, tree: &str, rel: &str) -> Result<Vec<(usize, usize, usize)>, String> {
    static HUNK: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?m)^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@"));
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            tree,
            "--",
            &format!("sdk/lib/rust/{rel}"),
        ])
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let num = |m: Option<regex::Match>| m.map_or(1, |m| m.as_str().parse().unwrap_or(1));
    Ok(HUNK
        .captures_iter(&stdout)
        .map(|c| (c[1].parse().unwrap_or(0), num(c.get(2)), num(c.get(4))))
        .collect())
}
fn map_line(hunks: &[(usize, usize, usize)], line: usize) -> Option<usize> {
    let mut off: i64 = 0;
    for &(a, b, d) in hunks {
        // `-a,0` inserts AFTER old line a; `-a,b` replaces old lines a..a+b-1.
        let first = if b == 0 { a + 1 } else { a };
        if line < first {
            break;
        }
        if b > 0 && line < a + b {
            return None;
        }
        off += d as i64 - b as i64;
    }
    Some((line as i64 + off) as usize)
}

/// Move each site's line from `tree` to the working tree; 0 marks a changed line.
pub fn map_sites(repo: &Path, sites: &mut [Site], tree: &str) -> Result<(), String> {
    let mut maps: HashMap<String, Vec<(usize, usize, usize)>> = HashMap::new();
    for s in sites.iter_mut() {
        // A generated file (`/tmp/vibeos/.../out/winreg_s.rs`) is not in the tree, so there
        // is no diff to map it through: its line stays as built, and an unused_assignments
        // site there reports STALE "file gone". DIVERGES from the Python, which crashed on
        // the first such site of ANY lint (it maps before filtering) and so could not run
        // in exact mode on a real build at all.
        if s.path.starts_with('/') {
            continue;
        }
        if !maps.contains_key(&s.path) {
            maps.insert(s.path.clone(), line_map(repo, tree, &s.path)?);
        }
        s.line = map_line(&maps[&s.path], s.line as usize).unwrap_or(0) as u64;
    }
    Ok(())
}

pub fn analyze(repo: &Path, sites: &[Site], exact: bool) -> Result<Vec<Row>, String> {
    static VAR: LazyLock<Regex> = LazyLock::new(|| re(r"`([^`]+)`"));
    let rust_root = repo.join("sdk/lib/rust");
    let mut rows: Vec<Row> = vec![];
    let mut pending: Vec<(usize, RustWrite)> = vec![];
    for s in sites {
        let var = VAR
            .captures(&s.msg)
            .map_or("?".to_string(), |m| m[1].to_string());
        let mut row = Row {
            path: s.path.clone(),
            line: s.line as usize,
            var,
            arches: s.arches.iter().cloned().collect(),
            ..Row::default()
        };
        let f = rust_root.join(&s.path);
        let stale = |row: &mut Row, note: &str| {
            row.verdict = "STALE".into();
            row.note = note.into();
        };
        if !f.is_file() {
            stale(&mut row, "file gone");
            rows.push(row);
            continue;
        }
        if exact && s.line == 0 {
            stale(&mut row, "line changed since the build");
            rows.push(row);
            continue;
        }
        let src = std::fs::read(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let decoded = String::from_utf8_lossy(&src).into_owned();
        let lines: Vec<&str> = decoded.split('\n').collect();
        let Some(ln) = relocate(&lines, s.line as usize, &s.snippet, exact) else {
            stale(&mut row, "snippet not found (or not unique)");
            rows.push(row);
            continue;
        };
        let col = if ln as u64 == s.line {
            s.col as i64
        } else {
            // Python's str.find: a CHARACTER index (then used as a byte column, as there)
            let needle = first_chars(&snip(&s.snippet), 20);
            lines[ln - 1]
                .find(&needle)
                .map_or(0, |b| lines[ln - 1][..b].chars().count() as i64 + 1)
        };
        row.line = ln;
        row.stmt = first_chars(py_strip(lines[ln - 1]), 100);
        match rust_site(&src, ln, col.max(1) as usize) {
            Err(e) => stale(&mut row, &e),
            Ok((name, w)) => {
                row.fn_name = name;
                row.shape = w.shape.clone();
                pending.push((rows.len(), w));
            }
        }
        rows.push(row);
    }

    let names: BTreeSet<String> = pending
        .iter()
        .map(|(i, _)| rows[*i].fn_name.clone())
        .collect();
    let index = c_candidates(repo, &names)?;
    // Parse every candidate file once (Python's per-path cache), keeping the trees alive.
    let files: BTreeSet<&PathBuf> = index.values().flatten().collect();
    let mut parsed: BTreeMap<&PathBuf, (Vec<u8>, Tree)> = BTreeMap::new();
    for p in files {
        let Ok(bytes) = std::fs::read(p) else {
            continue;
        }; // OSError: skipped, as there
        let lang = if matches!(p.extension().and_then(|e| e.to_str()), Some("c" | "h")) {
            Lang::C
        } else {
            Lang::Cpp
        };
        let tree = parse(lang, &bytes);
        parsed.insert(p, (bytes, tree));
    }
    let fns: BTreeMap<&PathBuf, HashMap<String, Vec<Node>>> = parsed
        .iter()
        .map(|(p, (b, t))| (*p, c_functions(t.root_node(), b)))
        .collect();
    for (ri, w) in &pending {
        let row = &mut rows[*ri];
        let mut defs: Vec<(i64, &PathBuf, Node, &[u8])> = vec![];
        for p in index.get(&row.fn_name).into_iter().flatten() {
            let (Some(map), Some((bytes, _))) = (fns.get(p), parsed.get(p)) else {
                continue;
            };
            for f in map.get(&row.fn_name).into_iter().flatten() {
                defs.push((affinity(&row.path, p, repo), p, *f, bytes));
            }
        }
        if defs.is_empty() {
            row.verdict = "NO_C_FN".into();
            continue;
        }
        let best = defs.iter().map(|d| d.0).max().unwrap();
        let mut verdicts: Vec<(&str, String)> = vec![];
        for (_, p, f, b) in defs.iter().filter(|d| d.0 == best) {
            let (v, cl) = c_verdict(*f, b, w);
            let rel = p.strip_prefix(repo).unwrap_or(p).display().to_string();
            verdicts.push((v, if cl > 0 { format!("{rel}:{cl}") } else { rel }));
        }
        let kinds: BTreeSet<&str> = verdicts.iter().map(|v| v.0).collect();
        if kinds.len() == 1 {
            row.verdict = verdicts[0].0.into();
            row.c_loc = verdicts[0].1.clone();
        } else {
            row.verdict = "AMBIGUOUS".into();
            row.c_loc = verdicts
                .iter()
                .map(|(v, l)| format!("{v}@{l}"))
                .collect::<Vec<_>>()
                .join("; ");
        }
    }
    rows.sort_by_key(Row::rank_key);
    Ok(rows)
}

fn json_rows(rows: &[&Row]) -> String {
    let s = |x: &str| vibeos_build::json::dumps(&Value::String(x.into()), false);
    if rows.is_empty() {
        return "[]".into();
    }
    let body: Vec<String> = rows.iter().map(|r| {
        let arches = if r.arches.is_empty() {
            "[]".into()
        } else {
            format!("[\n{}\n  ]", r.arches.iter().map(|a| format!("   {}", s(a))).collect::<Vec<_>>().join(",\n"))
        };
        format!(
            " {{\n  \"path\": {},\n  \"line\": {},\n  \"var\": {},\n  \"arches\": {arches},\n  \"fn\": {},\n  \"shape\": {},\n  \"verdict\": {},\n  \"c_loc\": {},\n  \"stmt\": {},\n  \"note\": {},\n  \"extra\": {{}}\n }}",
            s(&r.path), r.line, s(&r.var), s(&r.fn_name), s(&r.shape), s(&r.verdict), s(&r.c_loc), s(&r.stmt), s(&r.note)
        )
    }).collect();
    format!("[\n{}\n]", body.join(",\n"))
}

fn pad_left(s: &str, w: usize) -> String {
    format!("{s}{}", " ".repeat(w.saturating_sub(s.chars().count())))
}
fn pad_right(s: &str, w: usize) -> String {
    format!("{}{s}", " ".repeat(w.saturating_sub(s.chars().count())))
}

/// The command; returns the exit code.
pub fn cli(repo: &Path, args: &[String]) -> Result<u8, String> {
    let (mut logs, mut verdict, mut krate, mut json, mut limit) =
        (vec![], None, None, false, 0usize);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |f: &str| {
            it.next()
                .cloned()
                .ok_or(format!("argument {f}: expected one argument"))
        };
        match a.as_str() {
            "--verdict" => {
                let v = val("--verdict")?;
                if !VERDICT_ORDER.contains(&v.as_str()) {
                    return Err(format!("argument --verdict: invalid choice: '{v}'"));
                }
                verdict = Some(v);
            }
            "--crate" => krate = Some(val("--crate")?),
            "--json" => json = true,
            "--limit" => {
                let v = val("--limit")?;
                limit = v
                    .parse()
                    .map_err(|_| format!("argument --limit: invalid int value: '{v}'"))?;
            }
            _ if a.starts_with('-') => return Err(format!("unrecognized arguments: {a}")),
            _ => logs.push(PathBuf::from(a)),
        }
    }
    if logs.is_empty() {
        return Err("usage: rank-unused-assignments FULL_LOG... [--verdict V] [--crate C] [--json] [--limit N] [--root DIR]".into());
    }
    let mut per_arch: PerArch = vec![];
    let mut exact = true;
    for log in &logs {
        if !log.is_file() {
            eprintln!("MISSING LOG: {}", log.display());
            return Ok(2);
        }
        let b = std::fs::read(log).map_err(|e| format!("{}: {e}", log.display()))?;
        let (mut sites, _) = census::parse_log(&String::from_utf8_lossy(&b));
        census::attribute(&mut sites);
        // Map each log through ITS OWN built tree before merging: the per-arch builds of
        // one batch can be of different trees, and merge keys on the line.
        match built_tree(repo, log) {
            Some(tree) => map_sites(repo, &mut sites, &tree)?,
            None => {
                exact = false;
                eprintln!("note: {} has no warm-receipt tree; lines are relocated by snippet, and a snippet that is not unique nearby is STALE", log.display());
            }
        }
        census::per_arch_slot(&mut per_arch, &census::arch_of(log)).extend(sites);
    }
    let mut merged = census::merge(&per_arch);
    census::attribute(&mut merged);
    let sites: Vec<Site> = merged
        .into_iter()
        .filter(|s| {
            s.lint.as_deref() == Some(LINT) && krate.as_ref().is_none_or(|c| s.krate() == c)
        })
        .collect();
    if sites.is_empty() {
        eprintln!("no {LINT} sites in the given logs");
        return Ok(2);
    }
    let rows = analyze(repo, &sites, exact)?;
    let mut counts: HashMap<(&str, &str), usize> = HashMap::new();
    for r in &rows {
        *counts
            .entry((r.verdict.as_str(), r.shape.as_str()))
            .or_default() += 1;
    }
    let mut shown: Vec<&Row> = rows
        .iter()
        .filter(|r| verdict.as_ref().is_none_or(|v| &r.verdict == v))
        .collect();
    if limit > 0 {
        shown.truncate(limit);
    }
    if json {
        println!("{}", json_rows(&shown));
        return Ok(0);
    }
    println!("{} {LINT} sites\n", rows.len());
    println!(
        "{}{}{}",
        pad_left("verdict", 11),
        SHAPE_ORDER
            .iter()
            .map(|s| pad_right(s, 14))
            .collect::<String>(),
        pad_right("total", 8)
    );
    for v in VERDICT_ORDER {
        let tot: usize = counts
            .iter()
            .filter(|((vv, _), _)| vv == v)
            .map(|(_, c)| c)
            .sum();
        if tot > 0 {
            let n: String = SHAPE_ORDER
                .iter()
                .map(|s| pad_right(&counts.get(&(*v, *s)).copied().unwrap_or(0).to_string(), 14))
                .collect();
            println!("{}{n}{}", pad_left(v, 11), pad_right(&tot.to_string(), 8));
        }
    }
    println!();
    for (i, r) in shown.iter().enumerate() {
        println!(
            "{}. {} {} {}:{}  fn {}  `{}`",
            pad_right(&(i + 1).to_string(), 4),
            pad_left(&r.verdict, 9),
            pad_left(&r.shape, 13),
            r.path,
            r.line,
            r.fn_name,
            r.var
        );
        if !r.stmt.is_empty() {
            println!("        rust: {}", r.stmt);
        }
        if !r.c_loc.is_empty() || !r.note.is_empty() {
            println!(
                "        c:    {}",
                if r.c_loc.is_empty() {
                    &r.note
                } else {
                    &r.c_loc
                }
            );
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The verdict for the Rust write on the line containing `marker`, against C fn `f`.
    fn verdict(c: &str, rust: &str, marker: &str) -> &'static str {
        let lines: Vec<&str> = rust.lines().collect();
        let line = lines.iter().position(|l| l.contains(marker)).unwrap();
        let col = lines[line]
            .find(marker.split_whitespace().next().unwrap())
            .unwrap()
            + 1;
        let (_, w) = rust_site(rust.as_bytes(), line + 1, col).unwrap();
        let tree = parse(Lang::C, c.as_bytes());
        let f = named(tree.root_node())
            .into_iter()
            .find(|n| n.kind() == "function_definition")
            .unwrap();
        c_verdict(f, c.as_bytes(), &w).0
    }

    const TWO_CALLS: &str = "\nfn f() -> i32 {\n    let mut Status: i32;\n    Status = Foo();\n    Status = Bar();\n    return Status;\n}\n";
    const INIT: &str = "\nfn f() -> i32 {\n    let mut entry: *mut list = core::ptr::null_mut();\n    entry = next();\n    return 0;\n}\n";
    const FOO: &str = "Status = Foo()";
    const NULL: &str = "core::ptr::null_mut()";

    #[test]
    fn reads_kills_and_hushes() {
        let v = |c| verdict(c, TWO_CALLS, FOO);
        assert_eq!(v("int f(void) { int Status; Status = Foo(); if (!NT_SUCCESS(Status)) return Status; Status = Bar(); return Status; }"), "C_READS");
        assert_eq!(
            v("int f(void) { int Status; Status = Foo(); Status = Bar(); return Status; }"),
            "C_DEAD"
        );
        // UNREFERENCED_PARAMETER silences the compiler: the opposite of a read
        assert_eq!(v("int f(void) { int Status; Status = Foo(); UNREFERENCED_PARAMETER(Status); Status = Bar(); return Status; }"), "C_DEAD");
        assert_eq!(v("int f(void) { int Status; Status = Foo(); ASSERT(NT_SUCCESS(Status)); Status = Bar(); return Status; }"), "C_READS_DEBUG");
        // `if (FAILED(hr = GetDataHere(..))) return hr;`
        assert_eq!(v("int f(void) { int Status; Status = Foo(); if (FAILED(Status = Bar())) return Status; return 0; }"), "C_DEAD");
        assert_eq!(v("int f(int x) { int Status; Status = Foo(); if (x && (Status = Bar())) return 1; return Status; }"), "C_READS");
        assert_eq!(v("int f(void) { int Status; Status = Foo(); if (!Status) ASSERT(FALSE); Status = Bar(); return Status; }"), "C_READS_DEBUG");
        assert_eq!(v("int f(void) { int Status; Status = Foo(); AFD_DbgPrint(1, (Status)); Status = Bar(); return Status; }"), "C_READS_DEBUG");
    }

    #[test]
    fn control_flow() {
        let v = |c| verdict(c, TWO_CALLS, FOO);
        assert_eq!(v("int f(int x) { int Status; Status = Foo(); if (x) goto Exit; Status = Bar(); Exit: return Status; }"), "C_READS");
        assert_eq!(v("int f(int n) { int Status = 0; while (n--) { Use(Status); Status = Foo(); } Status = Bar(); return Status; }"), "C_READS");
        assert_eq!(v("int f(int n) { int Status; for (;;) { Status = Foo(); if (n) break; Use(Status); } Status = Bar(); return Status; }"), "C_READS");
        assert_eq!(v("int f(int n) { int Status; for (;;) { Status = Foo(); break; } Status = Bar(); return Status; }"), "C_DEAD");
        assert_eq!(v("int f(int k) { int Status; Status = Foo(); switch (k) { case 1: Status = Bar(); break; case 2: Use(1); default: return Status; } return 0; }"), "C_READS");
        let init0 = TWO_CALLS.replace("let mut Status: i32;", "let mut Status: i32 = 0;");
        assert_eq!(verdict("int f(void) { int Status = 0; while (TRUE) { Status = Foo(); if (!Status) break; } return Status; }", &init0, "let mut Status"), "C_DEAD");
        let init7 = TWO_CALLS.replace("let mut Status: i32;", "let mut Status: i32 = 7;");
        assert_eq!(verdict("int f(int x) { int Status = 7;\n#ifdef __REACTOS__\nStatus = Check(x);\n#else\nif (x) return 1;\n#endif\n return Status; }", &init7, "let mut Status"), "C_DEAD");
    }

    #[test]
    fn initializers() {
        let v = |c| verdict(c, INIT, NULL);
        assert_eq!(v("int f(void) { struct list *entry = NULL; list_for_each(entry, &head) { Use(entry); } return 0; }"), "C_DEAD");
        assert_eq!(
            v("int f(void) { struct list *entry = NULL; Fill(&entry, 4); Use(entry); return 0; }"),
            "C_READS_ADDR"
        );
        assert_eq!(
            v("int f(void) { struct list *entry; entry = next(); return 0; }"),
            "C_NO_INIT"
        );
        assert_eq!(v("int f(void) { struct list *entry = NULL; n = sizeof(*entry); entry = Alloc(n); return 0; }"), "C_DEAD");
        // a hoisted C99 declaration that is READ is NO_MATCH; only a dead one is harmless
        assert_eq!(
            v("int f(void) { Other(); struct list *entry = next(); Use(entry); return 0; }"),
            "NO_MATCH"
        );
        assert_eq!(
            v("int f(void) { struct list *entry = Make(); entry = next(); return 0; }"),
            "C_NO_INIT"
        );
        let fh = INIT.replace("entry", "featureHeader");
        assert_eq!(verdict("int f(int n) { struct list *featureHeader = NULL; if (n >= Size(FEATURE_HEADER)) { featureHeader = next(); Use(featureHeader); } return 0; }", &fh, NULL), "C_DEAD");
        let z = INIT.replace(NULL, "core::mem::zeroed()");
        assert_eq!(
            verdict(
                "int f(void) { struct list *entry = {0}; Use(entry); entry = next(); return 0; }",
                &z,
                "core::mem::zeroed()"
            ),
            "C_READS"
        );
    }

    #[test]
    fn a_hoisted_rust_write_is_not_paired_with_the_real_one() {
        let rust = "\nfn f() -> i32 {\n    let mut s: i32;\n    s = IoGetNext(irp);\n    s = IoGetNext(irp);\n    return s;\n}\n";
        assert_eq!(
            verdict(
                "int f(void) { int s = 0; s = IoGetNext(irp); return s; }",
                rust,
                "s = IoGetNext"
            ),
            "NO_MATCH"
        );
    }

    #[test]
    fn a_fn_inside_a_macro_body_is_found() {
        let rust = "\ncom_vtbl! {\n    fn f() -> i32 {\n        let mut Status: i32;\n        Status = Foo();\n        Status = Bar();\n        return Status;\n    }\n}\n";
        assert_eq!(
            verdict(
                "int f(void) { int Status; Status = Foo(); Status = Bar(); return Status; }",
                rust,
                FOO
            ),
            "C_DEAD"
        );
    }

    #[test]
    fn relocation() {
        let lines = [
            "a",
            "    let x = 1;",
            "    busDataRead = HalGetBusData(PCIConfiguration, 1, 2);",
        ];
        assert_eq!(
            relocate(&lines, 2, "/ ...   busDataRead = HalGetBusData(", false),
            Some(3)
        );
        assert_eq!(relocate(&lines, 1, "nowhere", false), None);
        // a repeated snippet is never guessed; a diff-mapped line is trusted only if it still says so
        let lines = ["hRes = IStream_Write(", "x", "hRes = IStream_Write(", "y"];
        assert_eq!(relocate(&lines, 2, "hRes = IStream_Write(", false), None);
        assert_eq!(relocate(&lines, 1, "hRes = IStream_Write(", false), None);
        assert_eq!(relocate(&lines, 3, "hRes = IStream_Write(", true), Some(3));
        assert_eq!(relocate(&lines, 2, "hRes = IStream_Write(", true), None);
    }

    #[test]
    fn line_map_follows_the_diff() {
        let t = crate::resources::TempDir::new().unwrap();
        let git = |a: &[&str]| {
            let o = Command::new("git")
                .arg("-C")
                .arg(t.path())
                .args(a)
                .output()
                .unwrap();
            assert!(o.status.success());
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        };
        git(&["init", "-q"]);
        let f = t.path().join("sdk/lib/rust/c/a.rs");
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(&f, (1..11).map(|i| format!("l{i}\n")).collect::<String>()).unwrap();
        git(&["add", "-A"]);
        let tree = git(&["write-tree"]);
        let mut lines: Vec<String> = (1..11).map(|i| format!("l{i}")).collect();
        lines.splice(2..3, ["new3a".to_string(), "new3b".to_string()]); // old 3 -> two lines
        lines.insert(0, "top".into()); // one above everything
        std::fs::write(&f, lines.join("\n") + "\n").unwrap();
        let hunks = line_map(t.path(), &tree, "c/a.rs").unwrap();
        let got: Vec<Option<usize>> = [1, 2, 3, 4, 10]
            .iter()
            .map(|&l| map_line(&hunks, l))
            .collect();
        assert_eq!(got, [Some(2), Some(3), None, Some(6), Some(12)]);
    }

    #[test]
    fn rhs_keys_and_ints_match_python() {
        assert_eq!(rhs_key("STATUS_SUCCESS"), "0");
        assert_eq!(rhs_key("0 as NTSTATUS;"), "0");
        assert_eq!(rhs_key("((0x1F))"), "31");
        assert_eq!(rhs_key("-0x10u32"), "-16");
        assert_eq!(
            rhs_key("0x1_0000_0000_0000_0000_0000_0000_0000"),
            "id:0x10000000000000000000000000000"
        ); // not a whole literal
        assert_eq!(
            py_int("0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF").unwrap(),
            "87112285931760246646623899502532662132735"
        );
        assert_eq!(py_int("-007").unwrap(), "-7");
        assert_eq!(rhs_key("RtlFoo::<u8>(a)"), "call:rtlfoo");
        assert_eq!(rhs_key("p.add(1)"), "expr");
        assert_eq!(rhs_key("x.Release()"), "call:release");
        assert_eq!(rhs_key("crate::Some_Name"), "id:somename");
        assert_eq!(npath("(*p)->a . b"), "p.a.b");
    }
}
