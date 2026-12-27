//! A hand-written prelude `const` whose value is not what the module's own C compiles to.
//!
//! A port's prelude carries two kinds of constants. The generated blocks (`// ==== port ...
//! (generated` .. `// ==== end`) come from clang and are anchored. Everything else was typed by
//! a person or a model, and nothing anchored it: the facts seal and `port macros` only see names
//! the crate can NOT resolve, so a hand-written `S_OK`/`E_*`/`FOURCC_*`/`MEVT_*` shadows the
//! lookup that would have caught it, and scan_const_vs_island compares only against the bindgen
//! island, which has no `_HRESULT_TYPEDEF_(...)`-style expression macros. The winhttp, uxtheme
//! and winmm port lanes (2026-12-05) carried exactly such transcriptions. The class is older
//! than the ports: 61 invented kernel stop codes, and msvcrt's `_tzset` with every constant
//! permuted into the wrong slot, both compiled and linked.
//!
//! The authority is the compiler, asked the way rustconv's sdk_facts asks it (ported here, not
//! shelled out to): a probe TU `#include`s one of the module's own C sources under that source's
//! real compile command from THIS worktree's `build-<arch>/compile_commands.json`, then makes
//! clang print each name's value in a diagnostic: in C as a duplicated `case` label (`duplicate
//! case value '44'`), in C++ as an undefined template's argument (`rcv_show<44>`). A flipped TU
//! has no compile command of its own, so it borrows a same-directory sibling's (the cargo cells'
//! `<target>_shims` OBJECT libraries compile exactly those), as macro_authority does.
//!
//! Every built arch is probed; the comparison is modulo the declared Rust type's width on that
//! arch (`usize`/pointers are 32 bits on i386). A mismatch is a finding. A name clang declares
//! but cannot make an integer of (a pointer constant such as `HKEY_*`, a struct initialiser such
//! as `INIT_ONCE_STATIC_INIT`, a GUID, a string) and a Rust value this evaluator cannot fold are
//! LISTED as `const-vs-clang unevaluable:` report lines, which never fail. A name the C does not
//! declare at all is the crate's own and is only counted. A crate whose C twin cannot be probed
//! on any arch is a finding: an unanchored module must be visible, not silently skipped.
//!
//! Missing `build-amd64/compile_commands.json` is a hard failure (`fix: ./vibeos-cli build
//! --arch amd64`); i386/arm64 are probed when built, and the summary line says which were.
//! Generated inputs are never read from a sibling worktree; only the pinned toolchain may be.
use crate::{Corpus, Rule, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

pub struct ConstVsClang;

pub(crate) const ARCHES: [&str; 3] = ["i386", "amd64", "arm64"];
/// Builds run at this bind-mount path (tools/canon-run.sh); the compile db spells it.
const CANON: &str = "/tmp/vibeos";
pub(crate) const META: &[SourceSet] = &[SourceSet::tracked(
    "const-vs-clang-meta",
    &["cmake"],
    &["CMakeLists.txt"],
)];

impl Rule for ConstVsClang {
    fn name(&self) -> &'static str {
        "scan_const_vs_clang"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        META
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let metas: Vec<(PathBuf, &str)> = c
            .sources("const-vs-clang-meta")
            .map(|f| (f.path.clone(), f.text.as_str()))
            .collect();
        let timings = std::env::var_os("VIBEOS_LINT_TIMINGS").is_some();
        let t0 = std::time::Instant::now();
        let units = crate_units(&c.root, &metas)?;
        let t1 = std::time::Instant::now();
        let dbs = CompileDbs::load(&c.root)?;
        if timings {
            eprintln!(
                "TIMING\tscan_const_vs_clang:units\t{:.3}",
                (t1 - t0).as_secs_f64()
            );
            eprintln!(
                "TIMING\tscan_const_vs_clang:compile_dbs\t{:.3}",
                t1.elapsed().as_secs_f64()
            );
        }
        // By value: each crate's lazily parsed bindgen islands drop as soon as it is checked
        // rather than all ~567 living to the end (~0.9G of peak on 2026-12-10).
        let reports: Vec<UnitReport> = units
            .into_par_iter()
            .map(|u| {
                let t = std::time::Instant::now();
                let r = check_unit(&u, &dbs);
                if timings {
                    eprintln!(
                        "TIMING\tscan_const_vs_clang:{}\t{:.3}",
                        u.krate,
                        t.elapsed().as_secs_f64()
                    );
                }
                r
            })
            .collect();
        if timings {
            eprintln!(
                "TIMING\tscan_const_vs_clang:clang_runs={} cache_hits={}\t0",
                CLANG_RUNS.load(Ordering::Relaxed),
                CACHE_HITS.load(Ordering::Relaxed)
            );
        }
        Ok(render(&reports, &dbs))
    }
}

// ───────────────────────────── Rust side: the hand-written consts ─────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandConst {
    pub name: String,
    pub ty: String,
    pub expr: String,
    pub line: usize,
    /// The arches a `#[cfg(...)]` admits it on; None = every arch.
    pub arches: Option<BTreeSet<&'static str>>,
    /// A `#[cfg]` this file does not understand: the const is listed, never compared.
    pub cfg_unknown: bool,
    /// Repo-relative file, when not the crate's prelude (a module file's own const).
    pub file: Option<PathBuf>,
}

/// One boolean per line of `text`: is it inside a generated block?
pub fn generated_lines(text: &str) -> Vec<bool> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim_start();
        if !inside && t.starts_with("// ==== port ") && t.contains("(generated") {
            inside = true;
            out.push(true);
            continue;
        }
        if inside && t.starts_with("// ==== end") {
            inside = false;
            out.push(true);
            continue;
        }
        out.push(inside);
    }
    out
}

static DECL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*pub(?:\([^)\n]*\))?[ \t]+const[ \t]+([A-Za-z_]\w*)[ \t]*:").unwrap()
});
/// A module file's FILE-SCOPE const, public or not: jscript.rs's private-looking
/// `SUPPORTED_OPTIONS = 0x1 | 0x4 | 0x8` (the C's #define is 0xE) lived outside the prelude,
/// where this rule never looked (2026-12-08). Indented consts (fn-local, impl-associated) are
/// not translations of a C #define often enough to compare.
static MODULE_DECL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^(?:pub(?:\([^)\n]*\))?[ \t]+)?const[ \t]+([A-Za-z_]\w*)[ \t]*:").unwrap()
});

/// Every `pub const NAME: T = expr;` of `text`; `all` keeps the generated blocks' too.
pub fn consts(text: &str, all: bool) -> Vec<HandConst> {
    consts_by(text, all, &DECL)
}

/// Every file-scope `[pub] const NAME: T = expr;` of a module file (generated blocks skipped).
static WAIVER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"//.*\bnolint:\s*const-vs-clang\s*\(\S").unwrap());

pub fn module_consts(text: &str) -> Vec<HandConst> {
    consts_by(text, false, &MODULE_DECL)
}

fn consts_by(text: &str, all: bool, decl: &Regex) -> Vec<HandConst> {
    let generated = generated_lines(text);
    let blank = crate::twins::blank_rust(text);
    let bytes = blank.as_bytes();
    let mut out = Vec::new();
    let (mut line_count, mut counted) = (0usize, 0usize);
    for m in decl.captures_iter(&blank) {
        let whole = m.get(0).unwrap();
        // Counted incrementally: a 2 MB bindgen island holds tens of thousands of consts.
        line_count += blank[counted..whole.start()].matches('\n').count();
        counted = whole.start();
        let line = line_count;
        if !all && generated.get(line).copied().unwrap_or(false) {
            continue;
        }
        // Type: up to the `=` at bracket depth 0; value: up to the `;` at depth 0.
        let (mut i, mut depth, mut eq) = (whole.end(), 0i32, None);
        while i < bytes.len() {
            match bytes[i] {
                b'(' | b'[' | b'{' | b'<' => depth += 1,
                b')' | b']' | b'}' | b'>' => depth -= 1,
                b'=' if depth <= 0 => {
                    eq = Some(i);
                    break;
                }
                b';' => break,
                _ => {}
            }
            i += 1;
        }
        let Some(eq) = eq else { continue };
        let (mut j, mut depth) = (eq + 1, 0i32);
        while j < bytes.len() {
            match bytes[j] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                b';' if depth <= 0 => break,
                _ => {}
            }
            j += 1;
        }
        if j >= bytes.len() {
            continue;
        }
        // `// nolint: const-vs-clang (why)` on the const's last line waives a deliberate
        // divergence where the reader sees it; the reason is required. Only this rule's own
        // waiver counts: a const-contradiction one says two crates' same-named consts are
        // different things, not that this value may differ from its C. Kept beside the code
        // rather than in the baseline, which --update-baseline regenerates.
        let end_line = text[..j].rfind('\n').map_or(0, |p| p + 1);
        let tail = &text[end_line..text[j..].find('\n').map_or(text.len(), |p| j + p)];
        if WAIVER.is_match(tail) {
            continue;
        }
        let (arches, cfg_unknown) = cfg_of(&text[..whole.start()]);
        out.push(HandConst {
            name: m[1].to_owned(),
            ty: squash(&blank[whole.end()..eq]),
            expr: squash(&blank[eq + 1..j]),
            line: line + 1,
            arches,
            cfg_unknown,
            file: None,
        });
    }
    out
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `#[cfg(...)]` attributes directly above a declaration (`before` ends at it).
/// Comment lines between an attribute and its item do not detach it: ntoskrnl's 64-bit
/// `PDE_TOP` has a `#[cfg(any(x86_64, aarch64))]`, then two lines of comment, then the
/// const. Stopping at the comment judged that const on i386 too, where its 512^3*8 wraps a
/// 32-bit usize to 0xC02FFFFF, and reported a mismatch the Rust does not have.
fn cfg_of(before: &str) -> (Option<BTreeSet<&'static str>>, bool) {
    let mut set: Option<BTreeSet<&'static str>> = None;
    let mut unknown = false;
    for line in before.lines().rev() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        if !t.starts_with("#[") {
            break;
        }
        if let Some(inner) = t.strip_prefix("#[cfg(").and_then(|s| s.strip_suffix(")]")) {
            match cfg_eval(inner) {
                Some(a) => {
                    set = Some(match set {
                        Some(s) => s.intersection(&a).copied().collect(),
                        None => a,
                    })
                }
                None => unknown = true,
            }
        }
    }
    (set, unknown)
}

/// The arch set a cfg predicate admits, or None for a predicate it cannot decide.
pub fn cfg_eval(pred: &str) -> Option<BTreeSet<&'static str>> {
    let p = pred.trim();
    let all: BTreeSet<&'static str> = ARCHES.into_iter().collect();
    let args = |s: &str| -> Option<Vec<String>> {
        let s = s.trim().strip_prefix('(')?.strip_suffix(')')?;
        let (mut out, mut cur, mut d) = (Vec::new(), String::new(), 0);
        for ch in s.chars() {
            match ch {
                '(' => d += 1,
                ')' => d -= 1,
                ',' if d == 0 => {
                    out.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
            cur.push(ch);
        }
        if !cur.trim().is_empty() {
            out.push(cur);
        }
        Some(out)
    };
    if let Some(rest) = p.strip_prefix("not") {
        let a = args(rest)?;
        let inner = cfg_eval(a.first()?)?;
        return Some(all.difference(&inner).copied().collect());
    }
    if let Some(rest) = p.strip_prefix("any") {
        let mut acc = BTreeSet::new();
        for a in args(rest)? {
            acc.extend(cfg_eval(&a)?);
        }
        return Some(acc);
    }
    if let Some(rest) = p.strip_prefix("all") {
        let mut acc = all.clone();
        for a in args(rest)? {
            acc = acc.intersection(&cfg_eval(&a)?).copied().collect();
        }
        return Some(acc);
    }
    let (key, value) = p.split_once('=')?;
    let value = value.trim().trim_matches('"');
    let arches: &[&'static str] = match (key.trim(), value) {
        ("target_arch", "x86") => &["i386"],
        ("target_arch", "x86_64") => &["amd64"],
        ("target_arch", "aarch64") => &["arm64"],
        ("target_arch", _) => &[],
        ("target_pointer_width", "32") => &["i386"],
        ("target_pointer_width", "64") => &["amd64", "arm64"],
        _ => return None,
    };
    Some(arches.iter().copied().collect())
}

// ──────────────────────────── Rust side: types and the evaluator ────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Int {
        bits: u32,
        signed: bool,
    },
    /// Not an integer at all (a slice, a float, a struct): the value is not comparable.
    NonInt,
    /// A name no table resolves; compared at 32 bits (C enums and `int`), and said so.
    Unknown,
}

fn ptr_bits(arch: &str) -> u32 {
    if arch == "i386" {
        32
    } else {
        64
    }
}

/// Windows typedefs a prelude spells without the island defining them (they come from a
/// shared crate). Pointer-sized ones are `0` here and resolved per arch.
fn builtin_width(name: &str) -> Option<(u32, bool)> {
    Some(match name {
        "u8" | "c_uchar" | "BYTE" | "UCHAR" | "BOOLEAN" | "UINT8" => (8, false),
        "i8" | "c_char" | "c_schar" | "CHAR" | "CCHAR" | "INT8" => (8, true),
        "bool" => (8, false),
        "u16" | "c_ushort" | "WORD" | "USHORT" | "WCHAR" | "ATOM" | "LANGID" | "UINT16" => {
            (16, false)
        }
        "i16" | "c_short" | "SHORT" | "INT16" | "CSHORT" => (16, true),
        "u32"
        | "c_uint"
        | "c_ulong"
        | "DWORD"
        | "UINT"
        | "ULONG"
        | "UINT32"
        | "ULONG32"
        | "DWORD32"
        | "FOURCC"
        | "ACCESS_MASK"
        | "MMRESULT"
        | "MCIERROR"
        | "LCID"
        | "COLORREF"
        | "SECURITY_INFORMATION"
        | "LCTYPE"
        | "CALID"
        | "CALTYPE"
        | "DEVICE_TYPE" => (32, false),
        "i32" | "c_int" | "c_long" | "INT" | "LONG" | "BOOL" | "HRESULT" | "NTSTATUS"
        | "SECURITY_STATUS" | "RPC_STATUS" | "LSTATUS" | "INT32" | "LONG32" | "HFILE" => (32, true),
        "u64" | "c_ulonglong" | "ULONGLONG" | "DWORD64" | "ULONG64" | "DWORDLONG" | "UINT64"
        | "QWORD" => (64, false),
        "i64" | "c_longlong" | "LONGLONG" | "LONG64" | "INT64" | "LARGE_INTEGER_QUAD" => (64, true),
        "usize" | "ULONG_PTR" | "DWORD_PTR" | "UINT_PTR" | "SIZE_T" | "WPARAM" | "SOCKET"
        | "KAFFINITY" => (0, false),
        "isize" | "LONG_PTR" | "INT_PTR" | "SSIZE_T" | "LPARAM" | "LRESULT" => (0, true),
        _ => return None,
    })
}

/// The kind of a Rust type spelling on `arch`, through the crate's `pub type` aliases.
pub fn kind_of(ty: &str, arch: &str, aliases: &dyn Fn(&str) -> Option<String>) -> Kind {
    let mut ty = ty.trim().to_owned();
    for _ in 0..16 {
        let t = ty.trim();
        if t.starts_with('*') {
            return Kind::Int {
                bits: ptr_bits(arch),
                signed: false,
            };
        }
        if t.starts_with('&') || t.starts_with('[') || t.starts_with('(') || t.contains('<') {
            return Kind::NonInt;
        }
        let last = t.rsplit("::").next().unwrap_or(t).trim();
        if matches!(
            last,
            "f32" | "f64" | "c_float" | "c_double" | "FLOAT" | "DOUBLE"
        ) {
            return Kind::NonInt;
        }
        if let Some((bits, signed)) = builtin_width(last) {
            let bits = if bits == 0 { ptr_bits(arch) } else { bits };
            return Kind::Int { bits, signed };
        }
        match aliases(last) {
            Some(next) if next.trim() != last => ty = next,
            _ => {
                // Win32's naming: `H*` handles and `P*`/`LP*` pointers are pointer typedefs in
                // every island (`HKEY`, `LPCWSTR`, `PVOID`).
                let caps = last
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
                if caps
                    && (last.starts_with('H') || last.starts_with("LP") || last.starts_with('P'))
                {
                    return Kind::Int {
                        bits: ptr_bits(arch),
                        signed: false,
                    };
                }
                return Kind::Unknown;
            }
        }
    }
    Kind::Unknown
}

/// `v` reduced to `bits`, as the signed or unsigned integer of that width.
pub fn wrap(v: i128, bits: u32, signed: bool) -> i128 {
    let m = 1i128 << bits;
    let r = v.rem_euclid(m);
    if signed && r >= m / 2 {
        r - m
    } else {
        r
    }
}

/// Do two values agree modulo `bits`? (-1 and 0xFFFFFFFF do, at 32 bits.)
pub fn same_mod(a: i128, b: i128, bits: u32) -> bool {
    wrap(a, bits, false) == wrap(b, bits, false)
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(i128, Option<String>),
    Path(String),
    Op(&'static str),
    Open,
    Close,
    As,
    Turbofish,
    Dot,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let ch = b[i] as char;
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if i < b.len() && b[i] == b'.' && b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
                return Err("float literal".into());
            }
            let (v, suf) = parse_int_literal(&s[start..i])?;
            out.push(Tok::Num(v, suf));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            loop {
                while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                if s[i..].starts_with("::<") {
                    break;
                }
                if s[i..].starts_with("::") {
                    i += 2;
                    continue;
                }
                break;
            }
            let word = &s[start..i];
            if word == "as" {
                out.push(Tok::As);
            } else {
                out.push(Tok::Path(word.to_owned()));
            }
            continue;
        }
        if s[i..].starts_with("::<") {
            out.push(Tok::Turbofish);
            i += 3;
            continue;
        }
        let two = &s[i..(i + 2).min(s.len())];
        if two == "<<" || two == ">>" {
            out.push(Tok::Op(if two == "<<" { "<<" } else { ">>" }));
            i += 2;
            continue;
        }
        let op = match ch {
            '|' => "|",
            '^' => "^",
            '&' => "&",
            '+' => "+",
            '-' => "-",
            '*' => "*",
            '/' => "/",
            '%' => "%",
            '!' => "!",
            '.' => {
                out.push(Tok::Dot);
                i += 1;
                continue;
            }
            '(' => {
                out.push(Tok::Open);
                i += 1;
                continue;
            }
            ')' => {
                out.push(Tok::Close);
                i += 1;
                continue;
            }
            other => return Err(format!("`{other}` in the value")),
        };
        out.push(Tok::Op(op));
        i += 1;
    }
    Ok(out)
}

