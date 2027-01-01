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
    let files: Vec<_> = c
        .rust_files()
        .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
        .collect();
    // Only a few files have such a `!` at all, and only the names they use need a type.
    let suspects: Vec<_> = files
        .par_iter()
        .filter(|f| !DECLARATIONS_ONLY.is_match(&f.path.to_string_lossy()) && f.text.contains('!'))
        .filter_map(|f| {
            let blank = twins::blank_rust(&f.text);
            let t = tokens(&blank, true);
            let mut names = HashSet::new();
            for (at, end) in candidates(&t) {
                names.extend(
                    t[at..end]
                        .iter()
                        .filter(|x| word(x.s))
                        .map(|x| x.s.to_owned()),
                );
            }
            // `let on = IsWindowEnabled(h);`: `on` is what the function returns.
            for i in 2..t.len() {
                if t[i].s == "="
                    && names.contains(t[i - 1].s)
                    && matches!(t[i - 2].s, "let" | "mut")
                {
                    names.extend(
                        t[i..]
                            .iter()
                            .take_while(|x| x.s != ";")
                            .filter(|x| word(x.s))
                            .map(|x| x.s.to_owned()),
                    );
                }
            }
            (!names.is_empty()).then_some((*f, blank, names))
        })
        .collect();
    let wanted: HashSet<&str> = suspects
        .iter()
        .flat_map(|s| s.2.iter().map(String::as_str))
        .collect();
    let texts: Vec<&str> = files.iter().map(|f| f.text.as_ref()).collect();
    let mut known = Known {
        aliases: aliases(&texts),
        ..Known::default()
    };
    let found: Vec<_> = files
        .par_iter()
        .map(|f| (f, declared(&f.text, &wanted, &known.aliases)))
        .collect();
    for (file, all) in found {
        let krate = crate_of(&file.path);
        let place = file.path.to_str().unwrap_or_default();
        for (name, class) in all.private {
            known
                .functions
                .entry((place, name))
                .or_default()
                .insert(class);
        }
        for (name, class) in all.fields {
            known.fields.entry((krate, name)).or_default().insert(class);
        }
        for (name, class) in all.functions {
            known
                .functions
                .entry((krate, name))
                .or_default()
                .insert(class);
            known.anywhere.entry(name).or_default().insert(class);
        }
        for (name, class) in all.methods {
            known.methods.entry(name).or_default().insert(class);
        }
    }
    suspects
        .par_iter()
        .flat_map_iter(|(f, blank, _)| {
            scan(
                blank,
                crate_of(&f.path),
                f.path.to_str().unwrap_or_default(),
                &known,
            )
            .into_iter()
            .map(move |line| (f.path.as_path(), line))
        })
        .collect()
}

static SKIP: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(/target/|/\.responses/)").unwrap());
static DECLARATIONS_ONLY: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
static FIELD: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\b([A-Za-z_]\w*)\s*:\s*((?:[*&]\s*(?:mut\b|const\b)?\s*)*)(?:(?:::)?\s*\w+\s*::\s*)*([A-Za-z_]\w*)").unwrap()
});
static ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\btype\s+(\w+)\s*=\s*(?:(?:(?:::)?\s*\w+\s*::\s*)*(\w+)\s*;)?")
        .unwrap()
});
static FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\b(?:(pub)\b[^\n;{}]*?\s)?fn\s+(\w+)\s*(?:<[^>(]*>)?\s*\((?:\s*(&?\s*(?:mut\s+)?self)\b)?[^;{}]*?\)\s*->\s*((?:[*&]\s*(?:mut\b|const\b)?\s*)*)(?:(?:::)?\s*\w+\s*::\s*)*([A-Za-z_]\w*)").unwrap()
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
        "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize"
        | "c_int" | "c_uint" | "c_long" | "c_ulong" | "c_uchar" | "c_ushort" | "c_short"
        | "BYTE" | "UCHAR" | "WORD" | "USHORT" | "SHORT" | "DWORD" | "ULONG" | "LONG" | "INT"
        | "UINT" | "UINT8" | "UINT16" | "UINT32" | "INT32" | "ULONG_PTR" | "DWORD_PTR"
        | "UINT_PTR" | "INT_PTR" | "LONG_PTR" | "SIZE_T" | "ULONGLONG" | "LONGLONG" | "ULONG64"
        | "UINT64" | "DWORD64" | "HRESULT" | "NTSTATUS" | "LRESULT" | "WPARAM" | "LPARAM"
        | "ACCESS_MASK" => Class::Integer,
        _ => Class::Other,
    };
    (class, pointers.matches(['*', '&']).count())
}

