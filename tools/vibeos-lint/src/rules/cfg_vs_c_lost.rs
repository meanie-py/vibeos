//! The other direction of `scan_cfg_vs_c`: an architecture branch of the C that the Rust dropped.
//!
//! A dropped branch leaves no cfg behind to compare, so it has to be looked for from the C. That
//! is how setup came to install the single-processor kernel on amd64 (GetComputerIdentifier) and
//! how rapps came to offer the x86 programs everywhere. Three kinds are reported:
//! - a function whose C differs between the architectures we build, where nothing in the Rust
//!   function, nor in a helper or constant it names, depends on the architecture that way;
//! - a `#define` inside an architecture branch, against a Rust constant of that name without one;
//! - a UTF-16 literal that names an architecture, without a cfg.
use super::cfg_vs_c::{c_set, lift, rust_set, NOLINT};
use crate::{twins, Corpus, SourceFile};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

macro_rules! re {
    ($name:ident, $re:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| crate::regexes::cached($re).unwrap());
    };
}
re!(
    ARCH_WORD,
    r"_M_IX86|_X86_|__i386__|_M_I386|_M_AMD64|_AMD64_|__x86_64__|_M_X64|_M_ARM64|_ARM64_|__aarch64__|_WIN64"
);
re!(
    PP,
    r"(?m)^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b(.*)$"
);
re!(OURS, r"\b(?:__GNUC__|__clang__|__REACTOS__|__WINESRC__)\b");
re!(
    NOT_OURS,
    r"\b(?:_MSC_VER|_PPC_|_M_PPC|_IA64_|_M_IA64|_MIPS_|_M_MRX000|__arm64ec__|_ALPHA_|__powerpc__|_WINKD_)\b"
);
re!(BODY, r"(?m)^(?:[A-Za-z_][^\n;=]*\))?[ \t]*\{");
re!(WORD, r"[A-Za-z_]\w*");
re!(
    RUST_CFG,
    r#"(?s)\bcfg!?\s*\(((?:[^()]|\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\))*)\)"#
);
re!(
    RUNTIME,
    r"\busize::BITS|size_of::<\s*(?:usize|isize|ULONG_PTR|PVOID|SIZE_T|\*(?:mut|const)\s+\w+)\s*>|PROCESSOR_ARCHITECTURE"
);
re!(
    ARCH_ITEM,
    r#"(?s)#\[cfg\([^\]]*target_(?:arch|pointer_width)[^\]]*\)\]\s*(?:#\[[^\]]*\]\s*|//[^\n]*\n\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+|unsafe\s+|extern\s+"[^"]*"\s+)*(?:const\s+(?:unsafe\s+)?fn|fn|const|static(?:\s+mut)?|macro_rules!)\s+([A-Za-z_]\w*)"#
);
re!(
    GATED_MOD,
    r#"#\[cfg\(([^\]]*target_(?:arch|pointer_width)[^\]]*)\)\]\s*(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;"#
);
re!(
    COMMENT_OR_TEXT,
    r#"//[^\n]*|/\*[\s\S]*?\*/|"(?:\\.|[^"\\\n])*""#
);
re!(
    C_DEFINE,
    r"(?m)^[ \t]*#[ \t]*define[ \t]+([A-Za-z_]\w*)[ \t]+([^\n]+)$"
);
re!(
    RUST_CONST,
    r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?const[ \t]+([A-Za-z_]\w*)[ \t]*:[^=;]+=[ \t]*([^;]+);"
);
re!(
    UTF16,
    r"(?s)\b(?:static|const)\s+(\w+)\s*:\s*\[\s*(?:u16|WCHAR)\s*;[^\]]*\]\s*=\s*\[([^\]]*)\]"
);
re!(NUMBER, r"0x[0-9A-Fa-f]+|\b\d+\b");
re!(
    ARCH_TEXT,
    r"(?i)(?:^|[^a-z0-9])(?:x86|i386|amd64|x64|arm64)(?:$|[^a-z0-9])"
);

