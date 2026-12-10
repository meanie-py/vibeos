// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_1F7A38F3D6FA: [u16; 8] = [0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_506EA78A4CB4: [u16; 12] = [
    0x0049u16, 0x0073, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_599A95A67189: [u16; 12] = [
    0x0043u16, 0x006F, 0x006D, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074, 0x0049,
    0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_89F38F0B7FC9: [u16; 5] = [0x0048u16, 0x004B, 0x004C, 0x004D, 0x0000];
pub static RUSTCONV_WSTR_8B9D2813D1B0: [u16; 18] = [
    0x0043u16, 0x0075, 0x0073, 0x0074, 0x006F, 0x006D, 0x0044, 0x0065, 0x0073, 0x0074,
    0x0069, 0x006E, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_BBC63FE9B901: [u16; 9] = [0x0053u16, 0x0074, 0x0075, 0x0062, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_D02D0BCFE5D4: [u16; 5] = [0x0048u16, 0x004B, 0x0043, 0x0055, 0x0000];
pub static RUSTCONV_WSTR_E27F441F9F2A: [u16; 13] = [
    0x0052u16, 0x0065, 0x0061, 0x006C, 0x0053, 0x0074, 0x0075, 0x0062, 0x0050, 0x0061,
    0x0074, 0x0068, 0x0000,
];
pub static RUSTCONV_WSTR_FF3CF31B44D6: [u16; 7] = [0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut setup_key: [WCHAR; 53] = unsafe {
    ::core::mem::transmute::<
        [u8; 106],
        [WCHAR; 53],
    >(
        *b"S\0O\0F\0T\0W\0A\0R\0E\0\\\0M\0i\0c\0r\0o\0s\0o\0f\0t\0\\\0A\0c\0t\0i\0v\0e\0 \0S\0e\0t\0u\0p\0\\\0I\0n\0s\0t\0a\0l\0l\0e\0d\0 \0C\0o\0m\0p\0o\0n\0e\0n\0t\0s\0\0\0",
    )
};

pub type DLLREGISTER = Option<unsafe extern "system" fn() -> HRESULT>;

pub const MAX_FIELD_LENGTH: usize = 512;

pub const PREFIX_LEN: usize = 5; // nolint: const-contradiction (advpack.c:41 private #define; conime.c:415 has its own 2)

unsafe extern "C" fn strip_quotes(buffer: *mut WCHAR, size: *mut DWORD) {
    if *buffer.offset(0 as isize) as i32 == '\'' as i32
        && *size > 1
        && *buffer.offset((*size - 2) as isize) as i32 == '\'' as i32
    {
        *size -= 2;
        *buffer.offset(*size as isize) = 0x00;
        memmove(
            buffer as *mut core::ffi::c_void,
            buffer.offset(1 as isize) as *const core::ffi::c_void,
            (*size as usize) * core::mem::size_of::<WCHAR>(),
        );
    }
}

unsafe extern "C" fn get_dest_dir(hInf: HINF, pszSection: PCWSTR, pszBuffer: PWSTR, dwSize: DWORD) {
    let mut context: INFCONTEXT = INFCONTEXT {
        Inf: core::ptr::null_mut(),
        CurrentInf: core::ptr::null_mut(),
        Section: 0,
        Line: 0,
    };
    let mut key: [WCHAR; MAX_PATH as usize + 2 as usize] =
        [0; MAX_PATH as usize + 2 as usize];
    let mut value: [WCHAR; MAX_PATH as usize + 2 as usize] =
        [0; MAX_PATH as usize + 2 as usize];
    let mut prefix: [WCHAR; PREFIX_LEN as usize + 2 as usize] =
        [0; PREFIX_LEN as usize + 2 as usize];
    let mut root: HKEY = core::ptr::null_mut();
    let mut subkey: HKEY = 0 as HKEY;
    let mut size: DWORD = 0;

    /* load the destination parameters */
    SetupFindFirstLineW(hInf, pszSection, core::ptr::null(), &mut context);
    SetupGetStringFieldW(
        &mut context,
        1 as DWORD,
        prefix.as_mut_ptr(),
        (PREFIX_LEN + 2) as DWORD,
        &mut size,
    );
    strip_quotes(prefix.as_mut_ptr(), &mut size);
    SetupGetStringFieldW(
        &mut context,
        2 as DWORD,
        key.as_mut_ptr(),
        (MAX_PATH + 2) as DWORD,
        &mut size,
    );
    strip_quotes(key.as_mut_ptr(), &mut size);
    SetupGetStringFieldW(
        &mut context,
        3 as DWORD,
        value.as_mut_ptr(),
        (MAX_PATH + 2) as DWORD,
        &mut size,
    );
    strip_quotes(value.as_mut_ptr(), &mut size);

    if lstrcmpW(prefix.as_ptr(), RUSTCONV_WSTR_89F38F0B7FC9.as_ptr()) == 0 {
        root = HKEY_LOCAL_MACHINE as HKEY;
    } else if lstrcmpW(prefix.as_ptr(), RUSTCONV_WSTR_D02D0BCFE5D4.as_ptr()) == 0 {
        root = HKEY_CURRENT_USER as HKEY;
    } else {
        root = core::ptr::null_mut();
    }

    size = dwSize * core::mem::size_of::<WCHAR>() as DWORD;

    /* fallback to the default destination dir if reg fails */
    if RegOpenKeyW(root, key.as_ptr(), &mut subkey) != 0
        || RegQueryValueExW(
            subkey,
            value.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            pszBuffer as LPBYTE,
            &mut size,
        ) != 0
    {
        SetupGetStringFieldW(&mut context, 5 as DWORD, pszBuffer, dwSize, &mut size);
        strip_quotes(pszBuffer, &mut size);
    }

    if !subkey.is_null() {
        RegCloseKey(subkey);
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_ldids(hInf: HINF, pszInstallSection: LPCWSTR, pszWorkingDir: LPCWSTR) {
    let mut field: [WCHAR; MAX_FIELD_LENGTH] = [0; MAX_FIELD_LENGTH];
    let mut line: [WCHAR; MAX_FIELD_LENGTH] = [0; MAX_FIELD_LENGTH];
    let mut dest: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut size: DWORD = 0;
    let mut ldid: i32;

    if SetupGetLineTextW(
        core::ptr::null_mut(),
        hInf,
        pszInstallSection as PCWSTR,
        RUSTCONV_WSTR_8B9D2813D1B0.as_ptr() as PCWSTR,
        field.as_mut_ptr() as PWSTR,
        MAX_FIELD_LENGTH as DWORD,
        &mut size,
    ) == 0
    {
        return;
    }

    if SetupFindFirstLineW(hInf, field.as_ptr() as PCWSTR, core::ptr::null(), &mut context) == 0 {
        return;
    }

    loop {
        let mut value: LPWSTR;
        let mut ptr: LPWSTR;
        let mut key: LPWSTR;
        let mut key_copy: LPWSTR = core::ptr::null_mut();
        let mut flags: DWORD = 0 as DWORD;

        SetupGetLineTextW(
            &mut context,
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null(),
            line.as_mut_ptr() as PWSTR,
            MAX_FIELD_LENGTH as DWORD,
            &mut size,
        );

        value = wcschr(line.as_mut_ptr(), '=' as u16) as LPWSTR;
        if value.is_null() {
            SetupGetStringFieldW(
                &mut context,
                0 as DWORD,
                core::ptr::null_mut(),
                0 as DWORD,
                &mut size,
            );
            key = malloc(size as usize * core::mem::size_of::<WCHAR>()) as LPWSTR;
            key_copy = key;
            SetupGetStringFieldW(
                &mut context,
                0 as DWORD,
                key as PWSTR,
                size,
                &mut size,
            );
            value = line.as_mut_ptr();
        } else {
            key = line.as_mut_ptr();
            *value = 0;
            value = value.add(1);
        }

        /* remove leading whitespace from the value */
        while *value == ' ' as u16 {
            value = value.add(1);
        }

        /* Extract the flags */
        ptr = wcschr(value, ',' as u16) as LPWSTR;
        if !ptr.is_null() {
            *ptr = 0;
            flags = wcstol(ptr.add(1), core::ptr::null_mut(), 10 as i32) as DWORD;
        }

        /* set dest to pszWorkingDir if key is SourceDir */
        if !pszWorkingDir.is_null() && lstrcmpiW(value as LPCWSTR, RUSTCONV_WSTR_1645A6D77C8B.as_ptr() as LPCWSTR) == 0 {
            lstrcpynW(dest.as_mut_ptr(), pszWorkingDir, MAX_PATH as i32);
        } else {
            get_dest_dir(hInf, value as PCWSTR, dest.as_mut_ptr() as PWSTR, MAX_PATH as DWORD);
        }

        /* If prompting required, provide dialog to request path */
        if flags & 0x04 as DWORD != 0 {
            FIXME!("Need to support changing paths - default will be used\n");
        }

        /* set all ldids to dest */
        loop {
            ptr = get_parameter(&mut key, ',' as u16, FALSE as i32) as LPWSTR;
            if ptr.is_null() {
                break;
            }
            ldid = wcstol(ptr, core::ptr::null_mut(), 10 as i32) as i32;
            SetupSetDirectoryIdW(hInf, ldid as DWORD, dest.as_mut_ptr() as PCWSTR);
        }
        free(key_copy as *mut core::ffi::c_void);
        if SetupFindNextLine(&mut context, &mut context) == 0 {
            break;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn CloseINFEngine(hInf: HINF) -> HRESULT {
    WINE_TRACE!("(%p)\n", hInf);
    if hInf.is_null() {
        return E_INVALIDARG;
    }
    SetupCloseInfFile(hInf);
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn IsNTAdmin(reserved: DWORD, pReserved: LPDWORD) -> BOOL {
    TRACE!("(%ld, %p)\n", reserved, pReserved);
    let mut SidAuthority: SID_IDENTIFIER_AUTHORITY = SID_IDENTIFIER_AUTHORITY {
        // SECURITY_NT_AUTHORITY is winnt.h's `{0,0,0,0,0,5}`, a brace initializer.
        Value: [0, 0, 0, 0, 0, 5],
    };
    let mut pTokenGroups: PTOKEN_GROUPS = core::ptr::null_mut();
    let mut bSidFound: BOOL = (FALSE) as BOOL;
    let mut dwSize: DWORD = 0;
    let mut i: DWORD;
    let mut hToken: HANDLE = core::ptr::null_mut();
    let mut pSid: PSID = core::ptr::null_mut();

    if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut hToken) == 0 {
        return (FALSE) as BOOL;
    }

    if GetTokenInformation(hToken, TokenGroups, core::ptr::null_mut(), 0, &mut dwSize) == 0 {
        if GetLastError() != ERROR_INSUFFICIENT_BUFFER {
            CloseHandle(hToken);
            return (FALSE) as BOOL;
        }
    }

    pTokenGroups = malloc(dwSize as usize) as PTOKEN_GROUPS;
    if pTokenGroups.is_null() {
        CloseHandle(hToken);
        return (FALSE) as BOOL;
    }

    if GetTokenInformation(hToken, TokenGroups, pTokenGroups as PVOID, dwSize, &mut dwSize) == 0 {
        free(pTokenGroups as *mut core::ffi::c_void);
        CloseHandle(hToken);
        return (FALSE) as BOOL;
    }

    CloseHandle(hToken);

    if AllocateAndInitializeSid(&mut SidAuthority, 2, SECURITY_BUILTIN_DOMAIN_RID,
                                  DOMAIN_ALIAS_RID_ADMINS, 0, 0, 0, 0, 0, 0, &mut pSid) == 0 {
        free(pTokenGroups as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < (*pTokenGroups).GroupCount {
        if EqualSid(pSid, (*(&raw mut (*pTokenGroups).Groups as *mut SID_AND_ATTRIBUTES).offset(i as isize)).Sid) != 0 {
            bSidFound = (TRUE) as BOOL;
            break;
        }
        i = i.wrapping_add(1);
    }

    free(pTokenGroups as *mut core::ffi::c_void);
    FreeSid(pSid);

    bSidFound
}

#[no_mangle]
pub unsafe extern "system" fn NeedRebootInit() -> DWORD {
    FIXME!("(VOID): stub\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn NeedReboot(dwRebootCheck: DWORD) -> BOOL {
    FIXME!("(%ld): stub\n", dwRebootCheck);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn OpenINFEngineA(
    pszInfFilename: LPCSTR,
    pszInstallSection: LPCSTR,
    dwFlags: DWORD,
    phInf: *mut HINF,
    pvReserved: PVOID,
) -> HRESULT {
    TRACE!("(%s, %s, %ld, %p, %p)\n", debugstr_a(pszInfFilename), debugstr_a(pszInstallSection), dwFlags, phInf, pvReserved);
    let mut filenameW: _UNICODE_STRING = core::mem::zeroed();
    let mut installW: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    if pszInfFilename.is_null() || phInf.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut filenameW, pszInfFilename);
    RtlCreateUnicodeStringFromAsciiz(&raw mut installW, pszInstallSection);

    res = OpenINFEngineW(
        filenameW.Buffer as LPCWSTR,
        installW.Buffer as LPCWSTR,
        dwFlags,
        phInf,
        pvReserved,
    );

    RtlFreeUnicodeString(&raw mut filenameW);
    RtlFreeUnicodeString(&raw mut installW);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn OpenINFEngineW(pszInfFilename: LPCWSTR, pszInstallSection: LPCWSTR, dwFlags: DWORD, phInf: *mut HINF, pvReserved: PVOID) -> HRESULT {
    TRACE!("(%s, %s, %ld, %p, %p)\n", debugstr_w(pszInfFilename), debugstr_w(pszInstallSection), dwFlags, phInf, pvReserved);
    if pszInfFilename.is_null() || phInf.is_null() {
        return E_INVALIDARG;
    }

    *phInf = SetupOpenInfFileW(pszInfFilename as PCWSTR, core::ptr::null::<WCHAR>(), INF_STYLE_WIN4 as DWORD, core::ptr::null_mut::<core::ffi::c_uint>());
    if *phInf == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND as ::core::ffi::c_ulong);
    }

    set_ldids(*phInf, pszInstallSection, core::ptr::null::<WCHAR>());

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RebootCheckOnInstallA(
    hWnd: HWND,
    pszINF: LPCSTR,
    pszSec: LPCSTR,
    dwReserved: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %ld)\n", hWnd, debugstr_a(pszINF), debugstr_a(pszSec), dwReserved);
    let mut infW: _UNICODE_STRING = core::mem::zeroed();
    let mut secW: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    if pszINF.is_null() || pszSec.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&mut infW, pszINF);
    RtlCreateUnicodeStringFromAsciiz(&mut secW, pszSec);

    res = RebootCheckOnInstallW(hWnd, infW.Buffer, secW.Buffer, dwReserved);

    RtlFreeUnicodeString(&mut infW);
    RtlFreeUnicodeString(&mut secW);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn RebootCheckOnInstallW(
    hWnd: HWND,
    pszINF: LPCWSTR,
    pszSec: LPCWSTR,
    dwReserved: DWORD,
) -> HRESULT {
    FIXME!("(%p, %s, %s, %ld): stub\n", hWnd, debugstr_w(pszINF), debugstr_w(pszSec), dwReserved);
    E_FAIL
}
#[no_mangle]
pub unsafe extern "C" fn do_ocx_reg(hocx: HMODULE, do_reg: BOOL, flags: *const WCHAR, param: *const WCHAR) -> HRESULT {
    let mut reg_func: DLLREGISTER;

    if do_reg != 0 {
        reg_func = core::mem::transmute::<FARPROC, DLLREGISTER>(
            GetProcAddress(hocx as HINSTANCE, b"DllRegisterServer\0".as_ptr() as LPCSTR),
        );
    } else {
        reg_func = core::mem::transmute::<FARPROC, DLLREGISTER>(
            GetProcAddress(hocx as HINSTANCE, b"DllUnregisterServer\0".as_ptr() as LPCSTR),
        );
    }

    if reg_func.is_none() {
        return E_FAIL;
    }

    (reg_func.unwrap_unchecked())();
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn RegisterOCX(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPCSTR,
    show: INT,
) -> HRESULT {
    TRACE!("(%s)\n", debugstr_a(cmdline));
    let mut ocx_filename: LPWSTR;
    let mut str_flags: LPWSTR;
    let mut param: LPWSTR;
    let mut cmdline_copy: LPWSTR;
    let mut cmdline_ptr: LPWSTR;
    let mut cmdlineW: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let mut hr: HRESULT = E_FAIL;
    let mut hm: HMODULE = core::ptr::null_mut();

    RtlCreateUnicodeStringFromAsciiz(&raw mut cmdlineW, cmdline);

    cmdline_copy = wcsdup(cmdlineW.Buffer);
    cmdline_ptr = cmdline_copy;

    ocx_filename = get_parameter(&raw mut cmdline_ptr, ',' as WCHAR, (TRUE) as BOOL);
    'done: {
        if ocx_filename.is_null() || *ocx_filename == 0 {
            break 'done;
        }

        str_flags = get_parameter(&raw mut cmdline_ptr, ',' as WCHAR, (TRUE) as BOOL);
        param = get_parameter(&raw mut cmdline_ptr, ',' as WCHAR, (TRUE) as BOOL);

        hm = LoadLibraryExW(ocx_filename, core::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH);
        if hm.is_null() {
            break 'done;
        }

        hr = do_ocx_reg(hm, (TRUE) as BOOL, str_flags, param);
    }

    FreeLibrary(hm);
    free((cmdline_copy).cast());
    RtlFreeUnicodeString(&raw mut cmdlineW);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn SetPerUserSecValuesA(pPerUser: *mut PERUSERSECTIONA) -> HRESULT {
    TRACE!("(%p)\n", pPerUser);
    let mut perUserW: PERUSERSECTIONW = core::mem::zeroed();

    if pPerUser.is_null() {
        return E_INVALIDARG;
    }

    MultiByteToWideChar(CP_ACP, 0, (*pPerUser).szGUID.as_ptr(), -1, perUserW.szGUID.as_mut_ptr(), (ARRAY_SIZE!(perUserW.szGUID)) as i32);
    MultiByteToWideChar(CP_ACP, 0, (*pPerUser).szDispName.as_ptr(), -1, perUserW.szDispName.as_mut_ptr(), (ARRAY_SIZE!(perUserW.szDispName)) as i32);
    MultiByteToWideChar(CP_ACP, 0, (*pPerUser).szLocale.as_ptr(), -1, perUserW.szLocale.as_mut_ptr(), (ARRAY_SIZE!(perUserW.szLocale)) as i32);
    MultiByteToWideChar(CP_ACP, 0, (*pPerUser).szStub.as_ptr(), -1, perUserW.szStub.as_mut_ptr(), (ARRAY_SIZE!(perUserW.szStub)) as i32);
    MultiByteToWideChar(CP_ACP, 0, (*pPerUser).szVersion.as_ptr(), -1, perUserW.szVersion.as_mut_ptr(), (ARRAY_SIZE!(perUserW.szVersion)) as i32);
    MultiByteToWideChar(CP_ACP, 0, (*pPerUser).szCompID.as_ptr(), -1, perUserW.szCompID.as_mut_ptr(), (ARRAY_SIZE!(perUserW.szCompID)) as i32);
    perUserW.dwIsInstalled = (*pPerUser).dwIsInstalled;
    perUserW.bRollback = (*pPerUser).bRollback;

    return SetPerUserSecValuesW(&mut perUserW);
}

#[no_mangle]
pub unsafe extern "system" fn SetPerUserSecValuesW(pPerUser: *mut PERUSERSECTIONW) -> HRESULT {
    TRACE!("(%p)\n", pPerUser);
    let mut setup: HKEY = core::ptr::null_mut();
    let mut guid: HKEY = core::ptr::null_mut();

    if pPerUser.is_null() || *(&raw mut (*pPerUser).szGUID as *mut WCHAR) == 0 {
        return S_OK;
    }

    if RegCreateKeyExW(HKEY_LOCAL_MACHINE, setup_key.as_ptr(), 0, core::ptr::null_mut(), 0, KEY_WRITE,
                        core::ptr::null_mut(), &mut setup, core::ptr::null_mut()) != 0
    {
        return E_FAIL;
    }

    if RegCreateKeyExW(setup, &raw mut (*pPerUser).szGUID as *mut WCHAR as PCWSTR, 0, core::ptr::null_mut(), 0, KEY_ALL_ACCESS,
                        core::ptr::null_mut(), &mut guid, core::ptr::null_mut()) != 0
    {
        RegCloseKey(setup);
        return E_FAIL;
    }

    if *(&raw mut (*pPerUser).szStub as *mut WCHAR) != 0 {
        RegSetValueExW(guid, RUSTCONV_WSTR_BBC63FE9B901.as_ptr(), 0, REG_SZ, &raw mut (*pPerUser).szStub as *mut WCHAR as *mut BYTE,
                       (lstrlenW(&raw mut (*pPerUser).szStub as *mut WCHAR as PCWSTR) + 1) as u32 * core::mem::size_of::<WCHAR>() as u32);
    }

    if *(&raw mut (*pPerUser).szVersion as *mut WCHAR) != 0 {
        RegSetValueExW(guid, RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr(), 0, REG_SZ, &raw mut (*pPerUser).szVersion as *mut WCHAR as *mut BYTE,
                       (lstrlenW(&raw mut (*pPerUser).szVersion as *mut WCHAR as PCWSTR) + 1) as u32 * core::mem::size_of::<WCHAR>() as u32);
    }

    if *(&raw mut (*pPerUser).szLocale as *mut WCHAR) != 0 {
        RegSetValueExW(guid, RUSTCONV_WSTR_FF3CF31B44D6.as_ptr(), 0, REG_SZ, &raw mut (*pPerUser).szLocale as *mut WCHAR as *mut BYTE,
                       (lstrlenW(&raw mut (*pPerUser).szLocale as *mut WCHAR as PCWSTR) + 1) as u32 * core::mem::size_of::<WCHAR>() as u32);
    }

    if *(&raw mut (*pPerUser).szCompID as *mut WCHAR) != 0 {
        RegSetValueExW(guid, RUSTCONV_WSTR_599A95A67189.as_ptr(), 0, REG_SZ, &raw mut (*pPerUser).szCompID as *mut WCHAR as *mut BYTE,
                       (lstrlenW(&raw mut (*pPerUser).szCompID as *mut WCHAR as PCWSTR) + 1) as u32 * core::mem::size_of::<WCHAR>() as u32);
    }

    if *(&raw mut (*pPerUser).szDispName as *mut WCHAR) != 0 {
        RegSetValueExW(guid, core::ptr::null(), 0, REG_SZ, &raw mut (*pPerUser).szDispName as *mut WCHAR as LPBYTE,
                       (lstrlenW(&raw mut (*pPerUser).szDispName as *mut WCHAR as PCWSTR) + 1) as u32 * core::mem::size_of::<WCHAR>() as u32);
    }

    RegSetValueExW(guid, RUSTCONV_WSTR_506EA78A4CB4.as_ptr(), 0, REG_DWORD,
                   &raw mut (*pPerUser).dwIsInstalled as *mut DWORD as LPBYTE, core::mem::size_of::<DWORD>() as u32);

    RegCloseKey(guid);
    RegCloseKey(setup);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn TranslateInfStringA(
    pszInfFilename: LPCSTR,
    pszInstallSection: LPCSTR,
    pszTranslateSection: LPCSTR,
    pszTranslateKey: LPCSTR,
    pszBuffer: LPSTR,
    dwBufferSize: DWORD,
    pdwRequiredSize: PDWORD,
    pvReserved: PVOID,
) -> HRESULT {
    TRACE!("(%s, %s, %s, %s, %p, %ld, %p, %p)\n", debugstr_a(pszInfFilename), debugstr_a(pszInstallSection), debugstr_a(pszTranslateSection), debugstr_a(pszTranslateKey), pszBuffer, dwBufferSize, pdwRequiredSize, pvReserved);
    let mut filenameW: _UNICODE_STRING = core::mem::zeroed();
    let mut installW: _UNICODE_STRING = core::mem::zeroed();
    let mut translateW: _UNICODE_STRING = core::mem::zeroed();
    let mut keyW: _UNICODE_STRING = core::mem::zeroed();
    let mut bufferW: LPWSTR;
    let mut res: HRESULT;
    let mut len: DWORD = 0;

    if pszInfFilename.is_null()
        || pszTranslateSection.is_null()
        || pszTranslateKey.is_null()
        || pdwRequiredSize.is_null()
    {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&mut filenameW, pszInfFilename);
    RtlCreateUnicodeStringFromAsciiz(&mut installW, pszInstallSection);
    RtlCreateUnicodeStringFromAsciiz(&mut translateW, pszTranslateSection);
    RtlCreateUnicodeStringFromAsciiz(&mut keyW, pszTranslateKey);

    res = TranslateInfStringW(
        filenameW.Buffer as LPCWSTR,
        installW.Buffer as LPCWSTR,
        translateW.Buffer as LPCWSTR,
        keyW.Buffer as LPCWSTR,
        core::ptr::null_mut(),
        dwBufferSize,
        &mut len,
        core::ptr::null_mut(),
    );

    if res == S_OK {
        bufferW = malloc(len as usize * core::mem::size_of::<u16>()) as LPWSTR;

        res = TranslateInfStringW(
            filenameW.Buffer as LPCWSTR,
            installW.Buffer as LPCWSTR,
            translateW.Buffer as LPCWSTR,
            keyW.Buffer as LPCWSTR,
            bufferW,
            len,
            &mut len,
            core::ptr::null_mut(),
        );
        if res == S_OK {
            *pdwRequiredSize = WideCharToMultiByte(
                CP_ACP,
                0,
                bufferW as LPCWSTR,
                -1,
                core::ptr::null_mut(),
                0,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD;

            if dwBufferSize >= *pdwRequiredSize {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    bufferW as LPCWSTR,
                    -1,
                    pszBuffer,
                    dwBufferSize as i32,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
            } else {
                res = E_NOT_SUFFICIENT_BUFFER;
            }
        }

        free(bufferW as *mut core::ffi::c_void);
    }

    RtlFreeUnicodeString(&mut filenameW);
    RtlFreeUnicodeString(&mut installW);
    RtlFreeUnicodeString(&mut translateW);
    RtlFreeUnicodeString(&mut keyW);

    res
}

#[no_mangle]
pub unsafe extern "system" fn TranslateInfStringW(
    pszInfFilename: LPCWSTR,
    pszInstallSection: LPCWSTR,
    pszTranslateSection: LPCWSTR,
    pszTranslateKey: LPCWSTR,
    pszBuffer: LPWSTR,
    dwBufferSize: DWORD,
    pdwRequiredSize: PDWORD,
    pvReserved: PVOID,
) -> HRESULT {
    TRACE!("(%s, %s, %s, %s, %p, %ld, %p, %p)\n", debugstr_w(pszInfFilename), debugstr_w(pszInstallSection), debugstr_w(pszTranslateSection), debugstr_w(pszTranslateKey), pszBuffer, dwBufferSize, pdwRequiredSize, pvReserved);
    let mut hInf: HINF = core::ptr::null_mut();
    let mut hret: HRESULT = S_OK;

    if pszInfFilename.is_null()
        || pszTranslateSection.is_null()
        || pszTranslateKey.is_null()
        || pdwRequiredSize.is_null()
    {
        return E_INVALIDARG;
    }

    hInf = SetupOpenInfFileW(
        pszInfFilename,
        core::ptr::null(),
        INF_STYLE_WIN4,
        core::ptr::null_mut(),
    );
    if hInf == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }

    set_ldids(hInf, pszInstallSection, core::ptr::null());

    if SetupGetLineTextW(
        core::ptr::null_mut(),
        hInf,
        pszTranslateSection,
        pszTranslateKey,
        pszBuffer,
        dwBufferSize,
        pdwRequiredSize,
    ) == 0
    {
        if dwBufferSize < *pdwRequiredSize {
            hret = E_NOT_SUFFICIENT_BUFFER;
        } else {
            hret = SPAPI_E_LINE_NOT_FOUND;
        }
    }

    SetupCloseInfFile(hInf);
    return hret;
}

#[no_mangle]
pub unsafe extern "system" fn TranslateInfStringExA(
    hInf: HINF,
    pszInfFilename: LPCSTR,
    pszTranslateSection: LPCSTR,
    pszTranslateKey: LPCSTR,
    pszBuffer: LPSTR,
    dwBufferSize: DWORD,
    pdwRequiredSize: PDWORD,
    pvReserved: PVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %p, %ld, %p, %p)\n", hInf, debugstr_a(pszInfFilename), debugstr_a(pszTranslateSection), debugstr_a(pszTranslateKey), pszBuffer, dwBufferSize, pdwRequiredSize, pvReserved);
    let mut filenameW: _UNICODE_STRING = core::mem::zeroed();
    let mut sectionW: _UNICODE_STRING = core::mem::zeroed();
    let mut keyW: _UNICODE_STRING = core::mem::zeroed();
    let mut bufferW: LPWSTR;
    let mut res: HRESULT;
    let mut len: DWORD = 0;

    if pszInfFilename.is_null()
        || pszTranslateSection.is_null()
        || pszTranslateKey.is_null()
        || pdwRequiredSize.is_null()
    {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut filenameW, pszInfFilename);
    RtlCreateUnicodeStringFromAsciiz(&raw mut sectionW, pszTranslateSection);
    RtlCreateUnicodeStringFromAsciiz(&raw mut keyW, pszTranslateKey);

    res = TranslateInfStringExW(
        hInf,
        filenameW.Buffer as LPCWSTR,
        sectionW.Buffer as LPCWSTR,
        keyW.Buffer as LPCWSTR,
        core::ptr::null_mut(),
        0,
        &raw mut len,
        core::ptr::null_mut(),
    );

    if res == S_OK {
        bufferW = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as LPWSTR;

        res = TranslateInfStringExW(
            hInf,
            filenameW.Buffer as LPCWSTR,
            sectionW.Buffer as LPCWSTR,
            keyW.Buffer as LPCWSTR,
            bufferW,
            len,
            &raw mut len,
            core::ptr::null_mut(),
        );

        if res == S_OK {
            *pdwRequiredSize = WideCharToMultiByte(
                CP_ACP,
                0,
                bufferW as LPCWSTR,
                -1,
                core::ptr::null_mut(),
                0,
                core::ptr::null(),
                core::ptr::null_mut(),
            ) as DWORD;

            if dwBufferSize >= *pdwRequiredSize {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    bufferW as LPCWSTR,
                    -1,
                    pszBuffer,
                    dwBufferSize as core::ffi::c_int,
                    core::ptr::null(),
                    core::ptr::null_mut(),
                );
            } else {
                res = E_NOT_SUFFICIENT_BUFFER;
            }
        }

        free(bufferW as *mut core::ffi::c_void);
    }

    RtlFreeUnicodeString(&raw mut filenameW);
    RtlFreeUnicodeString(&raw mut sectionW);
    RtlFreeUnicodeString(&raw mut keyW);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn TranslateInfStringExW(
    hInf: HINF,
    pszInfFilename: LPCWSTR,
    pszTranslateSection: LPCWSTR,
    pszTranslateKey: LPCWSTR,
    pszBuffer: LPWSTR,
    dwBufferSize: DWORD,
    pdwRequiredSize: PDWORD,
    pvReserved: PVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %p, %ld, %p, %p)\n", hInf, debugstr_w(pszInfFilename), debugstr_w(pszTranslateSection), debugstr_w(pszTranslateKey), pszBuffer, dwBufferSize, pdwRequiredSize, pvReserved);
    if hInf.is_null()
        || pszInfFilename.is_null()
        || pszTranslateSection.is_null()
        || pszTranslateKey.is_null()
    {
        return E_INVALIDARG;
    }

    if SetupGetLineTextW(
        core::ptr::null_mut(),
        hInf,
        pszTranslateSection as PCWSTR,
        pszTranslateKey as PCWSTR,
        pszBuffer as PWSTR,
        dwBufferSize,
        pdwRequiredSize,
    ) == 0
    {
        if dwBufferSize < *pdwRequiredSize {
            return E_NOT_SUFFICIENT_BUFFER;
        }

        return SPAPI_E_LINE_NOT_FOUND;
    }

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn UserInstStubWrapperA(
    hWnd: HWND,
    hInstance: HINSTANCE,
    pszParms: LPSTR,
    nShow: INT,
) -> HRESULT {
    TRACE!("(%p, %p, %s, %i)\n", hWnd, hInstance, debugstr_a(pszParms), nShow);
    let mut parmsW: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    if pszParms.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&mut parmsW, pszParms);

    res = UserInstStubWrapperW(hWnd, hInstance, parmsW.Buffer, nShow);

    RtlFreeUnicodeString(&mut parmsW);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn UserInstStubWrapperW(
    hWnd: HWND,
    hInstance: HINSTANCE,
    pszParms: LPWSTR,
    nShow: INT,
) -> HRESULT {
    let mut setup: HKEY = core::ptr::null_mut();
    let mut guid: HKEY = core::ptr::null_mut();
    let mut stub: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut size: DWORD = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as DWORD;
    let mut hr: HRESULT = S_OK;
    let mut res: BOOL;

    if pszParms.is_null() || *pszParms == 0 {
        return E_INVALIDARG;
    }

    if RegOpenKeyExW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_E27F441F9F2A.as_ptr() as LPCWSTR, 0, KEY_READ, &mut setup) != 0 {
        return E_FAIL;
    }

    if RegOpenKeyExW(setup, pszParms as LPCWSTR, 0, KEY_READ, &mut guid) != 0 {
        RegCloseKey(setup);
        return E_FAIL;
    }

    res = RegQueryValueExW(guid, RUSTCONV_WSTR_E27F441F9F2A.as_ptr() as LPCWSTR, core::ptr::null_mut(), core::ptr::null_mut(), stub.as_mut_ptr() as LPBYTE, &mut size) as BOOL;
    if res != 0 || stub[0] == 0 {
        // goto done
        RegCloseKey(setup);
        RegCloseKey(guid);
        return hr;
    }

    /* launch the user stub wrapper */
    hr = launch_exe(stub.as_ptr() as LPCWSTR, core::ptr::null(), core::ptr::null_mut());

    RegCloseKey(setup);
    RegCloseKey(guid);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn UserUnInstStubWrapperA(
    hWnd: HWND,
    hInstance: HINSTANCE,
    pszParms: LPSTR,
    nShow: INT,
) -> HRESULT {
    TRACE!("(%p, %p, %s, %i)\n", hWnd, hInstance, debugstr_a(pszParms), nShow);
    let mut parmsW: _UNICODE_STRING = core::mem::zeroed();
    let mut res: HRESULT;

    if pszParms.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut parmsW, pszParms as LPCSTR);

    res = UserUnInstStubWrapperW(hWnd, hInstance, parmsW.Buffer as LPWSTR, nShow);

    RtlFreeUnicodeString(&raw mut parmsW);

    return res;
}

#[no_mangle]
pub unsafe extern "system" fn UserUnInstStubWrapperW(
    hWnd: HWND,
    hInstance: HINSTANCE,
    pszParms: LPWSTR,
    nShow: INT,
) -> HRESULT {
    FIXME!("(%p, %p, %s, %i): stub\n", hWnd, hInstance, debugstr_w(pszParms), nShow);
    E_FAIL
}
