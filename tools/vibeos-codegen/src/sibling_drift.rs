//! `tools/codegen scan-sibling-drift`: near-identical sibling functions in sdk/lib/rust
//! that diverge on one line.
//!
//! Ported from tools/scan_sibling_drift.py and proven byte-identical against it on the real
//! tree. No oracle: it never reads upstream ReactOS. It pairs Rust functions in the SAME
//! FILE whose names are conventionally paired (Shared/Exclusive, Acquire/Release, Nt/Zw,
//! X/XEx), textually-twin functions gated on different `target_arch` /
//! `target_pointer_width` cfgs, and two adjacent loops inside one function. It normalises
//! each pair (the pair's own names and the token that legitimately differs collapse to a
//! placeholder) and reports the residual diff: a guard, a variable or a call argument
//! present on one side and not the other, for no principled reason.
//!
//! A/W (ANSI/wide) and Get/Set NAME pairs were tried and dropped: their bodies genuinely
//! differ (narrow vs wide marshalling), so a token-swap normalisation is mostly noise.
//! A heuristic source scanner, not a Rust parser, tuned for few high-confidence
//! candidates; docs/engineering/active-lanes/sibling-drift-findings.md has the
//! false-positive classes and hand-verified results. Read-only.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use crate::export_census::{argparse, py_repr, Opt, Parsed};
use crate::win10_surface::{head, path_key, py_int, resolve, source_walk, PyJson};

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).expect("static regex"))
}

// Python's `\s` is `str.isspace()`, which includes \x1c-\x1f; Rust's is White_Space.
const PY_S: &str = r"[\s\x1c-\x1f]";

fn fn_sig() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        let p = r#"(?m)^(?P<indent>[ \t]*)(?P<attrs>(?:#\[[^\]]*\]§*\n[ \t]*)*)(?:pub(?:\([^)]*\))?§+)?(?:unsafe§+)?(?:extern§+"[^"]*"§+)?(?:unsafe§+)?fn§+(?P<name>[A-Za-z_][A-Za-z0-9_]*)§*[<(]"#;
        Regex::new(&p.replace('§', PY_S)).expect("fn signature pattern")
    })
}

/// Generated files are not hand-written pairs: a bindgen dump or a per-arch `types_*.rs`
/// has thousands of one-line accessors whose name pairing is coincidental, and O(n^2)
/// pairing over 7000 functions is too slow to be worth it.
fn generated(name: &str) -> bool {
    ["bindgen_", "hal_bindgen_", "types_"].iter().any(|p| name.starts_with(p))
}

/// Above this, name pairing (O(n^2)) is skipped; arch-gate and loop pairing still run.
const MAX_FUNCS_FOR_NAME_PAIRING: usize = 400;

#[derive(Clone)]
struct Func {
    name: String,
    start_line: usize,
    body: Vec<char>,
    cfg: Option<String>,
}

/// Remove `//` and `/* */` comments, best effort: strings are left alone, so a `//` inside
/// a literal is (rarely) eaten; that only weakens normalisation, it never touches braces.
fn strip_comments(src: &[char]) -> Vec<char> {
    let find = |from: usize, pat: &[char]| (from..src.len()).find(|&j| src[j..].starts_with(pat));
    let (mut out, mut i, n) = (Vec::with_capacity(src.len()), 0, src.len());
    while i < n {
        if src[i..].starts_with(&['/', '/']) {
            i = find(i, &['\n']).unwrap_or(n);
            continue;
        }
        if src[i..].starts_with(&['/', '*']) {
            i = find(i + 2, &['*', '/']).map_or(n, |j| j + 2);
            continue;
        }
        out.push(src[i]);
        i += 1;
    }
    out
}

