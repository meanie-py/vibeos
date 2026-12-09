use crate::wintrust::asn::BOOL;
use crate::wintrust::asn::BYTE;
use crate::wintrust::asn::DWORD;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const BCRYPT_SHA1_ALGORITHM: [::core::ffi::c_ushort; 5] = unsafe {
    ::core::mem::transmute::<[u8; 10], [::core::ffi::c_ushort; 5]>(*b"S\0H\0A\x001\0\0\0")
};

pub const BCRYPT_SHA256_ALGORITHM: [::core::ffi::c_ushort; 7] = unsafe {
    ::core::mem::transmute::<[u8; 14], [::core::ffi::c_ushort; 7]>(*b"S\0H\0A\x002\x005\x006\0\0\0")
};

pub const MS_DEF_PROV_W: [::core::ffi::c_ushort; 43] = unsafe {
    ::core::mem::transmute::<
        [u8; 86],
        [::core::ffi::c_ushort; 43],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0B\0a\0s\0e\0 \0C\0r\0y\0p\0t\0o\0g\0r\0a\0p\0h\0i\0c\0 \0P\0r\0o\0v\0i\0d\0e\0r\0 \0v\x001\0.\x000\0\0\0",
    )
};

pub const MS_ENH_RSA_AES_PROV_W: [::core::ffi::c_ushort; 54] = unsafe {
    ::core::mem::transmute::<
        [u8; 108],
        [::core::ffi::c_ushort; 54],
    >(
        *b"M\0i\0c\0r\0o\0s\0o\0f\0t\0 \0E\0n\0h\0a\0n\0c\0e\0d\0 \0R\0S\0A\0 \0a\0n\0d\0 \0A\0E\0S\0 \0C\0r\0y\0p\0t\0o\0g\0r\0a\0p\0h\0i\0c\0 \0P\0r\0o\0v\0i\0d\0e\0r\0\0\0",
    )
};

pub const SPC_INDIRECT_DATA_OBJID: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"1.3.6.1.4.1.311.2.1.4\0")
};

pub const CAT_MEMBERINFO_OBJID: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"1.3.6.1.4.1.311.12.2.2\0")
};

