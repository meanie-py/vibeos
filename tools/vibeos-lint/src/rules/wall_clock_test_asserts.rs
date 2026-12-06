//! wall_clock_test_asserts: an assertion in OUR Rust tests that bounds a wall-clock wait
//! (`Instant::now() < deadline`, `t0.elapsed() < d`) without going through `test-budget`.
//!
//! A fixed bound, or one scaled by a baseline measured before the wait, measures the host as
//! much as the code. Two such tests failed at load ~40-55 in one night and passed alone
//! (artifact_executor's inherited-lease test; host-jobs'
//! `more_than_128_waiters_work_with_low_file_descriptor_limit`), each red-lighting a batch
//! that had not touched them. `test_budget::fixed(d)` / `Budget::scaled(probe, f)` re-measure
//! the host when the budget runs out and fail only past the larger measurement, so a hang
//! still fails and a busy host does not. Only UPPER bounds are flagged: load can only make a
//! lower bound (`elapsed() >= d`) easier to meet.
use crate::{Corpus, Rule};
use regex::Regex;
use std::{path::Path, process::Command, sync::OnceLock};

pub struct WallClockTestAsserts;

/// Roots holding our own Rust (tooling, and the sdk's host-side harnesses).
const ROOTS: &[&str] = &["tools", "sdk/lib/rust"];
/// The helper itself compares durations in its own tests.
const EXEMPT: &[&str] = &["tools/test-budget/"];

fn upper_bound() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?:\.elapsed\(\)|Instant::now\(\))(?:\.\w+\(\))*\s*<=?[^<]|[^>]>=?\s*(?:[\w.]+\.elapsed\(\)|Instant::now\(\))",
        )
        .unwrap()
    })
}

/// Index just past the literal starting at `i` (a `"`, `r"`/`r#"`, or char literal), or
/// None if `i` does not start one.
fn skip_literal(b: &[u8], i: usize) -> Option<usize> {
    match b[i] {
        b'"' => {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            Some(j + 1)
        }
        b'r' if i + 1 < b.len()
            && (b[i + 1] == b'"' || b[i + 1] == b'#')
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) =>
        {
            let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
            let open = i + 1 + hashes;
            if b.get(open) != Some(&b'"') {
                return None;
            }
            let close: Vec<u8> = std::iter::once(b'"')
                .chain(std::iter::repeat_n(b'#', hashes))
                .collect();
            let rest = &b[open + 1..];
            rest.windows(close.len())
                .position(|w| w == close.as_slice())
                .map(|p| open + 1 + p + close.len())
        }
        // 'x' or '\n' / '\u{..}'; a lifetime ('a) has no closing quote within reach.
        b'\'' => {
            let end = if b.get(i + 1) == Some(&b'\\') {
                b[i + 2..]
                    .iter()
                    .position(|&c| c == b'\'')
                    .map(|p| i + 2 + p)
            } else if b.get(i + 2) == Some(&b'\'') {
                Some(i + 2)
            } else {
                // a multi-byte char: find a quote within 5 bytes
                b[i + 1..b.len().min(i + 6)]
                    .iter()
                    .position(|&c| c == b'\'')
                    .filter(|&p| p > 1 && !b[i + 1].is_ascii())
                    .map(|p| i + 1 + p)
            };
            end.map(|e| e + 1)
        }
        _ => None,
    }
}

/// Byte ranges of string/char literals and `//` comments: an `assert!` written inside one
/// (this rule's own fixtures, a doc example) is text, not a call.
fn inert_spans(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let (mut spans, mut i) = (Vec::new(), 0);
    while i < b.len() {
        if let Some(next) = skip_literal(b, i) {
            spans.push((i, next));
            i = next;
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            let end = b[i..]
                .iter()
                .position(|&c| c == b'\n')
                .map_or(b.len(), |p| i + p);
            spans.push((i, end));
            i = end;
        } else {
            i += 1;
        }
    }
    spans
}

/// The first argument of the macro call whose `(` is at `open`.
fn first_arg(text: &str, open: usize) -> &str {
    let b = text.as_bytes();
    let (mut depth, mut i) = (0i32, open);
    while i < b.len() {
        if let Some(next) = skip_literal(b, i) {
            i = next;
            continue;
        }
        if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            i += b[i..]
                .iter()
                .position(|&c| c == b'\n')
                .unwrap_or(b.len() - i);
            continue;
        }
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return &text[open + 1..i];
                }
            }
            b',' if depth == 1 => return &text[open + 1..i],
            _ => {}
        }
        i += 1;
    }
    &text[open + 1..]
}

