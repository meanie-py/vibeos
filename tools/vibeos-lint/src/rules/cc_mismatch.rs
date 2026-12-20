use crate::{Corpus, Rule, SourceFile};
use regex::{Captures, Regex};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::LazyLock,
};

pub struct CcMismatch;

pub(crate) const NORM_I386: &[(&str, &str)] = &[
    ("system", "stdcall"),
    ("C", "C"),
    ("cdecl", "C"),
    ("fastcall", "fastcall"),
    ("stdcall", "stdcall"),
    ("thiscall", "thiscall"),
];
fn norm(cc: &str) -> &str {
    NORM_I386
        .iter()
        .find(|(k, _)| *k == cc)
        .map_or(cc, |(_, v)| v)
}
static DECL_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"(?s)(?P<cfg>(?:#\[cfg[^\]]*\]\s*)*)(?:unsafe\s+)?extern\s+"(?P<cc>\w+)"\s*\{(?P<body>[^}]*)\}"#).unwrap()
});
static DECL_FN: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"(?:#\[link_name\s*=\s*"(?P<link>[^"]+)"\]\s*)?(?:(?:pub(?:\([^)]*\))?|unsafe)\s+)*\bfn\s+(?P<name>\w+)\s*\("#).unwrap()
});
static DEF: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r#"(?P<cfg>(?:#\[cfg[^\]]*\]\s*)*)(?:#\[(?:unsafe\()?no_mangle\)?\]|#\[(?:unsafe\()?export_name\s*=\s*"(?P<export>[^"]+)"\)?\])\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?unsafe\s+extern\s+"(?P<cc>\w+)"\s+fn\s+(?P<name>\w+)"#).unwrap()
});
static CFG_MOD: LazyLock<Regex> = LazyLock::new(|| {
    // A cfg-gated mod, block or fn: hal-rust's `#[cfg(target_arch = "x86_64")] unsafe fn
    // kf_lower_irql` holds an `extern "C" { fn KeLowerIrql }` that i386 never compiles.
    crate::regexes::cached(r"#\[cfg\(([^\]]*)\)\]\s*(?:#\[[^\]]*\]\s*)*(?:(?:pub(?:\([^)]*\))?\s+)?(?:mod\s+\w+|(?:const\s+)?(?:unsafe\s+)?(?:extern\s+\x22\w+\x22\s+)?fn\s+\w+[^{;]*?)\s*)?\{")
        .unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"nolint:\s*cc-mismatch").unwrap());
static ARCH_FILE: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(arm64|amd64|aarch64|x86_64)").unwrap());
static SYS_USE: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(
        r"\buse\s+(?P<crate>\w+_sys)(?P<path>(?:::\w+)*)::(?P<tail>\{[^;]*\}|\w+)\s*;",
    )
    .unwrap()
});
static SYS_CALL: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"\b(?P<crate>\w+_sys)(?P<path>(?:::\w+)*)::(?P<name>\w+)\s*\(").unwrap()
});
static ORPHAN: &str = "ORPHAN-BY-DESIGN:";