const SUFFIXES: [&str; 12] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// `0x8000_0002u32` -> (0x80000002, Some("u32")).
pub fn parse_int_literal(raw: &str) -> Result<(i128, Option<String>), String> {
    let s = raw.replace('_', "");
    let (radix, digits) = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        (16, h.to_owned())
    } else if let Some(o) = s.strip_prefix("0o") {
        (8, o.to_owned())
    } else if let Some(b) = s.strip_prefix("0b") {
        (2, b.to_owned())
    } else {
        (10, s.clone())
    };
    let mut suffix = None;
    let mut body = digits.as_str();
    for suf in SUFFIXES {
        if let Some(stripped) = body.strip_suffix(suf) {
            // A hex body can end in digits that look like a suffix only for `...u8` etc,
            // which contain `u`/`i` and so are never hex digits.
            body = stripped;
            suffix = Some(suf.to_owned());
            break;
        }
    }
    if body.is_empty() {
        return Err(format!("bad literal {raw}"));
    }
    let v = u128::from_str_radix(body, radix).map_err(|_| format!("bad literal {raw}"))?;
    let v = i128::try_from(v).map_err(|_| format!("literal too large {raw}"))?;
    Ok((v, suffix))
}

/// What the evaluator may consult: other consts by name, and the type aliases.
pub struct Env<'a> {
    pub arch: &'a str,
    pub aliases: &'a dyn Fn(&str) -> Option<String>,
    /// A path (`crate::types::X`, `ntdll_sys::X`, `X`) and the nesting depth.
    pub lookup: &'a dyn Fn(&str, usize) -> Option<Result<i128, String>>,
    pub depth: usize,
}

#[derive(Clone, Copy, Debug)]
struct Val {
    v: i128,
    ty: Option<(u32, bool)>,
}

fn typed(v: i128, ty: Option<(u32, bool)>) -> Val {
    Val {
        v: ty.map_or(v, |(b, s)| wrap(v, b, s)),
        ty,
    }
}

struct Parser<'e, 'a> {
    toks: Vec<Tok>,
    at: usize,
    env: &'e Env<'a>,
}

impl Parser<'_, '_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.at).cloned();
        self.at += 1;
        t
    }
    fn prec(op: &str) -> u8 {
        match op {
            "*" | "/" | "%" => 6,
            "+" | "-" => 5,
            "<<" | ">>" => 4,
            "&" => 3,
            "^" => 2,
            "|" => 1,
            _ => 0,
        }
    }
    fn expr(&mut self, min: u8) -> Result<Val, String> {
        let mut lhs = self.cast()?;
        while let Some(Tok::Op(op)) = self.peek().cloned() {
            let p = Self::prec(op);
            if p == 0 || p < min {
                break;
            }
            self.next();
            let rhs = self.expr(p + 1)?;
            let ty = lhs.ty.or(rhs.ty);
            let (a, b) = (lhs.v, rhs.v);
            let v = match op {
                "*" => a.checked_mul(b),
                "/" => a.checked_div(b),
                "%" => a.checked_rem(b),
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "<<" => u32::try_from(b)
                    .ok()
                    .filter(|&s| s < 100)
                    .and_then(|s| a.checked_shl(s)),
                ">>" => u32::try_from(b).ok().filter(|&s| s < 127).map(|s| a >> s),
                "&" => Some(a & b),
                "^" => Some(a ^ b),
                "|" => Some(a | b),
                _ => None,
            }
            .ok_or_else(|| format!("cannot fold `{op}`"))?;
            lhs = typed(v, ty);
        }
        Ok(lhs)
    }
    fn cast(&mut self) -> Result<Val, String> {
        let mut v = self.unary()?;
        while self.peek() == Some(&Tok::As) {
            self.next();
            let mut ty = String::new();
            // A pointer target type: `*mut c_void`, `*const u16`.
            while let Some(Tok::Op("*")) = self.peek() {
                self.next();
                ty.push('*');
                if let Some(Tok::Path(q)) = self.peek().cloned() {
                    if q == "mut" || q == "const" {
                        self.next();
                    }
                }
            }
            match self.next() {
                Some(Tok::Path(p)) => ty.push_str(&p),
                _ => return Err("cast without a type".into()),
            }
            match kind_of(&ty, self.env.arch, self.env.aliases) {
                Kind::Int { bits, signed } => v = typed(v.v, Some((bits, signed))),
                _ => return Err(format!("cast to `{ty}`")),
            }
        }
        Ok(v)
    }
    fn unary(&mut self) -> Result<Val, String> {
        match self.peek() {
            Some(Tok::Op("-")) => {
                self.next();
                let v = self.unary()?;
                Ok(typed(-v.v, v.ty))
            }
            Some(Tok::Op("!")) => {
                self.next();
                let v = self.unary()?;
                Ok(typed(!v.v, v.ty))
            }
            _ => {
                let mut v = self.primary()?;
                // `NM_FIRST.wrapping_sub(12)`: the wrapping arithmetic methods.
                while self.peek() == Some(&Tok::Dot) {
                    self.next();
                    let Some(Tok::Path(method)) = self.next() else {
                        return Err("`.` without a method".into());
                    };
                    if self.next() != Some(Tok::Open) {
                        return Err(format!("`.{method}` is not a call"));
                    }
                    let arg = self.expr(1)?;
                    if self.next() != Some(Tok::Close) {
                        return Err(format!("`.{method}(..)` takes one argument"));
                    }
                    let r = match method.as_str() {
                        "wrapping_add" => v.v + arg.v,
                        "wrapping_sub" => v.v - arg.v,
                        "wrapping_mul" => v.v.checked_mul(arg.v).ok_or("overflow")?,
                        _ => return Err(format!("method `.{method}`")),
                    };
                    v = typed(r, v.ty.or(arg.ty));
                }
                Ok(v)
            }
        }
    }
    fn primary(&mut self) -> Result<Val, String> {
        match self.next() {
            Some(Tok::Num(v, suf)) => {
                let ty = suf.as_deref().and_then(|s| {
                    match kind_of(s, self.env.arch, self.env.aliases) {
                        Kind::Int { bits, signed } => Some((bits, signed)),
                        _ => None,
                    }
                });
                Ok(typed(v, ty))
            }
            Some(Tok::Open) => {
                let v = self.expr(1)?;
                match self.next() {
                    Some(Tok::Close) => Ok(v),
                    _ => Err("unbalanced parentheses".into()),
                }
            }
            Some(Tok::Path(p)) => self.path(&p),
            Some(Tok::Turbofish) => Err("generic call".into()),
            other => Err(format!("unexpected {other:?}")),
        }
    }
    fn path(&mut self, p: &str) -> Result<Val, String> {
        let segs: Vec<&str> = p.split("::").collect();
        let last = *segs.last().unwrap();
        if self.peek() == Some(&Tok::Turbofish) {
            return Err(format!("`{p}::<..>`"));
        }
        if self.peek() == Some(&Tok::Open) {
            // The only calls with a constant integer value: null pointers.
            self.next();
            if self.next() != Some(Tok::Close) {
                return Err(format!("call `{p}(..)`"));
            }
            return match last {
                "null_mut" | "null" => Ok(typed(0, Some((ptr_bits(self.env.arch), false)))),
                _ => Err(format!("call `{p}()`")),
            };
        }
        if p == "true" || p == "false" {
            return Ok(typed((p == "true") as i128, Some((8, false))));
        }
        if segs.len() >= 2 && matches!(last, "MAX" | "MIN") {
            if let Kind::Int { bits, signed } =
                kind_of(segs[segs.len() - 2], self.env.arch, self.env.aliases)
            {
                let v = match (last, signed) {
                    ("MAX", false) => (1i128 << bits) - 1,
                    ("MAX", true) => (1i128 << (bits - 1)) - 1,
                    ("MIN", false) => 0,
                    _ => -(1i128 << (bits - 1)),
                };
                return Ok(typed(v, Some((bits, signed))));
            }
        }
        match (self.env.lookup)(p, self.env.depth + 1) {
            Some(Ok(v)) => Ok(Val { v, ty: None }),
            Some(Err(e)) => Err(e),
            None => Err(format!("`{last}` is not a const this crate defines")),
        }
    }
}

/// Fold a Rust const expression to an integer, or say why it cannot be.
pub fn eval(expr: &str, env: &Env) -> Result<i128, String> {
    if env.depth > 24 {
        return Err("const references nest too deeply".into());
    }
    let toks = tokenize(expr)?;
    if toks.is_empty() {
        return Err("empty value".into());
    }
    let mut p = Parser { toks, at: 0, env };
    let v = p.expr(1)?;
    if p.at != p.toks.len() {
        return Err("trailing tokens".into());
    }
    Ok(v.v)
}

// ─────────────────────────── Crate → C twin (module TUs) mapping ───────────────────────────

/// The consts and `pub type` aliases of some Rust files, by name.
#[derive(Default)]
pub struct Table {
    pub consts: HashMap<String, Vec<HandConst>>,
    pub aliases: HashMap<String, String>,
}

impl Table {
    pub fn add(&mut self, text: &str) {
        for c in consts(text, true) {
            self.consts.entry(c.name.clone()).or_default().push(c);
        }
        for m in ALIAS.captures_iter(text) {
            self.aliases
                .entry(m[1].to_owned())
                .or_insert_with(|| m[2].trim().to_owned());
        }
    }
    /// `add`, reading file-scope consts of any visibility (a module file's).
    pub fn add_all(&mut self, text: &str, file: &Path) {
        for mut c in module_consts(text) {
            c.file = Some(file.to_path_buf());
            self.consts.entry(c.name.clone()).or_default().push(c);
        }
    }
    /// `get`, preferring a definition in `file`: two modules may each define the name
    /// (reactos.c and drivepage.c each #define IDS_LIST_COLUMN_FIRST, differently).
    fn get_from(&self, name: &str, arch: &str, file: Option<&PathBuf>) -> Option<&HandConst> {
        if let Some(f) = file {
            if let Some(c) = self.consts.get(name)?.iter().find(|c| {
                c.file.as_ref() == Some(f)
                    && !c.cfg_unknown
                    && c.arches.as_ref().is_none_or(|a| a.contains(arch))
            }) {
                return Some(c);
            }
        }
        self.get(name, arch)
    }
    fn get(&self, name: &str, arch: &str) -> Option<&HandConst> {
        self.consts
            .get(name)?
            .iter()
            .find(|c| !c.cfg_unknown && c.arches.as_ref().is_none_or(|a| a.contains(arch)))
    }
}

pub struct Unit {
    pub krate: String,
    pub prelude: PathBuf,
    pub hand: Vec<HandConst>,
    /// Every const of the prelude, generated blocks included.
    pub own: Table,
    /// types.rs, and the per-arch bindgen island types_<arch>.rs.
    pub types: Table,
    /// Parsed on first use: most hand consts are literals of builtin types and never need it.
    pub island: BTreeMap<&'static str, std::sync::OnceLock<Table>>,
    pub src: PathBuf,
    /// The `-sys` crates this one depends on: (`ntdll_sys`, its src dir).
    pub sys: Vec<(String, PathBuf)>,
    /// The module compiled with UNICODE (`module_is_unicode`).
    pub unicode: bool,
    /// The C sources to probe, repo-relative, in order; empty = no C twin found.
    pub tus: Vec<PathBuf>,
    /// Module files with file-scope consts that the module tree from lib.rs never reaches
    /// (repo-relative). Not compiled, so not compared, but LISTED: a walker miss must show.
    pub outside: Vec<PathBuf>,
    /// File-scope consts whose file's arch scope could not be decided (listed, not compared).
    pub scope_unknown: usize,
    /// The files those consts live in (repo-relative), LISTED.
    pub undecided: Vec<PathBuf>,
}

type SysKey = (PathBuf, &'static str);
static SYS_TABLES: LazyLock<
    std::sync::Mutex<HashMap<SysKey, std::sync::Arc<std::sync::OnceLock<Table>>>>,
> = LazyLock::new(Default::default);

/// A `-sys` crate's consts for `arch` (its `*_<arch>.rs` files plus the arch-neutral ones),
/// parsed once per run and shared by every crate that depends on it.
///
/// Keyed by the CANONICAL dir: each dependent names it as `<crate>-rust/../<x>-sys/src`, and
/// keying by that spelling parsed one table per dependent instead. On 2026-12-10 that was 429
/// tables for 42 distinct (win32k-sys once each for win32k, user32 and gdi32; the most-shared
/// table 84 times), 4.8M consts held for the whole run: ~3.5G of the rule's 5.0G peak.
fn sys_table(src: &Path, arch: &'static str) -> std::sync::Arc<std::sync::OnceLock<Table>> {
    let key = std::fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let cell = SYS_TABLES
        .lock()
        .unwrap()
        .entry((key, arch))
        .or_default()
        .clone();
    cell.get_or_init(|| {
        let mut t = Table::default();
        let mut files: Vec<PathBuf> = std::fs::read_dir(src)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        files.sort();
        for f in files {
            let Some(stem) = f.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
                continue;
            };
            if f.extension().is_none_or(|e| e != "rs") || stem.starts_with("size_check") {
                continue;
            }
            let other = ARCHES
                .iter()
                .any(|a| *a != arch && stem.ends_with(&format!("_{a}")));
            if other {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&f) {
                t.add(&text);
            }
        }
        t
    });
    cell
}

static FLIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)#\s*([\w./-]+\.(?:c|cpp))\b[^\n]*?replaced by Rust[^\n]*?\b([A-Za-z0-9_.]+(?:-[A-Za-z0-9_.]+)*-rust)\b").unwrap()
});
static TRANSLATION_OF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Rust translation of ([\w./-]+)").unwrap());
static ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*pub[ \t]+type[ \t]+([A-Za-z_]\w*)[ \t]*=[ \t]*([^;\n]+);").unwrap()
});

/// `crate -> [TU]` from the cohab flip comments (`# x.c  # replaced by Rust (sdk/lib/rust/<crate>/..)`
/// or `# x.c — replaced by Rust (<crate>)`).
pub fn flipped_tus(metas: &[(PathBuf, &str)], root: &Path) -> BTreeMap<String, BTreeSet<PathBuf>> {
    let mut out: BTreeMap<String, BTreeSet<PathBuf>> = BTreeMap::new();
    for (path, text) in metas {
        let dir = path.parent().unwrap_or(Path::new(""));
        for hit in FLIP.captures_iter(text) {
            let tu = crate::modules::normalize(&dir.join(&hit[1]));
            if root.join(&tu).is_file() {
                out.entry(hit[2].to_owned()).or_default().insert(tu);
            }
        }
    }
    out
}

fn word_in(text: &str, word: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    text.match_indices(word)
        .any(|(i, m)| !text[..i].ends_with(is_word) && !text[i + m.len()..].starts_with(is_word))
}

fn c_sources_in(root: &Path, dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(root.join(dir))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "c" || e == "cpp"))
        .filter_map(|p| p.strip_prefix(root).ok().map(Path::to_path_buf))
        .collect();
    out.sort();
    out
}

/// A module file's stem as the C file it translates would spell it: `static_.rs` is
/// static.c, the `_` only dodging a Rust keyword.
fn c_stem(rs: &Path) -> Option<String> {
    let s = rs.file_stem()?.to_string_lossy();
    Some(
        s.strip_suffix('_')
            .filter(|t| !t.is_empty())
            .unwrap_or(&s)
            .to_owned(),
    )
}

fn rs_stems(dir: &Path, out: &mut BTreeSet<String>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_stems(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            if let Some(s) = c_stem(&p) {
                out.insert(s);
            }
        }
    }
}

fn crate_units(root: &Path, metas: &[(PathBuf, &str)]) -> Result<Vec<Unit>, String> {
    let flips = flipped_tus(metas, root);
    let rust = root.join("sdk/lib/rust");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&rust)
        .map_err(|e| format!("{}: {e}", rust.display()))?
        .flatten()
        .map(|e| e.path())
        // Every crate with a src/, not only port-tool crates with a prelude.rs. The pre-port hand
        // translations (classpnp, usbstor, most of the boot path) have no prelude, so their
        // module consts were never compared. classpnp's four IOCTL_SCSI_PASS_THROUGH* codes
        // carried FILE_READ_ACCESS where the header says READ|WRITE, and that broke every
        // user-mode pass-through to a USB disk (2026-12-09).
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with("-rust"))
                && p.join("src").is_dir()
                && p.join("Cargo.toml").is_file()
        })
        .collect();
    dirs.sort();
    let units: Vec<Option<Unit>> = dirs
        .par_iter()
        .map(|dir| unit_of(root, dir, metas, &flips))
        .collect::<Result<_, String>>()?;
    Ok(units.into_iter().flatten().collect())
}

/// Whether the module's C compiled with UNICODE (TCHAR = WCHAR).
///
/// Two witnesses, either suffices. The prelude spells the UNICODE TCHAR family; or the
/// module's cargo cell lists `UNICODE` among its windres defines, which are cmake's own
/// per-module defines, `set_module_type(... UNICODE)` included. The cell is needed because
/// add_cargo_module drops set_module_type's flag from the C command a flipped module is
/// probed with, and a prelude with no TCHAR names carries no marker: sysdm's virtmem.c was
/// then probed with TCHAR = char, and its WCHAR structs read as mismatched (2026-12-19).
pub fn module_is_unicode(crate_dir: &Path, prelude_text: &str) -> bool {
    if prelude_text.contains("// ==== port resolve: UNICODE TCHAR family") {
        return true;
    }
    let name = crate_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned());
    let Some(stem) = name.as_deref().and_then(|n| n.strip_suffix("-rust")) else {
        return false;
    };
    std::fs::read_to_string(
        crate_dir
            .with_file_name(format!("{stem}-cargo"))
            .join("build.rs"),
    )
    .is_ok_and(|t| cell_defines_unicode(&t))
}

/// `UNICODE` in a cell build.rs's `rc_defines` list.
fn cell_defines_unicode(build_rs: &str) -> bool {
    let Some(at) = build_rs.find("let rc_defines") else {
        return false;
    };
    let rest = &build_rs[at..];
    rest[..rest.find("];").unwrap_or(rest.len())].contains("\"UNICODE\"")
}

