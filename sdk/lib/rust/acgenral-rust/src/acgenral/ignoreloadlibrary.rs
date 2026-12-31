use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type LOADLIBRARYAPROC = unsafe extern "system" fn(lpLibFileName: LPCSTR) -> HMODULE;

pub type LOADLIBRARYEXAPROC =
    unsafe extern "system" fn(lpLibFileName: LPCSTR, hFile: HANDLE, dwFlags: DWORD) -> HMODULE;

pub type LOADLIBRARYWPROC = unsafe extern "system" fn(lpLibFileName: LPCWSTR) -> HMODULE;

pub type LOADLIBRARYEXWPROC =
    unsafe extern "system" fn(lpLibFileName: LPCWSTR, hFile: HANDLE, dwFlags: DWORD) -> HMODULE;

// SHIM_NS IgnoreLoadLibrary: the per-namespace statics (setup_shim.inl) live at file scope.
setup_shim!(IgnoreLoadLibrary);

// winbase.h / winnt.h macros the island does not carry.
const SEM_FAILCRITICALERRORS: UINT = 0x0001;
const SEM_NOGPFAULTERRORBOX: UINT = 0x0002;
const SEM_NOOPENFILEERRORBOX: UINT = 0x8000;

extern "system" {
    fn SetErrorMode(uMode: UINT) -> UINT;
}

/// The module that `list` gives for `file_name`, or None if the DLL isn't in it. The list is the
/// shim's command line, `name[:module];...`, with a decimal module and 0 when there is none. Names are
/// compared without the path and without regard to case. The C had no list and only quietened errors.
fn ignored_module<I>(list: &[u8], file_name: I) -> Option<usize>
where
    I: DoubleEndedIterator<Item = u16> + Clone,
{
    let is_separator = |c: &u16| *c == u16::from(b'\\') || *c == u16::from(b'/');
    let lower = |c: u16| u8::try_from(c).map_or(c, |b| u16::from(b.to_ascii_lowercase()));
    list.split(|&c| c == b';').find_map(|entry| {
        let mut parts = entry.splitn(2, |&c| c == b':');
        let name = parts.next().filter(|name| !name.is_empty())?;
        let wanted = name.iter().rev().map(|&b| lower(u16::from(b)));
        let given = file_name
            .clone()
            .rev()
            .take_while(|c| !is_separator(c))
            .map(lower);
        if !wanted.eq(given) {
            return None;
        }
        let digits = parts
            .next()
            .unwrap_or(&[])
            .iter()
            .take_while(|b| b.is_ascii_digit());
        Some(digits.fold(0usize, |n, b| {
            n.wrapping_mul(10).wrapping_add(usize::from(b - b'0'))
        }))
    })
}

unsafe fn command_line() -> &'static [u8] {
    // SAFETY: GetHookAPIs sets it to a terminated string that lives as long as the shim, before any hook runs.
    if g_szCommandLine.is_null() {
        &[]
    } else {
        core::ffi::CStr::from_ptr(g_szCommandLine.cast()).to_bytes()
    }
}

unsafe fn ignored_a(name: LPCSTR) -> Option<HMODULE> {
    if name.is_null() {
        return None;
    }
    // SAFETY: LoadLibrary's caller passes a terminated string.
    let name = core::ffi::CStr::from_ptr(name.cast()).to_bytes();
    ignored_module(command_line(), name.iter().map(|&b| u16::from(b)))
        .map(|module| module as HMODULE)
}

unsafe fn ignored_w(name: LPCWSTR) -> Option<HMODULE> {
    if name.is_null() {
        return None;
    }
    let mut length = 0;
    // SAFETY: as in ignored_a.
    while *name.add(length) != 0 {
        length += 1;
    }
    let name = core::slice::from_raw_parts(name, length);
    ignored_module(command_line(), name.iter().copied()).map(|module| module as HMODULE)
}

