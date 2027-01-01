use crate::prelude::*;
use crate::shdocvw::shlinstobj::SHDOCVW_GetShellInstanceObjectClassObject;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut SHDOCVW_refCount: LONG = 0 as LONG;

static mut SHDOCVW_hshell32: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut ieframe_instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

// C: `static BOOL (WINAPI *pShellDDEInit)(BOOL start)`.
static mut pShellDDEInit: Option<unsafe extern "system" fn(BOOL) -> BOOL> = None;

// objects.h: shdocvw's C++ half (shdocvw_sublib, linked into the same cell).
extern "C" {
    fn SHDOCVW_Init(hInstance: HINSTANCE);
    fn SHDOCVW_DllCanUnloadNow() -> HRESULT;
    fn SHDOCVW_DllGetClassObject(rclsid: REFCLSID, riid: REFIID, ppv: *mut LPVOID) -> HRESULT;
    fn SHDOCVW_DllRegisterServer() -> HRESULT;
    fn SHDOCVW_DllUnregisterServer() -> HRESULT;
}

unsafe extern "C" fn get_ieframe_instance() -> HINSTANCE {
    static ieframe_dllW: [u16; 12] = [
        0x0069u16, 0x0065, 0x0066, 0x0072, 0x0061, 0x006D, 0x0065, 0x002E, 0x0064, 0x006C, 0x006C,
        0x0000,
    ];
    if ieframe_instance.is_null() {
        ieframe_instance = LoadLibraryW(ieframe_dllW.as_ptr() as LPCWSTR);
    }
    return ieframe_instance;
}

