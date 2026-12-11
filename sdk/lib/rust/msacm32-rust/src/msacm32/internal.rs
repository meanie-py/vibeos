use crate::msacm32::driver::acmDriverClose;
use crate::msacm32::driver::acmDriverOpen;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut MSACM_hHeap: HANDLE = NULL;

#[no_mangle]
pub static mut MSACM_pFirstACMDriverID: PWINE_ACMDRIVERID =
    ::core::ptr::null::<_WINE_ACMDRIVERID>() as *mut _WINE_ACMDRIVERID;

static mut MSACM_pLastACMDriverID: PWINE_ACMDRIVERID =
    ::core::ptr::null::<_WINE_ACMDRIVERID>() as *mut _WINE_ACMDRIVERID;

static mut MSACM_suspendBroadcastCount: DWORD = 0 as DWORD;

static mut MSACM_pendingBroadcast: BOOL = (FALSE as i32);

static mut MSACM_pFirstACMNotifyWnd: PWINE_ACMNOTIFYWND =
    ::core::ptr::null::<_WINE_ACMNOTIFYWND>() as *mut _WINE_ACMNOTIFYWND;

static mut MSACM_pLastACMNotifyWnd: PWINE_ACMNOTIFYWND =
    ::core::ptr::null::<_WINE_ACMNOTIFYWND>() as *mut _WINE_ACMNOTIFYWND;

static mut MSACM_pFirstACMLocalDriver: PWINE_ACMLOCALDRIVER =
    ::core::ptr::null::<_WINE_ACMLOCALDRIVER>() as *mut _WINE_ACMLOCALDRIVER;

static mut MSACM_pLastACMLocalDriver: PWINE_ACMLOCALDRIVER =
    ::core::ptr::null::<_WINE_ACMLOCALDRIVER>() as *mut _WINE_ACMLOCALDRIVER;

