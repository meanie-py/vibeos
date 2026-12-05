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
//! `// nolint: sizeof-vs-c (why)` on the function's `fn` line suppresses.
use crate::{twins, Corpus, Rule};
use rayon::prelude::*;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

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
                scan(&f.text, &f.path, index)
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
/// `sizeof(name)` with nothing else inside: an object, or a type.
static C_SIZEOF_BARE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bsizeof\s*\(\s*([A-Za-z_]\w*)\s*\)").unwrap());

/// What a C declaration of `name` says it is: `(type, stars)` for `T *name`, `T **name`,
/// `T name`. Every declaration found in `texts` must agree, or the answer is None.
fn declared(name: &str, texts: &[&str]) -> Option<(String, usize)> {
    declared_with(name, texts, r"[;=,)\[]|$")
}

/// A struct field's declaration: a statement ending in `;` (or an array), never a parameter.
fn declared_field(name: &str, file: &str) -> Option<(String, usize)> {
    declared_with(name, &[file], r";|\[")
}

fn declared_with(name: &str, texts: &[&str], end: &str) -> Option<(String, usize)> {
    let pat = format!(
        r"(?:^|[;{{}}(,]|\bconst|\bstruct|\bunion|\benum|\bstatic)\s*(?:const\s+)?(?:struct\s+|union\s+)?([A-Za-z_]\w*)\s*((?:\*\s*(?:const\s*)?)*)\b{}\s*(?:{end})",
        regex::escape(name)
    );
    let re = Regex::new(&pat).unwrap();
    let mut found: Option<(String, usize)> = None;
    for t in texts {
        for c in re.captures_iter(t) {
            let ty = c[1].to_owned();
            if matches!(ty.as_str(), "return" | "sizeof" | "else" | "case" | "goto") {
                continue;
            }
            let d = (norm(&ty), c[2].matches('*').count());
            match &found {
                None => found = Some(d),
                Some(f) if *f == d => {}
                Some(_) => return None,
            }
        }
    }
    found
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
    // Walk back to the `{` this `}` closes.
    let mut depth = 0usize;
    for (i, ch) in file[..=at].char_indices().rev() {
        match ch {
            '}' => depth += 1,
            '{' => {
                depth -= 1;
                if depth == 0 {
                    return file.get(i..=at);
                }
            }
            _ => {}
        }
    }
    None
}

