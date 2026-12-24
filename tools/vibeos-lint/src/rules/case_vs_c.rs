//! A C `case` that the Rust's numeric `match` arms left out.
//!
//! kernel32's `ConsoleControlDispatcher` matched on bare numbers, and its author had
//! CTRL_LAST_CLOSE_EVENT down as 6. It is 3; 6 is CTRL_SHUTDOWN_EVENT. No program's handlers ran
//! at shutdown, and 3 fell through to `_` (2026-12-23). Every number it did use belonged to some
//! `case`, so what gives the mistake away is the `case` with no arm.
//!
//! Per function, against the same-module C function of the same name: when the Rust has two or more
//! numeric arms, every named `case` whose value the bindgen islands know must be there, as a number
//! or by its name. One that falls into `default:`, or only breaks, is the Rust's `_`. `// nolint: case-vs-c (why)` on the reported line, the first numeric arm,
//! suppresses (a `case` that an `#ifdef` compiles out, say).
//!
//! Not seen: a `match` with fewer than two numeric arms.
use super::assign_literal_vs_c::{headers, island, number, waived, Values};
use crate::{twins, Corpus, Rule, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

pub struct CaseVsC;
const ISLANDS: &[SourceSet] = &[
    crate::catalog::SOURCES[0],
    crate::catalog::SOURCES[1],
    crate::catalog::SOURCES[2],
    SourceSet::tree("case-vs-c-islands", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".responses"])
        .with_inputs(),
];

impl Rule for CaseVsC {
    fn name(&self) -> &'static str {
        "scan_case_vs_c"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        ISLANDS
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut known = headers(c);
        for f in c.sources("case-vs-c-islands") {
            if f.path.to_string_lossy().contains("bindgen_") {
                island(&f.text, &mut known);
            }
        }
        let index = c.c_twins();
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path, index, &known)
                    .into_iter()
                    .map(move |x| format!("{}:{x}", f.path.display()))
            })
            .collect();
        out.sort();
        Ok(out)
    }
}

static SKIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(/target/|/\.responses/|bindgen_[a-z0-9_]+\.rs$|/types_[a-z0-9]+\.rs$)").unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bcase-vs-c\b").unwrap());
/// `1 | 0x2 | NAME =>`: a whole pattern that holds a number.
static ARM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:^|[{},\n])\s*(?P<pat>\|?\s*[\w:]+(?:\s*\|\s*[\w:]+)*)\s*(?:if\b[^=]*(?:==[^=]*)*)?=>",
    )
    .unwrap()
});
static ARM_NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(0x[0-9a-fA-F_]+?|\d[\d_]*?)(?:_?[iu](?:8|16|32|64|size))?$").unwrap()
});
static CASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bcase\s+\(?\s*([A-Za-z_]\w*)\s*\)?\s*:").unwrap());

/// What follows a `case` that needs no arm: more labels, then `default:` or a bare `break`.
static DEFAULTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\s*case\s[^:;{}]+:)*\s*(?:default\s*:|\{?\s*break\s*;)").unwrap()
});

