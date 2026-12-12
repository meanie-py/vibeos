use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut szCountrylistKey: [::core::ffi::c_char; 65] = unsafe {
    ::core::mem::transmute::<[u8; 65], [::core::ffi::c_char; 65]>(
        *b"Software\\Microsoft\\Windows\\CurrentVersion\\Telephony\\Country List\0",
    )
};

static mut szLocationsKey: [::core::ffi::c_char; 62] = unsafe {
    ::core::mem::transmute::<[u8; 62], [::core::ffi::c_char; 62]>(
        *b"Software\\Microsoft\\Windows\\CurrentVersion\\Telephony\\Locations\0",
    )
};

static mut szCardsKey: [::core::ffi::c_char; 58] = unsafe {
    ::core::mem::transmute::<[u8; 58], [::core::ffi::c_char; 58]>(
        *b"Software\\Microsoft\\Windows\\CurrentVersion\\Telephony\\Cards\0",
    )
};

#[no_mangle]
pub unsafe extern "system" fn lineAccept(
    hCall: HCALL,
    lpsUserUserInfo: LPCSTR,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %ld): stub.\n", hCall, lpsUserUserInfo, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineAddProviderA(
    lpszProviderName: LPCSTR,
    hwndOwner: HWND,
    lpdwPermanentProviderID: LPDWORD,
) -> DWORD {
    FIXME!("(%s, %p, %p): stub.\n", lpszProviderName, hwndOwner, lpdwPermanentProviderID);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineAddProviderW(
    lpszProviderName: LPCWSTR,
    hwndOwner: HWND,
    lpdwPermanentProviderID: LPDWORD,
) -> DWORD {
    FIXME!("(%s, %p, %p): stub.\n", wine_dbgstr_w(lpszProviderName), hwndOwner, lpdwPermanentProviderID);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineAddToConference(
    hConfCall: HCALL,
    hConsultCall: HCALL,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hConfCall, hConsultCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineAnswer(
    hCall: HCALL,
    lpsUserUserInfo: LPCSTR,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %ld): stub.\n", hCall, lpsUserUserInfo, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineBlindTransferA(
    hCall: HCALL,
    lpszDestAddress: LPCSTR,
    dwCountryCode: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %08lx): stub.\n", hCall, lpszDestAddress, dwCountryCode);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineClose(hLine: HLINE) -> DWORD {
    FIXME!("(%p): stub.\n", hLine);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineCompleteCall(
    hCall: HCALL,
    lpdwCompletionID: LPDWORD,
    dwCompletionMode: DWORD,
    dwMessageID: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %08lx, %08lx): stub.\n", hCall, lpdwCompletionID, dwCompletionMode, dwMessageID);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineCompleteTransfer(
    hCall: HCALL,
    hConsultCall: HCALL,
    lphConfCall: LPHCALL,
    dwTransferMode: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p, %08lx): stub.\n", hCall, hConsultCall, lphConfCall, dwTransferMode);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineConfigDialogA(
    dwDeviceID: DWORD,
    hwndOwner: HWND,
    lpszDeviceClass: LPCSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %s): stub.\n", dwDeviceID, hwndOwner, lpszDeviceClass);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineConfigDialogW(
    dwDeviceID: DWORD,
    hwndOwner: HWND,
    lpszDeviceClass: LPCWSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %s): stub.\n", dwDeviceID, hwndOwner, debugstr_w(lpszDeviceClass));
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineConfigDialogEditA(
    dwDeviceID: DWORD,
    hwndOwner: HWND,
    lpszDeviceClass: LPCSTR,
    lpDeviceConfigIn: LPVOID,
    dwSize: DWORD,
    lpDeviceConfigOut: LPVARSTRING,
) -> DWORD {
    FIXME!("stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineConfigProvider(
    hwndOwner: HWND,
    dwPermanentProviderID: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hwndOwner, dwPermanentProviderID);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineDeallocateCall(hCall: HCALL) -> DWORD {
    FIXME!("(%p): stub.\n", hCall);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineDevSpecific(
    hLine: HLINE,
    dwAddressId: DWORD,
    hCall: HCALL,
    lpParams: LPVOID,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %p, %ld): stub.\n", hLine, dwAddressId, hCall, lpParams, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineDevSpecificFeature(
    hLine: HLINE,
    dwFeature: DWORD,
    lpParams: LPVOID,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %ld): stub.\n", hLine, dwFeature, lpParams, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineDialA(
    hCall: HCALL,
    lpszDestAddress: LPCSTR,
    dwCountryCode: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %08lx): stub.\n", hCall, lpszDestAddress, dwCountryCode);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineDialW(
    hCall: HCALL,
    lpszDestAddress: LPCWSTR,
    dwCountryCode: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %08lx): stub.\n", hCall, debugstr_w(lpszDestAddress), dwCountryCode);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineDrop(
    hCall: HCALL,
    lpsUserUserInfo: LPCSTR,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %08lx): stub.\n", hCall, lpsUserUserInfo, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineForwardA(
    hLine: HLINE,
    bAllAddress: DWORD,
    dwAddressID: DWORD,
    lpForwardList: LPLINEFORWARDLIST,
    dwNumRingsNoAnswer: DWORD,
    lphConsultCall: LPHCALL,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("stub.\n");
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineGatherDigitsA(
    hCall: HCALL,
    dwDigitModes: DWORD,
    lpsDigits: LPSTR,
    dwNumDigits: DWORD,
    lpszTerminationDigits: LPCSTR,
    dwFirstDigitTimeout: DWORD,
    dwInterDigitTimeout: DWORD,
) -> DWORD {
    FIXME!("stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGenerateDigitsA(
    hCall: HCALL,
    dwDigitModes: DWORD,
    lpszDigits: LPCSTR,
    dwDuration: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %s, %ld): stub.\n", hCall, dwDigitModes, lpszDigits, dwDuration);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGenerateTone(
    hCall: HCALL,
    dwToneMode: DWORD,
    dwDuration: DWORD,
    dwNumTones: DWORD,
    lpTones: LPLINEGENERATETONE,
) -> DWORD {
    FIXME!("(%p, %08lx, %ld, %ld, %p): stub.\n", hCall, dwToneMode, dwDuration, dwNumTones, lpTones);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetAddressCapsA(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAddressID: DWORD,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    lpAddressCaps: LPLINEADDRESSCAPS,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %08lx, %08lx, %p): stub.\n", hLineApp, dwDeviceID, dwAddressID, dwAPIVersion, dwExtVersion, lpAddressCaps);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetAddressIDA(
    hLine: HLINE,
    lpdwAddressID: LPDWORD,
    dwAddressMode: DWORD,
    lpsAddress: LPCSTR,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("%p, %p, %08lx, %s, %ld): stub.\n", hLine, lpdwAddressID, dwAddressMode, lpsAddress, dwSize);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetAddressStatusA(
    hLine: HLINE,
    dwAddressID: DWORD,
    lpAddressStatus: LPLINEADDRESSSTATUS,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hLine, dwAddressID, lpAddressStatus);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetAppPriorityA(
    lpszAppFilename: LPCSTR,
    dwMediaMode: DWORD,
    lpExtensionID: LPLINEEXTENSIONID,
    dwRequestMode: DWORD,
    lpExtensionName: LPVARSTRING,
    lpdwPriority: LPDWORD,
) -> DWORD {
    FIXME!("(%s, %08lx, %p, %08lx, %p, %p): stub.\n", lpszAppFilename, dwMediaMode, lpExtensionID, dwRequestMode, lpExtensionName, lpdwPriority);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetCallInfoA(
    hCall: HCALL,
    lpCallInfo: LPLINECALLINFO,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hCall, lpCallInfo);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetCallInfoW(
    hCall: HCALL,
    lpCallInfo: LPLINECALLINFO,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hCall, lpCallInfo);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetCallStatus(
    hCall: HCALL,
    lpCallStatus: LPLINECALLSTATUS,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hCall, lpCallStatus);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetConfRelatedCalls(
    hCall: HCALL,
    lpCallList: LPLINECALLLIST,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hCall, lpCallList);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetCountryA(
    dwCountryID: DWORD,
    dwAPIVersion: DWORD,
    lpLineCountryList: LPLINECOUNTRYLIST,
) -> DWORD {
    let mut dwAvailSize: DWORD = 0;
    let mut dwOffset: DWORD = 0;
    let mut i: DWORD = 0;
    let mut num_countries: DWORD = 0;
    let mut max_subkey_len: DWORD = 0;
    let mut lpLCE: LPLINECOUNTRYENTRY = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut subkey_name: LPSTR = core::ptr::null_mut();

    if lpLineCountryList.is_null() {
        return LINEERR_INVALPOINTER;
    }

    if RegOpenKeyA(
        HKEY_LOCAL_MACHINE,
        core::ptr::addr_of!(szCountrylistKey) as LPCSTR,
        core::ptr::addr_of_mut!(hkey),
    ) != (ERROR_SUCCESS as i32)
    {
        return LINEERR_INIFILECORRUPT;
    }

    dwAvailSize = (*lpLineCountryList).dwTotalSize;
    dwOffset = core::mem::size_of::<LINECOUNTRYLIST>() as DWORD;

    if dwAvailSize < dwOffset {
        return LINEERR_STRUCTURETOOSMALL;
    }

    memset(
        lpLineCountryList as *mut core::ffi::c_void,
        0,
        dwAvailSize as usize,
    );

    (*lpLineCountryList).dwTotalSize = dwAvailSize;
    (*lpLineCountryList).dwUsedSize = dwOffset;
    (*lpLineCountryList).dwNumCountries = 0;
    (*lpLineCountryList).dwCountryListSize = 0;
    (*lpLineCountryList).dwCountryListOffset = dwOffset;

    lpLCE = lpLineCountryList.offset(1 as isize) as LPLINECOUNTRYENTRY;

    if RegQueryInfoKeyA(
        hkey,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(num_countries),
        core::ptr::addr_of_mut!(max_subkey_len),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) != (ERROR_SUCCESS as i32)
    {
        RegCloseKey(hkey);
        return LINEERR_STRUCTURETOOSMALL;
    }

    if dwCountryID != 0 {
        dwOffset = core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD;
    } else {
        dwOffset = dwOffset.wrapping_add(
            num_countries.wrapping_mul(core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD),
        );
    }

    max_subkey_len = max_subkey_len.wrapping_add(1);
    subkey_name = HeapAlloc(
        GetProcessHeap(),
        0,
        max_subkey_len as SIZE_T,
    ) as LPSTR;

    i = 0;
    'lp: while i < num_countries {
        let mut len: DWORD = 0;
        let mut size: DWORD = 0;
        let mut size_int: DWORD = 0;
        let mut size_long: DWORD = 0;
        let mut size_name: DWORD = 0;
        let mut size_same: DWORD = 0;
        let mut hsubkey: HKEY = core::ptr::null_mut();

        'body: {
            if RegEnumKeyA(hkey, i, subkey_name, max_subkey_len)
                != (ERROR_SUCCESS as i32)
            {
                break 'body;
            }

            if dwCountryID != 0 && (atoi(subkey_name) as DWORD != dwCountryID) {
                break 'body;
            }

            if RegOpenKeyA(hkey, subkey_name, core::ptr::addr_of_mut!(hsubkey))
                != (ERROR_SUCCESS as i32)
            {
                break 'body;
            }

            RegQueryValueExA(
                hsubkey,
                b"InternationalRule\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_int),
            );
            len = size_int;

            RegQueryValueExA(
                hsubkey,
                b"LongDistanceRule\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_long),
            );
            len = len.wrapping_add(size_long);

            RegQueryValueExA(
                hsubkey,
                b"Name\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_name),
            );
            len = len.wrapping_add(size_name);

            RegQueryValueExA(
                hsubkey,
                b"SameAreaRule\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_same),
            );
            len = len.wrapping_add(size_same);

            if dwAvailSize < dwOffset.wrapping_add(len) {
                dwOffset = dwOffset.wrapping_add(len);
                RegCloseKey(hsubkey);
                if dwCountryID != 0 {
                    break 'lp;
                }
                break 'body;
            }

            (*lpLineCountryList).dwNumCountries = (*lpLineCountryList).dwNumCountries.wrapping_add(1);
            (*lpLineCountryList).dwCountryListSize = (*lpLineCountryList)
                .dwCountryListSize
                .wrapping_add(core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD);
            (*lpLineCountryList).dwUsedSize = (*lpLineCountryList)
                .dwUsedSize
                .wrapping_add(len.wrapping_add(core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD));

            if dwCountryID != 0 {
                i = 0;
            }

            (*lpLCE.offset(i as isize)).dwCountryID = atoi(subkey_name) as DWORD;
            size = core::mem::size_of::<DWORD>() as DWORD;
            RegQueryValueExA(
                hsubkey,
                b"CountryCode\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!((*lpLCE.offset(i as isize)).dwCountryCode) as LPBYTE,
                core::ptr::addr_of_mut!(size),
            );

            (*lpLCE.offset(i as isize)).dwNextCountryID = 0;

            if i > 0 {
                (*lpLCE.offset(i.wrapping_sub(1) as isize)).dwNextCountryID =
                    (*lpLCE.offset(i as isize)).dwCountryID;
            }

            /* add country name */
            (*lpLCE.offset(i as isize)).dwCountryNameSize = size_name;
            (*lpLCE.offset(i as isize)).dwCountryNameOffset = dwOffset;
            RegQueryValueExA(
                hsubkey,
                b"Name\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (lpLineCountryList as LPBYTE).offset(dwOffset as isize),
                core::ptr::addr_of_mut!(size_name),
            );
            dwOffset = dwOffset.wrapping_add(size_name);

            /* add Same Area Rule */
            (*lpLCE.offset(i as isize)).dwSameAreaRuleSize = size_same;
            (*lpLCE.offset(i as isize)).dwSameAreaRuleOffset = dwOffset;
            RegQueryValueExA(
                hsubkey,
                b"SameAreaRule\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (lpLineCountryList as LPBYTE).offset(dwOffset as isize),
                core::ptr::addr_of_mut!(size_same),
            );
            dwOffset = dwOffset.wrapping_add(size_same);

            /* add Long Distance Rule */
            (*lpLCE.offset(i as isize)).dwLongDistanceRuleSize = size_long;
            (*lpLCE.offset(i as isize)).dwLongDistanceRuleOffset = dwOffset;
            RegQueryValueExA(
                hsubkey,
                b"LongDistanceRule\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (lpLineCountryList as LPBYTE).offset(dwOffset as isize),
                core::ptr::addr_of_mut!(size_long),
            );
            dwOffset = dwOffset.wrapping_add(size_long);

            /* add Long Distance Rule */
            (*lpLCE.offset(i as isize)).dwInternationalRuleSize = size_int;
            (*lpLCE.offset(i as isize)).dwInternationalRuleOffset = dwOffset;
            RegQueryValueExA(
                hsubkey,
                b"InternationalRule\0".as_ptr() as LPCSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (lpLineCountryList as LPBYTE).offset(dwOffset as isize),
                core::ptr::addr_of_mut!(size_int),
            );
            dwOffset = dwOffset.wrapping_add(size_int);
            RegCloseKey(hsubkey);

            if dwCountryID != 0 {
                break 'lp;
            }
        }

        i = i.wrapping_add(1);
    }

    (*lpLineCountryList).dwNeededSize = dwOffset;

    HeapFree(
        GetProcessHeap(),
        0,
        subkey_name as PVOID,
    );
    RegCloseKey(hkey);

    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn lineGetCountryW(mut id: DWORD, mut version: DWORD, mut list: LPLINECOUNTRYLIST) -> DWORD {
    static mut country_listW: [u16; 65] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0054, 0x0065, 0x006C, 0x0065, 0x0070, 0x0068, 0x006F, 0x006E,
    0x0079, 0x005C, 0x0043, 0x006F, 0x0075, 0x006E, 0x0074, 0x0072, 0x0079, 0x0020,
    0x004C, 0x0069, 0x0073, 0x0074, 0x0000,
];
    static mut international_ruleW: [u16; 18] = [
    0x0049u16, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0061, 0x006C, 0x0052, 0x0075, 0x006C, 0x0065, 0x0000,
];
    static mut longdistance_ruleW: [u16; 17] = [
    0x004Cu16, 0x006F, 0x006E, 0x0067, 0x0044, 0x0069, 0x0073, 0x0074, 0x0061, 0x006E,
    0x0063, 0x0065, 0x0052, 0x0075, 0x006C, 0x0065, 0x0000,
];
    static mut samearea_ruleW: [u16; 13] = [
    0x0053u16, 0x0061, 0x006D, 0x0065, 0x0041, 0x0072, 0x0065, 0x0061, 0x0052, 0x0075,
    0x006C, 0x0065, 0x0000,
];
    static mut nameW: [u16; 5] = [0x004Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
    static mut country_codeW: [u16; 12] = [
    0x0043u16, 0x006F, 0x0075, 0x006E, 0x0074, 0x0072, 0x0079, 0x0043, 0x006F, 0x0064,
    0x0065, 0x0000,
];
    let mut total_size: DWORD = 0;
    let mut offset: DWORD = 0;
    let mut i: DWORD = 0;
    let mut num_countries: DWORD = 0;
    let mut max_subkey_len: DWORD = 0;
    let mut entry: *mut LINECOUNTRYENTRY = core::ptr::null_mut();
    let mut subkey_name: *mut WCHAR = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();

    if list.is_null() {
        return LINEERR_INVALPOINTER as DWORD;
    }

    if RegOpenKeyW(HKEY_LOCAL_MACHINE, core::ptr::addr_of!(country_listW) as LPCWSTR, core::ptr::addr_of_mut!(hkey)) != ERROR_SUCCESS as LSTATUS {
        return LINEERR_INIFILECORRUPT as DWORD;
    }

    total_size = (*list).dwTotalSize;
    offset = core::mem::size_of::<LINECOUNTRYLIST>() as DWORD;
    if total_size < offset {
        return LINEERR_STRUCTURETOOSMALL as DWORD;
    }

    memset(list as *mut core::ffi::c_void, 0 as core::ffi::c_int, total_size as usize);
    (*list).dwTotalSize = total_size;
    (*list).dwUsedSize = offset;
    (*list).dwNumCountries = 0 as DWORD;
    (*list).dwCountryListSize = 0 as DWORD;
    (*list).dwCountryListOffset = offset;

    entry = list.offset(1 as isize) as *mut LINECOUNTRYENTRY;

    if RegQueryInfoKeyW(
        hkey,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(num_countries),
        core::ptr::addr_of_mut!(max_subkey_len),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    ) != ERROR_SUCCESS as LSTATUS
    {
        RegCloseKey(hkey);
        return LINEERR_OPERATIONFAILED as DWORD;
    }
    if id != 0 {
        offset = core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD;
    } else {
        offset = offset.wrapping_add(num_countries.wrapping_mul(core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD));
    }

    max_subkey_len = max_subkey_len.wrapping_add(1);
    subkey_name = HeapAlloc(
        GetProcessHeap(),
        0 as DWORD,
        (max_subkey_len as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    if subkey_name.is_null() {
        RegCloseKey(hkey);
        return LINEERR_NOMEM as DWORD;
    }

    i = 0 as DWORD;
    'countries: while i < num_countries {
        let mut len: DWORD = 0;
        let mut size: DWORD = 0;
        let mut size_int: DWORD = 0;
        let mut size_long: DWORD = 0;
        let mut size_name: DWORD = 0;
        let mut size_same: DWORD = 0;
        let mut hsubkey: HKEY = core::ptr::null_mut();

        'body: {
            if RegEnumKeyW(hkey, i, subkey_name as LPWSTR, max_subkey_len) != ERROR_SUCCESS as LSTATUS {
                break 'body;
            }
            if id != 0 && (wcstol(subkey_name, core::ptr::null_mut(), 10 as core::ffi::c_int) as DWORD) != id {
                break 'body;
            }
            if RegOpenKeyW(hkey, subkey_name as LPCWSTR, core::ptr::addr_of_mut!(hsubkey)) != ERROR_SUCCESS as LSTATUS {
                break 'body;
            }

            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(international_ruleW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_int),
            );
            len = size_int;

            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(longdistance_ruleW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_long),
            );
            len = len.wrapping_add(size_long);

            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(nameW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_name),
            );
            len = len.wrapping_add(size_name);

            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(samearea_ruleW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(size_same),
            );
            len = len.wrapping_add(size_same);

            if total_size < offset.wrapping_add(len) {
                offset = offset.wrapping_add(len);
                RegCloseKey(hsubkey);
                if id != 0 {
                    break 'countries;
                }
                break 'body;
            }

            (*list).dwNumCountries = (*list).dwNumCountries.wrapping_add(1);
            (*list).dwCountryListSize = (*list).dwCountryListSize.wrapping_add(core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD);
            (*list).dwUsedSize = (*list).dwUsedSize.wrapping_add(len.wrapping_add(core::mem::size_of::<LINECOUNTRYENTRY>() as DWORD));

            if id != 0 {
                i = 0 as DWORD;
            }
            (*entry.offset(i as isize)).dwCountryID = wcstol(
                subkey_name,
                core::ptr::null_mut(),
                10 as core::ffi::c_int,
            ) as DWORD;
            size = core::mem::size_of::<DWORD>() as DWORD;
            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(country_codeW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!((*entry.offset(i as isize)).dwCountryCode) as LPBYTE,
                core::ptr::addr_of_mut!(size),
            );
            (*entry.offset(i as isize)).dwNextCountryID = 0 as DWORD;

            if i > 0 as DWORD {
                (*entry.offset(i.wrapping_sub(1 as DWORD) as isize)).dwNextCountryID =
                    (*entry.offset(i as isize)).dwCountryID;
            }

            /* add country name */
            (*entry.offset(i as isize)).dwCountryNameSize = size_name;
            (*entry.offset(i as isize)).dwCountryNameOffset = offset;
            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(nameW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (list as *mut BYTE).offset(offset as isize),
                core::ptr::addr_of_mut!(size_name),
            );
            offset = offset.wrapping_add(size_name);

            /* add Same Area Rule */
            (*entry.offset(i as isize)).dwSameAreaRuleSize = size_same;
            (*entry.offset(i as isize)).dwSameAreaRuleOffset = offset;
            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(samearea_ruleW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (list as *mut BYTE).offset(offset as isize),
                core::ptr::addr_of_mut!(size_same),
            );
            offset = offset.wrapping_add(size_same);

            /* add Long Distance Rule */
            (*entry.offset(i as isize)).dwLongDistanceRuleSize = size_long;
            (*entry.offset(i as isize)).dwLongDistanceRuleOffset = offset;
            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(longdistance_ruleW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (list as *mut BYTE).offset(offset as isize),
                core::ptr::addr_of_mut!(size_long),
            );
            offset = offset.wrapping_add(size_long);

            /* add Long Distance Rule */
            (*entry.offset(i as isize)).dwInternationalRuleSize = size_int;
            (*entry.offset(i as isize)).dwInternationalRuleOffset = offset;
            RegQueryValueExW(
                hsubkey,
                core::ptr::addr_of!(international_ruleW) as LPCWSTR,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                (list as *mut BYTE).offset(offset as isize),
                core::ptr::addr_of_mut!(size_int),
            );
            offset = offset.wrapping_add(size_int);
            RegCloseKey(hsubkey);

            if id != 0 {
                break 'countries;
            }
        }
        i = i.wrapping_add(1);
    }
    (*list).dwNeededSize = offset;

    HeapFree(GetProcessHeap(), 0 as DWORD, subkey_name as PVOID);
    RegCloseKey(hkey);
    return 0 as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn lineGetDevCapsW(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    lpLineDevCaps: LPLINEDEVCAPS,
) -> DWORD {
    static mut warn_once: i32 = 0;

    let fresh = warn_once;
    warn_once += 1;
    if fresh == 0 {
        FIXME!(
            "(%p, %08lx, %08lx, %08lx, %p): stub.\n",
            hLineApp,
            dwDeviceID,
            dwAPIVersion,
            dwExtVersion,
            lpLineDevCaps
        );
    }
    return LINEERR_OPERATIONFAILED as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn lineGetDevCapsA(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    lpLineDevCaps: LPLINEDEVCAPS,
) -> DWORD {
    static mut warn_once: i32 = 0;

    let fresh = warn_once;
    warn_once = warn_once + 1;
    if fresh == 0 {
        FIXME!(
            "(%p, %08lx, %08lx, %08lx, %p): stub.\n",
            hLineApp,
            dwDeviceID,
            dwAPIVersion,
            dwExtVersion,
            lpLineDevCaps
        );
    }
    return LINEERR_OPERATIONFAILED as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn lineGetDevConfigA(
    dwDeviceID: DWORD,
    lpDeviceConfig: LPVARSTRING,
    lpszDeviceClass: LPCSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %s): stub.\n", dwDeviceID, lpDeviceConfig, lpszDeviceClass);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetDevConfigW(
    dwDeviceID: DWORD,
    lpDeviceConfig: LPVARSTRING,
    lpszDeviceClass: LPCWSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %s): stub.\n", dwDeviceID, lpDeviceConfig, debugstr_w(lpszDeviceClass));
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetIDW(
    hLine: HLINE,
    dwAddressID: DWORD,
    hCall: HCALL,
    dwSelect: DWORD,
    lpDeviceID: LPVARSTRING,
    lpszDeviceClass: LPCWSTR,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %08lx, %p, %s): stub.\n", hLine, dwAddressID, hCall, dwSelect, lpDeviceID, debugstr_w(lpszDeviceClass));
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineGetIDA(
    hLine: HLINE,
    dwAddressID: DWORD,
    hCall: HCALL,
    dwSelect: DWORD,
    lpDeviceID: LPVARSTRING,
    lpszDeviceClass: LPCSTR,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %08lx, %p, %s): stub.\n", hLine, dwAddressID, hCall, dwSelect, lpDeviceID, lpszDeviceClass);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineGetIconA(
    dwDeviceID: DWORD,
    lpszDeviceClass: LPCSTR,
    lphIcon: *mut HICON,
) -> DWORD {
    FIXME!("(%08lx, %s, %p): stub.\n", dwDeviceID, lpszDeviceClass, lphIcon);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetIconW(
    dwDeviceID: DWORD,
    lpszDeviceClass: LPCWSTR,
    lphIcon: *mut HICON,
) -> DWORD {
    FIXME!("(%08lx, %s, %p): stub.\n", dwDeviceID, debugstr_w(lpszDeviceClass), lphIcon);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetLineDevStatusA(
    hLine: HLINE,
    lpLineDevStatus: LPLINEDEVSTATUS,
) -> DWORD {
    FIXME!("(%p, %p): stub.\n", hLine, lpLineDevStatus);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetMessage(
    hLineApp: HLINEAPP,
    lpMessage: LPLINEMESSAGE,
    dwTimeout: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %08lx): stub.\n", hLineApp, lpMessage, dwTimeout);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetNewCalls(
    hLine: HLINE,
    dwAddressID: DWORD,
    dwSelect: DWORD,
    lpCallList: LPLINECALLLIST,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %p): stub.\n", hLine, dwAddressID, dwSelect, lpCallList);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetNumRings(
    hLine: HLINE,
    dwAddressID: DWORD,
    lpdwNumRings: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", hLine, dwAddressID, lpdwNumRings);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetProviderListA(
    dwAPIVersion: DWORD,
    lpProviderList: LPLINEPROVIDERLIST,
) -> DWORD {
    FIXME!("(%08lx, %p): stub.\n", dwAPIVersion, lpProviderList);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineGetProviderListW(
    dwAPIVersion: DWORD,
    lpProviderList: LPLINEPROVIDERLIST,
) -> DWORD {
    FIXME!("(%08lx, %p): stub.\n", dwAPIVersion, lpProviderList);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineGetRequestA(
    hLineApp: HLINEAPP,
    dwRequestMode: DWORD,
    lpRequestBuffer: LPVOID,
) -> DWORD {
    FIXME!("%p, %08lx, %p): stub.\n", hLineApp, dwRequestMode, lpRequestBuffer);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetStatusMessages(
    hLine: HLINE,
    lpdwLineStatus: LPDWORD,
    lpdwAddressStates: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p): stub.\n", hLine, lpdwLineStatus, lpdwAddressStates);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineGetTranslateCapsW(
    line_app: HLINEAPP,
    api_version: DWORD,
    caps: *mut LINETRANSLATECAPS,
) -> DWORD {
    FIXME!("(%p, %08lx, %p): stub.\n", line_app, api_version, caps);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineHandoffA(
    hCall: HCALL,
    lpszFileName: LPCSTR,
    dwMediaMode: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %08lx): stub.\n", hCall, lpszFileName, dwMediaMode);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineHold(hCall: HCALL) -> DWORD {
    FIXME!("(%p): stub.\n", hCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineInitialize(
    lphLineApp: LPHLINEAPP,
    hInstance: HINSTANCE,
    lpfnCallback: LINECALLBACK,
    lpszAppName: LPCSTR,
    lpdwNumDevs: LPDWORD,
) -> DWORD {
    FIXME!("(%p, %p, %p, %s, %p): stub.\n", lphLineApp, hInstance, lpfnCallback, debugstr_a(lpszAppName), lpdwNumDevs);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineInitializeExA(
    lphLineApp: LPHLINEAPP,
    hInstance: HINSTANCE,
    lpfnCallback: LINECALLBACK,
    lpszFriendlyAppName: LPCSTR,
    lpdwNumDevs: LPDWORD,
    lpdwAPIVersion: LPDWORD,
    lpLineInitializeExParams: LPLINEINITIALIZEEXPARAMS,
) -> LONG {
    FIXME!("(%p, %p, %p, %s, %p, %p, %p): stub.\n", lphLineApp, hInstance, lpfnCallback, debugstr_a(lpszFriendlyAppName), lpdwNumDevs, lpdwAPIVersion, lpLineInitializeExParams);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineInitializeExW(
    lphLineApp: LPHLINEAPP,
    hInstance: HINSTANCE,
    lpfnCallback: LINECALLBACK,
    lpszFriendlyAppName: LPCWSTR,
    lpdwNumDevs: LPDWORD,
    lpdwAPIVersion: LPDWORD,
    lpLineInitializeExParams: LPLINEINITIALIZEEXPARAMS,
) -> LONG {
    FIXME!("(%p, %p, %p, %s, %p, %p, %p): stub.\n", lphLineApp, hInstance, lpfnCallback, debugstr_w(lpszFriendlyAppName), lpdwNumDevs, lpdwAPIVersion, lpLineInitializeExParams);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineMakeCallW(
    hLine: HLINE,
    lphCall: LPHCALL,
    lpszDestAddress: LPCWSTR,
    dwCountryCode: DWORD,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("(%p, %p, %s, %08lx, %p): stub.\n", hLine, lphCall, debugstr_w(lpszDestAddress), dwCountryCode, lpCallParams);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineMakeCallA(
    hLine: HLINE,
    lphCall: LPHCALL,
    lpszDestAddress: LPCSTR,
    dwCountryCode: DWORD,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("(%p, %p, %s, %08lx, %p): stub.\n", hLine, lphCall, lpszDestAddress, dwCountryCode, lpCallParams);
    LINEERR_OPERATIONFAILED
}

#[no_mangle]
pub unsafe extern "system" fn lineMonitorDigits(hCall: HCALL, dwDigitModes: DWORD) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hCall, dwDigitModes);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineMonitorMedia(hCall: HCALL, dwMediaModes: DWORD) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hCall, dwMediaModes);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineMonitorTones(
    hCall: HCALL,
    lpToneList: LPLINEMONITORTONE,
    dwNumEntries: DWORD,
) -> DWORD {
    FIXME!("(%p, %p, %08lx): stub.\n", hCall, lpToneList, dwNumEntries);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineNegotiateAPIVersion(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPILowVersion: DWORD,
    dwAPIHighVersion: DWORD,
    lpdwAPIVersion: LPDWORD,
    lpExtensionID: LPLINEEXTENSIONID,
) -> DWORD {
    static mut warn_once: i32 = 0;

    let fresh = warn_once;
    warn_once += 1;
    if fresh == 0 {
        FIXME!(
            "(%p, %ld, %ld, %ld, %p, %p): stub.\n",
            hLineApp,
            dwDeviceID,
            dwAPILowVersion,
            dwAPIHighVersion,
            lpdwAPIVersion,
            lpExtensionID
        );
    }
    *lpdwAPIVersion = dwAPIHighVersion;
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn lineNegotiateExtVersion(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    dwExtLowVersion: DWORD,
    dwExtHighVersion: DWORD,
    lpdwExtVersion: LPDWORD,
) -> DWORD {
    FIXME!("stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineOpenW(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    lphLine: LPHLINE,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    dwCallbackInstance: DWORD,
    dwPrivileges: DWORD,
    dwMediaModes: DWORD,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineOpenA(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    lphLine: LPHLINE,
    dwAPIVersion: DWORD,
    dwExtVersion: DWORD,
    dwCallbackInstance: DWORD,
    dwPrivileges: DWORD,
    dwMediaModes: DWORD,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineParkA(
    hCall: HCALL,
    dwParkMode: DWORD,
    lpszDirAddress: LPCSTR,
    lpNonDirAddress: LPVARSTRING,
) -> DWORD {
    FIXME!("(%p, %08lx, %s, %p): stub.\n", hCall, dwParkMode, lpszDirAddress, lpNonDirAddress);
    1
}

#[no_mangle]
pub unsafe extern "system" fn linePickupA(
    hLine: HLINE,
    dwAddressID: DWORD,
    lphCall: LPHCALL,
    lpszDestAddress: LPCSTR,
    lpszGroupID: LPCSTR,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %s, %s): stub.\n", hLine, dwAddressID, lphCall, lpszDestAddress, lpszGroupID);
    1
}

#[no_mangle]
pub unsafe extern "system" fn linePrepareAddToConferenceA(
    hConfCall: HCALL,
    lphConsultCall: LPHCALL,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("(%p, %p, %p): stub.\n", hConfCall, lphConsultCall, lpCallParams);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineRedirectA(
    hCall: HCALL,
    lpszDestAddress: LPCSTR,
    dwCountryCode: DWORD,
) -> DWORD {
    FIXME!(": stub.\n");
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineRegisterRequestRecipient(
    hLineApp: HLINEAPP,
    dwRegistrationInstance: DWORD,
    dwRequestMode: DWORD,
    dwEnable: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %08lx): stub.\n", hLineApp, dwRegistrationInstance, dwRequestMode, dwEnable);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineReleaseUserUserInfo(hCall: HCALL) -> DWORD {
    FIXME!("(%p): stub.\n", hCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineRemoveFromConference(hCall: HCALL) -> DWORD {
    FIXME!("(%p): stub.\n", hCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineRemoveProvider(
    dwPermanentProviderID: DWORD,
    hwndOwner: HWND,
) -> DWORD {
    FIXME!("(%08lx, %p): stub.\n", dwPermanentProviderID, hwndOwner);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineSecureCall(hCall: HCALL) -> DWORD {
    FIXME!("(%p): stub.\n", hCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineSendUserUserInfo(
    hCall: HCALL,
    lpsUserUserInfo: LPCSTR,
    dwSize: DWORD,
) -> DWORD {
    FIXME!("(%p, %s, %08lx): stub.\n", hCall, lpsUserUserInfo, dwSize);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineSetAppPriorityA(
    lpszAppFilename: LPCSTR,
    dwMediaMode: DWORD,
    lpExtensionID: LPLINEEXTENSIONID,
    dwRequestMode: DWORD,
    lpszExtensionName: LPCSTR,
    dwPriority: DWORD,
) -> DWORD {
    FIXME!("(%s, %08lx, %p, %08lx, %s, %08lx): stub.\n", lpszAppFilename, dwMediaMode, lpExtensionID, dwRequestMode, lpszExtensionName, dwPriority);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetAppSpecific(hCall: HCALL, dwAppSpecific: DWORD) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hCall, dwAppSpecific);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetCallParams(
    hCall: HCALL,
    dwBearerMode: DWORD,
    dwMinRate: DWORD,
    dwMaxRate: DWORD,
    lpDialParams: LPLINEDIALPARAMS,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %08lx, %p): stub.\n", hCall, dwBearerMode, dwMinRate, dwMaxRate, lpDialParams);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineSetCallPrivilege(
    hCall: HCALL,
    dwCallPrivilege: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hCall, dwCallPrivilege);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetCurrentLocation(
    hLineApp: HLINEAPP,
    dwLocation: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hLineApp, dwLocation);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetDevConfigA(
    dwDeviceID: DWORD,
    lpDeviceConfig: LPVOID,
    dwSize: DWORD,
    lpszDeviceClass: LPCSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %08lx, %s): stub.\n", dwDeviceID, lpDeviceConfig, dwSize, lpszDeviceClass);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetDevConfigW(
    dwDeviceID: DWORD,
    lpDeviceConfig: LPVOID,
    dwSize: DWORD,
    lpszDeviceClass: LPCWSTR,
) -> DWORD {
    FIXME!("(%08lx, %p, %08lx, %s): stub.\n", dwDeviceID, lpDeviceConfig, dwSize, debugstr_w(lpszDeviceClass));
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetMediaControl(
    hLine: HLINE,
    dwAddressID: DWORD,
    hCall: HCALL,
    dwSelect: DWORD,
    lpDigitList: LPLINEMEDIACONTROLDIGIT,
    dwDigitNumEntries: DWORD,
    lpMediaList: LPLINEMEDIACONTROLMEDIA,
    dwMediaNumEntries: DWORD,
    lpToneList: LPLINEMEDIACONTROLTONE,
    dwToneNumEntries: DWORD,
    lpCallStateList: LPLINEMEDIACONTROLCALLSTATE,
    dwCallStateNumEntries: DWORD,
) -> DWORD {
    FIXME!(": stub.\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetMediaMode(hCall: HCALL, dwMediaModes: DWORD) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hCall, dwMediaModes);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetNumRings(
    hLine: HLINE,
    dwAddressID: DWORD,
    dwNumRings: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx): stub.\n", hLine, dwAddressID, dwNumRings);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetStatusMessages(
    hLine: HLINE,
    dwLineStates: DWORD,
    dwAddressStates: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx): stub.\n", hLine, dwLineStates, dwAddressStates);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetTerminal(
    hLine: HLINE,
    dwAddressID: DWORD,
    hCall: HCALL,
    dwSelect: DWORD,
    dwTerminalModes: DWORD,
    dwTerminalID: DWORD,
    bEnable: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %08lx, %08lx, %08lx, %08lx): stub.\n", hLine, dwAddressID, hCall, dwSelect, dwTerminalModes, dwTerminalID, bEnable);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineSetTollListA(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    lpszAddressIn: LPCSTR,
    dwTollListOption: DWORD,
) -> DWORD {
    FIXME!("(%p, %08lx, %s, %08lx): stub.\n", hLineApp, dwDeviceID, lpszAddressIn, dwTollListOption);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSetupConferenceA(
    hCall: HCALL,
    hLine: HLINE,
    lphConfCall: LPHCALL,
    lphConsultCall: LPHCALL,
    dwNumParties: DWORD,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("(%p, %p, %p, %p, %08lx, %p): stub.\n", hCall, hLine, lphConfCall, lphConsultCall, dwNumParties, lpCallParams);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineSetupTransferA(
    hCall: HCALL,
    lphConsultCall: LPHCALL,
    lpCallParams: LPLINECALLPARAMS,
) -> DWORD {
    FIXME!("(%p, %p, %p): stub.\n", hCall, lphConsultCall, lpCallParams);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineShutdown(hLineApp: HLINEAPP) -> DWORD {
    FIXME!("(%p): stub.\n", hLineApp);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineSwapHold(hActiveCall: HCALL, hHeldCall: HCALL) -> DWORD {
    FIXME!("(active: %p, held: %p): stub.\n", hActiveCall, hHeldCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineTranslateAddressA(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    lpszAddressIn: LPCSTR,
    dwCard: DWORD,
    dwTranslateOptions: DWORD,
    lpTranslateOutput: LPLINETRANSLATEOUTPUT,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %s, %08lx, %08lx, %p): stub.\n", hLineApp, dwDeviceID, dwAPIVersion, lpszAddressIn, dwCard, dwTranslateOptions, lpTranslateOutput);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineTranslateAddressW(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    lpszAddressIn: LPCWSTR,
    dwCard: DWORD,
    dwTranslateOptions: DWORD,
    lpTranslateOutput: LPLINETRANSLATEOUTPUT,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %s, %08lx, %08lx, %p): stub.\n", hLineApp, dwDeviceID, dwAPIVersion, debugstr_w(lpszAddressIn), dwCard, dwTranslateOptions, lpTranslateOutput);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineTranslateDialogA(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    hwndOwner: HWND,
    lpszAddressIn: LPCSTR,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %p, %s): stub.\n", hLineApp, dwDeviceID, dwAPIVersion, hwndOwner, lpszAddressIn);
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineTranslateDialogW(
    hLineApp: HLINEAPP,
    dwDeviceID: DWORD,
    dwAPIVersion: DWORD,
    hwndOwner: HWND,
    lpszAddressIn: LPCWSTR,
) -> DWORD {
    FIXME!("(%p, %08lx, %08lx, %p, %s): stub.\n", hLineApp, dwDeviceID, dwAPIVersion, hwndOwner, debugstr_w(lpszAddressIn));
    0
}

#[no_mangle]
pub unsafe extern "system" fn lineUncompleteCall(hLine: HLINE, dwCompletionID: DWORD) -> DWORD {
    FIXME!("(%p, %08lx): stub.\n", hLine, dwCompletionID);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineUnhold(hCall: HCALL) -> DWORD {
    FIXME!("(%p): stub.\n", hCall);
    1
}

#[no_mangle]
pub unsafe extern "system" fn lineUnparkA(
    hLine: HLINE,
    dwAddressID: DWORD,
    lphCall: LPHCALL,
    lpszDestAddress: LPCSTR,
) -> DWORD {
    FIXME!("(%p, %08lx, %p, %s): stub.\n", hLine, dwAddressID, lphCall, lpszDestAddress);
    1
}
