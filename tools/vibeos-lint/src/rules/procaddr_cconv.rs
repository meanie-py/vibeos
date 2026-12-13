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
}

/// Line numbers of statements that call `GetProcAddress(` and name an `extern "C" fn` type.
/// A statement runs from the previous `;`, `{` or `}` to the next `;`, which is enough for the
/// shapes translations produce (`let f: Option<extern "C" fn..> = transmute(GetProcAddress(..))`,
/// `GetProcAddress(..).map(|f| transmute::<_, extern "C" fn..>(f))`).
fn cdecl_lookups(text: &str) -> Vec<usize> {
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
        if !stmt.contains("extern \"C\" fn") || stmt.contains("nolint: procaddr-cdecl") {
            continue;
        }
        let line = before.bytes().filter(|&b| b == b'\n').count() + 1;
        if out.last() != Some(&line) {
            out.push(line);
        }
    }
    out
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
    fn map_transmute_shape_is_found() {
        let text = "\
    let v: Option<unsafe extern \"C\" fn() -> *const c_char> = GetProcAddress(\n\
        h, n,\n\
    ).map(|f| core::mem::transmute::<_, unsafe extern \"C\" fn() -> *const c_char>(f));\n";
        assert_eq!(cdecl_lookups(text), vec![1]);
    }
}
