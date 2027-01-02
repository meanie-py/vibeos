use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_2C17D62A766C: [WCHAR; 6] = [0x002F, 0x0052, 0x004F, 0x004F, 0x0054, 0x0000];
pub static CPP_COM_WSTR_35061C2910FB: [WCHAR; 3] = [0x002F, 0x004E, 0x0000];
pub static CPP_COM_WSTR_5138DBE0C2B3: [WCHAR; 8] = [0x002F, 0x0049, 0x0044, 0x004C, 0x0049, 0x0053, 0x0054, 0x0000];
pub static CPP_COM_WSTR_8C2470987F3D: [WCHAR; 6] = [0x002F, 0x004E, 0x004F, 0x0055, 0x0049, 0x0000];
pub static CPP_COM_WSTR_A54F8B35E75F: [WCHAR; 3] = [0x002F, 0x0045, 0x0000];
pub static CPP_COM_WSTR_AF66F1483706: [WCHAR; 10] = [0x002F, 0x0053, 0x0045, 0x0050, 0x0041, 0x0052, 0x0041, 0x0054, 0x0045, 0x0000];
pub static CPP_COM_WSTR_B42E8543313E: [WCHAR; 3] = [0x002F, 0x0053, 0x0000];
pub static CPP_COM_WSTR_BD181CF089CB: [WCHAR; 8] = [0x002F, 0x0049, 0x004E, 0x0050, 0x0052, 0x004F, 0x0043, 0x0000];
pub static CPP_COM_WSTR_E2BD5CF7F0BB: [WCHAR; 41] = [0x003A, 0x003A, 0x007B, 0x0034, 0x0035, 0x0030, 0x0064, 0x0038, 0x0066, 0x0062, 0x0061, 0x002D, 0x0061, 0x0064, 0x0032, 0x0035, 0x002D, 0x0031, 0x0031, 0x0064, 0x0030, 0x002D, 0x0039, 0x0038, 0x0061, 0x0038, 0x002D, 0x0030, 0x0038, 0x0030, 0x0030, 0x0033, 0x0036, 0x0031, 0x0062, 0x0031, 0x0031, 0x0030, 0x0033, 0x007D, 0x0000];
pub static CPP_COM_WSTR_EDB2C98FBC0E: [WCHAR; 8] = [0x002F, 0x0053, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0000];
pub static CPP_COM_WSTR_F660C527601B: [WCHAR; 11] = [0x002D, 0x0065, 0x006D, 0x0062, 0x0065, 0x0064, 0x0064, 0x0069, 0x006E, 0x0067, 0x0000];

use core::ffi::c_void;


// This file steps by single UTF-16 units. CharNextW goes over a letter and its combining marks at
// once, and the copy below would lose the marks.

