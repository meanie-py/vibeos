use crate::advpack::files::DelNodeW;
use crate::advpack::files::ExtractFilesW;
use crate::advpack::advpack::IsNTAdmin;
use crate::advpack::advpack::SetPerUserSecValuesW;
use crate::advpack::advpack::do_ocx_reg;
use crate::advpack::advpack::set_ldids;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1F7A38F3D6FA: [u16; 8] = [0x0056u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_245C5C37901F: [u16; 17] = [
    0x0043u16, 0x0068, 0x0065, 0x0063, 0x006B, 0x0041, 0x0064, 0x006D, 0x0069, 0x006E,
    0x0052, 0x0069, 0x0067, 0x0068, 0x0074, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_2A286D8B6EB9: [u16; 8] = [0x0044u16, 0x0065, 0x006C, 0x0044, 0x0069, 0x0072, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_422151473ACA: [u16; 5] = [0x005Cu16, 0x0049, 0x004E, 0x0046, 0x0000];
pub static RUSTCONV_WSTR_4296FC6C06EF: [u16; 20] = [
    0x0052u16, 0x0075, 0x006E, 0x0050, 0x0072, 0x0065, 0x0053, 0x0065, 0x0074, 0x0075,
    0x0070, 0x0043, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_506EA78A4CB4: [u16; 12] = [
    0x0049u16, 0x0073, 0x0049, 0x006E, 0x0073, 0x0074, 0x0061, 0x006C, 0x006C, 0x0065,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_589C5A4CCE8E: [u16; 15] = [
    0x0050u16, 0x0065, 0x0072, 0x0055, 0x0073, 0x0065, 0x0072, 0x0049, 0x006E, 0x0073,
    0x0074, 0x0061, 0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_599A95A67189: [u16; 12] = [
    0x0043u16, 0x006F, 0x006D, 0x0070, 0x006F, 0x006E, 0x0065, 0x006E, 0x0074, 0x0049,
    0x0044, 0x0000,
];
pub static RUSTCONV_WSTR_8818B14F83FD: [u16; 21] = [
    0x0052u16, 0x0075, 0x006E, 0x0050, 0x006F, 0x0073, 0x0074, 0x0053, 0x0065, 0x0074,
    0x0075, 0x0070, 0x0043, 0x006F, 0x006D, 0x006D, 0x0061, 0x006E, 0x0064, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_A8A6ECEDC8F5: [u16; 15] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0049, 0x006E, 0x0073,
    0x0074, 0x0061, 0x006C, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_B242AF06724D: [u16; 12] = [
    0x0044u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x004E, 0x0061, 0x006D,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_B4A49F2FB48D: [u16; 13] = [
    0x0052u16, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0065, 0x0072, 0x004F, 0x0043,
    0x0058, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_B7FC02907B1F: [u16; 2] = [0x005Cu16, 0x0000];
pub static RUSTCONV_WSTR_BBC63FE9B901: [u16; 9] = [0x0053u16, 0x0074, 0x0075, 0x0062, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static RUSTCONV_WSTR_C0A6B47AC6CD: [u16; 5] = [0x0047u16, 0x0055, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_FF3CF31B44D6: [u16; 7] = [0x004Cu16, 0x006F, 0x0063, 0x0061, 0x006C, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(advpack): debug-channel macro, no Rust declaration emitted.

pub const SPAPI_ERROR: u32 = 0xE000_0000;

pub const SPAPI_PREFIX: u32 = 0x800F_0000;

pub const SPAPI_MASK: u32 = 0xFFFF;

// HRESULT_FROM_SPAPI(x) and ADV_HRESULT(x) are function-like macros: inlined by the functions.

pub const ADV_SUCCESS: i32 = 0;

pub const ADV_FAILURE: i32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ADVInfo {
    pub hinf: HINF,
    pub inf_path: LPWSTR,
    pub inf_filename: LPWSTR,
    pub install_sec: LPWSTR,
    pub working_dir: LPWSTR,
    pub flags: DWORD,
    pub need_reboot: BOOL,
}

pub type iterate_fields_func =
    Option<unsafe extern "C" fn(hinf: HINF, field: PCWSTR, arg: *const core::ffi::c_void) -> HRESULT>;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SETUPCOMMAND_PARAMS {
    pub hwnd: HWND,
    pub title: LPCSTR,
    pub inf_name: LPCSTR,
    pub dir: LPCSTR,
    pub section_name: LPCSTR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SETUPCOMMAND_PARAMSW {
    pub hwnd: HWND,
    pub title: LPCWSTR,
    pub inf_name: LPCWSTR,
    pub dir: LPCWSTR,
    pub section_name: LPCWSTR,
}

unsafe extern "C" fn del_dirs_callback(hinf: HINF, field: PCWSTR, arg: *const core::ffi::c_void) -> HRESULT {
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut size: DWORD = 0;

    let mut ok: BOOL = SetupFindFirstLineW(hinf, field, core::ptr::null_mut(), core::ptr::addr_of_mut!(context));

    while ok != 0 {
        'body: {
            let mut directory: [WCHAR; (MAX_INF_STRING_LENGTH) as _] = [0; (MAX_INF_STRING_LENGTH) as _];

            if SetupGetLineTextW(
                core::ptr::addr_of_mut!(context),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(directory) as *mut WCHAR,
                MAX_INF_STRING_LENGTH as DWORD,
                core::ptr::addr_of_mut!(size),
            ) == 0
            {
                break 'body;
            }

            if DelNodeW(
                core::ptr::addr_of_mut!(directory) as *mut WCHAR as LPCWSTR,
                ADN_DEL_IF_EMPTY as DWORD,
            ) != S_OK
            {
                hr = E_FAIL;
            }
        }
        ok = SetupFindNextLine(
            core::ptr::addr_of_mut!(context),
            core::ptr::addr_of_mut!(context),
        );
    }

    return hr;
}

unsafe extern "C" fn per_user_install_callback(hinf: HINF, field: PCWSTR, arg: *const core::ffi::c_void) -> HRESULT {
    let mut per_user: PERUSERSECTIONW = core::mem::zeroed();
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut size: DWORD = 0;

    per_user.bRollback = (FALSE as i32);
    per_user.dwIsInstalled = 0;

    SetupGetLineTextW(core::ptr::null_mut(), hinf, field, RUSTCONV_WSTR_B242AF06724D.as_ptr() as PCWSTR, per_user.szDispName.as_mut_ptr(), ARRAY_SIZE!(per_user.szDispName), &mut size);

    SetupGetLineTextW(core::ptr::null_mut(), hinf, field, RUSTCONV_WSTR_1F7A38F3D6FA.as_ptr() as PCWSTR, per_user.szVersion.as_mut_ptr(), ARRAY_SIZE!(per_user.szVersion), &mut size);

    if SetupFindFirstLineW(hinf, field, RUSTCONV_WSTR_506EA78A4CB4.as_ptr() as PCWSTR, &mut context) != 0 {
        SetupGetIntField(&mut context, 1, &mut per_user.dwIsInstalled as *mut _ as PINT);
    }

    SetupGetLineTextW(core::ptr::null_mut(), hinf, field, RUSTCONV_WSTR_599A95A67189.as_ptr() as PCWSTR, per_user.szCompID.as_mut_ptr(), ARRAY_SIZE!(per_user.szCompID), &mut size);

    SetupGetLineTextW(core::ptr::null_mut(), hinf, field, RUSTCONV_WSTR_C0A6B47AC6CD.as_ptr() as PCWSTR, per_user.szGUID.as_mut_ptr(), ARRAY_SIZE!(per_user.szGUID), &mut size);

    SetupGetLineTextW(core::ptr::null_mut(), hinf, field, RUSTCONV_WSTR_FF3CF31B44D6.as_ptr() as PCWSTR, per_user.szLocale.as_mut_ptr(), ARRAY_SIZE!(per_user.szLocale), &mut size);

    SetupGetLineTextW(core::ptr::null_mut(), hinf, field, RUSTCONV_WSTR_BBC63FE9B901.as_ptr() as PCWSTR, per_user.szStub.as_mut_ptr(), ARRAY_SIZE!(per_user.szStub), &mut size);

    return SetPerUserSecValuesW(&mut per_user);
}

unsafe extern "C" fn register_ocxs_callback(hinf: HINF, field: PCWSTR, arg: *const core::ffi::c_void) -> HRESULT {
    let mut hm: HMODULE = core::ptr::null_mut();
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    let mut ok: BOOL = SetupFindFirstLineW(hinf, field, core::ptr::null(), core::ptr::addr_of_mut!(context));

    'outer: while ok != 0 {
        let mut buffer: [WCHAR; (MAX_INF_STRING_LENGTH) as _] = [0; (MAX_INF_STRING_LENGTH) as _];

        'body: {
            /* get OCX filename */
            if SetupGetStringFieldW(
                core::ptr::addr_of_mut!(context),
                1 as DWORD,
                buffer.as_mut_ptr(),
                ARRAY_SIZE!(buffer) as DWORD,
                core::ptr::null_mut(),
            ) == 0
            {
                break 'body;
            }

            hm = LoadLibraryExW(
                buffer.as_mut_ptr() as LPCWSTR,
                core::ptr::null_mut(),
                LOAD_WITH_ALTERED_SEARCH_PATH as DWORD,
            ) as HMODULE;
            if !hm.is_null() {
                if do_ocx_reg(hm, (TRUE) as BOOL, core::ptr::null(), core::ptr::null())
                    != S_OK
                {
                    hr = E_FAIL;
                }

                FreeLibrary(hm);
            } else {
                hr = E_FAIL;
            }

            if hr < 0 {
                /* FIXME: display a message box */
                break 'outer;
            }
        }

        ok = SetupFindNextLine(
            core::ptr::addr_of_mut!(context),
            core::ptr::addr_of_mut!(context),
        );
    }

    return hr;
}

unsafe extern "C" fn run_setup_commands_callback(hinf: HINF, field: PCWSTR, arg: *const core::ffi::c_void) -> HRESULT {
    let info = arg as *const ADVInfo;
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;
    let mut size: DWORD = 0;

    let mut ok: BOOL = SetupFindFirstLineW(hinf, field, core::ptr::null(), &mut context);

    while ok != 0 {
        let mut buffer: [WCHAR; (MAX_INF_STRING_LENGTH) as _] = [0; (MAX_INF_STRING_LENGTH) as _];

        if SetupGetLineTextW(
            &mut context,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            buffer.as_mut_ptr(),
            MAX_INF_STRING_LENGTH,
            &mut size,
        ) != 0
        {
            if launch_exe(buffer.as_ptr(), (*info).working_dir, core::ptr::null_mut()) != S_OK {
                hr = E_FAIL;
            }
        }

        ok = SetupFindNextLine(&mut context, &mut context);
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn get_parameter(
    params: *mut LPWSTR,
    separator: WCHAR,
    quoted: BOOL,
) -> LPWSTR {
    let mut token: LPWSTR = *params;
    if (*params).is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }
    if quoted != 0 && *token as core::ffi::c_int == '"' as i32 {
        let mut end: *mut WCHAR = wcschr(
            token.offset(1 as isize) as *const wchar_t,
            '"' as i32 as wchar_t,
        ) as *mut WCHAR;
        if !end.is_null() {
            *end = 0 as WCHAR;
            *params = end.offset(1 as isize) as LPWSTR;
            token = token.offset(1 as isize);
        }
    }
    *params = wcschr(*params as *const wchar_t, separator as wchar_t) as LPWSTR;
    if !(*params).is_null() {
        let fresh15 = *params;
        *params = (*params).offset(1);
        *fresh15 = '\0' as i32 as WCHAR;
    }
    if *token == 0 {
        return core::ptr::null_mut::<WCHAR>();
    }
    token
}

unsafe extern "C" fn is_full_path(path: LPCWSTR) -> BOOL {
    const MIN_PATH_LEN: i32 = 3;

    if path.is_null() || lstrlenW(path) < MIN_PATH_LEN {
        return (FALSE) as BOOL;
    }

    if (*path.offset(1) as i32 == ':' as i32 && *path.offset(2) as i32 == '\\' as i32)
        || (*path.offset(0) as i32 == '\\' as i32 && *path.offset(1) as i32 == '\\' as i32)
    {
        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_field_string(
    context: *mut INFCONTEXT,
    index: DWORD,
    mut buffer: *mut WCHAR,
    static_buffer: *const WCHAR,
    size: *mut DWORD,
) -> *mut WCHAR {
    let mut required: DWORD = 0;

    if SetupGetStringFieldW(context as PINFCONTEXT, index, buffer as PWSTR, *size, &raw mut required) != 0 {
        return buffer;
    }

    if GetLastError() == ERROR_INSUFFICIENT_BUFFER as DWORD {
        /* now grow the buffer */
        if buffer != static_buffer as *mut WCHAR {
            free(buffer as *mut ::core::ffi::c_void);
        }
        buffer = malloc((required as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
        if buffer.is_null() {
            return ::core::ptr::null_mut::<WCHAR>();
        }
        *size = required;
        if SetupGetStringFieldW(context as PINFCONTEXT, index, buffer as PWSTR, *size, &raw mut required) != 0 {
            return buffer;
        }
    }

    if buffer != static_buffer as *mut WCHAR {
        free(buffer as *mut ::core::ffi::c_void);
    }
    return ::core::ptr::null_mut::<WCHAR>();
}

unsafe extern "C" fn iterate_section_fields(
    hinf: HINF,
    section: PCWSTR,
    key: PCWSTR,
    callback: iterate_fields_func,
    arg: *mut core::ffi::c_void,
) -> HRESULT {
    let mut static_buffer: [WCHAR; 200] = [0; 200];
    let mut buffer: *mut WCHAR = core::ptr::addr_of_mut!(static_buffer) as *mut WCHAR;
    let mut size: DWORD = (core::mem::size_of::<[WCHAR; 200]>()
        / core::mem::size_of::<WCHAR>()) as DWORD;
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut hr: HRESULT = E_FAIL;

    let mut ok: BOOL = SetupFindFirstLineW(hinf, section, key, &mut context);
    'done: {
        while ok != 0 {
            let mut i: UINT = 0;
            let count: UINT = SetupGetFieldCount(&mut context);

            i = 1;
            while i <= count {
                buffer = get_field_string(
                    &mut context,
                    i,
                    buffer,
                    core::ptr::addr_of_mut!(static_buffer) as *const WCHAR,
                    &mut size,
                );
                if buffer.is_null() {
                    break 'done;
                }

                hr = (callback.unwrap_unchecked())(hinf, buffer, arg);
                if hr != S_OK {
                    break 'done;
                }
                i += 1;
            }

            ok = SetupFindNextMatchLineW(&mut context, key, &mut context);
        }

        hr = S_OK;
    }

    if buffer != core::ptr::addr_of_mut!(static_buffer) as *mut WCHAR {
        free(buffer as *mut core::ffi::c_void);
    }
    hr
}

unsafe extern "C" fn check_admin_rights(info: *const ADVInfo) -> HRESULT {
    let mut check: INT = 0;
    let mut context: INFCONTEXT = core::mem::zeroed();
    let mut hr: HRESULT = S_OK;

    if SetupFindFirstLineW((*info).hinf, (*info).install_sec, RUSTCONV_WSTR_245C5C37901F.as_ptr() as PCWSTR, &mut context) == 0 {
        return S_OK;
    }

    if SetupGetIntField(&mut context, 1, &mut check) == 0 {
        return S_OK;
    }

    if check == 1 {
        hr = if IsNTAdmin(0, core::ptr::null_mut()) != 0 {
            S_OK
        } else {
            E_FAIL
        };
    }

    return hr;
}

unsafe extern "C" fn spapi_install(info: *const ADVInfo) -> HRESULT {
    let mut ret: BOOL;
    let mut res: HRESULT;
    let mut context: PVOID;

    context = SetupInitDefaultQueueCallbackEx(
        core::ptr::null_mut(),
        (INVALID_HANDLE_VALUE).cast(),
        0,
        0,
        core::ptr::null_mut(),
    );
    if context.is_null() {
        return ADV_HRESULT!(GetLastError());
    }

    ret = SetupInstallFromInfSectionW(
        core::ptr::null_mut(),
        (*info).hinf,
        (*info).install_sec as PCWSTR,
        SPINST_FILES,
        core::ptr::null_mut(),
        (*info).working_dir as PCWSTR,
        SP_COPY_NEWER,
        Some(SetupDefaultQueueCallbackW),
        context,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if ret == 0 {
        res = ADV_HRESULT!(GetLastError());
        SetupTermDefaultQueueCallback(context);

        return res;
    }

    SetupTermDefaultQueueCallback(context);

    ret = SetupInstallFromInfSectionW(
        core::ptr::null_mut(),
        (*info).hinf,
        (*info).install_sec as PCWSTR,
        SPINST_INIFILES | SPINST_REGISTRY | SPINST_REGSVR,
        HKEY_LOCAL_MACHINE,
        core::ptr::null(),
        0,
        None,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
    if ret == 0 {
        return ADV_HRESULT!(GetLastError());
    }

    return S_OK;
}

unsafe extern "C" fn adv_install(info: *mut ADVInfo) -> HRESULT {
    let mut hr: HRESULT;

    hr = check_admin_rights(info);
    if hr != S_OK {
        return hr;
    }

    hr = iterate_section_fields(
        (*info).hinf,
        (*info).install_sec,
        RUSTCONV_WSTR_4296FC6C06EF.as_ptr(),
        Some(run_setup_commands_callback),
        info as *mut ::core::ffi::c_void,
    );
    if hr != S_OK {
        return hr;
    }

    OleInitialize(core::ptr::null_mut());
    hr = iterate_section_fields(
        (*info).hinf,
        (*info).install_sec,
        RUSTCONV_WSTR_B4A49F2FB48D.as_ptr(),
        Some(register_ocxs_callback),
        core::ptr::null_mut(),
    );
    OleUninitialize();
    if hr != S_OK {
        return hr;
    }

    hr = iterate_section_fields(
        (*info).hinf,
        (*info).install_sec,
        RUSTCONV_WSTR_589C5A4CCE8E.as_ptr(),
        Some(per_user_install_callback),
        info as *mut ::core::ffi::c_void,
    );
    if hr != S_OK {
        return hr;
    }

    hr = iterate_section_fields(
        (*info).hinf,
        (*info).install_sec,
        RUSTCONV_WSTR_8818B14F83FD.as_ptr(),
        Some(run_setup_commands_callback),
        info as *mut ::core::ffi::c_void,
    );
    if hr != S_OK {
        return hr;
    }

    hr = iterate_section_fields(
        (*info).hinf,
        (*info).install_sec,
        RUSTCONV_WSTR_2A286D8B6EB9.as_ptr(),
        Some(del_dirs_callback),
        info as *mut ::core::ffi::c_void,
    );
    if hr != S_OK {
        return hr;
    }

    hr
}

unsafe extern "C" fn get_working_dir(
    info: *mut ADVInfo,
    inf_filename: LPCWSTR,
    working_dir: LPCWSTR,
) -> HRESULT {
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ptr: LPCWSTR = core::ptr::null();
    let mut len: DWORD;

    ptr = wcsrchr(inf_filename as *const wchar_t, '\\' as i32 as wchar_t) as LPCWSTR;
    if !ptr.is_null() {
        len = (ptr.offset_from(inf_filename) as core::ffi::c_longlong
            + 1 as core::ffi::c_longlong) as DWORD;
        ptr = inf_filename;
    } else if !working_dir.is_null() && *working_dir as core::ffi::c_int != 0 {
        len = (lstrlenW(working_dir) + 1 as core::ffi::c_int) as DWORD;
        ptr = working_dir;
    } else {
        GetCurrentDirectoryW(MAX_PATH as DWORD, &raw mut path as LPWSTR);
        lstrcatW(&raw mut path as LPWSTR, RUSTCONV_WSTR_B7FC02907B1F.as_ptr() as LPCWSTR);
        lstrcatW(&raw mut path as LPWSTR, inf_filename);

        if GetFileAttributesW(&raw mut path as *mut WCHAR as LPCWSTR) != INVALID_FILE_ATTRIBUTES as DWORD {
            GetCurrentDirectoryW(MAX_PATH as DWORD, &raw mut path as LPWSTR);
        } else {
            GetWindowsDirectoryW(&raw mut path as LPWSTR, MAX_PATH as UINT);
            lstrcatW(&raw mut path as LPWSTR, RUSTCONV_WSTR_422151473ACA.as_ptr() as LPCWSTR);
        }

        len = (lstrlenW(&raw mut path as *mut WCHAR as LPCWSTR) + 1 as core::ffi::c_int) as DWORD;
        ptr = &raw mut path as *mut WCHAR as LPCWSTR;
    }

    (*info).working_dir = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if (*info).working_dir.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    lstrcpynW((*info).working_dir, ptr, len as core::ffi::c_int);

    S_OK as HRESULT
}

unsafe extern "C" fn install_init(
    inf_filename: LPCWSTR,
    install_sec: LPCWSTR,
    working_dir: LPCWSTR,
    flags: DWORD,
    info: *mut ADVInfo,
) -> HRESULT {
    let mut len: DWORD;
    let mut hr: HRESULT;
    let mut ptr: LPCWSTR;
    let mut path: LPCWSTR;

    ptr = wcsrchr(inf_filename, '\\' as u16);
    if ptr.is_null() {
        ptr = inf_filename;
    }

    (*info).inf_filename = wcsdup(ptr) as LPWSTR;
    if (*info).inf_filename.is_null() {
        return E_OUTOFMEMORY;
    }

    /* FIXME: determine the proper platform to install (NTx86, etc) */
    (*info).install_sec = wcsdup(
        if !install_sec.is_null() && *install_sec != 0 {
            install_sec
        } else {
            RUSTCONV_WSTR_A8A6ECEDC8F5.as_ptr()
        },
    ) as LPWSTR;
    if (*info).install_sec.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = get_working_dir(info, inf_filename, working_dir);
    if hr < 0 {
        return hr;
    }

    len = (lstrlenW((*info).working_dir)
        + lstrlenW((*info).inf_filename)
        + 2) as DWORD;
    (*info).inf_path = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    if (*info).inf_path.is_null() {
        return E_OUTOFMEMORY;
    }

    lstrcpyW((*info).inf_path, (*info).working_dir);
    lstrcatW((*info).inf_path, RUSTCONV_WSTR_B7FC02907B1F.as_ptr());
    lstrcatW((*info).inf_path, (*info).inf_filename);

    /* RunSetupCommand opens unmodified filename parameter */
    if flags & RSC_FLAG_INF != 0 {
        path = inf_filename;
    } else {
        path = (*info).inf_path;
    }

    (*info).hinf = SetupOpenInfFileW(
        path,
        core::ptr::null(),
        INF_STYLE_WIN4,
        core::ptr::null_mut(),
    );
    if (*info).hinf == INVALID_HANDLE_VALUE {
        return ADV_HRESULT!(GetLastError());
    }

    set_ldids((*info).hinf, (*info).install_sec, (*info).working_dir);

    /* FIXME: check that the INF is advanced */

    (*info).flags = flags;
    (*info).need_reboot = (FALSE as i32);

    S_OK
}

unsafe extern "C" fn install_release(info: *const ADVInfo) {
    SetupCloseInfFile((*info).hinf);

    free((*info).inf_path as *mut ::core::ffi::c_void);
    free((*info).inf_filename as *mut ::core::ffi::c_void);
    free((*info).install_sec as *mut ::core::ffi::c_void);
    free((*info).working_dir as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn DoInfInstallW(setup: *const SETUPCOMMAND_PARAMSW) -> HRESULT {
    TRACE!("(%p)\n", setup);
    let mut info: ADVInfo = core::mem::zeroed();
    let mut hr: HRESULT;

    ZeroMemory!(&mut info as *mut ADVInfo as LPVOID, core::mem::size_of::<ADVInfo>());

    hr = install_init((*setup).inf_name, (*setup).section_name, (*setup).dir, 0, &mut info);
    'done: {
        if hr != S_OK {
            break 'done;
        }

        hr = spapi_install(&mut info);
        if hr != S_OK {
            break 'done;
        }

        hr = adv_install(&mut info);
    }

    install_release(&mut info);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn DoInfInstall(setup: *const SETUPCOMMAND_PARAMS) -> HRESULT {
    let mut title: _UNICODE_STRING = core::mem::zeroed();
    let mut inf: _UNICODE_STRING = core::mem::zeroed();
    let mut section: _UNICODE_STRING = core::mem::zeroed();
    let mut dir: _UNICODE_STRING = core::mem::zeroed();
    let mut params: SETUPCOMMAND_PARAMSW = core::mem::zeroed();
    let mut hr: HRESULT;

    if setup.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut title, (*setup).title);
    RtlCreateUnicodeStringFromAsciiz(&raw mut inf, (*setup).inf_name);
    RtlCreateUnicodeStringFromAsciiz(&raw mut section, (*setup).section_name);
    RtlCreateUnicodeStringFromAsciiz(&raw mut dir, (*setup).dir);

    params.title = title.Buffer as LPCWSTR;
    params.inf_name = inf.Buffer as LPCWSTR;
    params.section_name = section.Buffer as LPCWSTR;
    params.dir = dir.Buffer as LPCWSTR;
    params.hwnd = (*setup).hwnd;

    hr = DoInfInstallW(&raw mut params);

    RtlFreeUnicodeString(&raw mut title);
    RtlFreeUnicodeString(&raw mut inf);
    RtlFreeUnicodeString(&raw mut section);
    RtlFreeUnicodeString(&raw mut dir);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ExecuteCabA(hwnd: HWND, pCab: *mut CABINFOA, pReserved: LPVOID) -> HRESULT {
    TRACE!("(%p, %p, %p)\n", hwnd, pCab, pReserved);
    let mut cab: _UNICODE_STRING = core::mem::zeroed();
    let mut inf: _UNICODE_STRING = core::mem::zeroed();
    let mut section: _UNICODE_STRING = core::mem::zeroed();
    let mut cabinfo: CABINFOW = core::mem::zeroed();
    let mut hr: HRESULT;

    if pCab.is_null() {
        return E_INVALIDARG;
    }

    if !(*pCab).pszCab.is_null() {
        RtlCreateUnicodeStringFromAsciiz(&raw mut cab, (*pCab).pszCab as LPCSTR);
        cabinfo.pszCab = cab.Buffer as LPWSTR;
    } else {
        cabinfo.pszCab = core::ptr::null_mut();
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut inf, (*pCab).pszInf as LPCSTR);
    RtlCreateUnicodeStringFromAsciiz(&raw mut section, (*pCab).pszSection as LPCSTR);

    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        &raw mut (*pCab).szSrcPath as *mut CHAR as LPCSTR,
        -1,
        &raw mut cabinfo.szSrcPath as LPWSTR,
        (core::mem::size_of::<[WCHAR; 260]>() / core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
    );

    cabinfo.pszInf = inf.Buffer as LPWSTR;
    cabinfo.pszSection = section.Buffer as LPWSTR;
    cabinfo.dwFlags = (*pCab).dwFlags;

    hr = ExecuteCabW(hwnd, &raw mut cabinfo, pReserved);

    if !(*pCab).pszCab.is_null() {
        RtlFreeUnicodeString(&raw mut cab);
    }

    RtlFreeUnicodeString(&raw mut inf);
    RtlFreeUnicodeString(&raw mut section);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn ExecuteCabW(hwnd: HWND, pCab: *mut CABINFOW, pReserved: LPVOID) -> HRESULT {
    TRACE!("(%p, %p, %p)\n", hwnd, pCab, pReserved);
    let mut info: ADVInfo = core::mem::zeroed();
    let mut hr: HRESULT;

    ZeroMemory!(&mut info as *mut ADVInfo as *mut core::ffi::c_void, core::mem::size_of::<ADVInfo>());

    if (!(*pCab).pszCab.is_null() && *(*pCab).pszCab != 0)
        && (!(*pCab).pszInf.is_null() && *(*pCab).pszInf != 0)
        && *(&raw mut (*pCab).szSrcPath as *mut WCHAR) != 0
    {
        hr = ExtractFilesW(
            (*pCab).pszCab as LPCWSTR,
            &raw mut (*pCab).szSrcPath as *mut WCHAR as LPCWSTR,
            0,
            (*pCab).pszInf as LPCWSTR,
            core::ptr::null_mut(),
            0,
        );
        if ((hr) < 0) {
            ERR!("Failed to extract .inf file!\n");
        }
    }

    hr = install_init(
        (*pCab).pszInf as LPCWSTR,
        (*pCab).pszSection as LPCWSTR,
        &raw mut (*pCab).szSrcPath as *mut WCHAR as LPCWSTR,
        (*pCab).dwFlags,
        &mut info,
    );
    if hr != S_OK {
        // goto done
        install_release(&info);
        return hr;
    }

    hr = spapi_install(&mut info);
    if hr != S_OK {
        // goto done
        install_release(&info);
        return hr;
    }

    hr = adv_install(&mut info);

    // done:
    install_release(&info);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn LaunchINFSectionA(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPSTR,
    show: INT,
) -> INT {
    TRACE!("(%p, %p, %s, %i)\n", hWnd, hInst, debugstr_a(cmdline), show);
    let mut cmd: _UNICODE_STRING = core::mem::zeroed();
    let mut hr: HRESULT;

    if cmdline.is_null() {
        return ADV_FAILURE;
    }

    RtlCreateUnicodeStringFromAsciiz(&mut cmd, cmdline);

    hr = LaunchINFSectionW(hWnd, hInst, cmd.Buffer, show);

    RtlFreeUnicodeString(&mut cmd);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn LaunchINFSectionW(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPWSTR,
    show: INT,
) -> INT {
    TRACE!("(%p, %p, %s, %d)\n", hWnd, hInst, debugstr_w(cmdline), show);
    let mut info: ADVInfo = core::mem::zeroed();
    let mut cmdline_copy: LPWSTR;
    let mut cmdline_ptr: LPWSTR;
    let mut inf_filename: LPWSTR;
    let mut install_sec: LPWSTR;
    let mut str_flags: LPWSTR;
    let mut flags: DWORD = 0;
    let mut hr: HRESULT = S_OK;

    if cmdline.is_null() {
        return ADV_FAILURE;
    }

    cmdline_copy = wcsdup(cmdline as *const u16) as LPWSTR;
    cmdline_ptr = cmdline_copy;

    inf_filename = get_parameter(&mut cmdline_ptr, ',' as u16, (TRUE) as BOOL);
    install_sec = get_parameter(&mut cmdline_ptr, ',' as u16, (TRUE) as BOOL);

    str_flags = get_parameter(&mut cmdline_ptr, ',' as u16, (TRUE) as BOOL);
    if !str_flags.is_null() {
        let inf_flags: DWORD = wcstol(str_flags as *const u16, core::ptr::null_mut(), 10) as DWORD;
        if inf_flags & LIS_QUIET != 0 {
            flags |= RSC_FLAG_QUIET;
        }
        if inf_flags & LIS_NOGRPCONV != 0 {
            flags |= RSC_FLAG_NGCONV;
        }
    }

    core::ptr::write_bytes(&mut info as *mut ADVInfo, 0, 1);

    hr = install_init(inf_filename as LPCWSTR, install_sec as LPCWSTR, core::ptr::null(), flags, &mut info);
    if hr != S_OK {
        // goto done
        install_release(&info);
        free(cmdline_copy as *mut core::ffi::c_void);
        return if hr >= 0 { ADV_SUCCESS } else { ADV_FAILURE };
    }

    hr = spapi_install(&info);
    if hr != S_OK {
        // goto done
        install_release(&info);
        free(cmdline_copy as *mut core::ffi::c_void);
        return if hr >= 0 { ADV_SUCCESS } else { ADV_FAILURE };
    }

    hr = adv_install(&mut info);

    install_release(&info);
    free(cmdline_copy as *mut core::ffi::c_void);

    if hr >= 0 { ADV_SUCCESS } else { ADV_FAILURE }
}

#[no_mangle]
pub unsafe extern "system" fn LaunchINFSectionExA(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPSTR,
    show: INT,
) -> HRESULT {
    TRACE!("(%p, %p, %s, %i)\n", hWnd, hInst, debugstr_a(cmdline), show);
    let mut cmd: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let mut hr: HRESULT;

    if cmdline.is_null() {
        return ADV_FAILURE;
    }

    RtlCreateUnicodeStringFromAsciiz(&mut cmd, cmdline as LPCSTR);

    hr = LaunchINFSectionExW(hWnd, hInst, cmd.Buffer as LPWSTR, show);

    RtlFreeUnicodeString(&mut cmd);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn LaunchINFSectionExW(
    hWnd: HWND,
    hInst: HINSTANCE,
    cmdline: LPWSTR,
    show: INT,
) -> HRESULT {
    TRACE!("(%p, %p, %s, %d)\n", hWnd, hInst, debugstr_w(cmdline), show);
    let mut cmdline_copy: LPWSTR;
    let mut cmdline_ptr: LPWSTR;
    let mut flags: LPWSTR;
    let mut ptr: LPWSTR;
    let mut cabinfo: CABINFOW = core::mem::zeroed();
    let mut hr: HRESULT;

    if cmdline.is_null() {
        return ADV_FAILURE as HRESULT;
    }

    cmdline_copy = wcsdup(cmdline as *const WCHAR) as LPWSTR;
    cmdline_ptr = cmdline_copy;

    cabinfo.pszInf = get_parameter(&raw mut cmdline_ptr, ',' as i32 as WCHAR, (TRUE) as BOOL);
    cabinfo.pszSection = get_parameter(&raw mut cmdline_ptr, ',' as i32 as WCHAR, (TRUE) as BOOL);
    cabinfo.pszCab = get_parameter(&raw mut cmdline_ptr, ',' as i32 as WCHAR, (TRUE) as BOOL);
    *(&raw mut cabinfo.szSrcPath as *mut WCHAR) = '\0' as i32 as WCHAR;

    flags = get_parameter(&raw mut cmdline_ptr, ',' as i32 as WCHAR, (TRUE) as BOOL);
    if !flags.is_null() {
        cabinfo.dwFlags = wcstol(flags as *const wchar_t, core::ptr::null_mut(), 10) as DWORD;
    }

    if is_full_path(cabinfo.pszCab as LPCWSTR) == 0 && is_full_path(cabinfo.pszInf as LPCWSTR) == 0 {
        free(cmdline_copy as *mut core::ffi::c_void);
        return E_INVALIDARG as HRESULT;
    }

    /* get the source path from the cab filename */
    if !cabinfo.pszCab.is_null() && *cabinfo.pszCab != 0 {
        if is_full_path(cabinfo.pszCab as LPCWSTR) == 0 {
            lstrcpyW(&raw mut cabinfo.szSrcPath as LPWSTR, cabinfo.pszInf as LPCWSTR);
        } else {
            lstrcpyW(&raw mut cabinfo.szSrcPath as LPWSTR, cabinfo.pszCab as LPCWSTR);
        }

        ptr = wcsrchr(&raw mut cabinfo.szSrcPath as *mut WCHAR, '\\' as i32 as wchar_t) as LPWSTR;
        ptr = ptr.offset(1);
        *ptr = '\0' as i32 as WCHAR;
    }

    hr = ExecuteCabW(hWnd, &raw mut cabinfo, core::ptr::null_mut());
    free(cmdline_copy as *mut core::ffi::c_void);
    if hr >= 0 as HRESULT {
        ADV_SUCCESS as HRESULT
    } else {
        ADV_FAILURE as HRESULT
    }
}
#[no_mangle]
pub unsafe extern "C" fn launch_exe(cmd: LPCWSTR, dir: LPCWSTR, phEXE: *mut HANDLE) -> HRESULT {
    let mut si: STARTUPINFOW = core::mem::zeroed();
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();

    if !phEXE.is_null() {
        *phEXE = core::ptr::null_mut();
    }

    ZeroMemory!(&raw mut pi as LPVOID, core::mem::size_of::<PROCESS_INFORMATION>());
    ZeroMemory!(&raw mut si as LPVOID, core::mem::size_of::<STARTUPINFOW>());
    si.cb = core::mem::size_of::<STARTUPINFOW>() as DWORD;

    if CreateProcessW(
        core::ptr::null_mut(),
        cmd as LPWSTR,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        CREATE_DEFAULT_ERROR_MODE | CREATE_NEW_PROCESS_GROUP,
        core::ptr::null_mut(),
        dir,
        &raw mut si,
        &raw mut pi,
    ) == 0
    {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    CloseHandle(pi.hThread);

    if !phEXE.is_null() {
        *phEXE = pi.hProcess;
        return S_ASYNCHRONOUS;
    }

    /* wait for the child process to finish */
    WaitForSingleObject(pi.hProcess, INFINITE);
    CloseHandle(pi.hProcess);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn RunSetupCommandA(
    hWnd: HWND,
    szCmdName: LPCSTR,
    szInfSection: LPCSTR,
    szDir: LPCSTR,
    lpszTitle: LPCSTR,
    phEXE: *mut HANDLE,
    dwFlags: DWORD,
    pvReserved: LPVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %s, %p, %ld, %p)\n", hWnd, debugstr_a(szCmdName), debugstr_a(szInfSection), debugstr_a(szDir), debugstr_a(lpszTitle), phEXE, dwFlags, pvReserved);
    let mut cmdname: _UNICODE_STRING = core::mem::zeroed();
    let mut infsec: _UNICODE_STRING = core::mem::zeroed();
    let mut dir: _UNICODE_STRING = core::mem::zeroed();
    let mut title: _UNICODE_STRING = core::mem::zeroed();
    let mut hr: HRESULT;

    if szCmdName.is_null() || szDir.is_null() {
        return E_INVALIDARG;
    }

    RtlCreateUnicodeStringFromAsciiz(&raw mut cmdname, szCmdName);
    RtlCreateUnicodeStringFromAsciiz(&raw mut infsec, szInfSection);
    RtlCreateUnicodeStringFromAsciiz(&raw mut dir, szDir);
    RtlCreateUnicodeStringFromAsciiz(&raw mut title, lpszTitle);

    hr = RunSetupCommandW(
        hWnd,
        cmdname.Buffer as LPCWSTR,
        infsec.Buffer as LPCWSTR,
        dir.Buffer as LPCWSTR,
        title.Buffer as LPCWSTR,
        phEXE,
        dwFlags,
        pvReserved,
    );

    RtlFreeUnicodeString(&raw mut cmdname);
    RtlFreeUnicodeString(&raw mut infsec);
    RtlFreeUnicodeString(&raw mut dir);
    RtlFreeUnicodeString(&raw mut title);

    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn RunSetupCommandW(
    hWnd: HWND,
    szCmdName: LPCWSTR,
    szInfSection: LPCWSTR,
    szDir: LPCWSTR,
    lpszTitle: LPCWSTR,
    phEXE: *mut HANDLE,
    dwFlags: DWORD,
    pvReserved: LPVOID,
) -> HRESULT {
    TRACE!("(%p, %s, %s, %s, %s, %p, %ld, %p)\n", hWnd, debugstr_w(szCmdName), debugstr_w(szInfSection), debugstr_w(szDir), debugstr_w(lpszTitle), phEXE, dwFlags, pvReserved);
    let mut info: ADVInfo = core::mem::zeroed();
    let mut hr: HRESULT;

    if dwFlags & RSC_FLAG_UPDHLPDLLS != 0 {
        FIXME!("Unhandled flag: RSC_FLAG_UPDHLPDLLS\n");
    }

    if szCmdName.is_null() || szDir.is_null() {
        return E_INVALIDARG;
    }

    if dwFlags & RSC_FLAG_INF == 0 {
        return launch_exe(szCmdName, szDir, phEXE);
    }

    ZeroMemory!(&mut info as *mut ADVInfo as *mut core::ffi::c_void, core::mem::size_of::<ADVInfo>());

    hr = install_init(szCmdName, szInfSection, szDir, dwFlags, &mut info);
    if hr != S_OK {
        install_release(&mut info);
        return hr;
    }

    hr = spapi_install(&mut info);
    if hr != S_OK {
        install_release(&mut info);
        return hr;
    }

    hr = adv_install(&mut info);

    install_release(&mut info);

    hr
}
