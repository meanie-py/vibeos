//! A Rust table whose literal length is not the length its C twin's size macro gives.
//!
//! user32's button.c sizes `maxCheckState`/`btnPaintFunc` `[MAX_BTN_TYPE]` (16) and fills 12;
//! C zero-fills the rest. The translation wrote `[WORD; 12]` beside its own
//! `const MAX_BTN_TYPE: usize = 16`, and WM_CREATE admits types < 16, so a BS_SPLITBUTTON or
//! BS_COMMANDLINK button indexed past the end: a panic-abort on its first paint (2026-12-12).
//! A model counts the initializer; the C means the macro.
//!
//! A finding is a Rust `static`/`const` array with a LITERAL length N whose same-stem C file
//! declares the same name `[MACRO]`, where the Rust file defines `const MACRO` with a value
//! other than N. Fix: write the length as the macro (`[T; MACRO]`) and fill the tail as the C's
//! zero fill would. `// nolint: table-len (why)` on the declaration line suppresses.
use crate::{Corpus, Rule};
use regex::Regex;
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

pub struct TableLenVsC;

/// Any declaration (or subscripted store) of `name[...]`: a name seen twice is ambiguous.
static C_ANY_ARRAY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(\w+)\s*\[[^\]\n]*\]\s*=[^=]").unwrap());
static RUST_ARRAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:static|const)\s+(?:mut\s+)?(\w+)\s*:\s*\[[^;\]\n]+;\s*(\d+)\s*\]")
        .unwrap()
});
static RUST_CONST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)\bconst\s+(\w+)\s*:\s*\w+\s*=\s*(0x[0-9a-fA-F]+|\d+)\s*(?:as\s+\w+\s*)?;").unwrap()
});
static C_ARRAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:static\s+)?(?:const\s+)?[A-Za-z_][\w \t\*]*?\b(\w+)\s*\[\s*([A-Z_][A-Z0-9_]*)\s*\]\s*[=;]")
        .unwrap()
});