/// The type `*expr` has. A plain name comes from its declaration in the function. For a chain
/// `a->b.f`, each step is followed through the struct its type names: the base's declared
/// type, then the field's declaration inside THAT struct's body. Searching the whole file
/// instead meets every other field of the same name (msxml3 has `BSTR *pool;` in struct
/// bstrpool and `struct bstrpool pool;` in saxlocator). One star comes off for the `*`.
fn deref_type(expr: &str, c_params: &str, c_body: &str, file: &str) -> Option<(String, usize)> {
    let parts: Vec<&str> = expr.split(|c| c == '.' || c == '>').map(|p| p.trim_end_matches('-').trim()).filter(|p| !p.is_empty()).collect();
    let (mut ty, mut stars) = declared(parts[0], &[c_params, c_body])?;
    for field in &parts[1..] {
        let found = match struct_body(&ty, file) {
            Some(body) => declared_field(field, body),
            None => declared_field(field, file),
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
            && n.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            && is_scalar(n) =>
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
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "usize", "isize", "f32", "f64", "bool",
    "c_char", "c_uchar", "c_schar", "c_short", "c_ushort", "c_int", "c_uint", "c_long",
    "c_ulong", "c_longlong", "c_ulonglong", "c_void", "char", "wchar_t", "time_t", "size_t",
    "CHAR", "UCHAR", "BYTE", "BOOLEAN", "WCHAR", "WORD", "USHORT", "SHORT", "ULONG", "LONG",
    "DWORD", "UINT", "INT", "BOOL", "NTSTATUS", "HRESULT", "ACCESS_MASK", "ULONGLONG",
    "LONGLONG", "ULONG64", "LONG64", "DWORD64", "DWORDLONG", "ULONG_PTR", "LONG_PTR",
    "DWORD_PTR", "UINT_PTR", "INT_PTR", "SIZE_T", "SSIZE_T", "ACPI_INTEGER", "PVOID", "LPVOID",
    "HANDLE", "PSTR", "LPSTR", "PCSTR", "LPCSTR", "PCHAR", "PWSTR", "LPWSTR", "PCWSTR",
    "LPCWSTR", "PWCHAR", "BSTR", "LPITEMIDLIST", "HFONT", "HWND", "HKEY", "HMODULE",
    "HINSTANCE", "HDC", "HBITMAP", "HICON", "HMENU", "PUCHAR", "PULONG", "LPDWORD", "LPBYTE",
    "PBYTE", "FLOAT", "DOUBLE",
];

fn is_scalar(name: &str) -> bool {
    SCALARS.contains(&name)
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
fn is_variable(name: &str, rust_params: &str, rust_body: &str, c_params: &str, c_body: &str) -> bool {
    let n = regex::escape(name);
    let rust = Regex::new(&format!(r"\blet\s+(?:mut\s+)?{n}\b|(?:^|[,(])\s*(?:mut\s+)?{n}\s*:")).unwrap();
    let c = Regex::new(&format!(r"[\w*]\s*\*?\s*\b{n}\s*(?:[;=,)\[]|$)")).unwrap();
    rust.is_match(rust_body) || rust.is_match(rust_params) || c.is_match(c_params) || c.is_match(c_body)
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
    let missing: Vec<&str> = cw.iter().filter(|(k, v)| **v > rw.get(*k).copied().unwrap_or(0)).map(|(k, _)| *k).collect();
    let extra: Vec<&str> = rw.iter().filter(|(k, v)| **v > cw.get(*k).copied().unwrap_or(0)).map(|(k, _)| *k).collect();
    if missing.is_empty() || extra.is_empty() || !missing.iter().any(|m| anchors.iter().any(|a| a.2 == *m)) {
        return None;
    }
    let d = |a: &BTreeMap<&str, usize>, b: &BTreeMap<&str, usize>, ks: &[&str]| -> usize {
        ks.iter().map(|k| a[k] - b.get(k).copied().unwrap_or(0)).sum()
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

fn scan(text: &str, path: &std::path::Path, index: &twins::CIndex) -> Vec<String> {
    let blank = twins::blank_rust(text);
    let newlines: Vec<_> = blank.match_indices('\n').map(|(at, _)| at).collect();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for fun in twins::rust_functions(&blank, path) {
        if !fun.body.contains("size_of::<") {
            continue;
        }
        let twins_here: Vec<_> =
            index.get(&fun.name).iter().filter(|t| twins::same_module(path, t)).collect();
        let [twin] = twins_here.as_slice() else {
            continue; // no twin, or an ambiguous one: say nothing
        };
        let rust = counts(&RUST_SIZEOF, &fun.body);
        let c_body = twins::blank_c(&twin.body);
        let mut c = counts(&C_SIZEOF, &c_body);
        let file = index.file_text(&twin.path).unwrap_or("");
        // Each `sizeof(*expr)`: resolved, or None when no single declaration says what it is.
        let derefs: Vec<(String, Option<(String, usize)>)> = C_SIZEOF_DEREF
            .captures_iter(&c_body)
            .map(|m| {
                let expr: String = m[1].split_whitespace().collect();
                let ty = deref_type(&expr, &twin.params, &c_body, file);
                (expr, ty)
            })
            .collect();
        for (_, ty) in &derefs {
            if let Some((name, 0)) = ty {
                if width(name, 0).is_none() {
                    *c.entry(name.clone()).or_insert(0) += 1; // a struct: the swap check below
                }
            }
        }
        if let Some(found) = width_swap(&fun.body, &rust, &c_body, &twin.params, &derefs) {
            let line = newlines.partition_point(|&nl| nl < fun.body_start) + 1;
            let fn_line = (1..=line).rev().find(|&l| lines.get(l - 1).is_some_and(|s| s.contains("fn ")));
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
        let missing: Vec<&String> = c
            .iter()
            .filter(|(k, v)| **v > rust.get(*k).copied().unwrap_or(0))
            .map(|(k, _)| k)
            .filter(|k| !is_scalar(k))
            .filter(|k| used_as_type(&fun.body, k))
            .filter(|k| !is_variable(k, &fun.params, &fun.body, &twin.params, &twin.body))
            .collect();
        if extra.is_empty() || missing.is_empty() {
            continue;
        }
        // A swap is one-for-one: as many extra sizings of the Rust's types as missing ones of
        // the C's. Unequal deltas are restructured code (a memset become a struct literal, a
        // size computed in a helper), which is not this bug.
        let delta = |m: &BTreeMap<String, usize>, o: &BTreeMap<String, usize>, ks: &[&String]| -> usize {
            ks.iter().map(|k| m[*k] - o.get(*k).copied().unwrap_or(0)).sum()
        };
        if delta(&rust, &c, &extra) != delta(&c, &rust, &missing) {
            continue;
        }
        let line = newlines.partition_point(|&nl| nl < fun.body_start) + 1;
        let fn_line = (1..=line).rev().find(|&l| lines.get(l - 1).is_some_and(|s| s.contains("fn ")));
        if fn_line.is_some_and(|l| lines.get(l - 1).is_some_and(|s| NOLINT.is_match(s))) {
            continue;
        }
        let join = |v: &[&String]| v.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ");
        out.push(format!(
            "{}: sizeof-vs-c {}: Rust sizes {} where the C ({}:{}) sizes {}",
            fn_line.unwrap_or(line),
            fun.name,
            join(&extra),
            twin.path.display(),
            twin.line,
            join(&missing)
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn index(c: &str) -> twins::CIndex {
        let file = crate::SourceFile::new(std::path::PathBuf::from("dll/win32/crypt32/chain.c"), c.into());
        twins::CIndex::from_files([&file])
    }

    const C: &str = "static CertificateChain *CRYPT_CopyChainToElement(CertificateChain *chain)\n{\n    CertificateChain *copy = CryptMemAlloc(sizeof(CertificateChain));\n    copy->context.cbSize = sizeof(CERT_CHAIN_CONTEXT);\n    return copy;\n}\n";

    #[test]
    fn the_wrong_struct_sized_is_flagged() {
        let rust = "unsafe extern \"C\" fn CRYPT_CopyChainToElement(chain: *mut CertificateChain) -> *mut CertificateChain {\n    let copy = CryptMemAlloc(size_of::<CERT_CHAIN_CONTEXT>() as ULONG) as *mut CertificateChain;\n    (*copy).context.cbSize = size_of::<CERT_CHAIN_CONTEXT>() as DWORD;\n    copy\n}\n";
        let got = scan(rust, Path::new("sdk/lib/rust/crypt32-rust/src/crypt32/chain.rs"), &index(C));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("sizes CERT_CHAIN_CONTEXT where the C") && got[0].ends_with("sizes CertificateChain"));
    }

    const POOL_C: &str = "struct bstrpool\n{\n    BSTR *pool;\n    unsigned int index;\n    unsigned int len;\n};\n\nstatic BOOL bstr_pool_insert(struct bstrpool *pool, BSTR pool_entry)\n{\n    if (!pool->pool)\n    {\n        pool->pool = malloc(16 * sizeof(*pool->pool));\n        return TRUE;\n    }\n    BSTR *new_pool = realloc(pool->pool, pool->len * 2 * sizeof(*new_pool));\n    return new_pool != NULL;\n}\n";

    fn pool_index() -> twins::CIndex {
        let file = crate::SourceFile::new(std::path::PathBuf::from("dll/win32/msxml3/saxreader.c"), POOL_C.into());
        twins::CIndex::from_files([&file])
    }

    #[test]
    fn a_pointer_deref_sized_as_a_char_is_flagged() {
        // msxml3's bstr_pool_insert, as it shipped: 16 pointers' worth sized as 16 OLECHARs.
        let rust = "unsafe extern \"C\" fn bstr_pool_insert(pool: *mut bstrpool, pool_entry: BSTR) -> BOOL {\n    (*pool).pool = malloc(16 * size_of::<OLECHAR>()) as *mut BSTR;\n    let new_pool = realloc((*pool).pool as _, ((*pool).len * 2) as usize * size_of::<OLECHAR>()) as *mut BSTR;\n    1\n}\n";
        let p = Path::new("sdk/lib/rust/msxml3-rust/src/msxml3/saxreader.rs");
        let got = scan(rust, p, &pool_index());
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("OLECHAR (width 2)") && got[0].contains("*pool->pool (BSTR, width ptr)"), "{got:?}");
    }

    #[test]
    fn the_fixed_pool_and_a_same_width_spelling_pass() {
        let p = Path::new("sdk/lib/rust/msxml3-rust/src/msxml3/saxreader.rs");
        let fixed = "unsafe extern \"C\" fn bstr_pool_insert(pool: *mut bstrpool, pool_entry: BSTR) -> BOOL {\n    (*pool).pool = malloc(16 * size_of::<BSTR>()) as *mut BSTR;\n    let new_pool = realloc((*pool).pool as _, ((*pool).len * 2) as usize * size_of::<BSTR>()) as *mut BSTR;\n    1\n}\n";
        assert!(scan(fixed, p, &pool_index()).is_empty());
        // Another spelling of the same width is not a swap: `*pool->pool` as usize.
        let usize_spelling = fixed.replace("size_of::<BSTR>", "size_of::<usize>");
        assert!(scan(&usize_spelling, p, &pool_index()).is_empty());
        // `sizeof(*buf)` of a WCHAR buffer spelled u16 in Rust: same width.
        let c = "static void f(WCHAR *buf, DWORD n)\n{\n    memset(buf, 0, n * sizeof(*buf));\n}\n";
        let r = "fn f(buf: *mut WCHAR, n: DWORD) {\n    memset(buf as _, 0, n as usize * size_of::<u16>());\n}\n";
        assert!(scan(r, p, &index(c)).is_empty());
    }

    #[test]
    fn the_right_struct_and_a_resolved_sizeof_var_pass() {
        let rust = "unsafe extern \"C\" fn CRYPT_CopyChainToElement(chain: *mut CertificateChain) -> *mut CertificateChain {\n    let copy = CryptMemAlloc(size_of::<CertificateChain>() as ULONG) as *mut CertificateChain;\n    (*copy).context.cbSize = size_of::<_CERT_CHAIN_CONTEXT>() as DWORD;\n    copy\n}\n";
        let p = Path::new("sdk/lib/rust/crypt32-rust/src/crypt32/chain.rs");
        assert!(scan(rust, p, &index(C)).is_empty());
        // `sizeof(*info)` in the C is the variable's type in the Rust: not a swap.
        let c2 = "static BOOL f(LPSTR *info)\n{\n    DWORD n = sizeof(*info) + sizeof(dataLen);\n    return n;\n}\n";
        let r2 = "fn f(info: *mut LPSTR) -> BOOL {\n    let n = size_of::<LPSTR>() + size_of::<DWORD>();\n    n\n}\n";
        assert!(scan(r2, p, &index(c2)).is_empty());
        let nolint = "unsafe extern \"C\" fn CRYPT_CopyChainToElement(chain: *mut CertificateChain) -> *mut CertificateChain { // nolint: sizeof-vs-c (checked)\n    let copy = CryptMemAlloc(size_of::<CERT_CHAIN_CONTEXT>() as ULONG) as *mut CertificateChain;\n    copy\n}\n";
        assert!(scan(nolint, p, &index(C)).is_empty());
    }
}
