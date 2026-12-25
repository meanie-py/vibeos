// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_08784EFC934C: [u16; 5] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_34988BF2BDA9: [u16; 17] = [
    0x0052u16, 0x0065, 0x0063, 0x006F, 0x006D, 0x006D, 0x0065, 0x006E, 0x0064, 0x0065,
    0x0064, 0x004C, 0x0065, 0x0076, 0x0065, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_4928BE03934B: [u16; 6] = [0x0046u16, 0x006C, 0x0061, 0x0067, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_5E7833CF4723: [u16; 5] = [0x0025u16, 0x0073, 0x0025, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_5FFE2A98CFCF: [u16; 5] = [0x0049u16, 0x0063, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_6AC123285056: [u16; 12] = [
    0x0044u16, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_776BCAFF8CA7: [u16; 13] = [
    0x0043u16, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x004C, 0x0065, 0x0076,
    0x0065, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_B0F5492EA924: [u16; 9] = [0x0049u16, 0x0045, 0x0048, 0x0061, 0x0072, 0x0064, 0x0065, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_B242AF06724D: [u16; 12] = [
    0x0044u16, 0x0069, 0x0073, 0x0070, 0x006C, 0x0061, 0x0079, 0x004E, 0x0061, 0x006D,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_CB768A7D53EB: [u16; 3] = [0x0025u16, 0x0058, 0x0000];
pub static RUSTCONV_WSTR_E8A4B2EE7EDE: [u16; 2] = [0x002Au16, 0x0000];
pub static RUSTCONV_WSTR_F49FA68EFDAB: [u16; 9] = [0x004Du16, 0x0069, 0x006E, 0x004C, 0x0065, 0x0076, 0x0065, 0x006C, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut wszZonesKey: [WCHAR; 67] = unsafe {
    ::core::mem::transmute::<
        [u8; 134],
        [WCHAR; 67],
    >(
        *b"S\0o\0f\0t\0w\0a\0r\0e\0\\\0M\0i\0c\0r\0o\0s\0o\0f\0t\0\\\0W\0i\0n\0d\0o\0w\0s\0\\\0C\0u\0r\0r\0e\0n\0t\0V\0e\0r\0s\0i\0o\0n\0\\\0I\0n\0t\0e\0r\0n\0e\0t\0 \0S\0e\0t\0t\0i\0n\0g\0s\0\\\0Z\0o\0n\0e\0s\0\\\0\0\0",
    )
};

static mut zone_map_keyW: [WCHAR; 68] = unsafe {
    ::core::mem::transmute::<
        [u8; 136],
        [WCHAR; 68],
    >(
        *b"S\0o\0f\0t\0w\0a\0r\0e\0\\\0M\0i\0c\0r\0o\0s\0o\0f\0t\0\\\0W\0i\0n\0d\0o\0w\0s\0\\\0C\0u\0r\0r\0e\0n\0t\0V\0e\0r\0s\0i\0o\0n\0\\\0I\0n\0t\0e\0r\0n\0e\0t\0 \0S\0e\0t\0t\0i\0n\0g\0s\0\\\0Z\0o\0n\0e\0M\0a\0p\0\0\0",
    )
};

static mut wszZoneMapDomainsKey: [WCHAR; 76] = unsafe {
    ::core::mem::transmute::<
        [u8; 152],
        [WCHAR; 76],
    >(
        *b"S\0o\0f\0t\0w\0a\0r\0e\0\\\0M\0i\0c\0r\0o\0s\0o\0f\0t\0\\\0W\0i\0n\0d\0o\0w\0s\0\\\0C\0u\0r\0r\0e\0n\0t\0V\0e\0r\0s\0i\0o\0n\0\\\0I\0n\0t\0e\0r\0n\0e\0t\0 \0S\0e\0t\0t\0i\0n\0g\0s\0\\\0Z\0o\0n\0e\0M\0a\0p\0\\\0D\0o\0m\0a\0i\0n\0s\0\0\0",
    )
};

// NO_SHLWAPI_REG: valueless define, no Rust declaration emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(urlmon)
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "urlmon";

#[repr(C)]
pub struct SecManagerImpl {
    pub IInternetSecurityManagerEx2_iface: IInternetSecurityManagerEx2,
    pub ref_: LONG,
    pub mgrsite: *mut IInternetSecurityMgrSite,
    pub custom_manager: *mut IInternetSecurityManager,
}
pub type PSecManagerImpl = *mut SecManagerImpl;

#[repr(C)]
pub struct ZoneMgrImpl {
    pub IInternetZoneManagerEx2_iface: IInternetZoneManagerEx2,
    pub ref_: LONG,
    pub zonemaps: *mut LPDWORD,
    pub zonemap_count: DWORD,
}
pub type PZoneMgrImpl = *mut ZoneMgrImpl;

#[allow(non_snake_case)]

pub const __WINE_DBCL_TRACE: __wine_debug_class = 3; // TRACE


unsafe extern "C" fn is_drive_path(path: *const WCHAR) -> BOOL {
    return (iswalpha(*path) != 0
        && *path.offset(1 as isize) as ::core::ffi::c_int == ':' as i32) as BOOL;
}

unsafe extern "C" fn is_hierarchical_scheme(mut type_0: URL_SCHEME) -> BOOL {
    return (type_0 as ::core::ffi::c_int == URL_SCHEME_HTTP
        || type_0 as ::core::ffi::c_int == URL_SCHEME_FTP
        || type_0 as ::core::ffi::c_int == URL_SCHEME_GOPHER
        || type_0 as ::core::ffi::c_int == URL_SCHEME_NNTP
        || type_0 as ::core::ffi::c_int == URL_SCHEME_TELNET
        || type_0 as ::core::ffi::c_int == URL_SCHEME_WAIS
        || type_0 as ::core::ffi::c_int == URL_SCHEME_FILE
        || type_0 as ::core::ffi::c_int == URL_SCHEME_HTTPS
        || type_0 as ::core::ffi::c_int == URL_SCHEME_RES) as BOOL;
}

unsafe extern "C" fn get_string_from_reg(
    mut hcu: HKEY,
    mut hklm: HKEY,
    mut name: LPCWSTR,
    mut out: LPWSTR,
    mut maxlen: DWORD,
) {
    let mut type_0: DWORD = REG_SZ as DWORD;
    let mut len: DWORD =
        (maxlen as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
    let mut res: DWORD = 0;
    res = RegQueryValueExW(
        hcu,
        name,
        ::core::ptr::null_mut::<DWORD>(),
        &raw mut type_0,
        out as LPBYTE,
        &raw mut len,
    ) as DWORD;
    if res != 0 && !hklm.is_null() {
        len = (maxlen as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as DWORD;
        type_0 = REG_SZ as DWORD;
        res = RegQueryValueExW(
            hklm,
            name,
            ::core::ptr::null_mut::<DWORD>(),
            &raw mut type_0,
            out as LPBYTE,
            &raw mut len,
        ) as DWORD;
    }
    if res != 0 {
        WINE_TRACE!("%s failed: %ld\n", debugstr_w(name as *const WCHAR), res);
        *out = '\0' as i32 as WCHAR;
    }
}

unsafe extern "C" fn get_dword_from_reg(
    mut hcu: HKEY,
    mut hklm: HKEY,
    mut name: LPCWSTR,
    mut out: LPDWORD,
) {
    let mut type_0: DWORD = REG_DWORD as DWORD;
    let mut len: DWORD = ::core::mem::size_of::<DWORD>() as DWORD;
    let mut res: DWORD = 0;
    res = RegQueryValueExW(
        hcu,
        name,
        ::core::ptr::null_mut::<DWORD>(),
        &raw mut type_0,
        out as LPBYTE,
        &raw mut len,
    ) as DWORD;
    if res != 0 && !hklm.is_null() {
        len = ::core::mem::size_of::<DWORD>() as DWORD;
        type_0 = REG_DWORD as DWORD;
        res = RegQueryValueExW(
            hklm,
            name,
            ::core::ptr::null_mut::<DWORD>(),
            &raw mut type_0,
            out as LPBYTE,
            &raw mut len,
        ) as DWORD;
    }
    if res != 0 {
        WINE_TRACE!("%s failed: %ld\n", debugstr_w(name as *const WCHAR), res);
        *out = 0 as DWORD;
    }
}

unsafe extern "C" fn get_zone_from_reg(schema: LPCWSTR, zone: *mut DWORD) -> HRESULT {
    let mut res: DWORD = 0;
    let mut size: DWORD = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    static wszZoneMapProtocolKey: [u16; 85] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074,
    0x0020, 0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x005C,
    0x005A, 0x006F, 0x006E, 0x0065, 0x004D, 0x0061, 0x0070, 0x005C, 0x0050, 0x0072,
    0x006F, 0x0074, 0x006F, 0x0063, 0x006F, 0x006C, 0x0044, 0x0065, 0x0066, 0x0061,
    0x0075, 0x006C, 0x0074, 0x0073, 0x0000,
];

    res = RegOpenKeyW(HKEY_CURRENT_USER as HKEY, core::ptr::addr_of!(wszZoneMapProtocolKey) as LPCWSTR, core::ptr::addr_of_mut!(hkey)) as DWORD;
    if res != ERROR_SUCCESS as DWORD {
        ERR!("Could not open key %s\n", debugstr_w(core::ptr::addr_of!(wszZoneMapProtocolKey) as *const u16));
        return E_UNEXPECTED as HRESULT;
    }

    size = core::mem::size_of::<DWORD>() as DWORD;
    res = RegQueryValueExW(hkey, schema, core::ptr::null_mut(), core::ptr::null_mut(), zone as PBYTE, core::ptr::addr_of_mut!(size)) as DWORD;
    RegCloseKey(hkey);
    if res == ERROR_SUCCESS as DWORD {
        return S_OK as HRESULT;
    }

    res = RegOpenKeyW(HKEY_LOCAL_MACHINE as HKEY, core::ptr::addr_of!(wszZoneMapProtocolKey) as LPCWSTR, core::ptr::addr_of_mut!(hkey)) as DWORD;
    if res != ERROR_SUCCESS as DWORD {
        ERR!("Could not open key %s\n", debugstr_w(core::ptr::addr_of!(wszZoneMapProtocolKey) as *const u16));
        return E_UNEXPECTED as HRESULT;
    }

    size = core::mem::size_of::<DWORD>() as DWORD;
    res = RegQueryValueExW(hkey, schema, core::ptr::null_mut(), core::ptr::null_mut(), zone as PBYTE, core::ptr::addr_of_mut!(size)) as DWORD;
    RegCloseKey(hkey);
    if res == ERROR_SUCCESS as DWORD {
        return S_OK as HRESULT;
    }

    *zone = 3 as DWORD;
    return S_OK as HRESULT;
}

unsafe extern "C" fn matches_domain_pattern(
    pattern: LPCWSTR,
    str: LPCWSTR,
    implicit_wildcard: BOOL,
    matched: *mut LPCWSTR,
) -> BOOL {
    let mut matches: BOOL = FALSE as BOOL;
    let pattern_len: DWORD = lstrlenW(pattern) as DWORD;
    let str_len: DWORD = lstrlenW(str) as DWORD;

    *matched = core::ptr::null();
    if str_len >= pattern_len {
        /* Check if there's an explicit wildcard in the pattern. */
        if *pattern.offset(0 as isize) as i32 == '*' as i32
            && *pattern.offset(1 as isize) as i32 == '.' as i32
        {
            if str_len >= pattern_len.wrapping_add(1 as DWORD)
                && wcsicmp(
                    str.offset(
                        str_len
                            .wrapping_sub(pattern_len)
                            .wrapping_add(1 as DWORD) as isize,
                    ),
                    pattern.offset(1 as isize),
                ) == 0
            {
                let mut ptr: *const WCHAR = str.offset(str_len as isize).offset(-(pattern_len as isize));
                while ptr > str {
                    if *ptr.offset(-(1 as isize)) as i32 == '.' as i32 {
                        break;
                    }
                    ptr = ptr.offset(-1);
                }
                if ptr == str || implicit_wildcard != 0 {
                    matches = TRUE as BOOL;
                    *matched = ptr as LPCWSTR;
                }
            }
        } else if implicit_wildcard != 0 && str_len > pattern_len {
            if *str.offset(
                str_len
                    .wrapping_sub(pattern_len)
                    .wrapping_sub(1 as DWORD) as isize,
            ) as i32 == '.' as i32
                && wcsicmp(
                    str.offset(str_len.wrapping_sub(pattern_len) as isize),
                    pattern,
                ) == 0
            {
                matches = TRUE as BOOL;
                *matched = str.offset(str_len.wrapping_sub(pattern_len) as isize);
            }
        } else {
            /* The pattern doesn't have an implicit wildcard, or an explicit wildcard,
             * so 'str' has to be an exact match to the 'pattern'.
             */
            if wcsicmp(str, pattern) == 0 {
                matches = TRUE as BOOL;
                *matched = str;
            }
        }
    }

    if matches != 0 {
        TRACE!("Found a match: matched=%s\n", debugstr_w(*matched));
    } else {
        TRACE!("No match found\n");
    }

    return matches;
}

unsafe extern "C" fn get_zone_for_scheme(key: HKEY, schema: LPCWSTR, zone: *mut DWORD) -> BOOL {
    let mut res: DWORD = 0;
    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut type_: DWORD = 0;

    /* See if the key contains a value for the scheme first. */
    res = RegQueryValueExW(
        key,
        schema,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_),
        zone as LPBYTE,
        core::ptr::addr_of_mut!(size),
    ) as DWORD;
    if res == ERROR_SUCCESS {
        if type_ == REG_DWORD {
            return (TRUE) as BOOL;
        }
        WARN!(
            "Unexpected value type %ld for value %s, expected REG_DWORD\n",
            type_,
            debugstr_w(schema)
        );
    }

    /* Try to get the zone for the wildcard scheme. */
    size = core::mem::size_of::<DWORD>() as DWORD;
    res = RegQueryValueExW(
        key,
        RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_),
        zone as LPBYTE,
        core::ptr::addr_of_mut!(size),
    ) as DWORD;
    if res != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }

    if type_ != REG_DWORD {
        WARN!(
            "Unexpected value type %ld for value %s, expected REG_DWORD\n",
            type_,
            debugstr_w(RUSTCONV_WSTR_E8A4B2EE7EDE.as_ptr())
        );
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn search_domain_for_zone(
    domains: HKEY,
    domain: LPCWSTR,
    domain_len: DWORD,
    schema: LPCWSTR,
    host: LPCWSTR,
    host_len: DWORD,
    zone: *mut DWORD,
) -> HRESULT {
    let mut found: BOOL = (FALSE) as BOOL;
    let mut domain_key: HKEY = core::ptr::null_mut();
    let mut res: DWORD;
    let mut matched: LPCWSTR = core::ptr::null();

    if host_len >= domain_len && matches_domain_pattern(domain, host, (TRUE) as BOOL, core::ptr::addr_of_mut!(matched)) != 0 {
        res = (RegOpenKeyW(domains, domain, core::ptr::addr_of_mut!(domain_key))) as DWORD;
        if res != ERROR_SUCCESS {
            ERR!("Failed to open domain key %s: %ld\n", debugstr_w(domain), res);
            return E_UNEXPECTED;
        }

        if matched == host {
            found = get_zone_for_scheme(domain_key, schema, zone);
        } else {
            let mut domain_offset: INT = 0;
            let mut subdomain_count: DWORD = 0;
            let mut subdomain_len: DWORD = 0;
            let mut check_domain: BOOL = (TRUE) as BOOL;

            find_domain_name(domain, domain_len, core::ptr::addr_of_mut!(domain_offset));

            res = (RegQueryInfoKeyW(
                domain_key,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(subdomain_count),
                core::ptr::addr_of_mut!(subdomain_len),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )) as DWORD;
            if res != ERROR_SUCCESS {
                ERR!("Unable to query info for key %s: %ld\n", debugstr_w(domain), res);
                RegCloseKey(domain_key);
                return E_UNEXPECTED;
            }

            if subdomain_count != 0 {
                let mut subdomain: *mut WCHAR = core::ptr::null_mut();
                let mut component: *mut WCHAR = core::ptr::null_mut();
                let mut i: DWORD;

                subdomain = malloc(
                    (subdomain_len.wrapping_add(1) as usize)
                        .wrapping_mul(core::mem::size_of::<WCHAR>()),
                ) as *mut WCHAR;
                if subdomain.is_null() {
                    RegCloseKey(domain_key);
                    return E_OUTOFMEMORY;
                }

                component = strndupW(
                    host,
                    (matched.offset_from(host) as i64 - 1 as i64) as i32,
                );
                if component.is_null() {
                    free((subdomain).cast());
                    RegCloseKey(domain_key);
                    return E_OUTOFMEMORY;
                }

                i = 0;
                while i < subdomain_count {
                    let mut len: DWORD = subdomain_len.wrapping_add(1);
                    let mut sub_matched: LPCWSTR = core::ptr::null();

                    res = (RegEnumKeyExW(
                        domain_key,
                        i,
                        subdomain,
                        core::ptr::addr_of_mut!(len),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    )) as DWORD;
                    if res != ERROR_SUCCESS {
                        free((component).cast());
                        free((subdomain).cast());
                        RegCloseKey(domain_key);
                        return E_UNEXPECTED;
                    }

                    if matches_domain_pattern(
                        subdomain as LPCWSTR,
                        component as LPCWSTR,
                        (FALSE) as BOOL,
                        core::ptr::addr_of_mut!(sub_matched),
                    ) != 0
                    {
                        let mut subdomain_key: HKEY = core::ptr::null_mut();

                        res = (RegOpenKeyW(domain_key, subdomain as LPCWSTR, core::ptr::addr_of_mut!(subdomain_key))) as DWORD;
                        if res != ERROR_SUCCESS {
                            ERR!(
                                "Unable to open subdomain key %s of %s: %ld\n",
                                debugstr_w(subdomain),
                                debugstr_w(domain),
                                res
                            );
                            free((component).cast());
                            free((subdomain).cast());
                            RegCloseKey(domain_key);
                            return E_UNEXPECTED;
                        }

                        found = get_zone_for_scheme(subdomain_key, schema, zone);
                        check_domain = (FALSE) as BOOL;
                        RegCloseKey(subdomain_key);
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                free((subdomain).cast());
                free((component).cast());
            }

            /* There's a chance that 0x686F7374 /* 'host' */ implicitly mapped into 'domain', in
             * which case we check to see if 'domain' contains zone information.
             *
             * This can only happen if 'domain' is its own domain name.
             *  Example:
             *      "google.com" (domain name = "google.com")
             *
             *  So if:
             *      host = "www.google.com"
             *
             *  Then host would map directly into the "google.com" domain key.
             *
             * If 'domain' has more than just its domain name, or it does not
             * have a domain name, then we don't perform the check. The reason
             * for this is that these domains don't allow implicit mappings.
             *  Example:
             *      domain = "org" (has no domain name)
             *      host   = "www.org"
             *
             *  The mapping would only happen if the "org" key had an explicit subkey
             *  called "www".
             */
            if check_domain != 0
                && domain_offset == 0
                && wcschr(
                    host,
                    (matched.offset_from(host) as i64 - 1 as i64) as WCHAR,
                )
                .is_null()
            {
                found = get_zone_for_scheme(domain_key, schema, zone);
            }
        }
        RegCloseKey(domain_key);
    }

    return if found != 0 { S_OK } else { S_FALSE };
}

unsafe extern "C" fn search_for_domain_mapping(domains: HKEY, schema: LPCWSTR, host: LPCWSTR, host_len: DWORD, zone: *mut DWORD) -> HRESULT {
    let mut domain: *mut WCHAR = core::ptr::null_mut();
    let mut domain_count: DWORD = core::mem::zeroed();
    let mut domain_len: DWORD = core::mem::zeroed();
    let mut i: DWORD;
    let mut res: DWORD;
    let mut hres: HRESULT = S_FALSE;

    res = RegQueryInfoKeyW(domains, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(domain_count), core::ptr::addr_of_mut!(domain_len),
                           core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) as DWORD;
    if res != ERROR_SUCCESS {
        WARN!("Failed to retrieve information about key\n");
        return E_UNEXPECTED;
    }

    if domain_count == 0 {
        return S_FALSE;
    }

    domain = malloc((domain_len.wrapping_add(1) as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if domain.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < domain_count {
        let mut len: DWORD = domain_len.wrapping_add(1);

        res = RegEnumKeyExW(domains, i, domain as LPWSTR, core::ptr::addr_of_mut!(len), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) as DWORD;
        if res != ERROR_SUCCESS {
            free(domain as *mut core::ffi::c_void);
            return E_UNEXPECTED;
        }

        hres = search_domain_for_zone(domains, domain as LPCWSTR, len, schema, host, host_len, zone);
        if (hres < 0) || hres == S_OK {
            break;
        }
        i = i.wrapping_add(1);
    }

    free(domain as *mut core::ffi::c_void);
    return hres;
}

unsafe extern "C" fn get_zone_from_domains(mut uri: *mut IUri, mut zone: *mut DWORD) -> HRESULT {
    let mut hres: HRESULT;
    let mut host: BSTR = core::mem::zeroed();
    let mut scheme: BSTR = core::mem::zeroed();
    let mut res: DWORD;
    let mut domains: HKEY = core::mem::zeroed();
    let mut scheme_type: DWORD = 0;
    hres = IUri_GetScheme(uri, core::ptr::addr_of_mut!(scheme_type));
    if hres < 0 {
        return hres;
    }

    /* Windows doesn't play nice with unknown scheme types when it tries
     * to check if a host name maps into any domains.
     */
    if scheme_type == (URL_SCHEME_UNKNOWN) as u32 {
        return S_FALSE;
    }

    hres = IUri_GetHost(uri, core::ptr::addr_of_mut!(host));
    if hres < 0 {
        return hres;
    }

    /* Known hierarchical scheme types must have a host. If they don't Windows
     * assigns URLZONE_INVALID to the zone.
     */
    if (scheme_type != (URL_SCHEME_UNKNOWN) as u32 && scheme_type != (URL_SCHEME_FILE) as u32)
        && is_hierarchical_scheme(scheme_type as URL_SCHEME) != 0
        && *host == 0
    {
        *zone = (URLZONE_INVALID) as u32;

        SysFreeString(host);

        /* The MapUrlToZone functions return S_OK when this condition occurs. */
        return S_OK;
    }

    hres = IUri_GetSchemeName(uri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 {
        SysFreeString(host);
        return hres;
    }

    /* First try CURRENT_USER. */
    res = RegOpenKeyW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(wszZoneMapDomainsKey) as LPCWSTR,
        core::ptr::addr_of_mut!(domains),
    ) as DWORD;
    if res == ERROR_SUCCESS {
        hres = search_for_domain_mapping(
            domains,
            scheme as LPCWSTR,
            host as LPCWSTR,
            SysStringLen(host) as DWORD,
            zone,
        );
        RegCloseKey(domains);
    } else {
        WARN!(
            "Failed to open HKCU's %s key\n",
            debugstr_w(core::ptr::addr_of!(wszZoneMapDomainsKey) as LPCWSTR)
        );
    }

    /* If that doesn't work try LOCAL_MACHINE. */
    if hres == S_FALSE {
        res = RegOpenKeyW(
            HKEY_LOCAL_MACHINE,
            core::ptr::addr_of!(wszZoneMapDomainsKey) as LPCWSTR,
            core::ptr::addr_of_mut!(domains),
        ) as DWORD;
        if res == ERROR_SUCCESS {
            hres = search_for_domain_mapping(
                domains,
                scheme as LPCWSTR,
                host as LPCWSTR,
                SysStringLen(host) as DWORD,
                zone,
            );
            RegCloseKey(domains);
        } else {
            WARN!(
                "Failed to open HKLM's %s key\n",
                debugstr_w(core::ptr::addr_of!(wszZoneMapDomainsKey) as LPCWSTR)
            );
        }
    }

    SysFreeString(host);
    SysFreeString(scheme);
    return hres;
}

unsafe extern "C" fn map_security_uri_to_zone(uri: *mut IUri, zone: *mut DWORD) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut scheme: BSTR = core::ptr::null_mut();

    *zone = (URLZONE_INVALID) as u32;

    hres = IUri_GetSchemeName(uri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 {
        return hres;
    }

    if wcsicmp(scheme as *const WCHAR, RUSTCONV_WSTR_08784EFC934C.as_ptr()) == 0 {
        let mut path: BSTR = core::ptr::null_mut();
        let mut ptr: *mut WCHAR = core::ptr::null_mut();
        let mut path_start: *mut WCHAR = core::ptr::null_mut();
        let mut root: [WCHAR; 20] = [0; 20];

        hres = IUri_GetPath(uri, core::ptr::addr_of_mut!(path));
        if hres < 0 {
            SysFreeString(scheme);
            return hres;
        }

        if *path == '/' as WCHAR
            && is_drive_path(path.add(1) as *const WCHAR) != 0
        {
            path_start = path.add(1) as *mut WCHAR;
        } else {
            path_start = path as *mut WCHAR;
        }

        ptr = wcschr(path_start, ':' as WCHAR) as *mut WCHAR;
        if !ptr.is_null()
            && ((ptr.offset_from(path_start) as isize + 1) as usize)
                < ARRAY_SIZE!(root) as usize
        {
            let mut type_0: UINT = 0;

            memcpy(
                root.as_mut_ptr() as *mut core::ffi::c_void,
                path_start as *const core::ffi::c_void,
                ((ptr.offset_from(path_start) as isize + 1) as usize)
                    * core::mem::size_of::<WCHAR>(),
            );
            root[(ptr.offset_from(path_start) as isize + 1) as usize] =
                0;

            type_0 = GetDriveTypeW(root.as_mut_ptr() as LPCWSTR);

            match type_0 {
                DRIVE_UNKNOWN | DRIVE_NO_ROOT_DIR => {}
                DRIVE_REMOVABLE
                | DRIVE_FIXED
                | DRIVE_CDROM
                | DRIVE_RAMDISK => {
                    *zone = (URLZONE_LOCAL_MACHINE) as u32;
                    hres = S_OK;
                }
                DRIVE_REMOTE => {
                    *zone = (URLZONE_INTERNET) as u32;
                    hres = S_OK;
                }
                _ => {
                    FIXME!("unsupported drive type %d\n", type_0);
                }
            }
        }
        SysFreeString(path);
    }

    if *zone == (URLZONE_INVALID) as u32 {
        hres = get_zone_from_domains(uri, zone);
        if hres == S_FALSE {
            hres = get_zone_from_reg(scheme as LPCWSTR, zone);
        }
    }

    SysFreeString(scheme);
    return hres;
}

unsafe extern "C" fn map_url_to_zone(url: LPCWSTR, zone: *mut DWORD, ret_url: *mut LPWSTR) -> HRESULT {
    let mut secur_uri: *mut IUri = core::ptr::null_mut();
    let mut secur_url: LPWSTR = core::ptr::null_mut();
    let mut hres: HRESULT;

    *zone = (URLZONE_INVALID) as u32;

    hres = CoInternetGetSecurityUrl(url, &mut secur_url, PSU_SECURITY_URL_ONLY, 0);
    if hres != S_OK {
        let size: DWORD = (lstrlenW(url) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;

        secur_url = CoTaskMemAlloc(size as SIZE_T) as LPWSTR;
        if secur_url.is_null() {
            return E_OUTOFMEMORY;
        }

        memcpy(
            secur_url as *mut core::ffi::c_void,
            url as *const core::ffi::c_void,
            size as usize,
        );
    }

    hres = CreateUri(
        secur_url as LPCWSTR,
        Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME as DWORD,
        0 as DWORD_PTR,
        &mut secur_uri,
    );
    if hres < 0 {
        CoTaskMemFree(secur_url as LPVOID);
        return hres;
    }

    hres = map_security_uri_to_zone(secur_uri, zone);
    IUri_Release(secur_uri);

    if hres < 0 || ret_url.is_null() {
        CoTaskMemFree(secur_url as LPVOID);
    } else {
        *ret_url = secur_url;
    }

    return hres;
}

unsafe extern "C" fn map_uri_to_zone(uri: *mut IUri, zone: *mut DWORD, ret_uri: *mut *mut IUri) -> HRESULT {
    let mut hres: HRESULT;
    let mut secur_uri: *mut IUri = core::ptr::null_mut();

    hres = CoInternetGetSecurityUrlEx(uri, &mut secur_uri, PSU_SECURITY_URL_ONLY, 0);
    if hres < 0 {
        return hres;
    }

    hres = map_security_uri_to_zone(secur_uri, zone);
    if hres < 0 || ret_uri.is_null() {
        IUri_Release(secur_uri);
    } else {
        *ret_uri = secur_uri;
    }

    return hres;
}

unsafe extern "C" fn open_zone_key(parent_key: HKEY, zone: DWORD, hkey: *mut HKEY) -> HRESULT {
    let mut key_name: [WCHAR; (unsafe { ARRAY_SIZE!(wszZonesKey) } + 12) as _] =
        [0; (unsafe { ARRAY_SIZE!(wszZonesKey) } + 12) as _];
    let mut res: DWORD = 0;

    wsprintfW(
        &raw mut key_name as LPWSTR,
        RUSTCONV_WSTR_5E7833CF4723.as_ptr() as LPCWSTR,
        &raw const wszZonesKey as *const WCHAR,
        zone,
    );

    res = RegOpenKeyW(
        parent_key,
        &raw mut key_name as *mut WCHAR as LPCWSTR,
        hkey as PHKEY,
    ) as DWORD;

    if res != ERROR_SUCCESS as DWORD {
        WARN!("RegOpenKey failed\n");
        return E_INVALIDARG as HRESULT;
    }

    return S_OK as HRESULT;
}

unsafe extern "C" fn get_action_policy(
    mut zone: DWORD,
    mut action: DWORD,
    mut policy: *mut BYTE,
    mut size: DWORD,
    mut zone_reg: URLZONEREG,
) -> HRESULT {
    let mut parent_key: HKEY = core::ptr::null_mut();
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut res: LONG = 0;
    let mut hres: HRESULT = 0;

    match action {
        URLACTION_SCRIPT_OVERRIDE_SAFETY | URLACTION_ACTIVEX_OVERRIDE_SCRIPT_SAFETY => {
            *(policy as *mut DWORD) = URLPOLICY_DISALLOW as DWORD;
            return S_OK;
        }
        _ => {}
    }

    match zone_reg {
        URLZONEREG_DEFAULT | URLZONEREG_HKCU => {
            parent_key = HKEY_CURRENT_USER;
        }
        URLZONEREG_HKLM => {
            parent_key = HKEY_LOCAL_MACHINE;
        }
        _ => {
            WARN!("Unknown URLZONEREG: %d\n", zone_reg);
            return E_FAIL;
        }
    }

    hres = open_zone_key(parent_key, zone, core::ptr::addr_of_mut!(hkey));
    if hres >= 0 {
        let mut action_str: [WCHAR; 16] = [0; 16];
        let mut len: DWORD = size;

        wsprintfW(
            core::ptr::addr_of_mut!(action_str) as LPWSTR,
            RUSTCONV_WSTR_CB768A7D53EB.as_ptr(),
            action,
        );

        res = RegQueryValueExW(
            hkey,
            core::ptr::addr_of_mut!(action_str) as LPCWSTR,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            policy as LPBYTE,
            core::ptr::addr_of_mut!(len),
        );
        if res == (ERROR_MORE_DATA as LONG) {
            hres = E_INVALIDARG;
        } else if res == (ERROR_FILE_NOT_FOUND as LONG) {
            hres = E_FAIL;
        } else if res != (ERROR_SUCCESS as LONG) {
            ERR!("RegQueryValue failed: %ld\n", res);
            hres = E_UNEXPECTED;
        }

        RegCloseKey(hkey);
    }

    if hres < 0 && zone_reg == URLZONEREG_DEFAULT {
        return get_action_policy(zone, action, policy, size, URLZONEREG_HKLM);
    }

    return hres;
}

unsafe extern "C" fn generate_security_id(uri: *mut IUri, secid: *mut BYTE, secid_len: *mut DWORD, zone: DWORD) -> HRESULT {
    let mut len: DWORD = 0;
    let mut hres: HRESULT = 0;
    let mut scheme_type: DWORD = 0;

    if zone == (URLZONE_INVALID) as u32 {
        return E_INVALIDARG;
    }

    hres = IUri_GetScheme(uri, &raw mut scheme_type);
    if hres < 0 {
        return hres;
    }

    /* Windows handles opaque URLs differently then hierarchical ones. */
    if is_hierarchical_scheme(scheme_type as URL_SCHEME) == 0 && scheme_type != (URL_SCHEME_WILDCARD) as u32 {
        let mut display_uri: BSTR = core::ptr::null_mut::<OLECHAR>();

        hres = IUri_GetDisplayUri(uri, &raw mut display_uri);
        if hres < 0 {
            return hres;
        }

        len = (WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            display_uri as LPCWSTR,
            -1,
            core::ptr::null_mut::<CHAR>(),
            0,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) - 1) as DWORD;

        if (len as usize).wrapping_add(core::mem::size_of::<DWORD>() as usize) > *secid_len as usize {
            SysFreeString(display_uri);
            return E_NOT_SUFFICIENT_BUFFER;
        }

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            display_uri as LPCWSTR,
            -1,
            secid as LPSTR,
            len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        SysFreeString(display_uri);

        *(secid.offset(len as isize) as *mut DWORD) = zone;
    } else {
        let mut host: BSTR = core::ptr::null_mut::<OLECHAR>();
        let mut scheme: BSTR = core::ptr::null_mut::<OLECHAR>();
        let mut host_len: DWORD = 0;
        let mut scheme_len: DWORD = 0;
        let mut ptr: *mut BYTE = core::ptr::null_mut::<BYTE>();

        hres = IUri_GetHost(uri, &raw mut host);
        if hres < 0 {
            return hres;
        }

        /* The host can't be empty for Wildcard URIs. */
        if scheme_type == (URL_SCHEME_WILDCARD) as u32 && *host == 0 {
            SysFreeString(host);
            return E_INVALIDARG;
        }

        hres = IUri_GetSchemeName(uri, &raw mut scheme);
        if hres < 0 {
            SysFreeString(host);
            return hres;
        }

        host_len = (WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            host as LPCWSTR,
            -1,
            core::ptr::null_mut::<CHAR>(),
            0,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) - 1) as DWORD;

        scheme_len = (WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            scheme as LPCWSTR,
            -1,
            core::ptr::null_mut::<CHAR>(),
            0,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        ) - 1) as DWORD;

        len = (host_len.wrapping_add(scheme_len) as usize)
            .wrapping_add(core::mem::size_of::<BYTE>() as usize) as DWORD;

        if (len as usize).wrapping_add(core::mem::size_of::<DWORD>() as usize) > *secid_len as usize {
            SysFreeString(host);
            SysFreeString(scheme);
            return E_NOT_SUFFICIENT_BUFFER;
        }

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            scheme as LPCWSTR,
            -1,
            secid as LPSTR,
            len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        SysFreeString(scheme);

        ptr = secid.offset(scheme_len as isize);
        *ptr = ':' as BYTE;
        ptr = ptr.offset(1);

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            host as LPCWSTR,
            -1,
            ptr as LPSTR,
            host_len as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        SysFreeString(host);

        ptr = ptr.offset(host_len as isize);

        *(ptr as *mut DWORD) = zone;
    }

    *secid_len = (len as usize).wrapping_add(core::mem::size_of::<DWORD>() as usize) as DWORD;

    return S_OK;
}

unsafe extern "C" fn get_security_id_for_url(
    url: LPCWSTR,
    secid: *mut BYTE,
    secid_len: *mut DWORD,
) -> HRESULT {
    let mut hres: HRESULT = 0;
    let mut zone: DWORD = URLZONE_INVALID as DWORD;
    let mut secur_url: LPWSTR = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();

    hres = map_url_to_zone(url, core::ptr::addr_of_mut!(zone), core::ptr::addr_of_mut!(secur_url));
    if hres < 0 as HRESULT {
        return if hres == 0x8004_1001u32 as HRESULT {
            E_INVALIDARG as HRESULT
        } else {
            hres
        };
    }

    hres = CreateUri(
        secur_url as LPCWSTR,
        Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME as DWORD,
        0 as DWORD_PTR,
        core::ptr::addr_of_mut!(uri),
    );
    CoTaskMemFree(secur_url as LPVOID);
    if hres < 0 as HRESULT {
        return hres;
    }

    hres = generate_security_id(uri, secid, secid_len, zone);
    IUri_Release(uri);

    return hres;
}

unsafe extern "C" fn get_security_id_for_uri(uri: *mut IUri, secid: *mut BYTE, secid_len: *mut DWORD) -> HRESULT {
    let mut hres: HRESULT;
    let mut secur_uri: *mut IUri = core::ptr::null_mut();
    let mut zone: DWORD = (URLZONE_INVALID) as DWORD;

    hres = map_uri_to_zone(uri, core::ptr::addr_of_mut!(zone), core::ptr::addr_of_mut!(secur_uri));
    if hres < (0 as HRESULT) {
        return hres;
    }

    hres = generate_security_id(secur_uri, secid, secid_len, zone);
    IUri_Release(secur_uri);

    return hres;
}

unsafe extern "C" fn impl_from_IInternetSecurityManagerEx2(iface: *mut IInternetSecurityManagerEx2) -> *mut SecManagerImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(SecManagerImpl, IInternetSecurityManagerEx2_iface)) as *mut SecManagerImpl;
}

unsafe extern "system" fn SecManagerImpl_QueryInterface(iface: *mut IInternetSecurityManagerEx2, riid: REFIID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);

    if ppvObject.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), riid) != 0 ||
       IsEqualIID!(core::ptr::addr_of!(IID_IInternetSecurityManager), riid) != 0 ||
       IsEqualIID!(core::ptr::addr_of!(IID_IInternetSecurityManagerEx), riid) != 0 ||
       IsEqualIID!(core::ptr::addr_of!(IID_IInternetSecurityManagerEx2), riid) != 0 {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        WARN!("not supported interface %s\n", debugstr_guid(riid));
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IInternetSecurityManagerEx2_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn SecManagerImpl_AddRef(iface: *mut IInternetSecurityManagerEx2) -> ULONG {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let refCount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    TRACE!("(%p) ref=%lu\n", This, refCount);

    return refCount;
}

unsafe extern "system" fn SecManagerImpl_Release(iface: *mut IInternetSecurityManagerEx2) -> ULONG {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let mut refCount: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    /* destroy the object if there are no more references on it */
    if refCount == 0 {
        if !(*This).mgrsite.is_null() {
            IInternetSecurityMgrSite_Release((*This).mgrsite);
        }
        if !(*This).custom_manager.is_null() {
            IInternetSecurityManager_Release((*This).custom_manager);
        }

        free(This as *mut core::ffi::c_void);

        URLMON_UnlockModule();
    }

    return refCount;
}

unsafe extern "system" fn SecManagerImpl_SetSecuritySite(
    iface: *mut IInternetSecurityManagerEx2,
    pSite: *mut IInternetSecurityMgrSite,
) -> HRESULT {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, pSite);

    if !(*This).mgrsite.is_null() {
        IInternetSecurityMgrSite_Release((*This).mgrsite);
    }

    if !(*This).custom_manager.is_null() {
        IInternetSecurityManager_Release((*This).custom_manager);
        (*This).custom_manager = core::ptr::null_mut();
    }

    (*This).mgrsite = pSite;

    if !pSite.is_null() {
        let mut servprov: *mut IServiceProvider = core::ptr::null_mut();
        let mut hres: HRESULT;

        IInternetSecurityMgrSite_AddRef(pSite);

        hres = IInternetSecurityMgrSite_QueryInterface(
            pSite,
            core::ptr::addr_of!(IID_IServiceProvider),
            core::ptr::addr_of_mut!(servprov) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            IServiceProvider_QueryService(
                servprov,
                core::ptr::addr_of!(SID_SInternetSecurityManager),
                core::ptr::addr_of!(IID_IInternetSecurityManager),
                core::ptr::addr_of_mut!((*This).custom_manager) as *mut *mut core::ffi::c_void,
            );
            IServiceProvider_Release(servprov);
        }
    }

    return S_OK;
}

unsafe extern "system" fn SecManagerImpl_GetSecuritySite(
    mut iface: *mut IInternetSecurityManagerEx2,
    mut ppSite: *mut *mut IInternetSecurityMgrSite,
) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, ppSite);
    if ppSite.is_null() {
        return E_INVALIDARG;
    }
    if !(*This).mgrsite.is_null() {
        IInternetSecurityMgrSite_AddRef((*This).mgrsite);
    }
    *ppSite = (*This).mgrsite;
    return S_OK;
}

unsafe extern "system" fn SecManagerImpl_MapUrlToZone(
    iface: *mut IInternetSecurityManagerEx2,
    pwszUrl: LPCWSTR,
    pdwZone: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let mut hres: HRESULT;

    TRACE!(
        "(%p)->(%s %p %08lx)\n",
        iface,
        debugstr_w(pwszUrl),
        pdwZone,
        dwFlags
    );

    if !(*This).custom_manager.is_null() {
        hres = IInternetSecurityManager_MapUrlToZone(
            (*This).custom_manager,
            pwszUrl,
            pdwZone,
            dwFlags,
        );
        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    if pwszUrl.is_null() {
        *pdwZone = URLZONE_INVALID as DWORD;
        return E_INVALIDARG;
    }

    if dwFlags != 0 {
        FIXME!("not supported flags: %08lx\n", dwFlags);
    }

    return map_url_to_zone(pwszUrl, pdwZone, core::ptr::null_mut::<LPWSTR>());
}

unsafe extern "system" fn SecManagerImpl_GetSecurityId(
    iface: *mut IInternetSecurityManagerEx2,
    pwszUrl: LPCWSTR,
    pbSecurityId: *mut BYTE,
    pcbSecurityId: *mut DWORD,
    dwReserved: DWORD_PTR,
) -> HRESULT {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);

    TRACE!(
        "(%p)->(%s %p %p %08Ix)\n",
        iface,
        debugstr_w(pwszUrl),
        pbSecurityId,
        pcbSecurityId,
        dwReserved
    );

    if !(*This).custom_manager.is_null() {
        let mut hres: HRESULT = 0;

        hres = IInternetSecurityManager_GetSecurityId(
            (*This).custom_manager,
            pwszUrl,
            pbSecurityId,
            pcbSecurityId,
            dwReserved,
        );
        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    if pwszUrl.is_null() || pbSecurityId.is_null() || pcbSecurityId.is_null() {
        return E_INVALIDARG;
    }

    if dwReserved != 0 {
        FIXME!("dwReserved is not supported\n");
    }

    return get_security_id_for_url(pwszUrl, pbSecurityId, pcbSecurityId);
}

unsafe extern "system" fn SecManagerImpl_ProcessUrlAction(
    iface: *mut IInternetSecurityManagerEx2,
    pwszUrl: LPCWSTR,
    dwAction: DWORD,
    pPolicy: *mut BYTE,
    cbPolicy: DWORD,
    pContext: *mut BYTE,
    cbContext: DWORD,
    dwFlags: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let mut zone: DWORD = 0;
    let mut policy: DWORD = 0;
    let mut hres: HRESULT;

    if !(*This).custom_manager.is_null() {
        hres = IInternetSecurityManager_ProcessUrlAction(
            (*This).custom_manager,
            pwszUrl,
            dwAction,
            pPolicy,
            cbPolicy,
            pContext,
            cbContext,
            dwFlags,
            dwReserved,
        );
        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    if dwFlags != 0 || dwReserved != 0 {
        FIXME!("Unsupported arguments\n");
    }

    if pwszUrl.is_null() {
        return E_INVALIDARG;
    }

    hres = map_url_to_zone(pwszUrl, core::ptr::addr_of_mut!(zone), core::ptr::null_mut());
    if hres < 0 {
        return hres;
    }

    hres = get_action_policy(
        zone,
        dwAction,
        core::ptr::addr_of_mut!(policy) as *mut BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
        URLZONEREG_DEFAULT,
    );
    if hres < 0 {
        return hres;
    }

    if cbPolicy as usize >= core::mem::size_of::<DWORD>() {
        *(pPolicy as *mut DWORD) = policy;
    }

    match GetUrlPolicyPermissions!(policy) {
        URLPOLICY_ALLOW | URLPOLICY_CHANNEL_SOFTDIST_PRECACHE => {
            return S_OK;
        }
        URLPOLICY_DISALLOW => {
            return S_FALSE;
        }
        URLPOLICY_QUERY => {
            FIXME!("URLPOLICY_QUERY not implemented\n");
            return E_FAIL;
        }
        _ => {
            FIXME!("Not implemented policy %lx\n", policy);
        }
    }

    return E_FAIL;
}

unsafe extern "system" fn SecManagerImpl_QueryCustomPolicy(iface: *mut IInternetSecurityManagerEx2, pwszUrl: LPCWSTR, guidKey: *const GUID, ppPolicy: *mut *mut BYTE, pcbPolicy: *mut DWORD, pContext: *mut BYTE, cbContext: DWORD, dwReserved: DWORD) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let mut hres: HRESULT;

    if !(*This).custom_manager.is_null() {
        hres = IInternetSecurityManager_QueryCustomPolicy((*This).custom_manager, pwszUrl, guidKey,
                ppPolicy, pcbPolicy, pContext, cbContext, dwReserved);
        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    WARN!("Unknown guidKey %s\n", debugstr_guid(guidKey));
    return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
}

unsafe extern "system" fn SecManagerImpl_SetZoneMapping(iface: *mut IInternetSecurityManagerEx2, dwZone: DWORD, pwszPattern: LPCWSTR, dwFlags: DWORD) -> HRESULT {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let mut hres: HRESULT = 0;

    if !(*This).custom_manager.is_null() {
        hres = IInternetSecurityManager_SetZoneMapping((*This).custom_manager, dwZone, pwszPattern, dwFlags);
        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn SecManagerImpl_GetZoneMappings(
    iface: *mut IInternetSecurityManagerEx2,
    dwZone: DWORD,
    ppenumString: *mut *mut IEnumString,
    dwFlags: DWORD,
) -> HRESULT {
    let This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    let mut hres: HRESULT;

    DPRINT1!(
        "SecManagerImpl_GetZoneMappings (%p)->(%08lx %p %08lx)\n",
        iface,
        dwZone,
        ppenumString,
        dwFlags
    );

    if !(*This).custom_manager.is_null() {
        hres = IInternetSecurityManager_GetZoneMappings(
            (*This).custom_manager,
            dwZone,
            ppenumString,
            dwFlags,
        );
        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    DPRINT1!("SecManagerImpl_GetZoneMappings Default action is not implemented\n");
    return E_NOTIMPL;
}

unsafe extern "system" fn SecManagerImpl_ProcessUrlActionEx(iface: *mut IInternetSecurityManagerEx2, pwszUrl: LPCWSTR, dwAction: DWORD, pPolicy: *mut BYTE, cbPolicy: DWORD, pContext: *mut BYTE, cbContext: DWORD, dwFlags: DWORD, dwReserved: DWORD, pdwOutFlags: *mut DWORD) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    WINE_FIXME!("(%p)->(%s %08lx %p %ld %p %ld %08lx %08lx %p) stub\n", This, debugstr_w(pwszUrl as *const WCHAR), dwAction, pPolicy, cbPolicy, pContext, cbContext, dwFlags, dwReserved, pdwOutFlags);
    return E_NOTIMPL;
}
unsafe extern "system" fn SecManagerImpl_MapUrlToZoneEx2(iface: *mut IInternetSecurityManagerEx2, pUri: *mut IUri, pdwZone: *mut DWORD, dwFlags: DWORD, ppwszMappedUrl: *mut LPWSTR, pdwOutFlags: *mut DWORD) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);

    if !(*This).custom_manager.is_null() {
        let mut hres: HRESULT;
        let mut sec_mgr2: *mut IInternetSecurityManagerEx2 = core::ptr::null_mut();

        hres = IInternetSecurityManager_QueryInterface(
            (*This).custom_manager,
            core::ptr::addr_of!(IID_IInternetSecurityManagerEx2),
            core::ptr::addr_of_mut!(sec_mgr2) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IInternetSecurityManagerEx2_MapUrlToZoneEx2(sec_mgr2, pUri, pdwZone, dwFlags, ppwszMappedUrl, pdwOutFlags);
            IInternetSecurityManagerEx2_Release(sec_mgr2);
        } else {
            let mut url: BSTR = core::ptr::null_mut();

            hres = IUri_GetDisplayUri(pUri, core::ptr::addr_of_mut!(url));
            if hres < 0 {
                return hres;
            }

            hres = IInternetSecurityManager_MapUrlToZone((*This).custom_manager, url as LPCWSTR, pdwZone, dwFlags);
            SysFreeString(url);
        }

        if hres != INET_E_DEFAULT_ACTION {
            return hres;
        }
    }

    if pdwZone.is_null() {
        return E_INVALIDARG;
    }

    if pUri.is_null() {
        *pdwZone = (URLZONE_INVALID) as u32;
        return E_INVALIDARG;
    }

    if dwFlags != 0 {
        FIXME!("Unsupported flags: %08lx\n", dwFlags);
    }

    return map_uri_to_zone(pUri, pdwZone, core::ptr::null_mut());
}

unsafe extern "system" fn SecManagerImpl_ProcessUrlActionEx2(
    mut iface: *mut IInternetSecurityManagerEx2,
    mut pUri: *mut IUri,
    mut dwAction: DWORD,
    mut pPolicy: *mut BYTE,
    mut cbPolicy: DWORD,
    mut pContext: *mut BYTE,
    mut cbContext: DWORD,
    mut dwFlags: DWORD,
    mut dwReserved: DWORD_PTR,
    mut pdwOutFlags: *mut DWORD,
) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    WINE_FIXME!("(%p)->(%p %08lx %p %ld %p %ld %08lx %08Ix %p) stub\n", This, pUri, dwAction, pPolicy, cbPolicy, pContext, cbContext, dwFlags, dwReserved, pdwOutFlags);
    return E_NOTIMPL;
}

unsafe extern "system" fn SecManagerImpl_GetSecurityIdEx2(iface: *mut IInternetSecurityManagerEx2, pUri: *mut IUri, pbSecurityId: *mut BYTE, pcbSecurityId: *mut DWORD, dwReserved: DWORD_PTR) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);

    if dwReserved != 0 {
        FIXME!("dwReserved is not supported yet\n");
    }

    if pUri.is_null() || pcbSecurityId.is_null() || pbSecurityId.is_null() {
        return E_INVALIDARG;
    }

    return get_security_id_for_uri(pUri, pbSecurityId, pcbSecurityId);
}

unsafe extern "system" fn SecManagerImpl_QueryCustomPolicyEx2(
    iface: *mut IInternetSecurityManagerEx2,
    pUri: *mut IUri,
    guidKey: *const GUID,
    ppPolicy: *mut *mut BYTE,
    pcbPolicy: *mut DWORD,
    pContext: *mut BYTE,
    cbContext: DWORD,
    dwReserved: DWORD_PTR,
) -> HRESULT {
    let mut This: *mut SecManagerImpl = impl_from_IInternetSecurityManagerEx2(iface);
    WINE_FIXME!("(%p)->(%p %s %p %p %p %ld %08Ix) stub\n", This, pUri, debugstr_guid(guidKey as *const _GUID), ppPolicy, pcbPolicy, pContext, cbContext, dwReserved);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn SecManagerImpl_Construct(pUnkOuter: *mut IUnknown, ppobj: *mut LPVOID) -> HRESULT {
    let mut This: *mut SecManagerImpl = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<SecManagerImpl>() as usize) as *mut SecManagerImpl;

    /* Initialize the virtual function table. */
    (*This).IInternetSecurityManagerEx2_iface.lpVtbl = core::ptr::addr_of!(VT_SecManagerImpl);

    (*This).ref_ = 1 as LONG;
    (*This).mgrsite = core::ptr::null_mut();
    (*This).custom_manager = core::ptr::null_mut();

    *ppobj = This as LPVOID;

    URLMON_LockModule();

    return S_OK;
}

unsafe extern "C" fn impl_from_IInternetZoneManagerEx2(
    mut iface: *mut IInternetZoneManagerEx2,
) -> *mut ZoneMgrImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(ZoneMgrImpl, IInternetZoneManagerEx2_iface),
    ) as *mut ZoneMgrImpl;
}

unsafe extern "C" fn build_zonemap_from_reg() -> LPDWORD {
    let mut name: [WCHAR; 32] = [0; 32];
    let mut hkey: HKEY = core::ptr::null_mut();
    let mut data: LPDWORD = core::ptr::null_mut();
    let mut allocated: DWORD = 6; /* space for the zonecount and Zone "0" up to Zone "4" */
    let mut used: DWORD = 0;
    let mut res: DWORD;
    let mut len: DWORD;

    res = RegOpenKeyW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(wszZonesKey) as LPCWSTR,
        core::ptr::addr_of_mut!(hkey),
    ) as DWORD;
    if res != 0 {
        return core::ptr::null_mut();
    }

    data = malloc(
        (allocated as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
    ) as LPDWORD;
    // if (!data) goto cleanup;  -> state 1
    // while (!res) { ... }      -> state 0
    // if (used) { ... return }  -> state 2
    let mut at: u8 = if data.is_null() { 1 } else { 0 };
    loop {
        match at {
            0 => {
                if res != 0 {
                    at = 2;
                    continue;
                }
                name[0] = 0 as WCHAR;
                len = ARRAY_SIZE!(name) as DWORD;
                res = RegEnumKeyExW(
                    hkey,
                    used,
                    core::ptr::addr_of_mut!(name) as LPWSTR,
                    core::ptr::addr_of_mut!(len),
                    core::ptr::null_mut::<DWORD>(),
                    core::ptr::null_mut::<WCHAR>(),
                    core::ptr::null_mut::<DWORD>(),
                    core::ptr::null_mut(),
                ) as DWORD;

                if res == 0 {
                    used = used.wrapping_add(1);
                    if used == allocated {
                        let mut new_data: LPDWORD = core::ptr::null_mut();
                        allocated = allocated.wrapping_mul(2);
                        new_data = realloc(
                            data as *mut core::ffi::c_void,
                            (allocated as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
                        ) as LPDWORD;
                        if new_data.is_null() {
                            at = 1;
                            continue;
                        }
                        data = new_data;
                    }
                    *data.add(used as usize) = wcstol(
                        core::ptr::addr_of_mut!(name) as *mut WCHAR,
                        core::ptr::null_mut::<*mut WCHAR>(),
                        10,
                    ) as DWORD;
                }
            }
            1 => {
                /* something failed */
                RegCloseKey(hkey);
                free(data as *mut core::ffi::c_void);
                return core::ptr::null_mut();
            }
            2 => {
                if used != 0 {
                    RegCloseKey(hkey);
                    *data.add(0) = used;
                    return data;
                }
                at = 1;
                continue;
            }
            _ => break,
        }
    }

    /* something failed */
    RegCloseKey(hkey);
    free(data as *mut core::ffi::c_void);
    core::ptr::null_mut()
}

unsafe extern "system" fn ZoneMgrImpl_QueryInterface(iface: *mut IInternetZoneManagerEx2, riid: *const IID, ppvObject: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);

    if This.is_null() || ppvObject.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IInternetZoneManager), riid) != 0 {
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IInternetZoneManagerEx), riid) != 0 {
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IInternetZoneManagerEx2), riid) != 0 {
    } else {
        *ppvObject = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    *ppvObject = iface as *mut core::ffi::c_void;
    IInternetZoneManagerEx2_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn ZoneMgrImpl_AddRef(mut iface: *mut IInternetZoneManagerEx2) -> ULONG {
    let mut This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut refCount: ULONG =
        InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
    WINE_TRACE!("(%p)->(ref before=%lu)\n", This, refCount.wrapping_sub(1 as ULONG));
    return refCount;
}

unsafe extern "system" fn ZoneMgrImpl_Release(iface: *mut IInternetZoneManagerEx2) -> ULONG {
    let This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut refCount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if refCount == 0 {
        while (*This).zonemap_count != 0 {
            (*This).zonemap_count = (*This).zonemap_count.wrapping_sub(1);
            free(*(*This).zonemaps.offset((*This).zonemap_count as isize) as *mut core::ffi::c_void);
        }
        free((*This).zonemaps as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
        URLMON_UnlockModule();
    }

    return refCount;
}

unsafe extern "system" fn ZoneMgrImpl_GetZoneAttributes(iface: *mut IInternetZoneManagerEx2, dwZone: DWORD, pZoneAttributes: *mut ZONEATTRIBUTES) -> HRESULT {
    let mut This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut hr: HRESULT;
    let mut hcu: HKEY = core::mem::zeroed();
    let mut hklm: HKEY = core::ptr::null_mut();

    if pZoneAttributes.is_null() {
        return E_INVALIDARG;
    }

    hr = open_zone_key(HKEY_CURRENT_USER, dwZone, core::ptr::addr_of_mut!(hcu));
    if hr < 0 {
        return S_OK; /* IE6 and older returned E_FAIL here */
    }

    hr = open_zone_key(HKEY_LOCAL_MACHINE, dwZone, core::ptr::addr_of_mut!(hklm));
    if hr < 0 {
        TRACE!("Zone %ld not in HKLM\n", dwZone);
    }

    get_string_from_reg(hcu, hklm, RUSTCONV_WSTR_B242AF06724D.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).szDisplayName) as LPWSTR, MAX_ZONE_PATH);
    get_string_from_reg(hcu, hklm, RUSTCONV_WSTR_6AC123285056.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).szDescription) as LPWSTR, MAX_ZONE_DESCRIPTION);
    get_string_from_reg(hcu, hklm, RUSTCONV_WSTR_5FFE2A98CFCF.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).szIconPath) as LPWSTR, MAX_ZONE_PATH);
    get_dword_from_reg(hcu, hklm, RUSTCONV_WSTR_F49FA68EFDAB.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).dwTemplateMinLevel));
    get_dword_from_reg(hcu, hklm, RUSTCONV_WSTR_776BCAFF8CA7.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).dwTemplateCurrentLevel));
    get_dword_from_reg(hcu, hklm, RUSTCONV_WSTR_34988BF2BDA9.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).dwTemplateRecommended));
    get_dword_from_reg(hcu, hklm, RUSTCONV_WSTR_4928BE03934B.as_ptr(), core::ptr::addr_of_mut!((*pZoneAttributes).dwFlags));

    RegCloseKey(hklm);
    RegCloseKey(hcu);
    return S_OK;
}

