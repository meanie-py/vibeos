//! The textual C-twin oracle shared by source rules, ported from tools/c_twin.py.
//! Inputs are already-loaded source snapshots; tracking and traversal belong to Corpus.
use crate::SourceFile;
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub path: PathBuf,
    pub line: usize,
    pub body: String,
    pub body_start: usize,
    pub params: String,
    pub ret: String,
}
static C_IGNORED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])+'"#).unwrap()
});
/// Comments, strings and chars of a Rust file. Raw strings come before the ordinary ones: a backslash
/// in them escapes nothing, so `br"\UNC\"` ends at its last quote. Read as an ordinary string it ran
/// on to the next quote in the file, and every rule lost the code between (2026-12-26). The regex
/// crate has no back-references, so each number of `#` is spelled out.
pub static RS_IGNORED: LazyLock<Regex> = LazyLock::new(|| {
    let raw = (0..=12).map(|n| "#".repeat(n)).map(|h| format!("{h}\".*?\"{h}")).collect::<Vec<_>>().join("|");
    Regex::new(&(format!(r"(?s)//[^\n]*|/\*.*?\*/|\b[bc]?r(?:{raw})|") + r#"[bc]?"(?:\\.|[^"\\])*"|b?'(?:\\.|[^'\\\n])'"#)).unwrap()
});
static RS_FN: LazyLock<Regex> =
    // The generics may hold a closure bound (`<F: FnOnce() -> T>`, whose `->` is not the
    // closing `>`) and one level of nesting (`<T: Into<U>>`).
    LazyLock::new(|| {
        Regex::new(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:<(?:->|[^<>{]|<[^<>{]*>)*>)?\s*\(").unwrap()
    });
static NAME_PAREN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Za-z_]\w*)\s*\(").unwrap());
static C_DECOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:WINAPIV?|NTAPI|APIENTRY|FASTCALL|STDCALL|CALLBACK|PASCAL|CDECL|EXTERN_C|NTSYSAPI|NTKERNELAPI|NTHALAPI|W32KAPI|DECLSPEC_\w+|INIT_FUNCTION|CODE_SEG|static|inline|extern|__\w+|_\w+_|_In\w*|_Out\w*|_Must_\w+|_Success_|_Check_return_|_IRQL_\w+)$").unwrap()
});
static PARENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\([^()]*\)").unwrap());
static RETURN_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_]\w*|\*").unwrap());
static WORD_SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9]+").unwrap());
const C_KEYWORDS: &[&str] = &[
    "if", "while", "for", "switch", "return", "sizeof", "do", "else", "case",
];
fn blank(text: &str, pattern: &Regex) -> String {
    let mut bytes = text.as_bytes().to_vec();
    for m in pattern.find_iter(text) {
        for b in &mut bytes[m.range()] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    }
    String::from_utf8(bytes).expect("masking entire matches preserves UTF-8")
}
pub fn blank_c(text: &str) -> String {
    blank(text, &C_IGNORED)
}
/// `blank_c`, plus every `#elif`/`#else` arm blanked so only the first branch of each
/// preprocessor chain remains. Function bodies often balance their braces only per branch
/// (`#if X { ... #else { ... #endif }`), and `defined_names` stops at the first body whose braces
/// do not match: fastfat's `FatCommonRead` made the whole rest of read.c invisible to every
/// C-twin rule. Used to LOCATE definitions only; bodies keep every arm (see from_files).
pub fn blank_c_first_branch(text: &str) -> String {
    blank_c_first_branch_of_blanked(&blank_c(text))
}
pub(crate) fn blank_c_first_branch_of_blanked(blanked: &str) -> String {
    let mut out = String::with_capacity(blanked.len());
    // One entry per open conditional: is this line inside a later (#elif/#else) arm?
    let mut alternate: Vec<bool> = Vec::new();
    for line in blanked.split_inclusive('\n') {
        let directive = line.trim_start().strip_prefix('#').map(|d| d.trim_start());
        let word = directive.map(|d| d.split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or(""));
        match word {
            Some("if" | "ifdef" | "ifndef") => alternate.push(false),
            Some("elif" | "else") => {
                if let Some(top) = alternate.last_mut() {
                    *top = true;
                }
            }
            Some("endif") => {
                alternate.pop();
            }
            _ => {}
        }
        let hidden = alternate.iter().any(|&a| a) || matches!(word, Some("elif" | "else" | "endif"));
        if hidden {
            out.extend(line.chars().map(|c| if c == '\n' { '\n' } else { ' ' }));
        } else {
            out.push_str(line);
        }
    }
    out
}
pub fn blank_rust(text: &str) -> String {
    blank(text, &RS_IGNORED)
}
/// The index just past the matching `}`, or None for an incomplete body.
pub fn match_brace(text: &str, open_at: usize) -> Option<usize> {
    matching(text, open_at, b'{', b'}').map(|at| at + 1)
}
fn matching(text: &str, open_at: usize, opener: u8, closer: u8) -> Option<usize> {
    let mut depth: isize = 0;
    for (offset, &b) in text.as_bytes().get(open_at..)?.iter().enumerate() {
        if b == opener {
            depth += 1;
        } else if b == closer {
            depth -= 1;
            if depth == 0 {
                return Some(open_at + offset);
            }
        }
    }
    None
}
fn return_type(text: &str, name_at: usize) -> String {
    let prefix = &text[..name_at];
    let lo = prefix.rfind([';', '}', '{']).map_or(0, |at| at + 1);
    let seg = text[lo..name_at]
        .split('\n')
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let seg = PARENS.replace_all(&seg, " ");
    RETURN_WORD
        .find_iter(&seg)
        .filter(|word| !C_DECOR.is_match(word.as_str()))
        .last()
        .map_or(String::new(), |word| word.as_str().into())
}
pub fn rust_functions(text: &str, path: &Path) -> Vec<Function> {
    let newlines: Vec<_> = text.match_indices('\n').map(|(at, _)| at).collect();
    let mut out = Vec::new();
    for m in RS_FN.captures_iter(text) {
        let whole = m.get(0).unwrap();
        let Some(close) = matching(text, whole.end() - 1, b'(', b')') else {
            continue;
        };
        let Some(brace_offset) = text[close..].find('{') else {
            continue;
        };
        let brace = close + brace_offset;
        if text[close..]
            .find(';')
            .is_some_and(|semi| close + semi < brace)
        {
            continue;
        }
        let Some(end) = match_brace(text, brace) else {
            continue;
        };
        out.push(Function {
            name: m[1].into(),
            path: path.into(),
            line: newlines.partition_point(|&at| at < whole.start()) + 1,
            body: text[brace..end].into(),
            body_start: brace,
            params: text[whole.end()..close].into(),
            ret: return_type(text, whole.start()),
        });
    }
    out
}
pub fn enclosing(functions: &[Function], at: usize) -> Option<&Function> {
    functions
        .iter()
        .filter(|f| f.body_start <= at && at < f.body_start + f.body.len())
        .max_by_key(|f| f.body_start)
}
fn definition_brace(text: &str, close: usize) -> Option<usize> {
    let at = text.as_bytes()[close + 1..]
        .iter()
        .position(|b| b"{;=,)".contains(b))?
        + close
        + 1;
    (text.as_bytes()[at] == b'{').then_some(at)
}
pub fn c_functions(text: &str, path: &Path, names: &HashSet<String>) -> Vec<Function> {
    if names.is_empty() {
        return Vec::new();
    }
    // All names harvested by defined_names use this identifier grammar. Match
    // once and filter names rather than compiling a large alternation per file.
    // Preserve the public helper's behavior for unusual explicitly supplied names.
    let fallback = if names.iter().all(|name| {
        let mut bytes = name.bytes();
        bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }) {
        None
    } else {
        let mut sorted: Vec<_> = names.iter().collect();
        sorted.sort();
        let alternatives = sorted
            .into_iter()
            .map(|name| regex::escape(name))
            .collect::<Vec<_>>()
            .join("|");
        Some(Regex::new(&format!(r"\b({alternatives})\s*\(")).expect("escaped C function names"))
    };
    let pattern = fallback.as_ref().unwrap_or(&NAME_PAREN);
    let newlines: Vec<_> = text.match_indices('\n').map(|(at, _)| at).collect();
    let mut out = Vec::new();
    for m in pattern.captures_iter(text) {
        let name = &m[1];
        if !names.contains(name) {
            continue;
        }
        if C_KEYWORDS.contains(&name) {
            continue;
        }
        let whole = m.get(0).unwrap();
        let before: String = text[..whole.start()]
            .chars()
            .rev()
            .take(3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let before = before.trim_end();
        if [".", "->", "=", ",", "(", "!", "&", "|", "+", "-", "?", ":"]
            .iter()
            .any(|suffix| before.ends_with(suffix))
        {
            continue;
        }
        let Some(close) = matching(text, whole.end() - 1, b'(', b')') else {
            continue;
        };
        let Some(brace) = definition_brace(text, close) else {
            continue;
        };
        let Some(end) = match_brace(text, brace) else {
            continue;
        };
        out.push(Function {
            name: name.into(),
            path: path.into(),
            line: newlines.partition_point(|&at| at < whole.start()) + 1,
            body: text[brace..end].into(),
            body_start: brace,
            params: text[whole.end()..close].into(),
            ret: return_type(text, whole.start()),
        });
    }
    out
}
/// Does a function carry the marker: in the comments right above it, or anywhere in its signature?
/// rustfmt gives a comment after the opening parenthesis a line of its own.
pub fn marked(text: &str, function: &Function, marker: &str) -> bool {
    let first = function.line - 1;
    let above = text.lines().take(first).collect::<Vec<_>>();
    let above = above.iter().rev().take_while(|l| {
        let l = l.trim_start();
        l.starts_with("//") || l.starts_with("#[")
    });
    let body = text[..function.body_start].matches('\n').count() + 1;
    let signature = text.lines().take(body).skip(first);
    above.copied().chain(signature).any(|l| l.contains(marker))
}
/// Definitions at file scope. Skipping bodies prevents calls from seeding the oracle.
pub fn defined_names(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0;
    let mut depth: isize = 0;
    while let Some(m) = NAME_PAREN.captures_at(text, pos) {
        let whole = m.get(0).unwrap();
        let gap = &text[pos..whole.start()];
        depth += gap.bytes().filter(|&b| b == b'{').count() as isize
            - gap.bytes().filter(|&b| b == b'}').count() as isize;
        depth = depth.max(0);
        pos = whole.end();
        if depth != 0 || C_KEYWORDS.contains(&&m[1]) {
            continue;
        }
        let Some(close) = matching(text, whole.end() - 1, b'(', b')') else {
            continue;
        };
        if let Some(brace) = definition_brace(text, close) {
            let Some(end) = match_brace(text, brace) else {
                break;
            };
            out.push(m[1].into());
            pos = end;
        } else {
            pos = close + 1;
        }
    }
    out
}
pub fn crate_of(path: &Path) -> String {
    let mut parts = path.components();
    while let Some(part) = parts.next() {
        if part.as_os_str() == "rust" {
            return parts.next().map_or(String::new(), |p| {
                p.as_os_str().to_string_lossy().into_owned()
            });
        }
    }
    String::new()
}
fn words(text: &str, excluded: &[&str]) -> HashSet<String> {
    WORD_SPLIT
        .split(&text.to_lowercase())
        .filter(|word| !excluded.contains(word))
        .map(str::to_owned)
        .collect()
}
/// File-type words, not module names. cppapp names a port `misc_cpp_h.rs`, so "cpp" and "h"
/// matched every C++ file in the tree: rshell's CRShellClassFactory::CreateInstance paired with
/// shdocvw/mrulist.cpp's (affinity 1, through "cpp") and inherited a null guard its own C never
/// had. misc.cpp's in-class definition is not indexed, so the right answer there is no twin.
const EXTENSION_WORDS: &[&str] = &["c", "cc", "cpp", "cxx", "h", "hpp", "hxx", "inl", "s"];
/// The repo-relative spelling of a Rust path. Callers pass the ABSOLUTE path
/// (`root.join(file.path)`), and the checkout's own directory then counted as module words:
/// in a worktree named `vibeos-framedyn`, mi-rust's `delete` had affinity 1 with
/// `dll/win32/framedyn/chstring.cpp`'s `operator delete`, and its "dropped null guard" was
/// a finding in that one worktree only. A twin's path is repo-relative, so this one must be.
fn repo_relative(path: &Path) -> PathBuf {
    if let Some(rel) = ROOT.get().and_then(|root| path.strip_prefix(root).ok()) {
        return rel.to_path_buf();
    }
    if path.is_absolute() {
        // No root recorded (a unit test, or a path from another checkout): the tree's own
        // layout starts at its first top-level directory a Rust crate can live under.
        let parts: Vec<_> = path.components().collect();
        if let Some(i) = parts.iter().position(|c| c.as_os_str() == "sdk") {
            return parts[i..].iter().collect();
        }
    }
    path.to_path_buf()
}
pub fn affinity(rust_path: &Path, twin: &Function) -> usize {
    let rust_path = &repo_relative(rust_path);
    let mut common = words(
        &rust_path.to_string_lossy(),
        &["", "src", "rust", "rs", "sdk", "lib"],
    );
    common.extend(words(&crate_of(rust_path), &["", "rust"]));
    let c_words = words(&twin.path.to_string_lossy(), EXTENSION_WORDS);
    common.intersection(&c_words).count()
}
pub fn same_module(rust_path: &Path, twin: &Function) -> bool {
    const EXCLUDED: &[&str] = &["", "rust", "sys", "src", "lib", "sdk"];
    let mut crate_words = words(&crate_of(rust_path), EXCLUDED);
    let twin_words = words(&twin.path.to_string_lossy(), EXCLUDED);
    if crate_words.contains("win32k") {
        // win32ss also holds the user-mode halves, which are their own crates. With
        // ntuser/draw.c retired, win32k's DrawFrameControl otherwise pairs with
        // user32's hook wrapper and inherits its __except.
        if twin_words.contains("user32") || twin_words.contains("gdi32") {
            return false;
        }
        crate_words.insert("win32ss".into());
    }
    if crate_words.contains("hal") {
        crate_words.insert("halx86".into());
    }
    !crate_words.is_disjoint(&twin_words)
}
/// The one twin to compare with: of the ones in the same module, the one whose path shares the
/// most words. `freeldr/arch/i386/hwacpi.c` and `arch/uefi/uefihw.c` both have a DetectAcpiBios;
/// two that share equally many settle nothing.
pub fn closest<'a>(rust_path: &Path, twins: &'a [Function]) -> Option<&'a Function> {
    let here: Vec<_> = twins.iter().filter(|t| same_module(rust_path, t)).collect();
    let most = here.iter().map(|t| affinity(rust_path, t)).max()?;
    let mut best = here.into_iter().filter(|t| affinity(rust_path, t) == most);
    let one = best.next()?;
    best.next().is_none().then_some(one)
}
/// The repo root the corpus was loaded from, for reading a twin's CMakeLists.txt.
static ROOT: OnceLock<PathBuf> = OnceLock::new();
pub fn set_root(root: &Path) {
    let _ = ROOT.set(root.to_path_buf());
}
pub(crate) fn root() -> &'static Path {
    ROOT.get().map_or(Path::new("."), PathBuf::as_path)
}
/// Does the CMakeLists.txt beside `c_path` name `krate` (`ddraw-rust`)? A cohab flip writes
/// "replaced by Rust (sdk/lib/rust/<crate>/...)" there, which settles a tie between two C
/// trees defining the same names: ddraw-rust ports dll/directx/wine/ddraw, not the
/// never-built dll/directx/ddraw that sorts first and carries __except handlers Wine's lacks.
fn cmake_names(c_path: &Path, krate: &str) -> bool {
    static SEEN: LazyLock<Mutex<HashMap<PathBuf, String>>> = LazyLock::new(Default::default);
    if krate.is_empty() {
        return false;
    }
    let Some(dir) = c_path.parent() else { return false };
    let mut seen = SEEN.lock().unwrap();
    let text = seen.entry(dir.to_path_buf()).or_insert_with(|| {
        let root = ROOT.get().map_or(Path::new("."), PathBuf::as_path);
        std::fs::read_to_string(root.join(dir).join("CMakeLists.txt")).unwrap_or_default()
    });
    names_crate(text, krate)
}
/// `krate` appears in `text` as a whole name: `ddraw-rust` not inside `myddraw-rust`.
fn names_crate(text: &str, krate: &str) -> bool {
    text.match_indices(krate).any(|(i, m)| {
        let word = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        !text[..i].ends_with(word) && !text[i + m.len()..].starts_with(word)
    })
}
pub fn prefer<'a>(rust_path: &Path, twins: &'a [Function]) -> Vec<&'a Function> {
    // On an affinity tie the C file named like the Rust file wins before the path
    // order does: smss-csrss-rust's csrss.rs ties smss.c and csrss.c one word each,
    // and alphabetical order paired its `_main` with smss.c's.
    let stem = rust_path.file_stem();
    let same_stem = |f: &Function| f.path.file_stem() == stem;
    let krate = crate_of(rust_path);
    let owned = |f: &Function| cmake_names(&f.path, &krate);
    let mut out: Vec<_> = twins.iter().collect();
    out.sort_by(|a, b| {
        affinity(rust_path, b)
            .cmp(&affinity(rust_path, a))
            .then_with(|| owned(b).cmp(&owned(a)))
            .then_with(|| same_stem(b).cmp(&same_stem(a)))
            .then_with(|| a.path.cmp(&b.path))
    });
    out
}

