//! `scan_struct_vs_clang` — every HAND-WRITTEN `#[repr(C)]` struct or union in a crate with a C
//! twin, against what the module's own C lays the same-named type out as.
//!
//! The class: a hand-written `#[repr(C)]` type is a transcription of a C struct, and nothing
//! checks it. Bindgen islands are generated from the headers; `scan_pack_drift` only catches a
//! LOST `pack`; a dropped, reordered or re-typed field passes everything until it corrupts
//! memory at run time. upstream-sync had to check oleaut32's 16 SLTG structs against clang by
//! hand. This rule asks both compilers:
//!
//! * **C side** — the twin discovery, compile commands and probe of `scan_const_vs_clang`:
//!   `sizeof(T)` and `__builtin_offsetof(T, field)` are integer constant expressions, so the
//!   same duplicate-`case` (C) / undefined-template (C++) diagnostic prints their values, for
//!   every name of a crate in ONE clang run per TU per arch. `T` is tried both as a typedef
//!   and as a tag (`struct _FOO`), and only a complete record type counts as a match (the
//!   `offsetof` of a member that does not exist must say "no member named"). `_Alignof` is
//!   asked of both names, since `typedef __ALIGNED(16) struct _FOO {...} FOO;` aligns `FOO` only.
//! * **Rust side** — the compiler, not a text model: every candidate crate is mirrored into a
//!   scratch cargo workspace under `.cache/vibeos-lint/struct-vs-clang/<arch>/` (symlinks for
//!   every file, a copy for each file that defines a candidate), and each such copy gets a
//!   trailing module of `const _: [(); C] = [(); size_of::<super::T>()];` lines, one per size
//!   and offset, with clang's value as `C`. `cargo check` reports each line whose Rust value
//!   differs as "expected an array with a size of C, found one with a size of R" — stable Rust,
//!   private types and fields included, `r#type` included. A sentinel line that always fails
//!   proves the file was compiled for that arch at all.
//!
//! Results are cached fleet-wide in `facts_store` by content (clang: `probe_stderr`; Rust: per
//! crate and arch, keyed by content: see `rust_side`).
//! Generic, nested and `#[cfg]`-field types, names with no C record of that name, anonymous
//! members and bit-fields are LISTED, never failed; a size or offset that differs fails.
//!
//! The baseline's rows with `align_of` alone date from 2026-12-25, when alignment was first
//! compared; size and every offset of those types agree. (The 25 rows "not checked" that came
//! with them differ in alignment alone too, but clang does not get through their C file, so its
//! value is not trusted.) Sixteen are LESS strict than the C
//! (rtl-heap's six on i386, freeldr's four, ACPI's two, CDB, PCI_COMMON_CONFIG,
//! FILE_STANDARD_INFORMATION, PROPVARIANT). Most are views of buffers that exist already;
//! inflib's FILE_STANDARD_INFORMATION is a local, whose callee asks for 4 bytes. shell32's
//! PROPVARIANT has locals too, on i386, and not every use of them was followed: look again
//! when i386 may assume SSE2 (step 7 of the i386 plan), since the compiler may then use
//! instructions that need the alignment. A new one matters where Rust declares the object and
//! somebody relies on the address. The others are STRICTER, for want of a `packed`: harmless while the
//! pointer is aligned, undefined behaviour where it points into a file's bytes, as user32's
//! `NE_TYPEINFO` and the OS/2 headers can; those want `repr(C, packed(N))`.
//!
//! `// nolint: struct-vs-clang (why)` among a type's attributes (between the previous item
//! and the `struct` keyword) waives a DELIBERATE divergence where the reader sees it: a
//! Rust-only object that shares a C name, or a prefix view of a larger C record. The reason
//! is required. A waived type is still PROBED: a difference is LISTED (`struct-vs-clang
//! waived:`, with the measured layouts) instead of failing, and a waived type whose layouts
//! MATCH fails as a stale waiver, so fixed divergences do not keep their excuse. A waiver
//! excuses a known difference, not a missing check: a type that cannot be compared is
//! treated like any other. Kept beside the code, not in the baseline, which
//! `--update-baseline` regenerates and cannot carry a reason.
use super::const_vs_clang::{self as cvc, ArchProbe, CompileDbs, Outcome};
use crate::{Corpus, Rule, SourceSet};
use rayon::prelude::*;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

pub struct StructVsClang;

impl Rule for StructVsClang {
    fn name(&self) -> &'static str {
        "scan_struct_vs_clang"
    }
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        cvc::META
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        // The CLI regenerates stale trees, but a direct single-rule run may
        // reach us between configure and header generation or before either.
        let pending = prerequisites(&c.root);
        if !pending.is_empty() {
            return Ok(pending);
        }
        let metas: Vec<(PathBuf, &str)> = c
            .sources("const-vs-clang-meta")
            .map(|f| (f.path.clone(), f.text.as_str()))
            .collect();
        run(&c.root, &metas)
    }
}

fn prerequisites(root: &Path) -> Vec<String> {
    let mut pending = Vec::new();
    for arch in cvc::ARCHES {
        let build = root.join(format!("build-{arch}"));
        // Match CompileDbs::load: amd64 is required, other arches join when configured.
        if arch != "amd64" && !build.join("compile_commands.json").is_file() {
            continue;
        }
        let why = ["compile_commands.json", "build.ninja", "sdk/include/psdk/winnt.h"]
            .into_iter()
            .find(|p| !build.join(p).is_file())
            .map(|p| format!("missing {p}"))
            .or_else(|| {
                vibeos_codegen::cells::require_configured(root, &build)
                    .err()
                    .map(|e| e.to_string())
            });
        if let Some(why) = why {
            pending.push(format!(
                "{}{arch} {why}. Run ./vibeos-cli build --arch {arch} --headers-only",
                crate::verdict::NOT_READY
            ));
        }
    }
    pending
}

fn timing(label: &str, t: std::time::Instant) {
    if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
        eprintln!(
            "TIMING\tscan_struct_vs_clang:{label}\t{:.3}",
            t.elapsed().as_secs_f64()
        );
    }
}

// ─────────────────────────────── Rust side: the hand-written types ───────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandStruct {
    pub name: String,
    pub union: bool,
    /// 1-based line of the `struct`/`union` keyword.
    pub line: usize,
    /// Named fields as the Rust spells them (`r#type`, `type_`); empty for tuple/unit types.
    pub fields: Vec<String>,
    pub arches: Option<BTreeSet<&'static str>>,
    pub cfg_unknown: bool,
    /// Why the Rust side cannot be probed (generic, nested in a block, a `#[cfg]` field).
    pub skip: Option<&'static str>,
    /// `// nolint: struct-vs-clang (why)` among its attributes: a known, deliberate divergence.
    pub waived: bool,
}

static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^[ \t]*(?:pub(?:\([^)\n]*\))?[ \t]+)?(struct|union)[ \t]+([A-Za-z_]\w*)")
        .unwrap()
});

static WAIVER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"//.*\bnolint:\s*struct-vs-clang\s*\(\S").unwrap());

/// Bindgen islands and other generated files are checked elsewhere (or are the C, verbatim).
pub fn is_generated_file(file_name: &str, text: &str) -> bool {
    file_name.starts_with("types_")
        || file_name.contains("bindgen_")
        || crate::after_notice(text).lines().take(3).any(|l| {
            l.contains("automatically generated by rust-bindgen") || l.contains("@generated")
        })
}

/// The text of a balanced `open`..`close` group starting at `at` (which holds `open`).
fn balanced(s: &str, at: usize, open: u8, close: u8) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &b) in s.as_bytes()[at..].iter().enumerate() {
        if b == open {
            depth += 1;
        } else if b == close {
            depth -= 1;
            if depth == 0 {
                return Some(at + i + 1);
            }
        }
    }
    None
}

/// Every `#[name(...)]` attribute argument list in `region`.
fn attr_args<'a>(region: &'a str, name: &str) -> Vec<&'a str> {
    let needle = format!("#[{name}(");
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = region[from..].find(&needle) {
        let open = from + i + needle.len() - 1;
        match balanced(region, open, b'(', b')') {
            Some(end) => {
                out.push(&region[open + 1..end - 1]);
                from = end;
            }
            None => break,
        }
    }
    out
}

