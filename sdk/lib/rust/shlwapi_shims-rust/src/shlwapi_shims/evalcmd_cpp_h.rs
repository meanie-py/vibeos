//! dll/win32/shell32/evalcmd/evalcmd.cpp -- SHEvaluateSystemCommandTemplate (Vista+ shell32,
//! XP SP1/SP2 shlwapi.552) and the `_Path*` helpers evalcmd.h exports to elements.cpp.
//! Hand-ported. (WINE_DEFAULT_DEBUG_CHANNEL(evalcmd) is declared by the C but never used.)
use crate::prelude::*;

// ---- wide literals --------------------------------------------------------------------------
// C's L"..." for the ASCII literals this file uses: a NUL-terminated UTF-16 static built at
// compile time (a non-ASCII byte is a compile error, not a mis-encoded string).
const fn evalcmd_ascii_w<const N: usize>(s: &str) -> [WCHAR; N] {
    let b = s.as_bytes();
    assert!(b.len() == N);
    let mut out = [0u16; N];
    let mut i = 0;
    while i < N {
        assert!(b[i] < 0x80);
        out[i] = b[i] as u16;
        i += 1;
    }
    out
}
macro_rules! L {
    ($s:literal) => {{
        const __S: &str = concat!($s, "\0");
        static __W: [WCHAR; __S.len()] = evalcmd_ascii_w::<{ __S.len() }>(__S);
        __W.as_ptr()
    }};
}

// ---- constants the island lacks --------------------------------------------------------------
// winerror.h:3934 `#define CO_E_APPNOTFOUND _HRESULT_TYPEDEF_(0x800401F5)`
const CO_E_APPNOTFOUND: HRESULT = 0x800401F5u32 as HRESULT;
// pathcch.h:39 `PATHCCH_NONE = 0x00`
const PATHCCH_NONE: DWORD = 0x00;

// evalcmd.cpp:22
const PATH_VALID_CHARS: DWORD = PATH_CHAR_CLASS_DOT | PATH_CHAR_CLASS_SEMICOLON | PATH_CHAR_CLASS_COMMA
    | PATH_CHAR_CLASS_SPACE | PATH_CHAR_CLASS_OTHER_VALID;

// ---- externs the island lacks ----------------------------------------------------------------
// pathcch.h; defined in kernel32 (kernel32-rust/src/client/pathcch.rs).
extern "system" {
    fn PathCchCombineEx(pszPathOut: PWSTR, cchPathOut: usize, pszPathIn: PCWSTR, pszMore: PCWSTR, dwFlags: DWORD) -> HRESULT;
    fn PathCchAddExtension(pszPath: PWSTR, cchPath: usize, pszExt: PCWSTR) -> HRESULT;
}

// ---- shlwapi_undoc.h static inlines ----------------------------------------------------------
// shlwapi_undoc.h:548
#[inline]
unsafe fn PathIsAbsolute(pszPath: PCWSTR) -> BOOL {
    ((PathGetDriveNumberW(pszPath) != -1 && *pszPath.add(2) == b'\\' as WCHAR) || PathIsUNCW(pszPath) != 0) as BOOL
}

// shlwapi_undoc.h:554
#[inline]
unsafe fn SHCoAlloc(cb: SIZE_T, ppData: *mut PVOID) -> HRESULT {
    *ppData = CoTaskMemAlloc(cb);
    if !(*ppData).is_null() { S_OK } else { E_OUTOFMEMORY }
}

// shlwapi_undoc.h:561
#[inline]
unsafe fn SHWindowsPolicyEx(rpolid: *const GUID, dwDefaultValue: DWORD) -> DWORD {
    let mut dwData: DWORD = 0;
    let mut cbData: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let hr: HRESULT = crate::shlwapi_shims::policy_cpp_h::SHWindowsPolicyGetValue(
        rpolid, addr_of_mut!(dwData) as *mut c_void, addr_of_mut!(cbData));
    if hr >= 0 { dwData } else { dwDefaultValue }
}

// ---- evalcmd.cpp ----------------------------------------------------------------------------

