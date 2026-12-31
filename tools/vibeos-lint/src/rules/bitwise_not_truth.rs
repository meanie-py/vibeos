//! The part of [`super::bitwise_not_bool`] that goes by types: `(!flag) as BOOL` for the C's `!flag`.
//!
//! In C that is 1 or 0. In Rust it turns every bit around, so it is 0 only for -1, and "not x" is
//! true whatever x is. Ten places in seven modules shipped that way: every new MIDI stream reset
//! the port, a combo box's arrow was always drawn as disabled (2026-12-31).
//!
//! Reported is a `!` on an operand known to be an integer, if its result
//!
//! * is cast to BOOL, BOOLEAN, WPARAM, LPARAM or LRESULT, or compared with 0, TRUE or FALSE; or
//! * is used in any other way but as a mask, if the operand is declared BOOL or BOOLEAN.
//!
//! No types from the compiler: an operand's type is what the nearest declaration above it says, a
//! field's what all its declarations in the crate agree on, a call's what the function returns.
//! What can't be told that way passes.
use super::condition_sense_vs_c::{close, number, tokens, top, unwrap, word, Tok};
use crate::{twins, Corpus};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

/// Every place: its file and line.
pub(super) fn places(c: &Corpus) -> Vec<(&Path, usize)> {
    let files: Vec<_> = c.rust_files().filter(|f| !SKIP.is_match(&f.path.to_string_lossy())).collect();
    // Only a few files have such a `!` at all, and only the names they use need a type.
    let suspects: Vec<_> = files
        .par_iter()
        .filter(|f| !DECLARATIONS_ONLY.is_match(&f.path.to_string_lossy()) && f.text.contains('!'))
        .filter_map(|f| {
            let blank = twins::blank_rust(&f.text);
            let t = tokens(&blank, true);
            let mut names = HashSet::new();
            for (at, end) in candidates(&t) {
                names.extend(t[at..end].iter().filter(|x| word(x.s)).map(|x| x.s.to_owned()));
            }
            (!names.is_empty()).then_some((*f, blank, names))
        })
        .collect();
    let wanted: HashSet<&str> = suspects.iter().flat_map(|s| s.2.iter().map(String::as_str)).collect();
    let mut known = Known::default();
    let found: Vec<_> = files.par_iter().map(|f| (crate_of(&f.path), declared(&f.text, &wanted))).collect();
    for (krate, (fields, functions)) in found {
        for (name, class) in fields {
            known.fields.entry((krate, name)).or_default().insert(class);
        }
        for (name, class) in functions {
            known.functions.entry((krate, name)).or_default().insert(class);
            known.anywhere.entry(name).or_default().insert(class);
        }
    }
    suspects
        .par_iter()
        .flat_map_iter(|(f, blank, _)| {
            scan(blank, crate_of(&f.path), &known).into_iter().map(move |line| (f.path.as_path(), line))
        })
        .collect()
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached(r"(/target/|/\.responses/)").unwrap());
static DECLARATIONS_ONLY: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap());
static FIELD: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\b([A-Za-z_]\w*)\s*:\s*((?:[*&]\s*(?:mut\b|const\b)?\s*)*)(?:(?:::)?\s*\w+\s*::\s*)*([A-Za-z_]\w*)").unwrap()
});
static FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\bfn\s+(\w+)\s*(?:<[^>(]*>)?\s*\([^;{}]*?\)\s*->\s*((?:[*&]\s*(?:mut\b|const\b)?\s*)*)(?:(?:::)?\s*\w+\s*::\s*)*([A-Za-z_]\w*)").unwrap()
});

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
enum Class {
    /// BOOL, BOOLEAN: an integer that is nothing but a truth value.
    Truth,
    Integer,
    Other,
}
/// The type's class and how many `*` lead to it.
type Declared = (Class, usize);
fn class_of(pointers: &str, name: &str) -> Declared {
    let class = match name {
        "BOOL" | "BOOLEAN" | "WINBOOL" => Class::Truth,
        "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize" | "c_int" | "c_uint" | "c_long"
        | "c_ulong" | "c_uchar" | "c_ushort" | "c_short" | "BYTE" | "UCHAR" | "WORD" | "USHORT" | "SHORT" | "DWORD"
        | "ULONG" | "LONG" | "INT" | "UINT" | "UINT8" | "UINT16" | "UINT32" | "INT32" | "ULONG_PTR" | "DWORD_PTR"
        | "UINT_PTR" | "INT_PTR" | "LONG_PTR" | "SIZE_T" | "ULONGLONG" | "LONGLONG" | "ULONG64" | "UINT64" | "DWORD64"
        | "HRESULT" | "NTSTATUS" | "LRESULT" | "WPARAM" | "LPARAM" | "ACCESS_MASK" => Class::Integer,
        _ => Class::Other,
    };
    (class, pointers.matches(['*', '&']).count())
}