fn split_top(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    for i in 0..b.len() {
        match b[i] {
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b'>' if i > 0 && b[i - 1] == b'-' => {}
            b')' | b']' | b'}' | b'>' => depth -= 1,
            b',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// `(field name, under #[cfg])` of one named-field segment, or None when it is not one.
fn field_of(seg: &str) -> Option<(String, bool)> {
    let mut s = seg.trim();
    let mut cfg = false;
    while s.starts_with("#[") {
        let end = balanced(s, 1, b'[', b']')?;
        cfg |= s[..end].starts_with("#[cfg");
        s = s[end..].trim_start();
    }
    if let Some(rest) = s.strip_prefix("pub") {
        let rest = rest.trim_start();
        s = if rest.starts_with('(') {
            rest[balanced(rest, 0, b'(', b')')?..].trim_start()
        } else {
            rest
        };
    }
    let raw = s.starts_with("r#");
    let body = if raw { &s[2..] } else { s };
    let len = body
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(body.len());
    if len == 0
        || !body[len..].trim_start().starts_with(':')
        || body[len..].trim_start().starts_with("::")
    {
        return None;
    }
    let name = if raw {
        format!("r#{}", &body[..len])
    } else {
        body[..len].to_owned()
    };
    Some((name, cfg))
}

/// Every hand-written `#[repr(C...)]` struct and union of `text` outside the generated blocks.
pub fn structs(text: &str) -> Vec<HandStruct> {
    let generated = cvc::generated_lines(text);
    let blank = crate::twins::blank_rust(text);
    let bytes = blank.as_bytes();
    let mut out = Vec::new();
    let (mut line, mut depth, mut counted) = (0usize, 0i32, 0usize);
    for m in ITEM.captures_iter(&blank) {
        let at = m.get(0).unwrap().start();
        for &b in &bytes[counted..at] {
            match b {
                b'\n' => line += 1,
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
        }
        counted = at;
        if generated.get(line).copied().unwrap_or(false) {
            continue;
        }
        // The attributes: everything since the previous item or block boundary.
        let region_start = blank[..at].rfind(['}', ';', '{']).map_or(0, |i| i + 1);
        let region = &text[region_start..at];
        let repr_c = attr_args(region, "repr")
            .iter()
            .any(|a| split_top(a).iter().any(|t| t.trim() == "C"));
        if !repr_c {
            continue;
        }
        let mut arches: Option<BTreeSet<&'static str>> = None;
        let mut cfg_unknown = false;
        for pred in attr_args(region, "cfg") {
            match cvc::cfg_eval(pred) {
                Some(a) => {
                    arches = Some(match arches {
                        Some(s) => s.intersection(&a).copied().collect(),
                        None => a,
                    })
                }
                None => cfg_unknown = true,
            }
        }
        let name = m[2].to_owned();
        let union = &m[1] == "union";
        let after = m.get(0).unwrap().end();
        let rest = blank[after..].trim_start();
        let next = after + (blank.len() - after - rest.len());
        let mut skip = (depth != 0).then_some("defined inside a block");
        let waived = region.lines().any(|l| WAIVER.is_match(l));
        let mut fields = Vec::new();
        if rest.starts_with('<') {
            skip = skip.or(Some("generic"));
        } else if let Some(open) = blank[next..].find(['{', '(', ';']).map(|i| next + i) {
            if bytes[open] == b'{' {
                if let Some(close) = balanced(&blank, open, b'{', b'}') {
                    for seg in split_top(&blank[open + 1..close - 1]) {
                        if seg.trim().is_empty() {
                            continue;
                        }
                        match field_of(seg) {
                            Some((f, cfg)) => {
                                if cfg {
                                    skip = skip.or(Some("a field under #[cfg]"));
                                }
                                fields.push(f);
                            }
                            None => skip = skip.or(Some("a field this rule cannot parse")),
                        }
                    }
                }
            }
        }
        out.push(HandStruct {
            name,
            union,
            line: line + 1,
            fields,
            arches,
            cfg_unknown,
            skip,
            waived,
        });
    }
    out
}

const RUST_KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "union", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// The C member names a Rust field may stand for, most literal first: `r#type` is `type`;
/// bindgen's keyword escape `type_` is `type_` or `type`.
pub fn member_names(rust: &str) -> Vec<String> {
    if let Some(raw) = rust.strip_prefix("r#") {
        return vec![raw.to_owned()];
    }
    let mut out = vec![rust.to_owned()];
    if let Some(stem) = rust.strip_suffix('_') {
        if RUST_KEYWORDS.contains(&stem) {
            out.push(stem.to_owned());
        }
    }
    out
}

// ─────────────────────────────────────── Crates ───────────────────────────────────────

pub struct Site {
    /// Repo-relative.
    pub file: PathBuf,
    pub s: HandStruct,
}

pub struct CrateUnit {
    pub krate: String,
    pub dir: PathBuf,
    pub sites: Vec<Site>,
    pub tus: Vec<PathBuf>,
    pub unicode: bool,
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn crate_units(root: &Path, metas: &[(PathBuf, &str)]) -> Result<Vec<CrateUnit>, String> {
    let flips = cvc::flipped_tus(metas, root);
    let rust = root.join("sdk/lib/rust");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&rust)
        .map_err(|e| format!("{}: {e}", rust.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("src/lib.rs").is_file() && p.join("Cargo.toml").is_file())
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy();
            !n.ends_with("-sys") && !n.ends_with("-cargo")
        })
        .collect();
    dirs.sort();
    Ok(dirs
        .par_iter()
        .filter_map(|dir| {
            let krate = dir.file_name().unwrap().to_string_lossy().into_owned();
            let src = dir.join("src");
            let mut files = Vec::new();
            rs_files(&src, &mut files);
            let mut sites = Vec::new();
            for f in files {
                let name = f.file_name().unwrap().to_string_lossy().into_owned();
                let Ok(text) = std::fs::read_to_string(&f) else {
                    continue;
                };
                if is_generated_file(&name, &text) || !text.contains("repr(") {
                    continue;
                }
                let rel = f.strip_prefix(root).unwrap().to_path_buf();
                for s in structs(&text) {
                    sites.push(Site {
                        file: rel.clone(),
                        s,
                    });
                }
            }
            if sites.is_empty() {
                return None;
            }
            let tus = cvc::twin_tus(root, &krate, &src, metas, &flips);
            let unicode = cvc::module_is_unicode(
                dir,
                &std::fs::read_to_string(src.join("prelude.rs")).unwrap_or_default(),
            );
            Some(CrateUnit {
                krate,
                dir: dir.clone(),
                sites,
                tus,
                unicode,
            })
        })
        .collect())
}

// ─────────────────────────────────────── C side ───────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Size,
    /// `offsetof` of a member no type has: "no member named" proves a complete record.
    Record,
    /// `_Alignof(T)`: an alignment written on the typedef belongs to the typedef's name alone.
    Align,
    /// For a Rust `_FOO`: is `FOO` a record of the same size, so its typedef, and how is it
    /// aligned. The C declares its variables by that name.
    AliasSize,
    AliasRecord,
    AliasAlign,
    /// C++ only: `__is_standard_layout(T)` -- a class with a vtable or bases is laid out by
    /// the C++ ABI, and a Rust object standing in for it is not a transcription of a C struct.
    StdLayout,
    Field(usize, usize),
}

/// The spellings a Rust name may have in C: the typedef, and (C only) the tag.
fn forms(s: &HandStruct, cxx: bool) -> Vec<String> {
    if cxx {
        vec![s.name.clone()]
    } else {
        let tag = if s.union { "union" } else { "struct" };
        vec![s.name.clone(), format!("{tag} {}", s.name)]
    }
}

/// The typedef that goes with a tag by the headers' habit: `FOO` for `_FOO`.
fn alias(name: &str) -> Option<&str> {
    let alias = name.strip_prefix('_')?;
    alias.starts_with(|c: char| c.is_ascii_uppercase()).then_some(alias)
}

/// The probe expressions for `sites`, with what each one asks.
fn c_exprs(sites: &[&HandStruct], cxx: bool) -> (Vec<String>, Vec<(usize, usize, Slot)>) {
    let mut exprs = Vec::new();
    let mut slots = Vec::new();
    for (si, s) in sites.iter().enumerate() {
        for (fi, form) in forms(s, cxx).into_iter().enumerate() {
            exprs.push(format!("sizeof({form})"));
            slots.push((si, fi, Slot::Size));
            exprs.push(format!("__builtin_offsetof({form}, vibeos_no_such_member)"));
            slots.push((si, fi, Slot::Record));
            let align = if cxx { "alignof" } else { "_Alignof" };
            exprs.push(format!("{align}({form})"));
            slots.push((si, fi, Slot::Align));
            if let (Some(alias), 0) = (alias(&s.name), fi) {
                exprs.push(format!("sizeof({alias})"));
                slots.push((si, fi, Slot::AliasSize));
                exprs.push(format!("__builtin_offsetof({alias}, vibeos_no_such_member)"));
                slots.push((si, fi, Slot::AliasRecord));
                exprs.push(format!("{align}({alias})"));
                slots.push((si, fi, Slot::AliasAlign));
            }
            if cxx {
                exprs.push(format!("__is_standard_layout({form})"));
                slots.push((si, fi, Slot::StdLayout));
            }
            for (k, f) in s.fields.iter().enumerate() {
                for (a, m) in member_names(f).into_iter().enumerate() {
                    exprs.push(format!("__builtin_offsetof({form}, {m})"));
                    slots.push((si, fi, Slot::Field(k, a)));
                }
            }
        }
    }
    (exprs, slots)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CLayout {
    /// `FOO` or `struct _FOO`.
    pub form: String,
    pub size: i128,
    /// The strictest of its C names' alignments; None if clang gave none.
    pub align: Option<i128>,
    /// Per Rust field: its C offset, or why there is none (bit-field, no such member).
    pub offsets: Vec<Result<i128, String>>,
    /// A C++ class that is not standard-layout (vtable, base classes).
    pub cxx_abi: bool,
}

/// The layout clang gave one struct, from the outcomes of its slots; None = no complete
/// record of that name in this TU.
fn c_layout(s: &HandStruct, cxx: bool, got: &[(Slot, usize, &Outcome)]) -> Option<CLayout> {
    for (fi, form) in forms(s, cxx).into_iter().enumerate() {
        let of = |slot: Slot| {
            got.iter()
                .find(|(sl, f, _)| *sl == slot && *f == fi)
                .map(|t| t.2)
        };
        let complete = |o: Option<&Outcome>| matches!(o, Some(Outcome::NotInteger(m)) if m.starts_with("no member named"));
        let record = complete(of(Slot::Record));
        let Some(Outcome::Value(size)) = of(Slot::Size) else {
            continue;
        };
        if !record {
            continue;
        }
        let offsets = (0..s.fields.len())
            .map(|k| {
                let mut why = None;
                for a in 0..member_names(&s.fields[k]).len() {
                    match of(Slot::Field(k, a)) {
                        Some(Outcome::Value(v)) => return Ok(*v),
                        Some(Outcome::NotInteger(m)) => {
                            why.get_or_insert_with(|| short_reason(m));
                        }
                        _ => {}
                    }
                }
                Err(why.unwrap_or_else(|| "no C member".into()))
            })
            .collect();
        let cxx_abi = matches!(of(Slot::StdLayout), Some(Outcome::Value(0)));
        let value = |f: usize, slot: Slot| {
            got.iter().find(|(sl, x, _)| *sl == slot && *x == f).and_then(|t| match t.2 {
                Outcome::Value(v) => Some(*v),
                _ => None,
            })
        };
        let aliased = value(0, Slot::AliasSize) == Some(*size)
            && complete(got.iter().find(|(sl, _, _)| *sl == Slot::AliasRecord).map(|t| t.2));
        let align = value(fi, Slot::Align)
            .map(|a| a.max(value(0, Slot::AliasAlign).filter(|_| aliased).unwrap_or(0)));
        return Some(CLayout {
            form,
            size: *size,
            align,
            offsets,
            cxx_abi,
        });
    }
    None
}

fn short_reason(msg: &str) -> String {
    if msg.starts_with("no member named") {
        "no C member of that name".into()
    } else if msg.contains("bit-field") {
        "a C bit-field".into()
    } else {
        format!("clang: {msg}")
    }
}

/// What one compared type comes to, once the cannot-judge cases are out of the way.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Matched,
    Mismatched,
    /// A waived type whose layouts still differ: listed with the difference, not failed.
    WaivedDiffers,
    /// A waived type whose layouts match: the waiver has outlived its divergence; fails.
    StaleWaiver,
    /// Nothing compared on any arch: unevaluable, waived or not.
    NotCompared,
}

fn verdict(waived: bool, differs: bool, compared: bool) -> Verdict {
    match (waived, differs, compared) {
        (true, true, _) => Verdict::WaivedDiffers,
        (false, true, _) => Verdict::Mismatched,
        (true, false, true) => Verdict::StaleWaiver,
        (false, false, true) => Verdict::Matched,
        (_, false, false) => Verdict::NotCompared,
    }
}

#[derive(Default)]
struct CSide {
    /// site index -> arch -> (layout, tu)
    got: BTreeMap<usize, BTreeMap<&'static str, (CLayout, PathBuf)>>,
    argv_of: HashMap<(&'static str, PathBuf), Vec<String>>,
    derived_tus: BTreeSet<PathBuf>,
    /// TUs that did not compile cleanly under their command on some arch (values ignored).
    unclean: BTreeSet<PathBuf>,
    probed: bool,
    /// TU -> arch -> why it gave no layouts there, for a reason other than a header the build
    /// has yet to generate. `any` when no built arch has a command for it.
    failed: BTreeMap<PathBuf, BTreeMap<&'static str, String>>,
    error: Option<String>,
    /// Every probe failed on a header the build generates and has not made.
    unjudged: Option<String>,
    /// Some TUs did: names only they define read as "no C record" until it is built.
    partly_unjudged: Option<String>,
    /// site -> its own TU, which needs a header the build has not generated.
    own_gap: BTreeMap<usize, PathBuf>,
    /// site -> the arches whose probe of it failed on a header the build has not generated
    /// and that no other TU answered. A verdict for that site covers fewer arches than a
    /// full build's, so its text (`... on arm64` for `... on amd64,arm64`) cannot match the
    /// baseline: a headers-only build-amd64 turned six baselined findings NEW this way.
    gap_arches: BTreeMap<usize, BTreeSet<&'static str>>,
    /// site -> the arches on which a TU asked before the one that answered needs such a header.
    /// The answer may be another view of the type, so only an agreement counts: with no build
    /// at all, shell32's C++ TUs could not be read, and appbar.c, which sees the shell
    /// interfaces inside a pack(1) region, made 502 types NEW (2026-12-26).
    second_hand: BTreeMap<usize, BTreeSet<&'static str>>,
}

/// The arches a disagreement on `site` has to wait for: those with no answer, and those whose
/// answer is second-hand. None when there is no disagreement, or nothing to wait for.
fn waits<'a, D>(
    gap: &'a BTreeMap<usize, BTreeSet<&'static str>>,
    second_hand: &'a BTreeMap<usize, BTreeSet<&'static str>>,
    site: usize,
    diffs: &BTreeMap<&'static str, D>,
) -> Option<BTreeSet<&'static str>> {
    let of = |m: &'a BTreeMap<usize, BTreeSet<&'static str>>| m.get(&site).into_iter().flatten();
    let late = of(second_hand).filter(|a| diffs.contains_key(*a));
    let arches: BTreeSet<_> = of(gap).chain(late).copied().collect();
    (!diffs.is_empty() && !arches.is_empty()).then_some(arches)
}

/// The C TU a Rust file translates, by file stem (`collection.rs` -> `collection.c`): its
/// answer wins. Two TUs can define different file-local structs of one name (dmusic's
/// `instrument_entry` in band.c and collection.c) or see one header under different defines
/// (rpcrt4's ndr_typelib.c sets USE_STUBLESS_PROXY, cproxy.c does not).
pub fn own_tu<'a>(rust_file: &Path, tus: &'a [PathBuf]) -> Option<&'a PathBuf> {
    let stem = rust_file.file_stem()?;
    let mut hits = tus.iter().filter(|t| t.file_stem() == Some(stem));
    let first = hits.next()?;
    hits.next().is_none().then_some(first)
}

fn c_side(u: &CrateUnit, dbs: &CompileDbs) -> CSide {
    let mut out = CSide::default();
    let stem = u.krate.trim_end_matches("-rust");
    let mut pending: Vec<usize> = (0..u.sites.len()).collect();
    let own: Vec<Option<&PathBuf>> = u.sites.iter().map(|s| own_tu(&s.file, &u.tus)).collect();
    let mut headers: Option<String> = None;
    let mut errors = Vec::new();
    let mut gap_tus: BTreeSet<PathBuf> = BTreeSet::new();
    for tu in &u.tus {
        let owned: Vec<usize> = (0..u.sites.len()).filter(|&i| own[i] == Some(tu)).collect();
        if pending.is_empty() && owned.is_empty() {
            continue;
        }
        let mut todo: Vec<usize> = if out.probed {
            let text = std::fs::read_to_string(dbs.root.join(tu)).unwrap_or_default();
            let hdrs = headers.get_or_insert_with(|| cvc::module_headers(&dbs.root, &u.tus));
            pending
                .iter()
                .copied()
                .filter(|&i| {
                    let n = u.sites[i].s.name.as_str();
                    text.contains(n) || hdrs.contains(n)
                })
                .collect()
        } else {
            pending.clone()
        };
        todo.extend(owned);
        todo.sort_unstable();
        todo.dedup();
        if todo.is_empty() {
            continue;
        }
        let cxx = cvc::is_cxx(tu);
        let sites: Vec<&HandStruct> = todo.iter().map(|&i| &u.sites[i].s).collect();
        let (exprs, slots) = c_exprs(&sites, cxx);
        let per_arch: Vec<_> = dbs
            .arches
            .par_iter()
            .map(|&arch| {
                (
                    arch,
                    cvc::probe_arch(dbs, arch, tu, stem, u.unicode, &exprs),
                )
            })
            .collect();
        if per_arch
            .iter()
            .all(|(_, r)| matches!(r, ArchProbe::NoCommand))
        {
            out.failed
                .entry(tu.clone())
                .or_default()
                .insert("any", "no compile command".into());
        }
        for (arch, r) in per_arch {
            match r {
                ArchProbe::NoCommand => {}
                ArchProbe::Failed(e) => {
                    if cvc::generated_header_gap(std::slice::from_ref(&e), &|a: &str, h: &str| {
                        dbs.is_build_output(a, h)
                    })
                    .is_some()
                    {
                        gap_tus.insert(tu.clone());
                        for &site in &todo {
                            out.gap_arches.entry(site).or_default().insert(arch);
                        }
                    } else {
                        out.failed
                            .entry(tu.clone())
                            .or_default()
                            .insert(arch, e.clone());
                    }
                    errors.push(e)
                }
                ArchProbe::Done {
                    argv,
                    derived,
                    outcomes,
                    tu_errors,
                } => {
                    out.probed = true;
                    if tu_errors > 0 {
                        // Its values may be recovery values (clang sizes an invalid class 1):
                        // an agreement still counts, a disagreement is listed, not failed.
                        out.unclean.insert(tu.clone());
                    }
                    if derived {
                        out.derived_tus.insert(tu.clone());
                    }
                    for (j, &site) in todo.iter().enumerate() {
                        let got: Vec<(Slot, usize, &Outcome)> = slots
                            .iter()
                            .zip(&outcomes)
                            .filter(|((si, _, _), _)| *si == j)
                            .map(|((_, f, sl), o)| (*sl, *f, o))
                            .collect();
                        if let Some(l) = c_layout(sites[j], cxx, &got) {
                            let per = out.got.entry(site).or_default();
                            if own[site] == Some(tu) {
                                per.insert(arch, (l, tu.clone()));
                                if let Some(arches) = out.second_hand.get_mut(&site) {
                                    arches.remove(arch);
                                }
                            } else {
                                per.entry(arch).or_insert_with(|| {
                                    if out.gap_arches.get(&site).is_some_and(|g| g.contains(arch)) {
                                        out.second_hand.entry(site).or_default().insert(arch);
                                    }
                                    (l, tu.clone())
                                });
                            }
                        }
                    }
                    out.argv_of.insert((arch, tu.clone()), argv);
                }
            }
        }
        pending.retain(|i| !out.got.contains_key(i));
    }
    // An arch another TU answered for is judged after all.
    for (site, arches) in out.gap_arches.iter_mut() {
        if let Some(per) = out.got.get(site) {
            arches.retain(|a| !per.contains_key(a));
        }
    }
    out.gap_arches.retain(|_, a| !a.is_empty());
    // A type whose OWN TU needs a header the build has not generated: another TU's answer
    // may be a different struct or other defines (rpcrt4's ndr_typelib.c without
    // ndr_types.h fell back to cproxy.c's CInterfaceProxyHeader), so it waits for the build.
    for (i, o) in own.iter().enumerate() {
        if let Some(tu) = o.filter(|t| gap_tus.contains(*t)) {
            out.got.remove(&i);
            out.own_gap.insert(i, (*tu).clone());
        }
    }
    if out.probed {
        let gap =
            cvc::partial_generated_gap(&errors, &|a: &str, h: &str| dbs.is_build_output(a, h));
        if !gap.is_empty() {
            out.partly_unjudged = Some(cvc::render_gap(&gap));
        }
    }
    if !out.probed {
        if let Some(gap) =
            cvc::generated_header_gap(&errors, &|a: &str, h: &str| dbs.is_build_output(a, h))
        {
            out.unjudged = Some(cvc::render_gap(&gap));
            return out;
        }
        out.error = Some(
            errors
                .first()
                .map(|e| e.replace(&format!("{}/", dbs.root.display()), ""))
                .unwrap_or_else(|| "no compile command on any built arch".into()),
        );
    }
    out
}