fn cfg_excludes_i386(cfg: &str) -> bool {
    if cfg.contains("not(target_arch = \"x86\")") {
        return true;
    }
    crate::regexes::cached(r#"#\[cfg\(target_arch\s*=\s*"(\w+)"\)\]"#)
        .unwrap()
        .captures(cfg)
        .is_some_and(|m| &m[1] != "x86")
}
fn excluded_spans(src: &str) -> Vec<(usize, usize)> {
    CFG_MOD
        .captures_iter(src)
        .filter_map(|m| {
            if !cfg_excludes_i386(&format!("#[cfg({})]", &m[1])) {
                return None;
            }
            let open = m.get(0)?.end() - 1;
            let mut depth = 0isize;
            for (i, b) in src.as_bytes()[open..].iter().enumerate() {
                if *b == b'{' {
                    depth += 1;
                } else if *b == b'}' {
                    depth -= 1;
                    if depth == 0 {
                        return Some((m.get(0).unwrap().start(), open + i));
                    }
                }
            }
            None
        })
        .collect()
}
fn in_spans(pos: usize, spans: &[(usize, usize)]) -> bool {
    spans.iter().any(|(a, b)| *a <= pos && pos <= *b)
}
fn py_list(values: impl IntoIterator<Item = String>) -> String {
    format!(
        "[{}]",
        values
            .into_iter()
            .map(|s| format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn symbol_def(m: &Captures<'_>) -> String {
    m.name("export")
        .or_else(|| m.name("name"))
        .unwrap()
        .as_str()
        .to_owned()
}
fn symbol_decl(m: &Captures<'_>) -> String {
    m.name("link")
        .or_else(|| m.name("name"))
        .unwrap()
        .as_str()
        .to_owned()
}

pub(crate) fn convention_facts(
    src: &str,
) -> (
    Vec<(String, String, bool)>,
    Vec<(String, String, usize, String)>,
) {
    let spans = excluded_spans(src);
    let defs = DEF
        .captures_iter(src)
        .map(|m| {
            (
                symbol_def(&m),
                m["cc"].into(),
                cfg_excludes_i386(m.name("cfg").unwrap().as_str())
                    || in_spans(m.get(0).unwrap().start(), &spans),
            )
        })
        .collect();
    let lines = src.lines().collect::<Vec<_>>();
    let newline_offsets: Vec<_> = src.match_indices('\n').map(|(at, _)| at).collect();
    let newlines_before = |at: usize| newline_offsets.partition_point(|&n| n < at);
    let mut decls = Vec::new();
    for block in DECL_BLOCK.captures_iter(src) {
        let whole = block.get(0).unwrap();
        let cfg = &block["cfg"];
        if cfg_excludes_i386(cfg) || in_spans(whole.start(), &spans) {
            continue;
        }
        let body = &block["body"];
        let body_start = block.name("body").unwrap().start();
        let block_line = newlines_before(whole.start());
        for d in DECL_FN.captures_iter(body) {
            let ds = d.get(0).unwrap().start();
            let line_prefix = &body[body[..ds].rfind('\n').map_or(0, |x| x + 1)..ds];
            if line_prefix.contains("//") {
                continue;
            }
            let line =
                block_line + newlines_before(body_start + ds) - newlines_before(body_start) + 1;
            decls.push((
                symbol_decl(&d),
                block["cc"].to_owned(),
                line,
                lines.get(line - 1).copied().unwrap_or("").to_owned(),
            ));
        }
        let _ = body_start;
    }
    (defs, decls)
}

fn crate_key(path: &Path) -> Option<String> {
    let text = path.to_string_lossy().replace('\\', "/");
    text.split("/src/").next().map(str::to_owned)
}
pub(crate) fn included_i386(path: &Path, text: &str) -> bool {
    let s = path.to_string_lossy().replace('\\', "/");
    let in_arch_directory = s.split("/src/").nth(1).is_some_and(|tail| {
        tail.split('/')
            .any(|part| matches!(part, "arm64" | "amd64" | "aarch64" | "x86_64"))
    });
    if in_arch_directory
        || ARCH_FILE.is_match(path.file_name().and_then(|s| s.to_str()).unwrap_or(""))
        || s.contains("/target/")
    {
        return false;
    }
    !text
        .as_bytes()
        .get(..2048)
        .unwrap_or(text.as_bytes())
        .windows(ORPHAN.len())
        .any(|w| w == ORPHAN.as_bytes())
}
fn decl_split_findings(
    name: &str,
    decls: &[(String, String, usize, String, String)],
) -> Vec<String> {
    let ccs = decls.iter().map(|d| norm(&d.1)).collect::<BTreeSet<_>>();
    if ccs.len() < 2 {
        return vec![];
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (_, cc, _, _, path) in decls {
        let key = (path.clone(), cc.clone());
        if !seen.insert(key) {
            continue;
        }
        out.push(format!("{path}: [DECL_CC_SPLIT] {name} declared extern \"{cc}\" here; the crate also declares it {} (i386 esp/UB risk)", py_list(ccs.iter().filter(|&&x| x != norm(cc)).map(|s|s.to_string()))));
    }
    out
}

#[derive(Default)]
struct SysIndex {
    decl_cc: BTreeMap<String, BTreeMap<String, String>>,
    export_cc: BTreeMap<String, BTreeMap<String, String>>,
    bodies: BTreeMap<String, BTreeSet<String>>,
}
static SYS_BODY: LazyLock<Regex> = LazyLock::new(|| {
    crate::regexes::cached(r"(?m)^\s*pub\s+(?:unsafe\s+)?fn\s+(\w+)\s*\([^;{]*\)[^;{]*\{").unwrap()
});
fn sys_index(all: &BTreeMap<String, Vec<&SourceFile>>) -> SysIndex {
    let mut index = SysIndex::default();
    for (root, files) in all {
        if !root.rsplit('/').next().is_some_and(|n| n.ends_with("-sys")) {
            continue;
        }
        for f in files {
            let path = f.path.to_string_lossy().replace('\\', "/");
            let mut exports = Vec::new();
            if included_i386(&f.path, &f.text) {
                let facts = convention_facts(&f.text);
                exports = facts.0;
                for (name, cc, _line, _text) in facts.1 {
                    index
                        .decl_cc
                        .entry(root.clone())
                        .or_default()
                        .entry(name)
                        .or_insert(cc);
                }
            }
            let body_path = path.strip_prefix(&format!("{root}/src/")).unwrap_or("");
            let module = if let Some(x) = body_path.strip_suffix("/mod.rs") {
                x.to_owned()
            } else if let Some(x) = body_path.strip_suffix(".rs") {
                if x == "lib" {
                    String::new()
                } else {
                    x.to_owned()
                }
            } else {
                continue;
            };
            if module.is_empty() {
                continue;
            }
            let key = format!("{root}/{}", module.replace('/', "::"));
            for (name, cc, excluded) in exports {
                if !excluded {
                    index.export_cc.entry(key.clone()).or_default().insert(name, cc);
                }
            }
            let funcs = index
                .bodies
                .entry(key)
                .or_default();
            funcs.extend(SYS_BODY.captures_iter(&f.text).map(|m| m[1].to_owned()));
        }
    }
    index
}
fn sys_module_has_body(root: &str, module_path: &str, name: &str, index: &SysIndex) -> bool {
    let module = module_path.trim_matches(':').replace("::", "::");
    !module.is_empty()
        && index
            .bodies
            .get(&format!("{root}/{module}"))
            .is_some_and(|f| f.contains(name))
}

// An explicit module path can name a Rust definition with a native ABI.
// Check that ABI against other declarations in the caller. Bindgen can
// independently declare the same symbol with a different ABI in ddk.
fn sys_cc(root: &str, path: &str, name: &str, sys: &SysIndex) -> Option<String> {
    if sys_module_has_body(root, path, name, sys) {
        return None;
    }
    let module = path.trim_matches(':');
    sys.export_cc
        .get(&format!("{root}/{module}"))
        .and_then(|defs| defs.get(name))
        .or_else(|| sys.decl_cc.get(root)?.get(name))
        .cloned()
}

fn crate_findings(files: &[&SourceFile], crate_name: &str, sys: &SysIndex) -> Vec<String> {
    let mut defs = BTreeMap::<String, Vec<(String, bool)>>::new();
    let mut decls = BTreeMap::<String, Vec<(String, String, usize, String, String)>>::new();
    for f in files {
        if !included_i386(&f.path, &f.text) {
            continue;
        }
        let (ds, xs) = convention_facts(&f.text);
        let path = f.path.to_string_lossy().replace('\\', "/");
        for (n, cc, excluded) in ds {
            defs.entry(n).or_default().push((cc, excluded));
        }
        for (n, cc, line, text) in xs {
            if !NOLINT.is_match(&text) {
                decls
                    .entry(n.clone())
                    .or_default()
                    .push((n, cc, line, text, path.clone()));
            }
        }
        let lines = f.text.lines().collect::<Vec<_>>();
        for m in SYS_USE.captures_iter(&f.text) {
            let sys_ident = &m["crate"];
            let sys_root = format!("sdk/lib/rust/{}", sys_ident.replace('_', "-"));
            let module_path = &m["path"];
            let tail = &m["tail"];
            let names = if tail.starts_with('{') {
                tail.trim_matches(|c| c == '{' || c == '}')
                    .split(',')
                    .filter_map(|s| s.split_whitespace().next())
                    .filter(|s| !s.is_empty() && *s != "self")
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            } else {
                vec![tail.to_owned()]
            };
            for name in names {
                if let Some(cc) = sys_cc(&sys_root, module_path, &name, sys) {
                    let line = f.text[..m.get(0).unwrap().start()]
                        .bytes()
                        .filter(|&b| b == b'\n')
                        .count()
                        + 1;
                    let text = lines.get(line - 1).copied().unwrap_or("").to_owned();
                    if !NOLINT.is_match(&text) {
                        decls.entry(name.clone()).or_default().push((
                            name,
                            cc,
                            line,
                            text,
                            path.clone(),
                        ));
                    }
                }
            }
        }
        for m in SYS_CALL.captures_iter(&f.text) {
            let sys_ident = &m["crate"];
            let sys_root = format!("sdk/lib/rust/{}", sys_ident.replace('_', "-"));
            let name = &m["name"];
            if let Some(cc) = sys_cc(&sys_root, &m["path"], name, sys) {
                let line = f.text[..m.get(0).unwrap().start()]
                    .bytes()
                    .filter(|&b| b == b'\n')
                    .count()
                    + 1;
                let text = lines.get(line - 1).copied().unwrap_or("").to_owned();
                if !NOLINT.is_match(&text) {
                    decls.entry(name.to_owned()).or_default().push((
                        name.to_owned(),
                        cc,
                        line,
                        text,
                        path.clone(),
                    ));
                }
            }
        }
    }
    let mut out = Vec::new();
    for (name, ds) in decls {
        let Some(ddefs) = defs.get(&name) else {
            out.extend(decl_split_findings(&name, &ds));
            continue;
        };
        let defcc = ddefs
            .iter()
            .filter(|(_, e)| !e)
            .map(|(cc, _)| norm(cc).to_owned())
            .collect::<BTreeSet<_>>();
        if defcc.is_empty() {
            continue;
        }
        for (_, cc, _line, text, path) in ds {
            if NOLINT.is_match(&text) || defcc.contains(norm(&cc)) {
                continue;
            }
            out.push(format!("{path}: [CC_MISMATCH] {name} declared extern \"{cc}\" but defined {} in-crate (i386 UB-fold risk)",py_list(defcc.iter().cloned())));
        }
    }
    let _ = crate_name;
    out
}
impl Rule for CcMismatch {
    fn name(&self) -> &'static str {
        "scan_cc_mismatch"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut groups = BTreeMap::<String, Vec<&SourceFile>>::new();
        for f in corpus.rust_files() {
            if let Some(k) = crate_key(&f.path) {
                groups.entry(k).or_default().push(f);
            }
        }
        let sys = sys_index(&groups);
        let mut out = Vec::new();
        for (k, files) in &groups {
            out.extend(crate_findings(files, k, &sys));
        }
        out.sort();
        out.dedup();
        Ok(out)
    }
}

// ---- `--fix-cc-mismatch`: the declaration fixer, ported from tools/fix_cc_mismatch.py ----
//
// It moves each mismatching DECL into an extern block spelled with the DEFINITION's
// convention. That direction is right only because these are SAME-CRATE pairs: the
// `#[no_mangle]` definition IS the symbol LLVM emits, and the decl merely describes it.
// It lives beside the scanner on purpose. The Python copy kept its own regexes, and once the
// plugin learned `#[unsafe(no_mangle)]`, attributes between `#[no_mangle]` and the fn, and
// cfg'd fns, the fixer and the gate's scanner were judging different declaration sets.
// Here they share DECL_BLOCK, DECL_FN, DEF, CFG_MOD, NOLINT and the i386 file filter.
//
// GENERATED BINDGEN ISLANDS ARE NEVER EDITED. An island decl is bindgen's transcript of the C
// prototype, i.e. the evidence, so a mismatch there means the DEFINITION is wrong. It is
// reported as REFUSED for a human to judge against the C header. (An earlier mechanical pass,
// e33a810c9ad, rewrote 8 island blocks to match wrong definitions and the scanner's count
// fell 305 -> 16, reading as progress.)
static ISLAND: LazyLock<Regex> =
    LazyLock::new(|| crate::regexes::cached(r"(?:^|/)(?:types|bindgen)\w*\.rs$").unwrap());

/// Every `.rs` under `crate_src` that i386 compiles, as (path, text), sorted by path.
/// The same filter the scanner applies, so the fixer never edits a file the gate ignores.
fn i386_sources(crate_src: &Path) -> Vec<(std::path::PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![crate_src.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target" && !matches!(name.as_str(), "arm64" | "amd64" | "aarch64" | "x86_64") {
                    stack.push(path);
                }
            } else if name.ends_with(".rs") {
                let Ok(bytes) = std::fs::read(&path) else {
                    continue;
                };
                let text = String::from_utf8_lossy(&bytes).into_owned();
                if included_i386(&path, &text) {
                    out.push((path, text));
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// symbol -> the convention(s) its i386-compiled definitions are written with, AS SPELLED:
/// the new block has to be spelled, not normalized. Keyed exactly as the scanner keys defs.
fn def_spellings(files: &[(std::path::PathBuf, String)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut defs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, src) in files {
        for (name, cc, excluded) in convention_facts(src).0 {
            if !excluded {
                defs.entry(name).or_default().insert(cc);
            }
        }
    }
    defs
}

/// An extern block body cut into whole items, each ending at its top-level `;`, and running
/// to the END OF THAT LINE when only a comment follows, so a trailing
/// `// nolint: cc-mismatch (...)` stays with the decl it annotates. Depth counts `(`/`[`/`{`
/// only: `[T; 1]` is the one `;` a type can hide, and tracking `<`/`>` would let `->` drive
/// the depth negative.
fn split_items(body: &str) -> Vec<&str> {
    let b = body.as_bytes();
    let (mut items, mut depth, mut start, mut i) = (Vec::new(), 0isize, 0usize, 0usize);
    while i < b.len() {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b';' if depth == 0 => {
                let end_of_line = body[i..].find('\n').map_or(b.len(), |j| i + j + 1);
                let rest = &body[i + 1..end_of_line];
                if rest.trim().is_empty() || rest.trim_start().starts_with("//") {
                    items.push(&body[start..end_of_line]);
                    start = end_of_line;
                    i = end_of_line;
                    continue;
                }
                items.push(&body[start..=i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if !body[start..].trim().is_empty() {
        items.push(&body[start..]);
    }
    items
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().into_owned()
}

/// The rewritten text of one file and a description per moved decl; None when nothing moves.
fn fix_text(
    src: &str,
    shown: &str,
    defs: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(String, Vec<String>)> {
    let spans = excluded_spans(src);
    let (mut out, mut last, mut moved) = (String::new(), 0usize, Vec::new());
    for block in DECL_BLOCK.captures_iter(src) {
        let whole = block.get(0).unwrap();
        let (cfg, cc, body) = (&block["cfg"], &block["cc"], &block["body"]);
        if cfg_excludes_i386(cfg) || in_spans(whole.start(), &spans) {
            continue;
        }
        let (mut keep, mut relocate) = (Vec::new(), BTreeMap::<&str, Vec<&str>>::new());
        for item in split_items(body) {
            let name = DECL_FN.captures(item).map(|d| symbol_decl(&d));
            let spellings = name.as_ref().and_then(|n| defs.get(n));
            // Ambiguity is left for a human: no in-crate definition, definitions that
            // disagree with each other, an explicit nolint, or already matching.
            let target = match (name.as_ref(), spellings) {
                (Some(_), Some(s)) if s.len() == 1 && !NOLINT.is_match(item) => {
                    let only = s.iter().next().unwrap();
                    (norm(cc) != norm(only)).then_some(only.as_str())
                }
                _ => None,
            };
            match target {
                Some(t) => {
                    relocate.entry(t).or_default().push(item);
                    moved.push(format!("{shown}: {} '{cc}' -> '{t}'", name.unwrap()));
                }
                None => keep.push(item),
            }
        }
        if relocate.is_empty() {
            continue;
        }
        let line_start = src[..whole.start()].rfind('\n').map_or(0, |n| n + 1);
        let prefix = &src[line_start..whole.start()];
        let indent = &prefix[..prefix.len() - prefix.trim_start_matches([' ', '\t']).len()];
        // Keep the block's `unsafe`, which the Python dropped: `unsafe extern` is required
        // from edition 2024 on, and the rewrite must not change what the block says
        // beyond its convention.
        let opener = &src[whole.start() + cfg.len()..block.name("cc").unwrap().start()];
        let unsafe_kw = if opener.trim_start().starts_with("unsafe") { "unsafe " } else { "" };
        let mut blocks = Vec::new();
        if keep.iter().any(|i| !i.trim().is_empty()) {
            blocks.push(format!("{cfg}{unsafe_kw}extern \"{cc}\" {{{}}}", keep.concat()));
        }
        for (t, items) in &relocate {
            blocks.push(format!("{cfg}{unsafe_kw}extern \"{t}\" {{{}}}", items.concat()));
        }
        out.push_str(&src[last..whole.start()]);
        out.push_str(&blocks.join(&format!("\n\n{indent}")));
        last = whole.end();
    }
    if moved.is_empty() {
        return None;
    }
    out.push_str(&src[last..]);
    Some((out, moved))
}

/// Island decls whose in-crate DEFINITION disagrees: reported, never edited.
fn refusals(src: &str, shown: &str, defs: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let spans = excluded_spans(src);
    let mut out = Vec::new();
    for block in DECL_BLOCK.captures_iter(src) {
        let (cfg, cc) = (&block["cfg"], &block["cc"]);
        if cfg_excludes_i386(cfg) || in_spans(block.get(0).unwrap().start(), &spans) {
            continue;
        }
        for d in DECL_FN.captures_iter(&block["body"]) {
            let symbol = symbol_decl(&d);
            if let Some(s) = defs.get(&symbol) {
                if !s.iter().any(|x| norm(x) == norm(cc)) {
                    out.push(format!(
                        "{shown}: {symbol} — C says '{cc}', our definition says {}; the \
                         DEFINITION is the suspect side. Not auto-fixed.",
                        py_list(s.iter().cloned())
                    ));
                }
            }
        }
    }
    out
}

/// `vibeos-lint --fix-cc-mismatch`: rewrite every crate under sdk/lib/rust in place.
/// Returns (moved, refused), each sorted.
pub fn fix_tree(root: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let base = root.join("sdk/lib/rust");
    let mut crates: Vec<_> = std::fs::read_dir(&base)
        .map_err(|e| format!("{}: {e}", base.display()))?
        .flatten()
        .map(|e| e.path().join("src"))
        .filter(|p| p.is_dir())
        .collect();
    crates.sort();
    let (mut moved, mut refused) = (Vec::new(), Vec::new());
    for crate_src in crates {
        let files = i386_sources(&crate_src);
        let defs = def_spellings(&files);
        for (path, src) in &files {
            let shown = rel(root, path);
            if ISLAND.is_match(&shown.replace('\\', "/")) {
                refused.extend(refusals(src, &shown, &defs));
            } else if let Some((text, m)) = fix_text(src, &shown, &defs) {
                std::fs::write(path, text).map_err(|e| format!("{shown}: {e}"))?;
                moved.extend(m);
            }
        }
    }
    moved.sort();
    refused.sort();
    Ok((moved, refused))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    fn corpus(files: &[(&str, &str)]) -> Corpus {
        Corpus::new(
            PathBuf::from("/repo"),
            files
                .iter()
                .map(|(p, s)| SourceFile::new((*p).into(), (*s).into()))
                .collect(),
        )
    }
    fn run(files: &[(&str, &str)]) -> Vec<String> {
        CcMismatch.run(&corpus(files)).unwrap()
    }

    const MISMATCHED: &str = "extern \"C\" {\n    pub fn BT958HwStartIO(dev: *mut u8) -> u8;\n}\n\n#[no_mangle]\npub unsafe extern \"stdcall\" fn BT958HwStartIO(dev: *mut u8) -> u8 { 0 }\n";

    /// A scratch repo root holding one crate, removed on drop (no tempfile dependency here).
    struct Scratch(PathBuf);
    impl Scratch {
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn crate_with(files: &[(&str, &str)]) -> Scratch {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let t = Scratch(std::env::temp_dir().join(format!(
            "vibeos-lint-ccfix-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )));
        for (rel, text) in files {
            let p = t.path().join("sdk/lib/rust/demo-rust/src").join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        t
    }

    #[test]
    fn the_fixer_is_alive_and_settles_the_scanner() {
        // `moved == []` is the silent-no-op regression the Python's tests guarded, not a pass.
        let t = crate_with(&[("hw.rs", MISMATCHED)]);
        let (moved, refused) = fix_tree(t.path()).unwrap();
        assert_eq!(
            moved,
            ["sdk/lib/rust/demo-rust/src/hw.rs: BT958HwStartIO 'C' -> 'stdcall'"]
        );
        assert!(refused.is_empty());
        let text = std::fs::read_to_string(t.path().join("sdk/lib/rust/demo-rust/src/hw.rs")).unwrap();
        assert!(text.starts_with("extern \"stdcall\" {\n    pub fn BT958HwStartIO"), "{text}");
        let files = i386_sources(&t.path().join("sdk/lib/rust/demo-rust/src"));
        assert!(fix_text(&files[0].1, "x", &def_spellings(&files)).is_none());
    }

    #[test]
    fn islands_are_refused_and_left_untouched() {
        let island = "extern \"C\" {\n    pub fn BT958HwStartIO(dev: *mut u8) -> u8;\n}\n";
        let def = "#[no_mangle]\npub unsafe extern \"stdcall\" fn BT958HwStartIO(dev: *mut u8) -> u8 { 0 }\n";
        let t = crate_with(&[("bindgen_i386.rs", island), ("hw.rs", def)]);
        let (moved, refused) = fix_tree(t.path()).unwrap();
        assert!(moved.is_empty());
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(refused[0].contains("C says 'C', our definition says ['stdcall']"));
        let after = std::fs::read_to_string(t.path().join("sdk/lib/rust/demo-rust/src/bindgen_i386.rs")).unwrap();
        assert_eq!(after, island);
    }

    #[test]
    fn kept_items_stay_and_a_trailing_nolint_travels_with_its_decl() {
        let src = "unsafe extern \"system\" {\n    fn Keep(a: u32);\n    fn Move(a: u32); // why\n    fn Quiet(a: u32); // nolint: cc-mismatch (checked)\n}\n\
                   #[no_mangle]\npub unsafe extern \"C\" fn Move(a: u32) {}\n\
                   #[no_mangle]\npub unsafe extern \"C\" fn Quiet(a: u32) {}\n";
        let t = crate_with(&[("a.rs", src)]);
        let (moved, _) = fix_tree(t.path()).unwrap();
        assert_eq!(moved, ["sdk/lib/rust/demo-rust/src/a.rs: Move 'system' -> 'C'"]);
        let text = std::fs::read_to_string(t.path().join("sdk/lib/rust/demo-rust/src/a.rs")).unwrap();
        assert!(text.starts_with(
            "unsafe extern \"system\" {\n    fn Keep(a: u32);\n    fn Quiet(a: u32); // nolint: cc-mismatch (checked)\n}\n\n\
             unsafe extern \"C\" {    fn Move(a: u32); // why\n}"
        ), "{text}");
        // `{    fn Move` is faithful to the Python: an item keeps the whitespace before it,
        // and only the block's first item began with the body's newline. rustfmt owns layout.
    }

    #[test]
    fn the_fixer_pairs_on_the_linker_symbol_not_the_rust_identifier() {
        // The fixer read its regexes positionally once, and after #[link_name] support
        // landed it treated every decl as unnamed: --fix moved NOTHING and reported success.
        let src = "extern \"C\" {\n    #[link_name = \"RealTarget\"] pub fn local_alias(a: u32);\n    pub fn decl_a(a: u32);\n}\n\
                   #[no_mangle]\npub unsafe extern \"stdcall\" fn RealTarget(a: u32) {}\n\
                   #[export_name = \"other\"]\npub unsafe extern \"stdcall\" fn decl_a(a: u32) {}\n";
        let t = crate_with(&[("a.rs", src)]);
        let (moved, _) = fix_tree(t.path()).unwrap();
        assert_eq!(moved, ["sdk/lib/rust/demo-rust/src/a.rs: RealTarget 'C' -> 'stdcall'"]);
    }

    #[test]
    fn split_items_keeps_array_lengths_and_arrows_inside_one_item() {
        let body = "\n    fn A(x: [u8; 4]) -> u32;\n    fn B(); fn C();\n";
        assert_eq!(
            split_items(body),
            ["\n    fn A(x: [u8; 4]) -> u32;\n", "    fn B();", " fn C();\n"]
        );
    }


    fn legacy_module_has_body(
        crate_root: &str,
        module_path: &str,
        name: &str,
        all: &BTreeMap<String, Vec<&SourceFile>>,
    ) -> bool {
        let module = module_path.trim_matches(':').replace("::", "/");
        if module.is_empty() {
            return false;
        }
        let prefix = format!("{crate_root}/src/{module}");
        all.get(crate_root).into_iter().flatten().any(|f| {
            let path = f.path.to_string_lossy().replace('\\', "/");
            if path != format!("{prefix}.rs") && path != format!("{prefix}/mod.rs") {
                return false;
            }
            let pat = crate::regexes::cached(&format!(
                r"(?m)^\s*pub\s+(?:unsafe\s+)?fn\s+{}\s*\([^;{{]*\)[^;{{]*\{{",
                regex::escape(name)
            ))
            .unwrap();
            pat.is_match(&f.text)
        })
    }

    #[test]
    fn sys_index_body_lookup_matches_legacy_even_for_arch_and_orphan_files() {
        let c = corpus(&[
            (
                "sdk/lib/rust/demo-sys/src/ddk.rs",
                "pub unsafe fn KeFoo(x:u32) { }\n",
            ),
            (
                "sdk/lib/rust/demo-sys/src/parked.rs",
                "//! ORPHAN-BY-DESIGN: parked\npub fn KeParked() {}\n",
            ),
            (
                "sdk/lib/rust/demo-sys/src/types_arm64.rs",
                "pub fn KeArchOnly() {}\n",
            ),
            (
                "sdk/lib/rust/demo-sys/src/ddk/mod.rs",
                "pub fn KeNested() {}\n",
            ),
        ]);
        let mut groups = BTreeMap::<String, Vec<&SourceFile>>::new();
        for f in &c.files {
            if let Some(k) = crate_key(&f.path) {
                groups.entry(k).or_default().push(f);
            }
        }
        let index = sys_index(&groups);
        for (module, name) in [
            ("ddk", "KeFoo"),
            ("parked", "KeParked"),
            ("types_arm64", "KeArchOnly"),
            ("ddk", "KeNested"),
            ("ddk", "Missing"),
        ] {
            let old = legacy_module_has_body("sdk/lib/rust/demo-sys", module, name, &groups);
            assert_eq!(
                sys_module_has_body("sdk/lib/rust/demo-sys", module, name, &index),
                old,
                "{module}::{name}"
            );
        }
    }

    #[test]
    fn original_buslogic_mismatch_and_nolint() {
        let src="extern \"C\" {\n pub fn BT958HwStartIO(dev: *mut u8) -> u8;\n}\n#[no_mangle]\npub unsafe extern \"stdcall\" fn BT958HwStartIO(dev: *mut u8) -> u8 { 0 }\n";
        let got = run(&[("sdk/lib/rust/buslogic-rust/src/hw.rs", src)]);
        assert_eq!(got,vec!["sdk/lib/rust/buslogic-rust/src/hw.rs: [CC_MISMATCH] BT958HwStartIO declared extern \"C\" but defined ['stdcall'] in-crate (i386 UB-fold risk)"]);
        let waived = src.replace("-> u8;", "-> u8; // nolint: cc-mismatch reviewed");
        assert!(run(&[("sdk/lib/rust/buslogic-rust/src/hw.rs", &waived)]).is_empty());
    }

    #[test]
    fn effective_symbol_and_i386_cfg_scope() {
        let src="extern \"C\" { #[link_name = \"RealTarget\"] pub fn decl_a(x:u32)->u32; }\n#[export_name = \"RealTarget\"] unsafe extern \"system\" fn actual(x:u32)->u32 {0}\n#[no_mangle]\nunsafe extern \"C\" fn decl_a(x:u32)->u32 {0}\n#[cfg(target_arch = \"x86_64\")] mod only64 { #[no_mangle] unsafe extern \"C\" fn Hidden() {} }\n";
        let got = run(&[("sdk/lib/rust/demo-rust/src/a.rs", src)]);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("RealTarget") && got[0].contains("stdcall"));
    }

    #[test]
    fn declaration_split_and_commented_out_decl() {
        let got = run(&[
            (
                "sdk/lib/rust/demo-rust/src/a.rs",
                "extern \"C\" { fn KeRaiseIrql(n:u8,o:*mut u8); }\n",
            ),
            (
                "sdk/lib/rust/demo-rust/src/b.rs",
                "extern \"system\" { // DUPLICATE: fn KeRaiseIrql(n:u8,o:*mut u8);\n}\n",
            ),
        ]);
        assert!(got.is_empty(), "{got:?}");
        let got = run(&[
            (
                "sdk/lib/rust/demo-rust/src/a.rs",
                "extern \"C\" { fn X(); }\n",
            ),
            (
                "sdk/lib/rust/demo-rust/src/b.rs",
                "extern \"system\" { fn X(); }\n",
            ),
        ]);
        assert_eq!(got.len(), 2, "{got:?}");
        assert!(got.iter().all(|s| s.contains("[DECL_CC_SPLIT] X")));
    }

    #[test]
    fn exported_inline_has_its_own_abi_for_calls_and_imports() {
        let scan = |client: &str, other: &str| {
            run(&[
                ("sdk/lib/rust/demo-sys/src/bindgen_i386.rs",
                 "extern \"C\" { pub fn Mode(); }"),
                ("sdk/lib/rust/demo-sys/src/inline/ke.rs",
                 "#[no_mangle]\npub unsafe extern \"system\" fn Mode() {}"),
                ("sdk/lib/rust/demo-rust/src/cpu.rs", client),
                ("sdk/lib/rust/demo-rust/src/exp.rs", other),
            ]).into_iter().filter(|f| f.contains("DECL_CC_SPLIT")).count()
        };
        let system = "extern \"system\" { fn Mode(); }";
        for inline in [
            "use demo_sys::inline::ke::Mode;",
            "unsafe fn f() { demo_sys::inline::ke::Mode(); }",
        ] {
            assert_eq!(scan(inline, system), 0);
            assert_eq!(scan(inline, "extern \"C\" { fn Mode(); }"), 2);
        }
        assert_eq!(scan("use demo_sys::ddk::Mode;", system), 2);
    }

    #[test]
    fn sys_import_counts_unless_module_has_rust_body() {
        let got = run(&[
            (
                "sdk/lib/rust/demo-sys/src/bindgen_i386.rs",
                "extern \"C\" { pub fn IoCopyCurrentIrpStackLocationToNext(x:*mut u8); }\n",
            ),
            (
                "sdk/lib/rust/fat-rust/src/pnp.rs",
                "use demo_sys::ddk::{KeX, IoCopyCurrentIrpStackLocationToNext};\n",
            ),
            (
                "sdk/lib/rust/fat-rust/src/flush.rs",
                "extern \"system\" { fn IoCopyCurrentIrpStackLocationToNext(x:*mut u8); }\n",
            ),
        ]);
        assert!(
            got.iter()
                .any(|s| s.contains("pnp.rs") && s.contains("DECL_CC_SPLIT")),
            "{got:?}"
        );
        assert!(
            got.iter()
                .any(|s| s.contains("flush.rs") && s.contains("DECL_CC_SPLIT")),
            "{got:?}"
        );
        let inline = run(&[
            (
                "sdk/lib/rust/demo-sys/src/bindgen_i386.rs",
                "extern \"C\" { pub fn KeInitializeSpinLock(x:*mut usize); }\n",
            ),
            (
                "sdk/lib/rust/demo-sys/src/inline/ke.rs",
                "pub unsafe fn KeInitializeSpinLock(x:*mut usize) { *x=0; }\n",
            ),
            (
                "sdk/lib/rust/audio-rust/src/prelude.rs",
                "pub unsafe fn x(l:*mut usize){ demo_sys::inline::ke::KeInitializeSpinLock(l); }\n",
            ),
            (
                "sdk/lib/rust/audio-rust/src/types_i386.rs",
                "extern \"system\" { pub fn KeInitializeSpinLock(x:*mut usize); }\n",
            ),
        ]);
        assert!(inline.is_empty(), "{inline:?}");
    }

    #[test]
    fn arch_files_and_orphan_files_are_not_compiled_evidence() {
        let got=run(&[
            ("sdk/lib/rust/demo-rust/src/a.rs","extern \"C\" { fn X(); }\n"),
            ("sdk/lib/rust/demo-rust/src/types_arm64.rs","#[no_mangle] unsafe extern \"system\" fn X() {}\n"),
            ("sdk/lib/rust/demo-rust/src/parked.rs","//! ORPHAN-BY-DESIGN: intentionally parked\n#[no_mangle] unsafe extern \"system\" fn X() {}\n"),
        ]);
        assert!(got.is_empty(), "{got:?}");
    }
    #[test]
    fn arch_directory_sources_are_not_i386_inputs() {
        for path in [
            "sdk/lib/rust/demo-rust/src/arm64/a.rs",
            "sdk/lib/rust/demo-rust/src/amd64/b.rs",
            "sdk/lib/rust/demo-rust/src/aarch64/c.rs",
            "sdk/lib/rust/demo-rust/src/x86_64/d.rs",
        ] {
            assert!(
                !included_i386(Path::new(path), "extern \"system\" { fn X(); }"),
                "{path}"
            );
        }
        assert!(included_i386(
            Path::new("sdk/lib/rust/demo-rust/src/common.rs"),
            "extern \"system\" { fn X(); }"
        ));
    }
    #[test]
    fn a_definition_behind_other_attributes_or_unsafe_no_mangle_counts() {
        // ntoskrnl-rust's i386 KeRaiseIrql shim: #[inline(never)] sits between #[no_mangle]
        // and the fn, which hid it, so the crate's own extern "C" decl read as a mismatch.
        let src = "#[cfg(target_arch = \"x86\")]\n#[no_mangle]\n#[inline(never)]\npub unsafe extern \"C\" fn KeRaiseIrql(a: u8) {}\n#[unsafe(no_mangle)]\npub unsafe extern \"system\" fn KeLowerIrql(a: u8) {}\n";
        let (defs, _) = convention_facts(src);
        let names: Vec<_> = defs.iter().map(|(n, _, ex)| (n.as_str(), *ex)).collect();
        assert_eq!(names, [("KeRaiseIrql", false), ("KeLowerIrql", false)]);
    }
    #[test]
    fn a_decl_inside_a_cfg_gated_fn_is_excluded_on_i386() {
        // hal-rust's x86_64-only kf_lower_irql declares extern "C" KeLowerIrql inside its body.
        let src = "#[cfg(target_arch = \"x86_64\")]\nunsafe fn kf(o: u8) {\n    unsafe extern \"C\" {\n        fn KeLowerIrql(n: u8);\n    }\n    unsafe { KeLowerIrql(o) }\n}\n";
        let (_, decls) = convention_facts(src);
        assert!(decls.is_empty(), "{decls:?}");
    }
}
