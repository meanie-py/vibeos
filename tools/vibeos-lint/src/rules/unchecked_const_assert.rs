//! A compile-time assertion that `cargo check` never evaluates.
//!
//! rustc evaluates an inline `const { assert!(..) }` block, and an associated
//! `const X: () = assert!(..)`, only when codegen needs the function that uses it. `cargo
//! check` does no codegen, so such a guard passes every check and fails at the cell link
//! (win32macros' format guard: qmgr.rs in batch 363, evr on arm64). Inside a generic fn that
//! nothing instantiates, not even `cargo build` evaluates it. A `const _: () = assert!(..);`
//! ITEM is evaluated by `check`, at module level or inside a fn body (where it still sees
//! the fn's local items). Measured on 1.92.0, 2026-12-13:
//!
//! | form                                              | check | build |
//! |---------------------------------------------------|-------|-------|
//! | `const { assert!(false) }` in a fn                | -     | fails |
//! | the same in a generic fn nobody instantiates      | -     | -     |
//! | `impl S { const OK: () = assert!(false); }`, used | -     | fails |
//! | `const _: () = assert!(false);`, anywhere         | fails | fails |
//!
//! Reported: inline const blocks holding `assert!`/`assert_eq!`/`assert_ne!`/`panic!`, and
//! unit-typed associated consts that do. `--fix-const-assert` lifts a statement
//! `const { .. };` in place to `const _: () = ..;` when it names no generic parameter of an
//! enclosing fn or impl, no `Self` and no macro variable. One that does is inherently
//! post-monomorphisation (atl_rust's `class_info_ptr::<C>`): assert each concrete type
//! beside its definition instead (that guard missed CWndClassInfo's ANSI/UNICODE drift).
use crate::twins::{blank_rust, match_brace};
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct UncheckedConstAssert;
impl Rule for UncheckedConstAssert {
    fn name(&self) -> &'static str {
        "scan_unchecked_const_assert"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            let p = file.path.display().to_string();
            if SKIP.is_match(&p) || !file.text.contains("const") {
                continue;
            }
            for site in sites(&file.text) {
                out.push(format!("{p}:{}: {}", site.line, site.message()));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

/// Test and fuzz crates are built, not only checked, and our own tools' target trees.
static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(-difftest|-test|-tests|-harness|-fuzz)/|/tests/|/target/").unwrap()
});
static GUARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:assert|assert_eq|assert_ne|panic)\s*!").unwrap());
static ASSOC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bconst\s+([A-Za-z_]\w*)\s*:\s*\(\s*\)\s*=").unwrap());
static IDENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_]\w*").unwrap());
/// One guard macro call and nothing else: it can stand as the item's initialiser itself.
static ONE_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:::)?(?:core::|std::)?(?:assert|assert_eq|assert_ne|panic)\s*!\s*\(").unwrap()
});

#[derive(Clone, Debug, PartialEq)]
enum Block {
    Fn(Vec<String>),
    Impl(Vec<String>),
    Trait,
    Macro,
    Other,
}

#[derive(Debug, PartialEq)]
pub enum Why {
    /// Liftable in place: `const _: () = ..;`.
    Lift,
    /// Names a generic parameter (or `Self`) of an enclosing fn or impl.
    Generic(String),
    /// Inside `macro_rules!`: the expansion should emit the item form.
    Macro,
    /// Not a statement (`let x = const { .. }`, a tail expression).
    NotStatement,
    /// An associated `const NAME: () = ..` guard.
    Assoc(String),
}

#[derive(Debug)]
pub struct Site {
    pub line: usize,
    pub why: Why,
    /// For `Lift`: the byte range to replace (`const { .. };`) and its replacement.
    pub fix: Option<(usize, usize, String)>,
}
impl Site {
    fn message(&self) -> String {
        const WHY: &str = "`cargo check` never evaluates it (codegen only; never, in a generic \
                           fn nobody instantiates)";
        match &self.why {
            Why::Lift => format!(
                "inline `const {{ assert }}`: {WHY}. Fix: `const _: () = ..;` in place \
                 (vibeos-lint --root . --fix-const-assert <file>)"
            ),
            Why::Generic(name) => format!(
                "inline `const {{ assert }}` naming generic `{name}`: {WHY}, and no item can \
                 name it. Assert each concrete type with `const _: () = assert!(..);` beside \
                 its definition"
            ),
            Why::Macro => format!(
                "inline `const {{ assert }}` in a macro_rules! expansion: {WHY}. Emit a \
                 `const _: () = ..;` item instead (win32macros' __wine_dprintf does)"
            ),
            Why::NotStatement => format!(
                "inline `const {{ assert }}` used as a value: {WHY}. Put the guard in a \
                 `const _: () = ..;` item"
            ),
            Why::Assoc(name) => format!(
                "associated guard `const {name}: () = assert`: {WHY}. Make it a \
                 `const _: () = ..;` item (module level or in a fn body)"
            ),
        }
    }
}