unsafe extern "system" fn ZoneMgrImpl_SetZoneAttributes(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    pZoneAttributes: *mut ZONEATTRIBUTES,
) -> HRESULT {
    let This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut hr: HRESULT;
    let mut hcu: HKEY = core::ptr::null_mut();

    if pZoneAttributes.is_null() {
        return E_INVALIDARG;
    }

    hr = open_zone_key(HKEY_CURRENT_USER, dwZone, core::ptr::addr_of_mut!(hcu));
    if hr < 0 {
        return S_OK; /* IE6 returned E_FAIL here */
    }

    /* cbSize is ignored */
    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_B242AF06724D.as_ptr(),
        0,
        REG_SZ,
        core::ptr::addr_of_mut!((*pZoneAttributes).szDisplayName) as *mut BYTE,
        ((lstrlenW(
            core::ptr::addr_of_mut!((*pZoneAttributes).szDisplayName) as LPCWSTR
        ) + 1) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD,
    );

    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_6AC123285056.as_ptr(),
        0,
        REG_SZ,
        core::ptr::addr_of_mut!((*pZoneAttributes).szDescription) as *mut BYTE,
        ((lstrlenW(
            core::ptr::addr_of_mut!((*pZoneAttributes).szDescription) as LPCWSTR
        ) + 1) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD,
    );

    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_5FFE2A98CFCF.as_ptr(),
        0,
        REG_SZ,
        core::ptr::addr_of_mut!((*pZoneAttributes).szIconPath) as *mut BYTE,
        ((lstrlenW(
            core::ptr::addr_of_mut!((*pZoneAttributes).szIconPath) as LPCWSTR
        ) + 1) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD,
    );

    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_F49FA68EFDAB.as_ptr(),
        0,
        REG_DWORD,
        core::ptr::addr_of_mut!((*pZoneAttributes).dwTemplateMinLevel) as *const BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
    );

    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_776BCAFF8CA7.as_ptr(),
        0,
        REG_DWORD,
        core::ptr::addr_of_mut!((*pZoneAttributes).dwTemplateCurrentLevel) as *const BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
    );

    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_34988BF2BDA9.as_ptr(),
        0,
        REG_DWORD,
        core::ptr::addr_of_mut!((*pZoneAttributes).dwTemplateRecommended) as *const BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
    );

    RegSetValueExW(
        hcu,
        RUSTCONV_WSTR_4928BE03934B.as_ptr(),
        0,
        REG_DWORD,
        core::ptr::addr_of_mut!((*pZoneAttributes).dwFlags) as *const BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
    );
    RegCloseKey(hcu);
    return S_OK;
}
unsafe extern "system" fn ZoneMgrImpl_GetZoneCustomPolicy(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    guidKey: REFGUID,
    ppPolicy: *mut *mut BYTE,
    pcbPolicy: *mut DWORD,
    ulrZoneReg: URLZONEREG,
) -> HRESULT {
    // FIXME("(%p)->(%08lx %s %p %p %08x) stub\n", iface, dwZone, debugstr_guid(guidKey), ppPolicy, pcbPolicy, ulrZoneReg);
    E_NOTIMPL
}
unsafe extern "system" fn ZoneMgrImpl_SetZoneCustomPolicy(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    guidKey: REFGUID,
    ppPolicy: *mut BYTE,
    cbPolicy: DWORD,
    ulrZoneReg: URLZONEREG,
) -> HRESULT {
    // FIXME("(%p)->(%08lx %s %p %08lx %08x) stub\n", iface, dwZone, debugstr_guid(guidKey), ppPolicy, cbPolicy, ulrZoneReg);
    E_NOTIMPL
}

