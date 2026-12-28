//! A `GetProcAddress` result typed as an `extern "C"` function.
//!
//! Almost everything a Windows program looks up by name is WINAPI/NTAPI: stdcall on i386,
//! where the callee pops its arguments. Called through an `extern "C"` pointer, the caller
//! adjusts the stack a second time, so ESP comes back short by the argument bytes after every
//! call. amd64 and arm64 have one convention, so it only shows on i386 and under WoW64:
//! udmihelp's `GetSystemFirmwareTable` left dxdiag's System page blank on the i386 kernel and
//! made 32-bit dxdiag return to address 0 under WoW64. Translate the C's WINAPI as
//! `extern "system"`. A lookup that really is cdecl (FDI's DIAMONDAPI, `wine_get_version`)
//! says so with `// nolint: procaddr-cdecl` on one of the statement's lines.
use crate::{Corpus, Rule};

pub struct ProcAddrCconv;
impl Rule for ProcAddrCconv {
    fn name(&self) -> &'static str {
        "scan_procaddr_cconv"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for file in corpus.rust_files() {
            let path = file.path.display().to_string();
            for line in cdecl_lookups(&file.text) {
                out.push(format!(
                    "{path}:{line}: GetProcAddress result typed `extern \"C\" fn`; a WINAPI/NTAPI \
                     export is stdcall on i386 and this unbalances the stack there: use \
                     `extern \"system\"` (or `// nolint: procaddr-cdecl` if the export is cdecl)"
                ));
            }
        }
        Ok(out)
    }
    fn one_rust_file(&self) -> bool {
        true
    }
}

const CDECL: &str = "extern \"C\" fn";
const WAIVER: &str = "nolint: procaddr-cdecl";

/// Line numbers of statements that call `GetProcAddress(` and give the result an `extern "C"`
/// type. The type is found three ways: written in the statement itself; through a
/// `type X = Option<extern "C" fn..>` alias in the same file (C2Rust's shape for a C typedef'd
/// function pointer); or on the declaration of the assignment's target, as in
/// `static mut pX: Option<extern "C" fn..> = None;` ... `pX = transmute(GetProcAddress(..));`,
/// the shape every file-scope `static HRESULT (WINAPI *pX)(...)` translates to (Wine's fusion
/// suite crashed on i386 through one). Aliases and declarations in other files are not seen.
/// The waiver may sit on the call, the declaration or the alias.
/// A statement runs from the previous `;`, `{` or `}` to the next `;`, which is enough for the
/// shapes translations produce (`let f: Option<extern "C" fn..> = transmute(GetProcAddress(..))`,
/// `GetProcAddress(..).map(|f| transmute::<_, extern "C" fn..>(f))`).
fn cdecl_lookups(text: &str) -> Vec<usize> {
    let aliases = cdecl_aliases(text);
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find("GetProcAddress(") {
        let at = from + i;
        from = at + 1;
        let before = &text[..at];
        // `sw_GetProcAddress(` and the like are other functions.
        if before
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        // A declaration (`fn GetProcAddress(`) or a comment is not a call.
        let line_start = before.rfind('\n').map_or(0, |n| n + 1);
        let head = &text[line_start..at];
        if head.trim_end().ends_with("fn") || head.contains("//") {
            continue;
        }
        let start = before.rfind([';', '{', '}']).map_or(0, |n| n + 1);
        let end = text[at..].find(';').map_or(text.len(), |n| at + n);
        let stmt = &text[start..end];
        if stmt.contains(WAIVER) {
            continue;
        }
        let cdecl = stmt.contains(CDECL)
            || aliases.iter().any(|a| has_word(stmt, a))
            || assigned_name(stmt).is_some_and(|n| declared_cdecl(text, n, &aliases));
        if !cdecl {
            continue;
        }
        let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
        if out.last() != Some(&line) {
            out.push(line);
        }
    }
    out
}

