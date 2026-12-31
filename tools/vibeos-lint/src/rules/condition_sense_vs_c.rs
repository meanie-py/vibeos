//! A condition whose sense differs from its C twin's: `if !rects.is_null() || count == 0` for the
//! C's `if (!rects || count == 0)`.
//!
//! gdiplus' GdipAddPathRectanglesI refused every valid call that way, mpr said "no network" when
//! there was one, msvfw32 set the drawing up again for every frame (eight functions in all,
//! 2026-12-31). It compiles, and nothing but the wrong branch shows it.
//!
//! Every condition (`if`, `while`, `for`, `?:`) becomes a formula over its comparisons, spelled
//! alike for both languages: `!p`, `p == NULL` and `p.is_null()` are one. Conditions of a function
//! and its C twin that compare the same things are paired in order, if both sides have equally
//! many, and their truth tables compared:
//!
//! * equal: fine;
//! * the exact opposite: fine if the branches are swapped too, or if a C `while (c)` became
//!   `if !c { break }`; reported if the branches kept their places;
//! * anything else (one part of `a || b` negated, `&&` for `||`): reported.
//!
//! `// nolint: condition-sense-vs-c (why)` on the condition's line suppresses, for Rust that
//! corrects its C on purpose.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::LazyLock;

pub struct ConditionSenseVsC;
impl Rule for ConditionSenseVsC {
    fn name(&self) -> &'static str {
        "scan_condition_sense_vs_c"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let index = c.c_twins();
        let files: Vec<_> = c.rust_files().filter(|f| !SKIP.is_match(&f.path.to_string_lossy())).collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| scan(&f.text, &f.path, index).into_iter().map(move |x| format!("{}:{x}", f.path.display())))
            .collect();
        out.sort();
        Ok(out)
    }
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$|/tests?[/.])").unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"\bnolint:[\w\s,-]*\bcondition-sense-vs-c\b").unwrap());
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"[A-Za-z_]\w*|\d(?:[eEpP][+-]\d|\.\d|\w)*|\|\||&&|==|!=|<<=?|>>=?|<=|>=|->|=>|::|[-+*/%&|^]=|--|\+\+|\S").unwrap()
});

#[derive(Clone, Copy)]
pub(super) struct Tok<'a> {
    pub(super) s: &'a str,
    pub(super) at: usize,
}
/// `blanked` has no comments and strings any more; a C directive's line is no code either.
pub(super) fn tokens(blanked: &str, rust: bool) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut directive = false;
    for line in blanked.split_inclusive('\n') {
        let here = directive || (!rust && line.trim_start().starts_with('#'));
        directive = here && line.trim_end().ends_with('\\');
        if !here {
            out.extend(TOKEN.find_iter(line).map(|m| Tok { s: m.as_str(), at: at + m.start() }));
        }
        at += line.len();
    }
    out
}
pub(super) fn word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
}
pub(super) fn number(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_digit())
}
/// The index of the bracket that closes the one at `open`.
pub(super) fn close(t: &[Tok], open: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, x) in t.iter().enumerate().skip(open) {
        match x.s {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// What a comparison says of its operands. The two of a line are each other's opposite.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
enum Kind {
    Zero,
    Negative,
    Equal,
    Less,
    Greater,
}
#[derive(Clone, Debug)]
enum Form {
    /// (kind, operands, holds)
    Is(Kind, String, bool),
    All(Vec<Form>),
    Any(Vec<Form>),
}
impl Form {
    fn not(self) -> Self {
        match self {
            Form::Is(k, x, holds) => Form::Is(k, x, !holds),
            Form::All(v) => Form::Any(v.into_iter().map(Form::not).collect()),
            Form::Any(v) => Form::All(v.into_iter().map(Form::not).collect()),
        }
    }
    fn atoms<'a>(&'a self, out: &mut BTreeSet<(Kind, &'a str)>) {
        match self {
            Form::Is(k, x, _) => {
                out.insert((*k, x));
            }
            Form::All(v) | Form::Any(v) => v.iter().for_each(|f| f.atoms(out)),
        }
    }
    fn holds(&self, atoms: &[(Kind, &str)], row: u32) -> bool {
        match self {
            Form::Is(k, x, holds) => {
                let i = atoms.iter().position(|a| a.0 == *k && a.1 == x).unwrap();
                (row >> i & 1 == 1) == *holds
            }
            Form::All(v) => v.iter().all(|f| f.holds(atoms, row)),
            Form::Any(v) => v.iter().any(|f| f.holds(atoms, row)),
        }
    }
}

/// Casts, paths and pointer plumbing: no operand's name.
static NOISE: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    "as mut const core std ptr addr_of addr_of_mut raw cast cast_mut cast_const offset add wrapping_add wrapping_sub \
     as_ptr as_mut_ptr get unsafe self this This struct read_unaligned read_volatile read \
     __bindgen_anon_1 __bindgen_anon_2 __bindgen_anon_3 DUMMYUNIONNAME DUMMYSTRUCTNAME u s"
        .split_whitespace()
        .collect()
});
const ZERO: &[&str] = &[
    "NULL", "nullptr", "FALSE", "false", "null", "null_mut", "S_OK", "ERROR_SUCCESS", "STATUS_SUCCESS", "NO_ERROR",
];