fn unit_of(
    root: &Path,
    dir: &Path,
    metas: &[(PathBuf, &str)],
    flips: &BTreeMap<String, BTreeSet<PathBuf>>,
) -> Result<Option<Unit>, String> {
    let krate = dir.file_name().unwrap().to_string_lossy().into_owned();
    let src = dir.join("src");
    // No prelude (a pre-port hand translation): its module files are all there is.
    let prelude_text = match std::fs::read_to_string(src.join("prelude.rs")) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {e}", src.join("prelude.rs").display())),
    };
    let mut hand = consts(&prelude_text, false);
    let mut module_texts = Vec::new();
    let scopes = module_scopes(&src);
    let (mut outside, mut scope_unknown, mut undecided) = (Vec::new(), 0usize, Vec::new());
    for f in module_files(&src) {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        let rel = f.strip_prefix(root).unwrap().to_path_buf();
        // Not in the module tree: not compiled, so nothing to compare.
        let Some(scope) = scopes.get(&f) else {
            if !module_consts(&text).is_empty() {
                outside.push(rel);
            }
            continue;
        };
        if scope.unknown && !module_consts(&text).is_empty() {
            scope_unknown += module_consts(&text).len();
            undecided.push(rel.clone());
        }
        for mut h in module_consts(&text) {
            h.file = Some(rel.clone());
            let s = scope.and(h.arches.take(), h.cfg_unknown);
            h.arches = s.arches;
            h.cfg_unknown = s.unknown;
            hand.push(h);
        }
        module_texts.push((rel, text));
    }
    if hand.is_empty() {
        return Ok(None);
    }
    let tus = twin_tus(root, &krate, &src, metas, flips);
    let mut own = Table::default();
    let mut types = Table::default();
    let mut island = BTreeMap::new();
    let mut sys = Vec::new();
    if !tus.is_empty() {
        own.add(&prelude_text);
        // After the prelude: a module const may name a sibling module's, but the prelude wins.
        for (rel, t) in &module_texts {
            own.add_all(t, rel);
        }
        if let Ok(t) = std::fs::read_to_string(src.join("types.rs")) {
            types.add(&t);
        }
        for arch in ARCHES {
            island.insert(arch, std::sync::OnceLock::new());
        }
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
        for m in SYS_DEP.captures_iter(&manifest) {
            let sys_src = dir.join(&m[2]).join("src");
            if sys_src.is_dir() {
                sys.push((m[1].replace('-', "_"), sys_src));
            }
        }
    }
    let unicode = module_is_unicode(dir, &prelude_text);
    let rel_prelude = src
        .join("prelude.rs")
        .strip_prefix(root)
        .unwrap()
        .to_path_buf();
    Ok(Some(Unit {
        krate,
        prelude: rel_prelude,
        hand,
        own,
        types,
        island,
        src,
        sys,
        unicode,
        tus,
        outside,
        scope_unknown,
        undecided,
    }))
}

/// A module file's arch scope: the arches its `mod` chain admits (None = every arch), and
/// whether some link of the chain could not be decided.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scope {
    pub arches: Option<BTreeSet<&'static str>>,
    pub unknown: bool,
}

impl Scope {
    fn and(&self, arches: Option<BTreeSet<&'static str>>, unknown: bool) -> Scope {
        Scope {
            arches: match (&self.arches, arches) {
                (Some(a), Some(b)) => Some(a.intersection(&b).copied().collect()),
                (Some(a), None) => Some(a.clone()),
                (None, b) => b,
            },
            unknown: self.unknown || unknown,
        }
    }
}

/// A `#[cfg(...)]` / `#![cfg(...)]` / `#[cfg_attr(.., path ..)]` / `#[path = "..."]` attribute run, as
/// (arches, unknown, path). A cfg on anything but the target (a feature, `test`) is unknown:
/// such a module may not even be compiled, so its consts are listed, never compared.
/// `attrs` is the raw source and `blank` the same span with comments and strings blanked:
/// attributes are found in `blank` (a comment that QUOTES `#![cfg(..)]` is not one), and only
/// a `path = ".."` value is read back from `attrs` at the same offsets.
fn attrs_scope(attrs: &str, blank: &str) -> (Option<BTreeSet<&'static str>>, bool, Option<String>) {
    static HEAD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"#!?\[\s*(cfg_attr|cfg|path)\b").unwrap());
    static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^=\s*"([^"]+)""#).unwrap());
    let (mut set, mut unknown, mut path) = (None::<BTreeSet<&'static str>>, false, None);
    let bytes = blank.as_bytes();
    for m in HEAD.captures_iter(blank) {
        // The attribute's body runs to the `]` matching its `[` (strings are blanked).
        let open =
            m.get(0).unwrap().start() + blank[m.get(0).unwrap().start()..].find('[').unwrap();
        let mut depth = 0i32;
        let mut close = None;
        for (i, &c) in bytes.iter().enumerate().skip(open) {
            match c {
                b'[' => depth += 1,
                b']' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else {
            unknown = true;
            continue;
        };
        // Found and bracket-matched in `blank`; READ from `attrs`, whose strings are intact
        // (blanking keeps offsets). Reading `blank` turned `target_arch = "x86"` into an empty
        // arch set and silently dropped every arch-gated module's consts.
        let body = attrs[m.get(0).unwrap().end()..close].trim();
        match &m[1] {
            // `#![cfg_attr(not(test), no_std)]`-style switches do not decide whether the file
            // is compiled; only a conditional `path` (or nested cfg) can move or drop it.
            "cfg_attr" if body.contains("path") || body.contains("cfg(") => unknown = true,
            "cfg_attr" => {}
            "path" => path = PATH.captures(body).map(|c| c[1].to_owned()),
            _ => match body
                .strip_prefix('(')
                .and_then(|b| b.strip_suffix(')'))
                .map(scope_eval)
            {
                Some(Ok(Some(a))) => {
                    set = Some(match set {
                        Some(s) => s.intersection(&a).copied().collect(),
                        None => a,
                    })
                }
                Some(Ok(None)) => {}
                Some(Err(())) | None => unknown = true,
            },
        }
    }
    (set, unknown, path)
}

/// A module's cfg predicate as an arch scope, three-valued: `Ok(Some(arches))` constrains,
/// `Ok(None)` is unconstrained, and `Err` cannot be decided. A `feature = ".."` atom is
/// unconstrained: the module is compiled in SOME build, and its consts still translate the C
/// (hal's `#[cfg(feature = "smp")] mod mpboot;` under `arm64`). `test` is no arch (the shipping
/// build never has it), `target_os = "windows"` every arch; anything else cannot be decided.
fn scope_eval(pred: &str) -> Result<Option<BTreeSet<&'static str>>, ()> {
    let p = pred.trim();
    let all: BTreeSet<&'static str> = ARCHES.into_iter().collect();
    let args = |rest: &str| -> Result<Vec<String>, ()> {
        let s = rest
            .trim()
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .ok_or(())?;
        let (mut out, mut cur, mut d) = (Vec::new(), String::new(), 0);
        for ch in s.chars() {
            match ch {
                '(' => d += 1,
                ')' => d -= 1,
                ',' if d == 0 => {
                    out.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
            cur.push(ch);
        }
        if !cur.trim().is_empty() {
            out.push(cur);
        }
        Ok(out)
    };
    if let Some(rest) = p.strip_prefix("not") {
        let a = args(rest)?;
        return Ok(scope_eval(a.first().ok_or(())?)?.map(|i| all.difference(&i).copied().collect()));
    }
    if let Some(rest) = p.strip_prefix("any") {
        let mut acc = BTreeSet::new();
        for a in args(rest)? {
            match scope_eval(&a)? {
                Some(x) => acc.extend(x),
                None => return Ok(None),
            }
        }
        return Ok(Some(acc));
    }
    if let Some(rest) = p.strip_prefix("all") {
        let mut acc: Option<BTreeSet<&'static str>> = None;
        for a in args(rest)? {
            if let Some(x) = scope_eval(&a)? {
                acc = Some(acc.map_or(x.clone(), |c| c.intersection(&x).copied().collect()));
            }
        }
        return Ok(acc);
    }
    if p.split_once('=')
        .is_some_and(|(k, _)| k.trim() == "feature")
    {
        return Ok(None);
    }
    // The shipping build is never `cfg(test)`: a test-only module is compiled on no arch.
    if p == "test" {
        return Ok(Some(BTreeSet::new()));
    }
    // Every target this tree builds is Windows.
    if let Some((k, v)) = p.split_once('=') {
        if k.trim() == "target_os" {
            return Ok(Some(if v.trim().trim_matches('"') == "windows" {
                all
            } else {
                BTreeSet::new()
            }));
        }
    }
    cfg_eval(p).map(Some).ok_or(())
}

/// Every module file reachable from `src/lib.rs` through out-of-line `mod x;` declarations, with
/// the arch scope its chain of `#[cfg]`s (and each file's own `#![cfg]`) gives it. A crate's
/// per-arch modules (`#[cfg(target_arch = "aarch64")] mod arm64;`) must only be compared with
/// that arch's C: hal-rust's arm64 `CLOCK_LEVEL` is not i386's. A `mod` that is not at brace
/// depth 0 (inside `cfg_if!` or another macro or block) cannot be scoped, so it is unknown.
/// Files the tree never reaches are not compiled and get no entry.
pub fn module_scopes(src: &Path) -> HashMap<PathBuf, Scope> {
    // Events in source order: `mod x;`, `mod x {`, and every other brace.
    static EVENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bmod\s+(?:r#)?([A-Za-z_]\w*)\s*([;{])|[{}]").unwrap());
    // One brace frame: an inline `mod name { .. }` (its path segment and scope) or anything else.
    enum Frame {
        Inline(String, Scope),
        Other,
    }
    let mut out = HashMap::new();
    let mut stack = vec![(src.join("lib.rs"), Scope::default())];
    while let Some((file, scope)) = stack.pop() {
        if out.contains_key(&file) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let blank = crate::twins::blank_rust(&text);
        // The file's own inner attributes, before its first item.
        let inner_end = blank
            .lines()
            .take_while(|l| l.trim().is_empty() || l.trim_start().starts_with("#!"))
            .map(|l| l.len() + 1)
            .sum::<usize>()
            .min(text.len());
        let (ia, iu, _) = attrs_scope(&text[..inner_end], &blank[..inner_end]);
        let scope = scope.and(ia, iu);
        let dir = file.parent().unwrap().to_path_buf();
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        let mod_rs = matches!(stem.as_str(), "lib" | "main" | "mod");
        let child_dir = if mod_rs { dir.clone() } else { dir.join(&stem) };
        let mut frames: Vec<Frame> = Vec::new();
        for m in EVENT.captures_iter(&blank) {
            let whole = m.get(0).unwrap();
            match (m.get(1), m.get(2).map(|g| g.as_str())) {
                (None, _) if whole.as_str() == "}" => {
                    frames.pop();
                }
                (None, _) => frames.push(Frame::Other),
                (Some(name), Some(term)) => {
                    // Attributes: back from `mod` (and any `pub(..)`) to the previous item's end.
                    let lo = blank[..whole.start()]
                        .rfind([';', '}', '{'])
                        .map_or(0, |i| i + 1);
                    let span = lo.max(inner_end.min(whole.start()))..whole.start();
                    let (a, u, path) = attrs_scope(&text[span.clone()], &blank[span]);
                    let mut here = scope.clone();
                    let mut opaque = false;
                    let mut segs = Vec::new();
                    for f in &frames {
                        match f {
                            Frame::Inline(n, s) => {
                                here = here.and(s.arches.clone(), s.unknown);
                                segs.push(n.clone());
                            }
                            Frame::Other => opaque = true,
                        }
                    }
                    let here = here.and(a, u || opaque);
                    if term == "{" {
                        // An inline module: its own scope applies to everything declared in it.
                        let own = Scope::default().and(here.arches.clone(), here.unknown);
                        frames.push(Frame::Inline(name.as_str().to_owned(), own));
                        continue;
                    }
                    let base = segs.iter().fold(child_dir.clone(), |d, s| d.join(s));
                    let target = match path {
                        Some(p) => segs.iter().fold(dir.clone(), |d, s| d.join(s)).join(p),
                        None => {
                            let flat = base.join(format!("{}.rs", name.as_str()));
                            if flat.is_file() {
                                flat
                            } else {
                                base.join(name.as_str()).join("mod.rs")
                            }
                        }
                    };
                    // The frames' scopes were folded into `here` already: pass it whole.
                    stack.push((
                        target,
                        Scope {
                            arches: here.arches,
                            unknown: here.unknown,
                        },
                    ));
                }
                _ => {}
            }
        }
        out.insert(file, scope);
    }
    out
}

/// The crate's non-generated module `.rs` files: not the prelude, types/bindgen islands, lib.rs.
fn module_files(src: &Path) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        v.sort();
        for p in v {
            if p.is_dir() {
                walk(&p, out);
                continue;
            }
            let n = p.file_name().unwrap().to_string_lossy();
            if !n.ends_with(".rs")
                || n == "prelude.rs"
                || n == "lib.rs"
                || n.starts_with("types")
                || n.contains("bindgen_")
                || n.starts_with("island_")
            {
                continue;
            }
            let head = std::fs::read_to_string(&p).unwrap_or_default();
            if crate::after_notice(&head).lines().take(3).any(|l| {
                l.contains("automatically generated by rust-bindgen") || l.contains("@generated")
            }) {
                continue;
            }
            out.push(p);
        }
    }
    let mut out = Vec::new();
    walk(src, &mut out);
    out
}

static SYS_DEP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^\s*([\w-]+-sys)\s*=\s*\{[^}\n]*path\s*=\s*"([^"]+)""#).unwrap()
});

/// The module's C sources: the flip comments name them; failing that, the module directory
/// the crate's lib.rs says it translates, or the one CMakeLists that names the crate.
pub(crate) fn twin_tus(
    root: &Path,
    krate: &str,
    src: &Path,
    metas: &[(PathBuf, &str)],
    flips: &BTreeMap<String, BTreeSet<PathBuf>>,
) -> Vec<PathBuf> {
    if let Some(tus) = flips.get(krate) {
        return tus.iter().cloned().collect();
    }
    let stem = krate.trim_end_matches("-rust");
    let mut module_dir: Option<PathBuf> = None;
    if let Ok(lib) = std::fs::read_to_string(src.join("lib.rs")) {
        if let Some(m) = TRANSLATION_OF.captures(&lib) {
            let d = PathBuf::from(m[1].trim_end_matches(['.', '/']));
            if root.join(&d).is_dir() {
                module_dir = Some(d);
            }
        }
    }
    if module_dir.is_none() {
        let named: BTreeSet<PathBuf> = metas
            .iter()
            .filter(|(p, _)| p.file_name().is_some_and(|n| n == "CMakeLists.txt"))
            .filter(|(p, _)| p.parent().is_some_and(|d| !d.as_os_str().is_empty()))
            .filter(|(p, _)| !p.starts_with("sdk/lib/rust"))
            .filter(|(_, t)| word_in(t, krate))
            .map(|(p, _)| p.parent().unwrap().to_path_buf())
            .collect();
        let same: Vec<_> = named
            .iter()
            .filter(|d| d.file_name().is_some_and(|n| n == stem))
            .collect();
        module_dir = match (same.len(), named.len()) {
            (1, _) => Some(same[0].clone()),
            (_, 1) => named.into_iter().next(),
            _ => None,
        };
    }
    let Some(dir) = module_dir else {
        return Vec::new();
    };
    let all = c_sources_in(root, &dir);
    let mut stems = BTreeSet::new();
    rs_stems(src, &mut stems);
    let matched: Vec<PathBuf> = all
        .iter()
        .filter(|p| {
            p.file_stem()
                .is_some_and(|s| stems.contains(&*s.to_string_lossy()))
        })
        .cloned()
        .collect();
    if matched.is_empty() {
        all
    } else {
        matched
    }
}

// ───────────────────────────────── Compile commands (C side) ─────────────────────────────────

#[derive(Clone, Debug)]
pub struct Entry {
    pub file: PathBuf,
    pub argv: Vec<String>,
    /// (dir, name) of the CMake target, from the object path.
    pub target: Option<(String, String)>,
}

pub struct CompileDbs {
    pub(crate) root: PathBuf,
    tool_root: PathBuf,
    pub arches: Vec<&'static str>,
    by_arch: BTreeMap<&'static str, (HashMap<PathBuf, Vec<usize>>, Vec<Entry>)>,
    targets_in: std::sync::Mutex<HashMap<PathBuf, bool>>,
    headers: std::sync::OnceLock<HashMap<String, Vec<PathBuf>>>,
    /// Per arch: every output path `build-<arch>/build.ninja` names, parsed on first use.
    outputs: HashMap<&'static str, std::sync::OnceLock<std::collections::HashSet<String>>>,
}

static OBJ_TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|/)(?:(.*)/)?CMakeFiles/([^/]+)\.dir/").unwrap());
static KERNEL_KIND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:KIND\s+|set_module_type\s*\(\s*\S+\s+)(?:kernelmodedriver|wdmdriver|kmdfdriver|kerneldll|kernelexe)\b").unwrap()
});
static CMAKE_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(add_definitions|add_compile_definitions|remove_definitions|include_directories|target_compile_definitions|target_include_directories|set_wine_module_FIXME|set_wine_module)\s*\(([^)]*)\)").unwrap()
});
static MISSING_HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"fatal error: '([^']+)' file not found").unwrap());

/// The outputs of every `build` statement of a ninja file (explicit and implicit).
pub fn ninja_outputs(text: &str) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("build ") else {
            continue;
        };
        // The outputs end at the first unescaped `:`.
        let mut cur = String::new();
        let mut chars = rest.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '$' => {
                    if let Some(n) = chars.next() {
                        cur.push(n);
                    }
                }
                ':' => break,
                ' ' | '|' => {
                    if !cur.is_empty() {
                        out.insert(std::mem::take(&mut cur));
                    }
                }
                _ => cur.push(c),
            }
        }
        if !cur.is_empty() {
            out.insert(cur);
        }
    }
    out
}

static FAILED_ON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r" on (i386|amd64|arm64): ").unwrap());

/// When EVERY probe failure is a missing header that the arch's build GENERATES, the
/// `(header, arch)` pairs: the verdict depends on how much of the build exists, not on the
/// tree, so the caller lists it as `cannot judge` instead of failing. None when any failure
/// is something else -- including a header no build step makes, which stays a hard failure.
pub fn generated_header_gap(
    errors: &[String],
    is_output: &dyn Fn(&str, &str) -> bool,
) -> Option<BTreeSet<(String, String)>> {
    if errors.is_empty() {
        return None;
    }
    let mut out = BTreeSet::new();
    for e in errors {
        let arch = FAILED_ON.captures(e)?.get(1)?.as_str().to_owned();
        let header = MISSING_HEADER.captures(e)?.get(1)?.as_str().to_owned();
        if !is_output(&arch, &header) {
            return None;
        }
        out.insert((header, arch));
    }
    Some(out)
}

/// The generated-header gaps among `errors` (the ones a partly-probed crate's other TUs hit):
/// those TUs' names then read as "not declared by the C" until the build makes the header.
pub fn partial_generated_gap(
    errors: &[String],
    is_output: &dyn Fn(&str, &str) -> bool,
) -> BTreeSet<(String, String)> {
    errors
        .iter()
        .filter_map(|e| generated_header_gap(std::slice::from_ref(e), is_output))
        .flatten()
        .collect()
}

