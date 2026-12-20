//! A `size_of::<X>()` standing where the C twin says `sizeof(Y)`: the wrong type sized.
//!
//! crypt32's `CRYPT_CopyChainToElement` allocated `sizeof(CertificateChain)` in the C and
//! `size_of::<CERT_CHAIN_CONTEXT>()` in the Rust, the struct the wrapper embeds. Every field
//! store past it overran the heap block; it surfaced as a crash in ntdll's free-list code, and
//! only page heap put it back at the allocation (2026-11-21).
//!
//! Per function, against the same-module C function of the same name: a type the Rust sizes
//! MORE often than the C does, while a type the C sizes is sized LESS often in the Rust. The
//! missing C type must also appear in the Rust body as a type (`as *mut Y`, `: *mut Y`), and
//! the swap must be one-for-one: as many extra sizings as missing ones.
//! Without that, the C's `sizeof(var)`, which the Rust spells as the variable's type, would
//! read as a swap. Type names compare without a leading underscore or `struct`, so
//! `_CERT_CONTEXT` and `CERT_CONTEXT` are one type. Scalar and pointer-width names (`WCHAR`,
//! `u16`, `ULONG`, `PVOID`, ...) are set aside: one width has many spellings, and only a
//! struct-for-struct swap is the bug.
//!
//! The C's `sizeof(*expr)` is resolved to a type too: `*name` from the twin's declaration of
//! `name`, `*a->f` / `*a.f` from the field `f`'s declaration in the twin's file. msxml3's
//! `bstr_pool_insert` sized `16 * sizeof(*pool->pool)` (`BSTR *pool;`, so a pointer) and the
//! Rust sized `OLECHAR`, 2 bytes: the 9th insert overran the block (2026-11-29). Scalar names
//! still never decide a struct swap. Where a RESOLVED deref names a scalar or pointer, though,
//! the WIDTHS (1/2/4/8/pointer) are compared one-for-one, because a pointer sized as a 2-byte
//! char is a different width, not another spelling of the same one.
//!
//! `sizeof(E[i])` resolves exactly like `sizeof(*E)`, and an array declaration (`T a[N]`)
//! derefs to `T`. A chain step may land on a struct or union declared IN PLACE, with no name
//! (`union { ... } u;`, `struct { ... }* sect;`); its body then stands in for the type, both to
//! follow the next field and as the sized type. Struct bodies are searched in the twin's file,
//! then in the headers it `#include "..."`s from its own directory.
//!
//! A struct the C sizes whose FIRST member is a struct `T`, against a Rust sizing of `T`, is the
//! crypt32 class in its purest form and needs no other evidence of the swap: dbghelp's
//! `pe_map_file` allocated `NumberOfSections * sizeof(fmap->u.pe.sect[0])`, an anonymous
//! `struct { IMAGE_SECTION_HEADER shdr; const char* mapped; }`, and the Rust sized
//! `IMAGE_SECTION_HEADER`, 8 bytes short per section: the loop filling `mapped` overran the heap
//! on every SymInitialize (2026-12-05). The one-for-one accounting still applies, and a scalar
//! or pointer first member never decides it.
//! `// nolint: sizeof-vs-c (why)` on the function's `fn` line suppresses.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

pub struct SizeofVsC;
impl Rule for SizeofVsC {
    fn name(&self) -> &'static str {
        "scan_sizeof_vs_c"
    }
    fn needs_c_twins(&self) -> bool {
        true
    }
    fn run(&self, c: &Corpus) -> Result<Vec<String>, String> {
        let index = c.c_twins();
        let files: Vec<_> = c
            .rust_files()
            .filter(|f| f.text.contains("size_of::<"))
            .filter(|f| !SKIP.is_match(&f.path.to_string_lossy()))
            .collect();
        let mut out: Vec<String> = files
            .par_iter()
            .flat_map_iter(|f| {
                scan(&f.text, &f.path, index, &c.root)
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
static RUST_SIZEOF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"size_of::<\s*(?:[\w:]+::)?([A-Za-z_]\w*)\s*>\s*\(\s*\)").unwrap()
});
static C_SIZEOF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bsizeof\s*\(\s*(?:struct\s+|union\s+)?([A-Za-z_]\w*)\s*\)").unwrap()
});
static NOLINT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bnolint:[\w\s,-]*\bsizeof-vs-c\b").unwrap());

/// `sizeof(*name)`, `sizeof(*a->f)`, `sizeof(*a.b->f)`: a dereference, captured whole.
static C_SIZEOF_DEREF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bsizeof\s*\(\s*\*\s*([A-Za-z_]\w*(?:\s*(?:->|\.)\s*[A-Za-z_]\w*)*)\s*\)").unwrap()
});
/// `sizeof(E[i])`, `sizeof(a->f[0])`: an element of what `E` points at, the same as `*E`.
static C_SIZEOF_INDEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\bsizeof\s*\(\s*([A-Za-z_]\w*(?:\s*(?:->|\.)\s*[A-Za-z_]\w*)*)\s*\[[^\[\]()]*\]\s*\)",
    )
    .unwrap()
});
static C_INCLUDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)^\s*#\s*include\s*"([^"]+)""#).unwrap());
/// A struct's first member: `T m;`, `struct T m;`, `const T m;`. Pointers and arrays are not
/// captured as such here; the caller checks the stars and the trailing bracket.
static FIRST_MEMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?:const|volatile)\s+)*(?:(?:struct|union|enum)\s+)?([A-Za-z_]\w*)\s*((?:\*\s*(?:const\s*)?)*)([A-Za-z_]\w*)\s*(\[[^\]]*\])?\s*(?::\s*\w+\s*)?$").unwrap()
});
/// `sizeof(name)` with nothing else inside: an object, or a type.
static C_SIZEOF_BARE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bsizeof\s*\(\s*([A-Za-z_]\w*)\s*\)").unwrap());

/// What a C declaration of `name` says it is: `(type, stars)` for `T *name`, `T **name`,
/// `T name`. Every declaration found in `texts` must agree, or the answer is None.
fn declared(name: &str, texts: &[&str]) -> Option<(String, usize)> {
    declared_with(name, texts, r"[;=,)\[]|$").map(|(t, s, _)| (t, s))
}

/// What dereferencing `name` once can see: an array `T a[N]` counts as one more star.
fn declared_deref(name: &str, texts: &[&str]) -> Option<(CType, usize)> {
    declared_with(name, texts, r"[;=,)\[]|$").map(|(t, s, a)| (CType::Named(t), s + usize::from(a)))
}

