use crate::advpack::install::ExecuteCabW;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1B9334FEECE6: [u16; 2] = [0x0022u16, 0x0000];
pub static RUSTCONV_WSTR_2B585AE3D008: [u16; 13] = [
    0x0025u16, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0052, 0x006F, 0x006F,
    0x0074, 0x0025, 0x0000,
];
pub static RUSTCONV_WSTR_3A9B02626252: [u16; 4] = [0x0061u16, 0x0076, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_5DABAFBFEA38: [u16; 8] = [0x0052u16, 0x0045, 0x0047, 0x0049, 0x004E, 0x0053, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_96277DFBE0C8: [u16; 8] = [0x0053u16, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_A8A4164BEF51: [u16; 10] = [0x005Fu16, 0x004D, 0x004F, 0x0044, 0x005F, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000];
pub static RUSTCONV_WSTR_DA8B949B3C6E: [u16; 14] = [
    0x005Fu16, 0x0053, 0x0059, 0x0053, 0x005F, 0x004D, 0x004F, 0x0044, 0x005F, 0x0050,
    0x0041, 0x0054, 0x0048, 0x0000,
];
pub static RUSTCONV_WSTR_FD1B96BF0940: [u16; 11] = [
    0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0052, 0x006F, 0x006F, 0x0074,
    0x0000,
];

use core::ffi::c_void;

unsafe extern "C" fn get_temp_ini_path(name: LPWSTR) -> BOOL {
    let mut tmp_dir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    // C `if (!GetTempPathW(..))`: the Rust `!` on a DWORD is a bitwise NOT, so
    // `!GetTempPathW(..) == 0` held only for 0xFFFFFFFF and a failure went unnoticed.
    if GetTempPathW(
        ARRAY_SIZE!(tmp_dir),
        tmp_dir.as_mut_ptr(),
    ) == 0 {
        return (FALSE) as BOOL;
    }

    if GetTempFileNameW(
        tmp_dir.as_mut_ptr(),
        RUSTCONV_WSTR_3A9B02626252.as_ptr(),
        0,
        name,
    ) == 0 {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn create_tmp_ini_file(hm: HMODULE, ini_file: *mut WCHAR) -> BOOL {
    let mut hrsrc: HRSRC;
    let mut hmem: HGLOBAL = core::ptr::null_mut();
    let mut rsrc_size: DWORD;
    let mut bytes_written: DWORD = 0;
    let mut rsrc_data: *mut core::ffi::c_void;
    let mut hf: HANDLE = INVALID_HANDLE_VALUE;

    'error: {
        if get_temp_ini_path(ini_file) == 0 {
            ERR!("Can't get temp ini file path\n");
            break 'error;
        }

        hrsrc = FindResourceW(hm, RUSTCONV_WSTR_5DABAFBFEA38.as_ptr(), RUSTCONV_WSTR_5DABAFBFEA38.as_ptr());
        if hrsrc.is_null() {
            ERR!("Can't find REGINST resource\n");
            break 'error;
        }

        rsrc_size = SizeofResource(hm, hrsrc);
        hmem = LoadResource(hm, hrsrc);
        rsrc_data = LockResource(hmem);

        if rsrc_data.is_null() || rsrc_size == 0 {
            ERR!("Can't load REGINST resource\n");
            break 'error;
        }

        hf = CreateFileW(
            ini_file,
            GENERIC_WRITE,
            0,
            core::ptr::null_mut(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            core::ptr::null_mut(),
        );
        if hf == INVALID_HANDLE_VALUE {
            ERR!("Unable to create temp ini file\n");
            break 'error;
        }
        if WriteFile(hf, rsrc_data, rsrc_size, &mut bytes_written, core::ptr::null_mut()) == 0
            || rsrc_size != bytes_written
        {
            ERR!("Write failed\n");
            break 'error;
        }
        FreeResource(hmem);
        CloseHandle(hf);
        return (TRUE) as BOOL;
    }
    if !hmem.is_null() {
        FreeResource(hmem);
    }
    if hf != INVALID_HANDLE_VALUE {
        CloseHandle(hf);
    }
    (FALSE as i32)
}
unsafe extern "C" fn strentry_atow(aentry: *const STRENTRYA, wentry: *mut STRENTRYW) {
    let mut name_len: DWORD;
    let mut val_len: DWORD;

    name_len = MultiByteToWideChar(
        CP_ACP,
        0,
        (*aentry).pszName,
        -1,
        core::ptr::null_mut(),
        0,
    ) as DWORD;
    val_len = MultiByteToWideChar(
        CP_ACP,
        0,
        (*aentry).pszValue,
        -1,
        core::ptr::null_mut(),
        0,
    ) as DWORD;

    (*wentry).pszName = malloc(name_len as usize * core::mem::size_of::<WCHAR>()) as LPWSTR;
    (*wentry).pszValue = malloc(val_len as usize * core::mem::size_of::<WCHAR>()) as LPWSTR;

    MultiByteToWideChar(
        CP_ACP,
        0,
        (*aentry).pszName,
        -1,
        (*wentry).pszName,
        name_len as i32,
    );
    MultiByteToWideChar(
        CP_ACP,
        0,
        (*aentry).pszValue,
        -1,
        (*wentry).pszValue,
        val_len as i32,
    );
}

unsafe extern "C" fn strtable_atow(atable: *const STRTABLEA) -> *mut STRTABLEW {
    let mut wtable: *mut STRTABLEW = core::ptr::null_mut::<STRTABLEW>();
    let mut j: DWORD;
    wtable = malloc(core::mem::size_of::<STRTABLEW>() as size_t) as *mut STRTABLEW;
    (*wtable).pse = malloc(
        ((*atable).cEntries as size_t).wrapping_mul(core::mem::size_of::<STRENTRYW>() as size_t),
    ) as *mut STRENTRYW;
    (*wtable).cEntries = (*atable).cEntries;

    j = 0;
    while j < (*wtable).cEntries {
        strentry_atow(
            (*atable).pse.offset(j as isize) as *mut STRENTRYA,
            (*wtable).pse.offset(j as isize) as *mut STRENTRYW,
        );
        j = j.wrapping_add(1);
    }

    return wtable;
}

unsafe extern "C" fn free_strtable(wtable: *mut STRTABLEW) {
    let mut j: DWORD = 0;
    while j < (*wtable).cEntries {
        free((*(*wtable).pse.offset(j as isize)).pszName as *mut core::ffi::c_void);
        free((*(*wtable).pse.offset(j as isize)).pszValue as *mut core::ffi::c_void);
        j = j.wrapping_add(1);
    }
    free((*wtable).pse as *mut core::ffi::c_void);
    free(wtable as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn RegInstallA(hm: HMODULE, pszSection: LPCSTR, pstTable: *const STRTABLEA) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", hm, debugstr_a(pszSection), pstTable);
    let mut section: _UNICODE_STRING = core::mem::zeroed();
    let mut wtable: *mut STRTABLEW;
    let mut hr: HRESULT;

    if !pstTable.is_null() {
        wtable = strtable_atow(pstTable);
    } else {
        wtable = core::ptr::null_mut();
    }

    RtlCreateUnicodeStringFromAsciiz(&mut section, pszSection);

    hr = RegInstallW(hm, section.Buffer as LPCWSTR, wtable);

    if !pstTable.is_null() {
        free_strtable(wtable);
    }

    RtlFreeUnicodeString(&mut section);

    return hr;
}

unsafe extern "C" fn write_predefined_strings(hm: HMODULE, ini_path: LPCWSTR) -> HRESULT {
    let mut mod_path: [WCHAR; (MAX_PATH + 2) as _] = [0; (MAX_PATH + 2) as _];
    let mut sys_mod_path: [WCHAR; (MAX_PATH + 2) as _] = [0; (MAX_PATH + 2) as _];
    let mut sys_root: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    *(mod_path.as_mut_ptr()) = '"' as u16;
    if GetModuleFileNameW(hm, mod_path.as_mut_ptr().add(1), (ARRAY_SIZE!(&mod_path) - 2) as DWORD) == 0 {
        return E_FAIL;
    }

    lstrcatW(mod_path.as_mut_ptr(), RUSTCONV_WSTR_1B9334FEECE6.as_ptr());
    WritePrivateProfileStringW(RUSTCONV_WSTR_96277DFBE0C8.as_ptr(), RUSTCONV_WSTR_A8A4164BEF51.as_ptr(), mod_path.as_ptr(), ini_path);

    *(sys_root.as_mut_ptr()) = 0;
    GetEnvironmentVariableW(RUSTCONV_WSTR_FD1B96BF0940.as_ptr(), sys_root.as_mut_ptr(), ARRAY_SIZE!(&sys_root) as DWORD);

    if wcsnicmp(sys_root.as_ptr(), mod_path.as_ptr().add(1), lstrlenW(sys_root.as_ptr()) as size_t) == 0 {
        *(sys_mod_path.as_mut_ptr()) = '"' as u16;
        lstrcpyW(sys_mod_path.as_mut_ptr().add(1), RUSTCONV_WSTR_2B585AE3D008.as_ptr());
        lstrcatW(sys_mod_path.as_mut_ptr(), mod_path.as_ptr().add(1 + lstrlenW(sys_root.as_ptr()) as usize));
    } else {
        lstrcpyW(sys_mod_path.as_mut_ptr(), mod_path.as_ptr());
    }

    WritePrivateProfileStringW(RUSTCONV_WSTR_96277DFBE0C8.as_ptr(), RUSTCONV_WSTR_DA8B949B3C6E.as_ptr(), sys_mod_path.as_ptr(), ini_path);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn RegInstallW(
    hm: HMODULE,
    pszSection: LPCWSTR,
    pstTable: *const STRTABLEW,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", hm, debugstr_w(pszSection), pstTable);
    let mut i: u32;
    let mut cabinfo: CABINFOW = core::mem::zeroed();
    let mut tmp_ini_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut hr: HRESULT = E_FAIL;

    'done: {
        if create_tmp_ini_file(hm, tmp_ini_path.as_mut_ptr()) == 0 {
            return E_FAIL;
        }

        if write_predefined_strings(hm, tmp_ini_path.as_ptr()) != S_OK {
            break 'done;
        }

        /* Write the additional string table */
        if !pstTable.is_null() {
            i = 0;
            while i < (*pstTable).cEntries {
                let mut tmp_value: [WCHAR; (MAX_PATH + 2) as _] =
                    [0; (MAX_PATH + 2) as _];

                tmp_value[0] = '"' as WCHAR;
                lstrcpyW(
                    tmp_value.as_mut_ptr().add(1),
                    (*(*pstTable).pse.add(i as usize)).pszValue,
                );
                lstrcatW(tmp_value.as_mut_ptr(), RUSTCONV_WSTR_1B9334FEECE6.as_ptr() as LPCWSTR);

                WritePrivateProfileStringW(
                    RUSTCONV_WSTR_96277DFBE0C8.as_ptr() as LPCWSTR,
                    (*(*pstTable).pse.add(i as usize)).pszName,
                    tmp_value.as_ptr(),
                    tmp_ini_path.as_ptr(),
                );
                i += 1;
            }
        }

        /* flush cache */
        WritePrivateProfileStringW(
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null(),
            tmp_ini_path.as_ptr(),
        );

        /* FIXME: read AdvOptions val for dwFlags */
        ZeroMemory!(
            &mut cabinfo as *mut CABINFOW as *mut core::ffi::c_void,
            core::mem::size_of::<CABINFOW>(),
        );
        cabinfo.pszInf = tmp_ini_path.as_mut_ptr();
        cabinfo.pszSection = pszSection as LPWSTR;
        cabinfo.dwFlags = (core::mem::size_of::<CABINFOW>()) as _;

        hr = ExecuteCabW(core::ptr::null_mut(), &mut cabinfo, core::ptr::null_mut());
    }

    DeleteFileW(tmp_ini_path.as_ptr());

    hr
}

#[no_mangle]
pub unsafe extern "system" fn RegRestoreAllA(
    hWnd: HWND,
    pszTitleString: LPSTR,
    hkBackupKey: HKEY,
) -> HRESULT {
    TRACE!("(%p, %s, %p)\n", hWnd, debugstr_a(pszTitleString), hkBackupKey);
    let mut title: _UNICODE_STRING = core::mem::zeroed();
    let mut hr: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(&mut title, pszTitleString as LPCSTR);

    hr = RegRestoreAllW(hWnd, title.Buffer as LPWSTR, hkBackupKey);

    RtlFreeUnicodeString(&mut title);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RegRestoreAllW(
    hWnd: HWND,
    pszTitleString: LPWSTR,
    hkBackupKey: HKEY,
) -> HRESULT {
    FIXME!("(%p, %s, %p) stub\n", hWnd, debugstr_w(pszTitleString), hkBackupKey);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn RegSaveRestoreA(
    hWnd: HWND,
    pszTitleString: LPCSTR,
    hkBackupKey: HKEY,
    pcszRootKey: LPCSTR,
    pcszSubKey: LPCSTR,
    pcszValueName: LPCSTR,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %p, %s, %s, %s, %ld)\n", hWnd, debugstr_a(pszTitleString), hkBackupKey, debugstr_a(pcszRootKey), debugstr_a(pcszSubKey), debugstr_a(pcszValueName), dwFlags);
    let mut title: _UNICODE_STRING = core::mem::zeroed();
    let mut root: _UNICODE_STRING = core::mem::zeroed();
    let mut subkey: _UNICODE_STRING = core::mem::zeroed();
    let mut value: _UNICODE_STRING = core::mem::zeroed();
    let mut hr: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(title), pszTitleString);
    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(root), pcszRootKey);
    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(subkey), pcszSubKey);
    RtlCreateUnicodeStringFromAsciiz(core::ptr::addr_of_mut!(value), pcszValueName);

    hr = RegSaveRestoreW(
        hWnd,
        title.Buffer as LPCWSTR,
        hkBackupKey,
        root.Buffer as LPCWSTR,
        subkey.Buffer as LPCWSTR,
        value.Buffer as LPCWSTR,
        dwFlags,
    );

    RtlFreeUnicodeString(core::ptr::addr_of_mut!(title));
    RtlFreeUnicodeString(core::ptr::addr_of_mut!(root));
    RtlFreeUnicodeString(core::ptr::addr_of_mut!(subkey));
    RtlFreeUnicodeString(core::ptr::addr_of_mut!(value));

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RegSaveRestoreW(
    hWnd: HWND,
    pszTitleString: LPCWSTR,
    hkBackupKey: HKEY,
    pcszRootKey: LPCWSTR,
    pcszSubKey: LPCWSTR,
    pcszValueName: LPCWSTR,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p, %s, %p, %s, %s, %s, %ld): stub\n", hWnd, debugstr_w(pszTitleString), hkBackupKey, debugstr_w(pcszRootKey), debugstr_w(pcszSubKey), debugstr_w(pcszValueName), dwFlags);
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn RegSaveRestoreOnINFA(
    hWnd: HWND,
    pszTitle: LPCSTR,
    pszINF: LPCSTR,
    pszSection: LPCSTR,
    hHKLMBackKey: HKEY,
    hHKCUBackKey: HKEY,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %p, %p, %ld)\n", hWnd, debugstr_a(pszTitle), debugstr_a(pszINF), debugstr_a(pszSection), hHKLMBackKey, hHKCUBackKey, dwFlags);
    let mut title: _UNICODE_STRING = core::mem::zeroed();
    let mut inf: _UNICODE_STRING = core::mem::zeroed();
    let mut section: _UNICODE_STRING = core::mem::zeroed();
    let mut hr: HRESULT;

    RtlCreateUnicodeStringFromAsciiz(&raw mut title, pszTitle);
    RtlCreateUnicodeStringFromAsciiz(&raw mut inf, pszINF);
    RtlCreateUnicodeStringFromAsciiz(&raw mut section, pszSection);

    hr = RegSaveRestoreOnINFW(
        hWnd,
        title.Buffer as LPCWSTR,
        inf.Buffer as LPCWSTR,
        section.Buffer as LPCWSTR,
        hHKLMBackKey,
        hHKCUBackKey,
        dwFlags,
    );

    RtlFreeUnicodeString(&raw mut title);
    RtlFreeUnicodeString(&raw mut inf);
    RtlFreeUnicodeString(&raw mut section);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn RegSaveRestoreOnINFW(
    hWnd: HWND,
    pszTitle: LPCWSTR,
    pszINF: LPCWSTR,
    pszSection: LPCWSTR,
    hHKLMBackKey: HKEY,
    hHKCUBackKey: HKEY,
    dwFlags: DWORD,
) -> HRESULT {
    FIXME!("(%p, %s, %s, %s, %p, %p, %ld): stub\n", hWnd, debugstr_w(pszTitle), debugstr_w(pszINF), debugstr_w(pszSection), hHKLMBackKey, hHKCUBackKey, dwFlags);
    E_FAIL
}