/// `generated header a.h not built in build-amd64, build-i386; b.h ...`
pub fn render_gap(gap: &BTreeSet<(String, String)>) -> String {
    let mut by_header: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (h, a) in gap {
        by_header.entry(h).or_default().push(a);
    }
    by_header
        .iter()
        .map(|(h, a)| {
            format!(
                "generated header {h} not built in {}",
                a.iter()
                    .map(|a| format!("build-{a}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

static DEFINES_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\s*(add_executable|add_library|add_cargo_module)\s*\(").unwrap()
});

/// The `set(NAME value..)` variables of a CMakeLists, in order, a list as its words (wine's
/// VKD3D_INCLUDE_DIRS is two paths). CACHE and PARENT_SCOPE `set`s are left out.
fn cmake_vars(text: &str) -> Vec<(String, String)> {
    static SET: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bset\s*\(\s*(\w+)\s+([^()]+)\)").unwrap());
    SET.captures_iter(text)
        .map(|c| {
            let words: Vec<String> = c[2]
                .split_whitespace()
                .map(|w| w.trim_matches('"').to_owned())
                .collect();
            (c[1].to_owned(), words)
        })
        .filter(|(_, w)| {
            !w.iter()
                .any(|w| matches!(w.as_str(), "CACHE" | "PARENT_SCOPE"))
        })
        .map(|(n, w)| (n, w.join(" ")))
        .collect()
}

/// POSIX-shell word splitting of a compile_commands `command` (quotes and backslashes).
pub fn shell_split(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut has = false;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                has = true;
                for d in chars.by_ref() {
                    if d == '\'' {
                        break;
                    }
                    cur.push(d);
                }
            }
            '"' => {
                has = true;
                while let Some(d) = chars.next() {
                    match d {
                        '"' => break,
                        '\\' => {
                            if let Some(e) = chars.next() {
                                if !matches!(e, '"' | '\\' | '$' | '`') {
                                    cur.push('\\');
                                }
                                cur.push(e);
                            }
                        }
                        _ => cur.push(d),
                    }
                }
            }
            '\\' => {
                has = true;
                if let Some(e) = chars.next() {
                    cur.push(e);
                }
            }
            c if c.is_whitespace() => {
                if has {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => {
                has = true;
                cur.push(c);
            }
        }
    }
    if has {
        out.push(cur);
    }
    out
}

const SOURCE_SUFFIXES: [&str; 4] = ["c", "cpp", "cc", "cxx"];
fn is_source(p: &Path) -> bool {
    p.extension()
        .is_some_and(|e| SOURCE_SUFFIXES.iter().any(|s| e == *s))
}
pub(crate) fn is_cxx(p: &Path) -> bool {
    p.extension()
        .is_some_and(|e| e == "cpp" || e == "cc" || e == "cxx")
}

/// Why `build-<arch>`'s compile commands are out of date: the first CMake input that is newer
/// than `build.ninja`, or gone. It is ninja's own test for re-running cmake, over the inputs
/// build.ninja names, so a tree ninja would leave alone is never refused.
///
/// `check` regenerates a stale build.ninja before it lints; the linter run on its own did not
/// look. After a merge a C TU then had no command that worked, its types stopped being
/// compared, and two real shell32 baseline rows read as fixed (batch 447, 2026-12-19).
///
/// Other arches' build products (the amd64 image's SysWOW64 payload) are skipped: they are
/// newer after every i386 build and change no compile command. None without a build.ninja,
/// which only a test fixture lacks.
pub(crate) fn stale_commands(root: &Path, arch: &str) -> Option<String> {
    let build = root.join(format!("build-{arch}"));
    let ninja = build.join("build.ninja");
    let made = std::fs::metadata(&ninja).and_then(|m| m.modified()).ok()?;
    let text = std::fs::read(&ninja).ok()?;
    let text = String::from_utf8_lossy(&text);
    let inputs = text
        .lines()
        .find(|l| l.starts_with("build build.ninja"))?
        .split_once(": RERUN_CMAKE ")?
        .1;
    let inputs = inputs.split(" || ").next().unwrap_or(inputs);
    let spaced = inputs.replace("$ ", "\0").replace("$:", ":");
    for input in spaced.split(' ').filter(|i| !i.is_empty() && *i != "|") {
        let input = input.replace('\0', " ");
        let path = match input.strip_prefix(&format!("{CANON}/")) {
            Some(rest) if rest.starts_with("build-") => continue,
            Some(rest) => root.join(rest),
            // The root folder stands in for a build tree that doesn't exist yet (vibeos-build,
            // ninja.rs, require_configured).
            None if input == CANON => continue,
            None => build.join(&input), // an absolute path replaces `build`
        };
        match std::fs::metadata(&path).and_then(|m| m.modified()) {
            Ok(t) if t <= made => {}
            Ok(_) => return Some(format!("{input} is newer than it")),
            Err(_) => return Some(format!("its input {input} is gone")),
        }
    }
    None
}

impl CompileDbs {
    pub(crate) fn load(root: &Path) -> Result<Self, String> {
        let clang = crate::ast_facts::clang_path(root)?;
        // .../<checkout>/.build-tools/llvm-mingw/bin/clang -> <checkout>
        let tool_root = clang
            .ancestors()
            .nth(4)
            .ok_or("clang toolchain path is too short")?
            .to_path_buf();
        let mut by_arch = BTreeMap::new();
        let mut arches = Vec::new();
        for arch in ARCHES {
            let db = root.join(format!("build-{arch}/compile_commands.json"));
            if !db.is_file() {
                if arch == "amd64" {
                    return Err(format!(
                        "{} not found: the C side of every prelude const comes from THIS worktree's compile commands\nfix: ./vibeos-cli build --arch amd64",
                        db.display()
                    ));
                }
                continue;
            }
            if let Some(why) = stale_commands(root, arch) {
                return Err(format!(
                    "build-{arch}/build.ninja is stale ({why}), so its compile commands describe an older tree and C twins would silently go unchecked\nfix: ./vibeos-cli check (it regenerates them), or ./vibeos-cli build --arch {arch} --headers-only"
                ));
            }
            let raw = std::fs::read(&db).map_err(|e| format!("{}: {e}", db.display()))?;
            let json: serde_json::Value = serde_json::from_slice(&raw).map_err(|e| {
                format!(
                    "unreadable {}: {e}\nfix: ./vibeos-cli build --arch {arch}",
                    db.display()
                )
            })?;
            let mut entries = Vec::new();
            let canon = CANON.to_owned();
            let here = root.to_string_lossy().into_owned();
            for e in json
                .as_array()
                .ok_or_else(|| format!("{}: not a JSON array", db.display()))?
            {
                let file = e["file"].as_str().unwrap_or("").replace(&canon, &here);
                let argv: Vec<String> = match (e["command"].as_str(), e["arguments"].as_array()) {
                    (Some(c), _) => shell_split(c),
                    (None, Some(a)) => a
                        .iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect(),
                    _ => continue,
                };
                let argv = argv.into_iter().map(|a| a.replace(&canon, &here)).collect();
                let out = e["output"].as_str().unwrap_or("").replace('\\', "/");
                let target = OBJ_TARGET.captures(&out).map(|m| {
                    (
                        m.get(1).map_or("", |x| x.as_str()).to_owned(),
                        m[2].to_owned(),
                    )
                });
                entries.push(Entry {
                    file: PathBuf::from(file),
                    argv,
                    target,
                });
            }
            entries.sort_by(|a, b| a.file.cmp(&b.file));
            let mut index: HashMap<PathBuf, Vec<usize>> = HashMap::new();
            for (i, e) in entries.iter().enumerate() {
                index.entry(e.file.clone()).or_default().push(i);
            }
            by_arch.insert(arch, (index, entries));
            arches.push(arch);
        }
        Ok(Self {
            root: root.to_path_buf(),
            tool_root,
            arches,
            by_arch,
            targets_in: Default::default(),
            headers: Default::default(),
            outputs: ARCHES
                .into_iter()
                .map(|a| (a, std::sync::OnceLock::new()))
                .collect(),
        })
    }

    /// Is `header` (as spelled in an `#include`) something `build-<arch>`'s ninja file
    /// GENERATES (mc/widl/idl outputs)? A headers-only or partial build never makes those.
    pub(crate) fn is_build_output(&self, arch: &str, header: &str) -> bool {
        let Some(cell) = self.outputs.get(arch) else {
            return false;
        };
        let outs = cell.get_or_init(|| {
            let text = std::fs::read_to_string(self.root.join(format!("build-{arch}/build.ninja")))
                .unwrap_or_default();
            ninja_outputs(&text)
        });
        let suffix = format!("/{header}");
        outs.contains(header) || outs.iter().any(|o| o.ends_with(&suffix))
    }

    /// The directory of the one tracked header named `name` (`conutils.h`, `sub/x.h`),
    /// None when there is none or several (zlib.h: three copies, so never guessed).
    fn unique_header_dir(&self, name: &str) -> Option<PathBuf> {
        let index = self.headers.get_or_init(|| {
            let mut map: HashMap<String, Vec<PathBuf>> = HashMap::new();
            let out = Command::new("git")
                .arg("-C")
                .arg(&self.root)
                .args(["ls-files", "-z", "--", "*.h"])
                .output();
            if let Ok(out) = out {
                for raw in out.stdout.split(|&b| b == 0).filter(|r| !r.is_empty()) {
                    let p = PathBuf::from(String::from_utf8_lossy(raw).into_owned());
                    if let Some(f) = p.file_name() {
                        map.entry(f.to_string_lossy().into_owned())
                            .or_default()
                            .push(p);
                    }
                }
            }
            map
        });
        let want = Path::new(name);
        let hits: Vec<&PathBuf> = index
            .get(&*want.file_name()?.to_string_lossy())?
            .iter()
            .filter(|p| p.ends_with(want))
            .collect();
        if hits.len() != 1 {
            return None;
        }
        let mut dir = self.root.join(hits[0]);
        for _ in want.components() {
            dir.pop();
        }
        Some(dir)
    }

    fn defines_target(&self, dir: &Path) -> bool {
        let mut seen = self.targets_in.lock().unwrap();
        *seen.entry(dir.to_path_buf()).or_insert_with(|| {
            std::fs::read_to_string(dir.join("CMakeLists.txt"))
                .map(|t| DEFINES_TARGET.is_match(&t))
                .unwrap_or(false)
        })
    }

    fn flags(e: &Entry) -> BTreeSet<&str> {
        e.argv
            .iter()
            .map(String::as_str)
            .filter(|a| a.starts_with("-D") || a.starts_with("-U") || a.starts_with("-I"))
            .collect()
    }

    /// macro_authority.pick_entry: the compile that answers for `source` among `entries`.
    fn pick<'a>(
        &self,
        entries: &[&'a Entry],
        source: &Path,
        stem: &str,
    ) -> Result<Option<&'a Entry>, String> {
        if entries.is_empty() {
            return Ok(None);
        }
        // A body-less cargo cell compiles its C in `<target>_shims`; that compile speaks for it.
        for name in [stem.to_owned(), format!("{stem}_shims")] {
            if let Some(e) = entries
                .iter()
                .find(|e| e.target.as_ref().is_some_and(|t| t.1 == name))
            {
                return Ok(Some(e));
            }
        }
        let src_dir = source.parent().unwrap_or(Path::new(""));
        let owned: Vec<&Entry> = entries
            .iter()
            .copied()
            .filter(|e| match &e.target {
                None => true,
                Some((d, _)) => {
                    let tdir = self.root.join(d);
                    src_dir == tdir || src_dir.starts_with(&tdir)
                }
            })
            .collect();
        let pool = if owned.is_empty() {
            if self.defines_target(src_dir) {
                return Ok(None);
            }
            entries.to_vec()
        } else {
            owned
        };
        let first = Self::flags(pool[0]);
        if pool.iter().any(|e| Self::flags(e) != first) {
            let names: BTreeSet<_> = pool
                .iter()
                .map(|e| e.target.as_ref().map_or("?", |t| t.1.as_str()))
                .collect();
            return Err(format!(
                "{} is compiled by {} with different flags",
                source.display(),
                names.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        Ok(Some(pool[0]))
    }

    /// The TU's own compile command, else a same-module sibling's with the TU substituted.
    /// `(argv, derived)`: derived = synthesized from the module's CMakeLists (below).
    pub fn argv(
        &self,
        arch: &str,
        tu_rel: &Path,
        stem: &str,
        unicode: bool,
    ) -> Result<Option<(Vec<String>, bool)>, String> {
        if let Some(a) = self.compiled_argv(arch, tu_rel, stem)? {
            return Ok(Some((a, false)));
        }
        Ok(self.derived_argv(arch, tu_rel, unicode)?.map(|a| (a, true)))
    }

    fn compiled_argv(
        &self,
        arch: &str,
        tu_rel: &Path,
        stem: &str,
    ) -> Result<Option<Vec<String>>, String> {
        let Some((index, entries)) = self.by_arch.get(arch) else {
            return Ok(None);
        };
        let source = self.root.join(tu_rel);
        let own: Vec<&Entry> = index
            .get(&source)
            .map(|v| v.iter().map(|&i| &entries[i]).collect())
            .unwrap_or_default();
        if let Some(e) = self.pick(&own, &source, stem)? {
            return Ok(Some(self.retool(e.argv.clone())));
        }
        for rel_dir in self.borrow_dirs(tu_rel) {
            let wanted = [
                self.root.join(&rel_dir),
                self.root.join(format!("build-{arch}")).join(&rel_dir),
            ];
            let want_cxx = is_cxx(&source);
            let mut cands: Vec<&Entry> = entries.iter().collect();
            cands.sort_by_key(|e| is_cxx(&e.file) != want_cxx);
            for e in cands {
                if !e
                    .file
                    .parent()
                    .is_some_and(|p| wanted.iter().any(|w| w == p))
                    || !is_source(&e.file)
                {
                    continue;
                }
                if self.pick(&[e], &e.file, stem).ok().flatten().is_none() {
                    continue;
                }
                if want_cxx
                    && !is_cxx(&e.file)
                    && e.file.file_name().is_some_and(|n| n == "rust_cohab_stub.c")
                {
                    continue; // lacks the module's C++-only include dirs
                }
                let mut argv = e.argv.clone();
                if is_cxx(&e.file) != want_cxx {
                    argv = drop_language_flags(argv);
                }
                let mut swapped = false;
                for i in 1..argv.len() {
                    if matches!(argv[i - 1].as_str(), "-o" | "-MF" | "-MT" | "-MQ") {
                        continue;
                    }
                    if Path::new(&argv[i]) == e.file {
                        argv[i] = source.to_string_lossy().into_owned();
                        swapped = true;
                    }
                }
                if swapped {
                    return Ok(Some(self.retool(argv)));
                }
            }
        }
        Ok(None)
    }

    /// A compile command for a TU of a FULLY cargo-linked module, which compiles no C at all
    /// (no own entry, no sibling): a real TU's command (`derived_base`: ufat.c / pcix's usage.c while
    /// they compile, else a cohab stub; macro_authority's derived entries use the same) for the compiler, target and
    /// repo-wide defines, plus what the module's CMakeLists (and its ancestors') add:
    /// `add_definitions`, `remove_definitions`, `include_directories`, `set_wine_module*`,
    /// `target_compile_definitions` / `target_include_directories`, with the
    /// `set(NAME value)` variables those use (acpi's `${ACPICA_DIR}/include`: dropping that
    /// path silently left acpi-rust unprobed once its last C shim went). An include path whose
    /// variable is still unknown is an error that names it, never a dropped path. UNICODE comes from the
    /// prelude's generated TCHAR block, since add_cargo_module drops set_module_type's flag.
    /// A finding probed this way says so.
    fn derived_argv(
        &self,
        arch: &str,
        tu_rel: &Path,
        unicode: bool,
    ) -> Result<Option<Vec<String>>, String> {
        let mut unresolved = None;
        let argv = self.derived_argv_noting(arch, tu_rel, unicode, &mut unresolved);
        match unresolved {
            Some(why) => Err(why),
            None => Ok(argv),
        }
    }

    fn derived_argv_noting(
        &self,
        arch: &str,
        tu_rel: &Path,
        unicode: bool,
        unresolved: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let moddir = tu_rel
            .ancestors()
            .skip(1)
            .find(|d| {
                !d.as_os_str().is_empty() && self.root.join(d).join("CMakeLists.txt").is_file()
            })?
            .to_path_buf();
        let text = std::fs::read_to_string(self.root.join(&moddir).join("CMakeLists.txt")).ok()?;
        let kernel = KERNEL_KIND.is_match(&text)
            || ["drivers", "sdk/lib/drivers", "ntoskrnl", "hal"]
                .iter()
                .any(|p| moddir.starts_with(p));
        let (index, entries) = self.by_arch.get(arch)?;
        let base = derived_base(&self.root, index, entries, kernel)?;
        let base_rel = base
            .file
            .strip_prefix(&self.root)
            .ok()?
            .strip_prefix(format!("build-{arch}"))
            .or_else(|_| base.file.strip_prefix(&self.root))
            .ok()?;
        let base_dirs = [
            self.root.join(base_rel.parent()?),
            self.root
                .join(format!("build-{arch}"))
                .join(base_rel.parent()?),
        ];
        let bin = self.root.join(format!("build-{arch}"));
        let (mut defs, mut removed, mut incs) = (Vec::new(), BTreeSet::new(), Vec::new());
        incs.push(bin.join(&moddir).to_string_lossy().into_owned());
        incs.push(self.root.join(&moddir).to_string_lossy().into_owned());
        // Directory properties inherit: the ancestors' CMakeLists first, then the module's.
        let mut chain: Vec<PathBuf> = moddir
            .ancestors()
            .filter(|d| !d.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .collect();
        chain.reverse();
        let mut vars: Vec<(String, String)> = Vec::new();
        for dir in chain {
            let Some(t) = cmake_text(&self.root, &dir, &dir.join("CMakeLists.txt"), 0) else {
                continue;
            };
            for (name, value) in cmake_vars(&t) {
                let value = vars
                    .iter()
                    .rev()
                    .fold(value, |v, (n, x)| v.replace(&format!("${{{n}}}"), x));
                vars.push((name, value));
            }
            for call in CMAKE_CALL.captures_iter(&t) {
                let cmd = call[1].to_ascii_lowercase();
                let mut toks: Vec<String> = call[2]
                    .split_whitespace()
                    .map(|w| w.trim_matches('"').to_owned())
                    .collect();
                if cmd.starts_with("target_") && !toks.is_empty() {
                    toks.remove(0);
                }
                let expand = |w: &str| -> Option<String> {
                    let w = vars
                        .iter()
                        .rev()
                        .fold(w.to_owned(), |w, (n, x)| w.replace(&format!("${{{n}}}"), x))
                        .replace("${REACTOS_SOURCE_DIR}", &self.root.to_string_lossy())
                        .replace("${REACTOS_BINARY_DIR}", &bin.to_string_lossy())
                        .replace(
                            "${CMAKE_CURRENT_SOURCE_DIR}",
                            &self.root.join(&dir).to_string_lossy(),
                        )
                        .replace(
                            "${CMAKE_CURRENT_BINARY_DIR}",
                            &bin.join(&dir).to_string_lossy(),
                        );
                    (!w.contains('$')).then_some(w)
                };
                let keyword = |w: &str| {
                    matches!(
                        w,
                        "BEFORE" | "AFTER" | "SYSTEM" | "PRIVATE" | "PUBLIC" | "INTERFACE"
                    )
                };
                match cmd.as_str() {
                    "add_definitions"
                    | "add_compile_definitions"
                    | "target_compile_definitions" => {
                        for w in toks.iter().filter(|w| !keyword(w)) {
                            let Some(w) = expand(w) else { continue };
                            defs.push(if w.starts_with('-') {
                                w
                            } else {
                                format!("-D{w}")
                            });
                        }
                    }
                    "remove_definitions" => removed.extend(toks.iter().cloned()),
                    "include_directories" | "target_include_directories" => {
                        for w in toks.iter().filter(|w| !keyword(w)) {
                            let Some(paths) = expand(w) else {
                                *unresolved = Some(format!(
                                    "{}/CMakeLists.txt: this lint cannot resolve the include path `{w}`",
                                    dir.display()
                                ));
                                continue;
                            };
                            for w in paths.split_whitespace() {
                                let p = if Path::new(w).is_absolute() {
                                    PathBuf::from(w)
                                } else {
                                    self.root.join(&dir).join(w)
                                };
                                incs.push(p.to_string_lossy().into_owned());
                            }
                        }
                    }
                    "set_wine_module" | "set_wine_module_fixme" => {
                        incs.push(
                            self.root
                                .join("sdk/include/wine")
                                .to_string_lossy()
                                .into_owned(),
                        );
                        incs.push(bin.join("sdk/include/wine").to_string_lossy().into_owned());
                        if cmd.ends_with("fixme") {
                            defs.push("-D__WINESRC__".into());
                        }
                    }
                    _ => {}
                }
            }
        }
        if unicode {
            defs.extend(["-DUNICODE".to_owned(), "-D_UNICODE".to_owned()]);
        }
        let mut argv = vec![base.argv[0].clone()];
        argv.extend(incs.into_iter().map(|i| format!("-I{i}")));
        let mut skip = false;
        for a in &base.argv[1..] {
            if skip {
                skip = false;
                continue;
            }
            if matches!(a.as_str(), "-o" | "-MF" | "-MT" | "-MQ") {
                skip = true;
                continue;
            }
            if matches!(a.as_str(), "-c" | "-MD" | "-MMD")
                || removed.contains(a)
                || Path::new(a) == base.file
            {
                continue;
            }
            if let Some(dir) = a.strip_prefix("-I") {
                if base_dirs.iter().any(|b| Path::new(dir) == b) {
                    continue;
                }
            }
            argv.push(a.clone());
        }
        // Lowest priority: Wine's config.h & co. (set_wine_module's dirs, which the cargo
        // conversion dropped from many CMakeLists). Found only when nothing earlier has it.
        argv.push(format!(
            "-I{}",
            self.root.join("sdk/include/wine").display()
        ));
        argv.push(format!("-I{}", bin.join("sdk/include/wine").display()));
        argv.extend(defs);
        if is_cxx(tu_rel) {
            argv = drop_language_flags(argv);
        }
        argv.push(self.root.join(tu_rel).to_string_lossy().into_owned());
        Some(self.retool(argv))
    }

    /// The TU's own directory, then the nearest ancestor whose CMakeLists.txt lists it.
    fn borrow_dirs(&self, tu_rel: &Path) -> Vec<PathBuf> {
        let dir = tu_rel.parent().unwrap_or(Path::new("")).to_path_buf();
        let mut out = vec![dir.clone()];
        for anc in dir.ancestors().skip(1) {
            if anc.as_os_str().is_empty() {
                break;
            }
            let Ok(text) = std::fs::read_to_string(self.root.join(anc).join("CMakeLists.txt"))
            else {
                continue;
            };
            if let Ok(rel) = tu_rel.strip_prefix(anc) {
                if text.contains(&*rel.to_string_lossy()) {
                    out.push(anc.to_path_buf());
                    break;
                }
            }
        }
        out
    }

    /// The pinned toolchain may come from another checkout (it is content-addressed and
    /// commit-independent); nothing else may.
    fn retool(&self, argv: Vec<String>) -> Vec<String> {
        if self.tool_root == self.root {
            return argv;
        }
        let from = format!("{}/.build-tools/", self.root.display());
        let to = format!("{}/.build-tools/", self.tool_root.display());
        argv.into_iter().map(|a| a.replace(&from, &to)).collect()
    }
}

fn drop_language_flags(argv: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for (i, a) in argv.into_iter().enumerate() {
        if skip {
            skip = false;
            continue;
        }
        if a.starts_with("-std=") {
            continue;
        }
        if a == "-x" {
            skip = true;
            continue;
        }
        if a.starts_with("-x") && a.len() > 2 && i > 0 {
            continue;
        }
        out.push(a);
    }
    out
}

/// The compile command retargeted at `probe`, diagnostics only.
pub(crate) fn syntax_argv(argv: &[String], probe: &Path, extra: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in argv {
        if skip {
            skip = false;
            continue;
        }
        if matches!(a.as_str(), "-o" | "-MF" | "-MT" | "-MQ") {
            skip = true;
            continue;
        }
        if matches!(a.as_str(), "-c" | "-MD" | "-MMD")
            || (!out.is_empty() && is_source(Path::new(a)) && !a.starts_with('-'))
        {
            continue;
        }
        out.push(a.clone());
    }
    out.extend(["-w", "-ferror-limit=0"].iter().map(|s| s.to_string()));
    out.extend(extra.iter().map(|s| s.to_string()));
    out.push(probe.to_string_lossy().into_owned());
    out
}

// ───────────────────────────────────────── The probe ─────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Value(i128),
    /// clang declares it but it is not an integer constant expression.
    NotInteger(String),
    Undeclared,
}

const C_FIRST: usize = 4; // 1:#include 2:blank 3:fn-open 4:first name
const CXX_FIRST: usize = 5; // 1:#include 2:blank 3:template 4:fn-open 5:first name

pub fn probe_source(tu: &Path, names: &[String], cxx: bool) -> String {
    let mut lines = vec![format!("#include \"{}\"", tu.display()), String::new()];
    if cxx {
        lines.push("template <long long V> struct rcv_show;".into());
        lines.push("static void rcv_probe(void) {".into());
        for (i, n) in names.iter().enumerate() {
            lines.push(format!("    rcv_show<(long long)({n})> rcv_v{i};"));
        }
    } else {
        lines.push("static void rcv_probe(void) {".into());
        for n in names {
            // `0 +`: a bare enumerator label makes clang name it instead of printing its value.
            let case = format!("case 0 + (long long)({n}):");
            lines.push(format!("    switch ((long long)0) {{ {case} {case} ; }}"));
        }
    }
    lines.push("}".into());
    lines.push(String::new());
    lines.join("\n")
}

static DIAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^(?:[^\n]*[/\\])?rcvprobe\.(?:c|cpp):(\d+):\d+: (?:fatal )?error: ([^\n]*)$")
        .unwrap()
});
static C_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^duplicate case value(?: '(-?\d+)'|: .*? both equal '(-?\d+)')").unwrap()
});
static CXX_VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^implicit instantiation of undefined template 'rcv_show<\(?(-?\d+)[A-Za-z]*\)?>'")
        .unwrap()
});
static UNDECLARED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^use of undeclared identifier '(\w+)'").unwrap());