unsafe extern "system" fn ZoneMgrImpl_GetZoneActionPolicy(iface: *mut IInternetZoneManagerEx2, dwZone: DWORD, dwAction: DWORD, pPolicy: *mut BYTE, cbPolicy: DWORD, urlZoneReg: URLZONEREG) -> HRESULT {
    if pPolicy.is_null() {
        return E_INVALIDARG;
    }

    return get_action_policy(dwZone, dwAction, pPolicy, cbPolicy, urlZoneReg);
}
unsafe extern "system" fn ZoneMgrImpl_SetZoneActionPolicy(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    dwAction: DWORD,
    pPolicy: *mut BYTE,
    cbPolicy: DWORD,
    urlZoneReg: URLZONEREG,
) -> HRESULT {
    // FIXME("(%p)->(%08lx %08lx %p %08lx %08x) stub\n", iface, dwZone, dwAction, pPolicy, cbPolicy, urlZoneReg);
    E_NOTIMPL
}
unsafe extern "system" fn ZoneMgrImpl_PromptAction(
    iface: *mut IInternetZoneManagerEx2,
    dwAction: DWORD,
    hwndParent: HWND,
    pwszUrl: LPCWSTR,
    pwszText: LPCWSTR,
    dwPromptFlags: DWORD,
) -> HRESULT {
    // FIXME("%p %08lx %p %s %s %08lx\n", iface, dwAction, hwndParent, debugstr_w(pwszUrl), debugstr_w(pwszText), dwPromptFlags );
    E_NOTIMPL
}
unsafe extern "system" fn ZoneMgrImpl_LogAction(
    iface: *mut IInternetZoneManagerEx2,
    dwAction: DWORD,
    pwszUrl: LPCWSTR,
    pwszText: LPCWSTR,
    dwLogFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%08lx %s %s %08lx) stub\n", iface, dwAction, debugstr_w(pwszUrl), debugstr_w(pwszText), dwLogFlags);
    E_NOTIMPL
}

