//! `#[export_name = "\u{1}..."]`: a definition behind LLVM's no-mangle prefix.
//!
//! `\x01` tells LLVM to emit the symbol verbatim (no `_` prefix, no `@N`), which is the
//! obvious way to give an i386 stdcall export clang's exact spelling. It compiles at
//! opt-level 0; from opt-level 1 rustc internalizes the definition and drops it, so the
//! link finds nothing. framedyn's i386 build lost all seven of its stdcall C++ exports that
//! way (rustconv cpp_exports, fixed in bebc1e927e4). Remedy: keep Rust's own decorated
//! name and alias clang's spelling onto it with `global_asm!(".globl \"X\"",
//! ".set \"X\", rust_sym")`.
//!
//! Only DEFINITIONS (`export_name`) are reported. A `#[link_name = "\u{1}..."]` on an
//! `extern {}` import is fine and common in the bindgen islands: an undefined reference is
//! never internalized.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::LazyLock;

pub struct ExportNamePrefix;
impl Rule for ExportNamePrefix {
    fn name(&self) -> &'static str {
        "scan_export_name_prefix"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            if !file.text.contains("export_name") {
                continue;
            }
            for line in sites(&file.text) {
                out.push(format!(
                    "{}:{line}: `export_name` behind LLVM's `\\x01` prefix is dropped from \
                     opt-level >= 1 builds (the export vanishes); keep Rust's decorated name \
                     and alias it: global_asm!(\".globl \\\"NAME\\\"\", \".set \\\"NAME\\\", \
                     RUST_SYM\")",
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

static PREFIXED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\bexport_name\s*=\s*"(?:\\x01|\\u\{0*1\}|\\001|\x01)"#).unwrap()
});

/// Lines (1-based) of prefixed `export_name` attributes outside comments.
pub fn sites(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| {
            let code = l.split("//").next().unwrap_or("");
            PREFIXED.is_match(code)
        })
        .map(|(i, _)| i + 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixed_definitions_are_reported_in_every_spelling() {
        let text = "#[export_name = \"\\u{1}_f@8\"]\nextern \"stdcall\" fn f() {}\n\
                    #[unsafe(export_name = \"\\x01_g@4\")]\nfn g() {}\n\
                    #[export_name = \"\\u{0001}h\"]\nfn h() {}\n";
        assert_eq!(sites(text), vec![1, 3, 5]);
    }

    #[test]
    fn imports_plain_exports_and_comments_are_not() {
        let text = "extern \"C\" {\n    #[link_name = \"\\u{1}_f@8\"]\n    fn f();\n}\n\
                    #[export_name = \"_g@4\"]\nfn g() {}\n\
                    // #[export_name = \"\\u{1}_h\"] was wrong\n";
        assert!(sites(text).is_empty(), "{:?}", sites(text));
    }
}
