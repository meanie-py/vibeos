use crate::wininet::ftp::FTP_Connect;
use crate::wininet::ftp::FtpOpenFileW;
use crate::wininet::http::HTTP_Connect;
use crate::wininet::http::HttpAddRequestHeadersW;
use crate::wininet::http::HttpOpenRequestW;
use crate::wininet::http::HttpSendRequestW;
use crate::wininet::http::collect_connections;
use crate::wininet::http::free_authorization_cache;
use crate::wininet::cookie::free_cookie;
use crate::wininet::http::get_server;
use crate::wininet::http::server_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_05780F7AC925: [u16; 26] = [
    0x0044u16, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0043, 0x006F, 0x006E,
    0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0053, 0x0065, 0x0074,
    0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_253B3E443F8A: [u16; 12] = [
    0x0043u16, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_31DA8B28DF2D: [u16; 8] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x002F, 0x002F, 0x0000];
pub static RUSTCONV_WSTR_3B0A3B0511C9: [u16; 11] = [
    0x0068u16, 0x0074, 0x0074, 0x0070, 0x005F, 0x0070, 0x0072, 0x006F, 0x0078, 0x0079,
    0x0000,
];
pub static RUSTCONV_WSTR_410447170B9D: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x0053, 0x0065, 0x0072, 0x0076, 0x0065,
    0x0072, 0x0000,
];
pub static RUSTCONV_WSTR_4C440532361C: [u16; 35] = [
    0x0025u16, 0x0073, 0x002C, 0x0020, 0x0025, 0x0030, 0x0032, 0x0064, 0x0020, 0x0025,
    0x0073, 0x0020, 0x0025, 0x0034, 0x0064, 0x0020, 0x0025, 0x0030, 0x0032, 0x0064,
    0x003A, 0x0025, 0x0030, 0x0032, 0x0064, 0x003A, 0x0025, 0x0030, 0x0032, 0x0064,
    0x0020, 0x0047, 0x004D, 0x0054, 0x0000,
];
pub static RUSTCONV_WSTR_56E3FE89A44F: [u16; 14] = [
    0x0041u16, 0x0075, 0x0074, 0x006F, 0x0043, 0x006F, 0x006E, 0x0066, 0x0069, 0x0067,
    0x0055, 0x0052, 0x004C, 0x0000,
];
pub static RUSTCONV_WSTR_7976BA3DA815: [u16; 4] = [0x002Au16, 0x002F, 0x002A, 0x0000];
pub static RUSTCONV_WSTR_8FA1B92E9DF7: [u16; 8] = [0x0025u16, 0x002E, 0x002A, 0x0073, 0x003A, 0x0025, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_AAADA3125C90: [u16; 14] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x004F, 0x0076, 0x0065, 0x0072, 0x0072,
    0x0069, 0x0064, 0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_DBBEC978E067: [u16; 9] = [0x006Eu16, 0x006F, 0x005F, 0x0070, 0x0072, 0x006F, 0x0078, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_F042F776313E: [u16; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003D, 0x0000];
pub static RUSTCONV_WSTR_F614C7CCE53E: [u16; 10] = [0x002Fu16, 0x0077, 0x0070, 0x0061, 0x0064, 0x002E, 0x0064, 0x0061, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_F8C2D7A3C7DD: [u16; 12] = [
    0x0050u16, 0x0072, 0x006F, 0x0078, 0x0079, 0x0045, 0x006E, 0x0061, 0x0062, 0x006C,
    0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_08784EFC934C: [u16; 5] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x0000];
pub static RUSTCONV_C2R_WSTR_15677A2D9CF1: [u16; 11] = [
    0x006Au16, 0x0061, 0x0076, 0x0061, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_176E271A7FD6: [u16; 7] = [0x0067u16, 0x006F, 0x0070, 0x0068, 0x0065, 0x0072, 0x0000];
pub static RUSTCONV_C2R_WSTR_20103108DD5F: [u16; 5] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_26425124C0A2: [u16; 4] = [0x0066u16, 0x0074, 0x0070, 0x0000];
pub static RUSTCONV_C2R_WSTR_30BB5EBB78EA: [u16; 6] = [0x0073u16, 0x006F, 0x0063, 0x006B, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_3FBC2EDFF3D6: [u16; 9] = [0x0076u16, 0x0062, 0x0073, 0x0063, 0x0072, 0x0069, 0x0070, 0x0074, 0x0000];
pub static RUSTCONV_C2R_WSTR_99D75F5CD82B: [u16; 4] = [0x0072u16, 0x0065, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_BB72A443F6BC: [u16; 5] = [0x006Eu16, 0x0065, 0x0077, 0x0073, 0x0000];
pub static RUSTCONV_C2R_WSTR_D60447F3985A: [u16; 7] = [0x006Du16, 0x0061, 0x0069, 0x006C, 0x0074, 0x006F, 0x0000];
pub static RUSTCONV_C2R_WSTR_DB80AA3EDF6F: [u16; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x0000];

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

static mut g_dwTlsErrIndex: DWORD = TLS_OUT_OF_INDEXES;

#[no_mangle]
pub static mut WININET_hModule: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut WININET_cs_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut WININET_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut WININET_cs_debug.ProcessLocksList,
            Blink: &raw mut WININET_cs_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut WININET_cs: CRITICAL_SECTION =
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const WININET_cs_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    };

static mut handle_table: *mut *mut object_header_t =
    ::core::ptr::null::<*mut object_header_t>() as *mut *mut object_header_t;

static mut next_handle: UINT_PTR = 0;

static mut handle_table_size: UINT_PTR = 0;

static mut max_conns: ULONG = 2 as ULONG;

static mut max_1_0_conns: ULONG = 4 as ULONG;

static mut connect_timeout: ULONG = 60000 as ULONG;

static mut send_timeout: ULONG = 60000 as ULONG;

static mut receive_timeout: ULONG = 60000 as ULONG;

static mut data_send_timeout: ULONG = 60000 as ULONG;

static mut data_receive_timeout: ULONG = 60000 as ULONG;

static mut szInternetSettings: [WCHAR; 60] = unsafe {
    ::core::mem::transmute::<
        [u8; 120],
        [WCHAR; 60],
    >(
        *b"S\0o\0f\0t\0w\0a\0r\0e\0\\\0M\0i\0c\0r\0o\0s\0o\0f\0t\0\\\0W\0i\0n\0d\0o\0w\0s\0\\\0C\0u\0r\0r\0e\0n\0t\0V\0e\0r\0s\0i\0o\0n\0\\\0I\0n\0t\0e\0r\0n\0e\0t\0 \0S\0e\0t\0t\0i\0n\0g\0s\0\0\0",
    )
};

static mut global_proxy: proxyinfo_t = proxyinfo_t {
    flags: 0,
    proxy: ::core::ptr::null_mut::<WCHAR>(),
    proxyBypass: ::core::ptr::null_mut::<WCHAR>(),
    proxyUsername: ::core::ptr::null_mut::<WCHAR>(),
    proxyPassword: ::core::ptr::null_mut::<WCHAR>(),
    autoconf_url: ::core::ptr::null_mut::<WCHAR>(),
};

static mut APPINFOVtbl: object_vtbl_t =
    object_vtbl_t {
        Destroy: Some(APPINFO_Destroy as unsafe extern "C" fn(*mut object_header_t) -> ()),
        CloseConnection: None,
        QueryOption: Some(
            APPINFO_QueryOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    *mut DWORD,
                    BOOL,
                ) -> DWORD,
        ),
        SetOption: Some(
            APPINFO_SetOption
                as unsafe extern "C" fn(
                    *mut object_header_t,
                    DWORD,
                    *mut ::core::ffi::c_void,
                    DWORD,
                ) -> DWORD,
        ),
        SetFilePointer: None,
        ReadFile: None,
        WriteFile: None,
        QueryDataAvailable: None,
        FindNextFileW: None,
        LockRequestFile: None,
    };

static mut url_schemes: [*const WCHAR; 11] =
    [
        RUSTCONV_C2R_WSTR_26425124C0A2.as_ptr(),
        RUSTCONV_C2R_WSTR_176E271A7FD6.as_ptr(),
        RUSTCONV_C2R_WSTR_20103108DD5F.as_ptr(),
        RUSTCONV_C2R_WSTR_DB80AA3EDF6F.as_ptr(),
        RUSTCONV_C2R_WSTR_08784EFC934C.as_ptr(),
        RUSTCONV_C2R_WSTR_BB72A443F6BC.as_ptr(),
        RUSTCONV_C2R_WSTR_D60447F3985A.as_ptr(),
        RUSTCONV_C2R_WSTR_30BB5EBB78EA.as_ptr(),
        RUSTCONV_C2R_WSTR_15677A2D9CF1.as_ptr(),
        RUSTCONV_C2R_WSTR_3FBC2EDFF3D6.as_ptr(),
        RUSTCONV_C2R_WSTR_99D75F5CD82B.as_ptr(),
    ];

static mut WININET_wkday: [[WCHAR; 4]; 7] = unsafe {
    [
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"S\0u\0n\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"M\0o\0n\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"T\0u\0e\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"W\0e\0d\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"T\0h\0u\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"F\0r\0i\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"S\0a\0t\0\0\0"),
    ]
};

static mut WININET_month: [[WCHAR; 4]; 12] = unsafe {
    [
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"J\0a\0n\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"F\0e\0b\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"M\0a\0r\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"A\0p\0r\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"M\0a\0y\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"J\0u\0n\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"J\0u\0l\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"A\0u\0g\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"S\0e\0p\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"O\0c\0t\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"N\0o\0v\0\0\0"),
        ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"D\0e\0c\0\0\0"),
    ]
};

static mut zone_preference: DWORD = 3 as DWORD;

#[repr(C)]
pub struct WITHREADERROR {
    pub dwError: DWORD,
    pub response: [CHAR; MAX_REPLY_LEN as usize],
}
pub type LPWITHREADERROR = *mut WITHREADERROR;

// WINE_DEFAULT_DEBUG_CHANNEL(wininet): debug channel handled by the crate's debug macros

#[repr(C)]
pub struct proxyinfo_t {
    pub flags: DWORD,
    pub proxy: LPWSTR,
    pub proxyBypass: LPWSTR,
    pub proxyUsername: LPWSTR,
    pub proxyPassword: LPWSTR,
    pub autoconf_url: LPWSTR,
}

pub const CONNECTION_SETTINGS_VERSION: u32 = 0x46;

#[repr(C)]
pub struct connection_settings {
    pub version: DWORD,
    pub id: DWORD,
    pub flags: DWORD,
    pub data: [BYTE; 1],
    /* DWORD proxy_server_len; */
    /* UTF8 proxy_server[proxy_server_len]; */
    /* DWORD bypass_list_len; */
    /* UTF8 bypass_list[bypass_list_len]; */
    /* DWORD configuration_script_len; */
    /* UTF8 configuration_script[configuration_script_len]; */
    /* DWORD unk[8]; set to 0 */
}

#[repr(C)]
pub struct open_url_task_t {
    pub hdr: task_header_t,
    pub url: *mut WCHAR,
    pub headers: *mut WCHAR,
    pub headers_len: DWORD,
    pub flags: DWORD,
    pub context: DWORD_PTR,
}

pub const MAX_WORD_DIGITS: i32 = 5;

#[no_mangle]
pub unsafe extern "C" fn alloc_object(
    parent: *mut object_header_t,
    vtbl: *const object_vtbl_t,
    size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut handle: UINT_PTR = 0;
    let mut num: UINT_PTR;
    let mut ret: *mut object_header_t;
    let mut p: *mut *mut object_header_t;
    let mut res: BOOL = (TRUE as i32);

    ret = calloc((1 as size_t) as _, (size) as _) as *mut object_header_t;
    if ret.is_null() {
        return core::ptr::null_mut();
    }

    list_init(core::ptr::addr_of_mut!((*ret).children));

    EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));

    if handle_table_size == 0 {
        num = 16;
        let _ = 0;
        p = calloc(
            (num as size_t) as _,
            (core::mem::size_of::<*mut object_header_t>() as size_t) as _,
        ) as *mut *mut object_header_t;
        if !p.is_null() {
            handle_table = p;
            handle_table_size = num;
            next_handle = 1;
        } else {
            res = (FALSE as i32);
        }
    } else if next_handle == handle_table_size {
        num = handle_table_size.wrapping_mul(2);
        let _ = 0;
        p = realloc(
            handle_table as *mut ::core::ffi::c_void,
            (core::mem::size_of::<*mut object_header_t>() as size_t).wrapping_mul(num as size_t),
        ) as *mut *mut object_header_t;
        if !p.is_null() {
            memset(
                p.offset(handle_table_size as isize) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (core::mem::size_of::<*mut object_header_t>() as size_t)
                    .wrapping_mul(handle_table_size as size_t),
            );
            handle_table = p;
            handle_table_size = num;
        } else {
            res = (FALSE as i32);
        }
    }

    if res != 0 {
        handle = next_handle;
        if !(*handle_table.offset(handle as isize)).is_null() {
            ERR!("handle isn't free but should be\n");
        }
        let fresh = handle_table.offset(handle as isize);
        *fresh = ret;
        (*ret).valid_handle = (TRUE as i32);

        while next_handle < handle_table_size
            && !(*handle_table.offset(next_handle as isize)).is_null()
        {
            next_handle = next_handle.wrapping_add(1);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));

    if res == 0 {
        free(ret as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    }

    (*ret).vtbl = vtbl;
    (*ret).refs = 1;
    (*ret).hInternet = handle as HINTERNET;

    if !parent.is_null() {
        (*ret).lpfnStatusCB = (*parent).lpfnStatusCB;
        (*ret).dwInternalFlags = (*parent).dwInternalFlags & INET_CALLBACKW;
        (*ret).connect_timeout = (*parent).connect_timeout;
        (*ret).send_timeout = (*parent).send_timeout;
        (*ret).receive_timeout = (*parent).receive_timeout;
        (*ret).data_send_timeout = (*parent).data_send_timeout;
        (*ret).data_receive_timeout = (*parent).data_receive_timeout;
    } else {
        (*ret).connect_timeout = connect_timeout;
        (*ret).send_timeout = send_timeout;
        (*ret).receive_timeout = receive_timeout;
        (*ret).data_send_timeout = data_send_timeout;
        (*ret).data_receive_timeout = data_receive_timeout;
    }

    return ret as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn WININET_AddRef(info: *mut object_header_t) -> *mut object_header_t {
    let refs: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*info).refs) as *mut core::ffi::c_long) as ULONG;
    let _ = refs;
    return info;
}

#[no_mangle]
pub unsafe extern "C" fn get_handle_object(hinternet: HINTERNET) -> *mut object_header_t {
    let mut info: *mut object_header_t = core::ptr::null_mut::<object_header_t>();
    let mut handle: UINT_PTR = hinternet as UINT_PTR;

    EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));

    if handle > (0 as UINT_PTR)
        && handle < handle_table_size
        && !(*handle_table.offset(handle as isize)).is_null()
        && (**handle_table.offset(handle as isize)).valid_handle != 0
    {
        info = WININET_AddRef(*handle_table.offset(handle as isize));
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));

    WINE_TRACE!("handle %Id -> %p\n", handle, info);

    return info;
}