/// One `#if` .. `#endif` of a C file, and where each architecture's text stands.
struct Chain {
    at: usize,
    head: String,
    /// The arms' conditions (None: not about the architecture alone) and texts.
    arms: Vec<(Option<Vec<String>>, Range<usize>)>,
    /// The architectures the surrounding chains leave.
    within: Vec<String>,
}
impl Chain {
    fn text<'a>(&self, src: &'a str, arch: &str) -> &'a str {
        self.arms
            .iter()
            .find(|(set, _)| set.as_ref().is_some_and(|s| s.iter().any(|a| a == arch)))
            .map_or("", |(_, r)| &src[r.clone()])
    }
    /// The pairs of architectures whose C differs here.
    fn parts(&self, src: &str, arches: &[&str]) -> Vec<(String, String)> {
        let here: Vec<_> = arches
            .iter()
            .filter(|a| self.within.iter().any(|w| w == **a))
            .collect();
        let squeeze = |a: &str| {
            self.text(src, a)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut out = Vec::new();
        for (i, a) in here.iter().enumerate() {
            for b in &here[i + 1..] {
                if squeeze(a) != squeeze(b) {
                    out.push((a.to_string(), b.to_string()));
                }
            }
        }
        out
    }
}

fn condition(kind: &str, rest: &str) -> Option<Vec<String>> {
    let rest = OURS.replace_all(rest.trim(), "_WIN32");
    let rest = NOT_OURS.replace_all(&rest, "_ARM_");
    match kind {
        "ifdef" => c_set(&format!("defined({rest})")),
        "ifndef" => c_set(&format!("!defined({rest})")),
        _ => c_set(&rest),
    }
}

/// The chains of a C file (comments and literals blanked) that ask for the architecture only.
fn chains(src: &str) -> Vec<Chain> {
    let all = lift(&["x86", "x86_64", "aarch64"]);
    let mut open: Vec<Chain> = Vec::new();
    let mut out = Vec::new();
    for m in PP.captures_iter(src) {
        let whole = m.get(0).unwrap();
        let kind = &m[1];
        if kind.starts_with("if") {
            let within = open.last().map_or(all.clone(), |c| {
                let (taken, _) = c.arms.last().unwrap();
                c.within
                    .iter()
                    .filter(|a| taken.as_ref().is_none_or(|t| t.contains(a)))
                    .cloned()
                    .collect()
            });
            open.push(Chain {
                at: whole.start(),
                head: format!("#{kind} {}", m[2].trim()),
                arms: vec![(condition(kind, &m[2]), whole.end()..whole.end())],
                within,
            });
            continue;
        }
        let Some(c) = open.last_mut() else { continue };
        c.arms.last_mut().unwrap().1.end = whole.start();
        if kind == "endif" {
            let c = open.pop().unwrap();
            if c.arms.iter().all(|(s, _)| s.is_some())
                && ARCH_WORD.is_match(&src[c.at..whole.start()])
            {
                out.push(c);
            }
            continue;
        }
        let before: Option<Vec<Vec<String>>> = c.arms.iter().map(|(s, _)| s.clone()).collect();
        let set = before.and_then(|before| {
            let set = if kind == "else" {
                Some(all.clone())
            } else {
                condition(kind, &m[2])
            };
            set.map(|s| {
                s.into_iter()
                    .filter(|a| !before.iter().any(|b| b.contains(a)))
                    .collect()
            })
        });
        c.arms.push((set, whole.end()..whole.end()));
    }
    out
}

/// A C text with only its comments blanked, every byte in its place: two arms may differ in
/// nothing but a string.
fn with_strings(raw: &str) -> String {
    let blank = |m: &regex::Captures| match &m[0] {
        text if text.starts_with('"') => text.to_owned(),
        comment => comment
            .bytes()
            .map(|b| if b == b'\n' { '\n' } else { ' ' })
            .collect(),
    };
    COMMENT_OR_TEXT.replace_all(raw, blank).into_owned()
}