/// The names declared in the first `<..>` of `header` after `after` (a generic list).
fn generics(header: &str, after: &Regex) -> Vec<String> {
    let Some(m) = after.find(header) else {
        return vec![];
    };
    let rest = &header[m.end()..];
    let Some(open) = rest.find('<').filter(|&at| rest[..at].trim().is_empty()) else {
        return vec![];
    };
    let (mut depth, mut cur, mut params) = (0i32, String::new(), Vec::new());
    for c in rest[open..].chars() {
        match c {
            '<' => {
                depth += 1;
                if depth == 1 {
                    continue;
                }
            }
            '>' => {
                depth -= 1;
                if depth == 0 {
                    params.push(std::mem::take(&mut cur));
                    break;
                }
            }
            ',' if depth == 1 => {
                params.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    params
        .iter()
        .map(|p| p.trim().trim_start_matches("const ").trim_start())
        .filter(|p| !p.starts_with('\''))
        .filter_map(|p| IDENT.find(p).map(|m| m.as_str().to_string()))
        .collect()
}

static FN_KW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bfn\s+[A-Za-z_]\w*").unwrap());
static IMPL_KW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bimpl\b").unwrap());
static TRAIT_KW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\btrait\b").unwrap());
static MACRO_KW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bmacro_rules\s*!").unwrap());

fn classify(header: &str) -> Block {
    if MACRO_KW.is_match(header) {
        Block::Macro
    } else if FN_KW.is_match(header) {
        let mut g = generics(header, &FN_KW);
        if IMPL_KW.is_match(header) {
            g.extend(generics(header, &IMPL_KW));
        }
        Block::Fn(g)
    } else if IMPL_KW.is_match(header) {
        Block::Impl(generics(header, &IMPL_KW))
    } else if TRAIT_KW.is_match(header) {
        Block::Trait
    } else {
        Block::Other
    }
}

/// Every unchecked guard in `text`, with its fix where the lift is mechanical.
pub fn sites(text: &str) -> Vec<Site> {
    let blank = blank_rust(text);
    let b = blank.as_bytes();
    let line_of = |at: usize| text[..at].bytes().filter(|&c| c == b'\n').count() + 1;
    let assoc: Vec<(usize, String)> = ASSOC
        .captures_iter(&blank)
        .filter(|c| &c[1] != "_")
        .map(|c| (c.get(0).unwrap().start(), c[1].to_string()))
        .collect();
    let mut next_assoc = assoc.iter().peekable();
    let mut stack: Vec<Block> = Vec::new();
    let mut boundary = 0usize;
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        while let Some((at, name)) = next_assoc.peek() {
            if *at > i {
                break;
            }
            // Inside an impl or trait block: an associated const. A module-level or in-fn
            // named `const X: () = assert!` IS an item and is checked.
            if matches!(stack.last(), Some(Block::Impl(_) | Block::Trait)) {
                let end = blank[*at..].find(';').map_or(b.len(), |e| at + e);
                if GUARD.is_match(&blank[*at..end]) {
                    out.push(Site {
                        line: line_of(*at),
                        why: Why::Assoc(name.clone()),
                        fix: None,
                    });
                }
            }
            next_assoc.next();
        }
        match b[i] {
            b'{' => {
                let header = &blank[boundary..i];
                let trimmed = header.trim_end();
                if trimmed.ends_with("const")
                    && trimmed[..trimmed.len() - 5]
                        .chars()
                        .last()
                        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
                {
                    let const_at = boundary + trimmed.len() - 5;
                    if let Some(close) = match_brace(&blank, i) {
                        let body = &blank[i + 1..close - 1];
                        if GUARD.is_match(body) {
                            out.push(site(
                                text,
                                &blank,
                                &stack,
                                const_at,
                                i,
                                close,
                                line_of(const_at),
                            ));
                        }
                    }
                }
                stack.push(classify(header));
                boundary = i + 1;
            }
            b'}' => {
                stack.pop();
                boundary = i + 1;
            }
            b';' => boundary = i + 1,
            _ => {}
        }
        i += 1;
    }
    out
}

fn site(
    text: &str,
    blank: &str,
    stack: &[Block],
    const_at: usize,
    open: usize,
    close: usize,
    line: usize,
) -> Site {
    let found = |why| Site {
        line,
        why,
        fix: None,
    };
    if stack.iter().any(|s| *s == Block::Macro) {
        return found(Why::Macro);
    }
    let body = &text[open + 1..close - 1];
    let names: Vec<&String> = stack
        .iter()
        .flat_map(|s| match s {
            Block::Fn(g) | Block::Impl(g) => g.iter().collect::<Vec<_>>(),
            _ => vec![],
        })
        .collect();
    let blank_body = &blank[open + 1..close - 1];
    for word in IDENT.find_iter(blank_body) {
        let w = word.as_str();
        if w == "Self" || names.iter().any(|n| n.as_str() == w) {
            return found(Why::Generic(w.to_string()));
        }
    }
    if blank_body.contains('$') {
        return found(Why::Macro);
    }
    // A statement: nothing but whitespace since the last `;`/`{`/`}`, and `;` right after.
    let before = blank[..const_at].trim_end();
    let statement_start = before.ends_with([';', '{', '}']) || before.is_empty();
    let after = blank[close..].trim_start();
    // Any block inside a fn takes an item; an impl or trait body directly does not.
    let in_fn = stack.iter().rposition(|s| matches!(s, Block::Fn(_)))
        > stack
            .iter()
            .rposition(|s| matches!(s, Block::Impl(_) | Block::Trait));
    if !statement_start || !after.starts_with(';') || !in_fn {
        return found(Why::NotStatement);
    }
    let semi = close + (blank[close..].len() - after.len());
    let inner = body.trim().trim_end_matches(';').trim_end();
    // One guard call (no `;` between its parens and the end): it is the initialiser.
    let one = ONE_CALL.is_match(inner)
        && inner.ends_with(')')
        && match_paren(inner) == Some(inner.len() - 1);
    let replacement = if one {
        format!("const _: () = {inner};")
    } else {
        format!("const _: () = {{ {} }};", body.trim())
    };
    Site {
        line,
        why: Why::Lift,
        fix: Some((const_at, semi + 1, replacement)),
    }
}

/// The index of the `)` closing the first `(` in `s`.
fn match_paren(s: &str) -> Option<usize> {
    let open = s.find('(')?;
    let mut depth = 0i32;
    for (at, c) in s[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + at);
                }
            }
            _ => {}
        }
    }
    None
}

