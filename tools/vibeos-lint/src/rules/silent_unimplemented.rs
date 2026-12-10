//! `UNIMPLEMENTED` translated to silence or to a panic.
//!
//! reactos/debug.h under DBG=1 (this tree) makes `UNIMPLEMENTED` a DbgPrint
//! (`WARNING:  %s at %s:%d is UNIMPLEMENTED!`) that falls through; wine/debug.h makes it a
//! FIXME. Two translations of it are wrong:
//!
//! - **A `macro_rules! UNIMPLEMENTED` (or `_ONCE`) whose every arm expands to nothing.** 308
//!   crates carried one until 2026-12-09 (the `rustconv port` prelude template), so every
//!   unimplemented path in them went quiet. Forward to `win32macros_rust::UNIMPLEMENTED!` /
//!   `WINE_UNIMPLEMENTED!`, or to the module's own C definition (serialui's is a `return`).
//! - **Rust's `unimplemented!()`**, which PANICS where the C printed and returned: a kernel
//!   crash on usbaudio's unknown-descriptor path and in three Cc entry points. Where the C
//!   really asserts (freeldr's ntoskrnl.c: `#define UNIMPLEMENTED ASSERT(FALSE)`), say so with
//!   `nolint: silent-unimplemented` on the line.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct SilentUnimplemented;
impl Rule for SilentUnimplemented {
    fn name(&self) -> &'static str {
        "scan_silent_unimplemented"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            let p = file.path.display().to_string();
            if HARNESS.is_match(&p) {
                continue;
            }
            for (line, what) in scan_text(&file.text) {
                out.push(format!("{p}:{line}: {what}"));
            }
        }
        Ok(out)
    }
}

static HARNESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(-difftest|-test|-tests|-harness|-fuzz)/|/tests/|/target/").unwrap()
});
static DEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"macro_rules!\s*(UNIMPLEMENTED(?:_ONCE)?)\s*\{").unwrap());
/// The whole definition body, whitespace removed: one or more arms, each expanding to an empty
/// block, unit, or nothing.
static EMPTY_ARMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\((?:\$\(\$\w+:tt\)\*)?\)=>(?:\{\{\}\}|\{\}|\{\(\)\}|\(\(\)\));?)+$").unwrap()
});
static PANIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[^/\n]*?\b(?:(?:::)?(?:core|std)::)?unimplemented!\s*\(").unwrap()
});

fn line_of(text: &str, at: usize) -> usize {
    text[..at].bytes().filter(|&b| b == b'\n').count() + 1
}

/// `nolint: silent-unimplemented` on the line itself or on the line above it (the line above
/// keeps the flagged line byte-identical for rules that key on its text).
fn suppressed(text: &str, line: usize) -> bool {
    let tag = |n: usize| {
        n >= 1 && text.lines().nth(n - 1).is_some_and(|l| l.contains("nolint: silent-unimplemented"))
    };
    tag(line) || tag(line - 1)
}

/// The text between the `{` that ends at `open` and its matching `}`.
fn braced(text: &str, open: usize) -> Option<&str> {
    let mut depth = 0usize;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[open + 1..open + i]);
                }
            }
            _ => {}
        }
    }
    None
}

fn scan_text(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for m in DEF.captures_iter(text) {
        let whole = m.get(0).unwrap();
        let Some(body) = braced(text, whole.end() - 1) else { continue };
        let squeezed: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        let line = line_of(text, whole.start());
        if EMPTY_ARMS.is_match(&squeezed) && !suppressed(text, line) {
            out.push((
                line,
                format!(
                    "`{}!` expands to nothing, but debug.h's prints under DBG=1; forward to \
                     `win32macros_rust::UNIMPLEMENTED!` (or WINE_UNIMPLEMENTED!, or the module's own form)",
                    &m[1]
                ),
            ));
        }
    }
    for m in PANIC.find_iter(text) {
        let line = line_of(text, m.start());
        // Inside a string literal (an odd number of quotes before it on the line) it is text,
        // not a call: `DbgPrint(b"... is unimplemented!()\n\0", ..)`.
        let call = m.end() - "(".len();
        let line_start = text[..call].rfind('\n').map_or(0, |i| i + 1);
        let in_string = text[line_start..call].matches('"').count() % 2 == 1;
        if !in_string && !suppressed(text, line) {
            out.push((
                line,
                "`unimplemented!()` panics where debug.h's UNIMPLEMENTED prints and returns; \
                 use `UNIMPLEMENTED!()`"
                    .into(),
            ));
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_definitions_and_panics_are_reported() {
        let text = "#[macro_export] macro_rules! UNIMPLEMENTED { ($($arg:tt)*) => {{}}; }\n\
                    macro_rules! UNIMPLEMENTED_ONCE {\n    () => {};\n}\n\
                    macro_rules! UNIMPLEMENTED { () => {{}}; ($($arg:tt)*) => {{}}; }\n\
                    fn f() {\n    unimplemented!();\n}\n\
                    fn g() { core::unimplemented!() }\n";
        let lines: Vec<usize> = scan_text(text).into_iter().map(|(l, _)| l).collect();
        assert_eq!(lines, vec![1, 2, 5, 7, 9]);
    }

    #[test]
    fn forwarding_and_printing_definitions_pass() {
        for ok in [
            "#[macro_export] macro_rules! UNIMPLEMENTED { () => { ::win32macros_rust::UNIMPLEMENTED!() }; }\n",
            "macro_rules! UNIMPLEMENTED { () => { return $crate::prelude::ERROR_CALL_NOT_IMPLEMENTED }; }\n",
            "macro_rules! UNIMPLEMENTED { () => {{ let mut b = [0u8; 128]; DbgPrint(x, b) }}; }\n",
            "// a comment naming unimplemented!() is not a call\n",
            "unimplemented!(); // nolint: silent-unimplemented (C: ASSERT(FALSE))\n",
            "// nolint: silent-unimplemented (C: ASSERT(FALSE))\nunimplemented!();\n",
            "macro_rules! UNIMPLEMENTED_DBGBREAK { ($($t:tt)*) => {{ }}; }\n",
            "    DbgPrint(b\"WARNING:  %s at %s:%d is UNIMPLEMENTED!()\\n\\0\".as_ptr());\n",
            "    DbgPrint(b\"x is unimplemented!()\\n\\0\".as_ptr());\n",
        ] {
            assert!(scan_text(ok).is_empty(), "{ok}");
        }
    }
}
