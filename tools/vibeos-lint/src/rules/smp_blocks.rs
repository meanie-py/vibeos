//! A `CONFIG_SMP` block of the C that the Rust doesn't have.
//!
//! `scan_cfg_vs_c` starts from a `#[cfg]` in the Rust and asks whether the C draws the same line. A
//! block that was never translated has no cfg, so nothing looked: the two in ke/dpc.c that send a
//! timer's DPC to the CPU it names were missing from February to December 2026, and every one ran
//! where the timer had expired. This rule starts from the C.
//!
//! Each `#if` chain that asks about CONFIG_SMP belongs to the function around it, or, outside one,
//! to the functions, variables and macros defined in it. A chain with nothing to translate (local
//! variables, prototypes, ASSERTs) doesn't count. Each Rust definition of that name in a crate with
//! the `smp` feature has to carry as many `feature = "smp"` cfgs (either polarity) as the C has chains,
//! on the item or in it. Each of several definitions, say one per arch, is asked by itself. A
//! definition that only forwards (to `X_body`, `X_impl`, or an `X` elsewhere) is judged by its target.
//!
//! A difference on purpose stands in tools/smp_block_exceptions.txt, and the reason names the place
//! where the Rust does it instead. A row there that fits nothing any more is a finding too.
//! A reason that opens `via some_helper` is checked: the function calls it, and it has an smp cfg. What is
//! really missing stays in the baseline until it is done.
//!
//! Green does not mean the same as the C. The rule counts blocks, it doesn't read them:
//! KeSetSystemAffinityThread has its block, and calls KeFindNextRightSetAffinity in it where the C calls
//! KiFindIdealProcessor. A cfg about something else counts as well. Nor does it read the i386 kernel's
//! own files, which retire with it, or `.S` files, which the build assembles as they are.
use crate::{twins, Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub struct SmpBlocks;
const EXCEPTIONS: &str = "tools/smp_block_exceptions.txt";

static PP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b((?:[^\n]*\\\n)*[^\n]*)").unwrap());
static ASKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bCONFIG_SMP\b").unwrap());
static DATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[A-Za-z_][\w \t\*]*?\b(\w+)[ \t]*(?:\[[^\]\n]*\][ \t]*)*(?:=[^=]|;)").unwrap());
static MACRO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[ \t]*#[ \t]*define[ \t]+(\w+)").unwrap());
static CFG_SMP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\b(?:cfg|cfg_attr)!?\s*\([^\]\n;{]*?feature\s*=\s*"smp""#).unwrap());
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:static(?:[ \t]+mut)?|const|macro_rules!)[ \t]+(\w+)").unwrap()
});

static X86_MOD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"#\[cfg\(target_arch = "x86"\)\]\s*(?:pub(?:\([^)]*\))? )?mod \w+ \{"#).unwrap());

/// One `#if` chain about CONFIG_SMP: where it opens and ends, and how many `#else`/`#elif` arms.
#[derive(Debug, PartialEq)]
struct Chain {
    open: usize,
    end: usize,
    alternatives: usize,
}
fn chains(text: &str) -> Vec<Chain> {
    let mut stack: Vec<(usize, bool, usize)> = vec![];
    let mut out = vec![];
    for m in PP.captures_iter(text) {
        let whole = m.get(0).unwrap();
        let asks = ASKS.is_match(&m[2]);
        match &m[1] {
            "else" => stack.iter_mut().last().into_iter().for_each(|s| s.2 += 1),
            "elif" => stack.iter_mut().last().into_iter().for_each(|s| {
                s.1 |= asks;
                s.2 += 1
            }),
            "endif" => {
                if let Some((open, true, alternatives)) = stack.pop() {
                    out.push(Chain { open, end: whole.end(), alternatives });
                }
            }
            _ => stack.push((whole.start(), asks, 0)),
        }
    }
    out.sort_by_key(|c| c.open);
    out
}

