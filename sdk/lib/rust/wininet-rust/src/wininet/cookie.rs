// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_B9B6DE145F6A: [u16; 4] = [0x0074u16, 0x0078, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_BCE941D196C2: [u16; 2] = [0x002Fu16, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_7,
}

static mut cookie_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut cookie_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut cookie_cs_debug.ProcessLocksList,
            Blink: &raw mut cookie_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut cookie_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const cookie_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut domain_list: list = unsafe {
    list {
        next: &raw const domain_list as *mut list,
        prev: &raw const domain_list as *mut list,
    }
};

pub const RESPONSE_TIMEOUT: i32 = 30; // FROM internet.c

// WINE_DEFAULT_DEBUG_CHANNEL(wininet): debug-channel macro, not emitted here.
// Forward declarations of struct _cookie_domain_t / _cookie_container_t are
// subsumed by the full definitions below.

#[repr(C)]
pub struct _cookie_t {
    pub entry: list,
    pub container: *mut _cookie_container_t,
    pub name: *mut WCHAR,
    pub data: *mut WCHAR,
    pub flags: DWORD,
    pub expiry: FILETIME,
    pub create: FILETIME,
}
pub type cookie_t = _cookie_t;

#[repr(C)]
pub struct _cookie_container_t {
    pub entry: list,
    pub cookie_url: *mut WCHAR,
    pub path: substr_t,
    pub domain: *mut _cookie_domain_t,
    pub cookie_list: list,
}
pub type cookie_container_t = _cookie_container_t;

#[repr(C)]
pub struct _cookie_domain_t {
    pub entry: list,
    pub domain: *mut WCHAR,
    pub subdomain_len: u32,
    pub parent: *mut _cookie_domain_t,
    pub subdomain_list: list,
    /* List of stored paths sorted by length of the path. */
    pub path_list: list,
}
pub type cookie_domain_t = _cookie_domain_t;

// static CRITICAL_SECTION cookie_cs;
// cookie_cs_debug, cookie_cs, domain_list: defined by c2rust file-scope data; not emitted here.

#[repr(C)]
pub struct cookie_set_t {
    pub cookies: *mut *mut cookie_t,
    pub cnt: u32,
    pub size: u32,
    pub string_len: u32,
}

unsafe extern "C" fn get_cookie_domain(mut domain: substr_t, mut create: BOOL) -> *mut cookie_domain_t {
    let mut ptr: *const WCHAR = domain.str_.offset(domain.len as isize);
    let mut ptr_end: *const WCHAR = core::ptr::null();
    let mut subdomain_ptr: *const WCHAR = core::ptr::null();
    let mut iter: *mut cookie_domain_t = core::ptr::null_mut();
    let mut current_domain: *mut cookie_domain_t = core::ptr::null_mut();
    let mut prev_domain: *mut cookie_domain_t = core::ptr::null_mut();
    let mut current_list: *mut list = core::ptr::addr_of_mut!(domain_list);

    while 1 != 0 {
        let fresh20 = ptr;
        ptr = ptr.offset(-1);
        ptr_end = fresh20;
        while ptr > domain.str_ && *ptr != '.' as WCHAR {
            ptr = ptr.offset(-1);
        }
        subdomain_ptr = if *ptr == '.' as WCHAR {
            ptr.offset(1 as isize)
        } else {
            ptr
        };

        current_domain = core::ptr::null_mut();
        iter = ((*current_list).next as *mut u8)
            .offset(-(core::mem::offset_of!(cookie_domain_t, entry) as isize))
            as *mut cookie_domain_t;
        while core::ptr::addr_of_mut!((*iter).entry) != current_list {
            if ptr_end.offset_from(subdomain_ptr) as i64 == (*iter).subdomain_len as i64
                && memcmp(
                    subdomain_ptr as *const core::ffi::c_void,
                    (*iter).domain as *const core::ffi::c_void,
                    ((*iter).subdomain_len as usize) * core::mem::size_of::<WCHAR>(),
                ) == 0
            {
                current_domain = iter;
                break;
            } else {
                iter = ((*iter).entry.next as *mut u8)
                    .offset(-(core::mem::offset_of!(cookie_domain_t, entry) as isize))
                    as *mut cookie_domain_t;
            }
        }

        if current_domain.is_null() {
            if create == 0 {
                return prev_domain;
            }

            current_domain =
                malloc(core::mem::size_of::<cookie_domain_t>()) as *mut cookie_domain_t;
            if current_domain.is_null() {
                return core::ptr::null_mut();
            }

            (*current_domain).domain = strndupW(
                subdomain_ptr,
                domain.str_.offset(domain.len as isize).offset_from(subdomain_ptr) as i64 as UINT,
            );
            if (*current_domain).domain.is_null() {
                free(current_domain as *mut core::ffi::c_void);
                return core::ptr::null_mut();
            }

            (*current_domain).subdomain_len =
                ptr_end.offset_from(subdomain_ptr) as i64 as u32;

            (*current_domain).parent = prev_domain;
            list_init(core::ptr::addr_of_mut!((*current_domain).path_list));
            list_init(core::ptr::addr_of_mut!((*current_domain).subdomain_list));

            list_add_tail(current_list, core::ptr::addr_of_mut!((*current_domain).entry));
        }

        if ptr == domain.str_ {
            return current_domain;
        }

        prev_domain = current_domain;
        current_list = core::ptr::addr_of_mut!((*current_domain).subdomain_list);
    }
    core::ptr::null_mut()
}

unsafe extern "C" fn create_cookie_url(
    mut domain: substr_t,
    mut path: substr_t,
    mut ret_path: *mut substr_t,
) -> *mut WCHAR {
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut url: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut user_len: DWORD = 0;
    let mut i: DWORD = 0;

    static cookie_prefix: [u16; 7] = [0x0043u16, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065, 0x003A];

    user_len = 0 as DWORD;
    if GetUserNameW(core::ptr::null_mut(), core::ptr::addr_of_mut!(user_len)) != 0
        || GetLastError() != ERROR_INSUFFICIENT_BUFFER as DWORD
    {
        return core::ptr::null_mut();
    }

    /* user_len already accounts for terminating NULL */
    len = (ARRAY_SIZE!(cookie_prefix) as usize)
        .wrapping_add(user_len as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(domain.len as usize)
        .wrapping_add(path.len as usize) as DWORD;
    url = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if url.is_null() {
        return core::ptr::null_mut();
    }

    memcpy(
        url as *mut core::ffi::c_void,
        core::ptr::addr_of!(cookie_prefix) as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 7]>() as size_t,
    );
    p = url.offset(ARRAY_SIZE!(cookie_prefix) as isize);

    if GetUserNameW(p, core::ptr::addr_of_mut!(user_len)) == 0 {
        free(url as *mut core::ffi::c_void);
        return core::ptr::null_mut();
    }
    p = p.offset(user_len as isize);

    *p.offset(-(1 as isize)) = '@' as u16;

    memcpy(
        p as *mut core::ffi::c_void,
        domain.str_ as *const core::ffi::c_void,
        domain.len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );
    p = p.offset(domain.len as isize);

    i = 0 as DWORD;
    while (i as size_t) < path.len {
        *p.offset(i as isize) =
            towlower(*path.str_.offset(i as isize) as wint_t) as WCHAR;
        i = i.wrapping_add(1);
    }
    *p.offset(path.len as isize) = 0 as WCHAR;

    (*ret_path).str_ = p;
    (*ret_path).len = path.len;
    return url;
}