/// The names that `type X = c_int;` makes integers, wherever in the tree they are declared.
type Aliases<'a> = HashSet<&'a str>;
fn aliases<'a>(texts: &[&'a str]) -> Aliases<'a> {
    let found: Vec<(&str, bool)> = texts
        .par_iter()
        .flat_map_iter(|text| ALIAS.captures_iter(text))
        .map(|c| {
            (
                c.get(1).unwrap().as_str(),
                c.get(2)
                    .is_some_and(|ty| class_of("", ty.as_str()).0 == Class::Integer),
            )
        })
        .collect();
    let other: HashSet<&str> = found.iter().filter(|x| !x.1).map(|x| x.0).collect();
    found
        .into_iter()
        .filter(|x| x.1 && !other.contains(x.0))
        .map(|x| x.0)
        .collect()
}
fn class_in(aliases: &Aliases, pointers: &str, name: &str) -> Declared {
    let (class, depth) = class_of(pointers, name);
    (
        if class == Class::Other && aliases.contains(name) {
            Class::Integer
        } else {
            class
        },
        depth,
    )
}

#[derive(Default)]
struct Known<'a> {
    aliases: Aliases<'a>,
    fields: HashMap<(&'a str, &'a str), BTreeSet<Declared>>,
    functions: HashMap<(&'a str, &'a str), BTreeSet<Declared>>,
    anywhere: HashMap<&'a str, BTreeSet<Declared>>,
    /// Every method of that name in the tree: the type before the dot isn't known.
    methods: HashMap<&'a str, BTreeSet<Declared>>,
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
#[derive(Default)]
struct Declarations<'a> {
    fields: Vec<(&'a str, Declared)>,
    functions: Vec<(&'a str, Declared)>,
    /// Functions without `pub`: another file means another one by that name.
    private: Vec<(&'a str, Declared)>,
    methods: Vec<(&'a str, Declared)>,
}
fn declared<'a>(text: &'a str, wanted: &HashSet<&str>, aliases: &Aliases) -> Declarations<'a> {
    let mut out = Declarations::default();
    let entry = |name: Option<regex::Match<'a>>,
                 pointers: Option<regex::Match>,
                 ty: Option<regex::Match>| {
        let (name, ty) = (name?.as_str(), ty?.as_str());
        let declared = class_in(aliases, pointers?.as_str(), ty);
        // `flag: value` in a struct's value declares nothing.
        (wanted.contains(name) && (declared.0 != Class::Other || names_a_type(ty)))
            .then_some((name, declared))
    };
    for c in FIELD.captures_iter(text) {
        out.fields.extend(entry(c.get(1), c.get(2), c.get(3)));
    }
    for c in FUNCTION.captures_iter(text) {
        let list = match (c.get(3), c.get(1)) {
            (Some(_), _) => &mut out.methods,
            (None, Some(_)) => &mut out.functions,
            (None, None) => &mut out.private,
        };
        list.extend(entry(c.get(2), c.get(4), c.get(5)));
    }
    out
}
/// `bool`, `HWND` or `Rect`, not the value `count` or `TRUE`.
fn names_a_type(s: &str) -> bool {
    s == "bool"
        || s.starts_with(|c: char| c.is_ascii_uppercase())
            && !matches!(s, "TRUE" | "FALSE" | "NULL")
}
/// TRUE, PSH_NOAPPLYNOW.
fn constant(s: &str) -> bool {
    s.len() > 1
        && s.starts_with(|c: char| c.is_ascii_uppercase())
        && !s.contains(|c: char| c.is_ascii_lowercase())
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
    let mask = |s: &str| {
        matches!(
            s,
            "&" | "|" | "^" | "&=" | "|=" | "^=" | "+" | "-" | "*" | "/" | "<<" | ">>" | "~"
        )
    };
    loop {
        let before = from.checked_sub(1).map_or("", |i| t[i].s);
        let after = t.get(to).map_or("", |x| x.s);
        if mask(before) || mask(after) {
            return Use::Fine;
        }
        // `if !(a & b) != 0` too: the comparison takes the integer, not the `if`.
        if matches!(after, "==" | "!=") {
            let truth = t
                .get(to + 1)
                .is_some_and(|x| matches!(x.s, "0" | "TRUE" | "FALSE"));
            return if truth { Use::AsTruth } else { Use::Plain };
        }
        if matches!(before, "if" | "while" | "&&" | "||" | "!")
            || matches!(after, "&&" | "||" | ".")
        {
            return Use::Fine;
        }
        // Parentheses, not a call's.
        let callee = from.checked_sub(2).map_or("", |i| t[i].s);
        let grouping = !(word(callee)
            && !matches!(callee, "if" | "while" | "return" | "in" | "match" | "as")
            || matches!(callee, "!" | ")" | "]" | ">"));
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
            // `flags & (!(FLAG) as LPARAM)`
            let outer = from.checked_sub(2).map_or("", |i| t[i].s);
            if before == "("
                && t.get(i + 1).is_some_and(|x| x.s == ")")
                && (mask(outer) || t.get(i + 2).is_some_and(|x| mask(x.s)))
            {
                return Use::Fine;
            }
            let truth = t.get(i).is_some_and(|x| {
                matches!(
                    x.s,
                    "BOOL" | "BOOLEAN" | "WINBOOL" | "WPARAM" | "LPARAM" | "LRESULT"
                )
            });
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
        if t[i].s != "!"
            || i > 0
                && (word(t[i - 1].s)
                    && !matches!(
                        t[i - 1].s,
                        "return" | "in" | "if" | "while" | "else" | "match"
                    )
                    || t[i - 1].s == "#")
        {
            continue;
        }
        let Some(end) = operand(t, i + 1) else {
            continue;
        };
        // `!(0 as c_uint)` is the C's ~0.
        let named = (i + 1..end).any(|j| {
            let path = t.get(j + 1).is_some_and(|x| x.s == "::");
            word(t[j].s) && !path && t[j].s != "as" && class_of("", t[j].s).0 == Class::Other
        });
        if named && used(t, i, end) != Use::Fine {
            out.push((i + 1, end));
        }
    }
    out
}

struct Place<'a, 'b> {
    t: &'b [Tok<'a>],
    krate: &'b str,
    file: &'b str,
    known: &'b Known<'b>,
}
impl Place<'_, '_> {
    /// The class of the expression `from..to`. None: can't be told.
    fn class(&self, from: usize, to: usize) -> Option<Class> {
        let inner = unwrap(&self.t[from..to]);
        let shaved = (to - from - inner.len()) / 2;
        let (from, to) = (from + shaved, to - shaved);
        let t = &self.t[from..to];
        if !top(t, |s| {
            matches!(s, "||" | "&&" | "==" | "!=" | "<" | ">" | "<=" | ">=")
        })
        .is_empty()
        {
            return Some(Class::Other);
        }
        let binary: Vec<_> = top(t, |s| {
            matches!(s, "&" | "|" | "^" | "+" | "-" | "%" | "/" | "<<" | ">>")
        })
        .into_iter()
        .filter(|&i| i > 0)
        .collect();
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
            return Some(class_in(&self.known.aliases, "", ty).0).filter(|_| t[i + 1].s != "*");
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
            let open = (0..t.len())
                .rev()
                .find(|&i| t[i].s == "(" && close(t, i) == Some(t.len() - 1))?;
            let name = t.get(open.checked_sub(1)?)?.s;
            if !word(name) {
                return None;
            }
            if open >= 2 && t[open - 2].s == "." {
                return agreed(self.known.methods.get(name));
            }
            let functions = &self.known.functions;
            let own = functions
                .get(&(self.file, name))
                .or_else(|| functions.get(&(self.krate, name)));
            return agreed(own.or_else(|| self.known.anywhere.get(name)));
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
                let declared = class_in(&self.known.aliases, &pointers, t[j].s);
                if declared.0 != Class::Other
                    || names_a_type(t[j].s)
                    || matches!(t[i - 1].s, "let" | "mut")
                {
                    return Some(declared);
                }
            } else if matches!(t[i - 1].s, "let" | "mut")
                && t.get(i + 1).is_some_and(|x| x.s == "=")
            {
                let end = (i..at).find(|&j| t[j].s == ";")?;
                return self.class(i + 2, end).map(|c| (c, 0));
            } else if t[i - 1].s == "mut" && i > 1 && matches!(t[i - 2].s, "&" | "raw") {
                // `&raw mut x`: a use.
            } else if matches!(t[i - 1].s, "let" | "mut" | "for" | "|") {
                return None;
            }
        }
        None
    }
}