/// The functions of a piece of C, also those in an `#else` arm: the index of twins reads the first arm of
/// each chain only, because braces often balance per arm. What `#if 0` hides stays hidden.
fn functions(blanked: &str, at: usize, path: &Path) -> Vec<twins::Function> {
    let first = twins::blank_c_first_branch(blanked);
    let names = twins::defined_names(&first).into_iter().collect();
    let mut out = twins::c_functions(&first, path, &names);
    let inside = |out: &[twins::Function], x: usize| twins::enclosing(out, x).is_some();
    let (mut depth, mut later) = (0usize, None::<usize>);
    let mut arms = vec![];
    for m in PP.captures_iter(blanked) {
        let whole = m.get(0).unwrap();
        match &m[1] {
            "if" | "ifdef" | "ifndef" => depth += 1,
            kind => {
                if depth == 1 {
                    if let Some(from) = later.take() {
                        arms.push(from..whole.start());
                    }
                    if kind != "endif" && !inside(&out, whole.start()) {
                        later = Some(whole.end());
                    }
                }
                if kind == "endif" {
                    depth = depth.saturating_sub(1);
                }
            }
        }
    }
    for a in arms {
        out.extend(functions(&blanked[a.clone()], a.start, path));
    }
    out.iter_mut().for_each(|f| f.body_start += at);
    out
}
/// Does an arm hold anything that the Rust would have to do?
fn does_something(piece: &str, inside: bool) -> bool {
    let code: String = piece.lines().filter(|l| !l.trim_start().starts_with('#') || (!inside && MACRO.is_match(l))).collect::<Vec<_>>().join("\n");
    if !inside {
        return code.contains('{') || MACRO.is_match(&code) || DATA.captures_iter(&code).any(|m| !m[0].starts_with("extern"));
    }
    !IDLE.replace_all(&code, "").trim().is_empty()
}
/// Declarations without a value, checks and prints, as whole statements.
static IDLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:(?:ASSERT\w*|UNREFERENCED_PARAMETER|DPRINT1?)\s*\([^;]*\)|(?:const[ \t]+)?[A-Z]\w*(?:[ \t]*\*)*[ \t]+\*?\w+(?:[ \t]*,[ \t]*\*?\w+)*)[ \t]*;").unwrap()
});

/// What the C asks for: a name, its file, and the chains that belong to it.
#[derive(Debug)]
struct Asked {
    name: String,
    file: PathBuf,
    lines: Vec<usize>,
    alternatives: usize,
}
fn asked(path: &Path, raw: &str) -> Vec<Asked> {
    if !raw.contains("CONFIG_SMP") {
        return vec![];
    }
    let text = without_if_0(&twins::blank_c(raw));
    let functions = functions(&text, 0, path);
    let mut by_name: BTreeMap<String, Asked> = BTreeMap::new();
    for c in chains(&text) {
        let line = text[..c.open].matches('\n').count() + 1;
        let piece = &text[c.open..c.end];
        let around = twins::enclosing(&functions, c.open);
        if !does_something(piece, around.is_some()) {
            continue;
        }
        let owners: BTreeSet<String> = around.map_or_else(|| defined(piece, path), |f| [f.name.clone()].into());
        // Something without a name still has to be looked at once.
        let owners = if owners.is_empty() { ["(file)".to_owned()].into() } else { owners };
        for name in owners {
            let a = by_name.entry(name.clone()).or_insert_with(|| Asked { name, file: path.to_owned(), lines: vec![], alternatives: 0 });
            a.lines.push(line);
            a.alternatives += c.alternatives;
        }
    }
    by_name.into_values().collect()
}
/// `#if 0` .. `#endif` (or its `#else`) blanked.
fn without_if_0(text: &str) -> String {
    let mut out = text.as_bytes().to_vec();
    let mut stack: Vec<Option<usize>> = vec![];
    for m in PP.captures_iter(text) {
        let whole = m.get(0).unwrap();
        match &m[1] {
            "if" | "ifdef" | "ifndef" => stack.push((&m[1] == "if" && m[2].trim() == "0").then_some(whole.end())),
            kind => {
                if let Some(from) = stack.last_mut().and_then(Option::take) {
                    out[from..whole.start()].iter_mut().filter(|b| **b != b'\n').for_each(|b| *b = b' ');
                }
                if kind == "endif" {
                    stack.pop();
                }
            }
        }
    }
    String::from_utf8(out).expect("whole characters blanked")
}
/// The functions, variables and macros a piece of C outside any function defines, in any arm.
fn defined(piece: &str, path: &Path) -> BTreeSet<String> {
    let mut arms = vec![String::new()];
    for line in piece.split_inclusive('\n') {
        if PP.is_match(line) {
            arms.push(String::new());
        }
        arms.last_mut().unwrap().push_str(line);
    }
    let mut out = BTreeSet::new();
    for arm in arms {
        let own = |m: &regex::Captures| !m[0].starts_with("extern");
        let names: std::collections::HashSet<_> = twins::defined_names(&arm).into_iter().collect();
        let functions = twins::c_functions(&arm, path, &names);
        let outside = |at: usize| twins::enclosing(&functions, at).is_none();
        out.extend(functions.iter().map(|f| f.name.clone()));
        out.extend(MACRO.captures_iter(&arm).map(|m| m[1].to_owned()));
        out.extend(DATA.captures_iter(&arm).filter(|m| own(m) && outside(m.get(0).unwrap().start())).map(|m| m[1].to_owned()));
    }
    out
}