/// A complete, immutable-snapshot C oracle plus a cache for known-file lookups.
/// `from_files` accepts only tracked sources supplied by the owner of the corpus.
/// Definitions are gated by defined_names before c_functions, as in Python's load().
pub struct CIndex {
    definitions: HashMap<String, Vec<Function>>,
    blanked: BTreeMap<PathBuf, String>,
    local: Mutex<HashMap<(PathBuf, String), Vec<Function>>>,
}
impl CIndex {
    pub fn from_files<'a>(files: impl IntoIterator<Item = &'a SourceFile>) -> Self {
        let mut blanked = BTreeMap::new();
        for file in files {
            if file.path.starts_with("sdk/lib/rust")
                || !file
                    .path
                    .extension()
                    .is_some_and(|ext| ext == "c" || ext == "cpp")
            {
                continue;
            }
            // Python strips REPO from C paths before computing affinity. Keep
            // snapshot keys relative so the checkout's own name cannot pair
            // unrelated functions merely because both live in that checkout.
            blanked.insert(file.path.clone(), blank_c(&file.text));
        }
        // Find definitions in the first-branch text (braces balance there), then cut each body
        // from the full text at the same span -- blanking preserves offsets -- so rules that read
        // a twin's `#else` arms (cfg_vs_c) still see them.
        let parsed: Vec<Vec<Function>> = blanked
            .par_iter()
            .map(|(path, full)| {
                let first = blank_c_first_branch_of_blanked(full);
                let names = defined_names(&first).into_iter().collect();
                let mut functions = c_functions(&first, path, &names);
                for f in &mut functions {
                    f.body = full[f.body_start..f.body_start + f.body.len()].to_owned();
                }
                functions
            })
            .collect();
        let mut definitions: HashMap<String, Vec<Function>> = HashMap::new();
        for functions in parsed {
            for function in functions {
                definitions
                    .entry(function.name.clone())
                    .or_default()
                    .push(function);
            }
        }
        Self {
            definitions,
            blanked,
            local: Mutex::new(HashMap::new()),
        }
    }
    pub fn get(&self, name: &str) -> &[Function] {
        self.definitions.get(name).map_or(&[], Vec::as_slice)
    }
    /// A C file's text with comments and literals blanked (offsets preserved), for rules that
    /// read a twin's surroundings, such as the struct that declares a field it dereferences.
    pub fn file_text(&self, path: &Path) -> Option<&str> {
        self.blanked.get(path).map(String::as_str)
    }
    /// Every indexed C file, as (path, blanked text).
    pub fn files(&self) -> impl Iterator<Item = (&Path, &str)> {
        self.blanked.iter().map(|(p, t)| (p.as_path(), t.as_str()))
    }
    /// Match Python's local lookup: unlike global get, this intentionally has no
    /// defined_names gate, because its caller has already identified the C file.
    pub fn in_file(&self, path: &Path, name: &str) -> Vec<Function> {
        let key = (path.to_owned(), name.to_owned());
        self.local
            .lock()
            .expect("C local index poisoned")
            .entry(key)
            .or_insert_with(|| {
                self.blanked
                    .get(path)
                    .filter(|text| text.contains(name))
                    .map_or_else(Vec::new, |text| {
                        c_functions(text, path, &HashSet::from([name.to_owned()]))
                    })
            })
            .clone()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_marker_counts_in_the_whole_signature_and_right_above() {
        let marked = |text: &str| {
            let all = super::rust_functions(&super::blank_rust(text), Path::new("a.rs"));
            super::marked(text, all.iter().find(|f| f.name == "f").unwrap(), "nolint: x")
        };
        assert!(marked("fn f(\n    // nolint: x\n    a: u32,\n) {\n}"));
        assert!(marked("// nolint: x (why)\n#[no_mangle]\nfn f() {\n}"));
        // Not another function's, nor one in the body.
        assert!(!marked("// nolint: x\nfn g() {}\nfn f() {\n}"));
        assert!(!marked("fn f() {\n    // nolint: x\n}"));
    }
    #[test]
    fn a_raw_string_ends_at_its_own_quote() {
        // Each time the code after the string has to stay, and the string has to go.
        for s in [r##"br"\UNC\""##, r##"r"\""##, r##"cr"a\""##, r###"r#"say "hi" to {"#"###, r###"br#"one " {"#"###, r##"b"\"{""##, r##""\\""##] {
            let text = format!("fn a() {{ f({s}); }}\nunsafe fn b() {{ g(\"q\") }}\n");
            let got = super::blank_rust(&text);
            assert_eq!(got.len(), text.len());
            assert!(got.contains("unsafe fn b() { g(") && !got.contains("UNC") && !got.contains('q'), "{s}: {got}");
            assert_eq!(got.matches('{').count(), 2, "{s}: {got}");
        }
        // An r that ends a name starts no raw string.
        assert!(super::blank_rust(r##"m!(for"\"", x)"##).contains(", x"));
    }
    #[test]
    fn a_cmake_naming_the_crate_owns_the_twin() {
        let cm = "# ddraw.c  # replaced by Rust (sdk/lib/rust/ddraw-rust/src/ddraw/ddraw.rs)\n";
        assert!(names_crate(cm, "ddraw-rust"));
        assert!(!names_crate(cm, "draw-rust"));
        assert!(!names_crate("myddraw-rust-x\n", "ddraw-rust"));
        assert!(!names_crate("", "ddraw-rust"));
    }

    use super::*;
    fn function(path: &str) -> Function {
        Function {
            name: "DriverEntry".into(),
            path: path.into(),
            line: 1,
            body: "{}".into(),
            body_start: 0,
            params: String::new(),
            ret: String::new(),
        }
    }
    #[test]
    fn a_file_extension_is_not_module_affinity() {
        let rust = Path::new("sdk/lib/rust/rshell-rust/src/rshell/misc_cpp_h.rs");
        assert_eq!(affinity(rust, &function("dll/win32/shdocvw/mrulist.cpp")), 0);
        assert_eq!(affinity(rust, &function("base/shell/rshell/misc.cpp")), 2);
    }
    #[test]
    fn masks_preserve_offsets_and_newlines() {
        let c = "// é\nBOOL Foo() { return '\\n'; /* two\nlines */ }";
        let masked = blank_c(c);
        assert_eq!(masked.len(), c.len());
        assert_eq!(
            masked
                .match_indices('\n')
                .map(|(i, _)| i)
                .collect::<Vec<_>>(),
            c.match_indices('\n').map(|(i, _)| i).collect::<Vec<_>>()
        );
        assert!(!masked.contains("é"));
        assert!(!blank_rust("b\"fn Fake() {}\"; b'x'; fn Real() {}").contains("Fake"));
    }
    #[test]
    fn definitions_skip_calls_prototypes_and_nested_bodies() {
        let text = blank_c("BOOL NTAPI Foo(int a) { Bar(a); if (a) { Baz(); } }\nvoid Prototype();\nvoid Bar(int a) { Foo(a); }\nstruct S { int (*member)(int); };\n");
        assert_eq!(defined_names(&text), vec!["Foo", "Bar"]);
        let names = HashSet::from(["Foo".into(), "Bar".into(), "Prototype".into()]);
        let parsed = c_functions(&text, Path::new("dll/example.c"), &names);
        assert_eq!(
            parsed
                .iter()
                .map(|f| (f.name.as_str(), f.ret.as_str()))
                .collect::<Vec<_>>(),
            vec![("Foo", "BOOL"), ("Bar", "void")]
        );
        assert_eq!(parsed[0].params, "int a");
        assert_eq!(parsed[0].body, "{ Bar(a); if (a) { Baz(); } }");
    }
    #[test]
    fn c_return_type_annotations_and_pointer_returns() {
        let source = "#define NOISE x\nBOOL\nCODE_SEG(\"INIT\") NTAPI _In_reads_(n) Foo(int n) {}\nchar * WINAPI Ptr(void) {}";
        let funcs = c_functions(
            &blank_c(source),
            Path::new("a.c"),
            &HashSet::from(["Foo".into(), "Ptr".into()]),
        );
        assert_eq!(
            funcs.iter().map(|f| f.ret.as_str()).collect::<Vec<_>>(),
            vec!["BOOL", "*"]
        );
    }
    #[test]
    fn rust_declarations_nested_functions_and_enclosing() {
        let text = blank_rust("extern \"C\" { fn Prototype(a: u32); }\nfn Outer<T>(a: T) { fn Inner() { call(); } }\nfn Broken( {");
        let functions = rust_functions(&text, Path::new("sdk/lib/rust/test-rust/src/lib.rs"));
        assert_eq!(
            functions
                .iter()
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>(),
            vec!["Outer", "Inner"]
        );
        assert_eq!(
            enclosing(&functions, text.find("call").unwrap())
                .unwrap()
                .name,
            "Inner"
        );
        assert!(enclosing(&functions, 0).is_none());
        assert_eq!(match_brace("{ x { y } }", 0), Some(11));
        assert_eq!(match_brace("{", 0), None);
    }
    #[test]
    fn preference_uses_stable_path_ties_and_module_aliases() {
        let rust = Path::new("sdk/lib/rust/win32k-rust/src/main.rs");
        let twins = vec![
            function("drivers/bus/acpi/main.c"),
            function("win32ss/main.c"),
            function("win32ss/other/main.c"),
        ];
        assert!(!same_module(rust, &twins[0]));
        assert!(same_module(rust, &twins[1]));
        assert!(!same_module(rust, &function("win32ss/user/user32/windows/draw.c")));
        assert!(!same_module(rust, &function("win32ss/gdi/gdi32/objects/dc.c")));
        assert!(same_module(
            Path::new("sdk/lib/rust/hal-rust/src/lib.rs"),
            &function("hal/halx86/generic.c")
        ));
        let order = prefer(rust, &twins);
        // main adds affinity but cannot establish same_module on its own.
        assert_eq!(order[0].path, Path::new("drivers/bus/acpi/main.c"));
        let tied = vec![function("dll/z.c"), function("dll/a.c")];
        assert_eq!(
            prefer(Path::new("sdk/lib/rust/unknown/src/lib.rs"), &tied)[0].path,
            Path::new("dll/a.c")
        );
        let mains = vec![
            function("base/system/smss/smss.c"),
            function("subsystems/csr/csrss/csrss.c"),
        ];
        assert_eq!(
            prefer(Path::new("sdk/lib/rust/smss-csrss-rust/src/csrss.rs"), &mains)[0].path,
            Path::new("subsystems/csr/csrss/csrss.c")
        );
    }
    #[test]
    fn global_index_keeps_file_scope_gate() {
        let file = SourceFile::new(
            "dll/a.c".into(),
            "void Outer() { callback() { } }\nvoid Real() {}".into(),
        );
        let index = CIndex::from_files([&file]);
        assert!(index.get("callback").is_empty());
        assert_eq!(index.get("Real").len(), 1);
        assert_eq!(
            affinity(
                Path::new("/checkout/sdk/lib/rust/unknown/src/lib.rs"),
                &index.get("Real")[0]
            ),
            0
        );
        assert_eq!(index.in_file(Path::new("dll/a.c"), "callback").len(), 1);
    }
    #[test]
    fn the_checkouts_own_directory_is_not_module_affinity() {
        let rust = Path::new("/home/u/vibeos-framedyn/sdk/lib/rust/mi-rust/src/options.rs");
        assert_eq!(affinity(rust, &function("dll/win32/framedyn/chstring.cpp")), 0);
        let rel = Path::new("sdk/lib/rust/mi-rust/src/options.rs");
        assert_eq!(affinity(rel, &function("dll/win32/framedyn/chstring.cpp")), 0);
    }
}