static TAG_DEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:struct|union|class)\s+(\w+)\s*(?::[^;{]*)?\{").unwrap());
static TYPEDEF_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\}\s*((?:[\w*]+\s*,\s*)*[\w*]+)\s*;").unwrap());

/// Where each named record is defined, from the TU's own `-E` (only run for mismatches).
fn struct_sites(
    root: &Path,
    arch: &str,
    argv: &[String],
    tu: &Path,
    names: &BTreeSet<String>,
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let args = cvc::syntax_argv(argv, &root.join(tu), &["-E"]);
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
    for line in text.lines() {
        if let Some(m) = cvc::LINEMARKER.captures(line) {
            file = m[1].replace(&here, "");
            continue;
        }
        for m in TAG_DEF.captures_iter(line) {
            if names.contains(&m[1]) {
                out.entry(m[1].to_owned()).or_insert_with(|| file.clone());
            }
        }
        for m in TYPEDEF_NAME.captures_iter(line) {
            for n in m[1].split(',') {
                let n = n.trim().trim_start_matches('*').trim();
                if names.contains(n) {
                    out.entry(n.to_owned()).or_insert_with(|| file.clone());
                }
            }
        }
    }
    out
}

// ─────────────────────────────────────── Rust side ───────────────────────────────────────

const PROBE_MOD: &str = "__vibeos_layout_probe";
const SENTINEL: &str = "const _: [(); 0] = [(); 1];";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    Size,
    Align,
    Field(usize),
}

/// One probe line: site index, what it measures, clang's value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub site: usize,
    pub what: What,
    pub expect: i128,
}

pub fn probe_line(name: &str, fields: &[String], l: &Line) -> String {
    match l.what {
        What::Size => format!(
            "const _: [(); {}] = [(); ::core::mem::size_of::<super::{name}>()];",
            l.expect
        ),
        What::Align => format!(
            "const _: [(); {}] = [(); ::core::mem::align_of::<super::{name}>()];",
            l.expect
        ),
        What::Field(k) => format!(
            "const _: [(); {}] = [(); ::core::mem::offset_of!(super::{name}, {})];",
            l.expect, fields[k]
        ),
    }
}

/// The copy of `text` with the probe module appended, and the 1-based line of the sentinel
/// (probe line `i` is on `sentinel + 1 + i`).
pub fn with_probe(text: &str, lines: &[String]) -> (String, usize) {
    let mut out = text.to_owned();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("#[allow(warnings, clippy::all)]\n#[doc(hidden)]\n");
    out.push_str(&format!("mod {PROBE_MOD} {{\n"));
    let sentinel = out.matches('\n').count() + 1;
    out.push_str(SENTINEL);
    out.push('\n');
    for l in lines {
        out.push_str(l);
        out.push('\n');
    }
    out.push_str("}\n");
    (out, sentinel)
}

static ARRAY_SIZES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"expected an array with a size of (\d+), found one with a size of (\d+)").unwrap()
});

/// What rustc said about one probe line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RustSays {
    Equal,
    Differs(i128),
    Error(String),
    /// The sentinel never fired: the file is not compiled for this arch.
    NotCompiled(String),
}

/// `(file, line) -> label` diagnostics of one crate's copies, plus the files compiled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diags {
    pub errors: BTreeMap<(String, usize), String>,
    /// The crate's first error outside the probe modules (why a sentinel may not fire).
    pub crate_error: Option<String>,
}

pub fn read_line(d: &Diags, file: &str, line: usize, sentinel: usize) -> RustSays {
    if !d.errors.contains_key(&(file.to_owned(), sentinel)) {
        return RustSays::NotCompiled(
            d.crate_error
                .clone()
                .unwrap_or_else(|| "the file is not compiled for this arch".into()),
        );
    }
    match d.errors.get(&(file.to_owned(), line)) {
        None => RustSays::Equal,
        Some(label) => match ARRAY_SIZES.captures(label) {
            Some(c) => RustSays::Differs(c[2].parse().unwrap_or(-1)),
            None => RustSays::Error(label.clone()),
        },
    }
}

/// `Cargo.toml` of a mirrored crate: renamed package, original lib name, no `links`, and
/// every path that leaves the crate made absolute (the mirror lives elsewhere).
pub fn mirror_manifest(text: &str, real_dir: &Path) -> String {
    static PATH_KEY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\bpath\s*=\s*"([^"]+)""#).unwrap());
    let mut out = String::new();
    let mut section = String::new();
    let mut pkg_name: Option<String> = None;
    let mut lib_has_name = false;
    let mut saw_lib = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            section = t.to_owned();
            if t == "[lib]" {
                saw_lib = true;
            }
        }
        if section == "[package]" {
            if let Some(v) = t
                .strip_prefix("name")
                .map(str::trim_start)
                .and_then(|r| r.strip_prefix('='))
            {
                let n = v.trim().trim_matches('"').to_owned();
                out.push_str(&format!("name = \"vlp-{n}\"\n"));
                pkg_name = Some(n);
                continue;
            }
            if t.starts_with("links") || t.starts_with("workspace") {
                continue;
            }
        }
        if section == "[lib]" && t.starts_with("name") {
            lib_has_name = true;
        }
        let line = PATH_KEY.replace_all(line, |c: &regex::Captures| {
            let v = &c[1];
            if v.starts_with("..") {
                let abs = crate::modules::normalize(&real_dir.join(v));
                format!("path = \"{}\"", abs.display())
            } else {
                c[0].to_owned()
            }
        });
        out.push_str(&line);
        out.push('\n');
    }
    let lib = pkg_name.unwrap_or_default().replace('-', "_");
    if !saw_lib {
        out.push_str(&format!("\n[lib]\nname = \"{lib}\"\n"));
    } else if !lib_has_name {
        out = out.replacen("[lib]\n", &format!("[lib]\nname = \"{lib}\"\n"), 1);
    }
    out
}

static PATH_DEP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\bpath\s*=\s*"(\.\.[^"]*)""#).unwrap());

/// A file pulled in from outside its own directory tree: `#[path = "../x-rust/src/y.rs"]`,
/// `include!("../...")`.
static OUTSIDE_FILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:\bpath\s*=\s*|\binclude(?:_str|_bytes)?!\s*\(\s*)"(\.\.[^"]*)""#).unwrap()
});

/// The sibling crates whose files `dir`'s sources include directly. Cargo knows nothing of
/// them, yet the crate does not compile without them and its layouts can change with them.
fn included_siblings(dir: &Path) -> BTreeSet<PathBuf> {
    let mut files = Vec::new();
    rs_files(&dir.join("src"), &mut files);
    let Some(parent) = dir.parent() else {
        return BTreeSet::new();
    };
    let mut out = BTreeSet::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        for m in OUTSIDE_FILE.captures_iter(&text) {
            let p = crate::modules::normalize(&f.parent().unwrap_or(dir).join(&m[1]));
            let Some(first) = p
                .strip_prefix(parent)
                .ok()
                .and_then(|r| r.components().next())
            else {
                continue;
            };
            let sibling = parent.join(first);
            if sibling != dir && sibling.join("Cargo.toml").is_file() {
                out.insert(sibling);
            }
        }
    }
    out
}

/// The crate dir, every path dependency's dir and every sibling whose files they include,
/// transitively.
fn dep_dirs(dir: &Path, memo: &Mutex<HashMap<PathBuf, Vec<PathBuf>>>) -> Vec<PathBuf> {
    if let Some(v) = memo.lock().unwrap().get(dir) {
        return v.clone();
    }
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if !seen.insert(d.clone()) {
            continue;
        }
        let manifest = std::fs::read_to_string(d.join("Cargo.toml")).unwrap_or_default();
        for m in PATH_DEP.captures_iter(&manifest) {
            let p = crate::modules::normalize(&d.join(&m[1]));
            if p.join("Cargo.toml").is_file() {
                stack.push(p);
            }
        }
        stack.extend(included_siblings(&d));
    }
    let v: Vec<PathBuf> = seen.into_iter().collect();
    memo.lock().unwrap().insert(dir.to_path_buf(), v.clone());
    v
}

/// One crate's Rust probe on one arch: the files to copy (repo-relative path -> content) and
/// where each probe line landed.
struct RustJob {
    unit: usize,
    files: BTreeMap<PathBuf, (String, usize)>,
    /// (site, what) -> (repo-relative file, line)
    at: BTreeMap<(usize, What), (PathBuf, usize)>,
    /// sha256 of the probe copies (repo-relative path + text)
    probe: String,
    /// The mirrored manifest and its `vlp-` package name.
    manifest: String,
    name: String,
    /// The content key, once the crate's features are resolved.
    key: String,
}

fn triple(arch: &str) -> &'static str {
    match arch {
        "i386" => "i686-pc-windows-gnu",
        "arm64" => "aarch64-pc-windows-gnullvm",
        _ => "x86_64-pc-windows-gnu",
    }
}

static CARGO_RUNS: AtomicUsize = AtomicUsize::new(0);
static TREE_RUNS: AtomicUsize = AtomicUsize::new(0);
static RUST_HITS: AtomicUsize = AtomicUsize::new(0);
static RUST_MISSES: AtomicUsize = AtomicUsize::new(0);

/// Shared-store namespaces; bump the version when what a record means changes.
const NS_RESULT: &str = "struct-vs-clang-rust-v3";
const NS_FEATURES: &str = "cargo-features-v1";

/// How every probe cargo runs, as part of every key: what the command line and
/// `cargo_cmd` decide. A change here must change this text.
const PROBE_CONFIG: &str = "cargo check --frozen --keep-going --lib -p <member>... \
     --message-format=json --target <triple> (dev profile); RUSTFLAGS=--cap-lints=allow \
     CARGO_INCREMENTAL=0; unset CARGO_ENCODED_RUSTFLAGS RUSTC_BOOTSTRAP RUSTUP_TOOLCHAIN \
     CARGO_BUILD_TARGET RUSTC_WORKSPACE_WRAPPER RUSTC_WRAPPER";

/// Variables `cargo_cmd` sets or removes, plus ones that name a place rather than change
/// what cargo computes; every other `CARGO_*`/`RUST*` the lint inherits keys the result.
const ENV_NOT_KEYED: &[&str] = &[
    "CARGO_TARGET_DIR",
    "RUSTFLAGS",
    "CARGO_INCREMENTAL",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTC_BOOTSTRAP",
    "RUSTUP_TOOLCHAIN",
    "CARGO_BUILD_TARGET",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTC_WRAPPER",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "CARGO_MAKEFLAGS",
    "CARGO_BUILD_JOBS",
];

fn cargo_cmd(ws: &Path, base: &Path) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir(ws)
        .env("CARGO_TARGET_DIR", base.join("target"))
        .env("RUSTFLAGS", "--cap-lints=allow")
        // A crate is only re-checked when its inputs changed: incremental state would be
        // ~5 GB per arch of nothing reused.
        .env("CARGO_INCREMENTAL", "0");
    // RUSTC_WRAPPER: a probe always fails on purpose, and sccache caches no failure.
    for v in &ENV_NOT_KEYED[3..9] {
        c.env_remove(v);
    }
    c
}

/// The inherited environment cargo would see, root-normalised.
fn cargo_env(root: &Path) -> String {
    let here = root.display().to_string();
    let mut vars: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| {
            (k.starts_with("CARGO_") || k.starts_with("RUST"))
                && !ENV_NOT_KEYED.contains(&k.as_str())
        })
        .map(|(k, v)| (k, v.replace(&here, "<root>")))
        .collect();
    vars.sort();
    vars.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

/// `rustc -vV` + `cargo -V` as cargo will run them from `base` (rust-toolchain.toml applies).
fn toolchain_id(base: &Path) -> Result<String, String> {
    let mut out = String::new();
    for (prog, arg) in [("rustc", "-vV"), ("cargo", "-V")] {
        let mut c = Command::new(prog);
        c.arg(arg).current_dir(base);
        for v in &ENV_NOT_KEYED[3..9] {
            c.env_remove(v);
        }
        let r = c
            .output()
            .map_err(|e| format!("scan_struct_vs_clang: cannot run {prog}: {e}"))?;
        if !r.status.success() {
            return Err(format!(
                "scan_struct_vs_clang: `{prog} {arg}` failed: {}",
                String::from_utf8_lossy(&r.stderr)
            ));
        }
        out.push_str(&String::from_utf8_lossy(&r.stdout));
    }
    Ok(out)
}

/// Every cargo config file cargo would read for a workspace at `ws`, with its digest.
fn cargo_configs(ws: &Path, root: &Path) -> String {
    use crate::facts_store::{digest, portable};
    let mut dirs: Vec<PathBuf> = ws.ancestors().map(|a| a.join(".cargo")).collect();
    let home = std::env::var_os("CARGO_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cargo"),
        PathBuf::from,
    );
    dirs.push(home);
    let mut out = String::new();
    for d in dirs {
        for f in ["config", "config.toml"] {
            let p = d.join(f);
            if let Some(h) = digest(&p) {
                out.push_str(&format!("{} {h}\n", portable(root, &p)));
            }
        }
    }
    out
}

fn sha_hex(parts: &[&[u8]]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_le_bytes());
        h.update(p);
    }
    crate::facts_store::hex(h.finalize())
}