fn value(s: &str) -> Option<u64> {
    let s = s.replace('_', "");
    let digits = |s: &str, radix| {
        let end = s.find(|c: char| !c.is_digit(radix)).unwrap_or(s.len());
        u64::from_str_radix(&s[..end], radix).ok()
    };
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => digits(hex, 16),
        None => digits(&s, 10),
    }
}
/// The names and numbers of an expression, in any order.
fn key(t: &[Tok]) -> Option<String> {
    let mut names = BTreeSet::new();
    for (i, x) in t.iter().enumerate() {
        // `addr_of_mut!(x)` negates nothing.
        if x.s == "!" && i > 0 && word(t[i - 1].s) {
            continue;
        }
        if number(x.s) {
            names.insert(value(x.s)?.to_string());
        } else if word(x.s) && !NOISE.contains(x.s) {
            names.insert(match x.s {
                "null_mut" | "nullptr" => "null".into(),
                s => s.to_lowercase().replace('_', ""),
            });
        } else if x.s == "~" || x.s == "!" {
            names.insert("~".into());
        } else if matches!(x.s, "{" | "}" | "=>" | "?" | ";") {
            return None;
        }
    }
    let named = names.iter().any(|n| n != "~" && !number(n));
    named.then(|| names.into_iter().collect::<Vec<_>>().join(" "))
}
/// Without the casts, which each language spells its own way.
fn uncast<'a>(t: &[Tok<'a>], rust: bool) -> Vec<Tok<'a>> {
    let mut out: Vec<Tok> = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if rust && t[i].s == "::" && t.get(i + 1).is_some_and(|x| x.s == "<") {
            // `null_mut::<T>`
            let mut depth = 0;
            i += 1;
            while i < t.len() {
                match t[i].s {
                    "<" => depth += 1,
                    ">" => depth -= 1,
                    ">>" => depth -= 2,
                    _ => {}
                }
                i += 1;
                if depth <= 0 {
                    break;
                }
            }
        } else if rust && t[i].s == "as" {
            i += 1;
            while i + 1 < t.len() && t[i].s == "*" && matches!(t[i + 1].s, "mut" | "const") {
                i += 2;
            }
            while i < t.len() && t[i].s == "::" {
                i += 1;
            }
            if i < t.len() && matches!(t[i].s, "[" | "(") {
                i = close(t, i).unwrap_or(t.len());
            }
            i += 1;
            while i + 1 < t.len() && t[i].s == "::" && word(t[i + 1].s) {
                i += 2;
            }
        } else if !rust && t[i].s == "(" && !out.last().is_some_and(|p| word(p.s) && p.s != "return" || p.s == ")" || p.s == "]") {
            let end = close(t, i).unwrap_or(t.len());
            let inner = &t[i + 1..end];
            let stars = inner.iter().rev().take_while(|x| x.s == "*").count();
            let names = &inner[..inner.len() - stars];
            let operand = t.get(end + 1).is_some_and(|x| word(x.s) || number(x.s) || matches!(x.s, "(" | "~"))
                || stars > 0 && t.get(end + 1).is_some_and(|x| matches!(x.s, "&" | "*" | "-"));
            if operand && !names.is_empty() && names.iter().all(|x| word(x.s)) {
                i = end + 1;
            } else {
                out.push(t[i]);
                i += 1;
            }
        } else {
            out.push(t[i]);
            i += 1;
        }
    }
    out
}
pub(super) fn unwrap<'a, 'b>(mut t: &'b [Tok<'a>]) -> &'b [Tok<'a>] {
    while t.len() > 2 && t[0].s == "(" && close(t, 0) == Some(t.len() - 1) {
        t = &t[1..t.len() - 1];
    }
    t
}
pub(super) fn top(t: &[Tok], is: impl Fn(&str) -> bool) -> Vec<usize> {
    let mut depth = 0;
    let mut out = Vec::new();
    for (i, x) in t.iter().enumerate() {
        match x.s {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            s if depth == 0 && is(s) => out.push(i),
            _ => {}
        }
    }
    out
}
fn split<'a, 'b>(t: &'b [Tok<'a>], at: &[usize]) -> Vec<&'b [Tok<'a>]> {
    let mut from = 0;
    let mut out = Vec::new();
    for &i in at.iter().chain([&t.len()]) {
        out.push(&t[from..i]);
        from = i + 1;
    }
    out
}
fn is_zero(t: &[Tok]) -> bool {
    let mut last = unwrap(t);
    while last.len() > 2 && last[last.len() - 1].s == ")" && last[last.len() - 2].s == "(" {
        last = &last[..last.len() - 2];
    }
    match last {
        [x] => number(x.s) && value(x.s) == Some(0) || ZERO.contains(&x.s),
        [path @ .., x] => ZERO.contains(&x.s) && path.iter().all(|p| p.s == "::" || word(p.s)),
        [] => false,
    }
}
/// `t` without its casts. None: nothing that can be compared.
fn form(t: &[Tok], rust: bool) -> Option<Form> {
    let t = unwrap(t);
    if t.is_empty() {
        return None;
    }
    for (op, all) in [("||", false), ("&&", true)] {
        let at = top(t, |s| s == op);
        if !at.is_empty() {
            let parts = split(t, &at).into_iter().map(|p| form(p, rust)).collect::<Option<Vec<_>>>()?;
            return Some(if all { Form::All(parts) } else { Form::Any(parts) });
        }
    }
    if !rust {
        // `(p = f())` is p, `(a, b)` is b.
        if let Some(&i) = top(t, |s| s == ",").last() {
            return form(&t[i + 1..], rust);
        }
        if let Some(&i) = top(t, |s| s == "=").first() {
            return form(&t[..i], rust);
        }
    }
    if let Some(&i) = top(t, |s| matches!(s, "==" | "!=" | "<" | "<=" | ">" | ">=")).last() {
        let (mut a, mut b, mut op) = (&t[..i], &t[i + 1..], t[i].s);
        let one = |t: &[Tok]| matches!(unwrap(t), [x] if matches!(x.s, "TRUE" | "true") || number(x.s) && value(x.s) == Some(1));
        if is_zero(a) || one(a) && !is_zero(b) {
            (a, b) = (b, a);
            op = match op {
                "<" => ">",
                ">" => "<",
                "<=" => ">=",
                ">=" => "<=",
                same => same,
            };
        }
        let truth = matches!(unwrap(b), [x] if matches!(x.s, "true" | "false"));
        if is_zero(b) || one(b) && matches!(op, "==" | "!=") {
            // In Rust `!flags == 0` is a bitwise not; only next to true and false it isn't.
            let whole = if rust && !truth && unwrap(a).first().is_some_and(|x| x.s == "!") {
                Form::Is(Kind::Zero, key(a)?, false)
            } else {
                form(a, rust)?
            };
            return Some(match op {
                "==" if is_zero(b) => whole.not(),
                "!=" if is_zero(b) => whole,
                "==" => whole,
                "!=" => whole.not(),
                "<" => Form::Is(Kind::Negative, key(a)?, true),
                ">=" => Form::Is(Kind::Negative, key(a)?, false),
                // What counts down to zero is as often unsigned as not.
                ">" => Form::Is(Kind::Zero, key(a)?, false),
                _ => Form::Is(Kind::Zero, key(a)?, true),
            });
        }
        let (mut x, mut y) = (key(a)?, key(b)?);
        if x > y && !matches!(op, "==" | "!=") {
            op = match op {
                "<" => ">",
                ">" => "<",
                "<=" => ">=",
                _ => "<=",
            };
        }
        if x > y {
            std::mem::swap(&mut x, &mut y);
        }
        let (kind, holds) = match op {
            "==" => (Kind::Equal, true),
            "!=" => (Kind::Equal, false),
            "<" => (Kind::Less, true),
            ">=" => (Kind::Less, false),
            ">" => (Kind::Greater, true),
            _ => (Kind::Greater, false),
        };
        return Some(Form::Is(kind, format!("{x} : {y}"), holds));
    }
    if t[0].s == "!" {
        return form(&t[1..], rust).map(Form::not);
    }
    if let [macro_name, rest @ ..] = t {
        let rest = after(rest, "!");
        if rest.first().is_some_and(|x| x.s == "(") && close(rest, 0) == Some(rest.len() - 1) {
            let holds = match macro_name.s {
                "NT_SUCCESS" | "SUCCEEDED" => Some(false),
                "FAILED" => Some(true),
                _ => None,
            };
            if let Some(holds) = holds {
                let inner = unwrap(rest);
                let inner = if rust { inner } else { top(inner, |s| s == "=").first().map_or(inner, |&i| &inner[..i]) };
                return Some(Form::Is(Kind::Negative, key(inner)?, holds));
            }
        }
    }
    if rust && t.len() > 4 {
        let (x, tail) = t.split_at(t.len() - 4);
        if tail[0].s == "." && tail[2].s == "(" && tail[3].s == ")" {
            match tail[1].s {
                "is_null" | "is_none" => return form(x, rust).map(Form::not),
                "is_some" => return form(x, rust),
                _ => {}
            }
        }
    }
    Some(Form::Is(Kind::Zero, key(t)?, false))
}
/// `t` without a leading `first`: `NT_SUCCESS!(..)` as `NT_SUCCESS(..)`.
fn after<'a, 'b>(t: &'b [Tok<'a>], first: &str) -> &'b [Tok<'a>] {
    if t.first().is_some_and(|x| x.s == first) { &t[1..] } else { t }
}