/// The functions of a C or C++ file: a body opens with a brace in column 0 (or at the end of a
/// line that starts there) and closes with one. Not `twins::c_functions`, which has no C++ methods
/// and loses the rest of a file whose branches leave a brace open.
fn functions(src: &str) -> Vec<(String, Range<usize>)> {
    let text = twins::blank_c_first_branch_of_blanked(src);
    let bytes = text.as_bytes();
    let mut out: Vec<(String, Range<usize>)> = Vec::new();
    for m in BODY.find_iter(&text) {
        let brace = m.end() - 1;
        if out.last().is_some_and(|(_, r)| brace < r.end) {
            continue;
        }
        // Back over `const` and the like to the parameters, and over them to the name.
        let close = text[..brace]
            .trim_end_matches(|c: char| c.is_whitespace() || c.is_alphanumeric() || c == '_');
        if !close.ends_with(')') {
            continue;
        }
        let mut depth = 0i32;
        let Some(open) = (0..close.len()).rev().find(|&i| {
            depth += i32::from(bytes[i] == b')') - i32::from(bytes[i] == b'(');
            depth == 0
        }) else {
            continue;
        };
        let before = text[..open].trim_end();
        let name = before
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        let end = text[brace..]
            .find("\n}")
            .map_or(text.len(), |i| brace + i + 2);
        if !name.is_empty() {
            out.push((name.to_owned(), brace..end));
        }
    }
    out
}

fn arches_of(c_path: &Path) -> &'static [&'static str] {
    // i386 is user mode only since batch 527.
    let p = c_path.to_string_lossy();
    let kernel = ["ntoskrnl/", "hal/", "drivers/", "boot/"]
        .iter()
        .any(|d| p.starts_with(d))
        || (p.starts_with("win32ss/") && !p.contains("/gdi32/") && !p.starts_with("win32ss/user/"))
        || p.starts_with("win32ss/user/ntuser/");
    if kernel {
        &["x86_64", "aarch64"]
    } else {
        &["x86", "x86_64", "aarch64"]
    }
}

/// What a Rust text knows about the architecture: the sets its cfgs draw, and whether it asks
/// in a way that is not read here (a size at run time, a cfg with something else in it).
#[derive(Default)]
struct Knows {
    sets: Vec<Vec<String>>,
    other: bool,
}
fn knows(raw: &str) -> Knows {
    let mut out = Knows {
        other: RUNTIME.is_match(raw),
        ..Default::default()
    };
    for m in RUST_CFG
        .captures_iter(raw)
        .filter(|m| m[1].contains("target_"))
    {
        match rust_set(&m[1]) {
            Some(s) => out.sets.push(s),
            None => {
                out.other |= m[1].contains("target_arch") || m[1].contains("target_pointer_width")
            }
        }
    }
    out
}

/// The files and folders that a `#[cfg(target_..)] mod x;` leaves to some architectures.
fn gated(rust: &[&SourceFile]) -> Vec<(PathBuf, Vec<String>)> {
    let mut out = Vec::new();
    for f in rust {
        for m in GATED_MOD.captures_iter(&f.text) {
            let Some(set) = rust_set(&m[1]) else { continue };
            let folder = f.path.parent().unwrap_or(Path::new(""));
            let stem = f
                .path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let base = match stem.as_str() {
                "mod" | "lib" | "main" => folder.to_path_buf(),
                _ => folder.join(stem),
            };
            match m.get(2) {
                Some(p) => out.push((folder.join(p.as_str()), set)),
                None => {
                    out.push((base.join(format!("{}.rs", &m[3])), set.clone()));
                    out.push((base.join(&m[3]), set));
                }
            }
        }
    }
    out
}

struct RustFile<'a> {
    file: &'a SourceFile,
    krate: String,
    blank: String,
    functions: Vec<twins::Function>,
}