unsafe extern "C" fn invalidate_handle(info: *mut object_header_t) {
    let mut child: *mut object_header_t = core::ptr::null_mut();
    let mut next: *mut object_header_t = core::ptr::null_mut();

    if (*info).valid_handle == 0 {
        return;
    }
    (*info).valid_handle = (FALSE as i32);

    /* Free all children as native does */
    child = ((*info).children.next as *mut u8)
        .sub(core::mem::offset_of!(object_header_t, entry)) as *mut object_header_t;
    next = ((*child).entry.next as *mut u8)
        .sub(core::mem::offset_of!(object_header_t, entry)) as *mut object_header_t;
    while core::ptr::addr_of_mut!((*child).entry) != core::ptr::addr_of_mut!((*info).children) {
        {
            TRACE!(
                "invalidating child handle %p for parent %p\n",
                (*child).hInternet,
                info
            );
        }
        invalidate_handle(child);
        child = next;
        next = ((*child).entry.next as *mut u8)
            .sub(core::mem::offset_of!(object_header_t, entry)) as *mut object_header_t;
    }

    WININET_Release(info);
}
#[no_mangle]
pub unsafe extern "C" fn WININET_Release(mut info: *mut object_header_t) -> BOOL {
    let mut refs: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*info).refs) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("object %p refcount = %ld\n", info, refs);
    if refs == 0 {
        invalidate_handle(info);
        if (*(*info).vtbl).CloseConnection.is_some() {
            WINE_TRACE!("closing connection %p\n", info);
            (*(*info).vtbl)
                .CloseConnection
                .unwrap_unchecked()(info);
        }
        if ((*info).htype as ::core::ffi::c_uint
            != WH_HHTTPSESSION as ::core::ffi::c_uint
            && (*info).htype as ::core::ffi::c_uint
                != WH_HFTPSESSION as ::core::ffi::c_uint)
            || (*info).dwInternalFlags & INET_OPENURL as DWORD == 0
        {
            INTERNET_SendCallback(
                info,
                (*info).dwContext,
                INTERNET_STATUS_HANDLE_CLOSING as DWORD,
                core::ptr::addr_of_mut!((*info).hInternet) as LPVOID,
                core::mem::size_of::<HINTERNET>() as DWORD,
            );
        }
        if (*info).htype as ::core::ffi::c_uint
            != WH_HINIT as ::core::ffi::c_uint
        {
            list_remove(core::ptr::addr_of_mut!((*info).entry));
        }
        (*(*info).vtbl).Destroy.unwrap_unchecked()(info);

        if !(*info).hInternet.is_null() {
            let mut handle: UINT_PTR = (*info).hInternet as UINT_PTR;

            EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));

            *handle_table.offset(handle as isize) = core::ptr::null_mut::<object_header_t>();
            if next_handle > handle {
                next_handle = handle;
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
        }

        free(info as *mut ::core::ffi::c_void);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, fdwReason: DWORD, lpvReserved: LPVOID) -> BOOL {
    if fdwReason == DLL_PROCESS_ATTACH {
        g_dwTlsErrIndex = TlsAlloc();

        if g_dwTlsErrIndex == TLS_OUT_OF_INDEXES {
            /* Returning FALSE here aborts the whole process with
             * STATUS_DLL_INIT_FAILED, and rpcrt4 imports us, so that means
             * EVERY app. Say why. */
            ERR!("TlsAlloc failed -> DllMain returns FALSE (process will die with STATUS_DLL_INIT_FAILED)\n");
            return (FALSE) as BOOL;
        }

        if ((init_urlcache()) == 0) {
            ERR!("init_urlcache failed -> DllMain returns FALSE (process will die with STATUS_DLL_INIT_FAILED)\n");
            TlsFree(g_dwTlsErrIndex);
            return (FALSE) as BOOL;
        }

        WININET_hModule = hinstDLL;
    } else if fdwReason == DLL_THREAD_ATTACH {
        /* break */
    } else if fdwReason == DLL_THREAD_DETACH {
        if g_dwTlsErrIndex != TLS_OUT_OF_INDEXES {
            free(TlsGetValue(g_dwTlsErrIndex));
        }
    } else if fdwReason == DLL_PROCESS_DETACH {
        if !lpvReserved.is_null() {
            /* break */
        } else {
            collect_connections(COLLECT_CLEANUP);
            NETCON_unload();
            free_urlcache();
            free_cookie();

            if g_dwTlsErrIndex != TLS_OUT_OF_INDEXES {
                free(TlsGetValue(g_dwTlsErrIndex));
                TlsFree(g_dwTlsErrIndex);
            }
        }
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DllInstall(bInstall: BOOL, cmdline: LPCWSTR) -> HRESULT {
    // FIXME("(%x %s): stub\n", bInstall, debugstr_w(cmdline));
    S_OK
}

unsafe extern "C" fn connection_settings_write(
    settings: *mut connection_settings,
    pos: *mut DWORD,
    size: DWORD,
    str: *const WCHAR,
) {
    let mut len: ::core::ffi::c_int = 0;

    if !str.is_null() {
        len = wcslen(str as *const wchar_t) as ::core::ffi::c_int;
        len = WideCharToMultiByte(
            CP_UTF8 as UINT,
            0 as DWORD,
            str as LPCWSTR,
            len,
            if !settings.is_null() {
                (core::ptr::addr_of_mut!((*settings).data) as *mut BYTE as *mut ::core::ffi::c_char)
                    .offset(*pos as isize)
                    .add(::core::mem::size_of::<::core::ffi::c_int>())
                    as *mut CHAR
            } else {
                core::ptr::null_mut::<CHAR>()
            },
            if !settings.is_null() {
                ((size.wrapping_sub(*pos) as usize)
                    .wrapping_sub(::core::mem::size_of::<::core::ffi::c_int>()))
                    as ::core::ffi::c_int
            } else {
                0
            },
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    if !settings.is_null() {
        memcpy(
            (core::ptr::addr_of_mut!((*settings).data) as *mut BYTE).offset(*pos as isize)
                as *mut ::core::ffi::c_void,
            core::ptr::addr_of!(len) as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        );
    }
    *pos = (*pos as usize)
        .wrapping_add(::core::mem::size_of::<::core::ffi::c_int>())
        .wrapping_add(len as usize) as DWORD;
}

unsafe extern "C" fn save_connection_settings(mut key: HKEY, mut connection: *const WCHAR, mut lpwpi: *mut proxyinfo_t) -> LONG {
    let mut settings: *mut connection_settings = core::ptr::null_mut::<connection_settings>();
    let mut size: DWORD = 0 as DWORD;
    let mut pos: DWORD = 0 as DWORD;
    let mut ret: LONG = 0;

    connection_settings_write(
        core::ptr::null_mut::<connection_settings>(),
        core::ptr::addr_of_mut!(size),
        0 as DWORD,
        (*lpwpi).proxy as *const WCHAR,
    );
    connection_settings_write(
        core::ptr::null_mut::<connection_settings>(),
        core::ptr::addr_of_mut!(size),
        0 as DWORD,
        (*lpwpi).proxyBypass as *const WCHAR,
    );
    connection_settings_write(
        core::ptr::null_mut::<connection_settings>(),
        core::ptr::addr_of_mut!(size),
        0 as DWORD,
        (*lpwpi).autoconf_url as *const WCHAR,
    );
    size = size.wrapping_add(
        (core::mem::size_of::<DWORD>() as DWORD).wrapping_mul(10 as DWORD),
    );

    settings = calloc(
        (1 as size_t) as _,
        ((core::mem::offset_of!(connection_settings, data) + size as usize) as size_t) as _,
    ) as *mut connection_settings;
    if settings.is_null() {
        return ERROR_OUTOFMEMORY as LONG;
    }

    (*settings).version = CONNECTION_SETTINGS_VERSION as DWORD;
    (*settings).flags = (*lpwpi).flags;
    connection_settings_write(
        settings,
        core::ptr::addr_of_mut!(pos),
        size,
        (*lpwpi).proxy as *const WCHAR,
    );
    connection_settings_write(
        settings,
        core::ptr::addr_of_mut!(pos),
        size,
        (*lpwpi).proxyBypass as *const WCHAR,
    );
    connection_settings_write(
        settings,
        core::ptr::addr_of_mut!(pos),
        size,
        (*lpwpi).autoconf_url as *const WCHAR,
    );

    ret = RegSetValueExW(
        key,
        connection as LPCWSTR,
        0 as DWORD,
        REG_BINARY as DWORD,
        settings as *mut BYTE,
        (core::mem::offset_of!(connection_settings, data) + size as usize) as DWORD,
    ) as LONG;
    free(settings as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn INTERNET_SaveProxySettings(lpwpi: *mut proxyinfo_t) -> LONG {
    let mut key: HKEY = core::ptr::null_mut();
    let mut con: HKEY = core::ptr::null_mut();
    let mut val: DWORD = 0;
    let mut ret: LONG;

    ret = RegOpenKeyW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(szInternetSettings) as LPCWSTR,
        core::ptr::addr_of_mut!(key),
    );
    if ret != 0 {
        return ret;
    }

    ret = RegCreateKeyExW(
        key,
        RUSTCONV_WSTR_253B3E443F8A.as_ptr(),
        (0 as DWORD),
        core::ptr::null_mut(),
        (0 as DWORD),
        (KEY_WRITE as DWORD),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(con),
        core::ptr::null_mut(),
    );
    if ret != 0 {
        RegCloseKey(key);
        return ret;
    }
    ret = save_connection_settings(con, RUSTCONV_WSTR_05780F7AC925.as_ptr(), lpwpi);
    RegCloseKey(con);
    if ret != 0 {
        RegCloseKey(key);
        return ret;
    }

    val = ((((*lpwpi).flags & (PROXY_TYPE_PROXY as DWORD)) != 0) as ::core::ffi::c_int) as DWORD;
    ret = RegSetValueExW(
        key,
        RUSTCONV_WSTR_F8C2D7A3C7DD.as_ptr(),
        (0 as DWORD),
        (REG_DWORD as DWORD),
        core::ptr::addr_of_mut!(val) as *mut BYTE,
        core::mem::size_of::<DWORD>() as DWORD,
    );
    if ret != 0 {
        RegCloseKey(key);
        return ret;
    }

    if !(*lpwpi).proxy.is_null() {
        ret = RegSetValueExW(
            key,
            RUSTCONV_WSTR_410447170B9D.as_ptr(),
            (0 as DWORD),
            (REG_SZ as DWORD),
            (*lpwpi).proxy as *mut BYTE,
            ((core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                (lstrlenW((*lpwpi).proxy as LPCWSTR)
                    + (1 as ::core::ffi::c_int)) as usize,
            )) as DWORD,
        );
        if ret != 0 {
            RegCloseKey(key);
            return ret;
        }
    } else {
        ret = RegDeleteValueW(key, RUSTCONV_WSTR_410447170B9D.as_ptr());
        if ret != 0 && ret != (ERROR_FILE_NOT_FOUND as LONG) {
            RegCloseKey(key);
            return ret;
        }
    }

    if !(*lpwpi).proxyBypass.is_null() {
        ret = RegSetValueExW(
            key,
            RUSTCONV_WSTR_AAADA3125C90.as_ptr(),
            (0 as DWORD),
            (REG_SZ as DWORD),
            (*lpwpi).proxyBypass as *mut BYTE,
            ((core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                (lstrlenW((*lpwpi).proxyBypass as LPCWSTR)
                    + (1 as ::core::ffi::c_int)) as usize,
            )) as DWORD,
        );
        if ret != 0 {
            RegCloseKey(key);
            return ret;
        }
    } else {
        ret = RegDeleteValueW(key, RUSTCONV_WSTR_AAADA3125C90.as_ptr());
        if ret != 0 && ret != (ERROR_FILE_NOT_FOUND as LONG) {
            RegCloseKey(key);
            return ret;
        }
    }

    if !(*lpwpi).autoconf_url.is_null()
        && ((*lpwpi).flags & (PROXY_TYPE_AUTO_PROXY_URL as DWORD)) != 0
    {
        ret = RegSetValueExW(
            key,
            RUSTCONV_WSTR_56E3FE89A44F.as_ptr(),
            (0 as DWORD),
            (REG_SZ as DWORD),
            (*lpwpi).autoconf_url as *mut BYTE,
            ((core::mem::size_of::<WCHAR>() as usize).wrapping_mul(
                (lstrlenW((*lpwpi).autoconf_url as LPCWSTR)
                    + (1 as ::core::ffi::c_int)) as usize,
            )) as DWORD,
        );
        if ret != 0 {
            RegCloseKey(key);
            return ret;
        }
    } else {
        ret = RegDeleteValueW(key, RUSTCONV_WSTR_56E3FE89A44F.as_ptr());
        if ret != 0 && ret != (ERROR_FILE_NOT_FOUND as LONG) {
            RegCloseKey(key);
            return ret;
        }
    }

    RegCloseKey(key);
    return ERROR_SUCCESS as LONG;
}
#[no_mangle]
pub unsafe extern "C" fn INTERNET_FindProxyForProtocol(
    mut szProxy: LPCWSTR,
    mut proto: LPCWSTR,
) -> *mut WCHAR {
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ptr: *const WCHAR = ::core::ptr::null::<WCHAR>();
    WINE_TRACE!("(%s, %s)\n", debugstr_w(szProxy as *const WCHAR), debugstr_w(proto as *const WCHAR));
    ptr = szProxy as *const WCHAR;
    while !ptr.is_null() && *ptr as ::core::ffi::c_int != 0 {
        let mut end: LPCWSTR = ::core::ptr::null::<WCHAR>();
        let mut equal: LPCWSTR = ::core::ptr::null::<WCHAR>();
        end = wcschr(ptr as *const wchar_t, ' ' as i32 as wchar_t) as LPCWSTR;
        if end.is_null() {
            end = ptr.offset(lstrlenW(ptr as LPCWSTR) as isize) as LPCWSTR;
        }
        equal = wcschr(ptr as *const wchar_t, '=' as i32 as wchar_t) as LPCWSTR;
        if !equal.is_null()
            && equal < end
            && equal.offset_from(ptr) as ::core::ffi::c_longlong
                == lstrlenW(proto) as ::core::ffi::c_longlong
            && wcsnicmp(
                proto as *const wchar_t,
                ptr as *const wchar_t,
                lstrlenW(proto) as size_t,
            ) == 0
        {
            ret = strndupW(
                equal.offset(1 as isize),
                (end.offset_from(equal) as ::core::ffi::c_longlong
                    - 1 as ::core::ffi::c_longlong) as UINT,
            );
            WINE_TRACE!("found proxy for %s: %s\n", debugstr_w(proto as *const WCHAR), debugstr_w(ret));
            return ret;
        }
        if *end as ::core::ffi::c_int == ' ' as i32 {
            ptr = end.offset(1 as isize) as *const WCHAR;
        } else {
            ptr = end as *const WCHAR;
        }
    }
    ptr = szProxy as *const WCHAR;
    while !ptr.is_null() && *ptr as ::core::ffi::c_int != 0 {
        let mut end_0: LPCWSTR = ::core::ptr::null::<WCHAR>();
        end_0 = wcschr(ptr as *const wchar_t, ' ' as i32 as wchar_t) as LPCWSTR;
        if end_0.is_null() {
            end_0 = ptr.offset(lstrlenW(ptr as LPCWSTR) as isize) as LPCWSTR;
        }
        if wcschr(ptr as *const wchar_t, '=' as i32 as wchar_t).is_null() {
            ret = strndupW(
                ptr,
                end_0.offset_from(ptr) as ::core::ffi::c_longlong as UINT,
            );
            WINE_TRACE!("found proxy for %s: %s\n", debugstr_w(proto as *const WCHAR), debugstr_w(ret));
            return ret;
        }
        if *end_0 as ::core::ffi::c_int == ' ' as i32 {
            ptr = end_0.offset(1 as isize) as *const WCHAR;
        } else {
            ptr = end_0 as *const WCHAR;
        }
    }
    return ::core::ptr::null_mut::<WCHAR>();
}

#[no_mangle]
pub unsafe extern "system" fn InternetInitializeAutoProxyDll(dwReserved: DWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DetectAutoProxyUrl(lpszAutoProxyUrl: LPSTR, dwAutoProxyUrlLength: DWORD, dwDetectFlags: DWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn FreeProxyInfo(lpwpi: *mut proxyinfo_t) {
    free((*lpwpi).proxy as *mut core::ffi::c_void);
    free((*lpwpi).proxyBypass as *mut core::ffi::c_void);
    free((*lpwpi).proxyUsername as *mut core::ffi::c_void);
    free((*lpwpi).proxyPassword as *mut core::ffi::c_void);
    free((*lpwpi).autoconf_url as *mut core::ffi::c_void);
}

unsafe extern "C" fn free_global_proxy() {
    EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
    FreeProxyInfo(core::ptr::addr_of_mut!(global_proxy));
    memset(
        core::ptr::addr_of_mut!(global_proxy) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<proxyinfo_t>(),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
}

unsafe extern "C" fn parse_proxy_url(mut info: *mut proxyinfo_t, mut url: *const WCHAR) -> BOOL {
    let mut uc: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: ::core::mem::size_of::<URL_COMPONENTSW>() as DWORD,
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
    uc.dwHostNameLength = 1 as DWORD;
    uc.dwUserNameLength = 1 as DWORD;
    uc.dwPasswordLength = 1 as DWORD;

    if InternetCrackUrlW(url, 0 as DWORD, 0 as DWORD, core::ptr::addr_of_mut!(uc)) == 0 {
        return (FALSE) as BOOL;
    }
    if uc.dwHostNameLength == 0 {
        (*info).proxy = wcsdup(url) as LPWSTR;
        if (*info).proxy.is_null() {
            return (FALSE) as BOOL;
        }
        (*info).proxyUsername = ::core::ptr::null_mut::<WCHAR>();
        (*info).proxyPassword = ::core::ptr::null_mut::<WCHAR>();
        return (TRUE) as BOOL;
    }
    (*info).proxy = malloc(
        (uc.dwHostNameLength.wrapping_add(12 as DWORD) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if (*info).proxy.is_null() {
        return (FALSE) as BOOL;
    }
    _snwprintf(
        (*info).proxy as *mut wchar_t,
        uc.dwHostNameLength.wrapping_add(12 as DWORD) as size_t,
        RUSTCONV_WSTR_8FA1B92E9DF7.as_ptr(),
        uc.dwHostNameLength,
        uc.lpszHostName,
        uc.nPort as ::core::ffi::c_int,
    );

    if uc.dwUserNameLength == 0 {
        (*info).proxyUsername = ::core::ptr::null_mut::<WCHAR>();
    } else {
        (*info).proxyUsername =
            strndupW(uc.lpszUserName as *const WCHAR, uc.dwUserNameLength as UINT) as LPWSTR;
        if (*info).proxyUsername.is_null() {
            free((*info).proxy as *mut ::core::ffi::c_void);
            return (FALSE) as BOOL;
        }
    }
    if uc.dwPasswordLength == 0 {
        (*info).proxyPassword = ::core::ptr::null_mut::<WCHAR>();
    } else {
        (*info).proxyPassword =
            strndupW(uc.lpszPassword as *const WCHAR, uc.dwPasswordLength as UINT) as LPWSTR;
        if (*info).proxyPassword.is_null() {
            free((*info).proxyUsername as *mut ::core::ffi::c_void);
            free((*info).proxy as *mut ::core::ffi::c_void);
            return (FALSE) as BOOL;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_http_proxy(proxy: *const WCHAR) -> *mut WCHAR {
    let mut p: *const WCHAR;
    let mut end: *const WCHAR;
    let mut ret: *mut WCHAR;
    p = wcsstr(proxy, RUSTCONV_WSTR_F042F776313E.as_ptr()) as *const WCHAR;
    if !p.is_null() {
        p = p.offset(5 as isize);
    } else {
        p = proxy;
    }
    end = wcschr(p, ';' as u16) as *const WCHAR;
    if end.is_null() {
        end = p.offset(wcslen(p) as isize);
    }
    ret = malloc(
        ((end.offset_from(p) + 1 as isize) as usize)
            * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    memcpy(
        ret as *mut core::ffi::c_void,
        p as *const core::ffi::c_void,
        (end.offset_from(p) as usize) * core::mem::size_of::<WCHAR>(),
    );
    *ret.offset(end.offset_from(p) as isize) = 0 as WCHAR;
    return ret;
}

unsafe extern "C" fn connection_settings_read(settings: *const connection_settings, pos: *mut DWORD, size: DWORD, str: *mut *mut WCHAR) -> LONG {
    let mut len: ::core::ffi::c_int = 0;
    let mut wlen: ::core::ffi::c_int = 0;
    *str = ::core::ptr::null_mut::<WCHAR>();
    if (*pos as usize).wrapping_add(::core::mem::size_of::<::core::ffi::c_int>() as usize) >= size as usize {
        return ERROR_SUCCESS as LONG;
    }
    memcpy(
        core::ptr::addr_of_mut!(len) as *mut ::core::ffi::c_void,
        (core::ptr::addr_of!((*settings).data) as *const BYTE).offset(*pos as isize) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    *pos = (*pos as ::core::ffi::c_ulonglong).wrapping_add(
        ::core::mem::size_of::<::core::ffi::c_int>() as usize as ::core::ffi::c_ulonglong,
    ) as DWORD as DWORD;
    if (*pos).wrapping_add(len as DWORD) >= size {
        *pos = size;
        return ERROR_SUCCESS as LONG;
    }
    wlen = MultiByteToWideChar(
        CP_UTF8 as UINT,
        0 as DWORD,
        (core::ptr::addr_of!((*settings).data) as *const BYTE as *const ::core::ffi::c_char).offset(*pos as isize),
        len,
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    if wlen != 0 {
        *str = malloc(
            ((wlen + 1 as ::core::ffi::c_int) as size_t)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if (*str).is_null() {
            *pos = size;
            return ERROR_OUTOFMEMORY as LONG;
        }
        MultiByteToWideChar(
            CP_UTF8 as UINT,
            0 as DWORD,
            (core::ptr::addr_of!((*settings).data) as *const BYTE as *const ::core::ffi::c_char).offset(*pos as isize),
            len,
            *str,
            wlen,
        );
        *(*str).offset(wlen as isize) = 0 as WCHAR;
        *pos = (*pos).wrapping_add(len as DWORD);
    }
    return ERROR_SUCCESS as LONG;
}

unsafe extern "C" fn load_connection_settings(key: HKEY, connection: LPCWSTR, lpwpi: *mut proxyinfo_t) -> LONG {
    let mut settings: *mut connection_settings = core::ptr::null_mut();
    let mut type_: DWORD = 0;
    let mut pos: DWORD = 0;
    let mut size: DWORD = 0 as DWORD;
    let mut res: LONG;
    loop {
        res = RegQueryValueExW(
            key,
            connection,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            settings as LPBYTE,
            core::ptr::addr_of_mut!(size),
        ) as LONG;
        if !(res == ERROR_MORE_DATA as LONG || (res == 0 && settings.is_null())) {
            break;
        }
        let new_settings: *mut connection_settings =
            realloc(settings as *mut core::ffi::c_void, size as usize) as *mut connection_settings;
        if new_settings.is_null() {
            free(settings as *mut core::ffi::c_void);
            return ERROR_OUTOFMEMORY as LONG;
        }
        settings = new_settings;
    }

    memset(
        lpwpi as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<proxyinfo_t>() as usize,
    );
    if res != 0
        || type_ != REG_BINARY as DWORD
        || size < core::mem::offset_of!(connection_settings, data) as DWORD
    {
        (*lpwpi).flags |= (PROXY_TYPE_DIRECT | PROXY_TYPE_AUTO_DETECT) as DWORD;
        free(settings as *mut core::ffi::c_void);
        return ERROR_SUCCESS as LONG;
    }

    (*lpwpi).flags = (*settings).flags;
    size = size.wrapping_sub(core::mem::offset_of!(connection_settings, data) as DWORD);
    pos = 0 as DWORD;
    res = connection_settings_read(
        settings,
        core::ptr::addr_of_mut!(pos),
        size,
        core::ptr::addr_of_mut!((*lpwpi).proxy),
    );
    if res == 0 {
        res = connection_settings_read(
            settings,
            core::ptr::addr_of_mut!(pos),
            size,
            core::ptr::addr_of_mut!((*lpwpi).proxyBypass),
        );
    }
    if res == 0 {
        res = connection_settings_read(
            settings,
            core::ptr::addr_of_mut!(pos),
            size,
            core::ptr::addr_of_mut!((*lpwpi).autoconf_url),
        );
    }
    free(settings as *mut core::ffi::c_void);
    if res != 0 {
        FreeProxyInfo(lpwpi);
        return res;
    }
    return ERROR_SUCCESS as LONG;
}

unsafe extern "C" fn INTERNET_LoadProxySettings(lpwpi: *mut proxyinfo_t) -> LONG {
    let mut type_0: DWORD = 0;
    let mut len: DWORD = 0;
    let mut val: DWORD = 0;
    let mut key: HKEY = core::ptr::null_mut();
    let mut con: HKEY = core::ptr::null_mut();
    let mut ret: LONG = 0;

    memset(
        lpwpi as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<proxyinfo_t>() as usize,
    );

    ret = RegOpenKeyW(
        HKEY_CURRENT_USER,
        core::ptr::addr_of!(szInternetSettings) as LPCWSTR,
        core::ptr::addr_of_mut!(key),
    );
    if ret != 0 {
        return ret;
    }

    ret = RegOpenKeyW(key, RUSTCONV_WSTR_253B3E443F8A.as_ptr(), core::ptr::addr_of_mut!(con));
    if ret == 0 {
        load_connection_settings(con, RUSTCONV_WSTR_05780F7AC925.as_ptr(), lpwpi);
        RegCloseKey(con);
    }

    len = core::mem::size_of::<DWORD>() as DWORD;
    if RegQueryValueExW(
        key,
        RUSTCONV_WSTR_F8C2D7A3C7DD.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        core::ptr::addr_of_mut!(val) as LPBYTE,
        core::ptr::addr_of_mut!(len),
    ) != 0
        || type_0 != (REG_DWORD as DWORD)
    {
        val = (((*lpwpi).flags & (PROXY_TYPE_PROXY as DWORD)) != 0) as core::ffi::c_int as DWORD;
        ret = RegSetValueExW(
            key,
            RUSTCONV_WSTR_F8C2D7A3C7DD.as_ptr(),
            0 as DWORD,
            REG_DWORD as DWORD,
            core::ptr::addr_of_mut!(val) as *mut BYTE,
            core::mem::size_of::<DWORD>() as DWORD,
        );
        if ret != 0 {
            RegCloseKey(key);
            FreeProxyInfo(lpwpi);
            return ret;
        }
    } else if val != 0 {
        (*lpwpi).flags |= PROXY_TYPE_PROXY as DWORD;
    } else {
        (*lpwpi).flags &= !(PROXY_TYPE_PROXY as DWORD);
    }

    /* figure out how much memory the proxy setting takes */
    if RegQueryValueExW(
        key,
        RUSTCONV_WSTR_410447170B9D.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        core::ptr::null_mut::<BYTE>(),
        core::ptr::addr_of_mut!(len),
    ) == 0
        && len != 0
        && type_0 == (REG_SZ as DWORD)
    {
        let mut szProxy: LPWSTR = core::ptr::null_mut::<WCHAR>();

        szProxy = malloc(len as usize) as LPWSTR;
        if szProxy.is_null() {
            RegCloseKey(key);
            FreeProxyInfo(lpwpi);
            return ERROR_OUTOFMEMORY as LONG;
        }
        RegQueryValueExW(
            key,
            RUSTCONV_WSTR_410447170B9D.as_ptr(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(type_0),
            szProxy as LPBYTE,
            core::ptr::addr_of_mut!(len),
        );

        free((*lpwpi).proxy as *mut core::ffi::c_void);
        (*lpwpi).proxy = szProxy;
    }

    if !(*lpwpi).proxy.is_null() {
        WINE_TRACE!("proxy (from registry%s) = %s\n", if ((*lpwpi).flags & (0x2 as DWORD)) != 0 { b"\0" as *const u8 as *const core::ffi::c_char } else { b", disabled\0" as *const u8 as *const core::ffi::c_char }, debugstr_w((*lpwpi).proxy as *const WCHAR));
    } else { WINE_TRACE!("No proxy server settings in registry.\n"); }

    if RegQueryValueExW(
        key,
        RUSTCONV_WSTR_AAADA3125C90.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        core::ptr::null_mut::<BYTE>(),
        core::ptr::addr_of_mut!(len),
    ) == 0
        && len != 0
        && type_0 == (REG_SZ as DWORD)
    {
        let mut szProxy_0: LPWSTR = core::ptr::null_mut::<WCHAR>();

        szProxy_0 = malloc(len as usize) as LPWSTR;
        if szProxy_0.is_null() {
            RegCloseKey(key);
            FreeProxyInfo(lpwpi);
            return ERROR_OUTOFMEMORY as LONG;
        }
        RegQueryValueExW(
            key,
            RUSTCONV_WSTR_AAADA3125C90.as_ptr(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(type_0),
            szProxy_0 as LPBYTE,
            core::ptr::addr_of_mut!(len),
        );

        free((*lpwpi).proxyBypass as *mut core::ffi::c_void);
        (*lpwpi).proxyBypass = szProxy_0;
        WINE_TRACE!("http proxy bypass (from registry) = %s\n", debugstr_w((*lpwpi).proxyBypass as *const WCHAR));
    } else { WINE_TRACE!("No proxy bypass server settings in registry.\n"); }

    if RegQueryValueExW(
        key,
        RUSTCONV_WSTR_56E3FE89A44F.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        core::ptr::null_mut::<BYTE>(),
        core::ptr::addr_of_mut!(len),
    ) == 0
        && len != 0
        && type_0 == (REG_SZ as DWORD)
    {
        let mut autoconf_url: LPWSTR = core::ptr::null_mut::<WCHAR>();

        autoconf_url = malloc(len as usize) as LPWSTR;
        if autoconf_url.is_null() {
            RegCloseKey(key);
            FreeProxyInfo(lpwpi);
            return ERROR_OUTOFMEMORY as LONG;
        }
        RegQueryValueExW(
            key,
            RUSTCONV_WSTR_56E3FE89A44F.as_ptr(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(type_0),
            autoconf_url as LPBYTE,
            core::ptr::addr_of_mut!(len),
        );

        (*lpwpi).flags |= PROXY_TYPE_AUTO_PROXY_URL as DWORD;
        free((*lpwpi).autoconf_url as *mut core::ffi::c_void);
        (*lpwpi).autoconf_url = autoconf_url;
        WINE_TRACE!("AutoConfigURL = %s\n", debugstr_w((*lpwpi).autoconf_url as *const WCHAR));
    }

    RegCloseKey(key);
    return ERROR_SUCCESS as LONG;
}

unsafe extern "C" fn init_global_proxy() {
    let mut envproxy: *const u16;
    'done: {
        EnterCriticalSection( core::ptr::addr_of_mut!(WININET_cs) );
        if global_proxy.flags != 0 {
            break 'done;
        }

        INTERNET_LoadProxySettings( core::ptr::addr_of_mut!(global_proxy) );
        if (global_proxy.flags & PROXY_TYPE_PROXY) != 0 {
            break 'done;
        }
        envproxy = _wgetenv( RUSTCONV_WSTR_3B0A3B0511C9.as_ptr() );
        if envproxy.is_null() {
            break 'done;
        }

        if parse_proxy_url( core::ptr::addr_of_mut!(global_proxy), envproxy ) != 0
        {
            global_proxy.flags |= PROXY_TYPE_PROXY;
            global_proxy.proxyBypass = wcsdup(_wgetenv( RUSTCONV_WSTR_DBBEC978E067.as_ptr() ));
        }
        else
        {
            WARN!("failed to parse http_proxy value %s\n", debugstr_w(envproxy));
        }
    }
    LeaveCriticalSection( core::ptr::addr_of_mut!(WININET_cs) );
}

unsafe extern "C" fn INTERNET_GetProxySettings(lpwpi: *mut proxyinfo_t) -> LONG {
    init_global_proxy();

    memset(lpwpi as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, ::core::mem::size_of::<proxyinfo_t>() as size_t);
    EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
    (*lpwpi).flags = global_proxy.flags;
    (*lpwpi).proxy = wcsdup(global_proxy.proxy as *const wchar_t) as LPWSTR;
    (*lpwpi).proxyBypass = wcsdup(global_proxy.proxyBypass as *const wchar_t) as LPWSTR;
    (*lpwpi).proxyUsername = wcsdup(global_proxy.proxyUsername as *const wchar_t) as LPWSTR;
    (*lpwpi).proxyPassword = wcsdup(global_proxy.proxyPassword as *const wchar_t) as LPWSTR;
    LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
    return ERROR_SUCCESS as LONG;
}

unsafe extern "C" fn INTERNET_ConfigureProxy(lpwai: *mut appinfo_t) -> BOOL {
    let mut wpi: proxyinfo_t = proxyinfo_t {
        flags: 0,
        proxy: core::ptr::null_mut::<WCHAR>(),
        proxyBypass: core::ptr::null_mut::<WCHAR>(),
        proxyUsername: core::ptr::null_mut::<WCHAR>(),
        proxyPassword: core::ptr::null_mut::<WCHAR>(),
        autoconf_url: core::ptr::null_mut::<WCHAR>(),
    };
    if INTERNET_GetProxySettings(core::ptr::addr_of_mut!(wpi)) != 0 {
        return (FALSE) as BOOL;
    }
    if wpi.flags & PROXY_TYPE_PROXY as DWORD != 0 {
        WINE_TRACE!("http proxy = %s bypass = %s\n", debugstr_w(wpi.proxy as *const WCHAR), debugstr_w(wpi.proxyBypass as *const WCHAR));
        (*lpwai).accessType = INTERNET_OPEN_TYPE_PROXY as DWORD;
        (*lpwai).proxy = get_http_proxy(wpi.proxy as *const WCHAR) as LPWSTR;
        (*lpwai).proxyBypass = wpi.proxyBypass;
        (*lpwai).proxyUsername = wpi.proxyUsername;
        (*lpwai).proxyPassword = wpi.proxyPassword;
        free(wpi.proxy as *mut ::core::ffi::c_void);
        return (TRUE) as BOOL;
    }
    (*lpwai).accessType = INTERNET_OPEN_TYPE_DIRECT as DWORD;
    FreeProxyInfo(core::ptr::addr_of_mut!(wpi));
    return (FALSE) as BOOL;
}

unsafe extern "C" fn dump_INTERNET_FLAGS(mut dwFlags: DWORD) {
    static mut flag: [wininet_flag_info; 28] = [
        wininet_flag_info {
            val: INTERNET_FLAG_RELOAD as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_RELOAD), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_RAW_DATA as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_RAW_DATA), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_EXISTING_CONNECT as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_EXISTING_CONNECT), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_ASYNC as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_ASYNC), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_PASSIVE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_PASSIVE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_NO_CACHE_WRITE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_NO_CACHE_WRITE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_MAKE_PERSISTENT as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_MAKE_PERSISTENT), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_FROM_CACHE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_FROM_CACHE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_SECURE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_SECURE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_KEEP_CONNECTION as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_KEEP_CONNECTION), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_NO_AUTO_REDIRECT as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_NO_AUTO_REDIRECT), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_READ_PREFETCH as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_READ_PREFETCH), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_NO_COOKIES as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_NO_COOKIES), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_NO_AUTH as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_NO_AUTH), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_CACHE_IF_NET_FAIL as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_CACHE_IF_NET_FAIL), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_IGNORE_REDIRECT_TO_HTTP as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_IGNORE_REDIRECT_TO_HTTP), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_IGNORE_REDIRECT_TO_HTTPS as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_IGNORE_REDIRECT_TO_HTTPS), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_IGNORE_CERT_DATE_INVALID as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_IGNORE_CERT_DATE_INVALID), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_IGNORE_CERT_CN_INVALID as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_IGNORE_CERT_CN_INVALID), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_RESYNCHRONIZE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_RESYNCHRONIZE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_HYPERLINK as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_HYPERLINK), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_NO_UI as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_NO_UI), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_PRAGMA_NOCACHE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_PRAGMA_NOCACHE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_CACHE_ASYNC as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_CACHE_ASYNC), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_FORMS_SUBMIT as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_FORMS_SUBMIT), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_NEED_FILE as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_NEED_FILE), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_TRANSFER_ASCII as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_TRANSFER_ASCII), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
        wininet_flag_info {
            val: INTERNET_FLAG_TRANSFER_BINARY as DWORD,
            name: concat!(stringify!(INTERNET_FLAG_TRANSFER_BINARY), "\0").as_ptr() as *const ::core::ffi::c_char,
        },
    ];
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(flag) as usize {
        if flag[i as usize].val & dwFlags != 0 {
            TRACE!(" %s", flag[i as usize].name);
            dwFlags &= !flag[i as usize].val;
        }
        i = i.wrapping_add(1);
    }
    if dwFlags != 0 {
        TRACE!(" Unknown flags (%08lx)\n", dwFlags);
    } else {
        TRACE!("\n");
    }
}

unsafe extern "C" fn APPINFO_Destroy(mut hdr: *mut object_header_t) {
    let mut lpwai: *mut appinfo_t = hdr as *mut appinfo_t;
    free((*lpwai).agent as *mut core::ffi::c_void);
    free((*lpwai).proxy as *mut core::ffi::c_void);
    free((*lpwai).proxyBypass as *mut core::ffi::c_void);
    free((*lpwai).proxyUsername as *mut core::ffi::c_void);
    free((*lpwai).proxyPassword as *mut core::ffi::c_void);
}

unsafe extern "C" fn copy_optionW(mut value: *mut WCHAR) -> *mut WCHAR {
    let mut len: DWORD = 0;
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if value.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    len = ((wcslen(value) as usize)
        .wrapping_add(1 as usize)
        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)) as DWORD;
    tmp = GlobalAlloc(0 as UINT, len as SIZE_T) as *mut ::core::ffi::c_void;
    if tmp.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    return memcpy(tmp, value as *const ::core::ffi::c_void, len as usize) as *mut WCHAR;
}

unsafe extern "C" fn copy_optionA(value: *mut WCHAR) -> *mut ::core::ffi::c_char {
    let mut len: DWORD = 0;
    let mut tmp: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if value.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    len = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        value as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    tmp = GlobalAlloc(0 as UINT, len as SIZE_T) as *mut ::core::ffi::c_void;
    if tmp.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        value as LPCWSTR,
        -(1 as ::core::ffi::c_int),
        tmp as LPSTR,
        len as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    return tmp as *mut ::core::ffi::c_char;
}