unsafe extern "C" fn get_ieframe_object(
    rclsid: REFCLSID,
    riid: REFIID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let mut ieframe_instance_local: HINSTANCE;
    // C: `static HRESULT (WINAPI *ieframe_DllGetClassObject)(REFCLSID,REFIID,void**)`.
    static mut ieframe_DllGetClassObject: Option<
        unsafe extern "system" fn(REFCLSID, REFIID, *mut *mut c_void) -> HRESULT,
    > = None;

    if ieframe_DllGetClassObject.is_none() {
        ieframe_instance_local = get_ieframe_instance();
        if ieframe_instance_local.is_null() {
            return CLASS_E_CLASSNOTAVAILABLE;
        }

        ieframe_DllGetClassObject = core::mem::transmute::<
            FARPROC,
            Option<unsafe extern "system" fn(REFCLSID, REFIID, *mut *mut c_void) -> HRESULT>,
        >(GetProcAddress(
            ieframe_instance_local,
            b"DllGetClassObject\0".as_ptr() as LPCSTR,
        ));
        if ieframe_DllGetClassObject.is_none() {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
    }

    return ieframe_DllGetClassObject.unwrap_unchecked()(rclsid, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: REFCLSID,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!(
        "(%s %s %p)\n",
        debugstr_guid(rclsid),
        debugstr_guid(riid),
        ppv
    );
    if IsEqualGUID!(&CLSID_WebBrowser, rclsid)
        || IsEqualGUID!(&CLSID_WebBrowser_V1, rclsid)
        || IsEqualGUID!(&CLSID_InternetShortcut, rclsid)
        || IsEqualGUID!(&CLSID_CUrlHistory, rclsid)
        || IsEqualGUID!(&CLSID_ShellUIHelper, rclsid)
        || IsEqualGUID!(&CLSID_TaskbarList, rclsid)
    {
        return get_ieframe_object(rclsid, riid, ppv);
    }

    {
        let hr: HRESULT = SHDOCVW_DllGetClassObject(rclsid, riid, ppv);
        if hr >= 0 {
            return hr;
        }
    }

    /* As a last resort, figure if the CLSID belongs to a 'Shell Instance Object' */
    return SHDOCVW_GetShellInstanceObjectClassObject(rclsid, riid, ppv);
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    TRACE!("\n");
    SHDOCVW_DllRegisterServer();
    return __wine_register_resources(instance);
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    TRACE!("\n");
    SHDOCVW_DllUnregisterServer();
    return __wine_unregister_resources(instance);
}

#[no_mangle]
pub unsafe extern "system" fn IEWinMain(szCommandLine: LPSTR, nShowWindow: i32) -> DWORD {
    let mut cmdline: *mut WCHAR = core::ptr::null_mut();
    let mut ret: DWORD = 0;
    let mut len: DWORD = 0;

    TRACE!("%s %d\n", debugstr_a(szCommandLine), nShowWindow);

    let pIEWinMain_raw: *mut core::ffi::c_void =
        core::mem::transmute::<FARPROC, *mut core::ffi::c_void>(GetProcAddress(
            get_ieframe_instance(),
            MAKEINTRESOURCEA!(101),
        ));
    if pIEWinMain_raw.is_null() {
        ExitProcess(1);
    }
    // C: `DWORD (WINAPI *pIEWinMain)(const WCHAR*,int)`.
    let pIEWinMain: unsafe extern "system" fn(*const WCHAR, i32) -> DWORD = core::mem::transmute::<
        *mut core::ffi::c_void,
        unsafe extern "system" fn(*const WCHAR, i32) -> DWORD,
    >(pIEWinMain_raw);

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        szCommandLine as LPCSTR,
        -1,
        core::ptr::null_mut::<WCHAR>(),
        0,
    ) as DWORD;
    cmdline =
        heap_alloc(((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _)
            as *mut WCHAR;
    if cmdline.is_null() {
        ExitProcess(1);
    }
    MultiByteToWideChar(
        CP_ACP,
        0,
        szCommandLine as LPCSTR,
        -1,
        cmdline as LPWSTR,
        len as i32,
    );

    ret = pIEWinMain(cmdline, nShowWindow);

    heap_free(cmdline as *mut core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinst: HINSTANCE,
    fdwReason: DWORD,
    fImpLoad: LPVOID,
) -> BOOL {
    WINE_TRACE!("%p 0x%x %p\n", hinst, fdwReason, fImpLoad);
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            instance = hinst;
            SHDOCVW_Init(hinst);
            DisableThreadLibraryCalls(hinst);
        }
        DLL_PROCESS_DETACH => {
            if fImpLoad.is_null() {
                if !SHDOCVW_hshell32.is_null() {
                    FreeLibrary(SHDOCVW_hshell32);
                }
                if !ieframe_instance.is_null() {
                    FreeLibrary(ieframe_instance);
                }
            }
        }
        _ => {}
    }
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if SHDOCVW_DllCanUnloadNow() != S_OK {
        return S_FALSE;
    }
    if SHDOCVW_refCount != 0 {
        S_FALSE
    } else {
        S_OK
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllGetVersion(info: *mut DLLVERSIONINFO) -> HRESULT {
    if (*info).cbSize as usize != core::mem::size_of::<DLLVERSIONINFO>() {
        FIXME!("support DLLVERSIONINFO2\n");
    }

    /* this is what IE6 on Windows 98 reports */
    (*info).dwMajorVersion = 6;
    (*info).dwMinorVersion = 0;
    (*info).dwBuildNumber = 2600;
    (*info).dwPlatformID = DLLVER_PLATFORM_WINDOWS;

    return NOERROR;
}

#[no_mangle]
pub unsafe extern "system" fn DllInstall(bInstall: BOOL, cmdline: LPCWSTR) -> HRESULT {
    FIXME!(
        "(%s, %s): stub!\n",
        if bInstall != 0 {
            b"TRUE\0".as_ptr()
        } else {
            b"FALSE\0".as_ptr()
        },
        debugstr_w(cmdline)
    );
    S_OK
}

unsafe extern "C" fn SHDOCVW_LoadShell32() -> BOOL {
    if !SHDOCVW_hshell32.is_null() {
        return (TRUE) as BOOL;
    }
    SHDOCVW_hshell32 = LoadLibraryA(b"shell32.dll\0" as *const u8 as LPCSTR) as HMODULE;
    return (SHDOCVW_hshell32 != core::ptr::null_mut() as HMODULE) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn ShellDDEInit(start: BOOL) -> BOOL {
    TRACE!("(%d)\n", start);
    if pShellDDEInit.is_none() {
        if SHDOCVW_LoadShell32() == 0 {
            return (FALSE) as BOOL;
        }
        pShellDDEInit = core::mem::transmute::<
            FARPROC,
            Option<unsafe extern "system" fn(BOOL) -> BOOL>,
        >(GetProcAddress(SHDOCVW_hshell32 as HINSTANCE, 188 as LPCSTR));
    }

    if pShellDDEInit.is_some() {
        return (pShellDDEInit.unwrap_unchecked())(start);
    } else {
        return (FALSE) as BOOL;
    }
}

#[no_mangle]
pub unsafe extern "system" fn RunInstallUninstallStubs() -> DWORD {
    FIXME!("(), stub!\n");
    0x0deadbee
}

#[no_mangle]
pub unsafe extern "system" fn RunInstallUninstallStubs2(arg: i32) -> DWORD {
    FIXME!("(%d), stub!\n", arg);
    0x0deadbee
}

#[no_mangle]
pub unsafe extern "system" fn SetQueryNetSessionCount(arg: DWORD) -> DWORD {
    FIXME!("(%u), stub!\n", arg);
    0
}

unsafe extern "C" fn fetch_shlwapi_ordinal(ord: UINT_PTR) -> *mut ::core::ffi::c_void {
    static mut shlwapiW: [u16; 12] = [
        0x0073u16, 0x0068, 0x006C, 0x0077, 0x0061, 0x0070, 0x0069, 0x002E, 0x0064, 0x006C, 0x006C,
        0x0000,
    ];
    static mut h: HANDLE = ::core::ptr::null_mut();

    if h.is_null() && {
        h = GetModuleHandleW(core::ptr::addr_of!(shlwapiW) as LPCWSTR) as HANDLE;
        h.is_null()
    } {
        return core::ptr::null_mut();
    }
    return (GetProcAddress(h as HINSTANCE, ord as LPCSTR))
        .map_or(core::ptr::null_mut(), |f| f as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn WhichPlatformFORWARD() -> DWORD {
    static mut p: Option<unsafe extern "system" fn() -> DWORD> = None;
    if p.is_some() || {
        p = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "system" fn() -> DWORD>,
        >(fetch_shlwapi_ordinal(276));
        p.is_some()
    } {
        return (p.unwrap_unchecked())();
    }
    return 1;
}

#[no_mangle]
pub unsafe extern "system" fn StopWatchModeFORWARD() {
    static mut p: Option<unsafe extern "system" fn()> = None;
    if p.is_some() || {
        p = ::core::mem::transmute::<*mut ::core::ffi::c_void, Option<unsafe extern "system" fn()>>(
            fetch_shlwapi_ordinal(241),
        );
        p.is_some()
    } {
        (p.unwrap_unchecked())();
    }
}

#[no_mangle]
pub unsafe extern "system" fn StopWatchFlushFORWARD() {
    static mut p: Option<unsafe extern "system" fn()> = None;
    if p.is_some() || {
        p = ::core::mem::transmute::<*mut ::core::ffi::c_void, Option<unsafe extern "system" fn()>>(
            fetch_shlwapi_ordinal(242),
        );
        p.is_some()
    } {
        (p.unwrap_unchecked())();
    }
}
#[no_mangle]
pub unsafe extern "system" fn StopWatchAFORWARD(
    mut dwClass: DWORD,
    mut lpszStr: LPCSTR,
    mut dwUnknown: DWORD,
    mut dwMode: DWORD,
    mut dwTimeStamp: DWORD,
) -> DWORD {
    static mut p: Option<unsafe extern "system" fn(DWORD, LPCSTR, DWORD, DWORD, DWORD) -> DWORD> =
        None;
    if p.is_some() || {
        p = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "system" fn(DWORD, LPCSTR, DWORD, DWORD, DWORD) -> DWORD>,
        >(fetch_shlwapi_ordinal(243 as UINT_PTR));
        p.is_some()
    } {
        return (p.unwrap_unchecked())(dwClass, lpszStr, dwUnknown, dwMode, dwTimeStamp);
    }
    return ERROR_CALL_NOT_IMPLEMENTED as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn StopWatchWFORWARD(
    dwClass: DWORD,
    lpszStr: LPCWSTR,
    dwUnknown: DWORD,
    dwMode: DWORD,
    dwTimeStamp: DWORD,
) -> DWORD {
    static mut p: Option<unsafe extern "system" fn(DWORD, LPCWSTR, DWORD, DWORD, DWORD) -> DWORD> =
        None;
    if p.is_some() || {
        p = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "system" fn(DWORD, LPCWSTR, DWORD, DWORD, DWORD) -> DWORD>,
        >(fetch_shlwapi_ordinal(244));
        p.is_some()
    } {
        return (p.unwrap_unchecked())(dwClass, lpszStr, dwUnknown, dwMode, dwTimeStamp);
    }
    return ERROR_CALL_NOT_IMPLEMENTED as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn URLSubRegQueryA(
    regpath: LPCSTR,
    name: LPCSTR,
    type_: DWORD,
    out: LPSTR,
    outlen: DWORD,
    unknown: DWORD,
) -> HRESULT {
    let mut buffer: [CHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut len: DWORD;
    let mut res: LONG;

    TRACE!(
        "(%s, %s, %d, %p, %d, %d)\n",
        debugstr_a(regpath),
        debugstr_a(name),
        type_,
        out,
        outlen,
        unknown
    );
    if out.is_null() {
        return S_OK;
    }

    len = core::mem::size_of::<[CHAR; (INTERNET_MAX_URL_LENGTH) as _]>() as DWORD;
    res = SHRegGetUSValueA(
        regpath,
        name,
        core::ptr::null_mut(),
        (buffer.as_mut_ptr()).cast(),
        &mut len,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
        0,
    );
    if res == 0 {
        lstrcpynA(out, buffer.as_ptr(), outlen as core::ffi::c_int);
        return S_OK;
    }

    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn ParseURLFromOutsideSourceW(
    url: LPCWSTR,
    out: LPWSTR,
    plen: LPDWORD,
    unknown: LPDWORD,
) -> DWORD {
    let mut buffer_in: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] =
        [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut buffer_out: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] =
        [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut ptr: LPCWSTR = url;
    let mut hr: HRESULT;
    let mut needed: DWORD;
    let mut len: DWORD;
    let mut res: DWORD;

    TRACE!(
        "(%s, %p, %p, %p) len: %d, unknown: 0x%x\n",
        debugstr_w(url),
        out,
        plen,
        unknown,
        if !plen.is_null() { *plen } else { 0 },
        if !unknown.is_null() { *unknown } else { 0 }
    );
    if PathIsURLW(ptr) == 0 {
        len = (::core::mem::size_of::<[WCHAR; (INTERNET_MAX_URL_LENGTH) as _]>()
            / ::core::mem::size_of::<WCHAR>()) as DWORD;
        buffer_in[0] = 0;
        hr = UrlApplySchemeW(
            ptr,
            buffer_in.as_mut_ptr(),
            &mut len,
            URL_APPLY_GUESSSCHEME | URL_APPLY_DEFAULT,
        );
        TRACE!("got 0x%x with %s\n", hr, debugstr_w(buffer_in.as_ptr()));
        if hr == S_OK {
            /* we parsed the url to buffer_in */
            ptr = buffer_in.as_ptr();
        } else {
            FIXME!("call search hook for %s\n", debugstr_w(ptr));
        }
    }

    len = (::core::mem::size_of::<[WCHAR; (INTERNET_MAX_URL_LENGTH) as _]>()
        / ::core::mem::size_of::<WCHAR>()) as DWORD;
    buffer_out[0] = '\0' as WCHAR;
    hr = UrlCanonicalizeW(
        ptr,
        buffer_out.as_mut_ptr(),
        &mut len,
        URL_ESCAPE_SPACES_ONLY,
    );
    needed = (lstrlenW(buffer_out.as_ptr()) + 1) as DWORD;
    TRACE!(
        "got 0x%x with %s (need %d)\n",
        hr,
        debugstr_w(buffer_out.as_ptr()),
        needed
    );

    res = 0;
    if *plen >= needed {
        if !out.is_null() {
            lstrcpyW(out, buffer_out.as_ptr());
            /* On success, 1 is returned for unicode version */
            res = 1;
        }
        needed -= 1;
    }

    *plen = needed;

    TRACE!("=> %d\n", res);
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn ParseURLFromOutsideSourceA(
    url: LPCSTR,
    out: LPSTR,
    plen: LPDWORD,
    unknown: LPDWORD,
) -> DWORD {
    let mut buffer: [WCHAR; (INTERNET_MAX_URL_LENGTH) as _] = [0; (INTERNET_MAX_URL_LENGTH) as _];
    let mut urlW: LPWSTR = core::ptr::null_mut();
    let mut needed: DWORD;
    let mut res: DWORD;
    let mut len: DWORD;

    TRACE!(
        "(%s, %p, %p, %p) len: %d, unknown: 0x%x\n",
        debugstr_a(url),
        out,
        plen,
        unknown,
        if !plen.is_null() { *plen } else { 0 },
        if !unknown.is_null() { *unknown } else { 0 }
    );
    if !url.is_null() {
        len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            url,
            -(1 as i32),
            core::ptr::null_mut(),
            0 as i32,
        ) as DWORD;
        urlW = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            url,
            -(1 as i32),
            urlW,
            len as i32,
        );
    }

    len = (core::mem::size_of::<[WCHAR; (INTERNET_MAX_URL_LENGTH) as _]>()
        / core::mem::size_of::<WCHAR>()) as DWORD;
    ParseURLFromOutsideSourceW(urlW as LPCWSTR, buffer.as_mut_ptr(), &mut len, unknown);
    HeapFree(GetProcessHeap(), 0 as DWORD, urlW as LPVOID);

    needed = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        buffer.as_ptr(),
        -(1 as i32),
        core::ptr::null_mut(),
        0 as i32,
        core::ptr::null(),
        core::ptr::null_mut(),
    ) as DWORD;

    res = 0 as DWORD;
    if *plen >= needed {
        if !out.is_null() {
            WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                buffer.as_ptr(),
                -(1 as i32),
                out,
                *plen as i32,
                core::ptr::null(),
                core::ptr::null_mut(),
            );
            /* On success, string size including terminating 0 is returned for ansi version */
            res = needed;
        }
        needed = needed.wrapping_sub(1);
    }

    *plen = needed;

    TRACE!("=> %d\n", res);
    res
}

#[no_mangle]
pub unsafe extern "system" fn IEParseDisplayNameWithBCW(
    codepage: DWORD,
    lpszDisplayName: LPCWSTR,
    pbc: LPBC,
    ppidl: *mut LPITEMIDLIST,
) -> HRESULT {
    FIXME!(
        "stub: 0x%x %s %p %p\n",
        codepage,
        debugstr_w(lpszDisplayName),
        pbc,
        ppidl
    );
    E_FAIL
}

#[no_mangle]
pub unsafe extern "system" fn SHRestricted2W(res: DWORD, url: LPCWSTR, reserved: DWORD) -> DWORD {
    FIXME!("(%d %s %d) stub\n", res, debugstr_w(url), reserved);
    0
}

#[no_mangle]
pub unsafe extern "system" fn SHRestricted2A(
    restriction: DWORD,
    url: LPCSTR,
    reserved: DWORD,
) -> DWORD {
    TRACE!("(%d, %s, %d)\n", restriction, debugstr_a(url), reserved);
    let mut urlW: LPWSTR = core::ptr::null_mut();
    let mut res: DWORD;
    if !url.is_null() {
        let len: DWORD =
            MultiByteToWideChar(CP_ACP, 0, url, -(1 as i32), core::ptr::null_mut(), 0) as DWORD;
        urlW = heap_alloc(
            ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        MultiByteToWideChar(CP_ACP, 0, url, -(1 as i32), urlW, len as i32);
    }
    res = SHRestricted2W(restriction, urlW as LPCWSTR, reserved);
    heap_free(urlW as *mut core::ffi::c_void);
    res
}

#[no_mangle]
pub unsafe extern "system" fn ImportPrivacySettings(
    filename: LPCWSTR,
    pGlobalPrefs: *mut BOOL,
    pPerSitePrefs: *mut BOOL,
) -> BOOL {
    FIXME!(
        "(%s, %p->%d, %p->%d): stub\n",
        debugstr_w(filename),
        pGlobalPrefs,
        if !pGlobalPrefs.is_null() {
            *pGlobalPrefs
        } else {
            0
        },
        pPerSitePrefs,
        if !pPerSitePrefs.is_null() {
            *pPerSitePrefs
        } else {
            0
        }
    );
    if !pGlobalPrefs.is_null() {
        *pGlobalPrefs = (FALSE as i32);
    }
    if !pPerSitePrefs.is_null() {
        *pPerSitePrefs = (FALSE as i32);
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn ResetProfileSharing(hwnd: HWND) -> HRESULT {
    FIXME!("(%p) stub\n", hwnd);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn InstallReg_RunDLL(
    hwnd: HWND,
    handle: HINSTANCE,
    cmdline: LPCSTR,
    show: INT,
) {
    FIXME!("(%p %p %s %x)\n", hwnd, handle, debugstr_a(cmdline), show);
}

#[no_mangle]
pub unsafe extern "system" fn DoFileDownload(filename: LPWSTR) -> BOOL {
    FIXME!("(%s) stub\n", debugstr_w(filename));
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DoOrganizeFavDlgW(hwnd: HWND, initDir: LPCWSTR) -> BOOL {
    FIXME!("(%p %s) stub\n", hwnd, debugstr_w(initDir));
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DoOrganizeFavDlg(hwnd: HWND, initDir: LPCSTR) -> BOOL {
    TRACE!("(%p %s)\n", hwnd, debugstr_a(initDir));
    let mut initDirW: LPWSTR = core::ptr::null_mut();
    let mut res: BOOL;

    if !initDir.is_null() {
        let len: DWORD =
            MultiByteToWideChar(CP_ACP, 0, initDir, -1, core::ptr::null_mut(), 0) as DWORD;
        initDirW = heap_alloc(
            ((len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T)) as _,
        ) as LPWSTR;
        MultiByteToWideChar(CP_ACP, 0, initDir, -1, initDirW, len as ::core::ffi::c_int);
    }
    res = DoOrganizeFavDlgW(hwnd, initDirW as LPCWSTR);
    heap_free(initDirW as *mut core::ffi::c_void);
    res
}