/// Whether any declaration of `name` appears in `texts`, agreeing or not.
fn declared_anywhere(name: &str, texts: &[&str]) -> bool {
    let pat = format!(
        r"(?:^|[;{{}}(,]|\bconst|\bstruct|\bunion|\benum|\bstatic)\s*(?:const\s+)?(?:struct\s+|union\s+)?([A-Za-z_]\w*)\s*(?:\*\s*(?:const\s*)?)*\b{}\s*(?:[;=,)\[]|$)",
        regex::escape(name)
    );
    let re = Regex::new(&pat).unwrap();
    texts.iter().any(|t| {
        re.captures_iter(t)
            .any(|c| !matches!(&c[1], "return" | "sizeof" | "else" | "case" | "goto"))
    })
}

/// `file` with every brace's contents blanked (braces and offsets kept): file scope only, so a
/// global's declaration is seen and no function's local or struct's field is.
fn file_scope(file: &str) -> String {
    let mut depth = 0usize;
    file.chars()
        .map(|ch| match ch {
            '{' => {
                depth += 1;
                if depth == 1 { ch } else { ' ' }
            }
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 { ch } else { ' ' }
            }
            '\n' => ch,
            _ if depth > 0 => ' ',
            _ => ch,
        })
        .collect()
}

/// A struct field's declaration: a statement ending in `;` (or an array), never a parameter.
fn declared_field(name: &str, file: &str) -> Option<(CType, usize)> {
    declared_with(name, &[file], r";|\[").map(|(t, s, a)| (CType::Named(t), s + usize::from(a)))
}

/// `(type, stars, is_array)`; every declaration found must agree on all three.
fn declared_with(name: &str, texts: &[&str], end: &str) -> Option<(String, usize, bool)> {
    let pat = format!(
        r"(?:^|[;{{}}(,]|\bconst|\bstruct|\bunion|\benum|\bstatic)\s*(?:const\s+)?(?:struct\s+|union\s+)?([A-Za-z_]\w*)\s*((?:\*\s*(?:const\s*)?)*)\b{}\s*({end})",
        regex::escape(name)
    );
    let re = Regex::new(&pat).unwrap();
    let mut found: Option<(String, usize, bool)> = None;
    for t in texts {
        for c in re.captures_iter(t) {
            let ty = c[1].to_owned();
            if matches!(ty.as_str(), "return" | "sizeof" | "else" | "case" | "goto") {
                continue;
            }
            let d = (norm(&ty), c[2].matches('*').count(), &c[3] == "[");
            match &found {
                None => found = Some(d),
                Some(f) if *f == d => {}
                Some(_) => return None,
            }
        }
    }
    found
}

/// A resolved C type: a name, or the `{ ... }` body of a struct/union declared in place with
/// no name of its own (`union { ... } u;`).
#[derive(Clone, Debug, PartialEq)]
enum CType {
    Named(String),
    Anon(String),
}

/// `body` (a `{ ... }`) with everything nested deeper than its own braces blanked, offsets and
/// braces kept: a field lookup must not meet a same-named field of a nested struct.
fn top_level(body: &str) -> String {
    let mut depth = 0usize;
    let bytes: Vec<u8> = body
        .bytes()
        .map(|b| match b {
            b'{' => {
                depth += 1;
                b
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                b
            }
            b'\n' => b,
            _ if depth >= 2 && b.is_ascii() => b' ',
            _ => b,
        })
        .collect();
    String::from_utf8(bytes).expect("only ASCII bytes are blanked")
}

/// The field `name` of the struct whose `{ ... }` is `body`: a top-level declaration, named
/// (`T *name;`) or in place (`struct { ... } *name;`), else any declaration in the body.
fn field_in(name: &str, body: &str) -> Option<(CType, usize)> {
    let top = top_level(body);
    if let Some(d) = declared_field(name, &top) {
        return Some(d);
    }
    let anon = Regex::new(&format!(
        r"\}}\s*((?:\*\s*(?:const\s*)?)*)\b{}\s*(;|\[)",
        regex::escape(name)
    ))
    .unwrap();
    let mut it = anon.captures_iter(&top);
    if let Some(c) = it.next() {
        if it.next().is_none() {
            let close = c.get(0).unwrap().start();
            let open = open_of(body, close)?;
            let stars = c[1].matches('*').count() + usize::from(&c[2] == "[");
            return Some((CType::Anon(body[open..=close].to_owned()), stars));
        }
        return None;
    }
    declared_field(name, body)
}

/// The `{` matching the `}` at `close`.
fn open_of(text: &str, close: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, ch) in text[..=close].char_indices().rev() {
        match ch {
            '}' => depth += 1,
            '{' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The headers `c_path` includes by `#include "x.h"` that live beside it, blanked and joined.
fn local_headers(root: &Path, c_path: &Path) -> Arc<String> {
    static SEEN: LazyLock<Mutex<HashMap<PathBuf, Arc<String>>>> = LazyLock::new(Default::default);
    let full = root.join(c_path);
    if let Some(h) = SEEN.lock().unwrap().get(&full) {
        return h.clone();
    }
    let mut out = String::new();
    if let (Ok(raw), Some(dir)) = (
        std::fs::read_to_string(crate::oracle_root::source_path(root, c_path)),
        full.parent(),
    ) {
        for m in C_INCLUDE.captures_iter(&raw) {
            if let Ok(h) = std::fs::read_to_string(dir.join(&m[1])) {
                out.push_str(&twins::blank_c(&h));
                out.push('\n');
            }
        }
    }
    let out = Arc::new(out);
    SEEN.lock().unwrap().insert(full, out.clone());
    out
}

/// The body of the struct named `ty` in the twin's file, else in its local headers.
fn struct_body_any<'a>(ty: &str, file: &'a str, headers: &'a str) -> Option<&'a str> {
    struct_body(ty, file).or_else(|| struct_body(ty, headers))
}

/// The type of a struct's first member, when it is a struct-like type held by value: `T m;`
/// gives `(T, m)`. None for a pointer, an array, a nested in-place struct, or a scalar.
fn first_member(body: &str) -> Option<(String, String)> {
    let inner = body.strip_prefix('{')?;
    let mut depth = 0usize;
    let mut end = None;
    for (i, ch) in inner.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' if depth == 0 => return None,
            '}' => depth -= 1,
            ';' if depth == 0 => {
                end = Some(i);
                break;
            }
            _ => {}
        }
    }
    let decl: String = inner[..end?]
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ");
    if decl.contains('{') || decl.contains(',') {
        return None;
    }
    let c = FIRST_MEMBER.captures(&decl)?;
    let ty = norm(&c[1]);
    if !c[2].is_empty() || c.get(4).is_some() || is_scalar(&ty) || width(&ty, 0).is_some() {
        return None;
    }
    Some((ty, c[3].to_owned()))
}

