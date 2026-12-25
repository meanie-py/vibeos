// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_13D2C7CC868E: [u16; 4] = [0x0069u16, 0x006E, 0x0066, 0x0000];
pub static RUSTCONV_WSTR_4C802CF01894: [u16; 4] = [0x0064u16, 0x006C, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_68BA64417870: [u16; 9] = [0x0041u16, 0x0064, 0x0064, 0x002E, 0x0043, 0x006F, 0x0064, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_6CC65DDDD277: [u16; 4] = [0x0063u16, 0x0074, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_B8C4245A7CD7: [u16; 4] = [0x006Fu16, 0x0063, 0x0078, 0x0000];
pub static RUSTCONV_WSTR_CCBC54678E2A: [u16; 5] = [0x002Eu16, 0x0063, 0x0061, 0x0062, 0x0000];
pub static RUSTCONV_WSTR_F43548A8147E: [u16; 4] = [0x0072u16, 0x0075, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_F5B4B0EEBD43: [u16; 12] = [
    0x0053u16, 0x0065, 0x0074, 0x0075, 0x0070, 0x0020, 0x0048, 0x006F, 0x006F, 0x006B,
    0x0073, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
// `HRESULT (WINAPI *pExtract)(..)` in axinstall.c: stdcall on i386, so `extern "system"`.
static mut pExtract: Option<unsafe extern "system" fn(*mut SESSION, LPCSTR) -> HRESULT> = None;

pub const EXTRACT_FILLFILELIST: u32 = 0x00000001;

pub const EXTRACT_EXTRACTFILES: u32 = 0x00000002;


pub const INSTALL_UNKNOWN: i32 = 0;
pub const INSTALL_DLL: i32 = 1;
pub const INSTALL_INF: i32 = 2;

#[repr(C)]
pub struct install_ctx_t {
    pub uri: *mut IUri,
    pub callback: *mut IBindStatusCallback,
    pub release_on_stop: BOOL,
    pub cancel: BOOL,
    pub install_file: *mut WCHAR,
    pub cache_file: *const WCHAR,
    pub tmp_dir: *const WCHAR,
    pub file_name: *const WCHAR,
    pub install_type: i32,
    pub hwnd: HWND,
    pub counter: i32,
    pub timer: INT_PTR,
}
pub type PINSTALL_CTX_T = *mut install_ctx_t;

#[repr(C)]
pub struct FILELIST {
    pub FileName: LPSTR,
    pub next: *mut FILELIST,
    pub DoExtract: BOOL,
}
pub type PFILELIST = *mut FILELIST;

#[repr(C)]
pub struct SESSION {
    pub FileSize: INT,
    pub Error: ERF,
    pub FileList: *mut FILELIST,
    pub FileCount: INT,
    pub Operation: INT,
    pub Destination: [CHAR; (MAX_PATH) as _],
    pub CurrentFile: [CHAR; (MAX_PATH) as _],
    pub Reserved: [CHAR; (MAX_PATH) as _],
    pub FilterList: *mut FILELIST,
}
pub type PSESSION = *mut SESSION;

unsafe extern "C" fn release_install_ctx(ctx: *mut install_ctx_t) {
    if !(*ctx).uri.is_null() {
        IUri_Release((*ctx).uri);
    }
    if !(*ctx).callback.is_null() {
        IBindStatusCallback_Release((*ctx).callback);
    }
    free((*ctx).install_file as *mut ::core::ffi::c_void);
    free(ctx as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn file_exists(file_name: *const WCHAR) -> BOOL {
    return (GetFileAttributesW(file_name as LPCWSTR) != INVALID_FILE_ATTRIBUTES) as BOOL;
}

unsafe extern "C" fn free_file_node(pNode: *mut FILELIST) {
    HeapFree(GetProcessHeap(), 0 as DWORD, (*pNode).FileName as PVOID);
    HeapFree(GetProcessHeap(), 0 as DWORD, pNode as PVOID);
}

unsafe extern "C" fn free_file_list(session: *mut SESSION) {
    let mut next: *mut FILELIST;
    let mut curr: *mut FILELIST = (*session).FileList;
    while !curr.is_null() {
        next = (*curr).next;
        free_file_node(curr);
        curr = next;
    }
}

#[no_mangle]
pub unsafe extern "system" fn Modified_ExtractFilesA(CabName: LPCSTR, ExpandDir: LPCSTR) -> HRESULT {
    let mut session: SESSION = core::mem::zeroed();
    let mut hCabinet: HMODULE = core::ptr::null_mut();
    let mut res: HRESULT = S_OK;
    let mut szConvertedList: LPSTR = core::ptr::null_mut();

    if CabName.is_null() || ExpandDir.is_null() {
        return E_INVALIDARG;
    }

    if GetFileAttributesA(ExpandDir) == INVALID_FILE_ATTRIBUTES {
        return HRESULT_FROM_WIN32!(ERROR_PATH_NOT_FOUND);
    }

    hCabinet = LoadLibraryA(b"cabinet.dll\0".as_ptr() as LPCSTR) as HMODULE;
    if hCabinet.is_null() {
        return E_FAIL;
    }

    ZeroMemory!(
        core::ptr::addr_of_mut!(session) as *mut core::ffi::c_void,
        core::mem::size_of::<SESSION>(),
    );

    'done: {
        pExtract = ::core::mem::transmute(GetProcAddress(
            hCabinet as HINSTANCE,
            b"Extract\0".as_ptr() as LPCSTR,
        ));
        if ::core::mem::transmute::<_, usize>(pExtract) == 0 {
            res = E_FAIL;
            break 'done;
        }

        lstrcpyA(session.Destination.as_mut_ptr(), ExpandDir);

        session.Operation |= (EXTRACT_FILLFILELIST | EXTRACT_EXTRACTFILES) as i32;
        res = (pExtract.unwrap_unchecked())(core::ptr::addr_of_mut!(session), CabName);
    }

    free_file_list(core::ptr::addr_of_mut!(session));
    FreeLibrary(hCabinet);
    HeapFree(
        GetProcessHeap(),
        0,
        szConvertedList as PVOID,
    );

    return res;
}

unsafe extern "C" fn strdupWtoA(str: *const WCHAR) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !str.is_null() {
        let size: DWORD = WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            str as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            ::core::ptr::null_mut::<CHAR>(),
            0 as ::core::ffi::c_int,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        ) as DWORD;
        ret = malloc(size as usize) as *mut ::core::ffi::c_char;
        if !ret.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                str as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                ret as LPSTR,
                size as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn Modified_ExtractFilesW(
    mut CabName: LPCWSTR,
    mut ExpandDir: LPCWSTR,
) -> HRESULT {
    let mut cab_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut expand_dir: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hres: HRESULT = S_OK;
    WINE_TRACE!("(%s, %s, %d)\n", debugstr_w(CabName as *const WCHAR), debugstr_w(ExpandDir as *const WCHAR));
    if !CabName.is_null() {
        cab_name = strdupWtoA(CabName as *const WCHAR);
        if cab_name.is_null() {
            return E_OUTOFMEMORY;
        }
    }
    if !ExpandDir.is_null() {
        expand_dir = strdupWtoA(ExpandDir as *const WCHAR);
        if expand_dir.is_null() {
            hres = E_OUTOFMEMORY;
        }
    }
    if hres >= 0 {
        hres = Modified_ExtractFilesA(cab_name as LPCSTR, expand_dir as LPCSTR);
    }
    free(cab_name as *mut ::core::ffi::c_void);
    free(expand_dir as *mut ::core::ffi::c_void);
    return hres;
}

unsafe extern "C" fn extract_cab_file(ctx: *mut install_ctx_t) -> HRESULT {
    let mut path_len: size_t;
    let mut file_len: size_t;
    let mut ptr: *mut WCHAR;
    let mut hres: HRESULT;

    hres = Modified_ExtractFilesW((*ctx).cache_file, (*ctx).tmp_dir);
    if hres < 0 {
        WARN!("ExtractFilesW failed: %08lx\n", hres);
        return hres;
    }

    path_len = lstrlenW((*ctx).tmp_dir) as size_t;
    file_len = lstrlenW((*ctx).file_name) as size_t;
    (*ctx).install_file = malloc(
        (path_len + file_len + 2) * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    if (*ctx).install_file.is_null() {
        return E_OUTOFMEMORY;
    }

    memcpy(
        (*ctx).install_file as *mut core::ffi::c_void,
        (*ctx).tmp_dir as *const core::ffi::c_void,
        path_len * core::mem::size_of::<WCHAR>(),
    );
    *(*ctx).install_file.add(path_len) = '\\' as WCHAR;
    memcpy(
        (*ctx).install_file.add(path_len + 1) as *mut core::ffi::c_void,
        (*ctx).file_name as *const core::ffi::c_void,
        (file_len + 1) * core::mem::size_of::<WCHAR>(),
    );

    /* NOTE: Assume that file_name contains ".cab" extension */
    ptr = (*ctx).install_file.offset(
        (path_len + 1 + file_len) as isize - (3) as isize,
    );

    memcpy(
        ptr as *mut core::ffi::c_void,
        RUSTCONV_WSTR_13D2C7CC868E.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of_val(&[0x0069u16, 0x006E, 0x0066, 0x0000]),
    );
    if file_exists((*ctx).install_file) != 0 {
        (*ctx).install_type = INSTALL_INF;
        return S_OK;
    }

    memcpy(
        ptr as *mut core::ffi::c_void,
        RUSTCONV_WSTR_4C802CF01894.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of_val(&[0x0064u16, 0x006C, 0x006C, 0x0000]),
    );
    if file_exists((*ctx).install_file) != 0 {
        (*ctx).install_type = INSTALL_DLL;
        return S_OK;
    }

    memcpy(
        ptr as *mut core::ffi::c_void,
        RUSTCONV_WSTR_B8C4245A7CD7.as_ptr() as *const core::ffi::c_void,
        core::mem::size_of_val(&[0x006Fu16, 0x0063, 0x0078, 0x0000]),
    );
    if file_exists((*ctx).install_file) != 0 {
        (*ctx).install_type = INSTALL_DLL;
        return S_OK;
    }

    return E_NOTIMPL;
}

unsafe extern "C" fn setup_dll(ctx: *mut install_ctx_t) -> HRESULT {
    let mut module: HMODULE = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    // `HRESULT (WINAPI *reg_func)(void)`: `extern "system"`.
    let mut reg_func: Option<unsafe extern "system" fn() -> HRESULT> = None;

    module = LoadLibraryW((*ctx).install_file as LPCWSTR) as HMODULE;
    if module.is_null() {
        return E_FAIL;
    }

    reg_func = core::mem::transmute(GetProcAddress(
        module as HINSTANCE,
        b"DllRegisterServer\0".as_ptr() as LPCSTR,
    ));
    if let Some(reg_func) = reg_func {
        hres = reg_func();
    } else {
        WARN!("no DllRegisterServer function\n");
        hres = E_FAIL;
    }

    FreeLibrary(module);
    return hres;
}

unsafe extern "C" fn expand_command(
    mut ctx: *mut install_ctx_t,
    mut cmd: *const WCHAR,
    mut buf: *mut WCHAR,
    mut size: *mut size_t,
) {
    let mut ptr: *const WCHAR = cmd;
    let mut prev_ptr: *const WCHAR = cmd;
    let mut len: size_t = 0;
    let mut len2: size_t = 0;
    static mut expand_dirW: [WCHAR; 13] = [
    0x0025u16, 0x0045, 0x0058, 0x0054, 0x0052, 0x0041, 0x0043, 0x0054, 0x005F, 0x0044,
    0x0049, 0x0052, 0x0025,
];
    loop {
        ptr = wcschr(ptr as *const wchar_t, '%' as i32 as wchar_t) as *const WCHAR;
        if ptr.is_null() {
            break;
        }
        if !buf.is_null() {
            memcpy(
                buf.offset(len as isize) as *mut ::core::ffi::c_void,
                prev_ptr as *const ::core::ffi::c_void,
                ptr.offset_from(prev_ptr) as ::core::ffi::c_longlong as size_t,
            );
        }
        len = len.wrapping_add(ptr.offset_from(prev_ptr) as ::core::ffi::c_longlong as size_t);
        if wcsnicmp(
            ptr as *const wchar_t,
            core::ptr::addr_of!(expand_dirW) as *const wchar_t,
            (::core::mem::size_of::<[WCHAR; 13]>() as size_t)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as size_t),
        ) == 0
        {
            len2 = lstrlenW((*ctx).tmp_dir as LPCWSTR) as size_t;
            if !buf.is_null() {
                memcpy(
                    buf.offset(len as isize) as *mut ::core::ffi::c_void,
                    (*ctx).tmp_dir as *const ::core::ffi::c_void,
                    len2.wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                );
            }
            len = len.wrapping_add(len2);
            ptr = ptr.offset(
                (::core::mem::size_of::<[WCHAR; 13]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as isize,
            );
        } else {
            FIXME!(
                "Can't expand %s\n",
                debugstr_w(ptr)
            );
            if !buf.is_null() {
                *buf.offset(len as isize) = '%' as i32 as WCHAR;
            }
            len = len.wrapping_add(1);
            ptr = ptr.offset(1);
        }
        prev_ptr = ptr;
    }
    if !buf.is_null() {
        lstrcpyW(buf.offset(len as isize), prev_ptr as LPCWSTR);
    }
    *size = len
        .wrapping_add(lstrlenW(prev_ptr as LPCWSTR) as size_t)
        .wrapping_add(1);
}

unsafe extern "C" fn process_hook_section(ctx: *mut install_ctx_t, sect_name: *const WCHAR) -> HRESULT {
    let mut buf: [WCHAR; 2048] = [0; 2048];
    let mut val: [WCHAR; (2 * MAX_PATH) as _] =
        [0; (2 * MAX_PATH) as _];
    let mut key: *const WCHAR = core::ptr::null();
    let mut len: DWORD = 0;
    let mut hres: HRESULT = 0;

    len = GetPrivateProfileStringW(
        sect_name as LPCWSTR,
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        ARRAY_SIZE!(buf) as DWORD,
        (*ctx).install_file as LPCWSTR,
    );
    if len == 0 {
        return S_OK;
    }

    key = core::ptr::addr_of_mut!(buf) as *const WCHAR;
    while *key != 0 {
        if wcsicmp(key, RUSTCONV_WSTR_F43548A8147E.as_ptr()) == 0 {
            let mut cmd: *mut WCHAR;
            let mut size: usize = core::mem::zeroed();

            len = GetPrivateProfileStringW(
                sect_name as LPCWSTR,
                RUSTCONV_WSTR_F43548A8147E.as_ptr(),
                core::ptr::null(),
                core::ptr::addr_of_mut!(val) as LPWSTR,
                ARRAY_SIZE!(val) as DWORD,
                (*ctx).install_file as LPCWSTR,
            );

            expand_command(
                ctx,
                core::ptr::addr_of_mut!(val) as *mut WCHAR,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size),
            );

            cmd = malloc(size.wrapping_mul(core::mem::size_of::<WCHAR>()))
                as *mut WCHAR;
            if cmd.is_null() {
                return E_OUTOFMEMORY;
            }

            expand_command(
                ctx,
                core::ptr::addr_of_mut!(val) as *mut WCHAR,
                cmd,
                core::ptr::addr_of_mut!(size),
            );
            hres = RunSetupCommandW(
                (*ctx).hwnd,
                cmd as LPCWSTR,
                core::ptr::null(),
                (*ctx).tmp_dir as LPCWSTR,
                core::ptr::null(),
                core::ptr::null_mut(),
                0 as DWORD,
                core::ptr::null_mut(),
            );
            free(cmd as *mut core::ffi::c_void);
            if hres < 0 {
                return hres;
            }
        } else {
            return E_NOTIMPL;
        }
        key = key.offset((lstrlenW(key as LPCWSTR) + 1) as isize);
    }

    return S_OK;
}

unsafe extern "C" fn install_inf_file(ctx: *mut install_ctx_t) -> HRESULT {
    let mut buf: [WCHAR; 2048] = [0; 2048];
    let mut sect_name: [WCHAR; 128] = [0; 128];
    let mut default_install: BOOL = (TRUE) as BOOL;
    let mut key: *const WCHAR;
    let mut len: DWORD;
    let mut hres: HRESULT;

    len = GetPrivateProfileStringW(
        RUSTCONV_WSTR_F5B4B0EEBD43.as_ptr(),
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
        ARRAY_SIZE!(buf) as DWORD,
        (*ctx).install_file as LPCWSTR,
    );
    if len != 0 {
        default_install = (FALSE) as BOOL;

        key = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
        while *key != 0 {
            TRACE!("[Setup Hooks] key: %s\n", debugstr_w(key));

            len = GetPrivateProfileStringW(
                RUSTCONV_WSTR_F5B4B0EEBD43.as_ptr(),
                key as LPCWSTR,
                core::ptr::null(),
                core::ptr::addr_of_mut!(sect_name) as *mut WCHAR,
                ARRAY_SIZE!(sect_name) as DWORD,
                (*ctx).install_file as LPCWSTR,
            );
            if len == 0 {
                WARN!("Could not get key value\n");
                return E_FAIL;
            }

            hres = process_hook_section(ctx, core::ptr::addr_of_mut!(sect_name) as *mut WCHAR);
            if hres < 0 {
                return hres;
            }
            key = key.offset((lstrlenW(key as LPCWSTR) + 1) as isize);
        }
    }

    len = GetPrivateProfileStringW(
        RUSTCONV_WSTR_68BA64417870.as_ptr(),
        core::ptr::null(),
        core::ptr::null(),
        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
        ARRAY_SIZE!(buf) as DWORD,
        (*ctx).install_file as LPCWSTR,
    );
    if len != 0 {
        default_install = (FALSE) as BOOL;

        key = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
        while *key != 0 {
            TRACE!("[Add.Code] key: %s\n", debugstr_w(key));

            len = GetPrivateProfileStringW(
                RUSTCONV_WSTR_68BA64417870.as_ptr(),
                key as LPCWSTR,
                core::ptr::null(),
                core::ptr::addr_of_mut!(sect_name) as *mut WCHAR,
                ARRAY_SIZE!(sect_name) as DWORD,
                (*ctx).install_file as LPCWSTR,
            );
            if len == 0 {
                WARN!("Could not get key value\n");
                return E_FAIL;
            }

            hres = RunSetupCommandW(
                (*ctx).hwnd,
                (*ctx).install_file as LPCWSTR,
                core::ptr::addr_of_mut!(sect_name) as *mut WCHAR as LPCWSTR,
                (*ctx).tmp_dir as LPCWSTR,
                core::ptr::null(),
                core::ptr::null_mut(),
                RSC_FLAG_INF as DWORD,
                core::ptr::null_mut(),
            );
            if hres < 0 {
                WARN!("RunSetupCommandW failed: %08lx\n", hres);
                return hres;
            }
            key = key.offset((lstrlenW(key as LPCWSTR) + 1) as isize);
        }
    }

    if default_install != 0 {
        hres = RunSetupCommandW(
            (*ctx).hwnd,
            (*ctx).install_file as LPCWSTR,
            core::ptr::null(),
            (*ctx).tmp_dir as LPCWSTR,
            core::ptr::null(),
            core::ptr::null_mut(),
            RSC_FLAG_INF as DWORD,
            core::ptr::null_mut(),
        );
        if hres < 0 {
            WARN!("RunSetupCommandW failed: %08lx\n", hres);
            return hres;
        }
    }

    return S_OK;
}

unsafe extern "C" fn install_cab_file(ctx: *mut install_ctx_t) -> HRESULT {
    let mut tmp_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut tmp_dir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut res: BOOL = (FALSE) as BOOL;
    let mut leave_temp: BOOL = (FALSE) as BOOL;
    let mut i: DWORD;
    let mut hres: HRESULT;

    GetTempPathW(ARRAY_SIZE!(tmp_path) as DWORD, addr_of_mut!(tmp_path) as LPWSTR);

    i = 0;
    while res == 0 && i < 100 {
        GetTempFileNameW(
            addr_of_mut!(tmp_path) as *mut WCHAR as LPCWSTR,
            core::ptr::null::<WCHAR>(),
            GetTickCount().wrapping_add(i.wrapping_mul(17037)) as UINT,
            addr_of_mut!(tmp_dir) as LPWSTR,
        );
        res = CreateDirectoryW(
            addr_of_mut!(tmp_dir) as *mut WCHAR as LPCWSTR,
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        );
        i = i.wrapping_add(1);
    }
    if res == 0 {
        return E_FAIL;
    }

    (*ctx).tmp_dir = addr_of_mut!(tmp_dir) as *mut WCHAR;

    hres = extract_cab_file(ctx);
    if hres >= 0 {
        if !(*ctx).callback.is_null() {
            IBindStatusCallback_OnProgress(
                (*ctx).callback,
                0,
                0,
                BINDSTATUS_INSTALLINGCOMPONENTS,
                (*ctx).install_file as LPCWSTR,
            );
        }

        match ((*ctx).install_type as core::ffi::c_uint) as i32 {
            INSTALL_INF => {
                hres = install_inf_file(ctx);
            }
            INSTALL_DLL => {
                FIXME!("Installing DLL, registering in temporary location\n");
                hres = setup_dll(ctx);
                if hres >= 0 {
                    leave_temp = (TRUE) as BOOL;
                }
            }
            _ => {
                assert!(false);
            }
        }
    }

    if leave_temp == 0 {
        RemoveDirectoryW((*ctx).tmp_dir as LPCWSTR);
    }
    return hres;
}

unsafe extern "C" fn update_counter(ctx: *mut install_ctx_t, hwnd: HWND) {
    let mut text: [WCHAR; 100] = [0; 100];
    (*ctx).counter -= 1;
    if (*ctx).counter <= 0 {
        let mut button_hwnd: HWND = core::ptr::null_mut();
        KillTimer(hwnd, (*ctx).timer as UINT_PTR);
        LoadStringW(
            urlmon_instance,
            IDS_AXINSTALL_INSTALL as UINT,
            core::ptr::addr_of_mut!(text) as LPWSTR,
            ARRAY_SIZE!(text) as core::ffi::c_int,
        );

        button_hwnd = GetDlgItem(hwnd, (ID_AXINSTALL_INSTALL_BTN as i32));
        EnableWindow(button_hwnd, (TRUE) as BOOL);
    } else {
        let mut buf: [WCHAR; 100] = [0; 100];
        LoadStringW(
            urlmon_instance,
            IDS_AXINSTALL_INSTALLN as UINT,
            core::ptr::addr_of_mut!(buf) as LPWSTR,
            ARRAY_SIZE!(buf) as core::ffi::c_int,
        );
        swprintf(
            core::ptr::addr_of_mut!(text) as *mut WCHAR,
            ARRAY_SIZE!(text) as size_t,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR,
            (*ctx).counter,
        );
    }

    SetDlgItemTextW(
        hwnd,
        (ID_AXINSTALL_INSTALL_BTN as i32),
        core::ptr::addr_of_mut!(text) as *mut WCHAR as LPCWSTR,
    );
}

unsafe extern "C" fn init_warning_dialog(hwnd: HWND, ctx: *mut install_ctx_t) -> BOOL {
    let mut display_uri: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut hres: HRESULT;

    if SetPropW(hwnd, RUSTCONV_WSTR_6CC65DDDD277.as_ptr(), ctx as HANDLE) == 0 {
        return (FALSE) as BOOL;
    }

    hres = IUri_GetDisplayUri((*ctx).uri, core::ptr::addr_of_mut!(display_uri));
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    SetDlgItemTextW(hwnd, (ID_AXINSTALL_LOCATION as i32), display_uri as LPCWSTR);
    SysFreeString(display_uri);

    SendDlgItemMessageW(
        hwnd,
        (ID_AXINSTALL_ICON as i32),
        STM_SETICON,
        LoadIconW(core::ptr::null_mut(), OIC_WARNING as LPCWSTR) as WPARAM,
        0,
    );

    (*ctx).counter = 4;
    update_counter(ctx, hwnd);
    (*ctx).timer = SetTimer(
        hwnd,
        1,
        1000,
        None,
    ) as INT_PTR;
    return (TRUE) as BOOL;
}

unsafe extern "system" fn warning_proc(mut hwnd: HWND, mut msg: UINT, mut wparam: WPARAM, mut lparam: LPARAM) -> INT_PTR {
    match msg {
        WM_INITDIALOG => {
            if init_warning_dialog(hwnd, lparam as *mut install_ctx_t) == 0 {
                EndDialog(hwnd, 0);
            }
            return (TRUE) as INT_PTR;
        }
        WM_COMMAND => {
            match wparam {
                __c if __c == ID_AXINSTALL_INSTALL_BTN as _ => {
                    let mut ctx: *mut install_ctx_t = GetPropW(hwnd, RUSTCONV_WSTR_6CC65DDDD277.as_ptr()) as *mut install_ctx_t;
                    if !ctx.is_null() {
                        (*ctx).cancel = (FALSE as i32);
                    }
                    EndDialog(hwnd, 0);
                    return (FALSE) as INT_PTR;
                }
                __c if __c == IDCANCEL as _ => {
                    EndDialog(hwnd, 0);
                    return (FALSE) as INT_PTR;
                }
                _ => {}
            }
            update_counter((GetPropW(hwnd, RUSTCONV_WSTR_6CC65DDDD277.as_ptr())).cast(), hwnd);
            return (TRUE) as INT_PTR;
        }
        WM_TIMER => {
            update_counter((GetPropW(hwnd, RUSTCONV_WSTR_6CC65DDDD277.as_ptr())).cast(), hwnd);
            return (TRUE) as INT_PTR;
        }
        _ => {}
    }

    return (FALSE) as INT_PTR;
}

unsafe extern "C" fn install_warning(mut ctx: *mut install_ctx_t) -> BOOL {
    let mut window_iface: *mut IWindowForBindingUI = core::ptr::null_mut();
    let mut parent_hwnd: HWND = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if (*ctx).callback.is_null() {
        return (FALSE) as BOOL;
    }

    hres = IBindStatusCallback_QueryInterface(
        (*ctx).callback,
        core::ptr::addr_of!(IID_IWindowForBindingUI),
        core::ptr::addr_of_mut!(window_iface) as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    hres = IWindowForBindingUI_GetWindow(
        window_iface,
        core::ptr::addr_of!(IID_ICodeInstall),
        core::ptr::addr_of_mut!((*ctx).hwnd),
    );
    IWindowForBindingUI_Release(window_iface);
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    (*ctx).cancel = (TRUE as i32);
    DialogBoxParamW(
        urlmon_instance,
        MAKEINTRESOURCEW!(ID_AXINSTALL_WARNING_DLG),
        parent_hwnd,
        Some(warning_proc),
        ctx as LPARAM,
    );
    return ((*ctx).cancel == 0) as BOOL;
}

unsafe extern "C" fn install_file(ctx: *mut install_ctx_t, cache_file: *const WCHAR) -> HRESULT {
    let mut path: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    (*ctx).cache_file = cache_file;

    if install_warning(ctx) == 0 {
        return S_OK;
    }

    hres = IUri_GetPath((*ctx).uri, core::ptr::addr_of_mut!(path));
    if hres >= 0 {
        let mut ptr: *const WCHAR;
        let mut ptr2: *const WCHAR;
        let mut ext: *const WCHAR;

        ptr = wcsrchr(path as *const WCHAR, '/' as u16);
        if ptr.is_null() {
            ptr = path as *const WCHAR;
        } else {
            ptr = ptr.offset(1);
        }

        ptr2 = wcsrchr(ptr, '\\' as u16);
        if !ptr2.is_null() {
            ptr = ptr2.offset(1 as isize);
        }

        (*ctx).file_name = ptr;
        ext = wcsrchr(ptr, '.' as u16);
        if ext.is_null() {
            ext = ptr;
        }

        if wcsicmp(ext, RUSTCONV_WSTR_CCBC54678E2A.as_ptr()) == 0 {
            hres = install_cab_file(ctx);
        } else {
            hres = E_NOTIMPL;
        }
        SysFreeString(path);
    }

    return hres;
}

unsafe extern "C" fn failure_msgbox(ctx: *mut install_ctx_t, hres: HRESULT) {
    let mut buf: [WCHAR; 1024] = [0; 1024];
    let mut fmt: [WCHAR; 1024] = [0; 1024];

    LoadStringW(
        urlmon_instance,
        IDS_AXINSTALL_FAILURE,
        core::ptr::addr_of_mut!(fmt) as *mut WCHAR,
        ARRAY_SIZE!(fmt) as i32,
    );
    swprintf(
        core::ptr::addr_of_mut!(buf) as *mut WCHAR,
        ARRAY_SIZE!(buf) as usize,
        core::ptr::addr_of_mut!(fmt) as *const WCHAR,
        hres,
    );
    MessageBoxW(
        (*ctx).hwnd,
        core::ptr::addr_of_mut!(buf) as *const WCHAR,
        core::ptr::null::<WCHAR>(),
        MB_OK,
    );
}

unsafe extern "C" fn distunit_on_stop(
    ctx: *mut core::ffi::c_void,
    cache_file: *const WCHAR,
    mut hresult: HRESULT,
    error_str: *const WCHAR,
) -> HRESULT {
    let install_ctx: *mut install_ctx_t = ctx as *mut install_ctx_t;

    if hresult == S_OK {
        hresult = install_file(install_ctx, cache_file);
        if hresult < 0 {
            failure_msgbox(ctx as *mut install_ctx_t, hresult);
        }
    }

    if !(*install_ctx).callback.is_null() {
        IBindStatusCallback_OnStopBinding((*install_ctx).callback, hresult, error_str as LPCWSTR);
    }

    if (*install_ctx).release_on_stop != 0 {
        release_install_ctx(install_ctx);
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn AsyncInstallDistributionUnit(
    szDistUnit: *const WCHAR,
    szTYPE: *const WCHAR,
    szExt: *const WCHAR,
    dwFileVersionMS: DWORD,
    dwFileVersionLS: DWORD,
    szURL: *const WCHAR,
    pbc: *mut IBindCtx,
    pvReserved: *mut ::core::ffi::c_void,
    flags: DWORD,
) -> HRESULT {
    let mut ctx: *mut install_ctx_t = ::core::ptr::null_mut::<install_ctx_t>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%s %s %s %lx %lx %s %p %p %lx)\n", debugstr_w(szDistUnit), debugstr_w(szTYPE), debugstr_w(szExt), dwFileVersionMS, dwFileVersionLS, debugstr_w(szURL), pbc, pvReserved, flags);
    if !szDistUnit.is_null() || !szTYPE.is_null() || !szExt.is_null() {
        WINE_FIXME!("Unsupported arguments\n");
    }
    ctx = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<install_ctx_t>() as size_t) as _,
    ) as *mut install_ctx_t;
    if ctx.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    hres = CreateUri(
        szURL as LPCWSTR,
        0 as DWORD,
        0 as DWORD_PTR,
        &raw mut (*ctx).uri,
    );
    if hres < 0 as HRESULT {
        free(ctx as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY as HRESULT;
    }
    (*ctx).callback = bsc_from_bctx(pbc);
    hres = download_to_cache(
        (*ctx).uri,
        Some(
            distunit_on_stop
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const WCHAR,
                    HRESULT,
                    *const WCHAR,
                ) -> HRESULT,
        ),
        ctx as *mut ::core::ffi::c_void,
        (*ctx).callback,
    );
    if hres == MK_S_ASYNCHRONOUS as HRESULT {
        (*ctx).release_on_stop = TRUE as BOOL;
    } else {
        release_install_ctx(ctx);
    }
    return hres;
}