/// A member's standalone feature resolution, as `cargo tree` prints it (resolver 2
/// resolves features per selection, so `-p` alone is what the crate gets on its own).
pub(crate) fn resolve_features(
    ws: &Path,
    base: &Path,
    root: &Path,
    name: &str,
    triple: &str,
) -> Value {
    TREE_RUNS.fetch_add(1, Ordering::Relaxed);
    let out = cargo_cmd(ws, base)
        .args([
            "tree",
            "--frozen",
            "-p",
            name,
            "-e",
            "normal,build,features",
        ])
        .args(["--target", triple, "--prefix", "none", "-f", "{p} {f}"])
        .output();
    let norm = |s: &str| {
        s.replace(&format!("{}/", ws.display()), "<ws>/")
            .replace(&root.display().to_string(), "<root>")
    };
    match out {
        Ok(o) if o.status.success() => {
            let text = norm(&String::from_utf8_lossy(&o.stdout));
            let lines: BTreeSet<&str> = text.lines().map(str::trim_end).collect();
            serde_json::json!({ "tree": lines.into_iter().collect::<Vec<_>>().join("\n") })
        }
        Ok(o) => serde_json::json!({ "error": norm(&String::from_utf8_lossy(&o.stderr)) }),
        Err(e) => serde_json::json!({ "error": format!("cannot run cargo tree: {e}") }),
    }
}

/// package (`name vX (path)` or `name vX`) -> the feature lists it resolves with (two
/// when it is built for both host and target with different features).
fn feature_sets(tree: &Value) -> Option<BTreeMap<String, BTreeSet<String>>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in tree["tree"].as_str()?.lines() {
        let l = line.trim().trim_end_matches(" (*)").trim_end();
        if l.is_empty() || l.contains(" feature \"") {
            continue;
        }
        let (pkg, feats) = match l.find(')') {
            Some(i) => (&l[..=i], l[i + 1..].trim()),
            None => match l.match_indices(' ').nth(1) {
                Some((i, _)) => (&l[..i], l[i + 1..].trim()),
                None => (l, ""),
            },
        };
        out.entry(pkg.to_owned())
            .or_default()
            .insert(feats.to_owned());
    }
    Some(out)
}

/// Partition `misses` so no two members of a group resolve a shared package with different
/// features: within a group cargo's unification is then a no-op and each member's result
/// is its standalone result, which is what its key describes. A member whose resolution
/// failed runs alone.
pub(crate) fn feature_groups(misses: &[usize], trees: &[Value]) -> Vec<Vec<usize>> {
    let mut groups: Vec<(Vec<usize>, BTreeMap<String, BTreeSet<String>>)> = Vec::new();
    for &j in misses {
        let Some(mine) = feature_sets(&trees[j]) else {
            groups.push((vec![j], BTreeMap::new()));
            continue;
        };
        let fits = |g: &BTreeMap<String, BTreeSet<String>>| {
            mine.iter().all(|(p, f)| g.get(p).is_none_or(|h| h == f))
        };
        match groups
            .iter_mut()
            .find(|(m, g)| !g.is_empty() && !m.is_empty() && fits(g))
        {
            Some((m, g)) => {
                m.push(j);
                g.extend(mine);
            }
            None => groups.push((vec![j], mine)),
        }
    }
    groups.into_iter().map(|(m, _)| m).collect()
}

/// Every package of a resolution, as `cargo tree` names it (`name vX` or `name vX (dir)`).
fn closure(tree: &Value) -> BTreeSet<String> {
    feature_sets(tree).unwrap_or_default().into_keys().collect()
}

/// A cargo package id (`path+file:///d#name@1.0`, `path+file:///d#1.0`,
/// `registry+https://...#name@1.0`) as `cargo tree` names the package, root-normalised.
fn package_key(id: &str, ws: &Path, root: &Path) -> Option<String> {
    let (src, frag) = id.rsplit_once('#')?;
    let dir = src
        .split_once("file://")
        .map(|(_, d)| d.split('?').next().unwrap_or(d));
    let (name, ver) = match frag.split_once('@') {
        Some((n, v)) => (n.to_owned(), v),
        None => (
            Path::new(dir?).file_name()?.to_string_lossy().into_owned(),
            frag,
        ),
    };
    Some(match dir {
        Some(d) => format!(
            "{name} v{ver} ({})",
            d.replace(&format!("{}/", ws.display()), "<ws>/")
                .replace(&root.display().to_string(), "<root>")
        ),
        None => format!("{name} v{ver}"),
    })
}

fn diags_to_json(d: &Diags, root: &Path) -> serde_json::Value {
    let here = root.display().to_string();
    serde_json::json!({
        "errors": d.errors.iter().map(|((f, l), m)| serde_json::json!([f, l, m.replace(&here, "<root>")])).collect::<Vec<_>>(),
        "crate_error": d.crate_error.as_ref().map(|e| e.replace(&here, "<root>")),
    })
}

fn diags_from_json(v: &serde_json::Value, root: &Path) -> Option<Diags> {
    let here = root.display().to_string();
    let mut d = Diags::default();
    for e in v["errors"].as_array()? {
        d.errors.insert(
            (e[0].as_str()?.to_owned(), e[1].as_u64()? as usize),
            e[2].as_str()?.replace("<root>", &here),
        );
    }
    d.crate_error = v["crate_error"]
        .as_str()
        .map(|e| e.replace("<root>", &here));
    Some(d)
}

fn mirror_tree(
    real: &Path,
    mirror: &Path,
    rel: &Path,
    copies: &BTreeMap<PathBuf, String>,
) -> std::io::Result<()> {
    std::fs::create_dir_all(mirror)?;
    for e in std::fs::read_dir(real)?.flatten() {
        let p = e.path();
        let name = e.file_name();
        let r = rel.join(&name);
        let m = mirror.join(&name);
        if p.is_dir() {
            mirror_tree(&p, &m, &r, copies)?;
        } else if let Some(text) = copies.get(&r) {
            std::fs::write(&m, text)?;
        } else {
            std::os::unix::fs::symlink(&p, &m)?;
        }
    }
    Ok(())
}

