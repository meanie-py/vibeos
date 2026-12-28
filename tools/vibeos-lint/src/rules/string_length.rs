//! A `UNICODE_STRING` built from a constant string must carry that string's length.
//!
//! C writes `RTL_CONSTANT_STRING(L"...")` and the compiler counts. A translation that writes
//! `Length: 88` by hand can be wrong and still compile: a short length names a different
//! object, a long one takes in the terminator or whatever follows it. Sixteen names were
//! wrong this way (2026-12-23), five of them with length 0, and nearly every one failed
//! silently as "not found".
//!
//! Checked: a struct literal whose `Length` is a number and whose `Buffer` is a wide-string
//! macro, or a constant array of the same file. `Length` must be twice the characters before
//! the trailing NULs, and `MaximumLength` at least that. An array written `[x; N]` is a buffer
//! that code fills later, so it is skipped. Remedy: win32macros-rust's
//! `RTL_CONSTANT_STRING!("...")`, which counts for you and also initialises a `static`.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct StringLength;
impl Rule for StringLength {
    fn name(&self) -> &'static str {
        "scan_string_length"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            for (line, what) in sites(&file.text) {
                out.push(format!("{}:{line}: {what}", file.path.display()));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

static LITERAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b_?UNICODE_STRING\s*\{([^{}]*)\}").unwrap());
static LENGTH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bLength:\s*(\d+)(?:u16)?\s*,").unwrap());
static MAXIMUM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bMaximumLength:\s*(\d+)(?:u16)?\s*,").unwrap());
static MACRO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\bBuffer:\s*(?:\w+::)*(?:w|wsz|wstr|wide|L|utf16)!\(\s*"((?:\\.|[^"\\])*)""#)
        .unwrap()
});
static NAMED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bBuffer:\s*(\w+)\s*\.as_(?:mut_)?ptr\(").unwrap());
static ARRAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:static|const|let)\s+(?:mut\s+)?(\w+)\s*:\s*\[\s*(?:u16|WCHAR)\s*;[^\]]*\]\s*=\s*\[([^\]]*)\]",
    )
    .unwrap()
});
static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"//[^\n]*").unwrap());
static ELEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(b?'(?:\\.[^']*|[^'\\])'|0x[0-9A-Fa-f_]+|\d+)(?:_?u16)?(?:\s+as\s+\w+)?\s*(?:,|$)")
        .unwrap()
});

/// UTF-16 units of a Rust string literal's body, without trailing NULs.
fn literal_units(body: &str) -> usize {
    let mut s = String::new();
    let mut it = body.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            s.push(c);
            continue;
        }
        match it.next() {
            Some('0') => s.push('\0'),
            Some('n') => s.push('\n'),
            Some('r') => s.push('\r'),
            Some('t') => s.push('\t'),
            Some('x') => {
                let hex: String = it.by_ref().take(2).collect();
                s.push(u8::from_str_radix(&hex, 16).map_or('?', char::from));
            }
            Some('u') => {
                let hex: String = it.by_ref().take_while(|c| *c != '}').skip(1).collect();
                s.push(
                    u32::from_str_radix(&hex, 16)
                        .ok()
                        .and_then(char::from_u32)
                        .unwrap_or('?'),
                );
            }
            Some(other) => s.push(other),
            None => {}
        }
    }
    s.trim_end_matches('\0').encode_utf16().count()
}

/// Units before the trailing NULs of an array body; `None` for `x; N` or an element this
/// does not read.
fn array_units(body: &str) -> Option<usize> {
    let body = COMMENT.replace_all(body, "");
    let body = body.trim();
    let (mut at, mut count, mut last) = (0, 0, 0);
    for m in ELEMENT.captures_iter(body) {
        let whole = m.get(0)?;
        if !body[at..whole.start()].trim().is_empty() {
            return None;
        }
        at = whole.end();
        count += 1;
        let nul = match m[1].strip_prefix("0x") {
            Some(hex) => hex.chars().all(|c| c == '0' || c == '_'),
            None => m[1].chars().all(|c| c == '0') || m[1].contains("'\\0'"),
        };
        if !nul {
            last = count;
        }
    }
    body[at..].trim().is_empty().then_some(last)
}