unsafe extern "C" fn APPINFO_QueryOption(
    mut hdr: *mut object_header_t,
    mut option: DWORD,
    mut buffer: *mut ::core::ffi::c_void,
    mut size: *mut DWORD,
    mut unicode: BOOL,
) -> DWORD {
    let mut ai: *mut appinfo_t = hdr as *mut appinfo_t;
    match option {
        INTERNET_OPTION_HANDLE_TYPE => {
            TRACE!("INTERNET_OPTION_HANDLE_TYPE\n");
            if (*size as usize) < ::core::mem::size_of::<ULONG>() {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *size = ::core::mem::size_of::<DWORD>() as DWORD;
            *(buffer as *mut DWORD) = INTERNET_HANDLE_TYPE_INTERNET as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_USER_AGENT => {
            let mut bufsize: DWORD = 0;
            bufsize = *size;
            if unicode != 0 {
                let mut len: DWORD = (if !(*ai).agent.is_null() {
                    lstrlenW((*ai).agent as LPCWSTR)
                } else {
                    0
                }) as DWORD;
                *size = (len.wrapping_add(1 as DWORD) as usize)
                    .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                    as DWORD;
                if buffer.is_null() || bufsize < *size {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                if !(*ai).agent.is_null() {
                    lstrcpyW(buffer as LPWSTR, (*ai).agent as LPCWSTR);
                } else {
                    *(buffer as *mut WCHAR) = 0 as WCHAR;
                }
                *size = len;
            } else {
                if !(*ai).agent.is_null() {
                    *size = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*ai).agent as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<CHAR>(),
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    ) as DWORD;
                } else {
                    *size = 1 as DWORD;
                }
                if buffer.is_null() || bufsize < *size {
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                if !(*ai).agent.is_null() {
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*ai).agent as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        buffer as LPSTR,
                        *size as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    );
                } else {
                    *(buffer as *mut ::core::ffi::c_char) =
                        0 as ::core::ffi::c_char;
                }
                *size = (*size).wrapping_sub(1 as DWORD);
            }
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_PROXY => {
            if size.is_null() {
                return ERROR_INVALID_PARAMETER as DWORD;
            }
            if unicode != 0 {
                let mut pi: *mut INTERNET_PROXY_INFOW = buffer as *mut INTERNET_PROXY_INFOW;
                let mut proxyBytesRequired: DWORD = 0 as DWORD;
                let mut proxyBypassBytesRequired: DWORD = 0 as DWORD;
                let mut proxy: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                let mut proxy_bypass: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
                if !(*ai).proxy.is_null() {
                    proxyBytesRequired = ((lstrlenW((*ai).proxy as LPCWSTR)
                        + 1 as ::core::ffi::c_int)
                        as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                        as DWORD;
                }
                if !(*ai).proxyBypass.is_null() {
                    proxyBypassBytesRequired = ((lstrlenW(
                        (*ai).proxyBypass as LPCWSTR,
                    ) + 1 as ::core::ffi::c_int)
                        as usize)
                        .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                        as DWORD;
                }
                if pi.is_null()
                    || (*size as usize)
                        < (::core::mem::size_of::<INTERNET_PROXY_INFOW>() as usize)
                            .wrapping_add(proxyBytesRequired as usize)
                            .wrapping_add(proxyBypassBytesRequired as usize)
                {
                    *size = (::core::mem::size_of::<INTERNET_PROXY_INFOW>() as usize)
                        .wrapping_add(proxyBytesRequired as usize)
                        .wrapping_add(proxyBypassBytesRequired as usize)
                        as DWORD;
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                proxy = (buffer as LPBYTE)
                    .offset(::core::mem::size_of::<INTERNET_PROXY_INFOW>() as usize as isize)
                    as LPWSTR;
                proxy_bypass = (buffer as LPBYTE)
                    .offset(::core::mem::size_of::<INTERNET_PROXY_INFOW>() as usize as isize)
                    .offset(proxyBytesRequired as isize) as LPWSTR;
                (*pi).dwAccessType = (*ai).accessType;
                (*pi).lpszProxy = ::core::ptr::null::<WCHAR>();
                (*pi).lpszProxyBypass = ::core::ptr::null::<WCHAR>();
                if !(*ai).proxy.is_null() {
                    lstrcpyW(proxy, (*ai).proxy as LPCWSTR);
                    (*pi).lpszProxy = proxy as LPCWSTR;
                }
                if !(*ai).proxyBypass.is_null() {
                    lstrcpyW(proxy_bypass, (*ai).proxyBypass as LPCWSTR);
                    (*pi).lpszProxyBypass = proxy_bypass as LPCWSTR;
                }
                *size = (::core::mem::size_of::<INTERNET_PROXY_INFOW>() as usize)
                    .wrapping_add(proxyBytesRequired as usize)
                    .wrapping_add(proxyBypassBytesRequired as usize)
                    as DWORD;
                return ERROR_SUCCESS as DWORD;
            } else {
                let mut pi: *mut INTERNET_PROXY_INFOA = buffer as *mut INTERNET_PROXY_INFOA;
                let mut proxyBytesRequired: DWORD = 0 as DWORD;
                let mut proxyBypassBytesRequired: DWORD = 0 as DWORD;
                let mut proxy: LPSTR = ::core::ptr::null_mut::<CHAR>();
                let mut proxy_bypass: LPSTR = ::core::ptr::null_mut::<CHAR>();
                if !(*ai).proxy.is_null() {
                    proxyBytesRequired = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*ai).proxy as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<CHAR>(),
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    ) as DWORD;
                }
                if !(*ai).proxyBypass.is_null() {
                    proxyBypassBytesRequired = WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*ai).proxyBypass as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        ::core::ptr::null_mut::<CHAR>(),
                        0 as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    ) as DWORD;
                }
                if pi.is_null()
                    || (*size as usize)
                        < (::core::mem::size_of::<INTERNET_PROXY_INFOA>() as usize)
                            .wrapping_add(proxyBytesRequired as usize)
                            .wrapping_add(proxyBypassBytesRequired as usize)
                {
                    *size = (::core::mem::size_of::<INTERNET_PROXY_INFOA>() as usize)
                        .wrapping_add(proxyBytesRequired as usize)
                        .wrapping_add(proxyBypassBytesRequired as usize)
                        as DWORD;
                    return ERROR_INSUFFICIENT_BUFFER as DWORD;
                }
                proxy = (buffer as LPBYTE)
                    .offset(::core::mem::size_of::<INTERNET_PROXY_INFOA>() as usize as isize)
                    as LPSTR;
                proxy_bypass = (buffer as LPBYTE)
                    .offset(::core::mem::size_of::<INTERNET_PROXY_INFOA>() as usize as isize)
                    .offset(proxyBytesRequired as isize) as LPSTR;
                (*pi).dwAccessType = (*ai).accessType;
                (*pi).lpszProxy = ::core::ptr::null::<CHAR>();
                (*pi).lpszProxyBypass = ::core::ptr::null::<CHAR>();
                if !(*ai).proxy.is_null() {
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*ai).proxy as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        proxy,
                        proxyBytesRequired as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    );
                    (*pi).lpszProxy = proxy as LPCSTR;
                }
                if !(*ai).proxyBypass.is_null() {
                    WideCharToMultiByte(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*ai).proxyBypass as LPCWSTR,
                        -(1 as ::core::ffi::c_int),
                        proxy_bypass,
                        proxyBypassBytesRequired as ::core::ffi::c_int,
                        ::core::ptr::null::<CHAR>(),
                        ::core::ptr::null_mut::<BOOL>(),
                    );
                    (*pi).lpszProxyBypass = proxy_bypass as LPCSTR;
                }
                *size = (::core::mem::size_of::<INTERNET_PROXY_INFOA>() as usize)
                    .wrapping_add(proxyBytesRequired as usize)
                    .wrapping_add(proxyBypassBytesRequired as usize)
                    as DWORD;
                return ERROR_SUCCESS as DWORD;
            }
        }
        INTERNET_OPTION_PER_CONNECTION_OPTION => {
            let mut con: *mut INTERNET_PER_CONN_OPTION_LISTW =
                buffer as *mut INTERNET_PER_CONN_OPTION_LISTW;
            let mut conA: *mut INTERNET_PER_CONN_OPTION_LISTA =
                buffer as *mut INTERNET_PER_CONN_OPTION_LISTA;
            let mut res: LONG = ERROR_SUCCESS as LONG;
            let mut url: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
            let mut i: ::core::ffi::c_int = 0;
            if (*size as usize) < ::core::mem::size_of::<INTERNET_PER_CONN_OPTION_LISTW>() {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            EnterCriticalSection(::core::ptr::addr_of_mut!(WININET_cs));
            if (global_proxy.flags & (PROXY_TYPE_AUTO_DETECT as DWORD)) != 0 {
                url = get_proxy_autoconfig_url();
            }
            i = 0 as ::core::ffi::c_int;
            while (i as DWORD) < (*con).dwOptionCount {
                let mut optionW: *mut INTERNET_PER_CONN_OPTIONW =
                    (*con).pOptions.offset(i as isize);
                let mut optionA: *mut INTERNET_PER_CONN_OPTIONA =
                    (*conA).pOptions.offset(i as isize);
                match (*optionW).dwOption {
                    INTERNET_PER_CONN_FLAGS => {
                        (*optionW).Value.dwValue = global_proxy.flags;
                    }
                    INTERNET_PER_CONN_PROXY_SERVER => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue =
                                copy_optionW(global_proxy.proxy as *mut WCHAR) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue =
                                copy_optionA(global_proxy.proxy as *mut WCHAR) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_PROXY_BYPASS => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(
                                global_proxy.proxyBypass as *mut WCHAR,
                            ) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(
                                global_proxy.proxyBypass as *mut WCHAR,
                            ) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_URL => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(
                                global_proxy.autoconf_url as *mut WCHAR,
                            ) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(
                                global_proxy.autoconf_url as *mut WCHAR,
                            ) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_AUTODISCOVERY_FLAGS => {
                        (*optionW).Value.dwValue = AUTO_PROXY_FLAG_ALWAYS_DETECT as DWORD;
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_URL => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(url) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(url) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_SECONDARY_URL | INTERNET_PER_CONN_AUTOCONFIG_RELOAD_DELAY_MINS | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_TIME => {
                        FIXME!("Unhandled dwOption %ld\n", (*optionW).dwOption);
                        memset(
                            ::core::ptr::addr_of_mut!((*optionW).Value)
                                as *mut ::core::ffi::c_void,
                            0 as ::core::ffi::c_int,
                            ::core::mem::size_of::<_INTERNET_PER_CONN_OPTIONW__bindgen_ty_1>() as size_t,
                        );
                    }
                    _ => {
                        FIXME!("Unknown dwOption %ld\n", (*optionW).dwOption);
                        res = ERROR_INVALID_PARAMETER as LONG;
                    }
                }
                i += 1;
            }
            LeaveCriticalSection(::core::ptr::addr_of_mut!(WININET_cs));
            return res as DWORD;
        }
        _ => {}
    }
    return INET_QueryOption(hdr, option, buffer, size, unicode);
}