/// Per-name outcomes from the probe's stderr.
pub fn parse_probe(stderr: &str, names: &[String], cxx: bool) -> Vec<Outcome> {
    let first = if cxx { CXX_FIRST } else { C_FIRST };
    let mut value: Vec<Option<i128>> = vec![None; names.len()];
    let mut other: Vec<Vec<String>> = vec![Vec::new(); names.len()];
    for m in DIAG.captures_iter(stderr) {
        let line: usize = m[1].parse().unwrap_or(0);
        let Some(i) = line.checked_sub(first).filter(|&i| i < names.len()) else {
            continue;
        };
        let msg = m[2].trim();
        let hit = if cxx {
            CXX_VALUE.captures(msg)
        } else {
            C_VALUE.captures(msg)
        };
        match hit
            .and_then(|h| h.get(1).or_else(|| h.get(2)))
            .and_then(|v| v.as_str().parse().ok())
        {
            Some(v) => value[i] = Some(v),
            None => other[i].push(msg.to_owned()),
        }
    }
    names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            if other[i]
                .iter()
                .any(|m| UNDECLARED.captures(m).is_some_and(|c| &c[1] == n))
            {
                return Outcome::Undeclared;
            }
            match (value[i], other[i].first()) {
                // Any other error on the line means clang RECOVERED rather than evaluated
                // (rpcss's `{'n',...}` array initializer came back as a duplicate value 0).
                (Some(v), None) => Outcome::Value(v),
                (_, Some(m)) => Outcome::NotInteger(m.clone()),
                (None, None) => Outcome::NotInteger("no diagnostic for the probe line".into()),
            }
        })
        .collect()
}

