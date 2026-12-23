//! An enum must not become 64 bits wide.
//!
//! The Microsoft compiler makes every C enum an `int`. clang and gcc widen one that has both a
//! negative value and one above `INT_MAX` to 64 bits, and every structure that holds it changes
//! size. wingdi.h had two (`OTHER = -1` beside `FORCE_UINT32 = 0xFFFFFFFF`): a C program's
//! DISPLAYCONFIG_PATH_INFO was 88 bytes instead of 72, so user32 refused the adapter id it had
//! just handed out. The Wine test accepts that error as "Win8", so it looked fixed.
//!
//! Write the negative value unsigned (`0xFFFFFFFF`, and give the next name its own value), or the
//! large one as `(int)0x80000000`. An enum used only for its constants, never as a type, can say
//! `wide-enum: <why>` in a comment inside its braces.
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct WideEnum;

const C_ROOTS: &[&str] = &[
    "base", "boot", "dll", "drivers", "hal", "modules", "ntoskrnl", "sdk/include", "sdk/lib",
    "subsystems", "win32ss",
];

impl Rule for WideEnum {
    fn name(&self) -> &'static str {
        "scan_wide_enum"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] =
            &[SourceSet::tree("wide-enum", C_ROOTS, &["c", "cpp", "h", "hpp", "idl"], &[])];
        SETS
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in corpus.sources("wide-enum").filter(|f| f.text.contains("enum")) {
            for line in scan(&f.text) {
                out.push(format!(
                    "{}:{line}: enum has a negative value and one above INT_MAX, so clang makes it \
                     64 bits wide; write the negative one unsigned or the large one as (int)",
                    f.path.display()
                ));
            }
        }
        out.sort();
        Ok(out)
    }
}

/// `text` with every comment and preprocessor line blanked, so offsets and lines stay the same.
fn blank_noise(text: &str) -> String {
    static COMMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?ms)/\*.*?\*/|//[^\n]*|^[ \t]*#[^\n]*").expect("valid comment regex"));
    let mut out = text.as_bytes().to_vec();
    for m in COMMENT.find_iter(text) {
        for b in &mut out[m.range()] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    }
    String::from_utf8(out).expect("whole comments are blanked")
}

/// The value of a plain number, with its sign; `None` for anything else, a cast included.
fn literal(expr: &str) -> Option<i64> {
    let expr = expr.trim().trim_start_matches('(').trim_end_matches(')').trim();
    let (negative, digits) = match expr.strip_prefix('-') {
        Some(rest) => (true, rest.trim()),
        None => (false, expr),
    };
    let digits = digits.trim_end_matches(['u', 'U', 'l', 'L']);
    let value = match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
        Some(hex) => i64::from_str_radix(hex, 16).ok()?,
        None => digits.parse().ok()?,
    };
    Some(if negative { -value } else { value })
}

/// The lines of the enums that clang would make 64 bits wide.
fn scan(text: &str) -> Vec<usize> {
    static ENUM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\benum\b[^{};()]*\{([^{}]*)\}").expect("valid enum regex")
    });
    let code = blank_noise(text);
    let mut out = Vec::new();
    for m in ENUM.captures_iter(&code) {
        let body = m.get(1).expect("the group always takes part");
        let values: Vec<i64> = body
            .as_str()
            .split(',')
            .filter_map(|item| literal(item.split_once('=')?.1))
            .collect();
        if values.iter().any(|v| *v < 0)
            && values.iter().any(|v| *v > i64::from(i32::MAX))
            && !text[body.range()].contains("wide-enum:")
        {
            let at = m.get(0).expect("the whole match").start();
            out.push(text[..at].matches('\n').count() + 1);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_a_negative_value_beside_one_above_int_max() {
        let text = "// enum { A = -1 }\ntypedef enum _T {\n  A = -1, /* other */\n  B,\n  \
                    C = 0x80000000,\n} T;\nenum U {\n#if (V >= 2)\n D = -4,\n#endif\n E = 0xFFFFFFFFu };\n";
        assert_eq!(scan(text), vec![2, 7]);
    }

    #[test]
    fn accepts_int_or_unsigned_enums_and_a_reason() {
        for text in [
            "enum T { A = -1, B = 0x7FFFFFFF };",
            "enum T { A = 0xFFFFFFFF, B = 0, C = 0x80000000 };",
            "enum T { A = -1, B = (int)0x80000000 };",
            "enum T { A = 1, /* -1 */ B = 0xFFFFFFFF };",
            "enum T { /* wide-enum: constants only */ A = -1, B = 0x80000000 };",
        ] {
            assert!(scan(text).is_empty(), "{text}");
        }
    }
}