pub unsafe extern "system" fn APIHook_LoadLibraryA(lpLibFileName: LPCSTR) -> HMODULE {
    if let Some(module) = ignored_a(lpLibFileName) {
        return module;
    }

    let Module: HMODULE;
    let dwOldErrorMode: DWORD;

    dwOldErrorMode =
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
    Module = CALL_SHIM!(0, LOADLIBRARYAPROC)(lpLibFileName);
    SetErrorMode(dwOldErrorMode);

    return Module;
}

pub unsafe extern "system" fn APIHook_LoadLibraryExA(
    lpLibFileName: LPCSTR,
    hFile: HANDLE,
    dwFlags: DWORD,
) -> HMODULE {
    if let Some(module) = ignored_a(lpLibFileName) {
        return module;
    }

    let Module: HMODULE;
    let dwOldErrorMode: DWORD;

    dwOldErrorMode =
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
    Module = CALL_SHIM!(1, LOADLIBRARYEXAPROC)(lpLibFileName, hFile, dwFlags);
    SetErrorMode(dwOldErrorMode);

    return Module;
}

pub unsafe extern "system" fn APIHook_LoadLibraryW(lpLibFileName: LPCWSTR) -> HMODULE {
    if let Some(module) = ignored_w(lpLibFileName) {
        return module;
    }

    let Module: HMODULE;
    let dwOldErrorMode: DWORD;

    dwOldErrorMode =
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
    Module = CALL_SHIM!(2, LOADLIBRARYWPROC)(lpLibFileName);
    SetErrorMode(dwOldErrorMode);

    return Module;
}

pub unsafe extern "system" fn APIHook_LoadLibraryExW(
    lpLibFileName: LPCWSTR,
    hFile: HANDLE,
    dwFlags: DWORD,
) -> HMODULE {
    if let Some(module) = ignored_w(lpLibFileName) {
        return module;
    }

    let Module: HMODULE;
    let dwOldErrorMode: DWORD;

    dwOldErrorMode =
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
    Module = CALL_SHIM!(3, LOADLIBRARYEXWPROC)(lpLibFileName, hFile, dwFlags);
    SetErrorMode(dwOldErrorMode);

    return Module;
}

// SHIM_NUM_HOOKS 4, no SHIM_NOTIFY_FN
implement_shim!(
    IgnoreLoadLibrary,
    4usize,
    None,
    [
        (0, "KERNEL32.DLL", "LoadLibraryA", APIHook_LoadLibraryA),
        (1, "KERNEL32.DLL", "LoadLibraryExA", APIHook_LoadLibraryExA),
        (2, "KERNEL32.DLL", "LoadLibraryW", APIHook_LoadLibraryW),
        (3, "KERNEL32.DLL", "LoadLibraryExW", APIHook_LoadLibraryExW),
    ]
);

#[cfg(test)]
mod tests {
    use super::ignored_module;

    fn module(name: &str) -> Option<usize> {
        let name: Vec<u16> = name.encode_utf16().collect();
        ignored_module(
            b"test123.dll:123;test111:111;Something.mark:0;;empty",
            name.iter().copied(),
        )
    }

    #[test]
    fn listed_names_give_their_module() {
        assert_eq!(module("test123.dll"), Some(123));
        assert_eq!(module("C:\\some/where\\TEST123.DLL"), Some(123));
        assert_eq!(module("test111"), Some(111));
        assert_eq!(module("something.mark"), Some(0));
        assert_eq!(module("empty"), Some(0));
    }

    #[test]
    fn other_names_are_loaded() {
        for name in [
            "",
            "\\",
            "test111.dll",
            "-test123.dll",
            "test123.dll-",
            "test123.dll\\x",
        ] {
            assert_eq!(module(name), None, "{name}");
        }
        assert_eq!(
            ignored_module(b"", "a".encode_utf16().collect::<Vec<_>>().iter().copied()),
            None
        );
    }
}