unsafe extern "system" fn ZoneMgrImpl_CreateZoneEnumerator(
    iface: *mut IInternetZoneManagerEx2,
    pdwEnum: *mut DWORD,
    pdwCount: *mut DWORD,
    dwFlags: DWORD,
) -> HRESULT {
    let mut This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut new_maps: *mut LPDWORD = core::ptr::null_mut();
    let mut data: LPDWORD = core::ptr::null_mut();
    let mut new_map_count: DWORD = 0;
    let mut i: DWORD = 0;

    if pdwEnum.is_null() || pdwCount.is_null() || dwFlags != 0 {
        return E_INVALIDARG;
    }

    data = build_zonemap_from_reg();

    if data.is_null() {
        return E_FAIL;
    }

    i = 0;
    while i < (*This).zonemap_count {
        if !(*This).zonemaps.is_null() && (*(*This).zonemaps.offset(i as isize)).is_null() {
            *(*This).zonemaps.offset(i as isize) = data;
            *pdwEnum = i;
            *pdwCount = *data.offset(0 as isize);
            return S_OK;
        }
        i += 1;
    }

    /* try to double the number of pointers in the array */
    new_map_count = if !(*This).zonemaps.is_null() {
        (*This).zonemap_count.wrapping_mul(2)
    } else {
        2
    };
    new_maps = _recalloc(
        (*This).zonemaps as *mut core::ffi::c_void,
        new_map_count as usize,
        core::mem::size_of::<*mut DWORD>(),
    ) as *mut LPDWORD;
    if new_maps.is_null() {
        free(data as *mut core::ffi::c_void);
        return E_FAIL;
    }
    (*This).zonemaps = new_maps;
    (*This).zonemap_count = new_map_count;
    *(*This).zonemaps.offset(i as isize) = data;
    *pdwEnum = i;
    *pdwCount = *data.offset(0 as isize);
    return S_OK;
}