/// `src[open]` is `{`: the index of its matching `}`.
fn find_matching_brace(src: &[char], open: usize) -> Option<usize> {
    let (mut depth, mut i, n) = (0i64, open, src.len());
    let (mut in_str, mut in_char) = (false, false);
    while i < n {
        let c = src[i];
        if in_str {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == '"' {
                in_str = false;
            }
        } else if in_char {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == '\'' {
                in_char = false;
            }
        } else if c == '"' {
            in_str = true;
        } else if c == '\''
            && i + 1 < n
            && src[i + 1] != '\\'
            && src[i + 1..(i + 3).min(n)].contains(&'\'')
        {
            in_char = true;
        } else if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Byte offset in `s` -> char index.
struct CharIdx(Vec<usize>);
impl CharIdx {
    fn new(s: &str) -> CharIdx {
        CharIdx(s.char_indices().map(|(b, _)| b).collect())
    }
    fn of(&self, byte: usize) -> usize {
        self.0.partition_point(|&b| b < byte)
    }
}

fn count_nl(xs: &[char]) -> usize {
    xs.iter().filter(|&&c| c == '\n').count()
}

/// `nl[i]` = newlines in `xs[..i]`, so a line number is one lookup, not a rescan.
fn newline_prefix(xs: &[char]) -> Vec<usize> {
    let mut out = Vec::with_capacity(xs.len() + 1);
    let mut n = 0;
    out.push(0);
    for &c in xs {
        n += usize::from(c == '\n');
        out.push(n);
    }
    out
}

/// Top-level-ish fn bodies; a fn nested in a matched body is covered by its parent's diff.
fn extract_functions(text: &[char]) -> Vec<Func> {
    static CFG: OnceLock<Regex> = OnceLock::new();
    let cfg_re = re(&CFG, r"#\[cfg\(([^\]]*)\)\]");
    let chars = strip_comments(text);
    let s: String = chars.iter().collect();
    let ix = CharIdx::new(&s);
    let nl = newline_prefix(&chars);
    let mut out = vec![];
    for m in fn_sig().captures_iter(&s) {
        let whole = m.get(0).unwrap();
        let sig_end = whole.end();
        let Some(brace_b) = s[sig_end..].find('{').map(|k| k + sig_end) else { continue };
        // A `;` before the brace means a body-less declaration: the brace is a later item's.
        if s[sig_end..brace_b].contains(';') {
            continue;
        }
        let brace = ix.of(brace_b);
        let Some(close) = find_matching_brace(&chars, brace) else { continue };
        let attrs = m.name("attrs").map_or("", |g| g.as_str());
        out.push(Func {
            name: m["name"].to_owned(),
            start_line: nl[ix.of(whole.start())] + 1,
            body: chars[brace + 1..close].to_vec(),
            cfg: cfg_re.captures(attrs).map(|c| c[1].to_owned()),
        });
    }
    out
}

/// A conventional sibling pair's reason, order-independent.
fn name_pair_reason(a: &str, b: &str) -> Option<&'static str> {
    if a == b {
        return None;
    }
    // Every rule below needs one of these substrings or an `Ex`/`Nt`/`Zw` affix; most of
    // the O(n^2) pairs have none, and the swaps allocate.
    let word = |s: &str| ["Shared", "Exclusive", "Acquire", "Release"].iter().any(|w| s.contains(w));
    if !(word(a) && word(b)) {
        let ex = |p: &str, q: &str| q.len() == p.len() + 2 && q.starts_with(p) && q.ends_with("Ex");
        let nt_zw = |p: &str, q: &str| p.starts_with("Nt") && q.starts_with("Zw") && p.get(2..) == q.get(2..);
        return if nt_zw(a, b) || nt_zw(b, a) {
            Some("Nt/Zw")
        } else if ex(a, b) || ex(b, a) {
            Some("X/XEx")
        } else {
            None
        };
    }
    for (x, y, why) in [("Shared", "Exclusive", "Shared/Exclusive"), ("Acquire", "Release", "Acquire/Release")] {
        if a.replace(x, "\0") == b.replace(y, "\0") && a.contains(x) && b.contains(y) {
            return Some(why);
        }
        if a.replace(y, "\0") == b.replace(x, "\0") && a.contains(y) && b.contains(x) {
            return Some(why);
        }
    }
    let nt_zw = |p: &str, q: &str| p.starts_with("Nt") && q.starts_with("Zw") && p.get(2..) == q.get(2..);
    if nt_zw(a, b) || nt_zw(b, a) {
        return Some("Nt/Zw");
    }
    if format!("{a}Ex") == b || format!("{b}Ex") == a {
        return Some("X/XEx");
    }
    None
}

/// Literal words that legitimately swap between conventional siblings.
const GENERIC_SWAPS: [(&str, &str); 5] = [
    ("Shared", "Exclusive"),
    ("Acquire", "Release"),
    ("Acquired", "Released"),
    ("Get", "Set"),
    ("Nt", "Zw"),
];

fn tokens(body: &str) -> Vec<String> {
    static TOK: OnceLock<Regex> = OnceLock::new();
    let tok = re(&TOK, r"[A-Za-z_][A-Za-z0-9_]*|[0-9]+|[^\s\x1c-\x1f]");
    tok.find_iter(body).map(|m| m.as_str().to_owned()).collect()
}

fn normalise_tokens(body: &str, a: &str, b: &str) -> Vec<String> {
    tokens(body)
        .into_iter()
        .map(|t| {
            if t == a || t == b {
                return "<SELF>".to_owned();
            }
            let mut r = t;
            for (x, y) in GENERIC_SWAPS {
                if r.contains(x) && !r.contains(y) {
                    r = r.replace(x, "<SWAP>");
                } else if r.contains(y) {
                    r = r.replace(y, "<SWAP>");
                }
            }
            r
        })
        .collect()
}

// --- difflib.SequenceMatcher(autojunk=False), exactly --------------------------------------

struct Matcher<'a> {
    a: &'a [String],
    b: &'a [String],
    b2j: HashMap<&'a str, Vec<usize>>,
}

