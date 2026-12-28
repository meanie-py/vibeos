//! An unconditional `break` in the middle of a translated loop body.
//!
//! A C `do { ... } while (cond);` becomes `loop { ...; if !(cond) { break; } }`, and a
//! `do { ... } while (0)` becomes `loop { ...; if 0 == 0 { break; } }`. Both are right when
//! the `if` is the LAST statement of the loop. A constant-true exit with statements after it
//! makes them dead, and rustc reports nothing because they are syntactically reachable.
//! scrrun's delete_folder shipped `if 0 == 0 { break; }` just before its
//! `FindNextFileW` test: it only ever saw the first directory entry (`.`), deleted nothing,
//! and DeleteFolder failed with E_FAIL on any non-empty folder.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct LoopConstExit;
impl Rule for LoopConstExit {
    fn name(&self) -> &'static str {
        "scan_loop_const_exit"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            for (line, next) in scan_text(&file.text) {
                out.push(format!(
                    "{}:{line}: constant-true `break` with code after it (`{next}`) -- that code is dead; a do-while exit belongs at the END of the loop body",
                    file.path.display()
                ));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

static CONST_IF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\s*)if (?:true|0 == 0|1 == 1|1 != 0|!\(0 != 0\)|!false) \{\s*$").unwrap()
});

/// `(1-based line of the if, the first dead statement)`.
fn scan_text(text: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for i in 0..lines.len() {
        let Some(m) = CONST_IF.captures(lines[i]) else {
            continue;
        };
        let indent = &m[1];
        if lines.get(i + 1).map(|l| l.trim()) != Some("break;") {
            continue;
        }
        if lines.get(i + 2).map(|l| l.trim_end()) != Some(&format!("{indent}}}")[..]) {
            continue;
        }
        if lines[i].contains("nolint: loop-const-exit") {
            continue;
        }
        // The first non-blank, non-comment line after the `}`: a `}` closes the block, so
        // the break was last and the exit is a do-while(0)'s.
        let next = lines[i + 3..]
            .iter()
            .map(|l| l.trim())
            .find(|l| !l.is_empty() && !l.starts_with("//"));
        match next {
            Some(n) if !n.starts_with('}') => out.push((i + 1, n.chars().take(60).collect())),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedicated_fixture() {
        let text = "\
loop {
    if done { break; }
    if 0 == 0 {
        break;
    }
    // the do-while's real test, now dead
    if FindNextFileW(f, p) == 0 {
        break;
    }
}
loop {
    work();
    if 0 == 0 {
        break;
    }
}
";
        assert_eq!(
            scan_text(text),
            vec![(3, "if FindNextFileW(f, p) == 0 {".into())]
        );
    }
    #[test]
    fn scanner_controls() {
        // Every spelling of the constant, each followed by dead code.
        for c in ["true", "1 != 0", "!(0 != 0)", "1 == 1"] {
            let t = format!("loop {{\n    if {c} {{\n        break;\n    }}\n    step();\n}}\n");
            assert_eq!(scan_text(&t).len(), 1, "{c}");
        }
        // A real condition, a non-break body, and the opt-out are all quiet.
        assert!(
            scan_text("loop {\n    if x != 0 {\n        break;\n    }\n    step();\n}\n")
                .is_empty()
        );
        assert!(
            scan_text("loop {\n    if true {\n        go();\n    }\n    step();\n}\n").is_empty()
        );
        assert!(scan_text("loop {\n    if true { // nolint: loop-const-exit\n        break;\n    }\n    step();\n}\n").is_empty());
    }
}
