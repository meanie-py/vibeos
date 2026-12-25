//! A bare number the Rust assigns or compares where the C twin names a constant of another value.
//!
//! `PspExitThread` sent `Type = 0x04` where the C has `Type = LPC_CLIENT_DIED`, which is 6: csrss
//! never heard that a thread had ended and kept every one of them (2026-12-23). The constant lints
//! check names; scan_call_literal_vs_c checks numbers, but only as call arguments.
//!
//! Per function, against the same-module C function of the same name: for each variable or field,
//! the values the C assigns to it (or compares it with). When every one is a number or a constant
//! whose value the bindgen islands or the headers give, and at least one is a name, a number in the Rust that is
//! none of them is a finding. A `let` is not looked at: the Rust often needs a first value the C
//! leaves out. `// nolint: assign-literal-vs-c (why)` on the line suppresses.
//!
//! Not seen: a variable the C also gives a value this can't work out, such as the result of a call.
//! That is most `Status` variables.
use crate::{twins, Corpus, Rule, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;

pub struct AssignLiteralVsC;
const ISLANDS: &[SourceSet] = &[
    crate::catalog::SOURCES[0],
    crate::catalog::SOURCES[1],
    crate::catalog::SOURCES[2],
    SourceSet::tree("assign-literal-islands", &["sdk/lib/rust"], &["rs"], &[])
        .with_pruning(&["target", ".responses"])
        .with_inputs(),
];
pub(super) type Values = HashMap<String, BTreeSet<i128>>;

impl Rule for AssignLiteralVsC {
    fn name(&self) -> &'static str {
        "scan_assign_literal_vs_c"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        ISLANDS
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let mut known = headers(c);
        for f in c.sources("assign-literal-islands") {
            let p = f.path.to_string_lossy();
            if p.contains("-sys/src/bindgen_") {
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
static ISLAND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^pub const (\w+): (\w+) = (-?\d+);").unwrap());
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bassign-literal-vs-c\b").unwrap());
/// `field = 0x04 as T;`, with what is in front of the name.
static RS_SET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(?P<pre>\blet\s+(?:mut\s+)?(?:\w+\s*:\s*)?)?\b(?P<name>[A-Za-z_]\w*)\s*=\s*(?P<num>-?\s*(?:0x[0-9a-fA-F_]+|\d[\d_]*))(?:_?[iu](?:8|16|32|64|128|size))?(?:\s+as\s+[\w:]+)*\s*;").unwrap()
});
static RS_CMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?P<name>[A-Za-z_]\w*)(?:\(\))?(?:\s+as\s+[\w:]+)*\s*[=!]=\s*(?P<num>-?\s*(?:0x[0-9a-fA-F_]+|\d[\d_]*))(?:_?[iu](?:8|16|32|64|128|size))?\b").unwrap()
});
static C_SET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?P<name>[A-Za-z_]\w*)\s*=\s*(?P<val>[^=;,][^;,]*)[;,]").unwrap()
});
static C_CMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?P<name>[A-Za-z_]\w*)\s*[=!]=\s*(?P<val>(?:\(\s*[A-Z_]+\s*\)\s*)?-?\w+(?P<post>\s*(?:->|[.(\[+*/|&<>-]))?)").unwrap()
});
static C_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\(*\s*(?:\(\s*[A-Za-z_]\w*\s*\)\s*)?(?P<v>-?\s*(?:0[xX][0-9a-fA-F]+|\d+)[uUlL]*|[A-Za-z_]\w*)\s*\)*$",
    )
    .unwrap()
});

/// The headers' constants, `CTL_CODE` ones too: bindgen leaves many of those out.
pub(super) fn headers(c: &Corpus) -> Values {
    let all = crate::catalog::catalog(c).into_iter();
    all.map(|(name, v)| (name, BTreeSet::from([v]))).collect()
}

/// A name in either language: `file_info` and `FileInfo` are one.
pub(super) fn plain(name: &str) -> String {
    name.replace('_', "").to_ascii_lowercase()
}