/// `X` as a whole word, not inside a longer identifier.
fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(ident)
            && !text[i + word.len()..].chars().next().is_some_and(ident)
    })
}

/// A type from just after its `:` (or `=`) to where it ends: a `;`, `=`, `,`, `)` or `}` at
/// bracket depth 0. `->` is not a closing angle bracket.
fn type_extent(text: &str) -> &str {
    let mut depth = 0i32;
    let mut prev = ' ';
    for (i, c) in text.char_indices() {
        match c {
            '(' | '<' | '[' => depth += 1,
            '>' if prev == '-' => {}
            ')' | '>' | ']' if depth > 0 => depth -= 1,
            ';' | '=' | ',' | ')' | '}' if depth == 0 => return &text[..i],
            _ => {}
        }
        prev = c;
    }
    text
}

/// The line `at` sits on.
fn line_of(text: &str, at: usize) -> &str {
    let start = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
    &text[start..end]
}

/// Names of `type X = ...extern "C" fn...;` aliases in the file that carry no waiver.
fn cdecl_aliases(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for (i, _) in text.match_indices("type ") {
        if text[..i]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        let rest = &text[i + 5..];
        let name_len = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let name = &rest[..name_len];
        let after = rest[name_len..].trim_start();
        let Some(rhs) = after.strip_prefix('=') else {
            continue;
        };
        let body = &rhs[..rhs.find(';').unwrap_or(rhs.len())];
        if !name.is_empty() && body.contains(CDECL) && !line_of(text, i).contains(WAIVER) {
            out.push(name);
        }
    }
    out
}

/// The target of `<place> = ...`: the last identifier of the place (`pX`, `self.pX`,
/// `(*p).pX`), or of an untyped `let [mut] x`. None for a typed `let` (its type is in the
/// statement already) or a statement that is not an assignment.
fn assigned_name(stmt: &str) -> Option<&str> {
    let bytes = stmt.as_bytes();
    let eq = (0..bytes.len()).find(|&i| {
        bytes[i] == b'='
            && !matches!(bytes.get(i + 1), Some(b'=' | b'>'))
            && !matches!(
                i.checked_sub(1).map(|j| bytes[j]),
                Some(b'=' | b'!' | b'<' | b'>')
            )
    })?;
    let place = stmt[..eq].trim_end();
    if place.contains("GetProcAddress") || place.contains(':') && place.contains("let ") {
        return None;
    }
    let tail = place
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map_or(place, |n| &place[n + 1..]);
    (!tail.is_empty() && !tail.starts_with(|c: char| c.is_ascii_digit())).then_some(tail)
}