#[no_mangle]
pub unsafe extern "C" fn MSACM_RegisterDriverFromRegistry(pszRegEntry: LPCWSTR) -> PWINE_ACMDRIVERID {
    static msacmW: [WCHAR; 6] = [0x004Du16, 0x0053, 0x0041, 0x0043, 0x004D, 0x002E];
    static drvkey: [WCHAR; 55] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0044, 0x0072, 0x0069, 0x0076, 0x0065,
    0x0072, 0x0073, 0x0033, 0x0032, 0x0000,
];
    let mut buf: [WCHAR; 2048] = [0; 2048];
    let mut bufLen: DWORD = 0;
    let mut lRet: DWORD = 0;
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();

    /* The requested registry entry must have the format msacm.XXXXX in order to
       be recognized in any future sessions of msacm
     */
    if 0 == _wcsnicmp(pszRegEntry, core::ptr::addr_of!(msacmW) as LPCWSTR, (ARRAY_SIZE!(msacmW)) as _) {
        lRet = RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            core::ptr::addr_of!(drvkey) as LPCWSTR,
            0,
            KEY_QUERY_VALUE,
            core::ptr::addr_of_mut!(hKey),
        ) as DWORD;
        if lRet != ERROR_SUCCESS {
            WARN!("unable to open registry key - 0x%08x\n", lRet);
        } else {
            bufLen = core::mem::size_of::<[WCHAR; 2048]>() as DWORD;
            lRet = RegQueryValueExW(
                hKey,
                pszRegEntry,
                core::ptr::null_mut::<DWORD>(),
                core::ptr::null_mut::<DWORD>(),
                core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPBYTE,
                core::ptr::addr_of_mut!(bufLen),
            ) as DWORD;
            if lRet != ERROR_SUCCESS {
                WARN!("unable to query requested subkey %s - 0x%08x\n", debugstr_w(pszRegEntry as *const WCHAR), lRet);
            } else {
                MSACM_RegisterDriver(
                    pszRegEntry,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                    core::ptr::null_mut(),
                );
            }
            RegCloseKey(hKey);
        }
    }
    return padid;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_FindFormatTagInCache(padid: *const WINE_ACMDRIVERID, fmtTag: DWORD, idx: LPDWORD) -> BOOL {
    let mut i: ::core::ffi::c_uint;

    i = 0 as ::core::ffi::c_uint;
    while (i as DWORD) < (*padid).cFormatTags {
        if (*(*padid).aFormatTag.offset(i as isize)).dwFormatTag == fmtTag {
            if !idx.is_null() {
                *idx = i as DWORD;
            }
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn MSACM_FillCache(padid: PWINE_ACMDRIVERID) -> BOOL {
    let mut had: HACMDRIVER = core::ptr::null_mut();
    let mut ntag: ::core::ffi::c_uint;
    let mut add: ACMDRIVERDETAILSW = ::core::mem::zeroed();
    let mut aftd: ACMFORMATTAGDETAILSW = ::core::mem::zeroed();

    'errCleanUp: {
        if acmDriverOpen(&raw mut had, padid as HACMDRIVERID, 0 as DWORD)
            != 0 as MMRESULT
        {
            return FALSE as BOOL;
        }

        (*padid).aFormatTag = ::core::ptr::null_mut();
        add.cbStruct = ::core::mem::size_of::<ACMDRIVERDETAILSW>() as DWORD;
        if MSACM_Message(
            had,
            ACMDM_DRIVER_DETAILS as UINT,
            &raw mut add as LPARAM,
            0 as LPARAM,
        ) != 0
        {
            break 'errCleanUp;
        }

        if add.cFormatTags > 0 as DWORD {
            let _format_index: usize = 0 as usize;
            (*padid).aFormatTag = HeapAlloc(
                MSACM_hHeap,
                HEAP_ZERO_MEMORY as DWORD,
                (add.cFormatTags as SIZE_T)
                    .wrapping_mul(::core::mem::size_of::<_WINE_ACMDRIVERID__bindgen_ty_1>() as SIZE_T),
            ) as *mut _WINE_ACMDRIVERID__bindgen_ty_1;
            if (*padid).aFormatTag.is_null() {
                break 'errCleanUp;
            }
        }

        (*padid).cFormatTags = add.cFormatTags;
        (*padid).cFilterTags = add.cFilterTags;
        (*padid).fdwSupport = add.fdwSupport;

        aftd.cbStruct = ::core::mem::size_of::<ACMFORMATTAGDETAILSW>() as DWORD;

        ntag = 0 as ::core::ffi::c_uint;
        while (ntag as DWORD) < add.cFormatTags {
            aftd.dwFormatTagIndex = ntag as DWORD;
            if MSACM_Message(
                had,
                ACMDM_FORMATTAG_DETAILS as UINT,
                &raw mut aftd as LPARAM,
                ACM_FORMATTAGDETAILSF_INDEX as LPARAM,
            ) != 0
            {
                break 'errCleanUp;
            }
            (*(*padid).aFormatTag.offset(ntag as isize)).dwFormatTag = aftd.dwFormatTag;
            (*(*padid).aFormatTag.offset(ntag as isize)).cbwfx = aftd.cbFormatSize;
            ntag = ntag.wrapping_add(1);
        }

        acmDriverClose(had, 0 as DWORD);

        return TRUE as BOOL;
    }

    // errCleanUp:
    if !had.is_null() {
        acmDriverClose(had, 0 as DWORD);
    }
    HeapFree(MSACM_hHeap, 0 as DWORD, (*padid).aFormatTag as PVOID);
    (*padid).aFormatTag = ::core::ptr::null_mut();
    return FALSE as BOOL;
}

unsafe extern "C" fn MSACM_GetRegistryKey(padid: *const WINE_ACMDRIVERID) -> LPWSTR {
    static baseKey: [u16; 56] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0041,
    0x0075, 0x0064, 0x0069, 0x006F, 0x0043, 0x006F, 0x006D, 0x0070, 0x0072, 0x0065,
    0x0073, 0x0073, 0x0069, 0x006F, 0x006E, 0x004D, 0x0061, 0x006E, 0x0061, 0x0067,
    0x0065, 0x0072, 0x005C, 0x0044, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0043,
    0x0061, 0x0063, 0x0068, 0x0065, 0x005C, 0x0000,
];
    let mut ret: LPWSTR;
    let mut len: ::core::ffi::c_int;

    if (*padid).pszDriverAlias.is_null() {
        ERR!("No alias needed for registry entry\n");
        return ::core::ptr::null_mut::<WCHAR>();
    }
    len = lstrlenW(&raw const baseKey as LPCWSTR);
    ret = HeapAlloc(
        MSACM_hHeap,
        0,
        ((len + lstrlenW((*padid).pszDriverAlias as LPCWSTR) + 1) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }

    lstrcpyW(ret, &raw const baseKey as LPCWSTR);
    lstrcpyW(ret.offset(len as isize), (*padid).pszDriverAlias as LPCWSTR);
    CharLowerW(ret.offset(len as isize));
    return ret;
}

unsafe extern "C" fn MSACM_ReadCache(padid: PWINE_ACMDRIVERID) -> BOOL {
    let key: LPWSTR = MSACM_GetRegistryKey(padid);
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut type_: DWORD = 0;
    let mut size: DWORD = 0;

    if key.is_null() {
        return (FALSE) as BOOL;
    }

    (*padid).aFormatTag = core::ptr::null_mut();

    'errCleanUp: {
        if RegCreateKeyW(HKEY_LOCAL_MACHINE, key, core::ptr::addr_of_mut!(hKey)) != 0 {
            break 'errCleanUp;
        }

        size = core::mem::size_of::<DWORD>() as DWORD;
        if RegQueryValueExA(
            hKey,
            b"cFormatTags\0".as_ptr() as *const i8,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            core::ptr::addr_of_mut!((*padid).cFormatTags) as *mut core::ffi::c_void as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) != 0
        {
            break 'errCleanUp;
        }

        size = core::mem::size_of::<DWORD>() as DWORD;
        if RegQueryValueExA(
            hKey,
            b"cFilterTags\0".as_ptr() as *const i8,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            core::ptr::addr_of_mut!((*padid).cFilterTags) as *mut core::ffi::c_void as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) != 0
        {
            break 'errCleanUp;
        }

        size = core::mem::size_of::<DWORD>() as DWORD;
        if RegQueryValueExA(
            hKey,
            b"fdwSupport\0".as_ptr() as *const i8,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            core::ptr::addr_of_mut!((*padid).fdwSupport) as *mut core::ffi::c_void as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) != 0
        {
            break 'errCleanUp;
        }

        if (*padid).cFormatTags > 0 {
            size = ((*padid).cFormatTags as usize)
                .wrapping_mul(core::mem::size_of::<_WINE_ACMDRIVERID__bindgen_ty_1>()) as DWORD;
            (*padid).aFormatTag = HeapAlloc(
                MSACM_hHeap,
                HEAP_ZERO_MEMORY,
                size as SIZE_T,
            ) as *mut _WINE_ACMDRIVERID__bindgen_ty_1;
            if (*padid).aFormatTag.is_null() {
                break 'errCleanUp;
            }
            if RegQueryValueExA(
                hKey,
                b"aFormatTagCache\0".as_ptr() as *const i8,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(type_),
                (*padid).aFormatTag as *mut core::ffi::c_void as LPBYTE,
                core::ptr::addr_of_mut!(size),
            ) != 0
            {
                break 'errCleanUp;
            }
        }

        HeapFree(MSACM_hHeap, 0, key as PVOID);
        return (TRUE) as BOOL;
    }

    // errCleanUp:
    HeapFree(MSACM_hHeap, 0, key as PVOID);
    HeapFree(MSACM_hHeap, 0, (*padid).aFormatTag as PVOID);
    (*padid).aFormatTag = core::ptr::null_mut();
    RegCloseKey(hKey);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn MSACM_WriteCache(padid: *const WINE_ACMDRIVERID) -> BOOL {
    let key: LPWSTR = MSACM_GetRegistryKey(padid);
    let mut hKey: HKEY = core::ptr::null_mut();

    if key.is_null() {
        return (FALSE) as BOOL;
    }

    'errCleanUp: {
        if RegCreateKeyW(HKEY_LOCAL_MACHINE, key as LPCWSTR, core::ptr::addr_of_mut!(hKey)) != 0 {
            break 'errCleanUp;
        }

        if RegSetValueExA(
            hKey,
            b"cFormatTags\0" as *const u8 as LPCSTR,
            0 as DWORD,
            REG_DWORD as DWORD,
            core::ptr::addr_of!((*padid).cFormatTags) as *const core::ffi::c_void as *const BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        ) != 0
        {
            break 'errCleanUp;
        }
        if RegSetValueExA(
            hKey,
            b"cFilterTags\0" as *const u8 as LPCSTR,
            0 as DWORD,
            REG_DWORD as DWORD,
            core::ptr::addr_of!((*padid).cFilterTags) as *const core::ffi::c_void as *const BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        ) != 0
        {
            break 'errCleanUp;
        }
        if RegSetValueExA(
            hKey,
            b"fdwSupport\0" as *const u8 as LPCSTR,
            0 as DWORD,
            REG_DWORD as DWORD,
            core::ptr::addr_of!((*padid).fdwSupport) as *const core::ffi::c_void as *const BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        ) != 0
        {
            break 'errCleanUp;
        }
        if RegSetValueExA(
            hKey,
            b"aFormatTagCache\0" as *const u8 as LPCSTR,
            0 as DWORD,
            REG_BINARY as DWORD,
            (*padid).aFormatTag as *mut core::ffi::c_void as *const BYTE,
            ((*padid).cFormatTags as usize)
                .wrapping_mul(core::mem::size_of_val(&(*((*padid).aFormatTag).add((0) as usize))) as usize)
                as DWORD,
        ) != 0
        {
            break 'errCleanUp;
        }
        HeapFree(MSACM_hHeap, 0 as DWORD, key as PVOID);
        return (TRUE) as BOOL;
    }

    HeapFree(MSACM_hHeap, 0 as DWORD, key as PVOID);
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_RegisterDriver(
    pszDriverAlias: LPCWSTR,
    pszFileName: LPCWSTR,
    pLocalDriver: PWINE_ACMLOCALDRIVER,
) -> PWINE_ACMDRIVERID {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();

    padid = HeapAlloc(MSACM_hHeap, 0, core::mem::size_of::<WINE_ACMDRIVERID>() as SIZE_T) as PWINE_ACMDRIVERID;
    if padid.is_null() {
        return core::ptr::null_mut();
    }
    (*padid).obj.dwType = WINE_ACMOBJ_DRIVERID;
    (*padid).obj.pACMDriverID = padid;
    (*padid).pszDriverAlias = core::ptr::null_mut();
    if !pszDriverAlias.is_null() {
        (*padid).pszDriverAlias = HeapAlloc(
            MSACM_hHeap,
            0,
            ((lstrlenW(pszDriverAlias) + 1) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*padid).pszDriverAlias.is_null() {
            HeapFree(MSACM_hHeap, 0, padid as PVOID);
            return core::ptr::null_mut();
        }
        lstrcpyW((*padid).pszDriverAlias, pszDriverAlias);
    }
    (*padid).pszFileName = core::ptr::null_mut();
    if !pszFileName.is_null() {
        (*padid).pszFileName = HeapAlloc(
            MSACM_hHeap,
            0,
            ((lstrlenW(pszFileName) + 1) as SIZE_T)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if (*padid).pszFileName.is_null() {
            HeapFree(MSACM_hHeap, 0, (*padid).pszDriverAlias as PVOID);
            HeapFree(MSACM_hHeap, 0, padid as PVOID);
            return core::ptr::null_mut();
        }
        lstrcpyW((*padid).pszFileName, pszFileName);
    }
    (*padid).pLocalDriver = pLocalDriver;

    (*padid).pACMDriverList = core::ptr::null_mut();

    if !pLocalDriver.is_null() {
        (*padid).pPrevACMDriverID = core::ptr::null_mut();
        (*padid).pNextACMDriverID = MSACM_pFirstACMDriverID;
        if !MSACM_pFirstACMDriverID.is_null() {
            (*MSACM_pFirstACMDriverID).pPrevACMDriverID = padid;
        }
        MSACM_pFirstACMDriverID = padid;
        if MSACM_pLastACMDriverID.is_null() {
            MSACM_pLastACMDriverID = padid;
        }
    } else {
        (*padid).pNextACMDriverID = core::ptr::null_mut();
        (*padid).pPrevACMDriverID = MSACM_pLastACMDriverID;
        if !MSACM_pLastACMDriverID.is_null() {
            (*MSACM_pLastACMDriverID).pNextACMDriverID = padid;
        }
        MSACM_pLastACMDriverID = padid;
        if MSACM_pFirstACMDriverID.is_null() {
            MSACM_pFirstACMDriverID = padid;
        }
    }
    /* disable the driver if we cannot load the cache */
    if ((*padid).pszDriverAlias.is_null() || MSACM_ReadCache(padid) == 0)
        && MSACM_FillCache(padid) == 0
    {
        WARN!(
            "Couldn't load cache for ACM driver (%s)\n",
            debugstr_w(pszFileName as *const WCHAR)
        );
        MSACM_UnregisterDriver(padid);
        return core::ptr::null_mut();
    }

    if !pLocalDriver.is_null() {
        (*padid).fdwSupport |= ACMDRIVERDETAILS_SUPPORTF_LOCAL;
    }
    return padid;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_RegisterAllDrivers() {
    static msacm32: [u16; 12] = [
    0x006Du16, 0x0073, 0x0061, 0x0063, 0x006D, 0x0033, 0x0032, 0x002E, 0x0064, 0x006C,
    0x006C, 0x0000,
];
    static msacmW: [u16; 6] = [0x004Du16, 0x0053, 0x0041, 0x0043, 0x004D, 0x002E];
    static drv32: [u16; 10] = [0x0064u16, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0073, 0x0033, 0x0032, 0x0000];
    static sys: [u16; 11] = [
    0x0073u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x002E, 0x0069, 0x006E, 0x0069,
    0x0000,
];
    static drvkey: [u16; 55] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0044, 0x0072, 0x0069, 0x0076, 0x0065,
    0x0072, 0x0073, 0x0033, 0x0032, 0x0000,
];
    let mut i: DWORD = 0;
    let mut cnt: DWORD = 0;
    let mut bufLen: DWORD = 0;
    let mut lRet: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut buf: [WCHAR; 2048] = core::mem::zeroed();
    let mut valname: [WCHAR; 64] = core::mem::zeroed();
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut s: *mut WCHAR = core::ptr::null_mut();
    let mut lastWrite: FILETIME = core::mem::zeroed();
    let mut hKey: HKEY = core::ptr::null_mut();

    /* FIXME: What if the user edits system.ini while the program is running?
     * Does Windows handle that?  */
    if !MSACM_pFirstACMDriverID.is_null() {
        return;
    }

    lRet = RegOpenKeyExW(
        HKEY_LOCAL_MACHINE,
        core::ptr::addr_of!(drvkey) as LPCWSTR,
        0,
        KEY_QUERY_VALUE,
        core::ptr::addr_of_mut!(hKey),
    ) as DWORD;
    if lRet == ERROR_SUCCESS {
        RegQueryInfoKeyW(
            hKey,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(cnt),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        i = 0;
        while i < cnt {
            'body: {
                bufLen = ARRAY_SIZE!(buf) as DWORD;
                lRet = RegEnumKeyExW(
                    hKey,
                    i,
                    core::ptr::addr_of_mut!(buf) as LPWSTR,
                    core::ptr::addr_of_mut!(bufLen),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(lastWrite),
                ) as DWORD;
                if lRet != ERROR_SUCCESS {
                    break 'body;
                }
                if _wcsnicmp(
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR,
                    core::ptr::addr_of!(msacmW) as *const WCHAR,
                    (ARRAY_SIZE!(msacmW)) as _,
                ) != 0
                {
                    break 'body;
                }
                name = wcschr(core::ptr::addr_of_mut!(buf) as *mut WCHAR, '=' as WCHAR)
                    as *mut WCHAR;
                if name.is_null() {
                    break 'body;
                }
                *name = 0;
                MSACM_RegisterDriver(
                    core::ptr::addr_of_mut!(buf) as LPWSTR,
                    name.offset(1 as isize) as LPCWSTR,
                    core::ptr::null_mut(),
                );
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        cnt = ARRAY_SIZE!(valname) as DWORD;
        bufLen = core::mem::size_of::<[WCHAR; 2048]>() as DWORD;
        while (RegEnumValueW(
            hKey,
            i,
            core::ptr::addr_of_mut!(valname) as LPWSTR,
            core::ptr::addr_of_mut!(cnt),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_0),
            core::ptr::addr_of_mut!(buf) as LPBYTE,
            core::ptr::addr_of_mut!(bufLen),
        ) as DWORD)
            == ERROR_SUCCESS
        {
            if _wcsnicmp(
                core::ptr::addr_of_mut!(valname) as *mut WCHAR,
                core::ptr::addr_of!(msacmW) as *const WCHAR,
                (ARRAY_SIZE!(msacmW)) as _,
            ) == 0
            {
                MSACM_RegisterDriver(
                    core::ptr::addr_of_mut!(valname) as LPCWSTR,
                    core::ptr::addr_of_mut!(buf) as LPCWSTR,
                    core::ptr::null_mut(),
                );
            }
            i = i.wrapping_add(1);
        }
        RegCloseKey(hKey);
    }

    if GetPrivateProfileSectionW(
        core::ptr::addr_of!(drv32) as LPCWSTR,
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        ARRAY_SIZE!(buf) as DWORD,
        core::ptr::addr_of!(sys) as LPCWSTR,
    ) != 0
    {
        s = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
        while *s != 0 {
            'body: {
                if _wcsnicmp(
                    s,
                    core::ptr::addr_of!(msacmW) as *const WCHAR,
                    (ARRAY_SIZE!(msacmW)) as _,
                ) != 0
                {
                    break 'body;
                }
                name = wcschr(s, '=' as WCHAR) as *mut WCHAR;
                if name.is_null() {
                    break 'body;
                }
                *name = 0;
                MSACM_RegisterDriver(
                    s as LPCWSTR,
                    name.offset(1 as isize) as LPCWSTR,
                    core::ptr::null_mut(),
                );
                *name = '=' as WCHAR;
            }
            s = s.offset((lstrlenW(s as LPCWSTR) + 1) as isize);
        }
    }
    MSACM_ReorderDriversByPriority();
    MSACM_RegisterDriver(
        core::ptr::addr_of!(msacm32) as LPCWSTR,
        core::ptr::addr_of!(msacm32) as LPCWSTR,
        core::ptr::null_mut(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_RegisterNotificationWindow(hNotifyWnd: HWND, dwNotifyMsg: DWORD) -> PWINE_ACMNOTIFYWND {
    let mut panwnd: PWINE_ACMNOTIFYWND = core::ptr::null_mut();
    WINE_TRACE!("(%p,0x%08x)\n", hNotifyWnd, dwNotifyMsg);
    panwnd = HeapAlloc(
        MSACM_hHeap,
        0 as DWORD,
        core::mem::size_of::<WINE_ACMNOTIFYWND>() as SIZE_T,
    ) as PWINE_ACMNOTIFYWND;
    (*panwnd).obj.dwType = WINE_ACMOBJ_NOTIFYWND;
    (*panwnd).obj.pACMDriverID = core::ptr::null_mut();
    (*panwnd).hNotifyWnd = hNotifyWnd;
    (*panwnd).dwNotifyMsg = dwNotifyMsg;
    (*panwnd).fdwSupport = 0;

    (*panwnd).pNextACMNotifyWnd = core::ptr::null_mut();
    (*panwnd).pPrevACMNotifyWnd = MSACM_pLastACMNotifyWnd;
    if !MSACM_pLastACMNotifyWnd.is_null() {
        (*MSACM_pLastACMNotifyWnd).pNextACMNotifyWnd = panwnd;
    }
    MSACM_pLastACMNotifyWnd = panwnd;
    if MSACM_pFirstACMNotifyWnd.is_null() {
        MSACM_pFirstACMNotifyWnd = panwnd;
    }

    return panwnd;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_BroadcastNotification() {
    if MSACM_suspendBroadcastCount <= 0 as DWORD {
        let mut panwnd: PWINE_ACMNOTIFYWND = core::ptr::null_mut::<_WINE_ACMNOTIFYWND>();

        panwnd = MSACM_pFirstACMNotifyWnd;
        while !panwnd.is_null() {
            if ((*panwnd).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD)) == 0 {
                SendMessageW(
                    (*panwnd).hNotifyWnd,
                    (*panwnd).dwNotifyMsg as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                );
            }
            panwnd = (*panwnd).pNextACMNotifyWnd;
        }
    } else {
        MSACM_pendingBroadcast = TRUE as BOOL;
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_DisableNotifications() {
    MSACM_suspendBroadcastCount = MSACM_suspendBroadcastCount.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_EnableNotifications() {
    if MSACM_suspendBroadcastCount > 0 {
        MSACM_suspendBroadcastCount = MSACM_suspendBroadcastCount.wrapping_sub(1);
        if MSACM_suspendBroadcastCount == 0 && MSACM_pendingBroadcast != 0 {
            MSACM_pendingBroadcast = (FALSE as i32);
            MSACM_BroadcastNotification();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_UnRegisterNotificationWindow(
    panwnd: *const WINE_ACMNOTIFYWND,
) -> PWINE_ACMNOTIFYWND {
    let mut p: PWINE_ACMNOTIFYWND = core::ptr::null_mut();
    p = MSACM_pFirstACMNotifyWnd;
    while !p.is_null() {
        if p == panwnd as PWINE_ACMNOTIFYWND {
            let mut pNext: PWINE_ACMNOTIFYWND = (*p).pNextACMNotifyWnd;

            if !(*p).pPrevACMNotifyWnd.is_null() {
                (*(*p).pPrevACMNotifyWnd).pNextACMNotifyWnd = (*p).pNextACMNotifyWnd;
            }
            if !(*p).pNextACMNotifyWnd.is_null() {
                (*(*p).pNextACMNotifyWnd).pPrevACMNotifyWnd = (*p).pPrevACMNotifyWnd;
            }
            if MSACM_pFirstACMNotifyWnd == p {
                MSACM_pFirstACMNotifyWnd = (*p).pNextACMNotifyWnd;
            }
            if MSACM_pLastACMNotifyWnd == p {
                MSACM_pLastACMNotifyWnd = (*p).pPrevACMNotifyWnd;
            }
            HeapFree(MSACM_hHeap, 0 as DWORD, p as PVOID);

            return pNext;
        }
        p = (*p).pNextACMNotifyWnd;
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_RePositionDriver(mut padid: PWINE_ACMDRIVERID, mut dwPriority: DWORD) {
    let mut pTargetPosition: PWINE_ACMDRIVERID = core::ptr::null_mut();

    /* Remove selected driver from linked list */
    if MSACM_pFirstACMDriverID == padid {
        MSACM_pFirstACMDriverID = (*padid).pNextACMDriverID;
    }
    if MSACM_pLastACMDriverID == padid {
        MSACM_pLastACMDriverID = (*padid).pPrevACMDriverID;
    }
    if !(*padid).pPrevACMDriverID.is_null() {
        (*(*padid).pPrevACMDriverID).pNextACMDriverID = (*padid).pNextACMDriverID;
    }
    if !(*padid).pNextACMDriverID.is_null() {
        (*(*padid).pNextACMDriverID).pPrevACMDriverID = (*padid).pPrevACMDriverID;
    }

    /* Look up position where selected driver should be */
    if dwPriority == 1 as DWORD {
        pTargetPosition = (*padid).pPrevACMDriverID;
        while !(*pTargetPosition).pPrevACMDriverID.is_null()
            && ((*(*pTargetPosition).pPrevACMDriverID).fdwSupport & ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD) == 0
        {
            pTargetPosition = (*pTargetPosition).pPrevACMDriverID;
        }
    } else if dwPriority == 0u32.wrapping_sub(1 as DWORD) {
        pTargetPosition = (*padid).pNextACMDriverID;
        while !(*pTargetPosition).pNextACMDriverID.is_null() {
            pTargetPosition = (*pTargetPosition).pNextACMDriverID;
        }
    }

    /* Place selected driver in selected position */
    (*padid).pPrevACMDriverID = (*pTargetPosition).pPrevACMDriverID;
    (*padid).pNextACMDriverID = pTargetPosition;
    if !(*padid).pPrevACMDriverID.is_null() {
        (*(*padid).pPrevACMDriverID).pNextACMDriverID = padid;
    } else {
        MSACM_pFirstACMDriverID = padid;
    }
    if !(*padid).pNextACMDriverID.is_null() {
        (*(*padid).pNextACMDriverID).pPrevACMDriverID = padid;
    } else {
        MSACM_pLastACMDriverID = padid;
    }
}

unsafe extern "C" fn MSACM_ReorderDriversByPriority() {
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut iNumDrivers: u32;
    let mut driverList: *mut PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut hPriorityKey: HKEY = core::ptr::null_mut();

    /* Count drivers && alloc corresponding memory for list */
    iNumDrivers = 0;
    padid = MSACM_pFirstACMDriverID;
    while !padid.is_null() {
        iNumDrivers = iNumDrivers.wrapping_add(1);
        padid = (*padid).pNextACMDriverID;
    }
    'errCleanUp: {
        if iNumDrivers > 1 {
            let mut lError: LONG;
            static basePriorityKey: [WCHAR; 71] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x004D,
    0x0075, 0x006C, 0x0074, 0x0069, 0x006D, 0x0065, 0x0064, 0x0069, 0x0061, 0x005C,
    0x0041, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0043, 0x006F, 0x006D, 0x0070,
    0x0072, 0x0065, 0x0073, 0x0073, 0x0069, 0x006F, 0x006E, 0x0020, 0x004D, 0x0061,
    0x006E, 0x0061, 0x0067, 0x0065, 0x0072, 0x005C, 0x0050, 0x0072, 0x0069, 0x006F,
    0x0072, 0x0069, 0x0074, 0x0079, 0x0020, 0x0076, 0x0034, 0x002E, 0x0030, 0x0030,
    0x0000,
];
            let mut i: u32;
            let mut lBufferLength: LONG;
            let mut szBuffer: [WCHAR; 256] = [0; 256];

            driverList = HeapAlloc(
                MSACM_hHeap,
                0 as DWORD,
                (iNumDrivers as SIZE_T).wrapping_mul(core::mem::size_of::<PWINE_ACMDRIVERID>() as SIZE_T),
            ) as *mut PWINE_ACMDRIVERID;
            if driverList.is_null() {
                ERR!("out of memory\n");
                break 'errCleanUp;
            }

            lError = RegOpenKeyW(
                (HKEY_CURRENT_USER as usize) as HKEY,
                core::ptr::addr_of!(basePriorityKey) as LPCWSTR,
                core::ptr::addr_of_mut!(hPriorityKey),
            ) as LONG;
            if lError != ERROR_SUCCESS as LONG {
                hPriorityKey = core::ptr::null_mut();
                break 'errCleanUp;
            }

            /* Copy drivers into list to simplify linked list modification */
            i = 0;
            padid = MSACM_pFirstACMDriverID;
            while !padid.is_null() {
                *driverList.offset(i as isize) = padid;
                padid = (*padid).pNextACMDriverID;
                i = i.wrapping_add(1);
            }

            /* Query each of the priorities in turn. Alias key is in lowercase.
                The general form of the priority record is the following:
                "PriorityN" --> "1, msacm.driveralias"
                where N is an integer, and the value is a string of the driver
                alias, prefixed by "1, " for an enabled driver, or "0, " for a
                disabled driver.
                */
            i = 0;
            while i < iNumDrivers {
                'body: {
                    static priorityTmpl: [WCHAR; 12] = [
    0x0050u16, 0x0072, 0x0069, 0x006F, 0x0072, 0x0069, 0x0074, 0x0079, 0x0025, 0x006C,
    0x0064, 0x0000,
];
                    let mut szSubKey: [WCHAR; 17] = [0; 17];
                    let mut iTargetPosition: u32;
                    let mut iCurrentPosition: u32;
                    let mut pAlias: *mut WCHAR = core::ptr::null_mut();
                    static sPrefix: [WCHAR; 7] = [0x006Du16, 0x0073, 0x0061, 0x0063, 0x006D, 0x002E, 0x0000];

                    /* Build expected entry name */
                    swprintf(
                        szSubKey.as_mut_ptr(),
                        core::ptr::addr_of!(priorityTmpl) as *const WCHAR,
                        i.wrapping_add(1),
                    );
                    lBufferLength = (256 * core::mem::size_of::<WCHAR>()) as LONG;
                    lError = RegQueryValueExW(
                        hPriorityKey,
                        szSubKey.as_mut_ptr(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        szBuffer.as_mut_ptr() as LPBYTE,
                        core::ptr::addr_of_mut!(lBufferLength) as LPDWORD,
                    ) as LONG;
                    if lError != ERROR_SUCCESS as LONG {
                        break 'body;
                    }

                    /* Recovered driver alias should be at this position */
                    iTargetPosition = i;

                    /* Locate driver alias in driver list */
                    pAlias = wcsstr(
                        szBuffer.as_mut_ptr(),
                        core::ptr::addr_of!(sPrefix) as *const WCHAR,
                    ) as *mut WCHAR;
                    if pAlias.is_null() {
                        break 'body;
                    }

                    iCurrentPosition = 0;
                    while iCurrentPosition < iNumDrivers {
                        if wcsicmp(
                            (**driverList.offset(iCurrentPosition as isize)).pszDriverAlias,
                            pAlias,
                        ) == 0
                        {
                            break;
                        }
                        iCurrentPosition = iCurrentPosition.wrapping_add(1);
                    }
                    if iCurrentPosition < iNumDrivers && iTargetPosition != iCurrentPosition {
                        padid = *driverList.offset(iTargetPosition as isize);
                        *driverList.offset(iTargetPosition as isize) =
                            *driverList.offset(iCurrentPosition as isize);
                        *driverList.offset(iCurrentPosition as isize) = padid;

                        /* Locate enabled status */
                        if szBuffer[0 as usize] == '1' as WCHAR {
                            (**driverList.offset(iTargetPosition as isize)).fdwSupport &=
                                !(ACMDRIVERDETAILS_SUPPORTF_DISABLED);
                        } else if szBuffer[0 as usize] == '0' as WCHAR {
                            (**driverList.offset(iTargetPosition as isize)).fdwSupport |=
                                ACMDRIVERDETAILS_SUPPORTF_DISABLED;
                        }
                    }
                }
                i = i.wrapping_add(1);
            }

            /* Re-assign pointers so that linked list traverses the ordered array */
            i = 0;
            while i < iNumDrivers {
                (**driverList.offset(i as isize)).pPrevACMDriverID =
                    if i > 0 {
                        *driverList.offset(i.wrapping_sub(1) as isize)
                    } else {
                        core::ptr::null_mut()
                    };
                (**driverList.offset(i as isize)).pNextACMDriverID =
                    if i < iNumDrivers.wrapping_sub(1) {
                        *driverList.offset(i.wrapping_add(1) as isize)
                    } else {
                        core::ptr::null_mut()
                    };
                i = i.wrapping_add(1);
            }
            MSACM_pFirstACMDriverID = *driverList.offset(0 as isize);
            MSACM_pLastACMDriverID =
                *driverList.offset(iNumDrivers.wrapping_sub(1) as isize);
        }
    }

    if !hPriorityKey.is_null() {
        RegCloseKey(hPriorityKey);
    }
    HeapFree(
        MSACM_hHeap,
        0 as DWORD,
        driverList as PVOID,
    );
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_WriteCurrentPriorities() {
    let mut lError: LONG = 0;
    let mut hPriorityKey: HKEY = core::ptr::null_mut();
    static basePriorityKey: [WCHAR; 71] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x004D,
    0x0075, 0x006C, 0x0074, 0x0069, 0x006D, 0x0065, 0x0064, 0x0069, 0x0061, 0x005C,
    0x0041, 0x0075, 0x0064, 0x0069, 0x006F, 0x0020, 0x0043, 0x006F, 0x006D, 0x0070,
    0x0072, 0x0065, 0x0073, 0x0073, 0x0069, 0x006F, 0x006E, 0x0020, 0x004D, 0x0061,
    0x006E, 0x0061, 0x0067, 0x0065, 0x0072, 0x005C, 0x0050, 0x0072, 0x0069, 0x006F,
    0x0072, 0x0069, 0x0074, 0x0079, 0x0020, 0x0076, 0x0034, 0x002E, 0x0030, 0x0030,
    0x0000,
];
    let mut padid: PWINE_ACMDRIVERID = core::ptr::null_mut();
    let mut dwPriorityCounter: DWORD;
    static priorityTmpl: [WCHAR; 12] = [
    0x0050u16, 0x0072, 0x0069, 0x006F, 0x0072, 0x0069, 0x0074, 0x0079, 0x0025, 0x006C,
    0x0064, 0x0000,
];
    static valueTmpl: [WCHAR; 7] = [0x0025u16, 0x0063, 0x002C, 0x0020, 0x0025, 0x0073, 0x0000];
    static converterAlias: [WCHAR; 23] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0061, 0x006C, 0x0020, 0x0050,
    0x0043, 0x004D, 0x0020, 0x0043, 0x006F, 0x006E, 0x0076, 0x0065, 0x0072, 0x0074,
    0x0065, 0x0072, 0x0000,
];
    let mut szSubKey: [WCHAR; 17] = [0; 17];
    let mut szBuffer: [WCHAR; 256] = [0; 256];

    /* Delete ACM priority key and create it anew */
    lError = RegDeleteKeyW(HKEY_CURRENT_USER, core::ptr::addr_of!(basePriorityKey) as LPCWSTR) as LONG;
    if lError != ERROR_SUCCESS as LONG && lError != ERROR_FILE_NOT_FOUND as LONG {
        ERR!(
            "unable to remove current key %s (0x%08x) - priority changes won't persist past application end.\n",
            debugstr_w(core::ptr::addr_of!(basePriorityKey) as *const WCHAR),
            lError
        );
        return;
    }
    lError = RegCreateKeyW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(basePriorityKey) as LPCWSTR,
        core::ptr::addr_of_mut!(hPriorityKey),
    ) as LONG;
    if lError != ERROR_SUCCESS as LONG {
        ERR!(
            "unable to create key %s (0x%08x) - priority changes won't persist past application end.\n",
            debugstr_w(core::ptr::addr_of!(basePriorityKey) as *const WCHAR),
            lError
        );
        return;
    }

    /* Write current list of priorities */
    dwPriorityCounter = 0 as DWORD;
    padid = MSACM_pFirstACMDriverID;
    while !padid.is_null() {
        if !((*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_LOCAL as DWORD) != 0) {
            if !(*padid).pszDriverAlias.is_null() {
                /* Build required value name */
                dwPriorityCounter = dwPriorityCounter.wrapping_add(1);
                swprintf(
                    core::ptr::addr_of_mut!(szSubKey) as *mut wchar_t,
                    core::ptr::addr_of!(priorityTmpl) as *const wchar_t,
                    dwPriorityCounter,
                );

                /* Value has a 1 in front for enabled drivers and 0 for disabled drivers */
                swprintf(
                    core::ptr::addr_of_mut!(szBuffer) as *mut wchar_t,
                    core::ptr::addr_of!(valueTmpl) as *const wchar_t,
                    if ((*padid).fdwSupport & (ACMDRIVERDETAILS_SUPPORTF_DISABLED as DWORD)) != 0 {
                        '0' as i32
                    } else {
                        '1' as i32
                    },
                    (*padid).pszDriverAlias,
                );
                _wcslwr(core::ptr::addr_of_mut!(szBuffer) as *mut wchar_t);

                lError = RegSetValueExW(
                    hPriorityKey,
                    core::ptr::addr_of_mut!(szSubKey) as *mut WCHAR as LPCWSTR,
                    0 as DWORD,
                    REG_SZ as DWORD,
                    core::ptr::addr_of_mut!(szBuffer) as *mut WCHAR as *mut BYTE,
                    ((lstrlenW(core::ptr::addr_of_mut!(szBuffer) as *mut WCHAR as LPCWSTR)
                        + 1 as core::ffi::c_int) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD,
                ) as LONG;
                if lError != ERROR_SUCCESS as LONG {
                    ERR!(
                        "unable to write value for %s under key %s (0x%08x)\n",
                        debugstr_w((*padid).pszDriverAlias as *const WCHAR),
                        debugstr_w(core::ptr::addr_of!(basePriorityKey) as *const WCHAR),
                        lError
                    );
                }
            }
        }
        padid = (*padid).pNextACMDriverID;
    }

    /* Build required value name */
    dwPriorityCounter = dwPriorityCounter.wrapping_add(1);
    swprintf(
        core::ptr::addr_of_mut!(szSubKey) as *mut wchar_t,
        core::ptr::addr_of!(priorityTmpl) as *const wchar_t,
        dwPriorityCounter,
    );

    /* Value has a 1 in front for enabled drivers and 0 for disabled drivers */
    swprintf(
        core::ptr::addr_of_mut!(szBuffer) as *mut wchar_t,
        core::ptr::addr_of!(valueTmpl) as *const wchar_t,
        '1' as i32,
        core::ptr::addr_of!(converterAlias) as *const WCHAR,
    );

    lError = RegSetValueExW(
        hPriorityKey,
        core::ptr::addr_of_mut!(szSubKey) as *mut WCHAR as LPCWSTR,
        0 as DWORD,
        REG_SZ as DWORD,
        core::ptr::addr_of_mut!(szBuffer) as *mut WCHAR as *mut BYTE,
        ((lstrlenW(core::ptr::addr_of_mut!(szBuffer) as *mut WCHAR as LPCWSTR)
            + 1 as core::ffi::c_int) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD,
    ) as LONG;
    if lError != ERROR_SUCCESS as LONG {
        ERR!(
            "unable to write value for %s under key %s (0x%08x)\n",
            debugstr_w(core::ptr::addr_of!(converterAlias) as *const WCHAR),
            debugstr_w(core::ptr::addr_of!(basePriorityKey) as *const WCHAR),
            lError
        );
    }
    RegCloseKey(hPriorityKey);
}

unsafe extern "C" fn MSACM_UnregisterLocalDriver(mut paldrv: PWINE_ACMLOCALDRIVER) -> PWINE_ACMLOCALDRIVER {
    let mut pNextACMLocalDriver: PWINE_ACMLOCALDRIVER = core::ptr::null_mut();
    let mut ref_0: LONG;

    if !(*paldrv).pACMInstList.is_null() {
        ERR!("local driver instances still present after closing all drivers - memory leak\n");
        return core::ptr::null_mut();
    }

    ref_0 = InterlockedDecrement(core::ptr::addr_of_mut!((*paldrv).ref_) as *mut LONG) as LONG;
    if ref_0 != 0 {
        return paldrv;
    }

    if paldrv == MSACM_pFirstACMLocalDriver {
        MSACM_pFirstACMLocalDriver = (*paldrv).pNextACMLocalDrv;
    }
    if paldrv == MSACM_pLastACMLocalDriver {
        MSACM_pLastACMLocalDriver = (*paldrv).pPrevACMLocalDrv;
    }

    if !(*paldrv).pPrevACMLocalDrv.is_null() {
        (*(*paldrv).pPrevACMLocalDrv).pNextACMLocalDrv = (*paldrv).pNextACMLocalDrv;
    }
    if !(*paldrv).pNextACMLocalDrv.is_null() {
        (*(*paldrv).pNextACMLocalDrv).pPrevACMLocalDrv = (*paldrv).pPrevACMLocalDrv;
    }

    pNextACMLocalDriver = (*paldrv).pNextACMLocalDrv;

    HeapFree(MSACM_hHeap, 0, paldrv as PVOID);

    return pNextACMLocalDriver;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_UnregisterDriver(mut p: PWINE_ACMDRIVERID) -> PWINE_ACMDRIVERID {
    let mut pNextACMDriverID: PWINE_ACMDRIVERID = ::core::ptr::null_mut::<_WINE_ACMDRIVERID>();
    while !(*p).pACMDriverList.is_null() {
        acmDriverClose((*p).pACMDriverList as HACMDRIVER, 0 as DWORD);
    }
    HeapFree(MSACM_hHeap, 0 as DWORD, (*p).pszDriverAlias as PVOID);
    HeapFree(MSACM_hHeap, 0 as DWORD, (*p).pszFileName as PVOID);
    HeapFree(MSACM_hHeap, 0 as DWORD, (*p).aFormatTag as PVOID);
    if p == MSACM_pFirstACMDriverID {
        MSACM_pFirstACMDriverID = (*p).pNextACMDriverID;
    }
    if p == MSACM_pLastACMDriverID {
        MSACM_pLastACMDriverID = (*p).pPrevACMDriverID;
    }
    if !(*p).pPrevACMDriverID.is_null() {
        (*(*p).pPrevACMDriverID).pNextACMDriverID = (*p).pNextACMDriverID;
    }
    if !(*p).pNextACMDriverID.is_null() {
        (*(*p).pNextACMDriverID).pPrevACMDriverID = (*p).pPrevACMDriverID;
    }
    pNextACMDriverID = (*p).pNextACMDriverID;
    if !(*p).pLocalDriver.is_null() {
        MSACM_UnregisterLocalDriver((*p).pLocalDriver);
    }
    HeapFree(MSACM_hHeap, 0 as DWORD, p as PVOID);
    return pNextACMDriverID;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_UnregisterAllDrivers() {
    let mut panwnd: PWINE_ACMNOTIFYWND = MSACM_pFirstACMNotifyWnd;
    let mut p: PWINE_ACMDRIVERID = MSACM_pFirstACMDriverID;
    while !p.is_null() {
        MSACM_WriteCache(p as *const WINE_ACMDRIVERID);
        p = MSACM_UnregisterDriver(p);
    }
    while !panwnd.is_null() {
        panwnd = MSACM_UnRegisterNotificationWindow(panwnd as *const WINE_ACMNOTIFYWND);
    }
}

#[no_mangle]
pub unsafe extern "C" fn MSACM_GetObj(hObj: HACMOBJ, type_: DWORD) -> PWINE_ACMOBJ {
    let pao: PWINE_ACMOBJ = hObj as PWINE_ACMOBJ;

    if pao.is_null()
        || IsBadReadPtr(
            pao as *const core::ffi::c_void,
            core::mem::size_of::<WINE_ACMOBJ>() as UINT_PTR,
        ) != 0
        || (type_ != WINE_ACMOBJ_DONTCARE && type_ != (*pao).dwType)
    {
        return core::ptr::null_mut();
    }
    return pao;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_GetDriverID(hDriverID: HACMDRIVERID) -> PWINE_ACMDRIVERID {
    return MSACM_GetObj(hDriverID as HACMOBJ, WINE_ACMOBJ_DRIVERID as DWORD) as PWINE_ACMDRIVERID;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_GetDriver(hDriver: HACMDRIVER) -> PWINE_ACMDRIVER {
    return MSACM_GetObj(hDriver as HACMOBJ, WINE_ACMOBJ_DRIVER as DWORD) as PWINE_ACMDRIVER;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_GetNotifyWnd(hDriver: HACMDRIVERID) -> PWINE_ACMNOTIFYWND {
    return MSACM_GetObj(hDriver as HACMOBJ, WINE_ACMOBJ_NOTIFYWND as DWORD) as PWINE_ACMNOTIFYWND;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_Message(had: HACMDRIVER, uMsg: UINT, lParam1: LPARAM, lParam2: LPARAM) -> MMRESULT {
    let mut pad: PWINE_ACMDRIVER = MSACM_GetDriver(had);

    if pad.is_null() { return MMSYSERR_INVALHANDLE as MMRESULT; }
    if !(*pad).hDrvr.is_null() { return SendDriverMessage((*pad).hDrvr, uMsg, lParam1, lParam2) as MMRESULT; }
    if !(*pad).pLocalDrvrInst.is_null() { return MSACM_DRIVER_SendMessage!((*pad).pLocalDrvrInst, uMsg, lParam1, lParam2) as MMRESULT; }

    return MMSYSERR_INVALHANDLE as MMRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_RegisterLocalDriver(
    mut hModule: HMODULE,
    mut lpDriverProc: DRIVERPROC,
) -> PWINE_ACMLOCALDRIVER {
    let mut paldrv: PWINE_ACMLOCALDRIVER = ::core::ptr::null_mut::<_WINE_ACMLOCALDRIVER>();
    WINE_TRACE!("(%p, %p)\n", hModule, lpDriverProc);
    if hModule.is_null() || lpDriverProc.is_none() {
        return ::core::ptr::null_mut::<_WINE_ACMLOCALDRIVER>();
    }
    paldrv = MSACM_pFirstACMLocalDriver;
    while !paldrv.is_null() {
        if (*paldrv).hModule == hModule && (*paldrv).lpDrvProc == lpDriverProc {
            InterlockedIncrement(
                &raw mut (*paldrv).ref_ as *mut ::core::ffi::c_long,
            );
            return paldrv;
        }
        paldrv = (*paldrv).pNextACMLocalDrv;
    }
    paldrv = HeapAlloc(
        MSACM_hHeap,
        0,
        core::mem::size_of::<WINE_ACMLOCALDRIVER>() as SIZE_T,
    ) as PWINE_ACMLOCALDRIVER;
    (*paldrv).obj.dwType = WINE_ACMOBJ_LOCALDRIVER as DWORD;
    (*paldrv).obj.pACMDriverID = core::ptr::null_mut();
    (*paldrv).hModule = hModule;
    (*paldrv).lpDrvProc = lpDriverProc;
    (*paldrv).pACMInstList = ::core::ptr::null_mut::<_WINE_ACMLOCALDRIVERINST>();
    (*paldrv).ref_ = 1 as LONG;
    (*paldrv).pNextACMLocalDrv = ::core::ptr::null_mut::<_WINE_ACMLOCALDRIVER>();
    (*paldrv).pPrevACMLocalDrv = MSACM_pLastACMLocalDriver;
    if !MSACM_pLastACMLocalDriver.is_null() {
        (*MSACM_pLastACMLocalDriver).pNextACMLocalDrv = paldrv;
    }
    MSACM_pLastACMLocalDriver = paldrv;
    if MSACM_pFirstACMLocalDriver.is_null() {
        MSACM_pFirstACMLocalDriver = paldrv;
    }
    return paldrv;
}

unsafe extern "C" fn MSACM_GetNumberOfModuleRefs(hModule: HMODULE, lpDrvProc: DRIVERPROC, found: *mut *mut WINE_ACMLOCALDRIVERINST) -> ::core::ffi::c_uint {
    let mut lpDrv: PWINE_ACMLOCALDRIVER = ::core::ptr::null_mut::<_WINE_ACMLOCALDRIVER>();
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    if !found.is_null() {
        *found = ::core::ptr::null_mut::<WINE_ACMLOCALDRIVERINST>();
    }
    lpDrv = MSACM_pFirstACMLocalDriver;
    while !lpDrv.is_null() {
        if (*lpDrv).hModule == hModule && (*lpDrv).lpDrvProc == lpDrvProc {
            let mut pInst: PWINE_ACMLOCALDRIVERINST = (*lpDrv).pACMInstList;
            while !pInst.is_null() {
                if !found.is_null() && (*found).is_null() {
                    *found = pInst as *mut WINE_ACMLOCALDRIVERINST;
                }
                count = count.wrapping_add(1);
                pInst = (*pInst).pNextACMInst;
            }
        }
        lpDrv = (*lpDrv).pNextACMLocalDrv;
    }
    return count;
}

unsafe extern "C" fn MSACM_RemoveFromList(mut lpDrv: PWINE_ACMLOCALDRIVERINST) -> BOOL {
    let mut pDriverBase: PWINE_ACMLOCALDRIVER = (*lpDrv).pLocalDriver;
    let mut pPrevInst: PWINE_ACMLOCALDRIVERINST = core::ptr::null_mut();

    /* last of this driver in list ? */
    if MSACM_GetNumberOfModuleRefs(
        (*pDriverBase).hModule,
        (*pDriverBase).lpDrvProc,
        core::ptr::null_mut(),
    ) == 1
    {
        MSACM_DRIVER_SendMessage!(lpDrv, DRV_DISABLE, 0, 0);
        MSACM_DRIVER_SendMessage!(lpDrv, DRV_FREE, 0, 0);
    }

    pPrevInst = core::ptr::null_mut();
    if (*pDriverBase).pACMInstList != lpDrv {
        pPrevInst = (*pDriverBase).pACMInstList;
        while !pPrevInst.is_null() && (*pPrevInst).pNextACMInst != lpDrv {
            pPrevInst = (*pPrevInst).pNextACMInst;
        }
        if pPrevInst.is_null() {
            ERR!("requested to remove invalid instance %p\n", pPrevInst);
            return (FALSE) as BOOL;
        }
    }
    if pPrevInst.is_null() {
        /* first driver instance on list */
        (*pDriverBase).pACMInstList = (*lpDrv).pNextACMInst;
    } else {
        (*pPrevInst).pNextACMInst = (*lpDrv).pNextACMInst;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn MSACM_AddToList(lpNewDrv: PWINE_ACMLOCALDRIVERINST, lParam2: LPARAM) -> BOOL {
    let mut pDriverBase: PWINE_ACMLOCALDRIVER = (*lpNewDrv).pLocalDriver;

    /* first of this driver in list ? */
    if MSACM_GetNumberOfModuleRefs(
        (*pDriverBase).hModule,
        (*pDriverBase).lpDrvProc,
        core::ptr::null_mut(),
    ) == 0
    {
        if MSACM_DRIVER_SendMessage!(
            lpNewDrv,
            DRV_LOAD,
            0,
            0,
        ) != DRV_SUCCESS as LRESULT
        {
            WINE_FIXME!("DRV_LOAD failed on driver %p\n", lpNewDrv);
            return (FALSE) as BOOL;
        }
        /* returned value is not checked */
        MSACM_DRIVER_SendMessage!(
            lpNewDrv,
            DRV_ENABLE,
            0,
            0,
        );
    }

    (*lpNewDrv).pNextACMInst = core::ptr::null_mut();
    if (*pDriverBase).pACMInstList.is_null() {
        (*pDriverBase).pACMInstList = lpNewDrv;
    } else {
        let mut lpDrvInst: PWINE_ACMLOCALDRIVERINST = (*pDriverBase).pACMInstList;

        while !(*lpDrvInst).pNextACMInst.is_null() {
            lpDrvInst = (*lpDrvInst).pNextACMInst;
        }

        (*lpDrvInst).pNextACMInst = lpNewDrv;
    }

    /* Now just open a new instance of a driver on this module */
    (*lpNewDrv).dwDriverID = MSACM_DRIVER_SendMessage!(
        lpNewDrv,
        DRV_OPEN,
        0,
        lParam2,
    ) as DWORD;

    if (*lpNewDrv).dwDriverID == 0 {
        WINE_FIXME!("DRV_OPEN failed on driver %p\n", lpNewDrv);
        MSACM_RemoveFromList(lpNewDrv);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_OpenLocalDriver(paldrv: PWINE_ACMLOCALDRIVER, lParam2: LPARAM) -> PWINE_ACMLOCALDRIVERINST {
    let mut pDrvInst: PWINE_ACMLOCALDRIVERINST;

    pDrvInst = HeapAlloc(MSACM_hHeap, 0, core::mem::size_of::<WINE_ACMLOCALDRIVERINST>() as SIZE_T) as PWINE_ACMLOCALDRIVERINST;
    if pDrvInst.is_null() {
        return core::ptr::null_mut();
    }

    (*pDrvInst).pLocalDriver = paldrv;
    (*pDrvInst).dwDriverID = 0;
    (*pDrvInst).pNextACMInst = core::ptr::null_mut();
    (*pDrvInst).bSession = (FALSE as i32);

    'exit: {
        if MSACM_GetNumberOfModuleRefs((*paldrv).hModule, (*paldrv).lpDrvProc, core::ptr::null_mut()) == 0 && lParam2 != 0 {
            let mut ret: PWINE_ACMLOCALDRIVERINST;

            if MSACM_AddToList(pDrvInst, 0) == 0 {
                ERR!("load0 failed\n");
                break 'exit;
            }
            ret = MSACM_OpenLocalDriver(paldrv, lParam2);
            if ret.is_null() {
                ERR!("load1 failed\n");
                if MSACM_CloseLocalDriver(pDrvInst) == 0 {
                    break 'exit;
                }
                return core::ptr::null_mut();
            }
            (*pDrvInst).bSession = (TRUE as i32);
            return ret;
        }

        if MSACM_AddToList(pDrvInst, lParam2) == 0 {
            ERR!("load failed\n");
            break 'exit;
        }

        return pDrvInst;
    }

    HeapFree(MSACM_hHeap, 0, pDrvInst as PVOID);
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn MSACM_CloseLocalDriver(paldrv: PWINE_ACMLOCALDRIVERINST) -> LRESULT {
    if MSACM_RemoveFromList(paldrv) != 0 {
        let mut lpDrv0: PWINE_ACMLOCALDRIVERINST = core::ptr::null_mut();
        let pDriverBase: PWINE_ACMLOCALDRIVER = (*paldrv).pLocalDriver;

        MSACM_DRIVER_SendMessage!(paldrv, DRV_CLOSE, 0, 0);
        (*paldrv).dwDriverID = 0;

        if (*paldrv).bSession != 0 {
            ERR!("should not directly close session instance (%p)\n", paldrv);
        }

        /* if driver has an opened session instance, we have to close it too */
        if MSACM_GetNumberOfModuleRefs(
            (*pDriverBase).hModule,
            (*pDriverBase).lpDrvProc,
            core::ptr::addr_of_mut!(lpDrv0),
        ) == 1
            && (*lpDrv0).bSession != 0
        {
            MSACM_DRIVER_SendMessage!(lpDrv0, DRV_CLOSE, 0, 0);
            (*lpDrv0).dwDriverID = 0;
            MSACM_RemoveFromList(lpDrv0);
            HeapFree(MSACM_hHeap, 0, (lpDrv0).cast());
        }

        HeapFree(MSACM_hHeap, 0, (paldrv).cast());
        return (TRUE) as LRESULT;
    }
    ERR!("unable to close driver instance\n");
    return (FALSE) as LRESULT;
}
