use crate::wininet::internet::InternetCrackUrlA;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_29AA8EF8D9BB: [u16; 7] = [0x005Bu16, 0x0025, 0x0075, 0x005D, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_29FDA6521DF6: [u16; 16] = [
    0x0025u16, 0x0073, 0x0069, 0x006E, 0x0064, 0x0065, 0x0078, 0x002E, 0x0064, 0x0061,
    0x0074, 0x005F, 0x0025, 0x006C, 0x0075, 0x0000,
];
pub static RUSTCONV_WSTR_6CE4B9173A94: [u16; 10] = [0x0069u16, 0x006E, 0x0064, 0x0065, 0x0078, 0x002E, 0x0064, 0x0061, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_78A318CD2CEB: [u16; 12] = [
    0x0048u16, 0x0069, 0x0073, 0x0074, 0x006F, 0x0072, 0x0079, 0x002E, 0x0049, 0x0045,
    0x0035, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9CBB7A7CE1D9: [u16; 11] = [
    0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x004C, 0x0069, 0x006D, 0x0069, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_A2150E0F7564: [u16; 74] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074,
    0x0020, 0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x005C,
    0x0043, 0x0061, 0x0063, 0x0068, 0x0065, 0x005C, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_WSTR_D9F4B9D4AB51: [u16; 12] = [
    0x0043u16, 0x006F, 0x006E, 0x0074, 0x0065, 0x006E, 0x0074, 0x002E, 0x0049, 0x0045,
    0x0035, 0x0000,
];
pub static RUSTCONV_WSTR_E8E866C912C2: [u16; 12] = [
    0x0055u16, 0x0053, 0x0045, 0x0052, 0x0050, 0x0052, 0x004F, 0x0046, 0x0049, 0x004C,
    0x0045, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const INTERNET_MAX_URL_LENGTH: usize = (INTERNET_MAX_SCHEME_LENGTH as usize)
    .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
    .wrapping_add(INTERNET_MAX_PATH_LENGTH as usize);

static mut urlcache_ver_prefix: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"WINE URLCache Ver \0")
};

static mut urlcache_ver: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"0.2012001\0") };

static mut UrlContainers: list = unsafe {
    list {
        next: &raw const UrlContainers as *mut list,
        prev: &raw const UrlContainers as *mut list,
    }
};

#[no_mangle]
pub static mut bDefaultContainersAdded: BOOL = (FALSE as i32);

static mut free_cache_running: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

static mut dll_unload_event: HANDLE =
    ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void;

// Wine debug channel (WINE_DEFAULT_DEBUG_CHANNEL(wininet)) is a macro that defines the
// per-file TRACE channel; it is provided by the crate's debug macros and is not emitted here.

pub const ENTRY_START_OFFSET: DWORD = 0x4000;

pub const DIR_LENGTH: usize = 8;

pub const MAX_DIR_NO: usize = 0x20;

pub const BLOCKSIZE: DWORD = 128;

pub const HASHTABLE_SIZE: usize = 448;

pub const HASHTABLE_NUM_ENTRIES: usize = 64; /* this needs to be power of 2, that divides HASHTABLE_SIZE */

pub const HASHTABLE_BLOCKSIZE: usize = HASHTABLE_SIZE / HASHTABLE_NUM_ENTRIES;

pub const ALLOCATION_TABLE_OFFSET: usize = 0x250;

pub const ALLOCATION_TABLE_SIZE: usize = ENTRY_START_OFFSET as usize - ALLOCATION_TABLE_OFFSET;

pub const MIN_BLOCK_NO: DWORD = 0x80;

pub const MAX_BLOCK_NO: DWORD = (ALLOCATION_TABLE_SIZE * 8) as DWORD; // CHAR_BIT

pub const HASHTABLE_URL: usize = 0;

pub const HASHTABLE_DEL: usize = 1;

pub const HASHTABLE_LOCK: usize = 2;

pub const HASHTABLE_FREE: usize = 3;

pub const HASHTABLE_REDR: usize = 5;

pub const HASHTABLE_FLAG_BITS: usize = 6;

pub const PENDING_DELETE_CACHE_ENTRY: u32 = 0x00400000;

pub const INSTALLED_CACHE_ENTRY: u32 = 0x10000000;

pub const GET_INSTALLED_ENTRY: u32 = 0x200;

pub const CACHE_CONTAINER_NO_SUBDIR: u32 = 0xFE;

pub const CACHE_HEADER_DATA_ROOT_LEAK_OFFSET: u32 = 0x16;

pub const FILETIME_SECOND: u32 = 10000000;

pub const URL_SIGNATURE: u32 = 0x204C5255; // DWORD_SIG('U','R','L',' ')

pub const REDR_SIGNATURE: u32 = 0x52444552; // DWORD_SIG('R','E','D','R')

pub const LEAK_SIGNATURE: u32 = 0x4b41454c as u32; // DWORD_SIG('L','E','A','K')

pub const HASH_SIGNATURE: u32 = 0x48534148; // DWORD_SIG('H','A','S','H')

pub const URLCACHE_FIND_ENTRY_HANDLE_MAGIC: u32 = 0xF389ABCD;

#[repr(C)]
pub struct entry_header {
    pub signature: DWORD,
    pub blocks_used: DWORD, /* number of 128byte blocks used by this entry */
}

#[repr(C)]
pub struct entry_url {
    pub header: entry_header,
    pub modification_time: FILETIME,
    pub access_time: FILETIME,
    pub expire_date: WORD, /* expire date in dos format */
    pub expire_time: WORD, /* expire time in dos format */
    pub unk1: DWORD, /* usually zero */
    pub size: ULARGE_INTEGER, /* see INTERNET_CACHE_ENTRY_INFO::dwSizeLow/High */
    pub unk2: DWORD, /* usually zero */
    pub exempt_delta: DWORD, /* see INTERNET_CACHE_ENTRY_INFO::dwExemptDelta */
    pub unk3: DWORD, /* usually 0x60 */
    pub url_off: DWORD, /* offset of start of url from start of entry */
    pub cache_dir: BYTE, /* index of cache directory this url is stored in */
    pub unk4: BYTE, /* usually zero */
    pub unk5: WORD, /* usually 0x1010 */
    pub local_name_off: DWORD, /* offset of start of local filename from start of entry */
    pub cache_entry_type: DWORD, /* see INTERNET_CACHE_ENTRY_INFO::CacheEntryType */
    pub header_info_off: DWORD, /* offset of start of header info from start of entry */
    pub header_info_size: DWORD,
    pub file_extension_off: DWORD, /* offset of start of file extension from start of entry */
    pub sync_date: WORD, /* last sync date in dos format */
    pub sync_time: WORD, /* last sync time in dos format */
    pub hit_rate: DWORD, /* see INTERNET_CACHE_ENTRY_INFO::dwHitRate */
    pub use_count: DWORD, /* see INTERNET_CACHE_ENTRY_INFO::dwUseCount */
    pub write_date: WORD,
    pub write_time: WORD,
    pub unk7: DWORD, /* usually zero */
    pub unk8: DWORD, /* usually zero */
    /* packing to dword align start of next field */
    /* CHAR szSourceUrlName[]; (url) */
    /* packing to dword align start of next field */
    /* CHAR szLocalFileName[]; (local file name excluding path) */
    /* packing to dword align start of next field */
    /* CHAR szHeaderInfo[]; (header info) */
}

#[repr(C)]
pub struct hash_entry {
    pub key: DWORD,
    pub offset: DWORD,
}

#[repr(C)]
pub struct entry_hash_table {
    pub header: entry_header,
    pub next: DWORD,
    pub id: DWORD,
    pub hash_table: [hash_entry; HASHTABLE_SIZE],
}

#[repr(C)]
pub struct _directory_data {
    pub files_no: DWORD,
    pub name: [CHAR; DIR_LENGTH],
}

#[repr(C)]
pub struct urlcache_header {
    pub signature: [CHAR; 28],
    pub size: DWORD,
    pub hash_table_off: DWORD,
    pub capacity_in_blocks: DWORD,
    pub blocks_in_use: DWORD,
    pub unk1: DWORD,
    pub cache_limit: ULARGE_INTEGER,
    pub cache_usage: ULARGE_INTEGER,
    pub exempt_usage: ULARGE_INTEGER,
    pub dirs_no: DWORD,
    pub directory_data: [_directory_data; MAX_DIR_NO],
    pub options: [DWORD; 0x21],
    pub allocation_table: [BYTE; ALLOCATION_TABLE_SIZE],
}

#[repr(C)]
pub struct stream_handle {
    pub file: HANDLE,
    pub url: [CHAR; 1],
}

#[repr(C)]
pub struct cache_container {
    pub entry: list, /* part of a list */
    pub cache_prefix: *mut CHAR, /* string that has to be prefixed for this container to be used */
    pub path: LPWSTR, /* path to url container directory */
    pub mapping: HANDLE, /* handle of file mapping */
    pub file_size: DWORD, /* size of file when mapping was opened */
    pub mutex: HANDLE, /* handle of mutex */
    pub default_entry_type: DWORD,
}

#[repr(C)]
pub struct find_handle {
    pub magic: DWORD,
    pub url_search_pattern: *mut CHAR,
    pub container_idx: DWORD,
    pub hash_table_idx: DWORD,
    pub hash_entry_idx: DWORD,
}

// Truncated declarations at the end of the preamble ("INTERNETAPI HANDLE",
// "INTERNETAPI HANDLE", "INTERNETAPI GROUPID") have no identifier and are
// function prototypes only; nothing to emit here.

unsafe extern "C" fn strdupWtoUTF8(str: *const WCHAR) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if !str.is_null() {
        let size: DWORD = WideCharToMultiByte(
            CP_UTF8 as UINT,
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
                CP_UTF8 as UINT,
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

unsafe extern "C" fn urlcache_block_is_free(allocation_table: *mut BYTE, block_number: DWORD) -> BYTE {
    let mask: BYTE = (1 << (block_number % CHAR_BIT)) as BYTE;
    return (((*allocation_table.offset((block_number / CHAR_BIT) as isize)) & mask) == 0) as BYTE;
}

unsafe extern "C" fn urlcache_block_free(allocation_table: *mut BYTE, block_number: DWORD) {
    let mask: BYTE = !((1 as ::core::ffi::c_int) << (block_number % CHAR_BIT as DWORD)) as BYTE;
    let p: *mut BYTE = allocation_table.offset((block_number / CHAR_BIT as DWORD) as isize);
    *p = (*p as ::core::ffi::c_int & mask as ::core::ffi::c_int) as BYTE;
}

unsafe extern "C" fn urlcache_block_alloc(allocation_table: *mut BYTE, block_number: DWORD) {
    let mask: BYTE = (1 << (block_number % CHAR_BIT)) as BYTE;
    *allocation_table.add((block_number / CHAR_BIT) as usize) |= mask;
}

unsafe extern "C" fn urlcache_entry_alloc(
    header: *mut urlcache_header,
    blocks_needed: DWORD,
    entry: *mut *mut entry_header,
) -> DWORD {
    let mut block: DWORD;
    let mut block_size: DWORD;

    block = 0;
    while block < (*header).capacity_in_blocks {
        block_size = 0;
        while block_size < blocks_needed
            && block_size + block < (*header).capacity_in_blocks
            && urlcache_block_is_free(
                core::ptr::addr_of_mut!((*header).allocation_table) as *mut BYTE,
                block + block_size,
            ) != 0
        {
            block_size += 1;
        }

        if block_size == blocks_needed {
            let mut index: DWORD;

            index = 0;
            while index < blocks_needed {
                urlcache_block_alloc(
                    core::ptr::addr_of_mut!((*header).allocation_table) as *mut BYTE,
                    block + index,
                );
                index += 1;
            }

            *entry = (header as *mut BYTE)
                .add((ENTRY_START_OFFSET + (block * BLOCKSIZE)) as usize)
                as *mut entry_header;

            index = 0;
            while index < blocks_needed * (BLOCKSIZE as DWORD) / core::mem::size_of::<DWORD>() as DWORD {
                *(*entry as *mut DWORD).add(index as usize) = 0xdeadbeef;
                index += 1;
            }
            (**entry).blocks_used = blocks_needed;

            (*header).blocks_in_use += blocks_needed;
            return ERROR_SUCCESS;
        }
        block += block_size + 1;
    }

    return ERROR_HANDLE_DISK_FULL;
}

unsafe extern "C" fn urlcache_entry_free(mut header: *mut urlcache_header, mut entry: *mut entry_header) -> BOOL {
    let mut start_block: DWORD = 0;
    let mut block: DWORD = 0;
    start_block = ((entry as *mut BYTE).offset_from(header as *mut BYTE) as ::core::ffi::c_longlong as DWORD)
        .wrapping_sub(ENTRY_START_OFFSET as DWORD)
        .wrapping_div(BLOCKSIZE as DWORD);
    block = start_block;
    while block < start_block.wrapping_add((*entry).blocks_used) {
        urlcache_block_free(core::ptr::addr_of_mut!((*header).allocation_table) as *mut BYTE, block);
        block = block.wrapping_add(1);
    }
    (*header).blocks_in_use = (*header).blocks_in_use.wrapping_sub((*entry).blocks_used);
    return TRUE as BOOL;
}

unsafe extern "C" fn urlcache_create_hash_table(
    mut header: *mut urlcache_header,
    mut hash_table_prev: *mut entry_hash_table,
    mut hash_table: *mut *mut entry_hash_table,
) -> DWORD {
    let mut dwOffset: DWORD = 0;
    let mut error: DWORD = 0;
    let mut i: ::core::ffi::c_int = 0;

    error = urlcache_entry_alloc(header, 0x20 as DWORD, hash_table as *mut *mut entry_header);
    if error != ERROR_SUCCESS as DWORD {
        return error;
    }

    dwOffset = (*hash_table as *mut BYTE).offset_from(header as *mut BYTE) as ::core::ffi::c_longlong as DWORD;

    if !hash_table_prev.is_null() {
        (*hash_table_prev).next = dwOffset;
    } else {
        (*header).hash_table_off = dwOffset;
    }

    (**hash_table).header.signature = HASH_SIGNATURE as DWORD;
    (**hash_table).next = 0 as DWORD;
    (**hash_table).id = if !hash_table_prev.is_null() {
        (*hash_table_prev).id.wrapping_add(1 as DWORD)
    } else {
        0 as DWORD
    };

    i = 0 as ::core::ffi::c_int;
    while i < (HASHTABLE_SIZE as i32) {
        (**hash_table).hash_table[i as usize].offset = HASHTABLE_FREE as DWORD;
        (**hash_table).hash_table[i as usize].key = HASHTABLE_FREE as DWORD;
        i += 1;
    }

    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn cache_container_create_object_name(mut lpszPath: LPWSTR, mut replace: WCHAR) {
    while *lpszPath != 0 {
        if *lpszPath as ::core::ffi::c_int == '\\' as i32 {
            *lpszPath = replace;
        }
        lpszPath = lpszPath.offset(1);
    }
}

unsafe extern "C" fn cache_container_map_index(mut file: HANDLE, mut path: *const WCHAR, mut size: DWORD, mut validate: *mut BOOL) -> HANDLE {
    let mut mapping_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut mapping: HANDLE = core::ptr::null_mut();

    wsprintfW(mapping_name.as_mut_ptr(), RUSTCONV_WSTR_29FDA6521DF6.as_ptr(), path, size);
    cache_container_create_object_name(mapping_name.as_mut_ptr(), '_' as WCHAR);

    mapping = OpenFileMappingW(FILE_MAP_WRITE as DWORD, FALSE as BOOL, mapping_name.as_ptr());
    if !mapping.is_null() {
        if !validate.is_null() {
            *validate = FALSE as BOOL;
        }
        return mapping;
    }

    if !validate.is_null() {
        *validate = TRUE as BOOL;
    }
    return CreateFileMappingW(file, core::ptr::null_mut(), PAGE_READWRITE as DWORD, 0 as DWORD, 0 as DWORD, mapping_name.as_ptr());
}

unsafe extern "C" fn cache_container_set_size(
    container: *mut cache_container,
    file: HANDLE,
    blocks_no: DWORD,
) -> DWORD {
    let file_size: DWORD = FILE_SIZE!(blocks_no);
    let mut dir_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut dir_name: *mut WCHAR = core::ptr::null_mut();
    let mut hashtable_entry: *mut entry_hash_table = core::ptr::null_mut();
    let mut header: *mut urlcache_header = core::ptr::null_mut();
    let mut mapping: HANDLE = core::ptr::null_mut();
    let mut ft: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut key: HKEY = core::ptr::null_mut();
    let mut i: i32 = 0;
    let mut j: i32 = 0;

    if SetFilePointer(
        file,
        file_size as LONG,
        core::ptr::null_mut(),
        FILE_BEGIN as DWORD,
    ) == INVALID_SET_FILE_POINTER as DWORD
    {
        return GetLastError();
    }

    if SetEndOfFile(file) == 0 {
        return GetLastError();
    }

    mapping = cache_container_map_index(
        file,
        (*container).path as *const WCHAR,
        file_size,
        core::ptr::null_mut(),
    );
    if mapping.is_null() {
        return GetLastError();
    }

    header = MapViewOfFile(
        mapping,
        FILE_MAP_WRITE as DWORD,
        0 as DWORD,
        0 as DWORD,
        0 as SIZE_T,
    ) as *mut urlcache_header;
    if header.is_null() {
        CloseHandle(mapping);
        return GetLastError();
    }

    if blocks_no != MIN_BLOCK_NO as DWORD {
        if file_size > (*header).size {
            memset(
                (header as *mut core::ffi::c_char).offset((*header).size as isize)
                    as *mut core::ffi::c_void,
                0 as i32,
                file_size.wrapping_sub((*header).size) as size_t,
            );
        }
        (*header).size = file_size;
        (*header).capacity_in_blocks = blocks_no;

        UnmapViewOfFile(header as LPCVOID);
        CloseHandle((*container).mapping);
        (*container).mapping = mapping;
        (*container).file_size = file_size;
        return ERROR_SUCCESS as DWORD;
    }

    memset(
        header as *mut core::ffi::c_void,
        0 as i32,
        file_size as size_t,
    );
    /* First set some constants and defaults in the header */
    memcpy(
        core::ptr::addr_of_mut!((*header).signature) as *mut core::ffi::c_char
            as *mut core::ffi::c_void,
        core::ptr::addr_of!(urlcache_ver_prefix) as *const core::ffi::c_char
            as *const core::ffi::c_void,
        core::mem::size_of::<[core::ffi::c_char; 19]>()
            - (1 as usize),
    );
    memcpy(
        (core::ptr::addr_of_mut!((*header).signature) as *mut core::ffi::c_char)
            .add(core::mem::size_of::<[core::ffi::c_char; 19]>()
                - (1 as usize)) as *mut core::ffi::c_void,
        core::ptr::addr_of!(urlcache_ver) as *const core::ffi::c_char
            as *const core::ffi::c_void,
        core::mem::size_of::<[core::ffi::c_char; 10]>()
            - (1 as usize),
    );
    (*header).size = file_size;
    (*header).capacity_in_blocks = blocks_no;
    /* 127MB - taken from default for Windows 2000 */
    (*header).cache_limit.QuadPart = 0x07ff5400 as ULONGLONG;
    /* Copied from a Windows 2000 cache index */
    (*header).dirs_no = (if (*container).default_entry_type == NORMAL_CACHE_ENTRY as DWORD {
        4 as DWORD
    } else {
        0 as DWORD
    }) as DWORD;

    /* If the registry has a cache size set, use the registry value */
    if RegOpenKeyW(
        HKEY_CURRENT_USER,
        RUSTCONV_WSTR_A2150E0F7564.as_ptr(),
        core::ptr::addr_of_mut!(key),
    ) == ERROR_SUCCESS as LSTATUS
    {
        let mut dw: DWORD = 0;
        let mut len: DWORD = core::mem::size_of::<DWORD>() as DWORD;
        let mut keytype: DWORD = 0;

        if RegQueryValueExW(
            key,
            RUSTCONV_WSTR_9CBB7A7CE1D9.as_ptr(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(keytype),
            core::ptr::addr_of_mut!(dw) as LPBYTE,
            core::ptr::addr_of_mut!(len),
        ) == ERROR_SUCCESS as LSTATUS
            && keytype == REG_DWORD as DWORD
        {
            (*header).cache_limit.QuadPart =
                (dw as ULONGLONG).wrapping_mul(1024 as ULONGLONG);
        }
        RegCloseKey(key);
    }

    urlcache_create_hash_table(
        header,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(hashtable_entry),
    );

    /* Last step - create the directories */
    lstrcpyW(
        core::ptr::addr_of_mut!(dir_path) as LPWSTR,
        (*container).path as LPCWSTR,
    );
    dir_name = (core::ptr::addr_of_mut!(dir_path) as *mut WCHAR).offset(
        lstrlenW(core::ptr::addr_of_mut!(dir_path) as *mut WCHAR as LPCWSTR)
            as isize,
    );
    *dir_name.offset(8 as isize) = 0 as WCHAR;

    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(ft));

    i = 0 as i32;
    while (i as DWORD) < (*header).dirs_no {
        (*header).directory_data[i as usize].files_no = 0 as DWORD;
        j = 0 as i32;
        loop {
            let mut n: ULONGLONG = ft.dwHighDateTime as ULONGLONG;
            let mut k: i32;

            /* Generate a file name to attempt to create.
             * This algorithm will create what will appear
             * to be random and unrelated directory names
             * of up to 9 characters in length.
             */
            n <<= 32;
            n = n.wrapping_add(ft.dwLowDateTime as ULONGLONG);
            n ^= ((i as ULONGLONG) << 56)
                | ((j as ULONGLONG) << 48);

            k = 0 as i32;
            while k < 8 as i32 {
                let r: i32 = n.wrapping_rem(36 as ULONGLONG) as i32;

                /* Dividing by a prime greater than 36 helps
                 * with the appearance of randomness
                 */
                n = n.wrapping_div(37 as ULONGLONG);

                if r < 10 as i32 {
                    *dir_name.offset(k as isize) = ('0' as i32 + r) as WCHAR;
                } else {
                    *dir_name.offset(k as isize) =
                        ('A' as i32 + (r - 10 as i32)) as WCHAR;
                }
                k += 1;
            }

            if CreateDirectoryW(
                core::ptr::addr_of_mut!(dir_path) as *mut WCHAR as LPCWSTR,
                0 as *mut _SECURITY_ATTRIBUTES,
            ) != 0
            {
                /* The following is OK because we generated an
                 * 8 character directory name made from characters
                 * [A-Z0-9], which are equivalent for all code
                 * pages and for UTF-16
                 */
                k = 0 as i32;
                while k < 8 as i32 {
                    (*header).directory_data[i as usize].name[k as usize] =
                        *dir_name.offset(k as isize) as core::ffi::c_char;
                    k += 1;
                }
                break;
            } else {
                if j >= 255 as i32 {
                    /* Give up. The most likely cause of this
                     * is a full disk, but whatever the cause
                     * is, it should be more than apparent that
                     * we won't succeed.
                     */
                    UnmapViewOfFile(header as LPCVOID);
                    CloseHandle(mapping);
                    return GetLastError();
                }
                j += 1;
            }
        }
        i += 1;
    }

    UnmapViewOfFile(header as LPCVOID);
    CloseHandle((*container).mapping);
    (*container).mapping = mapping;
    (*container).file_size = file_size;
    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn cache_container_is_valid(header: *mut urlcache_header, file_size: DWORD) -> BOOL {
    let mut allocation_size: DWORD = 0;
    let mut count_bits: DWORD = 0;
    let mut i: DWORD = 0;

    if file_size < FILE_SIZE!(MIN_BLOCK_NO) {
        return (FALSE) as BOOL;
    }

    if file_size != (*header).size {
        return (FALSE) as BOOL;
    }

    if memcmp(
        core::ptr::addr_of_mut!((*header).signature) as *const core::ffi::c_void,
        core::ptr::addr_of!(urlcache_ver_prefix) as *const core::ffi::c_void,
        core::mem::size_of::<[core::ffi::c_char; 19]>() - 1,
    ) == 0
        && memcmp(
            (core::ptr::addr_of_mut!((*header).signature) as *mut core::ffi::c_char)
                .offset((core::mem::size_of::<[core::ffi::c_char; 19]>() - 1) as isize)
                as *const core::ffi::c_void,
            core::ptr::addr_of!(urlcache_ver) as *const core::ffi::c_void,
            core::mem::size_of::<[core::ffi::c_char; 10]>() - 1,
        ) != 0
    {
        return (FALSE) as BOOL;
    }

    if FILE_SIZE!((*header).capacity_in_blocks) != file_size {
        return (FALSE) as BOOL;
    }

    allocation_size = 0;
    i = 0;
    while i < (*header).capacity_in_blocks / 8 {
        count_bits = (*header).allocation_table[i as usize] as DWORD;
        while count_bits != 0 {
            if count_bits & 1 != 0 {
                allocation_size = allocation_size.wrapping_add(1);
            }
            count_bits >>= 1;
        }
        i = i.wrapping_add(1);
    }
    if allocation_size != (*header).blocks_in_use {
        return (FALSE) as BOOL;
    }

    while i < (ALLOCATION_TABLE_SIZE) as _ {
        if (*header).allocation_table[i as usize] != 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn cache_container_open_index(container: *mut cache_container, mut blocks_no: DWORD) -> DWORD {
    let mut file: HANDLE;
    let mut index_path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut file_size: DWORD;
    let mut validate: BOOL = 0;

    WaitForSingleObject((*container).mutex, INFINITE);

    if !(*container).mapping.is_null() {
        ReleaseMutex((*container).mutex);
        return ERROR_SUCCESS;
    }

    lstrcpyW(core::ptr::addr_of_mut!(index_path) as LPWSTR, (*container).path as LPCWSTR);
    lstrcatW(core::ptr::addr_of_mut!(index_path) as LPWSTR, RUSTCONV_WSTR_6CE4B9173A94.as_ptr() as LPCWSTR);

    file = CreateFileW(
        core::ptr::addr_of_mut!(index_path) as *mut WCHAR as LPCWSTR,
        (GENERIC_READ | GENERIC_WRITE),
        (FILE_SHARE_READ | FILE_SHARE_WRITE),
        core::ptr::null_mut(),
        OPEN_ALWAYS,
        0,
        NULL,
    );
    if file == INVALID_HANDLE_VALUE {
        /* Maybe the directory wasn't there? Try to create it */
        if CreateDirectoryW((*container).path as LPCWSTR, core::ptr::null_mut()) != 0 {
            file = CreateFileW(
                core::ptr::addr_of_mut!(index_path) as *mut WCHAR as LPCWSTR,
                (GENERIC_READ | GENERIC_WRITE),
                (FILE_SHARE_READ | FILE_SHARE_WRITE),
                core::ptr::null_mut(),
                OPEN_ALWAYS,
                0,
                NULL,
            );
        }
    }
    if file == INVALID_HANDLE_VALUE {
        ReleaseMutex((*container).mutex);
        return GetLastError();
    }

    file_size = GetFileSize(file, core::ptr::null_mut());
    if file_size == INVALID_FILE_SIZE {
        CloseHandle(file);
        ReleaseMutex((*container).mutex);
        return GetLastError();
    }

    if blocks_no < (MIN_BLOCK_NO as DWORD) {
        blocks_no = (MIN_BLOCK_NO as u32);
    } else if blocks_no > (MAX_BLOCK_NO) as _ {
        blocks_no = (MAX_BLOCK_NO) as _;
    }

    if file_size < FILE_SIZE!(blocks_no) {
        let ret: DWORD = cache_container_set_size(container, file, blocks_no);
        CloseHandle(file);
        ReleaseMutex((*container).mutex);
        return ret;
    }

    (*container).file_size = file_size;
    (*container).mapping = cache_container_map_index(
        file,
        (*container).path as *const WCHAR,
        file_size,
        core::ptr::addr_of_mut!(validate),
    );
    CloseHandle(file);
    if !(*container).mapping.is_null() && validate != 0 {
        let mut header: *mut urlcache_header = MapViewOfFile(
            (*container).mapping,
            FILE_MAP_WRITE,
            0,
            0,
            0,
        ) as *mut urlcache_header;

        if !header.is_null() && cache_container_is_valid(header, file_size) == 0 {
            WARN!("detected old or broken index.dat file\n");
            UnmapViewOfFile(header as LPCVOID);
            FreeUrlCacheSpaceW((*container).path as LPCWSTR, 100, 0);
        } else if !header.is_null() {
            UnmapViewOfFile(header as LPCVOID);
        } else {
            CloseHandle((*container).mapping);
            (*container).mapping = NULL as HANDLE;
        }
    }

    if (*container).mapping.is_null() {
        ERR!("Couldn't create file mapping (error is %ld)\n", GetLastError());
        ReleaseMutex((*container).mutex);
        return GetLastError();
    }

    ReleaseMutex((*container).mutex);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn cache_container_close_index(pContainer: *mut cache_container) {
    CloseHandle((*pContainer).mapping);
    (*pContainer).mapping = core::ptr::null_mut();
}

unsafe extern "C" fn cache_containers_add(cache_prefix: *const ::core::ffi::c_char, path: LPCWSTR, default_entry_type: DWORD, mutex_name: LPWSTR) -> BOOL {
    let mut pContainer: *mut cache_container = malloc(core::mem::size_of::<cache_container>()) as *mut cache_container;
    let mut cache_prefix_len: ::core::ffi::c_int = strlen(cache_prefix) as ::core::ffi::c_int;

    if pContainer.is_null() {
        return (FALSE) as BOOL;
    }

    (*pContainer).mapping = core::ptr::null_mut();
    (*pContainer).file_size = 0;
    (*pContainer).default_entry_type = default_entry_type;

    (*pContainer).path = wcsdup(path as *const WCHAR) as LPWSTR;
    if (*pContainer).path.is_null() {
        free(pContainer as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    (*pContainer).cache_prefix = malloc((cache_prefix_len + 1) as usize) as *mut ::core::ffi::c_char;
    if (*pContainer).cache_prefix.is_null() {
        free((*pContainer).path as *mut ::core::ffi::c_void);
        free(pContainer as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    memcpy(
        (*pContainer).cache_prefix as *mut ::core::ffi::c_void,
        cache_prefix as *const ::core::ffi::c_void,
        (cache_prefix_len + 1) as usize,
    );

    CharLowerW(mutex_name);
    cache_container_create_object_name(mutex_name, '!' as WCHAR);

    (*pContainer).mutex = CreateMutexW(core::ptr::null_mut(), (FALSE) as BOOL, mutex_name as LPCWSTR);
    if (*pContainer).mutex.is_null() {
        ERR!("couldn't create mutex (error is %ld)\n", GetLastError());
        free((*pContainer).path as *mut ::core::ffi::c_void);
        free(pContainer as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    list_add_head(core::ptr::addr_of_mut!(UrlContainers), core::ptr::addr_of_mut!((*pContainer).entry));

    return (TRUE) as BOOL;
}

unsafe extern "C" fn cache_container_delete_container(pContainer: *mut cache_container) {
    list_remove(core::ptr::addr_of_mut!((*pContainer).entry));

    cache_container_close_index(pContainer);
    CloseHandle((*pContainer).mutex);
    free((*pContainer).path as *mut core::ffi::c_void);
    free((*pContainer).cache_prefix as *mut core::ffi::c_void);
    free(pContainer as *mut core::ffi::c_void);
}

unsafe extern "C" fn cache_containers_init() {
    #[allow(non_camel_case_types, non_snake_case)]
    struct C2RustUnnamed_20 {
        nFolder: i32,
        shpath_suffix: *const u16,
        cache_prefix: *const core::ffi::c_char,
        default_entry_type: DWORD,
    }
    static mut DefaultContainerData: [C2RustUnnamed_20; 3] = [
        C2RustUnnamed_20 {
            nFolder: (CSIDL_INTERNET_CACHE as i32),
            shpath_suffix: RUSTCONV_WSTR_D9F4B9D4AB51.as_ptr(),
            cache_prefix: b"\0".as_ptr() as *const core::ffi::c_char,
            default_entry_type: NORMAL_CACHE_ENTRY,
        },
        C2RustUnnamed_20 {
            nFolder: (CSIDL_HISTORY as i32),
            shpath_suffix: RUSTCONV_WSTR_78A318CD2CEB.as_ptr(),
            cache_prefix: b"Visited:\0".as_ptr() as *const core::ffi::c_char,
            default_entry_type: URLHISTORY_CACHE_ENTRY,
        },
        C2RustUnnamed_20 {
            nFolder: (CSIDL_COOKIES as i32),
            shpath_suffix: RUSTCONV_WSTR_96A296D224F2.as_ptr(),
            cache_prefix: b"Cookie:\0".as_ptr() as *const core::ffi::c_char,
            default_entry_type: COOKIE_CACHE_ENTRY,
        },
    ];
    let mut i: DWORD = 0;

    if GetEnvironmentVariableW(
        RUSTCONV_WSTR_E8E866C912C2.as_ptr(),
        core::ptr::null_mut(),
        0,
    ) == 0
        && GetLastError() == ERROR_ENVVAR_NOT_FOUND
    {
        ERR!("Environment variable 'USERPROFILE' does not exist!\n");
        return;
    }

    i = 0;
    while (i as usize) < (ARRAY_SIZE!(DefaultContainerData) as usize) {
        let mut wszCachePath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut wszMutexName: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut path_len: core::ffi::c_int = 0;
        let mut suffix_len: core::ffi::c_int = 0;
        let mut def_char: BOOL = 0;

        if SHGetSpecialFolderPathW(
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(wszCachePath) as LPWSTR,
            DefaultContainerData[i as usize].nFolder,
            (TRUE) as BOOL,
        ) == 0
        {
            ERR!("Couldn't get path for default container %lu\n", i);
        } else {
            path_len = lstrlenW(
                core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR as LPCWSTR,
            );
            suffix_len = lstrlenW(
                DefaultContainerData[i as usize].shpath_suffix as LPCWSTR,
            );
            if path_len + suffix_len + 2 > (MAX_PATH as i32) {
                ERR!("Path too long\n");
            } else {
                wszCachePath[path_len as usize] = '\\' as i32 as WCHAR;
                wszCachePath[(path_len + 1) as usize] =
                    0 as WCHAR;

                lstrcpyW(
                    core::ptr::addr_of_mut!(wszMutexName) as LPWSTR,
                    core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR as LPCWSTR,
                );

                if suffix_len != 0 {
                    memcpy(
                        (core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR)
                            .offset(path_len as isize)
                            .offset(1 as isize)
                            as *mut core::ffi::c_void,
                        DefaultContainerData[i as usize].shpath_suffix
                            as *const core::ffi::c_void,
                        ((suffix_len + 1) as usize)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                    );
                    wszCachePath[(path_len + suffix_len + 1) as usize] =
                        '\\' as i32 as WCHAR;
                    wszCachePath[(path_len + suffix_len + 2) as usize] =
                        '\0' as i32 as WCHAR;
                }

                if WideCharToMultiByte(
                    CP_ACP,
                    WC_NO_BEST_FIT_CHARS,
                    core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR as LPCWSTR,
                    path_len,
                    core::ptr::null_mut::<core::ffi::c_char>(),
                    0,
                    core::ptr::null::<core::ffi::c_char>(),
                    core::ptr::addr_of_mut!(def_char),
                ) == 0
                    || def_char != 0
                {
                    let mut tmp: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

                    path_len = GetShortPathNameW(
                        core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR as LPCWSTR,
                        core::ptr::addr_of_mut!(tmp) as LPWSTR,
                        MAX_PATH,
                    ) as core::ffi::c_int;
                    if path_len == 0
                        || WideCharToMultiByte(
                            CP_ACP,
                            WC_NO_BEST_FIT_CHARS,
                            core::ptr::addr_of_mut!(tmp) as *mut WCHAR as LPCWSTR,
                            path_len,
                            core::ptr::null_mut::<core::ffi::c_char>(),
                            0,
                            core::ptr::null::<core::ffi::c_char>(),
                            core::ptr::addr_of_mut!(def_char),
                        ) == 0
                        || def_char != 0
                    {
                        ERR!("Can't create container path accessible by ANSI functions\n");
                    } else {
                        memcpy(
                            core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR
                                as *mut core::ffi::c_void,
                            core::ptr::addr_of_mut!(tmp) as *mut WCHAR
                                as *const core::ffi::c_void,
                            ((path_len + 1) as usize)
                                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                        );
                    }
                }

                cache_containers_add(
                    DefaultContainerData[i as usize].cache_prefix,
                    core::ptr::addr_of_mut!(wszCachePath) as *mut WCHAR as LPCWSTR,
                    DefaultContainerData[i as usize].default_entry_type,
                    core::ptr::addr_of_mut!(wszMutexName) as LPWSTR,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    bDefaultContainersAdded = (TRUE as i32);
}

unsafe extern "C" fn cache_containers_free() {
    while list_empty(&raw mut UrlContainers) == 0 {
        cache_container_delete_container(
            (list_head(&raw mut UrlContainers) as *mut u8)
                .sub(core::mem::offset_of!(cache_container, entry)) as *mut cache_container,
        );
    }
}

unsafe extern "C" fn cache_containers_find(url: *const c_char, ret: *mut *mut cache_container) -> DWORD {
    let mut container: *mut cache_container;
    TRACE!("searching for prefix for URL: %s\n", debugstr_a(url));
    if url.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    if bDefaultContainersAdded == 0 {
        cache_containers_init();
    }
    container = ((*core::ptr::addr_of_mut!(UrlContainers)).next as *mut u8).offset(
        -(core::mem::offset_of!(cache_container, entry) as isize),
    ) as *mut cache_container;
    while core::ptr::addr_of_mut!((*container).entry) != core::ptr::addr_of_mut!(UrlContainers) {
        let mut prefix_len: c_int = strlen((*container).cache_prefix) as c_int;
        if strncmp((*container).cache_prefix, url, prefix_len as usize) == 0 {
            TRACE!("found container with prefix %s\n", debugstr_a((*container).cache_prefix));
            *ret = container;
            return ERROR_SUCCESS;
        }
        container = ((*container).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(cache_container, entry) as isize),
        ) as *mut cache_container;
    }
    ERR!("no container found\n");
    return ERROR_FILE_NOT_FOUND;
}

unsafe extern "C" fn cache_containers_enum(
    mut search_pattern: *mut ::core::ffi::c_char,
    mut index: DWORD,
    mut ret: *mut *mut cache_container,
) -> BOOL {
    let mut i: DWORD = 0;
    let mut container: *mut cache_container = ::core::ptr::null_mut::<cache_container>();
    WINE_TRACE!("searching for prefix: %s\n", debugstr_a(search_pattern));

    /* non-NULL search pattern only returns one container ever */
    if !search_pattern.is_null() && index > 0 {
        return (FALSE) as BOOL;
    }

    if bDefaultContainersAdded == 0 {
        cache_containers_init();
    }

    container = (UrlContainers.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(cache_container, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut cache_container;
    while &raw mut (*container).entry != &raw mut UrlContainers {
        if !search_pattern.is_null() {
            if strcmp((*container).cache_prefix, search_pattern) == 0 {
                WINE_TRACE!("found container with prefix %s\n", debugstr_a((*container).cache_prefix));
                *ret = container;
                return (TRUE) as BOOL;
            }
        } else if i == index {
            WINE_TRACE!("found container with prefix %s\n", debugstr_a((*container).cache_prefix));
            *ret = container;
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
        container = ((*container).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(cache_container, entry) as ::core::ffi::c_ulonglong as isize),
        ) as *mut cache_container;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn cache_container_lock_index(pContainer: *mut cache_container) -> *mut urlcache_header {
    let mut index: BYTE = 0;
    let mut pIndexData: LPVOID = core::ptr::null_mut();
    let mut pHeader: *mut urlcache_header = core::ptr::null_mut();
    let mut error: DWORD = 0;

    /* acquire mutex */
    WaitForSingleObject((*pContainer).mutex, INFINITE);

    pIndexData = MapViewOfFile(
        (*pContainer).mapping,
        FILE_MAP_WRITE,
        0,
        0,
        0,
    ) as LPVOID;

    if pIndexData.is_null() {
        ReleaseMutex((*pContainer).mutex);
        ERR!("Couldn't MapViewOfFile. Error: %ld\n", GetLastError());
        return core::ptr::null_mut();
    }
    pHeader = pIndexData as *mut urlcache_header;

    /* file has grown - we need to remap to prevent us getting
     * access violations when we try and access beyond the end
     * of the memory mapped file */
    if (*pHeader).size != (*pContainer).file_size {
        UnmapViewOfFile(pHeader as LPCVOID);
        cache_container_close_index(pContainer);
        error = cache_container_open_index(pContainer, (MIN_BLOCK_NO) as DWORD);
        if error != ERROR_SUCCESS {
            ReleaseMutex((*pContainer).mutex);
            SetLastError(error);
            return core::ptr::null_mut();
        }
        pIndexData = MapViewOfFile(
            (*pContainer).mapping,
            FILE_MAP_WRITE,
            0,
            0,
            0,
        ) as LPVOID;

        if pIndexData.is_null() {
            ReleaseMutex((*pContainer).mutex);
            ERR!("Couldn't MapViewOfFile. Error: %ld\n", GetLastError());
            return core::ptr::null_mut();
        }
        pHeader = pIndexData as *mut urlcache_header;
    }

    index = 0;
    while (index as DWORD) < (*pHeader).dirs_no {
        index = index.wrapping_add(1);
    }

    return pHeader;
}

unsafe extern "C" fn cache_container_unlock_index(pContainer: *mut cache_container, pHeader: *mut urlcache_header) -> BOOL {
    ReleaseMutex((*pContainer).mutex);
    return UnmapViewOfFile(pHeader as LPCVOID);
}

unsafe extern "C" fn urlcache_create_file_pathW(
    pContainer: *const cache_container,
    pHeader: *const urlcache_header,
    szLocalFileName: LPCSTR,
    Directory: BYTE,
    wszPath: LPWSTR,
    lpBufferSize: LPLONG,
    trunc_name: BOOL,
) -> BOOL {
    let mut nRequired: LONG;
    let path_len: ::core::ffi::c_int = lstrlenW((*pContainer).path as LPCWSTR);
    let file_name_len: ::core::ffi::c_int = MultiByteToWideChar(
        CP_ACP,
        0,
        szLocalFileName,
        -1,
        ::core::ptr::null_mut(),
        0,
    );
    if Directory != (CACHE_CONTAINER_NO_SUBDIR as BYTE) && Directory as DWORD >= (*pHeader).dirs_no {
        *lpBufferSize = 0;
        return (FALSE) as BOOL;
    }

    nRequired = (path_len + file_name_len).wrapping_mul(::core::mem::size_of::<WCHAR>() as ::core::ffi::c_int) as LONG;
    if Directory != (CACHE_CONTAINER_NO_SUBDIR as BYTE) {
        nRequired += ((DIR_LENGTH + 1) as LONG)
            * (::core::mem::size_of::<WCHAR>() as LONG);
    }
    if trunc_name != 0 && nRequired >= *lpBufferSize {
        nRequired = *lpBufferSize;
    }
    if nRequired <= *lpBufferSize {
        let mut dir_len: ::core::ffi::c_int;

        memcpy(
            wszPath as *mut ::core::ffi::c_void,
            (*pContainer).path as *const ::core::ffi::c_void,
            (path_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        );
        if Directory != (CACHE_CONTAINER_NO_SUBDIR as BYTE) {
            dir_len = MultiByteToWideChar(
                CP_ACP,
                0,
                ::core::ptr::addr_of!((*pHeader).directory_data[Directory as usize].name) as LPCSTR,
                (DIR_LENGTH as i32),
                wszPath.offset(path_len as isize),
                (DIR_LENGTH as i32),
            );
            *wszPath.offset((dir_len + path_len) as isize) = '\\' as WCHAR;
            dir_len += 1;
        } else {
            dir_len = 0;
        }
        MultiByteToWideChar(
            CP_ACP,
            0,
            szLocalFileName,
            -1,
            wszPath.offset((dir_len + path_len) as isize),
            (((*lpBufferSize as usize) / ::core::mem::size_of::<WCHAR>()) as usize)
                .wrapping_sub(dir_len as usize)
                .wrapping_sub(path_len as usize) as ::core::ffi::c_int,
        );
        *wszPath.offset(
            (((*lpBufferSize as usize) / ::core::mem::size_of::<WCHAR>()) as usize)
                .wrapping_sub(1 as usize) as isize,
        ) = 0;
        *lpBufferSize = nRequired;
        return (TRUE) as BOOL;
    }
    *lpBufferSize = nRequired;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn urlcache_create_file_pathA(
    mut pContainer: *const cache_container,
    mut pHeader: *const urlcache_header,
    mut szLocalFileName: LPCSTR,
    mut Directory: BYTE,
    mut szPath: LPSTR,
    mut lpBufferSize: LPLONG,
) -> BOOL {
    let mut nRequired: LONG = 0;
    let mut path_len: ::core::ffi::c_int = 0;
    let mut file_name_len: ::core::ffi::c_int = 0;
    let mut dir_len: ::core::ffi::c_int = 0;
    if Directory as ::core::ffi::c_int != (CACHE_CONTAINER_NO_SUBDIR as i32)
        && Directory as DWORD >= (*pHeader).dirs_no
    {
        *lpBufferSize = 0 as ::core::ffi::c_long;
        return (FALSE) as BOOL;
    }
    path_len = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        (*pContainer).path as LPCWSTR,
        -1,
        ::core::ptr::null_mut::<CHAR>(),
        0,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) - 1;
    file_name_len = strlen(szLocalFileName as *const ::core::ffi::c_char)
        .wrapping_add(1 as size_t) as ::core::ffi::c_int;
    if Directory as ::core::ffi::c_int != (CACHE_CONTAINER_NO_SUBDIR as i32) {
        dir_len = (DIR_LENGTH + 1) as i32;
    } else {
        dir_len = 0;
    }
    nRequired = ((path_len + dir_len + file_name_len) as usize)
        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        as LONG;
    if nRequired <= *lpBufferSize {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            (*pContainer).path as LPCWSTR,
            -1,
            szPath,
            path_len,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
        if dir_len != 0 {
            memcpy(
                szPath.offset(path_len as isize) as *mut ::core::ffi::c_void,
                &raw const (*(&raw const (*pHeader).directory_data as *const _directory_data)
                    .offset(Directory as isize))
                .name as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
                (dir_len - 1) as size_t,
            );
            *szPath.offset((path_len + dir_len - 1) as isize) =
                '\\' as i32 as CHAR;
        }
        memcpy(
            szPath.offset(path_len as isize).offset(dir_len as isize) as *mut ::core::ffi::c_void,
            szLocalFileName as *const ::core::ffi::c_void,
            file_name_len as size_t,
        );
        *lpBufferSize = nRequired as ::core::ffi::c_long;
        return (TRUE) as BOOL;
    }
    *lpBufferSize = nRequired as ::core::ffi::c_long;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn file_time_to_dos_date_time(
    mut ft: *const FILETIME,
    mut fatdate: *mut WORD,
    mut fattime: *mut WORD,
) {
    if (*ft).dwLowDateTime == 0 && (*ft).dwHighDateTime == 0 {
        *fattime = 0 as WORD;
        *fatdate = *fattime;
    } else {
        FileTimeToDosDateTime(ft, fatdate as LPWORD, fattime as LPWORD);
    }
}

unsafe extern "C" fn urlcache_delete_file(
    container: *const cache_container,
    header: *mut urlcache_header,
    url_entry: *mut entry_url,
) -> DWORD {
    let mut attr: WIN32_FILE_ATTRIBUTE_DATA = WIN32_FILE_ATTRIBUTE_DATA {
        dwFileAttributes: 0,
        ftCreationTime: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
        ftLastAccessTime: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
        ftLastWriteTime: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
        nFileSizeHigh: 0,
        nFileSizeLow: 0,
    };
    let mut path: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut path_size: LONG = core::mem::size_of::<[WCHAR; (MAX_PATH) as _]>() as LONG;
    let mut err: DWORD = 0;
    let mut date: WORD = 0;
    let mut time: WORD = 0;

    'succ: {
        if (*url_entry).local_name_off == 0 {
            break 'succ;
        }

        if urlcache_create_file_pathW(
            container,
            header,
            (url_entry as LPCSTR).add((*url_entry).local_name_off as usize),
            (*url_entry).cache_dir,
            core::ptr::addr_of_mut!(path) as LPWSTR,
            core::ptr::addr_of_mut!(path_size),
            (FALSE) as BOOL,
        ) == 0
        {
            break 'succ;
        }

        if GetFileAttributesExW(
            core::ptr::addr_of_mut!(path) as LPCWSTR,
            GetFileExInfoStandard,
            core::ptr::addr_of_mut!(attr) as PVOID,
        ) == 0
        {
            break 'succ;
        }
        file_time_to_dos_date_time(
            core::ptr::addr_of_mut!(attr.ftLastWriteTime),
            core::ptr::addr_of_mut!(date),
            core::ptr::addr_of_mut!(time),
        );
        if date != (*url_entry).write_date || time != (*url_entry).write_time {
            break 'succ;
        }

        err = if DeleteFileW(core::ptr::addr_of_mut!(path) as LPCWSTR) != 0 {
            ERROR_SUCCESS as DWORD
        } else {
            GetLastError() as DWORD
        };
        if err == ERROR_ACCESS_DENIED as DWORD || err == ERROR_SHARING_VIOLATION as DWORD {
            return err;
        }
    }

    // succ:
    if ((*url_entry).cache_dir as DWORD) < (*header).dirs_no {
        if (*header).directory_data[(*url_entry).cache_dir as usize].files_no != 0 {
            (*header).directory_data[(*url_entry).cache_dir as usize].files_no = (*header)
                .directory_data[(*url_entry).cache_dir as usize]
                .files_no
                .wrapping_sub(1);
        }
    }
    if ((*url_entry).cache_entry_type & (STICKY_CACHE_ENTRY as DWORD)) != 0 {
        if (*url_entry).size.QuadPart < (*header).exempt_usage.QuadPart {
            (*header).exempt_usage.QuadPart = (*header)
                .exempt_usage
                .QuadPart
                .wrapping_sub((*url_entry).size.QuadPart);
        } else {
            (*header).exempt_usage.QuadPart = (0) as ULONGLONG;
        }
    } else {
        if (*url_entry).size.QuadPart < (*header).cache_usage.QuadPart {
            (*header).cache_usage.QuadPart = (*header)
                .cache_usage
                .QuadPart
                .wrapping_sub((*url_entry).size.QuadPart);
        } else {
            (*header).cache_usage.QuadPart = (0) as ULONGLONG;
        }
    }

    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn urlcache_clean_leaked_entries(container: *mut cache_container, header: *mut urlcache_header) -> BOOL {
    let mut leak_off: *mut DWORD = core::ptr::null_mut::<DWORD>();
    let mut freed: BOOL = (FALSE as i32);

    leak_off = core::ptr::addr_of_mut!((*header).options).cast::<DWORD>().offset(CACHE_HEADER_DATA_ROOT_LEAK_OFFSET as isize) as *mut DWORD;
    while *leak_off != 0 {
        let mut url_entry: *mut entry_url = (header as LPBYTE).offset(*leak_off as isize) as *mut entry_url;

        if (urlcache_delete_file(container, header, url_entry) as HRESULT) >= 0 as HRESULT {
            *leak_off = (*url_entry).exempt_delta;
            urlcache_entry_free(header, core::ptr::addr_of_mut!((*url_entry).header));
            freed = TRUE as BOOL;
        } else {
            leak_off = core::ptr::addr_of_mut!((*url_entry).exempt_delta);
        }
    }

    return freed;
}

unsafe extern "C" fn cache_container_clean_index(mut container: *mut cache_container, mut file_view: *mut *mut urlcache_header) -> DWORD {
    let mut header: *mut urlcache_header = *file_view;
    let mut ret: DWORD = 0;

    if urlcache_clean_leaked_entries(container, header) != 0 {
        return ERROR_SUCCESS;
    }

    if (*header).size >= ((ALLOCATION_TABLE_SIZE * 8) as DWORD * BLOCKSIZE + ENTRY_START_OFFSET) as _ {
        WARN!("index file has maximal size\n");
        return ERROR_NOT_ENOUGH_MEMORY;
    }

    cache_container_close_index(container);
    ret = cache_container_open_index(container, (*header).capacity_in_blocks * 2);
    if ret != ERROR_SUCCESS {
        return ret;
    }
    header = MapViewOfFile((*container).mapping, FILE_MAP_WRITE, 0, 0, 0) as *mut urlcache_header;
    if header.is_null() {
        return GetLastError();
    }

    UnmapViewOfFile(*file_view as LPCVOID);
    *file_view = header;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn dos_date_time_to_file_time(
    mut fatdate: WORD,
    mut fattime: WORD,
    mut ft: *mut FILETIME,
) {
    if fatdate == 0 && fattime == 0 {
        (*ft).dwLowDateTime = 0;
        (*ft).dwHighDateTime = 0;
    } else {
        DosDateTimeToFileTime(fatdate, fattime, ft);
    }
}

unsafe extern "C" fn urlcache_decode_url(
    mut url: *const ::core::ffi::c_char,
    mut decoded_url: *mut WCHAR,
    mut decoded_len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut uc: URL_COMPONENTSA = URL_COMPONENTSA {
        dwStructSize: 0,
        lpszScheme: ::core::ptr::null_mut::<CHAR>(),
        dwSchemeLength: 0,
        nScheme: INTERNET_SCHEME_DEFAULT,
        lpszHostName: ::core::ptr::null_mut::<CHAR>(),
        dwHostNameLength: 0,
        nPort: 0,
        lpszUserName: ::core::ptr::null_mut::<CHAR>(),
        dwUserNameLength: 0,
        lpszPassword: ::core::ptr::null_mut::<CHAR>(),
        dwPasswordLength: 0,
        lpszUrlPath: ::core::ptr::null_mut::<CHAR>(),
        dwUrlPathLength: 0,
        lpszExtraInfo: ::core::ptr::null_mut::<CHAR>(),
        dwExtraInfoLength: 0,
    };
    let mut len: DWORD = 0;
    let mut part_len: DWORD = 0;
    let mut host_name: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    memset(
        core::ptr::addr_of_mut!(uc) as *mut ::core::ffi::c_void,
        0,
        ::core::mem::size_of::<URL_COMPONENTSA>() as size_t,
    );
    uc.dwStructSize = ::core::mem::size_of::<URL_COMPONENTSA>() as DWORD;
    uc.dwHostNameLength = 1;
    if InternetCrackUrlA(
        url as LPCSTR,
        0,
        0,
        core::ptr::addr_of_mut!(uc),
    ) == 0
    {
        uc.nScheme = INTERNET_SCHEME_UNKNOWN;
    }
    if uc.nScheme as ::core::ffi::c_int != INTERNET_SCHEME_HTTP
        && uc.nScheme as ::core::ffi::c_int != INTERNET_SCHEME_HTTPS
    {
        return MultiByteToWideChar(
            CP_UTF8,
            0,
            url as LPCSTR,
            -1,
            decoded_url as LPWSTR,
            decoded_len,
        );
    }
    if decoded_url.is_null() {
        decoded_len = 0;
    }
    len = MultiByteToWideChar(
        CP_UTF8,
        0,
        url as LPCSTR,
        uc.lpszHostName.offset_from(url) as ::core::ffi::c_longlong as ::core::ffi::c_int,
        decoded_url as LPWSTR,
        decoded_len,
    ) as DWORD;
    if len == 0 {
        return 0;
    }
    if !decoded_url.is_null() {
        decoded_len =
            (decoded_len as DWORD).wrapping_sub(len) as ::core::ffi::c_int as ::core::ffi::c_int;
    }
    host_name = malloc(
        (uc.dwHostNameLength as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if host_name.is_null() {
        return 0;
    }
    if MultiByteToWideChar(
        CP_UTF8,
        0,
        uc.lpszHostName as LPCSTR,
        uc.dwHostNameLength as ::core::ffi::c_int,
        host_name as LPWSTR,
        uc.dwHostNameLength as ::core::ffi::c_int,
    ) == 0
    {
        free(host_name as *mut ::core::ffi::c_void);
        return 0;
    }
    part_len = IdnToUnicode(
        0,
        host_name as LPCWSTR,
        uc.dwHostNameLength as ::core::ffi::c_int,
        if !decoded_url.is_null() {
            decoded_url.offset(len as isize)
        } else {
            ::core::ptr::null_mut::<WCHAR>()
        },
        decoded_len,
    ) as DWORD;
    free(host_name as *mut ::core::ffi::c_void);
    if part_len == 0 {
        SetLastError(ERROR_INTERNET_INVALID_URL as DWORD);
        return 0;
    }
    len = len.wrapping_add(part_len);
    if !decoded_url.is_null() {
        decoded_len = (decoded_len as DWORD).wrapping_sub(part_len) as ::core::ffi::c_int
            as ::core::ffi::c_int;
    }
    part_len = MultiByteToWideChar(
        CP_UTF8,
        0,
        uc.lpszHostName.offset(uc.dwHostNameLength as isize) as LPCSTR,
        -1,
        if !decoded_url.is_null() {
            decoded_url.offset(len as isize)
        } else {
            ::core::ptr::null_mut::<WCHAR>()
        },
        decoded_len,
    ) as DWORD;
    if part_len == 0 {
        return 0;
    }
    len = len.wrapping_add(part_len);

    return len as ::core::ffi::c_int;
}

unsafe extern "C" fn urlcache_copy_entry(container: *mut cache_container, header: *const urlcache_header, entry_info: *mut INTERNET_CACHE_ENTRY_INFOA, info_size: *mut DWORD, url_entry: *const entry_url, unicode: BOOL) -> DWORD {
    let mut url_len: ::core::ffi::c_int;
    let mut size: DWORD = ::core::mem::size_of::<INTERNET_CACHE_ENTRY_INFOA>() as DWORD;

    if *info_size >= size {
        (*entry_info).lpHeaderInfo = ::core::ptr::null_mut::<BYTE>();
        (*entry_info).lpszFileExtension = ::core::ptr::null_mut::<CHAR>();
        (*entry_info).lpszLocalFileName = ::core::ptr::null_mut::<CHAR>();
        (*entry_info).lpszSourceUrlName = ::core::ptr::null_mut::<CHAR>();
        (*entry_info).CacheEntryType = (*url_entry).cache_entry_type;
        (*entry_info).__bindgen_anon_1.dwExemptDelta = (*url_entry).exempt_delta;
        (*entry_info).dwHeaderInfoSize = (*url_entry).header_info_size;
        (*entry_info).dwHitRate = (*url_entry).hit_rate;
        (*entry_info).dwSizeHigh = (*url_entry).size.u.HighPart;
        (*entry_info).dwSizeLow = (*url_entry).size.u.LowPart;
        (*entry_info).dwStructSize = ::core::mem::size_of::<INTERNET_CACHE_ENTRY_INFOA>() as DWORD;
        (*entry_info).dwUseCount = (*url_entry).use_count;
        dos_date_time_to_file_time((*url_entry).expire_date, (*url_entry).expire_time, core::ptr::addr_of_mut!((*entry_info).ExpireTime));
        (*entry_info).LastAccessTime = (*url_entry).access_time;
        (*entry_info).LastModifiedTime = (*url_entry).modification_time;
        dos_date_time_to_file_time((*url_entry).sync_date, (*url_entry).sync_time, core::ptr::addr_of_mut!((*entry_info).LastSyncTime));
    }

    if unicode != 0 {
        url_len = urlcache_decode_url((url_entry as *const ::core::ffi::c_char).offset((*url_entry).url_off as isize), ::core::ptr::null_mut::<WCHAR>(), 0);
    } else {
        url_len = strlen((url_entry as LPCSTR).offset((*url_entry).url_off as isize)) as ::core::ffi::c_int + 1;
    }
    size = size.wrapping_add((url_len as usize).wrapping_mul(
        if unicode != 0 {
            ::core::mem::size_of::<WCHAR>()
        } else {
            ::core::mem::size_of::<CHAR>()
        }
    ) as DWORD);

    if *info_size >= size {
        let url_size: DWORD = (url_len as usize).wrapping_mul(
            if unicode != 0 {
                ::core::mem::size_of::<WCHAR>()
            } else {
                ::core::mem::size_of::<CHAR>()
            }
        ) as DWORD;

        (*entry_info).lpszSourceUrlName = (entry_info as LPSTR).offset(size as isize).offset(-(url_size as isize));
        if unicode != 0 {
            urlcache_decode_url((url_entry as *const ::core::ffi::c_char).offset((*url_entry).url_off as isize), (*entry_info).lpszSourceUrlName as *mut WCHAR, url_len);
        } else {
            memcpy((*entry_info).lpszSourceUrlName as *mut ::core::ffi::c_void, (url_entry as LPCSTR).offset((*url_entry).url_off as isize) as *const ::core::ffi::c_void, url_size as usize);
        }
    }

    if size.wrapping_rem(4 as DWORD) != 0 && size < *info_size {
        ZeroMemory!((entry_info as LPBYTE).offset(size as isize) as *mut ::core::ffi::c_void, (4 as DWORD).wrapping_sub(size.wrapping_rem(4 as DWORD)) as usize);
    }
    size = DWORD_ALIGN!(size);

    if (*url_entry).local_name_off != 0 {
        let mut file_name_size: LONG = 0;
        let mut file_name: LPSTR;

        file_name = (entry_info as LPSTR).offset(size as isize);
        file_name_size = (*info_size).wrapping_sub(size) as LONG;
        if (unicode != 0 && urlcache_create_file_pathW(container, header, (url_entry as LPCSTR).offset((*url_entry).local_name_off as isize), (*url_entry).cache_dir, file_name as LPWSTR, core::ptr::addr_of_mut!(file_name_size), (FALSE) as BOOL) != 0)
            || (unicode == 0 && urlcache_create_file_pathA(container, header, (url_entry as LPCSTR).offset((*url_entry).local_name_off as isize), (*url_entry).cache_dir, file_name, core::ptr::addr_of_mut!(file_name_size)) != 0)
        {
            (*entry_info).lpszLocalFileName = file_name;
        }
        size = size.wrapping_add(file_name_size as DWORD);

        if size.wrapping_rem(4 as DWORD) != 0 && size < *info_size {
            ZeroMemory!((entry_info as LPBYTE).offset(size as isize) as *mut ::core::ffi::c_void, (4 as DWORD).wrapping_sub(size.wrapping_rem(4 as DWORD)) as usize);
        }
        size = DWORD_ALIGN!(size);
    }

    if (*url_entry).header_info_off != 0 {
        let mut header_len: DWORD;

        if unicode != 0 {
            header_len = MultiByteToWideChar(CP_UTF8 as UINT, 0 as DWORD, (url_entry as *const ::core::ffi::c_char).offset((*url_entry).header_info_off as isize), (*url_entry).header_info_size as ::core::ffi::c_int, ::core::ptr::null_mut::<WCHAR>(), 0) as DWORD;
        } else {
            header_len = (*url_entry).header_info_size;
        }
        size = size.wrapping_add((header_len as usize).wrapping_mul(
            if unicode != 0 {
                ::core::mem::size_of::<WCHAR>()
            } else {
                ::core::mem::size_of::<CHAR>()
            }
        ) as DWORD);

        if *info_size >= size {
            let header_size: DWORD = (header_len as usize).wrapping_mul(
                if unicode != 0 {
                    ::core::mem::size_of::<WCHAR>()
                } else {
                    ::core::mem::size_of::<CHAR>()
                }
            ) as DWORD;

            (*entry_info).lpHeaderInfo = (entry_info as LPBYTE).offset(size as isize).offset(-(header_size as isize));
            if unicode != 0 {
                MultiByteToWideChar(CP_UTF8 as UINT, 0 as DWORD, (url_entry as *const ::core::ffi::c_char).offset((*url_entry).header_info_off as isize), (*url_entry).header_info_size as ::core::ffi::c_int, (*entry_info).lpHeaderInfo as LPWSTR, header_len as ::core::ffi::c_int);
            } else {
                memcpy((*entry_info).lpHeaderInfo as *mut ::core::ffi::c_void, (url_entry as LPCSTR).offset((*url_entry).header_info_off as isize) as *const ::core::ffi::c_void, header_len as usize);
            }
        }

        if size.wrapping_rem(4 as DWORD) != 0 && size < *info_size {
            ZeroMemory!((entry_info as LPBYTE).offset(size as isize) as *mut ::core::ffi::c_void, (4 as DWORD).wrapping_sub(size.wrapping_rem(4 as DWORD)) as usize);
        }
        size = DWORD_ALIGN!(size);
    }

    if (*url_entry).file_extension_off != 0 {
        let mut ext_len: ::core::ffi::c_int;

        if unicode != 0 {
            ext_len = MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (url_entry as LPCSTR).offset((*url_entry).file_extension_off as isize), -(1 as ::core::ffi::c_int), ::core::ptr::null_mut::<WCHAR>(), 0);
        } else {
            ext_len = strlen((url_entry as LPCSTR).offset((*url_entry).file_extension_off as isize)) as ::core::ffi::c_int + 1;
        }
        size = size.wrapping_add((ext_len as usize).wrapping_mul(
            if unicode != 0 {
                ::core::mem::size_of::<WCHAR>()
            } else {
                ::core::mem::size_of::<CHAR>()
            }
        ) as DWORD);

        if *info_size >= size {
            let ext_size: DWORD = (ext_len as usize).wrapping_mul(
                if unicode != 0 {
                    ::core::mem::size_of::<WCHAR>()
                } else {
                    ::core::mem::size_of::<CHAR>()
                }
            ) as DWORD;

            (*entry_info).lpszFileExtension = (entry_info as LPSTR).offset(size as isize).offset(-(ext_size as isize));
            if unicode != 0 {
                MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (url_entry as LPCSTR).offset((*url_entry).file_extension_off as isize), -(1 as ::core::ffi::c_int), (*entry_info).lpszFileExtension as LPWSTR, ext_len);
            } else {
                memcpy((*entry_info).lpszFileExtension as *mut ::core::ffi::c_void, (url_entry as LPCSTR).offset((*url_entry).file_extension_off as isize) as *const ::core::ffi::c_void, (ext_len as usize).wrapping_mul(::core::mem::size_of::<CHAR>()));
            }
        }

        if size.wrapping_rem(4 as DWORD) != 0 && size < *info_size {
            ZeroMemory!((entry_info as LPBYTE).offset(size as isize) as *mut ::core::ffi::c_void, (4 as DWORD).wrapping_sub(size.wrapping_rem(4 as DWORD)) as usize);
        }
        size = DWORD_ALIGN!(size);
    }

    if size > *info_size {
        *info_size = size;
        return ERROR_INSUFFICIENT_BUFFER as DWORD;
    }
    *info_size = size;
    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn urlcache_set_entry_info(
    url_entry: *mut entry_url,
    entry_info: *const INTERNET_CACHE_ENTRY_INFOA,
    field_control: DWORD,
) -> DWORD {
    if (field_control & CACHE_ENTRY_ACCTIME_FC) != 0 {
        (*url_entry).access_time = (*entry_info).LastAccessTime;
    }
    if (field_control & CACHE_ENTRY_ATTRIBUTE_FC) != 0 {
        (*url_entry).cache_entry_type = (*entry_info).CacheEntryType;
    }
    if (field_control & CACHE_ENTRY_EXEMPT_DELTA_FC) != 0 {
        (*url_entry).exempt_delta = (*entry_info).__bindgen_anon_1.dwExemptDelta;
    }
    if (field_control & CACHE_ENTRY_EXPTIME_FC) != 0 {
        file_time_to_dos_date_time(
            core::ptr::addr_of!((*entry_info).ExpireTime),
            core::ptr::addr_of_mut!((*url_entry).expire_date),
            core::ptr::addr_of_mut!((*url_entry).expire_time),
        );
    }
    if (field_control & CACHE_ENTRY_HEADERINFO_FC) != 0 {
        FIXME!("CACHE_ENTRY_HEADERINFO_FC unimplemented\n");
    }
    if (field_control & CACHE_ENTRY_HITRATE_FC) != 0 {
        (*url_entry).hit_rate = (*entry_info).dwHitRate;
    }
    if (field_control & CACHE_ENTRY_MODTIME_FC) != 0 {
        (*url_entry).modification_time = (*entry_info).LastModifiedTime;
    }
    if (field_control & CACHE_ENTRY_SYNCTIME_FC) != 0 {
        file_time_to_dos_date_time(
            core::ptr::addr_of!((*entry_info).LastAccessTime),
            core::ptr::addr_of_mut!((*url_entry).sync_date),
            core::ptr::addr_of_mut!((*url_entry).sync_time),
        );
    }

    return ERROR_SUCCESS;
}

unsafe extern "C" fn urlcache_hash_key(mut lpszKey: LPCSTR) -> DWORD {
    /* NOTE: this uses the same lookup table as SHLWAPI.UrlHash{A,W}
     * but the algorithm and result are not the same!
     */
    static lookupTable: [u8; 256] = [
        0x01, 0x0E, 0x6E, 0x19, 0x61, 0xAE, 0x84, 0x77,
        0x8A, 0xAA, 0x7D, 0x76, 0x1B, 0xE9, 0x8C, 0x33,
        0x57, 0xC5, 0xB1, 0x6B, 0xEA, 0xA9, 0x38, 0x44,
        0x1E, 0x07, 0xAD, 0x49, 0xBC, 0x28, 0x24, 0x41,
        0x31, 0xD5, 0x68, 0xBE, 0x39, 0xD3, 0x94, 0xDF,
        0x30, 0x73, 0x0F, 0x02, 0x43, 0xBA, 0xD2, 0x1C,
        0x0C, 0xB5, 0x67, 0x46, 0x16, 0x3A, 0x4B, 0x4E,
        0xB7, 0xA7, 0xEE, 0x9D, 0x7C, 0x93, 0xAC, 0x90,
        0xB0, 0xA1, 0x8D, 0x56, 0x3C, 0x42, 0x80, 0x53,
        0x9C, 0xF1, 0x4F, 0x2E, 0xA8, 0xC6, 0x29, 0xFE,
        0xB2, 0x55, 0xFD, 0xED, 0xFA, 0x9A, 0x85, 0x58,
        0x23, 0xCE, 0x5F, 0x74, 0xFC, 0xC0, 0x36, 0xDD,
        0x66, 0xDA, 0xFF, 0xF0, 0x52, 0x6A, 0x9E, 0xC9,
        0x3D, 0x03, 0x59, 0x09, 0x2A, 0x9B, 0x9F, 0x5D,
        0xA6, 0x50, 0x32, 0x22, 0xAF, 0xC3, 0x64, 0x63,
        0x1A, 0x96, 0x10, 0x91, 0x04, 0x21, 0x08, 0xBD,
        0x79, 0x40, 0x4D, 0x48, 0xD0, 0xF5, 0x82, 0x7A,
        0x8F, 0x37, 0x69, 0x86, 0x1D, 0xA4, 0xB9, 0xC2,
        0xC1, 0xEF, 0x65, 0xF2, 0x05, 0xAB, 0x7E, 0x0B,
        0x4A, 0x3B, 0x89, 0xE4, 0x6C, 0xBF, 0xE8, 0x8B,
        0x06, 0x18, 0x51, 0x14, 0x7F, 0x11, 0x5B, 0x5C,
        0xFB, 0x97, 0xE1, 0xCF, 0x15, 0x62, 0x71, 0x70,
        0x54, 0xE2, 0x12, 0xD6, 0xC7, 0xBB, 0x0D, 0x20,
        0x5E, 0xDC, 0xE0, 0xD4, 0xF7, 0xCC, 0xC4, 0x2B,
        0xF9, 0xEC, 0x2D, 0xF4, 0x6F, 0xB6, 0x99, 0x88,
        0x81, 0x5A, 0xD9, 0xCA, 0x13, 0xA5, 0xE7, 0x47,
        0xE6, 0x8E, 0x60, 0xE3, 0x3E, 0xB3, 0xF6, 0x72,
        0xA2, 0x35, 0xA0, 0xD7, 0xCD, 0xB4, 0x2F, 0x6D,
        0x2C, 0x26, 0x1F, 0x95, 0x87, 0x00, 0xD8, 0x34,
        0x3F, 0x17, 0x25, 0x45, 0x27, 0x75, 0x92, 0xB8,
        0xA3, 0xC8, 0xDE, 0xEB, 0xF8, 0xF3, 0xDB, 0x0A,
        0x98, 0x83, 0x7B, 0xE5, 0xCB, 0x4C, 0x78, 0xD1
    ];
    let mut key: [BYTE; 4] = [0; 4];
    let mut i: DWORD = 0;

    i = 0;
    while (i as usize) < (ARRAY_SIZE!(key) as usize) {
        key[i as usize] = lookupTable[((*lpszKey as DWORD).wrapping_add(i) & 0xFF) as usize] as BYTE;
        i = i.wrapping_add(1);
    }

    lpszKey = lpszKey.offset(1);
    while *lpszKey != 0 {
        i = 0;
        while (i as usize) < (ARRAY_SIZE!(key) as usize) {
            // Divergence from the C, which reads `lookupTable[*lpszKey ^ key[i]]` with a
            // signed `char`: a URL byte >= 0x80 makes the index negative and the C reads up to
            // 256 bytes BEFORE the table (UB that happens to hash consistently). Taken as the
            // unsigned byte it was meant to be, the index is always 0..=255. The first non-ASCII
            // URL in urlcache_winetest (`www.Test\xc5\x9b...`) panicked here. Consequence:
            // for a URL with a byte >= 0x80 this hash differs from the old C's out-of-bounds
            // one, so an index.dat written by the C wininet will not find those entries.
            key[i as usize] = lookupTable[((*lpszKey as u8) ^ key[i as usize]) as usize] as BYTE;
            i = i.wrapping_add(1);
        }
        lpszKey = lpszKey.offset(1);
    }

    return *(core::ptr::addr_of_mut!(key) as *mut DWORD);
}

unsafe extern "C" fn urlcache_get_hash_table(
    pHeader: *const urlcache_header,
    dwOffset: DWORD,
) -> *mut entry_hash_table {
    if dwOffset == 0 {
        return core::ptr::null_mut();
    }
    return (pHeader as LPBYTE).offset(dwOffset as isize) as *mut entry_hash_table;
}

unsafe extern "C" fn urlcache_find_hash_entry(
    pHeader: *const urlcache_header,
    lpszUrl: LPCSTR,
    ppHashEntry: *mut *mut hash_entry,
) -> BOOL {
    let mut key: DWORD = urlcache_hash_key(lpszUrl);
    let mut offset: DWORD = ((key & ((HASHTABLE_NUM_ENTRIES - 1) as DWORD))
        .wrapping_mul(HASHTABLE_BLOCKSIZE as DWORD));
    let mut pHashEntry: *mut entry_hash_table = ::core::ptr::null_mut::<entry_hash_table>();
    let mut id: DWORD = 0;

    key >>= HASHTABLE_FLAG_BITS;

    pHashEntry = urlcache_get_hash_table(pHeader, (*pHeader).hash_table_off);
    while !pHashEntry.is_null() {
        let mut i: ::core::ffi::c_int = 0;
        let fresh18 = id;
        id = id.wrapping_add(1);
        if (*pHashEntry).id != fresh18 {
            ERR!(
                "Error: not right hash table number (%ld) expected %ld\n",
                (*pHashEntry).id,
                id
            );
        } else if (*pHashEntry).header.signature != HASH_SIGNATURE as DWORD {
            ERR!(
                "Error: not right signature (\"%.4s\") - expected \"HASH\"\n",
                core::ptr::addr_of_mut!((*pHashEntry).header.signature) as LPCSTR
            );
        } else {
            i = 0;
            while i < HASHTABLE_BLOCKSIZE as i32 {
                let pHashElement: *mut hash_entry = (core::ptr::addr_of_mut!((*pHashEntry).hash_table)
                    as *mut hash_entry)
                    .offset(offset.wrapping_add(i as DWORD) as isize);
                if key == (*pHashElement).key >> HASHTABLE_FLAG_BITS {
                    *ppHashEntry = pHashElement;
                    return (TRUE) as BOOL;
                }
                i += 1;
            }
        }
        pHashEntry = urlcache_get_hash_table(pHeader, (*pHashEntry).next);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn urlcache_hash_entry_set_flags(pHashEntry: *mut hash_entry, dwFlag: DWORD) {
    (*pHashEntry).key = ((*pHashEntry).key >> HASHTABLE_FLAG_BITS << HASHTABLE_FLAG_BITS) | dwFlag;
}

unsafe extern "C" fn urlcache_hash_entry_delete(pHashEntry: *mut hash_entry) -> BOOL {
    (*pHashEntry).key = (HASHTABLE_DEL as u32);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn urlcache_hash_entry_create(
    mut pHeader: *mut urlcache_header,
    mut lpszUrl: LPCSTR,
    mut dwOffsetEntry: DWORD,
    mut dwFieldType: DWORD,
) -> DWORD {
    /* see urlcache_find_hash_entry for structure of hash tables */

    let mut key: DWORD = urlcache_hash_key(lpszUrl);
    let mut offset: DWORD = (key & ((HASHTABLE_NUM_ENTRIES as DWORD) - (1 as DWORD)))
        .wrapping_mul(HASHTABLE_BLOCKSIZE as DWORD);
    let mut pHashEntry: *mut entry_hash_table = ::core::ptr::null_mut::<entry_hash_table>();
    let mut pHashPrev: *mut entry_hash_table = ::core::ptr::null_mut::<entry_hash_table>();
    let mut id: DWORD = 0 as DWORD;
    let mut error: DWORD;

    key = ((key >> (HASHTABLE_FLAG_BITS as DWORD)) << (HASHTABLE_FLAG_BITS as DWORD))
        .wrapping_add(dwFieldType);

    pHashEntry = urlcache_get_hash_table(pHeader, (*pHeader).hash_table_off);
    while !pHashEntry.is_null() {
        let mut i: ::core::ffi::c_int;
        pHashPrev = pHashEntry;

        let fresh_id = id;
        id = id.wrapping_add(1);
        if (*pHashEntry).id != fresh_id {
            ERR!(
                "not right hash table number (%ld) expected %ld\n",
                (*pHashEntry).id,
                id
            );
            break;
        }
        /* make sure that it is in fact a hash entry */
        if (*pHashEntry).header.signature != (HASH_SIGNATURE as DWORD) {
            ERR!(
                "not right signature (\"%.4s\") - expected \"HASH\"\n",
                &raw mut (*pHashEntry).header.signature as LPCSTR
            );
            break;
        }

        i = 0 as ::core::ffi::c_int;
        while i < (HASHTABLE_BLOCKSIZE as ::core::ffi::c_int) {
            let mut pHashElement: *mut hash_entry = (&raw mut (*pHashEntry).hash_table
                as *mut hash_entry)
                .offset(offset.wrapping_add(i as DWORD) as isize)
                as *mut hash_entry;
            if (*pHashElement).key == (HASHTABLE_FREE as DWORD)
                || (*pHashElement).key == (HASHTABLE_DEL as DWORD)
            {
                /* if the slot is free */
                (*pHashElement).key = key;
                (*pHashElement).offset = dwOffsetEntry;
                return ERROR_SUCCESS as DWORD;
            }
            i += 1;
        }
        pHashEntry = urlcache_get_hash_table(pHeader, (*pHashEntry).next);
    }
    error = urlcache_create_hash_table(pHeader, pHashPrev, &raw mut pHashEntry);
    if error != (ERROR_SUCCESS as DWORD) {
        return error;
    }

    (*pHashEntry).hash_table[offset as usize].key = key;
    (*pHashEntry).hash_table[offset as usize].offset = dwOffsetEntry;
    return ERROR_SUCCESS as DWORD;
}

unsafe extern "C" fn urlcache_enum_hash_tables(
    pHeader: *const urlcache_header,
    id: *mut DWORD,
    ppHashEntry: *mut *mut entry_hash_table,
) -> BOOL {
    *ppHashEntry = urlcache_get_hash_table(pHeader, (*pHeader).hash_table_off);
    while !(*ppHashEntry).is_null() {
        'body: {
            TRACE!(
                "looking at hash table number %ld\n",
                (**ppHashEntry).id
            );
            if (**ppHashEntry).id != *id {
                break 'body;
            }
            /* make sure that it is in fact a hash entry */
            if (**ppHashEntry).header.signature != HASH_SIGNATURE {
                ERR!(
                    "Error: not right signature (\"%.4s\") - expected \"HASH\"\n",
                    core::ptr::addr_of_mut!((**ppHashEntry).header.signature) as LPCSTR
                );
                *id = (*id).wrapping_add(1);
                break 'body;
            }

            TRACE!("hash table number %ld found\n", *id);
            return (TRUE) as BOOL;
        }
        *ppHashEntry = urlcache_get_hash_table(pHeader, (**ppHashEntry).next);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn urlcache_enum_hash_table_entries(
    mut pHeader: *const urlcache_header,
    mut pHashEntry: *const entry_hash_table,
    mut index: *mut DWORD,
    mut ppHashEntry: *mut *const hash_entry,
) -> BOOL {
    while *index < HASHTABLE_SIZE as DWORD {
        if (*pHashEntry).hash_table[*index as usize].key == HASHTABLE_FREE as DWORD
            || (*pHashEntry).hash_table[*index as usize].key == HASHTABLE_DEL as DWORD
        {
            *index = (*index).wrapping_add(1);
        } else {
            *ppHashEntry = (&raw const (*pHashEntry).hash_table as *const hash_entry)
                .offset(*index as isize) as *const hash_entry;
            WINE_TRACE!("entry found %ld\n", *index);
            return (TRUE) as BOOL;
        }
    }
    WINE_TRACE!("no more entries (%ld)\n", *index);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn cache_container_delete_dir(lpszPath: LPCWSTR) -> BOOL {
    let mut path_len: DWORD;
    let mut path: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut shfos: SHFILEOPSTRUCTW = core::mem::zeroed();
    let mut ret: core::ffi::c_int;

    path_len = lstrlenW(lpszPath) as DWORD;
    if path_len >= MAX_PATH as DWORD {
        return (FALSE) as BOOL;
    }
    lstrcpyW(core::ptr::addr_of_mut!(path) as LPWSTR, lpszPath);
    path[(path_len + 1 as DWORD) as usize] = 0 as WCHAR;

    shfos.hwnd = core::ptr::null_mut();
    shfos.wFunc = FO_DELETE as UINT;
    shfos.pFrom = core::ptr::addr_of_mut!(path) as *mut WCHAR as LPCWSTR;
    shfos.pTo = core::ptr::null();
    shfos.fFlags = FOF_NOCONFIRMATION as FILEOP_FLAGS;
    shfos.fAnyOperationsAborted = FALSE as BOOL;
    ret = SHFileOperationW(core::ptr::addr_of_mut!(shfos));
    if ret != 0 {
        ERR!("SHFileOperationW on %s returned %i\n", debugstr_w(core::ptr::addr_of_mut!(path) as *mut WCHAR), ret);
    }
    return (!(ret != 0 || shfos.fAnyOperationsAborted != 0)) as BOOL;
}

unsafe extern "C" fn urlcache_hash_entry_is_locked(hash_entry: *mut hash_entry, url_entry: *mut entry_url) -> BOOL {
    let mut cur_time: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut acc_time: ULARGE_INTEGER = core::mem::zeroed();
    let mut time: ULARGE_INTEGER = core::mem::zeroed();

    if ((*hash_entry).key & (((1 << HASHTABLE_FLAG_BITS) - 1) as DWORD))
        != (HASHTABLE_LOCK as DWORD)
    {
        return (FALSE) as BOOL;
    }

    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(cur_time));
    time.u.LowPart = cur_time.dwLowDateTime;
    time.u.HighPart = cur_time.dwHighDateTime;

    acc_time.u.LowPart = (*url_entry).access_time.dwLowDateTime;
    acc_time.u.HighPart = (*url_entry).access_time.dwHighDateTime;

    time.QuadPart = time.QuadPart.wrapping_sub(acc_time.QuadPart);

    /* check if entry was locked for at least a day */
    if time.QuadPart
        > (24 as ULONGLONG)
            .wrapping_mul(60 as ULONGLONG)
            .wrapping_mul(60 as ULONGLONG)
            .wrapping_mul(FILETIME_SECOND as ULONGLONG)
    {
        urlcache_hash_entry_set_flags(hash_entry, HASHTABLE_URL as DWORD);
        (*url_entry).use_count = 0 as DWORD;
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn urlcache_get_entry_info(url: *const ::core::ffi::c_char, entry_info: *mut ::core::ffi::c_void, size: *mut DWORD, flags: DWORD, unicode: BOOL) -> BOOL {
    let mut header: *mut urlcache_header = ::core::ptr::null_mut::<urlcache_header>();
    let mut hash_entry: *mut hash_entry = ::core::ptr::null_mut::<hash_entry>();
    let mut url_entry: *const entry_url = ::core::ptr::null::<entry_url>();
    let mut container: *mut cache_container = ::core::ptr::null_mut::<cache_container>();
    let mut error: DWORD = 0;

    TRACE!("(%s, %p, %p, %lx, %x)\n", debugstr_a(url), entry_info, size, flags, unicode);

    if (flags & !GET_INSTALLED_ENTRY) != 0 {
        FIXME!("ignoring unsupported flags: %lx\n", flags);
    }

    error = cache_containers_find(url, core::ptr::addr_of_mut!(container));
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    error = cache_container_open_index(container, (MIN_BLOCK_NO) as DWORD);
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    header = cache_container_lock_index(container);
    if header.is_null() {
        return (FALSE) as BOOL;
    }

    if urlcache_find_hash_entry(header, url as LPCSTR, core::ptr::addr_of_mut!(hash_entry)) == 0 {
        cache_container_unlock_index(container, header);
        WARN!("entry %s not found!\n", debugstr_a(url));
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    url_entry = (header as LPBYTE).offset((*hash_entry).offset as isize) as *const entry_url;
    if (*url_entry).header.signature != URL_SIGNATURE {
        TRACE!("Trying to retrieve entry of unknown format %s\n", debugstr_an(core::ptr::addr_of!((*url_entry).header.signature) as *const ::core::ffi::c_char, ::core::mem::size_of::<DWORD>() as ::core::ffi::c_int));
        cache_container_unlock_index(container, header);
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    TRACE!("Found URL: %s\n", debugstr_a((url_entry as LPCSTR).offset((*url_entry).url_off as isize)));
    TRACE!("Header info: %s\n", debugstr_an((url_entry as LPCSTR).offset((*url_entry).header_info_off as isize), (*url_entry).header_info_size as ::core::ffi::c_int));

    if (flags & GET_INSTALLED_ENTRY) != 0 && ((*url_entry).cache_entry_type & INSTALLED_CACHE_ENTRY) == 0 {
        cache_container_unlock_index(container, header);
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    if !size.is_null() {
        if entry_info.is_null() {
            *size = 0;
        }

        error = urlcache_copy_entry(container, header, (entry_info).cast(), size, url_entry, unicode);
        if error != ERROR_SUCCESS {
            cache_container_unlock_index(container, header);
            SetLastError(error);
            return (FALSE) as BOOL;
        }
        if (*url_entry).local_name_off != 0 {
            TRACE!("Local File Name: %s\n", debugstr_a((url_entry as LPCSTR).offset((*url_entry).local_name_off as isize)));
        }
    }

    cache_container_unlock_index(container, header);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheEntryInfoExA(
    lpszUrl: LPCSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwCacheEntryInfoBufSize: LPDWORD,
    lpszReserved: LPSTR,
    lpdwReserved: LPDWORD,
    lpReserved: LPVOID,
    dwFlags: DWORD,
) -> BOOL {
    if !lpszReserved.is_null() || !lpdwReserved.is_null() || !lpReserved.is_null() {
        ERR!("Reserved value was not 0\n");
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    return urlcache_get_entry_info(
        lpszUrl as *const core::ffi::c_char,
        lpCacheEntryInfo as *mut core::ffi::c_void,
        lpdwCacheEntryInfoBufSize as *mut DWORD,
        dwFlags,
        (FALSE) as BOOL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheEntryInfoA(
    lpszUrlName: LPCSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwCacheEntryInfoBufferSize: LPDWORD,
) -> BOOL {
    return GetUrlCacheEntryInfoExA(lpszUrlName, lpCacheEntryInfo,
            lpdwCacheEntryInfoBufferSize, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), 0);
}

unsafe extern "C" fn urlcache_encode_url(
    url: *const WCHAR,
    encoded_url: *mut ::core::ffi::c_char,
    mut encoded_len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut uc: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: 0,
        lpszScheme: ::core::ptr::null_mut::<WCHAR>(),
        dwSchemeLength: 0,
        nScheme: INTERNET_SCHEME_DEFAULT,
        lpszHostName: ::core::ptr::null_mut::<WCHAR>(),
        dwHostNameLength: 0,
        nPort: 0,
        lpszUserName: ::core::ptr::null_mut::<WCHAR>(),
        dwUserNameLength: 0,
        lpszPassword: ::core::ptr::null_mut::<WCHAR>(),
        dwPasswordLength: 0,
        lpszUrlPath: ::core::ptr::null_mut::<WCHAR>(),
        dwUrlPathLength: 0,
        lpszExtraInfo: ::core::ptr::null_mut::<WCHAR>(),
        dwExtraInfoLength: 0,
    };
    let mut len: DWORD = 0;
    let mut part_len: DWORD = 0;
    let mut punycode: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    WINE_TRACE!("%s\n", debugstr_w(url));
    memset(
        core::ptr::addr_of_mut!(uc) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<URL_COMPONENTSW>() as size_t,
    );
    uc.dwStructSize = ::core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    uc.dwHostNameLength = 1 as DWORD;
    if InternetCrackUrlW(
        url as LPCWSTR,
        0 as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(uc),
    ) == 0
    {
        uc.nScheme = INTERNET_SCHEME_UNKNOWN as _;
    }

    if uc.nScheme as ::core::ffi::c_int != INTERNET_SCHEME_HTTP as ::core::ffi::c_int
        && uc.nScheme as ::core::ffi::c_int != INTERNET_SCHEME_HTTPS as ::core::ffi::c_int
    {
        return WideCharToMultiByte(
            CP_UTF8 as UINT,
            0 as DWORD,
            url as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            encoded_url as LPSTR,
            encoded_len,
            ::core::ptr::null::<CHAR>(),
            ::core::ptr::null_mut::<BOOL>(),
        );
    }

    len = WideCharToMultiByte(
        CP_UTF8 as UINT,
        0 as DWORD,
        url as LPCWSTR,
        uc.lpszHostName.offset_from(url) as ::core::ffi::c_longlong as ::core::ffi::c_int,
        encoded_url as LPSTR,
        encoded_len,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    if len == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if !encoded_url.is_null() {
        encoded_len =
            (encoded_len as DWORD).wrapping_sub(len) as ::core::ffi::c_int as ::core::ffi::c_int;
    }

    part_len = IdnToAscii(
        0 as DWORD,
        uc.lpszHostName as LPCWSTR,
        uc.dwHostNameLength as ::core::ffi::c_int,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    ) as DWORD;
    if part_len == 0 {
        SetLastError(ERROR_INTERNET_INVALID_URL as DWORD);
        return 0 as ::core::ffi::c_int;
    }

    punycode = malloc(
        (part_len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if punycode.is_null() {
        return 0 as ::core::ffi::c_int;
    }

    part_len = IdnToAscii(
        0 as DWORD,
        uc.lpszHostName as LPCWSTR,
        uc.dwHostNameLength as ::core::ffi::c_int,
        punycode as LPWSTR,
        part_len as ::core::ffi::c_int,
    ) as DWORD;
    if part_len == 0 {
        free(punycode as *mut ::core::ffi::c_void);
        return 0 as ::core::ffi::c_int;
    }

    part_len = WideCharToMultiByte(
        CP_UTF8 as UINT,
        0 as DWORD,
        punycode as LPCWSTR,
        part_len as ::core::ffi::c_int,
        if !encoded_url.is_null() {
            encoded_url.offset(len as isize)
        } else {
            ::core::ptr::null_mut::<CHAR>()
        },
        encoded_len,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    free(punycode as *mut ::core::ffi::c_void);
    if part_len == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if !encoded_url.is_null() {
        encoded_len = (encoded_len as DWORD).wrapping_sub(part_len) as ::core::ffi::c_int
            as ::core::ffi::c_int;
    }
    len = len.wrapping_add(part_len);

    part_len = WideCharToMultiByte(
        CP_UTF8 as UINT,
        0 as DWORD,
        uc.lpszHostName.offset(uc.dwHostNameLength as isize) as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        if !encoded_url.is_null() {
            encoded_url.offset(len as isize)
        } else {
            ::core::ptr::null_mut::<CHAR>()
        },
        encoded_len,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    if part_len == 0 {
        return 0 as ::core::ffi::c_int;
    }
    len = len.wrapping_add(part_len);

    WINE_TRACE!("got (%ld)%s\n", len, debugstr_a(encoded_url));
    return len as ::core::ffi::c_int;
}

unsafe extern "C" fn urlcache_encode_url_alloc(url: *const WCHAR, encoded_url: *mut *mut ::core::ffi::c_char) -> BOOL {
    let mut encoded_len: DWORD;
    let mut ret: *mut ::core::ffi::c_char;

    encoded_len = urlcache_encode_url(url, ::core::ptr::null_mut::<::core::ffi::c_char>(), 0) as DWORD;
    if encoded_len == 0 {
        return (FALSE) as BOOL;
    }

    ret = malloc(encoded_len as usize) as *mut ::core::ffi::c_char;
    if ret.is_null() {
        return (FALSE) as BOOL;
    }

    encoded_len = urlcache_encode_url(url, ret, encoded_len as ::core::ffi::c_int) as DWORD;
    if encoded_len == 0 {
        free(ret as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    *encoded_url = ret;
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheEntryInfoExW(
    lpszUrl: LPCWSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    lpdwCacheEntryInfoBufSize: LPDWORD,
    lpszReserved: LPWSTR,
    lpdwReserved: LPDWORD,
    lpReserved: LPVOID,
    mut dwFlags: DWORD,
) -> BOOL {
    let mut url: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL;

    if !lpszReserved.is_null() || !lpdwReserved.is_null() || !lpReserved.is_null() {
        ERR!("Reserved value was not 0\n");
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    /* Ignore GET_INSTALLED_ENTRY flag in unicode version of function */
    dwFlags &= !(GET_INSTALLED_ENTRY as DWORD);

    if urlcache_encode_url_alloc(lpszUrl as *const WCHAR, core::ptr::addr_of_mut!(url)) == 0 {
        return (FALSE) as BOOL;
    }

    ret = urlcache_get_entry_info(
        url,
        lpCacheEntryInfo as *mut core::ffi::c_void,
        lpdwCacheEntryInfoBufSize as *mut DWORD,
        dwFlags,
        (TRUE) as BOOL,
    );
    free(url as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheEntryInfoW(lpszUrl: LPCWSTR, lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW, lpdwCacheEntryInfoBufferSize: LPDWORD) -> BOOL {
    return GetUrlCacheEntryInfoExW(lpszUrl, lpCacheEntryInfo, lpdwCacheEntryInfoBufferSize, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), 0);
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheEntryInfoA(
    lpszUrlName: LPCSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    dwFieldControl: DWORD,
) -> BOOL {
    let mut pHeader: *mut urlcache_header = core::ptr::null_mut();
    let mut pHashEntry: *mut hash_entry = core::ptr::null_mut();
    let mut pEntry: *mut entry_header = core::ptr::null_mut();
    let mut pContainer: *mut cache_container = core::ptr::null_mut();
    let mut error: DWORD;

    error = cache_containers_find(lpszUrlName, core::ptr::addr_of_mut!(pContainer));
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    error = cache_container_open_index(pContainer, (MIN_BLOCK_NO) as DWORD);
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    pHeader = cache_container_lock_index(pContainer);
    if pHeader.is_null() {
        return (FALSE) as BOOL;
    }

    if urlcache_find_hash_entry(pHeader, lpszUrlName, core::ptr::addr_of_mut!(pHashEntry)) == 0 {
        cache_container_unlock_index(pContainer, pHeader);
        WARN!("entry %s not found!\n", debugstr_a(lpszUrlName));
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    pEntry = (pHeader as LPBYTE).offset((*pHashEntry).offset as isize) as *mut entry_header;
    if (*pEntry).signature != URL_SIGNATURE {
        cache_container_unlock_index(pContainer, pHeader);
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    urlcache_set_entry_info(pEntry as *mut entry_url, lpCacheEntryInfo, dwFieldControl);

    cache_container_unlock_index(pContainer, pHeader);

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheEntryInfoW(
    lpszUrl: LPCWSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    dwFieldControl: DWORD,
) -> BOOL {
    let mut url: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: BOOL;

    if urlcache_encode_url_alloc(lpszUrl as *const WCHAR, core::ptr::addr_of_mut!(url)) == 0 {
        return (FALSE) as BOOL;
    }

    ret = SetUrlCacheEntryInfoA(
        url as LPCSTR,
        lpCacheEntryInfo as LPINTERNET_CACHE_ENTRY_INFOA,
        dwFieldControl,
    );
    free(url as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn urlcache_entry_get_file(
    url: *const ::core::ffi::c_char,
    entry_info: *mut ::core::ffi::c_void,
    size: *mut DWORD,
    unicode: BOOL,
) -> BOOL {
    let mut header: *mut urlcache_header = ::core::ptr::null_mut::<urlcache_header>();
    let mut hash_entry: *mut hash_entry = ::core::ptr::null_mut::<hash_entry>();
    let mut url_entry: *mut entry_url = ::core::ptr::null_mut::<entry_url>();
    let mut container: *mut cache_container = ::core::ptr::null_mut::<cache_container>();
    let mut error: DWORD = 0;
    WINE_TRACE!("(%s, %p, %p, %x)\n", debugstr_a(url), entry_info, size, unicode);
    if url.is_null() || size.is_null() || (entry_info.is_null() && *size != 0) {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    error = cache_containers_find(url, ::core::ptr::addr_of_mut!(container));
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }
    error = cache_container_open_index(container, MIN_BLOCK_NO as DWORD);
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }
    header = cache_container_lock_index(container);
    if header.is_null() {
        return (FALSE) as BOOL;
    }
    if urlcache_find_hash_entry(header, url, ::core::ptr::addr_of_mut!(hash_entry)) == 0 {
        cache_container_unlock_index(container, header);
        WINE_TRACE!("entry %s not found!\n", debugstr_a(url));
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }
    url_entry = (header as LPBYTE).offset((*hash_entry).offset as isize) as *mut entry_url;
    if (*url_entry).header.signature != URL_SIGNATURE as DWORD {
        WINE_FIXME!("Trying to retrieve entry of unknown format %s\n", debugstr_an( ::core::ptr::addr_of_mut!((*url_entry).header.signature) as LPSTR as *const ::core::ffi::c_char, ::core::mem::size_of::<DWORD>() as ::core::ffi::c_int, ));
        cache_container_unlock_index(container, header);
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }
    if (*url_entry).local_name_off == 0 {
        cache_container_unlock_index(container, header);
        SetLastError(ERROR_INVALID_DATA);
        return (FALSE) as BOOL;
    }
    WINE_TRACE!("Found URL: %s\n", debugstr_a((url_entry as LPCSTR).offset((*url_entry).url_off as isize)));
    WINE_TRACE!("Header info: %s\n", debugstr_an( (url_entry as LPCSTR).offset((*url_entry).header_info_off as isize), (*url_entry).header_info_size as ::core::ffi::c_int, ));
    error = urlcache_copy_entry(
        container,
        header,
        entry_info as *mut INTERNET_CACHE_ENTRY_INFOA,
        size,
        url_entry,
        unicode,
    );
    if error != ERROR_SUCCESS {
        cache_container_unlock_index(container, header);
        SetLastError(error);
        return (FALSE) as BOOL;
    }
    WINE_TRACE!("Local File Name: %s\n", debugstr_a((url_entry as LPCSTR).offset((*url_entry).local_name_off as isize)));
    (*url_entry).hit_rate = (*url_entry).hit_rate.wrapping_add(1);
    (*url_entry).use_count = (*url_entry).use_count.wrapping_add(1);
    urlcache_hash_entry_set_flags(hash_entry, HASHTABLE_LOCK as DWORD);
    GetSystemTimeAsFileTime(::core::ptr::addr_of_mut!((*url_entry).access_time));
    cache_container_unlock_index(container, header);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RetrieveUrlCacheEntryFileA(
    lpszUrlName: LPCSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwCacheEntryInfoBufferSize: LPDWORD,
    dwReserved: DWORD,
) -> BOOL {
    return urlcache_entry_get_file(
        lpszUrlName,
        (lpCacheEntryInfo).cast(),
        lpdwCacheEntryInfoBufferSize,
        (FALSE) as BOOL,
    );
}

#[no_mangle]
pub unsafe extern "system" fn RetrieveUrlCacheEntryFileW(
    lpszUrlName: LPCWSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    lpdwCacheEntryInfoBufferSize: LPDWORD,
    dwReserved: DWORD,
) -> BOOL {
    let mut url: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: BOOL = 0;
    if urlcache_encode_url_alloc(lpszUrlName as *const WCHAR, core::ptr::addr_of_mut!(url)) == 0 {
        return (FALSE) as BOOL;
    }
    ret = urlcache_entry_get_file(
        url,
        lpCacheEntryInfo as *mut ::core::ffi::c_void,
        lpdwCacheEntryInfoBufferSize as *mut DWORD,
        (TRUE) as BOOL,
    );
    free(url as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn urlcache_entry_delete(
    pContainer: *const cache_container,
    pHeader: *mut urlcache_header,
    pHashEntry: *mut hash_entry,
) -> BOOL {
    let mut pEntry: *mut entry_header;
    let mut pUrlEntry: *mut entry_url;

    pEntry = (pHeader as LPBYTE).offset((*pHashEntry).offset as isize) as *mut entry_header;
    if (*pEntry).signature != URL_SIGNATURE {
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    pUrlEntry = pEntry as *mut entry_url;
    if urlcache_hash_entry_is_locked(pHashEntry, pUrlEntry) != 0 {
        (*pUrlEntry).cache_entry_type |= PENDING_DELETE_CACHE_ENTRY;
        SetLastError(ERROR_SHARING_VIOLATION);
        return (FALSE) as BOOL;
    }

    if urlcache_delete_file(pContainer, pHeader, pUrlEntry) == 0 {
        urlcache_entry_free(pHeader, pEntry);
    } else {
        /* Add entry to leaked files list */
        (*pUrlEntry).header.signature = LEAK_SIGNATURE;
        (*pUrlEntry).exempt_delta = (*pHeader).options[CACHE_HEADER_DATA_ROOT_LEAK_OFFSET as usize];
        (*pHeader).options[CACHE_HEADER_DATA_ROOT_LEAK_OFFSET as usize] = (*pHashEntry).offset;
    }

    urlcache_hash_entry_delete(pHashEntry);
    return (TRUE) as BOOL;
}
unsafe extern "system" fn handle_full_cache_worker(mut param: *mut ::core::ffi::c_void) -> DWORD {
    let _ = param;
    FreeUrlCacheSpaceW(core::ptr::null::<WCHAR>(), 20 as DWORD, 0 as DWORD);
    ReleaseSemaphore(free_cache_running, 1 as LONG, core::ptr::null_mut::<::core::ffi::c_long>());
    return 0 as DWORD;
}

unsafe extern "C" fn handle_full_cache() {
    if WaitForSingleObject(free_cache_running, 0) == WAIT_OBJECT_0 {
        if QueueUserWorkItem(
            Some(
                handle_full_cache_worker,
            ),
            core::ptr::null_mut(),
            0,
        ) == 0
        {
            ReleaseSemaphore(
                free_cache_running,
                1,
                core::ptr::null_mut::<::core::ffi::c_long>(),
            );
        }
    }
}

unsafe extern "C" fn urlcache_next_entry(
    header: *mut urlcache_header,
    hash_table_off: *mut DWORD,
    hash_table_entry: *mut DWORD,
    hash_entry: *mut *mut hash_entry,
    entry: *mut *mut entry_header,
) -> BOOL {
    let mut hashtable_entry: *mut entry_hash_table = core::ptr::null_mut::<entry_hash_table>();

    *hash_entry = core::ptr::null_mut::<hash_entry>();
    *entry = core::ptr::null_mut::<entry_header>();

    if *hash_table_off == 0 {
        *hash_table_off = (*header).hash_table_off;
        *hash_table_entry = 0 as DWORD;

        hashtable_entry = urlcache_get_hash_table(header, *hash_table_off);
    } else {
        if *hash_table_off >= (*header).size {
            *hash_table_off = 0 as DWORD;
            return FALSE as BOOL;
        }

        hashtable_entry = urlcache_get_hash_table(header, *hash_table_off);
    }

    if (*hashtable_entry).header.signature != HASH_SIGNATURE as DWORD {
        *hash_table_off = 0 as DWORD;
        return FALSE as BOOL;
    }

    while 1 != 0 {
        if *hash_table_entry >= HASHTABLE_SIZE as DWORD {
            *hash_table_off = (*hashtable_entry).next;
            if *hash_table_off == 0 {
                *hash_table_off = 0 as DWORD;
                return FALSE as BOOL;
            }

            hashtable_entry = urlcache_get_hash_table(header, *hash_table_off);
            *hash_table_entry = 0 as DWORD;
        }

        if (*hashtable_entry).hash_table[*hash_table_entry as usize].key != HASHTABLE_DEL as DWORD
            && (*hashtable_entry).hash_table[*hash_table_entry as usize].key != HASHTABLE_FREE as DWORD
        {
            *hash_entry = core::ptr::addr_of_mut!((*hashtable_entry).hash_table)
                .cast::<hash_entry>()
                .offset(*hash_table_entry as isize);
            *entry = (header as LPBYTE)
                .offset((*hashtable_entry).hash_table[*hash_table_entry as usize].offset as isize)
                as *mut entry_header;
            *hash_table_entry = (*hash_table_entry).wrapping_add(1);
            return TRUE as BOOL;
        }

        *hash_table_entry = (*hash_table_entry).wrapping_add(1);
    }

    *hash_table_off = 0 as DWORD;
    return FALSE as BOOL;
}

unsafe extern "C" fn urlcache_rate_entry(
    mut url_entry: *mut entry_url,
    mut cur_time: *mut FILETIME,
) -> DWORD {
    let mut time_0: ULARGE_INTEGER = _ULARGE_INTEGER {
        __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
            HighPart: 0,
        },
    };
    let mut access_time: ULARGE_INTEGER = _ULARGE_INTEGER {
        __bindgen_anon_1: _ULARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
            HighPart: 0,
        },
    };
    let mut rating: DWORD = 0;
    access_time.u.LowPart = (*url_entry).access_time.dwLowDateTime;
    access_time.u.HighPart = (*url_entry).access_time.dwHighDateTime;
    time_0.u.LowPart = (*cur_time).dwLowDateTime;
    time_0.u.HighPart = (*cur_time).dwHighDateTime;
    if time_0.QuadPart
        < access_time.QuadPart.wrapping_add(
            (10 as ULONGLONG)
                .wrapping_mul(60 as ULONGLONG)
                .wrapping_mul(FILETIME_SECOND as ULONGLONG),
        )
    {
        return (-(1 as ::core::ffi::c_int)) as DWORD;
    }
    if ((*url_entry).cache_entry_type & (STICKY_CACHE_ENTRY as DWORD)) != 0 {
        if time_0.QuadPart
            < access_time.QuadPart.wrapping_add(
                ((*url_entry).exempt_delta as ULONGLONG)
                    .wrapping_mul(FILETIME_SECOND as ULONGLONG),
            )
        {
            return (-(1 as ::core::ffi::c_int)) as DWORD;
        }
    }
    time_0.QuadPart = time_0
        .QuadPart
        .wrapping_sub(access_time.QuadPart)
        .wrapping_div(FILETIME_SECOND as ULONGLONG);
    rating = ((400 as ULONGLONG)
        .wrapping_mul(60 as ULONGLONG)
        .wrapping_mul(60 as ULONGLONG)
        .wrapping_mul(24 as ULONGLONG))
        .wrapping_div(
            (60 as ULONGLONG)
                .wrapping_mul(60 as ULONGLONG)
                .wrapping_mul(24 as ULONGLONG)
                .wrapping_add(time_0.QuadPart),
        ) as DWORD;
    if (*url_entry).hit_rate > 100 as DWORD {
        rating = rating.wrapping_add(100 as DWORD);
    } else {
        rating = rating.wrapping_add((*url_entry).hit_rate);
    }
    return rating;
}

unsafe extern "C" fn dword_cmp(p1: *const core::ffi::c_void, p2: *const core::ffi::c_void) -> core::ffi::c_int {
    return (*(p1 as *const DWORD)).wrapping_sub(*(p2 as *const DWORD)) as core::ffi::c_int;
}

#[no_mangle]
pub unsafe extern "system" fn FreeUrlCacheSpaceW(cache_path: LPCWSTR, size: DWORD, filter: DWORD) -> BOOL {
    let mut container: *mut cache_container = core::ptr::null_mut::<cache_container>();
    let mut path_len: DWORD = 0;
    let mut err: DWORD = 0;
    TRACE!("(%s, %lx, %lx)\n", debugstr_w(cache_path), size, filter);
    if size < 1 || size > 100 {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    if !cache_path.is_null() {
        path_len = lstrlenW(cache_path) as DWORD;
        if *cache_path.offset(path_len.wrapping_sub(1 as DWORD) as isize) == '\\' as u16 {
            path_len = path_len.wrapping_sub(1);
        }
    } else {
        path_len = 0;
    }
    if size == 100 && filter == 0 {
        container = (UrlContainers.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_container, entry) as isize))
            as *mut cache_container;
        while core::ptr::addr_of_mut!((*container).entry) != core::ptr::addr_of_mut!(UrlContainers) {
            if (path_len == 0
                && *(*container).cache_prefix.offset(0 as isize) as i32
                    == 0 as i32)
                || (path_len != 0
                    && wcsnicmp((*container).path, cache_path, path_len as usize) == 0
                    && (*(*container).path.offset(path_len as isize) == '\0' as u16
                        || *(*container).path.offset(path_len as isize) == '\\' as u16))
            {
                let mut ret_del: BOOL = 0;
                WaitForSingleObject((*container).mutex, INFINITE);
                cache_container_close_index(container);
                ret_del = cache_container_delete_dir((*container).path as LPCWSTR);
                err = cache_container_open_index(container, (MIN_BLOCK_NO) as DWORD);
                ReleaseMutex((*container).mutex);
                if ret_del == 0 || err != ERROR_SUCCESS {
                    return (FALSE) as BOOL;
                }
            }
            container = ((*container).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(cache_container, entry) as isize))
                as *mut cache_container;
        }
        return (TRUE) as BOOL;
    }
    container = (UrlContainers.next as *mut u8)
        .offset(-(core::mem::offset_of!(cache_container, entry) as isize))
        as *mut cache_container;
    while core::ptr::addr_of_mut!((*container).entry) != core::ptr::addr_of_mut!(UrlContainers) {
        let mut header: *mut urlcache_header = core::ptr::null_mut::<urlcache_header>();
        let mut hash_entry: *mut hash_entry = core::ptr::null_mut::<hash_entry>();
        let mut entry: *mut entry_header = core::ptr::null_mut::<entry_header>();
        let mut url_entry: *mut entry_url = core::ptr::null_mut::<entry_url>();
        let mut desired_size: ULONGLONG = 0;
        let mut cur_size: ULONGLONG = 0;
        let mut delete_factor: DWORD = 0;
        let mut hash_table_off: DWORD = 0;
        let mut hash_table_entry: DWORD = 0;
        let mut rate: [DWORD; 100] = [0; 100];
        let mut rate_no: DWORD = 0;
        let mut cur_time: FILETIME = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        if !((path_len != 0
            || *(*container).cache_prefix.offset(0 as isize) as i32
                != 0 as i32)
            && (path_len == 0
                || wcsnicmp((*container).path, cache_path, path_len as usize) != 0
                || (*(*container).path.offset(path_len as isize) != '\0' as u16
                    && *(*container).path.offset(path_len as isize) != '\\' as u16)))
        {
            err = cache_container_open_index(container, (MIN_BLOCK_NO) as DWORD);
            if !(err != ERROR_SUCCESS) {
                header = cache_container_lock_index(container);
                if !header.is_null() {
                    urlcache_clean_leaked_entries(container, header);
                    desired_size = (*header)
                        .cache_limit
                        .QuadPart
                        .wrapping_mul((100 as DWORD).wrapping_sub(size) as ULONGLONG)
                        .wrapping_div(100 as ULONGLONG);
                    cur_size = (*header)
                        .cache_usage
                        .QuadPart
                        .wrapping_add((*header).exempt_usage.QuadPart);
                    if cur_size <= desired_size {
                        delete_factor = 0;
                    } else {
                        delete_factor = cur_size
                            .wrapping_sub(desired_size)
                            .wrapping_mul(100 as ULONGLONG)
                            .wrapping_div(cur_size) as DWORD;
                    }
                    if delete_factor == 0 {
                        cache_container_unlock_index(container, header);
                    } else {
                        hash_table_off = 0;
                        hash_table_entry = 0;
                        rate_no = 0;
                        GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(cur_time));
                        while (rate_no as usize)
                            < (core::mem::size_of::<[DWORD; 100]>()
                                / core::mem::size_of::<DWORD>())
                            && urlcache_next_entry(
                                header,
                                core::ptr::addr_of_mut!(hash_table_off),
                                core::ptr::addr_of_mut!(hash_table_entry),
                                core::ptr::addr_of_mut!(hash_entry),
                                core::ptr::addr_of_mut!(entry),
                            ) != 0
                        {
                            if (*entry).signature != URL_SIGNATURE {
                                WARN!("only url entries are currently supported\n");
                                continue;
                            }
                            url_entry = entry as *mut entry_url;
                            if (*url_entry).cache_entry_type & filter != 0 {
                                continue;
                            }
                            rate[rate_no as usize] =
                                urlcache_rate_entry(url_entry, core::ptr::addr_of_mut!(cur_time));
                            if rate[rate_no as usize]
                                != (0 as DWORD).wrapping_sub(1 as DWORD)
                            {
                                rate_no = rate_no.wrapping_add(1);
                            }
                        }
                        if rate_no == 0 {
                            TRACE!("nothing to delete\n");
                            cache_container_unlock_index(container, header);
                        } else {
                            qsort(
                                core::ptr::addr_of_mut!(rate) as *mut DWORD as *mut core::ffi::c_void,
                                rate_no as usize,
                                core::mem::size_of::<DWORD>(),
                                Some(
                                    dword_cmp
                                        as unsafe extern "C" fn(
                                            *const core::ffi::c_void,
                                            *const core::ffi::c_void,
                                        ) -> i32,
                                ),
                            );
                            delete_factor = delete_factor
                                .wrapping_mul(rate_no)
                                .wrapping_div(100 as DWORD);
                            delete_factor = rate[delete_factor as usize];
                            TRACE!("deleting files with rating %ld or less\n", delete_factor);
                            hash_table_off = 0;
                            while urlcache_next_entry(
                                header,
                                core::ptr::addr_of_mut!(hash_table_off),
                                core::ptr::addr_of_mut!(hash_table_entry),
                                core::ptr::addr_of_mut!(hash_entry),
                                core::ptr::addr_of_mut!(entry),
                            ) != 0
                            {
                                if (*entry).signature != URL_SIGNATURE {
                                    continue;
                                }
                                url_entry = entry as *mut entry_url;
                                if (*url_entry).cache_entry_type & filter != 0 {
                                    continue;
                                }
                                if urlcache_rate_entry(url_entry, core::ptr::addr_of_mut!(cur_time))
                                    <= delete_factor
                                {
                                    TRACE!(
                                        "deleting file: %s\n",
                                        debugstr_a(
                                            (url_entry as *mut core::ffi::c_char)
                                                .offset((*url_entry).local_name_off as isize)
                                        )
                                    );
                                    urlcache_entry_delete(container, header, hash_entry);
                                    if (*header)
                                        .cache_usage
                                        .QuadPart
                                        .wrapping_add((*header).exempt_usage.QuadPart)
                                        <= desired_size
                                    {
                                        break;
                                    }
                                    /* Allow other threads to use cache while cleaning */
                                    cache_container_unlock_index(container, header);
                                    if WaitForSingleObject(dll_unload_event, 0)
                                        == WAIT_OBJECT_0
                                    {
                                        TRACE!("got dll_unload_event - finishing\n");
                                        return (TRUE) as BOOL;
                                    }
                                    Sleep(0);
                                    header = cache_container_lock_index(container);
                                }
                            }
                            TRACE!(
                                "cache size after cleaning 0x%s/0x%s\n",
                                wine_dbgstr_longlong(
                                    (*header)
                                        .cache_usage
                                        .QuadPart
                                        .wrapping_add((*header).exempt_usage.QuadPart)
                                ),
                                wine_dbgstr_longlong((*header).cache_limit.QuadPart)
                            );
                            cache_container_unlock_index(container, header);
                        }
                    }
                }
            }
        }
        container = ((*container).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(cache_container, entry) as isize))
            as *mut cache_container;
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn FreeUrlCacheSpaceA(
    lpszCachePath: LPCSTR,
    dwSize: DWORD,
    dwFilter: DWORD,
) -> BOOL {
    let mut ret: BOOL = (FALSE as i32);
    let mut path: *mut WCHAR = strdupAtoW(lpszCachePath as *const ::core::ffi::c_char);
    if lpszCachePath.is_null() || !path.is_null() {
        ret = FreeUrlCacheSpaceW(path as LPCWSTR, dwSize, dwFilter);
    }
    free(path as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn UnlockUrlCacheEntryFileA(lpszUrlName: LPCSTR, dwReserved: DWORD) -> BOOL {
    let mut pHeader: *mut urlcache_header = core::ptr::null_mut();
    let mut pHashEntry: *mut hash_entry = core::ptr::null_mut();
    let mut pEntry: *mut entry_header = core::ptr::null_mut();
    let mut pUrlEntry: *mut entry_url = core::ptr::null_mut();
    let mut pContainer: *mut cache_container = core::ptr::null_mut();
    let mut error: DWORD;

    if dwReserved != 0 {
        ERR!("dwReserved != 0\n");
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    error = cache_containers_find(lpszUrlName, core::ptr::addr_of_mut!(pContainer));
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    error = cache_container_open_index(pContainer, (MIN_BLOCK_NO) as DWORD);
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    pHeader = cache_container_lock_index(pContainer);
    if pHeader.is_null() {
        return (FALSE) as BOOL;
    }

    if urlcache_find_hash_entry(pHeader, lpszUrlName, core::ptr::addr_of_mut!(pHashEntry)) == 0 {
        cache_container_unlock_index(pContainer, pHeader);
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    pEntry = (pHeader as LPBYTE).offset((*pHashEntry).offset as isize) as *mut entry_header;
    if (*pEntry).signature != URL_SIGNATURE {
        cache_container_unlock_index(pContainer, pHeader);
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    pUrlEntry = pEntry as *mut entry_url;

    if (*pUrlEntry).use_count == 0 {
        cache_container_unlock_index(pContainer, pHeader);
        return (FALSE) as BOOL;
    }
    (*pUrlEntry).use_count = (*pUrlEntry).use_count.wrapping_sub(1);
    if (*pUrlEntry).use_count == 0 {
        urlcache_hash_entry_set_flags(pHashEntry, (HASHTABLE_URL) as DWORD);
        if (*pUrlEntry).cache_entry_type & PENDING_DELETE_CACHE_ENTRY != 0 {
            urlcache_entry_delete(pContainer, pHeader, pHashEntry);
        }
    }

    cache_container_unlock_index(pContainer, pHeader);

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn UnlockUrlCacheEntryFileW(lpszUrlName: LPCWSTR, dwReserved: DWORD) -> BOOL {
    let mut url: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    if urlcache_encode_url_alloc(lpszUrlName, core::ptr::addr_of_mut!(url)) == 0 {
        return (FALSE) as BOOL;
    }
    ret = UnlockUrlCacheEntryFileA(url as LPCSTR, dwReserved);
    free(url as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn urlcache_entry_create(
    url: *const ::core::ffi::c_char,
    ext: *const ::core::ffi::c_char,
    full_path: *mut WCHAR,
) -> BOOL {
    let mut container: *mut cache_container = ::core::ptr::null_mut::<cache_container>();
    let mut header: *mut urlcache_header = ::core::ptr::null_mut::<urlcache_header>();
    let mut file_name: [::core::ffi::c_char; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut extW: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut cache_dir: BYTE = 0;
    let mut full_path_len: LONG = 0;
    let mut ext_len: LONG = 0 as LONG;
    let mut generate_name: BOOL = FALSE as BOOL;
    let mut error: DWORD = 0;
    let mut file: HANDLE = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut ft: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut uc: URL_COMPONENTSA = ::core::mem::zeroed::<URL_COMPONENTSA>();
    let mut i: ::core::ffi::c_int = 0;

    TRACE!(
        "(%s, %s, %p)\n",
        debugstr_a(url),
        debugstr_a(ext),
        full_path
    );

    memset(
        &raw mut uc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<URL_COMPONENTSA>() as usize,
    );
    uc.dwStructSize = ::core::mem::size_of::<URL_COMPONENTSA>() as DWORD;
    uc.dwUrlPathLength = 1 as DWORD;
    uc.dwExtraInfoLength = 1 as DWORD;
    if InternetCrackUrlA(
        url as LPCSTR,
        0 as DWORD,
        0 as DWORD,
        &raw mut uc,
    ) == 0
    {
        uc.dwUrlPathLength = 0 as DWORD;
    }

    if uc.dwUrlPathLength == 0 {
        file_name[0 as usize] = 0 as ::core::ffi::c_char;
    } else {
        let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut e: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();

        e = uc.lpszUrlPath.offset(uc.dwUrlPathLength as isize) as *mut ::core::ffi::c_char;
        p = e;
        while p > uc.lpszUrlPath
            && *p.offset(-(1 as isize)) as ::core::ffi::c_int != '/' as i32
            && *p.offset(-(1 as isize)) as ::core::ffi::c_int != '\\' as i32
            && *p.offset(-(1 as isize)) as ::core::ffi::c_int != '.' as i32
        {
            p = p.offset(-1);
        }
        if p > uc.lpszUrlPath
            && *p.offset(-(1 as isize)) as ::core::ffi::c_int == '.' as i32
        {
            e = p.offset(-(1 as isize));
            while p > uc.lpszUrlPath
                && *p.offset(-(1 as isize)) as ::core::ffi::c_int != '/' as i32
                && *p.offset(-(1 as isize)) as ::core::ffi::c_int != '\\' as i32
            {
                p = p.offset(-1);
            }
        }

        if e.offset_from(p) as ::core::ffi::c_longlong >= MAX_PATH as ::core::ffi::c_longlong {
            e = p
                .offset(MAX_PATH as isize)
                .offset(-(1 as isize));
        }
        memcpy(
            &raw mut file_name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            p as *const ::core::ffi::c_void,
            e.offset_from(p) as ::core::ffi::c_longlong as usize,
        );
        file_name[e.offset_from(p) as ::core::ffi::c_longlong as usize] =
            0 as ::core::ffi::c_char;

        p = &raw mut file_name as *mut ::core::ffi::c_char;
        while *p != 0 {
            match *p as ::core::ffi::c_int {
                60 | 62 | 58 | 34 | 124 | 63 | 42 => {
                    *p = '_' as i32 as ::core::ffi::c_char;
                }
                _ => {}
            }
            p = p.offset(1);
        }
    }

    if file_name[0 as usize] == 0 {
        generate_name = TRUE as BOOL;
    }

    error = cache_containers_find(url, &raw mut container);
    if error != ERROR_SUCCESS as DWORD {
        SetLastError(error);
        return FALSE as BOOL;
    }

    error = cache_container_open_index(container, MIN_BLOCK_NO as DWORD);
    if error != ERROR_SUCCESS as DWORD {
        SetLastError(error);
        return FALSE as BOOL;
    }

    header = cache_container_lock_index(container);
    if header.is_null() {
        return FALSE as BOOL;
    }

    if (*header).dirs_no != 0 {
        cache_dir = ((rand() as DWORD) % (*header).dirs_no) as BYTE;
    } else {
        cache_dir = CACHE_CONTAINER_NO_SUBDIR as BYTE;
    }

    full_path_len = (MAX_PATH as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as LONG;
    if urlcache_create_file_pathW(
        container,
        header,
        &raw mut file_name as *mut ::core::ffi::c_char as LPCSTR,
        cache_dir,
        full_path,
        &raw mut full_path_len,
        TRUE as BOOL,
    ) == 0
    {
        WARN!(
            "Failed to get full path for filename %s, needed %lu bytes.\n",
            debugstr_a(&raw const file_name as *const ::core::ffi::c_char),
            full_path_len
        );
        cache_container_unlock_index(container, header);
        return FALSE as BOOL;
    }
    full_path_len = (full_path_len as usize)
        .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
        .wrapping_sub(1 as usize) as LONG;

    cache_container_unlock_index(container, header);

    if !ext.is_null() {
        let mut p_0: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

        extW[0 as usize] = '.' as i32 as WCHAR;
        ext_len = MultiByteToWideChar(
            CP_ACP as UINT,
            0 as DWORD,
            ext as LPCSTR,
            -(1 as ::core::ffi::c_int),
            (&raw mut extW as *mut WCHAR).offset(1 as isize),
            (MAX_PATH as ::core::ffi::c_int) - (1 as ::core::ffi::c_int),
        ) as LONG;

        p_0 = &raw mut extW as *mut WCHAR;
        while *p_0 != 0 {
            match *p_0 as ::core::ffi::c_int {
                60 | 62 | 58 | 34 | 124 | 63 | 42 => {
                    *p_0 = '_' as i32 as WCHAR;
                }
                _ => {}
            }
            p_0 = p_0.offset(1);
        }
        if *p_0.offset(-(1 as isize)) as ::core::ffi::c_int == ' ' as i32
            || *p_0.offset(-(1 as isize)) as ::core::ffi::c_int == '.' as i32
        {
            *p_0.offset(-(1 as isize)) = '_' as i32 as WCHAR;
        }
    } else {
        extW[0 as usize] = '\0' as i32 as WCHAR;
    }

    if generate_name == 0
        && full_path_len + (5 as LONG) + ext_len >= (MAX_PATH as LONG)
    {
        full_path_len = (MAX_PATH as LONG)
            - (5 as LONG)
            - ext_len
            - (1 as LONG);
    }

    i = 0 as ::core::ffi::c_int;
    while i < 255 as ::core::ffi::c_int && generate_name == 0 {
        wsprintfW(
            full_path.offset(full_path_len as isize),
            RUSTCONV_WSTR_29AA8EF8D9BB.as_ptr(),
            i,
            &raw mut extW as *mut WCHAR,
        );

        TRACE!(
            "Trying: %s\n",
            debugstr_w(full_path)
        );
        file = CreateFileW(
            full_path as LPCWSTR,
            GENERIC_READ as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            CREATE_NEW as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        );
        if file != (INVALID_HANDLE_VALUE as HANDLE) {
            CloseHandle(file);
            return TRUE as BOOL;
        }
        i += 1;
    }

    if full_path_len + (8 as LONG) + ext_len >= (MAX_PATH as LONG) {
        full_path_len = (MAX_PATH as LONG)
            - (8 as LONG)
            - ext_len
            - (1 as LONG);
    }

    /* Try to generate random name */
    GetSystemTimeAsFileTime(&raw mut ft);
    lstrcpyW(
        full_path
            .offset(full_path_len as isize)
            .offset(8 as isize),
        &raw mut extW as *mut WCHAR as LPCWSTR,
    );

    i = 0 as ::core::ffi::c_int;
    while i < 255 as ::core::ffi::c_int {
        let mut j: ::core::ffi::c_int = 0;
        let mut n: ULONGLONG = ft.dwHighDateTime as ULONGLONG;
        n <<= 32 as u32;
        n = n.wrapping_add(ft.dwLowDateTime as ULONGLONG);
        n ^= (i as ULONGLONG) << (48 as u32);

        j = 0 as ::core::ffi::c_int;
        while j < 8 as ::core::ffi::c_int {
            let mut r: ::core::ffi::c_int =
                n.wrapping_rem(36 as ULONGLONG) as ::core::ffi::c_int;
            n = n.wrapping_div(37 as ULONGLONG);
            *full_path.offset((full_path_len + j as LONG) as isize) =
                (if r < 10 as ::core::ffi::c_int {
                    '0' as i32 + r
                } else {
                    'A' as i32 + r - 10 as ::core::ffi::c_int
                }) as WCHAR;
            j += 1;
        }

        TRACE!(
            "Trying: %s\n",
            debugstr_w(full_path)
        );
        file = CreateFileW(
            full_path as LPCWSTR,
            GENERIC_READ as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            CREATE_NEW as DWORD,
            0 as DWORD,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        );
        if file != (INVALID_HANDLE_VALUE as HANDLE) {
            CloseHandle(file);
            return TRUE as BOOL;
        }
        i += 1;
    }

    WARN!("Could not find a unique filename\n");
    return FALSE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CreateUrlCacheEntryA(
    lpszUrlName: LPCSTR,
    dwExpectedFileSize: DWORD,
    lpszFileExtension: LPCSTR,
    lpszFileName: LPSTR,
    dwReserved: DWORD,
) -> BOOL {
    let mut file_name: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];

    if dwReserved != 0 {
        FIXME!("dwReserved 0x%08lx\n", dwReserved);
    }

    if urlcache_entry_create(
        lpszUrlName as *const ::core::ffi::c_char,
        lpszFileExtension as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(file_name) as *mut WCHAR,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    if WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(file_name) as *mut WCHAR as LPCWSTR,
        -1,
        lpszFileName,
        (MAX_PATH as i32),
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateUrlCacheEntryW(lpszUrlName: LPCWSTR, dwExpectedFileSize: DWORD, lpszFileExtension: LPCWSTR, lpszFileName: LPWSTR, dwReserved: DWORD) -> BOOL {
    let mut url: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ext: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL;

    if dwReserved != 0 {
        FIXME!("dwReserved 0x%08lx\n", dwReserved);
    }

    if !lpszFileExtension.is_null() {
        ext = strdupWtoUTF8(lpszFileExtension as *const WCHAR);
        if ext.is_null() {
            return (FALSE) as BOOL;
        }
    }

    if urlcache_encode_url_alloc(lpszUrlName as *const WCHAR, core::ptr::addr_of_mut!(url)) == 0 {
        free(ext as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    ret = urlcache_entry_create(url, ext, lpszFileName as *mut WCHAR);
    free(ext as *mut core::ffi::c_void);
    free(url as *mut core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn urlcache_entry_commit(
    url: *const ::core::ffi::c_char,
    mut file_name: *const WCHAR,
    mut expire_time: FILETIME,
    mut modify_time: FILETIME,
    entry_type: DWORD,
    header_info: *mut BYTE,
    header_size: DWORD,
    mut file_ext: *const ::core::ffi::c_char,
    original_url: *const ::core::ffi::c_char,
) -> BOOL {
    let mut container: *mut cache_container = core::ptr::null_mut();
    let mut header: *mut urlcache_header = core::ptr::null_mut();
    let mut hash_entry: *mut hash_entry = core::ptr::null_mut();
    let mut entry: *mut entry_header = core::ptr::null_mut();
    let mut url_entry: *mut entry_url = core::ptr::null_mut();
    let mut url_entry_offset: DWORD = 0;
    let mut size: DWORD = DWORD_ALIGN!(core::mem::size_of::<entry_url>() as DWORD);
    let mut file_name_off: DWORD = 0 as DWORD;
    let mut header_info_off: DWORD = 0 as DWORD;
    let mut file_ext_off: DWORD = 0 as DWORD;
    let mut file_attr: WIN32_FILE_ATTRIBUTE_DATA = core::mem::zeroed();
    let mut file_size: LARGE_INTEGER = core::mem::zeroed();
    let mut dir_id: BYTE = 0;
    let mut file_name_no_container: [::core::ffi::c_char; (MAX_PATH) as _] =
        [0; (MAX_PATH) as _];
    let mut local_file_name: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut hit_rate: DWORD = 0 as DWORD;
    let mut exempt_delta: DWORD = 0 as DWORD;
    let mut error: DWORD;

    if (entry_type & STICKY_CACHE_ENTRY as DWORD) != 0 && file_name.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    if !original_url.is_null() {
        WARN!(": original_url ignored\n");
    }

    memset(
        &raw mut file_attr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<WIN32_FILE_ATTRIBUTE_DATA>() as size_t,
    );
    if !file_name.is_null() {
        if GetFileAttributesExW(
            file_name as LPCWSTR,
            GetFileExInfoStandard,
            &raw mut file_attr as PVOID,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
    }
    file_size.u.LowPart = file_attr.nFileSizeLow;
    file_size.u.HighPart = file_attr.nFileSizeHigh as LONG;

    error = cache_containers_find(url, &raw mut container);
    if error != ERROR_SUCCESS as DWORD {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    error = cache_container_open_index(container, MIN_BLOCK_NO as DWORD);
    if error != ERROR_SUCCESS as DWORD {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    header = cache_container_lock_index(container);
    if header.is_null() {
        return (FALSE) as BOOL;
    }

    if urlcache_find_hash_entry(header, url as LPCSTR, &raw mut hash_entry) != 0 {
        let mut url_entry: *mut entry_url =
            (header as LPBYTE).offset((*hash_entry).offset as isize) as *mut entry_url;

        if urlcache_hash_entry_is_locked(hash_entry, url_entry) != 0 {
            cache_container_unlock_index(container, header);
            SetLastError(ERROR_SHARING_VIOLATION as DWORD);
            return (FALSE) as BOOL;
        }

        hit_rate = (*url_entry).hit_rate;
        exempt_delta = (*url_entry).exempt_delta;
        urlcache_entry_delete(container, header, hash_entry);
    }

    if (*header).dirs_no != 0 {
        dir_id = 0 as BYTE;
    } else {
        dir_id = CACHE_CONTAINER_NO_SUBDIR as BYTE;
    }

    if !file_name.is_null() {
        let mut bFound: BOOL = FALSE as BOOL;

        if wcsncmp(
            file_name as *const WCHAR,
            (*container).path as *const WCHAR,
            lstrlenW((*container).path as LPCWSTR) as size_t,
        ) != 0
        {
            ERR!(
                "path %s must begin with cache content path %s\n",
                debugstr_w(file_name),
                debugstr_w((*container).path as *const WCHAR)
            );
            cache_container_unlock_index(container, header);
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }

        /* skip container path prefix */
        file_name = file_name
            .offset(lstrlenW((*container).path as LPCWSTR) as isize);

        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            file_name as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            &raw mut file_name_no_container as LPSTR,
            MAX_PATH as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        local_file_name = &raw mut file_name_no_container as *mut ::core::ffi::c_char;

        if (*header).dirs_no != 0 {
            dir_id = 0 as BYTE;
            while (dir_id as DWORD) < (*header).dirs_no {
                if strncmp(
                    (&raw mut (*header).directory_data[dir_id as usize].name)
                        as *const ::core::ffi::c_char,
                    local_file_name,
                    DIR_LENGTH as size_t,
                ) == 0
                {
                    bFound = TRUE as BOOL;
                    break;
                } else {
                    dir_id = dir_id.wrapping_add(1);
                }
            }

            if bFound == 0 {
                ERR!(
                    "cache directory not found in path %s\n",
                    debugstr_w(file_name)
                );
                cache_container_unlock_index(container, header);
                SetLastError(ERROR_INVALID_PARAMETER as DWORD);
                return (FALSE) as BOOL;
            }

            file_name = file_name.offset(
                (DIR_LENGTH + 1) as isize,
            );
            local_file_name = local_file_name.offset(
                (DIR_LENGTH + 1) as isize,
            );
        }
    }

    size = DWORD_ALIGN!(
        size + strlen(url) as DWORD + 1 as DWORD,
    );
    if !file_name.is_null() {
        file_name_off = size;
        size = DWORD_ALIGN!(
            size
                + strlen(local_file_name) as DWORD
                + 1 as DWORD,
        );
    }
    if !header_info.is_null() && header_size != 0 {
        header_info_off = size;
        size = DWORD_ALIGN!(size + header_size);
    }
    let mut file_ext_ok: bool = false;
    if !file_ext.is_null() {
        file_ext_off = strlen(file_ext) as DWORD;
        file_ext_ok = file_ext_off != 0;
    }
    if file_ext_ok {
        let mut len: DWORD = file_ext_off;

        file_ext_off = size;
        size = DWORD_ALIGN!(size + len + 1 as DWORD);
    }

    /* round up to next block */
    if size % BLOCKSIZE as DWORD != 0 {
        size -= size % BLOCKSIZE as DWORD;
        size += BLOCKSIZE as DWORD;
    }

    error = urlcache_entry_alloc(
        header,
        size / BLOCKSIZE as DWORD,
        &raw mut entry,
    );
    while error == ERROR_HANDLE_DISK_FULL as DWORD {
        error = cache_container_clean_index(container, &raw mut header);
        if error == ERROR_SUCCESS as DWORD {
            error = urlcache_entry_alloc(
                header,
                size / BLOCKSIZE as DWORD,
                &raw mut entry,
            );
        }
    }
    if error != ERROR_SUCCESS as DWORD {
        cache_container_unlock_index(container, header);
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    /* FindFirstFreeEntry fills in blocks used */
    url_entry = entry as *mut entry_url;
    url_entry_offset = (url_entry as LPBYTE).offset_from(header as LPBYTE) as DWORD;
    (*url_entry).header.signature = URL_SIGNATURE as DWORD;
    (*url_entry).cache_dir = dir_id;
    (*url_entry).cache_entry_type = entry_type | (*container).default_entry_type;
    (*url_entry).header_info_size = header_size;
    if (entry_type & STICKY_CACHE_ENTRY as DWORD) != 0 && exempt_delta == 0 {
        /* Sticky entries have a default exempt time of one day */
        exempt_delta = 86400 as DWORD;
    }
    (*url_entry).exempt_delta = exempt_delta;
    (*url_entry).hit_rate = hit_rate.wrapping_add(1 as DWORD);
    (*url_entry).file_extension_off = file_ext_off;
    (*url_entry).header_info_off = header_info_off;
    (*url_entry).local_name_off = file_name_off;
    (*url_entry).url_off = DWORD_ALIGN!(core::mem::size_of::<entry_url>() as DWORD);
    (*url_entry).size.QuadPart = file_size.QuadPart as ULONGLONG;
    (*url_entry).use_count = 0 as DWORD;
    GetSystemTimeAsFileTime(&raw mut (*url_entry).access_time);
    (*url_entry).modification_time = modify_time;
    file_time_to_dos_date_time(
        &raw mut (*url_entry).access_time,
        &raw mut (*url_entry).sync_date,
        &raw mut (*url_entry).sync_time,
    );
    file_time_to_dos_date_time(
        &raw mut expire_time,
        &raw mut (*url_entry).expire_date,
        &raw mut (*url_entry).expire_time,
    );
    file_time_to_dos_date_time(
        &raw mut file_attr.ftLastWriteTime,
        &raw mut (*url_entry).write_date,
        &raw mut (*url_entry).write_time,
    );

    /*** Unknowns ***/
    (*url_entry).unk1 = 0 as DWORD;
    (*url_entry).unk2 = 0 as DWORD;
    (*url_entry).unk3 = 0x60 as DWORD;
    (*url_entry).unk4 = 0 as BYTE;
    (*url_entry).unk5 = 0x1010 as WORD;
    (*url_entry).unk7 = 0 as DWORD;
    (*url_entry).unk8 = 0 as DWORD;

    strcpy(
        (url_entry as LPSTR).offset((*url_entry).url_off as isize),
        url,
    );
    if file_name_off != 0 {
        strcpy(
            (url_entry as LPBYTE).offset(file_name_off as isize) as *mut ::core::ffi::c_char,
            local_file_name,
        );
    }
    if header_info_off != 0 {
        memcpy(
            (url_entry as LPBYTE).offset(header_info_off as isize) as *mut ::core::ffi::c_void,
            header_info as *const ::core::ffi::c_void,
            header_size as size_t,
        );
    }
    if file_ext_off != 0 {
        strcpy(
            (url_entry as LPBYTE).offset(file_ext_off as isize) as *mut ::core::ffi::c_char,
            file_ext,
        );
    }

    error = urlcache_hash_entry_create(
        header,
        url as LPCSTR,
        url_entry_offset,
        HASHTABLE_URL as DWORD,
    );
    while error == ERROR_HANDLE_DISK_FULL as DWORD {
        error = cache_container_clean_index(container, &raw mut header);
        if error == ERROR_SUCCESS as DWORD {
            url_entry = (header as LPBYTE).offset(url_entry_offset as isize) as *mut entry_url;
            error = urlcache_hash_entry_create(
                header,
                url as LPCSTR,
                url_entry_offset,
                HASHTABLE_URL as DWORD,
            );
        }
    }
    if error != ERROR_SUCCESS as DWORD {
        urlcache_entry_free(header, &raw mut (*url_entry).header);
        cache_container_unlock_index(container, header);
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    if ((*url_entry).cache_dir as DWORD) < (*header).dirs_no {
        (*header).directory_data[(*url_entry).cache_dir as usize].files_no = (*header)
            .directory_data[(*url_entry).cache_dir as usize]
            .files_no
            .wrapping_add(1);
    }
    if (entry_type & STICKY_CACHE_ENTRY as DWORD) != 0 {
        (*header).exempt_usage.QuadPart = (*header)
            .exempt_usage
            .QuadPart
            .wrapping_add(file_size.QuadPart as ULONGLONG);
    } else {
        (*header).cache_usage.QuadPart = (*header)
            .cache_usage
            .QuadPart
            .wrapping_add(file_size.QuadPart as ULONGLONG);
    }
    if (*header)
        .cache_usage
        .QuadPart
        .wrapping_add((*header).exempt_usage.QuadPart)
        > (*header).cache_limit.QuadPart
    {
        handle_full_cache();
    }

    cache_container_unlock_index(container, header);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn CommitUrlCacheEntryA(
    lpszUrlName: LPCSTR,
    lpszLocalFileName: LPCSTR,
    ExpireTime: FILETIME,
    LastModifiedTime: FILETIME,
    CacheEntryType: DWORD,
    lpHeaderInfo: LPBYTE,
    dwHeaderSize: DWORD,
    lpszFileExtension: LPCSTR,
    lpszOriginalUrl: LPCSTR,
) -> BOOL {
    let mut file_name: *mut WCHAR = core::ptr::null_mut();
    let mut ret: BOOL;

    if !lpszLocalFileName.is_null() {
        file_name = strdupAtoW(lpszLocalFileName);
        if file_name.is_null() {
            return (FALSE) as BOOL;
        }
    }

    ret = urlcache_entry_commit(
        lpszUrlName,
        file_name,
        ExpireTime,
        LastModifiedTime,
        CacheEntryType,
        lpHeaderInfo,
        dwHeaderSize,
        lpszFileExtension,
        lpszOriginalUrl,
    );
    free(file_name as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn CommitUrlCacheEntryW(lpszUrlName: LPCWSTR, lpszLocalFileName: LPCWSTR, ExpireTime: FILETIME, LastModifiedTime: FILETIME, CacheEntryType: DWORD, lpHeaderInfo: LPWSTR, mut dwHeaderSize: DWORD, lpszFileExtension: LPCWSTR, lpszOriginalUrl: LPCWSTR) -> BOOL {
    let mut url: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut original_url: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut file_ext: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut header_info: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL = 0;

    if urlcache_encode_url_alloc(lpszUrlName, core::ptr::addr_of_mut!(url)) == 0 {
        return (FALSE) as BOOL;
    }

    if !lpHeaderInfo.is_null() {
        header_info = strdupWtoUTF8(lpHeaderInfo);
        if header_info.is_null() {
            free(url as *mut core::ffi::c_void);
            return (FALSE) as BOOL;
        }
        dwHeaderSize = strlen(header_info) as DWORD;
    }

    if !lpszFileExtension.is_null() {
        file_ext = strdupWtoA(lpszFileExtension);
        if file_ext.is_null() {
            free(url as *mut core::ffi::c_void);
            free(header_info as *mut core::ffi::c_void);
            return (FALSE) as BOOL;
        }
    }

    if !lpszOriginalUrl.is_null()
        && urlcache_encode_url_alloc(lpszOriginalUrl, core::ptr::addr_of_mut!(original_url)) == 0
    {
        free(url as *mut core::ffi::c_void);
        free(header_info as *mut core::ffi::c_void);
        free(file_ext as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    ret = urlcache_entry_commit(
        url,
        lpszLocalFileName,
        ExpireTime,
        LastModifiedTime,
        CacheEntryType,
        header_info as LPBYTE,
        dwHeaderSize,
        file_ext,
        original_url,
    );
    free(url as *mut core::ffi::c_void);
    free(header_info as *mut core::ffi::c_void);
    free(file_ext as *mut core::ffi::c_void);
    free(original_url as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn ReadUrlCacheEntryStream(
    hUrlCacheStream: HANDLE,
    dwLocation: DWORD,
    lpBuffer: LPVOID,
    lpdwLen: LPDWORD,
    dwReserved: DWORD,
) -> BOOL {
    /* Get handle to file from 'stream' */
    let pStream: *mut stream_handle = hUrlCacheStream as *mut stream_handle;

    if dwReserved != 0 {
        ERR!("dwReserved != 0\n");
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    if IsBadReadPtr(
        pStream as *const core::ffi::c_void,
        core::mem::size_of::<stream_handle>() as UINT_PTR,
    ) != 0
        || IsBadStringPtrA(
            core::ptr::addr_of_mut!((*pStream).url) as *mut CHAR as LPCSTR,
            INTERNET_MAX_URL_LENGTH as UINT_PTR,
        ) != 0
    {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    if SetFilePointer(
        (*pStream).file,
        dwLocation as LONG,
        core::ptr::null_mut::<LONG>(),
        FILE_CURRENT as DWORD,
    ) == INVALID_SET_FILE_POINTER
    {
        return (FALSE) as BOOL;
    }
    return ReadFile(
        (*pStream).file,
        lpBuffer as PVOID,
        *lpdwLen,
        lpdwLen as PDWORD,
        core::ptr::null_mut::<_OVERLAPPED>(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn RetrieveUrlCacheEntryStreamA(
    lpszUrlName: LPCSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwCacheEntryInfoBufferSize: LPDWORD,
    fRandomRead: BOOL,
    dwReserved: DWORD,
) -> HANDLE {
    let mut stream: *mut stream_handle;
    let mut file: HANDLE;

    if RetrieveUrlCacheEntryFileA(lpszUrlName, lpCacheEntryInfo, lpdwCacheEntryInfoBufferSize, dwReserved) == 0 {
        return core::ptr::null_mut();
    }

    file = CreateFileA(
        (*lpCacheEntryInfo).lpszLocalFileName,
        GENERIC_READ,
        FILE_SHARE_READ,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        if fRandomRead != 0 { FILE_FLAG_RANDOM_ACCESS } else { 0 },
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        UnlockUrlCacheEntryFileA(lpszUrlName, 0 as DWORD);
        return core::ptr::null_mut();
    }

    /* allocate handle storage space */
    stream = malloc(
        (core::mem::size_of::<stream_handle>() as size_t).wrapping_add(
            strlen(lpszUrlName as *const i8).wrapping_mul(core::mem::size_of::<CHAR>() as size_t),
        ),
    ) as *mut stream_handle;
    if stream.is_null() {
        CloseHandle(file);
        UnlockUrlCacheEntryFileA(lpszUrlName, 0 as DWORD);
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return core::ptr::null_mut();
    }

    (*stream).file = file;
    strcpy(
        core::ptr::addr_of_mut!((*stream).url) as *mut i8,
        lpszUrlName as *const i8,
    );
    return stream as HANDLE;
}

#[no_mangle]
pub unsafe extern "system" fn RetrieveUrlCacheEntryStreamW(
    lpszUrlName: LPCWSTR,
    lpCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    lpdwCacheEntryInfoBufferSize: LPDWORD,
    fRandomRead: BOOL,
    dwReserved: DWORD,
) -> HANDLE {
    let mut len: DWORD;
    /* NOTE: this is not the same as the way that the native
     * version allocates 'stream' handles. I did it this way
     * as it is much easier and no applications should depend
     * on this behaviour. (Native version appears to allocate
     * indices into a table)
     */
    let mut stream: *mut stream_handle;
    let mut file: HANDLE;

    len = urlcache_encode_url(lpszUrlName as *const WCHAR, core::ptr::null_mut::<i8>(), 0 as i32) as DWORD;
    if len == 0 {
        return core::ptr::null_mut();
    }

    if RetrieveUrlCacheEntryFileW(
        lpszUrlName,
        lpCacheEntryInfo,
        lpdwCacheEntryInfoBufferSize,
        dwReserved,
    ) == 0
    {
        return core::ptr::null_mut();
    }

    file = CreateFileW(
        (*lpCacheEntryInfo).lpszLocalFileName as LPCWSTR,
        GENERIC_READ,
        FILE_SHARE_READ as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        (if fRandomRead != 0 {
            FILE_FLAG_RANDOM_ACCESS
        } else {
            0
        }) as DWORD,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        UnlockUrlCacheEntryFileW(lpszUrlName, 0 as DWORD);
        return core::ptr::null_mut();
    }

    /* allocate handle storage space */
    stream = malloc(
        (core::mem::size_of::<stream_handle>()).wrapping_add(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ),
    ) as *mut stream_handle;
    if stream.is_null() {
        CloseHandle(file);
        UnlockUrlCacheEntryFileW(lpszUrlName, 0 as DWORD);
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return core::ptr::null_mut();
    }

    (*stream).file = file;
    if urlcache_encode_url(
        lpszUrlName as *const WCHAR,
        core::ptr::addr_of_mut!((*stream).url) as *mut i8,
        len as i32,
    ) == 0
    {
        CloseHandle(file);
        UnlockUrlCacheEntryFileW(lpszUrlName, 0 as DWORD);
        free(stream as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    return stream as HANDLE;
}

#[no_mangle]
pub unsafe extern "system" fn UnlockUrlCacheEntryStream(
    hUrlCacheStream: HANDLE,
    dwReserved: DWORD,
) -> BOOL {
    let pStream: *mut stream_handle = hUrlCacheStream as *mut stream_handle;

    if dwReserved != 0 {
        ERR!("dwReserved != 0\n");
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if IsBadReadPtr(pStream as *const ::core::ffi::c_void, ::core::mem::size_of::<stream_handle>() as UINT_PTR) != 0
        || IsBadStringPtrA(
            core::ptr::addr_of_mut!((*pStream).url) as *mut CHAR as LPCSTR,
            INTERNET_MAX_URL_LENGTH as UINT_PTR,
        ) != 0
    {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    if !(UnlockUrlCacheEntryFileA(
        core::ptr::addr_of_mut!((*pStream).url) as *mut CHAR as LPCSTR,
        0,
    ) != 0) {
        return (FALSE) as BOOL;
    }

    CloseHandle((*pStream).file);
    free(pStream as *mut ::core::ffi::c_void);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DeleteUrlCacheEntryA(lpszUrlName: LPCSTR) -> BOOL {
    let mut pContainer: *mut cache_container = core::ptr::null_mut();
    let mut pHeader: *mut urlcache_header = core::ptr::null_mut();
    let mut pHashEntry: *mut hash_entry = core::ptr::null_mut();
    let mut error: DWORD = 0;
    let mut ret: BOOL = 0;
    WINE_TRACE!("(%s)\n", debugstr_a(lpszUrlName as *const core::ffi::c_char));
    error = cache_containers_find(
        lpszUrlName as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(pContainer),
    );
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    error = cache_container_open_index(pContainer, (MIN_BLOCK_NO) as DWORD);
    if error != ERROR_SUCCESS {
        SetLastError(error);
        return (FALSE) as BOOL;
    }

    pHeader = cache_container_lock_index(pContainer);
    if pHeader.is_null() {
        return (FALSE) as BOOL;
    }

    if urlcache_find_hash_entry(pHeader, lpszUrlName, core::ptr::addr_of_mut!(pHashEntry)) == 0 {
        cache_container_unlock_index(pContainer, pHeader);
        WINE_TRACE!("entry %s not found!\n", debugstr_a(lpszUrlName as *const core::ffi::c_char));
        SetLastError(ERROR_FILE_NOT_FOUND);
        return (FALSE) as BOOL;
    }

    ret = urlcache_entry_delete(pContainer, pHeader, pHashEntry);

    cache_container_unlock_index(pContainer, pHeader);

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DeleteUrlCacheEntryW(lpszUrlName: LPCWSTR) -> BOOL {
    let mut url: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: BOOL = 0;
    if urlcache_encode_url_alloc(lpszUrlName as *const WCHAR, core::ptr::addr_of_mut!(url)) == 0 {
        return (FALSE) as BOOL;
    }
    ret = DeleteUrlCacheEntryA(url as LPCSTR);
    free(url as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn DeleteUrlCacheContainerA(d1: DWORD, d2: DWORD) -> BOOL {
    // FIXME("(0x%08lx, 0x%08lx) stub\n", d1, d2);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DeleteUrlCacheContainerW(d1: DWORD, d2: DWORD) -> BOOL {
    // FIXME("(0x%08lx, 0x%08lx) stub\n", d1, d2);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateUrlCacheContainerA(
    d1: DWORD,
    d2: DWORD,
    d3: DWORD,
    d4: DWORD,
    d5: DWORD,
    d6: DWORD,
    d7: DWORD,
    d8: DWORD,
) -> BOOL {
    // FIXME("(0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx) stub\n", d1, d2, d3, d4, d5, d6, d7, d8);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateUrlCacheContainerW(
    d1: DWORD,
    d2: DWORD,
    d3: DWORD,
    d4: DWORD,
    d5: DWORD,
    d6: DWORD,
    d7: DWORD,
    d8: DWORD,
) -> BOOL {
    // FIXME("(0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx, 0x%08lx) stub\n", d1, d2, d3, d4, d5, d6, d7, d8);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheContainerA(
    p1: LPVOID,
    p2: LPVOID,
    p3: LPVOID,
    d1: DWORD,
) -> HANDLE {
    // FIXME("(%p, %p, %p, 0x%08lx) stub\n", p1, p2, p3, d1 );
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheContainerW(
    p1: LPVOID,
    p2: LPVOID,
    p3: LPVOID,
    d1: DWORD,
) -> HANDLE {
    // FIXME("(%p, %p, %p, 0x%08lx) stub\n", p1, p2, p3, d1 );
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheContainerA(
    handle: HANDLE,
    p1: LPVOID,
    p2: LPVOID,
) -> BOOL {
    // FIXME("(%p, %p, %p) stub\n", handle, p1, p2 );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheContainerW(
    handle: HANDLE,
    p1: LPVOID,
    p2: LPVOID,
) -> BOOL {
    // FIXME("(%p, %p, %p) stub\n", handle, p1, p2 );
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheEntryExA(
    lpszUrlSearchPattern: LPCSTR,
    dwFlags: DWORD,
    dwFilter: DWORD,
    GroupId: GROUPID,
    lpFirstCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwFirstCacheEntryInfoBufferSize: LPDWORD,
    lpReserved: LPVOID,
    pcbReserved2: LPDWORD,
    lpReserved3: LPVOID,
) -> HANDLE {
    SetLastError(ERROR_FILE_NOT_FOUND);
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheEntryExW(
    lpszUrlSearchPattern: LPCWSTR,
    dwFlags: DWORD,
    dwFilter: DWORD,
    GroupId: GROUPID,
    lpFirstCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    lpdwFirstCacheEntryInfoBufferSize: LPDWORD,
    lpReserved: LPVOID,
    pcbReserved2: LPDWORD,
    lpReserved3: LPVOID,
) -> HANDLE {
    SetLastError(ERROR_FILE_NOT_FOUND);
    SetLastError(ERROR_FILE_NOT_FOUND as DWORD);
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheEntryA(
    mut lpszUrlSearchPattern: LPCSTR,
    mut lpFirstCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    mut lpdwFirstCacheEntryInfoBufferSize: LPDWORD,
) -> HANDLE {
    let mut pEntryHandle: *mut find_handle = core::ptr::null_mut::<find_handle>();
    WINE_TRACE!("(%s, %p, %p)\n", debugstr_a(lpszUrlSearchPattern as *const c_char), lpFirstCacheEntryInfo, lpdwFirstCacheEntryInfoBufferSize);
    pEntryHandle = malloc(core::mem::size_of::<find_handle>() as size_t) as *mut find_handle;
    if pEntryHandle.is_null() {
        return core::ptr::null_mut();
    }
    (*pEntryHandle).magic = URLCACHE_FIND_ENTRY_HANDLE_MAGIC as DWORD;
    if !lpszUrlSearchPattern.is_null() {
        (*pEntryHandle).url_search_pattern =
            strdup(lpszUrlSearchPattern as *const c_char);
        if (*pEntryHandle).url_search_pattern.is_null() {
            free(pEntryHandle as *mut c_void);
            return core::ptr::null_mut();
        }
    } else {
        (*pEntryHandle).url_search_pattern = core::ptr::null_mut::<c_char>();
    }
    (*pEntryHandle).container_idx = 0 as DWORD;
    (*pEntryHandle).hash_table_idx = 0 as DWORD;
    (*pEntryHandle).hash_entry_idx = 0 as DWORD;

    if FindNextUrlCacheEntryA(
        pEntryHandle as HANDLE,
        lpFirstCacheEntryInfo,
        lpdwFirstCacheEntryInfoBufferSize,
    ) == 0
    {
        free(pEntryHandle as *mut c_void);
        return core::ptr::null_mut();
    }
    return pEntryHandle as HANDLE;
}

#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheEntryW(
    lpszUrlSearchPattern: LPCWSTR,
    lpFirstCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    lpdwFirstCacheEntryInfoBufferSize: LPDWORD,
) -> HANDLE {
    let mut pEntryHandle: *mut find_handle = core::ptr::null_mut::<find_handle>();

    pEntryHandle = malloc(core::mem::size_of::<find_handle>() as size_t) as *mut find_handle;
    if pEntryHandle.is_null() {
        return core::ptr::null_mut();
    }

    (*pEntryHandle).magic = URLCACHE_FIND_ENTRY_HANDLE_MAGIC as DWORD;
    if !lpszUrlSearchPattern.is_null() {
        (*pEntryHandle).url_search_pattern = strdupWtoA(lpszUrlSearchPattern as *const WCHAR);
        if (*pEntryHandle).url_search_pattern.is_null() {
            free(pEntryHandle as *mut core::ffi::c_void);
            return core::ptr::null_mut();
        }
    } else {
        (*pEntryHandle).url_search_pattern = core::ptr::null_mut::<core::ffi::c_char>();
    }
    (*pEntryHandle).container_idx = 0 as DWORD;
    (*pEntryHandle).hash_table_idx = 0 as DWORD;
    (*pEntryHandle).hash_entry_idx = 0 as DWORD;

    if FindNextUrlCacheEntryW(
        pEntryHandle as HANDLE,
        lpFirstCacheEntryInfo,
        lpdwFirstCacheEntryInfoBufferSize,
    ) == 0
    {
        free(pEntryHandle as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    return pEntryHandle as HANDLE;
}

unsafe extern "C" fn urlcache_find_next_entry(
    mut hEnumHandle: HANDLE,
    mut lpNextCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    mut lpdwNextCacheEntryInfoBufferSize: LPDWORD,
    mut unicode: BOOL,
) -> BOOL {
    let mut pEntryHandle: *mut find_handle = hEnumHandle as *mut find_handle;
    let mut pContainer: *mut cache_container = core::ptr::null_mut::<cache_container>();
    if (*pEntryHandle).magic != URLCACHE_FIND_ENTRY_HANDLE_MAGIC {
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    while cache_containers_enum(
        (*pEntryHandle).url_search_pattern,
        (*pEntryHandle).container_idx,
        &raw mut pContainer,
    ) != 0
    {
        let mut pHeader: *mut urlcache_header = core::ptr::null_mut::<urlcache_header>();
        let mut pHashTableEntry: *mut entry_hash_table = core::ptr::null_mut::<entry_hash_table>();
        let mut error: DWORD = 0;
        error = cache_container_open_index(pContainer, (MIN_BLOCK_NO) as DWORD);
        if error != ERROR_SUCCESS {
            SetLastError(error);
            return (FALSE) as BOOL;
        }
        pHeader = cache_container_lock_index(pContainer);
        if pHeader.is_null() {
            return (FALSE) as BOOL;
        }
        while urlcache_enum_hash_tables(
            pHeader,
            &raw mut (*pEntryHandle).hash_table_idx,
            &raw mut pHashTableEntry,
        ) != 0
        {
            let mut pHashEntry: *const hash_entry = core::ptr::null::<hash_entry>();
            while urlcache_enum_hash_table_entries(
                pHeader,
                pHashTableEntry,
                &raw mut (*pEntryHandle).hash_entry_idx,
                &raw mut pHashEntry,
            ) != 0
            {
                let mut pUrlEntry: *const entry_url = core::ptr::null::<entry_url>();
                let mut pEntry: *const entry_header =
                    (pHeader as LPBYTE).offset((*pHashEntry).offset as isize) as *const entry_header;
                if (*pEntry).signature != URL_SIGNATURE {
                    (*pEntryHandle).hash_entry_idx = (*pEntryHandle).hash_entry_idx.wrapping_add(1);
                } else {
                    pUrlEntry = pEntry as *const entry_url;
                    WINE_TRACE!("Found URL: %s\n", debugstr_a((pUrlEntry as LPCSTR).offset((*pUrlEntry).url_off as isize)));
                    WINE_TRACE!("Header info: %s\n", debugstr_an( (pUrlEntry as LPCSTR).offset((*pUrlEntry).header_info_off as isize), (*pUrlEntry).header_info_size as ::core::ffi::c_int, ));
                    error = urlcache_copy_entry(
                        pContainer,
                        pHeader,
                        lpNextCacheEntryInfo as *mut INTERNET_CACHE_ENTRY_INFOA,
                        lpdwNextCacheEntryInfoBufferSize as *mut DWORD,
                        pUrlEntry,
                        unicode,
                    );
                    if error != ERROR_SUCCESS {
                        cache_container_unlock_index(pContainer, pHeader);
                        SetLastError(error);
                        return (FALSE) as BOOL;
                    }
                    if (*pUrlEntry).local_name_off != 0 {
                        WINE_TRACE!("Local File Name: %s\n", debugstr_a( (pUrlEntry as LPCSTR).offset((*pUrlEntry).local_name_off as isize), ));
                    }
                    (*pEntryHandle).hash_entry_idx = (*pEntryHandle).hash_entry_idx.wrapping_add(1);
                    cache_container_unlock_index(pContainer, pHeader);
                    return (TRUE) as BOOL;
                }
            }
            (*pEntryHandle).hash_table_idx = (*pEntryHandle).hash_table_idx.wrapping_add(1);
            (*pEntryHandle).hash_entry_idx = 0;
        }
        cache_container_unlock_index(pContainer, pHeader);
        (*pEntryHandle).container_idx = (*pEntryHandle).container_idx.wrapping_add(1);
        (*pEntryHandle).hash_table_idx = 0;
    }
    SetLastError(ERROR_NO_MORE_ITEMS);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheEntryA(
    hEnumHandle: HANDLE,
    lpNextCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwNextCacheEntryInfoBufferSize: LPDWORD,
) -> BOOL {
    return urlcache_find_next_entry(
        hEnumHandle,
        lpNextCacheEntryInfo,
        lpdwNextCacheEntryInfoBufferSize,
        (FALSE) as BOOL, /* not UNICODE */
    );
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheEntryW(hEnumHandle: HANDLE, lpNextCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW, lpdwNextCacheEntryInfoBufferSize: LPDWORD) -> BOOL {
    return urlcache_find_next_entry(hEnumHandle, lpNextCacheEntryInfo as LPINTERNET_CACHE_ENTRY_INFOA, lpdwNextCacheEntryInfoBufferSize, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "system" fn FindCloseUrlCache(mut hEnumHandle: HANDLE) -> BOOL {
    let mut pEntryHandle: *mut find_handle = hEnumHandle as *mut find_handle;
    WINE_TRACE!("(%p)\n", hEnumHandle);
    if pEntryHandle.is_null() || (*pEntryHandle).magic != URLCACHE_FIND_ENTRY_HANDLE_MAGIC as DWORD {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return FALSE as BOOL;
    }
    /* Ensure compiler doesn't optimize out the assignment with 0. */
    SecureZeroMemory(
        core::ptr::addr_of_mut!((*pEntryHandle).magic) as PVOID,
        ::core::mem::size_of::<DWORD>() as SIZE_T,
    );
    free((*pEntryHandle).url_search_pattern as *mut ::core::ffi::c_void);
    free(pEntryHandle as *mut ::core::ffi::c_void);
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn FindFirstUrlCacheGroup(
    dwFlags: DWORD,
    dwFilter: DWORD,
    lpSearchCondition: LPVOID,
    dwSearchCondition: DWORD,
    lpGroupId: *mut GROUPID,
    lpReserved: LPVOID,
) -> HANDLE {
    // FIXME("(0x%08lx, 0x%08lx, %p, 0x%08lx, %p, %p) stub\n", dwFlags, dwFilter, lpSearchCondition, dwSearchCondition, lpGroupId, lpReserved);
    NULL
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheEntryExA(
    hEnumHandle: HANDLE,
    lpFirstCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOA,
    lpdwFirstCacheEntryInfoBufferSize: LPDWORD,
    lpReserved: LPVOID,
    pcbReserved2: LPDWORD,
    lpReserved3: LPVOID,
) -> BOOL {
    // FIXME("(%p, %p, %p, %p, %p, %p) stub\n", hEnumHandle, lpFirstCacheEntryInfo, lpdwFirstCacheEntryInfoBufferSize, lpReserved, pcbReserved2, lpReserved3);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheEntryExW(
    hEnumHandle: HANDLE,
    lpFirstCacheEntryInfo: LPINTERNET_CACHE_ENTRY_INFOW,
    lpdwFirstCacheEntryInfoBufferSize: LPDWORD,
    lpReserved: LPVOID,
    pcbReserved2: LPDWORD,
    lpReserved3: LPVOID,
) -> BOOL {
    // FIXME("(%p, %p, %p, %p, %p, %p) stub\n", hEnumHandle, lpFirstCacheEntryInfo, lpdwFirstCacheEntryInfoBufferSize, lpReserved, pcbReserved2, lpReserved3);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn FindNextUrlCacheGroup(
    hFind: HANDLE,
    lpGroupId: *mut GROUPID,
    lpReserved: LPVOID,
) -> BOOL {
    // FIXME("(%p, %p, %p) stub\n", hFind, lpGroupId, lpReserved);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn CreateUrlCacheGroup(mut dwFlags: DWORD, mut lpReserved: LPVOID) -> GROUPID {
    FIXME!("(0x%08lx, %p): stub\n", dwFlags, lpReserved);
    return FALSE as GROUPID;
}

#[no_mangle]
pub unsafe extern "system" fn DeleteUrlCacheGroup(
    GroupId: GROUPID,
    dwFlags: DWORD,
    lpReserved: LPVOID,
) -> BOOL {
    // FIXME("(0x%s, 0x%08lx, %p) stub\n", wine_dbgstr_longlong(GroupId), dwFlags, lpReserved);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DeleteWpadCacheForNetworks(unk1: DWORD) -> BOOL {
    // FIXME("(%ld) stub\n", unk1);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheEntryGroupA(
    lpszUrlName: LPCSTR,
    dwFlags: DWORD,
    GroupId: GROUPID,
    pbGroupAttributes: LPBYTE,
    cbGroupAttributes: DWORD,
    lpReserved: LPVOID,
) -> BOOL {
    WINE_FIXME!("(%s, 0x%08lx, 0x%s, %p, 0x%08lx, %p) stub\n", debugstr_a(lpszUrlName as *const ::core::ffi::c_char), dwFlags, wine_dbgstr_longlong(GroupId as ULONGLONG), pbGroupAttributes, cbGroupAttributes, lpReserved);
    SetLastError(ERROR_FILE_NOT_FOUND);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheEntryGroupW(lpszUrlName: LPCWSTR, dwFlags: DWORD, GroupId: GROUPID, pbGroupAttributes: LPBYTE, cbGroupAttributes: DWORD, lpReserved: LPVOID) -> BOOL {
    WINE_FIXME!("(%s, 0x%08lx, 0x%s, %p, 0x%08lx, %p) stub\n", debugstr_w(lpszUrlName as *const WCHAR), dwFlags, wine_dbgstr_longlong(GroupId as ULONGLONG), pbGroupAttributes, cbGroupAttributes, lpReserved);
    SetLastError(ERROR_FILE_NOT_FOUND as DWORD);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn find_container(mut flags: DWORD) -> *mut cache_container {
    let mut container: *mut cache_container = ::core::ptr::null_mut::<cache_container>();
    container = (UrlContainers.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(cache_container, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut cache_container;
    while core::ptr::addr_of_mut!((*container).entry) != core::ptr::addr_of_mut!(UrlContainers) {
        let __masked: DWORD = flags
            & (CACHE_CONFIG_CONTENT_PATHS_FC | CACHE_CONFIG_COOKIES_PATHS_FC | CACHE_CONFIG_HISTORY_PATHS_FC) as DWORD;
        if __masked == 0 as DWORD || __masked == CACHE_CONFIG_CONTENT_PATHS_FC as DWORD {
            if (*container).default_entry_type == NORMAL_CACHE_ENTRY as DWORD {
                return container;
            }
        } else if __masked == CACHE_CONFIG_COOKIES_PATHS_FC as DWORD {
            if (*container).default_entry_type == COOKIE_CACHE_ENTRY as DWORD {
                return container;
            }
        } else if __masked == CACHE_CONFIG_HISTORY_PATHS_FC as DWORD {
            if (*container).default_entry_type == URLHISTORY_CACHE_ENTRY as DWORD {
                return container;
            }
        } else {
            WINE_FIXME!("flags %08lx not handled\n", flags);
        }
        container = ((*container).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(cache_container, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut cache_container;
    }
    return ::core::ptr::null_mut::<cache_container>();
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheConfigInfoW(
    info: LPINTERNET_CACHE_CONFIG_INFOW,
    size: LPDWORD,
    flags: DWORD,
) -> BOOL {
    let mut container: *mut cache_container = core::ptr::null_mut::<cache_container>();
    let mut error: DWORD = 0;
    WINE_FIXME!("(%p, %p, %lx): semi-stub\n", info, size, flags);
    if info.is_null() || {
        container = find_container(flags);
        container.is_null()
    } {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    error = cache_container_open_index(container, (MIN_BLOCK_NO) as DWORD);
    if error != ERROR_SUCCESS {
        INTERNET_SetLastError(error);
        return (FALSE) as BOOL;
    }

    (*info).dwContainer = 0;
    (*info).dwQuota = (FILE_SIZE!(MAX_BLOCK_NO) / 1024) as _;
    (*info).dwReserved4 = 0;
    (*info).fPerUser = (TRUE as i32);
    (*info).dwSyncMode = 0;
    (*info).dwNumCachePaths = 1;
    (*info).dwNormalUsage = 0;
    (*info).dwExemptUsage = 0;
    (*info).__bindgen_anon_1.__bindgen_anon_1.dwCacheSize = (*container).file_size / 1024;
    lstrcpynW(
        core::ptr::addr_of_mut!((*info).__bindgen_anon_1.__bindgen_anon_1.CachePath) as LPWSTR,
        (*container).path as LPCWSTR,
        (MAX_PATH as i32),
    );

    cache_container_close_index(container);

    WINE_TRACE!("CachePath %s\n", debugstr_w(core::ptr::addr_of_mut!((*info).__bindgen_anon_1.__bindgen_anon_1.CachePath) as *mut WCHAR));
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheConfigInfoA(
    mut info: LPINTERNET_CACHE_CONFIG_INFOA,
    mut size: LPDWORD,
    mut flags: DWORD,
) -> BOOL {
    let mut infoW: INTERNET_CACHE_CONFIG_INFOW = _INTERNET_CACHE_CONFIG_INFOW {
        dwStructSize: 0,
        dwContainer: 0,
        dwQuota: 0,
        dwReserved4: 0,
        fPerUser: 0,
        dwSyncMode: 0,
        dwNumCachePaths: 0,
        __bindgen_anon_1: _INTERNET_CACHE_CONFIG_INFOW__bindgen_ty_1 { __bindgen_anon_1: _INTERNET_CACHE_CONFIG_INFOW__bindgen_ty_1__bindgen_ty_1 { CachePath: [0; 260],
                dwCacheSize: 0,
            },
        },
        dwNormalUsage: 0,
        dwExemptUsage: 0,
    };
    WINE_TRACE!("(%p, %p, %lx)\n", info, size, flags);
    if info.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    infoW.dwStructSize = ::core::mem::size_of::<INTERNET_CACHE_CONFIG_INFOW>() as DWORD;
    if GetUrlCacheConfigInfoW(&raw mut infoW, size, flags) == 0 {
        return (FALSE) as BOOL;
    }
    (*info).dwContainer = infoW.dwContainer;
    (*info).dwQuota = infoW.dwQuota;
    (*info).dwReserved4 = infoW.dwReserved4;
    (*info).fPerUser = infoW.fPerUser;
    (*info).dwSyncMode = infoW.dwSyncMode;
    (*info).dwNumCachePaths = infoW.dwNumCachePaths;
    (*info).dwNormalUsage = infoW.dwNormalUsage;
    (*info).dwExemptUsage = infoW.dwExemptUsage;
    (*info).__bindgen_anon_1.__bindgen_anon_1.dwCacheSize =
        infoW.__bindgen_anon_1.__bindgen_anon_1.dwCacheSize;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        &raw mut infoW.__bindgen_anon_1.__bindgen_anon_1.CachePath as *mut WCHAR as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        &raw mut (*info).__bindgen_anon_1.__bindgen_anon_1.CachePath as LPSTR,
        MAX_PATH as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheGroupAttributeA(
    gid: GROUPID,
    dwFlags: DWORD,
    dwAttributes: DWORD,
    lpGroupInfo: LPINTERNET_CACHE_GROUP_INFOA,
    lpdwGroupInfo: LPDWORD,
    lpReserved: LPVOID,
) -> BOOL {
    // FIXME("(0x%s, 0x%08lx, 0x%08lx, %p, %p, %p) stub\n", wine_dbgstr_longlong(gid), dwFlags, dwAttributes, lpGroupInfo, lpdwGroupInfo, lpReserved);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn GetUrlCacheGroupAttributeW(
    gid: GROUPID,
    dwFlags: DWORD,
    dwAttributes: DWORD,
    lpGroupInfo: LPINTERNET_CACHE_GROUP_INFOW,
    lpdwGroupInfo: LPDWORD,
    lpReserved: LPVOID,
) -> BOOL {
    // FIXME("(0x%s, 0x%08lx, 0x%08lx, %p, %p, %p) stub\n", wine_dbgstr_longlong(gid), dwFlags, dwAttributes, lpGroupInfo, lpdwGroupInfo, lpReserved);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheGroupAttributeA(
    gid: GROUPID,
    dwFlags: DWORD,
    dwAttributes: DWORD,
    lpGroupInfo: LPINTERNET_CACHE_GROUP_INFOA,
    lpReserved: LPVOID,
) -> BOOL {
    // FIXME("(0x%s, 0x%08lx, 0x%08lx, %p, %p) stub\n", wine_dbgstr_longlong(gid), dwFlags, dwAttributes, lpGroupInfo, lpReserved);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheGroupAttributeW(
    gid: GROUPID,
    dwFlags: DWORD,
    dwAttributes: DWORD,
    lpGroupInfo: LPINTERNET_CACHE_GROUP_INFOW,
    lpReserved: LPVOID,
) -> BOOL {
    // FIXME("(0x%s, 0x%08lx, 0x%08lx, %p, %p) stub\n", wine_dbgstr_longlong(gid), dwFlags, dwAttributes, lpGroupInfo, lpReserved);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheConfigInfoA(
    lpCacheConfigInfo: LPINTERNET_CACHE_CONFIG_INFOA,
    dwFieldControl: DWORD,
) -> BOOL {
    // FIXME("(%p, 0x%08lx) stub\n", lpCacheConfigInfo, dwFieldControl);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn SetUrlCacheConfigInfoW(
    lpCacheConfigInfo: LPINTERNET_CACHE_CONFIG_INFOW,
    dwFieldControl: DWORD,
) -> BOOL {
    // FIXME("(%p, 0x%08lx) stub\n", lpCacheConfigInfo, dwFieldControl);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn DeleteIE3Cache(
    hWnd: HWND,
    hInst: HINSTANCE,
    lpszCmdLine: LPSTR,
    nCmdShow: i32,
) -> DWORD {
    // FIXME("(%p, %p, %s, %d)\n", hWnd, hInst, debugstr_a(lpszCmdLine), nCmdShow);
    0
}

unsafe extern "C" fn urlcache_entry_is_expired(
    pUrlEntry: *const entry_url,
    pftLastModified: *mut FILETIME,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut now: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut expired: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    *pftLastModified = (*pUrlEntry).modification_time;
    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(now));
    dos_date_time_to_file_time(
        (*pUrlEntry).expire_date,
        (*pUrlEntry).expire_time,
        core::ptr::addr_of_mut!(expired),
    );
    /* If the expired time is 0, it's interpreted as not expired */
    if expired.dwLowDateTime == 0 && expired.dwHighDateTime == 0 {
        ret = (FALSE as i32);
    } else {
        ret = (CompareFileTime(
            core::ptr::addr_of_mut!(expired),
            core::ptr::addr_of_mut!(now),
        ) < 0) as ::core::ffi::c_int as BOOL;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn IsUrlCacheEntryExpiredA(
    url: LPCSTR,
    dwFlags: DWORD,
    pftLastModified: *mut FILETIME,
) -> BOOL {
    let mut pHeader: *mut urlcache_header = ::core::ptr::null_mut::<urlcache_header>();
    let mut pHashEntry: *mut hash_entry = ::core::ptr::null_mut::<hash_entry>();
    let mut pEntry: *const entry_header = ::core::ptr::null::<entry_header>();
    let mut pUrlEntry: *const entry_url = ::core::ptr::null::<entry_url>();
    let mut pContainer: *mut cache_container = ::core::ptr::null_mut::<cache_container>();
    let mut expired: BOOL = 0;
    WINE_TRACE!("(%s, %08lx, %p)\n", debugstr_a(url as *const ::core::ffi::c_char), dwFlags, pftLastModified);
    if url.is_null() || pftLastModified.is_null() {
        return (TRUE) as BOOL;
    }
    if dwFlags != 0 {
        WINE_FIXME!("unknown flags 0x%08lx\n", dwFlags);
    }
    if cache_containers_find(url as *const ::core::ffi::c_char, &raw mut pContainer) != 0 {
        memset(
            pftLastModified as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<FILETIME>() as size_t,
        );
        return (TRUE) as BOOL;
    }
    if cache_container_open_index(pContainer, MIN_BLOCK_NO as DWORD) != 0 {
        memset(
            pftLastModified as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<FILETIME>() as size_t,
        );
        return (TRUE) as BOOL;
    }
    pHeader = cache_container_lock_index(pContainer);
    if pHeader.is_null() {
        memset(
            pftLastModified as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<FILETIME>() as size_t,
        );
        return (TRUE) as BOOL;
    }
    if urlcache_find_hash_entry(pHeader, url, &raw mut pHashEntry) == 0 {
        cache_container_unlock_index(pContainer, pHeader);
        memset(
            pftLastModified as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<FILETIME>() as size_t,
        );
        WINE_TRACE!("entry %s not found!\n", url);
        return (TRUE) as BOOL;
    }
    pEntry = (pHeader as LPBYTE).offset((*pHashEntry).offset as isize) as *const entry_header;
    if (*pEntry).signature != URL_SIGNATURE as DWORD {
        WINE_FIXME!("Trying to retrieve entry of unknown format %s\n", debugstr_an( &raw const (*pEntry).signature as *const ::core::ffi::c_char, ::core::mem::size_of::<DWORD>() as ::core::ffi::c_int, ));
        cache_container_unlock_index(pContainer, pHeader);
        memset(
            pftLastModified as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<FILETIME>() as size_t,
        );
        return (TRUE) as BOOL;
    }
    pUrlEntry = pEntry as *const entry_url;
    expired = urlcache_entry_is_expired(pUrlEntry, pftLastModified);
    cache_container_unlock_index(pContainer, pHeader);
    return expired;
}

#[no_mangle]
pub unsafe extern "system" fn IsUrlCacheEntryExpiredW(url: LPCWSTR, dwFlags: DWORD, pftLastModified: *mut FILETIME) -> BOOL {
    let mut encoded_url: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut ret: BOOL = 0;
    if urlcache_encode_url_alloc(url, core::ptr::addr_of_mut!(encoded_url)) == 0 {
        return (FALSE) as BOOL;
    }
    ret = IsUrlCacheEntryExpiredA(encoded_url as LPCSTR, dwFlags, pftLastModified);
    free(encoded_url as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GetDiskInfoA(
    path: PCSTR,
    cluster_size: PDWORD,
    free: PDWORDLONG,
    total: PDWORDLONG,
) -> BOOL {
    let mut ret: BOOL;
    let mut bytes_free: ULARGE_INTEGER = core::mem::zeroed();
    let mut bytes_total: ULARGE_INTEGER = core::mem::zeroed();

    if path.is_null() {
        SetLastError((ERROR_INVALID_PARAMETER) as DWORD);
        return (FALSE) as BOOL;
    }

    ret = GetDiskFreeSpaceExA(
        path as LPCSTR,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(bytes_total),
        core::ptr::addr_of_mut!(bytes_free),
    );
    if ret != 0 {
        if !cluster_size.is_null() {
            *cluster_size = (1) as DWORD;
        }
        if !free.is_null() {
            *free = bytes_free.QuadPart;
        }
        if !total.is_null() {
            *total = bytes_total.QuadPart;
        }
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn RegisterUrlCacheNotification(
    a: LPVOID,
    b: DWORD,
    c: DWORD,
    d: DWORD,
    e: DWORD,
    f: DWORD,
) -> DWORD {
    // FIXME("(%p %lx %lx %lx %lx %lx)\n", a, b, c, d, e, f);
    0
}

#[no_mangle]
pub unsafe extern "system" fn IncrementUrlCacheHeaderData(index: DWORD, data: LPDWORD) -> BOOL {
    // FIXME("(%lu, %p)\n", index, data);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn RunOnceUrlCache(
    hwnd: HWND,
    hinst: HINSTANCE,
    cmd: LPSTR,
    cmdshow: i32,
) -> DWORD {
    // FIXME("(%p, %p, %s, %d): stub\n", hwnd, hinst, debugstr_a(cmd), cmdshow);
    0
}
#[no_mangle]
pub unsafe extern "C" fn init_urlcache() -> BOOL {
    dll_unload_event = CreateEventW(
        core::ptr::null_mut(),
        (FALSE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null_mut(),
    );
    if (dll_unload_event).is_null() {
        return (FALSE) as BOOL;
    }

    free_cache_running = CreateSemaphoreW(
        core::ptr::null_mut(),
        1,
        1,
        core::ptr::null_mut(),
    );
    if (free_cache_running).is_null() {
        CloseHandle(dll_unload_event);
        return (FALSE) as BOOL;
    }

    // The C wraps cache_containers_init() in #ifndef __REACTOS__ (urlcache.c:4118), so the ReactOS
    // build does not run it here; the containers are added on demand by the other callers.
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn free_urlcache() {
    SetEvent(dll_unload_event);
    WaitForSingleObject(free_cache_running, INFINITE as DWORD);
    ReleaseSemaphore(free_cache_running, 1 as LONG, core::ptr::null_mut());
    CloseHandle(free_cache_running);
    CloseHandle(dll_unload_event);

    cache_containers_free();
}

#[no_mangle]
pub unsafe extern "system" fn LoadUrlCacheContent() -> BOOL {
    // FIXME("stub!\n");
    (FALSE as i32)
}