#[derive(Default)]
struct Known<'a> {
    fields: HashMap<(&'a str, &'a str), BTreeSet<Declared>>,
    functions: HashMap<(&'a str, &'a str), BTreeSet<Declared>>,
    anywhere: HashMap<&'a str, BTreeSet<Declared>>,
}
fn agreed(all: Option<&BTreeSet<Declared>>) -> Option<Declared> {
    let all = all?;
    let first = *all.first()?;
    // BOOL in one place and i32 in another: an integer.
    let level = all.iter().all(|d| d.1 == first.1 && d.0 != Class::Other);
    level.then(|| *all.last().unwrap())
}

fn crate_of(path: &Path) -> &str {
    let path = path.to_str().unwrap_or_default();
    path.split_once("/src/").map_or(path, |x| x.0)
}
type Pairs<'a> = Vec<(&'a str, Declared)>;
fn declared<'a>(text: &'a str, wanted: &HashSet<&str>) -> (Pairs<'a>, Pairs<'a>) {
    let read = |re: &Regex| {
        re.captures_iter(text)
            .filter_map(|c| {
                let name = c.get(1)?.as_str();
                wanted.contains(name).then_some((name, c.get(2)?.as_str(), c.get(3)?.as_str()))
            })
            .map(|(name, pointers, ty)| (name, ty, class_of(pointers, ty)))
            // `flag: value` in a struct's value declares nothing.
            .filter(|(_, ty, d)| d.0 != Class::Other || names_a_type(ty))
            .map(|(name, _, d)| (name, d))
            .collect()
    };
    (read(&FIELD), read(&FUNCTION))
}
/// `bool`, `HWND` or `Rect`, not the value `count` or `TRUE`.
fn names_a_type(s: &str) -> bool {
    s == "bool" || s.starts_with(|c: char| c.is_ascii_uppercase()) && !matches!(s, "TRUE" | "FALSE" | "NULL")
}
/// TRUE, PSH_NOAPPLYNOW.
fn constant(s: &str) -> bool {
    s.len() > 1 && s.starts_with(|c: char| c.is_ascii_uppercase()) && !s.contains(|c: char| c.is_ascii_lowercase())
}

/// The end of the operand that starts at `i`: `*p`, `(..)`, `name`, `name!(..)`, then any number of
/// calls, indices and fields.
fn operand(t: &[Tok], mut i: usize) -> Option<usize> {
    while matches!(t.get(i)?.s, "*" | "&" | "!" | "-" | "mut") {
        i += 1;
    }
    if t[i].s == "(" {
        i = close(t, i)? + 1;
    } else if word(t[i].s) {
        i += 1;
        while t.get(i).is_some_and(|x| x.s == "::") && t.get(i + 1).is_some_and(|x| word(x.s)) {
            i += 2;
        }
        if t.get(i).is_some_and(|x| x.s == "!") && t.get(i + 1).is_some_and(|x| x.s == "(") {
            i += 1;
        }
    } else {
        return None;
    }
    while let Some(x) = t.get(i) {
        match x.s {
            "(" | "[" => i = close(t, i)? + 1,
            "." if t.get(i + 1).is_some_and(|x| word(x.s) || number(x.s)) => i += 2,
            _ => break,
        }
    }
    Some(i)
}
#[derive(PartialEq, Debug)]
enum Use {
    /// The compiler takes only a bool here, or it is a mask.
    Fine,
    /// Cast to a truth value or compared with one.
    AsTruth,
    /// Stored, passed on, returned.
    Plain,
}
/// What becomes of `!..`, whose tokens are `from..to`.
fn used(t: &[Tok], mut from: usize, mut to: usize) -> Use {
    let mask = |s: &str| matches!(s, "&" | "|" | "^" | "&=" | "|=" | "^=" | "+" | "-" | "*" | "/" | "<<" | ">>" | "~");
    loop {
        let before = from.checked_sub(1).map_or("", |i| t[i].s);
        let after = t.get(to).map_or("", |x| x.s);
        if mask(before) || mask(after) || matches!(before, "if" | "while" | "&&" | "||" | "!") || matches!(after, "&&" | "||" | ".") {
            return Use::Fine;
        }
        // Parentheses, not a call's.
        let callee = from.checked_sub(2).map_or("", |i| t[i].s);
        let grouping = !(word(callee) && !matches!(callee, "if" | "while" | "return" | "in" | "match" | "as") || matches!(callee, "!" | ")" | "]" | ">"));
        if before == "(" && after == ")" && grouping {
            (from, to) = (from - 1, to + 1);
            continue;
        }
        if after == "as" {
            let mut i = to + 1;
            while t.get(i + 1).is_some_and(|x| x.s == "::") {
                i += 2;
            }
            if t.get(i + 1).is_some_and(|x| mask(x.s)) {
                return Use::Fine;
            }
            let truth = t.get(i).is_some_and(|x| matches!(x.s, "BOOL" | "BOOLEAN" | "WINBOOL" | "WPARAM" | "LPARAM" | "LRESULT"));
            return if truth { Use::AsTruth } else { Use::Plain };
        }
        if matches!(after, "==" | "!=") {
            let truth = t.get(to + 1).is_some_and(|x| matches!(x.s, "0" | "TRUE" | "FALSE"));
            return if truth { Use::AsTruth } else { Use::Plain };
        }
        return Use::Plain;
    }
}
/// The operands (`from..to`, behind the `!`) that aren't fine whatever their type.
fn candidates(t: &[Tok]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for i in 0..t.len() {
        // `name!` is a macro, `!0` and `#![..]` are no question.
        if t[i].s != "!" || i > 0 && (word(t[i - 1].s) && !matches!(t[i - 1].s, "return" | "in" | "else" | "match") || t[i - 1].s == "#") {
            continue;
        }
        let Some(end) = operand(t, i + 1) else { continue };
        if used(t, i, end) != Use::Fine {
            out.push((i + 1, end));
        }
    }
    out
}