unsafe extern "system" fn ZoneMgrImpl_GetZoneAt(
    mut iface: *mut IInternetZoneManagerEx2,
    mut dwEnum: DWORD,
    mut dwIndex: DWORD,
    mut pdwZone: *mut DWORD,
) -> HRESULT {
    let mut This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut data: LPDWORD = core::ptr::null_mut();

    /* make sure, that dwEnum and dwIndex are in the valid range */
    if dwEnum < (*This).zonemap_count {
        data = *(*This).zonemaps.offset(dwEnum as isize);
        if !data.is_null() {
            if dwIndex < *data.offset(0 as isize) {
                *pdwZone = *data.offset(dwIndex.wrapping_add(1) as isize);
                return S_OK;
            }
        }
    }
    return E_INVALIDARG;
}

unsafe extern "system" fn ZoneMgrImpl_DestroyZoneEnumerator(iface: *mut IInternetZoneManagerEx2, dwEnum: DWORD) -> HRESULT {
    let mut This: *mut ZoneMgrImpl = impl_from_IInternetZoneManagerEx2(iface);
    let mut data: LPDWORD;

    /* make sure, that dwEnum is valid */
    if dwEnum < (*This).zonemap_count {
        data = *(*This).zonemaps.add(dwEnum as usize);
        if !data.is_null() {
            *(*This).zonemaps.add(dwEnum as usize) = core::ptr::null_mut();
            free(data as *mut core::ffi::c_void);
            return S_OK;
        }
    }
    return E_INVALIDARG;
}
unsafe extern "system" fn ZoneMgrImpl_CopyTemplatePoliciesToZone(
    iface: *mut IInternetZoneManagerEx2,
    dwTemplate: DWORD,
    dwZone: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%08lx %08lx %08lx) stub\n", iface, dwTemplate, dwZone, dwReserved);
    E_NOTIMPL
}