/// Mirror `jobs` into this arch's scratch workspace and settle its lockfile, so every later
/// cargo run on it can be `--frozen`.
fn build_ws(
    root: &Path,
    base: &Path,
    units: &[CrateUnit],
    jobs: &[&RustJob],
) -> Result<PathBuf, String> {
    let ws = base.join("ws");
    let _ = std::fs::remove_dir_all(&ws);
    std::fs::create_dir_all(&ws).map_err(|e| format!("{}: {e}", ws.display()))?;
    let mut members = Vec::new();
    for j in jobs {
        let u = &units[j.unit];
        let real_rel = u.dir.strip_prefix(root).unwrap().to_path_buf();
        let copies: BTreeMap<PathBuf, String> = j
            .files
            .iter()
            .map(|(f, (t, _))| (f.strip_prefix(&real_rel).unwrap().to_path_buf(), t.clone()))
            .collect();
        let m = ws.join(&u.krate);
        std::fs::create_dir_all(&m).map_err(|e| format!("{}: {e}", m.display()))?;
        for e in std::fs::read_dir(&u.dir)
            .map_err(|e| format!("{e}"))?
            .flatten()
        {
            let name = e.file_name();
            let n = name.to_string_lossy();
            if n == "target" || n == "Cargo.lock" || n.starts_with('.') {
                continue;
            }
            let p = e.path();
            if n == "Cargo.toml" {
                std::fs::write(m.join("Cargo.toml"), &j.manifest).map_err(|e| format!("{e}"))?;
            } else if p.is_dir() {
                mirror_tree(&p, &m.join(&name), Path::new(&name), &copies)
                    .map_err(|e| format!("mirror {}: {e}", p.display()))?;
            } else {
                std::os::unix::fs::symlink(&p, m.join(&name)).map_err(|e| format!("{e}"))?;
            }
        }
        members.push(format!("    \"{}\",", u.krate));
    }
    // The other crates, beside the members as in the real tree: a member that includes a
    // sibling's file (`included_siblings`) otherwise does not compile here. kernel32-rust
    // includes normaliz-rust's nameprep, so its 90 types went unchecked until 2026-12-19.
    for e in std::fs::read_dir(root.join("sdk/lib/rust"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let at = ws.join(e.file_name());
        if e.path().join("Cargo.toml").is_file() && !at.exists() {
            std::os::unix::fs::symlink(e.path(), &at).map_err(|e| format!("{e}"))?;
        }
    }
    std::fs::write(
        ws.join("Cargo.toml"),
        format!(
            // panic = "abort" as in sdk/lib/rust/Cargo.toml: a no_std staticlib that leans on
            // it (wow64-rust on i386) fails to compile without it, which reads as "the probe
            // did not run" and fails every check once that crate's inputs change.
            "# Generated by vibeos-lint scan_struct_vs_clang; rebuilt every run.\n[workspace]\nresolver = \"2\"\nmembers = [\n{}\n]\n\n[profile.dev]\npanic = \"abort\"\n",
            members.join("\n")
        ),
    )
    .map_err(|e| format!("{e}"))?;
    let lockfile = root.join("sdk/lib/rust/Cargo.lock");
    std::fs::copy(&lockfile, ws.join("Cargo.lock"))
        .map_err(|e| format!("{}: {e}", lockfile.display()))?;
    // Adds the vlp- members to the copied lock (offline: path packages only), once.
    let out = cargo_cmd(&ws, base)
        .args(["metadata", "--offline", "--format-version", "1"])
        .output()
        .map_err(|e| format!("scan_struct_vs_clang: cannot run cargo: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "scan_struct_vs_clang: cargo metadata on the probe workspace failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(ws)
}

/// What one build script declared it reads (`rerun-if-changed`, `rerun-if-env-changed`).
struct BuildScript {
    /// the package, as `closure` names it
    pkg: String,
    files: Vec<PathBuf>,
    env: Vec<String>,
}

/// `cargo check` one feature-compatible group of members; each member's diagnostics, plus
/// every build script the run executed.
fn cargo_check(
    root: &Path,
    arch: &str,
    base: &Path,
    ws: &Path,
    units: &[CrateUnit],
    jobs: &[&RustJob],
) -> Result<(Vec<Diags>, Vec<BuildScript>), String> {
    CARGO_RUNS.fetch_add(1, Ordering::Relaxed);
    let mut c = cargo_cmd(ws, base);
    c.args(["check", "--frozen", "--keep-going", "--lib"]);
    for j in jobs {
        c.args(["-p", &j.name]);
    }
    let out = c
        .args(["--message-format=json", "--target", triple(arch)])
        .args(["-j", &cargo_jobs().to_string()])
        .output()
        .map_err(|e| format!("scan_struct_vs_clang: cannot run cargo: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let ws_prefix = format!("{}/", ws.display());
    // A path in the mirror -> the real crate's path.
    let unmirror = |p: &Path| -> PathBuf {
        let Ok(rest) = p.strip_prefix(ws) else {
            return p.to_path_buf();
        };
        let mut it = rest.components();
        let Some(member) = it.next() else {
            return p.to_path_buf();
        };
        match jobs
            .iter()
            .map(|j| &units[j.unit])
            .find(|u| std::ffi::OsStr::new(&u.krate) == member.as_os_str())
        {
            Some(u) => u.dir.join(it.as_path()),
            None => p.to_path_buf(),
        }
    };
    let mut scripts = Vec::new();
    // member dir -> diags (file keys are repo-relative paths of the REAL crate)
    let mut by_member: HashMap<String, Diags> = HashMap::new();
    let mut any = false;
    for line in stdout.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v["reason"] == "build-script-executed" {
            let id = v["package_id"].as_str().unwrap_or("");
            let Some(pkg) = package_key(id, ws, root) else {
                continue;
            };
            // Relative rerun paths are relative to the package dir; a registry package's
            // dir is its manifest's.
            let dir = v["out_dir"]
                .as_str()
                .and(id.split_once("file://"))
                .map(|(_, r)| PathBuf::from(r.split(['#', '?']).next().unwrap_or(r)))
                .or_else(|| registry_dir(&pkg))
                .unwrap_or_default();
            let unit = Path::new(v["out_dir"].as_str().unwrap_or("")).parent();
            // What it printed: cargo 1.92 keeps that beside `out/` in `output`, 1.100 in `run/stdout`.
            // Without it a result would be shared although nothing tells when it is out of date.
            let text = unit
                .and_then(|u| {
                    ["output", "run/stdout"]
                        .iter()
                        .find_map(|o| std::fs::read(u.join(o)).ok())
                })
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .ok_or_else(|| {
                    format!(
                        "scan_struct_vs_clang: no output of {pkg}'s build script beside {}",
                        v["out_dir"]
                    )
                })?;
            let mut s = BuildScript {
                pkg,
                files: Vec::new(),
                env: Vec::new(),
            };
            for l in text.lines() {
                let l = l.trim();
                let body = l
                    .strip_prefix("cargo::")
                    .or_else(|| l.strip_prefix("cargo:"));
                if let Some(p) = body.and_then(|b| b.strip_prefix("rerun-if-changed=")) {
                    s.files
                        .push(unmirror(&crate::modules::normalize(&dir.join(p))));
                } else if let Some(e) = body.and_then(|b| b.strip_prefix("rerun-if-env-changed=")) {
                    s.env.push(e.to_owned());
                }
            }
            scripts.push(s);
            continue;
        }
        if v["reason"] != "compiler-message" || v["message"]["level"] != "error" {
            continue;
        }
        let msg = &v["message"];
        let Some(span) = msg["spans"]
            .as_array()
            .and_then(|s| s.iter().find(|s| s["is_primary"] == true))
        else {
            continue;
        };
        let file = span["file_name"].as_str().unwrap_or("");
        let file = file.strip_prefix(&ws_prefix).unwrap_or(file);
        let Some((member, rest)) = file.split_once('/') else {
            continue;
        };
        let Some(u) = jobs
            .iter()
            .map(|j| &units[j.unit])
            .find(|u| u.krate == member)
        else {
            continue;
        };
        any = true;
        let real = u.dir.strip_prefix(root).unwrap().join(rest);
        let line_no = span["line_start"].as_u64().unwrap_or(0) as usize;
        let text = span["label"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from)
            .unwrap_or_else(|| msg["message"].as_str().unwrap_or("").to_owned());
        let d = by_member.entry(member.to_owned()).or_default();
        let is_probe = jobs
            .iter()
            .find(|j| units[j.unit].krate == member)
            .is_some_and(|j| {
                j.files
                    .get(&real)
                    .is_some_and(|(_, sentinel)| line_no >= *sentinel)
            });
        if is_probe {
            d.errors
                .entry((real.display().to_string(), line_no))
                .or_insert(text);
        } else if d.crate_error.is_none() {
            d.crate_error = Some(format!(
                "{}:{line_no}: {}",
                real.display(),
                msg["message"].as_str().unwrap_or("")
            ));
        }
    }
    // The sentinels always fail to compile, so a cargo that SUCCEEDED compiled no probe at
    // all: every member's probed modules are cfg'd out on this arch (wow64-rust's whole
    // `wow64` module is `not(target_arch = "x86")`). That is "not compiled for this arch"
    // per site, not a probe that did not run; only a failing cargo with no diagnostic is.
    let compiled_out = out.status.success();
    if !any && !compiled_out {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(15).collect();
        return Err(format!(
            "scan_struct_vs_clang: cargo check on {arch} produced no diagnostics for any probe (the sentinels always fail, so the probe did not run):\n{}",
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        ));
    }
    let diags = jobs
        .iter()
        .map(|j| {
            by_member
                .get(&units[j.unit].krate)
                .cloned()
                .unwrap_or_else(|| Diags {
                    errors: BTreeMap::new(),
                    crate_error: (!compiled_out).then(|| {
                        "the crate or a dependency did not compile (no diagnostics from it)".into()
                    }),
                })
        })
        .collect();
    Ok((diags, scripts))
}

/// rustc processes a probe `cargo check` may run at once: half the width
/// this lint runs at now (`crate::width`), since a rustc over one of the
/// big translated crates holds 1-2 GiB where a clang probe holds a few hundred MiB.
pub fn cargo_jobs() -> usize {
    (crate::width::now() / 2).max(1)
}

/// A registry package's unpacked source dir (`name vX` -> `$CARGO_HOME/registry/src/*/name-X`).
fn registry_dir(pkg: &str) -> Option<PathBuf> {
    let (name, ver) = pkg.split_once(" v")?;
    let home = std::env::var_os("CARGO_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cargo"),
        PathBuf::from,
    );
    std::fs::read_dir(home.join("registry/src"))
        .ok()?
        .flatten()
        .map(|e| e.path().join(format!("{name}-{ver}")))
        .find(|d| d.is_dir())
}

/// Whether a package of a resolution has a build script. Unknown counts as yes: a result
/// is only shared when every build script in its closure is accounted for.
fn has_build_script(root: &Path, units: &[CrateUnit], pkg: &str) -> bool {
    let local = match pkg.find('(').map(|i| &pkg[i + 1..pkg.len() - 1]) {
        Some(dir) => match dir.strip_prefix("<ws>/") {
            Some(m) => match units.iter().find(|u| u.krate == m) {
                Some(u) => u.dir.clone(),
                None => return true,
            },
            None => PathBuf::from(dir.replacen("<root>", &root.display().to_string(), 1)),
        },
        None => match registry_dir(pkg) {
            Some(d) => d,
            None => return true,
        },
    };
    let manifest = std::fs::read_to_string(local.join("Cargo.toml")).unwrap_or_default();
    manifest_build_script(&manifest).unwrap_or_else(|| local.join("build.rs").is_file())
}

/// Cargo's rule from the `[package]` `build` key: `false` none, a path one; absent (`None`)
/// means `build.rs` decides. Published crates spell `build = false` out.
fn manifest_build_script(manifest: &str) -> Option<bool> {
    let mut section = "";
    for l in manifest.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            section = t;
            continue;
        }
        if section != "[package]" {
            continue;
        }
        let Some(v) = t
            .strip_prefix("build")
            .map(str::trim_start)
            .and_then(|r| r.strip_prefix('='))
        else {
            continue;
        };
        return Some(v.trim() != "false");
    }
    None
}

/// What of a C record the Rust type is held to, for the probe and for the report alike.
fn held_to(c: &CLayout) -> Vec<(What, i128)> {
    let offsets = c.offsets.iter().enumerate();
    std::iter::once((What::Size, c.size))
        .chain(c.align.map(|a| (What::Align, a)))
        .chain(offsets.filter_map(|(k, o)| Some((What::Field(k), *o.as_ref().ok()?))))
        .collect()
}

/// Every crate's Rust-side diagnostics on `arch`, keyed by content and shared fleet-wide
/// (`facts_store`): a crate checked anywhere with the same inputs is not checked again.
///
/// The key is what cargo itself would hash: the bytes of the crate and of every path
/// dependency, Cargo.lock, the cargo configs, the toolchain (`rustc -vV`, `cargo -V`), the
/// target, the probe's own command line and env, the inherited `CARGO_*`/`RUST*` env, and
/// the crate's resolved features. Build scripts' declared inputs are discovered while the
/// probe runs and re-verified on every hit. Misses are checked in feature-compatible groups
/// (`feature_groups`), so a member's result never depends on which others missed with it.
fn rust_side(
    root: &Path,
    arch: &'static str,
    units: &[CrateUnit],
    cs: &[CSide],
    deps_memo: &Mutex<HashMap<PathBuf, Vec<PathBuf>>>,
    store: Option<&Path>,
) -> Result<HashMap<usize, (RustJob, Diags)>, String> {
    use crate::facts_store as fs_;
    use sha2::{Digest, Sha256};
    let mut jobs: Vec<RustJob> = units
        .par_iter()
        .enumerate()
        .filter_map(|(ui, u)| {
            let mut per_file: BTreeMap<PathBuf, Vec<(usize, Line)>> = BTreeMap::new();
            for (si, site) in u.sites.iter().enumerate() {
                let s = &site.s;
                if s.skip.is_some()
                    || s.cfg_unknown
                    || s.arches.as_ref().is_some_and(|a| !a.contains(arch))
                {
                    continue;
                }
                let Some((c, _)) = cs[ui].got.get(&si).and_then(|m| m.get(arch)) else {
                    continue;
                };
                per_file.entry(site.file.clone()).or_default().extend(
                    held_to(c)
                        .into_iter()
                        .map(|(what, expect)| (si, Line { site: si, what, expect })),
                );
            }
            if per_file.is_empty() {
                return None;
            }
            let mut files = BTreeMap::new();
            let mut at = BTreeMap::new();
            let mut h = Sha256::new();
            for (f, lines) in per_file {
                let text = std::fs::read_to_string(root.join(&f)).ok()?;
                let rendered: Vec<String> = lines
                    .iter()
                    .map(|(si, l)| probe_line(&u.sites[*si].s.name, &u.sites[*si].s.fields, l))
                    .collect();
                let (copy, sentinel) = with_probe(&text, &rendered);
                for (i, (si, l)) in lines.iter().enumerate() {
                    at.insert((*si, l.what), (f.clone(), sentinel + 1 + i));
                }
                h.update(f.display().to_string().as_bytes());
                h.update([0]);
                h.update(copy.as_bytes());
                h.update([0]);
                files.insert(f, (copy, sentinel));
            }
            let text = std::fs::read_to_string(u.dir.join("Cargo.toml")).ok()?;
            let manifest = mirror_manifest(&text, &u.dir);
            let name = manifest
                .lines()
                .find_map(|l| l.strip_prefix("name = \"vlp-"))
                .map(|n| format!("vlp-{}", n.trim_end_matches('"')))?;
            Some(RustJob {
                unit: ui,
                files,
                at,
                probe: fs_::hex(h.finalize()),
                manifest,
                name,
                key: String::new(),
            })
        })
        .collect();
    if jobs.is_empty() {
        return Ok(HashMap::new());
    }
    let base = root.join(".cache/vibeos-lint/struct-vs-clang").join(arch);
    std::fs::create_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
    let lock = std::fs::File::create(base.join("lock")).map_err(|e| format!("{e}"))?;
    lock.lock()
        .map_err(|e| format!("lock {}: {e}", base.display()))?;
    let share = store.is_some();
    let store = store.unwrap_or(Path::new(""));
    let lockfile = root.join("sdk/lib/rust/Cargo.lock");
    let lock_bytes =
        std::fs::read(&lockfile).map_err(|e| format!("{}: {e}", lockfile.display()))?;
    let common = sha_hex(&[
        toolchain_id(&base)?.as_bytes(),
        triple(arch).as_bytes(),
        PROBE_CONFIG.as_bytes(),
        cargo_env(root).as_bytes(),
        cargo_configs(&base.join("ws"), root).as_bytes(),
    ]);
    let here = root.display().to_string();
    let deps: Vec<Vec<PathBuf>> = jobs
        .iter()
        .map(|j| dep_dirs(&units[j.unit].dir, deps_memo))
        .collect();
    let all_dirs: BTreeSet<&PathBuf> = deps.iter().flatten().collect();
    let digests: HashMap<&PathBuf, String> = all_dirs
        .into_par_iter()
        .map(|d| (d, fs_::digest(d).unwrap_or_default()))
        .collect();
    // Resolution depends on manifests only (plus lock, configs, toolchain, target, env).
    let tree_keys: Vec<String> = jobs
        .iter()
        .zip(&deps)
        .map(|(j, ds)| {
            let mut parts = vec![
                NS_FEATURES.as_bytes().to_vec(),
                common.as_bytes().to_vec(),
                // The whole lock keys the RESOLUTION (cheap to redo). The result is keyed
                // by the resolution instead, which names the exact version of every
                // package in this crate's closure: an unrelated lock entry changing (a
                // crate added anywhere) must not invalidate every crate in the fleet.
                lock_bytes.clone(),
                j.manifest.replace(&here, "<root>").into_bytes(),
            ];
            for d in ds {
                parts.push(fs_::portable(root, d).into_bytes());
                parts.push(std::fs::read(d.join("Cargo.toml")).unwrap_or_default());
            }
            sha_hex(&parts.iter().map(Vec::as_slice).collect::<Vec<_>>())
        })
        .collect();
    let key_of = |j: &RustJob, ds: &[PathBuf], tree: &Value| -> String {
        let mut parts: Vec<Vec<u8>> = vec![
            NS_RESULT.as_bytes().to_vec(),
            common.as_bytes().to_vec(),
            tree.to_string().into_bytes(),
            j.probe.as_bytes().to_vec(),
        ];
        for d in ds {
            parts.push(fs_::portable(root, d).into_bytes());
            parts.push(digests[d].clone().into_bytes());
        }
        sha_hex(&parts.iter().map(Vec::as_slice).collect::<Vec<_>>())
    };
    let mut trees: Vec<Value> = tree_keys
        .par_iter()
        .map(|k| {
            share
                .then(|| fs_::get(store, NS_FEATURES, k, root))
                .flatten()
                .unwrap_or(Value::Null)
        })
        .collect();
    let mut done: HashMap<usize, (RustJob, Diags)> = HashMap::new();
    let mut hits: Vec<Option<Diags>> = vec![None; jobs.len()];
    let lookup = |j: &RustJob| -> Option<Diags> {
        share
            .then(|| fs_::get(store, NS_RESULT, &j.key, root))
            .flatten()
            .and_then(|v| diags_from_json(&v, root))
    };
    for i in 0..jobs.len() {
        if !trees[i].is_null() {
            jobs[i].key = key_of(&jobs[i], &deps[i], &trees[i]);
            hits[i] = lookup(&jobs[i]);
        }
    }
    let need: Vec<usize> = (0..jobs.len()).filter(|&i| hits[i].is_none()).collect();
    if need.is_empty() {
        RUST_HITS.fetch_add(jobs.len(), Ordering::Relaxed);
    } else {
        let refs: Vec<&RustJob> = need.iter().map(|&i| &jobs[i]).collect();
        let ws = build_ws(root, &base, units, &refs)?;
        let resolved: Vec<(usize, Value)> = need
            .par_iter()
            .filter(|&&i| trees[i].is_null())
            .map(|&i| {
                (
                    i,
                    resolve_features(&ws, &base, root, &jobs[i].name, triple(arch)),
                )
            })
            .collect();
        for (i, t) in resolved {
            if share {
                let _ = fs_::put(
                    store,
                    NS_FEATURES,
                    &tree_keys[i],
                    &Default::default(),
                    t.clone(),
                );
            }
            jobs[i].key = key_of(&jobs[i], &deps[i], &t);
            trees[i] = t;
            hits[i] = lookup(&jobs[i]);
        }
        let misses: Vec<usize> = need.into_iter().filter(|&i| hits[i].is_none()).collect();
        RUST_MISSES.fetch_add(misses.len(), Ordering::Relaxed);
        if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
            let names: Vec<&str> = misses
                .iter()
                .map(|&i| units[jobs[i].unit].krate.as_str())
                .collect();
            eprintln!(
                "TIMING\tscan_struct_vs_clang:{arch}:misses={}\t0",
                names.join(",")
            );
        }
        RUST_HITS.fetch_add(jobs.len() - misses.len(), Ordering::Relaxed);
        let mut results: Vec<(usize, Diags)> = Vec::new();
        for group in feature_groups(&misses, &trees) {
            let refs: Vec<&RustJob> = group.iter().map(|&i| &jobs[i]).collect();
            let (diags, scripts) = cargo_check(root, arch, &base, &ws, units, &refs)?;
            for (&i, d) in group.iter().zip(diags) {
                if share {
                    let closure = closure(&trees[i]);
                    let mut found = fs_::Discovered::default();
                    let mut ran: BTreeSet<&str> = BTreeSet::new();
                    for s in scripts.iter().filter(|s| closure.contains(&s.pkg)) {
                        ran.insert(&s.pkg);
                        for f in &s.files {
                            found.add_file(root, f);
                        }
                        for e in &s.env {
                            found.add_env(e);
                        }
                    }
                    // A build script that did not run (its package failed first) declared
                    // nothing we could record: keep that result local to this run.
                    let complete = closure
                        .iter()
                        .all(|p| ran.contains(p.as_str()) || !has_build_script(root, units, p));
                    if complete && trees[i].get("tree").is_some() {
                        let _ = fs_::put(
                            store,
                            NS_RESULT,
                            &jobs[i].key,
                            &found,
                            diags_to_json(&d, root),
                        );
                    }
                }
                results.push((i, d));
            }
        }
        for (i, d) in results {
            hits[i] = Some(d);
        }
    }
    drop(lock);
    for (j, d) in jobs.into_iter().zip(hits) {
        let d = d.expect("every job is a hit or was checked");
        done.insert(j.unit, (j, d));
    }
    Ok(done)
}

// ─────────────────────────────────────── Comparison ───────────────────────────────────────

#[derive(Default)]
struct Counts {
    unjudged: usize,
    waiting: usize,
    structs: usize,
    in_twin_crates: usize,
    matched: usize,
    mismatched: usize,
    unevaluable: usize,
    no_c: usize,
}

