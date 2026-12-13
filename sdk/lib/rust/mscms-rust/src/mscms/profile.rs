use ntdll_sys::nt::*;
use core::ffi::c_void;

unsafe extern "C" fn basename(mut path: LPCWSTR, mut name: LPWSTR) {
    let mut i: INT = lstrlenW(path) as INT;
    while i > 0
        && *path.offset((i - 1) as isize) as INT != '\\' as INT
        && *path.offset((i - 1) as isize) as INT != '/' as INT
    {
        i -= 1;
    }
    lstrcpyW(name, path.offset(i as isize));
}

unsafe extern "C" fn strdupW(str: LPCSTR) -> LPWSTR {
    let mut ret: LPWSTR = core::ptr::null_mut();
    if !str.is_null() {
        let len: DWORD = MultiByteToWideChar(
            CP_ACP,
            0,
            str,
            -1,
            core::ptr::null_mut(),
            0,
        ) as DWORD;
        ret = HeapAlloc(
            GetProcessHeap(),
            0,
            (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPWSTR;
        if !ret.is_null() {
            MultiByteToWideChar(
                CP_ACP,
                0,
                str,
                -1,
                ret,
                len as core::ffi::c_int,
            );
        }
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn dbgstr_tag(mut tag: DWORD) -> *const ::core::ffi::c_char {
    return wine_dbg_sprintf(
        b"'%c%c%c%c'\0" as *const u8 as *const ::core::ffi::c_char,
        (tag >> 24) as ::core::ffi::c_char as ::core::ffi::c_int,
        (tag >> 16) as ::core::ffi::c_char as ::core::ffi::c_int,
        (tag >> 8) as ::core::ffi::c_char as ::core::ffi::c_int,
        tag as ::core::ffi::c_char as ::core::ffi::c_int,
    );
}

#[no_mangle]
pub unsafe extern "system" fn AssociateColorProfileWithDeviceA(
    machine: PCSTR,
    profile: PCSTR,
    device: PCSTR,
) -> BOOL {
    let mut len: core::ffi::c_int = 0;
    let mut ret: BOOL = FALSE;
    let mut profileW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut deviceW: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    if profile.is_null() || device.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }
    if !machine.is_null() {
        SetLastError(ERROR_NOT_SUPPORTED as DWORD);
        return FALSE;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        profile as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    );
    profileW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if profileW.is_null() {
        return FALSE;
    }

    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        profile as LPCSTR,
        -(1 as core::ffi::c_int),
        profileW as LPWSTR,
        len,
    );

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        device as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as core::ffi::c_int,
    );
    deviceW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if !deviceW.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            device as LPCSTR,
            -(1 as core::ffi::c_int),
            deviceW as LPWSTR,
            len,
        );
        ret = AssociateColorProfileWithDeviceW(
            core::ptr::null::<WCHAR>(),
            profileW as PCWSTR,
            deviceW as PCWSTR,
        );
    }

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        profileW as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        deviceW as PVOID,
    );
    return ret;
}

unsafe extern "C" fn set_profile_device_key(file: PCWSTR, value: *const BYTE, size: DWORD) -> BOOL {
    static fmtW: [WCHAR; 9] = [0x0025u16, 0x0063, 0x0025, 0x0063, 0x0025, 0x0063, 0x0025, 0x0063, 0x0000];
    static icmW: [WCHAR; 49] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0049, 0x0043, 0x004D, 0x0000,
];
    let mut header: PROFILEHEADER = core::mem::zeroed();
    let mut profile: PROFILE = core::mem::zeroed();
    let mut handle: HPROFILE = core::ptr::null_mut();
    let mut icm_key: HKEY = core::ptr::null_mut();
    let mut class_key: HKEY = core::ptr::null_mut();
    let mut basenameW: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut classW: [WCHAR; 5] = [0; 5];

    profile.dwType = PROFILE_FILENAME;
    profile.pProfileData = file as PVOID;
    profile.cbDataSize = ((lstrlenW(file as LPCWSTR) + 1) as usize)
        .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;

    /* FIXME is the profile installed? */
    handle = OpenColorProfileW(
        core::ptr::addr_of_mut!(profile),
        PROFILE_READ,
        0,
        OPEN_EXISTING,
    );
    if handle.is_null() {
        SetLastError(ERROR_INVALID_PROFILE);
        return FALSE;
    }
    if GetColorProfileHeader(handle, core::ptr::addr_of_mut!(header)) == 0 {
        CloseColorProfile(handle);
        SetLastError(ERROR_INVALID_PROFILE);
        return FALSE;
    }
    RegCreateKeyExW(
        HKEY_LOCAL_MACHINE,
        core::ptr::addr_of!(icmW) as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_ALL_ACCESS,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(icm_key),
        core::ptr::null_mut(),
    );

    basename(file, core::ptr::addr_of_mut!(basenameW) as LPWSTR);
    sprintfW(
        core::ptr::addr_of_mut!(classW) as LPWSTR,
        core::ptr::addr_of!(fmtW) as LPCWSTR,
        (header.phClass >> 24) & 0xff,
        (header.phClass >> 16) & 0xff,
        (header.phClass >> 8) & 0xff,
        header.phClass & 0xff,
    );

    RegCreateKeyExW(
        icm_key,
        core::ptr::addr_of_mut!(classW) as LPCWSTR,
        0,
        core::ptr::null_mut(),
        0,
        KEY_ALL_ACCESS,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(class_key),
        core::ptr::null_mut(),
    );
    if !value.is_null() {
        RegSetValueExW(
            class_key,
            core::ptr::addr_of_mut!(basenameW) as LPCWSTR,
            0,
            REG_BINARY,
            value,
            size,
        );
    } else {
        RegDeleteValueW(class_key, core::ptr::addr_of_mut!(basenameW) as LPCWSTR);
    }

    RegCloseKey(class_key);
    RegCloseKey(icm_key);
    CloseColorProfile(handle);
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn AssociateColorProfileWithDeviceW(machine: PCWSTR, profile: PCWSTR, device: PCWSTR) -> BOOL {
    static DUMMY_VALUE: [BYTE; 12] = [0; 12];

    if profile.is_null() || device.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }
    if !machine.is_null() {
        SetLastError(ERROR_NOT_SUPPORTED as DWORD);
        return FALSE;
    }

    return set_profile_device_key(
        profile,
        core::ptr::addr_of!(DUMMY_VALUE) as *const BYTE,
        core::mem::size_of::<[BYTE; 12]>() as DWORD,
    );
}

