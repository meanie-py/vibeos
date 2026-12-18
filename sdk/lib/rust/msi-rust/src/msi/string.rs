use crate::msi::storages::storage;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_3480530067B8: [u16; 12] = [
    0x005Fu16, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0050, 0x006F, 0x006F,
    0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_4C801428768E: [u16; 12] = [
    0x005Fu16, 0x0053, 0x0074, 0x0072, 0x0069, 0x006E, 0x0067, 0x0044, 0x0061, 0x0074,
    0x0061, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct msistring {
    pub persistent_refcount: USHORT,
    pub nonpersistent_refcount: USHORT,
    pub data: *mut WCHAR,
    pub len: i32,
}
pub type Pmsistring = *mut msistring;

pub type Pstring_table = *mut string_table;

unsafe extern "C" fn validate_codepage(mut codepage: UINT) -> BOOL {
    if codepage != CP_ACP && IsValidCodePage(codepage) == 0 {
        WARN!("invalid codepage %u\n", codepage);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn init_stringtable(mut entries: ::core::ffi::c_int, mut codepage: UINT) -> *mut string_table {
    let mut st: *mut string_table = ::core::ptr::null_mut::<string_table>();
    if validate_codepage(codepage) == 0 {
        return ::core::ptr::null_mut::<string_table>();
    }
    st = malloc(::core::mem::size_of::<string_table>() as usize) as *mut string_table;
    if st.is_null() {
        return ::core::ptr::null_mut::<string_table>();
    }
    if entries < 1 {
        entries = 1;
    }
    (*st).strings = calloc(
        (entries as usize) as _,
        (::core::mem::size_of::<msistring>() as usize) as _,
    ) as *mut msistring;
    if (*st).strings.is_null() {
        free(st as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<string_table>();
    }
    (*st).sorted = malloc(
        (::core::mem::size_of::<UINT>() as usize).wrapping_mul(entries as usize),
    ) as *mut UINT;
    if (*st).sorted.is_null() {
        free((*st).strings as *mut ::core::ffi::c_void);
        free(st as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<string_table>();
    }
    (*st).maxcount = entries as UINT;
    (*st).freeslot = 1;
    (*st).codepage = codepage;
    (*st).sortcount = 0;
    return st;
}
#[no_mangle]
pub unsafe extern "C" fn msi_destroy_stringtable(st: *mut string_table) {
    let mut i: UINT;
    i = 0;
    while i < (*st).maxcount {
        if (*(*st).strings.offset(i as isize)).persistent_refcount as i32 != 0
            || (*(*st).strings.offset(i as isize)).nonpersistent_refcount as i32 != 0
        {
            free((*(*st).strings.offset(i as isize)).data as *mut core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }
    free((*st).strings as *mut core::ffi::c_void);
    free((*st).sorted as *mut core::ffi::c_void);
    free(st as *mut core::ffi::c_void);
}

unsafe extern "C" fn st_find_free_entry(st: *mut string_table) -> ::core::ffi::c_int {
    let mut i: UINT = 0;
    let mut sz: UINT = 0;
    let mut s: *mut UINT = ::core::ptr::null_mut::<UINT>();
    let mut p: *mut msistring = ::core::ptr::null_mut::<msistring>();
    if (*st).freeslot != 0 {
        i = (*st).freeslot;
        while i < (*st).maxcount {
            if (*(*st).strings.offset(i as isize)).persistent_refcount == 0
                && (*(*st).strings.offset(i as isize)).nonpersistent_refcount == 0
            {
                return i as ::core::ffi::c_int;
            }
            i = i.wrapping_add(1);
        }
    }
    i = 1 as UINT;
    while i < (*st).maxcount {
        if (*(*st).strings.offset(i as isize)).persistent_refcount == 0
            && (*(*st).strings.offset(i as isize)).nonpersistent_refcount == 0
        {
            return i as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    sz = (*st)
        .maxcount
        .wrapping_add(1 as UINT)
        .wrapping_add((*st).maxcount.wrapping_div(2 as UINT));
    p = realloc(
        (*st).strings as *mut ::core::ffi::c_void,
        (sz as usize).wrapping_mul(::core::mem::size_of::<msistring>()),
    ) as *mut msistring;
    if p.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    memset(
        p.offset((*st).maxcount as isize) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (sz.wrapping_sub((*st).maxcount) as usize).wrapping_mul(::core::mem::size_of::<msistring>()),
    );
    // realloc freed the old block: `strings` must take `p` before anything can fail, or it
    // dangles (Wine 98b5e601). Wine then still free()s `p` when the second realloc fails,
    // which leaves `strings` dangling all the same. Keep `p` instead: it is a valid, larger
    // block and maxcount is unchanged, so the table stays consistent.
    (*st).strings = p;
    s = realloc(
        (*st).sorted as *mut ::core::ffi::c_void,
        (sz as usize).wrapping_mul(::core::mem::size_of::<UINT>()),
    ) as *mut UINT;
    if s.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    (*st).sorted = s;
    (*st).freeslot = (*st).maxcount;
    (*st).maxcount = sz;
    if (*(*st).strings.offset((*st).freeslot as isize)).persistent_refcount as ::core::ffi::c_int
        != 0
        || (*(*st).strings.offset((*st).freeslot as isize)).nonpersistent_refcount
            as ::core::ffi::c_int
            != 0
    {
        ERR!("oops. expected freeslot to be free...\n");
    }
    return (*st).freeslot as ::core::ffi::c_int;
}

unsafe extern "C" fn cmp_string(
    mut str1: *const WCHAR,
    mut len1: ::core::ffi::c_int,
    mut str2: *const WCHAR,
    mut len2: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if len1 < len2 {
        return -(1 as ::core::ffi::c_int);
    } else if len1 > len2 {
        return 1 as ::core::ffi::c_int;
    }
    while len1 != 0 {
        if *str1 as ::core::ffi::c_int == *str2 as ::core::ffi::c_int {
            str1 = str1.offset(1);
            str2 = str2.offset(1);
        } else {
            return *str1 as ::core::ffi::c_int - *str2 as ::core::ffi::c_int;
        }
        len1 -= 1;
    }
    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn find_insert_index(st: *const string_table, string_id: UINT) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut low: ::core::ffi::c_int = 0;
    let mut high: ::core::ffi::c_int = (*st).sortcount.wrapping_sub(1) as ::core::ffi::c_int;

    while low <= high {
        i = (low + high) / 2;
        c = cmp_string(
            (*(*st).strings.offset(string_id as isize)).data,
            (*(*st).strings.offset(string_id as isize)).len,
            (*(*st).strings.offset(*(*st).sorted.offset(i as isize) as isize)).data,
            (*(*st).strings.offset(*(*st).sorted.offset(i as isize) as isize)).len,
        );
        if c < 0 {
            high = i - 1;
        } else if c > 0 {
            low = i + 1;
        } else {
            return -1; /* already exists */
        }
    }
    return high + 1;
}

unsafe extern "C" fn insert_string_sorted(st: *mut string_table, string_id: UINT) {
    let mut i: ::core::ffi::c_int = 0;
    i = find_insert_index(st, string_id);
    if i == -(1 as ::core::ffi::c_int) {
        return;
    }
    memmove(
        ((*st).sorted.offset(i as isize)).offset(1 as isize) as *mut ::core::ffi::c_void,
        (*st).sorted.offset(i as isize) as *const ::core::ffi::c_void,
        ((*st).sortcount.wrapping_sub(i as UINT) as usize).wrapping_mul(::core::mem::size_of::<UINT>()),
    );
    *(*st).sorted.offset(i as isize) = string_id;
    (*st).sortcount = (*st).sortcount.wrapping_add(1);
}

unsafe extern "C" fn set_st_entry(
    st: *mut string_table,
    n: UINT,
    str: *mut WCHAR,
    len: i32,
    refcount: USHORT,
    persistent: BOOL,
) {
    if persistent != 0 {
        (*(*st).strings.offset(n as isize)).persistent_refcount = refcount;
        (*(*st).strings.offset(n as isize)).nonpersistent_refcount = 0;
    } else {
        (*(*st).strings.offset(n as isize)).persistent_refcount = 0;
        (*(*st).strings.offset(n as isize)).nonpersistent_refcount = refcount;
    }

    (*(*st).strings.offset(n as isize)).data = str;
    (*(*st).strings.offset(n as isize)).len = len;

    insert_string_sorted(st, n);

    if n < (*st).maxcount {
        (*st).freeslot = n.wrapping_add(1);
    }
}

unsafe extern "C" fn string2id(st: *const string_table, buffer: *const ::core::ffi::c_char, id: *mut UINT) -> UINT {
    let mut sz: ::core::ffi::c_int = 0;
    let mut r: UINT = ERROR_INVALID_PARAMETER as UINT;
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();

    TRACE!("Finding string %s in string table\n", debugstr_a(buffer));

    if *buffer.offset(0 as isize) as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        *id = 0 as UINT;
        return ERROR_SUCCESS as UINT;
    }

    sz = MultiByteToWideChar(
        (*st).codepage,
        0 as DWORD,
        buffer as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    if sz == 0 {
        return r;
    }
    str = malloc(
        (sz as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    ) as LPWSTR;
    if str.is_null() {
        return ERROR_NOT_ENOUGH_MEMORY as UINT;
    }
    MultiByteToWideChar(
        (*st).codepage,
        0 as DWORD,
        buffer as LPCSTR,
        -(1 as ::core::ffi::c_int),
        str,
        sz,
    );

    r = msi_string2id(
        st,
        str as *const WCHAR,
        sz - 1 as ::core::ffi::c_int,
        id,
    );
    free(str as *mut ::core::ffi::c_void);
    return r;
}

unsafe extern "C" fn add_string(mut st: *mut string_table, mut n: UINT, data: *const ::core::ffi::c_char, mut len: UINT, refcount: USHORT, persistent: BOOL) -> ::core::ffi::c_int {
    let mut str: LPWSTR = core::ptr::null_mut();
    let mut sz: ::core::ffi::c_int = 0;

    if data.is_null() || len == 0 {
        return 0;
    }
    if n > 0 {
        if (*(*st).strings.add(n as usize)).persistent_refcount != 0
            || (*(*st).strings.add(n as usize)).nonpersistent_refcount != 0
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        if string2id(st, data, core::ptr::addr_of_mut!(n)) == ERROR_SUCCESS {
            if persistent != 0 {
                let e = (*st).strings.add(n as usize);
                (*e).persistent_refcount = ((*e).persistent_refcount as ::core::ffi::c_int + refcount as ::core::ffi::c_int) as USHORT;
            } else {
                let e = (*st).strings.add(n as usize);
                (*e).nonpersistent_refcount = ((*e).nonpersistent_refcount as ::core::ffi::c_int + refcount as ::core::ffi::c_int) as USHORT;
            }
            return n as ::core::ffi::c_int;
        }
        n = st_find_free_entry(st) as UINT;
        if n == -(1 as ::core::ffi::c_int) as UINT {
            return -(1 as ::core::ffi::c_int);
        }
    }

    if n < 1 {
        ERR!("invalid index adding %s (%d)\n", debugstr_a(data), n);
        return -(1 as ::core::ffi::c_int);
    }

    /* allocate a new string */
    sz = MultiByteToWideChar(
        (*st).codepage,
        0 as DWORD,
        data as LPCSTR,
        len as ::core::ffi::c_int,
        core::ptr::null_mut(),
        0 as ::core::ffi::c_int,
    );
    str = malloc(
        ((sz + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if str.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    MultiByteToWideChar(
        (*st).codepage,
        0 as DWORD,
        data as LPCSTR,
        len as ::core::ffi::c_int,
        str,
        sz,
    );
    *str.offset(sz as isize) = 0 as WCHAR;

    set_st_entry(st, n, str, sz, refcount, persistent);
    return n as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msi_add_string(mut st: *mut string_table, mut data: *const WCHAR, mut len: ::core::ffi::c_int, mut persistent: BOOL) -> ::core::ffi::c_int {
    let mut n: UINT = 0;
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    if data.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if len < 0 as ::core::ffi::c_int {
        len = lstrlenW(data as LPCWSTR);
    }
    if *data.offset(0 as isize) == 0 && len == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if msi_string2id(st, data, len, &raw mut n) == ERROR_SUCCESS as UINT {
        if persistent != 0 {
            let ref mut fresh15 = (*(*st).strings.offset(n as isize)).persistent_refcount;
            *fresh15 = (*fresh15).wrapping_add(1);
        } else {
            let ref mut fresh16 = (*(*st).strings.offset(n as isize)).nonpersistent_refcount;
            *fresh16 = (*fresh16).wrapping_add(1);
        }
        return n as ::core::ffi::c_int;
    }
    n = st_find_free_entry(st) as UINT;
    if n == -(1 as ::core::ffi::c_int) as UINT {
        return -(1 as ::core::ffi::c_int);
    }
    /* allocate a new string */
    WINE_TRACE!("%s, n = %d len = %d\n", debugstr_wn(data, len), n, len);
    str = malloc(
        ((len + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if str.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    memcpy(
        str as *mut ::core::ffi::c_void,
        data as *const ::core::ffi::c_void,
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    *str.offset(len as isize) = 0 as WCHAR;
    set_st_entry(
        st,
        n,
        str as *mut WCHAR,
        len,
        1 as USHORT,
        persistent,
    );
    return n as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn msi_string_lookup(st: *const string_table, id: UINT, len: *mut ::core::ffi::c_int) -> *const WCHAR {
    if id == 0 {
        if !len.is_null() {
            *len = 0;
        }
        return RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }
    if id >= (*st).maxcount {
        return ::core::ptr::null::<WCHAR>();
    }

    if id != 0
        && (*(*st).strings.offset(id as isize)).persistent_refcount == 0
        && (*(*st).strings.offset(id as isize)).nonpersistent_refcount == 0
    {
        return ::core::ptr::null::<WCHAR>();
    }

    if !len.is_null() {
        *len = (*(*st).strings.offset(id as isize)).len;
    }

    return (*(*st).strings.offset(id as isize)).data;
}

unsafe extern "C" fn id2string(
    st: *const string_table,
    id: UINT,
    buffer: *mut ::core::ffi::c_char,
    sz: *mut UINT,
) -> UINT {
    let mut len: ::core::ffi::c_int = 0;
    let mut lenW: ::core::ffi::c_int = 0;
    let mut str: *const WCHAR = ::core::ptr::null::<WCHAR>();
    str = msi_string_lookup(st, id, core::ptr::addr_of_mut!(lenW));
    if str.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    len = WideCharToMultiByte(
        (*st).codepage,
        0 as DWORD,
        str as LPCWSTR,
        lenW,
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    if *sz < len as UINT {
        *sz = len as UINT;
        return ERROR_MORE_DATA as UINT;
    }
    *sz = WideCharToMultiByte(
        (*st).codepage,
        0 as DWORD,
        str as LPCWSTR,
        lenW,
        buffer as LPSTR,
        *sz as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as UINT;
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_string2id(st: *const string_table, str: *const WCHAR, mut len: ::core::ffi::c_int, id: *mut UINT) -> UINT {
    let mut i: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut low: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut high: ::core::ffi::c_int =
        (*st).sortcount.wrapping_sub(1 as UINT) as ::core::ffi::c_int;
    if len < 0 as ::core::ffi::c_int {
        len = lstrlenW(str as LPCWSTR);
    }
    while low <= high {
        i = (low + high) / 2 as ::core::ffi::c_int;
        c = cmp_string(
            str,
            len,
            (*(*st)
                .strings
                .offset(*(*st).sorted.offset(i as isize) as isize))
            .data,
            (*(*st)
                .strings
                .offset(*(*st).sorted.offset(i as isize) as isize))
            .len,
        );
        if c < 0 as ::core::ffi::c_int {
            high = i - 1 as ::core::ffi::c_int;
        } else if c > 0 as ::core::ffi::c_int {
            low = i + 1 as ::core::ffi::c_int;
        } else {
            *id = *(*st).sorted.offset(i as isize);
            return ERROR_SUCCESS as UINT;
        }
    }
    return ERROR_INVALID_PARAMETER as UINT;
}

/// One past the highest persistent string id (at least 1).
///
/// Trailing slots with no persistent reference are not saved. Counting them pushed a table
/// past 0xffff entries into LONG_STR_BYTES string refs that the saved data did not need
/// (Wine fd1a09b8).
unsafe fn max_persistent(st: *const string_table) -> UINT {
    let mut i = (*st).maxcount.wrapping_sub(1);
    while i > 0 && i < (*st).maxcount {
        if (*(*st).strings.add(i as usize)).persistent_refcount != 0 {
            return i + 1;
        }
        i -= 1;
    }
    1
}

unsafe extern "C" fn string_totalsize(
    st: *const string_table,
    datasize: *mut UINT,
    poolsize: *mut UINT,
    count: *mut UINT,
) {
    let mut i: UINT = 0;
    let mut len: UINT = 0;
    let mut holesize: UINT = 0;
    if !(*(*st).strings.add(0)).data.is_null()
        || (*(*st).strings.add(0)).persistent_refcount != 0
        || (*(*st).strings.add(0)).nonpersistent_refcount != 0
    {
        ERR!("oops. element 0 has a string\n");
    }
    *poolsize = 4;
    *datasize = 0;
    holesize = 0;
    *count = max_persistent(st);
    i = 1;
    while i < *count {
        if (*(*st).strings.add(i as usize)).persistent_refcount == 0 {
            *poolsize = (*poolsize).wrapping_add(4);
        } else if !(*(*st).strings.add(i as usize)).data.is_null() {
            len = WideCharToMultiByte(
                (*st).codepage,
                0,
                (*(*st).strings.add(i as usize)).data,
                (*(*st).strings.add(i as usize)).len + 1,
                core::ptr::null_mut(),
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) as UINT;
            if len != 0 {
                len = len.wrapping_sub(1);
            }
            *datasize = (*datasize).wrapping_add(len);
            if len > 0xffff {
                *poolsize = (*poolsize).wrapping_add(4);
            }
            *poolsize = (*poolsize).wrapping_add(holesize.wrapping_add(4));
            holesize = 0;
        } else {
            holesize = holesize.wrapping_add(4);
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn msi_init_string_table(stg: *mut IStorage) -> HRESULT {
    let mut zero: [USHORT; 2] = [0, 0];
    let mut ret: UINT;

    /* create the StringPool stream... add the zero string to it*/
    ret = write_stream_data(stg, RUSTCONV_WSTR_3480530067B8.as_ptr(), core::ptr::addr_of_mut!(zero) as *mut USHORT as LPCVOID, core::mem::size_of::<[USHORT; 2]>() as UINT, (TRUE) as BOOL);
    if ret != ERROR_SUCCESS {
        return E_FAIL;
    }

    /* create the StringData stream... make it zero length */
    ret = write_stream_data(stg, RUSTCONV_WSTR_4C801428768E.as_ptr(), core::ptr::null_mut(), 0, (TRUE) as BOOL);
    if ret != ERROR_SUCCESS {
        return E_FAIL;
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn msi_load_string_table(stg: *mut IStorage, bytes_per_strref: *mut UINT) -> *mut string_table {
    let mut st: *mut string_table = core::ptr::null_mut();
    let mut data: *mut CHAR = core::ptr::null_mut();
    let mut pool: *mut USHORT = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut datasize: UINT = 0 as UINT;
    let mut poolsize: UINT = 0 as UINT;
    let mut codepage: UINT = 0;
    let mut count: DWORD = 0;
    let mut i: DWORD = 0;
    let mut offset: DWORD = 0;
    let mut len: DWORD = 0;
    let mut n: DWORD = 0;
    let mut refs: DWORD = 0;

    'end: {
        r = read_stream_data(
            stg,
            RUSTCONV_WSTR_3480530067B8.as_ptr(),
            (TRUE) as BOOL,
            core::ptr::addr_of_mut!(pool) as *mut *mut BYTE,
            core::ptr::addr_of_mut!(poolsize),
        );
        if r != (ERROR_SUCCESS as UINT) {
            break 'end;
        }
        r = read_stream_data(
            stg,
            RUSTCONV_WSTR_4C801428768E.as_ptr(),
            (TRUE) as BOOL,
            core::ptr::addr_of_mut!(data) as *mut *mut BYTE,
            core::ptr::addr_of_mut!(datasize),
        );
        if r != (ERROR_SUCCESS as UINT) {
            break 'end;
        }

        if (poolsize > (4 as UINT))
            && ((*pool.offset((1) as isize) as UINT) & (0x8000 as UINT)) != 0
        {
            *bytes_per_strref = (LONG_STR_BYTES) as UINT;
        } else {
            *bytes_per_strref = core::mem::size_of::<USHORT>() as UINT;
        }

        count = (poolsize / (4 as UINT)) as DWORD;
        if poolsize > (4 as UINT) {
            codepage = (*pool.offset((0) as isize) as UINT)
                | (((*pool.offset((1) as isize) as UINT)
                    & !(0x8000 as UINT))
                    << (16 as UINT));
        } else {
            codepage = CP_ACP as UINT;
        }
        st = init_stringtable(count as core::ffi::c_int, codepage);
        if st.is_null() {
            break 'end;
        }

        offset = 0 as DWORD;
        n = 1 as DWORD;
        i = 1 as DWORD;
        while i < count {
            /* the string reference count is always the second word */
            refs = *pool.offset(
                (i.wrapping_mul(2 as DWORD).wrapping_add(1 as DWORD)) as isize,
            ) as DWORD;

            /* empty entries have two zeros, still have a string id */
            if (*pool.offset((i.wrapping_mul(2 as DWORD)) as isize) as DWORD
                == (0 as DWORD))
                && refs == (0 as DWORD)
            {
                i = i.wrapping_add(1);
                n = n.wrapping_add(1);
                continue;
            }

            /*
             * If a string is over 64k, the previous string entry is made null
             * and its the high word of the length is inserted in the null string's
             * reference count field.
             */
            if *pool.offset((i.wrapping_mul(2 as DWORD)) as isize) as DWORD
                == (0 as DWORD)
            {
                len = (((*pool.offset(
                    (i.wrapping_mul(2 as DWORD).wrapping_add(3 as DWORD)) as isize,
                ) as DWORD)
                    << (16 as DWORD))
                    .wrapping_add(*pool.offset(
                        (i.wrapping_mul(2 as DWORD).wrapping_add(2 as DWORD)) as isize,
                    ) as DWORD));
                i = i.wrapping_add(2 as DWORD);
            } else {
                len = *pool.offset((i.wrapping_mul(2 as DWORD)) as isize) as DWORD;
                i = i.wrapping_add(1 as DWORD);
            }

            if (offset.wrapping_add(len)) > (datasize as DWORD) {
                ERR!("string table corrupt?\n");
                break;
            }

            r = add_string(
                st,
                n as UINT,
                data.offset(offset as isize),
                len as UINT,
                refs as USHORT,
                (TRUE) as BOOL,
            ) as UINT;
            if r as DWORD != n {
                ERR!("Failed to add string %lu\n", n);
            }
            n = n.wrapping_add(1);
            offset = offset.wrapping_add(len);
        }

        if (datasize as DWORD) != offset {
            ERR!(
                "string table load failed! (%u != %lu), please report\n",
                datasize,
                offset
            );
        }
    }

    free(pool as *mut core::ffi::c_void);
    free(data as *mut core::ffi::c_void);

    return st;
}
#[no_mangle]
pub unsafe extern "C" fn msi_save_string_table(st: *const string_table, storage: *mut IStorage, bytes_per_strref: *mut UINT) -> UINT {
    let mut i: UINT = 0;
    let mut datasize: UINT = 0;
    let mut poolsize: UINT = 0;
    let mut sz: UINT = 0;
    let mut used: UINT = 0;
    let mut r: UINT = 0;
    let mut codepage: UINT = 0;
    let mut n: UINT = 0;
    let mut count: UINT = 0;
    let mut ret: UINT = ERROR_FUNCTION_FAILED;
    let mut data: *mut CHAR = core::ptr::null_mut();
    let mut pool: *mut USHORT = core::ptr::null_mut();

    /* construct the new table in memory first */
    string_totalsize(
        st,
        core::ptr::addr_of_mut!(datasize),
        core::ptr::addr_of_mut!(poolsize),
        core::ptr::addr_of_mut!(count),
    );

    pool = malloc(poolsize as usize) as *mut USHORT;
    if pool.is_null() {
        WARN!("Failed to alloc pool %d bytes\n", poolsize);
        // goto err
        free(data as *mut core::ffi::c_void);
        free(pool as *mut core::ffi::c_void);
        return ret;
    }
    data = malloc(datasize as usize) as *mut CHAR;
    if data.is_null() {
        WARN!("Failed to alloc data %d bytes\n", datasize);
        // goto err
        free(data as *mut core::ffi::c_void);
        free(pool as *mut core::ffi::c_void);
        return ret;
    }

    'quit: {
        used = 0;
        codepage = (*st).codepage;
        *pool.add(0 as usize) = (codepage & 0xffff) as USHORT;
        *pool.add(1 as usize) = (codepage >> 16) as USHORT;
        if count > 0xffff {
            *pool.add(1 as usize) |= 0x8000 as USHORT;
            *bytes_per_strref = LONG_STR_BYTES;
        } else {
            *bytes_per_strref = core::mem::size_of::<USHORT>() as UINT;
        }

        n = 1;
        i = 1;
        while i < count {
            'body: {
                if (*(*st).strings.add(i as usize)).persistent_refcount == 0 {
                    *pool.add(((n * 2) as usize)) = 0 as USHORT;
                    *pool.add(((n * 2 + 1) as usize)) = 0 as USHORT;
                    n = n.wrapping_add(1);
                    // continue
                    break 'body;
                }

                sz = datasize.wrapping_sub(used);
                r = id2string(st, i, data.add(used as usize), core::ptr::addr_of_mut!(sz));
                if r != ERROR_SUCCESS {
                    ERR!("failed to fetch string\n");
                    sz = 0;
                }

                if sz != 0 {
                    *pool.add(((n * 2 + 1) as usize)) =
                        (*(*st).strings.add(i as usize)).persistent_refcount;
                } else {
                    *pool.add(((n * 2 + 1) as usize)) = 0 as USHORT;
                }
                if sz < 0x10000 {
                    *pool.add(((n * 2) as usize)) = sz as USHORT;
                    n = n.wrapping_add(1);
                } else {
                    *pool.add(((n * 2) as usize)) = 0 as USHORT;
                    *pool.add(((n * 2 + 2) as usize)) = (sz & 0xffff) as USHORT;
                    *pool.add(((n * 2 + 3) as usize)) = (sz >> 16) as USHORT;
                    n = n.wrapping_add(2);
                }
                used = used.wrapping_add(sz);
                if used > datasize {
                    ERR!("oops overran %d >= %d\n", used, datasize);
                    // goto err
                    break 'quit;
                }
            }
            i = i.wrapping_add(1);
        }

        if used != datasize {
            ERR!("oops used %d != datasize %d\n", used, datasize);
            // goto err
            break 'quit;
        }

        /* write the streams */
        r = write_stream_data(storage, RUSTCONV_WSTR_4C801428768E.as_ptr(), data as *const core::ffi::c_void, datasize, (TRUE) as BOOL);
        if r != 0 {
            // goto err
            break 'quit;
        }
        r = write_stream_data(storage, RUSTCONV_WSTR_3480530067B8.as_ptr(), pool as *const core::ffi::c_void, poolsize, (TRUE) as BOOL);
        if r != 0 {
            // goto err
            break 'quit;
        }

        ret = ERROR_SUCCESS;
    }

    // err:
    free(data as *mut core::ffi::c_void);
    free(pool as *mut core::ffi::c_void);

    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn msi_get_string_table_codepage(st: *const string_table) -> UINT {
    (*st).codepage
}
#[no_mangle]
pub unsafe extern "C" fn msi_set_string_table_codepage(st: *mut string_table, codepage: UINT) -> UINT {
    if validate_codepage(codepage) != 0 {
        (*st).codepage = codepage;
        return ERROR_SUCCESS as UINT;
    }
    return ERROR_FUNCTION_FAILED as UINT;
}