fn parse_int(s: &str) -> Option<u64> {
    match s.strip_prefix("0x") {
        Some(h) => u64::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

/// The C file a Rust file translates: same stem (`static_.rs` is `static.c`).
fn stem(p: &Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().trim_end_matches('_').to_lowercase())
        .unwrap_or_default()
}

/// Findings for one Rust file against the C files that share its stem.
pub fn scan(rust: &str, c_files: &[(&Path, &str)]) -> Vec<String> {
    let consts: HashMap<&str, u64> = RUST_CONST
        .captures_iter(rust)
        .filter_map(|m| Some((m.get(1)?.as_str(), parse_int(m.get(2)?.as_str())?)))
        .collect();
    let mut c_sizes: HashMap<&str, (&str, &Path)> = HashMap::new();
    let mut seen: HashMap<&str, std::collections::BTreeSet<(usize, usize)>> = HashMap::new();
    for (i, (path, text)) in c_files.iter().enumerate() {
        for m in C_ARRAY.captures_iter(text) {
            let name = m.get(1).unwrap();
            c_sizes.insert(name.as_str(), (m.get(2).unwrap().as_str(), path));
            seen.entry(name.as_str()).or_default().insert((i, name.start()));
        }
        for m in C_ANY_ARRAY.captures_iter(text) {
            let name = m.get(1).unwrap();
            seen.entry(name.as_str()).or_default().insert((i, name.start()));
        }
    }
    // A name the C declares (or stores through) more than once could be any of them
    // (cryptui's main.c has four different `fmt` arrays): skip it rather than guess.
    c_sizes.retain(|name, _| seen.get(name).map_or(0, |s| s.len()) <= 1);
    let mut out = vec![];
    for m in RUST_ARRAY.captures_iter(rust) {
        let name = m.get(1).unwrap().as_str();
        let Some(n) = parse_int(&m[2]) else { continue };
        let Some((macro_name, c_path)) = c_sizes.get(name) else { continue };
        let Some(&value) = consts.get(macro_name) else { continue };
        let start = m.get(0).unwrap().start();
        let line_end = rust[start..].find('\n').map_or(rust.len(), |i| start + i);
        if value == n || rust[start..line_end].contains("nolint: table-len") {
            continue;
        }
        let line = rust[..start].matches('\n').count() + 1;
        out.push(format!(
            "{line}: {name} is [_; {n}] but {} sizes it [{macro_name}] = {value}; write the length as \
             {macro_name} and fill the tail as C's zero fill would",
            c_path.display()
        ));
    }
    out
}

impl Rule for TableLenVsC {
    fn name(&self) -> &'static str {
        "table_len_vs_c"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let index = corpus.c_twins();
        let mut by_stem: HashMap<String, Vec<(&Path, &str)>> = HashMap::new();
        for (path, text) in index.files() {
            by_stem.entry(stem(path)).or_default().push((path, text));
        }
        if by_stem.is_empty() {
            return Err("the C twin index is empty: the C sources did not load".into());
        }
        let mut out = vec![];
        for f in corpus.rust_files() {
            let Some(c) = by_stem.get(&stem(&f.path)) else { continue };
            // Only C in the same module: a stem like `misc` is in dozens of directories.
            let words: Vec<String> = f
                .path
                .components()
                .map(|p| p.as_os_str().to_string_lossy().trim_end_matches("-rust").to_lowercase())
                .collect();
            let mine: Vec<(&Path, &str)> = c
                .iter()
                .filter(|(p, _)| {
                    p.components().any(|q| {
                        let q = q.as_os_str().to_string_lossy().to_lowercase();
                        q.len() > 2 && !matches!(q.as_str(), "src" | "dll" | "win32" | "lib") && words.contains(&q)
                    })
                })
                .copied()
                .collect();
            if mine.is_empty() {
                continue;
            }
            out.extend(scan(&f.text, &mine).into_iter().map(|x| format!("{}:{x}", f.path.display())));
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: &str = "#define MAX_BTN_TYPE  16\nstatic const WORD maxCheckState[MAX_BTN_TYPE] =\n{ 0, 0 };\n";

    #[test]
    fn a_table_shorter_than_its_c_size_macro_is_a_finding() {
        let rust = "pub const MAX_BTN_TYPE: usize = 16;\n\npub static maxCheckState: [WORD; 12] = [0; 12];\n";
        let got = scan(rust, &[(Path::new("u/button.c"), C)]);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].starts_with("3: maxCheckState is [_; 12]") && got[0].contains("= 16"));
    }

    #[test]
    fn the_macro_length_a_matching_literal_or_nolint_is_clean() {
        let c = [(Path::new("u/button.c"), C)];
        for rust in [
            "pub const MAX_BTN_TYPE: usize = 16;\npub static maxCheckState: [WORD; MAX_BTN_TYPE] = [0; 16];\n",
            "pub const MAX_BTN_TYPE: usize = 16;\npub static maxCheckState: [WORD; 16] = [0; 16];\n",
            "pub const MAX_BTN_TYPE: usize = 16;\npub static maxCheckState: [WORD; 12] = [0; 12]; // nolint: table-len (why)\n",
            // No Rust value for the macro: nothing to compare.
            "pub static maxCheckState: [WORD; 12] = [0; 12];\n",
        ] {
            assert!(scan(rust, &c).is_empty(), "{rust}");
        }
    }

    #[test]
    fn a_name_the_c_declares_twice_is_skipped() {
        let c = "static const WCHAR fmt[] = { 'V',0 };\nWCHAR fmt[MAX_STRING_LEN];\n";
        let rust = "const MAX_STRING_LEN: usize = 512;\nstatic fmt: [u16; 4] = [0; 4];\n";
        assert!(scan(rust, &[(Path::new("c/main.c"), c)]).is_empty());
    }

    #[test]
    fn stems_pair_static_rs_with_static_c() {
        assert_eq!(stem(Path::new("a/static_.rs")), stem(Path::new("b/static.c")));
    }
}