struct Condition {
    form: Form,
    at: usize,
    looping: bool,
    /// The names in what runs if it holds, and in what runs otherwise.
    then: BTreeSet<String>,
    other: BTreeSet<String>,
    /// All that runs if it holds is a `return`, `break`, `continue` or `goto`.
    leaves: bool,
    /// `other` is an `else`, not just what follows.
    both: bool,
    text: String,
}
/// From `i`: one statement or block; its end.
fn statement(t: &[Tok], i: usize) -> usize {
    if t.get(i).is_some_and(|x| x.s == "{") {
        return close(t, i).map_or(t.len(), |e| e + 1);
    }
    let mut depth = 0;
    for (j, x) in t.iter().enumerate().skip(i) {
        match x.s {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth < 0 {
                    return j;
                }
            }
            ";" if depth == 0 => return j + 1,
            _ => {}
        }
    }
    t.len()
}
fn names(t: &[Tok]) -> BTreeSet<String> {
    const PLAIN: &[&str] = &["if", "else", "while", "let", "BOOL", "DWORD", "UINT", "INT", "i32", "u32", "usize", "isize", "ffi", "c_int", "c_void"];
    t.iter()
        .filter(|x| word(x.s) && !NOISE.contains(x.s) && !PLAIN.contains(&x.s) || number(x.s))
        .map(|x| match x.s {
            "goto" => "break".into(),
            "null_mut" | "nullptr" => "null".into(),
            s if number(s) => value(s).unwrap_or(0).to_string(),
            s => s.to_lowercase().replace('_', ""),
        })
        .collect()
}
/// How much of the code after a condition tells what it does.
const ARM: usize = 60;