unsafe extern "C" fn _CopyAndUnquoteText(mut strFieldSource: LPCWSTR, strField: LPWSTR, cchField: usize) -> BOOL {
    let mut cChar: WCHAR;
    let mut tmpField: PWSTR = strField;
    let mut lenField: usize = 1;
    let mut inQuote: BOOL = (FALSE) as BOOL;

    // Remove leading whitespace
    cChar = *strFieldSource;
    while cChar == 0x0020u16 || cChar == 0x0009u16 || cChar == 0x000Au16 || cChar == 0x000Du16
    {
        strFieldSource = strFieldSource.add(1);
        cChar = *strFieldSource;
    }

    // The C stops at a separator inside quotes too: `explorer "C:\a, b"` then opens C:\a.
    while cChar != 0 && (inQuote != 0 || (cChar != 0x003Du16 && cChar != 0x002Cu16))
    {
        if cChar == 0x0022u16
        {
            // [1] is always valid read because of null-termination
            if inQuote != 0 && *strFieldSource.add(1) == 0x0022u16
            {
                if lenField < cchField
                {
                    // Append
                    *tmpField = 0x0022u16;
                    tmpField = tmpField.add(1);
                    lenField += 1;
                }

                // Skip second quote
                strFieldSource = strFieldSource.add(1);
            }
            else
            {
                inQuote = (inQuote == 0) as BOOL;
            }
        }
        else
        {
            if inQuote != 0 || (cChar != 0x003Du16 && cChar != 0x002Cu16)
            {
                if lenField < cchField
                {
                    // Append
                    *tmpField = cChar;
                    tmpField = tmpField.add(1);
                    lenField += 1;
                }
            }
        }

        strFieldSource = strFieldSource.add(1);
        cChar = *strFieldSource;
    }

    // Remove trailing whitespace
    while tmpField > strField
    {
        tmpField = tmpField.sub(1);
        cChar = *tmpField;
        if cChar != 0x0020u16 && cChar != 0x0009u16 && cChar != 0x000Au16 && cChar != 0x000Du16
        {
            tmpField = tmpField.add(1);
            break;
        }
    }

    // Terminate output string
    *tmpField = 0;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn _FindNextArg(pstrFieldSource: *mut PCWSTR) -> BOOL {
    let mut strFieldSource: PCWSTR = *pstrFieldSource;
    let mut cChar: u16 = *strFieldSource;
    let mut inQuote: BOOL = (FALSE) as BOOL;

    while cChar != 0 {
        if inQuote == 0 && (cChar == 0x003Du16 || cChar == 0x002Cu16) {
            break;
        }

        if cChar == 0x0022u16 {
            inQuote = (inQuote == 0) as BOOL;
        }

        strFieldSource = strFieldSource.add(1);
        cChar = *strFieldSource;
    }

    if cChar == 0 {
        *pstrFieldSource = strFieldSource;
        return (FALSE) as BOOL;
    }

    *pstrFieldSource = strFieldSource.add(1);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn _FindFirstField(mut strFieldSource: PCWSTR) -> PCWSTR {
    //Find end of first arg, because
    // behaviour is different if the first separator is an '='
    let mut inQuote: BOOL = (FALSE) as BOOL;
    let mut tmpArgs: PCWSTR = strFieldSource;
    let mut cChar: WCHAR = *tmpArgs;
    while cChar != 0 {
        if cChar == 0x003Du16 {
            break;
        }

        if cChar == 0x002Cu16 {
            break;
        }

        if cChar == 0x0022u16 {
            inQuote = (inQuote == 0) as BOOL;
        }

        tmpArgs = tmpArgs.add(1);
        cChar = *tmpArgs;
    }

    // Skip the text before the first equal sign, if not quoted, unless the arg 0 was requested.
    if *tmpArgs == 0x003Du16 && inQuote == 0 {
        tmpArgs = tmpArgs.add(1);
        strFieldSource = tmpArgs;
    }

    return strFieldSource;
}

unsafe extern "C" fn _ReadNextArg(pstrFieldSource: *mut PCWSTR, strField: PWSTR, cchField: usize) -> i32 {
    // Copy and unquote text
    _CopyAndUnquoteText(*pstrFieldSource, strField, cchField);

    return _FindNextArg(pstrFieldSource);
}

unsafe extern "C" fn _ILReadFromSharedMemory(strField: PCWSTR) -> LPITEMIDLIST {
    let mut ret: LPITEMIDLIST = core::ptr::null_mut();

    // Ensure it really is an IDLIST-formatted parameter
    // Format for IDLIST params: ":pid:shared"
    if *strField != 0x003Au16 {
        return core::ptr::null_mut();
    }

    let hData: HANDLE = IntToPtr!(StrToIntW(strField.add(1)));
    let strSecond: PWSTR = StrChrW(strField.add(1), 0x003Au16);

    if !strSecond.is_null() {
        let pid: i32 = StrToIntW(strSecond.add(1));
        let pvShared: *mut core::ffi::c_void = SHLockShared(hData, (pid) as DWORD);
        if !pvShared.is_null() {
            ret = ILClone(pvShared as LPCITEMIDLIST);
            SHUnlockShared(pvShared);
            SHFreeShared(hData, (pid) as DWORD);
        }
    }
    return ret;
}

unsafe extern "C" fn _ParsePathToPidl(strPath: PWSTR, pidl: *mut LPITEMIDLIST) -> HRESULT {
    let mut psfDesktop: CComPtr<IShellFolder> = CComPtr::new();

    let mut hr: HRESULT = SHGetDesktopFolder(psfDesktop.GetAddressOf());
    if hr < 0 {
        return hr;
    }

    return (*psfDesktop.Get()).ParseDisplayName(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        strPath,
        core::ptr::null_mut(),
        pidl,
        core::ptr::null_mut(),
    );
}

unsafe extern "C" fn _GetDocumentsPidl() -> LPITEMIDLIST {
    let mut ppshf: CComPtr<IShellFolder> = CComPtr::new();
    let mut pidl: LPITEMIDLIST = core::ptr::null_mut();
    let guid = CPP_COM_WSTR_E2BD5CF7F0BB.as_ptr();

    if (SHGetSpecialFolderLocation(core::ptr::null_mut(), (CSIDL_MYDOCUMENTS as i32), core::ptr::addr_of_mut!(pidl))) >= 0 {
        return pidl;
    }

    if (SHGetDesktopFolder(ppshf.GetAddressOf())) < 0 {
        return core::ptr::null_mut();
    }

    if ((*ppshf.Get()).ParseDisplayName(core::ptr::null_mut(), core::ptr::null_mut(), guid as *mut u16, core::ptr::null_mut(), core::ptr::addr_of_mut!(pidl), core::ptr::null_mut())) < 0 {
        return core::ptr::null_mut();
    }

    pidl
}

#[no_mangle]
pub unsafe extern "system" fn SHExplorerParseCmdLine(pInfo: PEXPLORER_CMDLINE_PARSE_RESULTS) -> UINT_PTR {
    let mut strField = [0u16; (MAX_PATH) as _];
    let mut strDir = [0u16; (MAX_PATH) as _];

    let strCmdLine: PCWSTR = GetCommandLineW();
    let strFieldArray: PCWSTR = PathGetArgsW(strCmdLine);

    if *strFieldArray == 0 {
        (*pInfo).dwFlags = 9;
        (*pInfo).pidlPath = _GetDocumentsPidl();
        if (*pInfo).pidlPath.is_null() {
            GetWindowsDirectoryW(strDir.as_mut_ptr(), MAX_PATH);
            PathStripToRootW(strDir.as_mut_ptr());
            (*pInfo).pidlPath = ILCreateFromPathW(strDir.as_mut_ptr());
        }
        return (*pInfo).pidlPath as UINT_PTR;
    }

    let mut strNextArg: PCWSTR = _FindFirstField(strFieldArray);

    let mut hasNext: BOOL = _ReadNextArg(
        core::ptr::addr_of_mut!(strNextArg),
        strField.as_mut_ptr(),
        (_countof!(strField)) as _,
    );

    loop {
        // Basic flags-only params first
        if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_35061C2910FB.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_NEWWND | SH_EXPLORER_CMDLINE_FLAG_NOREUSE;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_B42E8543313E.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_S;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_A54F8B35E75F.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_E;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_EDB2C98FBC0E.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_SELECT;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_8C2470987F3D.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_NOUI;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_F660C527601B.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_EMBED;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_AF66F1483706.as_ptr()) == 0 {
            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_SEPARATE;

        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_BD181CF089CB.as_ptr()) == 0 {
            // No idea what Inproc is supposed to do, but it gets a GUID, and parses it.



            if hasNext == 0 {
                return (FALSE) as UINT_PTR;
            }

            hasNext = _ReadNextArg(
                core::ptr::addr_of_mut!(strNextArg),
                strField.as_mut_ptr(),
                (_countof!(strField)) as _,
            );

            if GUIDFromStringW(strField.as_mut_ptr(), (core::ptr::addr_of_mut!((*pInfo).guidInproc)).cast()) == 0 {
                return (FALSE) as UINT_PTR;
            }

            (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_INPROC;


        } else if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_2C17D62A766C.as_ptr()) == 0 {
            let mut pidlRoot: LPITEMIDLIST = core::ptr::null_mut();

            // The window should be rooted



            if hasNext == 0 {
                return (FALSE) as UINT_PTR;
            }

            hasNext = _ReadNextArg(
                core::ptr::addr_of_mut!(strNextArg),
                strField.as_mut_ptr(),
                (_countof!(strField)) as _,
            );

            // Root may be a pidl
            if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_5138DBE0C2B3.as_ptr()) == 0 {
                if hasNext != 0 {
                    hasNext = _ReadNextArg(
                        core::ptr::addr_of_mut!(strNextArg),
                        strField.as_mut_ptr(),
                        (_countof!(strField)) as _,
                    );
                }
                pidlRoot = _ILReadFromSharedMemory(strField.as_mut_ptr());
            } else {
                // Or just a path string
                _ParsePathToPidl(strField.as_mut_ptr(), core::ptr::addr_of_mut!(pidlRoot));
            }

            (*pInfo).pidlRoot = pidlRoot;

            // A root that exists is also the folder to show, until a later argument names another.
            // No name (`/root,`) leaves it alone, though that parses to a folder too.
            // The caller's pidlPath is not ours to free unless we put it there.
            if !pidlRoot.is_null() && strField[0] != 0 {
                if ((*pInfo).dwFlags & SH_EXPLORER_CMDLINE_FLAG_IDLIST) != 0 {
                    ILFree((*pInfo).pidlPath);
                }
                (*pInfo).pidlPath = ILClone(pidlRoot);
            }

            // The root defaults to the desktop
            if pidlRoot.is_null() {
                if (SHGetSpecialFolderLocation(
                    core::ptr::null_mut(),
                    (CSIDL_DESKTOP as i32),
                    core::ptr::addr_of_mut!((*pInfo).pidlRoot),
                )) < 0
                {
                    (*pInfo).pidlRoot = core::ptr::null_mut();
                }
            }

            // TODO: Create rooted PIDL from pInfo->pidlPath and pInfo->pidlRoot


        } else {
            // Anything else is part of the target path to browse to


            // Which can be a shared-memory itemidlist
            if StrCmpIW(strField.as_mut_ptr(), CPP_COM_WSTR_5138DBE0C2B3.as_ptr()) == 0 {
                let pidlArg: LPITEMIDLIST;

                if hasNext == 0 {
                    return (FALSE) as UINT_PTR;
                }

                hasNext = _ReadNextArg(
                    core::ptr::addr_of_mut!(strNextArg),
                    strField.as_mut_ptr(),
                    (_countof!(strField)) as _,
                );
                pidlArg = _ILReadFromSharedMemory(strField.as_mut_ptr());
                if pidlArg.is_null() {
                    return (FALSE) as UINT_PTR;
                }

                if !(*pInfo).pidlPath.is_null() {
                    ILFree((*pInfo).pidlPath);
                }
                (*pInfo).pidlPath = pidlArg;


            } else {
                // Or just a plain old string.

                if PathIsDirectoryW(strField.as_mut_ptr()) != 0 {
                    PathAddBackslash(strField.as_mut_ptr());
                }

                let mut szPath = [0u16; (MAX_PATH) as _];
                let result: DWORD = GetFullPathNameW(
                    strField.as_mut_ptr(),
                    _countof!(szPath),
                    szPath.as_mut_ptr(),
                    core::ptr::null_mut(),
                );

                if result != 0
                    && (result as usize) <= _countof!(szPath) as usize
                    && PathFileExistsW(szPath.as_mut_ptr()) != 0
                {
                    StringCchCopyW(strField.as_mut_ptr(), (_countof!(strField)) as _, szPath.as_mut_ptr());
                }

                let pidlPath: LPITEMIDLIST = ILCreateFromPathW(strField.as_mut_ptr());

                (*pInfo).pidlPath = pidlPath;

                if !pidlPath.is_null() {
                    (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_IDLIST;

                } else {
                    // The path could not be parsed into an ID List,
                    // so pass it on as a plain string.

                    let mut field: PWSTR = core::ptr::null_mut();
                    SHStrDupW(strField.as_mut_ptr(), core::ptr::addr_of_mut!(field));
                    (*pInfo).strPath = field;
                    if !field.is_null() {
                        (*pInfo).dwFlags |= SH_EXPLORER_CMDLINE_FLAG_STRING;

                    }
                }
            }
        }

        if hasNext == 0 {
            break;
        }
        hasNext = _ReadNextArg(
            core::ptr::addr_of_mut!(strNextArg),
            strField.as_mut_ptr(),
            (_countof!(strField)) as _,
        );
    }

    return (TRUE) as UINT_PTR;
}