struct Place<'a, 'b> {
    t: &'b [Tok<'a>],
    krate: &'b str,
    known: &'b Known<'b>,
}
impl Place<'_, '_> {
    /// The class of the expression `from..to`. None: can't be told.
    fn class(&self, from: usize, to: usize) -> Option<Class> {
        let inner = unwrap(&self.t[from..to]);
        let shaved = (to - from - inner.len()) / 2;
        let (from, to) = (from + shaved, to - shaved);
        let t = &self.t[from..to];
        if !top(t, |s| matches!(s, "||" | "&&" | "==" | "!=" | "<" | ">" | "<=" | ">=")).is_empty() {
            return Some(Class::Other);
        }
        let binary: Vec<_> = top(t, |s| matches!(s, "&" | "|" | "^" | "+" | "-" | "%" | "/" | "<<" | ">>")).into_iter().filter(|&i| i > 0).collect();
        if !binary.is_empty() {
            let mut start = 0;
            let mut found = None;
            for end in binary.into_iter().chain([t.len()]) {
                match self.class(from + start, from + end) {
                    Some(Class::Other) => return Some(Class::Other),
                    Some(_) => found = Some(Class::Integer),
                    None => {}
                }
                start = end + 1;
            }
            return found;
        }
        if let Some(&i) = top(t, |s| s == "as").last() {
            let ty = t[i + 1..].iter().rev().find(|x| word(x.s))?.s;
            return Some(class_of("", ty).0).filter(|_| t[i + 1].s != "*");
        }
        match t {
            [] => None,
            [x] if number(x.s) || constant(x.s) => Some(Class::Integer),
            [x, ..] if x.s == "!" => self.class(from + 1, to),
            [x] if matches!(x.s, "true" | "false") => Some(Class::Other),
            [x, ..] if x.s == "{" => None,
            _ => {
                let stars = t.iter().take_while(|x| x.s == "*").count();
                let (class, depth) = self.place(from + stars, to)?;
                (depth == stars).then_some(class)
            }
        }
    }
    fn place(&self, from: usize, to: usize) -> Option<Declared> {
        let t = &self.t[from..to];
        let last = t.last()?;
        if last.s == ")" {
            let open = (0..t.len()).rev().find(|&i| t[i].s == "(" && close(t, i) == Some(t.len() - 1))?;
            let name = t.get(open.checked_sub(1)?)?.s;
            if !word(name) {
                return None;
            }
            let here = self.known.functions.get(&(self.krate, name));
            // A method's name says little about another crate's function.
            let method = open >= 2 && t[open - 2].s == ".";
            return agreed(here.or_else(|| self.known.anywhere.get(name).filter(|_| !method)));
        }
        if !word(last.s) {
            return None;
        }
        if t.len() == 1 {
            return self.nearest(from, last.s);
        }
        match t[t.len() - 2].s {
            "." => agreed(self.known.fields.get(&(self.krate, last.s))),
            "::" if constant(last.s) => Some((Class::Integer, 0)),
            _ => None,
        }
    }
    /// What the nearest declaration above says of the variable.
    fn nearest(&self, at: usize, name: &str) -> Option<Declared> {
        let t = self.t;
        for i in (1..at).rev().filter(|&i| t[i].s == name) {
            if t.get(i + 1).is_some_and(|x| x.s == ":") && t[i - 1].s != "." {
                let mut j = i + 2;
                let mut pointers = String::new();
                while matches!(t.get(j)?.s, "*" | "&" | "mut" | "const" | "::") {
                    pointers.push_str(if matches!(t[j].s, "*" | "&") { "*" } else { "" });
                    j += 1;
                }
                while t.get(j + 1)?.s == "::" {
                    j += 2;
                }
                let declared = class_of(&pointers, t[j].s);
                if declared.0 != Class::Other || names_a_type(t[j].s) || matches!(t[i - 1].s, "let" | "mut") {
                    return Some(declared);
                }
            } else if matches!(t[i - 1].s, "let" | "mut") && t.get(i + 1).is_some_and(|x| x.s == "=") {
                let end = (i..at).find(|&j| t[j].s == ";")?;
                return self.class(i + 2, end).map(|c| (c, 0));
            } else if matches!(t[i - 1].s, "let" | "mut" | "for" | "|") {
                return None;
            }
        }
        None
    }
}