fn conditions(body: &str, rust: bool) -> Vec<Condition> {
    let t = tokens(body, rust);
    let cut = |from: usize, to: usize| &t[from.min(t.len())..to.min(from + ARM).min(t.len()).max(from.min(t.len()))];
    let mut out = Vec::new();
    let mut add = |c: &[Tok], looping: bool, then: &[Tok], other: &[Tok], both: bool| {
        if c.is_empty() || c[0].s == "let" {
            return;
        }
        let Some(form) = form(&uncast(c, rust), rust) else { return };
        let end = c[c.len() - 1];
        out.push(Condition {
            form,
            at: c[0].at,
            looping,
            then: names(then),
            other: names(other),
            leaves: after(then, "{").first().is_some_and(|x| matches!(x.s, "return" | "break" | "continue" | "goto")),
            both,
            text: body[c[0].at..end.at + end.s.len()].split_whitespace().collect::<Vec<_>>().join(" "),
        });
    };
    for i in 0..t.len() {
        let looping = t[i].s == "while";
        if looping || t[i].s == "if" {
            let (from, to) = if rust {
                let Some(brace) = find_brace(&t, i + 1) else { continue };
                (i + 1, brace)
            } else {
                if t.get(i + 1).is_none_or(|x| x.s != "(") {
                    continue;
                }
                let Some(end) = close(&t, i + 1) else { continue };
                (i + 2, end)
            };
            let start = if rust { to } else { to + 1 };
            let then = statement(&t, start);
            let both = t.get(then).is_some_and(|x| x.s == "else");
            let other = if both { statement(&t, then + 1) } else { then + ARM };
            add(&t[from..to], looping, cut(start, then), cut(then, other), both);
        } else if !rust && t[i].s == "for" && t.get(i + 1).is_some_and(|x| x.s == "(") {
            let Some(end) = close(&t, i + 1) else { continue };
            if let [first, second] = top(&t[i + 2..end], |s| s == ";")[..] {
                add(&t[i + 3 + first..i + 2 + second], true, &[], &[], false);
            }
        } else if !rust && t[i].s == "?" {
            let mut depth = 0;
            let mut from = i;
            while from > 0 {
                match t[from - 1].s {
                    ")" | "]" => depth += 1,
                    "(" | "[" if depth == 0 => break,
                    "(" | "[" => depth -= 1,
                    "," | ";" | "{" | "}" | "?" | ":" | "=" | "return" | "+=" | "|=" if depth == 0 => break,
                    _ => {}
                }
                from -= 1;
            }
            let end = |from: usize, stop: &[&str]| {
                let mut depth = 0;
                (from..t.len())
                    .find(|&j| {
                        match t[j].s {
                            "(" | "[" => depth += 1,
                            ")" | "]" => depth -= 1,
                            _ => {}
                        }
                        depth < 0 || depth == 0 && stop.contains(&t[j].s)
                    })
                    .unwrap_or(t.len())
            };
            let colon = end(i + 1, &[":", ";"]);
            let last = end(colon + 1, &[",", ";", ":"]);
            add(&t[from..i], false, cut(i + 1, colon), cut(colon + 1, last), true);
        }
    }
    out
}
/// The `{` that opens the block of a Rust `if`.
fn find_brace(t: &[Tok], from: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, x) in t.iter().enumerate().skip(from) {
        match x.s {
            "(" | "[" => depth += 1,
            ")" | "]" => depth -= 1,
            "{" if depth == 0 => return Some(i),
            ";" if depth == 0 => return None,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    None
}
fn alike(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    let both = a.intersection(b).count() as f64;
    both / (a.len() + b.len()).max(1) as f64
}
/// In how many of all cases the two give the same answer. None: they compare different things.
fn agreement(c: &Form, r: &Form) -> Option<(usize, usize)> {
    let (mut a, mut b) = (BTreeSet::new(), BTreeSet::new());
    c.atoms(&mut a);
    r.atoms(&mut b);
    if a != b || a.len() > 8 {
        return None;
    }
    let atoms: Vec<_> = a.into_iter().collect();
    let rows = 1u32 << atoms.len();
    Some(((0..rows).filter(|&row| c.holds(&atoms, row) == r.holds(&atoms, row)).count(), rows as usize))
}
/// None: they agree.
fn differ(c: &Condition, r: &Condition) -> Option<&'static str> {
    let (equal, rows) = agreement(&c.form, &r.form)?;
    if equal == rows {
        return None;
    }
    if equal > 0 {
        return Some("is no translation of");
    }
    if c.looping != r.looping {
        // `while (c)` as `loop { if !c { break } .. }`
        return None;
    }
    // `if (c) continue; work();` as `if !c { work(); }`, or the other way round.
    let mut swapped = alike(&c.other, &r.then);
    if r.both {
        // `if (!x) x = y;` as `let x = if x != 0 { x } else { y };`
        swapped = swapped.max(alike(&c.then, &r.other));
    }
    let kept = c.leaves == r.leaves && alike(&c.then, &r.then) > swapped;
    (c.looping || kept).then_some("is the opposite of")
}

