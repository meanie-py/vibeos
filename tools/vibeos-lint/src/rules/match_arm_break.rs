//! Detect a C-style break in a match arm inside a loop: at the arm's tail, or under an `if`.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::OnceLock;

pub struct MatchArmBreak;
impl Rule for MatchArmBreak {
    fn name(&self) -> &'static str {
        "scan_match_arm_break"
    }
    fn needs_sdk_rust(&self) -> bool {
        true
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.sdk_rust_files() {
            let path = file.path.to_string_lossy();
            for line in scan_text(&file.text) {
                if !acknowledged(&file.text, line) {
                    out.push(format!("{path}:{line}: MATCH_ARM_BREAK"));
                }
            }
        }
        Ok(out)
    }
}
/// `// nolint: match-arm-break (why)` on the `break` line: a loop that IS the C `switch`
/// (msxml3's fallthrough state machines, `loop { match at { .. } }`), where leaving the loop
/// is exactly the C's `break`.
fn acknowledged(text: &str, line: usize) -> bool {
    text.lines()
        .nth(line.wrapping_sub(1))
        .is_some_and(|l| l.contains("nolint: match-arm-break"))
}
fn noise() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"//[^\n]*|/\*.*?\*/|b?"(?:\\.|[^"\\])*"|b?'(?:\\.|[^'\\\n])'"#).unwrap()
    })
}
fn tokens() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{|\}|\bbreak\s*;").unwrap())
}
fn loop_head() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?:\bwhile\b[^{;]*|\bfor\b[^{;]*)$").unwrap())
}
fn tail_chars(text: &str, count: usize) -> &str {
    let Some((start, _)) = text.char_indices().rev().nth(count.saturating_sub(1)) else {
        return text;
    };
    &text[start..]
}
fn scan_text(text: &str) -> Vec<usize> {
    if !text.contains("break") || !text.contains("=>") {
        return vec![];
    }
    let clean = noise()
        .replace_all(text, |c: &regex::Captures<'_>| {
            c[0].chars()
                .map(|x| if x == '\n' { '\n' } else { ' ' })
                .collect::<String>()
        })
        .into_owned();
    let mut stack: Vec<(&str, usize)> = Vec::new();
    let mut found = Vec::new();
    for m in tokens().find_iter(&clean) {
        match m.as_str() {
            "{" => {
                let before = clean[..m.start()].trim_end();
                let kind = if before.ends_with("=>") {
                    "arm"
                } else if before.ends_with("loop") {
                    "loop-kw"
                } else if loop_head().is_match(tail_chars(before, 200)) {
                    "loop"
                } else {
                    "other"
                };
                stack.push((kind, m.start()));
            }
            "}" => {
                stack.pop();
            }
            // Deeper in the arm, under an `if`: the C's `break` out of its switch, which here
            // ends the walk (msxml3's reader stopped at the first DOCTYPE and returned S_OK).
            // Only in a `while` or `for`: a `loop` is usually the C switch or a retry.
            _ if stack.last().is_some_and(|(k, _)| *k == "other") => {
                let mut outer = stack.iter().rev().map(|(k, _)| *k).skip_while(|k| *k == "other");
                if outer.next() == Some("arm")
                    && outer.find(|k| k.starts_with("loop")) == Some("loop")
                {
                    found.push(clean[..m.start()].bytes().filter(|b| *b == b'\n').count() + 1);
                }
            }
            _ if stack.last().is_some_and(|(k, _)| *k == "arm") => {
                let (_, arm_open) = *stack.last().unwrap();
                let after = clean[m.end()..].trim_start();
                if !after.starts_with('}') {
                    continue;
                }
                // An arm that is ONLY `break;` fires when the nearest loop is a `while`/`for`:
                // that is C's `case X: break;` inside a C `while`, mistranslated (rpcrt4's
                // `FC_PAD => { break; }` ended its whole format walk at the first pad byte).
                // In a `loop {}` it is the translation of `goto exit` out of a
                // `do .. while (TRUE)` or a `goto repeat` scanner (win32k's WaitExit,
                // ftfd's flag scan): a meant exit.
                if clean[arm_open + 1..m.start()].trim().is_empty()
                    && stack[..stack.len() - 1]
                        .iter()
                        .rev()
                        .find(|(k, _)| *k == "loop" || *k == "loop-kw")
                        .is_some_and(|(k, _)| *k == "loop-kw")
                {
                    continue;
                }
                if !stack[..stack.len() - 1]
                    .iter()
                    .any(|(k, _)| *k == "loop" || *k == "loop-kw")
                {
                    continue;
                }
                if stack.len() >= 3 && stack[stack.len() - 3].0 == "loop-kw" {
                    let body = clean[stack[stack.len() - 3].1 + 1..].trim_start();
                    if body.starts_with("match") {
                        continue;
                    }
                }
                found.push(clean[..m.start()].bytes().filter(|b| *b == b'\n').count() + 1);
            }
            _ => {}
        }
    }
    found
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mf_session_shape_fires() {
        let text = "fn f() {\n    while i < n {\n        match kind {\n            SOURCE => {\n                check(node);\n                break;\n            }\n            _ => {}\n        }\n        release(node);\n    }\n}\n";
        assert_eq!(scan_text(text), vec![6]);
    }

    #[test]
    fn a_break_under_an_if_fires_in_a_while() {
        let text = "fn f() {\n    while state != EOF {\n        match state {\n            MISC => {\n                if peek() {\n                    parse_pi();\n                    break;\n                }\n                state = START;\n            }\n            _ => {}\n        }\n    }\n}\n";
        assert_eq!(scan_text(text), vec![7]);
        // The C switch itself, and a loop of the arm's own.
        assert!(scan_text(&text.replace("while state != EOF", "loop")).is_empty());
        assert!(scan_text(&text.replace("if peek()", "while peek()")).is_empty());
    }

    #[test]
    fn a_marked_break_is_acknowledged() {
        let text = "fn f() {\n    while i < n {\n        match kind {\n            SOURCE => {\n                check(node);\n                break; // nolint: match-arm-break (the loop is the C switch)\n            }\n            _ => {}\n        }\n    }\n}\n";
        assert_eq!(scan_text(text), vec![6]);
        assert!(acknowledged(text, 6));
        assert!(!acknowledged(text, 5));
    }

    #[test]
    fn an_arm_that_is_only_break_fires_in_a_while() {
        let text = "fn f() {\n    while *p != END {\n        match *p {\n            PAD => {\n                break;\n            }\n            _ => {}\n        }\n        p = p.add(1);\n    }\n}\n";
        assert_eq!(scan_text(text), vec![5]);
    }

    #[test]
    fn a_break_only_arm_in_a_loop_is_a_goto_exit() {
        let text = "fn f() {\n    loop {\n        p = p.add(1);\n        match *p {\n            A => { flags |= 1; }\n            _ => {\n                break;\n            }\n        }\n    }\n}\n";
        assert!(scan_text(text).is_empty());
    }

    #[test]
    fn meant_breaks_are_silent() {
        let text = "fn f() {\n    loop {\n        match x {\n            A => { a(); break; }\n            _ => break,\n        }\n    }\n    for c in s {\n        match c {\n            0 => break,\n            _ => { for d in t { g(d); break; } }\n        }\n    }\n    match y { B => { h(); \"break;\"; } _ => {} }\n}\n";
        assert!(scan_text(text).is_empty());
    }

    #[test]
    fn unicode_before_a_loop_header_keeps_character_window_boundaries() {
        let text = format!(
            "while {} x {{ match y {{ A => {{ f(); break; }} _ => {{}} }} }}",
            "→".repeat(100)
        );
        assert_eq!(scan_text(&text), vec![1]);
    }
}