fn scan(blank: &str, krate: &str, known: &Known) -> Vec<usize> {
    let t = tokens(blank, true);
    let place = Place { t: &t, krate, known };
    let mut out = Vec::new();
    for (from, to) in candidates(&t) {
        let bad = match place.class(from, to) {
            Some(Class::Truth) => true,
            Some(Class::Integer) => used(&t, from - 1, to) == Use::AsTruth,
            _ => false,
        };
        if bad {
            out.push(blank[..t[from].at].matches('\n').count() + 1);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rule, SourceFile};
    use std::path::PathBuf;

    const TYPES: &str = "pub type BOOL = i32;\nextern \"system\" {\n    pub fn IsWindowEnabled(hWnd: HWND) -> BOOL;\n}\n\
        pub struct S { pub refuse: BOOL, pub count: u16, pub ready: bool, pub list: *mut BOOL }\n";
    fn run(rust: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new("sdk/lib/rust/x-rust/src/types_amd64.rs".into(), TYPES.into()),
                SourceFile::new("sdk/lib/rust/x-rust/src/x.rs".into(), rust.into()),
            ],
        );
        super::super::bitwise_not_bool::BitwiseNotBool.run(&corpus).unwrap()
    }
    fn fires(rust: &str) {
        assert_eq!(run(rust).len(), 1, "{rust}: {:?}", run(rust));
    }
    fn passes(rust: &str) {
        assert_eq!(run(rust), Vec::<String>::new(), "{rust}");
    }

    #[test]
    fn what_shipped_is_reported() {
        for body in [
            "let apply = !(flags & PSH_NOAPPLYNOW) as BOOL;",
            "if (((!(*this_).count)) != 0) { reset(); }",
            "if !((a & CFE_AUTOCOLOR) & (b & CFE_AUTOCOLOR)) != 0 { x(); }",
            "f(node, (!refuse) as BOOL, 0);",
            "f((!(*prov).refuse) as crate::types::BOOL);",
            "return (!(num & num.wrapping_sub(1))) as BOOL;",
            "let mut eligible: u8 = 0; eligible = !critical;",
            "state((!SETTING_CONFIRM) as WPARAM);",
        ] {
            fires(&format!("fn f(flags: DWORD, refuse: BOOL, critical: BOOLEAN, num: UINT, a: u32, b: u32) {{ {body} }}"));
        }
        fires("macro_rules! CB_DISABLED {\n    ($lphc:expr $(,)?) => {\n        (!IsWindowEnabled((*$lphc).self_))\n    };\n}\n");
    }
    #[test]
    fn a_bool_a_mask_and_an_unknown_type_pass() {
        for body in [
            "let x = (!p.is_null()) as BOOL;",
            "let x = (!(a == b)) as BOOL;",
            "let x = (!ready) as BOOL;",
            "let x = (!s.ready) as BOOL;",
            "let x = flags & !FLAG; flags &= !(FLAG as DWORD); let y = !FLAG & flags;",
            "if (flags & !FLAG) != 0 { x(); }",
            "let x = !0; let y = !flags; g(!flags as u32);",
            "if !ready && !(refuse != 0) { println!(\"!refuse\"); }",
            "let done = a == b; let x = (!done) as BOOL;",
            "let x = (!something_else()) as BOOL;",
            "let x = (refuse == 0) as BOOL; // !refuse",
            "let x = !refuse; // nolint: bitwise-not-bool (the C has ~ here)",
        ] {
            passes(&format!("fn f(flags: DWORD, refuse: BOOL, ready: bool, a: u32, b: u32) {{ {body} }}"));
        }
    }
    #[test]
    fn the_nearest_declaration_counts() {
        passes("fn f(x: BOOL) {}\nfn g(x: bool) { h((!x) as BOOL); }");
        fires("fn f(x: bool) {}\nfn g(x: BOOL) { h((!x) as BOOL); }");
        fires("fn g(x: *mut BOOL) { *x = !*x; }");
        passes("fn g(x: *mut bool) { *x = !*x; }");
        fires("fn g() { let on = IsWindowEnabled(h); show(!on); }");
    }
}