unsafe extern "C" fn APPINFO_SetOption(hdr: *mut object_header_t, option: DWORD, buf: *mut core::ffi::c_void, size: DWORD) -> DWORD {
    let ai: *mut appinfo_t = hdr as *mut appinfo_t;

    match option {
        INTERNET_OPTION_USER_AGENT => {
            free((*ai).agent as *mut core::ffi::c_void);
            (*ai).agent = wcsdup(buf as *const wchar_t) as LPWSTR;
            if (*ai).agent.is_null() {
                return ERROR_OUTOFMEMORY;
            }
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_REFRESH => {
            FIXME!("INTERNET_OPTION_REFRESH\n");
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_PER_CONNECTION_OPTION => {
            let con: *mut INTERNET_PER_CONN_OPTION_LISTW = buf as *mut INTERNET_PER_CONN_OPTION_LISTW;
            let mut i: core::ffi::c_uint = 0;

            EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
            i = 0 as core::ffi::c_uint;
            while (i as DWORD) < (*con).dwOptionCount {
                let option: *mut INTERNET_PER_CONN_OPTIONW = (*con).pOptions.offset(i as isize);

                match (*option).dwOption {
                    INTERNET_PER_CONN_PROXY_SERVER => {
                        free(global_proxy.proxy as *mut core::ffi::c_void);
                        global_proxy.proxy = wcsdup((*option).Value.pszValue as *const wchar_t) as LPWSTR;
                    }
                    INTERNET_PER_CONN_FLAGS => {
                        if ((*option).Value.dwValue & !(PROXY_TYPE_PROXY | PROXY_TYPE_DIRECT)) != 0 {
                            FIXME!("Unhandled flags: 0x%lx\n", (*option).Value.dwValue);
                        }
                        global_proxy.flags = (*option).Value.dwValue;
                    }
                    INTERNET_PER_CONN_PROXY_BYPASS => {
                        free(global_proxy.proxyBypass as *mut core::ffi::c_void);
                        global_proxy.proxyBypass = wcsdup((*option).Value.pszValue as *const wchar_t) as LPWSTR;
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_URL => {
                        free(global_proxy.autoconf_url as *mut core::ffi::c_void);
                        global_proxy.autoconf_url = wcsdup((*option).Value.pszValue as *const wchar_t) as LPWSTR;
                    }
                    INTERNET_PER_CONN_AUTODISCOVERY_FLAGS | INTERNET_PER_CONN_AUTOCONFIG_SECONDARY_URL | INTERNET_PER_CONN_AUTOCONFIG_RELOAD_DELAY_MINS | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_TIME | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_URL => {
                        FIXME!("Unhandled dwOption %ld\n", (*option).dwOption);
                    }
                    _ => {
                        FIXME!("Unknown dwOption %ld\n", (*option).dwOption);
                        SetLastError(ERROR_INVALID_PARAMETER);
                    }
                }
                i = i.wrapping_add(1);
            }
            LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
            return ERROR_SUCCESS;
        }
        _ => {}
    }

    return INET_SetOption(hdr, option, buf, size);
}

#[no_mangle]
pub unsafe extern "system" fn InternetOpenW(
    lpszAgent: LPCWSTR,
    dwAccessType: DWORD,
    lpszProxy: LPCWSTR,
    lpszProxyBypass: LPCWSTR,
    dwFlags: DWORD,
) -> HINTERNET {
    let mut lpwai: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();

    init_winsock();
    if ((TRACE_ON!(__wine_dbch_wininet)) != 0) {
        static mut access_type: [wininet_flag_info; 4] = [
            wininet_flag_info {
                val: INTERNET_OPEN_TYPE_PRECONFIG as DWORD,
                name: b"INTERNET_OPEN_TYPE_PRECONFIG\0" as *const u8 as *const ::core::ffi::c_char,
            },
            wininet_flag_info {
                val: INTERNET_OPEN_TYPE_DIRECT as DWORD,
                name: b"INTERNET_OPEN_TYPE_DIRECT\0" as *const u8 as *const ::core::ffi::c_char,
            },
            wininet_flag_info {
                val: INTERNET_OPEN_TYPE_PROXY as DWORD,
                name: b"INTERNET_OPEN_TYPE_PROXY\0" as *const u8 as *const ::core::ffi::c_char,
            },
            wininet_flag_info {
                val: INTERNET_OPEN_TYPE_PRECONFIG_WITH_NO_AUTOPROXY as DWORD,
                name: b"INTERNET_OPEN_TYPE_PRECONFIG_WITH_NO_AUTOPROXY\0" as *const u8
                    as *const ::core::ffi::c_char,
            },
        ];
        let mut i: DWORD = 0;
        let mut access_type_str: *const ::core::ffi::c_char =
            b"Unknown\0" as *const u8 as *const ::core::ffi::c_char;

        i = 0 as DWORD;
        while (i as usize) < ARRAY_SIZE!(access_type) as usize {
            if access_type[i as usize].val == dwAccessType {
                access_type_str = access_type[i as usize].name;
                break;
            }
            i = i.wrapping_add(1);
        }

        dump_INTERNET_FLAGS(dwFlags);
    }

    /* Clear any error information */
    INTERNET_SetLastError(0 as DWORD);

    if dwAccessType == INTERNET_OPEN_TYPE_PROXY as DWORD && lpszProxy.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return core::ptr::null_mut();
    }

    lpwai = alloc_object(
        core::ptr::null_mut::<object_header_t>(),
        &raw const APPINFOVtbl,
        core::mem::size_of::<appinfo_t>() as size_t,
    ) as *mut appinfo_t;
    if lpwai.is_null() {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return core::ptr::null_mut();
    }

    (*lpwai).hdr.htype = WH_HINIT as _;
    (*lpwai).hdr.dwFlags = dwFlags;
    (*lpwai).accessType = dwAccessType;
    (*lpwai).proxyUsername = core::ptr::null_mut::<WCHAR>();
    (*lpwai).proxyPassword = core::ptr::null_mut::<WCHAR>();

    (*lpwai).agent = wcsdup(lpszAgent as *const wchar_t) as LPWSTR;
    if dwAccessType == INTERNET_OPEN_TYPE_PRECONFIG as DWORD {
        INTERNET_ConfigureProxy(lpwai);
    } else if dwAccessType == INTERNET_OPEN_TYPE_PROXY as DWORD {
        (*lpwai).proxy = wcsdup(lpszProxy as *const wchar_t) as LPWSTR;
        (*lpwai).proxyBypass = wcsdup(lpszProxyBypass as *const wchar_t) as LPWSTR;
    }

    return (*lpwai).hdr.hInternet;
}

#[no_mangle]
pub unsafe extern "system" fn InternetOpenA(
    lpszAgent: LPCSTR,
    dwAccessType: DWORD,
    lpszProxy: LPCSTR,
    lpszProxyBypass: LPCSTR,
    dwFlags: DWORD,
) -> HINTERNET {
    let mut szAgent: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut szProxy: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut szBypass: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut rc: HINTERNET = core::ptr::null_mut::<core::ffi::c_void>();
    WINE_TRACE!("(%s, 0x%08lx, %s, %s, 0x%08lx)\n", debugstr_a(lpszAgent as *const ::core::ffi::c_char), dwAccessType, debugstr_a(lpszProxy as *const ::core::ffi::c_char), debugstr_a(lpszProxyBypass as *const ::core::ffi::c_char), dwFlags);

    szAgent = strdupAtoW(lpszAgent as *const ::core::ffi::c_char);
    szProxy = strdupAtoW(lpszProxy as *const ::core::ffi::c_char);
    szBypass = strdupAtoW(lpszProxyBypass as *const ::core::ffi::c_char);

    rc = InternetOpenW(
        szAgent as LPCWSTR,
        dwAccessType,
        szProxy as LPCWSTR,
        szBypass as LPCWSTR,
        dwFlags,
    );

    free(szAgent as *mut ::core::ffi::c_void);
    free(szProxy as *mut ::core::ffi::c_void);
    free(szBypass as *mut ::core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetLastResponseInfoA(
    lpdwError: LPDWORD,
    lpszBuffer: LPSTR,
    lpdwBufferLength: LPDWORD,
) -> BOOL {
    let mut lpwite: LPWITHREADERROR = TlsGetValue(g_dwTlsErrIndex) as LPWITHREADERROR;
    WINE_TRACE!("(%p, %p, %p)\n", lpdwError, lpszBuffer, lpdwBufferLength);

    if lpdwError.is_null() || lpdwBufferLength.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    if !lpwite.is_null() {
        if lpszBuffer.is_null()
            || (*lpdwBufferLength as size_t)
                < strlen(core::ptr::addr_of_mut!((*lpwite).response) as *mut CHAR)
        {
            *lpdwBufferLength =
                strlen(core::ptr::addr_of_mut!((*lpwite).response) as *mut CHAR)
                    as DWORD;
            SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
            return (FALSE) as BOOL;
        }
        *lpdwError = (*lpwite).dwError;
        if *lpdwBufferLength != 0 {
            memcpy(
                lpszBuffer as *mut ::core::ffi::c_void,
                core::ptr::addr_of_mut!((*lpwite).response) as *mut CHAR as *const ::core::ffi::c_void,
                *lpdwBufferLength as size_t,
            );
            *lpszBuffer.offset(
                (*lpdwBufferLength).wrapping_sub(1 as DWORD) as isize,
            ) = 0 as CHAR;
            *lpdwBufferLength =
                strlen(lpszBuffer as *const ::core::ffi::c_char) as DWORD;
        }
    } else {
        *lpdwError = 0 as DWORD;
        *lpdwBufferLength = 0 as DWORD;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetLastResponseInfoW(
    lpdwError: LPDWORD,
    lpszBuffer: LPWSTR,
    lpdwBufferLength: LPDWORD,
) -> BOOL {
    let mut lpwite: LPWITHREADERROR = TlsGetValue(g_dwTlsErrIndex) as LPWITHREADERROR;

    if lpdwError.is_null() || lpdwBufferLength.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    if !lpwite.is_null() {
        let mut required_size: ::core::ffi::c_int = MultiByteToWideChar(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!((*lpwite).response) as LPCSTR,
            -1,
            core::ptr::null_mut(),
            0,
        ) - 1;
        if lpszBuffer.is_null() || *lpdwBufferLength < required_size as DWORD {
            *lpdwBufferLength = required_size as DWORD;
            SetLastError(ERROR_INSUFFICIENT_BUFFER);
            return (FALSE) as BOOL;
        }
        *lpdwError = (*lpwite).dwError;
        if *lpdwBufferLength != 0 {
            *lpdwBufferLength = MultiByteToWideChar(
                CP_ACP,
                0,
                core::ptr::addr_of_mut!((*lpwite).response) as LPCSTR,
                -1,
                lpszBuffer,
                *lpdwBufferLength as ::core::ffi::c_int,
            ) as DWORD;
        }
    } else {
        *lpdwError = 0;
        *lpdwBufferLength = 0;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetConnectedState(lpdwStatus: LPDWORD, dwReserved: DWORD) -> BOOL {
    return InternetGetConnectedStateExW(lpdwStatus, core::ptr::null_mut(), 0, dwReserved);
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetConnectedStateExW(
    lpdwStatus: LPDWORD,
    lpszConnectionName: LPWSTR,
    dwNameLen: DWORD,
    dwReserved: DWORD,
) -> BOOL {
    let mut buf: *mut IP_ADAPTER_ADDRESSES = core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
    let mut aa: *mut IP_ADAPTER_ADDRESSES = core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
    let mut size: ULONG = 0;
    let mut status: DWORD = 0;

    TRACE!(
        "(%p, %p, %ld, 0x%08lx)\n",
        lpdwStatus,
        lpszConnectionName,
        dwNameLen,
        dwReserved
    );

    /* Must be zero */
    if dwReserved != 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }

    loop {
        let flags: ULONG = (GAA_FLAG_SKIP_ANYCAST
            | GAA_FLAG_SKIP_MULTICAST
            | GAA_FLAG_SKIP_DNS_SERVER
            | GAA_FLAG_SKIP_FRIENDLY_NAME
            | GAA_FLAG_INCLUDE_GATEWAYS) as ULONG;
        let mut errcode: ULONG = GetAdaptersAddresses(
            AF_UNSPEC as ULONG,
            flags,
            core::ptr::null_mut(),
            buf as PIP_ADAPTER_ADDRESSES,
            core::ptr::addr_of_mut!(size),
        );

        if errcode == ERROR_SUCCESS as ULONG {
            break;
        }
        free(buf as *mut core::ffi::c_void);
        if errcode == ERROR_BUFFER_OVERFLOW as ULONG && {
            buf = malloc(size as size_t) as *mut IP_ADAPTER_ADDRESSES;
            buf.is_null()
        } {
            errcode = ERROR_NOT_ENOUGH_MEMORY as ULONG;
        }
        if errcode != ERROR_BUFFER_OVERFLOW as ULONG {
            if errcode != ERROR_NO_DATA as ULONG {
                SetLastError(errcode as DWORD);
                return (FALSE) as BOOL;
            }
            buf = core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
            break;
        }
    }

    status = INTERNET_RAS_INSTALLED as DWORD;
    aa = buf;
    while !aa.is_null() {
        /* Connected, but not necessarily to internet */
        if !(*aa).FirstUnicastAddress.is_null() {
            status |= INTERNET_CONNECTION_OFFLINE as DWORD;
        }

        /* Connected to internet */
        if !(*aa).FirstGatewayAddress.is_null() {
            WARN!("always returning LAN connection.\n");
            status &= !(INTERNET_CONNECTION_OFFLINE as DWORD);
            status |= INTERNET_CONNECTION_LAN as DWORD;
            break;
        }
        aa = (*aa).Next as *mut IP_ADAPTER_ADDRESSES;
    }
    free(buf as *mut core::ffi::c_void);

    if !lpdwStatus.is_null() {
        *lpdwStatus = status;
    }

    /* When the buffer size is zero LoadStringW fills the buffer with a pointer to
     * the resource, avoid it as we must not change the buffer in this case */
    if !lpszConnectionName.is_null() && dwNameLen != 0 {
        *lpszConnectionName = 0 as WCHAR;
        if status & INTERNET_CONNECTION_LAN as DWORD != 0 {
            LoadStringW(
                WININET_hModule as HINSTANCE,
                IDS_LANCONNECTION as UINT,
                lpszConnectionName,
                dwNameLen as core::ffi::c_int,
            );
        }
    }

    if (status & (INTERNET_CONNECTION_LAN | INTERNET_CONNECTION_MODEM | INTERNET_CONNECTION_PROXY) as DWORD)
        == 0
    {
        SetLastError(ERROR_SUCCESS as DWORD);
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetConnectedStateExA(
    lpdwStatus: LPDWORD,
    lpszConnectionName: LPSTR,
    dwNameLen: DWORD,
    dwReserved: DWORD,
) -> BOOL {
    let mut lpwszConnectionName: LPWSTR = core::ptr::null_mut();
    let mut rc: BOOL;

    if !lpszConnectionName.is_null() && dwNameLen > 0 as DWORD {
        lpwszConnectionName = malloc(
            (dwNameLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as LPWSTR;
    }

    rc = InternetGetConnectedStateExW(lpdwStatus, lpwszConnectionName, dwNameLen, dwReserved);
    if rc != 0 && !lpwszConnectionName.is_null() {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            lpwszConnectionName as LPCWSTR,
            -(1 as core::ffi::c_int),
            lpszConnectionName,
            dwNameLen as core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
        /* Yes, blindly truncate double-byte characters */
        *lpszConnectionName.offset(dwNameLen.wrapping_sub(1 as DWORD) as isize) =
            '\0' as i32 as CHAR;
    }

    free(lpwszConnectionName as *mut core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn InternetConnectW(
    hInternet: HINTERNET,
    lpszServerName: LPCWSTR,
    nServerPort: INTERNET_PORT,
    lpszUserName: LPCWSTR,
    lpszPassword: LPCWSTR,
    dwService: DWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut hIC: *mut appinfo_t = core::ptr::null_mut();
    let mut rc: HINTERNET = core::ptr::null_mut();
    let mut res: DWORD = ERROR_SUCCESS;

    if lpszServerName.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return core::ptr::null_mut();
    }

    hIC = get_handle_object(hInternet) as *mut appinfo_t;
    'lend: {
        if hIC.is_null() || (*hIC).hdr.htype as u32 != WH_HINIT as u32 {
            res = ERROR_INVALID_HANDLE;
            break 'lend;
        }

        match dwService {
            x if x == INTERNET_SERVICE_FTP => {
                rc = FTP_Connect(
                    hIC,
                    lpszServerName,
                    nServerPort,
                    lpszUserName,
                    lpszPassword,
                    dwFlags,
                    dwContext,
                    0,
                );
                if rc.is_null() {
                    res = INTERNET_GetLastError();
                }
            }
            x if x == INTERNET_SERVICE_HTTP => {
                res = HTTP_Connect(
                    hIC,
                    lpszServerName,
                    nServerPort,
                    lpszUserName,
                    lpszPassword,
                    dwFlags,
                    dwContext,
                    0,
                    core::ptr::addr_of_mut!(rc),
                );
            }
            x if x == INTERNET_SERVICE_GOPHER => {}
            _ => {}
        }
    }

    if !hIC.is_null() {
        WININET_Release(core::ptr::addr_of_mut!((*hIC).hdr));
    }

    SetLastError(res);
    rc
}

#[no_mangle]
pub unsafe extern "system" fn InternetConnectA(
    hInternet: HINTERNET,
    lpszServerName: LPCSTR,
    nServerPort: INTERNET_PORT,
    lpszUserName: LPCSTR,
    lpszPassword: LPCSTR,
    dwService: DWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut rc: HINTERNET = core::ptr::null_mut();
    let mut szServerName: LPWSTR;
    let mut szUserName: LPWSTR;
    let mut szPassword: LPWSTR;

    szServerName = strdupAtoW(lpszServerName) as LPWSTR;
    szUserName = strdupAtoW(lpszUserName) as LPWSTR;
    szPassword = strdupAtoW(lpszPassword) as LPWSTR;

    rc = InternetConnectW(
        hInternet,
        szServerName as LPCWSTR,
        nServerPort,
        szUserName as LPCWSTR,
        szPassword as LPCWSTR,
        dwService,
        dwFlags,
        dwContext,
    );

    free(szServerName as *mut core::ffi::c_void);
    free(szUserName as *mut core::ffi::c_void);
    free(szPassword as *mut core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn InternetFindNextFileA(hFind: HINTERNET, lpvFindData: LPVOID) -> BOOL {
    let mut ret: BOOL = 0;
    let mut fd: WIN32_FIND_DATAW = core::mem::zeroed();
    ret = InternetFindNextFileW(
        hFind,
        (if !lpvFindData.is_null() {
            core::ptr::addr_of_mut!(fd)
        } else {
            core::ptr::null_mut::<WIN32_FIND_DATAW>()
        }) as LPVOID,
    );
    if !lpvFindData.is_null() {
        WININET_find_data_WtoA(core::ptr::addr_of_mut!(fd), lpvFindData as LPWIN32_FIND_DATAA);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetFindNextFileW(hFind: HINTERNET, lpvFindData: LPVOID) -> BOOL {
    let mut hdr: *mut object_header_t = core::ptr::null_mut();
    let mut res: DWORD;

    hdr = get_handle_object(hFind);
    if hdr.is_null() {
        WARN!("Invalid handle\n");
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    if (*(*hdr).vtbl).FindNextFileW.is_some() {
        res = (*(*hdr).vtbl)
            .FindNextFileW
            .unwrap_unchecked()(hdr, lpvFindData);
    } else {
        WARN!("Handle doesn't support NextFile\n");
        res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
    }

    WININET_Release(hdr);

    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCloseHandle(mut hInternet: HINTERNET) -> BOOL {
    let mut obj: *mut object_header_t = core::ptr::null_mut::<object_header_t>();
    WINE_TRACE!("%p\n", hInternet);
    obj = get_handle_object(hInternet);
    if obj.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    invalidate_handle(obj);
    WININET_Release(obj);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn set_url_component(
    mut component: *mut *mut WCHAR,
    mut component_length: *mut DWORD,
    mut value: *const WCHAR,
    mut len: DWORD,
) -> BOOL {
    WINE_TRACE!("%s (%ld)\n", debugstr_wn(value, len as ::core::ffi::c_int), len);
    if *component_length == 0 {
        return (TRUE) as BOOL;
    }
    if (*component).is_null() {
        let ref mut fresh15 = *(component as *mut *const WCHAR);
        *fresh15 = value;
        *component_length = len;
        return (TRUE) as BOOL;
    }
    if *component_length < len.wrapping_add(1) {
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return (FALSE) as BOOL;
    }
    *component_length = len;
    if len != 0 {
        memcpy(
            *component as *mut ::core::ffi::c_void,
            value as *const ::core::ffi::c_void,
            (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
        );
    }
    *(*component).offset(len as isize) = 0;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn set_url_component_WtoA(
    comp_w: *const WCHAR,
    length: DWORD,
    url_w: *const WCHAR,
    comp: *mut *mut ::core::ffi::c_char,
    ret_length: *mut DWORD,
    url_a: *const ::core::ffi::c_char,
) -> BOOL {
    let mut size: size_t = 0;
    let mut ret_size: size_t = *ret_length as size_t;
    if *ret_length == 0 {
        return TRUE as BOOL;
    }
    size = WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        comp_w as LPCWSTR,
        length as ::core::ffi::c_int,
        ::core::ptr::null_mut::<CHAR>(),
        0 as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    ) as size_t;

    if (*comp).is_null() {
        *comp = if !comp_w.is_null() {
            (url_a as *mut ::core::ffi::c_char).offset(WideCharToMultiByte(
                CP_ACP as UINT,
                0 as DWORD,
                url_w as LPCWSTR,
                comp_w.offset_from(url_w) as ::core::ffi::c_longlong as ::core::ffi::c_int,
                ::core::ptr::null_mut::<CHAR>(),
                0 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            ) as isize)
        } else {
            ::core::ptr::null_mut::<::core::ffi::c_char>()
        };
        *ret_length = size as DWORD;
        return TRUE as BOOL;
    }

    if size.wrapping_add(1 as size_t) > ret_size {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        *ret_length = size.wrapping_add(1 as size_t) as DWORD;
        return FALSE as BOOL;
    }

    *ret_length = size as DWORD;
    WideCharToMultiByte(
        CP_ACP as UINT,
        0 as DWORD,
        comp_w as LPCWSTR,
        length as ::core::ffi::c_int,
        *comp,
        ret_size.wrapping_sub(1 as size_t) as ::core::ffi::c_int,
        ::core::ptr::null::<CHAR>(),
        ::core::ptr::null_mut::<BOOL>(),
    );
    *(*comp).offset(size as isize) = 0 as ::core::ffi::c_char;
    return TRUE as BOOL;
}

unsafe extern "C" fn set_url_component_AtoW(comp_a: *const i8, len_a: DWORD, comp_w: *mut *mut WCHAR, len_w: *mut DWORD, buf: *mut *mut WCHAR) -> BOOL {
    *len_w = len_a;

    if comp_a.is_null() {
        *comp_w = core::ptr::null_mut();
        return (TRUE) as BOOL;
    }

    *buf = malloc((len_a as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    *comp_w = *buf;
    if (*comp_w).is_null() {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCrackUrlA(
    url: *const core::ffi::c_char,
    mut url_length: DWORD,
    flags: DWORD,
    ret_comp: *mut URL_COMPONENTSA,
) -> BOOL {
    let mut host: *mut WCHAR = core::ptr::null_mut();
    let mut user: *mut WCHAR = core::ptr::null_mut();
    let mut pass: *mut WCHAR = core::ptr::null_mut();
    let mut path: *mut WCHAR = core::ptr::null_mut();
    let mut scheme: *mut WCHAR = core::ptr::null_mut();
    let mut extra: *mut WCHAR = core::ptr::null_mut();
    let mut comp: URL_COMPONENTSW = core::mem::zeroed();
    let mut url_w: *mut WCHAR = core::ptr::null_mut();
    let mut ret: BOOL = 0;

    WINE_TRACE!("(%s %lu %lx %p)\n", if url_length != 0 { debugstr_an(url, url_length as core::ffi::c_int) } else { debugstr_a(url) }, url_length, flags, ret_comp);

    if url.is_null()
        || *url == 0
        || ret_comp.is_null()
        || (*ret_comp).dwStructSize as usize != core::mem::size_of::<URL_COMPONENTSA>() as usize
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }

    comp.dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;

    ret = (set_url_component_AtoW(
        (*ret_comp).lpszHostName as *const core::ffi::c_char,
        (*ret_comp).dwHostNameLength,
        core::ptr::addr_of_mut!(comp.lpszHostName),
        core::ptr::addr_of_mut!(comp.dwHostNameLength),
        core::ptr::addr_of_mut!(host),
    ) != 0
        && set_url_component_AtoW(
            (*ret_comp).lpszUserName as *const core::ffi::c_char,
            (*ret_comp).dwUserNameLength,
            core::ptr::addr_of_mut!(comp.lpszUserName),
            core::ptr::addr_of_mut!(comp.dwUserNameLength),
            core::ptr::addr_of_mut!(user),
        ) != 0
        && set_url_component_AtoW(
            (*ret_comp).lpszPassword as *const core::ffi::c_char,
            (*ret_comp).dwPasswordLength,
            core::ptr::addr_of_mut!(comp.lpszPassword),
            core::ptr::addr_of_mut!(comp.dwPasswordLength),
            core::ptr::addr_of_mut!(pass),
        ) != 0
        && set_url_component_AtoW(
            (*ret_comp).lpszUrlPath as *const core::ffi::c_char,
            (*ret_comp).dwUrlPathLength,
            core::ptr::addr_of_mut!(comp.lpszUrlPath),
            core::ptr::addr_of_mut!(comp.dwUrlPathLength),
            core::ptr::addr_of_mut!(path),
        ) != 0
        && set_url_component_AtoW(
            (*ret_comp).lpszScheme as *const core::ffi::c_char,
            (*ret_comp).dwSchemeLength,
            core::ptr::addr_of_mut!(comp.lpszScheme),
            core::ptr::addr_of_mut!(comp.dwSchemeLength),
            core::ptr::addr_of_mut!(scheme),
        ) != 0
        && set_url_component_AtoW(
            (*ret_comp).lpszExtraInfo as *const core::ffi::c_char,
            (*ret_comp).dwExtraInfoLength,
            core::ptr::addr_of_mut!(comp.lpszExtraInfo),
            core::ptr::addr_of_mut!(comp.dwExtraInfoLength),
            core::ptr::addr_of_mut!(extra),
        ) != 0) as core::ffi::c_int as BOOL;

    if ret != 0 && {
        url_w = strndupAtoW(
            url,
            if url_length != 0 {
                url_length
            } else {
                -(1 as core::ffi::c_int) as DWORD
            } as core::ffi::c_int,
            core::ptr::addr_of_mut!(url_length),
        );
        url_w.is_null()
    } {
        SetLastError(ERROR_OUTOFMEMORY as DWORD);
        ret = FALSE as BOOL;
    }

    if ret != 0 && {
        ret = InternetCrackUrlW(
            url_w as *const WCHAR,
            url_length,
            flags,
            core::ptr::addr_of_mut!(comp),
        );
        ret != 0
    } {
        (*ret_comp).nScheme = comp.nScheme;
        (*ret_comp).nPort = comp.nPort;

        ret = (set_url_component_WtoA(
            comp.lpszHostName as *const WCHAR,
            comp.dwHostNameLength,
            url_w,
            core::ptr::addr_of_mut!((*ret_comp).lpszHostName),
            core::ptr::addr_of_mut!((*ret_comp).dwHostNameLength),
            url,
        ) != 0
            && set_url_component_WtoA(
                comp.lpszUserName as *const WCHAR,
                comp.dwUserNameLength,
                url_w,
                core::ptr::addr_of_mut!((*ret_comp).lpszUserName),
                core::ptr::addr_of_mut!((*ret_comp).dwUserNameLength),
                url,
            ) != 0
            && set_url_component_WtoA(
                comp.lpszPassword as *const WCHAR,
                comp.dwPasswordLength,
                url_w,
                core::ptr::addr_of_mut!((*ret_comp).lpszPassword),
                core::ptr::addr_of_mut!((*ret_comp).dwPasswordLength),
                url,
            ) != 0
            && set_url_component_WtoA(
                comp.lpszUrlPath as *const WCHAR,
                comp.dwUrlPathLength,
                url_w,
                core::ptr::addr_of_mut!((*ret_comp).lpszUrlPath),
                core::ptr::addr_of_mut!((*ret_comp).dwUrlPathLength),
                url,
            ) != 0
            && set_url_component_WtoA(
                comp.lpszScheme as *const WCHAR,
                comp.dwSchemeLength,
                url_w,
                core::ptr::addr_of_mut!((*ret_comp).lpszScheme),
                core::ptr::addr_of_mut!((*ret_comp).dwSchemeLength),
                url,
            ) != 0
            && set_url_component_WtoA(
                comp.lpszExtraInfo as *const WCHAR,
                comp.dwExtraInfoLength,
                url_w,
                core::ptr::addr_of_mut!((*ret_comp).lpszExtraInfo),
                core::ptr::addr_of_mut!((*ret_comp).dwExtraInfoLength),
                url,
            ) != 0) as core::ffi::c_int as BOOL;

        if ret != 0 {
            WINE_TRACE!("%s: scheme(%s) host(%s) path(%s) extra(%s)\n", debugstr_a(url), debugstr_an( (*ret_comp).lpszScheme as *const core::ffi::c_char, (*ret_comp).dwSchemeLength as core::ffi::c_int, ), debugstr_an( (*ret_comp).lpszHostName as *const core::ffi::c_char, (*ret_comp).dwHostNameLength as core::ffi::c_int, ), debugstr_an( (*ret_comp).lpszUrlPath as *const core::ffi::c_char, (*ret_comp).dwUrlPathLength as core::ffi::c_int, ), debugstr_an( (*ret_comp).lpszExtraInfo as *const core::ffi::c_char, (*ret_comp).dwExtraInfoLength as core::ffi::c_int, ));
        }
    }

    free(host as *mut core::ffi::c_void);
    free(user as *mut core::ffi::c_void);
    free(pass as *mut core::ffi::c_void);
    free(path as *mut core::ffi::c_void);
    free(scheme as *mut core::ffi::c_void);
    free(extra as *mut core::ffi::c_void);
    free(url_w as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn GetInternetSchemeW(lpszScheme: LPCWSTR, nMaxCmp: DWORD) -> INTERNET_SCHEME {
    let mut i: i32;

    if lpszScheme.is_null() {
        return INTERNET_SCHEME_UNKNOWN;
    }

    i = 0;
    while i < ARRAY_SIZE!(url_schemes) as i32 {
        if wcsnicmp(lpszScheme, url_schemes[i as usize], nMaxCmp as usize) == 0 {
            return (INTERNET_SCHEME_FIRST as i32 + i) as INTERNET_SCHEME;
        }
        i += 1;
    }

    return INTERNET_SCHEME_UNKNOWN;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCrackUrlW(
    lpszUrl: *const WCHAR,
    mut dwUrlLength: DWORD,
    mut dwFlags: DWORD,
    lpUC: *mut URL_COMPONENTSW,
) -> BOOL {
    let mut lpszParam: LPCWSTR = core::ptr::null();
    let mut found_colon: BOOL = (FALSE as i32);
    let mut lpszap: LPCWSTR = core::ptr::null();
    let mut lpszcp: LPCWSTR = core::ptr::null();
    let mut lpszNetLoc: LPCWSTR = core::ptr::null();

    if lpszUrl.is_null() || *lpszUrl == 0 || lpUC.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if dwUrlLength == 0 {
        dwUrlLength = lstrlenW(lpszUrl) as DWORD;
    } else {
        /* Windows stops at a null, regardless of what dwUrlLength says. */
        dwUrlLength = wcsnlen(lpszUrl, dwUrlLength as usize) as DWORD;
    }

    if dwFlags & ICU_DECODE != 0 {
        let mut url_tmp: *mut WCHAR = core::ptr::null_mut();
        let mut buffer: *mut WCHAR = core::ptr::null_mut();
        let mut len: DWORD = dwUrlLength + 1;
        let mut ret: BOOL = 0;

        url_tmp = strndupW(lpszUrl, dwUrlLength as UINT) as *mut WCHAR;
        if url_tmp.is_null() {
            SetLastError(ERROR_OUTOFMEMORY);
            return (FALSE) as BOOL;
        }

        buffer = url_tmp;
        ret = InternetCanonicalizeUrlW(
            url_tmp as LPCWSTR,
            buffer as LPWSTR,
            core::ptr::addr_of_mut!(len),
            ICU_DECODE | ICU_NO_ENCODE,
        );
        if ret == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
            buffer = malloc(
                (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as *mut WCHAR;
            if buffer.is_null() {
                SetLastError(ERROR_OUTOFMEMORY);
                free(url_tmp as *mut core::ffi::c_void);
                return (FALSE) as BOOL;
            }
            ret = InternetCanonicalizeUrlW(
                url_tmp as LPCWSTR,
                buffer as LPWSTR,
                core::ptr::addr_of_mut!(len),
                ICU_DECODE | ICU_NO_ENCODE,
            );
        }
        if ret != 0 {
            ret = InternetCrackUrlW(
                buffer as *const WCHAR,
                len,
                dwFlags & !ICU_DECODE,
                lpUC,
            );
        }

        if buffer != url_tmp {
            free(buffer as *mut core::ffi::c_void);
        }
        free(url_tmp as *mut core::ffi::c_void);
        return ret;
    }
    lpszap = lpszUrl;

    /* Determine if the URI is absolute. */
    while (lpszap.offset_from(lpszUrl) as i64) < dwUrlLength as i64 {
        if iswalnum(*lpszap) != 0
            || *lpszap == '+' as WCHAR
            || *lpszap == '.' as WCHAR
            || *lpszap == '-' as WCHAR
        {
            lpszap = lpszap.offset(1);
            continue;
        }
        if *lpszap == ':' as WCHAR {
            found_colon = (TRUE as i32);
            lpszcp = lpszap;
        } else {
            lpszcp = lpszUrl; /* Relative url */
        }

        break;
    }

    if found_colon == 0 {
        SetLastError(ERROR_INTERNET_UNRECOGNIZED_SCHEME);
        return (FALSE) as BOOL;
    }

    (*lpUC).nScheme = INTERNET_SCHEME_UNKNOWN;
    (*lpUC).nPort = (INTERNET_INVALID_PORT_NUMBER as u16);

    /* Parse <params> */
    lpszParam = wmemchr(
        lpszap,
        '?' as WCHAR,
        (dwUrlLength as i64 - lpszap.offset_from(lpszUrl) as i64) as usize,
    ) as LPCWSTR;
    if lpszParam.is_null() {
        lpszParam = wmemchr(
            lpszap,
            '#' as WCHAR,
            (dwUrlLength as i64 - lpszap.offset_from(lpszUrl) as i64) as usize,
        ) as LPCWSTR;
    }

    if set_url_component(
        core::ptr::addr_of_mut!((*lpUC).lpszExtraInfo),
        core::ptr::addr_of_mut!((*lpUC).dwExtraInfoLength),
        lpszParam,
        if !lpszParam.is_null() {
            (dwUrlLength as i64 - lpszParam.offset_from(lpszUrl) as i64) as DWORD
        } else {
            0
        },
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    /* Get scheme first. */
    (*lpUC).nScheme = GetInternetSchemeW(
        lpszUrl,
        (lpszcp.offset_from(lpszUrl) as i64) as DWORD,
    );
    if set_url_component(
        core::ptr::addr_of_mut!((*lpUC).lpszScheme),
        core::ptr::addr_of_mut!((*lpUC).dwSchemeLength),
        lpszUrl,
        (lpszcp.offset_from(lpszUrl) as i64) as DWORD,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    /* Eat ':' in protocol. */
    lpszcp = lpszcp.offset(1);

    /* double slash indicates the net_loc portion is present */
    if (*lpszcp.offset(0) == '/' as WCHAR)
        && (*lpszcp.offset(1) == '/' as WCHAR)
    {
        lpszcp = lpszcp.offset(2);

        lpszNetLoc = wmemchr(
            lpszcp,
            '/' as WCHAR,
            (dwUrlLength as i64 - lpszcp.offset_from(lpszUrl) as i64) as usize,
        ) as LPCWSTR;
        if !lpszParam.is_null() {
            if !lpszNetLoc.is_null() {
                lpszNetLoc = min!(lpszNetLoc, lpszParam);
            } else {
                lpszNetLoc = lpszParam;
            }
        } else if lpszNetLoc.is_null() {
            lpszNetLoc = lpszcp.offset(
                (dwUrlLength as i64 - lpszcp.offset_from(lpszUrl) as i64) as isize,
            );
        }

        /* Parse net-loc */
        if !lpszNetLoc.is_null() {
            let mut lpszHost: LPCWSTR = core::ptr::null();
            let mut lpszPort: LPCWSTR = core::ptr::null();

            /* [<user>[<:password>]@]<host>[:<port>] */
            /* First find the user and password if they exist */

            lpszHost = wmemchr(
                lpszcp,
                '@' as WCHAR,
                (dwUrlLength as i64 - lpszcp.offset_from(lpszUrl) as i64) as usize,
            ) as LPCWSTR;
            if lpszHost.is_null() || lpszHost > lpszNetLoc {
                /* username and password not specified. */
                set_url_component(
                    core::ptr::addr_of_mut!((*lpUC).lpszUserName),
                    core::ptr::addr_of_mut!((*lpUC).dwUserNameLength),
                    core::ptr::null(),
                    0,
                );
                set_url_component(
                    core::ptr::addr_of_mut!((*lpUC).lpszPassword),
                    core::ptr::addr_of_mut!((*lpUC).dwPasswordLength),
                    core::ptr::null(),
                    0,
                );
            } else {
                /* Parse out username and password */
                let mut lpszUser: LPCWSTR = lpszcp;
                let mut lpszPasswd: LPCWSTR = lpszHost;

                while lpszcp < lpszHost {
                    if *lpszcp == ':' as WCHAR {
                        lpszPasswd = lpszcp;
                    }

                    lpszcp = lpszcp.offset(1);
                }

                if set_url_component(
                    core::ptr::addr_of_mut!((*lpUC).lpszUserName),
                    core::ptr::addr_of_mut!((*lpUC).dwUserNameLength),
                    lpszUser,
                    (lpszPasswd.offset_from(lpszUser) as i64) as DWORD,
                ) == 0
                {
                    return (FALSE) as BOOL;
                }

                if lpszPasswd != lpszHost {
                    lpszPasswd = lpszPasswd.offset(1);
                }
                if set_url_component(
                    core::ptr::addr_of_mut!((*lpUC).lpszPassword),
                    core::ptr::addr_of_mut!((*lpUC).dwPasswordLength),
                    if lpszPasswd == lpszHost {
                        core::ptr::null()
                    } else {
                        lpszPasswd
                    },
                    (lpszHost.offset_from(lpszPasswd) as i64) as DWORD,
                ) == 0
                {
                    return (FALSE) as BOOL;
                }

                lpszcp = lpszcp.offset(1); /* Advance to beginning of host */
            }

            /* Parse <host><:port> */

            lpszHost = lpszcp;
            lpszPort = lpszNetLoc;

            /* special case for res:// URLs: there is no port here, so the host is the
               entire string up to the first '/' */
            if (*lpUC).nScheme == INTERNET_SCHEME_RES {
                if set_url_component(
                    core::ptr::addr_of_mut!((*lpUC).lpszHostName),
                    core::ptr::addr_of_mut!((*lpUC).dwHostNameLength),
                    lpszHost,
                    (lpszPort.offset_from(lpszHost) as i64) as DWORD,
                ) == 0
                {
                    return (FALSE) as BOOL;
                }
                lpszcp = lpszNetLoc;
            } else {
                while lpszcp < lpszNetLoc {
                    if *lpszcp == ':' as WCHAR {
                        lpszPort = lpszcp;
                    }

                    lpszcp = lpszcp.offset(1);
                }

                /* If the scheme is "file" and the host is just one letter, it's not a host */
                if (*lpUC).nScheme == INTERNET_SCHEME_FILE
                    && lpszPort <= lpszHost.offset(1)
                {
                    lpszcp = lpszHost;
                    set_url_component(
                        core::ptr::addr_of_mut!((*lpUC).lpszHostName),
                        core::ptr::addr_of_mut!((*lpUC).dwHostNameLength),
                        core::ptr::null(),
                        0,
                    );
                } else {
                    if set_url_component(
                        core::ptr::addr_of_mut!((*lpUC).lpszHostName),
                        core::ptr::addr_of_mut!((*lpUC).dwHostNameLength),
                        lpszHost,
                        (lpszPort.offset_from(lpszHost) as i64) as DWORD,
                    ) == 0
                    {
                        return (FALSE) as BOOL;
                    }
                    if lpszPort != lpszNetLoc {
                        lpszPort = lpszPort.offset(1);
                        (*lpUC).nPort = wcstol(
                            lpszPort,
                            core::ptr::null_mut(),
                            10,
                        ) as INTERNET_PORT;
                    } else {
                        match (*lpUC).nScheme {
                            INTERNET_SCHEME_HTTP => {
                                (*lpUC).nPort = (INTERNET_DEFAULT_HTTP_PORT as u16);
                            }
                            INTERNET_SCHEME_HTTPS => {
                                (*lpUC).nPort = (INTERNET_DEFAULT_HTTPS_PORT as u16);
                            }
                            INTERNET_SCHEME_FTP => {
                                (*lpUC).nPort = (INTERNET_DEFAULT_FTP_PORT as u16);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    } else {
        set_url_component(
            core::ptr::addr_of_mut!((*lpUC).lpszUserName),
            core::ptr::addr_of_mut!((*lpUC).dwUserNameLength),
            core::ptr::null(),
            0,
        );
        set_url_component(
            core::ptr::addr_of_mut!((*lpUC).lpszPassword),
            core::ptr::addr_of_mut!((*lpUC).dwPasswordLength),
            core::ptr::null(),
            0,
        );
        set_url_component(
            core::ptr::addr_of_mut!((*lpUC).lpszHostName),
            core::ptr::addr_of_mut!((*lpUC).dwHostNameLength),
            core::ptr::null(),
            0,
        );
    }

    /* Here lpszcp points to:
     *
     * <protocol>:[//<net_loc>][/path][;<params>][?<query>][#<fragment>]
     *                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
     */
    if lpszcp != core::ptr::null()
        && (lpszcp.offset_from(lpszUrl) as i64) < dwUrlLength as i64
        && (lpszParam.is_null() || lpszcp <= lpszParam)
    {
        let mut len: DWORD = 0;

        /* Only truncate the parameter list if it's already been saved
         * in lpUC->lpszExtraInfo.
         */
        if !lpszParam.is_null()
            && (*lpUC).dwExtraInfoLength != 0
            && !(*lpUC).lpszExtraInfo.is_null()
        {
            len = (lpszParam.offset_from(lpszcp) as i64) as DWORD;
        } else {
            /* Leave the parameter list in lpszUrlPath.  Strip off any trailing
             * newlines if necessary.
             */
            let mut lpsznewline: LPWSTR = wmemchr(
                lpszcp,
                '\n' as WCHAR,
                (dwUrlLength as i64 - lpszcp.offset_from(lpszUrl) as i64) as usize,
            ) as LPWSTR;
            if !lpsznewline.is_null() {
                len = ((lpsznewline as LPCWSTR).offset_from(lpszcp) as i64) as DWORD;
            } else {
                len = (dwUrlLength as i64 - lpszcp.offset_from(lpszUrl) as i64) as DWORD;
            }
        }
        if (*lpUC).dwUrlPathLength != 0
            && !(*lpUC).lpszUrlPath.is_null()
            && (*lpUC).nScheme == INTERNET_SCHEME_FILE
        {
            let mut tmppath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            if *lpszcp == '/' as WCHAR {
                len = MAX_PATH;
                PathCreateFromUrlW(
                    lpszUrl,
                    core::ptr::addr_of_mut!(tmppath) as *mut WCHAR,
                    core::ptr::addr_of_mut!(len),
                    0,
                );
            } else {
                let mut iter: *mut WCHAR = core::ptr::null_mut();
                memcpy(
                    core::ptr::addr_of_mut!(tmppath) as *mut core::ffi::c_void,
                    lpszcp as *const core::ffi::c_void,
                    (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                tmppath[len as usize] = '\0' as WCHAR;

                iter = core::ptr::addr_of_mut!(tmppath) as *mut WCHAR;
                while *iter != 0 {
                    if *iter == '/' as WCHAR {
                        *iter = '\\' as WCHAR;
                    }
                    iter = iter.offset(1);
                }
            }
            /* if ends in \. or \.. append a backslash */
            if tmppath[len.wrapping_sub(1) as usize] == '.' as WCHAR
                && (tmppath[len.wrapping_sub(2) as usize] == '\\' as WCHAR
                    || (tmppath[len.wrapping_sub(2) as usize] == '.' as WCHAR
                        && tmppath[len.wrapping_sub(3) as usize]
                            == '\\' as WCHAR))
            {
                if len < (MAX_PATH - 1) {
                    tmppath[len as usize] = '\\' as WCHAR;
                    tmppath[len.wrapping_add(1) as usize] = '\0' as WCHAR;
                    len = len.wrapping_add(1);
                }
            }
            if set_url_component(
                core::ptr::addr_of_mut!((*lpUC).lpszUrlPath),
                core::ptr::addr_of_mut!((*lpUC).dwUrlPathLength),
                core::ptr::addr_of!(tmppath) as *const WCHAR,
                len,
            ) == 0
            {
                return (FALSE) as BOOL;
            }
        } else if set_url_component(
            core::ptr::addr_of_mut!((*lpUC).lpszUrlPath),
            core::ptr::addr_of_mut!((*lpUC).dwUrlPathLength),
            lpszcp,
            len,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
    } else {
        set_url_component(
            core::ptr::addr_of_mut!((*lpUC).lpszUrlPath),
            core::ptr::addr_of_mut!((*lpUC).dwUrlPathLength),
            lpszcp,
            0,
        );
    }

    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetAttemptConnect(dwReserved: DWORD) -> DWORD {
    // FIXME("Stub\n");
    ERROR_SUCCESS
}

unsafe extern "C" fn convert_url_canonicalization_flags(mut dwFlags: DWORD) -> DWORD {
    let mut dwUrlFlags: DWORD = URL_WININET_COMPATIBILITY | URL_ESCAPE_UNSAFE;
    if dwFlags & ICU_BROWSER_MODE as DWORD != 0 {
        dwUrlFlags |= URL_BROWSER_MODE as DWORD;
    }
    if dwFlags & ICU_DECODE as DWORD != 0 {
        dwUrlFlags |= URL_UNESCAPE as DWORD;
    }
    if dwFlags & ICU_ENCODE_PERCENT as DWORD != 0 {
        dwUrlFlags |= URL_ESCAPE_PERCENT as DWORD;
    }
    if dwFlags & ICU_ENCODE_SPACES_ONLY as DWORD != 0 {
        dwUrlFlags |= URL_ESCAPE_SPACES_ONLY as DWORD;
    }
    /* Flip this bit to correspond to URL_ESCAPE_UNSAFE */
    if dwFlags & ICU_NO_ENCODE as DWORD != 0 {
        dwUrlFlags ^= URL_ESCAPE_UNSAFE as DWORD;
    }
    if dwFlags & ICU_NO_META as DWORD != 0 {
        dwUrlFlags |= URL_NO_META as DWORD;
    }
    return dwUrlFlags;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCanonicalizeUrlA(
    lpszUrl: LPCSTR,
    lpszBuffer: LPSTR,
    lpdwBufferLength: LPDWORD,
    mut dwFlags: DWORD,
) -> BOOL {
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%s, %p, %p, 0x%08lx) buffer length: %ld\n", debugstr_a(lpszUrl as *const i8), lpszBuffer, lpdwBufferLength, dwFlags, if !lpdwBufferLength.is_null() { *lpdwBufferLength } else { -(1i32) as DWORD });
    dwFlags = convert_url_canonicalization_flags(dwFlags);
    hr = UrlCanonicalizeA(lpszUrl, lpszBuffer, lpdwBufferLength, dwFlags);
    if hr == E_POINTER {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
    }
    if hr == E_INVALIDARG {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
    }
    return (hr == S_OK) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCanonicalizeUrlW(
    lpszUrl: LPCWSTR,
    lpszBuffer: LPWSTR,
    lpdwBufferLength: LPDWORD,
    mut dwFlags: DWORD,
) -> BOOL {
    let mut hr: HRESULT;

    WINE_TRACE!("(%s, %p, %p, 0x%08lx) buffer length: %ld\n", debugstr_w(lpszUrl as *const WCHAR), lpszBuffer, lpdwBufferLength, dwFlags, if !lpdwBufferLength.is_null() { *lpdwBufferLength } else { -(1i32) as DWORD });

    dwFlags = convert_url_canonicalization_flags(dwFlags);
    hr = UrlCanonicalizeW(lpszUrl, lpszBuffer, lpdwBufferLength, dwFlags);
    if hr == E_POINTER {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
    }
    if hr == E_INVALIDARG {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
    }

    return (hr == S_OK) as i32;
}

unsafe extern "C" fn set_status_callback(
    lpwh: *mut object_header_t,
    callback: INTERNET_STATUS_CALLBACK,
    unicode: BOOL,
) -> INTERNET_STATUS_CALLBACK {
    let mut ret: INTERNET_STATUS_CALLBACK;

    if unicode != 0 {
        (*lpwh).dwInternalFlags |= INET_CALLBACKW as DWORD;
    } else {
        (*lpwh).dwInternalFlags &= !(INET_CALLBACKW as DWORD);
    }

    ret = (*lpwh).lpfnStatusCB;
    (*lpwh).lpfnStatusCB = callback;

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetStatusCallbackA(
    mut hInternet: HINTERNET,
    mut lpfnIntCB: INTERNET_STATUS_CALLBACK,
) -> INTERNET_STATUS_CALLBACK {
    let mut retVal: INTERNET_STATUS_CALLBACK;
    let mut lpwh: *mut object_header_t = core::ptr::null_mut();

    TRACE!("%p\n", hInternet);

    lpwh = get_handle_object(hInternet);
    if lpwh.is_null() {
        return INTERNET_INVALID_STATUS_CALLBACK();
    }

    retVal = set_status_callback(lpwh, lpfnIntCB, (FALSE) as BOOL);

    WININET_Release(lpwh);
    return retVal;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetStatusCallbackW(
    mut hInternet: HINTERNET,
    mut lpfnIntCB: INTERNET_STATUS_CALLBACK,
) -> INTERNET_STATUS_CALLBACK {
    let mut retVal: INTERNET_STATUS_CALLBACK = None;
    let mut lpwh: *mut object_header_t = core::ptr::null_mut();
    WINE_TRACE!("%p\n", hInternet);
    lpwh = get_handle_object(hInternet);
    if lpwh.is_null() {
        return INTERNET_INVALID_STATUS_CALLBACK();
    }
    retVal = set_status_callback(lpwh, lpfnIntCB, (TRUE) as BOOL);
    WININET_Release(lpwh);
    return retVal;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetFilePointer(
    hFile: HINTERNET,
    lDistanceToMove: LONG,
    pReserved: PVOID,
    dwMoveContext: DWORD,
    dwContext: DWORD_PTR,
) -> DWORD {
    let mut hdr: *mut object_header_t = core::ptr::null_mut();
    let mut res: DWORD;

    hdr = get_handle_object(hFile);
    if hdr.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return INVALID_SET_FILE_POINTER;
    }

    if (*(*hdr).vtbl).SetFilePointer.is_some() {
        res = (*(*hdr).vtbl)
            .SetFilePointer
            .unwrap_unchecked()(hdr, lDistanceToMove, dwMoveContext);
    } else {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        res = INVALID_SET_FILE_POINTER;
    }

    WININET_Release(hdr);
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn InternetWriteFile(
    hFile: HINTERNET,
    lpBuffer: LPCVOID,
    dwNumOfBytesToWrite: DWORD,
    lpdwNumOfBytesWritten: LPDWORD,
) -> BOOL {
    let mut lpwh: *mut object_header_t = core::ptr::null_mut();
    let mut res: BOOL = 0;

    lpwh = get_handle_object(hFile);
    if lpwh.is_null() {
        WARN!("Invalid handle\n");
        SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    if (*(*lpwh).vtbl).WriteFile.is_some() {
        res = (*(*lpwh).vtbl)
            .WriteFile
            .unwrap_unchecked()(
            lpwh,
            lpBuffer,
            dwNumOfBytesToWrite,
            lpdwNumOfBytesWritten,
        ) as BOOL;
    } else {
        WARN!("No Writefile method.\n");
        res = (ERROR_INVALID_HANDLE as i32);
    }

    WININET_Release(lpwh);

    if res != (ERROR_SUCCESS as BOOL) {
        SetLastError(res as DWORD);
    }
    return (res == (ERROR_SUCCESS as BOOL)) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetReadFile(
    hFile: HINTERNET,
    lpBuffer: LPVOID,
    dwNumOfBytesToRead: DWORD,
    pdwNumOfBytesRead: LPDWORD,
) -> BOOL {
    let mut hdr: *mut object_header_t = core::ptr::null_mut();
    let mut res: DWORD = ERROR_INTERNET_INCORRECT_HANDLE_TYPE;

    if lpBuffer.is_null() || pdwNumOfBytesRead.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
        if !pdwNumOfBytesRead.is_null() {
            *pdwNumOfBytesRead = 0;
        }
        return (FALSE) as BOOL;
    }

    hdr = get_handle_object(hFile);
    if hdr.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }

    if (*(*hdr).vtbl).ReadFile.is_some() {
        res = (*(*hdr).vtbl).ReadFile.unwrap_unchecked()(
            hdr,
            lpBuffer,
            dwNumOfBytesToRead,
            pdwNumOfBytesRead,
            0,
            0,
        );
        if res == ERROR_IO_PENDING {
            *pdwNumOfBytesRead = 0;
        }
    }

    WININET_Release(hdr);

    SetLastError(res);
    return (res == ERROR_SUCCESS) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetReadFileExA(
    hFile: HINTERNET,
    lpBuffersOut: LPINTERNET_BUFFERSA,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut hdr: *mut object_header_t = core::ptr::null_mut::<object_header_t>();
    let mut res: DWORD = ERROR_INTERNET_INCORRECT_HANDLE_TYPE;
    WINE_TRACE!("(%p %p 0x%lx 0x%Ix)\n", hFile, lpBuffersOut, dwFlags, dwContext);
    if (*lpBuffersOut).dwStructSize as usize
        != ::core::mem::size_of::<INTERNET_BUFFERSA>() as usize
    {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    hdr = get_handle_object(hFile);
    if hdr.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE);
        return (FALSE) as BOOL;
    }
    if (*(*hdr).vtbl).ReadFile.is_some() {
        res = (*(*hdr).vtbl).ReadFile.unwrap_unchecked()(
            hdr,
            (*lpBuffersOut).lpvBuffer as *mut ::core::ffi::c_void,
            (*lpBuffersOut).dwBufferLength,
            core::ptr::addr_of_mut!((*lpBuffersOut).dwBufferLength),
            dwFlags,
            dwContext,
        );
    }
    WININET_Release(hdr);
    WINE_TRACE!("-- %s (%lu, bytes read: %ld)\n", if res == 0 as DWORD { b"TRUE\0" as *const u8 as *const ::core::ffi::c_char } else { b"FALSE\0" as *const u8 as *const ::core::ffi::c_char }, res, (*lpBuffersOut).dwBufferLength);
    if res != ERROR_SUCCESS {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetReadFileExW(
    mut hFile: HINTERNET,
    mut lpBuffer: LPINTERNET_BUFFERSW,
    mut dwFlags: DWORD,
    mut dwContext: DWORD_PTR,
) -> BOOL {
    let mut hdr: *mut object_header_t = core::ptr::null_mut::<object_header_t>();
    let mut res: DWORD = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
    WINE_TRACE!("(%p %p 0x%lx 0x%Ix)\n", hFile, lpBuffer, dwFlags, dwContext);
    if lpBuffer.is_null()
        || (*lpBuffer).dwStructSize as usize
            != ::core::mem::size_of::<_INTERNET_BUFFERSW>() as usize
    {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }
    hdr = get_handle_object(hFile);
    if hdr.is_null() {
        INTERNET_SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return FALSE as BOOL;
    }
    if (*(*hdr).vtbl).ReadFile.is_some() {
        res = (*(*hdr).vtbl).ReadFile.unwrap_unchecked()(
            hdr,
            (*lpBuffer).lpvBuffer as *mut ::core::ffi::c_void,
            (*lpBuffer).dwBufferLength,
            &raw mut (*lpBuffer).dwBufferLength,
            dwFlags,
            dwContext,
        );
    }
    WININET_Release(hdr);
    WINE_TRACE!("-- %s (%lu, bytes read: %ld)\n", if res == 0 as DWORD { b"TRUE\0" as *const u8 as *const ::core::ffi::c_char } else { b"FALSE\0" as *const u8 as *const ::core::ffi::c_char }, res, (*lpBuffer).dwBufferLength);
    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

unsafe extern "C" fn get_adapters() -> *mut IP_ADAPTER_ADDRESSES {
    let mut err: ULONG = 0;
    let mut size: ULONG = 1024 as ULONG;
    let mut flags: ULONG = (GAA_FLAG_SKIP_ANYCAST
        | GAA_FLAG_SKIP_MULTICAST
        | GAA_FLAG_SKIP_DNS_SERVER
        | GAA_FLAG_SKIP_FRIENDLY_NAME) as ULONG;
    let mut tmp: *mut IP_ADAPTER_ADDRESSES = ::core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
    let mut ret: *mut IP_ADAPTER_ADDRESSES = ::core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();

    ret = malloc(size as size_t) as *mut IP_ADAPTER_ADDRESSES;
    if ret.is_null() {
        return ::core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
    }
    err = GetAdaptersAddresses(
        AF_UNSPEC as ULONG,
        flags,
        core::ptr::null_mut(),
        ret as PIP_ADAPTER_ADDRESSES,
        core::ptr::addr_of_mut!(size),
    );
    while err == ERROR_BUFFER_OVERFLOW as ULONG {
        tmp = realloc(ret as *mut ::core::ffi::c_void, size as size_t) as *mut IP_ADAPTER_ADDRESSES;
        if tmp.is_null() {
            break;
        }
        ret = tmp;
        err = GetAdaptersAddresses(
            AF_UNSPEC as ULONG,
            flags,
            core::ptr::null_mut(),
            ret as PIP_ADAPTER_ADDRESSES,
            core::ptr::addr_of_mut!(size),
        );
    }
    if err == ERROR_SUCCESS as ULONG {
        return ret;
    }
    free(ret as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
}

unsafe extern "C" fn detect_proxy_autoconfig_url_dhcp() -> *mut WCHAR {
    let mut adapters: *mut IP_ADAPTER_ADDRESSES = ::core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
    let mut ptr: *mut IP_ADAPTER_ADDRESSES = ::core::ptr::null_mut::<IP_ADAPTER_ADDRESSES>();
    let mut send_params: DHCPCAPI_PARAMS_ARRAY = _DHCPCAPI_PARAMS_ARARAY {
        nParams: 0,
        Params: ::core::ptr::null_mut::<_DHCPAPI_PARAMS>(),
    };
    let mut recv_params: DHCPCAPI_PARAMS_ARRAY = _DHCPCAPI_PARAMS_ARARAY {
        nParams: 0,
        Params: ::core::ptr::null_mut::<_DHCPAPI_PARAMS>(),
    };
    let mut param: DHCPCAPI_PARAMS = _DHCPAPI_PARAMS {
        Flags: 0,
        OptionId: 0,
        IsVendor: 0,
        Data: ::core::ptr::null_mut::<BYTE>(),
        nBytesData: 0,
    };
    let mut name: [WCHAR; (MAX_ADAPTER_NAME_LENGTH + 1) as _] =
        [0; (MAX_ADAPTER_NAME_LENGTH + 1) as _];
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut err: DWORD = 0;
    let mut size: DWORD = 0;
    let mut tmp: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut buf: *mut BYTE = ::core::ptr::null_mut::<BYTE>();

    'done: {
        adapters = get_adapters();
        if adapters.is_null() {
            return ::core::ptr::null_mut::<WCHAR>();
        }
        memset(
            &raw mut send_params as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<DHCPCAPI_PARAMS_ARRAY>() as size_t,
        );
        memset(
            &raw mut param as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<DHCPCAPI_PARAMS>() as size_t,
        );
        param.OptionId = OPTION_MSFT_IE_PROXY as ULONG;
        recv_params.nParams = 1 as ULONG;
        recv_params.Params = &raw mut param as LPDHCPCAPI_PARAMS;

        ptr = adapters;
        'adapters: while !ptr.is_null() {
            'iter: {
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*ptr).AdapterName as LPCSTR,
                    -(1 as ::core::ffi::c_int),
                    &raw mut name as LPWSTR,
                    ARRAY_SIZE!(name) as ::core::ffi::c_int,
                );

                if (*ptr).IfType == IF_TYPE_SOFTWARE_LOOPBACK as DWORD {
                    break 'iter;
                }
                /* FIXME: also skip adapters where DHCP is disabled */

                size = 256 as DWORD;
                buf = malloc(size as size_t) as *mut BYTE;
                if buf.is_null() {
                    break 'done;
                }
                err = DhcpRequestParams(
                    DHCPCAPI_REQUEST_SYNCHRONOUS as DWORD,
                    ::core::ptr::null_mut(),
                    &raw mut name as *mut WCHAR,
                    ::core::ptr::null_mut(),
                    send_params,
                    recv_params,
                    buf,
                    &raw mut size,
                    ::core::ptr::null_mut(),
                );
                while err == ERROR_MORE_DATA as DWORD {
                    tmp = realloc(buf as *mut ::core::ffi::c_void, size as size_t)
                        as *mut BYTE;
                    if tmp.is_null() {
                        break 'done;
                    }
                    buf = tmp;
                    err = DhcpRequestParams(
                        DHCPCAPI_REQUEST_SYNCHRONOUS as DWORD,
                        ::core::ptr::null_mut(),
                        &raw mut name as *mut WCHAR,
                        ::core::ptr::null_mut(),
                        send_params,
                        recv_params,
                        buf,
                        &raw mut size,
                        ::core::ptr::null_mut(),
                    );
                }
                if err == ERROR_SUCCESS as DWORD && param.nBytesData != 0 {
                    let mut len: ::core::ffi::c_int = MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        param.Data as LPCSTR,
                        param.nBytesData as ::core::ffi::c_int,
                        ::core::ptr::null_mut(),
                        0 as ::core::ffi::c_int,
                    );
                    ret = malloc(
                        ((len + 1 as ::core::ffi::c_int) as size_t)
                            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                    ) as *mut WCHAR;
                    if !ret.is_null() {
                        MultiByteToWideChar(
                            CP_ACP as UINT,
                            0 as DWORD,
                            param.Data as LPCSTR,
                            param.nBytesData as ::core::ffi::c_int,
                            ret as LPWSTR,
                            len,
                        );
                        *ret.offset(len as isize) = 0 as WCHAR;
                    }
                    break 'adapters;
                }
                free(buf as *mut ::core::ffi::c_void);
                buf = ::core::ptr::null_mut::<BYTE>();
            }
            ptr = (*ptr).Next as *mut IP_ADAPTER_ADDRESSES;
        }
    }
    free(buf as *mut ::core::ffi::c_void);
    free(adapters as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn get_computer_name(
    mut format: COMPUTER_NAME_FORMAT,
) -> *mut ::core::ffi::c_char {
    let mut ret: *mut ::core::ffi::c_char = core::ptr::null_mut::<::core::ffi::c_char>();
    let mut size: DWORD = 0 as DWORD;

    GetComputerNameExA(format, core::ptr::null_mut::<CHAR>(), core::ptr::addr_of_mut!(size));
    if GetLastError() != ERROR_MORE_DATA as DWORD {
        return core::ptr::null_mut::<::core::ffi::c_char>();
    }
    ret = malloc(size as size_t) as *mut ::core::ffi::c_char;
    if ret.is_null() {
        return core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if GetComputerNameExA(format, ret as LPSTR, core::ptr::addr_of_mut!(size)) == 0 {
        free(ret as *mut ::core::ffi::c_void);
        return core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return ret;
}

unsafe extern "C" fn is_domain_suffix(
    mut domain: *const ::core::ffi::c_char,
    mut suffix: *const ::core::ffi::c_char,
) -> BOOL {
    let mut len_domain: ::core::ffi::c_int = strlen(domain) as ::core::ffi::c_int;
    let mut len_suffix: ::core::ffi::c_int = strlen(suffix) as ::core::ffi::c_int;
    if len_suffix > len_domain {
        return (FALSE) as BOOL;
    }
    if stricmp(
        domain
            .offset(len_domain as isize)
            .offset(-(len_suffix as isize)),
        suffix,
    ) == 0
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn reverse_lookup(ai: *const addrinfo, hostname: *mut ::core::ffi::c_char, len: size_t) -> ::core::ffi::c_int {
    return getnameinfo((*ai).ai_addr, (*ai).ai_addrlen as socklen_t, hostname as PCHAR, len as DWORD, ::core::ptr::null_mut::<CHAR>(), 0 as DWORD, 0 as INT) as ::core::ffi::c_int;
}

unsafe extern "C" fn build_wpad_url(
    mut hostname: *const ::core::ffi::c_char,
    mut ai: *const addrinfo,
) -> *mut WCHAR {
    let mut name: [::core::ffi::c_char; (NI_MAXHOST) as _] = [0; (NI_MAXHOST) as _];
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut p: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: ::core::ffi::c_int = 0;
    while !ai.is_null() && (*ai).ai_family != (AF_INET as i32) && (*ai).ai_family != (AF_INET6 as i32) {
        ai = (*ai).ai_next;
    }
    if ai.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    if reverse_lookup(
        ai,
        &raw mut name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; (NI_MAXHOST) as _]>() as size_t,
    ) == 0
    {
        hostname = &raw mut name as *mut ::core::ffi::c_char;
    }
    len = (lstrlenW(RUSTCONV_WSTR_31DA8B28DF2D.as_ptr()) as size_t)
        .wrapping_add(strlen(hostname) as size_t)
        .wrapping_add(lstrlenW(RUSTCONV_WSTR_F614C7CCE53E.as_ptr()) as size_t) as ::core::ffi::c_int;
    p = GlobalAlloc(
        0 as UINT,
        ((len + 1 as ::core::ffi::c_int) as SIZE_T)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as *mut WCHAR;
    ret = p;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    lstrcpyW(p as LPWSTR, RUSTCONV_WSTR_31DA8B28DF2D.as_ptr());
    p = p.offset(lstrlenW(RUSTCONV_WSTR_31DA8B28DF2D.as_ptr()) as isize);
    while *hostname != 0 {
        *p = *hostname as WCHAR;
        hostname = hostname.offset(1);
        p = p.offset(1);
    }
    lstrcpyW(p as LPWSTR, RUSTCONV_WSTR_F614C7CCE53E.as_ptr());
    return ret;
}

unsafe extern "C" fn detect_proxy_autoconfig_url_dns() -> *mut WCHAR {
    let mut fqdn: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut domain: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

    fqdn = get_computer_name(ComputerNamePhysicalDnsFullyQualified) as *mut ::core::ffi::c_char;
    if fqdn.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    domain = get_computer_name(ComputerNamePhysicalDnsDomain) as *mut ::core::ffi::c_char;
    if domain.is_null() {
        free(fqdn as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    p = fqdn;
    loop {
        p = strchr(p, '.' as i32);
        if !(!p.is_null()
            && is_domain_suffix(p.offset(1 as isize), domain) != 0)
        {
            break;
        }
        let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut ai: *mut addrinfo = ::core::ptr::null_mut::<addrinfo>();
        let mut hints: addrinfo = addrinfo {
            ai_flags: 0,
            ai_family: 0,
            ai_socktype: 0,
            ai_protocol: 0,
            ai_addrlen: 0,
            ai_canonname: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            ai_addr: ::core::ptr::null_mut::<sockaddr>(),
            ai_next: ::core::ptr::null_mut::<addrinfo>(),
        };
        let mut res: ::core::ffi::c_int = 0;

        name = malloc(
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
                .wrapping_add(strlen(p)),
        ) as *mut ::core::ffi::c_char;
        if name.is_null() {
            free(fqdn as *mut ::core::ffi::c_void);
            free(domain as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<WCHAR>();
        }
        strcpy(name, b"wpad\0" as *const u8 as *const ::core::ffi::c_char);
        strcat(name, p);
        memset(
            core::ptr::addr_of_mut!(hints) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<addrinfo>() as size_t,
        );
        hints.ai_flags = (AI_ALL | AI_DNS_ONLY) as i32;
        hints.ai_family = (AF_UNSPEC as i32);
        res = getaddrinfo(
            name as PCSTR,
            ::core::ptr::null::<CHAR>(),
            core::ptr::addr_of_mut!(hints),
            core::ptr::addr_of_mut!(ai),
        ) as ::core::ffi::c_int;
        if res == 0 {
            ret = build_wpad_url(name, ai);
            freeaddrinfo(ai as PADDRINFOA);
            if !ret.is_null() {
                TRACE!("returning %s\n", debugstr_w(ret));
                free(name as *mut ::core::ffi::c_void);
                break;
            }
        }
        free(name as *mut ::core::ffi::c_void);
        p = p.offset(1);
    }
    free(domain as *mut ::core::ffi::c_void);
    free(fqdn as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn get_proxy_autoconfig_url() -> *mut WCHAR {
    let mut ret: *mut WCHAR = detect_proxy_autoconfig_url_dhcp();
    if ret.is_null() {
        ret = detect_proxy_autoconfig_url_dns();
    }
    return ret;
}

unsafe extern "C" fn query_global_option(mut option: DWORD, mut buffer: *mut ::core::ffi::c_void, mut size: *mut DWORD, mut unicode: BOOL) -> DWORD {
    match option {
        INTERNET_OPTION_HTTP_VERSION => {
            if *size < core::mem::size_of::<HTTP_VERSION_INFO>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            (*(buffer as *mut HTTP_VERSION_INFO)).dwMajorVersion = 1 as DWORD;
            (*(buffer as *mut HTTP_VERSION_INFO)).dwMinorVersion = 1 as DWORD;
            *size = core::mem::size_of::<HTTP_VERSION_INFO>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_CONNECTED_STATE => {
            FIXME!("INTERNET_OPTION_CONNECTED_STATE: semi-stub\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = INTERNET_STATE_CONNECTED as ULONG;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_PROXY => {
            let mut ai: appinfo_t = core::mem::zeroed();
            let mut ret: BOOL = 0;
            memset(&raw mut ai as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, core::mem::size_of::<appinfo_t>() as usize);
            INTERNET_ConfigureProxy(&raw mut ai);
            ret = APPINFO_QueryOption(&raw mut ai.hdr, INTERNET_OPTION_PROXY as DWORD, buffer, size, unicode) as BOOL; /* FIXME */
            APPINFO_Destroy(&raw mut ai.hdr);
            return ret as DWORD;
        }
        INTERNET_OPTION_MAX_CONNS_PER_SERVER => {
            TRACE!("INTERNET_OPTION_MAX_CONNS_PER_SERVER\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = max_conns;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER => {
            TRACE!("INTERNET_OPTION_MAX_CONNS_1_0_SERVER\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = max_1_0_conns;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_SECURITY_FLAGS => {
            FIXME!("INTERNET_OPTION_SECURITY_FLAGS: Stub\n");
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_VERSION => {
            static INFO: INTERNET_VERSION_INFO = INTERNET_VERSION_INFO {
                dwMajorVersion: 1 as DWORD,
                dwMinorVersion: 2 as DWORD,
            };
            if *size < core::mem::size_of::<INTERNET_VERSION_INFO>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            memcpy(buffer, &raw const INFO as *const ::core::ffi::c_void, core::mem::size_of::<INTERNET_VERSION_INFO>() as usize);
            *size = core::mem::size_of::<INTERNET_VERSION_INFO>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_PER_CONNECTION_OPTION => {
            let mut url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
            let mut con: *mut INTERNET_PER_CONN_OPTION_LISTW = buffer as *mut INTERNET_PER_CONN_OPTION_LISTW;
            let mut conA: *mut INTERNET_PER_CONN_OPTION_LISTA = buffer as *mut INTERNET_PER_CONN_OPTION_LISTA;
            let mut res: DWORD = ERROR_SUCCESS as DWORD;
            let mut i: DWORD;
            let mut pi: proxyinfo_t = core::mem::zeroed();
            let mut ret: LONG;

            ret = INTERNET_LoadProxySettings(&raw mut pi);
            if ret != 0 {
                return ret as DWORD;
            }

            if *size < core::mem::size_of::<INTERNET_PER_CONN_OPTION_LISTW>() as DWORD {
                FreeProxyInfo(&raw mut pi);
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            if (pi.flags & PROXY_TYPE_AUTO_DETECT as DWORD) != 0 {
                url = get_proxy_autoconfig_url();
            }

            i = 0 as DWORD;
            while i < (*con).dwOptionCount {
                let mut optionW: *mut INTERNET_PER_CONN_OPTIONW = (*con).pOptions.offset(i as isize);
                let mut optionA: *mut INTERNET_PER_CONN_OPTIONA = (*conA).pOptions.offset(i as isize);

                match (*optionW).dwOption {
                    INTERNET_PER_CONN_FLAGS => {
                        (*optionW).Value.dwValue = pi.flags;
                    }
                    INTERNET_PER_CONN_PROXY_SERVER => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(pi.proxy) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(pi.proxy) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_PROXY_BYPASS => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(pi.proxyBypass) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(pi.proxyBypass) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_URL => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(pi.autoconf_url) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(pi.autoconf_url) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_AUTODISCOVERY_FLAGS => {
                        (*optionW).Value.dwValue = AUTO_PROXY_FLAG_ALWAYS_DETECT as DWORD;
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_URL => {
                        if unicode != 0 {
                            (*optionW).Value.pszValue = copy_optionW(url) as LPWSTR;
                        } else {
                            (*optionA).Value.pszValue = copy_optionA(url) as LPSTR;
                        }
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_SECONDARY_URL | INTERNET_PER_CONN_AUTOCONFIG_RELOAD_DELAY_MINS | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_TIME => {
                        FIXME!("Unhandled dwOption %ld\n", (*optionW).dwOption);
                        memset(&raw mut (*optionW).Value as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, core::mem::size_of::<_INTERNET_PER_CONN_OPTIONW__bindgen_ty_1>() as usize);
                    }
                    INTERNET_PER_CONN_FLAGS_UI => {
                        WARN!("Unhandled dwOption %d\n", (*optionW).dwOption);
                    }
                    _ => {
                        FIXME!("Unknown dwOption %ld\n", (*optionW).dwOption);
                        res = ERROR_INVALID_PARAMETER as DWORD;
                    }
                }
                i = i.wrapping_add(1);
            }
            free(url as *mut ::core::ffi::c_void);
            FreeProxyInfo(&raw mut pi);

            return res;
        }
        INTERNET_OPTION_REQUEST_FLAGS | INTERNET_OPTION_USER_AGENT => {
            *size = 0 as DWORD;
            return ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
        }
        INTERNET_OPTION_POLICY => {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        INTERNET_OPTION_CONNECT_TIMEOUT => {
            TRACE!("INTERNET_OPTION_CONNECT_TIMEOUT\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = connect_timeout;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_SEND_TIMEOUT => {
            TRACE!("INTERNET_OPTION_SEND_TIMEOUT\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = send_timeout;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_RECEIVE_TIMEOUT => {
            TRACE!("INTERNET_OPTION_RECEIVE_TIMEOUT\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = receive_timeout;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_DATA_SEND_TIMEOUT => {
            TRACE!("INTERNET_OPTION_DATA_SEND_TIMEOUT\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = data_send_timeout;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_DATA_RECEIVE_TIMEOUT => {
            TRACE!("INTERNET_OPTION_DATA_RECEIVE_TIMEOUT\n");
            if *size < core::mem::size_of::<ULONG>() as DWORD {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            *(buffer as *mut ULONG) = data_receive_timeout;
            *size = core::mem::size_of::<ULONG>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }
        _ => {}
    }

    FIXME!("Stub for %ld\n", option);
    return ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn INET_QueryOption(
    hdr: *mut object_header_t,
    option: DWORD,
    buffer: *mut core::ffi::c_void,
    size: *mut DWORD,
    unicode: BOOL,
) -> DWORD {
    match option {
        INTERNET_OPTION_CONTEXT_VALUE => {
            if size.is_null() {
                return ERROR_INVALID_PARAMETER as DWORD;
            }

            if (*size as usize) < core::mem::size_of::<DWORD_PTR>() as usize {
                *size = core::mem::size_of::<DWORD_PTR>() as DWORD;
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }
            if buffer.is_null() {
                return ERROR_INVALID_PARAMETER as DWORD;
            }

            *(buffer as *mut DWORD_PTR) = (*hdr).dwContext;
            *size = core::mem::size_of::<DWORD_PTR>() as DWORD;
            return ERROR_SUCCESS as DWORD;
        }

        INTERNET_OPTION_REQUEST_FLAGS => {
            WARN!("INTERNET_OPTION_REQUEST_FLAGS\n");
            *size = core::mem::size_of::<DWORD>() as DWORD;
            return ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
        }

        INTERNET_OPTION_MAX_CONNS_PER_SERVER | INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER => {
            WARN!("Called on global option %lu\n", option);
            return ERROR_INTERNET_INVALID_OPERATION as DWORD;
        }

        INTERNET_OPTION_CONNECT_TIMEOUT => {
            TRACE!("INTERNET_OPTION_CONNECT_TIMEOUT\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *(buffer as *mut ULONG) = (*hdr).connect_timeout;
            *size = core::mem::size_of::<ULONG>() as DWORD;

            return ERROR_SUCCESS as DWORD;
        }

        INTERNET_OPTION_SEND_TIMEOUT => {
            TRACE!("INTERNET_OPTION_SEND_TIMEOUT\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<ULONG>() as DWORD;
            *(buffer as *mut ULONG) = (*hdr).send_timeout;
            return ERROR_SUCCESS as DWORD;
        }

        INTERNET_OPTION_RECEIVE_TIMEOUT => {
            TRACE!("INTERNET_OPTION_RECEIVE_TIMEOUT\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<ULONG>() as DWORD;
            *(buffer as *mut ULONG) = (*hdr).receive_timeout;
            return ERROR_SUCCESS as DWORD;
        }

        INTERNET_OPTION_DATA_SEND_TIMEOUT => {
            TRACE!("INTERNET_OPTION_DATA_SEND_TIMEOUT\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<ULONG>() as DWORD;
            *(buffer as *mut ULONG) = (*hdr).data_send_timeout;
            return ERROR_SUCCESS as DWORD;
        }

        INTERNET_OPTION_DATA_RECEIVE_TIMEOUT => {
            TRACE!("INTERNET_OPTION_DATA_RECEIVE_TIMEOUT\n");

            if (*size as usize) < core::mem::size_of::<ULONG>() as usize {
                return ERROR_INSUFFICIENT_BUFFER as DWORD;
            }

            *size = core::mem::size_of::<ULONG>() as DWORD;
            *(buffer as *mut ULONG) = (*hdr).data_receive_timeout;
            return ERROR_SUCCESS as DWORD;
        }

        _ => {}
    }

    /* FIXME: we shouldn't call it here */
    return query_global_option(option, buffer, size, unicode);
}

#[no_mangle]
pub unsafe extern "system" fn InternetQueryOptionW(
    hInternet: HINTERNET,
    dwOption: DWORD,
    lpBuffer: LPVOID,
    lpdwBufferLength: LPDWORD,
) -> BOOL {
    let mut hdr: *mut object_header_t = core::ptr::null_mut();
    let mut res: DWORD = ERROR_INVALID_HANDLE;

    TRACE!(
        "%p %ld %p %p\n",
        hInternet,
        dwOption,
        lpBuffer,
        lpdwBufferLength
    );

    if !hInternet.is_null() {
        hdr = get_handle_object(hInternet);
        if !hdr.is_null() {
            res = (*(*hdr).vtbl).QueryOption.unwrap_unchecked()(
                hdr,
                dwOption,
                lpBuffer as *mut core::ffi::c_void,
                lpdwBufferLength as *mut DWORD,
                (TRUE as i32),
            );
            WININET_Release(hdr);
        }
    } else {
        res = query_global_option(
            dwOption,
            lpBuffer as *mut core::ffi::c_void,
            lpdwBufferLength as *mut DWORD,
            (TRUE) as BOOL,
        );
    }

    if res != ERROR_SUCCESS {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn InternetQueryOptionA(
    mut hInternet: HINTERNET,
    mut dwOption: DWORD,
    mut lpBuffer: LPVOID,
    mut lpdwBufferLength: LPDWORD,
) -> BOOL {
    let mut hdr: *mut object_header_t = core::ptr::null_mut::<object_header_t>();
    let mut res: DWORD = ERROR_INVALID_HANDLE as DWORD;
    WINE_TRACE!("%p %ld %p %p\n", hInternet, dwOption, lpBuffer, lpdwBufferLength);
    if !hInternet.is_null() {
        hdr = get_handle_object(hInternet);
        if !hdr.is_null() {
            res = (*(*hdr).vtbl)
                .QueryOption
                .unwrap_unchecked()(
                hdr,
                dwOption,
                lpBuffer as *mut core::ffi::c_void,
                lpdwBufferLength as *mut DWORD,
                (FALSE as i32),
            );
            WININET_Release(hdr);
        }
    } else {
        res = query_global_option(
            dwOption,
            lpBuffer as *mut core::ffi::c_void,
            lpdwBufferLength as *mut DWORD,
            (FALSE) as BOOL,
        );
    }
    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn INET_SetOption(hdr: *mut object_header_t, option: DWORD, buf: *mut ::core::ffi::c_void, size: DWORD) -> DWORD {
    match option {
        INTERNET_OPTION_SETTINGS_CHANGED => {
            FIXME!("INTERNETOPTION_SETTINGS_CHANGED semi-stub\n");
            collect_connections(COLLECT_CONNECTIONS);
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_CALLBACK => {
            WARN!("Not settable option %lu\n", option);
            return ERROR_INTERNET_OPTION_NOT_SETTABLE;
        }
        INTERNET_OPTION_MAX_CONNS_PER_SERVER | INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER => {
            WARN!("Called on global option %lu\n", option);
            return ERROR_INTERNET_INVALID_OPERATION;
        }
        INTERNET_OPTION_REFRESH => {
            return ERROR_INTERNET_INCORRECT_HANDLE_TYPE;
        }
        INTERNET_OPTION_CONNECT_TIMEOUT => {
            if buf.is_null() || size as usize != core::mem::size_of::<ULONG>() as usize {
                return ERROR_INVALID_PARAMETER;
            }
            (*hdr).connect_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_SEND_TIMEOUT => {
            if buf.is_null() || size as usize != core::mem::size_of::<ULONG>() as usize {
                return ERROR_INVALID_PARAMETER;
            }
            (*hdr).send_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_RECEIVE_TIMEOUT => {
            if buf.is_null() || size as usize != core::mem::size_of::<ULONG>() as usize {
                return ERROR_INVALID_PARAMETER;
            }
            (*hdr).receive_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_DATA_SEND_TIMEOUT => {
            if buf.is_null() || size as usize != core::mem::size_of::<ULONG>() as usize {
                return ERROR_INVALID_PARAMETER;
            }
            (*hdr).data_send_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS;
        }
        INTERNET_OPTION_DATA_RECEIVE_TIMEOUT => {
            if buf.is_null() || size as usize != core::mem::size_of::<ULONG>() as usize {
                return ERROR_INVALID_PARAMETER;
            }
            (*hdr).data_receive_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS;
        }
        _ => {}
    }

    return ERROR_INTERNET_INVALID_OPTION;
}

unsafe extern "C" fn set_global_option(option: DWORD, buf: *mut c_void, size: DWORD) -> DWORD {
    match option {
        INTERNET_OPTION_CALLBACK => {
            WARN!("Not global option %lu\n", option);
            return ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
        }
        INTERNET_OPTION_MAX_CONNS_PER_SERVER => {
            TRACE!("INTERNET_OPTION_MAX_CONNS_PER_SERVER\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            max_conns = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER => {
            TRACE!("INTERNET_OPTION_MAX_CONNS_PER_1_0_SERVER\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            max_1_0_conns = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_CONNECT_TIMEOUT => {
            TRACE!("INTERNET_OPTION_CONNECT_TIMEOUT\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            connect_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_SEND_TIMEOUT => {
            TRACE!("INTERNET_OPTION_SEND_TIMEOUT\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            send_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_RECEIVE_TIMEOUT => {
            TRACE!("INTERNET_OPTION_RECEIVE_TIMEOUT\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            receive_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_DATA_SEND_TIMEOUT => {
            TRACE!("INTERNET_OPTION_DATA_SEND_TIMEOUT\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            data_send_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_DATA_RECEIVE_TIMEOUT => {
            TRACE!("INTERNET_OPTION_DATA_RECEIVE_TIMEOUT\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }
            if *(buf as *mut ULONG) == 0 {
                return ERROR_BAD_ARGUMENTS as DWORD;
            }

            data_receive_timeout = *(buf as *mut ULONG);
            return ERROR_SUCCESS as DWORD;
        }
        INTERNET_OPTION_SUPPRESS_BEHAVIOR => {
            FIXME!("INTERNET_OPTION_SUPPRESS_BEHAVIOR stub\n");

            if size as usize != ::core::mem::size_of::<ULONG>() as usize {
                return ERROR_INTERNET_BAD_OPTION_LENGTH as DWORD;
            }

            FIXME!("%08lx\n", *(buf as *mut ULONG));
            return ERROR_SUCCESS as DWORD;
        }
        _ => {}
    }

    return INET_SetOption(core::ptr::null_mut(), option, buf, size);
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetOptionW(
    mut hInternet: HINTERNET,
    mut dwOption: DWORD,
    mut lpBuffer: LPVOID,
    mut dwBufferLength: DWORD,
) -> BOOL {
    let mut lpwhh: *mut object_header_t = core::ptr::null_mut();
    let mut ret: BOOL = (TRUE as i32);
    let mut res: DWORD = 0;

    lpwhh = get_handle_object(hInternet);
    if !lpwhh.is_null() {
        res = ((*(*lpwhh).vtbl).SetOption.unwrap_unchecked())(
            lpwhh,
            dwOption,
            lpBuffer,
            dwBufferLength,
        );
    } else {
        res = set_global_option(dwOption, lpBuffer, dwBufferLength);
    }

    if res != ERROR_INTERNET_INVALID_OPTION {
        if !lpwhh.is_null() {
            WININET_Release(lpwhh);
        }

        if res != ERROR_SUCCESS {
            SetLastError(res);
        }

        return (res == ERROR_SUCCESS) as BOOL;
    }

    match dwOption {
        INTERNET_OPTION_HTTP_VERSION => {
            let mut pVersion: *mut HTTP_VERSION_INFO = lpBuffer as *mut HTTP_VERSION_INFO;
        }
        INTERNET_OPTION_ERROR_MASK => {
            if lpwhh.is_null() {
                SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE);
                return (FALSE) as BOOL;
            } else if (*(lpBuffer as *mut ULONG))
                & (!(INTERNET_ERROR_MASK_INSERT_CDROM | INTERNET_ERROR_MASK_COMBINED_SEC_CERT | INTERNET_ERROR_MASK_LOGIN_FAILURE_DISPLAY_ENTITY_BODY)) as ULONG
                != 0
            {
                SetLastError(ERROR_INVALID_PARAMETER);
                ret = (FALSE as i32);
            } else if dwBufferLength as usize != core::mem::size_of::<ULONG>() as usize {
                SetLastError(ERROR_INTERNET_BAD_OPTION_LENGTH);
                ret = (FALSE as i32);
            } else {
                (*lpwhh).ErrorMask = *(lpBuffer as *mut ULONG);
            }
        }
        INTERNET_OPTION_PROXY => {
            let mut info: *mut INTERNET_PROXY_INFOW = lpBuffer as *mut INTERNET_PROXY_INFOW;

            if lpBuffer.is_null()
                || (dwBufferLength as usize) < core::mem::size_of::<INTERNET_PROXY_INFOW>() as usize
            {
                SetLastError(ERROR_INVALID_PARAMETER);
                return (FALSE) as BOOL;
            }
            if hInternet.is_null() {
                EnterCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
                free_global_proxy();
                if (*info).dwAccessType == INTERNET_OPEN_TYPE_PROXY {
                    global_proxy.flags = PROXY_TYPE_PROXY;
                    global_proxy.proxy = wcsdup((*info).lpszProxy) as LPWSTR;
                    global_proxy.proxyBypass = wcsdup((*info).lpszProxyBypass) as LPWSTR;
                } else {
                    global_proxy.flags = PROXY_TYPE_DIRECT;
                    global_proxy.proxyBypass = core::ptr::null_mut();
                    global_proxy.proxy = global_proxy.proxyBypass;
                }
                LeaveCriticalSection(core::ptr::addr_of_mut!(WININET_cs));
            } else {
                SetLastError(ERROR_INTERNET_INVALID_OPTION);
                ret = (FALSE as i32);
            }
        }
        INTERNET_OPTION_CODEPAGE => {
            let mut codepage: ULONG = *(lpBuffer as *mut ULONG);
        }
        INTERNET_OPTION_REQUEST_PRIORITY => {
            let mut priority: ULONG = *(lpBuffer as *mut ULONG);
        }
        INTERNET_OPTION_RESET_URLCACHE_SESSION => {
            FIXME!("Option INTERNET_OPTION_RESET_URLCACHE_SESSION: STUB\n");
        }
        INTERNET_OPTION_END_BROWSER_SESSION => {
            FIXME!("Option INTERNET_OPTION_END_BROWSER_SESSION: semi-stub\n");
            free_cookie();
            free_authorization_cache();
        }
        INTERNET_OPTION_CONNECTED_STATE => {
            FIXME!("Option INTERNET_OPTION_CONNECTED_STATE: STUB\n");
        }
        INTERNET_OPTION_DISABLE_PASSPORT_AUTH => {
            TRACE!("Option INTERNET_OPTION_DISABLE_PASSPORT_AUTH: harmless stub, since not enabled\n");
        }
        INTERNET_OPTION_IGNORE_OFFLINE => {
            FIXME!("Option INTERNET_OPTION_IGNORE_OFFLINE: STUB\n");
        }
        INTERNET_OPTION_CONNECT_RETRIES => {
            let mut retries: ULONG = *(lpBuffer as *mut ULONG);
        }
        INTERNET_OPTION_CONTEXT_VALUE => {
            if lpwhh.is_null() {
                SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE);
                return (FALSE) as BOOL;
            }
            if lpBuffer.is_null() || dwBufferLength as usize != core::mem::size_of::<DWORD_PTR>() as usize {
                SetLastError(ERROR_INVALID_PARAMETER);
                ret = (FALSE as i32);
            } else {
                (*lpwhh).dwContext = *(lpBuffer as *mut DWORD_PTR);
            }
        }
        INTERNET_OPTION_SECURITY_FLAGS => {
            FIXME!("Option INTERNET_OPTION_SECURITY_FLAGS; STUB\n");
        }
        INTERNET_OPTION_DISABLE_AUTODIAL => {
            FIXME!("Option INTERNET_OPTION_DISABLE_AUTODIAL; STUB\n");
        }
        INTERNET_OPTION_HTTP_DECODING => {
            if lpwhh.is_null() {
                SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE);
                return (FALSE) as BOOL;
            }
            if lpBuffer.is_null() || dwBufferLength as usize != core::mem::size_of::<BOOL>() as usize {
                SetLastError(ERROR_INVALID_PARAMETER);
                ret = (FALSE as i32);
            } else {
                (*lpwhh).decoding = *(lpBuffer as *mut BOOL);
            }
        }
        INTERNET_OPTION_COOKIES_3RD_PARTY => {
            FIXME!("INTERNET_OPTION_COOKIES_3RD_PARTY; STUB\n");
            SetLastError(ERROR_INTERNET_INVALID_OPTION);
            ret = (FALSE as i32);
        }
        INTERNET_OPTION_SEND_UTF8_SERVERNAME_TO_PROXY => {
            FIXME!("INTERNET_OPTION_SEND_UTF8_SERVERNAME_TO_PROXY; STUB\n");
            SetLastError(ERROR_INTERNET_INVALID_OPTION);
            ret = (FALSE as i32);
        }
        INTERNET_OPTION_CODEPAGE_PATH => {
            FIXME!("INTERNET_OPTION_CODEPAGE_PATH; STUB\n");
            SetLastError(ERROR_INTERNET_INVALID_OPTION);
            ret = (FALSE as i32);
        }
        INTERNET_OPTION_CODEPAGE_EXTRA => {
            FIXME!("INTERNET_OPTION_CODEPAGE_EXTRA; STUB\n");
            SetLastError(ERROR_INTERNET_INVALID_OPTION);
            ret = (FALSE as i32);
        }
        INTERNET_OPTION_IDN => {
            FIXME!("INTERNET_OPTION_IDN; STUB\n");
            SetLastError(ERROR_INTERNET_INVALID_OPTION);
            ret = (FALSE as i32);
        }
        INTERNET_OPTION_POLICY => {
            SetLastError(ERROR_INVALID_PARAMETER);
            ret = (FALSE as i32);
        }
        INTERNET_OPTION_PER_CONNECTION_OPTION => {
            let mut con: *mut INTERNET_PER_CONN_OPTION_LISTW = lpBuffer as *mut INTERNET_PER_CONN_OPTION_LISTW;
            let mut res: LONG = 0;
            let mut i: u32 = 0;
            let mut pi: proxyinfo_t = proxyinfo_t {
                flags: 0,
                proxy: core::ptr::null_mut(),
                proxyBypass: core::ptr::null_mut(),
                proxyUsername: core::ptr::null_mut(),
                proxyPassword: core::ptr::null_mut(),
                autoconf_url: core::ptr::null_mut(),
            };

            if INTERNET_LoadProxySettings(core::ptr::addr_of_mut!(pi)) != 0 {
                return (FALSE) as BOOL;
            }

            i = 0;
            while (i as DWORD) < (*con).dwOptionCount {
                let mut option: *mut INTERNET_PER_CONN_OPTIONW = (*con).pOptions.offset(i as isize);

                match (*option).dwOption {
                    INTERNET_PER_CONN_PROXY_SERVER => {
                        free((pi.proxy).cast());
                        pi.proxy = wcsdup((*option).Value.pszValue) as LPWSTR;
                    }
                    INTERNET_PER_CONN_FLAGS => {
                        if ((*option).Value.dwValue & (!(PROXY_TYPE_PROXY | PROXY_TYPE_DIRECT) as DWORD)) != 0 {
                            FIXME!("Unhandled flags: 0x%lx\n", (*option).Value.dwValue);
                        }
                        pi.flags = (*option).Value.dwValue;
                    }
                    INTERNET_PER_CONN_PROXY_BYPASS => {
                        free((pi.proxyBypass).cast());
                        pi.proxyBypass = wcsdup((*option).Value.pszValue) as LPWSTR;
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_URL => {
                        free((pi.autoconf_url).cast());
                        pi.autoconf_url = wcsdup((*option).Value.pszValue) as LPWSTR;
                    }
                    INTERNET_PER_CONN_AUTODISCOVERY_FLAGS | INTERNET_PER_CONN_AUTOCONFIG_SECONDARY_URL | INTERNET_PER_CONN_AUTOCONFIG_RELOAD_DELAY_MINS | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_TIME | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_URL => {
                        FIXME!("Unhandled dwOption %ld\n", (*option).dwOption);
                    }
                    _ => {
                        FIXME!("Unknown dwOption %ld\n", (*option).dwOption);
                        SetLastError(ERROR_INVALID_PARAMETER);
                    }
                }
                i = i.wrapping_add(1);
            }

            res = INTERNET_SaveProxySettings(core::ptr::addr_of_mut!(pi));
            if res != 0 {
                SetLastError(res as DWORD);
            }

            FreeProxyInfo(core::ptr::addr_of_mut!(pi));

            ret = (res == (ERROR_SUCCESS as LONG)) as BOOL;
        }
        _ => {
            FIXME!("Option %ld STUB\n", dwOption);
            SetLastError(ERROR_INTERNET_INVALID_OPTION);
            ret = (FALSE as i32);
        }
    }

    if !lpwhh.is_null() {
        WININET_Release(lpwhh);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetOptionA(
    hInternet: HINTERNET,
    dwOption: DWORD,
    lpBuffer: LPVOID,
    dwBufferLength: DWORD,
) -> BOOL {
    let mut wbuffer: LPVOID = core::ptr::null_mut();
    let mut wlen: DWORD = 0;
    let mut r: BOOL = 0;
    match dwOption {
        INTERNET_OPTION_PROXY => {
            let pi: LPINTERNET_PROXY_INFOA = lpBuffer as LPINTERNET_PROXY_INFOA;
            let mut piw: LPINTERNET_PROXY_INFOW = core::ptr::null_mut();
            let mut proxlen: DWORD = 0;
            let mut prbylen: DWORD = 0;
            let mut prox: LPWSTR = core::ptr::null_mut();
            let mut prby: LPWSTR = core::ptr::null_mut();
            proxlen = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pi).lpszProxy,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;
            prbylen = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pi).lpszProxyBypass,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;
            wlen = (core::mem::size_of::<INTERNET_PROXY_INFOW>() as DWORD)
                .wrapping_add(proxlen)
                .wrapping_add(prbylen);
            wbuffer = malloc(
                (wlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
            ) as LPVOID;
            piw = wbuffer as LPINTERNET_PROXY_INFOW;
            (*piw).dwAccessType = (*pi).dwAccessType;
            prox = piw.offset(1 as isize) as LPWSTR;
            prby = prox.offset(proxlen.wrapping_add(1 as DWORD) as isize)
                as LPWSTR;
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pi).lpszProxy,
                -(1 as ::core::ffi::c_int),
                prox,
                proxlen as ::core::ffi::c_int,
            );
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                (*pi).lpszProxyBypass,
                -(1 as ::core::ffi::c_int),
                prby,
                prbylen as ::core::ffi::c_int,
            );
            (*piw).lpszProxy = prox as LPCWSTR;
            (*piw).lpszProxyBypass = prby as LPCWSTR;
        }
        INTERNET_OPTION_USER_AGENT
        | INTERNET_OPTION_USERNAME
        | INTERNET_OPTION_PASSWORD
        | INTERNET_OPTION_PROXY_USERNAME
        | INTERNET_OPTION_PROXY_PASSWORD => {
            wlen = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                lpBuffer as LPCSTR,
                -(1 as ::core::ffi::c_int),
                core::ptr::null_mut::<WCHAR>(),
                0 as ::core::ffi::c_int,
            ) as DWORD;
            wbuffer = malloc(
                (wlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
            ) as LPVOID;
            if wbuffer.is_null() {
                return (ERROR_OUTOFMEMORY) as BOOL;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                lpBuffer as LPCSTR,
                -(1 as ::core::ffi::c_int),
                wbuffer as LPWSTR,
                wlen as ::core::ffi::c_int,
            );
        }
        INTERNET_OPTION_PER_CONNECTION_OPTION => {
            let mut i: ::core::ffi::c_uint = 0;
            let mut listW: *mut INTERNET_PER_CONN_OPTION_LISTW = core::ptr::null_mut();
            let listA: *mut INTERNET_PER_CONN_OPTION_LISTA = lpBuffer as *mut INTERNET_PER_CONN_OPTION_LISTA;
            wlen = core::mem::size_of::<INTERNET_PER_CONN_OPTION_LISTW>() as DWORD;
            wbuffer = malloc(wlen as usize) as LPVOID;
            listW = wbuffer as *mut INTERNET_PER_CONN_OPTION_LISTW;

            (*listW).dwSize = core::mem::size_of::<INTERNET_PER_CONN_OPTION_LISTW>() as DWORD;
            if !(*listA).pszConnection.is_null() {
                wlen = MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*listA).pszConnection as LPCSTR,
                    -(1 as ::core::ffi::c_int),
                    core::ptr::null_mut::<WCHAR>(),
                    0 as ::core::ffi::c_int,
                ) as DWORD;
                (*listW).pszConnection = malloc(
                    (wlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                ) as LPWSTR;
                MultiByteToWideChar(
                    CP_ACP as UINT,
                    0 as DWORD,
                    (*listA).pszConnection as LPCSTR,
                    -(1 as ::core::ffi::c_int),
                    (*listW).pszConnection,
                    wlen as ::core::ffi::c_int,
                );
            } else {
                (*listW).pszConnection = core::ptr::null_mut::<WCHAR>();
            }
            (*listW).dwOptionCount = (*listA).dwOptionCount;
            (*listW).dwOptionError = (*listA).dwOptionError;
            (*listW).pOptions = malloc(
                (core::mem::size_of::<INTERNET_PER_CONN_OPTIONW>() as usize)
                    .wrapping_mul((*listA).dwOptionCount as usize),
            ) as LPINTERNET_PER_CONN_OPTIONW;

            i = 0 as ::core::ffi::c_uint;
            while (i as DWORD) < (*listA).dwOptionCount {
                let optA: *mut INTERNET_PER_CONN_OPTIONA = (*listA).pOptions.offset(i as isize);
                let optW: *mut INTERNET_PER_CONN_OPTIONW = (*listW).pOptions.offset(i as isize);

                (*optW).dwOption = (*optA).dwOption;

                match (*optA).dwOption {
                    INTERNET_PER_CONN_AUTOCONFIG_URL
                    | INTERNET_PER_CONN_PROXY_BYPASS
                    | INTERNET_PER_CONN_PROXY_SERVER
                    | INTERNET_PER_CONN_AUTOCONFIG_SECONDARY_URL
                    | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_URL => {
                        if !(*optA).Value.pszValue.is_null() {
                            wlen = MultiByteToWideChar(
                                CP_ACP as UINT,
                                0 as DWORD,
                                (*optA).Value.pszValue as LPCSTR,
                                -(1 as ::core::ffi::c_int),
                                core::ptr::null_mut::<WCHAR>(),
                                0 as ::core::ffi::c_int,
                            ) as DWORD;
                            (*optW).Value.pszValue = malloc(
                                (wlen as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
                            ) as LPWSTR;
                            MultiByteToWideChar(
                                CP_ACP as UINT,
                                0 as DWORD,
                                (*optA).Value.pszValue as LPCSTR,
                                -(1 as ::core::ffi::c_int),
                                (*optW).Value.pszValue,
                                wlen as ::core::ffi::c_int,
                            );
                        } else {
                            (*optW).Value.pszValue = core::ptr::null_mut::<WCHAR>();
                        }
                    }
                    INTERNET_PER_CONN_AUTODISCOVERY_FLAGS
                    | INTERNET_PER_CONN_FLAGS
                    | INTERNET_PER_CONN_AUTOCONFIG_RELOAD_DELAY_MINS => {
                        (*optW).Value.dwValue = (*optA).Value.dwValue;
                    }
                    INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_TIME => {
                        (*optW).Value.ftValue = (*optA).Value.ftValue;
                    }
                    _ => {
                        WARN!(
                            "Unknown PER_CONN dwOption: %ld, guessing at conversion to Wide\n",
                            (*optA).dwOption
                        );
                        (*optW).Value.dwValue = (*optA).Value.dwValue;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        _ => {
            wbuffer = lpBuffer;
            wlen = dwBufferLength;
        }
    }

    r = InternetSetOptionW(hInternet, dwOption, wbuffer, wlen);

    if lpBuffer != wbuffer {
        if dwOption == INTERNET_OPTION_PER_CONNECTION_OPTION as DWORD {
            let list: *mut INTERNET_PER_CONN_OPTION_LISTW = wbuffer as *mut INTERNET_PER_CONN_OPTION_LISTW;
            let mut i_0: ::core::ffi::c_uint = 0;
            i_0 = 0 as ::core::ffi::c_uint;
            while (i_0 as DWORD) < (*list).dwOptionCount {
                let opt: *mut INTERNET_PER_CONN_OPTIONW = (*list).pOptions.offset(i_0 as isize);
                match (*opt).dwOption {
                    INTERNET_PER_CONN_AUTOCONFIG_URL
                    | INTERNET_PER_CONN_PROXY_BYPASS
                    | INTERNET_PER_CONN_PROXY_SERVER
                    | INTERNET_PER_CONN_AUTOCONFIG_SECONDARY_URL
                    | INTERNET_PER_CONN_AUTOCONFIG_LAST_DETECT_URL => {
                        free((*opt).Value.pszValue as *mut ::core::ffi::c_void);
                    }
                    _ => {}
                }
                i_0 = i_0.wrapping_add(1);
            }
            free((*list).pOptions as *mut ::core::ffi::c_void);
        }
        free(wbuffer as *mut ::core::ffi::c_void);
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetOptionExA(hInternet: HINTERNET, dwOption: DWORD, lpBuffer: LPVOID, dwBufferLength: DWORD, dwFlags: DWORD) -> BOOL {
    FIXME!("Flags %08lx ignored\n", dwFlags);
    return InternetSetOptionA(hInternet, dwOption, lpBuffer, dwBufferLength);
}

#[no_mangle]
pub unsafe extern "system" fn InternetSetOptionExW(
    hInternet: HINTERNET,
    dwOption: DWORD,
    lpBuffer: LPVOID,
    dwBufferLength: DWORD,
    dwFlags: DWORD,
) -> BOOL {
    if dwFlags & !(ISO_VALID_FLAGS as DWORD) != 0 {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    return InternetSetOptionW(hInternet, dwOption, lpBuffer, dwBufferLength);
}

unsafe extern "C" fn is_time_digit(c: WCHAR) -> BOOL {
    return (c as i32 >= '0' as i32 && c as i32 <= '9' as i32) as i32;
}

#[no_mangle]
pub unsafe extern "system" fn InternetTimeFromSystemTimeA(time: *const SYSTEMTIME, format: DWORD, string: LPSTR, size: DWORD) -> BOOL {
    let mut ret: BOOL = 0;
    let mut stringW: [WCHAR; (INTERNET_RFC1123_BUFSIZE as _)] = [0; (INTERNET_RFC1123_BUFSIZE as _)];
    if time.is_null() || string.is_null() || format != INTERNET_RFC1123_FORMAT as DWORD {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return (FALSE) as BOOL;
    }
    if (size as usize) < (30usize).wrapping_mul(core::mem::size_of::<CHAR>()) {
        SetLastError(ERROR_INSUFFICIENT_BUFFER as DWORD);
        return (FALSE) as BOOL;
    }
    ret = InternetTimeFromSystemTimeW(
        time,
        format,
        core::ptr::addr_of_mut!(stringW) as LPWSTR,
        core::mem::size_of::<[WCHAR; (INTERNET_RFC1123_BUFSIZE as _)]>() as DWORD,
    );
    if ret != 0 {
        WideCharToMultiByte(
            CP_ACP as UINT,
            0 as DWORD,
            core::ptr::addr_of_mut!(stringW) as *mut WCHAR as LPCWSTR,
            -(1 as ::core::ffi::c_int),
            string,
            size as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetTimeFromSystemTimeW(
    time: *const SYSTEMTIME,
    format: DWORD,
    string: LPWSTR,
    size: DWORD,
) -> BOOL {
    WINE_TRACE!("%p 0x%08lx %p 0x%08lx\n", time, format, string, size);

    if time.is_null() || string.is_null() || format != INTERNET_RFC1123_FORMAT {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if size < INTERNET_RFC1123_BUFSIZE * core::mem::size_of::<WCHAR>() as u32 {
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return (FALSE) as BOOL;
    }

    _snwprintf(
        string,
        size as usize,
        RUSTCONV_WSTR_4C440532361C.as_ptr(),
        (&raw const WININET_wkday as *const WCHAR)
            .add(((*time).wDayOfWeek as usize) * 4),
        (*time).wDay as i32,
        (&raw const WININET_month as *const WCHAR).add(
            ((*time).wMonth as isize - (1 as isize)) as usize * 4,
        ),
        (*time).wYear as i32,
        (*time).wHour as i32,
        (*time).wMinute as i32,
        (*time).wSecond as i32,
    );

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetTimeToSystemTimeA(string: LPCSTR, time: *mut SYSTEMTIME, reserved: DWORD) -> BOOL {
    let mut ret: BOOL = (FALSE as i32);
    let mut stringW: *mut WCHAR;

    stringW = strdupAtoW(string);
    if !stringW.is_null() {
        ret = InternetTimeToSystemTimeW(stringW as LPCWSTR, time, reserved);
        free(stringW as *mut core::ffi::c_void);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetTimeToSystemTimeW(
    string: LPCWSTR,
    time: *mut SYSTEMTIME,
    reserved: DWORD,
) -> BOOL {
    let mut i: u32;
    let mut s: *const WCHAR = string as *const WCHAR;
    let mut end: *mut WCHAR = core::ptr::null_mut();

    if string.is_null() || time.is_null() {
        return FALSE as BOOL;
    }

    /* Windows does this too */
    GetSystemTime(time as LPSYSTEMTIME);

    /*  Convert an RFC1123 time such as 'Fri, 07 Jan 2005 12:06:35 GMT' into
     *  a SYSTEMTIME structure.
     */

    while *s != 0 && iswalpha(*s) == 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    if *s == 0 {
        return TRUE as BOOL;
    }
    (*time).wDayOfWeek = 7 as WORD;

    if iswalpha(*s) != 0 {
        if *s.offset(1 as isize) == 0
            || *s.offset(2 as isize) == 0
        {
            return TRUE as BOOL;
        }
        i = 0 as u32;
        while i < 7 as u32 {
            if wcsnicmp(
                (&raw const WININET_wkday as *const [WCHAR; 4]).offset(i as isize) as *const WCHAR,
                s,
                3 as size_t,
            ) == 0
            {
                (*time).wDayOfWeek = i as WORD;
                break;
            }
            i = i.wrapping_add(1);
        }
    } else if is_time_digit(*s) != 0 {
        (*time).wDayOfWeek =
            wcstol(s, &raw mut end, 10) as WORD;
        s = end;
    }
    if (*time).wDayOfWeek as i32 > 6 as i32 {
        return TRUE as BOOL;
    }

    while *s != 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    (*time).wDay =
        wcstol(s, &raw mut end, 10) as WORD;
    s = end;

    while *s != 0 && iswalpha(*s) == 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    if *s == 0 {
        return TRUE as BOOL;
    }
    (*time).wMonth = 0 as WORD;

    if iswalpha(*s) != 0 {
        if *s.offset(1 as isize) == 0
            || *s.offset(2 as isize) == 0
        {
            return TRUE as BOOL;
        }
        i = 0 as u32;
        while i < 12 as u32 {
            if wcsnicmp(
                (&raw const WININET_month as *const [WCHAR; 4]).offset(i as isize) as *const WCHAR,
                s,
                3 as size_t,
            ) == 0
            {
                (*time).wMonth = (i + 1 as u32) as WORD;
                break;
            }
            i = i.wrapping_add(1);
        }
    } else if is_time_digit(*s) != 0 {
        (*time).wMonth =
            wcstol(s, &raw mut end, 10) as WORD;
        s = end;
    }
    if (*time).wMonth as i32 == 0 as i32 {
        return TRUE as BOOL;
    }

    while *s != 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    if *s == 0 {
        return TRUE as BOOL;
    }
    (*time).wYear =
        wcstol(s, &raw mut end, 10) as WORD;
    s = end;

    while *s != 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    if *s == 0 {
        return TRUE as BOOL;
    }
    (*time).wHour =
        wcstol(s, &raw mut end, 10) as WORD;
    s = end;

    while *s != 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    if *s == 0 {
        return TRUE as BOOL;
    }
    (*time).wMinute =
        wcstol(s, &raw mut end, 10) as WORD;
    s = end;

    while *s != 0 && is_time_digit(*s) == 0 {
        s = s.offset(1);
    }
    if *s == 0 {
        return TRUE as BOOL;
    }
    (*time).wSecond =
        wcstol(s, &raw mut end, 10) as WORD;
    s = end;

    (*time).wMilliseconds = 0 as WORD;
    return TRUE as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCheckConnectionW(
    lpszUrl: LPCWSTR,
    dwFlags: DWORD,
    dwReserved: DWORD,
) -> BOOL {
    let mut rc: BOOL = (FALSE as i32);
    static PING: [CHAR; 11] =
        unsafe { ::core::mem::transmute::<[u8; 11], [CHAR; 11]>(*b"ping -c 1 \0") };
    static REDIRECT: [CHAR; 24] =
        unsafe { ::core::mem::transmute::<[u8; 24], [CHAR; 24]>(*b" >/dev/null 2>/dev/null\0") };
    let mut host: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut host_len: DWORD = 0;
    let mut port: INTERNET_PORT = 0;
    let mut status: core::ffi::c_int = -1;

    TRACE!(
        "(%s %lx %lx)\n",
        debugstr_w(lpszUrl as *const WCHAR),
        dwFlags,
        dwReserved
    );

    'end: {
        /*
         * Crack or set the Address
         */
        if lpszUrl.is_null() {
            /*
             * According to the doc we are supposed to use the ip for the next
             * server in the WnInet internal server database.
             */
            FIXME!("Unimplemented with URL of NULL\n");
            return (TRUE) as BOOL;
        } else {
            let mut components: URL_COMPONENTSW = URL_COMPONENTSW {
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

            components.dwHostNameLength = 1;

            if InternetCrackUrlW(
                lpszUrl,
                0,
                0,
                core::ptr::addr_of_mut!(components),
            ) == 0
            {
                break 'end;
            }

            host = components.lpszHostName;
            host_len = components.dwHostNameLength;
            port = components.nPort;

            TRACE!(
                "host name: %s port: %d\n",
                debugstr_wn(host, host_len as core::ffi::c_int),
                port as core::ffi::c_int
            );
        }

        if (dwFlags & FLAG_ICC_FORCE_CONNECTION) != 0 {
            let mut saddr: sockaddr_storage = sockaddr_storage {
                ss_family: 0,
                __ss_pad1: [0; 6],
                __ss_align: 0,
                __ss_pad2: [0; 112],
            };
            let mut sa_len: core::ffi::c_int =
                core::mem::size_of::<sockaddr_storage>() as core::ffi::c_int;
            let mut host_z: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
            let mut fd: core::ffi::c_int = 0;
            let mut b: BOOL = 0;

            host_z = strndupW(host, host_len as UINT);
            if host_z.is_null() {
                return (FALSE) as BOOL;
            }

            b = GetAddress(
                host_z,
                port,
                core::ptr::addr_of_mut!(saddr) as *mut SOCKADDR,
                core::ptr::addr_of_mut!(sa_len),
                core::ptr::null_mut::<core::ffi::c_char>(),
            );
            free(host_z as *mut core::ffi::c_void);
            if b == 0 {
                break 'end;
            }
            init_winsock();
            fd = socket(
                saddr.ss_family as core::ffi::c_int,
                (SOCK_STREAM as i32),
                0,
            ) as core::ffi::c_int;
            if fd != -1 {
                if connect(
                    fd as SOCKET,
                    core::ptr::addr_of_mut!(saddr) as *mut sockaddr,
                    sa_len,
                ) == 0
                {
                    rc = (TRUE as i32);
                }
                closesocket(fd as SOCKET);
            }
        } else {
            /*
             * Build our ping command
             */
            let mut command: *mut core::ffi::c_char =
                core::ptr::null_mut::<core::ffi::c_char>();

            len = WideCharToMultiByte(
                CP_UNIXCP,
                0,
                host as LPCWSTR,
                host_len as core::ffi::c_int,
                core::ptr::null_mut::<CHAR>(),
                0,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            ) as DWORD;

            command = malloc(
                strlen(core::ptr::addr_of!(PING) as *const core::ffi::c_char)
                    .wrapping_add(len as usize)
                    .wrapping_add(
                        strlen(
                            core::ptr::addr_of!(REDIRECT) as *const core::ffi::c_char,
                        ),
                    )
                    .wrapping_add(1 as usize),
            ) as *mut core::ffi::c_char;
            strcpy(
                command,
                core::ptr::addr_of!(PING) as *const core::ffi::c_char,
            );
            WideCharToMultiByte(
                CP_UNIXCP,
                0,
                host as LPCWSTR,
                host_len as core::ffi::c_int,
                command.offset(
                    (core::mem::size_of::<[CHAR; 11]>() - 1 as usize)
                        as isize,
                ),
                len as core::ffi::c_int,
                core::ptr::null::<CHAR>(),
                core::ptr::null_mut::<BOOL>(),
            );
            strcpy(
                command
                    .offset(
                        (core::mem::size_of::<[CHAR; 11]>() - 1 as usize)
                            as isize,
                    )
                    .offset(len as isize),
                core::ptr::addr_of!(REDIRECT) as *const core::ffi::c_char,
            );

            TRACE!("Ping command is : %s\n", command);

            status = system(command);
            free(command as *mut core::ffi::c_void);

            TRACE!("Ping returned a code of %i\n", status);

            /* Ping return code of 0 indicates success */
            if status == 0 {
                rc = (TRUE as i32);
            }
        }
    }

    // End:
    if rc == (FALSE as BOOL) {
        INTERNET_SetLastError(ERROR_NOT_CONNECTED as DWORD);
    }

    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCheckConnectionA(lpszUrl: LPCSTR, dwFlags: DWORD, dwReserved: DWORD) -> BOOL {
    let mut url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut rc: BOOL = 0;
    if !lpszUrl.is_null() {
        url = strdupAtoW(lpszUrl);
        if url.is_null() {
            return (FALSE) as BOOL;
        }
    }
    rc = InternetCheckConnectionW(url as LPCWSTR, dwFlags, dwReserved);
    free(url as *mut core::ffi::c_void);
    return rc;
}

unsafe extern "C" fn INTERNET_InternetOpenUrlW(
    mut hIC: *mut appinfo_t,
    mut lpszUrl: LPCWSTR,
    mut lpszHeaders: LPCWSTR,
    mut dwHeadersLength: DWORD,
    mut dwFlags: DWORD,
    mut dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut urlComponents: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: ::core::mem::size_of::<URL_COMPONENTSW>() as DWORD,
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
    let mut host: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut user: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut pass: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut path: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut client: HINTERNET = core::ptr::null_mut();
    let mut client1: HINTERNET = core::ptr::null_mut();
    let mut res: DWORD = 0;
    WINE_TRACE!("(%p, %s, %s, %08lx, %08lx, %08Ix)\n", hIC, debugstr_w(lpszUrl as *const WCHAR), debugstr_w(lpszHeaders as *const WCHAR), dwHeadersLength, dwFlags, dwContext);
    urlComponents.dwHostNameLength = 1 as DWORD;
    urlComponents.dwUserNameLength = 1 as DWORD;
    urlComponents.dwPasswordLength = 1 as DWORD;
    urlComponents.dwUrlPathLength = 1 as DWORD;
    urlComponents.dwExtraInfoLength = 1 as DWORD;
    if InternetCrackUrlW(
        lpszUrl as *const WCHAR,
        lstrlenW(lpszUrl) as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(urlComponents),
    ) == 0
    {
        return core::ptr::null_mut();
    }
    if (urlComponents.nScheme as ::core::ffi::c_int == INTERNET_SCHEME_HTTP as ::core::ffi::c_int
        || urlComponents.nScheme as ::core::ffi::c_int
            == INTERNET_SCHEME_HTTPS as ::core::ffi::c_int)
        && urlComponents.dwExtraInfoLength != 0
    {
        (urlComponents
            .lpszUrlPath
            .offset(urlComponents.dwUrlPathLength as isize)
            == urlComponents.lpszExtraInfo
            || {
                assert!(
                    urlComponents
                        .lpszUrlPath
                        .offset(urlComponents.dwUrlPathLength as isize)
                        == urlComponents.lpszExtraInfo,
                );
                0 as ::core::ffi::c_int != 0
            }) as ::core::ffi::c_int;
        urlComponents.dwUrlPathLength = urlComponents
            .dwUrlPathLength
            .wrapping_add(urlComponents.dwExtraInfoLength);
    }
    host = strndupW(
        urlComponents.lpszHostName as *const WCHAR,
        urlComponents.dwHostNameLength as UINT,
    );
    path = strndupW(
        urlComponents.lpszUrlPath as *const WCHAR,
        urlComponents.dwUrlPathLength as UINT,
    );
    if urlComponents.dwUserNameLength != 0 {
        user = strndupW(
            urlComponents.lpszUserName as *const WCHAR,
            urlComponents.dwUserNameLength as UINT,
        );
    }
    if urlComponents.dwPasswordLength != 0 {
        pass = strndupW(
            urlComponents.lpszPassword as *const WCHAR,
            urlComponents.dwPasswordLength as UINT,
        );
    }
    // fall: true when control would reach the fallthrough into the default arm
    let mut fall: bool = false;
    match urlComponents.nScheme as ::core::ffi::c_int {
        INTERNET_SCHEME_FTP => {
            client = FTP_Connect(
                hIC,
                host as LPCWSTR,
                urlComponents.nPort,
                user as LPCWSTR,
                pass as LPCWSTR,
                dwFlags,
                dwContext,
                INET_OPENURL as DWORD,
            );
            if client.is_null() {
                // break
            } else {
                client1 = FtpOpenFileW(
                    client,
                    path as LPCWSTR,
                    GENERIC_READ as DWORD,
                    dwFlags,
                    dwContext,
                );
                if client1.is_null() {
                    InternetCloseHandle(client);
                    // break
                } else {
                    // break
                }
            }
        }
        INTERNET_SCHEME_HTTP | INTERNET_SCHEME_HTTPS => {
            let mut accept: [LPCWSTR; 2] = [
                RUSTCONV_WSTR_7976BA3DA815.as_ptr(),
                ::core::ptr::null::<WCHAR>(),
            ];
            if urlComponents.nScheme as ::core::ffi::c_int
                == INTERNET_SCHEME_HTTPS as ::core::ffi::c_int
            {
                dwFlags |= INTERNET_FLAG_SECURE as DWORD;
            }
            res = HTTP_Connect(
                hIC,
                host as LPCWSTR,
                urlComponents.nPort,
                user as LPCWSTR,
                pass as LPCWSTR,
                dwFlags,
                dwContext,
                INET_OPENURL as DWORD,
                core::ptr::addr_of_mut!(client),
            );
            if res != ERROR_SUCCESS as DWORD {
                INTERNET_SetLastError(res);
                // break
            } else {
                client1 = HttpOpenRequestW(
                    client,
                    ::core::ptr::null::<WCHAR>(),
                    path as LPCWSTR,
                    ::core::ptr::null::<WCHAR>(),
                    ::core::ptr::null::<WCHAR>(),
                    core::ptr::addr_of_mut!(accept) as *mut LPCWSTR,
                    dwFlags,
                    dwContext,
                );
                if client1.is_null() {
                    InternetCloseHandle(client);
                    // break
                } else {
                    HttpAddRequestHeadersW(
                        client1,
                        lpszHeaders,
                        dwHeadersLength,
                        HTTP_ADDREQ_FLAG_ADD as DWORD,
                    );
                    if HttpSendRequestW(
                        client1,
                        ::core::ptr::null::<WCHAR>(),
                        0 as DWORD,
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                        0 as DWORD,
                    ) == 0
                        && GetLastError() != ERROR_IO_PENDING as DWORD
                    {
                        InternetCloseHandle(client1);
                        client1 = core::ptr::null_mut();
                        // break
                    } else {
                        // no break: falls through to the default arm
                        fall = true;
                    }
                }
            }
        }
        INTERNET_SCHEME_GOPHER | _ => {
            fall = true;
        }
    }
    if fall {
        SetLastError(ERROR_INTERNET_UNRECOGNIZED_SCHEME as DWORD);
    }
    WINE_TRACE!(" %p <--\n", client1);
    free(host as *mut ::core::ffi::c_void);
    free(path as *mut ::core::ffi::c_void);
    free(user as *mut ::core::ffi::c_void);
    free(pass as *mut ::core::ffi::c_void);
    return client1;
}

unsafe extern "C" fn AsyncInternetOpenUrlProc(hdr: *mut task_header_t) {
    let task: *mut open_url_task_t = hdr as *mut open_url_task_t;

    INTERNET_InternetOpenUrlW(
        (*task).hdr.hdr as *mut appinfo_t,
        (*task).url as LPCWSTR,
        (*task).headers as LPCWSTR,
        (*task).headers_len,
        (*task).flags,
        (*task).context,
    );
    free((*task).url as *mut core::ffi::c_void);
    free((*task).headers as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn InternetOpenUrlW(hInternet: HINTERNET, lpszUrl: LPCWSTR, lpszHeaders: LPCWSTR, dwHeadersLength: DWORD, dwFlags: DWORD, dwContext: DWORD_PTR) -> HINTERNET {
    let mut ret: HINTERNET = core::ptr::null_mut();
    let mut hIC: *mut appinfo_t = core::ptr::null_mut::<appinfo_t>();

    if ((TRACE_ON!(__wine_dbch_wininet)) != 0) {
        dump_INTERNET_FLAGS(dwFlags);
    }

    'lend: {
        if lpszUrl.is_null() {
            SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            break 'lend;
        }

        hIC = get_handle_object(hInternet) as *mut appinfo_t;
        if hIC.is_null()
            || (*hIC).hdr.htype as ::core::ffi::c_uint != WH_HINIT as ::core::ffi::c_uint
        {
            SetLastError(ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD);
            break 'lend;
        }

        if (*hIC).hdr.dwFlags & INTERNET_FLAG_ASYNC as DWORD != 0 {
            let mut task: *mut open_url_task_t = core::ptr::null_mut::<open_url_task_t>();

            task = alloc_async_task(
                &raw mut (*hIC).hdr,
                Some(AsyncInternetOpenUrlProc as unsafe extern "C" fn(*mut task_header_t) -> ()),
                core::mem::size_of::<open_url_task_t>() as size_t,
            ) as *mut open_url_task_t;
            (*task).url = wcsdup(lpszUrl as *const wchar_t) as *mut WCHAR;
            (*task).headers = wcsdup(lpszHeaders as *const wchar_t) as *mut WCHAR;
            (*task).headers_len = dwHeadersLength;
            (*task).flags = dwFlags;
            (*task).context = dwContext;

            INTERNET_AsyncCall(&raw mut (*task).hdr);
            SetLastError(ERROR_IO_PENDING as DWORD);
        } else {
            ret = INTERNET_InternetOpenUrlW(hIC, lpszUrl, lpszHeaders, dwHeadersLength, dwFlags, dwContext);
        }
    }

    if !hIC.is_null() {
        WININET_Release(&raw mut (*hIC).hdr);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetOpenUrlA(
    hInternet: HINTERNET,
    lpszUrl: LPCSTR,
    lpszHeaders: LPCSTR,
    mut dwHeadersLength: DWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> HINTERNET {
    let mut rc: HINTERNET = core::ptr::null_mut();
    let mut szUrl: LPWSTR = core::ptr::null_mut();
    let mut headers: *mut WCHAR = core::ptr::null_mut();

    if !lpszUrl.is_null() {
        szUrl = strdupAtoW(lpszUrl);
        if szUrl.is_null() {
            return core::ptr::null_mut();
        }
    }

    if !lpszHeaders.is_null() {
        headers = strndupAtoW(
            lpszHeaders,
            (dwHeadersLength) as i32,
            core::ptr::addr_of_mut!(dwHeadersLength),
        );
        if headers.is_null() {
            free(szUrl as *mut core::ffi::c_void);
            return core::ptr::null_mut();
        }
    }

    rc = InternetOpenUrlW(
        hInternet,
        szUrl as LPCWSTR,
        headers as LPCWSTR,
        dwHeadersLength,
        dwFlags,
        dwContext,
    );

    free(szUrl as *mut core::ffi::c_void);
    free(headers as *mut core::ffi::c_void);
    return rc;
}

unsafe extern "C" fn INTERNET_AllocThreadError() -> LPWITHREADERROR {
    let mut lpwite: *mut WITHREADERROR =
        malloc(core::mem::size_of::<WITHREADERROR>() as usize) as *mut WITHREADERROR;

    if !lpwite.is_null() {
        (*lpwite).dwError = 0 as DWORD;
        (*lpwite).response[0 as usize] = '\0' as i32 as CHAR;
    }

    if TlsSetValue(g_dwTlsErrIndex, lpwite as PVOID) == 0 {
        free(lpwite as *mut core::ffi::c_void);
        return core::ptr::null_mut::<WITHREADERROR>();
    }
    return lpwite as LPWITHREADERROR;
}
#[no_mangle]
pub unsafe extern "C" fn INTERNET_SetLastError(dwError: DWORD) {
    let mut lpwite: LPWITHREADERROR = TlsGetValue(g_dwTlsErrIndex) as LPWITHREADERROR;

    if lpwite.is_null() {
        lpwite = INTERNET_AllocThreadError();
    }

    SetLastError(dwError);
    if !lpwite.is_null() {
        (*lpwite).dwError = dwError;
    }
}
#[no_mangle]
pub unsafe extern "C" fn INTERNET_GetLastError() -> DWORD {
    let mut lpwite: LPWITHREADERROR = TlsGetValue(g_dwTlsErrIndex) as LPWITHREADERROR;
    if lpwite.is_null() {
        return 0;
    }
    /* TlsGetValue clears last error, so set it again here */
    SetLastError((*lpwite).dwError);
    return (*lpwite).dwError;
}

unsafe extern "system" fn INTERNET_WorkerThreadFunc(lpvParam: LPVOID) -> DWORD {
    let mut task: *mut task_header_t = lpvParam as *mut task_header_t;

    ((*task).proc_).unwrap_unchecked()(task);
    WININET_Release((*task).hdr);
    free(task as *mut core::ffi::c_void);

    if g_dwTlsErrIndex != TLS_OUT_OF_INDEXES {
        free(TlsGetValue(g_dwTlsErrIndex) as *mut core::ffi::c_void);
        TlsSetValue(g_dwTlsErrIndex, core::ptr::null_mut());
    }
    return TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn alloc_async_task(hdr: *mut object_header_t, proc_: async_task_proc_t, size: size_t) -> *mut core::ffi::c_void {
    let mut task: *mut task_header_t = core::ptr::null_mut();
    task = malloc(size) as *mut task_header_t;
    if task.is_null() {
        return core::ptr::null_mut();
    }
    (*task).hdr = WININET_AddRef(hdr);
    (*task).proc_ = proc_;
    return task as *mut core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn INTERNET_AsyncCall(task: *mut task_header_t) -> DWORD {
    let mut bSuccess: BOOL;

    bSuccess = QueueUserWorkItem(
        Some(INTERNET_WorkerThreadFunc),
        task as PVOID,
        WT_EXECUTELONGFUNCTION as ULONG,
    );
    if bSuccess == 0 {
        free(task as *mut ::core::ffi::c_void);
        return ERROR_INTERNET_ASYNC_THREAD_FAILED as DWORD;
    }
    return ERROR_SUCCESS as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn INTERNET_GetResponseBuffer() -> LPSTR {
    let mut lpwite: LPWITHREADERROR = TlsGetValue(g_dwTlsErrIndex) as LPWITHREADERROR;
    if lpwite.is_null() {
        lpwite = INTERNET_AllocThreadError();
    }

    return core::ptr::addr_of_mut!((*lpwite).response) as LPSTR;
}

#[no_mangle]
pub unsafe extern "system" fn InternetQueryDataAvailable(
    hFile: HINTERNET,
    lpdwNumberOfBytesAvailable: LPDWORD,
    dwFlags: DWORD,
    dwContext: DWORD_PTR,
) -> BOOL {
    let mut hdr: *mut object_header_t;
    let mut res: DWORD;

    hdr = get_handle_object(hFile);
    if hdr.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return (FALSE) as BOOL;
    }

    if (*(*hdr).vtbl).QueryDataAvailable.is_some() {
        res = (*(*hdr).vtbl)
            .QueryDataAvailable
            .unwrap_unchecked()(
            hdr,
            lpdwNumberOfBytesAvailable,
            dwFlags,
            dwContext,
        );
    } else {
        WARN!("wrong handle\n");
        res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
    }

    WININET_Release(hdr);

    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn create_req_file(file_name: *const WCHAR, ret: *mut *mut req_file_t) -> DWORD {
    let mut req_file: *mut req_file_t = core::ptr::null_mut();

    req_file = calloc((1 as size_t) as _, (core::mem::size_of::<req_file_t>() as size_t) as _) as *mut req_file_t;
    if req_file.is_null() {
        return ERROR_NOT_ENOUGH_MEMORY as DWORD;
    }

    (*req_file).ref_ = 1 as LONG;

    (*req_file).file_name = wcsdup(file_name as *const wchar_t) as *mut WCHAR;
    if (*req_file).file_name.is_null() {
        free(req_file as *mut core::ffi::c_void);
        return ERROR_NOT_ENOUGH_MEMORY as DWORD;
    }

    (*req_file).file_handle = CreateFileW(
        (*req_file).file_name as LPCWSTR,
        GENERIC_READ as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if (*req_file).file_handle == INVALID_HANDLE_VALUE {
        req_file_release(req_file);
        return GetLastError();
    }

    *ret = req_file;
    return ERROR_SUCCESS as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn req_file_release(req_file: *mut req_file_t) {
    if InterlockedDecrement(
        core::ptr::addr_of_mut!((*req_file).ref_) as *mut ::core::ffi::c_long,
    ) != 0
    {
        return;
    }

    if (*req_file).is_committed == 0 {
        DeleteFileW((*req_file).file_name as LPCWSTR);
    }
    if !(*req_file).file_handle.is_null() && (*req_file).file_handle != INVALID_HANDLE_VALUE {
        CloseHandle((*req_file).file_handle);
    }
    free((*req_file).file_name as *mut ::core::ffi::c_void);
    free((*req_file).url as *mut ::core::ffi::c_void);
    free(req_file as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "system" fn InternetLockRequestFile(hInternet: HINTERNET, lphLockReqHandle: *mut HANDLE) -> BOOL {
    let mut req_file: *mut req_file_t = core::ptr::null_mut();
    let mut hdr: *mut object_header_t;
    let mut res: DWORD;

    hdr = get_handle_object(hInternet);
    if hdr.is_null() {
        SetLastError(ERROR_INVALID_HANDLE as DWORD);
        return FALSE as BOOL;
    }

    if (*(*hdr).vtbl).LockRequestFile.is_some() {
        res = (*(*hdr).vtbl)
            .LockRequestFile
            .unwrap_unchecked()(hdr, &raw mut req_file);
    } else {
        WARN!("wrong handle\n");
        res = ERROR_INTERNET_INCORRECT_HANDLE_TYPE as DWORD;
    }

    WININET_Release(hdr);

    *lphLockReqHandle = req_file as HANDLE;
    if res != ERROR_SUCCESS as DWORD {
        SetLastError(res);
    }
    return (res == ERROR_SUCCESS as DWORD) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetUnlockRequestFile(hLockHandle: HANDLE) -> BOOL {
    req_file_release(hLockHandle as *mut req_file_t);
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetAutodial(dwFlags: DWORD, hwndParent: HWND) -> BOOL {
    // FIXME("STUB\n");
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetAutodialHangup(dwReserved: DWORD) -> BOOL {
    // FIXME("STUB\n");
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetCombineUrlA(
    lpszBaseUrl: LPCSTR,
    lpszRelativeUrl: LPCSTR,
    lpszBuffer: LPSTR,
    lpdwBufferLength: LPDWORD,
    mut dwFlags: DWORD,
) -> BOOL {
    let mut hr: HRESULT = S_OK;

    /* Flip this bit to correspond to URL_ESCAPE_UNSAFE */
    dwFlags ^= ICU_NO_ENCODE;
    hr = UrlCombineA(lpszBaseUrl, lpszRelativeUrl, lpszBuffer, lpdwBufferLength, dwFlags);

    return (hr == S_OK) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCombineUrlW(lpszBaseUrl: LPCWSTR, lpszRelativeUrl: LPCWSTR, lpszBuffer: LPWSTR, lpdwBufferLength: LPDWORD, mut dwFlags: DWORD) -> BOOL {
    let mut hr: HRESULT = S_OK;

    /* Flip this bit to correspond to URL_ESCAPE_UNSAFE */
    dwFlags ^= ICU_NO_ENCODE;
    hr = UrlCombineW(lpszBaseUrl, lpszRelativeUrl, lpszBuffer, lpdwBufferLength, dwFlags);

    return (hr == S_OK) as BOOL;
}

unsafe extern "C" fn url_uses_default_port(nScheme: INTERNET_SCHEME, nPort: INTERNET_PORT) -> BOOL {
    if nScheme as ::core::ffi::c_int == INTERNET_SCHEME_HTTP as ::core::ffi::c_int
        && nPort as ::core::ffi::c_int == (INTERNET_DEFAULT_HTTP_PORT as i32)
    {
        return (TRUE) as BOOL;
    }
    if nScheme as ::core::ffi::c_int == INTERNET_SCHEME_HTTPS as ::core::ffi::c_int
        && nPort as ::core::ffi::c_int == (INTERNET_DEFAULT_HTTPS_PORT as i32)
    {
        return (TRUE) as BOOL;
    }
    if nScheme as ::core::ffi::c_int == INTERNET_SCHEME_FTP as ::core::ffi::c_int
        && nPort as ::core::ffi::c_int == (INTERNET_DEFAULT_FTP_PORT as i32)
    {
        return (TRUE) as BOOL;
    }
    if nScheme as ::core::ffi::c_int == INTERNET_SCHEME_GOPHER as ::core::ffi::c_int
        && nPort as ::core::ffi::c_int == (INTERNET_DEFAULT_GOPHER_PORT as i32)
    {
        return (TRUE) as BOOL;
    }
    if nPort as ::core::ffi::c_int == (INTERNET_INVALID_PORT_NUMBER as i32) {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn scheme_is_opaque(mut nScheme: INTERNET_SCHEME) -> BOOL {
    return (nScheme as i32 != INTERNET_SCHEME_FTP
        && nScheme as i32 != INTERNET_SCHEME_GOPHER
        && nScheme as i32 != INTERNET_SCHEME_HTTP
        && nScheme as i32 != INTERNET_SCHEME_HTTPS
        && nScheme as i32 != INTERNET_SCHEME_FILE) as BOOL;
}

unsafe extern "C" fn INTERNET_GetSchemeString(mut scheme: INTERNET_SCHEME) -> LPCWSTR {
    let mut index: ::core::ffi::c_int = 0;
    if (scheme as ::core::ffi::c_int) < INTERNET_SCHEME_FIRST as ::core::ffi::c_int {
        return ::core::ptr::null::<WCHAR>();
    }
    index = scheme as ::core::ffi::c_int - INTERNET_SCHEME_FIRST as ::core::ffi::c_int;
    if index >= ARRAY_SIZE!(url_schemes) as ::core::ffi::c_int {
        return ::core::ptr::null::<WCHAR>();
    }
    return url_schemes[index as usize];
}

unsafe extern "C" fn calc_url_length(
    mut lpUrlComponents: LPURL_COMPONENTSW,
    mut lpdwUrlLength: LPDWORD,
) -> BOOL {
    let mut nScheme: INTERNET_SCHEME = 0 as INTERNET_SCHEME;
    *lpdwUrlLength = 0 as DWORD;
    if !(*lpUrlComponents).lpszScheme.is_null() {
        let mut dwLen: DWORD = if (*lpUrlComponents).dwSchemeLength != 0 {
            (*lpUrlComponents).dwSchemeLength
        } else {
            lstrlenW((*lpUrlComponents).lpszScheme as LPCWSTR) as DWORD
        };
        *lpdwUrlLength = (*lpdwUrlLength).wrapping_add(dwLen);
        nScheme = GetInternetSchemeW((*lpUrlComponents).lpszScheme as LPCWSTR, dwLen);
    } else {
        let mut scheme: LPCWSTR = ::core::ptr::null::<WCHAR>();
        if (*lpUrlComponents).nScheme as ::core::ffi::c_int
            == INTERNET_SCHEME_UNKNOWN as ::core::ffi::c_int
        {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }
        nScheme = (*lpUrlComponents).nScheme;
        if nScheme as ::core::ffi::c_int == INTERNET_SCHEME_DEFAULT as ::core::ffi::c_int {
            nScheme = INTERNET_SCHEME_HTTP as INTERNET_SCHEME;
        }
        scheme = INTERNET_GetSchemeString(nScheme);
        *lpdwUrlLength = (*lpdwUrlLength).wrapping_add(lstrlenW(scheme) as DWORD);
    }
    *lpdwUrlLength = (*lpdwUrlLength).wrapping_add(1);
    if scheme_is_opaque(nScheme) == 0 || !(*lpUrlComponents).lpszHostName.is_null() {
        *lpdwUrlLength = (*lpdwUrlLength as size_t)
            .wrapping_add(strlen(b"//\0" as *const u8 as *const ::core::ffi::c_char))
            as DWORD as DWORD;
    }
    if !(*lpUrlComponents).lpszUserName.is_null() {
        *lpdwUrlLength =
            (*lpdwUrlLength).wrapping_add(if (*lpUrlComponents).dwUserNameLength != 0 {
                (*lpUrlComponents).dwUserNameLength
            } else {
                lstrlenW((*lpUrlComponents).lpszUserName as LPCWSTR) as DWORD
            });
        *lpdwUrlLength = (*lpdwUrlLength as size_t)
            .wrapping_add(strlen(b"@\0" as *const u8 as *const ::core::ffi::c_char))
            as DWORD as DWORD;
    } else {
        if !(*lpUrlComponents).lpszPassword.is_null() {
            INTERNET_SetLastError(ERROR_INVALID_PARAMETER as DWORD);
            return (FALSE) as BOOL;
        }
    }
    if !(*lpUrlComponents).lpszPassword.is_null() {
        *lpdwUrlLength = (*lpdwUrlLength as size_t)
            .wrapping_add(strlen(b":\0" as *const u8 as *const ::core::ffi::c_char))
            as DWORD as DWORD;
        *lpdwUrlLength =
            (*lpdwUrlLength).wrapping_add(if (*lpUrlComponents).dwPasswordLength != 0 {
                (*lpUrlComponents).dwPasswordLength
            } else {
                lstrlenW((*lpUrlComponents).lpszPassword as LPCWSTR) as DWORD
            });
    }
    if !(*lpUrlComponents).lpszHostName.is_null() {
        *lpdwUrlLength =
            (*lpdwUrlLength).wrapping_add(if (*lpUrlComponents).dwHostNameLength != 0 {
                (*lpUrlComponents).dwHostNameLength
            } else {
                lstrlenW((*lpUrlComponents).lpszHostName as LPCWSTR) as DWORD
            });
        if url_uses_default_port(nScheme, (*lpUrlComponents).nPort) == 0 {
            let mut port: [WCHAR; (MAX_WORD_DIGITS + 1) as usize] =
                [0; (MAX_WORD_DIGITS + 1) as usize];
            _ltow(
                (*lpUrlComponents).nPort as ::core::ffi::c_long,
                &raw mut port as *mut WCHAR,
                10 as ::core::ffi::c_int,
            );
            *lpdwUrlLength = (*lpdwUrlLength)
                .wrapping_add(lstrlenW(&raw mut port as *mut WCHAR as LPCWSTR) as DWORD);
            *lpdwUrlLength = (*lpdwUrlLength as size_t)
                .wrapping_add(strlen(b":\0" as *const u8 as *const ::core::ffi::c_char))
                as DWORD as DWORD;
        }
        if !(*lpUrlComponents).lpszUrlPath.is_null()
            && *(*lpUrlComponents).lpszUrlPath as ::core::ffi::c_int != '/' as i32
        {
            *lpdwUrlLength = (*lpdwUrlLength).wrapping_add(1);
        }
    }
    if !(*lpUrlComponents).lpszUrlPath.is_null() {
        *lpdwUrlLength =
            (*lpdwUrlLength).wrapping_add(if (*lpUrlComponents).dwUrlPathLength != 0 {
                (*lpUrlComponents).dwUrlPathLength
            } else {
                lstrlenW((*lpUrlComponents).lpszUrlPath as LPCWSTR) as DWORD
            });
    }
    if !(*lpUrlComponents).lpszExtraInfo.is_null() {
        *lpdwUrlLength =
            (*lpdwUrlLength).wrapping_add(if (*lpUrlComponents).dwExtraInfoLength != 0 {
                (*lpUrlComponents).dwExtraInfoLength
            } else {
                lstrlenW((*lpUrlComponents).lpszExtraInfo as LPCWSTR) as DWORD
            });
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn convert_urlcomp_atow(lpUrlComponents: LPURL_COMPONENTSA, urlCompW: LPURL_COMPONENTSW) {
    let mut len: INT = 0;

    ZeroMemory!(urlCompW as *mut core::ffi::c_void, core::mem::size_of::<URL_COMPONENTSW>() as size_t);

    (*urlCompW).dwStructSize = core::mem::size_of::<URL_COMPONENTSW>() as DWORD;
    (*urlCompW).dwSchemeLength = (*lpUrlComponents).dwSchemeLength;
    (*urlCompW).nScheme = (*lpUrlComponents).nScheme;
    (*urlCompW).dwHostNameLength = (*lpUrlComponents).dwHostNameLength;
    (*urlCompW).nPort = (*lpUrlComponents).nPort;
    (*urlCompW).dwUserNameLength = (*lpUrlComponents).dwUserNameLength;
    (*urlCompW).dwPasswordLength = (*lpUrlComponents).dwPasswordLength;
    (*urlCompW).dwUrlPathLength = (*lpUrlComponents).dwUrlPathLength;
    (*urlCompW).dwExtraInfoLength = (*lpUrlComponents).dwExtraInfoLength;

    if !(*lpUrlComponents).lpszScheme.is_null() {
        len = (if (*lpUrlComponents).dwSchemeLength != 0 {
            (*lpUrlComponents).dwSchemeLength as size_t
        } else {
            strlen((*lpUrlComponents).lpszScheme as *const core::ffi::c_char)
        })
        .wrapping_add(1 as size_t) as INT;
        (*urlCompW).lpszScheme =
            malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (*lpUrlComponents).lpszScheme as LPCSTR,
                            -(1 as core::ffi::c_int), (*urlCompW).lpszScheme, len as core::ffi::c_int);
    }

    if !(*lpUrlComponents).lpszHostName.is_null() {
        len = (if (*lpUrlComponents).dwHostNameLength != 0 {
            (*lpUrlComponents).dwHostNameLength as size_t
        } else {
            strlen((*lpUrlComponents).lpszHostName as *const core::ffi::c_char)
        })
        .wrapping_add(1 as size_t) as INT;
        (*urlCompW).lpszHostName =
            malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (*lpUrlComponents).lpszHostName as LPCSTR,
                            -(1 as core::ffi::c_int), (*urlCompW).lpszHostName, len as core::ffi::c_int);
    }

    if !(*lpUrlComponents).lpszUserName.is_null() {
        len = (if (*lpUrlComponents).dwUserNameLength != 0 {
            (*lpUrlComponents).dwUserNameLength as size_t
        } else {
            strlen((*lpUrlComponents).lpszUserName as *const core::ffi::c_char)
        })
        .wrapping_add(1 as size_t) as INT;
        (*urlCompW).lpszUserName =
            malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (*lpUrlComponents).lpszUserName as LPCSTR,
                            -(1 as core::ffi::c_int), (*urlCompW).lpszUserName, len as core::ffi::c_int);
    }

    if !(*lpUrlComponents).lpszPassword.is_null() {
        len = (if (*lpUrlComponents).dwPasswordLength != 0 {
            (*lpUrlComponents).dwPasswordLength as size_t
        } else {
            strlen((*lpUrlComponents).lpszPassword as *const core::ffi::c_char)
        })
        .wrapping_add(1 as size_t) as INT;
        (*urlCompW).lpszPassword =
            malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (*lpUrlComponents).lpszPassword as LPCSTR,
                            -(1 as core::ffi::c_int), (*urlCompW).lpszPassword, len as core::ffi::c_int);
    }

    if !(*lpUrlComponents).lpszUrlPath.is_null() {
        len = (if (*lpUrlComponents).dwUrlPathLength != 0 {
            (*lpUrlComponents).dwUrlPathLength as size_t
        } else {
            strlen((*lpUrlComponents).lpszUrlPath as *const core::ffi::c_char)
        })
        .wrapping_add(1 as size_t) as INT;
        (*urlCompW).lpszUrlPath =
            malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (*lpUrlComponents).lpszUrlPath as LPCSTR,
                            -(1 as core::ffi::c_int), (*urlCompW).lpszUrlPath, len as core::ffi::c_int);
    }

    if !(*lpUrlComponents).lpszExtraInfo.is_null() {
        len = (if (*lpUrlComponents).dwExtraInfoLength != 0 {
            (*lpUrlComponents).dwExtraInfoLength as size_t
        } else {
            strlen((*lpUrlComponents).lpszExtraInfo as *const core::ffi::c_char)
        })
        .wrapping_add(1 as size_t) as INT;
        (*urlCompW).lpszExtraInfo =
            malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;
        MultiByteToWideChar(CP_ACP as UINT, 0 as DWORD, (*lpUrlComponents).lpszExtraInfo as LPCSTR,
                            -(1 as core::ffi::c_int), (*urlCompW).lpszExtraInfo, len as core::ffi::c_int);
    }
}

#[no_mangle]
pub unsafe extern "system" fn InternetCreateUrlA(
    lpUrlComponents: LPURL_COMPONENTSA,
    dwFlags: DWORD,
    lpszUrl: LPSTR,
    lpdwUrlLength: LPDWORD,
) -> BOOL {
    let mut ret: BOOL = 0;
    let mut urlW: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut urlCompW: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: 0,
        lpszScheme: core::ptr::null_mut::<WCHAR>(),
        dwSchemeLength: 0,
        nScheme: INTERNET_SCHEME_DEFAULT,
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
    WINE_TRACE!("(%p,%ld,%p,%p)\n", lpUrlComponents, dwFlags, lpszUrl, lpdwUrlLength);
    if !lpUrlComponents.is_null()
        && (*lpUrlComponents).dwStructSize as usize
            == core::mem::size_of::<URL_COMPONENTSW>() as usize
        && !lpdwUrlLength.is_null()
    {
    } else {
        SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }
    convert_urlcomp_atow(lpUrlComponents, &raw mut urlCompW);
    if !lpszUrl.is_null() {
        urlW = malloc(
            (*lpdwUrlLength as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
    }
    ret = InternetCreateUrlW(&raw mut urlCompW, dwFlags, urlW, lpdwUrlLength);
    if ret == 0 && GetLastError() == ERROR_INSUFFICIENT_BUFFER {
        *lpdwUrlLength = (*lpdwUrlLength as ::core::ffi::c_ulonglong)
            .wrapping_div(core::mem::size_of::<WCHAR>() as usize as ::core::ffi::c_ulonglong)
            as DWORD as DWORD;
    }
    if ret != 0 {
        WideCharToMultiByte(
            CP_ACP,
            0,
            urlW as LPCWSTR,
            -1,
            lpszUrl,
            (*lpdwUrlLength).wrapping_add(1 as DWORD) as ::core::ffi::c_int,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    }
    free(urlCompW.lpszScheme as *mut ::core::ffi::c_void);
    free(urlCompW.lpszHostName as *mut ::core::ffi::c_void);
    free(urlCompW.lpszUserName as *mut ::core::ffi::c_void);
    free(urlCompW.lpszPassword as *mut ::core::ffi::c_void);
    free(urlCompW.lpszUrlPath as *mut ::core::ffi::c_void);
    free(urlCompW.lpszExtraInfo as *mut ::core::ffi::c_void);
    free(urlW as *mut ::core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn InternetCreateUrlW(
    lpUrlComponents: LPURL_COMPONENTSW,
    dwFlags: DWORD,
    lpszUrl: LPWSTR,
    lpdwUrlLength: LPDWORD,
) -> BOOL {
    let mut lpszUrl = lpszUrl;
    let mut dwLen: DWORD = 0;
    let mut nScheme: INTERNET_SCHEME;

    static slashSlashW: [WCHAR; 2] = [0x002Fu16, 0x002F];

    WINE_TRACE!("(%p,%ld,%p,%p)\n", lpUrlComponents, dwFlags, lpszUrl, lpdwUrlLength);

    if lpUrlComponents.is_null()
        || (*lpUrlComponents).dwStructSize as usize
            != core::mem::size_of::<URL_COMPONENTSW>() as usize
        || lpdwUrlLength.is_null()
    {
        INTERNET_SetLastError(ERROR_INVALID_PARAMETER);
        return (FALSE) as BOOL;
    }

    if calc_url_length(lpUrlComponents, core::ptr::addr_of_mut!(dwLen)) == 0 {
        return (FALSE) as BOOL;
    }

    if lpszUrl.is_null() || *lpdwUrlLength < dwLen {
        *lpdwUrlLength = ((dwLen + 1 as DWORD) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        INTERNET_SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return (FALSE) as BOOL;
    }

    *lpdwUrlLength = dwLen;
    *lpszUrl.add(0 as usize) = 0x00 as WCHAR;

    dwLen = 0;

    if !(*lpUrlComponents).lpszScheme.is_null() {
        dwLen = if (*lpUrlComponents).dwSchemeLength != 0 {
            (*lpUrlComponents).dwSchemeLength
        } else {
            lstrlenW((*lpUrlComponents).lpszScheme as LPCWSTR) as DWORD
        };
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            (*lpUrlComponents).lpszScheme as *const core::ffi::c_void,
            (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        lpszUrl = lpszUrl.add(dwLen as usize);

        nScheme = GetInternetSchemeW((*lpUrlComponents).lpszScheme as LPCWSTR, dwLen);
    } else {
        let mut scheme: LPCWSTR = core::ptr::null::<WCHAR>();
        nScheme = (*lpUrlComponents).nScheme;

        if nScheme == INTERNET_SCHEME_DEFAULT {
            nScheme = INTERNET_SCHEME_HTTP;
        }

        scheme = INTERNET_GetSchemeString(nScheme);
        dwLen = lstrlenW(scheme) as DWORD;
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            scheme as *const core::ffi::c_void,
            (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        lpszUrl = lpszUrl.add(dwLen as usize);
    }

    /* all schemes are followed by at least a colon */
    *lpszUrl = ':' as WCHAR;
    lpszUrl = lpszUrl.add(1);

    if scheme_is_opaque(nScheme) == 0 || !(*lpUrlComponents).lpszHostName.is_null() {
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            core::ptr::addr_of!(slashSlashW) as *const core::ffi::c_void,
            core::mem::size_of::<[WCHAR; 2]>(),
        );
        lpszUrl = lpszUrl.add(ARRAY_SIZE!(slashSlashW) as usize);
    }

    if !(*lpUrlComponents).lpszUserName.is_null() {
        dwLen = URL_GET_COMP_LENGTH!(lpUrlComponents, UserName, dwUserNameLength, lpszUserName) as DWORD;
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            (*lpUrlComponents).lpszUserName as *const core::ffi::c_void,
            (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        lpszUrl = lpszUrl.add(dwLen as usize);

        if !(*lpUrlComponents).lpszPassword.is_null() {
            *lpszUrl = ':' as WCHAR;
            lpszUrl = lpszUrl.add(1);

            dwLen = URL_GET_COMP_LENGTH!(lpUrlComponents, Password, dwPasswordLength, lpszPassword) as DWORD;
            memcpy(
                lpszUrl as *mut core::ffi::c_void,
                (*lpUrlComponents).lpszPassword as *const core::ffi::c_void,
                (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
            lpszUrl = lpszUrl.add(dwLen as usize);
        }

        *lpszUrl = '@' as WCHAR;
        lpszUrl = lpszUrl.add(1);
    }

    if !(*lpUrlComponents).lpszHostName.is_null() {
        dwLen = URL_GET_COMP_LENGTH!(lpUrlComponents, HostName, dwHostNameLength, lpszHostName) as DWORD;
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            (*lpUrlComponents).lpszHostName as *const core::ffi::c_void,
            (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        lpszUrl = lpszUrl.add(dwLen as usize);

        if url_uses_default_port(nScheme, (*lpUrlComponents).nPort) == 0 {
            *lpszUrl = ':' as WCHAR;
            lpszUrl = lpszUrl.add(1);
            _ltow(
                (*lpUrlComponents).nPort as core::ffi::c_long,
                lpszUrl as *mut wchar_t,
                10 as core::ffi::c_int,
            );
            lpszUrl = lpszUrl.add(lstrlenW(lpszUrl as LPCWSTR) as usize);
        }

        /* add slash between hostname and path if necessary */
        if !(*lpUrlComponents).lpszUrlPath.is_null()
            && *(*lpUrlComponents).lpszUrlPath as core::ffi::c_int != '/' as core::ffi::c_int
        {
            *lpszUrl = '/' as WCHAR;
            lpszUrl = lpszUrl.add(1);
        }
    }

    if !(*lpUrlComponents).lpszUrlPath.is_null() {
        dwLen = URL_GET_COMP_LENGTH!(lpUrlComponents, UrlPath, dwUrlPathLength, lpszUrlPath) as DWORD;
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            (*lpUrlComponents).lpszUrlPath as *const core::ffi::c_void,
            (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        lpszUrl = lpszUrl.add(dwLen as usize);
    }

    if !(*lpUrlComponents).lpszExtraInfo.is_null() {
        dwLen = URL_GET_COMP_LENGTH!(lpUrlComponents, ExtraInfo, dwExtraInfoLength, lpszExtraInfo) as DWORD;
        memcpy(
            lpszUrl as *mut core::ffi::c_void,
            (*lpUrlComponents).lpszExtraInfo as *const core::ffi::c_void,
            (dwLen as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        );
        lpszUrl = lpszUrl.add(dwLen as usize);
    }

    *lpszUrl = '\0' as WCHAR;

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn InternetConfirmZoneCrossingA(
    hWnd: HWND,
    szUrlPrev: LPSTR,
    szUrlNew: LPSTR,
    bPost: BOOL,
) -> DWORD {
    // FIXME("(%p, %s, %s, %x) stub\n", hWnd, debugstr_a(szUrlPrev), debugstr_a(szUrlNew), bPost);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn InternetConfirmZoneCrossingW(
    hWnd: HWND,
    szUrlPrev: LPWSTR,
    szUrlNew: LPWSTR,
    bPost: BOOL,
) -> DWORD {
    // FIXME("(%p, %s, %s, %x) stub\n", hWnd, debugstr_w(szUrlPrev), debugstr_w(szUrlNew), bPost);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn PrivacySetZonePreferenceW(
    mut zone: DWORD,
    mut type_0: DWORD,
    mut template: DWORD,
    mut preference: LPCWSTR,
) -> DWORD {
    FIXME!(
        "%lx %lx %lx %s: stub\n",
        zone,
        type_0,
        template,
        debugstr_w(preference as *const WCHAR)
    );
    zone_preference = template;
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn PrivacyGetZonePreferenceW(
    zone: DWORD,
    type_0: DWORD,
    template: LPDWORD,
    preference: LPWSTR,
    length: LPDWORD,
) -> DWORD {
    if !template.is_null() {
        *template = zone_preference;
    }
    return 0;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetSecurityInfoByURLA(lpszURL: LPSTR, ppCertChain: *mut PCCERT_CHAIN_CONTEXT, pdwSecureFlags: *mut DWORD) -> BOOL {
    let mut url: *mut WCHAR = core::ptr::null_mut();
    let mut res: BOOL = 0;
    url = strdupAtoW(lpszURL as *const core::ffi::c_char);
    if url.is_null() {
        return (FALSE) as BOOL;
    }
    res = InternetGetSecurityInfoByURLW(url as LPCWSTR, ppCertChain, pdwSecureFlags);
    free(url as *mut core::ffi::c_void);
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn InternetGetSecurityInfoByURLW(
    mut lpszURL: LPCWSTR,
    mut ppCertChain: *mut PCCERT_CHAIN_CONTEXT,
    mut pdwSecureFlags: *mut DWORD,
) -> BOOL {
    let mut url: URL_COMPONENTSW = URL_COMPONENTSW {
        dwStructSize: ::core::mem::size_of::<URL_COMPONENTSW>() as DWORD,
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
    let mut server: *mut server_t = ::core::ptr::null_mut::<server_t>();
    let mut res: BOOL = 0;
    WINE_TRACE!("(%s %p %p)\n", debugstr_w(lpszURL as *const WCHAR), ppCertChain, pdwSecureFlags);
    if !ppCertChain.is_null() && !pdwSecureFlags.is_null() {
    }
    if ppCertChain.is_null() && pdwSecureFlags.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER as DWORD);
        return FALSE as BOOL;
    }
    url.dwHostNameLength = 1 as DWORD;
    res = InternetCrackUrlW(
        lpszURL as *const WCHAR,
        0 as DWORD,
        0 as DWORD,
        &raw mut url,
    );
    if res == 0 || url.nScheme as ::core::ffi::c_int != INTERNET_SCHEME_HTTPS as ::core::ffi::c_int
    {
        SetLastError(ERROR_INTERNET_ITEM_NOT_FOUND as DWORD);
        return FALSE as BOOL;
    }
    server = get_server(
        substr(
            url.lpszHostName as *const WCHAR,
            url.dwHostNameLength as size_t,
        ),
        url.nPort,
        TRUE as BOOL,
        FALSE as BOOL,
    );
    if server.is_null() {
        SetLastError(ERROR_INTERNET_ITEM_NOT_FOUND as DWORD);
        return FALSE as BOOL;
    }
    if !(*server).cert_chain.is_null() {
        if !pdwSecureFlags.is_null() {
            *pdwSecureFlags = (*server).security_flags & _SECURITY_ERROR_FLAGS_MASK as DWORD;
        }
        if !ppCertChain.is_null() && {
            *ppCertChain =
                CertDuplicateCertificateChain((*server).cert_chain as PCCERT_CHAIN_CONTEXT);
            (*ppCertChain).is_null()
        } {
            res = FALSE as BOOL;
        }
    } else {
        SetLastError(ERROR_INTERNET_ITEM_NOT_FOUND as DWORD);
        res = FALSE as BOOL;
    }
    server_release(server);
    return res;
}

#[no_mangle]
pub unsafe extern "system" fn InternetDialA(
    hwndParent: HWND,
    lpszConnectoid: LPSTR,
    dwFlags: DWORD,
    lpdwConnection: *mut DWORD_PTR,
    dwReserved: DWORD,
) -> DWORD {
    // FIXME("(%p, %p, 0x%08lx, %p, 0x%08lx) stub\n", hwndParent, lpszConnectoid, dwFlags, lpdwConnection, dwReserved);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn InternetDialW(
    hwndParent: HWND,
    lpszConnectoid: LPWSTR,
    dwFlags: DWORD,
    lpdwConnection: *mut DWORD_PTR,
    dwReserved: DWORD,
) -> DWORD {
    // FIXME("(%p, %p, 0x%08lx, %p, 0x%08lx) stub\n", hwndParent, lpszConnectoid, dwFlags, lpdwConnection, dwReserved);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn InternetGoOnlineA(
    lpszURL: LPSTR,
    hwndParent: HWND,
    dwReserved: DWORD,
) -> BOOL {
    // FIXME("(%s, %p, 0x%08lx) stub\n", debugstr_a(lpszURL), hwndParent, dwReserved);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetGoOnlineW(
    lpszURL: LPWSTR,
    hwndParent: HWND,
    dwReserved: DWORD,
) -> BOOL {
    // FIXME("(%s, %p, 0x%08lx) stub\n", debugstr_w(lpszURL), hwndParent, dwReserved);
    (TRUE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetHangUp(
    dwConnection: DWORD_PTR,
    dwReserved: DWORD,
) -> DWORD {
    // FIXME("(0x%08Ix, 0x%08lx) stub\n", dwConnection, dwReserved);
    ERROR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn CreateMD5SSOHash(
    pszChallengeInfo: PWSTR,
    pwszRealm: PWSTR,
    pwszTarget: PWSTR,
    pbHexHash: PBYTE,
) -> BOOL {
    // FIXME("(%s, %s, %s, %p) stub\n", debugstr_w(pszChallengeInfo), debugstr_w(pwszRealm), debugstr_w(pwszTarget), pbHexHash);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn ResumeSuspendedDownload(
    hInternet: HINTERNET,
    dwError: DWORD,
) -> BOOL {
    // FIXME("(%p, 0x%08lx) stub\n", hInternet, dwError);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn InternetQueryFortezzaStatus(a: *mut DWORD, b: DWORD_PTR) -> BOOL {
    // FIXME("(%p, %08Ix) stub\n", a, b);
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn ShowClientAuthCerts(parent: HWND) -> DWORD {
    // FIXME("%p: stub\n", parent);
    0
}