#[no_mangle]
pub unsafe extern "system" fn DisassociateColorProfileFromDeviceA(
    machine: PCSTR,
    profile: PCSTR,
    device: PCSTR,
) -> BOOL {
    let mut len: i32;
    let mut ret: BOOL = FALSE;
    let mut profileW: *mut u16;
    let mut deviceW: *mut u16;

    TRACE!(
        "( %s, %s, %s )\n",
        debugstr_a(machine as *const i8),
        debugstr_a(profile as *const i8),
        debugstr_a(device as *const i8)
    );

    if profile.is_null() || device.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return FALSE;
    }
    if !machine.is_null() {
        SetLastError(ERROR_NOT_SUPPORTED);
        return FALSE;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        profile,
        -(1),
        core::ptr::null_mut(),
        0,
    );
    profileW = HeapAlloc(
        GetProcessHeap(),
        0,
        (len as usize).wrapping_mul(core::mem::size_of::<u16>()),
    ) as *mut u16;
    if profileW.is_null() {
        return FALSE;
    }

    MultiByteToWideChar(
        CP_ACP,
        0,
        profile,
        -(1),
        profileW,
        len,
    );

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        device,
        -(1),
        core::ptr::null_mut(),
        0,
    );
    deviceW = HeapAlloc(
        GetProcessHeap(),
        0,
        (len as usize).wrapping_mul(core::mem::size_of::<u16>()),
    ) as *mut u16;
    if !deviceW.is_null() {
        MultiByteToWideChar(
            CP_ACP,
            0,
            device,
            -(1),
            deviceW,
            len,
        );
        ret = DisassociateColorProfileFromDeviceW(core::ptr::null(), profileW, deviceW);
    }

    HeapFree(GetProcessHeap(), 0, profileW as PVOID);
    HeapFree(GetProcessHeap(), 0, deviceW as PVOID);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DisassociateColorProfileFromDeviceW(machine: PCWSTR, profile: PCWSTR, device: PCWSTR) -> BOOL {
    TRACE!(
        "( %s, %s, %s )\n",
        debugstr_w(machine as *const WCHAR),
        debugstr_w(profile as *const WCHAR),
        debugstr_w(device as *const WCHAR)
    );

    if profile.is_null() || device.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }
    if !machine.is_null() {
        SetLastError(ERROR_NOT_SUPPORTED as DWORD);
        return FALSE;
    }

    return set_profile_device_key(profile, core::ptr::null::<BYTE>(), 0 as DWORD);
}
#[no_mangle]
pub unsafe extern "system" fn GetColorDirectoryA(
    mut machine: PCSTR,
    mut buffer: PSTR,
    mut size: PDWORD,
) -> BOOL {
    let mut len: INT = 0;
    let mut bufferW: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = FALSE as BOOL;
    let mut sizeW: DWORD = 0;
    if !machine.is_null() || size.is_null() {
        return FALSE as BOOL;
    }
    if buffer.is_null() {
        ret = GetColorDirectoryW(
            ::core::ptr::null::<WCHAR>(),
            ::core::ptr::null_mut::<WCHAR>(),
            &raw mut sizeW,
        );
        *size = (sizeW as usize).wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
        return ret;
    }
    sizeW = (*size as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    bufferW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        sizeW as SIZE_T,
    ) as LPWSTR;
    if !bufferW.is_null() {
        ret = GetColorDirectoryW(
            ::core::ptr::null::<WCHAR>(),
            bufferW as PWSTR,
            &raw mut sizeW,
        );
        if ret != 0 {
            *size = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                bufferW as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as DWORD;
            len = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                bufferW as LPCWSTR,
                -(1 as ::core::ffi::c_int),
                buffer as LPSTR,
                *size as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as INT;
            if len == 0 {
                ret = FALSE as BOOL;
            }
        } else {
            *size =
                (sizeW as usize).wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            bufferW as PVOID,
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetColorDirectoryW(
    mut machine: PCWSTR,
    mut buffer: PWSTR,
    mut size: PDWORD,
) -> BOOL {
    let mut colordir: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    static colorsubdir: [WCHAR; 21] = [
    0x005Cu16, 0x0073, 0x0070, 0x006F, 0x006F, 0x006C, 0x005C, 0x0064, 0x0072, 0x0069,
    0x0076, 0x0065, 0x0072, 0x0073, 0x005C, 0x0063, 0x006F, 0x006C, 0x006F, 0x0072,
    0x0000,
];
    let mut len: DWORD = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mscms/profile.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"GetColorDirectoryW\0" as *const u8 as *const ::core::ffi::c_char,
            294 as ::core::ffi::c_int,
            b"( %p, %p )\n\0" as *const u8 as *const ::core::ffi::c_char,
            buffer,
            size,
        );
    }
    if !machine.is_null() || size.is_null() {
        return FALSE;
    }
    GetSystemDirectoryW(
        &raw mut colordir as *mut WCHAR as LPWSTR,
        ARRAY_SIZE(colordir) as UINT,
    );
    lstrcatW(
        &raw mut colordir as *mut WCHAR as LPWSTR,
        &raw const colorsubdir as *const WCHAR as LPCWSTR,
    );
    len = (lstrlenW(&raw mut colordir as *mut WCHAR as LPCWSTR) as usize)
        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    if !buffer.is_null() && len <= *size {
        lstrcpyW(
            buffer as LPWSTR,
            &raw mut colordir as *mut WCHAR as LPCWSTR,
        );
        *size = len;
        return TRUE;
    }
    SetLastError(ERROR_MORE_DATA as DWORD);
    *size = len;
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn GetColorProfileElement(
    mut handle: HPROFILE,
    mut type_0: TAGTYPE,
    mut offset: DWORD,
    mut size: PDWORD,
    mut buffer: PVOID,
    mut ref_0: PBOOL,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn GetColorProfileElementTag(
    handle: HPROFILE,
    index: DWORD,
    type_: PTAGTYPE,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn GetColorProfileFromHandle(
    mut handle: HPROFILE,
    mut buffer: PBYTE,
    mut size: PDWORD,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn GetColorProfileHeader(handle: HPROFILE, header: PPROFILEHEADER) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn GetCountColorProfileElements(handle: HPROFILE, count: PDWORD) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn GetStandardColorSpaceProfileA(
    machine: PCSTR,
    id: DWORD,
    profile: PSTR,
    size: PDWORD,
) -> BOOL {
    let mut len: INT;
    let mut profileW: LPWSTR;
    let mut ret: BOOL = FALSE;
    let mut sizeW: DWORD;

    if !machine.is_null() {
        SetLastError(ERROR_NOT_SUPPORTED as DWORD);
        return FALSE;
    }

    if size.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }

    sizeW = (*size as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD;

    if profile.is_null() {
        ret = GetStandardColorSpaceProfileW(
            core::ptr::null::<WCHAR>(),
            id,
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::addr_of_mut!(sizeW),
        );
        *size = (sizeW as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;
        return ret;
    }

    profileW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        sizeW as SIZE_T,
    ) as LPWSTR;
    if !profileW.is_null() {
        ret = GetStandardColorSpaceProfileW(
            core::ptr::null::<WCHAR>(),
            id,
            profileW as PWSTR,
            core::ptr::addr_of_mut!(sizeW),
        );
        if ret != 0 {
            *size = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                profileW as LPCWSTR,
                -(1 as INT),
                core::ptr::null_mut::<CHAR>(),
                0 as INT,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            ) as DWORD;
            len = WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                profileW as LPCWSTR,
                -(1 as INT),
                profile as LPSTR,
                *size as INT,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            ) as INT;
            if len == 0 {
                ret = FALSE;
            }
        } else {
            *size = (sizeW as usize).wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;
        }

        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            profileW as PVOID,
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetStandardColorSpaceProfileW(
    machine: PCWSTR,
    id: DWORD,
    profile: PWSTR,
    size: PDWORD,
) -> BOOL {
    static RGBPROFILEFILE: [u16; 30] = [
    0x005Cu16, 0x0073, 0x0072, 0x0067, 0x0062, 0x0020, 0x0063, 0x006F, 0x006C, 0x006F,
    0x0072, 0x0020, 0x0073, 0x0070, 0x0061, 0x0063, 0x0065, 0x0020, 0x0070, 0x0072,
    0x006F, 0x0066, 0x0069, 0x006C, 0x0065, 0x002E, 0x0069, 0x0063, 0x006D, 0x0000,
];
    let mut rgbprofile: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut len: DWORD = core::mem::size_of::<[WCHAR; MAX_PATH]>() as DWORD;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mscms/profile.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"GetStandardColorSpaceProfileW\0" as *const u8 as *const ::core::ffi::c_char,
            623 as ::core::ffi::c_int,
            b"( 0x%08x, %p, %p )\n\0" as *const u8 as *const ::core::ffi::c_char,
            id,
            profile,
            size,
        );
    }
    if !machine.is_null() {
        SetLastError(ERROR_NOT_SUPPORTED as DWORD);
        return FALSE;
    }
    if size.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE;
    }
    if profile.is_null() {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        return FALSE;
    }
    GetColorDirectoryW(
        machine,
        &raw mut rgbprofile as PWSTR,
        &raw mut len,
    );
    match id {
        1934772034 /* LCS_sRGB */ | LCS_WINDOWS_COLOR_SPACE /* LCS_WINDOWS_COLOR_SPACE */ => {
            lstrcatW(
                &raw mut rgbprofile as LPWSTR,
                core::ptr::addr_of!(RGBPROFILEFILE) as LPCWSTR,
            );
            len = (lstrlenW(&raw mut rgbprofile as *mut WCHAR as LPCWSTR) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize) as DWORD;
            if *size < len {
                *size = len;
                SetLastError(ERROR_MORE_DATA as DWORD);
                return FALSE;
            }
            lstrcpyW(
                profile as LPWSTR,
                &raw mut rgbprofile as *mut WCHAR as LPCWSTR,
            );
        }
        _ => {
            SetLastError(ERROR_FILE_NOT_FOUND as DWORD);
            return FALSE;
        }
    }
    return TRUE;
}

unsafe extern "C" fn header_from_file(file: LPCWSTR, header: PPROFILEHEADER) -> BOOL {
    static slash: [WCHAR; 2] = [0x005Cu16, 0x0000];
    let mut ret: BOOL;
    let mut profile: PROFILE = core::mem::zeroed();
    let mut path: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut size: DWORD = core::mem::size_of::<[WCHAR; MAX_PATH]>() as DWORD;
    let mut handle: HANDLE;

    ret = GetColorDirectoryW(core::ptr::null::<WCHAR>(), path.as_mut_ptr() as PWSTR, core::ptr::addr_of_mut!(size));
    if ret == 0 {
        WARN!("Can't retrieve color directory\n");
        return FALSE;
    }
    if (size as usize)
        + core::mem::size_of::<[WCHAR; 2]>()
        + core::mem::size_of::<WCHAR>() * (lstrlenW(file) as usize)
        > core::mem::size_of::<[WCHAR; MAX_PATH]>()
    {
        WARN!("Filename too long\n");
        return FALSE;
    }

    lstrcatW(path.as_mut_ptr() as LPWSTR, core::ptr::addr_of!(slash) as LPCWSTR);
    lstrcatW(path.as_mut_ptr() as LPWSTR, file);

    profile.dwType = PROFILE_FILENAME;
    profile.pProfileData = path.as_mut_ptr() as PVOID;
    profile.cbDataSize = (lstrlenW(path.as_mut_ptr() as LPCWSTR) + 1) as DWORD;

    handle = OpenColorProfileW(
        core::ptr::addr_of_mut!(profile),
        PROFILE_READ as DWORD,
        FILE_SHARE_READ as DWORD,
        OPEN_EXISTING as DWORD,
    ) as HANDLE;
    if handle.is_null() {
        WARN!("Can't open color profile\n");
        return FALSE;
    }

    ret = GetColorProfileHeader(handle as HPROFILE, header);
    if ret == 0 {
        WARN!("Can't retrieve color profile header\n");
    }

    CloseColorProfile(handle as HPROFILE);
    return ret;
}

unsafe extern "C" fn match_profile(mut rec: PENUMTYPEW, mut hdr: PPROFILEHEADER) -> BOOL {
    if (*rec).dwFields & ET_DEVICENAME != 0 {
        DPRINT1!("ET_DEVICENAME: %s\n", debugstr_w((*rec).pDeviceName as *const WCHAR));
    }
    if (*rec).dwFields & ET_MEDIATYPE != 0 {
        DPRINT1!("ET_MEDIATYPE: 0x%08x\n", (*rec).dwMediaType);
    }
    if (*rec).dwFields & ET_DITHERMODE != 0 {
        DPRINT1!("ET_DITHERMODE: 0x%08x\n", (*rec).dwDitheringMode);
    }
    if (*rec).dwFields & ET_RESOLUTION != 0 {
        DPRINT1!(
            "ET_RESOLUTION: 0x%08x, 0x%08x\n",
            (*rec).dwResolution[0 as usize],
            (*rec).dwResolution[1 as usize]
        );
    }
    if (*rec).dwFields & ET_DEVICECLASS != 0 {
        DPRINT1!("ET_DEVICECLASS: %s\n", dbgstr_tag((*rec).dwMediaType));
    }
    if (*rec).dwFields & ET_CMMTYPE != 0 {
        DPRINT1!("ET_CMMTYPE: %s\n", dbgstr_tag((*rec).dwCMMType));
        if (*rec).dwCMMType != (*hdr).phCMMType {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_CLASS != 0 {
        DPRINT1!("ET_CLASS: %s\n", dbgstr_tag((*rec).dwClass));
        if (*rec).dwClass != (*hdr).phClass {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_DATACOLORSPACE != 0 {
        DPRINT1!("ET_DATACOLORSPACE: %s\n", dbgstr_tag((*rec).dwDataColorSpace));
        if (*rec).dwDataColorSpace != (*hdr).phDataColorSpace {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_CONNECTIONSPACE != 0 {
        DPRINT1!("ET_CONNECTIONSPACE: %s\n", dbgstr_tag((*rec).dwConnectionSpace));
        if (*rec).dwConnectionSpace != (*hdr).phConnectionSpace {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_SIGNATURE != 0 {
        DPRINT1!("ET_SIGNATURE: %s\n", dbgstr_tag((*rec).dwSignature));
        if (*rec).dwSignature != (*hdr).phSignature {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_PLATFORM != 0 {
        DPRINT1!("ET_PLATFORM: %s\n", dbgstr_tag((*rec).dwPlatform));
        if (*rec).dwPlatform != (*hdr).phPlatform {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_PROFILEFLAGS != 0 {
        DPRINT1!("ET_PROFILEFLAGS: 0x%08x\n", (*rec).dwProfileFlags);
        if (*rec).dwProfileFlags != (*hdr).phProfileFlags {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_MANUFACTURER != 0 {
        DPRINT1!("ET_MANUFACTURER: %s\n", dbgstr_tag((*rec).dwManufacturer));
        if (*rec).dwManufacturer != (*hdr).phManufacturer {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_MODEL != 0 {
        DPRINT1!("ET_MODEL: %s\n", dbgstr_tag((*rec).dwModel));
        if (*rec).dwModel != (*hdr).phModel {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_ATTRIBUTES != 0 {
        DPRINT1!(
            "ET_ATTRIBUTES: 0x%08x, 0x%08x\n",
            (*rec).dwAttributes[0 as usize],
            (*rec).dwAttributes[1 as usize]
        );
        if (*rec).dwAttributes[0] != (*hdr).phAttributes[0]
            || (*rec).dwAttributes[1] != (*hdr).phAttributes[1]
        {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_RENDERINGINTENT != 0 {
        DPRINT1!("ET_RENDERINGINTENT: 0x%08x\n", (*rec).dwRenderingIntent);
        if (*rec).dwRenderingIntent != (*hdr).phRenderingIntent {
            return FALSE;
        }
    }
    if (*rec).dwFields & ET_CREATOR != 0 {
        DPRINT1!("ET_CREATOR: %s\n", dbgstr_tag((*rec).dwCreator));
        if (*rec).dwCreator != (*hdr).phCreator {
            return FALSE;
        }
    }
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn EnumColorProfilesA(
    machine: PCSTR,
    record: PENUMTYPEA,
    buffer: PBYTE,
    size: PDWORD,
    number: PDWORD,
) -> BOOL {
    let mut match_: BOOL = 0;
    let mut ret: BOOL = FALSE;
    let mut spec: [core::ffi::c_char; 7] = [
        b'\\' as core::ffi::c_char,
        b'*' as core::ffi::c_char,
        b'.' as core::ffi::c_char,
        b'i' as core::ffi::c_char,
        b'c' as core::ffi::c_char,
        b'm' as core::ffi::c_char,
        0,
    ];
    let mut colordir: [core::ffi::c_char; MAX_PATH] = [0; MAX_PATH];
    let mut glob: [core::ffi::c_char; MAX_PATH] = [0; MAX_PATH];
    let mut profiles: *mut *mut core::ffi::c_char = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut len: DWORD = core::mem::size_of::<[core::ffi::c_char; MAX_PATH]>() as DWORD;
    let mut count: DWORD = 0;
    let mut totalsize: DWORD = 0;
    let mut header: PROFILEHEADER = core::mem::zeroed();
    let mut data: WIN32_FIND_DATAA = core::mem::zeroed();
    let mut recordW: ENUMTYPEW = core::mem::zeroed();
    let mut fileW: *mut WCHAR = core::ptr::null_mut();
    let mut deviceW: *mut WCHAR = core::ptr::null_mut();
    let mut find: HANDLE = core::ptr::null_mut();

    if !machine.is_null()
        || record.is_null()
        || size.is_null()
        || (*record).dwSize as usize != core::mem::size_of::<ENUMTYPEA>()
        || (*record).dwVersion != ENUM_TYPE_VERSION
    {
        return FALSE;
    }

    ret = GetColorDirectoryA(
        machine,
        core::ptr::addr_of_mut!(colordir) as PSTR,
        core::ptr::addr_of_mut!(len),
    );
    if ret == 0
        || (len as usize).wrapping_add(core::mem::size_of::<[core::ffi::c_char; 7]>())
            > MAX_PATH as usize
    {
        WARN!("can't retrieve color directory\n");
        return FALSE;
    }

    lstrcpyA(
        core::ptr::addr_of_mut!(glob) as LPSTR,
        core::ptr::addr_of_mut!(colordir) as LPCSTR,
    );
    lstrcatA(
        core::ptr::addr_of_mut!(glob) as LPSTR,
        core::ptr::addr_of_mut!(spec) as LPCSTR,
    );

    find = FindFirstFileA(
        core::ptr::addr_of_mut!(glob) as LPCSTR,
        core::ptr::addr_of_mut!(data),
    );
    if find == INVALID_HANDLE_VALUE {
        return FALSE;
    }

    profiles = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY as DWORD,
        (core::mem::size_of::<*mut core::ffi::c_char>() + 1) as SIZE_T,
    ) as *mut *mut core::ffi::c_char;

    'exit: {
        if profiles.is_null() {
            break 'exit;
        }

        memcpy(
            core::ptr::addr_of_mut!(recordW) as *mut core::ffi::c_void,
            record as *const core::ffi::c_void,
            core::mem::size_of::<ENUMTYPEA>() as usize,
        );
        if !(*record).pDeviceName.is_null() {
            deviceW = strdupW((*record).pDeviceName as LPCSTR) as *mut WCHAR;
            recordW.pDeviceName = deviceW as PCWSTR;
            if recordW.pDeviceName.is_null() {
                break 'exit;
            }
        }

        fileW = strdupW(core::ptr::addr_of_mut!(data.cFileName) as LPCSTR) as *mut WCHAR;
        if fileW.is_null() {
            break 'exit;
        }

        ret = header_from_file(fileW as LPCWSTR, core::ptr::addr_of_mut!(header));
        if ret != 0 {
            match_ = match_profile(
                core::ptr::addr_of_mut!(recordW),
                core::ptr::addr_of_mut!(header),
            );
            if match_ != 0 {
                len = (core::mem::size_of::<core::ffi::c_char>()).wrapping_mul(
                    (lstrlenA(core::ptr::addr_of_mut!(data.cFileName) as LPCSTR)
                        + 1) as usize,
                ) as DWORD;
                *profiles.offset(count as isize) = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    len as SIZE_T,
                ) as *mut core::ffi::c_char;

                if (*profiles.offset(count as isize)).is_null() {
                    break 'exit;
                } else {
                    lstrcpyA(
                        *profiles.offset(count as isize) as LPSTR,
                        core::ptr::addr_of_mut!(data.cFileName) as LPCSTR,
                    );
                    totalsize = totalsize.wrapping_add(len);
                    count = count.wrapping_add(1);
                }
            }
        }
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            fileW as PVOID,
        );
        fileW = core::ptr::null_mut();

        while FindNextFileA(find, core::ptr::addr_of_mut!(data)) != 0 {
            fileW = strdupW(core::ptr::addr_of_mut!(data.cFileName) as LPCSTR) as *mut WCHAR;
            if fileW.is_null() {
                break 'exit;
            }

            ret = header_from_file(fileW as LPCWSTR, core::ptr::addr_of_mut!(header));
            if ret == 0 {
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    fileW as PVOID,
                );
                continue;
            }

            match_ = match_profile(
                core::ptr::addr_of_mut!(recordW),
                core::ptr::addr_of_mut!(header),
            );
            if match_ != 0 {
                let mut tmp: *mut *mut core::ffi::c_char = HeapReAlloc(
                    GetProcessHeap(),
                    HEAP_ZERO_MEMORY as DWORD,
                    profiles as PVOID,
                    (core::mem::size_of::<*mut core::ffi::c_char>() as SIZE_T).wrapping_mul(
                        count.wrapping_add(1 as DWORD) as SIZE_T,
                    ),
                ) as *mut *mut core::ffi::c_char;
                if tmp.is_null() {
                    break 'exit;
                } else {
                    profiles = tmp;
                }

                len = (core::mem::size_of::<core::ffi::c_char>()).wrapping_mul(
                    (lstrlenA(core::ptr::addr_of_mut!(data.cFileName) as LPCSTR)
                        + 1) as usize,
                ) as DWORD;
                *profiles.offset(count as isize) = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    len as SIZE_T,
                ) as *mut core::ffi::c_char;

                if (*profiles.offset(count as isize)).is_null() {
                    break 'exit;
                } else {
                    lstrcpyA(
                        *profiles.offset(count as isize) as LPSTR,
                        core::ptr::addr_of_mut!(data.cFileName) as LPCSTR,
                    );
                    totalsize = totalsize.wrapping_add(len);
                    count = count.wrapping_add(1);
                }
            }
            HeapFree(
                GetProcessHeap(),
                0 as DWORD,
                fileW as PVOID,
            );
            fileW = core::ptr::null_mut();
        }

        totalsize = totalsize.wrapping_add(1);
        if !buffer.is_null() && *size >= totalsize {
            let mut p: *mut core::ffi::c_char = buffer as *mut core::ffi::c_char;

            i = 0 as DWORD;
            while i < count {
                lstrcpyA(p as LPSTR, *profiles.offset(i as isize) as LPCSTR);
                p = p.offset(
                    (lstrlenA(*profiles.offset(i as isize) as LPCSTR)
                        + 1) as isize,
                );
                i = i.wrapping_add(1);
            }
            *p = 0 as core::ffi::c_char;
            ret = TRUE as BOOL;
        } else {
            SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
            ret = FALSE as BOOL;
        }

        *size = totalsize;
        if !number.is_null() {
            *number = count;
        }
    }

    i = 0 as DWORD;
    while i < count {
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            *profiles.offset(i as isize) as PVOID,
        );
        i = i.wrapping_add(1);
    }
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        profiles as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        deviceW as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        fileW as PVOID,
    );
    FindClose(find);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn EnumColorProfilesW(
    machine: PCWSTR,
    record: PENUMTYPEW,
    buffer: PBYTE,
    size: PDWORD,
    number: PDWORD,
) -> BOOL {
    static spec: [WCHAR; 6] = [0x005Cu16, 0x002A, 0x0069, 0x0063, 0x006D, 0x0000];
    let mut match_: BOOL = 0;
    let mut ret: BOOL = FALSE;
    let mut colordir: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut glob: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut profiles: *mut *mut WCHAR = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut len: DWORD = core::mem::size_of::<[WCHAR; MAX_PATH]>() as DWORD;
    let mut count: DWORD = 0;
    let mut totalsize: DWORD = 0;
    let mut header: PROFILEHEADER = core::mem::zeroed();
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut find: HANDLE = core::ptr::null_mut();

    if !machine.is_null()
        || record.is_null()
        || size.is_null()
        || (*record).dwSize as usize != core::mem::size_of::<ENUMTYPEW>()
        || (*record).dwVersion != ENUM_TYPE_VERSION
    {
        return FALSE;
    }

    ret = GetColorDirectoryW(machine, core::ptr::addr_of_mut!(colordir) as PWSTR, core::ptr::addr_of_mut!(len));
    if ret == 0
        || (len as usize).wrapping_add(core::mem::size_of::<[WCHAR; 6]>())
            > MAX_PATH as usize
    {
        WARN!("Can't retrieve color directory\n");
        return FALSE;
    }

    lstrcpyW(core::ptr::addr_of_mut!(glob) as LPWSTR, core::ptr::addr_of_mut!(colordir) as LPCWSTR);
    lstrcatW(core::ptr::addr_of_mut!(glob) as LPWSTR, core::ptr::addr_of!(spec) as LPCWSTR);

    find = FindFirstFileW(core::ptr::addr_of_mut!(glob) as LPCWSTR, core::ptr::addr_of_mut!(data));
    if find == INVALID_HANDLE_VALUE {
        return FALSE;
    }

    profiles = HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        (core::mem::size_of::<*mut WCHAR>() as SIZE_T).wrapping_add(1),
    ) as *mut *mut WCHAR;

    'exit: {
        if profiles.is_null() {
            break 'exit;
        }

        ret = header_from_file(
            core::ptr::addr_of_mut!(data.cFileName) as LPCWSTR,
            core::ptr::addr_of_mut!(header),
        );
        if ret != 0 {
            match_ = match_profile(record, core::ptr::addr_of_mut!(header));
            if match_ != 0 {
                len = (core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                    (lstrlenW(core::ptr::addr_of_mut!(data.cFileName) as LPCWSTR)
                        + 1) as usize,
                ) as DWORD;
                *profiles.offset(count as isize) = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    len as SIZE_T,
                ) as *mut WCHAR;

                if (*profiles.offset(count as isize)).is_null() {
                    break 'exit;
                } else {
                    lstrcpyW(
                        *profiles.offset(count as isize) as LPWSTR,
                        core::ptr::addr_of_mut!(data.cFileName) as LPCWSTR,
                    );
                    totalsize = totalsize.wrapping_add(len);
                    count = count.wrapping_add(1);
                }
            }
        }

        while FindNextFileW(find, core::ptr::addr_of_mut!(data)) != 0 {
            ret = header_from_file(
                core::ptr::addr_of_mut!(data.cFileName) as LPCWSTR,
                core::ptr::addr_of_mut!(header),
            );
            if ret == 0 {
                continue;
            }

            match_ = match_profile(record, core::ptr::addr_of_mut!(header));
            if match_ != 0 {
                let tmp: *mut *mut WCHAR = HeapReAlloc(
                    GetProcessHeap(),
                    HEAP_ZERO_MEMORY,
                    profiles as PVOID,
                    (core::mem::size_of::<*mut WCHAR>() as SIZE_T).wrapping_mul(
                        count.wrapping_add(1) as SIZE_T,
                    ),
                ) as *mut *mut WCHAR;
                if tmp.is_null() {
                    break 'exit;
                } else {
                    profiles = tmp;
                }

                len = (core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                    (lstrlenW(core::ptr::addr_of_mut!(data.cFileName) as LPCWSTR)
                        + 1) as usize,
                ) as DWORD;
                *profiles.offset(count as isize) = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    len as SIZE_T,
                ) as *mut WCHAR;

                if (*profiles.offset(count as isize)).is_null() {
                    break 'exit;
                } else {
                    lstrcpyW(
                        *profiles.offset(count as isize) as LPWSTR,
                        core::ptr::addr_of_mut!(data.cFileName) as LPCWSTR,
                    );
                    totalsize = totalsize.wrapping_add(len);
                    count = count.wrapping_add(1);
                }
            }
        }

        totalsize = totalsize.wrapping_add(1);
        if !buffer.is_null() && *size >= totalsize {
            let mut p: *mut WCHAR = buffer as *mut WCHAR;

            i = 0;
            while i < count {
                lstrcpyW(p as LPWSTR, *profiles.offset(i as isize) as LPCWSTR);
                p = p.offset(
                    (lstrlenW(*profiles.offset(i as isize) as LPCWSTR)
                        + 1) as isize,
                );
                i = i.wrapping_add(1);
            }
            *p = 0;
            ret = TRUE;
        } else {
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
            ret = FALSE;
        }

        *size = totalsize;
        if !number.is_null() {
            *number = count;
        }
    }

    i = 0;
    while i < count {
        HeapFree(
            GetProcessHeap(),
            0,
            *profiles.offset(i as isize) as PVOID,
        );
        i = i.wrapping_add(1);
    }
    HeapFree(GetProcessHeap(), 0, profiles as PVOID);
    FindClose(find);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InstallColorProfileA(mut machine: PCSTR, mut profile: PCSTR) -> BOOL {
    let mut len: UINT = 0;
    let mut profileW: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = FALSE as BOOL;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mscms/profile.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"InstallColorProfileA\0" as *const u8 as *const ::core::ffi::c_char,
            1080 as ::core::ffi::c_int,
            b"( %s )\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_a(profile as *const ::core::ffi::c_char),
        );
    }
    if !machine.is_null() || profile.is_null() {
        return FALSE as BOOL;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        profile as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as UINT;
    profileW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if !profileW.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            profile as LPCSTR,
            -(1 as ::core::ffi::c_int),
            profileW,
            len as ::core::ffi::c_int,
        );

        ret = InstallColorProfileW(::core::ptr::null::<WCHAR>(), profileW as PCWSTR);
        HeapFree(GetProcessHeap(), 0 as DWORD, profileW as PVOID);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InstallColorProfileW(machine: PCWSTR, profile: PCWSTR) -> BOOL {
    let mut dest: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut base: [WCHAR; MAX_PATH] = [0; MAX_PATH];
    let mut size: DWORD = core::mem::size_of::<[WCHAR; MAX_PATH]>() as DWORD;
    static slash: [WCHAR; 2] = [0x005Cu16, 0x0000];

    TRACE!("( %s )\n", debugstr_w(profile as *const WCHAR));

    if !machine.is_null() || profile.is_null() {
        return FALSE;
    }

    if GetColorDirectoryW(machine, core::ptr::addr_of_mut!(dest) as PWSTR, core::ptr::addr_of_mut!(size)) == 0 {
        return FALSE;
    }

    basename(profile as LPCWSTR, core::ptr::addr_of_mut!(base) as LPWSTR);

    lstrcatW(core::ptr::addr_of_mut!(dest) as LPWSTR, core::ptr::addr_of!(slash) as LPCWSTR);
    lstrcatW(core::ptr::addr_of_mut!(dest) as LPWSTR, core::ptr::addr_of_mut!(base) as *mut WCHAR as LPCWSTR);

    /* Is source equal to destination? */
    if lstrcmpW(profile as LPCWSTR, core::ptr::addr_of_mut!(dest) as *mut WCHAR as LPCWSTR) == 0 {
        return TRUE;
    }

    return CopyFileW(
        profile as LPCWSTR,
        core::ptr::addr_of_mut!(dest) as *mut WCHAR as LPCWSTR,
        TRUE,
    );
}

#[no_mangle]
pub unsafe extern "system" fn IsColorProfileTagPresent(
    handle: HPROFILE,
    type_0: TAGTYPE,
    present: PBOOL,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn IsColorProfileValid(handle: HPROFILE, valid: PBOOL) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SetColorProfileElement(
    handle: HPROFILE,
    type_: TAGTYPE,
    offset: DWORD,
    size: PDWORD,
    buffer: PVOID,
) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn SetColorProfileHeader(handle: HPROFILE, header: PPROFILEHEADER) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn UninstallColorProfileA(machine: PCSTR, profile: PCSTR, delete: BOOL) -> BOOL {
    let mut len: UINT = 0;
    let mut profileW: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: BOOL = FALSE;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mscms/profile.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"UninstallColorProfileA\0" as *const u8 as *const ::core::ffi::c_char,
            1294 as ::core::ffi::c_int,
            b"( %s, %x )\n\0" as *const u8 as *const ::core::ffi::c_char,
            debugstr_a(profile as *const ::core::ffi::c_char),
            delete,
        );
    }
    if !machine.is_null() || profile.is_null() {
        return FALSE;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        profile as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as UINT;
    profileW = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if !profileW.is_null() {
        MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            profile as LPCSTR,
            -(1 as ::core::ffi::c_int),
            profileW,
            len as ::core::ffi::c_int,
        );
        ret = UninstallColorProfileW(::core::ptr::null::<WCHAR>(), profileW as PCWSTR, delete);
        HeapFree(
            GetProcessHeap(),
            0 as DWORD,
            profileW as PVOID,
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn UninstallColorProfileW(machine: PCWSTR, profile: PCWSTR, delete: BOOL) -> BOOL {
    if !machine.is_null() || profile.is_null() {
        return FALSE;
    }

    if delete != 0 {
        return DeleteFileW(profile as LPCWSTR);
    }

    return TRUE;
}

unsafe extern "C" fn profile_AtoW(in_: *const PROFILE, out: *mut PROFILE) -> BOOL {
    let mut len: ::core::ffi::c_int = 0;
    if (*in_).pProfileData.is_null() {
        return FALSE;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*in_).pProfileData as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    (*out).pProfileData = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (len as SIZE_T).wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    );
    if (*out).pProfileData.is_null() {
        return FALSE;
    }
    (*out).cbDataSize =
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        (*in_).pProfileData as LPCSTR,
        -(1 as ::core::ffi::c_int),
        (*out).pProfileData as LPWSTR,
        len,
    );
    (*out).dwType = (*in_).dwType;
    return TRUE;
}

#[no_mangle]
pub unsafe extern "system" fn OpenColorProfileA(
    mut profile: PPROFILE,
    mut access: DWORD,
    mut sharing: DWORD,
    mut creation: DWORD,
) -> HPROFILE {
    let mut handle: HPROFILE = core::ptr::null_mut();
    let mut profileW: PROFILE = tagPROFILE {
        dwType: 0,
        pProfileData: core::ptr::null_mut::<core::ffi::c_void>(),
        cbDataSize: 0,
    };
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mscms/profile.c\0".as_ptr()
                as *const core::ffi::c_char,
            b"OpenColorProfileA\0".as_ptr() as *const core::ffi::c_char,
            1360 as core::ffi::c_int,
            b"( %p, 0x%08x, 0x%08x, 0x%08x )\n\0".as_ptr() as *const core::ffi::c_char,
            profile,
            access,
            sharing,
            creation,
        );
    }
    if profile.is_null() || (*profile).pProfileData.is_null() {
        return core::ptr::null_mut();
    }
    if (*profile).dwType & PROFILE_MEMBUFFER as DWORD != 0 {
        return OpenColorProfileW(profile, access, sharing, creation);
    }
    if profile_AtoW(profile as *const PROFILE, &raw mut profileW) == 0 {
        return FALSE;
    }
    handle = OpenColorProfileW(&raw mut profileW, access, sharing, creation);
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        profileW.pProfileData,
    );
    return handle;
}

#[no_mangle]
pub unsafe extern "system" fn OpenColorProfileW(
    mut profile: PPROFILE,
    mut access: DWORD,
    mut sharing: DWORD,
    mut creation: DWORD,
) -> HPROFILE {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "system" fn CloseColorProfile(profile: HPROFILE) -> BOOL {
    // `#ifdef HAVE_LCMS2` holds the whole body in the C; it is undefined here, so the
    // built arm is only this return (the bought body had recalled the lcms one).
    FALSE
}

#[no_mangle]
pub unsafe extern "system" fn WcsGetUsePerUserProfiles(name: *const u16, class: DWORD, use_per_user_profile: PBOOL) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn WcsEnumColorProfilesSize(
    scope: WCS_PROFILE_MANAGEMENT_SCOPE,
    record: *mut ENUMTYPEW,
    size: *mut DWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return FALSE;
}

#[no_mangle]
pub unsafe extern "system" fn WcsOpenColorProfileA(
    cdm: *mut PROFILE,
    camp: *mut PROFILE,
    gmmp: *mut PROFILE,
    access: DWORD,
    sharing: DWORD,
    creation: DWORD,
    flags: DWORD,
) -> HPROFILE {
    let mut cdmW: PROFILE = core::mem::zeroed();
    let mut campW: PROFILE = core::mem::zeroed();
    let mut gmmpW: PROFILE = core::mem::zeroed();
    let mut ret: HPROFILE = core::ptr::null_mut();

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mscms/profile.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"WcsOpenColorProfileA\0" as *const u8 as *const ::core::ffi::c_char,
            1564 as ::core::ffi::c_int,
            b"%p, %p, %p, %08x, %08x, %08x, %08x\n\0" as *const u8 as *const ::core::ffi::c_char,
            cdm,
            camp,
            gmmp,
            access,
            sharing,
            creation,
            flags,
        );
    }

    if cdm.is_null() || profile_AtoW(cdm, core::ptr::addr_of_mut!(cdmW)) == 0 {
        return core::ptr::null_mut();
    }

    'done: {
        if !camp.is_null() && profile_AtoW(camp, core::ptr::addr_of_mut!(campW)) == 0 {
            break 'done;
        }
        if !gmmp.is_null() && profile_AtoW(gmmp, core::ptr::addr_of_mut!(gmmpW)) == 0 {
            break 'done;
        }

        ret = WcsOpenColorProfileW(
            core::ptr::addr_of_mut!(cdmW),
            core::ptr::addr_of_mut!(campW),
            core::ptr::addr_of_mut!(gmmpW),
            access,
            sharing,
            creation,
            flags,
        );
    }

    HeapFree(GetProcessHeap(), 0, cdmW.pProfileData);
    HeapFree(GetProcessHeap(), 0, campW.pProfileData);
    HeapFree(GetProcessHeap(), 0, gmmpW.pProfileData);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn WcsOpenColorProfileW(
    cdm: *mut PROFILE,
    camp: *mut PROFILE,
    gmmp: *mut PROFILE,
    access: DWORD,
    sharing: DWORD,
    creation: DWORD,
    flags: DWORD,
) -> HPROFILE {
    let _ = (camp, gmmp, flags);

    return OpenColorProfileW(cdm, access, sharing, creation);
}