static mut unknown: GUID = _GUID {
    Data1: 0xc689aab8 as ::core::ffi::c_uint,
    Data2: 0x8e78 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut cabGUID: GUID = _GUID {
    Data1: 0xc689aaba as ::core::ffi::c_uint,
    Data2: 0x8e78 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut catGUID: GUID = _GUID {
    Data1: 0xde351a43 as ::core::ffi::c_uint,
    Data2: 0x8e59 as ::core::ffi::c_ushort,
    Data3: 0x11d0 as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

pub const CATADMIN_MAGIC: u32 = 0x43415441;

pub const CRYPTCAT_MAGIC: u32 = 0x43415443;

pub const CATINFO_MAGIC: u32 = 0x43415449;

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct cryptcat {
    pub magic: DWORD,
    pub msg: HCRYPTMSG,
    pub encoding: DWORD,
    pub inner: *mut CTL_INFO,
    pub inner_len: DWORD,
    pub subject: GUID,
    pub attr_count: DWORD,
    pub attr: *mut CRYPTCATATTRIBUTE,
}

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct catadmin {
    pub magic: DWORD,
    pub path: [WCHAR; MAX_PATH as usize],
    pub find: HANDLE,
    pub alg: ALG_ID,
    pub providerName: *const WCHAR,
    pub providerType: DWORD,
}

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct catinfo {
    pub magic: DWORD,
    pub file: [WCHAR; MAX_PATH as usize],
}

pub const cfhead_Signature: usize = 0x00;

pub const cfhead_CabinetSize: usize = 0x08;

pub const cfhead_MinorVersion: usize = 0x18;

pub const cfhead_MajorVersion: usize = 0x19;

pub const cfhead_Flags: usize = 0x1E;

pub const cfhead_SIZEOF: usize = 0x24;

pub const cfheadext_HeaderReserved: usize = 0x00;

pub const cfheadext_SIZEOF: usize = 0x04;

pub const cfsigninfo_CertOffset: usize = 0x04;

pub const cfsigninfo_CertSize: usize = 0x08;

pub const cfsigninfo_SIZEOF: usize = 0x0C;

pub const cfheadRESERVE_PRESENT: u32 = 0x0004;

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct _CAB_SIGNINFO {
    pub unk0: WORD,
    pub unk1: WORD,
    pub dwCertOffset: DWORD,
    pub cbCertBlock: DWORD,
}

pub type CAB_SIGNINFO = _CAB_SIGNINFO;

pub type PCAB_SIGNINFO = *mut _CAB_SIGNINFO;

unsafe extern "C" fn create_catinfo(filename: *const WCHAR) -> HCATINFO {
    let mut ci: *mut catinfo = core::ptr::null_mut::<catinfo>();

    ci = malloc(core::mem::size_of::<catinfo>() as size_t) as *mut catinfo;
    if ci.is_null() {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return INVALID_HANDLE_VALUE;
    }
    lstrcpyW(core::ptr::addr_of_mut!((*ci).file) as LPWSTR, filename as LPCWSTR);
    (*ci).magic = CATINFO_MAGIC as DWORD;
    return ci as HCATINFO;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminAcquireContext(
    catAdmin: *mut HCATADMIN,
    sys: *const GUID,
    dwFlags: DWORD,
) -> BOOL {
    // TRACE("%p %s %lx\n", catAdmin, debugstr_guid(sys), dwFlags);
    CryptCATAdminAcquireContext2(catAdmin, sys, core::ptr::null(), core::ptr::null(), dwFlags)
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminAcquireContext2(
    catAdmin: *mut HCATADMIN,
    mut sys: *const GUID,
    algorithm: *const WCHAR,
    policy: *const CERT_STRONG_SIGN_PARA,
    dwFlags: DWORD,
) -> BOOL {
    static mut catroot: [WCHAR; 9] = [0x005Cu16, 0x0063, 0x0061, 0x0074, 0x0072, 0x006F, 0x006F, 0x0074, 0x0000];
    static mut fmt: [WCHAR; 54] = [
    0x0025u16, 0x0073, 0x005C, 0x007B, 0x0025, 0x0030, 0x0038, 0x0078, 0x002D, 0x0025,
    0x0030, 0x0034, 0x0078, 0x002D, 0x0025, 0x0030, 0x0034, 0x0078, 0x002D, 0x0025,
    0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x002D, 0x0025, 0x0030,
    0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078,
    0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030, 0x0032, 0x0078, 0x0025, 0x0030,
    0x0032, 0x0078, 0x007D, 0x0000,
];
    static mut defsys: GUID = GUID {
        Data1: 0x127d0a1d,
        Data2: 0x4ef2,
        Data3: 0x11d1,
        Data4: [
            0x86,
            0x08,
            0x00,
            0xc0,
            0x4f,
            0xc2,
            0x95,
            0xee,
        ],
    };

    let mut catroot_dir: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut ca: *mut catadmin = core::ptr::null_mut::<catadmin>();
    let mut alg: ALG_ID;
    let mut providerName: *const WCHAR;
    let mut providerType: DWORD;

    if catAdmin.is_null() || dwFlags != 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    if !policy.is_null() {
        FIXME!("strong policy parameter is unimplemented\n");
    }

    if algorithm.is_null()
        || wcscmp(algorithm as *const wchar_t, (BCRYPT_SHA1_ALGORITHM).as_ptr() as *const wchar_t)
            == 0
    {
        alg = CALG_SHA1 as ALG_ID;
        providerName = (MS_DEF_PROV_W).as_ptr() as *const WCHAR;
        providerType = PROV_RSA_FULL as DWORD;
    } else if wcscmp(algorithm as *const wchar_t, (BCRYPT_SHA256_ALGORITHM).as_ptr() as *const wchar_t)
        == 0
    {
        alg = CALG_SHA_256 as ALG_ID;
        providerName = (MS_ENH_RSA_AES_PROV_W).as_ptr() as *const WCHAR;
        providerType = PROV_RSA_AES as DWORD;
    } else {
        SetLastError(NTE_BAD_ALGID as DWORD);
        return (FALSE) as BOOL;
    }

    ca = malloc(core::mem::size_of::<catadmin>() as size_t) as *mut catadmin;
    if ca.is_null() {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return (FALSE) as BOOL;
    }

    (*ca).alg = alg;
    (*ca).providerName = providerName;
    (*ca).providerType = providerType;

    GetSystemDirectoryW(&raw mut catroot_dir as LPWSTR, MAX_PATH as UINT);
    lstrcatW(&raw mut catroot_dir as LPWSTR, &raw const catroot as LPCWSTR);

    /* create the directory if it doesn't exist */
    CreateDirectoryW(
        &raw mut catroot_dir as *mut WCHAR as LPCWSTR,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
    );

    if sys.is_null() {
        sys = &raw const defsys;
    }
    swprintf(
        &raw mut (*ca).path as *mut wchar_t,
        (*ca).path.len(),
        &raw const fmt as *const wchar_t,
        &raw mut catroot_dir as *mut WCHAR,
        (*sys).Data1,
        (*sys).Data2 as ::core::ffi::c_int,
        (*sys).Data3 as ::core::ffi::c_int,
        (*sys).Data4[0 as usize] as ::core::ffi::c_int,
        (*sys).Data4[1 as usize] as ::core::ffi::c_int,
        (*sys).Data4[2 as usize] as ::core::ffi::c_int,
        (*sys).Data4[3 as usize] as ::core::ffi::c_int,
        (*sys).Data4[4 as usize] as ::core::ffi::c_int,
        (*sys).Data4[5 as usize] as ::core::ffi::c_int,
        (*sys).Data4[6 as usize] as ::core::ffi::c_int,
        (*sys).Data4[7 as usize] as ::core::ffi::c_int,
    );

    /* create the directory if it doesn't exist */
    CreateDirectoryW(
        &raw mut (*ca).path as *mut WCHAR as LPCWSTR,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
    );

    (*ca).magic = CATADMIN_MAGIC as DWORD;
    (*ca).find = INVALID_HANDLE_VALUE;

    *catAdmin = ca as HCATADMIN;
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminAddCatalog(
    catAdmin: HCATADMIN,
    catalogFile: PWSTR,
    selectBaseName: PWSTR,
    flags: DWORD,
) -> HCATINFO {
    static mut slashW: [u16; 2] = [0x005Cu16, 0x0000];
    let ca: *mut catadmin = catAdmin as *mut catadmin;
    let mut ci: *mut catinfo;
    let mut target: *mut WCHAR;
    let mut len: DWORD;

    if selectBaseName.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }
    if ca.is_null() || (*ca).magic != CATADMIN_MAGIC || catalogFile.is_null() || flags != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }

    len = (lstrlenW(core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR)
        + lstrlenW(selectBaseName as LPCWSTR)
        + 2) as DWORD;
    target = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
    if target.is_null() {
        SetLastError(ERROR_OUTOFMEMORY);
        return core::ptr::null_mut();
    }
    lstrcpyW(
        target as LPWSTR,
        core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR,
    );
    lstrcatW(target as LPWSTR, core::ptr::addr_of!(slashW) as LPCWSTR);
    lstrcatW(target as LPWSTR, selectBaseName as LPCWSTR);

    if CopyFileW(catalogFile as LPCWSTR, target as LPCWSTR, (FALSE) as BOOL) == 0 {
        free(target as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    SetFileAttributesW(target as LPCWSTR, FILE_ATTRIBUTE_SYSTEM as DWORD);

    ci = malloc(core::mem::size_of::<catinfo>()) as *mut catinfo;
    if ci.is_null() {
        free(target as *mut core::ffi::c_void);
        SetLastError(ERROR_OUTOFMEMORY);
        return core::ptr::null_mut();
    }
    (*ci).magic = CATINFO_MAGIC as DWORD;
    lstrcpyW(core::ptr::addr_of_mut!((*ci).file) as *mut WCHAR as LPWSTR, target as LPCWSTR);

    free(target as *mut core::ffi::c_void);
    return ci as HCATINFO;
}

unsafe extern "C" fn pe_image_hash(file: HANDLE, hash: HCRYPTHASH) -> BOOL {
    let mut size: UINT32 = 0;
    let mut offset: UINT32 = 0;
    let mut file_size: UINT32 = 0;
    let mut sig_pos: UINT32 = 0;
    let mut mapping: HANDLE = core::ptr::null_mut();
    let mut view: *mut BYTE = core::ptr::null_mut();
    let mut nt: *mut IMAGE_NT_HEADERS = core::ptr::null_mut();
    let mut ret: BOOL = FALSE as BOOL;

    file_size = GetFileSize(file, core::ptr::null_mut()) as UINT32;
    if file_size == INVALID_FILE_SIZE as UINT32 {
        return FALSE as BOOL;
    }

    mapping = CreateFileMappingW(
        file,
        core::ptr::null_mut(),
        PAGE_READONLY as DWORD,
        0 as DWORD,
        0 as DWORD,
        core::ptr::null(),
    );
    if mapping == INVALID_HANDLE_VALUE as HANDLE {
        return FALSE as BOOL;
    }

    view = MapViewOfFile(
        mapping,
        FILE_MAP_READ as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as SIZE_T,
    ) as *mut BYTE;

    'done: {
        if view.is_null() {
            break 'done;
        }
        nt = ImageNtHeader(view as LPVOID) as *mut IMAGE_NT_HEADERS;
        if nt.is_null() {
            break 'done;
        }

        if (*nt).OptionalHeader.Magic as i32 == IMAGE_NT_OPTIONAL_HDR64_MAGIC as i32 {
            let nt64: *const IMAGE_NT_HEADERS64 = nt as *const IMAGE_NT_HEADERS64;

            /* offset from start of file to checksum */
            offset = (core::ptr::addr_of!((*nt64).OptionalHeader.CheckSum) as *const BYTE)
                .offset_from(view as *const BYTE) as UINT32;

            /* area between checksum and security directory entry */
            size = (core::mem::offset_of!(IMAGE_OPTIONAL_HEADER64, DataDirectory)
                + (IMAGE_DIRECTORY_ENTRY_SECURITY as usize)
                    * core::mem::size_of::<IMAGE_DATA_DIRECTORY>()
                - core::mem::offset_of!(IMAGE_OPTIONAL_HEADER64, Subsystem)) as UINT32;

            if (*nt64).OptionalHeader.NumberOfRvaAndSizes
                < (IMAGE_FILE_SECURITY_DIRECTORY + 1) as DWORD
            {
                break 'done;
            }
            sig_pos = (*nt64).OptionalHeader.DataDirectory[IMAGE_FILE_SECURITY_DIRECTORY as usize]
                .VirtualAddress as UINT32;
        } else if (*nt).OptionalHeader.Magic as i32 == IMAGE_NT_OPTIONAL_HDR32_MAGIC as i32 {
            let nt32: *const IMAGE_NT_HEADERS32 = nt as *const IMAGE_NT_HEADERS32;

            /* offset from start of file to checksum */
            offset = (core::ptr::addr_of!((*nt32).OptionalHeader.CheckSum) as *const BYTE)
                .offset_from(view as *const BYTE) as UINT32;

            /* area between checksum and security directory entry */
            size = (core::mem::offset_of!(IMAGE_OPTIONAL_HEADER32, DataDirectory)
                + (IMAGE_DIRECTORY_ENTRY_SECURITY as usize)
                    * core::mem::size_of::<IMAGE_DATA_DIRECTORY>()
                - core::mem::offset_of!(IMAGE_OPTIONAL_HEADER32, Subsystem)) as UINT32;

            if (*nt32).OptionalHeader.NumberOfRvaAndSizes
                < (IMAGE_FILE_SECURITY_DIRECTORY + 1) as DWORD
            {
                break 'done;
            }
            sig_pos = (*nt32).OptionalHeader.DataDirectory[IMAGE_FILE_SECURITY_DIRECTORY as usize]
                .VirtualAddress as UINT32;
        } else {
            break 'done;
        }

        if CryptHashData(
            hash,
            view,
            offset as DWORD,
            0 as DWORD,
        ) == 0
        {
            break 'done;
        }
        offset = offset.wrapping_add(core::mem::size_of::<DWORD>() as UINT32); /* skip checksum */
        if CryptHashData(
            hash,
            view.add(offset as usize),
            size as DWORD,
            0 as DWORD,
        ) == 0
        {
            break 'done;
        }

        offset = offset
            .wrapping_add(size)
            .wrapping_add(core::mem::size_of::<IMAGE_DATA_DIRECTORY>() as UINT32); /* skip security entry */
        if offset > file_size {
            break 'done;
        }
        if sig_pos != 0 {
            if sig_pos < offset {
                break 'done;
            }
            if sig_pos > file_size {
                break 'done;
            }
            size = sig_pos - offset; /* exclude signature */
        } else {
            size = file_size - offset;
        }

        if CryptHashData(
            hash,
            view.add(offset as usize),
            size as DWORD,
            0 as DWORD,
        ) == 0
        {
            break 'done;
        }
        ret = TRUE as BOOL;

        if sig_pos == 0 {
            size = file_size % (8 as UINT32);
            if size != 0 {
                static mut pad: [BYTE; 7] = [0; 7];
                ret = CryptHashData(
                    hash,
                    core::ptr::addr_of!(pad) as *const BYTE,
                    (8 as UINT32 - size) as DWORD,
                    0 as DWORD,
                );
            }
        }
    }

    /* done: */
    UnmapViewOfFile(view as LPCVOID);
    CloseHandle(mapping);
    return ret;
}

unsafe extern "C" fn catadmin_calc_hash_from_filehandle(
    mut catAdmin: HCATADMIN,
    mut hFile: HANDLE,
    mut pcbHash: *mut DWORD,
    mut pbHash: *mut BYTE,
    mut dwFlags: DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut ca: *mut catadmin = catAdmin as *mut catadmin;
    let mut alg: ALG_ID = CALG_SHA1;
    let mut providerName: *const WCHAR = (MS_DEF_PROV_W).as_ptr();
    let mut providerType: DWORD = PROV_RSA_FULL;
    let mut hashLength: DWORD = 0;

    if hFile.is_null() || pcbHash.is_null() || dwFlags != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if !ca.is_null() {
        alg = (*ca).alg;
        providerName = (*ca).providerName;
        providerType = (*ca).providerType;
    }

    match alg {
        _ if alg == CALG_SHA1 => {
            hashLength = 20;
        }
        _ if alg == CALG_SHA_256 => {
            hashLength = 32;
        }
        _ => {
            WINE_FIXME!("unsupported algorithm %x\n", alg);
            return (FALSE) as BOOL;
        }
    }

    if *pcbHash < hashLength {
        *pcbHash = hashLength;
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return (TRUE) as BOOL;
    }

    *pcbHash = hashLength;
    if !pbHash.is_null() {
        let mut prov: HCRYPTPROV = 0;
        let mut hash: HCRYPTHASH = 0;
        let mut bytes_read: DWORD = 0;
        let mut buffer: *mut BYTE = core::ptr::null_mut::<BYTE>();

        buffer = malloc(4096) as *mut BYTE;
        if buffer.is_null() {
            SetLastError(ERROR_OUTOFMEMORY);
            return (FALSE) as BOOL;
        }
        ret = CryptAcquireContextW(
            core::ptr::addr_of_mut!(prov),
            core::ptr::null::<WCHAR>(),
            providerName,
            providerType,
            CRYPT_VERIFYCONTEXT,
        );
        if ret == 0 {
            free(buffer as *mut core::ffi::c_void);
            return (FALSE) as BOOL;
        }
        ret = CryptCreateHash(
            prov,
            alg,
            0,
            0,
            core::ptr::addr_of_mut!(hash),
        );
        if ret == 0 {
            free(buffer as *mut core::ffi::c_void);
            CryptReleaseContext(prov, 0);
            return (FALSE) as BOOL;
        }

        ret = pe_image_hash(hFile, hash);
        if ret == 0 {
            loop {
                ret = ReadFile(
                    hFile,
                    buffer as PVOID,
                    4096,
                    core::ptr::addr_of_mut!(bytes_read),
                    core::ptr::null_mut::<_OVERLAPPED>(),
                );
                if !(ret != 0 && bytes_read != 0) {
                    break;
                }
                CryptHashData(hash, buffer, bytes_read, 0);
            }
        }
        if ret != 0 {
            ret = CryptGetHashParam(
                hash,
                HP_HASHVAL,
                pbHash,
                pcbHash,
                0,
            );
        }

        free(buffer as *mut core::ffi::c_void);
        CryptDestroyHash(hash);
        CryptReleaseContext(prov, 0);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminCalcHashFromFileHandle(
    hFile: HANDLE,
    pcbHash: *mut DWORD,
    pbHash: *mut BYTE,
    dwFlags: DWORD,
) -> BOOL {
    WINE_TRACE!("%p %p %p %lx\n", hFile, pcbHash, pbHash, dwFlags);
    return catadmin_calc_hash_from_filehandle(core::ptr::null_mut(), hFile, pcbHash, pbHash, dwFlags);
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminCalcHashFromFileHandle2(
    catAdmin: HCATADMIN,
    hFile: HANDLE,
    pcbHash: *mut DWORD,
    pbHash: *mut BYTE,
    dwFlags: DWORD,
) -> BOOL {
    if catAdmin.is_null() || (*(catAdmin as *mut catadmin)).magic != CATADMIN_MAGIC as DWORD {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }

    return catadmin_calc_hash_from_filehandle(catAdmin, hFile, pcbHash, pbHash, dwFlags);
}
#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminEnumCatalogFromHash(mut hCatAdmin: HCATADMIN, mut pbHash: *mut BYTE, mut cbHash: DWORD, mut dwFlags: DWORD, mut phPrevCatInfo: *mut HCATINFO) -> HCATINFO {
    static slashW: [WCHAR; 2] = [0x005Cu16, 0x0000];
    static globW: [WCHAR; 7] = [0x005Cu16, 0x002A, 0x002E, 0x0063, 0x0061, 0x0074, 0x0000];

    let mut ca: *mut catadmin = hCatAdmin as *mut catadmin;
    let mut data: WIN32_FIND_DATAW = core::mem::zeroed();
    let mut prev: HCATINFO = core::ptr::null_mut();
    let mut prov: HCRYPTPROV = 0;
    let mut size: DWORD = 0;
    let mut ret: BOOL = 0;

    if ca.is_null() || (*ca).magic != CATADMIN_MAGIC || pbHash.is_null() || cbHash != 20 || dwFlags != 0 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }
    if !phPrevCatInfo.is_null() {
        prev = *phPrevCatInfo;
    }

    ret = CryptAcquireContextW(core::ptr::addr_of_mut!(prov), core::ptr::null::<WCHAR>(), (MS_DEF_PROV_W).as_ptr(), PROV_RSA_FULL, CRYPT_VERIFYCONTEXT);
    if ret == 0 {
        return core::ptr::null_mut();
    }

    if prev.is_null() {
        let mut path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        size = (lstrlenW(core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR) as usize * core::mem::size_of::<WCHAR>() + core::mem::size_of::<[WCHAR; 7]>()) as DWORD;
        path = malloc(size as usize) as *mut WCHAR;
        if path.is_null() {
            CryptReleaseContext(prov, 0);
            SetLastError(ERROR_OUTOFMEMORY);
            return core::ptr::null_mut();
        }
        lstrcpyW(path as LPWSTR, core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR);
        lstrcatW(path as LPWSTR, core::ptr::addr_of!(globW) as LPCWSTR);

        FindClose((*ca).find);
        (*ca).find = FindFirstFileW(path as LPCWSTR, core::ptr::addr_of_mut!(data));

        free(path as *mut core::ffi::c_void);
        if (*ca).find == INVALID_HANDLE_VALUE {
            CryptReleaseContext(prov, 0);
            return core::ptr::null_mut();
        }
    } else if FindNextFileW((*ca).find, core::ptr::addr_of_mut!(data)) == 0 {
        CryptCATAdminReleaseCatalogContext(hCatAdmin, prev, 0);
        CryptReleaseContext(prov, 0);
        return core::ptr::null_mut();
    }

    while 1 != 0 {
        let mut filename: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut member: *mut CRYPTCATMEMBER = core::ptr::null_mut::<CRYPTCATMEMBER>();
        let mut ci: *mut catinfo = core::ptr::null_mut::<catinfo>();
        let mut hcat: HANDLE = core::ptr::null_mut::<core::ffi::c_void>();

        size = ((lstrlenW(core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR)
            + lstrlenW(core::ptr::addr_of_mut!(data.cFileName) as *mut WCHAR as LPCWSTR)
            + 2) as usize * core::mem::size_of::<WCHAR>()) as DWORD;
        filename = malloc(size as usize) as *mut WCHAR;
        if filename.is_null() {
            SetLastError(ERROR_OUTOFMEMORY);
            return core::ptr::null_mut();
        }
        lstrcpyW(filename as LPWSTR, core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR);
        lstrcatW(filename as LPWSTR, core::ptr::addr_of!(slashW) as LPCWSTR);
        lstrcatW(filename as LPWSTR, core::ptr::addr_of_mut!(data.cFileName) as *mut WCHAR as LPCWSTR);

        hcat = CryptCATOpen(filename, CRYPTCAT_OPEN_EXISTING, prov, 0, 0);
        if hcat == INVALID_HANDLE_VALUE {
            WARN!("couldn't open %s (%lu)\n", debugstr_w(filename), GetLastError());
        } else {
            loop {
                member = CryptCATEnumerateMember(hcat, member);
                if member.is_null() {
                    break;
                }
                if (*(*member).pIndirectData).Digest.cbData != cbHash {
                    WARN!("amount of hash bytes differs: %lu/%lu\n", (*(*member).pIndirectData).Digest.cbData, cbHash);
                } else if memcmp((*(*member).pIndirectData).Digest.pbData as *const core::ffi::c_void, pbHash as *const core::ffi::c_void, cbHash as usize) == 0 {
                    CryptCATClose(hcat);
                    CryptReleaseContext(prov, 0);
                    if phPrevCatInfo.is_null() {
                        FindClose((*ca).find);
                        (*ca).find = INVALID_HANDLE_VALUE;
                    }
                    ci = create_catinfo(filename) as *mut catinfo;
                    free(filename as *mut core::ffi::c_void);
                    return ci as HCATINFO;
                }
            }
            CryptCATClose(hcat);
            free(filename as *mut core::ffi::c_void);

            if FindNextFileW((*ca).find, core::ptr::addr_of_mut!(data)) == 0 {
                FindClose((*ca).find);
                (*ca).find = INVALID_HANDLE_VALUE;
                CryptReleaseContext(prov, 0);
                return core::ptr::null_mut();
            }
        }
    }
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminReleaseCatalogContext(
    hCatAdmin: HCATADMIN,
    hCatInfo: HCATINFO,
    dwFlags: DWORD,
) -> BOOL {
    let ci: *mut catinfo = hCatInfo as *mut catinfo;
    let ca: *mut catadmin = hCatAdmin as *mut catadmin;
    let _ = dwFlags;

    if ca.is_null()
        || (*ca).magic != CATADMIN_MAGIC
        || ci.is_null()
        || (*ci).magic != CATINFO_MAGIC
    {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    /* Ensure compiler doesn't optimize out the assignment with 0. */
    SecureZeroMemory(
        core::ptr::addr_of_mut!((*ci).magic) as PVOID,
        core::mem::size_of::<DWORD>() as SIZE_T,
    );
    free(ci as *mut core::ffi::c_void);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminReleaseContext(
    mut hCatAdmin: HCATADMIN,
    mut dwFlags: DWORD,
) -> BOOL {
    let mut ca: *mut catadmin = hCatAdmin as *mut catadmin;
    WINE_TRACE!("%p %lx\n", hCatAdmin, dwFlags);
    if ca.is_null() || (*ca).magic != CATADMIN_MAGIC as DWORD {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }
    if (*ca).find != INVALID_HANDLE_VALUE as HANDLE {
        FindClose((*ca).find);
    }
    /* Ensure compiler doesn't optimize out the assignment with 0. */
    SecureZeroMemory(
        core::ptr::addr_of_mut!((*ca).magic) as PVOID,
        core::mem::size_of::<DWORD>() as SIZE_T,
    );
    free(ca as *mut ::core::ffi::c_void);
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminRemoveCatalog(hCatAdmin: HCATADMIN, pwszCatalogFile: LPCWSTR, dwFlags: DWORD) -> BOOL {
    let ca: *mut catadmin = hCatAdmin as *mut catadmin;

    if ca.is_null() || (*ca).magic != CATADMIN_MAGIC {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    /* Only delete when there is a filename and no path */
    if !pwszCatalogFile.is_null()
        && *pwszCatalogFile.offset(0 as isize) != 0 as WCHAR
        && wcschr(pwszCatalogFile, '\\' as i32 as WCHAR).is_null()
        && wcschr(pwszCatalogFile, '/' as i32 as WCHAR).is_null()
        && wcschr(pwszCatalogFile, ':' as i32 as WCHAR).is_null()
    {
        static slashW: [WCHAR; 2] = [0x005Cu16, 0x0000];
        let mut target: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut len: DWORD;

        len = (lstrlenW(core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR)
            + lstrlenW(pwszCatalogFile)
            + 2) as DWORD;
        target = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if target.is_null() {
            SetLastError(ERROR_OUTOFMEMORY);
            return (FALSE) as BOOL;
        }
        lstrcpyW(
            target as LPWSTR,
            core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR,
        );
        lstrcatW(target as LPWSTR, core::ptr::addr_of!(slashW) as LPCWSTR);
        lstrcatW(target as LPWSTR, pwszCatalogFile);

        DeleteFileW(target as LPCWSTR);

        free(target as *mut core::ffi::c_void);
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATAdminResolveCatalogPath(
    hcatadmin: HCATADMIN,
    catalog_file: *mut WCHAR,
    info: *mut CATALOG_INFO,
    flags: DWORD,
) -> BOOL {
    static slashW: [u16; 2] = [0x005Cu16, 0x0000];
    let ca: *mut catadmin = hcatadmin as *mut catadmin;

    TRACE!(
        "%p %s %p %lx\n",
        hcatadmin,
        debugstr_w(catalog_file),
        info,
        flags
    );

    if ca.is_null()
        || (*ca).magic != CATADMIN_MAGIC as DWORD
        || info.is_null()
        || (*info).cbStruct as usize != core::mem::size_of::<CATALOG_INFO>() as usize
        || flags != 0
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    lstrcpyW(
        core::ptr::addr_of_mut!((*info).wszCatalogFile) as LPWSTR,
        core::ptr::addr_of_mut!((*ca).path) as *mut WCHAR as LPCWSTR,
    );
    lstrcatW(
        core::ptr::addr_of_mut!((*info).wszCatalogFile) as LPWSTR,
        core::ptr::addr_of!(slashW) as LPCWSTR,
    );
    lstrcatW(
        core::ptr::addr_of_mut!((*info).wszCatalogFile) as LPWSTR,
        catalog_file as LPCWSTR,
    );

    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATClose(hCatalog: HANDLE) -> BOOL {
    let cc: *mut cryptcat = hCatalog as *mut cryptcat;

    if hCatalog.is_null()
        || hCatalog == INVALID_HANDLE_VALUE
        || (*cc).magic != CRYPTCAT_MAGIC
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    free((*cc).attr as *mut core::ffi::c_void);
    free((*cc).inner as *mut core::ffi::c_void);
    CryptMsgClose((*cc).msg);

    /* Ensure compiler doesn't optimize out the assignment with 0. */
    SecureZeroMemory(
        core::ptr::addr_of_mut!((*cc).magic) as *mut core::ffi::c_void,
        core::mem::size_of::<DWORD>() as SIZE_T,
    );
    free(cc as *mut core::ffi::c_void);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATGetAttrInfo(
    hCatalog: HANDLE,
    member: *mut CRYPTCATMEMBER,
    tag: LPWSTR,
) -> *mut CRYPTCATATTRIBUTE {
    let cc: *mut cryptcat = hCatalog as *mut cryptcat;
    if hCatalog.is_null()
        || hCatalog == INVALID_HANDLE_VALUE as HANDLE
        || (*cc).magic != CRYPTCAT_MAGIC as DWORD
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
    }
    SetLastError(CRYPT_E_NOT_FOUND as DWORD);
    return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATGetCatAttrInfo(hCatalog: HANDLE, tag: LPWSTR) -> *mut CRYPTCATATTRIBUTE {
    let cc: *mut cryptcat = hCatalog as *mut cryptcat;
    WINE_FIXME!("%p, %s\n", hCatalog, debugstr_w(tag as *const WCHAR));
    if hCatalog.is_null()
        || hCatalog == INVALID_HANDLE_VALUE
        || (*cc).magic != CRYPTCAT_MAGIC as DWORD
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
    }
    SetLastError(CRYPT_E_NOT_FOUND as DWORD);
    return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATGetMemberInfo(
    mut hCatalog: HANDLE,
    mut tag: LPWSTR,
) -> *mut CRYPTCATMEMBER {
    let mut cc: *mut cryptcat = hCatalog as *mut cryptcat;
    if hCatalog.is_null()
        || hCatalog == INVALID_HANDLE_VALUE
        || (*cc).magic != CRYPTCAT_MAGIC as DWORD
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return ::core::ptr::null_mut::<CRYPTCATMEMBER>();
    }
    SetLastError(CRYPT_E_NOT_FOUND as DWORD);
    return ::core::ptr::null_mut::<CRYPTCATMEMBER>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATEnumerateAttr(
    hCatalog: HANDLE,
    member: *mut CRYPTCATMEMBER,
    prev: *mut CRYPTCATATTRIBUTE,
) -> *mut CRYPTCATATTRIBUTE {
    let cc: *mut cryptcat = hCatalog as *mut cryptcat;

    if hCatalog.is_null() || hCatalog == INVALID_HANDLE_VALUE || (*cc).magic != CRYPTCAT_MAGIC {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
    }
    SetLastError(CRYPT_E_NOT_FOUND as DWORD);
    return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATEnumerateCatAttr(hCatalog: HANDLE, prev: *mut CRYPTCATATTRIBUTE) -> *mut CRYPTCATATTRIBUTE {
    let mut cc: *mut cryptcat = hCatalog as *mut cryptcat;
    WINE_FIXME!("%p, %p\n", hCatalog, prev);
    if hCatalog.is_null() || hCatalog == INVALID_HANDLE_VALUE || (*cc).magic != CRYPTCAT_MAGIC {
        SetLastError(ERROR_INVALID_PARAMETER);
        return ::core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
    }
    SetLastError((CRYPT_E_NOT_FOUND) as DWORD);
    return ::core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATEnumerateMember(hCatalog: HANDLE, prev: *mut CRYPTCATMEMBER) -> *mut CRYPTCATMEMBER {
    let cc: *mut cryptcat = hCatalog as *mut cryptcat;
    let mut member: *mut CRYPTCATMEMBER = prev;
    let mut entry: *mut CTL_ENTRY = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut i: DWORD = 0;

    if hCatalog.is_null() || hCatalog == INVALID_HANDLE_VALUE || (*cc).magic != CRYPTCAT_MAGIC {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }

    /* dumping the contents makes me think that dwReserved is the iteration number */
    if member.is_null() {
        member = malloc(core::mem::size_of::<CRYPTCATMEMBER>() as size_t) as *mut CRYPTCATMEMBER;
        if member.is_null() {
            SetLastError(ERROR_OUTOFMEMORY);
            return core::ptr::null_mut();
        }
        (*member).cbStruct = core::mem::size_of::<CRYPTCATMEMBER>() as DWORD;
        (*member).pwszReferenceTag = core::ptr::null_mut();
        (*member).pwszFileName = (*member).pwszReferenceTag;
        (*member).dwReserved = 0;
        (*member).hReserved = core::ptr::null_mut();
        (*member).gSubjectType = (*cc).subject;
        (*member).fdwMemberFlags = 0;
        (*member).pIndirectData = core::ptr::null_mut();
        (*member).dwCertVersion = (*(*cc).inner).dwVersion;
    } else {
        (*member).dwReserved = (*member).dwReserved.wrapping_add(1);
    }

    'error: {
        if (*member).dwReserved >= (*(*cc).inner).cCTLEntry {
            SetLastError(ERROR_INVALID_PARAMETER);
            break 'error;
        }

        /* list them backwards, like native */
        entry = (*(*cc).inner).rgCTLEntry.offset(
            (*(*cc).inner)
                .cCTLEntry
                .wrapping_sub((*member).dwReserved)
                .wrapping_sub(1) as isize,
        ) as *mut CTL_ENTRY;

        (*member).sEncodedMemberInfo.cbData = 0;
        (*member).sEncodedIndirectData.cbData = (*member).sEncodedMemberInfo.cbData;
        (*member).sEncodedMemberInfo.pbData = core::ptr::null_mut();
        (*member).sEncodedIndirectData.pbData = (*member).sEncodedMemberInfo.pbData;
        free((*member).pIndirectData as *mut core::ffi::c_void);
        (*member).pIndirectData = core::ptr::null_mut();

        i = 0;
        while i < (*entry).cAttribute {
            let attr: *mut CRYPT_ATTRIBUTE = (*entry).rgAttribute.offset(i as isize);

            if (*attr).cValue != 1 {
                ERR!("Can't handle attr->cValue of %lu\n", (*attr).cValue);
            } else if strcmp((*attr).pszObjId, (CAT_MEMBERINFO_OBJID).as_ptr()) == 0 {
                let mut mi: *mut CAT_MEMBERINFO = core::ptr::null_mut();
                let mut ret: BOOL = 0;

                (*member).sEncodedMemberInfo.cbData = (*(*attr).rgValue).cbData;
                (*member).sEncodedMemberInfo.pbData = (*(*attr).rgValue).pbData;

                CryptDecodeObject(
                    (*cc).encoding,
                    (CAT_MEMBERINFO_OBJID).as_ptr(),
                    (*(*attr).rgValue).pbData,
                    (*(*attr).rgValue).cbData,
                    0,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(size),
                );

                mi = malloc(size as size_t) as *mut CAT_MEMBERINFO;
                if mi.is_null() {
                    SetLastError(ERROR_OUTOFMEMORY);
                    break 'error;
                }
                ret = CryptDecodeObject(
                    (*cc).encoding,
                    (CAT_MEMBERINFO_OBJID).as_ptr(),
                    (*(*attr).rgValue).pbData,
                    (*(*attr).rgValue).cbData,
                    0,
                    mi as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!(size),
                );
                if ret != 0 {
                    let mut guid: _UNICODE_STRING = core::mem::zeroed();

                    (*member).dwCertVersion = (*mi).dwCertVersion;
                    RtlInitUnicodeString(core::ptr::addr_of_mut!(guid), (*mi).pwszSubjGuid as PCWSTR);
                    if RtlGUIDFromString(
                        core::ptr::addr_of_mut!(guid),
                        core::ptr::addr_of_mut!((*member).gSubjectType),
                    ) != 0
                    {
                        free(mi as *mut core::ffi::c_void);
                        break 'error;
                    }
                }
                free(mi as *mut core::ffi::c_void);
                if ret == 0 {
                    break 'error;
                }
            } else if strcmp((*attr).pszObjId, (SPC_INDIRECT_DATA_OBJID).as_ptr()) == 0 {
                /* SPC_INDIRECT_DATA_CONTENT is equal to SIP_INDIRECT_DATA */

                (*member).sEncodedIndirectData.cbData = (*(*attr).rgValue).cbData;
                (*member).sEncodedIndirectData.pbData = (*(*attr).rgValue).pbData;

                CryptDecodeObject(
                    (*cc).encoding,
                    (SPC_INDIRECT_DATA_OBJID).as_ptr(),
                    (*(*attr).rgValue).pbData,
                    (*(*attr).rgValue).cbData,
                    0,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(size),
                );

                (*member).pIndirectData = malloc(size as size_t) as *mut SIP_INDIRECT_DATA_;
                if (*member).pIndirectData.is_null() {
                    SetLastError(ERROR_OUTOFMEMORY);
                    break 'error;
                }
                CryptDecodeObject(
                    (*cc).encoding,
                    (SPC_INDIRECT_DATA_OBJID).as_ptr(),
                    (*(*attr).rgValue).pbData,
                    (*(*attr).rgValue).cbData,
                    0,
                    (*member).pIndirectData as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!(size),
                );
            } else {
                /* this object id should probably be handled in CryptCATEnumerateAttr */
                FIXME!("unhandled object id \"%s\"\n", (*attr).pszObjId);
            }

            i = i.wrapping_add(1);
        }

        if (*member).sEncodedMemberInfo.cbData == 0 || (*member).sEncodedIndirectData.cbData == 0 {
            ERR!("Corrupted catalog entry?\n");
            SetLastError((CRYPT_E_ATTRIBUTES_MISSING) as DWORD);
            break 'error;
        }

        size = ((2 as DWORD)
            .wrapping_mul((*(*member).pIndirectData).Digest.cbData)
            .wrapping_add(1 as DWORD))
            .wrapping_mul(core::mem::size_of::<WCHAR>() as DWORD);
        (*member).pwszReferenceTag = realloc(
            (*member).pwszReferenceTag as *mut core::ffi::c_void,
            size as size_t,
        ) as LPWSTR;

        if (*member).pwszReferenceTag.is_null() {
            SetLastError(ERROR_OUTOFMEMORY);
            break 'error;
        }

        /* FIXME: reference tag is usually the file hash but doesn't have to be */
        i = 0;
        while i < (*(*member).pIndirectData).Digest.cbData {
            let mut sub: DWORD = 0;

            sub = ((*(*(*member).pIndirectData).Digest.pbData.offset(i as isize)) as core::ffi::c_int
                >> 4) as DWORD;
            *(*member)
                .pwszReferenceTag
                .offset(i.wrapping_mul(2 as DWORD) as isize) = (if sub < 10 {
                ('0' as DWORD).wrapping_add(sub)
            } else {
                ('A' as DWORD).wrapping_add(sub).wrapping_sub(10)
            }) as WCHAR;

            sub = ((*(*(*member).pIndirectData).Digest.pbData.offset(i as isize)) as core::ffi::c_int
                & 0xf) as DWORD;
            *(*member).pwszReferenceTag.offset(
                i.wrapping_mul(2 as DWORD)
                    .wrapping_add(1 as DWORD) as isize,
            ) = (if sub < 10 {
                ('0' as DWORD).wrapping_add(sub)
            } else {
                ('A' as DWORD).wrapping_add(sub).wrapping_sub(10)
            }) as WCHAR;

            i = i.wrapping_add(1);
        }
        *(*member)
            .pwszReferenceTag
            .offset(i.wrapping_mul(2 as DWORD) as isize) = 0;
        return member;
    }

    /* error: */
    free((*member).pIndirectData as *mut core::ffi::c_void);
    free((*member).pwszReferenceTag as *mut core::ffi::c_void);
    free(member as *mut core::ffi::c_void);
    return core::ptr::null_mut();
}

unsafe extern "C" fn decode_inner_content(hmsg: HANDLE, encoding: DWORD, len: *mut DWORD) -> *mut CTL_INFO {
    let mut size: DWORD = 0;
    let mut oid: LPSTR = core::ptr::null_mut();
    let mut buffer: *mut BYTE = core::ptr::null_mut();
    let mut inner: *mut CTL_INFO = core::ptr::null_mut();

    if CryptMsgGetParam(
        hmsg as HCRYPTMSG,
        CMSG_INNER_CONTENT_TYPE_PARAM as DWORD,
        0 as DWORD,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
    ) == 0
    {
        return core::ptr::null_mut();
    }
    oid = malloc(size as size_t) as LPSTR;
    if oid.is_null() {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return core::ptr::null_mut();
    }
    'out: {
        if CryptMsgGetParam(
            hmsg as HCRYPTMSG,
            CMSG_INNER_CONTENT_TYPE_PARAM as DWORD,
            0 as DWORD,
            oid as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            break 'out;
        }
        if CryptMsgGetParam(
            hmsg as HCRYPTMSG,
            CMSG_CONTENT_PARAM as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            break 'out;
        }
        buffer = malloc(size as size_t) as *mut BYTE;
        if buffer.is_null() {
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
            break 'out;
        }
        if CryptMsgGetParam(
            hmsg as HCRYPTMSG,
            CMSG_CONTENT_PARAM as DWORD,
            0 as DWORD,
            buffer as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            break 'out;
        }
        if CryptDecodeObject(
            encoding,
            oid as LPCSTR,
            buffer,
            size,
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            break 'out;
        }
        inner = malloc(size as size_t) as *mut CTL_INFO;
        if inner.is_null() {
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
            break 'out;
        }
        if CryptDecodeObject(
            encoding,
            oid as LPCSTR,
            buffer,
            size,
            0 as DWORD,
            inner as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(size),
        ) == 0
        {
            break 'out;
        }
        *len = size;
    }

    free(oid as *mut core::ffi::c_void);
    free(buffer as *mut core::ffi::c_void);
    return inner;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATCatalogInfoFromContext(
    hcatinfo: HCATINFO,
    info: *mut CATALOG_INFO,
    flags: DWORD,
) -> BOOL {
    let ci: *mut catinfo = hcatinfo as *mut catinfo;

    TRACE!("%p, %p, %lx\n", hcatinfo, info, flags);

    if hcatinfo.is_null()
        || hcatinfo == INVALID_HANDLE_VALUE
        || (*ci).magic != CATINFO_MAGIC
        || flags != 0
        || info.is_null()
        || (*info).cbStruct as usize != core::mem::size_of::<CATALOG_INFO>()
    {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    lstrcpyW(
        core::ptr::addr_of_mut!((*info).wszCatalogFile) as LPWSTR,
        core::ptr::addr_of_mut!((*ci).file) as *mut WCHAR as LPCWSTR,
    );
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATPutAttrInfo(
    catalog: HANDLE,
    member: *mut CRYPTCATMEMBER,
    name: *mut WCHAR,
    flags: DWORD,
    size: DWORD,
    data: *mut BYTE,
) -> *mut CRYPTCATATTRIBUTE {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return core::ptr::null_mut::<CRYPTCATATTRIBUTE>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATPutCatAttrInfo(
    catalog: HANDLE,
    name: *mut WCHAR,
    flags: DWORD,
    size: DWORD,
    data: *mut BYTE,
) -> *mut CRYPTCATATTRIBUTE {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATPutMemberInfo(
    catalog: HANDLE,
    filename: *mut WCHAR,
    member: *mut WCHAR,
    subject: *mut GUID,
    version: DWORD,
    size: DWORD,
    data: *mut BYTE,
) -> *mut CRYPTCATMEMBER {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return core::ptr::null_mut::<CRYPTCATMEMBER>();
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATPersistStore(catalog: HANDLE) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATOpen(
    filename: *mut WCHAR,
    flags: DWORD,
    hProv: HCRYPTPROV,
    dwPublicVersion: DWORD,
    mut dwEncodingType: DWORD,
) -> HANDLE {
    let mut file: HANDLE = core::ptr::null_mut();
    let mut hmsg: HANDLE = core::ptr::null_mut();
    let mut buffer: *mut BYTE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut open_mode: DWORD = OPEN_ALWAYS as DWORD;
    let mut cc: *mut cryptcat = core::ptr::null_mut();
    let mut valid: BOOL;

    WINE_TRACE!("filename %s, flags %#lx, provider %#Ix, version %#lx, type %#lx\n", debugstr_w(filename), flags, hProv, dwPublicVersion, dwEncodingType);

    if filename.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return INVALID_HANDLE_VALUE as HANDLE;
    }

    if dwEncodingType == 0 {
        dwEncodingType = (X509_ASN_ENCODING | PKCS_7_ASN_ENCODING) as DWORD;
    }

    if flags == CRYPTCAT_OPEN_EXISTING as DWORD {
        open_mode = OPEN_EXISTING as DWORD;
    }
    if flags & CRYPTCAT_OPEN_CREATENEW as DWORD != 0 {
        open_mode = CREATE_ALWAYS as DWORD;
    }

    file = CreateFileW(
        filename as LPCWSTR,
        GENERIC_READ as DWORD,
        FILE_SHARE_READ as DWORD,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        open_mode,
        0 as DWORD,
        NULL,
    );
    if file == INVALID_HANDLE_VALUE as HANDLE {
        return INVALID_HANDLE_VALUE as HANDLE;
    }

    size = GetFileSize(file, core::ptr::null_mut::<DWORD>());
    buffer = malloc(size as size_t) as *mut BYTE;
    if buffer.is_null() {
        CloseHandle(file);
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return INVALID_HANDLE_VALUE as HANDLE;
    }
    hmsg = CryptMsgOpenToDecode(
        dwEncodingType,
        0 as DWORD,
        0 as DWORD,
        hProv as HCRYPTPROV_LEGACY,
        core::ptr::null_mut::<_CERT_INFO>(),
        core::ptr::null_mut::<_CMSG_STREAM_INFO>(),
    ) as HANDLE;
    if hmsg.is_null() {
        CloseHandle(file);
        free(buffer as *mut core::ffi::c_void);
        return INVALID_HANDLE_VALUE as HANDLE;
    }
    if size == 0 {
        valid = FALSE as BOOL;
    } else if ReadFile(
        file,
        buffer as PVOID,
        size,
        core::ptr::addr_of_mut!(size),
        core::ptr::null_mut::<_OVERLAPPED>(),
    ) == 0
    {
        CloseHandle(file);
        free(buffer as *mut core::ffi::c_void);
        CryptMsgClose(hmsg as HCRYPTMSG);
        return INVALID_HANDLE_VALUE as HANDLE;
    } else {
        valid = CryptMsgUpdate(
            hmsg as HCRYPTMSG,
            buffer,
            size,
            TRUE as BOOL,
        );
    }
    free(buffer as *mut core::ffi::c_void);
    CloseHandle(file);

    size = core::mem::size_of::<DWORD>() as DWORD;
    cc = calloc(
        1 as size_t,
        core::mem::size_of::<cryptcat>() as size_t,
    ) as *mut cryptcat;
    if cc.is_null() {
        CryptMsgClose(hmsg as HCRYPTMSG);
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return INVALID_HANDLE_VALUE as HANDLE;
    }

    (*cc).msg = hmsg as HCRYPTMSG;
    (*cc).encoding = dwEncodingType;
    if valid == 0 {
        (*cc).magic = CRYPTCAT_MAGIC as DWORD;
        SetLastError(ERROR_SUCCESS as DWORD);
        return cc as HANDLE;
    } else if CryptMsgGetParam(
        hmsg as HCRYPTMSG,
        CMSG_ATTR_CERT_COUNT_PARAM as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!((*cc).attr_count) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!(size),
    ) != 0
    {
        let mut i: DWORD = 0;
        let mut sum: DWORD = 0 as DWORD;
        let mut p: *mut BYTE = core::ptr::null_mut();

        i = 0 as DWORD;
        while i < (*cc).attr_count {
            if CryptMsgGetParam(
                hmsg as HCRYPTMSG,
                CMSG_ATTR_CERT_PARAM as DWORD,
                i,
                NULL,
                core::ptr::addr_of_mut!(size),
            ) == 0
            {
                CryptMsgClose(hmsg as HCRYPTMSG);
                free(cc as *mut core::ffi::c_void);
                return INVALID_HANDLE_VALUE as HANDLE;
            }
            sum = sum.wrapping_add(size);
            i = i.wrapping_add(1);
        }
        (*cc).attr = malloc(
            (core::mem::size_of::<CRYPTCATATTRIBUTE>() as size_t)
                .wrapping_mul((*cc).attr_count as size_t)
                .wrapping_add(sum as size_t),
        ) as *mut CRYPTCATATTRIBUTE;
        if (*cc).attr.is_null() {
            CryptMsgClose(hmsg as HCRYPTMSG);
            free(cc as *mut core::ffi::c_void);
            SetLastError(ERROR_OUTOFMEMORY as DWORD);
            return INVALID_HANDLE_VALUE as HANDLE;
        }
        p = (*cc).attr.offset((*cc).attr_count as isize) as *mut BYTE;
        i = 0 as DWORD;
        while i < (*cc).attr_count {
            if CryptMsgGetParam(
                hmsg as HCRYPTMSG,
                CMSG_ATTR_CERT_PARAM as DWORD,
                i,
                NULL,
                core::ptr::addr_of_mut!(size),
            ) == 0
            {
                CryptMsgClose(hmsg as HCRYPTMSG);
                free((*cc).attr as *mut core::ffi::c_void);
                free(cc as *mut core::ffi::c_void);
                return INVALID_HANDLE_VALUE as HANDLE;
            }
            if CryptMsgGetParam(
                hmsg as HCRYPTMSG,
                CMSG_ATTR_CERT_PARAM as DWORD,
                i,
                p as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!(size),
            ) == 0
            {
                CryptMsgClose(hmsg as HCRYPTMSG);
                free((*cc).attr as *mut core::ffi::c_void);
                free(cc as *mut core::ffi::c_void);
                return INVALID_HANDLE_VALUE as HANDLE;
            }
            p = p.offset(size as isize);
            i = i.wrapping_add(1);
        }
        (*cc).inner = decode_inner_content(
            hmsg,
            dwEncodingType,
            core::ptr::addr_of_mut!((*cc).inner_len),
        );
        if (*cc).inner.is_null()
            || CryptSIPRetrieveSubjectGuid(
                filename as LPCWSTR,
                NULL,
                core::ptr::addr_of_mut!((*cc).subject),
            ) == 0
        {
            CryptMsgClose(hmsg as HCRYPTMSG);
            free((*cc).attr as *mut core::ffi::c_void);
            free((*cc).inner as *mut core::ffi::c_void);
            free(cc as *mut core::ffi::c_void);
            return INVALID_HANDLE_VALUE as HANDLE;
        }
        (*cc).magic = CRYPTCAT_MAGIC as DWORD;
        SetLastError(ERROR_SUCCESS as DWORD);
        return cc as HANDLE;
    }
    free(cc as *mut core::ffi::c_void);
    return INVALID_HANDLE_VALUE as HANDLE;
}

#[no_mangle]
pub unsafe extern "system" fn CryptSIPCreateIndirectData(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pcbIndirectData: *mut DWORD,
    pIndirectData: *mut SIP_INDIRECT_DATA,
) -> BOOL {
    // FIXME("(%p %p %p) stub\n", pSubjectInfo, pcbIndirectData, pIndirectData);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATCDFClose(pCDF: *mut CRYPTCATCDF) -> BOOL {
    // FIXME("(%p) stub\n", pCDF);
    (FALSE as i32)
}
#[no_mangle]
pub unsafe extern "system" fn CryptCATCDFEnumCatAttributes(
    pCDF: *mut CRYPTCATCDF,
    pPrevAttr: *mut CRYPTCATATTRIBUTE,
    pfnParseError: PFN_CDF_PARSE_ERROR_CALLBACK,
) -> *mut CRYPTCATATTRIBUTE {
    // FIXME("(%p %p %p) stub\n", pCDF, pPrevAttr, pfnParseError);
    (NULL).cast()
}

#[no_mangle]
pub unsafe extern "system" fn CryptCATCDFEnumMembersByCDFTagEx(
    pCDF: *mut CRYPTCATCDF,
    pwszPrevCDFTag: LPWSTR,
    pfnParseError: PFN_CDF_PARSE_ERROR_CALLBACK,
    ppMember: *mut *mut CRYPTCATMEMBER,
    fContinueOnError: BOOL,
    pvReserved: LPVOID,
) -> LPWSTR {
    // FIXME("(%p %s %p %p %d %p) stub\n", pCDF, debugstr_w(pwszPrevCDFTag), pfnParseError, ppMember, fContinueOnError, pvReserved);
    (NULL).cast()
}
#[no_mangle]
pub unsafe extern "system" fn CryptCATCDFOpen(
    pwszFilePath: LPWSTR,
    pfnParseError: PFN_CDF_PARSE_ERROR_CALLBACK,
) -> *mut CRYPTCATCDF {
    // FIXME("(%s %p) stub\n", debugstr_w(pwszFilePath), pfnParseError);
    (NULL).cast()
}

unsafe extern "C" fn WINTRUST_GetSignedMsgFromPEFile(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pdwEncodingType: *mut DWORD,
    dwIndex: DWORD,
    pcbSignedDataMsg: *mut DWORD,
    pbSignedDataMsg: *mut BYTE,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut pCert: *mut WIN_CERTIFICATE = core::ptr::null_mut();
    let mut file: HANDLE = core::ptr::null_mut();

    if !(*pSubjectInfo).hFile.is_null() && (*pSubjectInfo).hFile != INVALID_HANDLE_VALUE {
        file = (*pSubjectInfo).hFile;
    } else {
        file = CreateFileW(
            (*pSubjectInfo).pwsFileName,
            GENERIC_READ,
            (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
            core::ptr::null_mut(),
            OPEN_EXISTING as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
        );
        if file == INVALID_HANDLE_VALUE {
            return (FALSE) as BOOL;
        }
    }

    if pbSignedDataMsg.is_null() {
        let mut cert: WIN_CERTIFICATE = core::mem::zeroed();

        /* app hasn't passed buffer, just get the length */
        ret = ImageGetCertificateHeader(file, dwIndex, core::ptr::addr_of_mut!(cert));
        if ret != 0 {
            match (cert.wCertificateType as ::core::ffi::c_int) as u32 {
                WIN_CERT_TYPE_X509 | WIN_CERT_TYPE_PKCS_SIGNED_DATA => {
                    *pcbSignedDataMsg = cert.dwLength;
                }
                _ => {
                    WARN!("unknown certificate type %d\n", cert.wCertificateType as core::ffi::c_uint);
                    ret = (FALSE) as BOOL;
                }
            }
        }
    } else {
        'error: {
            let mut len: DWORD = 0 as DWORD;

            ret = ImageGetCertificateData(
                file,
                dwIndex,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(len),
            );
            if GetLastError() != ERROR_INSUFFICIENT_BUFFER as DWORD {
                break 'error;
            }
            pCert = malloc(len as usize) as *mut WIN_CERTIFICATE;
            if pCert.is_null() {
                ret = (FALSE) as BOOL;
                break 'error;
            }
            ret = ImageGetCertificateData(
                file,
                dwIndex,
                pCert as LPWIN_CERTIFICATE,
                core::ptr::addr_of_mut!(len),
            );
            if ret == 0 {
                break 'error;
            }
            (*pCert).dwLength = (*pCert)
                .dwLength
                .wrapping_sub(core::mem::offset_of!(WIN_CERTIFICATE, bCertificate) as DWORD);
            if *pcbSignedDataMsg < (*pCert).dwLength {
                *pcbSignedDataMsg = (*pCert).dwLength;
                SetLastError(ERROR_INSUFFICIENT_BUFFER);
                ret = (FALSE) as BOOL;
            } else {
                memcpy(
                    pbSignedDataMsg as *mut core::ffi::c_void,
                    core::ptr::addr_of!((*pCert).bCertificate) as *const core::ffi::c_void,
                    (*pCert).dwLength as usize,
                );
                *pcbSignedDataMsg = (*pCert).dwLength;
                match ((*pCert).wCertificateType as ::core::ffi::c_int) as u32 {
                    WIN_CERT_TYPE_X509 => {
                        *pdwEncodingType = X509_ASN_ENCODING as DWORD;
                    }
                    WIN_CERT_TYPE_PKCS_SIGNED_DATA => {
                        *pdwEncodingType =
                            (X509_ASN_ENCODING | PKCS_7_ASN_ENCODING) as DWORD;
                    }
                    _ => {
                        WARN!(
                            "don't know what to do for encoding type %d\n",
                            (*pCert).wCertificateType as core::ffi::c_uint
                        );
                        *pdwEncodingType = 0 as DWORD;
                        ret = (FALSE) as BOOL;
                    }
                }
            }
        }
    }

    if (*pSubjectInfo).hFile != file {
        CloseHandle(file);
    }
    free(pCert as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn WINTRUST_PutSignedMsgToPEFile(pSubjectInfo: *mut SIP_SUBJECTINFO, pdwEncodingType: DWORD, pdwIndex: *mut DWORD, cbSignedDataMsg: DWORD, pbSignedDataMsg: *mut BYTE) -> BOOL {
    let mut cert: *mut WIN_CERTIFICATE = core::ptr::null_mut();
    let mut file: HANDLE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut ret: BOOL = 0;

    if !(*pSubjectInfo).hFile.is_null() && (*pSubjectInfo).hFile != INVALID_HANDLE_VALUE {
        file = (*pSubjectInfo).hFile;
    } else {
        file = CreateFileW((*pSubjectInfo).pwsFileName, (GENERIC_READ | GENERIC_WRITE) as DWORD,
                (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD, core::ptr::null_mut(), OPEN_EXISTING, 0, core::ptr::null_mut());
        if file == INVALID_HANDLE_VALUE {
            return (FALSE) as BOOL;
        }
    }

    /* int aligned WIN_CERTIFICATE structure with cbSignedDataMsg+1 bytes of data */
    size = ((FIELD_OFFSET!(WIN_CERTIFICATE, bCertificate[cbSignedDataMsg.wrapping_add(4) as usize]) as usize) as DWORD) & (!(3 as DWORD));
    cert = calloc(1, size as size_t) as *mut WIN_CERTIFICATE;
    if cert.is_null() {
        return (FALSE) as BOOL;
    }

    (*cert).dwLength = size;
    (*cert).wRevision = WIN_CERT_REVISION_2_0 as WORD;
    (*cert).wCertificateType = WIN_CERT_TYPE_PKCS_SIGNED_DATA as WORD;
    memcpy(core::ptr::addr_of_mut!((*cert).bCertificate) as *mut BYTE as *mut core::ffi::c_void, pbSignedDataMsg as *const core::ffi::c_void, cbSignedDataMsg as size_t);
    ret = ImageAddCertificate(file, cert as LPWIN_CERTIFICATE, pdwIndex as PDWORD);

    free(cert as *mut core::ffi::c_void);
    if file != (*pSubjectInfo).hFile {
        CloseHandle(file);
    }
    return ret;
}

unsafe extern "C" fn WINTRUST_GetSignedMsgFromCabFile(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pdwEncodingType: *mut DWORD,
    dwIndex: DWORD,
    pcbSignedDataMsg: *mut DWORD,
    pbSignedDataMsg: *mut BYTE,
) -> BOOL {
    let mut header_resv: core::ffi::c_int;
    let mut base_offset: LONG;
    let mut cabsize: LONG;
    let mut flags: USHORT;
    let mut buf: [BYTE; 64] = [0 as BYTE; 64];
    let mut cert_offset: DWORD;
    let mut cert_size: DWORD;
    let mut dwRead: DWORD = 0;

    TRACE!(
        "(%p %p %ld %p %p)\n",
        pSubjectInfo,
        pdwEncodingType,
        dwIndex,
        pcbSignedDataMsg,
        pbSignedDataMsg
    );

    /* get basic offset & size info */
    base_offset = SetFilePointer(
        (*pSubjectInfo).hFile,
        0 as LONG,
        core::ptr::null_mut::<LONG>(),
        SEEK_CUR as DWORD,
    ) as LONG;

    if SetFilePointer(
        (*pSubjectInfo).hFile,
        0 as LONG,
        core::ptr::null_mut::<LONG>(),
        SEEK_END as DWORD,
    ) == INVALID_SET_FILE_POINTER
    {
        TRACE!("seek error\n");
        return (FALSE) as BOOL;
    }

    cabsize = SetFilePointer(
        (*pSubjectInfo).hFile,
        0 as LONG,
        core::ptr::null_mut::<LONG>(),
        SEEK_CUR as DWORD,
    ) as LONG;
    if (cabsize == -(1 as LONG))
        || (base_offset == -(1 as LONG))
        || (SetFilePointer(
            (*pSubjectInfo).hFile,
            0 as LONG,
            core::ptr::null_mut::<LONG>(),
            SEEK_SET as DWORD,
        ) == INVALID_SET_FILE_POINTER)
    {
        TRACE!("seek error\n");
        return (FALSE) as BOOL;
    }

    /* read in the CFHEADER */
    if (ReadFile(
        (*pSubjectInfo).hFile,
        &raw mut buf as *mut BYTE as PVOID,
        cfhead_SIZEOF as DWORD,
        &raw mut dwRead,
        core::ptr::null_mut::<_OVERLAPPED>(),
    ) == 0)
        || (dwRead != cfhead_SIZEOF as DWORD)
    {
        TRACE!("reading header failed\n");
        return (FALSE) as BOOL;
    }

    /* check basic MSCF signature */
    if EndGetI32!((&raw mut buf as *mut BYTE).add(cfhead_Signature as usize)) != 0x4643534d as DWORD
    {
        WARN!("cabinet signature not present\n");
        return (FALSE) as BOOL;
    }

    /* Ignore the number of folders and files and the set and cabinet IDs */

    /* check the header revision */
    if (buf[cfhead_MajorVersion as usize] > 1 as BYTE)
        || (buf[cfhead_MajorVersion as usize] == 1 as BYTE
            && buf[cfhead_MinorVersion as usize] > 3 as BYTE)
    {
        WARN!("cabinet format version > 1.3\n");
        return (FALSE) as BOOL;
    }

    /* pull the flags out */
    flags = EndGetI16!((&raw mut buf as *mut BYTE).add(cfhead_Flags as usize)) as USHORT;

    if (flags as core::ffi::c_int & (cfheadRESERVE_PRESENT as i32)) == 0 {
        TRACE!("no header present, not signed\n");
        return (FALSE) as BOOL;
    }

    if (ReadFile(
        (*pSubjectInfo).hFile,
        &raw mut buf as *mut BYTE as PVOID,
        cfheadext_SIZEOF as DWORD,
        &raw mut dwRead,
        core::ptr::null_mut::<_OVERLAPPED>(),
    ) == 0)
        || (dwRead != cfheadext_SIZEOF as DWORD)
    {
        ERR!("bunk reserve-sizes?\n");
        return FALSE as BOOL;
    }

    header_resv = EndGetI16!((&raw mut buf as *mut BYTE).add(cfheadext_HeaderReserved as usize))
        as core::ffi::c_int;
    if header_resv == 0 {
        TRACE!("no header_resv, not signed\n");
        return FALSE as BOOL;
    } else if header_resv < cfsigninfo_SIZEOF as core::ffi::c_int {
        TRACE!("header_resv too small, not signed\n");
        return FALSE as BOOL;
    }

    if header_resv > 60000 {
        WARN!("WARNING; header reserved space > 60000\n");
    }

    if (ReadFile(
        (*pSubjectInfo).hFile,
        &raw mut buf as *mut BYTE as PVOID,
        cfsigninfo_SIZEOF as DWORD,
        &raw mut dwRead,
        core::ptr::null_mut::<_OVERLAPPED>(),
    ) == 0)
        || (dwRead != cfsigninfo_SIZEOF as DWORD)
    {
        ERR!("couldn't read reserve\n");
        return FALSE as BOOL;
    }

    cert_offset = EndGetI32!((&raw mut buf as *mut BYTE).add(cfsigninfo_CertOffset as usize));
    cert_size = EndGetI32!((&raw mut buf as *mut BYTE).add(cfsigninfo_CertSize as usize));

    /* The redundant checks are to avoid wraparound */
    if (cert_offset > cabsize as DWORD)
        || (cert_size > cabsize as DWORD)
        || (cert_offset.wrapping_add(cert_size) > cabsize as DWORD)
    {
        WARN!("offset beyond file, not attempting to read\n");
        return FALSE as BOOL;
    }

    SetFilePointer(
        (*pSubjectInfo).hFile,
        base_offset,
        core::ptr::null_mut::<LONG>(),
        SEEK_SET as DWORD,
    );
    if pbSignedDataMsg.is_null() {
        *pcbSignedDataMsg = cert_size;
        return TRUE as BOOL;
    }
    if *pcbSignedDataMsg < cert_size {
        *pcbSignedDataMsg = cert_size;
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        return FALSE as BOOL;
    }
    if SetFilePointer(
        (*pSubjectInfo).hFile,
        cert_offset as LONG,
        core::ptr::null_mut::<LONG>(),
        SEEK_SET as DWORD,
    ) == INVALID_SET_FILE_POINTER
    {
        ERR!("couldn't seek to cert location\n");
        return FALSE as BOOL;
    }
    if (ReadFile(
        (*pSubjectInfo).hFile,
        pbSignedDataMsg as PVOID,
        cert_size,
        &raw mut dwRead,
        core::ptr::null_mut::<_OVERLAPPED>(),
    ) == 0)
        || (dwRead != cert_size)
    {
        ERR!("couldn't read cert\n");
        SetFilePointer(
            (*pSubjectInfo).hFile,
            base_offset,
            core::ptr::null_mut::<LONG>(),
            SEEK_SET as DWORD,
        );
        return FALSE as BOOL;
    }
    /* The encoding of the files I've seen appears to be in ASN.1
     * format, and there isn't a field indicating the type, so assume it
     * always is.
     */
    *pdwEncodingType = (X509_ASN_ENCODING | PKCS_7_ASN_ENCODING) as DWORD;
    /* Restore base offset */
    SetFilePointer(
        (*pSubjectInfo).hFile,
        base_offset,
        core::ptr::null_mut::<LONG>(),
        SEEK_SET as DWORD,
    );
    return TRUE as BOOL;
}

unsafe extern "C" fn WINTRUST_GetSignedMsgFromCatFile(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pdwEncodingType: *mut DWORD,
    dwIndex: DWORD,
    pcbSignedDataMsg: *mut DWORD,
    pbSignedDataMsg: *mut BYTE,
) -> BOOL {
    let mut ret: BOOL;

    if pbSignedDataMsg.is_null() {
        *pcbSignedDataMsg = GetFileSize((*pSubjectInfo).hFile, core::ptr::null_mut::<DWORD>());
        ret = (TRUE) as BOOL;
    } else {
        let len: DWORD = GetFileSize((*pSubjectInfo).hFile, core::ptr::null_mut::<DWORD>());

        if *pcbSignedDataMsg < len {
            *pcbSignedDataMsg = len;
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
            ret = (FALSE) as BOOL;
        } else {
            ret = ReadFile(
                (*pSubjectInfo).hFile,
                pbSignedDataMsg as PVOID,
                len,
                pcbSignedDataMsg as PDWORD,
                core::ptr::null_mut::<_OVERLAPPED>(),
            );
            if ret != 0 {
                *pdwEncodingType = X509_ASN_ENCODING | PKCS_7_ASN_ENCODING;
            }
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptSIPGetSignedDataMsg(pSubjectInfo: *mut SIP_SUBJECTINFO, pdwEncodingType: *mut DWORD, dwIndex: DWORD, pcbSignedDataMsg: *mut DWORD, pbSignedDataMsg: *mut BYTE) -> BOOL {
    let mut ret: BOOL = 0;
    TRACE!("(%p %p %ld %p %p)\n", pSubjectInfo, pdwEncodingType, dwIndex, pcbSignedDataMsg, pbSignedDataMsg);
    if pSubjectInfo.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    if memcmp((*pSubjectInfo).pgSubjectType as *const core::ffi::c_void, core::ptr::addr_of!(unknown) as *const core::ffi::c_void, core::mem::size_of::<GUID>() as usize) == 0 {
        ret = WINTRUST_GetSignedMsgFromPEFile(pSubjectInfo, pdwEncodingType, dwIndex, pcbSignedDataMsg, pbSignedDataMsg);
    } else if memcmp((*pSubjectInfo).pgSubjectType as *const core::ffi::c_void, core::ptr::addr_of!(cabGUID) as *const core::ffi::c_void, core::mem::size_of::<GUID>() as usize) == 0 {
        ret = WINTRUST_GetSignedMsgFromCabFile(pSubjectInfo, pdwEncodingType, dwIndex, pcbSignedDataMsg, pbSignedDataMsg);
    } else if memcmp((*pSubjectInfo).pgSubjectType as *const core::ffi::c_void, core::ptr::addr_of!(catGUID) as *const core::ffi::c_void, core::mem::size_of::<GUID>() as usize) == 0 {
        ret = WINTRUST_GetSignedMsgFromCatFile(pSubjectInfo, pdwEncodingType, dwIndex, pcbSignedDataMsg, pbSignedDataMsg);
    } else {
        FIXME!("unimplemented for subject type %s\n", debugstr_guid((*pSubjectInfo).pgSubjectType));
        ret = (FALSE) as BOOL;
    }
    TRACE!("returning %d\n", ret);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CryptSIPPutSignedDataMsg(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pdwEncodingType: DWORD,
    pdwIndex: *mut DWORD,
    cbSignedDataMsg: DWORD,
    pbSignedDataMsg: *mut BYTE,
) -> BOOL {
    if pSubjectInfo.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if memcmp(
        (*pSubjectInfo).pgSubjectType as *const core::ffi::c_void,
        core::ptr::addr_of!(unknown) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>() as usize,
    ) == 0
    {
        return WINTRUST_PutSignedMsgToPEFile(
            pSubjectInfo,
            pdwEncodingType,
            pdwIndex,
            cbSignedDataMsg,
            pbSignedDataMsg,
        );
    } else {
        FIXME!(
            "unimplemented for subject type %s\n",
            debugstr_guid((*pSubjectInfo).pgSubjectType)
        );
    }

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CryptSIPRemoveSignedDataMsg(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    dwIndex: DWORD,
) -> BOOL {
    // FIXME("(%p %ld) stub\n", pSubjectInfo, dwIndex);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CryptSIPVerifyIndirectData(
    pSubjectInfo: *mut SIP_SUBJECTINFO,
    pIndirectData: *mut SIP_INDIRECT_DATA,
) -> BOOL {
    // FIXME("(%p %p) stub\n", pSubjectInfo, pIndirectData);
    (FALSE as i32)
}