pub(super) fn findings(c: &Corpus, rust: &[&SourceFile], sources: &[&SourceFile]) -> Vec<String> {
    let generated = |p: &Path| {
        let p = p.to_string_lossy();
        p.contains("bindgen")
            || p.contains("difftest")
            || p.contains("/types_")
            || p.ends_with("build.rs")
    };
    let raw: HashMap<&Path, &str> = sources
        .iter()
        .map(|f| (f.path.as_path(), &*f.text))
        .collect();
    // The C side: each architecture branch in a function body.
    let c_side: Vec<(&Path, String, String, Vec<(String, String)>)> = c
        .c_twins()
        .files()
        .collect::<Vec<_>>()
        .into_par_iter()
        .filter(|(p, src)| {
            !(p.starts_with("tools") || p.starts_with("modules")) && ARCH_WORD.is_match(src)
        })
        .flat_map_iter(|(path, src)| {
            let functions = functions(src);
            let text = raw
                .get(path)
                .map(|t| with_strings(t))
                .filter(|t| t.len() == src.len());
            let text = text.unwrap_or_else(|| src.to_owned());
            chains(src).into_iter().filter_map(move |ch| {
                let (name, _) = functions.iter().find(|(_, r)| r.contains(&ch.at))?;
                let parts = ch.parts(&text, arches_of(path));
                (!parts.is_empty()).then(|| (path, name.clone(), ch.head.clone(), parts))
            })
        })
        .collect();
    let wanted: HashSet<&str> = c_side.iter().map(|x| x.1.as_str()).collect();
    let files: Vec<RustFile> = rust
        .par_iter()
        .filter(|f| !generated(&f.path))
        .filter_map(|f| {
            let here = f.text.contains("target_")
                || WORD.find_iter(&f.text).any(|w| wanted.contains(w.as_str()));
            here.then(|| {
                let blank = twins::blank_rust(&f.text);
                let functions = twins::rust_functions(&blank, &f.path);
                RustFile {
                    file: f,
                    krate: twins::crate_of(&f.path),
                    blank,
                    functions,
                }
            })
        })
        .collect();
    // Names whose meaning depends on the architecture, per crate; a `-sys` crate's are everyone's.
    let mut arch_names: HashMap<&str, HashSet<String>> = HashMap::new();
    for f in &files {
        let krate = if f.krate.ends_with("-sys") {
            ""
        } else {
            f.krate.as_str()
        };
        let names = arch_names.entry(krate).or_default();
        for m in ARCH_ITEM.captures_iter(&f.file.text) {
            names.insert(m[1].to_owned());
        }
        for g in &f.functions {
            let k = knows(&f.file.text[g.body_start..g.body_start + g.body.len()]);
            if k.other || !k.sets.is_empty() {
                names.insert(g.name.clone());
            }
        }
    }
    for names in arch_names.values_mut() {
        names.remove("_");
        names.remove("zeroed"); // core::mem's is meant
    }
    let empty = HashSet::new();
    let by_arch = |krate: &str, name: &str| {
        arch_names.get(krate).unwrap_or(&empty).contains(name)
            || arch_names.get("").unwrap_or(&empty).contains(name)
    };
    let mut definitions: HashMap<&str, Vec<(&RustFile, &twins::Function)>> = HashMap::new();
    for f in &files {
        for g in &f.functions {
            if wanted.contains(g.name.as_str()) {
                definitions.entry(&g.name).or_default().push((f, g));
            }
        }
    }
    let mut in_c: HashMap<&str, HashSet<&Path>> = HashMap::new();
    for (path, src) in c.c_twins().files() {
        for m in WORD.find_iter(src).filter(|m| wanted.contains(m.as_str())) {
            if src[m.end()..].trim_start().starts_with('(')
                && src[..m.start()]
                    .rfind('\n')
                    .is_some_and(|i| !src[i + 1..m.start()].starts_with([' ', '\t']))
            {
                in_c.entry(m.as_str()).or_default().insert(path);
            }
        }
    }
    let gates = gated(rust);
    let mut out = BTreeSet::new();
    for (path, name, head, parts) in &c_side {
        let twin = twins::Function {
            name: name.clone(),
            path: path.to_path_buf(),
            line: 0,
            body: String::new(),
            body_start: 0,
            params: String::new(),
            ret: String::new(),
        };
        let named = definitions
            .get(name.as_str())
            .map_or(&[][..], Vec::as_slice);
        let mut here: Vec<_> = named
            .iter()
            .filter(|(f, _)| twins::same_module(&f.file.path, &twin))
            .collect();
        // base/setup/lib is setuplib-rust: a name that stands once on each side is the same function.
        if here.is_empty()
            && named.len() == 1
            && in_c
                .get(name.as_str())
                .is_some_and(|files| files.len() == 1)
        {
            here.extend(named);
        }
        let Some(most) = here
            .iter()
            .map(|(f, _)| twins::affinity(&f.file.path, &twin))
            .max()
        else {
            continue;
        };
        let best: Vec<_> = here
            .into_iter()
            .filter(|(f, _)| twins::affinity(&f.file.path, &twin) == most)
            .collect();
        // Two definitions in one place are the two sides of a cfg.
        let [(f, g)] = best[..] else { continue };
        // The Rust may follow another C file with a function of this name.
        let known = c.c_twins().get(name);
        if known.iter().any(|t| t.path == *path)
            && twins::prefer(&f.file.path, known)
                .first()
                .is_some_and(|t| t.path != *path)
        {
            continue;
        }
        let raw = &f.file.text[g.body_start..g.body_start + g.body.len()];
        let line = f.file.text[..g.body_start].matches('\n').count() + 1;
        let above: String = f
            .file
            .text
            .lines()
            .take(line)
            .skip(line.saturating_sub(12))
            .collect::<Vec<_>>()
            .join("\n");
        if above.contains(NOLINT) || raw.contains(NOLINT) {
            continue;
        }
        // The architectures this file is built for.
        let built = |a: &String| {
            gates
                .iter()
                .all(|(p, set)| !f.file.path.starts_with(p) || set.contains(a))
        };
        if !parts.iter().any(|(a, b)| built(a) && built(b)) {
            continue;
        }
        let k = knows(raw);
        let apart =
            |(a, b): &(String, String)| k.sets.iter().any(|s| s.contains(a) != s.contains(b));
        let helper = || {
            WORD.find_iter(&g.body)
                .any(|w| w.as_str() != name && by_arch(&f.krate, w.as_str()))
        };
        if k.other || parts.iter().any(apart) || by_arch_item(&f.file.text, name) || helper() {
            continue;
        }
        out.insert(format!(
            "{}:{}: arch-branch-lost {name} ({} {})",
            f.file.path.display(),
            g.line,
            path.display(),
            head
        ));
    }
    let all: Vec<&SourceFile> = rust
        .iter()
        .filter(|f| !generated(&f.path))
        .copied()
        .collect();
    out.extend(lost_defines(c, &all, sources));
    out.extend(
        all.par_iter()
            .flat_map_iter(|f| arch_literals(f, sources))
            .collect::<Vec<_>>(),
    );
    out.into_iter().collect()
}

