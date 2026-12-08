// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_2 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_3,
}

static mut mmdriver_lock_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut mmdriver_lock,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut mmdriver_lock_debug.ProcessLocksList,
            Blink: &raw mut mmdriver_lock_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 {
            // driver.c names this lock "dll/win32/winmm/driver.c: mmdriver_lock" for debuggers only.
            // A pointer cannot be cast to an integer in a static initialiser, so the tag is 0.
            WineDebugString: 0 as DWORD_PTR,
        },
    } };

static mut mmdriver_lock: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const mmdriver_lock_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut lpDrvItemList: LPWINE_DRIVER =
    ::core::ptr::null::<tagWINE_DRIVER>() as *mut tagWINE_DRIVER;

static mut HKLM_BASE: [WCHAR; 45] = [
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'M' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'f' as i32 as WCHAR,
    't' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'W' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'w' as i32 as WCHAR,
    's' as i32 as WCHAR,
    ' ' as i32 as WCHAR,
    'N' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    '\\' as i32 as WCHAR,
    'C' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'V' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

unsafe extern "C" fn DRIVER_Dump(comment: *const i8) {}
unsafe extern "C" fn DRIVER_GetNumberOfModuleRefs(hModule: HMODULE, found: *mut *mut WINE_DRIVER) -> ::core::ffi::c_uint {
    let mut lpDrv: LPWINE_DRIVER = core::ptr::null_mut();
    let mut count: ::core::ffi::c_uint = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(mmdriver_lock));

    if !found.is_null() {
        *found = core::ptr::null_mut();
    }
    lpDrv = lpDrvItemList;
    while !lpDrv.is_null() {
        if (*lpDrv).hModule == hModule {
            if !found.is_null() && (*found).is_null() {
                *found = lpDrv as *mut WINE_DRIVER;
            }
            count = count.wrapping_add(1);
        }
        lpDrv = (*lpDrv).lpNextItem as LPWINE_DRIVER;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(mmdriver_lock));
    count
}
#[no_mangle]
pub unsafe extern "C" fn DRIVER_FindFromHDrvr(hDrvr: HDRVR) -> LPWINE_DRIVER {
    // driver.c wraps the magic check in __TRY/__EXCEPT_PAGE_FAULT { return NULL; }: a
    // garbage HDRVR from the caller answers "no such driver" instead of faulting its process.
    let d: LPWINE_DRIVER = match ntdll_sys::seh::page_fault_try(|| {
        let d = hDrvr as LPWINE_DRIVER;
        if !d.is_null() && (*d).dwMagic != WINE_DI_MAGIC as DWORD {
            core::ptr::null_mut::<tagWINE_DRIVER>()
        } else {
            d
        }
    }) {
        Some(d) => d,
        None => return core::ptr::null_mut::<tagWINE_DRIVER>(),
    };
    if !d.is_null() {
        WINE_TRACE!("%p -> %p, %p\n", hDrvr, (*d).lpDrvProc, (*d).dwDriverID as *mut ::core::ffi::c_void);
    } else { WINE_TRACE!("%p -> NULL\n", hDrvr); }
    d
}
unsafe extern "C" fn DRIVER_SendMessage(
    lpDrv: LPWINE_DRIVER,
    msg: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    let mut ret: LRESULT = 0;
    ret = (*lpDrv).lpDrvProc.unwrap_unchecked()(
        (*lpDrv).dwDriverID,
        lpDrv as HDRVR,
        msg,
        lParam1,
        lParam2,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn SendDriverMessage(
    hDriver: HDRVR,
    msg: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    let mut lpDrv: LPWINE_DRIVER = core::ptr::null_mut();
    let mut retval: LRESULT = 0;

    lpDrv = DRIVER_FindFromHDrvr(hDriver);
    if !lpDrv.is_null() {
        retval = DRIVER_SendMessage(lpDrv, msg, lParam1, lParam2);
    } else {
        WARN!(
            b"Bad driver handle %p\n\0".as_ptr() as *const core::ffi::c_char,
            hDriver,
        );
    }

    retval
}
unsafe extern "C" fn DRIVER_RemoveFromList(lpDrv: LPWINE_DRIVER) -> BOOL {
    if DRIVER_GetNumberOfModuleRefs((*lpDrv).hModule, core::ptr::null_mut::<*mut WINE_DRIVER>()) == 1 as ::core::ffi::c_uint {
        DRIVER_SendMessage(lpDrv, DRV_DISABLE as UINT, 0 as LPARAM, 0 as LPARAM);
        DRIVER_SendMessage(lpDrv, DRV_FREE as UINT, 0 as LPARAM, 0 as LPARAM);
    }

    EnterCriticalSection(&raw mut mmdriver_lock);

    if !(*lpDrv).lpPrevItem.is_null() {
        (*(*lpDrv).lpPrevItem).lpNextItem = (*lpDrv).lpNextItem;
    } else {
        lpDrvItemList = (*lpDrv).lpNextItem;
    }
    if !(*lpDrv).lpNextItem.is_null() {
        (*(*lpDrv).lpNextItem).lpPrevItem = (*lpDrv).lpPrevItem;
    }
    (*lpDrv).dwMagic ^= 0xa5a5a5a5 as DWORD;
    (*lpDrv).lpDrvProc = None;
    (*lpDrv).dwDriverID = 0 as DWORD_PTR;

    LeaveCriticalSection(&raw mut mmdriver_lock);

    return TRUE as BOOL;
}
unsafe extern "C" fn DRIVER_AddToList(lpNewDrv: LPWINE_DRIVER, lParam1: LPARAM, lParam2: LPARAM) -> BOOL {
    (*lpNewDrv).dwMagic = WINE_DI_MAGIC;
    if DRIVER_GetNumberOfModuleRefs((*lpNewDrv).hModule, core::ptr::null_mut()) == 0 {
        if DRIVER_SendMessage(lpNewDrv, DRV_LOAD, 0, 0) != DRV_SUCCESS as LRESULT {
            return (FALSE) as BOOL;
        }
        DRIVER_SendMessage(lpNewDrv, DRV_ENABLE, 0, 0);
    }

    (*lpNewDrv).dwDriverID = DRIVER_SendMessage(lpNewDrv, DRV_OPEN, lParam1, lParam2) as DWORD_PTR;

    if (*lpNewDrv).dwDriverID == 0 {
        return (FALSE) as BOOL;
    }

    EnterCriticalSection(&raw mut mmdriver_lock);

    (*lpNewDrv).lpNextItem = core::ptr::null_mut();
    if lpDrvItemList.is_null() {
        lpDrvItemList = lpNewDrv;
        (*lpNewDrv).lpPrevItem = core::ptr::null_mut();
    } else {
        let mut lpDrv: LPWINE_DRIVER = lpDrvItemList;
        while !(*lpDrv).lpNextItem.is_null() {
            lpDrv = (*lpDrv).lpNextItem as LPWINE_DRIVER;
        }
        (*lpDrv).lpNextItem = lpNewDrv as *mut tagWINE_DRIVER;
        (*lpNewDrv).lpPrevItem = lpDrv as *mut tagWINE_DRIVER;
    }

    LeaveCriticalSection(&raw mut mmdriver_lock);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn DRIVER_GetLibName(keyName: LPCWSTR, sectName: LPCWSTR, buf: LPWSTR, sz: ::core::ffi::c_int) -> BOOL {
    let mut hKey: HKEY = core::ptr::null_mut();
    let mut hSecKey: HKEY = core::ptr::null_mut();
    let mut bufLen: DWORD;
    let mut lRet: DWORD;
    static wszSystemIni: [u16; 11] = [
    0x0053u16, 0x0059, 0x0053, 0x0054, 0x0045, 0x004D, 0x002E, 0x0049, 0x004E, 0x0049,
    0x0000,
];
    let mut wsznull: WCHAR = 0 as WCHAR;

    lRet = RegOpenKeyExW(HKEY_LOCAL_MACHINE, (HKLM_BASE).as_ptr(), 0, KEY_QUERY_VALUE, &mut hKey) as DWORD;

    if lRet == ERROR_SUCCESS as DWORD {
        lRet = RegOpenKeyExW(hKey, sectName, 0, KEY_QUERY_VALUE, &mut hSecKey) as DWORD;

        if lRet == ERROR_SUCCESS as DWORD {
            bufLen = sz as DWORD;
            lRet = RegQueryValueExW(hSecKey, keyName, core::ptr::null_mut(), core::ptr::null_mut(), (buf as *mut core::ffi::c_void).cast(), &mut bufLen) as DWORD;
            RegCloseKey(hSecKey);
        }

        RegCloseKey(hKey);
    }

    if lRet == ERROR_SUCCESS as DWORD {
        return TRUE as BOOL;
    }

    GetPrivateProfileStringW(
        sectName,
        keyName,
        &mut wsznull as *mut WCHAR as LPCWSTR,
        buf,
        (sz as usize / core::mem::size_of::<WCHAR>()) as DWORD,
        wszSystemIni.as_ptr(),
    ) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn DRIVER_TryOpenDriver32(fn_: LPCWSTR, lParam2: LPARAM) -> LPWINE_DRIVER {
    let mut lpDrv: LPWINE_DRIVER = core::ptr::null_mut();
    let mut hModule: HMODULE = core::ptr::null_mut();
    let mut ptr: LPWSTR = core::ptr::null_mut();
    let mut cause: LPCSTR = core::ptr::null();

    if {
        ptr = strchrW(fn_, ' ' as WCHAR) as LPWSTR;
        !ptr.is_null()
    } {
        let fresh = ptr;
        ptr = ptr.add(1);
        *fresh = 0 as WCHAR;

        while *ptr == ' ' as WCHAR {
            ptr = ptr.add(1);
        }

        if *ptr == 0 as WCHAR {
            ptr = core::ptr::null_mut();
        }
    }

    'exit: {
        lpDrv = HeapAlloc(
            GetProcessHeap(),
            0,
            core::mem::size_of::<WINE_DRIVER>() as SIZE_T,
        ) as LPWINE_DRIVER;

        if lpDrv.is_null() {
            cause = b"OOM\0".as_ptr() as LPCSTR;
            break 'exit;
        }

        hModule = LoadLibraryW(fn_);
        if hModule == core::ptr::null_mut() {
            cause = b"Not a 32 bit lib\0".as_ptr() as LPCSTR;
            break 'exit;
        }

        (*lpDrv).lpDrvProc = core::mem::transmute::<FARPROC, DRIVERPROC>(
            GetProcAddress(hModule as HINSTANCE, b"DriverProc\0".as_ptr() as LPCSTR),
        );

        if (*lpDrv).lpDrvProc.is_none() {
            cause = b"no DriverProc\0".as_ptr() as LPCSTR;
            break 'exit;
        }

        (*lpDrv).dwFlags = 0;
        (*lpDrv).hModule = hModule;
        (*lpDrv).dwDriverID = 0;

        /* Win32 installable drivers must support a two phase opening scheme:
         * + first open with NULL as lParam2 (session instance),
         * + then do a second open with the real non null lParam2)
         */
        if DRIVER_GetNumberOfModuleRefs((*lpDrv).hModule, core::ptr::null_mut()) == 0
            && lParam2 != 0
        {
            let mut ret: LPWINE_DRIVER;

            if DRIVER_AddToList(lpDrv, ptr as LPARAM, 0) == 0 {
                cause = b"load0 failed\0".as_ptr() as LPCSTR;
                break 'exit;
            }
            ret = DRIVER_TryOpenDriver32(fn_, lParam2);
            if ret.is_null() {
                CloseDriver(
                    lpDrv as HDRVR,
                    0,
                    0,
                );
                cause = b"load1 failed\0".as_ptr() as LPCSTR;
                break 'exit;
            }
            return ret;
        }

        if DRIVER_AddToList(lpDrv, ptr as LPARAM, lParam2) == 0 {
            cause = b"load failed\0".as_ptr() as LPCSTR;
            break 'exit;
        }

        return lpDrv;
    }

    FreeLibrary(hModule);
    HeapFree(
        GetProcessHeap(),
        0,
        lpDrv as PVOID,
    );
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn OpenDriverA(lpDriverName: LPCSTR, lpSectionName: LPCSTR, lParam: LPARAM) -> HDRVR {
    let mut len: INT;
    let mut dn: LPWSTR = core::ptr::null_mut();
    let mut sn: LPWSTR = core::ptr::null_mut();
    let mut ret: HDRVR = core::ptr::null_mut();

    'done: {
        if !lpDriverName.is_null() {
            len = MultiByteToWideChar(
                CP_ACP,
                0,
                lpDriverName,
                -1,
                core::ptr::null_mut(),
                0,
            ) as INT;
            dn = HeapAlloc(
                GetProcessHeap(),
                0,
                (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if dn.is_null() {
                break 'done;
            }
            MultiByteToWideChar(
                CP_ACP,
                0,
                lpDriverName,
                -1,
                dn,
                len,
            );
        }

        if !lpSectionName.is_null() {
            len = MultiByteToWideChar(
                CP_ACP,
                0,
                lpSectionName,
                -1,
                core::ptr::null_mut(),
                0,
            ) as INT;
            sn = HeapAlloc(
                GetProcessHeap(),
                0,
                (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
            ) as LPWSTR;
            if sn.is_null() {
                break 'done;
            }
            MultiByteToWideChar(
                CP_ACP,
                0,
                lpSectionName,
                -1,
                sn,
                len,
            );
        }

        ret = OpenDriver(dn, sn, lParam);
    }

    HeapFree(GetProcessHeap(), 0, dn as PVOID);
    HeapFree(GetProcessHeap(), 0, sn as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn OpenDriver(
    mut lpDriverName: LPCWSTR,
    mut lpSectionName: LPCWSTR,
    mut lParam: LPARAM,
) -> HDRVR {
    let mut lpDrv: LPWINE_DRIVER = core::ptr::null_mut::<tagWINE_DRIVER>();
    let mut libName: [WCHAR; 128] = [0; 128];
    let mut lsn: LPCWSTR = lpSectionName;
    'the_end: {
        if lsn.is_null() {
            static mut wszDrivers32: [WCHAR; 10] = [0x0044u16, 0x0072, 0x0069, 0x0076, 0x0065, 0x0072, 0x0073, 0x0033, 0x0032, 0x0000];
            lstrcpynW(
                &raw mut libName as LPWSTR,
                lpDriverName,
                ((core::mem::size_of::<[WCHAR; 128]>())
                    / core::mem::size_of::<WCHAR>()) as core::ffi::c_int,
            );
            lpDrv = DRIVER_TryOpenDriver32(&raw mut libName as *mut WCHAR as LPCWSTR, lParam);
            if !lpDrv.is_null() {
                break 'the_end;
            }
            lsn = &raw const wszDrivers32 as *const WCHAR as LPCWSTR;
        }
        if DRIVER_GetLibName(
            lpDriverName,
            lsn,
            &raw mut libName as LPWSTR,
            core::mem::size_of::<[WCHAR; 128]>() as core::ffi::c_int,
        ) != 0
        {
            lpDrv = DRIVER_TryOpenDriver32(&raw mut libName as *mut WCHAR as LPCWSTR, lParam);
            if !lpDrv.is_null() {
                break 'the_end;
            }
        }
        WINMM_CheckForMMSystem();
        return 0 as HDRVR;
    }
    if !lpDrv.is_null() {
        WINE_TRACE!("=> %p\n", lpDrv);
    }
    return lpDrv as HDRVR;
}

#[no_mangle]
pub unsafe extern "system" fn CloseDriver(hDrvr: HDRVR, lParam1: LPARAM, lParam2: LPARAM) -> LRESULT {
    let ret: BOOL;
    let mut lpDrv: LPWINE_DRIVER;

    DRIVER_Dump(b"BEFORE:\0".as_ptr() as *const ::core::ffi::c_char);

    lpDrv = DRIVER_FindFromHDrvr(hDrvr);
    if !lpDrv.is_null() {
        let mut lpDrv0: LPWINE_DRIVER = ::core::ptr::null_mut();

        DRIVER_SendMessage(lpDrv, DRV_CLOSE as UINT, lParam1, lParam2);

        DRIVER_RemoveFromList(lpDrv);

        if ((*lpDrv).dwFlags & (WINE_GDF_SESSION as DWORD)) != 0 {
            FIXME!(b"WINE_GDF_SESSION: Shouldn't happen (%p)\n\0".as_ptr() as *const ::core::ffi::c_char, lpDrv);
        }
        if DRIVER_GetNumberOfModuleRefs((*lpDrv).hModule, &mut lpDrv0 as *mut LPWINE_DRIVER as *mut *mut WINE_DRIVER)
            == 1
            && ((*lpDrv0).dwFlags & (WINE_GDF_SESSION as DWORD)) != 0
        {
            DRIVER_SendMessage(
                lpDrv0,
                DRV_CLOSE as UINT,
                0 as LPARAM,
                0 as LPARAM,
            );
            DRIVER_RemoveFromList(lpDrv0);
            FreeLibrary((*lpDrv0).hModule);
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                lpDrv0 as PVOID,
            );
        }
        FreeLibrary((*lpDrv).hModule);

        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            lpDrv as PVOID,
        );
        ret = TRUE as BOOL;
    } else {
        WARN!(b"Failed to close driver\n\0".as_ptr() as *const ::core::ffi::c_char);
        ret = FALSE as BOOL;
    }

    DRIVER_Dump(b"AFTER:\0".as_ptr() as *const ::core::ffi::c_char);

    return ret as LRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn GetDriverFlags(hDrvr: HDRVR) -> DWORD {
    let mut lpDrv: LPWINE_DRIVER;
    let mut ret: DWORD = 0;
    lpDrv = DRIVER_FindFromHDrvr(hDrvr);
    if !lpDrv.is_null() {
        ret = WINE_GDF_EXIST | ((*lpDrv).dwFlags & WINE_GDF_EXTERNAL_MASK);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetDriverModuleHandle(hDrvr: HDRVR) -> HMODULE {
    let mut lpDrv: LPWINE_DRIVER;
    let mut hModule: HMODULE = core::ptr::null_mut();
    lpDrv = DRIVER_FindFromHDrvr(hDrvr);
    if !lpDrv.is_null() {
        hModule = (*lpDrv).hModule;
    }
    hModule
}

#[no_mangle]
pub unsafe extern "system" fn DefDriverProc(
    dwDriverIdentifier: DWORD_PTR,
    hDrv: HDRVR,
    Msg: UINT,
    lParam1: LPARAM,
    lParam2: LPARAM,
) -> LRESULT {
    match Msg {
        DRV_LOAD | DRV_FREE | DRV_ENABLE | DRV_DISABLE => {
            return 1 as LRESULT;
        }
        DRV_INSTALL | DRV_REMOVE => {
            return DRV_SUCCESS as LRESULT;
        }
        _ => {
            return 0 as LRESULT;
        }
    }
}
unsafe extern "C" fn DRIVER_getCallback(uFlags: DWORD) -> *const ::core::ffi::c_char {
    let masked = uFlags & DCB_TYPEMASK as DWORD;
    if masked == DCB_NULL as DWORD {
        return b"null\0".as_ptr() as *const ::core::ffi::c_char;
    }
    if masked == DCB_WINDOW as DWORD {
        return b"window\0".as_ptr() as *const ::core::ffi::c_char;
    }
    if masked == DCB_TASK as DWORD {
        return b"task\0".as_ptr() as *const ::core::ffi::c_char;
    }
    if masked == DCB_EVENT as DWORD {
        return b"event\0".as_ptr() as *const ::core::ffi::c_char;
    }
    if masked == DCB_FUNCTION as DWORD {
        return b"32bit function\0".as_ptr() as *const ::core::ffi::c_char;
    }
    b"UNKNOWN\0".as_ptr() as *const ::core::ffi::c_char
}

#[no_mangle]
pub unsafe extern "system" fn DriverCallback(
    dwCallBack: DWORD_PTR,
    uFlags: DWORD,
    hDev: HDRVR,
    wMsg: DWORD,
    dwUser: DWORD_PTR,
    dwParam1: DWORD_PTR,
    dwParam2: DWORD_PTR,
) -> BOOL {
    let mut ret: BOOL = FALSE as BOOL;
    if dwCallBack == 0 {
        return ret;
    }
    let kind = uFlags & (DCB_TYPEMASK as DWORD);
    if kind == (DCB_NULL as DWORD) {
        return ret;
    } else if kind == (DCB_WINDOW as DWORD) {
        ret = PostMessageA(
            dwCallBack as HWND,
            wMsg as UINT,
            hDev as WPARAM,
            dwParam1 as LPARAM,
        );
    } else if kind == (DCB_TASK as DWORD) {
        ret = PostThreadMessageA(
            dwCallBack as DWORD,
            wMsg as UINT,
            hDev as WPARAM,
            dwParam1 as LPARAM,
        );
    } else if kind == (DCB_FUNCTION as DWORD) {
        let cb: LPDRVCALLBACK = core::mem::transmute::<DWORD_PTR, LPDRVCALLBACK>(dwCallBack);
        (cb.unwrap_unchecked())(hDev, wMsg, dwUser, dwParam1, dwParam2);
        ret = TRUE as BOOL;
    } else if kind == (DCB_EVENT as DWORD) {
        ret = SetEvent(dwCallBack as HANDLE);
    } else {
        WARN!(
            b"Unknown callback type %d\n\0".as_ptr() as PCHAR,
            uFlags & (DCB_TYPEMASK as DWORD),
        );
        return FALSE as BOOL;
    }
    if ret != 0 {
        TRACE!(b"Done\n\0".as_ptr() as PCHAR);
    } else {
        WARN!(b"Notification failure\n\0".as_ptr() as PCHAR);
    }
    ret
}
#[no_mangle]
pub unsafe extern "C" fn DRIVER_UnloadAll() {
    let mut lpDrv: LPWINE_DRIVER = core::ptr::null_mut();
    let mut lpNextDrv: LPWINE_DRIVER = core::ptr::null_mut();
    let mut count: core::ffi::c_uint = 0 as core::ffi::c_uint;
    'restart: loop {
        EnterCriticalSection(&raw mut mmdriver_lock);
        lpDrv = lpDrvItemList;
        while !lpDrv.is_null() {
            lpNextDrv = (*lpDrv).lpNextItem as LPWINE_DRIVER;
            if (*lpDrv).dwFlags & (WINE_GDF_SESSION as DWORD) == 0 {
                LeaveCriticalSection(&raw mut mmdriver_lock);
                CloseDriver(
                    lpDrv as HDRVR,
                    0 as LPARAM,
                    0 as LPARAM,
                );
                count = count.wrapping_add(1);
                continue 'restart;
            }
            lpDrv = lpNextDrv;
        }
        break;
    }
    LeaveCriticalSection(&raw mut mmdriver_lock);
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * WINE Drivers functions
//  *
//  * Copyright 1994 Martin Ayotte
//  * Copyright 1998 Marcus Meissner
//  * Copyright 1999 Eric Pouech
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  */
//
// #include "winemm.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(driver);
//
// static CRITICAL_SECTION mmdriver_lock;
// static CRITICAL_SECTION_DEBUG mmdriver_lock_debug =
// {
//     0, 0, &mmdriver_lock,
//     { &mmdriver_lock_debug.ProcessLocksList, &mmdriver_lock_debug.ProcessLocksList },
//       0, 0, { (DWORD_PTR)(__FILE__ ": mmdriver_lock") }
// };
// static CRITICAL_SECTION mmdriver_lock = { &mmdriver_lock_debug, -1, 0, 0, 0, 0 };
//
// static LPWINE_DRIVER   lpDrvItemList  /* = NULL */;
// static const WCHAR HKLM_BASE[] = {'S','o','f','t','w','a','r','e','\\','M','i','c','r','o','s','o','f','t','\\',
//                                   'W','i','n','d','o','w','s',' ','N','T','\\','C','u','r','r','e','n','t','V','e','r','s','i','o','n',0};
//
// static void DRIVER_Dump(const char *comment)
// {
// }
//
// /**************************************************************************
//  *			DRIVER_GetNumberOfModuleRefs		[internal]
//  *
//  * Returns the number of open drivers which share the same module.
//  */
// static	unsigned DRIVER_GetNumberOfModuleRefs(HMODULE hModule, WINE_DRIVER** found)
// {
//     LPWINE_DRIVER	lpDrv;
//     unsigned		count = 0;
//
//     EnterCriticalSection( &mmdriver_lock );
//
//     if (found) *found = NULL;
//     for (lpDrv = lpDrvItemList; lpDrv; lpDrv = lpDrv->lpNextItem)
//     {
// 	if (lpDrv->hModule == hModule)
//         {
//             if (found && !*found) *found = lpDrv;
// 	    count++;
// 	}
//     }
//
//     LeaveCriticalSection( &mmdriver_lock );
//     return count;
// }
//
// /**************************************************************************
//  *				DRIVER_FindFromHDrvr		[internal]
//  *
//  * From a hDrvr being 32 bits, returns the WINE internal structure.
//  */
// LPWINE_DRIVER	DRIVER_FindFromHDrvr(HDRVR hDrvr)
// {
//     LPWINE_DRIVER d;
//
//     __TRY
//     {
//         d = (LPWINE_DRIVER)hDrvr;
//         if (d && d->dwMagic != WINE_DI_MAGIC) d = NULL;
//     }
//     __EXCEPT_PAGE_FAULT
//     {
//         return NULL;
//     }
//     __ENDTRY;
//
//     if (d) TRACE("%p -> %p, %p\n", hDrvr, d->lpDrvProc, (void *)d->dwDriverID);
//     else TRACE("%p -> NULL\n", hDrvr);
//
//     return d;
// }
//
// /**************************************************************************
//  *				DRIVER_SendMessage		[internal]
//  */
// static inline LRESULT DRIVER_SendMessage(LPWINE_DRIVER lpDrv, UINT msg,
//                                          LPARAM lParam1, LPARAM lParam2)
// {
//     LRESULT		ret = 0;
//
//     TRACE("Before call32 proc=%p drvrID=%08lx hDrv=%p wMsg=%04x p1=%08lx p2=%08lx\n",
//           lpDrv->lpDrvProc, lpDrv->dwDriverID, lpDrv, msg, lParam1, lParam2);
//     ret = lpDrv->lpDrvProc(lpDrv->dwDriverID, (HDRVR)lpDrv, msg, lParam1, lParam2);
//     TRACE("After  call32 proc=%p drvrID=%08lx hDrv=%p wMsg=%04x p1=%08lx p2=%08lx => %08lx\n",
//           lpDrv->lpDrvProc, lpDrv->dwDriverID, lpDrv, msg, lParam1, lParam2, ret);
//
//     return ret;
// }
//
// /**************************************************************************
//  *				SendDriverMessage		[WINMM.@]
//  *				DrvSendMessage			[WINMM.@]
//  */
// LRESULT WINAPI SendDriverMessage(HDRVR hDriver, UINT msg, LPARAM lParam1,
// 				 LPARAM lParam2)
// {
//     LPWINE_DRIVER	lpDrv;
//     LRESULT 		retval = 0;
//
//     TRACE("(%p, %04X, %08lX, %08lX)\n", hDriver, msg, lParam1, lParam2);
//
//     if ((lpDrv = DRIVER_FindFromHDrvr(hDriver)) != NULL) {
// 	retval = DRIVER_SendMessage(lpDrv, msg, lParam1, lParam2);
//     } else {
// 	WARN("Bad driver handle %p\n", hDriver);
//     }
//     TRACE("retval = %ld\n", retval);
//
//     return retval;
// }
//
// /**************************************************************************
//  *				DRIVER_RemoveFromList		[internal]
//  *
//  * Generates all the logic to handle driver closure / deletion
//  * Removes a driver struct to the list of open drivers.
//  */
// static	BOOL	DRIVER_RemoveFromList(LPWINE_DRIVER lpDrv)
// {
//     /* last of this driver in list ? */
//     if (DRIVER_GetNumberOfModuleRefs(lpDrv->hModule, NULL) == 1) {
//         DRIVER_SendMessage(lpDrv, DRV_DISABLE, 0L, 0L);
//         DRIVER_SendMessage(lpDrv, DRV_FREE,    0L, 0L);
//     }
//
//     EnterCriticalSection( &mmdriver_lock );
//
//     if (lpDrv->lpPrevItem)
// 	lpDrv->lpPrevItem->lpNextItem = lpDrv->lpNextItem;
//     else
// 	lpDrvItemList = lpDrv->lpNextItem;
//     if (lpDrv->lpNextItem)
// 	lpDrv->lpNextItem->lpPrevItem = lpDrv->lpPrevItem;
//     /* trash magic number */
//     lpDrv->dwMagic ^= 0xa5a5a5a5;
//     lpDrv->lpDrvProc = NULL;
//     lpDrv->dwDriverID = 0;
//
//     LeaveCriticalSection( &mmdriver_lock );
//
//     return TRUE;
// }
//
// /**************************************************************************
//  *				DRIVER_AddToList		[internal]
//  *
//  * Adds a driver struct to the list of open drivers.
//  * Generates all the logic to handle driver creation / open.
//  */
// static	BOOL	DRIVER_AddToList(LPWINE_DRIVER lpNewDrv, LPARAM lParam1, LPARAM lParam2)
// {
//     lpNewDrv->dwMagic = WINE_DI_MAGIC;
//     /* First driver to be loaded for this module, need to load correctly the module */
//     /* first of this driver in list ? */
//     if (DRIVER_GetNumberOfModuleRefs(lpNewDrv->hModule, NULL) == 0) {
//         if (DRIVER_SendMessage(lpNewDrv, DRV_LOAD, 0L, 0L) != DRV_SUCCESS) {
//             TRACE("DRV_LOAD failed on driver %p\n", lpNewDrv);
//             return FALSE;
//         }
//         /* returned value is not checked */
//         DRIVER_SendMessage(lpNewDrv, DRV_ENABLE, 0L, 0L);
//     }
//
//     /* Now just open a new instance of a driver on this module */
//     lpNewDrv->dwDriverID = DRIVER_SendMessage(lpNewDrv, DRV_OPEN, lParam1, lParam2);
//
//     if (lpNewDrv->dwDriverID == 0)
//     {
//         TRACE("DRV_OPEN failed on driver %p\n", lpNewDrv);
//         return FALSE;
//     }
//
//     EnterCriticalSection( &mmdriver_lock );
//
//     lpNewDrv->lpNextItem = NULL;
//     if (lpDrvItemList == NULL) {
// 	lpDrvItemList = lpNewDrv;
// 	lpNewDrv->lpPrevItem = NULL;
//     } else {
// 	LPWINE_DRIVER	lpDrv = lpDrvItemList;	/* find end of list */
// 	while (lpDrv->lpNextItem != NULL)
// 	    lpDrv = lpDrv->lpNextItem;
//
// 	lpDrv->lpNextItem = lpNewDrv;
// 	lpNewDrv->lpPrevItem = lpDrv;
//     }
//
//     LeaveCriticalSection( &mmdriver_lock );
//     return TRUE;
// }
//
// /**************************************************************************
//  *				DRIVER_GetLibName		[internal]
//  *
//  */
// BOOL	DRIVER_GetLibName(LPCWSTR keyName, LPCWSTR sectName, LPWSTR buf, int sz)
// {
//     HKEY	hKey, hSecKey;
//     DWORD	bufLen, lRet;
//     static const WCHAR wszSystemIni[] = {'S','Y','S','T','E','M','.','I','N','I',0};
//     WCHAR       wsznull = '\0';
//
//     /* This takes us as far as Windows NT\CurrentVersion */
//     lRet = RegOpenKeyExW(HKEY_LOCAL_MACHINE, HKLM_BASE, 0, KEY_QUERY_VALUE, &hKey);
//
//     if (lRet == ERROR_SUCCESS)
//     {
//         /* Now we descend into the section name that we were given */
// 	    lRet = RegOpenKeyExW(hKey, sectName, 0, KEY_QUERY_VALUE, &hSecKey);
//
// 	    if (lRet == ERROR_SUCCESS)
//         {
//             /* Retrieve the desired value - this is the filename of the lib */
//             bufLen = sz;
// 	        lRet = RegQueryValueExW(hSecKey, keyName, 0, 0, (void*)buf, &bufLen);
// 	        RegCloseKey( hSecKey );
// 	    }
//
//         RegCloseKey( hKey );
//     }
//
//     /* Finish up if we've got what we want from the registry */
//     if (lRet == ERROR_SUCCESS)
//         return TRUE;
//
//     /* default to system.ini if we can't find it in the registry,
//      * to support native installations where system.ini is still used */
//     return GetPrivateProfileStringW(sectName, keyName, &wsznull, buf, sz / sizeof(WCHAR), wszSystemIni);
// }
//
// /**************************************************************************
//  *				DRIVER_TryOpenDriver32		[internal]
//  *
//  * Tries to load a 32 bit driver whose DLL's (module) name is fn
//  */
// LPWINE_DRIVER	DRIVER_TryOpenDriver32(LPCWSTR fn, LPARAM lParam2)
// {
//     LPWINE_DRIVER 	lpDrv = NULL;
//     HMODULE		hModule = 0;
//     LPWSTR		ptr;
//     LPCSTR		cause = 0;
//
//     TRACE("(%s, %08lX);\n", debugstr_w(fn), lParam2);
//
//     if ((ptr = strchrW(fn, ' ')) != NULL)
//     {
//         *ptr++ = '\0';
//
//         while (*ptr == ' ')
//             ptr++;
//
//         if (*ptr == '\0')
//             ptr = NULL;
//     }
//
//     lpDrv = HeapAlloc(GetProcessHeap(), 0, sizeof(WINE_DRIVER));
//
//     if (lpDrv == NULL)
//     {
//         cause = "OOM";
//         goto exit;
//     }
//
//     if ((hModule = LoadLibraryW(fn)) == 0)
//     {
//         cause = "Not a 32 bit lib";
//         goto exit;
//     }
//
//     lpDrv->lpDrvProc = (DRIVERPROC)GetProcAddress(hModule, "DriverProc");
//
//     if (lpDrv->lpDrvProc == NULL)
//     {
//         cause = "no DriverProc";
//         goto exit;
//     }
//
//     lpDrv->dwFlags          = 0;
//     lpDrv->hModule    = hModule;
//     lpDrv->dwDriverID = 0;
//
//     /* Win32 installable drivers must support a two phase opening scheme:
//      * + first open with NULL as lParam2 (session instance),
//      * + then do a second open with the real non null lParam2)
//      */
//     if (DRIVER_GetNumberOfModuleRefs(lpDrv->hModule, NULL) == 0 && lParam2)
//     {
//         LPWINE_DRIVER   ret;
//
//         if (!DRIVER_AddToList(lpDrv, (LPARAM)ptr, 0L))
//         {
//             cause = "load0 failed";
//             goto exit;
//         }
//         ret = DRIVER_TryOpenDriver32(fn, lParam2);
//         if (!ret)
//         {
//             CloseDriver((HDRVR)lpDrv, 0L, 0L);
//             cause = "load1 failed";
//             goto exit;
//         }
//         return ret;
//     }
//
//     if (!DRIVER_AddToList(lpDrv, (LPARAM)ptr, lParam2))
//     {
//         cause = "load failed";
//         goto exit;
//     }
//
//     TRACE("=> %p\n", lpDrv);
//     return lpDrv;
//
//  exit:
//     FreeLibrary(hModule);
//     HeapFree(GetProcessHeap(), 0, lpDrv);
//     TRACE("Unable to load 32 bit module %s: %s\n", debugstr_w(fn), cause);
//     return NULL;
// }
//
// /**************************************************************************
//  *				OpenDriverA		        [WINMM.@]
//  *				DrvOpenA			[WINMM.@]
//  * (0,1,DRV_LOAD  ,0       ,0)
//  * (0,1,DRV_ENABLE,0       ,0)
//  * (0,1,DRV_OPEN  ,buf[256],0)
//  */
// HDRVR WINAPI OpenDriverA(LPCSTR lpDriverName, LPCSTR lpSectionName, LPARAM lParam)
// {
//     INT                 len;
//     LPWSTR 		dn = NULL;
//     LPWSTR 		sn = NULL;
//     HDRVR		ret = 0;
//
//     if (lpDriverName)
//     {
//         len = MultiByteToWideChar( CP_ACP, 0, lpDriverName, -1, NULL, 0 );
//         dn = HeapAlloc( GetProcessHeap(), 0, len * sizeof(WCHAR) );
//         if (!dn) goto done;
//         MultiByteToWideChar( CP_ACP, 0, lpDriverName, -1, dn, len );
//     }
//
//     if (lpSectionName)
//     {
//         len = MultiByteToWideChar( CP_ACP, 0, lpSectionName, -1, NULL, 0 );
//         sn = HeapAlloc( GetProcessHeap(), 0, len * sizeof(WCHAR) );
//         if (!sn) goto done;
//         MultiByteToWideChar( CP_ACP, 0, lpSectionName, -1, sn, len );
//     }
//
//     ret = OpenDriver(dn, sn, lParam);
//
// done:
//     HeapFree(GetProcessHeap(), 0, dn);
//     HeapFree(GetProcessHeap(), 0, sn);
//     return ret;
// }
//
// /**************************************************************************
//  *				OpenDriver 		        [WINMM.@]
//  *				DrvOpen				[WINMM.@]
//  */
// HDRVR WINAPI OpenDriver(LPCWSTR lpDriverName, LPCWSTR lpSectionName, LPARAM lParam)
// {
//     LPWINE_DRIVER	lpDrv = NULL;
//     WCHAR 		libName[128];
//     LPCWSTR		lsn = lpSectionName;
//
//     TRACE("(%s, %s, 0x%08lx);\n",
//           debugstr_w(lpDriverName), debugstr_w(lpSectionName), lParam);
//
//     /* If no section name is specified, either the caller is intending on
//        opening a driver by filename, or wants to open a user-installable
//        driver that has an entry in the Drivers32 key in the registry */
//     if (lsn == NULL)
//     {
//         /* Default registry key */
//         static const WCHAR wszDrivers32[] = {'D','r','i','v','e','r','s','3','2',0};
//
//         lstrcpynW(libName, lpDriverName, sizeof(libName) / sizeof(WCHAR));
//
//         /* Try and open the driver by filename */
//         if ( (lpDrv = DRIVER_TryOpenDriver32(libName, lParam)) )
//             goto the_end;
//
//         /* If we got here, the file wasn't found. So we assume the caller
//            wanted a driver specified under the Drivers32 registry key */
//         lsn = wszDrivers32;
//     }
//
//     /* Attempt to locate the driver filename in the registry */
//     if ( DRIVER_GetLibName(lpDriverName, lsn, libName, sizeof(libName)) )
//     {
//         /* Now we have the filename, we can try and load it */
//         if ( (lpDrv = DRIVER_TryOpenDriver32(libName, lParam)) )
//             goto the_end;
//     }
//
//     /* now we will try a 16 bit driver (and add all the glue to make it work... which
//      * is located in our mmsystem implementation)
//      * so ensure, we can load our mmsystem, otherwise just fail
//      */
//     WINMM_CheckForMMSystem();
//     return 0;
//
//  the_end:
//     if (lpDrv)	TRACE("=> %p\n", lpDrv);
//     return (HDRVR)lpDrv;
// }
//
// /**************************************************************************
//  *			CloseDriver				[WINMM.@]
//  *			DrvClose				[WINMM.@]
//  */
// LRESULT WINAPI CloseDriver(HDRVR hDrvr, LPARAM lParam1, LPARAM lParam2)
// {
//     BOOL ret;
//     LPWINE_DRIVER	lpDrv;
//
//     TRACE("(%p, %08lX, %08lX);\n", hDrvr, lParam1, lParam2);
//
//     DRIVER_Dump("BEFORE:");
//
//     if ((lpDrv = DRIVER_FindFromHDrvr(hDrvr)) != NULL)
//     {
//         LPWINE_DRIVER lpDrv0;
//
//         DRIVER_SendMessage(lpDrv, DRV_CLOSE, lParam1, lParam2);
//
//         DRIVER_RemoveFromList(lpDrv);
//
//         if (lpDrv->dwFlags & WINE_GDF_SESSION)
//             FIXME("WINE_GDF_SESSION: Shouldn't happen (%p)\n", lpDrv);
//         /* if driver has an opened session instance, we have to close it too */
//         if (DRIVER_GetNumberOfModuleRefs(lpDrv->hModule, &lpDrv0) == 1 &&
//             (lpDrv0->dwFlags & WINE_GDF_SESSION))
//         {
//             DRIVER_SendMessage(lpDrv0, DRV_CLOSE, 0, 0);
//             DRIVER_RemoveFromList(lpDrv0);
//             FreeLibrary(lpDrv0->hModule);
//             HeapFree(GetProcessHeap(), 0, lpDrv0);
//         }
//         FreeLibrary(lpDrv->hModule);
//
//         HeapFree(GetProcessHeap(), 0, lpDrv);
//         ret = TRUE;
//     }
//     else
//     {
//         WARN("Failed to close driver\n");
//         ret = FALSE;
//     }
//
//     DRIVER_Dump("AFTER:");
//
//     return ret;
// }
//
// /**************************************************************************
//  *				GetDriverFlags		[WINMM.@]
//  * [in] hDrvr handle to the driver
//  *
//  * Returns:
//  *	0x00000000 if hDrvr is an invalid handle
//  *	0x80000000 if hDrvr is a valid 32 bit driver
//  *	0x90000000 if hDrvr is a valid 16 bit driver
//  *
//  * native WINMM doesn't return those flags
//  *	0x80000000 for a valid 32 bit driver and that's it
//  *	(I may have mixed up the two flags :-(
//  */
// DWORD	WINAPI GetDriverFlags(HDRVR hDrvr)
// {
//     LPWINE_DRIVER 	lpDrv;
//     DWORD		ret = 0;
//
//     TRACE("(%p)\n", hDrvr);
//
//     if ((lpDrv = DRIVER_FindFromHDrvr(hDrvr)) != NULL) {
// 	ret = WINE_GDF_EXIST | (lpDrv->dwFlags & WINE_GDF_EXTERNAL_MASK);
//     }
//     return ret;
// }
//
// /**************************************************************************
//  *				GetDriverModuleHandle	[WINMM.@]
//  *				DrvGetModuleHandle	[WINMM.@]
//  */
// HMODULE WINAPI GetDriverModuleHandle(HDRVR hDrvr)
// {
//     LPWINE_DRIVER 	lpDrv;
//     HMODULE		hModule = 0;
//
//     TRACE("(%p);\n", hDrvr);
//
//     if ((lpDrv = DRIVER_FindFromHDrvr(hDrvr)) != NULL) {
//         hModule = lpDrv->hModule;
//     }
//     TRACE("=> %p\n", hModule);
//     return hModule;
// }
//
// /**************************************************************************
//  * 				DefDriverProc			  [WINMM.@]
//  * 				DrvDefDriverProc		  [WINMM.@]
//  */
// LRESULT WINAPI DefDriverProc(DWORD_PTR dwDriverIdentifier, HDRVR hDrv,
// 			     UINT Msg, LPARAM lParam1, LPARAM lParam2)
// {
//     switch (Msg) {
//     case DRV_LOAD:
//     case DRV_FREE:
//     case DRV_ENABLE:
//     case DRV_DISABLE:
//         return 1;
//     case DRV_INSTALL:
//     case DRV_REMOVE:
//         return DRV_SUCCESS;
//     default:
//         return 0;
//     }
// }
//
// /**************************************************************************
//  *				DRIVER_getCallback		[internal]
//  */
// static const char* DRIVER_getCallback(DWORD uFlags)
// {
//     switch(uFlags & DCB_TYPEMASK) {
//     case DCB_NULL:     return "null";
//     case DCB_WINDOW:   return "window";
//     case DCB_TASK:     return "task";
//     case DCB_EVENT:    return "event";
//     case DCB_FUNCTION: return "32bit function";
//     default:           return "UNKNOWN";
//     }
// }
//
// /**************************************************************************
//  * 				DriverCallback			[WINMM.@]
//  */
// BOOL WINAPI DriverCallback(DWORD_PTR dwCallBack, DWORD uFlags, HDRVR hDev,
// 			   DWORD wMsg, DWORD_PTR dwUser, DWORD_PTR dwParam1,
// 			   DWORD_PTR dwParam2)
// {
//     BOOL ret = FALSE;
//     TRACE("(%08lX, %s %04X, %p, %04X, %08lX, %08lX, %08lX)\n",
// 	  dwCallBack, DRIVER_getCallback(uFlags), uFlags, hDev, wMsg, dwUser, dwParam1, dwParam2);
//     if (!dwCallBack)
// 	return ret;
//
//     switch (uFlags & DCB_TYPEMASK) {
//     case DCB_NULL:
// 	/* Native returns FALSE = no notification, not TRUE */
// 	return ret;
//     case DCB_WINDOW:
// 	ret = PostMessageA((HWND)dwCallBack, wMsg, (WPARAM)hDev, dwParam1);
// 	break;
//     case DCB_TASK: /* aka DCB_THREAD */
// 	ret = PostThreadMessageA(dwCallBack, wMsg, (WPARAM)hDev, dwParam1);
// 	break;
//     case DCB_FUNCTION:
// 	((LPDRVCALLBACK)dwCallBack)(hDev, wMsg, dwUser, dwParam1, dwParam2);
// 	ret = TRUE;
// 	break;
//     case DCB_EVENT:
// 	ret = SetEvent((HANDLE)dwCallBack);
// 	break;
//     default:
// 	WARN("Unknown callback type %d\n", uFlags & DCB_TYPEMASK);
// 	return FALSE;
//     }
//     if (ret)
// 	TRACE("Done\n");
//     else
// 	WARN("Notification failure\n");
//     return ret;
// }
//
// /******************************************************************
//  *		DRIVER_UnloadAll
//  *
//  *
//  */
// void    DRIVER_UnloadAll(void)
// {
//     LPWINE_DRIVER 	lpDrv;
//     LPWINE_DRIVER 	lpNextDrv = NULL;
//     unsigned            count = 0;
//
// restart:
//     EnterCriticalSection( &mmdriver_lock );
//
//     for (lpDrv = lpDrvItemList; lpDrv != NULL; lpDrv = lpNextDrv)
//     {
//         lpNextDrv = lpDrv->lpNextItem;
//
//         /* session instances will be unloaded automatically */
//         if (!(lpDrv->dwFlags & WINE_GDF_SESSION))
//         {
//             LeaveCriticalSection( &mmdriver_lock );
//             CloseDriver((HDRVR)lpDrv, 0, 0);
//             count++;
//             /* restart from the beginning of the list */
//             goto restart;
//         }
//     }
//
//     LeaveCriticalSection( &mmdriver_lock );
//
//     TRACE("Unloaded %u drivers\n", count);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