/// `(line, message)` for each constant string whose length is wrong.
pub fn sites(text: &str) -> Vec<(usize, String)> {
    if !text.contains("UNICODE_STRING") {
        return Vec::new();
    }
    // Whole-line comments (the embedded C) go; line numbers stay.
    let code: String = text
        .split_inclusive('\n')
        .map(|l| {
            if l.trim_start().starts_with("//") {
                "\n"
            } else {
                l
            }
        })
        .collect();
    // A name defined twice (function-local statics) is compared with each definition.
    let mut arrays: HashMap<&str, Vec<Option<usize>>> = HashMap::new();
    for m in ARRAY.captures_iter(&code) {
        arrays
            .entry(m.get(1).unwrap().as_str())
            .or_default()
            .push(array_units(&m[2]));
    }
    let mut out = Vec::new();
    for m in LITERAL.captures_iter(&code) {
        let body = &m[1];
        let Some(length) = LENGTH
            .captures(body)
            .and_then(|c| c[1].parse::<usize>().ok())
        else {
            continue;
        };
        let (name, units) = if let Some(c) = MACRO.captures(body) {
            (format!("\"{}\"", &c[1]), vec![Some(literal_units(&c[1]))])
        } else if let Some(c) = NAMED.captures(body) {
            match arrays.get(&c[1]) {
                Some(found) => (c[1].to_string(), found.clone()),
                None => continue,
            }
        } else {
            continue;
        };
        if units.iter().any(|u| u.is_none_or(|u| 2 * u == length)) {
            let maximum = MAXIMUM
                .captures(body)
                .and_then(|c| c[1].parse::<usize>().ok());
            if maximum.is_none_or(|max| max >= length) {
                continue;
            }
        }
        let want = 2 * units.iter().flatten().next().copied().unwrap_or(0);
        let line = code[..m.get(0).unwrap().start()].matches('\n').count() + 1;
        out.push((
            line,
            format!(
                "UNICODE_STRING for {name} has Length {length}, the string is {want} bytes \
                 (MaximumLength at least that); build it with RTL_CONSTANT_STRING!(\"...\")"
            ),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<usize> {
        sites(text).into_iter().map(|(l, _)| l).collect()
    }

    fn with(length: usize, max: usize, buffer: &str) -> String {
        format!(
            "let s = _UNICODE_STRING {{\n    Length: {length},\n    MaximumLength: {max},\n    \
             Buffer: {buffer} as *mut u16,\n}};\n"
        )
    }

    #[test]
    fn a_wide_macro_is_counted_in_utf16_units() {
        let enum_key = r#"w!("\\Registry\\Enum").as_ptr()"#;
        assert!(lines(&with(28, 30, enum_key)).is_empty());
        assert_eq!(lines(&with(26, 28, enum_key)), vec![1]);
        assert_eq!(lines(&with(30, 32, enum_key)), vec![1]);
        assert!(lines(&with(8, 10, r#"wstr!("Root\0").as_ptr()"#)).is_empty());
        assert!(lines(&with(2, 4, r#"w!("\u{e9}").as_ptr()"#)).is_empty());
    }

    #[test]
    fn a_maximum_below_the_length_is_reported() {
        assert_eq!(lines(&with(8, 6, r#"w!("Root").as_ptr()"#)), vec![1]);
    }

    #[test]
    fn a_constant_array_is_counted_to_its_last_character() {
        let array = "static NAME: [u16; 6] = [\n    0x52u16, b'o' as u16, 111, b',' as u16, // t\n    0, 0x0000,\n];\n";
        let named = |l, m| format!("{array}{}", with(l, m, "NAME.as_ptr()"));
        assert!(lines(&named(8, 12)).is_empty());
        assert_eq!(lines(&named(0, 0)), vec![5]);
        assert_eq!(lines(&named(10, 12)), vec![5]);
    }

    #[test]
    fn buffers_computed_lengths_and_comments_are_not() {
        let buffer = format!(
            "let mut b: [u16; 9] = [0; 9];\n{}",
            with(4, 18, "b.as_mut_ptr()")
        );
        assert!(lines(&buffer).is_empty());
        let computed = "let s = UNICODE_STRING { Length: (N * 2) as u16, MaximumLength: 4, Buffer: w!(\"Root\").as_ptr() };";
        assert!(lines(computed).is_empty());
        let comment: String = with(2, 4, r#"w!("Root").as_ptr()"#)
            .lines()
            .map(|l| format!("// {l}\n"))
            .collect();
        assert!(lines(&comment).is_empty());
    }
}
