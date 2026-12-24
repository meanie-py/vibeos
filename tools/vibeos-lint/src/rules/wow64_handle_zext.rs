//! A 32-bit guest's handle widened by zero-extension in a WoW64 thunk.
//!
//! wow64-rust runs 64-bit and reads every guest argument as a 32-bit `ULONG`. A handle must
//! sign-extend (`as LONG as LONG_PTR as HANDLE`), as Windows' and Wine's thunks do, because
//! the special handles are negative: `HWND_MESSAGE` is -3, `HWND_TOPMOST` -1, the current
//! process -1. `x as ULONG_PTR as HWND` turns -3 into 0xFFFFFFFD, a handle that does not
//! exist. That shipped in NtUserCreateWindowEx (where the widen was `as ULONGLONG` into a
//! ULONGLONG prototype, which no type-based scan sees): win32k took HWND_MESSAGE for an owner
//! window and failed every 32-bit message-only window, so no 32-bit COM apartment started and
//! appstorm32's applets opened nothing (20261213-093810-lQJ0U1). This catches the typed
//! shape, which three more thunks had. Gated at zero.
//!
//! It also catches the field copy `M64.hbmpItem = (*M32).hbmpItem as ULONGLONG`, or
//! `hbmpItem: M32.hbmpItem as ULONGLONG` in a struct literal, by the field's name: both sides
//! are plain integers there. That turned HBMMENU_CALLBACK (-1) into 0xFFFFFFFF, so 32-bit
//! programs were never asked to draw their own menu bitmaps. A module handle (`hInstance`) is
//! an address and does zero-extend.
use crate::{Corpus, Rule};
use regex::Regex;
use std::sync::OnceLock;

pub struct Wow64HandleZext;
impl Rule for Wow64HandleZext {
    fn name(&self) -> &'static str {
        "scan_wow64_handle_zext"
    }
    fn run(&self, corpus: &Corpus) -> Result<Vec<String>, String> {
        Ok(corpus
            .rust_files()
            .filter(|f| {
                let p = f.path.to_string_lossy().replace('\\', "/");
                p.contains("sdk/lib/rust/wow64-rust/src/") && !p.contains("/target/")
            })
            .flat_map(|f| {
                scan_text(&f.text)
                    .into_iter()
                    .map(|(n, cast)| {
                        format!(
                            "{}:{n}: wow64-handle-zext `{cast}`: a guest handle zero-extends; \
                             sign-extend it (as LONG as LONG_PTR as ...)",
                            f.path.display()
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .collect())
    }
}
fn scan_text(text: &str) -> Vec<(usize, String)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(
            r"\bas\s+(?:ULONG_PTR|usize|SIZE_T|ULONG64|u64|ULONGLONG|DWORD_PTR|UINT_PTR)\s+as\s+(HANDLE|HWND|HMENU|HDC|HICON|HBITMAP|HGDIOBJ|HKL|HRGN|HBRUSH|HFONT|HPALETTE|HCURSOR|HMONITOR|HDESK|HWINSTA|HHOOK|HACCEL|HIMC|HKEY|HINSTANCE|HMODULE)\b",
        )
        .unwrap()
    });
    static FIELD: OnceLock<Regex> = OnceLock::new();
    let field = FIELD.get_or_init(|| {
        const NAME: &str = r"(h(?:[A-Z]|bm|br|cur|dc|font|icon|menu|pal|rgn|wnd)[A-Za-z0-9]*)";
        // `n.hFile as usize as ULONGLONG` stores a 64-bit handle of our own, so the pointer-sized
        // hop is a guest's only through a pointer or from a struct whose name ends in 32.
        Regex::new(&format!(
            r"\bh[A-Za-z0-9]*(?: = |: )(?:(?:\(\*\w+\)|\w*32)\.{NAME} as (?:(?:ULONG_PTR|usize) as )?|\w+\.{NAME} as )(?:ULONGLONG|ULONG64|u64)\b",
        ))
        .unwrap()
    });
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let code = line.split("//").next().unwrap_or("");
            let copied = field
                .captures_iter(code)
                .find(|c| {
                    let name = c.get(1).or(c.get(2)).map_or("", |m| m.as_str());
                    !matches!(name, "hInstance" | "hModule")
                })
                .and_then(|c| c.get(0));
            re.find(code).or(copied).map(|m| {
                (
                    i + 1,
                    m.as_str().split_whitespace().collect::<Vec<_>>().join(" "),
                )
            })
        })
        .filter(|(_, cast)| !cast.ends_with("HINSTANCE") && !cast.ends_with("HMODULE"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn _wow64_handle_zext_bad() {
        let text = "    let hParent: HANDLE = *a.offset(1 as isize) as ULONG_PTR as HANDLE;\n\
                    let w = x as usize as HWND;\n";
        assert_eq!(scan_text(text).len(), 2);
    }
    #[test]
    fn a_zero_extended_handle_field_is_found_by_its_name() {
        let text = "        M64.hbmpItem = (*M32).hbmpItem as ULONGLONG;\n\
                    C64.hbmMask = (*C32).hbmMask as ULONG_PTR as ULONGLONG;\n\
                    (*M64).hwnd = (*M32).hwnd as ULONGLONG; (*M64).message = (*M32).message;\n";
        assert_eq!(scan_text(text).len(), 3);
    }
    #[test]
    fn a_zero_extended_handle_field_of_a_struct_literal_is_found() {
        let text = "        hbmMask: C32.hbmMask as ULONGLONG,\n\
                    Self { hbmColor: (*C32).hbmColor as u64, x: C32.x as u64 }\n\
                    M64.hbmpItem = M32.hbmpItem as ULONGLONG;\n";
        assert_eq!(scan_text(text).len(), 3);
        let good = "        hInstance: W32.hInstance as ULONGLONG,\n\
                    hModule: W32.hModule as ULONGLONG,\n\
                    hbmMask: handle64(C32.hbmMask),\n\
                    height: C32.height as ULONGLONG,\n\
                    hash: C32.hash as u64,\n\
                    M64.hFile = n.hFile as usize as ULONGLONG;\n";
        assert!(scan_text(good).is_empty(), "{:?}", scan_text(good));
    }
    #[test]
    fn module_handles_pointers_and_widened_handles_pass() {
        let text = "W64.hInstance = (*W32).hInstance as ULONGLONG;\n\
                    M64.dwTypeData = (*M32).dwTypeData as ULONGLONG;\n\
                    M64.hbmpItem = handle64((*M32).hbmpItem);\n\
                    (*W32).hIcon = W64.hIcon as ULONG;\n";
        assert!(scan_text(text).is_empty(), "{:?}", scan_text(text));
    }
    #[test]
    fn _wow64_handle_zext_good() {
        // Sign-extended handles; module handles and pointers are addresses, which zero-extend;
        // a comment quoting the bad shape.
        let text =
            "    let hParent: HANDLE = *a.offset(1 as isize) as LONG as LONG_PTR as HANDLE;\n\
                    let m = x as ULONG_PTR as HMODULE;\n\
                    let p = x as ULONG_PTR as PVOID;\n\
                    // was: x as ULONG_PTR as HWND\n";
        assert!(scan_text(text).is_empty(), "{:?}", scan_text(text));
    }
}
