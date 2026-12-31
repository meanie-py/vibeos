//! A bare `pushf` / `popf` in Rust inline assembly.
//!
//! `asm!` is Intel syntax, where on i386 the bare mnemonic is the 16-bit form (`66 9C`): it moves ESP
//! by two while the `pop {}` beside it moves it by four. pinned_prcb() did that, and i386 died at
//! kernel handoff with a trap frame read two bytes out of place. On amd64 the same text is `pushfq`,
//! so nothing failed there. It is flagged on every arch: the suffix is free, and code gets copied.
//! AT&T blocks pass, where the bare mnemonic is the native size, and so does an explicit `pushfw`.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct BarePushf;

/// Byte ranges of the string contents in the macro body opening at `open`, and whether it is AT&T.
fn strings(text: &str, open: usize) -> (Vec<(usize, usize)>, bool) {
    let b = text.as_bytes();
    let (mut i, mut depth, mut code, mut out) = (open, 0usize, String::new(), vec![]);
    while i < b.len() {
        match b[i] {
            b'/' if b[i..].starts_with(b"//") => {
                i += text[i..].find('\n').unwrap_or(b.len() - i);
                continue;
            }
            b'/' if b[i..].starts_with(b"/*") => {
                i += text[i..].find("*/").map_or(b.len() - i, |n| n + 2);
                continue;
            }
            b'"' => {
                let hashes = b[..i].iter().rev().take_while(|c| **c == b'#').count();
                let raw = i > hashes && b[i - hashes - 1] == b'r';
                let start = i + 1;
                let mut j = start;
                if raw {
                    let close = format!("\"{}", "#".repeat(hashes));
                    j += text[start..].find(&close).unwrap_or(b.len() - start);
                    i = j + close.len();
                } else {
                    while j < b.len() && b[j] != b'"' {
                        j += if b[j] == b'\\' { 2 } else { 1 };
                    }
                    i = j + 1;
                }
                out.push((start, j.min(b.len())));
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            c => code.push(c as char),
        }
        i += 1;
    }
    (out, code.contains("att_syntax"))
}

/// Byte offset of each bare mnemonic in instruction position.
fn scan(text: &str) -> Vec<usize> {
    static ASM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b(?:global_|naked_)?asm!\s*[(\[{]").unwrap());
    // Start of the string, a new line (real or escaped) or `;`, then any labels.
    static BARE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)(?:^|\n|\\n|\\r|;)(?:\s|\\t)*(?:[\w.$@]+:(?:\s|\\t)*)*(pushf|popf)(?:[^\w]|$)",
        )
        .unwrap()
    });
    let mut out = vec![];
    for m in ASM.find_iter(text) {
        let line = text[..m.start()].rfind('\n').map_or(0, |n| n + 1);
        if text[line..m.start()].contains("//") {
            continue;
        }
        let (spans, att) = strings(text, m.end() - 1);
        if att {
            continue;
        }
        for (a, z) in spans {
            let Some(body) = text.get(a..z) else { continue };
            out.extend(
                BARE.captures_iter(body)
                    .map(|c| a + c.get(1).unwrap().start()),
            );
        }
    }
    out
}

impl Rule for BarePushf {
    fn name(&self) -> &'static str {
        "scan_bare_pushf"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for f in c.rust_files() {
            let p = f.path.to_string_lossy();
            if p.contains("/target/")
                || p.starts_with("tools/vibeos-lint/")
                || !f.text.contains("asm!")
            {
                continue;
            }
            for at in scan(&f.text) {
                out.push(format!(
                    "{}:{}: bare pushf/popf in asm! is the 16-bit form on i386 and shifts the stack by two -- write pushfd/popfd (i386) or pushfq/popfq (amd64)",
                    f.path.display(),
                    f.line(at)
                ));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn n(s: &str) -> usize {
        scan(s).len()
    }
    #[test]
    fn the_bug_that_shipped_fires() {
        assert_eq!(
            n(r#"core::arch::asm!("pushf", "pop {}", out(reg) flags, options(preserves_flags));"#),
            1
        );
    }
    #[test]
    fn every_position_fires() {
        assert_eq!(n(r#"asm!("cli; pushf; pop {}", out(reg) f);"#), 1);
        assert_eq!(n(r#"asm!("push eax\n\tPOPF\n", in(reg) f);"#), 1);
        assert_eq!(
            n("global_asm!(r#\"\n_f:\n  pushf\n  pop eax\n  2: popf // x\n\"#);"),
            2
        );
        assert_eq!(n("naked_asm! {\n  // why (\n  \"pushf\",\n}"), 1);
    }
    #[test]
    fn sized_and_att_forms_pass() {
        assert_eq!(
            n(r#"asm!("pushfd; pop {:e}; popfd; pushfq; popfq; pushfw", out(reg) f);"#),
            0
        );
        assert_eq!(n(r#"global_asm!("pushf; popf", options(att_syntax));"#), 0);
    }
    #[test]
    fn text_outside_instruction_position_passes() {
        assert_eq!(n("// asm!(\"pushf\")\nlet op = \"popf\";\nasm!(\"call pushf_helper\", \"call popf\");"), 0);
        assert_eq!(n("asm!(\"nop\"); let names = [\"pushf\", \"popf\"];"), 0);
    }
}