unsafe extern "system" fn ZoneMgrImpl_GetZoneActionPolicyEx(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    dwAction: DWORD,
    pPolicy: *mut BYTE,
    cbPolicy: DWORD,
    urlZoneReg: URLZONEREG,
    dwFlags: DWORD,
) -> HRESULT {
    if pPolicy.is_null() {
        return E_INVALIDARG;
    }

    if dwFlags != 0 {
        FIXME!("dwFlags 0x%lx ignored\n", dwFlags);
    }

    return get_action_policy(dwZone, dwAction, pPolicy, cbPolicy, urlZoneReg);
}
unsafe extern "system" fn ZoneMgrImpl_SetZoneActionPolicyEx(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    dwAction: DWORD,
    pPolicy: *mut BYTE,
    cbPolicy: DWORD,
    urlZoneReg: URLZONEREG,
    dwFlags: DWORD,
) -> HRESULT {
    // FIXME("(%p)->(%ld, 0x%lx, %p, %ld, %d, 0x%lx) stub\n", iface, dwZone, dwAction, pPolicy, cbPolicy, urlZoneReg, dwFlags);
    E_NOTIMPL
}

unsafe extern "system" fn ZoneMgrImpl_GetZoneAttributesEx(
    iface: *mut IInternetZoneManagerEx2,
    dwZone: DWORD,
    pZoneAttributes: *mut ZONEATTRIBUTES,
    dwFlags: DWORD,
) -> HRESULT {
    TRACE!("(%p)->(%ld, %p, 0x%lx)\n", iface, dwZone, pZoneAttributes, dwFlags);
    if dwFlags != 0 {
        FIXME!("dwFlags 0x%lx ignored\n", dwFlags);
    }
    return IInternetZoneManagerEx2_GetZoneAttributes(iface, dwZone, pZoneAttributes);
}