pub(crate) static CLANG_RUNS: AtomicUsize = AtomicUsize::new(0);
pub(crate) static CACHE_HITS: AtomicUsize = AtomicUsize::new(0);
static PROBE_SEQ: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn temp_dir() -> Result<TempDir, String> {
    let dir = std::env::temp_dir().join(format!(
        "vibeos-lint-const-vs-clang-{}-{}",
        std::process::id(),
        PROBE_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(TempDir(dir))
}

/// Run one probe; Err when the TU itself does not compile under the command (fatal error).
fn run_probe(
    root: &Path,
    arch: &str,
    argv: &[String],
    tu: &Path,
    names: &[String],
) -> Result<Vec<Outcome>, String> {
    run_probe_full(root, arch, argv, tu, names).map(|(o, _)| o)
}

/// `run_probe`, plus the number of errors outside the probe lines: a TU that does not compile
/// cleanly under the command can hand back recovery values (clang sizes an invalid class 1).
fn run_probe_full(
    root: &Path,
    arch: &str,
    argv: &[String],
    tu: &Path,
    names: &[String],
) -> Result<(Vec<Outcome>, usize), String> {
    let cxx = is_cxx(tu);
    let source = probe_source(&root.join(tu), names, cxx);
    let stderr = probe_stderr(root, arch, argv, &source, cxx)?;
    if let Some(line) = stderr.lines().find(|l| l.contains("fatal error:")) {
        return Err(line.trim().to_owned());
    }
    let foreign = stderr
        .lines()
        .filter(|l| l.contains(": error: ") && !l.contains("rcvprobe."))
        .count();
    Ok((parse_probe(&stderr, names, cxx), foreign))
}

/// The content digest of the compiler a probe runs (`argv[0]`, resolved on PATH), once per
/// run: a toolchain upgrade must not reuse diagnostics from the old one.
pub(crate) fn compiler_id(prog: &str) -> String {
    static IDS: LazyLock<std::sync::Mutex<HashMap<String, String>>> =
        LazyLock::new(Default::default);
    if let Some(id) = IDS.lock().unwrap().get(prog) {
        return id.clone();
    }
    let path = if prog.contains('/') {
        Some(PathBuf::from(prog))
    } else {
        std::env::var_os("PATH").and_then(|p| {
            std::env::split_paths(&p)
                .map(|d| d.join(prog))
                .find(|c| c.is_file())
        })
    };
    let id = path
        .and_then(|p| std::fs::canonicalize(p).ok())
        .and_then(|p| crate::facts_store::digest(&p))
        .unwrap_or_else(|| format!("unresolved:{prog}"));
    IDS.lock().unwrap().insert(prog.to_owned(), id.clone());
    id
}

/// Digests of the probes' discovered inputs, for this run.
static DIGESTS: LazyLock<crate::facts_store::Memo> = LazyLock::new(Default::default);

/// Shared-store namespace of clang probe diagnostics.
const NS_PROBE: &str = "clang-probe-v1";
/// Answers that stopped at a header not found, with the inputs `missing_header_inputs` finds.
/// `NS_PROBE` still holds some that did not record the header with the bad `#include`.
const NS_MISSING: &str = "clang-probe-missing-v1";
const NOT_FOUND: &str = "file not found";

/// clang's diagnostics for one probe, from the fleet-shared facts store when the same probe
/// (compiler bytes, command, working dir and probe text, root-normalised) ran anywhere and
/// every file it read (its `-MD` dependency list) still has the same CONTENT. Same-size,
/// same-mtime rewrites miss; another lane with the same bytes hits. `VIBEOS_BINARY_CACHE=0`
/// or `VIBEOS_LINT_FACTS_CACHE=0` turns it off.
fn probe_stderr(
    root: &Path,
    arch: &str,
    argv: &[String],
    source: &str,
    cxx: bool,
) -> Result<String, String> {
    use crate::facts_store as fs_;
    use sha2::{Digest, Sha256};
    let dir = temp_dir()?;
    let probe = dir.0.join(if cxx { "rcvprobe.cpp" } else { "rcvprobe.c" });
    let deps = dir.0.join("rcvprobe.d");
    let args = syntax_argv(
        argv,
        &probe,
        &["-fsyntax-only", "-MD", "-MF", &deps.to_string_lossy()],
    );
    let here = root.display().to_string();
    let probe_dir = dir.0.to_string_lossy().into_owned();
    let norm = |t: &str| t.replace(&probe_dir, "<probe>").replace(&here, "<root>");
    let build = root.join(format!("build-{arch}"));
    let cwd = if build.is_dir() {
        build
    } else {
        root.to_path_buf()
    };
    let share = fs_::enabled() && std::env::var("VIBEOS_BINARY_CACHE").map_or(true, |v| v != "0");
    let store = fs_::dir(root);
    let mut hasher = Sha256::new();
    for part in [
        NS_PROBE.to_owned(),
        compiler_id(&args[0]),
        norm(&cwd.display().to_string()),
    ]
    .into_iter()
    .chain(args.iter().map(|a| norm(a)))
    .chain([norm(source)])
    {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    }
    let key = fs_::hex(hasher.finalize());
    if share {
        for ns in [NS_PROBE, NS_MISSING] {
            let hit = fs_::get_memo(&store, ns, &key, root, Some(&DIGESTS));
            if let Some(text) = hit.as_ref().and_then(|h| h.as_str()) {
                if ns == NS_MISSING || !text.contains(NOT_FOUND) {
                    CACHE_HITS.fetch_add(1, Ordering::Relaxed);
                    return Ok(text.replace("<root>", &here));
                }
            }
        }
    }
    std::fs::write(&probe, source).map_err(|e| format!("{}: {e}", probe.display()))?;
    CLANG_RUNS.fetch_add(1, Ordering::Relaxed);
    let out = Command::new(&args[0])
        .args(&args[1..])
        .current_dir(&cwd)
        .output()
        .map_err(|e| format!("{}: {e}", args[0]))?;
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if share {
        // At a header not found clang writes no dependency list: ask for it separately.
        let missing = stderr.contains(NOT_FOUND);
        let inputs = if missing {
            missing_header_inputs(&args, &probe, &deps, &cwd)
        } else {
            std::fs::read_to_string(&deps).ok().map(|d| {
                let files = make_deps(&d);
                files
                    .iter()
                    .map(|f| crate::modules::normalize(&cwd.join(f)))
                    .collect()
            })
        };
        // Without the list the answer is not stored.
        if let Some(inputs) = inputs {
            let mut found = fs_::Discovered::default();
            for p in inputs.iter().filter(|p| !p.starts_with(&dir.0)) {
                found.add_file_memo(root, p, &DIGESTS);
            }
            let ns = if missing { NS_MISSING } else { NS_PROBE };
            let _ = fs_::put(&store, ns, &key, &found, serde_json::json!(norm(&stderr)));
        }
    }
    Ok(stderr)
}

/// What an answer that stopped at a header not found depends on: every file the preprocessor
/// reads when it takes missing headers for empty (`-M -MG`, which lists those by the name in
/// the `#include`), and for a missing name every place it could turn up.
fn missing_header_inputs(
    args: &[String],
    probe: &Path,
    deps: &Path,
    cwd: &Path,
) -> Option<Vec<PathBuf>> {
    let kept = args[1..]
        .iter()
        .filter(|a| *a != "-fsyntax-only" && *a != "-MD");
    let out = Command::new(&args[0])
        .args(kept)
        .args(["-M", "-MG"])
        .current_dir(cwd)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let abs = |f: &str| crate::modules::normalize(&cwd.join(f));
    let (read, missing): (Vec<String>, Vec<String>) =
        make_deps(&std::fs::read_to_string(deps).ok()?)
            .into_iter()
            .partition(|f| abs(f).is_file());
    let mut all: Vec<PathBuf> = read.iter().map(|f| abs(f)).collect();
    let mut dirs: BTreeSet<PathBuf> = all
        .iter()
        .filter(|f| *f != probe)
        .filter_map(|f| f.parent().map(Path::to_path_buf))
        .collect();
    for (i, a) in args.iter().enumerate() {
        for flag in ["-I", "-isystem", "-iquote", "-idirafter"] {
            if let Some(d) = a.strip_prefix(flag) {
                let d = if d.is_empty() { args.get(i + 1)? } else { d };
                dirs.insert(abs(d));
            }
        }
    }
    for m in &missing {
        all.extend(dirs.iter().map(|d| crate::modules::normalize(&d.join(m))));
    }
    Some(all)
}

/// The prerequisites of a make-format dependency file (`t.o: a.c b.h \` ...).
pub fn make_deps(text: &str) -> Vec<String> {
    let joined = text.replace("\\\r\n", " ").replace("\\\n", " ");
    let body = joined.split_once(": ").map_or("", |(_, b)| b);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&' ') => {
                cur.push(' ');
                chars.next();
            }
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub(crate) static LINEMARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^# \d+ "([^"]*)""#).unwrap());

/// Where each name is defined, from the TU's own `-E -dD` (only run for mismatches).
fn definition_sites(
    root: &Path,
    arch: &str,
    argv: &[String],
    tu: &Path,
    names: &BTreeSet<String>,
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let args = syntax_argv(argv, &root.join(tu), &["-E", "-dD"]);
    let build = root.join(format!("build-{arch}"));
    let Ok(res) = Command::new(&args[0])
        .args(&args[1..])
        .current_dir(if build.is_dir() {
            build
        } else {
            root.to_path_buf()
        })
        .output()
    else {
        return out;
    };
    let text = String::from_utf8_lossy(&res.stdout);
    let here = format!("{}/", root.display());
    let mut file = String::new();
    let mut enum_site: HashMap<String, String> = HashMap::new();
    for line in text.lines() {
        if let Some(m) = LINEMARKER.captures(line) {
            file = m[1].replace(&here, "");
            continue;
        }
        if let Some(rest) = line.strip_prefix("#define ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if names.contains(&name) {
                out.insert(name, file.clone());
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        for n in names {
            if !enum_site.contains_key(n) && line.contains(n.as_str()) {
                let re = crate::regexes::cached(&format!(r"\b{}\s*(?:=|,|$)", regex::escape(n)))
                    .unwrap();
                if re.is_match(line) {
                    enum_site.insert(n.clone(), file.clone());
                }
            }
        }
    }
    for (n, f) in enum_site {
        out.entry(n).or_insert(f);
    }
    out
}

// ───────────────────────────────────────── Comparison ─────────────────────────────────────────

#[derive(Default)]
struct UnitReport {
    krate: String,
    /// The C twin needs a header the build generates and this build has not made.
    unjudged: Option<String>,
    findings: Vec<String>,
    unevaluable: Vec<String>,
    probed: bool,
    has_twin: bool,
    compared: usize,
    agree: usize,
    mismatched: usize,
    clang_uneval: usize,
    rust_uneval: usize,
    no_c: usize,
    outside: Vec<PathBuf>,
    scope_unknown: usize,
    undecided: Vec<PathBuf>,
}

fn check_unit(u: &Unit, dbs: &CompileDbs) -> UnitReport {
    let mut rep = UnitReport {
        krate: u.krate.clone(),
        has_twin: !u.tus.is_empty(),
        outside: u.outside.clone(),
        scope_unknown: u.scope_unknown,
        undecided: u.undecided.clone(),
        ..Default::default()
    };
    if u.tus.is_empty() {
        return rep;
    }
    let stem = u.krate.trim_end_matches("-rust");
    let names: BTreeSet<String> = u
        .hand
        .iter()
        .filter(|h| !h.cfg_unknown)
        .map(|h| h.name.clone())
        .collect();
    // name -> arch -> (outcome, tu)
    let mut got: BTreeMap<String, BTreeMap<&'static str, (Outcome, PathBuf)>> = BTreeMap::new();
    let mut argv_of: HashMap<(&'static str, PathBuf), Vec<String>> = HashMap::new();
    let mut derived_tus: BTreeSet<PathBuf> = BTreeSet::new();
    let mut pending: Vec<String> = names.iter().cloned().collect();
    let mut errors: Vec<String> = Vec::new();
    let mut headers: Option<String> = None;
    for tu in &u.tus {
        if pending.is_empty() {
            break;
        }

        let todo: Vec<String> = if rep.probed {
            // After one TU answered, a name it did not declare is either the crate's own or
            // file-local to another TU: only probe names that TU (or a module header) spells.
            let text = std::fs::read_to_string(dbs.root.join(tu)).unwrap_or_default();
            let hdrs = headers.get_or_insert_with(|| module_headers(&dbs.root, &u.tus));
            pending
                .iter()
                .filter(|n| text.contains(n.as_str()) || hdrs.contains(n.as_str()))
                .cloned()
                .collect()
        } else {
            pending.clone()
        };
        if todo.is_empty() {
            continue;
        }
        // The arches are independent clang runs: probe them concurrently, merge in order.
        let per_arch: Vec<_> = dbs
            .arches
            .par_iter()
            .map(|&arch| (arch, probe_arch(dbs, arch, tu, stem, u.unicode, &todo)))
            .collect();
        for (arch, r) in per_arch {
            match r {
                ArchProbe::NoCommand => {}
                ArchProbe::Failed(e) => errors.push(e),
                ArchProbe::Done {
                    argv,
                    derived,
                    outcomes,
                    ..
                } => {
                    if derived {
                        derived_tus.insert(tu.clone());
                    }
                    rep.probed = true;
                    for (n, o) in todo.iter().zip(outcomes) {
                        if o != Outcome::Undeclared {
                            got.entry(n.clone())
                                .or_default()
                                .entry(arch)
                                .or_insert((o, tu.clone()));
                        }
                    }
                    argv_of.insert((arch, tu.clone()), argv);
                }
            }
        }
        pending.retain(|n| !got.contains_key(n));
    }
    if rep.probed {
        let gap = partial_generated_gap(&errors, &|a: &str, h: &str| dbs.is_build_output(a, h));
        if !gap.is_empty() {
            rep.unjudged = Some(format!(
                "const-vs-clang cannot judge: {} (in part: names only those TUs declare count as not declared): {} (the gate judges it after its builds)",
                u.krate,
                render_gap(&gap)
            ));
        }
    }
    if !rep.probed {
        if let Some(gap) =
            generated_header_gap(&errors, &|a: &str, h: &str| dbs.is_build_output(a, h))
        {
            rep.unjudged = Some(format!(
                "const-vs-clang cannot judge: {}: {} (the gate judges it after its builds)",
                u.krate,
                render_gap(&gap)
            ));
            return rep;
        }
        let why = errors
            .first()
            .map(|e| e.replace(&format!("{}/", dbs.root.display()), ""))
            .unwrap_or_else(|| "no compile command on any built arch".into());
        rep.findings.push(format!(
            "{}: const-vs-clang {}: cannot probe its C twin ({}): {why}",
            u.prelude.display(),
            u.krate,
            u.tus
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
        return rep;
    }

    // A module file's own const answers to the TU that file translates (status.rs <->
    // status.c), not to whichever TU declares the name first: comctl32's header.c and
    // status.c each #define their own VERT_BORDER, and secur32's ntlm.c and kerberos.c their
    // own CAPS. A name that TU does not declare falls back to the crate-wide answer.
    let mut by_tu: BTreeMap<&PathBuf, BTreeSet<String>> = BTreeMap::new();
    for h in &u.hand {
        let Some(file) = &h.file else { continue };
        let Some(fstem) = c_stem(file) else {
            continue;
        };
        if let Some(tu) = u
            .tus
            .iter()
            .find(|t| t.file_stem().is_some_and(|s| s.to_string_lossy() == fstem))
        {
            by_tu.entry(tu).or_default().insert(h.name.clone());
        }
    }
    let mut own_got: HashMap<(PathBuf, String), BTreeMap<&'static str, (Outcome, PathBuf)>> =
        HashMap::new();
    for (tu, names) in &by_tu {
        let todo: Vec<String> = names.iter().cloned().collect();
        let per_arch: Vec<_> = dbs
            .arches
            .par_iter()
            .map(|&arch| (arch, probe_arch(dbs, arch, tu, stem, u.unicode, &todo)))
            .collect();
        for (arch, r) in per_arch {
            if let ArchProbe::Done { outcomes, .. } = r {
                for (n, o) in todo.iter().zip(outcomes) {
                    if o != Outcome::Undeclared {
                        own_got
                            .entry(((*tu).clone(), n.clone()))
                            .or_default()
                            .insert(arch, (o, (*tu).clone()));
                    }
                }
            }
        }
    }
    let answer = |h: &HandConst| -> Option<&BTreeMap<&'static str, (Outcome, PathBuf)>> {
        let own = h.file.as_ref().and_then(|f| {
            let fstem = c_stem(f)?;
            let tu = u
                .tus
                .iter()
                .find(|t| t.file_stem().is_some_and(|s| s.to_string_lossy() == fstem))?;
            own_got.get(&(tu.clone(), h.name.clone()))
        });
        own.or_else(|| got.get(&h.name))
    };

    // name -> (rust per arch)
    let mut mismatches: Vec<(&HandConst, Vec<(&'static str, i128, i128, u32)>, PathBuf)> =
        Vec::new();
    for h in &u.hand {
        if h.cfg_unknown {
            rep.unevaluable.push(format!(
                "{} {}: a #[cfg] this rule cannot decide",
                u.krate, h.name
            ));
            continue;
        }
        let Some(per) = answer(h) else {
            rep.no_c += 1;
            continue;
        };
        let mut bad = Vec::new();
        let mut compared = false;
        let mut clang_note: Option<String> = None;
        let mut rust_note: Option<String> = None;
        let mut tu_used = PathBuf::new();
        for (&arch, (outcome, tu)) in per {
            if h.arches.as_ref().is_some_and(|a| !a.contains(arch)) {
                continue;
            }
            match outcome {
                Outcome::NotInteger(msg) => {
                    clang_note.get_or_insert_with(|| format!("clang: {msg} ({})", tu.display()));
                }
                Outcome::Undeclared => {}
                Outcome::Value(cv) => {
                    let alias = |n: &str| u.alias(arch, n);
                    let kind = kind_of(&h.ty, arch, &alias);
                    if kind == Kind::NonInt {
                        rust_note.get_or_insert_with(|| {
                            format!("rust type `{}` is not an integer; clang says {cv}", h.ty)
                        });
                        continue;
                    }
                    match u.fold(h, arch, 0) {
                        Err(e) => {
                            rust_note.get_or_insert_with(|| {
                                format!(
                                    "rust value `{}` not foldable ({e}); clang says {cv} ({})",
                                    h.expr,
                                    tu.display()
                                )
                            });
                        }
                        Ok(rv) => {
                            let bits = match kind {
                                Kind::Int { bits, .. } => bits,
                                _ => 32,
                            };
                            compared = true;
                            tu_used = tu.clone();
                            if !same_mod(rv, *cv, bits) {
                                bad.push((arch, rv, *cv, bits));
                            }
                        }
                    }
                }
            }
        }
        if compared {
            rep.compared += 1;
            if bad.is_empty() {
                rep.agree += 1;
            } else {
                rep.mismatched += 1;
                mismatches.push((h, bad, tu_used));
            }
        } else if let Some(n) = clang_note {
            rep.clang_uneval += 1;
            rep.unevaluable.push(format!("{} {}: {n}", u.krate, h.name));
        } else if let Some(n) = rust_note {
            rep.rust_uneval += 1;
            rep.unevaluable.push(format!("{} {}: {n}", u.krate, h.name));
        } else {
            rep.no_c += 1;
        }
    }
    // A derived command cannot know whether the module was built UNICODE (add_cargo_module
    // drops set_module_type's flag): a name whose A/W twin differs (LVN_BEGINLABELEDIT) is
    // re-probed with UNICODE toggled, and one that agrees there is listed, not failed.
    mismatches.retain(|(h, bad, tu)| {
        if !derived_tus.contains(tu) {
            return true;
        }
        let agrees_toggled = bad.iter().all(|&(arch, rv, _, bits)| {
            let Some(argv) = argv_of.get(&(arch, tu.clone())) else { return false };
            let mut flipped: Vec<String> = argv.iter().filter(|a| *a != "-DUNICODE" && *a != "-D_UNICODE").cloned().collect();
            if flipped.len() == argv.len() {
                let at = flipped.len() - 1;
                flipped.insert(at, "-D_UNICODE".into());
                flipped.insert(at, "-DUNICODE".into());
            }
            matches!(run_probe(&dbs.root, arch, &flipped, tu, std::slice::from_ref(&h.name)).as_deref(),
                Ok([Outcome::Value(cv)]) if same_mod(rv, *cv, bits))
        });
        if agrees_toggled {
            rep.mismatched -= 1;
            rep.agree += 1;
            rep.unevaluable.push(format!(
                "{} {}: agrees with the C only with UNICODE toggled; the cargo-linked module's flags are derived and cannot say which ({})",
                u.krate, h.name, tu.display()
            ));
        }
        !agrees_toggled
    });
    if mismatches.is_empty() {
        return rep;
    }
    // Name the header each mismatching name is defined in: one preprocess per (TU, arch), under
    // the first arch that MISMATCHES. Preprocessing under whichever arch had a command first
    // (i386) labelled an arm64-only MI_HIGHEST_USER_ADDRESS row "defined in ndk/i386/mmtypes.h"
    // while its value was ndk/arm64's, and a reader inferred a mis-scoped probe from the label.
    let mut by_tu: BTreeMap<(&'static str, PathBuf), BTreeSet<String>> = BTreeMap::new();
    for (h, bad, tu) in &mismatches {
        // In probe-arch order, so a row that mismatches everywhere keeps its i386 label.
        let first = dbs
            .arches
            .iter()
            .copied()
            .find(|a| bad.iter().any(|b| b.0 == *a))
            .unwrap_or(bad[0].0);
        by_tu
            .entry((first, tu.clone()))
            .or_default()
            .insert(h.name.clone());
    }
    let mut sites: HashMap<String, String> = HashMap::new();
    for ((first, tu), ns) in &by_tu {
        if let Some((arch, argv)) = std::iter::once(first)
            .chain(dbs.arches.iter())
            .find_map(|&a| argv_of.get(&(a, tu.clone())).map(|v| (a, v)))
        {
            sites.extend(definition_sites(&dbs.root, arch, argv, tu, ns));
        }
    }
    // A name the crate-wide fallback answered from ANOTHER TU's own `#define` (in its .c, not
    // a header) is that file's private name, not this one's: freeldr's fat.rs SECTORSIZE (512)
    // was judged against iso.c's file-local SECTORSIZE (2048). When the Rust file has its own
    // twin TU and the define lives in some other C source, it is not this const's C.
    let own_tu = |h: &HandConst| -> Option<&PathBuf> {
        let fstem = c_stem(h.file.as_ref()?)?;
        u.tus
            .iter()
            .find(|t| t.file_stem().is_some_and(|s| s.to_string_lossy() == fstem))
    };
    let mismatches: Vec<_> = mismatches
        .into_iter()
        .filter(|(h, _, _)| {
            let Some(site) = sites.get(&h.name) else {
                return true;
            };
            let is_source = Path::new(site)
                .extension()
                .is_some_and(|e| matches!(e.to_str(), Some("c" | "cpp" | "cc" | "cxx")));
            // The twin may also sit on disk beside the defining file without being a TU the
            // derived flags built: kdgdb's amd64_sup.rs was judged against i386_sup.c's enum.
            let sibling_twin = || {
                let (Some(cs), Some(dir)) =
                    (h.file.as_deref().and_then(c_stem), Path::new(site).parent())
                else {
                    return false;
                };
                Path::new(site)
                    .file_stem()
                    .is_some_and(|s| s.to_string_lossy() != cs)
                    && ["c", "cpp", "cc"]
                        .iter()
                        .any(|e| dbs.root.join(dir).join(format!("{cs}.{e}")).is_file())
            };
            let foreign = is_source
                && (own_tu(h).is_some_and(|t| Path::new(site) != t.as_path()) || sibling_twin());
            if foreign {
                rep.compared -= 1;
                rep.mismatched -= 1;
                rep.no_c += 1;
                rep.unevaluable.push(format!(
                    "{} {}: only {site} defines it, file-locally; {} has its own twin",
                    u.krate,
                    h.name,
                    h.file
                        .as_ref()
                        .map(|f| f.display().to_string())
                        .unwrap_or_default()
                ));
            }
            !foreign
        })
        .collect();
    for (h, bad, tu) in mismatches {
        let render = |v: i128, bits: u32| {
            let u = wrap(v, bits, false);
            if u < 10 {
                format!("{u}")
            } else {
                format!("0x{u:X}")
            }
        };
        let (_, rv, cv, bits) = bad[0];
        let uniform = bad
            .iter()
            .all(|&(_, r, c, b)| same_mod(r, rv, b.min(bits)) && same_mod(c, cv, b.min(bits)));
        let probed: BTreeSet<_> = answer(h)
            .map(|m| m.keys().copied().collect::<Vec<_>>())
            .unwrap_or_default()
            .into_iter()
            .filter(|a| h.arches.as_ref().is_none_or(|s| s.contains(a)))
            .collect();
        let on = if uniform && bad.len() == probed.len() {
            String::new()
        } else {
            format!(
                " on {}",
                bad.iter().map(|b| b.0).collect::<Vec<_>>().join(",")
            )
        };
        let site = sites
            .get(&h.name)
            .map(|s| format!(", defined in {s}"))
            .unwrap_or_default();
        let site = if derived_tus.contains(&tu) {
            format!("{site}; flags derived from its CMakeLists")
        } else {
            site
        };
        // When the C value differs by arch (a sizeof- or pointer-width-derived constant), name
        // each arch's value: printing bad[0]'s value beside the full arch list read as one value
        // everywhere. cdrom's ERROR_LOG_MAXIMUM_SIZE was reported as 0xF0 "on amd64,arm64,i386"
        // when i386's is 0x98, and a fix copied 240 onto every arch.
        let (rust_txt, c_txt, on) = if uniform {
            (render(rv, bits), render(cv, bits), on)
        } else {
            per_arch_values(&bad, &render)
        };
        rep.findings.push(format!(
            "{}:{}: const-vs-clang {} {}: {} = {} (rust) but the C compiles it to {} ({}{site}){on}",
            h.file.as_ref().unwrap_or(&u.prelude).display(),
            h.line,
            u.krate,
            h.name,
            h.ty,
            rust_txt,
            c_txt,
            tu.display(),
        ));
    }
    rep
}

/// `bad` rows whose values differ by arch, rendered per arch: the C side always, grouped by
/// value (`0x98 on i386, 0xF0 on amd64,arm64`), and the Rust side the same way when it also
/// differs. The trailing `on` list is folded into the C text.
fn per_arch_values(
    bad: &[(&'static str, i128, i128, u32)],
    render: &dyn Fn(i128, u32) -> String,
) -> (String, String, String) {
    let group = |pick: &dyn Fn(&(&'static str, i128, i128, u32)) -> String| {
        let mut by: Vec<(String, Vec<&'static str>)> = Vec::new();
        for b in bad {
            let v = pick(b);
            match by.iter_mut().find(|(k, _)| *k == v) {
                Some((_, arches)) => arches.push(b.0),
                None => by.push((v, vec![b.0])),
            }
        }
        by
    };
    let c = group(&|b| render(b.2, b.3));
    let r = group(&|b| render(b.1, b.3));
    let join = |g: &[(String, Vec<&'static str>)]| {
        g.iter()
            .map(|(v, a)| format!("{v} on {}", a.join(",")))
            .collect::<Vec<_>>()
            .join("; ")
    };
    let rust = if r.len() == 1 {
        r[0].0.clone()
    } else {
        join(&r)
    };
    (rust, join(&c), String::new())
}

pub(crate) enum ArchProbe {
    NoCommand,
    Failed(String),
    Done {
        argv: Vec<String>,
        derived: bool,
        outcomes: Vec<Outcome>,
        /// Errors the TU itself produced under the command (not on a probe line).
        tu_errors: usize,
    },
}

pub(crate) fn probe_arch(
    dbs: &CompileDbs,
    arch: &'static str,
    tu: &Path,
    stem: &str,
    unicode: bool,
    todo: &[String],
) -> ArchProbe {
    let (mut argv, derived) = match dbs.argv(arch, tu, stem, unicode) {
        Ok(Some(a)) => a,
        Ok(None) => return ArchProbe::NoCommand,
        Err(e) => return ArchProbe::Failed(e),
    };
    let mut result = run_probe_full(&dbs.root, arch, &argv, tu, todo);
    if derived {
        // A derived command lacks the INTERFACE include dirs of the libraries the module
        // linked before its cargo conversion (conutils, tdilib, ...). A header whose name
        // matches exactly one tracked file outside vendor/ gives that dir.
        for _ in 0..8 {
            let Err(e) = &result else { break };
            let Some(dir) = MISSING_HEADER
                .captures(e)
                .and_then(|m| dbs.unique_header_dir(&m[1]))
            else {
                break;
            };
            let at = argv.len() - 1;
            argv.insert(at, format!("-I{}", dir.display()));
            result = run_probe_full(&dbs.root, arch, &argv, tu, todo);
        }
    }
    match result {
        Ok((outcomes, tu_errors)) => ArchProbe::Done {
            argv,
            derived,
            outcomes,
            tu_errors,
        },
        Err(e) => ArchProbe::Failed(format!("{} on {arch}: {e}", tu.display())),
    }
}

pub(crate) fn module_headers(root: &Path, tus: &[PathBuf]) -> String {
    let dirs: BTreeSet<&Path> = tus.iter().filter_map(|t| t.parent()).collect();
    let mut out = String::new();
    for d in dirs {
        for e in std::fs::read_dir(root.join(d))
            .into_iter()
            .flatten()
            .flatten()
        {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "h") {
                out.push_str(&std::fs::read_to_string(&p).unwrap_or_default());
            }
        }
    }
    out
}

impl Unit {
    fn island(&self, arch: &'static str) -> &Table {
        self.island[arch].get_or_init(|| {
            let mut t = Table::default();
            if let Ok(text) = std::fs::read_to_string(self.src.join(format!("types_{arch}.rs"))) {
                t.add(&text);
            }
            t
        })
    }

    /// A type alias, through the prelude, types.rs, the island and the `-sys` crates.
    fn alias(&self, arch: &'static str, name: &str) -> Option<String> {
        if let Some(a) = self
            .own
            .aliases
            .get(name)
            .or_else(|| self.types.aliases.get(name))
            .or_else(|| self.island(arch).aliases.get(name))
        {
            return Some(a.clone());
        }
        self.sys.iter().find_map(|(_, src)| {
            sys_table(src, arch)
                .get()
                .and_then(|t| t.aliases.get(name).cloned())
        })
    }

    /// Fold a path named inside a const's value on `arch`. `this` is the const being folded:
    /// `pub const X: UINT = crate::types::X as UINT;` names the ISLAND's X, not itself.
    fn resolve(
        &self,
        arch: &'static str,
        path: &str,
        depth: usize,
        this: &str,
        from: Option<&PathBuf>,
    ) -> Option<Result<i128, String>> {
        let segs: Vec<&str> = path.split("::").collect();
        let name = *segs.last()?;
        let head = if segs.len() > 1 { segs[0] } else { "" };
        let sys_named = self.sys.iter().find(|(n, _)| n == head);
        let mut found: Option<HandConst> = None;
        if sys_named.is_none() {
            if name != this && !segs.contains(&"types") {
                found = self.own.get_from(name, arch, from).cloned();
            }
            found = found
                .or_else(|| self.types.get(name, arch).cloned())
                .or_else(|| self.island(arch).get(name, arch).cloned());
        }
        if found.is_none() {
            let pool: Vec<&(String, PathBuf)> = match sys_named {
                Some(s) => vec![s],
                None => self.sys.iter().collect(),
            };
            found = pool.iter().find_map(|(_, src)| {
                sys_table(src, arch)
                    .get()
                    .and_then(|t| t.get(name, arch).cloned())
            });
        }
        let c = found?;
        Some(self.fold(&c, arch, depth))
    }

    fn fold(&self, c: &HandConst, arch: &'static str, depth: usize) -> Result<i128, String> {
        let alias = |n: &str| self.alias(arch, n);
        let lookup = |p: &str, d: usize| self.resolve(arch, p, d, &c.name, c.file.as_ref());
        let env = Env {
            arch,
            aliases: &alias,
            lookup: &lookup,
            depth,
        };
        let v = eval(&c.expr, &env)?;
        Ok(match kind_of(&c.ty, arch, &alias) {
            Kind::Int { bits, signed } => wrap(v, bits, signed),
            _ => v,
        })
    }
}

fn render(reports: &[UnitReport], dbs: &CompileDbs) -> Vec<String> {
    let mut findings: Vec<String> = reports
        .iter()
        .flat_map(|r| r.findings.iter().cloned())
        .collect();
    findings.sort();
    let mut uneval: Vec<String> = reports
        .iter()
        .flat_map(|r| r.unevaluable.iter().cloned())
        .collect();
    uneval.sort();
    let sum = |f: fn(&UnitReport) -> usize| reports.iter().map(f).sum::<usize>();
    let mut out = findings;
    out.extend(
        uneval
            .into_iter()
            .map(|l| format!("const-vs-clang unevaluable: {l}")),
    );
    let mut outside: Vec<String> = reports
        .iter()
        .flat_map(|r| {
            r.outside
                .iter()
                .map(|p| format!("const-vs-clang outside module tree: {}", p.display()))
        })
        .collect();
    outside.sort();
    let n_outside = outside.len();
    out.extend(outside);
    let mut undecided: Vec<String> = reports
        .iter()
        .flat_map(|r| {
            r.undecided
                .iter()
                .map(|p| format!("const-vs-clang undecidable arch scope: {}", p.display()))
        })
        .collect();
    undecided.sort();
    out.extend(undecided);
    let mut unjudged: Vec<String> = reports.iter().filter_map(|r| r.unjudged.clone()).collect();
    unjudged.sort();
    let n_unjudged = unjudged.len();
    out.extend(unjudged);
    let no_twin: Vec<&str> = reports
        .iter()
        .filter(|r| !r.has_twin)
        .map(|r| r.krate.as_str())
        .collect();
    out.push(format!(
        "const-vs-clang summary: arches probed {}; {} crates with hand consts, {} probed, {} without a C twin ({}); {} consts compared, {} agree, {} mismatch, {} clang-unevaluable, {} rust-unfoldable, {} not declared by the C; {} files outside the module tree, {} consts in an undecidable arch scope; {} crates cannot be judged until their generated headers are built",
        dbs.arches.join(","),
        reports.len(),
        reports.iter().filter(|r| r.probed).count(),
        no_twin.len(),
        no_twin.join(" "),
        sum(|r| r.compared),
        sum(|r| r.agree),
        sum(|r| r.mismatched),
        sum(|r| r.clang_uneval),
        sum(|r| r.rust_uneval),
        sum(|r| r.no_c),
        n_outside,
        sum(|r| r.scope_unknown),
        n_unjudged,
    ));
    out
}

/// The compile command `derived_argv` borrows compiler, target and repo-wide defines from.
/// Kernel and user modules compile with the same flags (usage.c's and ufat.c's argv differ
/// only in their output paths), so any C TU will do. The named ones come first, so verdicts
/// don't move; then, deterministically, the first compiled `rust_cohab_stub.c` under the same
/// side of the tree (every cohab cell compiles one). Hardcoding one real TU failed as soon as
/// it was ported: ctail's pcix flip took usage.c out of the DB, and every fully cargo-linked
/// kernel crate (beep, atapi, hal, fastfat, ...) then had "no compile command on any built
/// arch", 79 findings, under both const- and struct-vs-clang.
fn derived_base<'a>(
    root: &Path,
    index: &HashMap<PathBuf, Vec<usize>>,
    entries: &'a [Entry],
    kernel: bool,
) -> Option<&'a Entry> {
    let named = if kernel {
        "drivers/bus/pcix/usage.c"
    } else {
        "dll/win32/ufat/ufat.c"
    };
    if let Some(&i) = index.get(&root.join(named)).and_then(|v| v.first()) {
        return Some(&entries[i]);
    }
    let side: &[&str] = if kernel {
        &["drivers", "sdk/lib/drivers", "ntoskrnl", "hal"]
    } else {
        &["dll", "base", "win32ss"]
    };
    let stubs = || {
        entries
            .iter()
            .filter(|e| e.file.file_name().is_some_and(|n| n == "rust_cohab_stub.c"))
    };
    let on_side = |e: &&Entry| {
        e.file
            .strip_prefix(root)
            .is_ok_and(|r| side.iter().any(|s| r.starts_with(s)))
    };
    stubs()
        .filter(on_side)
        .min_by(|a, b| a.file.cmp(&b.file))
        .or_else(|| stubs().min_by(|a, b| a.file.cmp(&b.file)))
}

/// A CMake file's text with `#` comments stripped and every `include(<file>)` it makes
/// spliced in where it stands, as CMake evaluates it: ntoskrnl's CMakeLists does
/// `include(ntos.cmake)`, whose `add_definitions(-DNTDDI_VERSION=0x05020400)` is the
/// kernel's real NTDDI. Read without it, derived_argv probed ntoskrnl at the base TU's NTDDI,
/// and extypes.h gave MaximumWorkQueue 7 where the kernel's C has 3 (batch 320). `include()`
/// does not change CMAKE_CURRENT_SOURCE_DIR, so a relative path resolves against the
/// INCLUDING directory `dir`. A file that does not exist in the tree (a module name such as
/// `include(CheckCSourceCompiles)`, or a path with an unexpanded variable) is skipped.
fn cmake_text(root: &Path, dir: &Path, rel: &Path, depth: usize) -> Option<String> {
    let raw = std::fs::read_to_string(root.join(rel)).ok()?;
    let mut out = String::new();
    for line in raw.lines() {
        let code = line.split('#').next().unwrap_or("");
        out.push_str(code);
        out.push('\n');
        if depth >= 4 {
            continue;
        }
        let Some(c) = CMAKE_INCLUDE.captures(code) else {
            continue;
        };
        let arg = c[1].trim_matches('"');
        let arg = arg
            .replace("${CMAKE_CURRENT_SOURCE_DIR}/", "")
            .replace("${CMAKE_CURRENT_LIST_DIR}/", "");
        let target = if let Some(r) = arg.strip_prefix("${REACTOS_SOURCE_DIR}/") {
            PathBuf::from(r)
        } else if arg.contains('$') || !arg.ends_with(".cmake") {
            continue;
        } else {
            dir.join(&arg)
        };
        if let Some(inner) = cmake_text(root, dir, &target, depth + 1) {
            out.push_str(&inner);
        }
    }
    Some(out)
}

static CMAKE_INCLUDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*include\s*\(\s*([^)\s]+)[^)]*\)").unwrap());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_ninja_older_than_a_cmake_input_is_stale() {
        let t = std::env::temp_dir().join(format!("stale-ninja-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let root = t.as_path();
        let at = |p: &str, secs: u64| {
            let p = root.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            let f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(p)
                .unwrap();
            f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
                .unwrap();
        };
        assert_eq!(super::stale_commands(root, "amd64"), None, "no build.ninja");
        std::fs::create_dir_all(root.join("build-amd64")).unwrap();
        std::fs::write(
            root.join("build-amd64/build.ninja"),
            "rule x\nbuild build.ninja: RERUN_CMAKE CMakeFiles/v | /tmp/vibeos /tmp/vibeos/a/CMakeLists.txt /tmp/vibeos/with$ space.cmake /tmp/vibeos/build-i386/x.exe || /tmp/vibeos/order-only\n",
        )
        .unwrap();
        at("build-amd64/CMakeFiles/v", 50);
        at("a/CMakeLists.txt", 50);
        at("with space.cmake", 100);
        at("build-i386/x.exe", 900);
        at("build-amd64/build.ninja", 100);
        assert_eq!(super::stale_commands(root, "amd64"), None);
        at("a/CMakeLists.txt", 101);
        assert_eq!(
            super::stale_commands(root, "amd64").unwrap(),
            "/tmp/vibeos/a/CMakeLists.txt is newer than it"
        );
        std::fs::remove_file(root.join("a/CMakeLists.txt")).unwrap();
        assert_eq!(
            super::stale_commands(root, "amd64").unwrap(),
            "its input /tmp/vibeos/a/CMakeLists.txt is gone"
        );
        std::fs::remove_dir_all(&t).unwrap();
    }

    #[test]
    fn a_cmake_include_is_read_where_it_stands() {
        // ntoskrnl's NTDDI lives in `include(ntos.cmake)`, not its CMakeLists (batch 320's
        // MaximumWorkQueue 7-vs-3 false row).
        let root = std::env::temp_dir().join(format!("cvc-include-{}", std::process::id()));
        let k = root.join("ntoskrnl");
        std::fs::create_dir_all(k.join("sub")).unwrap();
        std::fs::write(
            k.join("CMakeLists.txt"),
            "add_definitions(-DA) # include(nope.cmake)\ninclude(ntos.cmake)\ninclude(CheckCSourceCompiles)\nadd_definitions(-DZ)\n",
        )
        .unwrap();
        std::fs::write(
            k.join("ntos.cmake"),
            "add_definitions(\n    -DNTDDI_VERSION=0x05020400)\ninclude(${CMAKE_CURRENT_SOURCE_DIR}/sub/inner.cmake)\n",
        )
        .unwrap();
        // Relative to the INCLUDING dir (ntoskrnl/), not to ntos.cmake's own location.
        std::fs::write(k.join("sub/inner.cmake"), "add_definitions(-DINNER)\n").unwrap();
        let dir = Path::new("ntoskrnl");
        let t = cmake_text(&root, dir, &dir.join("CMakeLists.txt"), 0).unwrap();
        std::fs::remove_dir_all(&root).ok();
        let at = |n: &str| {
            t.find(n)
                .unwrap_or_else(|| panic!("{n} missing from {t:?}"))
        };
        assert!(at("-DA") < at("NTDDI_VERSION=0x05020400"));
        assert!(at("NTDDI_VERSION=0x05020400") < at("-DINNER"));
        assert!(at("-DINNER") < at("-DZ"));
        assert!(
            !t.contains("nope.cmake"),
            "a commented include is not followed"
        );
    }

    #[test]
    fn a_cmake_set_is_a_variable() {
        // acpi's ${ACPICA_DIR}/include, and wine's ${VKD3D_INCLUDE_DIRS} (a list)
        assert_eq!(
            super::cmake_vars(
                "set(ACPICA_DIR ${REACTOS_SOURCE_DIR}/vendor/acpica)\nset(Q \"a/b\")\nset(LIST a\n  b)\nset(EMPTY)\nset(C x CACHE PATH d)\n"
            ),
            [
                ("ACPICA_DIR".to_owned(), "${REACTOS_SOURCE_DIR}/vendor/acpica".to_owned()),
                ("Q".to_owned(), "a/b".to_owned()),
                ("LIST".to_owned(), "a b".to_owned()),
            ]
        );
    }

    #[test]
    fn a_sys_crate_reached_by_two_spellings_is_parsed_once() {
        let d = std::env::temp_dir().join(format!("cvc-sys-key-{}", std::process::id()));
        std::fs::create_dir_all(d.join("a-rust")).unwrap();
        std::fs::create_dir_all(d.join("x-sys/src")).unwrap();
        std::fs::write(d.join("x-sys/src/lib.rs"), "pub const X: u32 = 1;\n").unwrap();
        let direct = sys_table(&d.join("x-sys/src"), "amd64");
        let via = sys_table(&d.join("a-rust/../x-sys/src"), "amd64");
        assert!(
            std::sync::Arc::ptr_eq(&direct, &via),
            "one table per sys crate, not per dependent"
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_ported_derived_base_falls_back_to_a_cohab_stub() {
        // ctail ported pcix's usage.c: with the named kernel base gone from the DB, every fully
        // cargo-linked kernel crate lost its derived command ("no compile command on any built
        // arch", 79 findings). Any C TU's flags serve, so a same-side cohab stub stands in.
        let root = PathBuf::from("/r");
        let e = |f: &str| Entry {
            file: root.join(f),
            argv: vec!["clang".into(), "-DX".into()],
            target: None,
        };
        let mk = |files: &[&str]| {
            let entries: Vec<Entry> = files.iter().map(|f| e(f)).collect();
            let mut index: HashMap<PathBuf, Vec<usize>> = HashMap::new();
            for (i, x) in entries.iter().enumerate() {
                index.entry(x.file.clone()).or_default().push(i);
            }
            (index, entries)
        };
        let with_named = mk(&[
            "dll/foo/rust_cohab_stub.c",
            "drivers/bus/pcix/usage.c",
            "drivers/z/rust_cohab_stub.c",
        ]);
        let pick = |db: &(HashMap<PathBuf, Vec<usize>>, Vec<Entry>), k: bool| {
            derived_base(&root, &db.0, &db.1, k).map(|x| x.file.clone())
        };
        assert_eq!(
            pick(&with_named, true),
            Some(root.join("drivers/bus/pcix/usage.c"))
        );
        let ported = mk(&[
            "dll/foo/rust_cohab_stub.c",
            "drivers/z/rust_cohab_stub.c",
            "drivers/a/rust_cohab_stub.c",
        ]);
        assert_eq!(
            pick(&ported, true),
            Some(root.join("drivers/a/rust_cohab_stub.c"))
        );
        assert_eq!(
            pick(&ported, false),
            Some(root.join("dll/foo/rust_cohab_stub.c"))
        );
        // No stub on the module's side: any stub still beats no command at all.
        let one = mk(&["base/x/rust_cohab_stub.c"]);
        assert_eq!(
            pick(&one, true),
            Some(root.join("base/x/rust_cohab_stub.c"))
        );
        assert_eq!(pick(&mk(&["dll/a/a.c"]), true), None);
    }

    #[test]
    fn a_keyword_escaped_module_file_answers_to_its_c_twin() {
        assert_eq!(
            c_stem(Path::new("src/controls/static_.rs")).as_deref(),
            Some("static")
        );
        assert_eq!(
            c_stem(Path::new("src/region.rs")).as_deref(),
            Some("region")
        );
        assert_eq!(c_stem(Path::new("src/_.rs")).as_deref(), Some("_"));
    }

    #[test]
    fn a_cell_with_unicode_windres_defines_makes_the_module_unicode() {
        let cell = "    let rc_flags: &[&str] = &[];\n    let rc_defines: &[&str] = &[\n        \"UNICODE\",\n        \"WINVER=0x502\",\n    ];\n    let x = \"UNICODE\";\n";
        assert!(cell_defines_unicode(cell));
        let ansi = "    let rc_defines: &[&str] = &[\n        \"_UNICODE_IS_NOT_IT\",\n    ];\n    let later = \"UNICODE\";\n";
        assert!(
            !cell_defines_unicode(ansi),
            "only the rc_defines list counts"
        );
        assert!(!cell_defines_unicode("fn main() {}"));
    }

    #[test]
    fn a_waived_const_is_not_read_and_the_waiver_needs_a_reason() {
        let t = "const A: u32 = 1; // nolint: const-vs-clang (deliberate)\n\
                 const B: u32 = 2; // nolint: const-vs-clang\n\
                 const C: u32 = 3; /* note */ // nolint: const-vs-clang (why)\n\
                 const E: u32 = 5; // nolint: const-contradiction (a collision waiver is not this rule's)\n\
                 const D: u32 =\n    4; // nolint: const-vs-clang (multi-line, waived on its last line)\n";
        let names: Vec<_> = module_consts(t).into_iter().map(|h| h.name).collect();
        assert_eq!(names, ["B", "E"]);
    }

    #[test]
    fn cfg_scopes_are_three_valued() {
        let all = |v: &[&'static str]| Ok(Some(v.iter().copied().collect::<BTreeSet<_>>()));
        assert_eq!(scope_eval(r#"target_arch = "x86""#), all(&["i386"]));
        assert_eq!(
            scope_eval(r#"not(target_arch = "x86")"#),
            all(&["amd64", "arm64"])
        );
        assert_eq!(scope_eval(r#"feature = "uefi""#), Ok(None));
        assert_eq!(scope_eval("test"), all(&[]));
        assert_eq!(
            scope_eval(r#"target_os = "windows""#),
            all(&["i386", "amd64", "arm64"])
        );
        assert!(scope_eval(r#"target_vendor = "pc""#).is_err());
    }

    #[test]
    fn module_files_take_the_scope_of_the_tree_that_reaches_them() {
        let root = std::env::temp_dir().join(format!("cvc-scopes-{}", std::process::id()));
        let src = root.join("src");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(src.join("outer")).unwrap();
        std::fs::create_dir_all(src.join("elsewhere")).unwrap();
        let w = |p: &str, t: &str| std::fs::write(src.join(p), t).unwrap();
        w(
            "lib.rs",
            "//! docs that quote #![cfg(test)] must not count\n\
             #![cfg_attr(not(test), no_std)]\n\
             #[cfg(target_arch = \"x86\")]\n\
             mod x86only;\n\
             mod r#move;\n\
             #[path = \"elsewhere/moved.rs\"] pub mod moved;\n\
             pub mod outer {\n    #[cfg(target_arch = \"aarch64\")]\n    pub mod inner;\n}\n\
             fn f() { if true { mod hidden; } }\n",
        );
        w("x86only.rs", "");
        w("move.rs", "");
        w(
            "elsewhere/moved.rs",
            "#![cfg(not(target_arch = \"x86\"))]\n",
        );
        w("outer/inner.rs", "");
        w("hidden.rs", "");
        let m = module_scopes(&src);
        let arches = |p: &str| m.get(&src.join(p)).map(|s| (s.arches.clone(), s.unknown));
        let set = |v: &[&'static str]| Some(v.iter().copied().collect::<BTreeSet<_>>());
        assert_eq!(arches("lib.rs"), Some((None, false)));
        assert_eq!(arches("x86only.rs"), Some((set(&["i386"]), false)));
        assert_eq!(arches("move.rs"), Some((None, false)));
        assert_eq!(
            arches("elsewhere/moved.rs"),
            Some((set(&["amd64", "arm64"]), false))
        );
        assert_eq!(arches("outer/inner.rs"), Some((set(&["arm64"]), false)));
        assert_eq!(arches("hidden.rs").map(|a| a.1), Some(true));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_per_arch_c_value_is_named_per_arch() {
        let render = |v: i128, _b: u32| format!("0x{v:X}");
        let bad = [
            ("i386", 0x1F4, 0x98, 32),
            ("amd64", 0x1F4, 0xF0, 32),
            ("arm64", 0x1F4, 0xF0, 32),
        ];
        let (r, c, on) = super::per_arch_values(&bad, &render);
        assert_eq!(r, "0x1F4");
        assert_eq!(c, "0x98 on i386; 0xF0 on amd64,arm64");
        assert_eq!(on, "");
    }

    #[test]
    fn a_module_files_file_scope_consts_are_read_at_any_visibility() {
        let t = "pub const SUPPORTED_OPTIONS: DWORD = 0x1 | 0x4 | 0x8;\n\
                 const PRIVATE_ONE: u32 = 7;\n\
                 fn f() {\n    const LOCAL: u32 = 1;\n}\n\
                 impl X {\n    pub const ASSOC: u32 = 2;\n}\n";
        let got: Vec<(String, String)> = module_consts(t)
            .into_iter()
            .map(|h| (h.name, h.expr))
            .collect();
        assert_eq!(
            got,
            vec![
                ("SUPPORTED_OPTIONS".into(), "0x1 | 0x4 | 0x8".into()),
                ("PRIVATE_ONE".into(), "7".into()),
            ]
        );
        // The prelude reader keeps its old meaning: `pub` only, indentation allowed.
        assert_eq!(consts(t, false).len(), 2);
    }

    fn fold(expr: &str, arch: &str) -> Result<i128, String> {
        let aliases: HashMap<String, String> = [
            ("HKEY".to_string(), "*mut HKEY__".to_string()),
            ("MYENUM".into(), "::core::ffi::c_int".into()),
        ]
        .into();
        let lookup = |p: &str, _d: usize| match p.rsplit("::").next().unwrap_or(p) {
            "BASE" => Some(Ok(0x100)),
            "BROKEN" => Some(Err("nope".into())),
            _ => None,
        };
        let alias = |n: &str| aliases.get(n).cloned();
        eval(
            expr,
            &Env {
                arch,
                aliases: &alias,
                lookup: &lookup,
                depth: 0,
            },
        )
    }

    #[test]
    fn literals_and_suffixes() {
        assert_eq!(
            parse_int_literal("0x8000_0002u32").unwrap(),
            (0x8000_0002, Some("u32".into()))
        );
        assert_eq!(parse_int_literal("1_000").unwrap(), (1000, None));
        assert_eq!(parse_int_literal("0b1010").unwrap().0, 10);
        assert_eq!(
            parse_int_literal("0o17i64").unwrap(),
            (15, Some("i64".into()))
        );
        assert!(parse_int_literal("0xu8").is_err());
    }

    #[test]
    fn folds_casts_and_operators() {
        assert_eq!(fold("0x80004005u32 as i32", "amd64").unwrap(), -2147467259);
        assert_eq!(
            fold("(0x80004005u32) as HRESULT", "amd64").unwrap(),
            -2147467259
        );
        // Sign-extend through i32, then pointer-width: HKEY_LOCAL_MACHINE.
        assert_eq!(
            fold("0x8000_0002u32 as i32 as isize as HKEY", "amd64").unwrap(),
            0xFFFF_FFFF_8000_0002
        );
        assert_eq!(
            fold("0x8000_0002u32 as i32 as isize as HKEY", "i386").unwrap(),
            0x8000_0002
        );
        assert_eq!(fold("64 << 16", "amd64").unwrap(), 0x40_0000);
        assert_eq!(fold("!0u32", "amd64").unwrap(), 0xFFFF_FFFF);
        assert_eq!(fold("-1", "amd64").unwrap(), -1);
        assert_eq!(fold("BASE | 0x2 + 1", "amd64").unwrap(), 0x103);
        assert_eq!(fold("crate::types::BASE as u8", "amd64").unwrap(), 0);
        assert_eq!(fold("core::ptr::null_mut()", "amd64").unwrap(), 0);
        assert_eq!(fold("u16::MAX", "amd64").unwrap(), 0xFFFF);
        assert_eq!(fold("1 as MYENUM", "amd64").unwrap(), 1);
        assert!(fold("BROKEN", "amd64").is_err());
        assert!(fold("UNKNOWN_NAME", "amd64").is_err());
        assert!(fold("core::mem::size_of::<u32>()", "amd64").is_err());
        assert!(fold("unsafe { core::mem::zeroed() }", "amd64").is_err());
        assert!(fold("1.5", "amd64").is_err());
    }

    #[test]
    fn compares_modulo_declared_width() {
        let none = |_: &str| None;
        let k = |t: &str, a: &str| kind_of(t, a, &none);
        assert_eq!(
            k("DWORD", "amd64"),
            Kind::Int {
                bits: 32,
                signed: false
            }
        );
        assert_eq!(
            k("crate::island::DWORD", "amd64"),
            Kind::Int {
                bits: 32,
                signed: false
            }
        );
        assert_eq!(
            k("usize", "i386"),
            Kind::Int {
                bits: 32,
                signed: false
            }
        );
        assert_eq!(
            k("usize", "arm64"),
            Kind::Int {
                bits: 64,
                signed: false
            }
        );
        assert_eq!(
            k("*mut c_void", "amd64"),
            Kind::Int {
                bits: 64,
                signed: false
            }
        );
        assert_eq!(
            k("HKEY", "i386"),
            Kind::Int {
                bits: 32,
                signed: false
            }
        );
        assert_eq!(k("&[u16]", "amd64"), Kind::NonInt);
        assert_eq!(k("f64", "amd64"), Kind::NonInt);
        assert_eq!(k("SomeEnum_t", "amd64"), Kind::Unknown);
        // HRESULT E_FAIL: Rust hex vs the C's signed value.
        assert!(same_mod(0x80004005, -2147467259, 32));
        assert!(!same_mod(0x80004005, 0x80004001, 32));
        // 64-bit: the upper half counts.
        assert!(!same_mod(0x1_0000_0000, 0, 64));
        assert!(same_mod(0x1_0000_0000, 0, 32));
        assert_eq!(wrap(0xFFFF_FFFF, 32, true), -1);
        assert_eq!(wrap(-1, 16, false), 0xFFFF);
    }

    #[test]
    fn generated_blocks_are_excluded() {
        let text = "\
pub const NULL: *mut c_void = core::ptr::null_mut();
// ==== port facts: constants evaluated by clang from the C headers (generated -- `rustconv port resolve`) ====
pub const GEN_A: u32 = 1;
pub const GEN_B: u32 =
    2;
// ==== end port facts ====
/// docs
pub const S_OK: HRESULT = 0; // hand
pub(crate) const E_FAIL: HRESULT = 0x80004005u32 as i32;
pub const fn not_a_const(x: u32) -> u32 { x }
pub const MULTI: DWORD = 0xFFFF_0000
    | 0x1; /* trailing */
#[cfg(target_arch = \"x86\")]
pub const ONLY32: usize = 4;
#[cfg(feature = \"x\")]
pub const ODD: u32 = 1;
// ==== port macros: the module's own C macros (generated -- `rustconv port macros`) ====
pub const GEN_C: u32 = 3;
// ==== end port macros ====
";
        let hand = consts(text, false);
        let names: Vec<_> = hand.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, ["NULL", "S_OK", "E_FAIL", "MULTI", "ONLY32", "ODD"]);
        assert_eq!(hand[1].ty, "HRESULT");
        assert_eq!(hand[1].expr, "0");
        assert_eq!(hand[1].line, 8);
        assert_eq!(hand[3].expr, "0xFFFF_0000 | 0x1");
        assert_eq!(hand[4].arches, Some(["i386"].into_iter().collect()));
        assert!(hand[5].cfg_unknown);
        let all: Vec<_> = consts(text, true).into_iter().map(|h| h.name).collect();
        assert!(all.contains(&"GEN_B".to_string()) && all.contains(&"GEN_C".to_string()));
    }

    #[test]
    fn a_cfg_above_a_comment_still_scopes_the_const() {
        let (a, unknown) = cfg_of(
            "#[cfg(any(target_arch = \"x86_64\", target_arch = \"aarch64\"))]\n\
             // The PDE region spans all 512 PML4 slots.\n\
             /// doc line\n",
        );
        assert!(!unknown);
        assert_eq!(a, Some(["amd64", "arm64"].into_iter().collect()));
        // A non-attribute item between still ends the scan.
        let (a, _) = cfg_of("#[cfg(target_arch = \"x86\")]\nconst X: u32 = 1;\n");
        assert_eq!(a, None);
    }

    #[test]
    fn cfg_predicates() {
        let s = |v: &[&'static str]| Some(v.iter().copied().collect::<BTreeSet<_>>());
        assert_eq!(
            cfg_eval("not(target_arch = \"x86\")"),
            s(&["amd64", "arm64"])
        );
        assert_eq!(
            cfg_eval("any(target_arch = \"x86_64\", target_arch = \"aarch64\")"),
            s(&["amd64", "arm64"])
        );
        assert_eq!(cfg_eval("target_pointer_width = \"32\""), s(&["i386"]));
        assert_eq!(cfg_eval("test"), None);
    }

    #[test]
    fn parses_c_and_cxx_probe_diagnostics() {
        let names: Vec<String> = ["S_OK", "HKEY_LOCAL_MACHINE", "NOT_IN_C", "E_FAIL", "ARR"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let c = "\
/tmp/x/rcvprobe.c:4:55: error: duplicate case value '0'
/tmp/x/rcvprobe.c:5:20: error: expression is not an integer constant expression
/tmp/x/rcvprobe.c:5:60: error: expression is not an integer constant expression
/tmp/x/rcvprobe.c:6:20: error: use of undeclared identifier 'NOT_IN_C'
/tmp/x/rcvprobe.c:7:70: error: duplicate case value: 'E_FAIL' and 'E_FAIL' both equal '-2147467259'
/tmp/x/rcvprobe.c:8:30: error: expected ';' after expression
/tmp/x/rcvprobe.c:8:70: error: duplicate case value '0'
some/header.h:10:1: error: unrelated
";
        assert_eq!(
            parse_probe(c, &names, false),
            vec![
                Outcome::Value(0),
                Outcome::NotInteger("expression is not an integer constant expression".into()),
                Outcome::Undeclared,
                Outcome::Value(-2147467259),
                Outcome::NotInteger("expected ';' after expression".into()),
            ]
        );
        let cxx = "\
rcvprobe.cpp:5:5: error: implicit instantiation of undefined template 'rcv_show<0>'
rcvprobe.cpp:6:14: error: non-type template argument is not a constant expression
rcvprobe.cpp:7:20: error: use of undeclared identifier 'NOT_IN_C'
rcvprobe.cpp:8:5: error: implicit instantiation of undefined template 'rcv_show<-2147467259>'
";
        let got = parse_probe(cxx, &names, true);
        assert_eq!(got[0], Outcome::Value(0));
        assert!(matches!(got[1], Outcome::NotInteger(_)));
        assert_eq!(got[2], Outcome::Undeclared);
        assert_eq!(got[3], Outcome::Value(-2147467259));
        // A probe line with no diagnostic at all is never read as a value.
        assert!(matches!(got[4], Outcome::NotInteger(_)));
        let src = probe_source(Path::new("/r/a.c"), &names[..2], false);
        assert_eq!(
            src.lines().nth(C_FIRST - 1).unwrap().contains("(S_OK)"),
            true
        );
        let src = probe_source(Path::new("/r/a.cpp"), &names[..2], true);
        assert_eq!(
            src.lines().nth(CXX_FIRST - 1).unwrap().contains("(S_OK)"),
            true
        );
    }

    #[test]
    fn flip_comments_name_the_twin() {
        let root = std::env::temp_dir().join(format!("const-vs-clang-flip-{}", std::process::id()));
        std::fs::create_dir_all(root.join("dll/win32/demo/sub")).unwrap();
        for f in ["main.c", "sub/x.cpp"] {
            std::fs::write(root.join("dll/win32/demo").join(f), "").unwrap();
        }
        let text = "\
    # main.c  # replaced by Rust (sdk/lib/rust/demo-rust/src/demo/main.rs)
# sub/x.cpp — replaced by Rust (demo-rust)
# gone.c  # replaced by Rust (sdk/lib/rust/demo-rust/src/gone.rs)
";
        let metas = vec![(PathBuf::from("dll/win32/demo/CMakeLists.txt"), text)];
        let got = flipped_tus(&metas, &root);
        std::fs::remove_dir_all(&root).unwrap();
        let tus: Vec<_> = got["demo-rust"]
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        assert_eq!(tus, ["dll/win32/demo/main.c", "dll/win32/demo/sub/x.cpp"]);
    }

    #[test]
    fn make_deps_lists_prerequisites() {
        let d = "t.o: /r/a.c /r/b\\ c.h \\\n  /r/d.h\n";
        assert_eq!(make_deps(d), ["/r/a.c", "/r/b c.h", "/r/d.h"]);
    }

    #[test]
    fn shell_split_handles_quotes() {
        assert_eq!(
            shell_split(r#"clang -DX="a b" -I'/p q' c.c"#),
            ["clang", "-DX=a b", "-I/p q", "c.c"]
        );
        assert_eq!(shell_split(r#"-DSTR=\"v\""#), [r#"-DSTR="v""#]);
    }

    /// Probe diagnostics are shared across lanes by content: identical bytes at another root
    /// hit; a header rewritten at the same size misses; a "not found" answer is asked
    /// again once the header turns up or its `#include` goes. Real clang. (Each scenario has
    /// its own root: a run memoises digests, as a lint run's inputs do not change.)
    #[test]
    fn probe_diagnostics_shared_by_content_across_lanes() {
        let t = std::env::temp_dir().join(format!("cvc-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::env::set_var("VIBEOS_LINT_FACTS_DIR", t.join("store"));
        let lane = |name: &str, header: Option<&str>| -> PathBuf {
            let root = t.join(name);
            std::fs::create_dir_all(root.join("inc")).unwrap();
            if let Some(h) = header {
                std::fs::write(root.join("inc/s.h"), h).unwrap();
            }
            std::fs::write(root.join("a.c"), "#include \"s.h\"\n").unwrap();
            root
        };
        let probe = |root: &Path| -> (String, usize) {
            let argv: Vec<String> = ["clang", &format!("-I{}/inc", root.display()), "-c"]
                .into_iter()
                .map(String::from)
                .chain([
                    root.join("a.c").display().to_string(),
                    "-o".into(),
                    "a.o".into(),
                ])
                .collect();
            let source = format!(
                "#include \"{}/a.c\"\nint probe[sizeof(struct S)] = {{ [99] = 0 }};\n",
                root.display()
            );
            let before = CLANG_RUNS.load(Ordering::Relaxed);
            let e = probe_stderr(root, "amd64", &argv, &source, false).unwrap();
            let e = e
                .lines()
                .filter(|l| l.contains("error"))
                .map(|l| l.split(": error: ").nth(1).unwrap_or(l).to_owned())
                .collect::<Vec<_>>()
                .join("\n");
            (e, CLANG_RUNS.load(Ordering::Relaxed) - before)
        };
        let four = "struct S { int a; };\n";
        let (first, runs) = probe(&lane("a", Some(four)));
        assert_eq!(runs, 1);
        assert!(
            first.contains("excess elements") || first.contains("exceeds"),
            "{first}"
        );
        assert_eq!(
            probe(&lane("b", Some(four))),
            (first.clone(), 0),
            "same bytes, other lane: hit"
        );
        let (_, runs) = probe(&lane("c", Some("struct S { char a[4]; };\n")));
        assert_eq!(runs, 1, "a header with new bytes at the same size misses");
        let (missing, runs) = probe(&lane("d", None));
        assert!(runs == 1 && missing.contains("not found"), "{missing}");
        assert_eq!(probe(&lane("e", None)).1, 0, "same missing header: hit");
        let gone = "#include <sub/gone.h>\nstruct S { int a; };\n";
        let (bad, runs) = probe(&lane("f", Some(gone)));
        assert!(runs == 1 && bad.contains(NOT_FOUND), "{bad}");
        assert_eq!(probe(&lane("g", Some(gone))).1, 0, "same bad include: hit");
        let found = lane("h", Some(gone));
        std::fs::create_dir_all(found.join("inc/sub")).unwrap();
        std::fs::write(found.join("inc/sub/gone.h"), "").unwrap();
        assert_eq!(probe(&found), (first.clone(), 1), "the header is there now");
        let fixed = lane("i", Some("struct S { int a; };\n\n"));
        assert_eq!(
            probe(&fixed),
            (first, 1),
            "the header no longer includes it"
        );
        std::env::remove_var("VIBEOS_LINT_FACTS_DIR");
        let _ = std::fs::remove_dir_all(&t);
    }
}