fn scan(text: &str, path: &Path, index: &twins::CIndex, known: &Values) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let mut arms = BTreeSet::new();
        let mut first = None;
        for m in ARM.captures_iter(&fun.body) {
            for part in m["pat"].split('|') {
                if let Some(n) = ARM_NUMBER
                    .captures(part.trim())
                    .and_then(|n| number(&n[1], false))
                {
                    arms.insert(n & 0xFFFF_FFFF);
                    first.get_or_insert(m.name("pat").map_or(0, |p| p.start()));
                }
            }
        }
        let Some(first) = first.filter(|_| arms.len() > 1) else {
            continue;
        };
        let Some(twin) = twins::closest(path, index.get(&fun.name)) else {
            continue;
        };
        let words: BTreeSet<&str> = WORD.find_iter(&fun.body).map(|w| w.as_str()).collect();
        let mut missing = BTreeMap::new();
        let c_body = twins::blank_c(&twin.body);
        for m in CASE.captures_iter(&c_body) {
            let name = &m[1];
            if DEFAULTS.is_match(&c_body[m.get(0).map_or(0, |x| x.end())..]) {
                continue;
            }
            let Some(values) = known.get(name) else {
                continue;
            };
            let by_name = words.iter().any(|w| {
                w.strip_suffix(name)
                    .is_some_and(|p| p.is_empty() || p.ends_with('_'))
            });
            if !by_name && !values.iter().any(|v| arms.contains(&(v & 0xFFFF_FFFF))) {
                let v: Vec<_> = values.iter().map(|v| format!("{v:#x}")).collect();
                missing.insert(name.to_owned(), v.join(" or "));
            }
        }
        let line = newlines.partition_point(|&nl| nl < fun.body_start + first) + 1;
        if missing.is_empty() || waived(&lines, line, &NOLINT) {
            continue;
        }
        let missing: Vec<_> = missing.iter().map(|(n, v)| format!("{n} ({v})")).collect();
        out.push(format!(
            "{line}: case-vs-c {}: the numeric arms have none for the C's ({}:{}) case {}",
            fun.name,
            twin.path.display(),
            twin.line,
            missing.join(", ")
        ));
    }
    out
}
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[A-Za-z_]\w*\b").unwrap());

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const ISLE: &str = "pub const CTRL_IDLE_EVENT: u32 = 8;\npub const CTRL_OTHER_EVENT: u32 = 9;\npub const CTRL_C_EVENT: u32 = 0;\npub const CTRL_CLOSE_EVENT: u32 = 2;\npub const _CTRL_CTRL_LAST_CLOSE_EVENT: _CTRL = 3;\npub const CTRL_LOGOFF_EVENT: u32 = 5;\npub const CTRL_SHUTDOWN_EVENT: u32 = 6;\n";
    const C: &str = "DWORD WINAPI ConsoleControlDispatcher(IN LPVOID lpThreadParameter)\n{\n    switch (nCode)\n    {\n        case CTRL_C_EVENT: a(); break;\n        case CTRL_CLOSE_EVENT:\n        case CTRL_LOGOFF_EVENT:\n        case CTRL_SHUTDOWN_EVENT: break;\n        case CTRL_LAST_CLOSE_EVENT: b(); break;\n        case SOMETHING_UNKNOWN: c(); break;\n        case CTRL_IDLE_EVENT: break;\n        case CTRL_OTHER_EVENT:\n        default: d(); break;\n    }\n}\n";

    fn run(arms: &str) -> Vec<String> {
        let mut known = Values::new();
        island(ISLE, &mut known);
        let c = C.to_owned();
        let file = crate::SourceFile::new(PathBuf::from("dll/win32/kernel32/console.c"), c);
        let index = twins::CIndex::from_files([&file]);
        let rust = format!("unsafe fn ConsoleControlDispatcher(p: PVOID) -> u32 {{\n    match n {{\n        {arms}\n        _ => {{}}\n    }}\n}}\n");
        let path = Path::new("sdk/lib/rust/kernel32-rust/src/console.rs");
        scan(&rust, path, &index, &known)
    }

    #[test]
    fn a_case_with_no_arm_is_flagged() {
        let got = run("0 => { a(); }\n        2 | 5 => {}\n        6 => { b(); }");
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].starts_with("3: ") && got[0].ends_with("case CTRL_LAST_CLOSE_EVENT (0x3)"));
    }

    #[test]
    fn every_case_by_number_or_name_passes() {
        for ok in [
            "0 => { a(); }\n        2 | 0x5u32 | 6 => {}\n        3 => { b(); }",
            "0 => { a(); }\n        2 | 5 | 6 => {}\n        _CTRL_CTRL_LAST_CLOSE_EVENT => { b(); }",
            "CTRL_C_EVENT => { a(); }\n        _x => {}", // no numbers: names are the compiler's to check
            "0 => { a(); } // nolint: case-vs-c (why)\n        2 | 5 | 6 => {}",
        ] {
            assert!(run(ok).is_empty(), "{ok}: {:?}", run(ok));
        }
    }
}
