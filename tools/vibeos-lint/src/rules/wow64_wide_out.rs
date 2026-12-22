//! A win32k syscall that writes pointer-sized results through a 32-bit caller's pointer.
//!
//! wow64gen gives a syscall a flat thunk unless `tools/wow64gen/*win32k.txt` names it: each
//! 32-bit argument is widened and passed on, pointers included. That is right for a pointer to
//! RECT or DWORD. It is wrong for a pointer to HANDLE, SIZE_T or ULONG_PTR: win32k is 64-bit,
//! so it writes 8 bytes per element into the program's 4-byte slots and overruns them.
//! NtUserBuildHimcList (an HIMC array) and NtGdiGetFontFileInfo (a SIZE_T) shipped that way.
//!
//! The rule reads the parameter types of win32k-rust's own implementations. It cannot see a
//! slot typed as an integer (NtUserMessageCall's ResultInfo, which is hand-marshalled).
use crate::{Corpus, Rule, SourceSet};
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub struct Wow64WideOut;

const TABLE: &str = "sdk/lib/rust/wow64-rust/src/wow64/gen/wow64_win32k_thunks.rs";
const WIN32K: &str = "sdk/lib/rust/win32k-rust/src";
const INPUTS: &[SourceSet] = &[
    SourceSet::tree("wow64-win32k-table", &["sdk/lib/rust/wow64-rust/src/wow64/gen"], &["rs"], &[]).with_inputs(),
    SourceSet::tree("win32k-syscalls", &[WIN32K], &["rs"], &[]).with_inputs(),
];

fn flat_thunks(table: &str) -> BTreeSet<&str> {
    table
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("WOW64_THUNK_ENTRY { Name: c\"")?.split_once('"'))
        .filter(|(_, rest)| rest.contains("Thunk: Some("))
        .map(|(name, _)| name)
        .collect()
}

/// A parameter type that points at pointer-sized data.
fn is_wide(ty: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^(?:\*mut (?:\*(?:mut|const) .+|(?:[\w]+::)*(?:HANDLE|PVOID|LPVOID|ULONG_PTR|UINT_PTR|LONG_PTR|INT_PTR|DWORD_PTR|SIZE_T|SSIZE_T|usize|isize|LRESULT|WPARAM|LPARAM|HWND|HDC|HMENU|HICON|HCURSOR|HBITMAP|HBRUSH|HFONT|HPALETTE|HRGN|HGDIOBJ|HKL|HIMC|HMONITOR|HDESK|HWINSTA|HHOOK|HACCEL|HUMPD|PGLYPHPOS|PWND|PMENU))|P(?:HANDLE|ULONG_PTR|UINT_PTR|LONG_PTR|INT_PTR|DWORD_PTR|SIZE_T|HWND|HKL)|LPHANDLE)$",
        )
        .unwrap()
    })
    .is_match(ty)
}

/// `(syscall, parameter, type)` for each wide parameter of a flat-thunked implementation.
fn wide_params<'a>(source: &'a str, flat: &BTreeSet<&str>) -> Vec<(&'a str, String, String)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"(?s)extern "(?:system|C)" fn (Nt(?:User|Gdi)\w+)\s*\(([^{;]*?)\)\s*(?:->[^{;]*)?\{"#).unwrap()
    });
    let mut out = Vec::new();
    for c in re.captures_iter(source) {
        let name = c.get(1).unwrap().as_str();
        if !flat.contains(name) {
            continue;
        }
        for param in c[2].split(',') {
            let Some((p, ty)) = param.split_once(':') else { continue };
            let ty = ty.split_whitespace().collect::<Vec<_>>().join(" ");
            if is_wide(&ty) {
                out.push((name, p.trim().to_string(), ty));
            }
        }
    }
    out
}

impl Rule for Wow64WideOut {
    fn needs_workspace_rust(&self) -> bool {
        false
    }
    fn source_sets(&self) -> &'static [SourceSet] {
        INPUTS
    }
    fn name(&self) -> &'static str {
        "scan_wow64_wide_out"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        let table = corpus
            .sources("wow64-win32k-table")
            .find(|f| f.path == std::path::Path::new(TABLE))
            .ok_or("scan_wow64_wide_out: the win32k thunk table is missing")?;
        let flat = flat_thunks(&table.text);
        let sources: Vec<_> = corpus.sources("win32k-syscalls").map(|f| &f.text).collect();
        // Nothing to compare is a moved tree or a changed generator, not a clean bill.
        if flat.is_empty() || sources.is_empty() {
            return Err("scan_wow64_wide_out: no flat thunks, or no win32k sources, to read".into());
        }
        let found: BTreeSet<String> = sources
            .iter()
            .flat_map(|t| wide_params(t, &flat))
            .map(|(name, p, ty)| {
                format!("{name}: `{p}: {ty}` is pointer-sized data behind a flat WoW64 thunk; marshal it (tools/wow64gen/manual-win32k.txt)")
            })
            .collect();
        Ok(found.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE_TEXT: &str = "    WOW64_THUNK_ENTRY { Name: c\"NtUserFlat\".as_ptr(), Thunk: Some(wow64_thunk_NtUserFlat), Slots: 2 },\n\
                              \x20   WOW64_THUNK_ENTRY { Name: c\"NtUserManual\".as_ptr(), Thunk: None, Slots: 2 },\n";

    #[test]
    fn a_wide_slot_behind_a_flat_thunk_is_found_and_a_marshalled_one_is_not() {
        let flat = flat_thunks(TABLE_TEXT);
        let src = "pub unsafe extern \"system\" fn NtUserFlat(\n    n: DWORD,\n    list: *mut HIMC,\n    size: PSIZE_T,\n) -> NTSTATUS {\n}\n\
                   pub unsafe extern \"system\" fn NtUserManual(list: *mut HIMC) -> NTSTATUS {}\n";
        let got: Vec<_> = wide_params(src, &flat).into_iter().map(|(n, p, _)| (n, p)).collect();
        assert_eq!(got, [("NtUserFlat", "list".to_string()), ("NtUserFlat", "size".to_string())]);
    }

    #[test]
    fn pointers_to_same_width_data_and_plain_handles_pass() {
        for ty in ["*mut RECT", "PDWORD", "*mut POINTL", "HWND", "PVOID", "*mut c_void", "PULONGLONG", "*const HWND"] {
            assert!(!is_wide(ty), "{ty}");
        }
        for ty in ["*mut *mut c_void", "*mut HWND", "PHANDLE", "*mut core::primitive::usize"] {
            assert!(is_wide(ty), "{ty}");
        }
    }
}