/// A Rust item, and how many cfgs about smp stand on it and in it.
#[derive(Debug)]
struct Item {
    file: PathBuf,
    line: usize,
    cfgs: usize,
    /// The function a forwarder hands everything to (`KiRetireDpcList` -> `KiRetireDpcList_body`).
    to: Option<String>,
    calls: BTreeSet<String>,
}
static CALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b([A-Za-z_]\w*)\s*\(").unwrap());
/// Where a body goes that has nothing but `let`s of opaque_ptr and one call: no control flow, no assignment.
fn forwards(name: &str, body: &str) -> Option<String> {
    let inner = body.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut stmts: Vec<&str> = inner.split(';').map(str::trim).filter(|s| !s.is_empty()).collect();
    let last = stmts.pop()?;
    if !stmts.iter().all(|s| s.starts_with("let ") && s.contains("opaque_ptr(")) || last.contains(['{', '=']) {
        return None;
    }
    CALL.captures(last).map(|c| c[1].to_owned()).filter(|to| belongs(name, to))
}
/// `X_body`, `X_impl`, `XImpl`, `X_inner`, or an `X` elsewhere (the inline in ntkrnl-sys). Any other callee
/// with an smp cfg of its own says nothing about this function's block.
fn belongs(name: &str, to: &str) -> bool {
    let rest = to.strip_prefix("_rs_").unwrap_or(to).strip_prefix(name).map(|r| r.trim_start_matches('_').to_lowercase());
    matches!(rest.as_deref(), Some("" | "body" | "impl" | "inner"))
}
fn items(path: &Path, raw: &str, wanted: &dyn Fn(&str) -> bool) -> Vec<(String, Item)> {
    let blank = twins::blank_rust(raw);
    // The attribute's string is blanked with the others, so it is found in the text itself and must start in code.
    let cfgs: Vec<usize> =
        CFG_SMP.find_iter(raw).map(|m| m.start()).filter(|&at| blank.as_bytes()[at] == raw.as_bytes()[at]).collect();
    // What only the retiring i386 kernel has, or an arch folder's stand-in for the other arches.
    let arm64 = path.components().any(|c| c.as_os_str() == "arm64");
    let elsewhere = |attributes: &str| {
        attributes.contains("#[cfg(target_arch = \"x86\")]") || (arm64 && attributes.contains("#[cfg(not(target_arch = \"aarch64\"))]"))
    };
    let i386: Vec<std::ops::Range<usize>> = X86_MOD
        .find_iter(raw)
        .filter(|m| blank.as_bytes()[m.start()] == b'#')
        .filter_map(|m| Some(m.start()..twins::match_brace(&blank, m.end() - 1)?))
        .collect();
    let mut spans: Vec<(String, usize, usize, Option<String>, BTreeSet<String>)> = vec![];
    for f in twins::rust_functions(&blank, path) {
        if wanted(&f.name) {
            let at = blank[..f.body_start].rfind(&format!("fn {}", f.name)).unwrap_or(f.body_start);
            let to = forwards(&f.name, &f.body);
            let calls = CALL.captures_iter(&f.body).map(|c| c[1].to_owned()).collect();
            spans.push((f.name, at, f.body_start + f.body.len(), to, calls));
        }
    }
    for m in ITEM.captures_iter(&blank) {
        if wanted(&m[1]) {
            let at = m.get(0).unwrap().start();
            spans.push((m[1].to_owned(), at, at + blank[at..].find([';', '}']).unwrap_or(blank.len() - at), None, BTreeSet::new()));
        }
    }
    spans
        .into_iter()
        .filter_map(|(name, at, end, to, calls)| {
            // The attributes above belong to the item: from the end of the one before it.
            let from = blank[..at].rfind([';', '}', '{']).map_or(0, |i| i + 1);
            if elsewhere(&raw[from..at]) || i386.iter().any(|m| m.contains(&at)) {
                return None;
            }
            let cfgs = cfgs.iter().filter(|&&c| from <= c && c < end).count();
            Some((name, Item { file: path.to_owned(), line: raw[..at].matches('\n').count() + 1, cfgs, to, calls }))
        })
        .collect()
}

/// The cfgs of an item, or of what it forwards to. Of several functions with that name the best
/// one in the same file counts, else the best anywhere (`KiAcquireThreadLock` in shim_exports.rs
/// forwards to the one in ntkrnl-sys, by a path).
fn cfgs(have: &HashMap<String, Vec<Item>>, i: &Item, depth: usize) -> usize {
    i.cfgs.max(targets(have, i, depth).into_iter().map(|t| cfgs(have, t, depth + 1)).max().unwrap_or(0))
}
fn targets<'a>(have: &'a HashMap<String, Vec<Item>>, i: &Item, depth: usize) -> Vec<&'a Item> {
    let all = i.to.as_ref().filter(|_| depth < 3).and_then(|t| have.get(t));
    let all: Vec<&Item> = all.into_iter().flatten().filter(|t| (&t.file, t.line) != (&i.file, i.line)).collect();
    let same: Vec<&Item> = all.iter().copied().filter(|t| t.file == i.file).collect();
    if same.is_empty() { all } else { same }
}
/// A reason that opens `via helper` is checked: the item, or what it forwards to, calls that helper, and
/// the helper has an smp cfg.
fn via_holds(have: &HashMap<String, Vec<Item>>, i: &Item, reason: &str) -> bool {
    let Some(helper) = reason.strip_prefix("via ").and_then(|r| r.split([' ', ',', ':']).next()) else { return true };
    fn calls(have: &HashMap<String, Vec<Item>>, i: &Item, helper: &str, depth: usize) -> bool {
        i.calls.contains(helper) || targets(have, i, depth).into_iter().any(|t| calls(have, t, helper, depth + 1))
    }
    have.get(helper).is_some_and(|h| h.iter().any(|h| h.cfgs > 0)) && calls(have, i, helper, 0)
}