/// The islands' plain constants, and an enum member without bindgen's type prefix.
pub(super) fn island(text: &str, known: &mut Values) {
    for m in ISLAND.captures_iter(text) {
        let Ok(value) = m[3].parse::<i128>() else {
            continue;
        };
        let (name, ty) = (&m[1], &m[2]);
        known.entry(name.to_owned()).or_default().insert(value);
        if let Some(member) = name.strip_prefix(&format!("{ty}_")) {
            known.entry(member.to_owned()).or_default().insert(value);
        }
    }
}

pub(super) fn number(raw: &str, c: bool) -> Option<i128> {
    let text: String = raw
        .chars()
        .filter(|ch| !ch.is_whitespace() && *ch != '_')
        .collect();
    let (sign, text) = text.strip_prefix('-').map_or((1, &*text), |t| (-1, t));
    let text = text.trim_end_matches(['u', 'U', 'l', 'L']);
    let value = if let Some(hex) = text.strip_prefix("0x").or(text.strip_prefix("0X")) {
        i128::from_str_radix(hex, 16)
    } else if c && text.len() > 1 && text.starts_with('0') {
        i128::from_str_radix(text, 8)
    } else {
        text.parse()
    };
    value.ok().map(|v| sign * v)
}

/// What the C gives one name: its values, and the constants among them.
#[derive(Default)]
struct Given {
    values: BTreeSet<i128>,
    names: BTreeSet<String>,
    unknown: bool,
}

fn given(body: &str, re: &Regex, known: &Values) -> BTreeMap<String, Given> {
    let mut out: BTreeMap<String, Given> = BTreeMap::new();
    for m in re.captures_iter(body) {
        let entry = out.entry(plain(&m["name"])).or_default();
        let value = C_VALUE.captures(m["val"].trim());
        match value.as_ref().map(|v| &v["v"]) {
            Some(v) if v.starts_with(|c: char| c.is_ascii_digit() || c == '-') => {
                match number(v, true) {
                    Some(n) => drop(entry.values.insert(n)),
                    None => entry.unknown = true,
                }
            }
            Some("TRUE") => drop(entry.values.insert(1)),
            Some("FALSE" | "NULL") => drop(entry.values.insert(0)),
            Some(v) => match known.get(v) {
                Some(values) => {
                    entry.values.extend(values);
                    entry.names.insert(v.to_owned());
                }
                None => entry.unknown = true,
            },
            None => entry.unknown = true,
        }
    }
    out
}

/// A waiver on the line, or where rustfmt moves one that follows `{`: on a line of its own before
/// the next code.
pub(super) fn waived(lines: &[&str], line: usize, nolint: &Regex) -> bool {
    let rest = lines.get(line..).unwrap_or_default().iter();
    let comments = rest.map(|l| l.trim()).take_while(|l| {
        l.starts_with("//") || *l == "{" || (l.starts_with("/*") && l.ends_with("*/"))
    });
    lines.get(line - 1).is_some_and(|l| nolint.is_match(l))
        || comments.into_iter().any(|l| nolint.is_match(l))
}

/// Equal as the field stores them: `-1` is `0xFFFFFFFF`, and `0xFFFF` in a 16-bit field.
fn same(a: i128, b: i128) -> bool {
    let narrow = |bits: u32| (a - b).rem_euclid(1 << bits) == 0;
    narrow(32) || ((a < 0 || b < 0) && (narrow(16) || narrow(8)))
}