type Opcode = (&'static str, usize, usize, usize, usize);

impl<'a> Matcher<'a> {
    fn new(a: &'a [String], b: &'a [String]) -> Self {
        let mut b2j: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, x) in b.iter().enumerate() {
            b2j.entry(x.as_str()).or_default().push(i);
        }
        Matcher { a, b, b2j }
    }

    fn find_longest_match(&self, alo: usize, ahi: usize, blo: usize, bhi: usize) -> (usize, usize, usize) {
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0);
        // Python's j2len/newj2len dicts as two dense rows (offset by one so j-1 of j=0 is
        // slot 0), each cleared through the list of slots it set.
        let mut j2len = vec![0usize; self.b.len() + 1];
        let mut next = vec![0usize; self.b.len() + 1];
        let (mut set, mut next_set): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
        for i in alo..ahi {
            if let Some(js) = self.b2j.get(self.a[i].as_str()) {
                for &j in js {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len[j] + 1;
                    next[j + 1] = k;
                    next_set.push(j + 1);
                    if k > bestsize {
                        (besti, bestj, bestsize) = (i + 1 - k, j + 1 - k, k);
                    }
                }
            }
            for &s in &set {
                j2len[s] = 0;
            }
            std::mem::swap(&mut j2len, &mut next);
            std::mem::swap(&mut set, &mut next_set);
            next_set.clear();
        }
        // No junk: Python's extension loops can still widen the match over equal neighbours.
        while besti > alo && bestj > blo && self.a[besti - 1] == self.b[bestj - 1] {
            (besti, bestj, bestsize) = (besti - 1, bestj - 1, bestsize + 1);
        }
        while besti + bestsize < ahi && bestj + bestsize < bhi && self.a[besti + bestsize] == self.b[bestj + bestsize] {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    fn matching_blocks(&self) -> Vec<(usize, usize, usize)> {
        let (la, lb) = (self.a.len(), self.b.len());
        let mut queue = vec![(0, la, 0, lb)];
        let mut blocks = vec![];
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.find_longest_match(alo, ahi, blo, bhi);
            if k > 0 {
                blocks.push((i, j, k));
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        blocks.sort();
        let (mut i1, mut j1, mut k1) = (0, 0, 0);
        let mut out = vec![];
        for (i2, j2, k2) in blocks {
            if i1 + k1 == i2 && j1 + k1 == j2 {
                k1 += k2;
            } else {
                if k1 > 0 {
                    out.push((i1, j1, k1));
                }
                (i1, j1, k1) = (i2, j2, k2);
            }
        }
        if k1 > 0 {
            out.push((i1, j1, k1));
        }
        out.push((la, lb, 0));
        out
    }

    fn opcodes_and_ratio(&self) -> (Vec<Opcode>, f64) {
        let blocks = self.matching_blocks();
        let (mut i, mut j) = (0, 0);
        let mut out = vec![];
        for &(ai, bj, size) in &blocks {
            let tag = if i < ai && j < bj {
                "replace"
            } else if i < ai {
                "delete"
            } else if j < bj {
                "insert"
            } else {
                ""
            };
            if !tag.is_empty() {
                out.push((tag, i, ai, j, bj));
            }
            (i, j) = (ai + size, bj + size);
            if size > 0 {
                out.push(("equal", ai, i, bj, j));
            }
        }
        let matches: usize = blocks.iter().map(|b| b.2).sum();
        let len = self.a.len() + self.b.len();
        let ratio = if len > 0 { 2.0 * matches as f64 / len as f64 } else { 1.0 };
        (out, ratio)
    }
}

const KEYWORD_WEIGHTS: [(&str, i64); 10] = [
    ("continue", 5),
    ("return", 4),
    ("break", 3),
    ("lock", 4),
    ("unlock", 4),
    ("Lock", 4),
    ("null", 2),
    ("NULL", 2),
    ("Owner", 3),
    ("if", 2),
];

/// Below this the bodies are wholly different; at or above, identical.
const MIN_RATIO: f64 = 0.55;
const MAX_RATIO: f64 = 0.999;

/// `str.isidentifier()` for a token: multi-char tokens are ASCII by construction; a lone
/// non-ASCII char matched the regex's catch-all.
fn is_identifier(t: &str) -> bool {
    let mut cs = t.chars();
    let Some(c0) = cs.next() else { return false };
    (c0 == '_' || c0.is_alphabetic()) && cs.all(|c| c == '_' || c.is_alphanumeric())
}

struct Diff {
    ratio: f64,
    snippets: Vec<String>,
    score: i64,
    reasons: Vec<String>,
}

fn diff_bodies(a: &str, b: &str, name_a: &str, name_b: &str) -> Option<Diff> {
    let ta = normalise_tokens(a, name_a, name_b);
    let tb = normalise_tokens(b, name_a, name_b);
    if ta.is_empty() || tb.is_empty() {
        return None;
    }
    let sm = Matcher::new(&ta, &tb);
    let (ops, ratio) = sm.opcodes_and_ratio();
    if !(MIN_RATIO..MAX_RATIO).contains(&ratio) {
        return None;
    }
    let (mut score, mut reasons, mut snippets) = (0i64, Vec::<String>::new(), vec![]);
    let clip = |xs: &[String]| xs.join(" ").chars().take(80).collect::<String>();
    for (tag, i1, i2, j1, j2) in ops {
        if tag == "equal" {
            continue;
        }
        let (ca, cb) = (&ta[i1..i2], &tb[j1..j2]);
        snippets.push(format!("  [{tag}] A: {}  B: {}", py_repr(&clip(ca)), py_repr(&clip(cb))));
        for (kw, w) in KEYWORD_WEIGHTS {
            if ca.iter().chain(cb).any(|t| t == kw) {
                score += w;
                // Each opcode that carries the keyword names it once; the Python's guard
                // compared the bare keyword against `keyword:`-prefixed entries, so it never
                // fired and a reason repeated once per opcode.
                let r = format!("keyword:{kw}");
                if !reasons.contains(&r) {
                    reasons.push(r);
                }
            }
        }
        // A different variable passed to the same callee: one identifier swapped for another.
        if tag == "replace" && ca.len() == 1 && cb.len() == 1 {
            let (x, y) = (&ca[0], &cb[0]);
            if is_identifier(x) && is_identifier(y) && x != y {
                score += 6;
                reasons.push(format!("single-token-swap:{x}!={y}"));
            }
        }
        // A guard present on one side only: a one-sided chunk with both `if` and `{`.
        let one_sided = match tag {
            "delete" => Some(ca),
            "insert" => Some(cb),
            _ => None,
        };
        if one_sided.is_some_and(|c| c.iter().any(|t| t == "if") && c.iter().any(|t| t == "{")) {
            score += 8;
            reasons.push("one-sided-guard".into());
        }
    }
    (score != 0).then_some(Diff { ratio, snippets, score, reasons })
}

fn arch_gate_pairs(funcs: &[Func]) -> Vec<(Func, Func, String)> {
    let mut order: Vec<&str> = vec![];
    let mut by: HashMap<&str, Vec<&Func>> = HashMap::new();
    for f in funcs {
        if !by.contains_key(f.name.as_str()) {
            order.push(&f.name);
        }
        by.entry(&f.name).or_default().push(f);
    }
    let mut out = vec![];
    for name in order {
        let gated: Vec<&Func> = by[name]
            .iter()
            .copied()
            .filter(|f| f.cfg.as_deref().is_some_and(|c| c.contains("target_arch") || c.contains("target_pointer_width")))
            .collect();
        for i in 0..gated.len() {
            for j in i + 1..gated.len() {
                let why = format!(
                    "arch-gate:{}|{}",
                    gated[i].cfg.as_deref().unwrap_or(""),
                    gated[j].cfg.as_deref().unwrap_or("")
                );
                out.push((gated[i].clone(), gated[j].clone(), why));
            }
        }
    }
    out
}

fn name_pairs(funcs: &[Func]) -> Vec<(Func, Func, String)> {
    let mut out = vec![];
    for i in 0..funcs.len() {
        for j in i + 1..funcs.len() {
            let (a, b) = (&funcs[i], &funcs[j]);
            if a.name == b.name {
                continue;
            }
            if let Some(r) = name_pair_reason(&a.name, &b.name) {
                out.push((a.clone(), b.clone(), format!("name-pair:{r}")));
            }
        }
    }
    out
}

/// Two adjacent top-level loops in one function with substantial bodies: the fsrtl
/// "shared loop directly above the exclusive loop" shape. Nested loops are skipped: they
/// routinely differ on purpose (hand-checked: pure noise).
fn adjacent_loop_pairs(funcs: &[Func]) -> Vec<(Func, Func, String)> {
    static LOOP: OnceLock<Regex> = OnceLock::new();
    let loop_re = re(&LOOP, r"\b(for|while|loop)\b[^{]*\{");
    let mut out = vec![];
    for f in funcs {
        let s: String = f.body.iter().collect();
        let ix = CharIdx::new(&s);
        let nl = newline_prefix(&f.body);
        let mut loops: Vec<(usize, Vec<char>)> = vec![];
        let mut last_end: Option<usize> = None;
        for m in loop_re.find_iter(&s) {
            let start = ix.of(m.start());
            if last_end.is_some_and(|e| start < e) {
                continue;
            }
            let brace = ix.of(m.end()) - 1;
            let Some(close) = find_matching_brace(&f.body, brace) else { continue };
            let inner = f.body[brace + 1..close].to_vec();
            last_end = Some(close);
            if count_nl(&inner) < 4 {
                continue;
            }
            loops.push((start, inner));
        }
        for i in 0..loops.len() {
            if let Some(j) = (i + 1 < loops.len()).then_some(i + 1) {
                let line = |at: usize| f.start_line + nl[at];
                let fake = |k: usize, at: usize, body: &[char]| Func {
                    name: format!("{}#loop{k}", f.name),
                    start_line: line(at),
                    body: body.to_vec(),
                    cfg: None,
                };
                out.push((
                    fake(i, loops[i].0, &loops[i].1),
                    fake(j, loops[j].0, &loops[j].1),
                    format!("adjacent-loop-in:{}", f.name),
                ));
            }
        }
    }
    out
}

pub struct Finding {
    pub kind: String,
    pub file: PathBuf,
    pub name_a: String,
    pub name_b: String,
    pub line_a: usize,
    pub line_b: usize,
    pub score: i64,
    pub reasons: Vec<String>,
    pub diff_snippet: String,
    pub ratio: f64,
}

pub fn scan(root: &Path, min_lines: i64) -> Result<Vec<Finding>, String> {
    let rust_dir = root.join("sdk/lib/rust");
    // The shared source walk prunes mutable output BEFORE scandir.
    let mut paths: Vec<PathBuf> = source_walk(&rust_dir, &[])?
        .into_iter()
        .flat_map(|(dir, files)| files.into_iter().filter(|f| f.ends_with(".rs")).map(move |f| dir.join(f)))
        .collect();
    paths.sort_by_key(|p| path_key(p));
    let mut findings = vec![];
    for path in paths {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if path.to_string_lossy().contains("/target/") || generated(&name) {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else { continue };
        let text: Vec<char> = String::from_utf8_lossy(&bytes).chars().collect();
        let funcs = extract_functions(&text);
        if funcs.is_empty() {
            continue;
        }
        let mut cands = arch_gate_pairs(&funcs);
        if funcs.len() <= MAX_FUNCS_FOR_NAME_PAIRING {
            cands.extend(name_pairs(&funcs));
        }
        cands.extend(adjacent_loop_pairs(&funcs));
        let mut seen: HashSet<(String, String, usize, usize)> = HashSet::new();
        for (a, b, kind) in cands {
            if !seen.insert((a.name.clone(), b.name.clone(), a.start_line, b.start_line)) {
                continue;
            }
            if (count_nl(&a.body) as i64) < min_lines || (count_nl(&b.body) as i64) < min_lines {
                continue;
            }
            let (ba, bb): (String, String) = (a.body.iter().collect(), b.body.iter().collect());
            let Some(d) = diff_bodies(&ba, &bb, &a.name, &b.name) else { continue };
            if d.snippets.is_empty() {
                continue;
            }
            // Adjacent loops walk two DIFFERENT collections, so plain identifier drift is
            // expected there. Report one only above a much higher similarity bar AND with a
            // whole guard on one side, the fsrtl bug's actual shape (~600 -> ~80).
            if kind.starts_with("adjacent-loop-in")
                && (d.ratio < 0.85 || !d.reasons.iter().any(|r| r == "one-sided-guard"))
            {
                continue;
            }
            findings.push(Finding {
                kind,
                file: path.clone(),
                name_a: a.name,
                name_b: b.name,
                line_a: a.start_line,
                line_b: b.start_line,
                score: d.score,
                reasons: d.reasons,
                diff_snippet: d.snippets.into_iter().take(12).collect::<Vec<_>>().join("\n"),
                ratio: d.ratio,
            });
        }
    }
    findings.sort_by(|x, y| {
        y.score
            .cmp(&x.score)
            .then_with(|| x.file.to_string_lossy().cmp(&y.file.to_string_lossy()))
            .then_with(|| x.line_a.cmp(&y.line_a))
    });
    Ok(findings)
}

/// Python `repr(round(x, 3))` for a ratio in [0.55, 0.999).
fn round3(x: f64) -> String {
    let r: f64 = format!("{x:.3}").parse().unwrap_or(x);
    let s = format!("{r}");
    if s.contains('.') { s } else { format!("{s}.0") }
}

const USAGE: &str = "usage: scan_sibling_drift.py [-h] [--root ROOT] [--top TOP]\n                             [--min-lines MIN_LINES] [--min-score MIN_SCORE]\n                             [--json] [-v]";
const HELP: &str = r#"usage: scan_sibling_drift.py [-h] [--root ROOT] [--top TOP]
                             [--min-lines MIN_LINES] [--min-score MIN_SCORE]
                             [--json] [-v]

Find near-identical sibling functions in sdk/lib/rust that diverge on one line.

No oracle needed: this does not compare against upstream ReactOS. It looks for pairs
of Rust functions in the SAME FILE whose names are conventionally paired (Shared/
Exclusive, Acquire/Release, Nt<X>/Zw<X>, <X>/<X>Ex), or that are textually identical
twins gated on different `#[cfg(target_arch = ...)]` / `#[cfg(target_pointer_width =
...)]` attributes, or that are two loop constructs adjacent inside one function.
A/W (ANSI/wide) and Get/Set pairs were tried and dropped -- see the report for why.
It normalises each pair's bodies (so the pair's own names and the token that
legitimately differs between them collapse to a placeholder) and reports the
residual diff. A residual diff on an otherwise-identical body is exactly the shape
of bug this tool exists to find: a guard, a variable, or a call argument that is
present on one side and not the other for no principled reason.

This is a heuristic source scanner, not a Rust parser. It is deliberately tuned to
produce few, high-confidence candidates rather than exhaustive coverage -- see
docs/engineering/active-lanes/sibling-drift-findings.md for the false-positive
classes and the hand-verified results.

Usage:
    scan_sibling_drift.py [--root DIR] [--top N] [--min-lines N] [--json] [-v]

Read-only: never writes, never touches git, never builds anything.

options:
  -h, --help            show this help message and exit
  --root ROOT           repo root (default: cwd)
  --top TOP             max findings to print (default: 40)
  --min-lines MIN_LINES
                        minimum body length (newlines) for BOTH siblings to be
                        considered (default: 6)
  --min-score MIN_SCORE
                        drop candidates scoring below this (default: 12) --
                        keeps output small
  --json                emit JSON instead of text
  -v, --verbose         print full diff snippets
"#;

/// `tools/codegen scan-sibling-drift [--root DIR] [--top N] [--min-lines N] [--min-score N] [--json] [-v]`.
pub fn cli(argv: &[String]) -> u8 {
    let argv: Vec<String> = argv.iter().map(|a| if a == "-v" { "--verbose".into() } else { a.clone() }).collect();
    let opts = [
        Opt { name: "--root", value: true, choices: &[] },
        Opt { name: "--top", value: true, choices: &[] },
        Opt { name: "--min-lines", value: true, choices: &[] },
        Opt { name: "--min-score", value: true, choices: &[] },
        Opt { name: "--json", value: false, choices: &[] },
        Opt { name: "--verbose", value: false, choices: &[] },
    ];
    let fail = |e: String| {
        eprintln!("{USAGE}\nscan_sibling_drift.py: error: {e}");
        2
    };
    let a = match argparse(&opts, &argv) {
        Ok(Parsed::Run(a)) => a,
        Ok(Parsed::Help) => {
            print!("{HELP}");
            return 0;
        }
        Err(e) => return fail(e),
    };
    let mut ints = HashMap::new();
    for (name, default) in [("--top", 40i64), ("--min-lines", 6), ("--min-score", 12)] {
        let v = match a.get(name) {
            None => default,
            Some(s) => match py_int(s) {
                Some(n) => n,
                None => return fail(format!("argument {name}: invalid int value: {}", py_repr(s))),
            },
        };
        ints.insert(name, v);
    }
    let root = resolve(Path::new(a.get("--root").map_or(".", String::as_str)));
    let findings = match scan(&root, ints["--min-lines"]) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("scan_sibling_drift: {e}");
            return 1;
        }
    };
    let findings: Vec<Finding> = findings.into_iter().filter(|f| f.score >= ints["--min-score"]).collect();
    let top = head(&findings, ints["--top"]);
    let rel = |f: &Finding| f.file.strip_prefix(&root).unwrap_or(&f.file).display().to_string();
    if a.contains_key("--json") {
        let list = top
            .iter()
            .map(|f| {
                PyJson::Obj(vec![
                    ("kind".into(), PyJson::Str(f.kind.clone())),
                    ("file".into(), PyJson::Str(rel(f))),
                    ("a".into(), PyJson::Str(format!("{}:{}", f.name_a, f.line_a))),
                    ("b".into(), PyJson::Str(format!("{}:{}", f.name_b, f.line_b))),
                    ("score".into(), PyJson::Int(f.score)),
                    ("ratio".into(), PyJson::Raw(round3(f.ratio))),
                    ("reasons".into(), PyJson::List(f.reasons.iter().map(|r| PyJson::Str(r.clone())).collect())),
                ])
            })
            .collect();
        println!("{}", PyJson::List(list).dumps_indent(2, false));
        return 0;
    }
    println!("# scan_sibling_drift: {} candidate(s) total, showing top {}\n", findings.len(), top.len());
    for f in top {
        println!("score={:3} ratio={:.2} {}", f.score, f.ratio, f.kind);
        println!("  {}:{}  {}", rel(f), f.line_a, f.name_a);
        println!("  {}:{}  {}", rel(f), f.line_b, f.name_b);
        println!("  reasons: {}", f.reasons.join(", "));
        if a.contains_key("--verbose") {
            println!("{}", f.diff_snippet);
        }
        println!();
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The retired Python facade's control: an empty tree scans clean through the CLI.
    #[test]
    fn an_empty_tree_scans_clean_through_the_cli() {
        let tmp = std::env::temp_dir().join(format!("sibling-drift-empty-{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("sdk/lib/rust/x/src")).unwrap();
        assert!(scan(&tmp, 6).unwrap().is_empty());
        assert_eq!(cli(&["--root".into(), tmp.display().to_string()]), 0);
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    fn toks(s: &str) -> Vec<String> {
        s.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn comments_go_and_their_newlines_stay() {
        let got: String = strip_comments(&chars("a // x\nb /* y\nz */ c\n//! doc")).iter().collect();
        assert_eq!(got, "a \nb  c\n");
    }

    #[test]
    fn braces_inside_strings_chars_and_lifetimes_do_not_count() {
        // A `'}'` char literal and a `"{"` string must not move the depth; a lifetime
        // (`'a`, no closing quote within two chars) must not open a char literal.
        let src = chars(r#"{ let c = '}'; let s = "{\"}"; fn f<'a>(x: &'a u8) { } }"#);
        assert_eq!(find_matching_brace(&src, 0), Some(src.len() - 1));
        assert_eq!(find_matching_brace(&chars("{ {"), 0), None);
    }

    #[test]
    fn functions_carry_their_line_and_nearest_cfg() {
        let text = chars("// header\n#[cfg(target_arch = \"x86\")]\npub unsafe extern \"C\" fn A(x: u8) {\n    x;\n}\nfn decl();\nfn B() { }\n");
        let fs = extract_functions(&text);
        let got: Vec<(String, usize, Option<String>)> = fs.iter().map(|f| (f.name.clone(), f.start_line, f.cfg.clone())).collect();
        assert_eq!(
            got,
            [("A".to_owned(), 2, Some("target_arch = \"x86\"".to_owned())), ("B".to_owned(), 7, None)],
            "a body-less declaration is skipped, not paired with the next brace"
        );
    }

    #[test]
    fn name_pairs_are_the_four_conventions_and_only_them() {
        assert_eq!(name_pair_reason("ExAcquireShared", "ExAcquireExclusive"), Some("Shared/Exclusive"));
        assert_eq!(name_pair_reason("KeReleaseLock", "KeAcquireLock"), Some("Acquire/Release"));
        assert_eq!(name_pair_reason("NtClose", "ZwClose"), Some("Nt/Zw"));
        assert_eq!(name_pair_reason("CreateThreadEx", "CreateThread"), Some("X/XEx"));
        // A/W and Get/Set were tried and dropped: their bodies differ on purpose.
        assert_eq!(name_pair_reason("MessageBoxA", "MessageBoxW"), None);
        assert_eq!(name_pair_reason("GetValue", "SetValue"), None);
        assert_eq!(name_pair_reason("Same", "Same"), None);
    }

    #[test]
    fn matcher_reproduces_difflib() {
        // Expected values printed by CPython's difflib.SequenceMatcher(autojunk=False).
        let case = |a: &str, b: &str| {
            let (a, b) = (toks(a), toks(b));
            let (ops, ratio) = Matcher::new(&a, &b).opcodes_and_ratio();
            (ops, ratio)
        };
        let (ops, ratio) = case("a b c d e f", "a x c d f g");
        assert_eq!(
            ops,
            [("equal", 0, 1, 0, 1), ("replace", 1, 2, 1, 2), ("equal", 2, 4, 2, 4), ("delete", 4, 5, 4, 4), ("equal", 5, 6, 4, 5), ("insert", 6, 6, 5, 6)]
        );
        assert_eq!(ratio, 0.6666666666666666);
        let (ops, ratio) = case("if x { return } y", "y");
        assert_eq!(ops, [("delete", 0, 5, 0, 0), ("equal", 5, 6, 0, 1)]);
        assert_eq!(ratio, 0.2857142857142857);
        let (ops, ratio) = case("a b x c d", "a b c d");
        assert_eq!(ops, [("equal", 0, 2, 0, 2), ("delete", 2, 3, 2, 2), ("equal", 3, 5, 2, 4)]);
        assert_eq!(ratio, 0.8888888888888888);
        assert_eq!(case("q w e", "q w e").1, 1.0);
    }

    #[test]
    fn a_one_sided_guard_scores_and_each_keyword_is_named_once() {
        let a = "let x = f ( a ) ; if a { return ; } g ( x ) ; h ( x ) ; if b { return ; } k ( x ) ;";
        let b = "let x = f ( a ) ; g ( x ) ; h ( x ) ; k ( x ) ;";
        let d = diff_bodies(a, b, "A", "B").expect("a guard missing on one side is a finding");
        assert!(d.reasons.iter().any(|r| r == "one-sided-guard"), "{:?}", d.reasons);
        let n = d.reasons.iter().filter(|r| *r == "keyword:return").count();
        assert_eq!(n, 1, "{:?}", d.reasons);
        assert!(d.score >= 8 + 4);
    }

    #[test]
    fn identical_and_wholly_different_bodies_are_not_findings() {
        assert!(diff_bodies("a ( b ) ;", "a ( b ) ;", "A", "B").is_none());
        assert!(diff_bodies("a b c d e f g", "u v w x y z q", "A", "B").is_none());
    }

    #[test]
    fn the_pair_names_and_swap_words_normalise_away() {
        assert_eq!(
            normalise_tokens("ExAcquireShared ( ) ; NtFoo ; SharedThing", "ExAcquireShared", "ExAcquireExclusive"),
            ["<SELF>", "(", ")", ";", "<SWAP>Foo", ";", "<SWAP>Thing"]
        );
    }

    #[test]
    fn json_ratio_is_pythons_round_repr() {
        assert_eq!(round3(0.6666666666666666), "0.667");
        assert_eq!(round3(0.8571428571428571), "0.857");
        assert_eq!(round3(0.7), "0.7");
    }
}