/// Is `name` itself declared under an architecture cfg in this file?
fn by_arch_item(text: &str, name: &str) -> bool {
    ARCH_ITEM.captures_iter(text).any(|m| m[1].trim() == name)
}

fn lost_defines(c: &Corpus, files: &[&SourceFile], headers: &[&SourceFile]) -> Vec<String> {
    let blanked: Vec<(&Path, String)> = headers
        .par_iter()
        .filter(|h| h.path.extension().is_some_and(|e| e == "h"))
        .filter(|h| ARCH_WORD.is_match(&h.text))
        .map(|h| (h.path.as_path(), twins::blank_c(&h.text)))
        .collect();
    let all = blanked
        .iter()
        .map(|(p, t)| (*p, t.as_str()))
        .chain(c.c_twins().files());
    let mut defines: HashMap<String, Vec<(&Path, String)>> = HashMap::new();
    for (path, src) in all.filter(|(_, t)| ARCH_WORD.is_match(t)) {
        for ch in chains(src) {
            let value = |arch: &str| -> HashMap<String, String> {
                C_DEFINE
                    .captures_iter(ch.text(src, arch))
                    .map(|m| (m[1].to_owned(), m[2].split_whitespace().collect::<String>()))
                    .collect()
            };
            let arches = arches_of(path);
            let per: Vec<_> = arches.iter().map(|a| value(a)).collect();
            for (name, v) in per.iter().flatten() {
                // Only a number: an expression may come out the same.
                if per
                    .iter()
                    .all(|p| p.get(name).is_some_and(|x| number(x).is_some()))
                    && per.iter().any(|p| number(&p[name]) != number(v))
                {
                    defines
                        .entry(name.clone())
                        .or_default()
                        .push((path, ch.head.clone()));
                }
            }
        }
    }
    let one = |f: &&SourceFile| {
        let mut out = Vec::new();
        // The index is by the raw text first: blanking every Rust file costs more than the rest.
        let named = |t: &str| {
            RUST_CONST
                .captures_iter(t)
                .any(|m| defines.contains_key(&m[1]))
        };
        if !named(&f.text) {
            return out;
        }
        for m in RUST_CONST.captures_iter(&twins::blank_rust(&f.text)) {
            let at = m.get(1).unwrap();
            let Some(places) = defines.get(at.as_str()) else {
                continue;
            };
            if number(m[2].trim()).is_none() {
                continue;
            }
            let Some((path, head)) = places.iter().find(|(p, _)| {
                let twin = twins::Function {
                    name: String::new(),
                    path: p.to_path_buf(),
                    line: 0,
                    body: String::new(),
                    body_start: 0,
                    params: String::new(),
                    ret: String::new(),
                };
                p.starts_with("sdk/include") || twins::same_module(&f.path, &twin)
            }) else {
                continue;
            };
            if under_cfg(&f.text, m.get(0).unwrap().start()) {
                continue;
            }
            // A value that differs from the C's on purpose says so for scan_const_vs_clang.
            let rest = f.text[at.start()..].lines().next().unwrap_or("");
            if rest.contains("nolint: const-vs-clang") || rest.contains(NOLINT) {
                continue;
            }
            let line = f.text[..at.start()].matches('\n').count() + 1;
            out.push(format!(
                "{}:{line}: arch-define-lost {} ({} {head})",
                f.path.display(),
                at.as_str(),
                path.display()
            ));
        }
        out
    };
    files.par_iter().flat_map_iter(one).collect()
}