fn scan(text: &str, path: &Path, index: &twins::CIndex, known: &Values) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        let Some(twin) = twins::closest(path, index.get(&fun.name)) else {
            continue;
        };
        let c_body = twins::blank_c(&twin.body);
        for (rust_re, c_re, verb) in [
            (&RS_SET, &C_SET, "assigns"),
            (&RS_CMP, &C_CMP, "compares with"),
        ] {
            let mut given_here = None;
            for m in rust_re.captures_iter(&fun.body) {
                if m.name("pre").is_some() {
                    continue;
                }
                let Some(n) = number(&m["num"], false) else {
                    continue;
                };
                // `x == 0` is the Rust spelling of C's `!x`.
                if n == 0 && verb != "assigns" {
                    continue;
                }
                let given = given_here.get_or_insert_with(|| given(&c_body, c_re, known));
                let Some(c) = given.get(&plain(&m["name"])) else {
                    continue;
                };
                if c.unknown || c.names.is_empty() || c.values.iter().any(|v| same(*v, n)) {
                    continue;
                }
                let at = fun.body_start + m.name("name").map_or(0, |x| x.start());
                let line = newlines.partition_point(|&nl| nl < at) + 1;
                if waived(&lines, line, &NOLINT) {
                    continue;
                }
                let names: Vec<_> = c
                    .names
                    .iter()
                    .map(|name| {
                        let v: Vec<_> = known[name].iter().map(i128::to_string).collect();
                        format!("{name} ({})", v.join(" or "))
                    })
                    .collect();
                out.push(format!(
                    "{line}: assign-literal-vs-c {}: Rust {verb} {} {} where the C ({}:{}) has {}",
                    fun.name,
                    &m["name"],
                    m["num"].trim(),
                    twin.path.display(),
                    twin.line,
                    names.join(", ")
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const ISLE: &str = "pub const _LPC_TYPE_LPC_LOST_REPLY: _LPC_TYPE = 4;\npub const _LPC_TYPE_LPC_CLIENT_DIED: _LPC_TYPE = 6;\npub const PAGE_NOACCESS: u32 = 1;\npub const ALL_ONES: i32 = -1;\n";
    const C: &str = "VOID NTAPI PspExitThread(IN NTSTATUS ExitStatus)\n{\n    Msg.h.u2.s2.Type = LPC_CLIENT_DIED;\n    Info.Protect = Known;\n    Mask = ALL_ONES;\n    if (Kind == LPC_CLIENT_DIED) Count = 3;\n}\n";

    fn run(rust_body: &str) -> Vec<String> {
        let mut known = Values::new();
        island(ISLE, &mut known);
        let file = crate::SourceFile::new(PathBuf::from("ntoskrnl/ps/kill.c"), C.into());
        let index = twins::CIndex::from_files([&file]);
        let rust =
            format!("unsafe fn PspExitThread(exit_status: NTSTATUS) {{\n    {rust_body}\n}}\n");
        scan(
            &rust,
            Path::new("sdk/lib/rust/ps-rust/src/kill.rs"),
            &index,
            &known,
        )
    }

    #[test]
    fn a_number_that_is_another_constant_is_flagged() {
        let got = run("(*m).h.u2.s2.Type = 0x04;");
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].starts_with("2: ") && got[0].ends_with("has LPC_CLIENT_DIED (6)"));
        assert_eq!(run("if kind == 4 { x(); }").len(), 1); // snake case
        let got = run("if (*m).Kind as u32 == 4 { x(); }");
        assert_eq!(got.len(), 1, "{got:?}");
    }

    #[test]
    fn the_right_value_or_its_name_passes() {
        for ok in [
            "(*m).h.u2.s2.Type = 0x06 as CSHORT;",
            "(*m).h.u2.s2.Type = _LPC_TYPE_LPC_CLIENT_DIED as CSHORT;",
            "Mask = 0xFFFFFFFF;",
            "Mask = 0xFFFF;",
            "if Kind == 6 { x(); }",
        ] {
            assert!(run(ok).is_empty(), "{ok}");
        }
    }

    #[test]
    fn what_the_c_does_not_settle_passes() {
        for ok in [
            "Info.Protect = 7;",         // the C assigns a variable
            "Count = 4;",                // the C names no constant
            "let mut Type = 0;",         // a first value
            "let mut msg_type: Type = 0;",
            "if Kind == 0 { x(); }",     // C's `!Kind`
            "Type = 4; // nolint: assign-literal-vs-c (why)",
            "if Kind == 4\n    /* other */\n    {\n        // nolint: assign-literal-vs-c (why)\n        x(); }",
        ] {
            assert!(run(ok).is_empty(), "{ok}");
        }
        // A waiver further down is for something else.
        let far =
            "if Kind == 4 {\n        x();\n        // nolint: assign-literal-vs-c (why)\n    }";
        assert_eq!(run(far).len(), 1);
    }
}