/// Get the position of the arguments of a command line string as CreateProcess does.
unsafe fn _PathGetArgsLikeCreateProcess(lpString: PCWSTR) -> PCWSTR {
    let mut pch: PCWSTR;
    if *lpString == b'"' as WCHAR {
        pch = StrChrW(lpString.add(1), b'"' as WCHAR);
        if !pch.is_null() {
            pch = pch.add(1);
            if *pch == b' ' as WCHAR {
                pch = pch.add(1);
            }
            return pch;
        }
    } else {
        pch = StrChrW(lpString, b' ' as WCHAR);
        if !pch.is_null() {
            return pch.add(1);
        }
    }
    lpString.add(lstrlenW(lpString) as usize)
}

pub(crate) unsafe extern "C" fn _PathCopyExeAndTrimWhiteSpaces(pszBuff: PWSTR, cchBuff: size_t, pszSrc: PCWSTR, cchSrc: size_t) -> HRESULT {
    let hr: HRESULT = StringCchCopyNW(pszBuff, cchBuff, pszSrc, cchSrc);
    if hr >= 0 {
        StrTrimW(pszBuff, L!(" \t"));
    }
    hr
}

/// "Program Files" contains space. It needs special handling. This function will detect it.
unsafe fn _PathMatchesSuspicious(lpString: PCWSTR) -> BOOL {
    let mut pszPath: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    // The C ignores SHGetFolderPathW's result and runs lstrlenW over an uninitialized buffer
    // when it fails. Fixed: no Program Files folder means nothing can match it. (Merely
    // zero-filling would give cch == 0, and StrCmpNIW(.., 0) == 0 would call EVERY path
    // suspicious.)
    if SHGetFolderPathW(core::ptr::null_mut(), CSIDL_PROGRAM_FILES as c_int, core::ptr::null_mut(), 0, pszPath.as_mut_ptr()) < 0 {
        return FALSE as BOOL;
    }
    let cch: INT = lstrlenW(pszPath.as_ptr());
    (StrCmpNIW(lpString, pszPath.as_ptr(), cch) == 0) as BOOL
}

// This function attempts to find where the "arguments" portion of a command-line path string
unsafe fn _PathGuessNextBestArgs(mut pszPath: PCWSTR) -> PCWSTR {
    let mut pSpaceStart: PCWSTR = core::ptr::null();
    let mut bValid: BOOL = TRUE as BOOL;

    while *pszPath != 0 && bValid != 0 {
        let ch: WCHAR = *pszPath;
        if ch == b' ' as WCHAR {
            if pSpaceStart.is_null() {
                pSpaceStart = pszPath;
            }
        } else if ch == b'"' as WCHAR || ch == b'%' as WCHAR {
            bValid = FALSE as BOOL;
        } else if ch == b'\\' as WCHAR {
            bValid = (PathIsUNCW(pszPath) == 0) as BOOL;
            if bValid != 0 {
                pSpaceStart = core::ptr::null();
            }
        } else {
            bValid = PathIsValidCharW(ch, PATH_VALID_CHARS);
        }
        pszPath = pszPath.add(1);
    }

    if !pSpaceStart.is_null() {
        while *pSpaceStart == b' ' as WCHAR {
            pSpaceStart = pSpaceStart.add(1);
        }
        return pSpaceStart;
    }

    if bValid != 0 { pszPath } else { core::ptr::null() }
}

unsafe fn _MakeAppPathKey(pszPath: PCWSTR, pszDest: PWSTR, cchDest: UINT) {
    let hr: HRESULT = PathCchCombineEx(pszDest, cchDest as usize,
                                       L!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths"),
                                       pszPath, PATHCCH_NONE);
    if hr >= 0 {
        PathCchAddExtension(pszDest, cchDest as usize, L!(".exe"));
    }
}

unsafe fn _GetAppPath(pszPath: PCWSTR, pszValue: PWSTR, cchValue: DWORD) -> BOOL {
    let mut szSubKey: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    _MakeAppPathKey(pszPath, szSubKey.as_mut_ptr(), _countof!(szSubKey));
    let mut cbData: DWORD = cchValue * core::mem::size_of::<WCHAR>() as DWORD;
    let error = SHGetValueW(HKEY_LOCAL_MACHINE, szSubKey.as_ptr(), core::ptr::null(), core::ptr::null_mut(),
                            pszValue as *mut c_void, addr_of_mut!(cbData));
    (error as DWORD == ERROR_SUCCESS) as BOOL
}