unsafe extern "system" fn ZoneMgrImpl_GetZoneSecurityState(
    iface: *mut IInternetZoneManagerEx2,
    dwZoneIndex: DWORD,
    fRespectPolicy: BOOL,
    pdwState: LPDWORD,
    pfPolicyEncountered: *mut BOOL,
) -> HRESULT {
    WINE_FIXME!("(%p)->(%ld, %d, %p, %p) stub\n", iface, dwZoneIndex, fRespectPolicy, pdwState, pfPolicyEncountered);

    *pdwState = SECURITY_IE_STATE_GREEN;

    if !pfPolicyEncountered.is_null() {
        *pfPolicyEncountered = (FALSE as i32);
    }

    return S_OK;
}

unsafe extern "system" fn ZoneMgrImpl_GetIESecurityState(iface: *mut IInternetZoneManagerEx2, fRespectPolicy: BOOL, pdwState: LPDWORD, pfPolicyEncountered: *mut BOOL, fNoCache: BOOL) -> HRESULT {
    *pdwState = SECURITY_IE_STATE_GREEN;

    if !pfPolicyEncountered.is_null() {
        *pfPolicyEncountered = (FALSE as i32);
    }

    return S_OK;
}
unsafe extern "system" fn ZoneMgrImpl_FixInsecureSettings(
    iface: *mut IInternetZoneManagerEx2,
) -> HRESULT {
    // FIXME("(%p) stub\n", iface);
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn ZoneMgrImpl_Construct(pUnkOuter: *mut IUnknown, ppobj: *mut LPVOID) -> HRESULT {
    let ret: *mut ZoneMgrImpl = calloc(1, (core::mem::size_of::<ZoneMgrImpl>()) as _) as *mut ZoneMgrImpl;

    (*ret).IInternetZoneManagerEx2_iface.lpVtbl = core::ptr::addr_of!(ZoneMgrImplVtbl);
    (*ret).ref_ = 1;
    *ppobj = core::ptr::addr_of_mut!((*ret).IInternetZoneManagerEx2_iface) as LPVOID;

    URLMON_LockModule();

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetCreateSecurityManager(
    pSP: *mut IServiceProvider,
    ppSM: *mut *mut IInternetSecurityManager,
    dwReserved: DWORD,
) -> HRESULT {
    if !pSP.is_null() {
        FIXME!("pSP not supported\n");
    }

    return SecManagerImpl_Construct(core::ptr::null_mut(), ppSM as *mut LPVOID);
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetCreateZoneManager(
    mut pSP: *mut IServiceProvider,
    mut ppZM: *mut *mut IInternetZoneManager,
    mut dwReserved: DWORD,
) -> HRESULT {
    WINE_TRACE!("(%p %p %lx)\n", pSP, ppZM, dwReserved);
    return ZoneMgrImpl_Construct(::core::ptr::null_mut::<IUnknown>(), ppZM as *mut LPVOID);
}

unsafe extern "C" fn parse_security_url(mut url: *const WCHAR, action: PSUACTION, result: *mut *mut WCHAR) -> HRESULT {
    let mut protocol_info: *mut IInternetProtocolInfo = core::ptr::null_mut();
    let mut tmp: *mut WCHAR;
    let mut new_url: *mut WCHAR = core::ptr::null_mut();
    let mut alloc_url: *mut WCHAR = core::ptr::null_mut();
    let mut size: DWORD;
    let mut new_size: DWORD;
    let mut hres: HRESULT = S_OK;
    let mut parse_hres: HRESULT = 0;

    while 1 != 0 {
        protocol_info = get_protocol_info(url);
        if protocol_info.is_null() {
            break;
        }

        size = (lstrlenW(url) + 1) as DWORD;
        new_url = CoTaskMemAlloc(((size as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
        if new_url.is_null() {
            hres = E_OUTOFMEMORY;
            break;
        }

        new_size = 0;
        parse_hres = IInternetProtocolInfo_ParseUrl(
            protocol_info,
            url,
            PARSE_SECURITY_URL,
            0,
            new_url,
            size,
            core::ptr::addr_of_mut!(new_size),
            0,
        );
        if parse_hres == S_FALSE {
            if new_size == 0 {
                hres = E_UNEXPECTED;
                break;
            }

            tmp = CoTaskMemRealloc(new_url as *mut core::ffi::c_void, ((new_size as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
            if tmp.is_null() {
                hres = E_OUTOFMEMORY;
                break;
            }
            new_url = tmp;
            parse_hres = IInternetProtocolInfo_ParseUrl(
                protocol_info,
                url,
                PARSE_SECURITY_URL,
                0,
                new_url,
                new_size,
                core::ptr::addr_of_mut!(new_size),
                0,
            );
            if parse_hres == S_FALSE {
                hres = E_FAIL;
                break;
            }
        }

        if parse_hres != S_OK || wcscmp(url as *const WCHAR, new_url as *const WCHAR) == 0 {
            break;
        }

        CoTaskMemFree(alloc_url as *mut core::ffi::c_void);
        alloc_url = new_url;
        url = alloc_url as *const WCHAR;
        new_url = core::ptr::null_mut();
    }

    CoTaskMemFree(new_url as *mut core::ffi::c_void);

    if hres != S_OK {
        WARN!("failed: %08lx\n", hres);
        CoTaskMemFree(alloc_url as *mut core::ffi::c_void);
        return hres;
    }

    if action == PSU_DEFAULT && {
        protocol_info = get_protocol_info(url);
        !protocol_info.is_null()
    } {
        size = (lstrlenW(url) + 1) as DWORD;
        new_url = CoTaskMemAlloc(((size as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
        if !new_url.is_null() {
            new_size = 0;
            parse_hres = IInternetProtocolInfo_ParseUrl(
                protocol_info,
                url,
                PARSE_SECURITY_DOMAIN,
                0,
                new_url,
                size,
                core::ptr::addr_of_mut!(new_size),
                0,
            );
            if parse_hres == S_FALSE {
                if new_size != 0 {
                    tmp = CoTaskMemRealloc(new_url as *mut core::ffi::c_void, ((new_size as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
                    if !tmp.is_null() {
                        new_url = tmp;
                        parse_hres = IInternetProtocolInfo_ParseUrl(
                            protocol_info,
                            url,
                            PARSE_SECURITY_DOMAIN,
                            0,
                            new_url,
                            new_size,
                            core::ptr::addr_of_mut!(new_size),
                            0,
                        );
                        if parse_hres == S_FALSE {
                            hres = E_FAIL;
                        }
                    } else {
                        hres = E_OUTOFMEMORY;
                    }
                } else {
                    hres = E_UNEXPECTED;
                }
            }

            if hres == S_OK && parse_hres == S_OK {
                CoTaskMemFree(alloc_url as *mut core::ffi::c_void);
                alloc_url = new_url;
                url = alloc_url as *const WCHAR;
                new_url = core::ptr::null_mut();
            }

            CoTaskMemFree(new_url as *mut core::ffi::c_void);
        } else {
            hres = E_OUTOFMEMORY;
        }
        IInternetProtocolInfo_Release(protocol_info);
    }

    if hres < 0 {
        WARN!("failed %08lx\n", hres);
        CoTaskMemFree(alloc_url as *mut core::ffi::c_void);
        return hres;
    }

    if alloc_url.is_null() {
        size = (lstrlenW(url) + 1) as DWORD;
        alloc_url = CoTaskMemAlloc(((size as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as *mut WCHAR;
        if alloc_url.is_null() {
            return E_OUTOFMEMORY;
        }
        memcpy(
            alloc_url as *mut core::ffi::c_void,
            url as *const core::ffi::c_void,
            (size as usize) * core::mem::size_of::<WCHAR>(),
        );
    }

    *result = alloc_url;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetGetSecurityUrl(
    pwzUrl: LPCWSTR,
    ppwzSecUrl: *mut LPWSTR,
    psuAction: PSUACTION,
    dwReserved: DWORD,
) -> HRESULT {
    let mut secure_url: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!(
        "(%p,%p,%u,%lu)\n",
        pwzUrl,
        ppwzSecUrl,
        psuAction as u32,
        dwReserved
    );

    hres = parse_security_url(pwzUrl, psuAction, core::ptr::addr_of_mut!(secure_url));
    if hres < 0 {
        return hres;
    }

    if psuAction as u32 != PSU_SECURITY_URL_ONLY {
        let mut parsed_url: PARSEDURLW = tagPARSEDURLW {
            cbSize: core::mem::size_of::<PARSEDURLW>() as DWORD,
            pszProtocol: core::ptr::null(),
            cchProtocol: 0,
            pszSuffix: core::ptr::null(),
            cchSuffix: 0,
            nScheme: 0,
        };
        let mut size: DWORD;

        /* FIXME: Use helpers from uri.c */
        if ParseURLW(secure_url as LPCWSTR, core::ptr::addr_of_mut!(parsed_url))
            >= 0
        {
            let mut new_url: *mut WCHAR = core::ptr::null_mut();

            match (parsed_url.nScheme) as i32 {
                URL_SCHEME_FTP | URL_SCHEME_HTTP | URL_SCHEME_HTTPS => {
                    size = (lstrlenW(secure_url as LPCWSTR)
                        + 1) as DWORD;
                    new_url = CoTaskMemAlloc(
                        (size as SIZE_T).wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                    ) as *mut WCHAR;
                    if !new_url.is_null() {
                        hres = UrlGetPartW(
                            secure_url as LPCWSTR,
                            new_url as LPWSTR,
                            core::ptr::addr_of_mut!(size),
                            URL_PART_HOSTNAME,
                            URL_PARTFLAG_KEEPSCHEME,
                        );
                    } else {
                        hres = E_OUTOFMEMORY;
                    }
                    CoTaskMemFree(secure_url as LPVOID);
                    if hres != S_OK {
                        WARN!("UrlGetPart failed: %08lx\n", hres);
                        CoTaskMemFree(new_url as LPVOID);
                        return if hres < 0 {
                            hres
                        } else {
                            E_FAIL
                        };
                    }
                    secure_url = new_url;
                }
                _ => {}
            }
        }
    }

    *ppwzSecUrl = secure_url as LPWSTR;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetGetSecurityUrlEx(
    pUri: *mut IUri,
    ppSecUri: *mut *mut IUri,
    psuAction: PSUACTION,
    dwReserved: DWORD_PTR,
) -> HRESULT {
    let mut scheme_type: DWORD = 0;
    let mut secure_uri: BSTR = core::ptr::null_mut();
    let mut ret_url: *mut WCHAR = core::ptr::null_mut();
    let mut hres: HRESULT;

    if pUri.is_null() || ppSecUri.is_null() {
        return E_INVALIDARG;
    }

    hres = IUri_GetDisplayUri(pUri, core::ptr::addr_of_mut!(secure_uri));
    if (hres) < 0 {
        return hres;
    }

    hres = parse_security_url(
        secure_uri as *const WCHAR,
        psuAction,
        core::ptr::addr_of_mut!(ret_url),
    );
    SysFreeString(secure_uri);
    if (hres) < 0 {
        return hres;
    }

    /* File URIs have to hierarchical. */
    hres = IUri_GetScheme(pUri, core::ptr::addr_of_mut!(scheme_type));
    if ((hres) >= 0) && scheme_type == (URL_SCHEME_FILE) as u32 {
        let mut tmp: *const WCHAR = ret_url;

        /* Check and see if a "//" is after the scheme name. */
        tmp = tmp.add(ARRAY_SIZE!(RUSTCONV_WSTR_08784EFC934C) as usize);
        if *tmp != '/' as u16 || *tmp.add(1) != '/' as u16 {
            hres = E_INVALIDARG;
        }
    }

    if (hres) >= 0 {
        hres = CreateUri(
            ret_url as LPCWSTR,
            // The translation wrote `1` (Uri_CREATE_ALLOW_RELATIVE) under this name: a relative
            // URL then came back without the "*:" wildcard scheme (sec_mgr winetest, test 0).
            Uri_CREATE_ALLOW_IMPLICIT_WILDCARD_SCHEME as DWORD,
            0,
            ppSecUri,
        );
    }
    CoTaskMemFree(ret_url as LPVOID);
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn CompareSecurityIds(
    secid1: *mut BYTE,
    size1: DWORD,
    secid2: *mut BYTE,
    size2: DWORD,
    reserved: DWORD,
) -> HRESULT {
    // FIXME("(%p %ld %p %ld %lx)\n", secid1, size1, secid2, size2, reserved);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "system" fn IsInternetESCEnabledLocal() -> BOOL {
    static mut esc_initialized: BOOL = 0;
    static mut esc_enabled: BOOL = 0;
    WINE_TRACE!("()\n");
    if esc_initialized == 0 {
        let mut type_: DWORD = 0;
        let mut size: DWORD = 0;
        let mut val: DWORD = 0;
        let mut zone_map: HKEY = core::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            &raw const zone_map_keyW as LPCWSTR,
            0,
            KEY_QUERY_VALUE,
            &raw mut zone_map,
        ) == ERROR_SUCCESS as LSTATUS
        {
            size = core::mem::size_of::<DWORD>() as DWORD;
            if RegQueryValueExW(
                zone_map,
                RUSTCONV_WSTR_B0F5492EA924.as_ptr() as LPCWSTR,
                core::ptr::null_mut::<DWORD>(),
                &raw mut type_,
                &raw mut val as LPBYTE,
                &raw mut size,
            ) == ERROR_SUCCESS as LSTATUS
            {
                esc_enabled = (type_ == REG_DWORD as DWORD
                    && val != 0 as DWORD)
                    as core::ffi::c_int as BOOL;
            }
            RegCloseKey(zone_map);
        }
        esc_initialized = TRUE as BOOL;
    }
    return esc_enabled;
}

// COM vtable tables — generated from sec_mgr.c by vtbl_gen.py
/// sec_mgr.c:1186 `static const IInternetSecurityManagerEx2Vtbl VT_SecManagerImpl`  (slot order: com-sys/bindgen_i386.rs)
pub static VT_SecManagerImpl: IInternetSecurityManagerEx2Vtbl = IInternetSecurityManagerEx2Vtbl {
    QueryInterface: Some(SecManagerImpl_QueryInterface),
    AddRef: Some(SecManagerImpl_AddRef),
    Release: Some(SecManagerImpl_Release),
    SetSecuritySite: Some(SecManagerImpl_SetSecuritySite),
    GetSecuritySite: Some(SecManagerImpl_GetSecuritySite),
    MapUrlToZone: Some(SecManagerImpl_MapUrlToZone),
    GetSecurityId: Some(SecManagerImpl_GetSecurityId),
    ProcessUrlAction: Some(SecManagerImpl_ProcessUrlAction),
    QueryCustomPolicy: Some(SecManagerImpl_QueryCustomPolicy),
    SetZoneMapping: Some(SecManagerImpl_SetZoneMapping),
    GetZoneMappings: Some(SecManagerImpl_GetZoneMappings),
    ProcessUrlActionEx: Some(SecManagerImpl_ProcessUrlActionEx),
    MapUrlToZoneEx2: Some(SecManagerImpl_MapUrlToZoneEx2),
    ProcessUrlActionEx2: Some(SecManagerImpl_ProcessUrlActionEx2),
    GetSecurityIdEx2: Some(SecManagerImpl_GetSecurityIdEx2),
    QueryCustomPolicyEx2: Some(SecManagerImpl_QueryCustomPolicyEx2),
};

/// sec_mgr.c:1754 `static const IInternetZoneManagerEx2Vtbl ZoneMgrImplVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static ZoneMgrImplVtbl: IInternetZoneManagerEx2Vtbl = IInternetZoneManagerEx2Vtbl {
    QueryInterface: Some(ZoneMgrImpl_QueryInterface),
    AddRef: Some(ZoneMgrImpl_AddRef),
    Release: Some(ZoneMgrImpl_Release),
    GetZoneAttributes: Some(ZoneMgrImpl_GetZoneAttributes),
    SetZoneAttributes: Some(ZoneMgrImpl_SetZoneAttributes),
    GetZoneCustomPolicy: Some(ZoneMgrImpl_GetZoneCustomPolicy),
    SetZoneCustomPolicy: Some(ZoneMgrImpl_SetZoneCustomPolicy),
    GetZoneActionPolicy: Some(ZoneMgrImpl_GetZoneActionPolicy),
    SetZoneActionPolicy: Some(ZoneMgrImpl_SetZoneActionPolicy),
    PromptAction: Some(ZoneMgrImpl_PromptAction),
    LogAction: Some(ZoneMgrImpl_LogAction),
    CreateZoneEnumerator: Some(ZoneMgrImpl_CreateZoneEnumerator),
    GetZoneAt: Some(ZoneMgrImpl_GetZoneAt),
    DestroyZoneEnumerator: Some(ZoneMgrImpl_DestroyZoneEnumerator),
    CopyTemplatePoliciesToZone: Some(ZoneMgrImpl_CopyTemplatePoliciesToZone),
    GetZoneActionPolicyEx: Some(ZoneMgrImpl_GetZoneActionPolicyEx),
    SetZoneActionPolicyEx: Some(ZoneMgrImpl_SetZoneActionPolicyEx),
    GetZoneAttributesEx: Some(ZoneMgrImpl_GetZoneAttributesEx),
    GetZoneSecurityState: Some(ZoneMgrImpl_GetZoneSecurityState),
    GetIESecurityState: Some(ZoneMgrImpl_GetIESecurityState),
    FixInsecureSettings: Some(ZoneMgrImpl_FixInsecureSettings),
};