/// `C file | name | Rust file, or - | reason` rows.
type Row = (String, String, String);
fn exceptions(text: &str) -> Result<BTreeMap<Row, String>, String> {
    let mut out = BTreeMap::new();
    for (n, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        let parts: Vec<_> = l.splitn(4, '|').map(str::trim).collect();
        let [c, name, rust, reason] = parts[..] else {
            return Err(format!("{EXCEPTIONS}:{}: not `C file | name | Rust file, or - | reason`", n + 1));
        };
        if reason.is_empty() || out.insert((c.to_owned(), name.to_owned(), rust.to_owned()), reason.to_owned()).is_some() {
            return Err(format!("{EXCEPTIONS}:{}: no reason, or a second row for the same name", n + 1));
        }
    }
    Ok(out)
}

impl Rule for SmpBlocks {
    fn name(&self) -> &'static str {
        "scan_smp_blocks"
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        const SETS: &[SourceSet] = &[
            SourceSet::tree("smp-blocks-c", &["ntoskrnl", "hal"], &["c", "h"], &[]),
            SourceSet::tree("smp-blocks-toml", &["sdk/lib/rust"], &[], &["Cargo.toml"]),
        ];
        SETS
    }
    fn extra_files(&self) -> &'static [&'static str] {
        &[EXCEPTIONS]
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let wants: Vec<Asked> = c
            .sources("smp-blocks-c")
            .filter(|f| f.path.extension().is_some_and(|e| e == "c" || e == "h"))
            .filter(|f| !f.path.components().any(|p| p.as_os_str() == "i386"))
            .flat_map(|f| asked(&f.path, &f.text))
            .collect();
        // The crates that know the feature, and those that hold the same module.
        let smp: BTreeSet<String> = c
            .sources("smp-blocks-toml")
            .filter(|f| f.path.ends_with("Cargo.toml") && f.text.lines().any(|l| l.trim_start().starts_with("smp") && l.contains('=')))
            .map(|f| twins::crate_of(&f.path))
            .collect();
        let mut have: HashMap<String, Vec<Item>> = HashMap::new();
        for f in c.rust_files().filter(|f| smp.contains(&twins::crate_of(&f.path)) && !f.path.to_string_lossy().contains("bindgen")) {
            // Every function: a wanted one may forward to any of them.
            for (name, item) in items(&f.path, &f.text, &|_| true) {
                have.entry(name).or_default().push(item);
            }
        }
        let list = c.files.iter().find(|f| f.path == Path::new(EXCEPTIONS)).map_or("", |f| f.text.as_str());
        let list = exceptions(list)?;
        let mut used: BTreeSet<Row> = BTreeSet::new();
        let mut out = vec![];
        for a in wants {
            let need = a.lines.len();
            // Each line with its file: the baseline ignores the number of a `file:line` only.
            let c_at = a.lines.iter().map(|l| format!("{}:{l}", a.file.display())).collect::<Vec<_>>().join(", ");
            let mut report = |rust: String, line: String, item: Option<&Item>| {
                match list.get(&(a.file.display().to_string(), a.name.clone(), rust.clone())) {
                    None => out.push(line),
                    Some(reason) if item.is_some_and(|i| !via_holds(&have, i, reason)) => {
                        out.push(format!("{line}, and {EXCEPTIONS} is wrong: not `{reason}`"));
                    }
                    Some(_) => {}
                }
                used.insert((a.file.display().to_string(), a.name.clone(), rust));
            };
            match have.get(&a.name) {
                None => report("-".into(), format!("{c_at}: smp-block {}: no Rust item of that name in a crate with the smp feature", a.name), None),
                Some(items) => {
                    for i in items {
                        let has = cfgs(&have, i, 0);
                        if has < need {
                            let file = i.file.display().to_string();
                            let line = format!("{file}:{}: smp-block {}: {need} CONFIG_SMP in the C ({c_at}), {has} smp cfg here", i.line, a.name);
                            report(file, line, Some(i));
                        }
                    }
                }
            }
        }
        for (c, name, rust) in list.keys().filter(|k| !used.contains(*k)) {
            out.push(format!("{EXCEPTIONS}: smp-block stale row: {c} | {name} | {rust}"));
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: &str = "ntoskrnl/ke/dpc.c";
    const R: &str = "sdk/lib/rust/ntoskrnl-rust/src/ke/dpc.rs";
    fn run(files: &[(&str, &str)]) -> Vec<String> {
        let mut all = vec![crate::SourceFile::new("sdk/lib/rust/ntoskrnl-rust/Cargo.toml".into(), "[features]\nsmp = []\n".into())];
        all.extend(files.iter().map(|(p, t)| crate::SourceFile::new((*p).into(), (*t).into())));
        SmpBlocks.run(&Corpus::new(PathBuf::from("."), all)).unwrap()
    }
    const ONE: &str = "VOID\nKiT(IN PKDPC Dpc)\n{\n    Before();\n#ifdef CONFIG_SMP\n    Send(Dpc);\n#endif\n}\n";

    #[test]
    fn a_block_nobody_translated_is_found() {
        let got = run(&[(C, ONE), (R, "pub unsafe extern \"C\" fn KiT(Dpc: PKDPC) {\n    Before();\n}\n")]);
        assert_eq!(got, [format!("{R}:1: smp-block KiT: 1 CONFIG_SMP in the C ({C}:5), 0 smp cfg here")]);
        // In the body, on the item, either way round; not in a comment or a string.
        for good in [
            "fn KiT(Dpc: PKDPC) {\n    #[cfg(feature = \"smp\")]\n    Send(Dpc);\n}\n",
            "#[cfg(not(feature = \"smp\"))]\nfn KiT(Dpc: PKDPC) {}\n",
            "fn KiT(Dpc: PKDPC) { if cfg!(feature = \"smp\") { Send(Dpc) } }\n",
        ] {
            assert!(run(&[(C, ONE), (R, good)]).is_empty(), "{good}");
        }
        assert_eq!(run(&[(C, ONE), (R, "fn KiT(Dpc: PKDPC) {\n    // #[cfg(feature = \"smp\")]\n}\n")]).len(), 1);
        assert!(run(&[(C, ONE)])[0].contains("no Rust item of that name"));
    }
    #[test]
    fn each_definition_answers_and_a_forwarder_is_followed() {
        let split = "#[cfg(target_arch = \"x86\")]\npub fn KiT(Dpc: PKDPC) { KiT_body(Dpc) }\n#[cfg(target_arch = \"aarch64\")]\npub fn KiT(Dpc: PKDPC) { KiT_body(Dpc) }\n#[cfg(target_arch = \"x86_64\")]\npub fn KiT(Dpc: PKDPC) {\n    let Dpc = opaque_ptr(Dpc);\n    KiT_body(Dpc)\n}\n";
        let empty = format!("{split}fn KiT_body(Dpc: PKDPC) {{ Before(); }}\n");
        assert_eq!(run(&[(C, ONE), (R, &empty)]).len(), 2, "arm64 and amd64; the i386 kernel retires");
        let done = format!("{split}fn KiT_body(Dpc: PKDPC) {{\n    #[cfg(feature = \"smp\")]\n    Send(Dpc);\n}}\n");
        assert!(run(&[(C, ONE), (R, &done)]).is_empty());
        // Calling something else that has such a block is no answer.
        let other = "pub fn KiT(Dpc: PKDPC) { KiOther(Dpc) }\nfn KiOther(Dpc: PKDPC) {\n    #[cfg(feature = \"smp\")]\n    Send(Dpc);\n}\n";
        assert_eq!(run(&[(C, ONE), (R, other)]).len(), 1);
    }
    #[test]
    fn blocks_are_counted() {
        let two = "VOID KiT(IN PKDPC Dpc)\n{\n#ifdef CONFIG_SMP\n    Lock();\n#endif\n    Work();\n#ifdef CONFIG_SMP\n    Unlock();\n#endif\n}\n";
        let got = run(&[(C, two), (R, "fn KiT(Dpc: PKDPC) {\n    #[cfg(feature = \"smp\")]\n    Lock();\n    Work();\n}\n")]);
        assert_eq!(got.len(), 1);
        assert!(got[0].contains("2 CONFIG_SMP") && got[0].contains("1 smp cfg"), "{got:?}");
        // Lines added above it are not a new finding.
        let moved = run(&[(C, &format!("\n\n{two}")), (R, "fn KiT(Dpc: PKDPC) {\n    #[cfg(feature = \"smp\")]\n    Lock();\n    Work();\n}\n")]);
        assert_ne!(got, moved);
        assert_eq!(crate::verdict::finding_key(&got[0]), crate::verdict::finding_key(&moved[0]));
    }
    #[test]
    fn a_block_with_nothing_to_do_does_not_count() {
        let idle = "VOID KiT(IN PKDPC Dpc)\n{\n    ULONG a;\n#ifdef CONFIG_SMP\n    KIRQL OldIrql;\n    PKPRCB Prcb, *Other;\n#endif\n#if defined(CONFIG_SMP)\n    /* checked */\n    ASSERT(Dpc != NULL);\n#endif\n}\n#ifdef CONFIG_SMP\nVOID NTAPI KiOnlyDeclared(IN ULONG Number);\nextern ULONG KeMaximum;\n#endif\n#if 0\nVOID KiDead(VOID)\n{\n#ifdef CONFIG_SMP\n    Send(0);\n#endif\n}\n#endif\n";
        assert_eq!(run(&[(C, idle), (R, "fn KiT(Dpc: PKDPC) {}\n")]), Vec::<String>::new());
        // A return, a call with a value and an assignment are something.
        for code in ["return Wait();", "KIRQL OldIrql = Raise();", "Count++;"] {
            let c = format!("VOID KiT(IN PKDPC Dpc)\n{{\n#ifdef CONFIG_SMP\n    {code}\n#endif\n}}\n");
            assert_eq!(run(&[(C, &c), (R, "fn KiT(Dpc: PKDPC) {}\n")]).len(), 1, "{code}");
        }
    }
    #[test]
    fn functions_in_a_later_arm_and_things_outside_functions() {
        let c = "#ifndef CONFIG_SMP\nFORCEINLINE VOID KiL(VOID)\n{\n    NOP();\n}\n#else\nFORCEINLINE VOID KiL(VOID)\n{\n    Take();\n}\nFORCEINLINE VOID KiOnlyMp(VOID)\n{\n    Take();\n}\n#endif\n#ifdef CONFIG_SMP\nULONG KeMaximum = 64;\n#define KI_TYPE 1\n#endif\n#ifdef _M_IX86\nVOID KiA(VOID)\n{\n}\n#else\nVOID KiB(VOID)\n{\n#ifdef CONFIG_SMP\n    Take();\n#endif\n}\n#endif\n";
        let got: BTreeSet<String> = asked(Path::new("ntoskrnl/include/internal/ke_x.h"), c).into_iter().map(|a| a.name).collect();
        let want = ["KI_TYPE", "KeMaximum", "KiB", "KiL", "KiOnlyMp"].map(String::from);
        assert_eq!(got, want.into());
        let rust = "#[cfg(feature = \"smp\")]\npub static mut KeMaximum: u32 = 64;\n#[cfg(feature = \"smp\")]\npub const KI_TYPE: u32 = 1;\n#[cfg(feature = \"smp\")]\nfn KiL() { Take() }\n#[cfg(not(feature = \"smp\"))]\nfn KiL() {}\n#[cfg(feature = \"smp\")]\nfn KiOnlyMp() { Take() }\nfn KiB() {\n    #[cfg(feature = \"smp\")]\n    Take();\n}\n";
        assert!(run(&[(C, c), (R, rust)]).is_empty());
        assert_eq!(run(&[(C, c), (R, &rust.replace("#[cfg(feature = \"smp\")]\npub static", "pub static"))]).len(), 1);
    }
    #[test]
    fn the_list_needs_a_place_and_goes_stale() {
        let bad = (R, "fn KiT(Dpc: PKDPC) {}\n");
        let row = format!("# why\n{C} | KiT | {R} | KiSend in ke/ipi.rs sends in every build\n");
        assert!(run(&[(C, ONE), bad, (EXCEPTIONS, &row)]).is_empty());
        let good = (R, "fn KiT(Dpc: PKDPC) {\n    #[cfg(feature = \"smp\")]\n    Send(Dpc);\n}\n");
        let got = run(&[(C, ONE), good, (EXCEPTIONS, &row)]);
        assert!(got.len() == 1 && got[0].contains("stale row"), "{got:?}");
        assert!(exceptions(&format!("{C} | KiT | {R} |\n")).is_err());
        assert!(exceptions(&format!("{C} | KiT | {R}\n")).is_err());
    }
    #[test]
    fn a_named_helper_is_checked() {
        let row = format!("{C} | KiT | {R} | via ki_send: it sends\n");
        let rust = |call: &str, cfg: &str| format!("fn KiT(Dpc: PKDPC) {{ KiT_body(Dpc) }}\nfn KiT_body(Dpc: PKDPC) {{\n    if {call}(Dpc) {{ Work(); }}\n}}\nfn ki_send(Dpc: PKDPC) -> bool {{\n    {cfg}\n    Send(Dpc);\n    true\n}}\n");
        let good = rust("ki_send", "#[cfg(feature = \"smp\")]");
        assert!(run(&[(C, ONE), (R, &good), (EXCEPTIONS, &row)]).is_empty());
        for bad in [rust("other", "#[cfg(feature = \"smp\")]"), rust("ki_send", "")] {
            let got = run(&[(C, ONE), (R, &bad), (EXCEPTIONS, &row)]);
            assert!(got.len() == 1 && got[0].contains("is wrong"), "{got:?}");
        }
    }
}