unsafe fn _PathExeExists(pszPath: PCWSTR) -> HRESULT {
    let mut szPath: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    StringCchCopyW(szPath.as_mut_ptr(), szPath.len(), pszPath);

    let dwWhich: DWORD = WHICH_PIF | WHICH_COM | WHICH_EXE | WHICH_BAT | WHICH_CMD | WHICH_OPTIONAL;
    let mut attrs: DWORD = 0;
    // shlwapi utils.cpp, ported in this crate.
    if crate::shlwapi_shims::utils_cpp_h::PathFileExistsDefExtAndAttributesW(szPath.as_mut_ptr(), dwWhich, addr_of_mut!(attrs)) == 0
        || (attrs & FILE_ATTRIBUTE_DIRECTORY) != 0
    {
        return CO_E_APPNOTFOUND;
    }
    S_OK
}

pub(crate) unsafe extern "C" fn _PathFindInFolder(csidl: INT, pszSrc: PCWSTR, pszPath: PWSTR, cchPath: UINT) -> HRESULT {
    let mut szDir: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut hr: HRESULT = SHGetFolderPathW(core::ptr::null_mut(), csidl, core::ptr::null_mut(), 0, szDir.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    hr = PathCchCombineEx(pszPath, cchPath as usize, szDir.as_ptr(), pszSrc, PATHCCH_NONE);
    if hr < 0 {
        return hr;
    }

    _PathExeExists(pszPath)
}

pub(crate) unsafe extern "C" fn _PathFindInSystem(pszPath: PWSTR, cchPath: UINT) -> HRESULT {
    let mut szPath: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut hr: HRESULT = _PathFindInFolder(CSIDL_SYSTEM as INT, pszPath, szPath.as_mut_ptr(), _countof!(szPath));
    if hr < 0 {
        hr = _PathFindInFolder(CSIDL_WINDOWS as INT, pszPath, szPath.as_mut_ptr(), _countof!(szPath));
    }
    if hr < 0 {
        return hr;
    }
    StringCchCopyW(pszPath, cchPath as usize, szPath.as_ptr())
}

/*************************************************************************
 * SHEvaluateSystemCommandTemplate [SHELL32.@] (Vista+)
 * SHEvaluateSystemCommandTemplate [SHLWAPI.552] (XP SP1 and SP2)
 *
 * https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shevaluatesystemcommandtemplate
 */
#[no_mangle]
pub unsafe extern "system" fn SHEvaluateSystemCommandTemplate(
    pszCmdTemplate: PCWSTR,
    ppszApplication: *mut PWSTR,
    ppszCommandLine: *mut PWSTR,
    ppszParameters: *mut PWSTR,
) -> HRESULT {
    let mut hr: HRESULT;
    let bQuoted: BOOL;
    let mut szExe: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut szProgram: [WCHAR; MAX_PATH as usize] = [0; MAX_PATH as usize];

    let mut pszArgs: PCWSTR = _PathGetArgsLikeCreateProcess(pszCmdTemplate);
    let mut cchArgs: UINT = pszArgs.offset_from(pszCmdTemplate) as UINT;

    // `goto Exit` becomes a labeled block: every early exit breaks to the output stage.
    'eval: {
        hr = _PathCopyExeAndTrimWhiteSpaces(szExe.as_mut_ptr(), szExe.len(), pszCmdTemplate, cchArgs as size_t);
        if hr < 0 {
            break 'eval;
        }

        // Unquote if necessary
        bQuoted = (szExe[0] == b'"' as WCHAR) as BOOL;
        if bQuoted != 0 {
            PathUnquoteSpacesW(szExe.as_mut_ptr());
        }

        hr = StringCchCopyW(szProgram.as_mut_ptr(), szProgram.len(), szExe.as_ptr());
        ASSERT!(hr >= 0);

        if PathIsAbsolute(szExe.as_ptr()) != 0 {
            if bQuoted != 0 {
                hr = _PathExeExists(szExe.as_ptr());
            } else {
                // Not quoted
                if _PathMatchesSuspicious(szExe.as_ptr()) != 0 {
                    // ProgramFiles-likely?
                    hr = HRESULT_FROM_WIN32!(ERROR_PATH_NOT_FOUND);
                } else {
                    hr = _PathExeExists(szExe.as_ptr());
                }
            }

            // Detect where the full executable path ends and the arguments start
            while hr < 0 {
                if bQuoted != 0 || *pszArgs == 0 {
                    break;
                }

                pszArgs = _PathGuessNextBestArgs(pszArgs);
                if pszArgs.is_null() {
                    break;
                }

                cchArgs = pszArgs.offset_from(pszCmdTemplate) as UINT;
                hr = _PathCopyExeAndTrimWhiteSpaces(szExe.as_mut_ptr(), szExe.len(), pszCmdTemplate, cchArgs as size_t);
                if hr < 0 {
                    break;
                }

                hr = _PathExeExists(szExe.as_ptr());
                // The C leaves szProgram at the FIRST guess (the template up to its first
                // space, e.g. "C:\Program"), so for an unquoted "C:\Program Files\a.exe x" the
                // command line came out as "\"C:\Program\" x", naming a program that does not
                // exist and disagreeing with *ppszApplication. Fixed: the command line names
                // the executable this loop actually found.
                if hr >= 0 {
                    hr = StringCchCopyW(szProgram.as_mut_ptr(), szProgram.len(), szExe.as_ptr());
                }
            }
        } else {
            if PathIsFileSpecW(szExe.as_ptr()) == 0 {
                hr = E_ACCESSDENIED;
                break 'eval;
            }

            // Same buffer in and out, as in the C: _MakeAppPathKey consumes the name before
            // SHGetValueW writes the value.
            if _GetAppPath(szExe.as_ptr(), szExe.as_mut_ptr(), _countof!(szExe)) != 0 {
                hr = StringCchCopyW(szProgram.as_mut_ptr(), szProgram.len(), PathFindFileNameW(szExe.as_ptr()));
            } else if SHWindowsPolicyEx(addr_of!(POLID_UsePathEnvVarForCommandTemplates), FALSE as DWORD) != 0 {
                // The C passes PATH_VALID_CHARS (PATH_CHAR_CLASS_* bits, 0x1E4) as dwWhich, which
                // takes WHICH_* bits: a type confusion that happens to mean EXE|CMD|OPTIONAL plus
                // two undefined bits. Fixed: the extension set _PathExeExists probes with.
                let dwWhich: DWORD = WHICH_PIF | WHICH_COM | WHICH_EXE | WHICH_BAT | WHICH_CMD | WHICH_OPTIONAL;
                hr = if PathFindOnPathExW(szExe.as_mut_ptr(), core::ptr::null_mut(), dwWhich) != 0 { S_OK } else { CO_E_APPNOTFOUND };
            } else {
                hr = _PathFindInSystem(szExe.as_mut_ptr(), _countof!(szExe));
            }
        }
    }

    // Exit:
    *ppszApplication = core::ptr::null_mut();
    if !ppszCommandLine.is_null() {
        *ppszCommandLine = core::ptr::null_mut();
    }
    if !ppszParameters.is_null() {
        *ppszParameters = core::ptr::null_mut();
    }

    if pszArgs.is_null() {
        pszArgs = L!("");
    }

    // Create output strings
    if hr >= 0 {
        hr = SHStrDupW(szExe.as_ptr(), ppszApplication);
    }

    if hr >= 0 && !ppszCommandLine.is_null() {
        let cch: size_t = lstrlenW(szProgram.as_ptr()) as size_t + lstrlenW(pszArgs) as size_t + 4; // 4 for '"', '"', ' ', NUL
        hr = SHCoAlloc((cch * core::mem::size_of::<WCHAR>()) as SIZE_T, ppszCommandLine as *mut PVOID);
        if hr >= 0 {
            hr = StringCchPrintfW!(*ppszCommandLine, cch, L!("\"%s\" %s"), szProgram.as_ptr(), pszArgs);
        }
    }

    if hr >= 0 && !ppszParameters.is_null() {
        hr = SHStrDupW(pszArgs, ppszParameters);
    }

    if hr < 0 {
        // Clean up
        if !(*ppszApplication).is_null() {
            CoTaskMemFree(*ppszApplication as LPVOID);
            *ppszApplication = core::ptr::null_mut();
        }
        if !ppszCommandLine.is_null() && !(*ppszCommandLine).is_null() {
            CoTaskMemFree(*ppszCommandLine as LPVOID);
            *ppszCommandLine = core::ptr::null_mut();
        }
        if !ppszParameters.is_null() && !(*ppszParameters).is_null() {
            CoTaskMemFree(*ppszParameters as LPVOID);
            *ppszParameters = core::ptr::null_mut();
        }
    }

    hr
}