fn scan(text: &str, path: &Path, index: &twins::CIndex) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let line_of = |at: usize| newlines.partition_point(|&nl| nl < at) + 1;
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let all = index.get(&fun.name);
        // winegdi's C is in gdi32/wine: no word of the crate's name, but the file's.
        let namesake = || {
            let mut same = all.iter().filter(|t| t.path.file_stem() == path.file_stem());
            same.next().filter(|_| same.next().is_none())
        };
        let Some(twin) = twins::closest(path, all).or_else(namesake) else { continue };
        let by_key = |all: Vec<Condition>| {
            let mut map: BTreeMap<Vec<String>, Vec<Condition>> = BTreeMap::new();
            for c in all {
                let mut atoms = BTreeSet::new();
                c.form.atoms(&mut atoms);
                let key = atoms.iter().map(|a| a.1.to_owned()).collect();
                map.entry(key).or_default().push(c);
            }
            map
        };
        let rust = by_key(conditions(&fun.body, true));
        if rust.is_empty() {
            continue;
        }
        let c = by_key(conditions(&twin.body, false));
        for (key, rs) in &rust {
            let Some(cs) = c.get(key).filter(|cs| cs.len() == rs.len()) else { continue };
            let same = |c: &Condition, r: &Condition| agreement(&c.form, &r.form).is_some_and(|(equal, rows)| equal == rows);
            // The same ones in another order are no fault.
            let mut left: Vec<_> = rs.iter().collect();
            if cs.iter().all(|c| left.iter().position(|r| same(c, r)).map(|i| left.swap_remove(i)).is_some()) {
                continue;
            }
            for (c, r) in cs.iter().zip(rs) {
                let Some(how) = differ(c, r) else { continue };
                let line = line_of(fun.body_start + r.at);
                if lines.get(line - 1).is_some_and(|l| NOLINT.is_match(l)) {
                    continue;
                }
                out.push(format!("{line}: condition-sense-vs-c {}: `{}` {how} the C's `{}`", fun.name, r.text, c.text));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;

    fn run(c: &str, rust: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new("dll/win32/mpr/wnet.c".into(), format!("DWORD f(void)\n{{\n{c}\n}}\n")),
                SourceFile::new("sdk/lib/rust/mpr-rust/src/mpr/wnet.rs".into(), format!("unsafe fn f() -> DWORD {{\n{rust}\n}}\n")),
            ],
        );
        ConditionSenseVsC.run(&corpus).unwrap()
    }
    fn fires(c: &str, rust: &str) {
        assert_eq!(run(c, rust).len(), 1, "{c} / {rust}: {:?}", run(c, rust));
    }
    fn passes(c: &str, rust: &str) {
        assert_eq!(run(c, rust), Vec::<String>::new(), "{c} / {rust}");
    }

    #[test]
    fn what_shipped_is_reported() {
        fires("if(!rects || count == 0) return InvalidParameter;", "if !rects.is_null() || count == 0 { return InvalidParameter; }");
        fires(
            "if (!table || table->num == 0) ret = NONE; else if (res) ret = g(res);",
            "if !table.is_null() && (*table).num != 0 as DWORD { ret = NONE as DWORD; } else if !res.is_null() { ret = g(res); }",
        );
        fires(
            "if (!whdd->begun) reopen = 1; else if (whdd->hdc != hdc) reopen = 2;",
            "if (*whdd).begun == 1 as BOOL { reopen = 1 as i32; } else if (*whdd).hdc != hdc { reopen = 2 as i32; }",
        );
        fires(
            "if(!GetBits(emf, size, bits)) goto end; chunk = Alloc(size);",
            "'end: { if !(GetBits(emf, size as UINT, bits as LPBYTE) == 0) { break 'end; } chunk = Alloc(size as SIZE_T); }",
        );
        fires(
            "else_if: if (hr != HRESULT_FROM_WIN32(ERROR_NO_MORE_ITEMS)) Print(hr);",
            "if hr == HRESULT_FROM_WIN32!(ERROR_NO_MORE_ITEMS as LONG) { Print((hr) as ULONG); }",
        );
        fires(
            "if (P && IsEqualGUID(&E->Info.Id, Id)) return P;",
            "if !P.is_null() && !IsEqualGUID(core::ptr::addr_of_mut!((*E).Info.Id), Id) { return P; }",
        );
        fires("if (!list->count) return -1; if (list->style & S) x = 0;", "if (*list).count == 1 as INT { return -(1 as INT); } if (*list).style & S != 0 { x = 0; }");
        fires("if(Query(k, NULL, &n)) s[0] = 0; Close(k);", "if Query(k, core::ptr::null_mut(), &mut n) == 0 { s[0] = 0 as WCHAR; } Close(k);");
        fires("while (!Next(k, i, NULL)) i++;", "while !(Next(k, i, core::ptr::null_mut()) == 0) { i += 1; }");
        fires(
            "if (A && (t == E || t == W) && Up(t)) go();",
            "if !A.is_null() && (t == E || t == W && Up(t) != 0) { go(); }",
        );
        fires("x = g(New ? A : B, 1);", "x = g(if New == 0 { A } else { B }, 1);");
    }

    #[test]
    fn the_same_in_other_words_passes() {
        for (c, rust) in [
            ("if (!p) return 1;", "if p.is_null() { return 1; }"),
            ("if (p == NULL) return 1;", "if p == core::ptr::null_mut::<Vec<u8>>() { return 1; }"),
            ("if (!!x) return 1;", "if x != 0 { return 1; }"),
            ("if (x == TRUE) return 1;", "if (x as BOOL) != 0 { return 1; }"),
            ("if (!(a & F)) return 1;", "if (a & F as u32) == 0 { return 1; }"),
            ("if (~a & F) return 1;", "if (!a & F) != 0 { return 1; }"),
            ("if (!NT_SUCCESS(s = g())) return 1;", "s = g(); if !NT_SUCCESS!(s) { return 1; }"),
            ("if (FAILED(s)) return 1;", "if s < 0 { return 1; }"),
            ("if (!(p = g(a))) return 1;", "p = g(a); if p.is_null() { return 1; }"),
            ("if (!(a && b == 2)) return 1;", "if a == 0 || b != 2 { return 1; }"),
            ("if (a < b) return 1;", "if b as i32 > a as i32 { return 1; }"),
            ("while (n > 0) g(n);", "while n != 0 { g(n); }"),
            ("if (((struct s *)p)->x) return 1;", "if (*(p as *mut s)).x != 0 { return 1; }"),
        ] {
            passes(c, rust);
        }
    }

    #[test]
    fn swapped_branches_and_a_loop_left_by_break_pass() {
        passes("if (x) first(); else second();", "if x == 0 { second(); } else { first(); }");
        passes("if (x) { first(); second(); }", "if x == 0 { return; } first(); second();");
        passes("for (;;) { if (a != b) continue; if (!In(b)) continue; return n; }", "loop { if !(a != b) { if !(In(b) == 0) { return n; } } }");
        passes("if (!x) x = y->z;", "let w = if x != 0 { x } else { (*y).z };");
        passes("if(!(flags & 1)) name = NULL; g(name);", "let n = if (flags & 1) != 0 { name } else { core::ptr::null_mut() }; g(n);");
        passes("while (x) step();", "loop { if x == 0 { break; } step(); }");
        fires("while (x) step();", "while x == 0 { step(); }");
    }

    #[test]
    fn and_for_or_is_reported_whatever_the_branches() {
        fires("if (a && b) first(); else second();", "if a != 0 || b != 0 { second(); } else { first(); }");
    }

    #[test]
    fn what_cannot_be_paired_or_is_meant_passes() {
        // Another number of them: which belongs to which isn't told.
        passes("if (x) a(); if (!x) b();", "if x == 0 { a(); }");
        // In another order.
        passes("if (x) a(); if (!x) b();", "if x == 0 { b(); } if x != 0 { a(); }");
        // Nor does one that only stands elsewhere excuse two that are both wrong.
        assert_eq!(run("if (x) a(); y = x ? b : c;", "if x == 0 { a(); } y = if x == 0 { b } else { c };").len(), 2);
        passes("if (f == g) return 1;", "if f as usize == g as *const () as usize { return 1; }");
        passes("if (x) a();", "if x == 0 { a(); } // nolint: condition-sense-vs-c (the C is wrong)");
    }
}