/// How a struct the C sizes is shown: its name, or its first member for an anonymous one.
fn anon_name(body: &str) -> String {
    match first_member(body) {
        Some((t, m)) => format!("the anonymous struct {{ {t} {m}; ... }}"),
        None => "an anonymous struct".to_owned(),
    }
}

/// The body of the struct named `ty` in `file`: `struct ty {`, `struct _ty {`, or a
/// `typedef struct ... { ... } ty` whose closing names it.
fn struct_body<'a>(ty: &str, file: &'a str) -> Option<&'a str> {
    let t = regex::escape(ty.trim_start_matches('_'));
    let open = Regex::new(&format!(r"\b(?:struct|union)\s+_?{t}\s*\{{")).unwrap();
    if let Some(m) = open.find(file) {
        let start = m.end() - 1;
        let end = twins::match_brace(file, start)?;
        return file.get(start..end);
    }
    let close = Regex::new(&format!(r"\}}\s*_?{t}\s*[,;]")).unwrap();
    let at = close.find(file)?.start();
    file.get(open_of(file, at)?..=at)
}

/// The type `*expr` has. A plain name comes from its declaration in the function. For a chain
/// `a->b.f`, each step is followed through the struct its type names: the base's declared
/// type, then the field's declaration inside THAT struct's body. Searching the whole file
/// instead meets every other field of the same name (msxml3 has `BSTR *pool;` in struct
/// bstrpool and `struct bstrpool pool;` in saxlocator). A step whose type is declared in place
/// (`union { ... } u;`) continues through that body. One star comes off for the `*`.
fn deref_type(
    expr: &str,
    c_params: &str,
    c_body: &str,
    file: &str,
    headers: &str,
) -> Option<(CType, usize)> {
    let parts: Vec<&str> = expr
        .split(|c| c == '.' || c == '>')
        .map(|p| p.trim_end_matches('-').trim())
        .filter(|p| !p.is_empty())
        .collect();
    // The function's own declarations first. Only a name the function never declares falls
    // back to the file's globals (`static struct schan_handle *schan_handle_table;`): a
    // conflict inside the function stays unknown, and other functions' locals cannot answer.
    let (mut ty, mut stars) = if declared_anywhere(parts[0], &[c_params, c_body]) {
        declared_deref(parts[0], &[c_params, c_body])?
    } else {
        declared_deref(parts[0], &[&file_scope(file)])?
    };
    for field in &parts[1..] {
        let found = match &ty {
            CType::Anon(body) => field_in(field, body),
            // No body in reach (msi's `struct wire_record`, defined in winemsi.idl): unknown.
            // Taking the first same-named field declared anywhere instead is the namesake
            // hazard above -- it read `ret->fields[0]` as MSIRECORD's `MSIFIELD fields[1]` and
            // flagged marshal_record's correct size_of::<wire_field>() (batch 276b).
            CType::Named(name) => {
                struct_body_any(name, file, headers).and_then(|body| field_in(field, body))
            }
        };
        (ty, stars) = found?;
    }
    (stars >= 1).then(|| (ty, stars - 1))
}

/// Width class of a scalar or pointer type name: "1", "2", "4", "8" or "ptr". None for a
/// struct-like name, or one this table does not know.
fn width(name: &str, stars: usize) -> Option<&'static str> {
    if stars > 0 {
        return Some("ptr");
    }
    let n = name;
    Some(match n {
        "u8" | "i8" | "bool" | "c_char" | "c_uchar" | "c_schar" | "char" | "CHAR" | "UCHAR"
        | "BYTE" | "BOOLEAN" | "INT8" | "UINT8" => "1",
        "u16" | "i16" | "c_short" | "c_ushort" | "wchar_t" | "WCHAR" | "OLECHAR" | "WORD"
        | "USHORT" | "SHORT" | "INT16" | "UINT16" => "2",
        "u32" | "i32" | "f32" | "c_int" | "c_uint" | "c_long" | "c_ulong" | "ULONG" | "LONG"
        | "DWORD" | "UINT" | "INT" | "BOOL" | "NTSTATUS" | "HRESULT" | "ACCESS_MASK" | "FLOAT"
        | "INT32" | "UINT32" | "LCID" | "LANGID32" => "4",
        "u64" | "i64" | "f64" | "c_longlong" | "c_ulonglong" | "ULONGLONG" | "LONGLONG"
        | "ULONG64" | "LONG64" | "DWORD64" | "DWORDLONG" | "DOUBLE" | "INT64" | "UINT64" => "8",
        "usize" | "isize" | "ULONG_PTR" | "LONG_PTR" | "DWORD_PTR" | "UINT_PTR" | "INT_PTR"
        | "SIZE_T" | "SSIZE_T" | "size_t" | "PVOID" | "LPVOID" | "HANDLE" | "BSTR" => "ptr",
        _ if (n.starts_with("LP") || n.starts_with('P') || n.starts_with('H'))
            && n.len() > 2
            && n.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            && SCALARS.contains(&n) =>
        {
            "ptr"
        }
        _ => return None,
    })
}

fn norm(name: &str) -> String {
    name.trim_start_matches('_').to_owned()
}

