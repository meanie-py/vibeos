//! `#[cfg(any())]` compiles its item out for good, silently: every one says why, and a gated
//! match arm must be a case the C leaves out too.
//!
//! mstask's DllMain lost DLL_PROCESS_ATTACH this way. The C has a DLL_WINE_PREATTACH case under
//! `#ifndef __REACTOS__`; the port step gated that arm off, then dropped it and left the gate,
//! which applied to the next arm. hInst was never set and the task scheduler class never
//! registered. (rustconv's port.py now drops both, and refuses what this rule reports.)
use crate::{twins, Corpus, Rule, SourceSet};
use regex::Regex;
use std::sync::LazyLock;

pub struct DeadGateVsC;
const INPUTS: &[SourceSet] = &[SourceSet::tree(
    "dead-gate",
    &["sdk/lib/rust"],
    &["rs"],
    &[],
)];
const NOLINT: &str = "nolint: dead-gate-vs-c";

static GATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"#!?\[\s*cfg\s*\(\s*any\s*\(\s*\)\s*\)\s*\]").unwrap());
/// What a reason has to name: a C conditional, or that the code is dead or owned elsewhere.
static REASON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)#\s*(?:if|else|elif)|\b__REACTOS__\b|\bHAVE_\w+|\bdead\b|\bnever\b|\bnot compiled\b|\bexcluded\b|\bowner|\bCMakeLists\b|cfg\(any\(\)\)",
    )
    .unwrap()
});
static ATTRS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:#\[[^\]]*\]\s*)*").unwrap());
static ARM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\|?\s*((?:\w+::)*\w+(?:\s*\|\s*(?:\w+::)*\w+)*)\s*=>").unwrap());
static DIRECTIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b(.*)$").unwrap()
});
static REACTOS_TEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(!?)\s*defined\s*(?:\(\s*__REACTOS__\s*\)|\s__REACTOS__)\s*$").unwrap()
});

/// Whether the C compiles the code at `at`: `None` when a conditional other than
/// `__REACTOS__` (which every TU defines) decides.
fn compiled(body: &str, at: usize) -> Option<bool> {
    // Per open conditional: (is this arm compiled, was an earlier arm).
    let mut open: Vec<(Option<bool>, Option<bool>)> = Vec::new();
    for m in DIRECTIVE.captures_iter(body) {
        if m.get(0).unwrap().start() >= at {
            break;
        }
        let rest = m[2].trim();
        let test = |s: &str| REACTOS_TEST.captures(s).map(|c| c[1].is_empty());
        match &m[1] {
            "ifdef" | "ifndef" => {
                let v = (rest == "__REACTOS__").then_some(&m[1] == "ifdef");
                open.push((v, v));
            }
            "if" => {
                let v = if rest == "0" { Some(false) } else { test(rest) };
                open.push((v, v));
            }
            "endif" => {
                open.pop();
            }
            kind => {
                let Some(top) = open.last_mut() else { continue };
                let own = if kind == "else" {
                    Some(true)
                } else {
                    test(rest)
                };
                *top = match (top.1, own) {
                    (Some(true), _) => (Some(false), Some(true)),
                    (Some(false), v) => (v, v),
                    (None, _) => (None, None),
                };
            }
        }
    }
    if open.iter().any(|x| x.0 == Some(false)) {
        Some(false)
    } else if open.iter().all(|x| x.0 == Some(true)) {
        Some(true)
    } else {
        None
    }
}

/// The comment on the gate's line, between the gate and its item, or directly above it.
fn has_reason(raw: &str, code: &str, start: usize, end: usize) -> bool {
    let item = end + ATTRS.find(&code[end..]).map_or(0, |m| m.end());
    let eol = raw[end..].find('\n').map_or(raw.len(), |n| end + n);
    if REASON.is_match(&raw[end..item.max(end)]) {
        return true;
    }
    // A comment after code on the same line (`#[cfg(any())] X => .., // dead`).
    if raw[end..eol].find("//").is_some_and(|c| {
        code[end + c..eol].trim().is_empty() && REASON.is_match(&raw[end + c..eol])
    }) {
        return true;
    }
    let mut above = Vec::new();
    let line = raw[..start].rfind('\n').map_or(0, |n| n + 1);
    let mut at = line;
    while at > 0 {
        let prev = raw[..at - 1].rfind('\n').map_or(0, |n| n + 1);
        let (text, bare) = (&raw[prev..at - 1], code[prev..at - 1].trim());
        // Comment lines and other attributes; code or a blank line ends the search.
        if text.trim().is_empty() || !(bare.is_empty() || bare.starts_with("#[")) {
            break;
        }
        // An earlier gate's own comment is that gate's.
        if GATE.is_match(bare) {
            break;
        }
        above.push(text);
        at = prev;
    }
    above.iter().any(|t| REASON.is_match(t))
}

fn arm_names(code: &str, end: usize) -> Vec<String> {
    let item = end + ATTRS.find(&code[end..]).map_or(0, |m| m.end());
    ARM.captures(&code[item..]).map_or(Vec::new(), |c| {
        c[1].split('|')
            .map(|p| p.trim().rsplit("::").next().unwrap().to_owned())
            .collect()
    })
}