unsafe extern "C" fn get_cookie_container(
    mut domain: substr_t,
    mut path: substr_t,
    mut create: BOOL,
) -> *mut cookie_container_t {
    let mut cookie_domain: *mut cookie_domain_t = ::core::ptr::null_mut::<cookie_domain_t>();
    let mut cookie_container: *mut cookie_container_t =
        ::core::ptr::null_mut::<cookie_container_t>();
    let mut iter: *mut cookie_container_t = ::core::ptr::null_mut::<cookie_container_t>();
    cookie_domain = get_cookie_domain(domain, create);
    if cookie_domain.is_null() {
        return ::core::ptr::null_mut::<cookie_container_t>();
    }
    cookie_container = ((*cookie_domain).path_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(cookie_container_t, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut cookie_container_t;
    while &raw mut (*cookie_container).entry != &raw mut (*cookie_domain).path_list {
        if (*cookie_container).path.len < path.len {
            break;
        }
        if path.len == (*cookie_container).path.len
            && wcsnicmp(
                (*cookie_container).path.str_ as *const wchar_t,
                path.str_ as *const wchar_t,
                path.len,
            ) == 0
        {
            return cookie_container;
        }
        cookie_container = ((*cookie_container).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(cookie_container_t, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut cookie_container_t;
    }
    if create == 0 {
        return ::core::ptr::null_mut::<cookie_container_t>();
    }
    cookie_container = malloc(
        ::core::mem::size_of::<cookie_container_t>() as size_t,
    ) as *mut cookie_container_t;
    if cookie_container.is_null() {
        return ::core::ptr::null_mut::<cookie_container_t>();
    }
    (*cookie_container).cookie_url = create_cookie_url(
        substrz((*cookie_domain).domain),
        path,
        &raw mut (*cookie_container).path,
    );
    if (*cookie_container).cookie_url.is_null() {
        free(cookie_container as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<cookie_container_t>();
    }
    (*cookie_container).domain = cookie_domain as *mut _cookie_domain_t;
    list_init(&raw mut (*cookie_container).cookie_list);
    iter = ((*cookie_domain).path_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(cookie_container_t, entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut cookie_container_t;
    while &raw mut (*iter).entry != &raw mut (*cookie_domain).path_list {
        if (*iter).path.len <= path.len {
            list_add_before(&raw mut (*iter).entry, &raw mut (*cookie_container).entry);
            return cookie_container;
        }
        iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(cookie_container_t, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut cookie_container_t;
    }
    list_add_tail(
        &raw mut (*cookie_domain).path_list,
        &raw mut (*cookie_container).entry,
    );
    return cookie_container;
}

unsafe extern "C" fn delete_cookie(cookie: *mut cookie_t) {
    list_remove(core::ptr::addr_of_mut!((*cookie).entry));

    free((*cookie).name as *mut core::ffi::c_void);
    free((*cookie).data as *mut core::ffi::c_void);
    free(cookie as *mut core::ffi::c_void);
}

unsafe extern "C" fn alloc_cookie(mut name: substr_t, mut data: substr_t, mut expiry: FILETIME, mut create_time: FILETIME, mut flags: DWORD) -> *mut cookie_t {
    let mut new_cookie: *mut cookie_t = core::ptr::null_mut::<cookie_t>();
    new_cookie = calloc((1 as size_t) as _, (core::mem::size_of::<cookie_t>() as size_t) as _) as *mut cookie_t;
    if new_cookie.is_null() {
        return core::ptr::null_mut::<cookie_t>();
    }
    (*new_cookie).expiry = expiry;
    (*new_cookie).create = create_time;
    (*new_cookie).flags = flags;
    list_init(core::ptr::addr_of_mut!((*new_cookie).entry));
    if !name.str_.is_null() && {
        (*new_cookie).name = strndupW(name.str_, name.len as UINT);
        (*new_cookie).name.is_null()
    } {
        delete_cookie(new_cookie);
        return core::ptr::null_mut::<cookie_t>();
    }
    if !data.str_.is_null() && {
        (*new_cookie).data = strndupW(data.str_, data.len as UINT);
        (*new_cookie).data.is_null()
    } {
        delete_cookie(new_cookie);
        return core::ptr::null_mut::<cookie_t>();
    }
    return new_cookie;
}

unsafe extern "C" fn find_cookie(
    mut container: *mut cookie_container_t,
    mut name: substr_t,
) -> *mut cookie_t {
    let mut iter: *mut cookie_t = ::core::ptr::null_mut::<cookie_t>();
    iter = ((*container).cookie_list.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(cookie_t, entry) as isize),
    ) as *mut cookie_t;
    while &raw mut (*iter).entry != &raw mut (*container).cookie_list {
        if lstrlenW((*iter).name as LPCWSTR) as usize == name.len
            && wcsnicmp((*iter).name, name.str_ as *const u16, name.len) == 0
        {
            return iter;
        }
        iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(cookie_t, entry) as isize),
        ) as *mut cookie_t;
    }
    return ::core::ptr::null_mut::<cookie_t>();
}

unsafe extern "C" fn add_cookie(container: *mut cookie_container_t, new_cookie: *mut cookie_t) {
    list_add_tail(
        core::ptr::addr_of_mut!((*container).cookie_list),
        core::ptr::addr_of_mut!((*new_cookie).entry),
    );
    (*new_cookie).container = container;
}

unsafe extern "C" fn replace_cookie(container: *mut cookie_container_t, new_cookie: *mut cookie_t) {
    let mut old_cookie: *mut cookie_t;
    old_cookie = find_cookie(container, substrz((*new_cookie).name));
    if !old_cookie.is_null() {
        delete_cookie(old_cookie);
    }

    add_cookie(container, new_cookie);
}

unsafe extern "C" fn cookie_match_path(container: *mut cookie_container_t, path: substr_t) -> BOOL {
    return (path.len >= (*container).path.len
        && (wcsnicmp((*container).path.str_ as *const WCHAR, path.str_ as *const WCHAR, (*container).path.len) == 0)) as i32;
}

unsafe extern "C" fn load_persistent_cookie(domain: substr_t, path: substr_t) -> BOOL {
    let mut info: *mut INTERNET_CACHE_ENTRY_INFOW = core::ptr::null_mut();
    let mut cookie_container: *mut cookie_container_t = core::ptr::null_mut();
    let mut new_cookie: *mut cookie_t = core::ptr::null_mut();
    let mut cookie: HANDLE = core::ptr::null_mut();
    let mut str: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut pbeg: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut pend: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut flags: DWORD = 0;
    let mut name: *mut WCHAR = core::ptr::null_mut();
    let mut data: *mut WCHAR = core::ptr::null_mut();
    let mut expiry: FILETIME = core::mem::zeroed();
    let mut create: FILETIME = core::mem::zeroed();
    let mut time: FILETIME = core::mem::zeroed();

    cookie_container = get_cookie_container(domain, path, (TRUE) as BOOL);
    if cookie_container.is_null() {
        return (FALSE) as BOOL;
    }

    size = 0;
    RetrieveUrlCacheEntryStreamW(
        (*cookie_container).cookie_url as LPCWSTR,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(size),
        (FALSE) as BOOL,
        0,
    );
    if GetLastError() != ERROR_INSUFFICIENT_BUFFER {
        return (TRUE) as BOOL;
    }
    info = malloc(size as size_t) as *mut INTERNET_CACHE_ENTRY_INFOW;
    if info.is_null() {
        return (FALSE) as BOOL;
    }
    cookie = RetrieveUrlCacheEntryStreamW(
        (*cookie_container).cookie_url as LPCWSTR,
        info as LPINTERNET_CACHE_ENTRY_INFOW,
        core::ptr::addr_of_mut!(size),
        (FALSE) as BOOL,
        0,
    );
    size = (*info).dwSizeLow;
    free(info as *mut ::core::ffi::c_void);
    if cookie.is_null() {
        return (FALSE) as BOOL;
    }

    str = malloc(size.wrapping_add(1) as size_t) as *mut ::core::ffi::c_char;
    if str.is_null()
        || ReadUrlCacheEntryStream(
            cookie,
            0,
            str as LPVOID,
            core::ptr::addr_of_mut!(size),
            0,
        ) == 0
    {
        UnlockUrlCacheEntryStream(cookie, 0);
        free(str as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }
    *str.offset(size as isize) = 0;
    UnlockUrlCacheEntryStream(cookie, 0);

    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(time));
    pbeg = str;
    while !pbeg.is_null() && *pbeg as ::core::ffi::c_int != 0 {
        pend = strchr(pbeg, '\n' as ::core::ffi::c_int);
        if pend.is_null() {
            break;
        }
        *pend = 0;
        name = strdupAtoW(pbeg);

        pbeg = pend.offset(1 as isize);
        pend = strchr(pbeg, '\n' as ::core::ffi::c_int);
        if pend.is_null() {
            break;
        }
        *pend = 0;
        data = strdupAtoW(pbeg);

        pbeg = strchr(
            pend.offset(1 as isize),
            '\n' as ::core::ffi::c_int,
        );
        if pbeg.is_null() {
            break;
        }
        sscanf(
            pbeg,
            b"%lu %lu %lu %lu %lu\0".as_ptr() as *const ::core::ffi::c_char,
            core::ptr::addr_of_mut!(flags),
            core::ptr::addr_of_mut!(expiry.dwLowDateTime),
            core::ptr::addr_of_mut!(expiry.dwHighDateTime),
            core::ptr::addr_of_mut!(create.dwLowDateTime),
            core::ptr::addr_of_mut!(create.dwHighDateTime),
        );

        /* skip "*\n" */
        pbeg = strchr(pbeg, '*' as ::core::ffi::c_int);
        if !pbeg.is_null() {
            pbeg = pbeg.offset(1);
            if *pbeg != 0 {
                pbeg = pbeg.offset(1);
            }
        }

        if name.is_null() || data.is_null() {
            break;
        }

        if CompareFileTime(core::ptr::addr_of_mut!(time), core::ptr::addr_of_mut!(expiry))
            <= 0
        {
            new_cookie = alloc_cookie(
                substr(core::ptr::null_mut(), 0),
                substr(core::ptr::null_mut(), 0),
                expiry,
                create,
                flags,
            );
            if new_cookie.is_null() {
                break;
            }

            (*new_cookie).name = name;
            (*new_cookie).data = data;

            replace_cookie(cookie_container, new_cookie);
        } else {
            free(name as *mut ::core::ffi::c_void);
            free(data as *mut ::core::ffi::c_void);
        }
        name = core::ptr::null_mut();
        data = core::ptr::null_mut();
    }
    free(str as *mut ::core::ffi::c_void);
    free(name as *mut ::core::ffi::c_void);
    free(data as *mut ::core::ffi::c_void);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn save_persistent_cookie(container: *mut cookie_container_t) -> BOOL {
    let mut cookie_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut cookie_handle: HANDLE = core::ptr::null_mut();
    let mut cookie_container: *mut cookie_t = core::ptr::null_mut();
    let mut cookie_iter: *mut cookie_t = core::ptr::null_mut();
    let mut do_save: BOOL = (FALSE as i32);
    let mut buf: [core::ffi::c_char; 64] = [0; 64];
    let mut dyn_buf: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut time: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut bytes_written: DWORD = 0;
    let mut len: usize = 0;

    /* check if there's anything to save */
    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(time));
    cookie_container = ((*container).cookie_list.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(cookie_t, entry) as isize),
    ) as *mut cookie_t;
    cookie_iter = ((*cookie_container).entry.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(cookie_t, entry) as isize),
    ) as *mut cookie_t;
    while core::ptr::addr_of_mut!((*cookie_container).entry)
        != core::ptr::addr_of_mut!((*container).cookie_list)
    {
        if ((*cookie_container).expiry.dwLowDateTime != 0
            || (*cookie_container).expiry.dwHighDateTime != 0)
            && CompareFileTime(
                core::ptr::addr_of_mut!(time),
                core::ptr::addr_of_mut!((*cookie_container).expiry),
            ) > 0
        {
            delete_cookie(cookie_container);
        } else if ((*cookie_container).flags & (INTERNET_COOKIE_IS_SESSION as DWORD)) == 0 {
            do_save = (TRUE as i32);
            break;
        }
        cookie_container = cookie_iter;
        cookie_iter = ((*cookie_container).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(cookie_t, entry) as isize),
        ) as *mut cookie_t;
    }

    if do_save == 0 {
        DeleteUrlCacheEntryW((*container).cookie_url);
        return (TRUE) as BOOL;
    }

    if CreateUrlCacheEntryW(
        (*container).cookie_url,
        0,
        RUSTCONV_WSTR_B9B6DE145F6A.as_ptr(),
        core::ptr::addr_of_mut!(cookie_file) as *mut WCHAR,
        0,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    cookie_handle = CreateFileW(
        core::ptr::addr_of_mut!(cookie_file) as *mut WCHAR as LPCWSTR,
        GENERIC_WRITE,
        0,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    if cookie_handle == INVALID_HANDLE_VALUE {
        DeleteFileW(core::ptr::addr_of_mut!(cookie_file) as *mut WCHAR as LPCWSTR);
        return (FALSE) as BOOL;
    }

    cookie_container = ((*container).cookie_list.next as *mut core::ffi::c_char).offset(
        -(core::mem::offset_of!(cookie_t, entry) as isize),
    ) as *mut cookie_t;
    while core::ptr::addr_of_mut!((*cookie_container).entry)
        != core::ptr::addr_of_mut!((*container).cookie_list)
    {
        if !(((*cookie_container).flags & (INTERNET_COOKIE_IS_SESSION as DWORD)) != 0) {
            dyn_buf = strdupWtoA((*cookie_container).name);
            if dyn_buf.is_null()
                || WriteFile(
                    cookie_handle,
                    dyn_buf as LPCVOID,
                    strlen(dyn_buf) as DWORD,
                    core::ptr::addr_of_mut!(bytes_written),
                    core::ptr::null_mut(),
                ) == 0
            {
                free(dyn_buf as *mut core::ffi::c_void);
                do_save = (FALSE as i32);
                break;
            } else {
                free(dyn_buf as *mut core::ffi::c_void);
                if WriteFile(
                    cookie_handle,
                    b"\n\0".as_ptr() as LPCVOID,
                    1 as DWORD,
                    core::ptr::addr_of_mut!(bytes_written),
                    core::ptr::null_mut(),
                ) == 0
                {
                    do_save = (FALSE as i32);
                    break;
                } else {
                    dyn_buf = strdupWtoA((*cookie_container).data);
                    if dyn_buf.is_null()
                        || WriteFile(
                            cookie_handle,
                            dyn_buf as LPCVOID,
                            strlen(dyn_buf) as DWORD,
                            core::ptr::addr_of_mut!(bytes_written),
                            core::ptr::null_mut(),
                        ) == 0
                    {
                        free(dyn_buf as *mut core::ffi::c_void);
                        do_save = (FALSE as i32);
                        break;
                    } else {
                        free(dyn_buf as *mut core::ffi::c_void);
                        if WriteFile(
                            cookie_handle,
                            b"\n\0".as_ptr() as LPCVOID,
                            1 as DWORD,
                            core::ptr::addr_of_mut!(bytes_written),
                            core::ptr::null_mut(),
                        ) == 0
                        {
                            do_save = (FALSE as i32);
                            break;
                        } else {
                            dyn_buf = strdupWtoA((*(*container).domain).domain);
                            if dyn_buf.is_null()
                                || WriteFile(
                                    cookie_handle,
                                    dyn_buf as LPCVOID,
                                    strlen(dyn_buf) as DWORD,
                                    core::ptr::addr_of_mut!(bytes_written),
                                    core::ptr::null_mut(),
                                ) == 0
                            {
                                free(dyn_buf as *mut core::ffi::c_void);
                                do_save = (FALSE as i32);
                                break;
                            } else {
                                free(dyn_buf as *mut core::ffi::c_void);

                                len = WideCharToMultiByte(
                                    CP_ACP,
                                    0,
                                    (*container).path.str_ as LPCWSTR,
                                    (*container).path.len as core::ffi::c_int,
                                    core::ptr::null_mut(),
                                    0,
                                    core::ptr::null(),
                                    core::ptr::null_mut(),
                                ) as usize;
                                dyn_buf = malloc(len + 1)
                                    as *mut core::ffi::c_char;
                                if !dyn_buf.is_null() {
                                    WideCharToMultiByte(
                                        CP_ACP,
                                        0,
                                        (*container).path.str_ as LPCWSTR,
                                        (*container).path.len as core::ffi::c_int,
                                        dyn_buf as LPSTR,
                                        len as core::ffi::c_int,
                                        core::ptr::null(),
                                        core::ptr::null_mut(),
                                    );
                                    *dyn_buf.add(len) = 0;
                                }
                                if dyn_buf.is_null()
                                    || WriteFile(
                                        cookie_handle,
                                        dyn_buf as LPCVOID,
                                        strlen(dyn_buf) as DWORD,
                                        core::ptr::addr_of_mut!(bytes_written),
                                        core::ptr::null_mut(),
                                    ) == 0
                                {
                                    free(dyn_buf as *mut core::ffi::c_void);
                                    do_save = (FALSE as i32);
                                    break;
                                } else {
                                    free(dyn_buf as *mut core::ffi::c_void);

                                    sprintf(
                                        core::ptr::addr_of_mut!(buf) as *mut core::ffi::c_char,
                                        b"\n%lu\n%lu\n%lu\n%lu\n%lu\n*\n\0".as_ptr()
                                            as *const core::ffi::c_char,
                                        (*cookie_container).flags,
                                        (*cookie_container).expiry.dwLowDateTime,
                                        (*cookie_container).expiry.dwHighDateTime,
                                        (*cookie_container).create.dwLowDateTime,
                                        (*cookie_container).create.dwHighDateTime,
                                    );
                                    if WriteFile(
                                        cookie_handle,
                                        core::ptr::addr_of_mut!(buf) as *mut core::ffi::c_char
                                            as LPCVOID,
                                        strlen(
                                            core::ptr::addr_of_mut!(buf) as *mut core::ffi::c_char,
                                        ) as DWORD,
                                        core::ptr::addr_of_mut!(bytes_written),
                                        core::ptr::null_mut(),
                                    ) == 0
                                    {
                                        do_save = (FALSE as i32);
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        cookie_container = ((*cookie_container).entry.next as *mut core::ffi::c_char).offset(
            -(core::mem::offset_of!(cookie_t, entry) as isize),
        ) as *mut cookie_t;
    }

    CloseHandle(cookie_handle);
    if do_save == 0 {
        ERR!("error saving cookie file\n");
        DeleteFileW(core::ptr::addr_of_mut!(cookie_file) as *mut WCHAR as LPCWSTR);
        return (FALSE) as BOOL;
    }

    memset(
        core::ptr::addr_of_mut!(time) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<FILETIME>() as usize,
    );
    return CommitUrlCacheEntryW(
        (*container).cookie_url as LPCWSTR,
        core::ptr::addr_of_mut!(cookie_file) as *mut WCHAR as LPCWSTR,
        time,
        time,
        0,
        core::ptr::null_mut(),
        0,
        RUSTCONV_WSTR_B9B6DE145F6A.as_ptr(),
        core::ptr::null(),
    );
}

unsafe extern "C" fn cookie_parse_url(url: *const WCHAR, host: *mut substr_t, path: *mut substr_t) -> BOOL {
    let mut comp: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: core::mem::size_of::<URL_COMPONENTSW>() as DWORD,
        lpszScheme: core::ptr::null_mut::<WCHAR>(),
        dwSchemeLength: 0,
        nScheme: 0, // INTERNET_SCHEME_DEFAULT
        lpszHostName: core::ptr::null_mut::<WCHAR>(),
        dwHostNameLength: 0,
        nPort: 0,
        lpszUserName: core::ptr::null_mut::<WCHAR>(),
        dwUserNameLength: 0,
        lpszPassword: core::ptr::null_mut::<WCHAR>(),
        dwPasswordLength: 0,
        lpszUrlPath: core::ptr::null_mut::<WCHAR>(),
        dwUrlPathLength: 0,
        lpszExtraInfo: core::ptr::null_mut::<WCHAR>(),
        dwExtraInfoLength: 0,
    };

    comp.dwHostNameLength = 1;
    comp.dwUrlPathLength = 1;

    if InternetCrackUrlW(
        url as LPCWSTR,
        0,
        0,
        core::ptr::addr_of_mut!(comp),
    ) == 0
        || comp.dwHostNameLength == 0
    {
        return (FALSE) as BOOL;
    }

    /* discard the webpage off the end of the path */
    while comp.dwUrlPathLength != 0
        && *comp
            .lpszUrlPath
            .offset(comp.dwUrlPathLength.wrapping_sub(1) as isize)
            as core::ffi::c_int
            != '/' as core::ffi::c_int
    {
        comp.dwUrlPathLength = comp.dwUrlPathLength.wrapping_sub(1);
    }

    *host = substr(
        comp.lpszHostName as *const WCHAR,
        comp.dwHostNameLength as usize,
    );
    *path = if comp.dwUrlPathLength != 0 {
        substr(
            comp.lpszUrlPath as *const WCHAR,
            comp.dwUrlPathLength as usize,
        )
    } else {
        substr(RUSTCONV_WSTR_BCE941D196C2.as_ptr(), 1)
    };
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_cookie(
    mut host: substr_t,
    mut path: substr_t,
    mut flags: DWORD,
    mut res: *mut cookie_set_t,
) -> DWORD {
    let mut p: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut domain: *mut cookie_domain_t = ::core::ptr::null_mut::<cookie_domain_t>();
    let mut container: *mut cookie_container_t = ::core::ptr::null_mut::<cookie_container_t>();
    let mut tm: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    GetSystemTimeAsFileTime(&raw mut tm);
    p = host.str_.offset(host.len as isize);
    while p > host.str_
        && *p.offset(-(1 as isize)) != '.' as WCHAR
    {
        p = p.offset(-1);
    }
    while p != host.str_ {
        p = p.offset(-1);
        while p > host.str_
            && *p.offset(-(1 as isize)) != '.' as WCHAR
        {
            p = p.offset(-1);
        }
        if p == host.str_ {
            break;
        }
        load_persistent_cookie(
            substr(
                p,
                host.str_.offset(host.len as isize).offset_from(p) as size_t,
            ),
            substr(RUSTCONV_WSTR_BCE941D196C2.as_ptr(), 1),
        );
    }
    p = path.str_.offset(path.len as isize);
    loop {
        load_persistent_cookie(
            host,
            substr(path.str_, p.offset_from(path.str_) as size_t),
        );
        p = p.offset(-1);
        while p > path.str_
            && *p.offset(-(1 as isize)) != '/' as WCHAR
        {
            p = p.offset(-1);
        }
        if !(p != path.str_) {
            break;
        }
    }
    domain = get_cookie_domain(host, (FALSE) as BOOL);
    if domain.is_null() {
        WINE_TRACE!("Unknown host %s\n", debugstr_wn(host.str_, host.len as ::core::ffi::c_int));
        return ERROR_NO_MORE_ITEMS;
    }
    domain = get_cookie_domain(host, (FALSE) as BOOL);
    while !domain.is_null() {
        container = ((*domain).path_list.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(cookie_container_t, entry) as isize),
        ) as *mut cookie_container_t;
        while &raw mut (*container).entry != &raw mut (*domain).path_list {
            let mut cursor: *mut list = ::core::ptr::null_mut::<list>();
            let mut cursor2: *mut list = ::core::ptr::null_mut::<list>();
            'cont: {
                if cookie_match_path(container, path) == 0 {
                    break 'cont;
                }
                cursor = (*container).cookie_list.next;
                cursor2 = (*cursor).next;
                while cursor != &raw mut (*container).cookie_list {
                    let mut cookie_iter: *mut cookie_t = (cursor as *mut ::core::ffi::c_char)
                        .offset(-(core::mem::offset_of!(cookie_t, entry) as isize))
                        as *mut cookie_t;
                    'next: {
                        /* check for expiry */
                        if ((*cookie_iter).expiry.dwLowDateTime != 0
                            || (*cookie_iter).expiry.dwHighDateTime != 0)
                            && CompareFileTime(&raw mut tm, &raw mut (*cookie_iter).expiry)
                                > 0
                        {
                            WINE_TRACE!("Found expired cookie. deleting\n");
                            delete_cookie(cookie_iter);
                            break 'next;
                        }

                        if ((*cookie_iter).flags & INTERNET_COOKIE_HTTPONLY != 0)
                            && (flags & INTERNET_COOKIE_HTTPONLY == 0)
                        {
                            break 'next;
                        }

                        if (*res).size == 0 {
                            (*res).cookies = malloc(
                                (4 as size_t)
                                    .wrapping_mul(::core::mem::size_of::<*mut cookie_t>() as size_t),
                            ) as *mut *mut cookie_t;
                            if (*res).cookies.is_null() {
                                break 'next;
                            }
                            (*res).size = 4;
                        } else if (*res).cnt == (*res).size {
                            let new_cookies: *mut *mut cookie_t = realloc(
                                (*res).cookies as *mut ::core::ffi::c_void,
                                ((*res).size.wrapping_mul(2) as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<*mut cookie_t>() as size_t,
                                    ),
                            ) as *mut *mut cookie_t;
                            if new_cookies.is_null() {
                                break 'next;
                            }
                            (*res).cookies = new_cookies;
                            (*res).size *= 2;
                        }

                        WINE_TRACE!("%s = %s domain %s path %s\n", debugstr_w((*cookie_iter).name), debugstr_w((*cookie_iter).data), debugstr_w((*domain).domain), debugstr_wn( (*container).path.str_, (*container).path.len as ::core::ffi::c_int, ));

                        if (*res).cnt != 0 {
                            (*res).string_len += 2; /* '; ' */
                        }
                        let fresh18 = (*res).cnt;
                        (*res).cnt = (*res).cnt.wrapping_add(1);
                        *(*res).cookies.offset(fresh18 as isize) = cookie_iter;

                        (*res).string_len = (*res).string_len.wrapping_add(
                            lstrlenW((*cookie_iter).name as LPCWSTR) as ::core::ffi::c_uint,
                        );
                        if *(*cookie_iter).data != 0 {
                            (*res).string_len = (*res).string_len.wrapping_add(
                                (1
                                    + lstrlenW((*cookie_iter).data as LPCWSTR))
                                    as ::core::ffi::c_uint,
                            );
                        }
                    }
                    cursor = cursor2;
                    cursor2 = (*cursor).next;
                }
            }
            container = ((*container).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(cookie_container_t, entry) as isize),
            ) as *mut cookie_container_t;
        }
        domain = (*domain).parent;
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn cookie_set_to_string(cookie_set: *const cookie_set_t, str: *mut WCHAR) {
    let mut ptr: *mut WCHAR = str;
    let mut i: core::ffi::c_uint = 0;
    let mut len: core::ffi::c_uint = 0;
    i = 0;
    while i < (*cookie_set).cnt {
        if i != 0 {
            let fresh15 = ptr;
            ptr = ptr.offset(1);
            *fresh15 = ';' as u16;
            let fresh16 = ptr;
            ptr = ptr.offset(1);
            *fresh16 = ' ' as u16;
        }
        len = lstrlenW((**(*cookie_set).cookies.offset(i as isize)).name as LPCWSTR)
            as core::ffi::c_uint;
        memcpy(
            ptr as *mut core::ffi::c_void,
            (**(*cookie_set).cookies.offset(i as isize)).name as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        ptr = ptr.offset(len as isize);
        if *(**(*cookie_set).cookies.offset(i as isize)).data != 0 {
            let fresh17 = ptr;
            ptr = ptr.offset(1);
            *fresh17 = '=' as u16;
            len = lstrlenW((**(*cookie_set).cookies.offset(i as isize)).data as LPCWSTR)
                as core::ffi::c_uint;
            memcpy(
                ptr as *mut core::ffi::c_void,
                (**(*cookie_set).cookies.offset(i as isize)).data as *const core::ffi::c_void,
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            ptr = ptr.offset(len as isize);
        }
        i = i.wrapping_add(1);
    }
    assert!(ptr.offset_from(str) as isize == (*cookie_set).string_len as isize);
}
#[no_mangle]
pub unsafe extern "C" fn get_cookie_header(host: *const WCHAR, path: *const WCHAR, ret: *mut *mut WCHAR) -> DWORD {
    let mut cookie_set: cookie_set_t = cookie_set_t {
        cookies: core::ptr::null_mut::<*mut cookie_t>(),
        cnt: 0,
        size: 0,
        string_len: 0,
    };
    let mut res: DWORD = 0;

    static cookieW: [WCHAR; 8] = [0x0043u16, 0x006F, 0x006F, 0x006B, 0x0069, 0x0065, 0x003A, 0x0020];

    EnterCriticalSection(core::ptr::addr_of_mut!(cookie_cs));

    res = get_cookie(
        substrz(host),
        substrz(path),
        INTERNET_COOKIE_HTTPONLY,
        core::ptr::addr_of_mut!(cookie_set),
    );
    if res != ERROR_SUCCESS {
        LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
        return res;
    }

    if cookie_set.cnt != 0 {
        let mut header: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
        let mut ptr: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        header = malloc(
            core::mem::size_of::<[WCHAR; 8]>()
                + (cookie_set.string_len as usize + 3 as usize)
                    * core::mem::size_of::<WCHAR>(),
        ) as *mut WCHAR;
        ptr = header;
        if !header.is_null() {
            memcpy(
                ptr as *mut core::ffi::c_void,
                core::ptr::addr_of!(cookieW) as *const WCHAR as *const core::ffi::c_void,
                core::mem::size_of::<[WCHAR; 8]>(),
            );
            ptr = ptr.offset(ARRAY_SIZE!(cookieW) as isize);

            cookie_set_to_string(core::ptr::addr_of_mut!(cookie_set), ptr);
            free(cookie_set.cookies as *mut core::ffi::c_void);
            ptr = ptr.offset(cookie_set.string_len as isize);

            *ptr = '\r' as u16 as WCHAR;
            ptr = ptr.offset(1);
            *ptr = '\n' as u16 as WCHAR;
            ptr = ptr.offset(1);
            *ptr = 0;
            ptr = ptr.offset(1);

            *ret = header;
        } else {
            res = ERROR_NOT_ENOUGH_MEMORY;
        }
    } else {
        *ret = core::ptr::null_mut::<WCHAR>();
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
    return res;
}

unsafe extern "C" fn free_cookie_domain_list(list: *mut list) {
    let mut container: *mut cookie_container_t = core::ptr::null_mut::<cookie_container_t>();
    let mut domain: *mut cookie_domain_t = core::ptr::null_mut::<cookie_domain_t>();
    while list_empty(list) == 0 {
        domain = (list_head(list) as *mut u8)
            .offset(-(core::mem::offset_of!(cookie_domain_t, entry) as isize))
            as *mut cookie_domain_t;

        free_cookie_domain_list(&raw mut (*domain).subdomain_list);

        while list_empty(&raw mut (*domain).path_list) == 0 {
            container = (list_head(&raw mut (*domain).path_list) as *mut u8)
                .offset(-(core::mem::offset_of!(cookie_container_t, entry) as isize))
                as *mut cookie_container_t;

            while list_empty(&raw mut (*container).cookie_list) == 0 {
                delete_cookie(
                    (list_head(&raw mut (*container).cookie_list) as *mut u8)
                        .offset(-(core::mem::offset_of!(cookie_t, entry) as isize))
                        as *mut cookie_t,
                );
            }

            free((*container).cookie_url as *mut core::ffi::c_void);
            list_remove(&raw mut (*container).entry);
            free(container as *mut core::ffi::c_void);
        }

        free((*domain).domain as *mut core::ffi::c_void);
        list_remove(&raw mut (*domain).entry);
        free(domain as *mut core::ffi::c_void);
    }
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetCookieExW(
    lpszUrl: LPCWSTR,
    lpszCookieName: LPCWSTR,
    lpCookieData: LPWSTR,
    lpdwSize: LPDWORD,
    flags: DWORD,
    reserved: *mut core::ffi::c_void,
) -> BOOL {
    let mut cookie_set: cookie_set_t = cookie_set_t {
        cookies: core::ptr::null_mut(),
        cnt: 0,
        size: 0,
        string_len: 0,
    };
    let mut host: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut path: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut res: DWORD = 0;
    let mut ret: BOOL = 0;

    TRACE!(
        "(%s, %s, %p, %p, %lx, %p)\n",
        debugstr_w(lpszUrl),
        debugstr_w(lpszCookieName),
        lpCookieData,
        lpdwSize,
        flags,
        reserved
    );

    if flags & !(INTERNET_COOKIE_HTTPONLY as DWORD) != 0 {
        FIXME!("flags 0x%08lx not supported\n", flags);
    }

    if lpszUrl.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }

    ret = cookie_parse_url(lpszUrl, core::ptr::addr_of_mut!(host), core::ptr::addr_of_mut!(path));
    if ret == 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(cookie_cs));

    res = get_cookie(host, path, flags, core::ptr::addr_of_mut!(cookie_set));
    if res != ERROR_SUCCESS as DWORD {
        LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
        SetLastError(res);
        return FALSE as BOOL;
    }

    if cookie_set.cnt != 0 {
        if lpCookieData.is_null()
            || cookie_set.string_len.wrapping_add(1 as DWORD) > *lpdwSize
        {
            *lpdwSize = (cookie_set.string_len.wrapping_add(1 as DWORD) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
            TRACE!("returning %lu\n", *lpdwSize);
            if !lpCookieData.is_null() {
                SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                ret = FALSE as BOOL;
            }
        } else {
            *lpdwSize = cookie_set.string_len.wrapping_add(1 as DWORD);
            cookie_set_to_string(core::ptr::addr_of_mut!(cookie_set), lpCookieData);
            *lpCookieData.offset(cookie_set.string_len as isize) = 0 as WCHAR;
        }
    } else {
        TRACE!(
            "no cookies found for %s\n",
            debugstr_wn(host.str_, host.len as core::ffi::c_int)
        );
        SetLastError(ERROR_NO_MORE_ITEMS as DWORD);
        ret = FALSE as BOOL;
    }

    free(cookie_set.cookies as *mut core::ffi::c_void);
    LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetCookieW(url: *const WCHAR, name: *const WCHAR, data: *mut WCHAR, size: *mut DWORD) -> BOOL {
    return InternetGetCookieExW(url, name, data, size, 0, core::ptr::null_mut());
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetCookieExA(
    mut lpszUrl: LPCSTR,
    mut lpszCookieName: LPCSTR,
    mut lpCookieData: LPSTR,
    mut lpdwSize: LPDWORD,
    mut flags: DWORD,
    mut reserved: *mut ::core::ffi::c_void,
) -> BOOL {
    let mut url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut size: DWORD = 0;
    let mut r: BOOL = 0;
    WINE_TRACE!("(%s %s %p %p(%lu) %lx %p)\n", debugstr_a(lpszUrl as *const ::core::ffi::c_char), debugstr_a(lpszCookieName as *const ::core::ffi::c_char), lpCookieData, lpdwSize, if !lpdwSize.is_null() { *lpdwSize } else { 0 as DWORD }, flags, reserved);
    url = strdupAtoW(lpszUrl as *const ::core::ffi::c_char);
    name = strdupAtoW(lpszCookieName as *const ::core::ffi::c_char);

    r = InternetGetCookieExW(
        url as LPCWSTR,
        name as LPCWSTR,
        core::ptr::null_mut::<WCHAR>(),
        &raw mut len,
        flags,
        reserved,
    );
    if r != 0 {
        let mut szCookieData: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        szCookieData = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if szCookieData.is_null() {
            r = (FALSE as i32);
        } else {
            r = InternetGetCookieExW(
                url as LPCWSTR,
                name as LPCWSTR,
                szCookieData as LPWSTR,
                &raw mut len,
                flags,
                reserved,
            );

            if r != 0 {
                size = WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    szCookieData as LPCWSTR,
                    len as ::core::ffi::c_int,
                    core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                ) as DWORD;
                if !lpCookieData.is_null() {
                    if *lpdwSize >= size {
                        WideCharToMultiByte(
                            CP_ACP as UINT,
                            0 as DWORD,
                            szCookieData as LPCWSTR,
                            len as ::core::ffi::c_int,
                            lpCookieData,
                            *lpdwSize as ::core::ffi::c_int,
                            core::ptr::null::<CHAR>(),
                            core::ptr::null_mut::<BOOL>(),
                        );
                    } else {
                        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
                        r = (FALSE as i32);
                    }
                }
            }

            free(szCookieData as *mut ::core::ffi::c_void);
        }
    }
    *lpdwSize = size;
    free(name as *mut ::core::ffi::c_void);
    free(url as *mut ::core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetCookieA(url: LPCSTR, name: LPCSTR, data: LPSTR, size: LPDWORD) -> BOOL {
    return InternetGetCookieExA(url, name, data, size, 0, core::ptr::null_mut());
}

unsafe extern "C" fn is_domain_legal_for_cookie(
    mut domain: substr_t,
    mut full_domain: substr_t,
) -> BOOL {
    let mut ptr: *const WCHAR = ::core::ptr::null::<WCHAR>();
    if domain.len == 0
        || *domain.str_ == '.' as WCHAR
        || full_domain.len == 0
        || *full_domain.str_ == '.' as WCHAR
    {
        SetLastError(ERROR_INVALID_NAME);
        return (FALSE) as BOOL;
    }
    if domain.len > full_domain.len
        || wmemchr(
            domain.str_ as *const WCHAR,
            '.' as WCHAR,
            domain.len,
        )
        .is_null()
        || wmemchr(
            full_domain.str_ as *const WCHAR,
            '.' as WCHAR,
            full_domain.len,
        )
        .is_null()
    {
        return (FALSE) as BOOL;
    }
    ptr = full_domain
        .str_
        .offset(full_domain.len as isize)
        .offset(-(domain.len as isize));
    if wcsnicmp(
        domain.str_ as *const WCHAR,
        ptr as *const WCHAR,
        domain.len,
    ) != 0
        || (full_domain.len > domain.len
            && *ptr.offset(-(1 as isize)) != '.' as WCHAR)
    {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn IsDomainLegalCookieDomainW(domain: *const WCHAR, full_domain: *const WCHAR) -> BOOL {
    if domain.is_null() || full_domain.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    return is_domain_legal_for_cookie(substrz(domain), substrz(full_domain));
}

unsafe extern "C" fn substr_skip(str: *mut substr_t, len: size_t) {
    ASSERT!((*str).len >= len);
    (*str).str_ = (*str).str_.offset(len as isize);
    (*str).len = (*str).len.wrapping_sub(len);
}
#[no_mangle]
pub unsafe extern "C" fn set_cookie(mut domain: substr_t, mut path: substr_t, mut name: substr_t, mut data: substr_t, mut flags: DWORD) -> DWORD {
    let mut container: *mut cookie_container_t = core::ptr::null_mut();
    let mut thisCookie: *mut cookie_t = core::ptr::null_mut();
    let mut value: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut end_ptr: *const WCHAR = core::ptr::null();
    let mut expiry: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut create: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut expired: BOOL = (FALSE as i32);
    let mut update_persistent: BOOL = (FALSE as i32);
    let mut cookie_flags: DWORD = 0;
    let mut len: DWORD = 0;

    TRACE!(
        "%s %s %s=%s %lx\n",
        debugstr_wn(domain.str_, domain.len as i32),
        debugstr_wn(path.str_, path.len as i32),
        debugstr_wn(name.str_, name.len as i32),
        debugstr_wn(data.str_, data.len as i32),
        flags
    );

    memset(
        core::ptr::addr_of_mut!(expiry) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<FILETIME>() as size_t,
    );
    GetSystemTimeAsFileTime(core::ptr::addr_of_mut!(create));

    /* lots of information can be parsed out of the cookie value */

    end_ptr = wmemchr(data.str_, ';' as WCHAR, data.len) as *const WCHAR;
    if end_ptr.is_null() {
        end_ptr = data.str_.offset(data.len as isize);
    }
    value = substr(
        data.str_,
        end_ptr.offset_from(data.str_) as usize as size_t,
    );
    data.str_ = data.str_.offset(value.len as isize);
    data.len = data.len.wrapping_sub(value.len);

    loop {
        static szDomain: [WCHAR; 7] = [0x0064u16, 0x006F, 0x006D, 0x0061, 0x0069, 0x006E, 0x003D];
        static szPath: [WCHAR; 5] = [0x0070u16, 0x0061, 0x0074, 0x0068, 0x003D];
        static szExpires: [WCHAR; 8] = [0x0065u16, 0x0078, 0x0070, 0x0069, 0x0072, 0x0065, 0x0073, 0x003D];
        static szSecure: [WCHAR; 6] = [0x0073u16, 0x0065, 0x0063, 0x0075, 0x0072, 0x0065];
        static szHttpOnly: [WCHAR; 8] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x006F, 0x006E, 0x006C, 0x0079];
        static szVersion: [WCHAR; 8] = [0x0076u16, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x003D];
        static max_ageW: [WCHAR; 8] = [0x006Du16, 0x0061, 0x0078, 0x002D, 0x0061, 0x0067, 0x0065, 0x003D];

        /* Skip ';' */
        if data.len != 0 {
            substr_skip(core::ptr::addr_of_mut!(data), 1);
        }

        while data.len != 0 && *data.str_ == (' ' as WCHAR) {
            substr_skip(core::ptr::addr_of_mut!(data), 1);
        }

        if data.len == 0 {
            break;
        }

        end_ptr = wmemchr(data.str_, ';' as WCHAR, data.len) as *const WCHAR;
        if end_ptr.is_null() {
            end_ptr = data.str_.offset(data.len as isize);
        }

        len = ARRAY_SIZE!(szDomain) as DWORD;
        if data.len >= len as size_t
            && wcsnicmp(data.str_, szDomain.as_ptr(), len as size_t) == 0
        {
            substr_skip(core::ptr::addr_of_mut!(data), len as size_t);

            if data.len != 0 && *data.str_ == ('.' as WCHAR) {
                substr_skip(core::ptr::addr_of_mut!(data), 1);
            }

            if is_domain_legal_for_cookie(
                substr(
                    data.str_,
                    end_ptr.offset_from(data.str_) as usize as size_t,
                ),
                domain,
            ) == 0
            {
                return COOKIE_STATE_UNKNOWN;
            }
            domain = substr(
                data.str_,
                end_ptr.offset_from(data.str_) as usize as size_t,
            );
            TRACE!(
                "Parsing new domain %s\n",
                debugstr_wn(domain.str_, domain.len as i32)
            );
        } else {
            len = ARRAY_SIZE!(szPath) as DWORD;
            if data.len >= len as size_t
                && wcsnicmp(data.str_, szPath.as_ptr(), len as size_t) == 0
            {
                substr_skip(core::ptr::addr_of_mut!(data), len as size_t);
                path = substr(
                    data.str_,
                    end_ptr.offset_from(data.str_) as usize as size_t,
                );
                TRACE!(
                    "Parsing new path %s\n",
                    debugstr_wn(path.str_, path.len as i32)
                );
            } else {
                len = ARRAY_SIZE!(szExpires) as DWORD;
                if data.len >= len as size_t
                    && wcsnicmp(data.str_, szExpires.as_ptr(), len as size_t) == 0
                {
                    let mut st: SYSTEMTIME = SYSTEMTIME {
                        wYear: 0,
                        wMonth: 0,
                        wDayOfWeek: 0,
                        wDay: 0,
                        wHour: 0,
                        wMinute: 0,
                        wSecond: 0,
                        wMilliseconds: 0,
                    };
                    let mut buf: [WCHAR; 128] =
                        [0; 128];

                    substr_skip(core::ptr::addr_of_mut!(data), len as size_t);

                    if end_ptr > data.str_
                        && ((end_ptr.offset_from(data.str_) as usize)
                            < ((ARRAY_SIZE!(buf) as usize - 1)) as _)
                    {
                        memcpy(
                            core::ptr::addr_of_mut!(buf) as *mut core::ffi::c_void,
                            data.str_ as *const core::ffi::c_void,
                            data.len.wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
                        );
                        buf[data.len as usize] = 0;

                        if InternetTimeToSystemTimeW(
                            data.str_ as LPCWSTR,
                            core::ptr::addr_of_mut!(st),
                            0,
                        ) != 0
                        {
                            SystemTimeToFileTime(
                                core::ptr::addr_of_mut!(st),
                                core::ptr::addr_of_mut!(expiry),
                            );

                            if CompareFileTime(
                                core::ptr::addr_of_mut!(create),
                                core::ptr::addr_of_mut!(expiry),
                            ) > 0
                            {
                                TRACE!("Cookie already expired.\n");
                                expired = (TRUE as i32);
                            }
                        }
                    }
                } else {
                    len = ARRAY_SIZE!(szSecure) as DWORD;
                    if data.len >= len as size_t
                        && wcsnicmp(data.str_, szSecure.as_ptr(), len as size_t)
                            == 0
                    {
                        substr_skip(core::ptr::addr_of_mut!(data), len as size_t);
                        FIXME!("secure not handled\n");
                    } else {
                        len = ARRAY_SIZE!(szHttpOnly) as DWORD;
                        if data.len >= len as size_t
                            && wcsnicmp(
                                data.str_,
                                szHttpOnly.as_ptr(),
                                len as size_t,
                            ) == 0
                        {
                            substr_skip(
                                core::ptr::addr_of_mut!(data),
                                len as size_t,
                            );

                            if (flags & INTERNET_COOKIE_HTTPONLY) == 0 {
                                WARN!(
                                    "HTTP only cookie added without INTERNET_COOKIE_HTTPONLY flag\n"
                                );
                                SetLastError(ERROR_INVALID_OPERATION);
                                return COOKIE_STATE_REJECT;
                            }

                            cookie_flags |= INTERNET_COOKIE_HTTPONLY;
                        } else {
                            len = ARRAY_SIZE!(szVersion) as DWORD;
                            if data.len >= len as size_t
                                && wcsnicmp(
                                    data.str_,
                                    szVersion.as_ptr(),
                                    len as size_t,
                                ) == 0
                            {
                                substr_skip(
                                    core::ptr::addr_of_mut!(data),
                                    len as size_t,
                                );
                                FIXME!(
                                    "version not handled (%s)\n",
                                    debugstr_wn(data.str_, data.len as i32)
                                );
                            } else {
                                len = ARRAY_SIZE!(max_ageW) as DWORD;
                                if data.len >= len as size_t
                                    && wcsnicmp(
                                        data.str_,
                                        max_ageW.as_ptr(),
                                        len as size_t,
                                    ) == 0
                                {
                                    /* Native doesn't support Max-Age attribute. */
                                    WARN!("Max-Age ignored\n");
                                } else if data.len != 0 {
                                    FIXME!(
                                        "Unknown additional option %s\n",
                                        debugstr_wn(data.str_, data.len as i32)
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        substr_skip(
            core::ptr::addr_of_mut!(data),
            end_ptr.offset_from(data.str_) as usize as size_t,
        );
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(cookie_cs));

    load_persistent_cookie(domain, path);

    container = get_cookie_container(domain, path, (expired == 0) as BOOL);
    if container.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
        return COOKIE_STATE_ACCEPT;
    }

    if expiry.dwLowDateTime == 0 && expiry.dwHighDateTime == 0 {
        cookie_flags |= INTERNET_COOKIE_IS_SESSION;
    } else {
        update_persistent = (TRUE as i32);
    }

    thisCookie = find_cookie(container, name);
    if !thisCookie.is_null() {
        if ((*thisCookie).flags & INTERNET_COOKIE_HTTPONLY) != 0
            && (flags & INTERNET_COOKIE_HTTPONLY) == 0
        {
            WARN!("An attempt to override httponly cookie\n");
            SetLastError(ERROR_INVALID_OPERATION);
            LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
            return COOKIE_STATE_REJECT;
        }

        if ((*thisCookie).flags & INTERNET_COOKIE_IS_SESSION) == 0 {
            update_persistent = (TRUE as i32);
        }
        delete_cookie(thisCookie);
    }

    TRACE!(
        "setting cookie %s=%s for domain %s path %s\n",
        debugstr_wn(name.str_, name.len as i32),
        debugstr_wn(value.str_, value.len as i32),
        debugstr_w((*(*container).domain).domain),
        debugstr_wn((*container).path.str_, (*container).path.len as i32)
    );

    if expired == 0 {
        let mut new_cookie: *mut cookie_t = core::ptr::null_mut();

        new_cookie = alloc_cookie(name, value, expiry, create, cookie_flags);
        if new_cookie.is_null() {
            LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
            return COOKIE_STATE_UNKNOWN;
        }

        add_cookie(container, new_cookie);
    }

    if update_persistent == 0 || save_persistent_cookie(container) != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
        return COOKIE_STATE_ACCEPT;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
    return COOKIE_STATE_UNKNOWN;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetCookieExW(lpszUrl: LPCWSTR, lpszCookieName: LPCWSTR, lpCookieData: LPCWSTR, flags: DWORD, reserved: DWORD_PTR) -> DWORD {
    let mut host: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut path: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut name: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut data: substr_t = substr_t {
        str_: core::ptr::null(),
        len: 0,
    };
    let mut ret: BOOL = 0;

    TRACE!("(%s, %s, %s, %lx, %Ix)\n", debugstr_w(lpszUrl), debugstr_w(lpszCookieName), debugstr_w(lpCookieData), flags, reserved);

    if (flags & !(INTERNET_COOKIE_HTTPONLY as DWORD)) != 0 {
        FIXME!("flags %lx not supported\n", flags);
    }

    if lpszUrl.is_null() || lpCookieData.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return COOKIE_STATE_UNKNOWN as DWORD;
    }

    ret = cookie_parse_url(lpszUrl, core::ptr::addr_of_mut!(host), core::ptr::addr_of_mut!(path));
    if ret == 0 || host.len == 0 {
        return COOKIE_STATE_UNKNOWN as DWORD;
    }

    if lpszCookieName.is_null() {
        let mut ptr: LPCWSTR = core::ptr::null();

        // some apps (or is it us??) try to add a cookie with no cookie name, but
        // the cookie data in the form of name[=data].
        ptr = wcschr(lpCookieData, '=' as u16);
        if ptr.is_null() {
            ptr = lpCookieData.offset(lstrlenW(lpCookieData) as isize);
        }

        name = substr(lpCookieData, ptr.offset_from(lpCookieData) as usize);
        data = substrz(if *ptr == '=' as u16 {
            ptr.offset(1 as isize)
        } else {
            ptr
        });
    } else {
        name = substrz(lpszCookieName);
        data = substrz(lpCookieData);
    }

    return set_cookie(host, path, name, data, flags);
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetCookieW(url: LPCWSTR, name: LPCWSTR, data: LPCWSTR) -> BOOL {
    return (InternetSetCookieExW(url, name, data, 0, 0) == COOKIE_STATE_ACCEPT) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetCookieA(
    lpszUrl: LPCSTR,
    lpszCookieName: LPCSTR,
    lpCookieData: LPCSTR,
) -> BOOL {
    let mut data: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut url: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut name: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut r: BOOL = 0;
    WINE_TRACE!("(%s,%s,%s)\n", debugstr_a(lpszUrl as *const ::core::ffi::c_char), debugstr_a(lpszCookieName as *const ::core::ffi::c_char), debugstr_a(lpCookieData as *const ::core::ffi::c_char));
    url = strdupAtoW(lpszUrl as *const ::core::ffi::c_char) as LPWSTR;
    name = strdupAtoW(lpszCookieName as *const ::core::ffi::c_char) as LPWSTR;
    data = strdupAtoW(lpCookieData as *const ::core::ffi::c_char) as LPWSTR;

    r = InternetSetCookieW(
        url as *const WCHAR,
        name as *const WCHAR,
        data as *const WCHAR,
    );

    free(data as *mut ::core::ffi::c_void);
    free(name as *mut ::core::ffi::c_void);
    free(url as *mut ::core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetCookieExA(
    lpszURL: LPCSTR,
    lpszCookieName: LPCSTR,
    lpszCookieData: LPCSTR,
    dwFlags: DWORD,
    dwReserved: DWORD_PTR,
) -> DWORD {
    let mut data: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut name: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut r: DWORD = 0;

    url = strdupAtoW(lpszURL as *const core::ffi::c_char);
    name = strdupAtoW(lpszCookieName as *const core::ffi::c_char);
    data = strdupAtoW(lpszCookieData as *const core::ffi::c_char);

    r = InternetSetCookieExW(
        url as LPCWSTR,
        name as LPCWSTR,
        data as LPCWSTR,
        dwFlags,
        dwReserved,
    );

    free(data as *mut core::ffi::c_void);
    free(name as *mut core::ffi::c_void);
    free(url as *mut core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn InternetClearAllPerSiteCookieDecisions() -> BOOL {
    // FIXME("stub\n");
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetEnumPerSiteCookieDecisionA(
    pszSiteName: LPSTR,
    pcSiteNameSize: *mut ULONG,
    pdwDecision: *mut ULONG,
    dwIndex: ULONG,
) -> BOOL {
    // FIXME("(%s, %p, %p, 0x%08lx) stub\n", debugstr_a(pszSiteName), pcSiteNameSize, pdwDecision, dwIndex);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetEnumPerSiteCookieDecisionW(
    pszSiteName: LPWSTR,
    pcSiteNameSize: *mut ULONG,
    pdwDecision: *mut ULONG,
    dwIndex: ULONG,
) -> BOOL {
    // FIXME("(%s, %p, %p, 0x%08lx) stub\n", debugstr_w(pszSiteName), pcSiteNameSize, pdwDecision, dwIndex);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetPerSiteCookieDecisionA(
    pwchHostName: LPCSTR,
    pResult: *mut ULONG,
) -> BOOL {
    // FIXME("(%s, %p) stub\n", debugstr_a(pwchHostName), pResult);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetPerSiteCookieDecisionW(
    pwchHostName: LPCWSTR,
    pResult: *mut ULONG,
) -> BOOL {
    // FIXME("(%s, %p) stub\n", debugstr_w(pwchHostName), pResult);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetPerSiteCookieDecisionA(
    pchHostName: LPCSTR,
    dwDecision: DWORD,
) -> BOOL {
    // FIXME("(%s, 0x%08lx) stub\n", debugstr_a(pchHostName), dwDecision);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetPerSiteCookieDecisionW(
    pchHostName: LPCWSTR,
    dwDecision: DWORD,
) -> BOOL {
    // FIXME("(%s, 0x%08lx) stub\n", debugstr_w(pchHostName), dwDecision);
    (FALSE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn free_cookie() {
    EnterCriticalSection(core::ptr::addr_of_mut!(cookie_cs));

    free_cookie_domain_list(core::ptr::addr_of_mut!(domain_list));

    LeaveCriticalSection(core::ptr::addr_of_mut!(cookie_cs));
}