/// Scalar and pointer-width names: `WCHAR`/`u16`, `ULONG`/`DWORD`/`u32`, `PVOID`/`usize` are one
/// width under many spellings, so they never decide a swap. Only struct-like types do.
const SCALARS: &[&str] = &[
    "u8",
    "i8",
    "u16",
    "i16",
    "u32",
    "i32",
    "u64",
    "i64",
    "usize",
    "isize",
    "f32",
    "f64",
    "bool",
    "c_char",
    "c_uchar",
    "c_schar",
    "c_short",
    "c_ushort",
    "c_int",
    "c_uint",
    "c_long",
    "c_ulong",
    "c_longlong",
    "c_ulonglong",
    "c_void",
    "char",
    "wchar_t",
    "time_t",
    "size_t",
    "CHAR",
    "UCHAR",
    "BYTE",
    "BOOLEAN",
    "WCHAR",
    "WORD",
    "USHORT",
    "SHORT",
    "ULONG",
    "LONG",
    "DWORD",
    "UINT",
    "INT",
    "BOOL",
    "NTSTATUS",
    "HRESULT",
    "ACCESS_MASK",
    "ULONGLONG",
    "LONGLONG",
    "ULONG64",
    "LONG64",
    "DWORD64",
    "DWORDLONG",
    "ULONG_PTR",
    "LONG_PTR",
    "DWORD_PTR",
    "UINT_PTR",
    "INT_PTR",
    "SIZE_T",
    "SSIZE_T",
    "ACPI_INTEGER",
    "PVOID",
    "LPVOID",
    "HANDLE",
    "PSTR",
    "LPSTR",
    "PCSTR",
    "LPCSTR",
    "PCHAR",
    "PWSTR",
    "LPWSTR",
    "PCWSTR",
    "LPCWSTR",
    "PWCHAR",
    "BSTR",
    "LPITEMIDLIST",
    "HFONT",
    "HWND",
    "HKEY",
    "HMODULE",
    "HINSTANCE",
    "HDC",
    "HBITMAP",
    "HICON",
    "HMENU",
    "PUCHAR",
    "PULONG",
    "LPDWORD",
    "LPBYTE",
    "PBYTE",
    "FLOAT",
    "DOUBLE",
    "TCHAR",
    "TBYTE",
    "OLECHAR",
];

/// A listed scalar, or any name the width table knows (`INT8`, `LCID`, ...).
fn is_scalar(name: &str) -> bool {
    SCALARS.contains(&name) || width(name, 0).is_some()
}

fn counts(re: &Regex, text: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for c in re.captures_iter(text) {
        *out.entry(norm(c.get(1).unwrap().as_str())).or_insert(0) += 1;
    }
    out
}

/// `name` used as a type in Rust text: a cast target or a pointer annotation.
fn used_as_type(body: &str, name: &str) -> bool {
    let pat = format!(
        r"(?:\bas\s+(?:\*\s*(?:mut|const)\s+)?|:\s*\*\s*(?:mut|const)\s+)_?{}\b",
        regex::escape(name)
    );
    Regex::new(&pat).unwrap().is_match(body)
}

/// `name` is a variable in the Rust function (a `let` or a parameter) or in its C twin (a
/// declaration or a parameter): then the C's `sizeof(name)` sizes an object, and the Rust
/// rightly spells it as that object's type.
fn is_variable(
    name: &str,
    rust_params: &str,
    rust_body: &str,
    c_params: &str,
    c_body: &str,
) -> bool {
    let n = regex::escape(name);
    let rust = Regex::new(&format!(
        r"\blet\s+(?:mut\s+)?{n}\b|(?:^|[,(])\s*(?:mut\s+)?{n}\s*:"
    ))
    .unwrap();
    let c = Regex::new(&format!(r"[\w*]\s*\*?\s*\b{n}\s*(?:[;=,)\[]|$)")).unwrap();
    rust.is_match(rust_body)
        || rust.is_match(rust_params)
        || c.is_match(c_params)
        || c.is_match(c_body)
}

/// The width check: only where the C has a RESOLVED `sizeof(*expr)` of a scalar or pointer, and
/// only if every deref resolved. Widths of every known scalar sizing on both sides are compared
/// as multisets; a width the C sizes more than the Rust, which came from a deref, against one
/// the Rust sizes more than the C, one-for-one, is the swap. Returns (rust side, c side) text.
fn width_swap(
    rust_body: &str,
    rust: &BTreeMap<String, usize>,
    c_body: &str,
    c_params: &str,
    derefs: &[(String, Option<(String, usize)>)],
) -> Option<(String, String)> {
    if derefs.iter().any(|(_, t)| t.is_none()) {
        return None;
    }
    let anchors: Vec<(&String, &str, &str)> = derefs
        .iter()
        .filter_map(|(e, t)| {
            let (ty, stars) = t.as_ref()?;
            Some((e, ty.as_str(), width(ty, *stars)?))
        })
        .collect();
    if anchors.is_empty() {
        return None;
    }
    let mut cw: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, _, w) in &anchors {
        *cw.entry(w).or_insert(0) += 1;
    }
    for m in C_SIZEOF.captures_iter(c_body) {
        let name = norm(&m[1]);
        // A bare `sizeof(name)` is a type, or an object whose declaration says its type.
        let w = width(&name, 0).or_else(|| {
            let (ty, stars) = declared(&name, &[c_params, c_body])?;
            width(&ty, stars)
        });
        if let Some(w) = w {
            *cw.entry(w).or_insert(0) += 1;
        }
    }
    let mut rw: BTreeMap<&str, usize> = BTreeMap::new();
    let mut rnames: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (name, n) in rust {
        if let Some(w) = width(name, 0) {
            *rw.entry(w).or_insert(0) += n;
            rnames.entry(w).or_default().push(name);
        }
    }
    let _ = rust_body;
    let missing: Vec<&str> = cw
        .iter()
        .filter(|(k, v)| **v > rw.get(*k).copied().unwrap_or(0))
        .map(|(k, _)| *k)
        .collect();
    let extra: Vec<&str> = rw
        .iter()
        .filter(|(k, v)| **v > cw.get(*k).copied().unwrap_or(0))
        .map(|(k, _)| *k)
        .collect();
    if missing.is_empty()
        || extra.is_empty()
        || !missing.iter().any(|m| anchors.iter().any(|a| a.2 == *m))
    {
        return None;
    }
    let d = |a: &BTreeMap<&str, usize>, b: &BTreeMap<&str, usize>, ks: &[&str]| -> usize {
        ks.iter()
            .map(|k| a[k] - b.get(k).copied().unwrap_or(0))
            .sum()
    };
    if d(&cw, &rw, &missing) != d(&rw, &cw, &extra) {
        return None;
    }
    let rust_side = extra
        .iter()
        .map(|w| format!("{} (width {w})", rnames[w].join("/")))
        .collect::<Vec<_>>()
        .join(", ");
    let c_side = anchors
        .iter()
        .filter(|a| missing.contains(&a.2))
        .map(|(e, ty, w)| format!("*{e} ({ty}, width {w})"))
        .collect::<Vec<_>>()
        .join(", ");
    Some((rust_side, c_side))
}