impl Rule for DeadGateVsC {
    fn name(&self) -> &'static str {
        "scan_dead_gate_vs_c"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for f in c.sources("dead-gate") {
            let raw = &f.text;
            if f.path.extension().is_none_or(|e| e != "rs") || !raw.contains("cfg") {
                continue;
            }
            if !GATE.is_match(raw) {
                continue;
            }
            let code = twins::blank_rust(raw);
            let functions = twins::rust_functions(&code, &f.path);
            for m in GATE.find_iter(&code) {
                let line = raw[..m.start()].matches('\n').count() + 1;
                let at = format!("{}:{line}", f.path.display());
                let text = raw.lines().nth(line - 1).unwrap_or("");
                if text.contains(NOLINT) {
                    continue;
                }
                if !has_reason(raw, &code, m.start(), m.end()) {
                    out.push(format!(
                        "{at}: #[cfg(any())] without a reason; say on it or just above what \
                         keeps this code out of the C build (`// C: #ifndef __REACTOS__`)"
                    ));
                }
                let names = arm_names(&code, m.end());
                let Some(func) = twins::enclosing(&functions, m.start()) else {
                    continue;
                };
                if names.is_empty() {
                    continue;
                }
                let index = c.c_twins();
                let Some(twin) = twins::prefer(&f.path, index.get(&func.name))
                    .into_iter()
                    .find(|t| twins::same_module(&f.path, t))
                else {
                    continue;
                };
                for name in names {
                    let word = regex::escape(&name);
                    let case = Regex::new(&format!(r"\bcase\s+\(?\s*{word}\s*\)?\s*:")).unwrap();
                    let live = case
                        .find_iter(&twin.body)
                        .filter(|k| compiled(&twin.body, k.start()) == Some(true))
                        .count();
                    // Arms of the same name that do compile: the other half of an #ifdef pair.
                    let arm = Regex::new(&format!(r"\b{word}\b[^;{{}}=]*=>")).unwrap();
                    let kept = arm
                        .find_iter(&func.body)
                        .filter(|k| {
                            let before = &func.body[..k.start()];
                            !GATE
                                .find_iter(before)
                                .last()
                                .is_some_and(|g| before[g.end()..].trim().is_empty())
                        })
                        .count();
                    if live > kept {
                        out.push(format!(
                            "{at}: {} gates off `{name}`, which the C compiles ({}); the gate \
                             belongs to a case that is gone",
                            func.name,
                            twin.path.display()
                        ));
                    }
                }
            }
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SourceFile;
    use std::path::PathBuf;

    fn run(rust: &str, c: &str) -> Vec<String> {
        let corpus = Corpus::new(
            PathBuf::from("."),
            vec![
                SourceFile::new(
                    "sdk/lib/rust/mstask-rust/src/mstask/mstask_main.rs".into(),
                    rust.into(),
                ),
                SourceFile::new("dll/win32/mstask/mstask_main.c".into(), c.into()),
            ],
        );
        DeadGateVsC.run(&corpus).unwrap()
    }

    const C: &str = "BOOL DllMain(int r) {\n switch (r) {\n#ifndef __REACTOS__\n case PRE:\n  \
                     return 0;\n#endif\n case ATTACH:\n  init();\n  break;\n }\n return 1;\n}\n";

    #[test]
    fn a_gate_on_a_case_the_c_compiles_is_found_whatever_it_says() {
        let rust = "fn DllMain(r: i32) -> i32 {\n match r {\n  // C: #ifndef __REACTOS__\n  \
                    #[cfg(any())]\n  ATTACH => { init(); }\n  _ => {}\n }\n 1\n}\n";
        let got = run(rust, C);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains(":4: DllMain gates off `ATTACH`"), "{got:?}");
    }

    #[test]
    fn a_gate_on_the_excluded_case_passes_with_its_reason() {
        let rust = "fn DllMain(r: i32) -> i32 {\n match r {\n  #[cfg(any())] // C: #ifndef \
                    __REACTOS__\n  PRE => return 0,\n  ATTACH => { init(); }\n  _ => {}\n }\n 1\n}\n";
        assert!(run(rust, C).is_empty(), "{:?}", run(rust, C));
    }

    #[test]
    fn the_dead_half_of_an_ifdef_pair_passes() {
        let c = "int f(int r) {\n switch (r) {\n#ifdef __REACTOS__\n case A: return 1;\n#else\n \
                 case A: return 2;\n#endif\n }\n return 0;\n}\n";
        let rust = "fn f(r: i32) -> i32 {\n match r {\n  A => return 1,\n  #[cfg(any())] // C: \
                    #else\n  A => return 2,\n  _ => {}\n }\n 0\n}\n";
        assert!(run(rust, c).is_empty(), "{:?}", run(rust, c));
    }

    #[test]
    fn an_unjudged_conditional_needs_only_a_reason() {
        let c = "int f(int r) {\n switch (r) {\n#ifdef __arm__\n case A: return 1;\n#endif\n }\n \
                 return 0;\n}\n";
        let rust = "fn f(r: i32) -> i32 {\n match r {\n  #[cfg(any())]\n  A => return 1,\n  _ => \
                    {}\n }\n 0\n}\n";
        let got = run(rust, c);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("without a reason"), "{got:?}");
    }

    #[test]
    fn reasons_and_what_does_not_count_as_one() {
        for ok in [
            "// dead: C is #if (NTDDI_VERSION >= NTDDI_WINBLUE)\n#[cfg(any())]\nfn g() {}\n",
            "#[cfg(any())] /* C: #ifndef __REACTOS__ */\nfn g() {}\n",
            "#[cfg(any())]\n// never compiled here\n#[no_mangle]\nfn g() {}\n",
            "// #[cfg(any())] in a comment is no gate\nfn g() {}\n",
        ] {
            assert!(run(ok, "").is_empty(), "{ok}: {:?}", run(ok, ""));
        }
        for bad in [
            "#[cfg(any())]\nfn g() {}\n",
            "// Adds a number.\n#[cfg(any())]\nfn g() {}\n",
            "// dead: C is #if 0\n\n#[cfg(any())]\nfn g() {}\n",
            "fn a() {} // never called\n#[cfg(any())]\nfn g() {}\n",
        ] {
            assert_eq!(run(bad, "").len(), 1, "{bad}");
        }
    }
}