/// A type this rule should compare and could not. A finding, because a listed line is never
/// read: its baseline row vanished with it and read as fixed. The reason is a fixed phrase, so
/// the row is stable; the compiler's own words are in the `unevaluable:` line. A type with
/// nothing to compare (an opaque stand-in, a C++ class with a vtable) stays listed only.
fn unchecked(u: &CrateUnit, site: &Site, why: &str) -> String {
    format!(
        "{}:{}: struct-vs-clang {} {}: not checked: {why}",
        site.file.display(),
        site.s.line,
        u.krate,
        site.s.name
    )
}

fn run(root: &Path, metas: &[(PathBuf, &str)]) -> Result<Vec<String>, String> {
    let t0 = std::time::Instant::now();
    let units = crate_units(root, metas)?;
    timing("units", t0);
    let t1 = std::time::Instant::now();
    let dbs = CompileDbs::load(root)?;
    timing("compile_dbs", t1);
    let t2 = std::time::Instant::now();
    let cs: Vec<CSide> = units
        .par_iter()
        .map(|u| {
            if u.tus.is_empty() {
                CSide::default()
            } else {
                c_side(u, &dbs)
            }
        })
        .collect();
    timing("c_side", t2);
    let t3 = std::time::Instant::now();
    let memo_deps = Mutex::new(HashMap::new());
    // VIBEOS_BINARY_CACHE=0 was this rule's switch before the store was shared; both work.
    let store = (crate::facts_store::enabled()
        && std::env::var("VIBEOS_BINARY_CACHE").map_or(true, |v| v != "0"))
    .then(|| crate::facts_store::dir(root));
    // One arch at a time: three concurrent `cargo check`s at the default `-j` (every core)
    // held ~30 GiB of rustc at once and wedged the host-jobs broker, which reserves a lint
    // by its learned peak. `cargo_jobs` keeps each run inside the lint's own grant.
    let rust: Vec<(&'static str, HashMap<usize, (RustJob, Diags)>)> = dbs
        .arches
        .iter()
        .map(|&arch| {
            rust_side(root, arch, &units, &cs, &memo_deps, store.as_deref()).map(|r| (arch, r))
        })
        .collect::<Result<Vec<_>, String>>()?;
    timing("rust_side", t3);
    if std::env::var_os("VIBEOS_LINT_TIMINGS").is_some() {
        eprintln!(
            "TIMING\tscan_struct_vs_clang:clang_runs={} clang_cache_hits={} cargo_runs={} rust_cache_hits={} rust_misses={}\t0",
            cvc::CLANG_RUNS.load(Ordering::Relaxed),
            cvc::CACHE_HITS.load(Ordering::Relaxed),
            CARGO_RUNS.load(Ordering::Relaxed),
            RUST_HITS.load(Ordering::Relaxed),
            RUST_MISSES.load(Ordering::Relaxed),
        );
    }

    let mut findings = Vec::new();
    let mut listed = Vec::new();
    let mut counts = Counts::default();
    let (mut twins, mut probed, mut unclean_tus) = (0usize, 0usize, 0usize);
    for (ui, u) in units.iter().enumerate() {
        counts.structs += u.sites.len();
        if u.tus.is_empty() {
            continue;
        }
        twins += 1;
        counts.in_twin_crates += u.sites.len();
        let c = &cs[ui];
        if let Some(gap) = &c.unjudged {
            counts.unjudged += 1;
            listed.push(format!(
                "struct-vs-clang cannot judge: {}: {gap} (the gate judges it after its builds)",
                u.krate
            ));
            continue;
        }
        if let Some(gap) = &c.partly_unjudged {
            counts.unjudged += 1;
            // Types translated from one of those TUs wait for it, not for a sibling's answer.
            let mut waiting: BTreeMap<&Path, usize> = BTreeMap::new();
            for tu in c.own_gap.values() {
                *waiting.entry(tu.as_path()).or_default() += 1;
            }
            let waiting = if waiting.is_empty() {
                String::new()
            } else {
                format!(
                    "; not compared until then, translated from them: {}",
                    waiting
                        .iter()
                        .map(|(tu, n)| format!("{} ({n} types)", tu.display()))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            listed.push(format!(
                "struct-vs-clang cannot judge: {} (in part: types only those TUs define count as having no C record): {gap}{waiting} (the gate judges it after its builds)",
                u.krate
            ));
        }
        if let Some(why) = &c.error {
            counts.unevaluable += u.sites.len();
            findings.push(format!(
                "{}: struct-vs-clang {}: cannot probe its C twin ({}): {why}",
                u.dir.strip_prefix(root).unwrap().join("src").display(),
                u.krate,
                u.tus
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            continue;
        }
        probed += 1;
        // Its types are not compared, or are compared with another TU's: say so as a finding.
        for (tu, arches) in &c.failed {
            findings.push(unprobed(
                &u.dir.strip_prefix(root).unwrap().join("src"),
                &u.krate,
                tu,
            ));
            for (arch, why) in arches {
                listed.push(format!(
                    "struct-vs-clang unevaluable: {}: C twin {} on {arch}: {}",
                    u.krate,
                    tu.display(),
                    why.lines().next().unwrap_or_default()
                ));
            }
        }
        if !c.unclean.is_empty() {
            unclean_tus += c.unclean.len();
            listed.push(format!(
                "struct-vs-clang unevaluable: {}: C twin TUs with errors of their own under their command (a layout from one that disagrees is listed, not failed): {}",
                u.krate,
                c.unclean.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
            ));
        }
        let mut no_c: Vec<&str> = Vec::new();
        let mut bad: Vec<(usize, BTreeMap<&'static str, Vec<String>>, PathBuf)> = Vec::new();
        for (si, site) in u.sites.iter().enumerate() {
            let s = &site.s;
            if c.own_gap.contains_key(&si) {
                counts.waiting += 1;
                continue;
            }
            let Some(per) = c.got.get(&si) else {
                counts.no_c += 1;
                no_c.push(&s.name);
                continue;
            };
            if let Some(why) = s
                .skip
                .or(s.cfg_unknown.then_some("a #[cfg] this rule cannot decide"))
            {
                counts.unevaluable += 1;
                listed.push(format!(
                    "struct-vs-clang unevaluable: {} {} ({}:{}): {why}",
                    u.krate,
                    s.name,
                    site.file.display(),
                    s.line
                ));
                continue;
            }
            let mut diffs: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
            let mut compared = false;
            let mut rust_note: Option<String> = None;
            let mut field_notes: BTreeSet<String> = BTreeSet::new();
            let mut tu_used = PathBuf::new();
            let mut cxx_abi = false;
            let mut rust_zst = false;
            for (arch, map) in &rust {
                let Some((cl, tu)) = per.get(arch) else {
                    continue;
                };
                if s.arches.as_ref().is_some_and(|a| !a.contains(arch)) {
                    continue;
                }
                let Some((job, d)) = map.get(&ui) else {
                    continue;
                };
                cxx_abi |= cl.cxx_abi;
                for (k, o) in cl.offsets.iter().enumerate() {
                    if let Err(why) = o {
                        field_notes.insert(format!("{} ({why})", s.fields[k]));
                    }
                }
                for (what, cv) in held_to(cl) {
                    let Some((file, line)) = job.at.get(&(si, what)) else {
                        continue;
                    };
                    let sentinel = job.files[file].1;
                    let label = match what {
                        What::Size => "size_of".to_owned(),
                        What::Align => "align_of".to_owned(),
                        What::Field(k) => format!("offset_of({})", s.fields[k]),
                    };
                    match read_line(d, &file.display().to_string(), *line, sentinel) {
                        RustSays::Equal => {
                            compared = true;
                            tu_used = tu.clone();
                        }
                        RustSays::Differs(rv) => {
                            compared = true;
                            rust_zst |= what == What::Size && rv == 0;
                            tu_used = tu.clone();
                            diffs
                                .entry(arch)
                                .or_default()
                                .push(format!("{label} {rv} (rust) vs {cv} (C)"));
                        }
                        RustSays::Error(e) => {
                            rust_note
                                .get_or_insert_with(|| format!("rustc on {arch}: {label}: {e}"));
                        }
                        RustSays::NotCompiled(e) => {
                            rust_note.get_or_insert_with(|| format!("not compiled on {arch}: {e}"));
                        }
                    }
                }
            }
            if !field_notes.is_empty() {
                listed.push(format!(
                    "struct-vs-clang unevaluable: {} {}: fields not compared: {}",
                    u.krate,
                    s.name,
                    field_notes.into_iter().collect::<Vec<_>>().join(", ")
                ));
            }
            // An opaque stand-in (`struct FILE { _private: [u8; 0] }`, `{ _unused: u8 }`) is
            // only ever used behind a pointer; a C++ class with a vtable or bases has the C++
            // ABI's layout, which the Rust object implementing it never claimed. Listed.
            let opaque = rust_zst
                || (!s.fields.is_empty()
                    && s.fields.iter().all(|f| f.starts_with('_'))
                    && per
                        .values()
                        .all(|(cl, _)| cl.offsets.iter().all(|o| o.is_err())));
            let unclean = per.values().any(|(_, tu)| c.unclean.contains(tu));
            if !diffs.is_empty() && (opaque || cxx_abi || unclean) {
                counts.unevaluable += 1;
                if !opaque && !cxx_abi {
                    findings.push(unchecked(u, site, "its C TU has errors of its own"));
                }
                let why = if opaque {
                    "an opaque stand-in in Rust"
                } else if cxx_abi {
                    "a C++ class with a vtable or bases (not standard-layout)"
                } else {
                    "its C TU has errors of its own under the command, so clang's layout may be a recovery value"
                };
                let d = diffs
                    .iter()
                    .map(|(a, d)| format!("{a}: {}", d.join(", ")))
                    .collect::<Vec<_>>()
                    .join("; ");
                listed.push(format!(
                    "struct-vs-clang unevaluable: {} {} ({}:{}): {why}; layouts differ ({d})",
                    u.krate,
                    s.name,
                    site.file.display(),
                    s.line
                ));
            } else if let Some(gap) = waits(&c.gap_arches, &c.second_hand, si, &diffs) {
                // Judged on some arches only: deferred like every other generated-header gap,
                // rather than failing with an arch list the baseline was never written for.
                counts.waiting += 1;
                let d = diffs
                    .iter()
                    .map(|(a, d)| format!("{a}: {}", d.join(", ")))
                    .collect::<Vec<_>>()
                    .join("; ");
                listed.push(format!(
                    "struct-vs-clang cannot judge: {} {} ({}:{}) on {}: its C needs a header that build has not generated; layouts differ on the arches judged ({d}) (the gate judges it after its builds)",
                    u.krate,
                    s.name,
                    site.file.display(),
                    s.line,
                    gap.iter().copied().collect::<Vec<_>>().join(",")
                ));
            } else if verdict(s.waived, !diffs.is_empty(), compared) == Verdict::WaivedDiffers {
                let d = diffs
                    .iter()
                    .map(|(a, d)| format!("{a}: {}", d.join(", ")))
                    .collect::<Vec<_>>()
                    .join("; ");
                listed.push(format!(
                    "struct-vs-clang waived: {} {} ({}:{}): layouts differ ({d})",
                    u.krate,
                    s.name,
                    site.file.display(),
                    s.line
                ));
            } else if !diffs.is_empty() {
                counts.mismatched += 1;
                bad.push((si, diffs, tu_used));
            } else if verdict(s.waived, false, compared) == Verdict::StaleWaiver {
                counts.matched += 1;
                findings.push(format!(
                    "{}:{}: struct-vs-clang {} {}: stale waiver: the layouts match on every arch judged; remove its `nolint: struct-vs-clang`",
                    site.file.display(),
                    s.line,
                    u.krate,
                    s.name
                ));
            } else if compared {
                counts.matched += 1;
            } else {
                counts.unevaluable += 1;
                // Waiting on a generated header is a property of the build, not the tree.
                if !c.gap_arches.contains_key(&si) {
                    let why = match &rust_note {
                        Some(_) => "its Rust did not compile in the probe",
                        None => "no arch both sides could evaluate",
                    };
                    findings.push(unchecked(u, site, why));
                }
                listed.push(format!(
                    "struct-vs-clang unevaluable: {} {} ({}:{}): {}",
                    u.krate,
                    s.name,
                    site.file.display(),
                    s.line,
                    rust_note.unwrap_or_else(|| "no arch both sides could evaluate".into())
                ));
            }
        }
        if !no_c.is_empty() {
            listed.push(format!(
                "struct-vs-clang no-c-match: {}: {}",
                u.krate,
                no_c.join(", ")
            ));
        }
        if bad.is_empty() {
            continue;
        }
        let mut by_tu: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
        for (si, _, tu) in &bad {
            let form = &c.got[si].values().next().unwrap().0.form;
            let name = form.rsplit(' ').next().unwrap_or(form).to_owned();
            by_tu.entry(tu.clone()).or_default().insert(name);
        }
        let mut sites: HashMap<String, String> = HashMap::new();
        for (tu, names) in &by_tu {
            if let Some((arch, argv)) = dbs
                .arches
                .iter()
                .find_map(|&a| c.argv_of.get(&(a, tu.clone())).map(|v| (a, v)))
            {
                sites.extend(struct_sites(root, arch, argv, tu, names));
            }
        }
        for (si, diffs, tu) in bad {
            let site = &u.sites[si];
            let form = &c.got[&si].values().next().unwrap().0.form;
            let cname = form.rsplit(' ').next().unwrap_or(form);
            let probed_arches: BTreeSet<&str> = c.got[&si].keys().copied().collect();
            let mut groups: BTreeMap<String, Vec<&str>> = BTreeMap::new();
            for (arch, d) in &diffs {
                groups.entry(d.join(", ")).or_default().push(arch);
            }
            let body = if groups.len() == 1 && diffs.len() == probed_arches.len() {
                groups.keys().next().unwrap().clone()
            } else {
                groups
                    .iter()
                    .map(|(d, a)| format!("{d} on {}", a.join(",")))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            let def = sites
                .get(cname)
                .map(|s| format!(", defined in {s}"))
                .unwrap_or_default();
            let derived = if c.derived_tus.contains(&tu) {
                "; flags derived from its CMakeLists"
            } else {
                ""
            };
            findings.push(format!(
                "{}:{}: struct-vs-clang {} {}: {body} (C `{form}` in {}{def}{derived})",
                site.file.display(),
                site.s.line,
                u.krate,
                site.s.name,
                tu.display(),
            ));
        }
    }
    findings.sort();
    listed.sort();
    let mut out = findings;
    out.extend(listed);
    out.push(format!(
        "struct-vs-clang summary: {} hand-written repr(C) types in {} crates; {} in {} crates with a C twin ({} probed); {} matched, {} mismatched, {} unevaluable, {} with no C record of that name; {} C TUs with errors of their own; {} crates cannot be judged until their generated headers are built ({} types translated from such a TU wait for it); arches {}",
        counts.structs,
        units.len(),
        counts.in_twin_crates,
        twins,
        probed,
        counts.matched,
        counts.mismatched,
        counts.unevaluable,
        counts.no_c,
        unclean_tus,
        counts.unjudged,
        counts.waiting,
        dbs.arches.join(",")
    ));
    Ok(out)
}

/// The finding for a C twin no probe could compile. It names no arch: which arches were tried
/// is a property of the tree's builds, so a lane with one arch built printed "on arm64", failed
/// to match the baseline's "on amd64,arm64,i386" and went red on rows it had not touched
/// (2026-12-20). The listed lines beside it give each arch's reason.
fn unprobed(src: &Path, krate: &str, tu: &Path) -> String {
    format!(
        "{}: struct-vs-clang {krate}: not checked: C twin {} cannot be probed",
        src.display(),
        tu.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_missing_or_stale_inputs_before_layout_probes() {
        let root = std::env::temp_dir().join(format!("struct-ready-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let build = root.join("build-amd64");
        assert!(prerequisites(&root)[0].contains("compile_commands.json"));
        std::fs::create_dir_all(build.join("sdk/include/psdk")).unwrap();
        std::fs::write(build.join("compile_commands.json"), "[]").unwrap();
        let graph = build.join("build.ninja");
        std::fs::write(&graph, "build build.ninja: RERUN_CMAKE | missing.cmake\n").unwrap();
        assert!(prerequisites(&root)[0].contains("winnt.h"));
        std::fs::write(build.join("sdk/include/psdk/winnt.h"), "").unwrap();
        assert!(prerequisites(&root)[0].contains("missing.cmake"));
        std::fs::write(graph, "build build.ninja: RERUN_CMAKE\n").unwrap();
        assert!(prerequisites(&root).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_sibling_whose_file_is_included_is_part_of_the_key() {
        let t = std::env::temp_dir().join(format!("included-sibling-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let put = |p: &str, text: &str| {
            let p = t.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        for c in ["a-rust", "b-rust", "c-rust", "d-rust"] {
            put(&format!("{c}/Cargo.toml"), "[package]\n");
        }
        put(
            "a-rust/src/x/y.rs",
            "#[path = \"../../../b-rust/src/m.rs\"]\nmod m;\n#[path = \"../own.rs\"]\nmod own;\n",
        );
        put("b-rust/src/m.rs", "include!(\"../../c-rust/src/t.rs\");\n");
        let got = dep_dirs(&t.join("a-rust"), &Default::default());
        let names: Vec<_> = got
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect();
        assert_eq!(names, ["a-rust", "b-rust", "c-rust"]);
        std::fs::remove_dir_all(&t).unwrap();
    }

    #[test]
    fn finds_hand_written_repr_c_and_skips_generated_blocks() {
        let text = r#"use crate::types::*;
// ==== port resolve: island (generated
#[repr(C)]
pub struct GEN { pub a: u32 }
// ==== end
/// doc
#[repr(C)]
#[derive(
    Clone, Copy)]
pub struct HAND {
    /// a comment, with: colons
    pub cbSize: DWORD,
    pub r#type: u16,
    pub ref_: *mut c_void,
    pub(crate) cb: Option<unsafe extern "system" fn(a: u32, b: u32) -> u32>,
    arr: [u8; 4],
}
pub struct NOT_C { a: u32 }
#[repr(C, packed(2))]
union U { a: u8, b: u64 }
#[cfg(target_arch = "x86")]
#[repr(C)]
pub struct ONLY32(u32);
#[repr(C)]
pub struct G<T> { t: T }
mod inner {
    #[repr(C)]
    pub struct NESTED { pub a: u8 }
}
#[repr(C)]
pub struct CF { #[cfg(target_arch = "x86")] pub a: u8 }
"#;
        let got = structs(text);
        let names: Vec<&str> = got.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["HAND", "U", "ONLY32", "G", "NESTED", "CF"]);
        let hand = &got[0];
        assert_eq!(hand.line, 10);
        assert_eq!(hand.fields, ["cbSize", "r#type", "ref_", "cb", "arr"]);
        assert_eq!(hand.skip, None);
        assert!(got[1].union);
        assert_eq!(got[2].arches, Some(["i386"].into_iter().collect()));
        assert!(got[2].fields.is_empty());
        assert_eq!(got[3].skip, Some("generic"));
        assert_eq!(got[4].skip, Some("defined inside a block"));
        assert_eq!(got[5].skip, Some("a field under #[cfg]"));
    }

    /// shell32 in a tree without a build: its C++ TUs lack a generated header on every arch,
    /// and appbar.c answers with the layout of a pack(1) region.
    #[test]
    fn a_disagreement_of_a_stand_in_tu_waits_for_the_build() {
        let on = |a: &[&'static str]| BTreeMap::from([(7usize, a.iter().copied().collect::<BTreeSet<_>>())]);
        let differ = |a: &[&'static str]| a.iter().map(|x| (*x, ())).collect::<BTreeMap<_, _>>();
        let none = BTreeMap::new();
        let all = ["amd64", "arm64", "i386"];
        assert_eq!(waits(&none, &on(&all), 7, &differ(&all)), Some(all.into()));
        assert_eq!(waits(&none, &on(&["amd64"]), 7, &differ(&["i386"])), None);
        assert_eq!(waits(&on(&["arm64"]), &none, 7, &differ(&["i386"])), Some(["arm64"].into()));
        // An agreement counts, whoever gave it; another type's gap is not this one's.
        assert_eq!(waits(&on(&["arm64"]), &on(&all), 7, &differ(&[])), None);
        assert_eq!(waits(&on(&all), &on(&all), 8, &differ(&all)), None);
    }
    #[test]
    fn a_waiver_needs_a_reason_and_keeps_the_type_probed() {
        let text = "#[repr(C)]\npub struct A { pub a: u32 }\n\
                    // nolint: struct-vs-clang (Rust-only; shares the C name)\n\
                    #[repr(C)]\npub struct B { pub a: u32 }\n\
                    // nolint: struct-vs-clang\n\
                    #[repr(C)]\npub struct C { pub a: u32 }\n";
        let got = structs(text);
        assert!(!got[0].waived);
        assert!(got[1].waived);
        assert_eq!(got[1].skip, None, "a waived type is still probed");
        assert!(!got[2].waived, "a waiver without a reason does not count");
    }

    #[test]
    fn a_waived_difference_is_listed_and_a_waived_match_is_a_stale_waiver() {
        assert_eq!(verdict(true, true, true), Verdict::WaivedDiffers);
        assert_eq!(verdict(false, true, true), Verdict::Mismatched);
        assert_eq!(verdict(true, false, true), Verdict::StaleWaiver);
        assert_eq!(verdict(false, false, true), Verdict::Matched);
        // A waiver excuses a known difference, not a missing check.
        assert_eq!(verdict(true, false, false), Verdict::NotCompared);
    }

    #[test]
    fn a_missing_generated_header_cannot_be_judged() {
        let outs = cvc::ninja_outputs(
            "build base/applications/network/arp/arp_msg.h base/applications/network/arp/arp_msg.rc | ${cmake_ninja_workdir}base/x.h: CUSTOM_COMMAND a.mc\n\
             build sdk/include/psdk/d3d$ common.h: CUSTOM_COMMAND d.idl\n\
             build obj/a.c.obj: C_COMPILER a.c\n",
        );
        assert!(outs.contains("base/applications/network/arp/arp_msg.h"));
        assert!(outs.contains("sdk/include/psdk/d3d common.h"));
        assert!(!outs.iter().any(|o| o.contains("a.mc")));
        let is_output = |_arch: &str, h: &str| {
            outs.contains(h) || outs.iter().any(|o| o.ends_with(&format!("/{h}")))
        };
        let gen = vec![
            "base/applications/network/arp/arp.c on amd64: fatal error: 'arp_msg.h' file not found"
                .to_owned(),
            "base/applications/network/arp/arp.c on i386: fatal error: 'arp_msg.h' file not found"
                .to_owned(),
        ];
        let gap = cvc::generated_header_gap(&gen, &is_output).unwrap();
        assert_eq!(
            cvc::render_gap(&gap),
            "generated header arp_msg.h not built in build-amd64, build-i386"
        );
    }

    #[test]
    fn a_header_nothing_generates_stays_a_failure() {
        let is_output = |_arch: &str, h: &str| h == "arp_msg.h";
        // A header that exists nowhere and is no build output: a real cannot-probe.
        let missing = vec![
            "base/applications/fltmc/fltmc.cpp on amd64: fatal error: 'atlstr.h' file not found"
                .to_owned(),
        ];
        assert_eq!(cvc::generated_header_gap(&missing, &is_output), None);
        // One generated, one not: still a failure.
        let mixed = vec![
            "a.c on amd64: fatal error: 'arp_msg.h' file not found".to_owned(),
            "b.c on amd64: fatal error: 'config.h' file not found".to_owned(),
        ];
        assert_eq!(cvc::generated_header_gap(&mixed, &is_output), None);
        // Any other failure, or none recorded at all: not a build-state question.
        let other = vec!["a.c on amd64: fatal error: too many errors emitted".to_owned()];
        assert_eq!(cvc::generated_header_gap(&other, &is_output), None);
        assert_eq!(cvc::generated_header_gap(&[], &is_output), None);
        // A crate whose OTHER TUs probed: only the generated-header failures are a gap.
        let partial = cvc::partial_generated_gap(&mixed, &is_output);
        assert_eq!(
            cvc::render_gap(&partial),
            "generated header arp_msg.h not built in build-amd64"
        );
    }

    #[test]
    fn the_translated_tu_answers_for_its_rust_file() {
        let tus: Vec<PathBuf> = [
            "dll/x/band.c",
            "dll/x/collection.c",
            "dll/x/sub/collection.c",
            "dll/x/cproxy.c",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        assert_eq!(
            own_tu(Path::new("sdk/lib/rust/x-rust/src/x/band.rs"), &tus),
            Some(&tus[0])
        );
        // Two TUs share the stem: no preference rather than a guess.
        assert_eq!(
            own_tu(Path::new("sdk/lib/rust/x-rust/src/collection.rs"), &tus),
            None
        );
        assert_eq!(
            own_tu(Path::new("sdk/lib/rust/x-rust/src/prelude.rs"), &tus),
            None
        );
    }

    #[test]
    fn generated_files_are_skipped() {
        assert!(is_generated_file("types_amd64.rs", ""));
        assert!(is_generated_file("hal_bindgen_i386.rs", ""));
        assert!(is_generated_file(
            "island_amd64.rs",
            "/* automatically generated by rust-bindgen 0.72.1 */\n"
        ));
        assert!(!is_generated_file("prelude.rs", "//! hand\n"));
    }

    #[test]
    fn keyword_escapes_map_to_c_members() {
        assert_eq!(member_names("r#type"), ["type"]);
        assert_eq!(member_names("type_"), ["type_", "type"]);
        assert_eq!(member_names("cb_"), ["cb_"]);
        assert_eq!(member_names("cbSize"), ["cbSize"]);
    }

    #[test]
    fn c_layout_prefers_a_complete_record() {
        let s = HandStruct {
            name: "FOO".into(),
            union: false,
            line: 1,
            fields: vec!["a".into(), "type_".into(), "bits".into()],
            arches: None,
            cfg_unknown: false,
            skip: None,
            waived: false,
        };
        let (exprs, slots) = c_exprs(&[&s], false);
        assert_eq!(exprs[0], "sizeof(FOO)");
        assert_eq!(exprs[1], "__builtin_offsetof(FOO, vibeos_no_such_member)");
        assert!(exprs.contains(&"__builtin_offsetof(struct FOO, type)".to_owned()));
        // typedef FOO is an int; struct FOO is the record.
        let outcomes: Vec<Outcome> = slots
            .iter()
            .map(|(_, f, sl)| match (f, sl) {
                (0, Slot::Size) => Outcome::Value(4),
                (0, _) => Outcome::NotInteger(
                    "offsetof requires struct, union, or class type, 'FOO' (aka 'int') invalid"
                        .into(),
                ),
                (1, Slot::Size) => Outcome::Value(12),
                (1, Slot::Record) => Outcome::NotInteger(
                    "no member named 'vibeos_no_such_member' in 'struct FOO'".into(),
                ),
                (1, Slot::Field(0, 0)) => Outcome::Value(0),
                (1, Slot::Field(1, 0)) => {
                    Outcome::NotInteger("no member named 'type_' in 'struct FOO'".into())
                }
                (1, Slot::Field(1, 1)) => Outcome::Value(4),
                (1, Slot::Field(2, _)) => {
                    Outcome::NotInteger("cannot compute offset of bit-field 'bits'".into())
                }
                _ => Outcome::Undeclared,
            })
            .collect();
        let got: Vec<(Slot, usize, &Outcome)> = slots
            .iter()
            .zip(&outcomes)
            .map(|((_, f, sl), o)| (*sl, *f, o))
            .collect();
        let l = c_layout(&s, false, &got).unwrap();
        assert_eq!(l.form, "struct FOO");
        assert_eq!(l.size, 12);
        assert_eq!(l.offsets[0], Ok(0));
        assert_eq!(l.offsets[1], Ok(4));
        assert_eq!(l.offsets[2], Err("a C bit-field".into()));
        // Neither form a record: no match.
        let none: Vec<Outcome> = slots
            .iter()
            .map(|_| Outcome::NotInteger("unknown type name 'FOO'".into()))
            .collect();
        let got: Vec<(Slot, usize, &Outcome)> = slots
            .iter()
            .zip(&none)
            .map(|((_, f, sl), o)| (*sl, *f, o))
            .collect();
        assert_eq!(c_layout(&s, false, &got), None);
    }

    /// `typedef __ALIGNED(16) struct _WAIT {...} WAIT;`: the tag keeps its fields' alignment.
    #[test]
    fn an_alignment_written_on_the_typedef_counts() {
        let layout = |name: &str, alias: (i128, bool, i128)| {
            let s = HandStruct {
                name: name.into(),
                union: false,
                line: 1,
                fields: vec![],
                arches: None,
                cfg_unknown: false,
                skip: None,
                waived: false,
            };
            let (exprs, slots) = c_exprs(&[&s], false);
            let record = Outcome::NotInteger("no member named 'vibeos_no_such_member'".into());
            let outcomes: Vec<Outcome> = exprs
                .iter()
                .map(|e| match e.as_str() {
                    "sizeof(struct _WAIT)" | "sizeof(WAIT)" if name == "WAIT" || !e.contains("(W") => Outcome::Value(48),
                    "sizeof(WAIT)" => Outcome::Value(alias.0),
                    "_Alignof(struct _WAIT)" => Outcome::Value(8),
                    "_Alignof(WAIT)" => Outcome::Value(alias.2),
                    e if e.starts_with("__builtin_offsetof(WAIT") && !alias.1 => Outcome::Undeclared,
                    e if e.starts_with("__builtin_offsetof(WAIT") || e.contains("(struct _WAIT") => record.clone(),
                    _ => Outcome::Undeclared,
                })
                .collect();
            let got: Vec<_> = slots.iter().zip(&outcomes).map(|((_, f, sl), o)| (*sl, *f, o)).collect();
            c_layout(&s, false, &got).unwrap()
        };
        // The Rust type has the typedef's name, or the tag's.
        assert_eq!(layout("WAIT", (48, true, 16)).align, Some(16));
        let tag = layout("_WAIT", (48, true, 16));
        assert_eq!((tag.form.as_str(), tag.align), ("struct _WAIT", Some(16)));
        assert_eq!(held_to(&tag), [(What::Size, 48), (What::Align, 16)]);
        // A `WAIT` that is something else says nothing about `_WAIT`.
        assert_eq!(layout("_WAIT", (64, true, 16)).align, Some(8));
        assert_eq!(layout("_WAIT", (48, false, 16)).align, Some(8));
        assert_eq!(alias("_WAIT"), Some("WAIT"));
        assert_eq!((alias("WAIT"), alias("__m128"), alias("_heapinfo")), (None, None, None));
    }

    #[test]
    fn probe_lines_and_rustc_readback() {
        let fields = vec!["r#type".to_owned()];
        let size = probe_line(
            "FOO",
            &fields,
            &Line {
                site: 0,
                what: What::Size,
                expect: 24,
            },
        );
        assert_eq!(
            size,
            "const _: [(); 24] = [(); ::core::mem::size_of::<super::FOO>()];"
        );
        assert_eq!(
            probe_line("FOO", &fields, &Line { site: 0, what: What::Align, expect: 16 }),
            "const _: [(); 16] = [(); ::core::mem::align_of::<super::FOO>()];"
        );
        let off = probe_line(
            "FOO",
            &fields,
            &Line {
                site: 0,
                what: What::Field(0),
                expect: 8,
            },
        );
        assert_eq!(
            off,
            "const _: [(); 8] = [(); ::core::mem::offset_of!(super::FOO, r#type)];"
        );
        let (copy, sentinel) = with_probe("struct A;\nstruct B;", &[size, off]);
        let lines: Vec<&str> = copy.lines().collect();
        assert_eq!(lines[sentinel - 1], SENTINEL);
        assert!(lines[sentinel].contains("size_of"));
        assert!(lines[sentinel + 1].contains("offset_of"));
        let mut d = Diags::default();
        d.errors.insert(
            ("f.rs".into(), sentinel),
            "expected an array with a size of 0, found one with a size of 1".into(),
        );
        d.errors.insert(
            ("f.rs".into(), sentinel + 1),
            "expected an array with a size of 24, found one with a size of 32".into(),
        );
        assert_eq!(
            read_line(&d, "f.rs", sentinel + 1, sentinel),
            RustSays::Differs(32)
        );
        assert_eq!(
            read_line(&d, "f.rs", sentinel + 2, sentinel),
            RustSays::Equal
        );
        assert!(matches!(
            read_line(&d, "g.rs", 9, sentinel),
            RustSays::NotCompiled(_)
        ));
        d.errors.insert(
            ("f.rs".into(), sentinel + 2),
            "cannot find type `FOO` in module `super`".into(),
        );
        assert!(matches!(
            read_line(&d, "f.rs", sentinel + 2, sentinel),
            RustSays::Error(_)
        ));
    }

    #[test]
    fn a_one_arch_tree_prints_the_row_the_baseline_holds() {
        let base = include_str!("../../../lint-baseline/scan_struct_vs_clang.txt");
        let rows: Vec<&str> = base.lines().filter(|l| l.contains("cannot be probed")).collect();
        assert!(!rows.is_empty());
        for row in rows {
            let (src, rest) = row.split_once(": struct-vs-clang ").unwrap();
            let (krate, rest) = rest.split_once(": not checked: C twin ").unwrap();
            let tu = rest.split(" cannot be probed").next().unwrap();
            assert_eq!(unprobed(Path::new(src), krate, Path::new(tu)), row);
        }
    }

    #[test]
    fn mirrored_manifest_renames_and_absolutises() {
        let m = r#"[package]
name = "foo-rust"
edition = "2021"
links = "foo"

[dependencies]
ntdll-sys = { path = "../ntdll-sys" }
local = { path = "vendored/local" }
"#;
        let out = mirror_manifest(m, Path::new("/r/sdk/lib/rust/foo-rust"));
        assert!(out.contains("name = \"vlp-foo-rust\""));
        assert!(!out.contains("links"));
        assert!(out.contains("path = \"/r/sdk/lib/rust/ntdll-sys\""));
        assert!(out.contains("path = \"vendored/local\""));
        assert!(out.contains("[lib]\nname = \"foo_rust\""));
        let with_lib = "[package]\nname = \"x-rust\"\n[lib]\ncrate-type = [\"rlib\"]\n";
        assert!(mirror_manifest(with_lib, Path::new("/r/x"))
            .contains("[lib]\nname = \"x_rust\"\ncrate-type"));
    }

    #[test]
    fn build_key_follows_cargo() {
        let m = |t: &str| manifest_build_script(t);
        assert_eq!(m("[package]\nname = \"x\"\nbuild = false\n"), Some(false));
        assert_eq!(m("[package]\nbuild = \"gen.rs\"\n"), Some(true));
        assert_eq!(
            m("[package]\nname = \"x\"\n[build-dependencies]\ncc = \"1\"\n"),
            None
        );
        assert_eq!(
            m("[package]\nbuild-target = 1\n[lib]\nbuild = false\n"),
            None
        );
    }

    /// Two lanes holding the same bytes share the Rust-side result; a changed byte, a
    /// feature flip, a build script's declared env var and its declared file each re-check;
    /// and a member batched with another that enables a feature of a shared dependency still
    /// gets its standalone result. Real cargo, a two-crate tree.
    #[test]
    fn rust_side_shares_by_content_and_rekeys_on_everything_cargo_reads() {
        const KNOB_ENV: &str = "VIBEOS_TEST_STRUCT_VS_CLANG_KNOB";
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let t = std::env::temp_dir().join(format!("svc-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let store = t.join("store");
        let lane = |name: &str| -> PathBuf {
            let root = t.join(name);
            let w = |rel: &str, text: &str| {
                let p = root.join(rel);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, text).unwrap();
            };
            w(
                "rust-toolchain.toml",
                &std::fs::read_to_string(repo.join("rust-toolchain.toml")).unwrap(),
            );
            w("sdk/lib/rust/Cargo.lock", "version = 4\n");
            w("sdk/lib/rust/shared.h", "one\n");
            w(
                "sdk/lib/rust/knob/Cargo.toml",
                "[package]\nname = \"knob\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[features]\nwide = []\n",
            );
            w(
                "sdk/lib/rust/knob/build.rs",
                &format!(
                    "fn main() {{\n    println!(\"cargo:rerun-if-changed=../shared.h\");\n    println!(\"cargo:rerun-if-env-changed={KNOB_ENV}\");\n    if std::env::var_os(\"{KNOB_ENV}\").is_some() {{ println!(\"cargo:rustc-cfg=knob_env\"); }}\n}}\n"
                ),
            );
            w(
                "sdk/lib/rust/knob/src/lib.rs",
                "#[cfg(feature = \"wide\")]\npub type Word = u64;\n#[cfg(not(feature = \"wide\"))]\npub type Word = u32;\n#[cfg(knob_env)]\npub type Pad = [u8; 8];\n#[cfg(not(knob_env))]\npub type Pad = [u8; 0];\n",
            );
            for (krate, feats) in [("a-rust", ""), ("b-rust", ", features = [\"wide\"]")] {
                w(
                    &format!("sdk/lib/rust/{krate}/Cargo.toml"),
                    &format!("[package]\nname = \"{krate}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nknob = {{ path = \"../knob\"{feats} }}\n"),
                );
                w(
                    &format!("sdk/lib/rust/{krate}/src/lib.rs"),
                    "#[repr(C)]\npub struct S {\n    pub a: knob::Word,\n    pub b: u32,\n    pub p: knob::Pad,\n}\n",
                );
            }
            root
        };
        let units = |root: &Path, which: &[&str]| -> Vec<CrateUnit> {
            which
                .iter()
                .map(|k| CrateUnit {
                    krate: (*k).into(),
                    dir: root.join("sdk/lib/rust").join(k),
                    sites: vec![Site {
                        file: PathBuf::from(format!("sdk/lib/rust/{k}/src/lib.rs")),
                        s: HandStruct {
                            name: "S".into(),
                            union: false,
                            line: 2,
                            fields: vec!["a".into(), "b".into(), "p".into()],
                            arches: None,
                            cfg_unknown: false,
                            skip: None,
            waived: false,
                        },
                    }],
                    tus: vec![],
                    unicode: false,
                })
                .collect()
        };
        // What C says: a u32, a u32 and nothing: 8 bytes, offsets 0, 4, 8.
        let c_side = |n: usize| -> Vec<CSide> {
            (0..n)
                .map(|_| {
                    let mut c = CSide::default();
                    c.got.entry(0).or_default().insert(
                        "amd64",
                        (
                            CLayout {
                                form: "S".into(),
                                size: 8,
                                align: Some(4),
                                offsets: vec![Ok(0), Ok(4), Ok(8)],
                                cxx_abi: false,
                            },
                            PathBuf::new(),
                        ),
                    );
                    c
                })
                .collect()
        };
        // (diags per crate, cargo check runs it took)
        let run = |root: &Path, which: &[&str], store: Option<&Path>| {
            let u = units(root, which);
            let before = CARGO_RUNS.load(Ordering::Relaxed);
            let got = rust_side(
                root,
                "amd64",
                &u,
                &c_side(u.len()),
                &Mutex::default(),
                store,
            )
            .unwrap();
            let mut d: Vec<(String, BTreeMap<(String, usize), String>, Option<String>)> = got
                .into_values()
                .map(|(j, d)| (u[j.unit].krate.clone(), d.errors, d.crate_error))
                .collect();
            d.sort();
            (d, CARGO_RUNS.load(Ordering::Relaxed) - before)
        };
        let mismatches = |d: &[(String, BTreeMap<(String, usize), String>, Option<String>)],
                          k: &str| {
            let (_, errors, crate_error) = d.iter().find(|x| x.0 == k).unwrap();
            assert_eq!(crate_error, &None, "{k}: {errors:?}");
            errors.len() - 1 // the sentinel always fails
        };
        let both = ["a-rust", "b-rust"];
        let a = lane("lane-a");
        let (first, runs) = run(&a, &both, Some(&store));
        let (alone, _) = run(&a, &["a-rust"], None);
        assert_eq!(
            alone[0], first[0],
            "batched with b, a still gets its standalone result"
        );
        assert!(
            runs >= 2,
            "a and b disagree on knob's features: two groups, got {runs}"
        );
        assert_eq!(mismatches(&first, "a-rust"), 0, "a alone sees a u32 Word");
        // b's u64 Word: a@0 b@8 p@12, 16 bytes; size, alignment, b and p all differ.
        assert_eq!(
            mismatches(&first, "b-rust"),
            4,
            "b's wide Word moves b, p, the size and the alignment"
        );

        let b = lane("lane-b");
        assert_eq!(
            run(&b, &both, Some(&store)),
            (first.clone(), 0),
            "same bytes, other lane: all hits"
        );

        // Lock bytes that do not change this closure's resolution (another lane's lock
        // with a crate added elsewhere) re-resolve features but share the results.
        std::fs::write(
            b.join("sdk/lib/rust/Cargo.lock"),
            "version = 4\n# elsewhere\n",
        )
        .unwrap();
        assert_eq!(
            run(&b, &both, Some(&store)),
            (first.clone(), 0),
            "unrelated lock change: hits"
        );

        let edit = |rel: &str, from: &str, to: &str| {
            let p = b.join(rel);
            let text = std::fs::read_to_string(&p).unwrap();
            assert!(text.contains(from));
            std::fs::write(&p, text.replacen(from, to, 1)).unwrap();
        };
        edit("sdk/lib/rust/knob/src/lib.rs", "u32;", "[u32; 2];");
        let (pair, runs) = run(&b, &both, Some(&store));
        assert!(runs > 0, "a dependency byte re-checks");
        assert_eq!(mismatches(&pair, "a-rust"), 3, "and sees the new layout");
        edit("sdk/lib/rust/knob/src/lib.rs", "[u32; 2];", "u32;");
        assert_eq!(
            run(&b, &both, Some(&store)).1,
            0,
            "restored bytes hit again"
        );

        edit(
            "sdk/lib/rust/a-rust/Cargo.toml",
            "path = \"../knob\"",
            "path = \"../knob\", features = [\"wide\"]",
        );
        let (wide, runs) = run(&b, &both, Some(&store));
        assert!(runs > 0, "a feature flip re-checks");
        assert_eq!(mismatches(&wide, "a-rust"), 4, "and sees the wide Word");
        edit(
            "sdk/lib/rust/a-rust/Cargo.toml",
            ", features = [\"wide\"]",
            "",
        );

        std::env::set_var(KNOB_ENV, "1");
        let (padded, runs) = run(&b, &both, Some(&store));
        std::env::remove_var(KNOB_ENV);
        assert!(runs > 0, "a build script's env var re-checks");
        assert_eq!(
            mismatches(&padded, "a-rust"),
            1,
            "and sees the 8-byte pad (size 16)"
        );
        assert_eq!(run(&b, &both, Some(&store)).1, 0, "env back: hit");

        std::fs::write(b.join("sdk/lib/rust/shared.h"), "two\n").unwrap();
        assert!(
            run(&b, &both, Some(&store)).1 > 0,
            "a build script's declared file re-checks"
        );
        let _ = std::fs::remove_dir_all(&t);
    }
}