fn number(text: &str) -> Option<u64> {
    let t = text
        .trim()
        .trim_matches(['(', ')'])
        .trim_end_matches(['U', 'L', 'u', 'l']);
    t.strip_prefix("0x")
        .or(t.strip_prefix("0X"))
        .map_or_else(|| t.parse().ok(), |h| u64::from_str_radix(h, 16).ok())
}

/// Does an architecture cfg stand above the item at `at`, whose attributes may take several lines?
fn under_cfg(text: &str, at: usize) -> bool {
    let item = text[..at].rfind([';', '}', '{']).map_or(0, |i| i + 1);
    text[item..at].contains("target_") || text[item..at].contains(NOLINT)
}

/// The C spells `L"ProgramFilesDir (x86)"` out on every architecture; `L"Section." CurrentArchitecture`
/// it does not, and its Rust literal is one architecture's.
fn arch_literals(f: &SourceFile, sources: &[&SourceFile]) -> Vec<String> {
    let mut out = Vec::new();
    for m in UTF16.captures_iter(&f.text) {
        let word: Option<String> = NUMBER
            .find_iter(&m[2])
            .map(|n| {
                number(n.as_str())
                    .and_then(|n| char::from_u32(n as u32))
                    .filter(|c| *c != '\0')
            })
            .take_while(Option::is_some)
            .collect();
        let Some(word) = word.filter(|w| ARCH_TEXT.is_match(w)) else {
            continue;
        };
        if under_cfg(&f.text, m.get(0).unwrap().start()) {
            continue;
        }
        let letters = word.chars().map(|c| format!("'{c}',")).collect::<String>();
        let spelled = format!("\"{}\"", word.replace('\\', "\\\\"));
        let here = |c: &&SourceFile| {
            let twin = twins::Function {
                name: String::new(),
                path: c.path.clone(),
                line: 0,
                body: String::new(),
                body_start: 0,
                params: String::new(),
                ret: String::new(),
            };
            twins::same_module(&f.path, &twin)
        };
        if sources
            .par_iter()
            .any(|c| (c.text.contains(&spelled) || c.text.contains(&letters)) && here(c))
        {
            continue;
        }
        let line = f.text[..m.get(0).unwrap().start()].matches('\n').count() + 1;
        out.push(format!(
            "{}:{line}: arch-in-literal {} {word:?}",
            f.path.display(),
            &m[1]
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::{rules::cfg_vs_c::CfgVsC, Corpus, Rule, SourceFile};

    fn run(files: &[(&str, &str)]) -> Vec<String> {
        let files = files
            .iter()
            .map(|(p, t)| SourceFile::new((*p).into(), (*t).into()))
            .collect();
        CfgVsC.run(&Corpus::new(".".into(), files)).unwrap()
    }
    const SETUP_C: &str = "static BOOL\nGetComputerIdentifier(\n    PWSTR Identifier)\n{\n    SYSTEM_INFO SystemInfo;\n#ifndef _M_AMD64\n    Identifier = L\"UP\";\n#else\n    Identifier = L\"MP\";\n#endif\n    return TRUE;\n}\n";
    fn setup(rust: &str) -> Vec<String> {
        run(&[
            ("base/setup/lib/settings.c", SETUP_C),
            ("sdk/lib/rust/setuplib-rust/Cargo.toml", "[package]"),
            ("sdk/lib/rust/setuplib-rust/src/setuplib/settings.rs", rust),
        ])
    }

    #[test]
    fn a_dropped_branch_is_found_where_folder_and_crate_are_named_differently() {
        let got = setup(
            "unsafe fn GetComputerIdentifier(i: PWSTR) -> BOOL {\n    set(i, UP);\n    1\n}\n",
        );
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("settings.rs:1: arch-branch-lost GetComputerIdentifier"),
            "{got:?}"
        );
    }
    #[test]
    fn a_cfg_a_run_time_question_and_a_helper_all_answer_the_branch() {
        for body in [
            "if cfg!(target_arch = \"x86_64\") { set(i, MP) } else { set(i, UP) }",
            "if usize::BITS == 64 { set(i, MP) } else { set(i, UP) }",
            "set(i, KERNEL)",
        ] {
            let got = setup(&format!(
                "#[cfg(target_arch = \"x86_64\")]\nconst KERNEL: u32 = 1;\n#[cfg(not(target_arch = \"x86_64\"))]\nconst KERNEL: u32 = 0;\nunsafe fn GetComputerIdentifier(i: PWSTR) -> BOOL {{\n    {body};\n    1\n}}\n"
            ));
            assert!(got.is_empty(), "{body}: {got:?}");
        }
    }
    #[test]
    fn a_cfg_that_parts_other_architectures_does_not_answer_it() {
        // A driver is built for amd64 and arm64; asking for x86 tells those two apart no more.
        let with = |arch: &str| {
            run(&[
            ("drivers/input/i8042prt/hwhacks.c", "VOID\nInitializeHwHacks(VOID)\n{\n#ifdef _M_AMD64\n    AskTheHypervisor();\n#endif\n}\n"),
            ("sdk/lib/rust/i8042prt-rust/Cargo.toml", "[package]"),
            ("sdk/lib/rust/i8042prt-rust/src/hwhacks.rs", &format!("unsafe fn InitializeHwHacks() {{\n    #[cfg(target_arch = \"{arch}\")]\n    ask();\n}}\n")),
        ])
        };
        assert!(
            with("x86").iter().any(|l| l.contains("arch-branch-lost")),
            "{:?}",
            with("x86")
        );
        assert!(
            !with("x86_64")
                .iter()
                .any(|l| l.contains("arch-branch-lost")),
            "{:?}",
            with("x86_64")
        );
    }
    #[test]
    fn a_method_and_a_literal_of_rapps_are_found() {
        let got = run(&[
            ("base/applications/rapps/configparser.cpp", "BOOL\nCConfigParser::ReadSection(CStringW &Out)\n{\n#ifndef _M_IX86\n    Read(L\"Section.\" CurrentArchitecture);\n#endif\n    return FALSE;\n}\n"),
            ("sdk/lib/rust/rapps-rust/Cargo.toml", "[package]"),
            ("sdk/lib/rust/rapps-rust/src/rapps/configparser_cpp_h.rs", "static S: [u16; 5] = [0x2e, 0x78, 0x38, 0x36, 0];\nunsafe fn ReadSection(o: PVOID) -> BOOL {\n    0\n}\n"),
        ]);
        assert_eq!(got.len(), 2, "{got:?}");
        assert!(
            got.iter().any(|l| l.contains("arch-in-literal S \".x86\"")),
            "{got:?}"
        );
        assert!(
            got.iter()
                .any(|l| l.contains(":2: arch-branch-lost ReadSection")),
            "{got:?}"
        );
    }
    #[test]
    fn a_literal_the_c_spells_out_is_the_cs_own() {
        let got = run(&[
            (
                "dll/win32/setupapi/devinst.c",
                "static const WCHAR Arch[] = {'x','8','6',0};\n",
            ),
            ("sdk/lib/rust/setupapi-rust/Cargo.toml", "[package]"),
            (
                "sdk/lib/rust/setupapi-rust/src/setupapi/devinst.rs",
                "static Arch: [WCHAR; 4] = [0x78u16, 0x38, 0x36, 0];\n",
            ),
        ]);
        assert!(got.is_empty(), "{got:?}");
    }
    #[test]
    fn a_number_defined_per_architecture_needs_a_cfg() {
        let header = "#ifdef _WIN64\n#define POOL_BLOCK 16\n#else\n#define POOL_BLOCK 8\n#endif\n";
        let with = |rust: &str| {
            run(&[
                ("sdk/include/ndk/mm.h", header),
                ("sdk/lib/rust/kdbg-rust/Cargo.toml", "[package]"),
                ("sdk/lib/rust/kdbg-rust/src/kdbg.rs", rust),
            ])
        };
        let got = with("const POOL_BLOCK: usize = 8;\n");
        assert!(
            got.len() == 1 && got[0].contains("arch-define-lost POOL_BLOCK"),
            "{got:?}"
        );
        assert!(with("#[cfg(target_arch = \"x86\")]\nconst POOL_BLOCK: usize = 8;\n#[cfg(not(target_arch = \"x86\"))]\nconst POOL_BLOCK: usize = 16;\n").is_empty());
    }
    #[test]
    fn a_file_built_for_one_architecture_has_nothing_to_tell_apart() {
        let with = |gate: &str| {
            run(&[
            ("win32ss/gdi/gdi32/objects/efloat.c", "void\nFtoEF(float f)\n{\n#ifdef _M_IX86\n    a = f;\n#else\n    b = f;\n#endif\n}\n"),
            ("sdk/lib/rust/gdi32-rust/Cargo.toml", "[package]"),
            ("sdk/lib/rust/gdi32-rust/src/lib.rs", "pub mod objects;\n"),
            ("sdk/lib/rust/gdi32-rust/src/objects/mod.rs", &format!("{gate}pub mod efloat;\n")),
            ("sdk/lib/rust/gdi32-rust/src/objects/efloat.rs", "pub fn FtoEF(f: u32) {\n    a = f;\n}\n"),
        ])
        };
        assert!(with("#[cfg(target_arch = \"x86\")]\n").is_empty());
        assert_eq!(with("").len(), 1);
    }
}