/// `text` with every liftable site rewritten, or None when there is none.
pub fn fix_text(text: &str) -> Option<String> {
    let mut fixes: Vec<(usize, usize, String)> =
        sites(text).into_iter().filter_map(|s| s.fix).collect();
    if fixes.is_empty() {
        return None;
    }
    fixes.sort_by_key(|f| std::cmp::Reverse(f.0));
    let mut out = text.to_string();
    for (lo, hi, new) in fixes {
        out.replace_range(lo..hi, &new);
    }
    Some(out)
}

/// `--fix-const-assert [FILE]...`: the named files, or every tracked .rs under sdk/lib/rust.
pub fn fix_files(
    root: &std::path::Path,
    files: &[std::path::PathBuf],
) -> Result<(Vec<String>, usize), String> {
    let files: Vec<std::path::PathBuf> = if files.is_empty() {
        let out = std::process::Command::new("git")
            .args(["ls-files", "-z", "--", "sdk/lib/rust/*.rs"])
            .current_dir(root)
            .output()
            .map_err(|e| format!("git ls-files: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git ls-files: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        out.stdout
            .split(|&b| b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| root.join(String::from_utf8_lossy(p).as_ref()))
            .filter(|p| !SKIP.is_match(&p.display().to_string()))
            .collect()
    } else {
        files
            .iter()
            .map(|f| {
                if f.is_absolute() {
                    f.clone()
                } else {
                    root.join(f)
                }
            })
            .collect()
    };
    let (mut fixed, mut left) = (Vec::new(), 0);
    for path in files {
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if let Some(new) = fix_text(&text) {
            std::fs::write(&path, &new).map_err(|e| format!("{}: {e}", path.display()))?;
            fixed.push(format!("fixed {}", path.display()));
        }
        left += sites(&fix_text(&text).unwrap_or(text)).len();
    }
    Ok((fixed, left))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whys(text: &str) -> Vec<Why> {
        sites(text).into_iter().map(|s| s.why).collect()
    }

    #[test]
    fn a_plain_guard_in_a_fn_lifts_to_an_item_in_place() {
        let text =
            "fn f(x: u8) {\n    const { assert!(size_of::<u16>() == 2, \"u16\") };\n    g(x);\n}\n";
        assert_eq!(whys(text), vec![Why::Lift]);
        assert_eq!(sites(text)[0].line, 2);
        assert_eq!(
            fix_text(text).unwrap(),
            "fn f(x: u8) {\n    const _: () = assert!(size_of::<u16>() == 2, \"u16\");\n    g(x);\n}\n"
        );
        // Several statements stay one block.
        let two = "fn f() { const { assert!(A); assert!(B); }; }";
        assert_eq!(
            fix_text(two).unwrap(),
            "fn f() { const _: () = { assert!(A); assert!(B); }; }"
        );
        // `::core::assert!` (preludes shadow a bare `assert!` with C's ASSERT) is one call.
        let core = "fn f() { const { ::core::assert!(A) }; }";
        assert_eq!(
            fix_text(core).unwrap(),
            "fn f() { const _: () = ::core::assert!(A); }"
        );
        // In a generic fn, a guard naming none of its parameters lifts too.
        let gen = "fn f<T: Copy, const N: usize>(t: T) { const { assert!(LIMIT > 4) }; }";
        assert_eq!(whys(gen), vec![Why::Lift]);
        // Nested in an `if` inside the fn: an item is fine there too.
        let nested = "fn f(x: u8) { if x > 0 { const { assert!(A) }; } }";
        assert_eq!(
            fix_text(nested).unwrap(),
            "fn f(x: u8) { if x > 0 { const _: () = assert!(A); } }"
        );
    }

    #[test]
    fn a_guard_naming_a_generic_or_self_is_reported_not_fixed() {
        // atl_rust's class_info_ptr: only codegen can see C.
        let atl = "pub fn class_info_ptr<C>(p: *mut C) -> *mut c_void {\n    \
                   const { assert!(core::mem::size_of::<C>() == core::mem::size_of::<CWndClassInfo>()) };\n    \
                   p as *mut c_void\n}\n";
        assert_eq!(whys(atl), vec![Why::Generic("C".into())]);
        assert_eq!(fix_text(atl), None);
        let n = "fn f<const N: usize>() { const { assert!(N > 1) }; }";
        assert_eq!(whys(n), vec![Why::Generic("N".into())]);
        let imp = "impl<T> W<T> { fn f(&self) { const { assert!(size_of::<T>() == 8) }; } }";
        assert_eq!(whys(imp), vec![Why::Generic("T".into())]);
        let me = "impl W { fn f(&self) { const { assert!(size_of::<Self>() == 8) }; } }";
        assert_eq!(whys(me), vec![Why::Generic("Self".into())]);
    }

    #[test]
    fn macros_values_and_associated_guards_are_reported() {
        let mac = "macro_rules! g { ($e:expr) => {{ const { assert!($e) }; }}; }";
        assert_eq!(whys(mac), vec![Why::Macro]);
        let value = "fn f() { let _x = const { assert!(A); 1 }; }";
        assert_eq!(whys(value), vec![Why::NotStatement]);
        let assoc = "struct S;\nimpl S {\n    const OK: () = assert!(size_of::<S>() == 0);\n    fn f() { let () = Self::OK; }\n}\n";
        assert_eq!(whys(assoc), vec![Why::Assoc("OK".into())]);
        assert_eq!(sites(assoc)[0].line, 3);
    }

    #[test]
    fn checked_forms_and_non_guards_are_not_reported() {
        for text in [
            // The item form, at module level and inside a fn.
            "const _: () = assert!(size_of::<u16>() == 2);",
            "fn f() { const _: () = assert!(A); }",
            // A named module-level unit const is an item too.
            "const CHECK: () = assert!(A);",
            // Array initialisers and atomics: inline consts with no guard.
            "static S: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];",
            // `const fn`, and the word in comments and strings.
            "const fn f() -> u8 { 1 }",
            "fn f() { /* const { assert!(A) } */ let s = \"const { assert!(A) }\"; }",
            // An associated const that is not a guard.
            "impl S { const N: usize = 4; const Z: () = (); }",
        ] {
            assert!(whys(text).is_empty(), "{text}: {:?}", whys(text));
        }
    }
}
