//! A second definition of `rust_eh_personality`.
//!
//! The NT exception dispatcher calls it for every exception that passes through certain functions
//! of the precompiled `core`, and uses its return value. 691 crates each defined it with an empty
//! body, which returns garbage (2026-12). It now lives in `sdk/lib/rust/eh-personality` alone.
//! panic-common links that; a crate with its own panic handler depends on it and writes
//! `extern crate eh_personality;`. There is no nolint: nothing needs another one.
use crate::{lexical::strip_noise, Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

const HOME: &str = "sdk/lib/rust/eh-personality/";

pub struct OwnEhPersonality;
impl Rule for OwnEhPersonality {
    fn name(&self) -> &'static str {
        "scan_own_eh_personality"
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        if !c.rust_files().any(|f| f.path.to_string_lossy().contains(HOME) && !scan(&f.text).is_empty()) {
            return Err(format!("{HOME} no longer defines rust_eh_personality"));
        }
        let mut out: Vec<String> = c
            .rust_files()
            .filter(|f| f.text.contains("rust_eh_personality"))
            .filter(|f| !f.path.to_string_lossy().contains(HOME))
            .flat_map(|f| {
                scan(&f.text).into_iter().map(move |line| {
                    format!("{}:{line}: defines rust_eh_personality; use the eh-personality crate", f.path.display())
                })
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

fn scan(text: &str) -> Vec<usize> {
    static DEF: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bfn\s+rust_eh_personality\s*\([^;{]*\{").unwrap());
    // strip_noise blanks strings, so an export_name is read from the raw text.
    static NAMED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?m)^\s*#\[(?:unsafe\()?export_name\s*=\s*"rust_eh_personality""#).unwrap()
    });
    let code = strip_noise(text);
    let line = |s: &str, at: usize| s[..at].matches('\n').count() + 1;
    let mut out: Vec<usize> = DEF.find_iter(&code).map(|m| line(&code, m.start())).collect();
    out.extend(NAMED.find_iter(text).map(|m| line(text, m.end())));
    out
}

#[cfg(test)]
mod tests {
    use super::scan;

    #[test]
    fn definitions_are_flagged() {
        for t in [
            "#[no_mangle]\npub extern \"C\" fn rust_eh_personality() {}",
            "#[unsafe(no_mangle)]\nextern \"C\" fn rust_eh_personality() -> i32 { 1 }",
            "\n#[export_name = \"rust_eh_personality\"]",
        ] {
            assert_eq!(scan(t), [2], "{t}");
        }
    }

    #[test]
    fn mentions_pass() {
        for t in [
            "extern crate eh_personality;",
            "// fn rust_eh_personality() {}",
            "extern \"C\" { fn rust_eh_personality(); }",
            "let s = \"fn rust_eh_personality() {\";",
        ] {
            assert!(scan(t).is_empty(), "{t}");
        }
    }
}
