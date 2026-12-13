use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn tapiGetLocationInfoW(countrycode: LPWSTR, citycode: LPWSTR) -> DWORD {
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut hsubkey: HKEY = core::ptr::null_mut();
    let mut currid: DWORD = 0;
    let mut valsize: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut bufsize: DWORD = 0;
    let mut buf: [BYTE; 200] = [0; 200];
    let mut szlockey: [WCHAR; 20] = [0; 20];

    static currentidW: [u16; 10] = [0x0043u16, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0049, 0x0044, 0x0000];
    static locationW: [u16; 11] = [
    0x004Cu16, 0x006F, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0025, 0x0075,
    0x0000,
];
    static areacodeW: [u16; 9] = [0x0041u16, 0x0072, 0x0065, 0x0061, 0x0043, 0x006F, 0x0064, 0x0065, 0x0000];
    static countryW: [u16; 8] = [0x0043u16, 0x006F, 0x0075, 0x006E, 0x0074, 0x0072, 0x0079, 0x0000];
    static fmtW: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
    static locations_keyW: [u16; 62] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0054, 0x0065, 0x006C, 0x0065, 0x0070, 0x0068, 0x006F, 0x006E,
    0x0079, 0x005C, 0x004C, 0x006F, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0073, 0x0000,
];

    if RegOpenKeyW(
        HKEY_LOCAL_MACHINE,
        core::ptr::addr_of!(locations_keyW) as LPCWSTR,
        core::ptr::addr_of_mut!(hkey),
    ) == (ERROR_SUCCESS as i32)
    {
        valsize = core::mem::size_of::<DWORD>() as DWORD;
        if RegQueryValueExW(
            hkey,
            core::ptr::addr_of!(currentidW) as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_0),
            core::ptr::addr_of_mut!(currid) as LPBYTE,
            core::ptr::addr_of_mut!(valsize),
        ) == 0
            && type_0 == REG_DWORD
        {
            /* find a subkey called Location1, Location2... */
            swprintf(
                core::ptr::addr_of_mut!(szlockey) as *mut WCHAR,
                (ARRAY_SIZE!(szlockey)) as _,
                core::ptr::addr_of!(locationW) as *const WCHAR,
                currid,
            );
            if RegOpenKeyW(
                hkey,
                core::ptr::addr_of_mut!(szlockey) as LPCWSTR,
                core::ptr::addr_of_mut!(hsubkey),
            ) == 0
            {
                if !citycode.is_null() {
                    bufsize = core::mem::size_of::<[BYTE; 200]>() as DWORD;
                    if RegQueryValueExW(
                        hsubkey,
                        core::ptr::addr_of!(areacodeW) as LPCWSTR,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(type_0),
                        core::ptr::addr_of_mut!(buf) as LPBYTE,
                        core::ptr::addr_of_mut!(bufsize),
                    ) == 0
                        && type_0 == REG_SZ
                    {
                        lstrcpynW(
                            citycode,
                            core::ptr::addr_of_mut!(buf) as *mut WCHAR,
                            8,
                        );
                    } else {
                        *citycode.offset(0 as isize) = 0;
                    }
                }
                if !countrycode.is_null() {
                    bufsize = core::mem::size_of::<[BYTE; 200]>() as DWORD;
                    if RegQueryValueExW(
                        hsubkey,
                        core::ptr::addr_of!(countryW) as LPCWSTR,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(type_0),
                        core::ptr::addr_of_mut!(buf) as LPBYTE,
                        core::ptr::addr_of_mut!(bufsize),
                    ) == 0
                        && type_0 == REG_DWORD
                    {
                        swprintf(
                            countrycode,
                            8,
                            core::ptr::addr_of!(fmtW) as *const WCHAR,
                            *(core::ptr::addr_of_mut!(buf) as LPDWORD),
                        );
                    } else {
                        *countrycode.offset(0 as isize) = 0;
                    }
                }

                RegCloseKey(hkey);
                RegCloseKey(hsubkey);
                return 0;
            }
        }
        RegCloseKey(hkey);
    }
    WARN!(
        "(%p, %p): failed (no telephony registry entries?).\n",
        countrycode,
        citycode
    );
    return (TAPIERR_REQUESTFAILED) as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn tapiGetLocationInfoA(mut countrycode: LPSTR, mut citycode: LPSTR) -> DWORD {
    let mut ret: DWORD = 0;
    let mut len: DWORD = 0;
    let mut country: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut city: LPWSTR = core::ptr::null_mut::<WCHAR>();
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        countrycode as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    country = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        len as SIZE_T,
    ) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        countrycode as LPCSTR,
        -(1 as ::core::ffi::c_int),
        country,
        len as ::core::ffi::c_int,
    );

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        citycode as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    city = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        len as SIZE_T,
    ) as LPWSTR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        citycode as LPCSTR,
        -(1 as ::core::ffi::c_int),
        city,
        len as ::core::ffi::c_int,
    );

    ret = tapiGetLocationInfoW(country, city);

    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        city as PVOID,
    );
    HeapFree(
        GetProcessHeap(),
        0 as DWORD,
        country as PVOID,
    );
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn tapiRequestMakeCallA(
    lpszDestAddress: LPCSTR,
    lpszAppName: LPCSTR,
    lpszCalledParty: LPCSTR,
    lpszComment: LPCSTR,
) -> DWORD {
    FIXME!("(%s, %s, %s, %s): stub.\n", lpszDestAddress, lpszAppName, lpszCalledParty, lpszComment);
    0
}