fn scan(text: &str, path: &Path, index: &twins::CIndex, root: &Path) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        if !fun.body.contains("size_of::<") {
            continue;
        }
        let twins_here: Vec<_> = index
            .get(&fun.name)
            .iter()
            .filter(|t| twins::same_module(path, t))
            .collect();
        let [twin] = twins_here.as_slice() else {
            continue; // no twin, or an ambiguous one: say nothing
        };
        let rust = counts(&RUST_SIZEOF, &fun.body);
        let c_body = twins::blank_c(&twin.body);
        let mut c = counts(&C_SIZEOF, &c_body);
        let file = index.file_text(&twin.path).unwrap_or("");
        let headers = local_headers(root, &twin.path);
        // Each `sizeof(*expr)` / `sizeof(expr[i])`: resolved, or None when no single
        // declaration says what it is. An in-place struct is named by its first member.
        let resolve = |m: regex::Captures, shown: &dyn Fn(&str) -> String| {
            let expr: String = m[1].split_whitespace().collect();
            let ty = deref_type(&expr, &twin.params, &c_body, file, &headers);
            (shown(&expr), ty)
        };
        let resolved: Vec<(String, Option<(CType, usize)>)> = C_SIZEOF_DEREF
            .captures_iter(&c_body)
            .map(|m| resolve(m, &|e| format!("*{e}")))
            .chain(
                C_SIZEOF_INDEX
                    .captures_iter(&c_body)
                    .map(|m| resolve(m, &|e| format!("{e}[]"))),
            )
            .collect();
        // Struct name -> its first member `(T, m)`, for every struct the C sizes.
        let mut first_of: BTreeMap<String, (String, String)> = BTreeMap::new();
        let derefs: Vec<(String, Option<(String, usize)>)> = resolved
            .into_iter()
            .map(|(e, ty)| {
                let ty = ty.map(|(t, stars)| match t {
                    CType::Named(n) => (n, stars),
                    CType::Anon(body) => {
                        let name = anon_name(&body);
                        if let Some(fm) = first_member(&body) {
                            first_of.insert(name.clone(), fm);
                        }
                        (name, stars)
                    }
                });
                (e, ty)
            })
            .collect();
        for (_, ty) in &derefs {
            if let Some((name, 0)) = ty {
                if width(name, 0).is_none() {
                    *c.entry(name.clone()).or_insert(0) += 1; // a struct: the swap check below
                }
            }
        }
        for k in c.keys() {
            if !first_of.contains_key(k) && !is_scalar(k) {
                if let Some(fm) = struct_body_any(k, file, &headers).and_then(first_member) {
                    first_of.insert(k.clone(), fm);
                }
            }
        }
        if let Some(found) = width_swap(&fun.body, &rust, &c_body, &twin.params, &derefs) {
            let line = newlines.partition_point(|&nl| nl < fun.body_start) + 1;
            let fn_line = (1..=line)
                .rev()
                .find(|&l| lines.get(l - 1).is_some_and(|s| s.contains("fn ")));
            if !fn_line.is_some_and(|l| lines.get(l - 1).is_some_and(|s| NOLINT.is_match(s))) {
                out.push(format!(
                    "{}: sizeof-vs-c {}: Rust sizes {} where the C ({}:{}) sizes {}",
                    fn_line.unwrap_or(line),
                    fun.name,
                    found.0,
                    twin.path.display(),
                    twin.line,
                    found.1
                ));
                continue;
            }
        }
        let extra: Vec<&String> = rust
            .iter()
            .filter(|(k, v)| **v > c.get(*k).copied().unwrap_or(0))
            .map(|(k, _)| k)
            .filter(|k| !is_scalar(k))
            .collect();
        // The C sizes a struct whose first member is a type the Rust sizes in excess: the
        // wrapper-for-first-member swap, evidence enough without the struct's name in the Rust.
        let wraps = |k: &str| {
            first_of
                .get(k)
                .is_some_and(|(t, _)| extra.iter().any(|e| *e == t))
        };
        let missing: Vec<&String> = c
            .iter()
            .filter(|(k, v)| **v > rust.get(*k).copied().unwrap_or(0))
            .map(|(k, _)| k)
            .filter(|k| !is_scalar(k))
            .filter(|k| used_as_type(&fun.body, k) || wraps(k))
            .filter(|k| !is_variable(k, &fun.params, &fun.body, &twin.params, &twin.body))
            .collect();
        if extra.is_empty() || missing.is_empty() {
            continue;
        }
        // A swap is one-for-one: as many extra sizings of the Rust's types as missing ones of
        // the C's. Unequal deltas are restructured code (a memset become a struct literal, a
        // size computed in a helper), which is not this bug.
        let delta =
            |m: &BTreeMap<String, usize>, o: &BTreeMap<String, usize>, ks: &[&String]| -> usize {
                ks.iter()
                    .map(|k| m[*k] - o.get(*k).copied().unwrap_or(0))
                    .sum()
            };
        if delta(&rust, &c, &extra) != delta(&c, &rust, &missing) {
            continue;
        }
        let line = newlines.partition_point(|&nl| nl < fun.body_start) + 1;
        let fn_line = (1..=line)
            .rev()
            .find(|&l| lines.get(l - 1).is_some_and(|s| s.contains("fn ")));
        if fn_line.is_some_and(|l| lines.get(l - 1).is_some_and(|s| NOLINT.is_match(s))) {
            continue;
        }
        let join = |v: &[&String]| v.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ");
        let c_side = missing
            .iter()
            .map(|k| match first_of.get(*k) {
                Some((t, m)) if wraps(k) && !k.starts_with("the anonymous") => {
                    format!("{k} (whose first member is {t} {m})")
                }
                _ => k.to_string(),
            })
            .collect::<Vec<_>>()
            .join(", ");
        out.push(format!(
            "{}: sizeof-vs-c {}: Rust sizes {} where the C ({}:{}) sizes {}",
            fn_line.unwrap_or(line),
            fun.name,
            join(&extra),
            twin.path.display(),
            twin.line,
            c_side
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// No tree on disk: the twin has no local headers to read.
    fn nowhere() -> &'static Path {
        Path::new("/nonexistent/sizeof_vs_c")
    }

    fn index(c: &str) -> twins::CIndex {
        let file = crate::SourceFile::new(
            std::path::PathBuf::from("dll/win32/crypt32/chain.c"),
            c.into(),
        );
        twins::CIndex::from_files([&file])
    }

    const C: &str = "static CertificateChain *CRYPT_CopyChainToElement(CertificateChain *chain)\n{\n    CertificateChain *copy = CryptMemAlloc(sizeof(CertificateChain));\n    copy->context.cbSize = sizeof(CERT_CHAIN_CONTEXT);\n    return copy;\n}\n";

    #[test]
    fn the_wrong_struct_sized_is_flagged() {
        let rust = "unsafe extern \"C\" fn CRYPT_CopyChainToElement(chain: *mut CertificateChain) -> *mut CertificateChain {\n    let copy = CryptMemAlloc(size_of::<CERT_CHAIN_CONTEXT>() as ULONG) as *mut CertificateChain;\n    (*copy).context.cbSize = size_of::<CERT_CHAIN_CONTEXT>() as DWORD;\n    copy\n}\n";
        let got = scan(
            rust,
            Path::new("sdk/lib/rust/crypt32-rust/src/crypt32/chain.rs"),
            &index(C),
            nowhere(),
        );
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("sizes CERT_CHAIN_CONTEXT where the C")
                && got[0].ends_with("sizes CertificateChain")
        );
    }

    const POOL_C: &str = "struct bstrpool\n{\n    BSTR *pool;\n    unsigned int index;\n    unsigned int len;\n};\n\nstatic BOOL bstr_pool_insert(struct bstrpool *pool, BSTR pool_entry)\n{\n    if (!pool->pool)\n    {\n        pool->pool = malloc(16 * sizeof(*pool->pool));\n        return TRUE;\n    }\n    BSTR *new_pool = realloc(pool->pool, pool->len * 2 * sizeof(*new_pool));\n    return new_pool != NULL;\n}\n";

    fn pool_index() -> twins::CIndex {
        let file = crate::SourceFile::new(
            std::path::PathBuf::from("dll/win32/msxml3/saxreader.c"),
            POOL_C.into(),
        );
        twins::CIndex::from_files([&file])
    }

    #[test]
    fn a_pointer_deref_sized_as_a_char_is_flagged() {
        // msxml3's bstr_pool_insert, as it shipped: 16 pointers' worth sized as 16 OLECHARs.
        let rust = "unsafe extern \"C\" fn bstr_pool_insert(pool: *mut bstrpool, pool_entry: BSTR) -> BOOL {\n    (*pool).pool = malloc(16 * size_of::<OLECHAR>()) as *mut BSTR;\n    let new_pool = realloc((*pool).pool as _, ((*pool).len * 2) as usize * size_of::<OLECHAR>()) as *mut BSTR;\n    1\n}\n";
        let p = Path::new("sdk/lib/rust/msxml3-rust/src/msxml3/saxreader.rs");
        let got = scan(rust, p, &pool_index(), nowhere());
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("OLECHAR (width 2)")
                && got[0].contains("*pool->pool (BSTR, width ptr)"),
            "{got:?}"
        );
    }

    #[test]
    fn the_fixed_pool_and_a_same_width_spelling_pass() {
        let p = Path::new("sdk/lib/rust/msxml3-rust/src/msxml3/saxreader.rs");
        let fixed = "unsafe extern \"C\" fn bstr_pool_insert(pool: *mut bstrpool, pool_entry: BSTR) -> BOOL {\n    (*pool).pool = malloc(16 * size_of::<BSTR>()) as *mut BSTR;\n    let new_pool = realloc((*pool).pool as _, ((*pool).len * 2) as usize * size_of::<BSTR>()) as *mut BSTR;\n    1\n}\n";
        assert!(scan(fixed, p, &pool_index(), nowhere()).is_empty());
        // Another spelling of the same width is not a swap: `*pool->pool` as usize.
        let usize_spelling = fixed.replace("size_of::<BSTR>", "size_of::<usize>");
        assert!(scan(&usize_spelling, p, &pool_index(), nowhere()).is_empty());
        // `sizeof(*buf)` of a WCHAR buffer spelled u16 in Rust: same width.
        let c = "static void f(WCHAR *buf, DWORD n)\n{\n    memset(buf, 0, n * sizeof(*buf));\n}\n";
        let r = "fn f(buf: *mut WCHAR, n: DWORD) {\n    memset(buf as _, 0, n as usize * size_of::<u16>());\n}\n";
        assert!(scan(r, p, &index(c), nowhere()).is_empty());
    }

    #[test]
    fn a_global_table_sized_by_deref_is_not_read_as_a_swap() {
        // schannel's SECUR32_initSchannelSP: `64 * sizeof(*schan_handle_table)` of a
        // file-scope global, then `sizeof(info)/sizeof(info[0])`. The Rust sizes
        // `schan_handle` and spells the second as size_of_val. Unresolved, the global's deref
        // dropped out and `schan_handle` vs `SecPkgInfoW` read as a one-for-one swap.
        let rs = Path::new("sdk/lib/rust/crypt32-rust/src/crypt32/chain.rs");
        let c = "struct schan_handle { void *object; int type; };\nstatic struct schan_handle *schan_handle_table;\nvoid SECUR32_initSchannelSP(void)\n{\n    const SecPkgInfoW info[] = { { 1 } };\n    schan_handle_table = HeapAlloc(GetProcessHeap(), 0, 64 * sizeof(*schan_handle_table));\n    SECUR32_addPackages(provider, sizeof(info) / sizeof(info[0]), NULL, info);\n}\n";
        let rust = "pub unsafe extern \"C\" fn SECUR32_initSchannelSP() {\n    let info: [SecPkgInfoW; 2] = [zeroed(), zeroed()];\n    schan_handle_table = HeapAlloc(GetProcessHeap(), 0, (64 as SIZE_T).wrapping_mul(core::mem::size_of::<schan_handle>() as SIZE_T)) as *mut schan_handle;\n    SECUR32_addPackages(provider, (core::mem::size_of_val(&info) / core::mem::size_of_val(&info[0])) as _, null_mut(), info.as_ptr() as *mut SecPkgInfoW);\n}\n";
        let got = scan(rust, rs, &index(c), nowhere());
        assert!(got.is_empty(), "{got:?}");
        // The global's deref now resolves, so sizing it as the wrong struct is caught.
        let c1 = "struct schan_handle { void *object; int type; };\nstatic struct schan_handle *schan_handle_table;\nvoid grow(void)\n{\n    schan_handle_table = HeapAlloc(GetProcessHeap(), 0, 64 * sizeof(*schan_handle_table));\n}\n";
        let good = "unsafe fn grow() {\n    schan_handle_table = HeapAlloc(GetProcessHeap(), 0, 64 * size_of::<schan_handle>()) as *mut schan_handle;\n}\n";
        assert!(scan(good, rs, &index(c1), nowhere()).is_empty());
        let wrong = good.replace("size_of::<schan_handle>", "size_of::<SecPkgInfoA>");
        assert_eq!(scan(&wrong, rs, &index(c1), nowhere()).len(), 1);
    }

    #[test]
    fn the_right_struct_and_a_resolved_sizeof_var_pass() {
        let rust = "unsafe extern \"C\" fn CRYPT_CopyChainToElement(chain: *mut CertificateChain) -> *mut CertificateChain {\n    let copy = CryptMemAlloc(size_of::<CertificateChain>() as ULONG) as *mut CertificateChain;\n    (*copy).context.cbSize = size_of::<_CERT_CHAIN_CONTEXT>() as DWORD;\n    copy\n}\n";
        let p = Path::new("sdk/lib/rust/crypt32-rust/src/crypt32/chain.rs");
        assert!(scan(rust, p, &index(C), nowhere()).is_empty());
        // `sizeof(*info)` in the C is the variable's type in the Rust: not a swap.
        let c2 = "static BOOL f(LPSTR *info)\n{\n    DWORD n = sizeof(*info) + sizeof(dataLen);\n    return n;\n}\n";
        let r2 = "fn f(info: *mut LPSTR) -> BOOL {\n    let n = size_of::<LPSTR>() + size_of::<DWORD>();\n    n\n}\n";
        assert!(scan(r2, p, &index(c2), nowhere()).is_empty());
        let nolint = "unsafe extern \"C\" fn CRYPT_CopyChainToElement(chain: *mut CertificateChain) -> *mut CertificateChain { // nolint: sizeof-vs-c (checked)\n    let copy = CryptMemAlloc(size_of::<CERT_CHAIN_CONTEXT>() as ULONG) as *mut CertificateChain;\n    copy\n}\n";
        assert!(scan(nolint, p, &index(C), nowhere()).is_empty());
    }

    /// image_private.h as dbghelp has it: three `sect` fields, each an anonymous struct, in
    /// three in-place structs of an anonymous union.
    const IMAGE_PRIVATE_H: &str = "struct image_file_map\n{\n    enum module_type            modtype;\n    const struct image_file_map_ops *ops;\n    unsigned                    addr_size;\n    struct image_file_map*      alternate;\n    union\n    {\n        struct elf_file_map\n        {\n            size_t                      elf_size;\n            struct\n            {\n                struct elf_section_header       shdr;\n                const char*                     mapped;\n            }*                          sect;\n        } elf;\n        struct macho_file_map\n        {\n            struct\n            {\n                struct macho_section            section;\n                const char*                     mapped;\n                unsigned int                    ignored : 1;\n            }*                          sect;\n        } macho;\n        struct pe_file_map\n        {\n            HANDLE                      hMap;\n            IMAGE_NT_HEADERS            ntheader;\n            unsigned                    full_count;\n            void*                       full_map;\n            struct\n            {\n                IMAGE_SECTION_HEADER            shdr;\n                const char*                     mapped;\n            }*                          sect;\n            const char*                 strtable;\n        } pe;\n    } u;\n};\n";
    const PE_MAP_FILE_C: &str = "#include \"image_private.h\"\n\nBOOL pe_map_file(HANDLE file, struct image_file_map* fmap, enum module_type mt)\n{\n    IMAGE_NT_HEADERS* nthdr = mapping;\n    fmap->u.pe.sect = HeapAlloc(GetProcessHeap(), 0,\n                                nthdr->FileHeader.NumberOfSections * sizeof(fmap->u.pe.sect[0]));\n    return TRUE;\n}\n";
    const PE_MAP_FILE_RS: &str = "unsafe extern \"C\" fn pe_map_file(file: HANDLE, fmap: *mut image_file_map, mt: module_type) -> BOOL {\n    let nthdr = mapping as *mut IMAGE_NT_HEADERS;\n    (*fmap).u.pe.sect = HeapAlloc(GetProcessHeap(), 0, (n as SIZE_T).wrapping_mul(core::mem::size_of::<IMAGE_SECTION_HEADER>() as SIZE_T)) as *mut _;\n    1\n}\n";

    /// A tree on disk holding the twin and its header, so `local_headers` reads them for real.
    fn dbghelp_tree(tag: &str, c: &str, h: &str) -> (PathBuf, twins::CIndex) {
        let root = std::env::temp_dir().join(format!("sizeof_vs_c-{tag}-{}", std::process::id()));
        let dir = root.join("dll/win32/dbghelp");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("pe_module.c"), c).unwrap();
        std::fs::write(dir.join("image_private.h"), h).unwrap();
        let file = crate::SourceFile::new(PathBuf::from("dll/win32/dbghelp/pe_module.c"), c.into());
        (root, twins::CIndex::from_files([&file]))
    }
    const PE_RS_PATH: &str = "sdk/lib/rust/dbghelp-rust/src/dbghelp/pe_module.rs";

    #[test]
    fn an_indexed_anonymous_struct_sized_as_its_first_member_is_flagged() {
        // dbghelp's pe_map_file, as it shipped: every section 8 bytes short, every SymInitialize
        // overran the heap block filling `mapped`.
        let (root, idx) = dbghelp_tree("bad", PE_MAP_FILE_C, IMAGE_PRIVATE_H);
        let got = scan(PE_MAP_FILE_RS, Path::new(PE_RS_PATH), &idx, &root);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("Rust sizes IMAGE_SECTION_HEADER where the C")
                && got[0]
                    .ends_with("sizes the anonymous struct { IMAGE_SECTION_HEADER shdr; ... }"),
            "{got:?}"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_base_struct_with_no_body_in_reach_is_not_judged_by_a_namesake_field() {
        // msi's marshal_record (batch 276b): `sizeof(ret->fields[0])` with `ret` a
        // `struct wire_record *` -- defined in winemsi.idl, so no body the rule can read. The
        // old fallback took the first `fields` declared ANYWHERE: msipriv.h's
        // `MSIFIELD fields[1]` in MSIRECORD, and flagged a correct size_of::<wire_field>().
        let h = "typedef struct tagMSIFIELD\n{\n    UINT type;\n    union\n    {\n        INT iVal;\n        LPWSTR szwVal;\n        IStream *stream;\n    } u;\n    int len;\n} MSIFIELD;\n\ntypedef struct tagMSIRECORD\n{\n    MSIOBJECTHDR hdr;\n    UINT count;\n    UINT64 cookie;\n    MSIFIELD fields[1];\n} MSIRECORD;\n";
        let c = "#include \"image_private.h\"\nstruct wire_record *marshal_record(MSIHANDLE handle)\n{\n    struct wire_record *ret;\n    ret = midl_user_allocate(sizeof(*ret) + rec->count * sizeof(ret->fields[0]));\n    return ret;\n}\n";
        let rs = "unsafe extern \"C\" fn marshal_record(handle: MSIHANDLE) -> *mut wire_record {\n    let mut ret: *mut wire_record;\n    ret = midl_user_allocate(size_of::<wire_record>() + n * core::mem::size_of::<wire_field>()) as *mut wire_record;\n    let f = (*rec).fields.as_ptr() as *const MSIFIELD;\n    ret\n}\n";
        let (root, idx) = dbghelp_tree("nobody", c, h);
        let got = scan(rs, Path::new(PE_RS_PATH), &idx, &root);
        let _ = std::fs::remove_dir_all(&root);
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn the_fixed_section_array_and_another_member_pass() {
        let (root, idx) = dbghelp_tree("good", PE_MAP_FILE_C, IMAGE_PRIVATE_H);
        let p = Path::new(PE_RS_PATH);
        let fixed = PE_MAP_FILE_RS.replace(
            "IMAGE_SECTION_HEADER>",
            "image_file_map__bindgen_ty_1_pe_file_map__bindgen_ty_1>",
        );
        assert!(scan(&fixed, p, &idx, &root).is_empty());
        // Sizing a type that is not the struct's first member is not this swap.
        let other = PE_MAP_FILE_RS.replace("IMAGE_SECTION_HEADER>", "IMAGE_NT_HEADERS>");
        assert!(scan(&other, p, &idx, &root).is_empty());
        let nolint =
            PE_MAP_FILE_RS.replace("-> BOOL {", "-> BOOL { // nolint: sizeof-vs-c (checked)");
        assert!(scan(&nolint, p, &idx, &root).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_named_wrapper_sized_as_its_first_member_is_flagged_without_a_cast() {
        // No `as *mut CertificateChain` anywhere in the Rust: the first-member relation found in
        // the header is the evidence.
        let h = "typedef struct _CertificateChain\n{\n    CERT_CHAIN_CONTEXT context;\n    HCERTSTORE world;\n    LONG ref;\n} CertificateChain;\n";
        let c = "#include \"image_private.h\"\nstatic void *CRYPT_NewChain(void)\n{\n    return CryptMemAlloc(sizeof(CertificateChain));\n}\n";
        let (root, idx) = dbghelp_tree("named", c, h);
        let p = Path::new(PE_RS_PATH);
        let bad = "unsafe extern \"C\" fn CRYPT_NewChain() -> *mut c_void {\n    CryptMemAlloc(size_of::<CERT_CHAIN_CONTEXT>() as ULONG)\n}\n";
        let got = scan(bad, p, &idx, &root);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].ends_with(
                "sizes CertificateChain (whose first member is CERT_CHAIN_CONTEXT context)"
            ),
            "{got:?}"
        );
        // A scalar first member never decides a swap.
        let h2 = "typedef struct _Blob\n{\n    DWORD cbSize;\n    BYTE data[16];\n} Blob;\n";
        let c2 = "#include \"image_private.h\"\nstatic void *NewBlob(void)\n{\n    return malloc(sizeof(Blob));\n}\n";
        let (root2, idx2) = dbghelp_tree("scalar", c2, h2);
        let r2 = "unsafe extern \"C\" fn NewBlob() -> *mut c_void {\n    malloc(size_of::<DWORD>())\n}\n";
        assert!(scan(r2, p, &idx2, &root2).is_empty());
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(root2);
    }

    #[test]
    fn an_indexed_char_array_is_not_a_struct() {
        // usrmgr's InitUserGroupsList: `sizeof(szStr[0])` of a TCHAR array resolves to TCHAR, a
        // scalar, and must not pair with the Rust's sizings of `sizeof(column)`'s type.
        let c = "static VOID InitUserGroupsList(HWND hwndDlg)\n{\n    LV_COLUMN column;\n    TCHAR szStr[32];\n    LV_ITEM lvi;\n    memset(&column, 0x00, sizeof(column));\n    LoadString(hApplet, IDS_NAME, szStr, sizeof(szStr) / sizeof(szStr[0]));\n    LoadString(hApplet, IDS_DESCRIPTION, szStr, sizeof(szStr) / sizeof(szStr[0]));\n    memset(&lvi, 0x00, sizeof(lvi));\n}\n";
        let r = "unsafe fn InitUserGroupsList(hwndDlg: HWND) {\n    let mut column: LV_COLUMN = core::mem::zeroed();\n    let mut szStr: [TCHAR; 32] = [0; 32];\n    memset(addr_of_mut!(column) as *mut c_void, 0, size_of::<LV_COLUMN>());\n    LoadString(hApplet, IDS_NAME, addr_of_mut!(szStr) as *mut TCHAR, 32);\n    memset(addr_of_mut!(lvi) as *mut c_void, 0, size_of::<LV_ITEM>());\n}\n";
        let p = Path::new("sdk/lib/rust/usrmgr-rust/src/usrmgr/userprops.rs");
        let file = crate::SourceFile::new(PathBuf::from("dll/cpl/usrmgr/userprops.c"), c.into());
        let idx = twins::CIndex::from_files([&file]);
        assert!(scan(r, p, &idx, nowhere()).is_empty());
        // The same body is checked: a real struct swap in it is still caught.
        let swapped = c.replace("TCHAR szStr[32]", "LVITEMW szStr[32]");
        let r2 = r
            .replace("as *mut TCHAR", "as *mut LVITEMW")
            .replace("[TCHAR; 32]", "[LVITEMW; 32]");
        let file2 = crate::SourceFile::new(PathBuf::from("dll/cpl/usrmgr/userprops.c"), swapped);
        assert_eq!(
            scan(&r2, p, &twins::CIndex::from_files([&file2]), nowhere()).len(),
            1
        );
    }
}
