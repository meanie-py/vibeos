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
//!
//! The same silence one level down, in the Wine channel UNIMPLEMENTED prints through. ERR and
//! FIXME are ON in the C: `WINE_DEFAULT_DEBUG_CHANNEL` initialises a channel to `~0` and libwine
//! narrows it to ERR|FIXME. So two more shapes are reported, with `nolint: silent-debug-channel`
//! where the C really is gated (win32k's FIXME is a per-process channel level):
//!
//! - **A `macro_rules! (WINE_)?ERR` / `FIXME` that only swallows its arguments** (empty arms, a
//!   never-called `let _ = ||` closure, or `DBG_TYPECHECK!` alone). browser, wkssvc and telnetd
//!   had all four WINE_* that way, and user32's input.rs shadowed the crate-wide ERR with one.
//! - **A `__wine_debug_channel` initialised with `flags: 0`**, which no class passes:
//!   iphlpapi's default channel, whose ten c2rust-inlined ERR/FIXME sites could never print.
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
static CHANNEL_DEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"macro_rules!\s*((?:WINE_)?(?:ERR|FIXME))\s*\{").unwrap());
/// A body that reaches any output path.
static PRINTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"DbgPrint|ros_dbg_log|__wine_dprintf|printf|dbg_print|dbg_out|DPRINT1|CmdTrace|__freeldr_dbg|\
          winedebug_rust::(?:ERR|FIXME)|WINE_(?:ERR|FIXME)!|wine_dbg|OutputDebugString",
    )
    .unwrap()
});
/// The swallowing forms (whitespace removed).
static SWALLOWS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"DBG_TYPECHECK!|__WINEDEBUG_TYPECHECK!|let_=\|\||=>(?:\{\{\}\}|\{\}|\{\(\)\})").unwrap()
});
static ZERO_CHANNEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"__wine_debug_channel\s*=\s*__wine_debug_channel\s*\{\s*flags:\s*0(?:u8)?\s*,").unwrap()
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
    suppressed_by(text, line, "nolint: silent-unimplemented")
}
fn suppressed_by(text: &str, line: usize, tag: &str) -> bool {
    let has = |n: usize| n >= 1 && text.lines().nth(n - 1).is_some_and(|l| l.contains(tag));
    has(line) || has(line - 1)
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
    for m in CHANNEL_DEF.captures_iter(text) {
        let whole = m.get(0).unwrap();
        let Some(body) = braced(text, whole.end() - 1) else { continue };
        let squeezed: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        let line = line_of(text, whole.start());
        if SWALLOWS.is_match(&squeezed)
            && !PRINTS.is_match(body)
            && !suppressed_by(text, line, "nolint: silent-debug-channel")
        {
            out.push((
                line,
                format!(
                    "`{}!` swallows its arguments, but wine/debug.h's ERR/FIXME print by default \
                     (channel `~0`, libwine default_flags ERR|FIXME); use winedebug-rust's or \
                     win32macros_rust's",
                    &m[1]
                ),
            ));
        }
    }
    for m in ZERO_CHANNEL.find_iter(text) {
        let line = line_of(text, m.end() - 1);
        if !suppressed_by(text, line, "nolint: silent-debug-channel") {
            out.push((
                line,
                "a `__wine_debug_channel` with `flags: 0` prints nothing; WINE_DEFAULT_DEBUG_CHANNEL \
                 initialises it to `(unsigned char)~0`"
                    .into(),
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
    fn swallowing_wine_channels_are_reported() {
        let text = "#[macro_export] macro_rules! WINE_ERR { () => {{}}; ($fmt:expr $(, $a:expr)*) => {{ let _ = || { let _ = $fmt; }; }}; }\n\
                    macro_rules! ERR { ($($t:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($t)*) }; }\n\
                    macro_rules! FIXME { ($($t:tt)*) => {}; }\n\
                    static mut C: __wine_debug_channel = __wine_debug_channel {\n    flags: 0,\n    name: N,\n};\n";
        let lines: Vec<usize> = scan_text(text).into_iter().map(|(l, _)| l).collect();
        assert_eq!(lines, vec![1, 2, 3, 5]);
    }

    #[test]
    fn printing_and_gated_wine_channels_pass() {
        for ok in [
            "macro_rules! WINE_FIXME { ($($t:tt)*) => { ::winedebug_rust::FIXME!($($t)*) }; }\n",
            "macro_rules! ERR { ($($arg:tt)*) => { ::win32macros_rust::DPRINT1!($($arg)*) }; }\n",
            "macro_rules! WINE_ERR { ($($a:tt)*) => { $crate::__wine_dprintf!(1, d, $($a)*) }; }\n",
            "// nolint: silent-debug-channel (gated)\nmacro_rules! FIXME { ($($t:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($t)*) }; }\n",
            "macro_rules! TRACE { ($($t:tt)*) => { ::win32macros_rust::DBG_TYPECHECK!($($t)*) }; }\n",
            "static mut C: __wine_debug_channel = __wine_debug_channel { flags: !0u8, name: N };\n",
        ] {
            assert!(scan_text(ok).is_empty(), "{ok}");
        }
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