/// Whether `name` is declared in the file (`static [mut] name:`, a field `[pub] name:`,
/// `let [mut] name:`) with an `extern "C" fn` type, directly or through an alias, and no waiver.
fn declared_cdecl(text: &str, name: &str, aliases: &[&str]) -> bool {
    const LEAD: [&str; 6] = ["pub", "pub(crate)", "pub(super)", "static", "mut", "let"];
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(i, _)| {
        if text[..i].chars().next_back().is_some_and(ident) {
            return false;
        }
        let rest = &text[i + name.len()..];
        let Some(ty) = rest.trim_start().strip_prefix(':') else {
            return false;
        };
        if ty.starts_with(':') {
            return false;
        }
        let line = line_of(text, i);
        let head = text[..i]
            .rfind('\n')
            .map_or(&text[..i], |n| &text[n + 1..i]);
        if !head.split_whitespace().all(|w| LEAD.contains(&w)) || line.contains(WAIVER) {
            return false;
        }
        let ty = type_extent(ty);
        ty.contains(CDECL) || aliases.iter().any(|a| has_word(ty, a))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_udmihelp_shape_is_found() {
        // Verbatim shape of udmihelp-rust's InitializeAPI before the fix.
        let text = "\
    pGetSystemFirmwareTable = core::mem::transmute::<\n\
        *mut core::ffi::c_void,\n\
        Option<unsafe extern \"C\" fn(DWORD, DWORD, PVOID, DWORD) -> UINT>,\n\
    >(core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(\n\
        GetProcAddress(\n\
            hKernel as HINSTANCE,\n\
            b\"GetSystemFirmwareTable\\0\".as_ptr() as LPCSTR,\n\
        ),\n\
    ));\n";
        assert_eq!(cdecl_lookups(text), vec![5]);
    }

    #[test]
    fn system_waived_and_unrelated_pass() {
        let text = "\
fn a() {\n\
    let f: Option<unsafe extern \"system\" fn(PVOID)> = transmute(GetProcAddress(h, n));\n\
    let g: Option<unsafe extern \"C\" fn() -> *const c_char> = GetProcAddress(h, v) // nolint: procaddr-cdecl\n\
        .map(|f| transmute(f));\n\
    let p = GetProcAddress(h, n);\n\
}\n\
unsafe extern \"C\" fn unrelated() {}\n\
pub fn GetProcAddress(h: HMODULE, n: LPCSTR) -> FARPROC;\n\
pub unsafe extern \"C\" fn sw_GetProcAddress(name: LPCSTR) -> PROC {}\n";
        assert!(cdecl_lookups(text).is_empty(), "{:?}", cdecl_lookups(text));
    }

    #[test]
    fn the_fusion_static_shape_is_found() {
        // Verbatim shape of fusion-rust before its fix: the type is on the static.
        let text = "\
static mut pGetCORVersion: Option<unsafe extern \"C\" fn(LPWSTR, DWORD, *mut DWORD) -> HRESULT> =\n\
    None;\n\
fn init() {\n\
    pGetCORVersion = core::mem::transmute(GetProcAddress(\n\
        hmscoree as HINSTANCE,\n\
        b\"GetCORVersion\\0\".as_ptr() as *const i8,\n\
    ));\n\
}\n";
        assert_eq!(cdecl_lookups(text), vec![4]);
        let fixed = text.replace("extern \"C\"", "extern \"system\"");
        assert!(
            cdecl_lookups(&fixed).is_empty(),
            "{:?}",
            cdecl_lookups(&fixed)
        );
        let waived = text.replace("HRESULT> =", "HRESULT> = // nolint: procaddr-cdecl (cdecl)");
        assert!(
            cdecl_lookups(&waived).is_empty(),
            "{:?}",
            cdecl_lookups(&waived)
        );
    }

    #[test]
    fn fields_and_aliases_are_resolved() {
        let text = "\
pub type PFN_X = Option<unsafe extern \"C\" fn(HWND) -> BOOL>;\n\
pub type PFN_OK = Option<unsafe extern \"system\" fn(HWND) -> BOOL>;\n\
struct T {\n\
    pub pFoo: Option<unsafe extern \"C\" fn(DWORD) -> DWORD>,\n\
    pBar: PFN_OK,\n\
}\n\
fn f(t: *mut T) {\n\
    (*t).pFoo = transmute(GetProcAddress(h, n));\n\
    (*t).pBar = transmute(GetProcAddress(h, n));\n\
    let a: PFN_X = transmute(GetProcAddress(h, n));\n\
    let b = transmute::<_, PFN_X>(GetProcAddress(h, n));\n\
    let c = GetProcAddress(h, n);\n\
    if x == 1 { y = GetProcAddress(h, n); }\n\
}\n";
        assert_eq!(cdecl_lookups(text), vec![8, 10, 11]);
    }

    #[test]
    fn map_transmute_shape_is_found() {
        let text = "\
    let v: Option<unsafe extern \"C\" fn() -> *const c_char> = GetProcAddress(\n\
        h, n,\n\
    ).map(|f| core::mem::transmute::<_, unsafe extern \"C\" fn() -> *const c_char>(f));\n";
        assert_eq!(cdecl_lookups(text), vec![1]);
    }
}