fn scan(blank: &str, krate: &str, file: &str, known: &Known) -> Vec<usize> {
    let t = tokens(blank, true);
    let place = Place {
        t: &t,
        krate,
        file,
        known,
    };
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
        pub struct S { pub refuse: BOOL, pub count: u16, pub ready: bool, pub list: *mut BOOL }\n\
        pub unsafe fn is_null(v: jsval_t) -> BOOL { 0 }\n\
        impl S { pub unsafe fn HasFlag(&mut self, f: u32) -> BOOLEAN { 0 } }\n";
    /// `is_null` is a function here, and not the pointers' method.
    fn run(rust: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new(
                    "sdk/lib/rust/x-rust/src/types_amd64.rs".into(),
                    TYPES.into(),
                ),
                SourceFile::new("sdk/lib/rust/x-rust/src/x.rs".into(), rust.into()),
            ],
        );
        super::super::bitwise_not_bool::BitwiseNotBool
            .run(&corpus)
            .unwrap()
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
        fires("fn f(s: S) { NT_ASSERT!(!(*s).HasFlag(1)); }");
        fires("fn f(x: u32) { if !(x & FLAG_A)\n    != 0 { } }");
        fires("type Options = ::core::ffi::c_int;\nfn f() { let opts: Options = 0; fill(&raw mut opts); g((!(opts & Options_Server)) as BOOL); }");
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
            "h((evmask as LPARAM) & (!(ENM_CHANGE) as LPARAM));",
            "if !(x & FLAG_A) & FLAG_B != 0 { }",
            "let x = !(0 as ::core::ffi::c_uint) as BOOL;",
            "let x = (!list.is_null()) as BOOL;",
            "let x = !0; let y = !flags; g(!flags as u32);",
            "if !ready && !(refuse != 0) { println!(\"!refuse\"); }",
            "let done = a == b; let x = (!done) as BOOL;",
            "let x = (!something_else()) as BOOL;",
            "let x = (refuse == 0) as BOOL; // !refuse",
            "let x = !refuse; // nolint: bitwise-not-bool (the C has ~ here)",
        ] {
            passes(&format!(
                "fn f(flags: DWORD, refuse: BOOL, ready: bool, a: u32, b: u32) {{ {body} }}"
            ));
        }
    }
    #[test]
    fn the_nearest_declaration_counts() {
        passes("fn f(x: BOOL) {}\nfn g(x: bool) { h((!x) as BOOL); }");
        fires("fn f(x: bool) {}\nfn g(x: BOOL) { h((!x) as BOOL); }");
        fires("fn g(x: *mut BOOL) { *x = !*x; }");
        passes("fn g(x: *mut bool) { *x = !*x; }");
        fires("fn g(h: HWND) { let on = IsWindowEnabled(h); show(!on); }");
    }
}