/// Findings for one file: every `assert!`/`debug_assert!` in test code whose condition
/// upper-bounds a wall-clock reading.
pub fn scan(path: &str, text: &str) -> Vec<String> {
    static CALL: OnceLock<Regex> = OnceLock::new();
    let call = CALL.get_or_init(|| Regex::new(r"\b(?:debug_)?assert!\s*\(").unwrap());
    let test_from = if Path::new(path)
        .components()
        .any(|c| c.as_os_str() == "tests")
    {
        0
    } else {
        match text.find("#[cfg(test)]") {
            Some(at) => at,
            None => return vec![],
        }
    };
    let inert = inert_spans(text);
    let mut out = Vec::new();
    for m in call.find_iter(text) {
        if m.start() < test_from || inert.iter().any(|&(s, e)| s <= m.start() && m.start() < e) {
            continue;
        }
        let cond = first_arg(text, m.end() - 1);
        // Judge the code, not a message or expected string inside the condition.
        let (mut code, mut at) = (String::new(), 0);
        for (s, e) in inert_spans(cond) {
            code.push_str(&cond[at..s]);
            code.push(' ');
            at = e;
        }
        code.push_str(&cond[at..]);
        if upper_bound().is_match(&code) {
            let line = text[..m.start()].matches('\n').count() + 1;
            let shown = cond.split_whitespace().collect::<Vec<_>>().join(" ");
            out.push(format!(
                "{path}:{line}: wall-clock assertion `{shown}` bounds a wait without \
                 test_budget; a loaded host fails it (use test_budget::fixed(d) or \
                 Budget::scaled(probe, f), which re-measure the host before failing)"
            ));
        }
    }
    out
}

fn tracked(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--"])
        .args(ROOTS.iter().map(|r| format!("{r}/*.rs")))
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|p| !p.is_empty() && !EXEMPT.iter().any(|e| p.starts_with(e)))
        .map(str::to_owned)
        .collect())
}

impl Rule for WallClockTestAsserts {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn name(&self) -> &'static str {
        "wall_clock_test_asserts"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut findings = Vec::new();
        // `--path` (the scanner controls' fixtures) replaces the tracked-file walk.
        let files = if c.explicit_paths().is_empty() {
            tracked(&c.root)?
        } else {
            c.explicit_paths()
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect()
        };
        for rel in files {
            let path = c.root.join(&rel);
            // A tracked path deleted in the working tree is not ours to judge.
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            findings.extend(scan(&rel, &text));
        }
        Ok(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::scan;

    fn hits(path: &str, src: &str) -> usize {
        scan(path, src).len()
    }

    #[test]
    fn flags_upper_bounds_in_test_code_only() {
        let src = "fn live() { assert!(t.elapsed() < D); }\n#[cfg(test)]\nmod tests {\n\
                   fn a() { assert!(start.elapsed() < Duration::from_secs(5)); }\n\
                   fn b() { assert!(\n  Instant::now() < end,\n  \"only {n}/145\"\n); }\n\
                   fn c() { debug_assert!(t0.elapsed().as_secs() <= 3); }\n\
                   fn d() { assert!(deadline > Instant::now(), \"x\"); }\n}\n";
        let f = scan("tools/x/src/a.rs", src);
        assert_eq!(f.len(), 4, "{f:#?}");
        assert!(f[0].starts_with("tools/x/src/a.rs:4:"));
        assert!(f[1].contains("`Instant::now() < end`"), "{}", f[1]);
    }

    #[test]
    fn an_assert_inside_a_literal_or_comment_is_not_a_call() {
        let src = "#[cfg(test)]\nmod t {\n\
                   const FIXTURE: &str = \"fn a() { assert!(t.elapsed() < D); }\";\n\
                   // assert!(t.elapsed() < D) was the old shape\n\
                   const RAW: &str = r#\"assert!(Instant::now() < end)\"#;\n\
                   fn f() { assert!(f.contains(\"`t.elapsed() < D`\"), \"x\"); }\n}\n";
        assert_eq!(hits("tools/x/src/a.rs", src), 0);
    }

    #[test]
    fn a_whole_tests_dir_file_is_test_code() {
        assert_eq!(
            hits(
                "tools/h/tests/p.rs",
                "fn t() { assert!(Instant::now() < end); }"
            ),
            1
        );
    }

    #[test]
    fn lower_bounds_messages_and_budgets_are_not_flagged() {
        let src = "#[cfg(test)]\nmod t {\n\
                   fn a() { assert!(t.elapsed() >= Duration::from_millis(20)); }\n\
                   fn b() { assert!(ok, \"took {:?} < {:?}\", t.elapsed(), d); }\n\
                   fn c() { assert!(ok, \"Instant::now() < end\"); }\n\
                   fn d() { budget.check(|| \"never arrived\".into()); }\n\
                   fn e() { assert!(v.len() < n, r#\"a \"quoted\" ) paren\"#); }\n\
                   fn f() { assert!(c != ')', \"x\"); let _ = t.elapsed() < d; }\n}\n";
        assert_eq!(
            hits("tools/x/src/a.rs", src),
            0,
            "{:#?}",
            scan("tools/x/src/a.rs", src)
        );
    }
}
