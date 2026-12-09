use crate::urlmon::internet::CoInternetParseUrl;
use crate::urlmon::protocol::update_user_agent;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_33CE0C78399F: [u16; 12] = [
    0x0055u16, 0x0072, 0x006C, 0x0045, 0x006E, 0x0063, 0x006F, 0x0064, 0x0069, 0x006E,
    0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_395C9FA4EFA6: [u16; 22] = [
    0x003Bu16, 0x0020, 0x0072, 0x0076, 0x003A, 0x0031, 0x0031, 0x002E, 0x0030, 0x0029,
    0x0020, 0x006C, 0x0069, 0x006B, 0x0065, 0x0020, 0x0047, 0x0065, 0x0063, 0x006B,
    0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_4F2D892D6AF4: [u16; 2] = [0x0029u16, 0x0000];
pub static RUSTCONV_WSTR_6178F09C43C7: [u16; 24] = [
    0x0063u16, 0x006F, 0x006D, 0x0070, 0x0061, 0x0074, 0x0069, 0x0062, 0x006C, 0x0065,
    0x003B, 0x0020, 0x004D, 0x0053, 0x0049, 0x0045, 0x0020, 0x0025, 0x0075, 0x002E,
    0x0030, 0x003B, 0x0020, 0x0000,
];
pub static RUSTCONV_WSTR_7223529E8880: [u16; 13] = [
    0x004Du16, 0x006F, 0x007A, 0x0069, 0x006C, 0x006C, 0x0061, 0x002F, 0x0025, 0x0073,
    0x0020, 0x0028, 0x0000,
];
pub static RUSTCONV_WSTR_7D0E6A83C42D: [u16; 4] = [0x0034u16, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_7F8BC6CEE70F: [u16; 4] = [0x004Eu16, 0x0054, 0x0020, 0x0000];
pub static RUSTCONV_WSTR_8296D9E8B685: [u16; 60] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074,
    0x0020, 0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x0000,
];
pub static RUSTCONV_WSTR_87B674734BCC: [u16; 4] = [0x0035u16, 0x002E, 0x0030, 0x0000];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_9FC2ED909AC7: [u16; 14] = [
    0x003Bu16, 0x0020, 0x0054, 0x0072, 0x0069, 0x0064, 0x0065, 0x006E, 0x0074, 0x002F,
    0x0037, 0x002E, 0x0030, 0x0000,
];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_C0603E20189A: [u16; 17] = [
    0x0050u16, 0x0072, 0x006F, 0x0074, 0x006F, 0x0063, 0x006F, 0x006C, 0x0073, 0x005C,
    0x0046, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x0000,
];
/// `L"; Win64"`, session.c's os_type on a 64-bit target that is not x86_64.
#[cfg(not(target_arch = "x86_64"))]
static WSTR_SEMI_WIN64: [u16; 8] = [
    b';' as u16, b' ' as u16, b'W' as u16, b'i' as u16, b'n' as u16, b'6' as u16, b'4' as u16, 0,
];
pub static RUSTCONV_WSTR_DFA1C94B561B: [u16; 13] = [
    0x003Bu16, 0x0020, 0x0057, 0x0069, 0x006E, 0x0036, 0x0034, 0x003B, 0x0020, 0x0078,
    0x0036, 0x0034, 0x0000,
];
pub static RUSTCONV_WSTR_E741FA32C217: [u16; 89] = [
    0x0053u16, 0x004F, 0x0046, 0x0054, 0x0057, 0x0041, 0x0052, 0x0045, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072,
    0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F,
    0x006E, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074,
    0x0020, 0x0053, 0x0065, 0x0074, 0x0074, 0x0069, 0x006E, 0x0067, 0x0073, 0x005C,
    0x0035, 0x002E, 0x0030, 0x005C, 0x0055, 0x0073, 0x0065, 0x0072, 0x0020, 0x0041,
    0x0067, 0x0065, 0x006E, 0x0074, 0x005C, 0x0050, 0x006F, 0x0073, 0x0074, 0x0020,
    0x0050, 0x006C, 0x0061, 0x0074, 0x0066, 0x006F, 0x0072, 0x006D, 0x0000,
];
pub static RUSTCONV_WSTR_ECFABD7DED5C: [u16; 8] = [0x003Bu16, 0x0020, 0x0057, 0x004F, 0x0057, 0x0036, 0x0034, 0x0000];
pub static RUSTCONV_WSTR_FBCB7F382634: [u16; 18] = [
    0x0057u16, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x0025, 0x0073,
    0x0025, 0x0064, 0x002E, 0x0025, 0x0064, 0x0025, 0x0073, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut name_space_list: list = unsafe {
    list {
        next: &raw const name_space_list as *mut list,
        prev: &raw const name_space_list as *mut list,
    }
};

static mut mime_filter_list: list = unsafe {
    list {
        next: &raw const mime_filter_list as *mut list,
        prev: &raw const mime_filter_list as *mut list,
    }
};

static mut session_cs_dbg: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut session_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut session_cs_dbg.ProcessLocksList,
            Blink: &raw mut session_cs_dbg.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut session_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const session_cs_dbg as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as ::core::ffi::c_int) as LONG,
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

static mut InternetSession: IInternetSession = unsafe {
    IInternetSession {
        lpVtbl: &raw const InternetSessionVtbl,
    }
};

static mut user_agent: LPWSTR = ::core::ptr::null::<WCHAR>() as *mut WCHAR;

static mut user_agent_set: BOOL = 0;

// WINE_DEFAULT_DEBUG_CHANNEL(urlmon): debug-channel macro, not emitted here.

#[repr(C)]
pub struct name_space {
    pub protocol: LPWSTR,
    pub cf: *mut IClassFactory,
    pub clsid: CLSID,
    pub urlmon: BOOL,
    pub entry: list,
}
pub type Pname_space = *mut name_space;

#[repr(C)]
pub struct mime_filter {
    pub cf: *mut IClassFactory,
    pub clsid: CLSID,
    pub mime: LPWSTR,
    pub entry: list,
}
pub type Pmime_filter = *mut mime_filter;

unsafe extern "C" fn find_name_space(protocol: LPCWSTR) -> *mut name_space {
    let mut iter: *mut name_space = core::ptr::null_mut();
    iter = ((name_space_list.next as *mut u8).offset(
        -(core::mem::offset_of!(name_space, entry) as isize),
    )) as *mut name_space;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(name_space_list) {
        if wcsicmp((*iter).protocol as *const u16, protocol as *const u16) == 0 {
            return iter;
        }
        iter = (((*iter).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(name_space, entry) as isize),
        )) as *mut name_space;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn get_protocol_cf(
    mut schema: LPCWSTR,
    mut schema_len: DWORD,
    mut pclsid: *mut CLSID,
    mut ret: *mut *mut IClassFactory,
) -> HRESULT {
    let mut str_clsid: [WCHAR; 64] = [0; 64];
    let mut hkey: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut res: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut size: DWORD = 0;
    let mut clsid: CLSID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut wszKey: LPWSTR = core::ptr::null_mut::<WCHAR>();
    let mut hres: HRESULT = 0;
    static wszProtocolsKey: [WCHAR; 18] = [
    0x0050u16, 0x0052, 0x004F, 0x0054, 0x004F, 0x0043, 0x004F, 0x004C, 0x0053, 0x005C,
    0x0048, 0x0061, 0x006E, 0x0064, 0x006C, 0x0065, 0x0072, 0x005C,
];

    wszKey = malloc(
        (core::mem::size_of::<[WCHAR; 18]>() as size_t).wrapping_add(
            ((schema_len.wrapping_add(1)) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ),
    ) as LPWSTR;
    memcpy(
        wszKey as *mut core::ffi::c_void,
        &raw const wszProtocolsKey as *const WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 18]>() as size_t,
    );
    memcpy(
        wszKey.add((ARRAY_SIZE!(wszProtocolsKey)) as _) as *mut core::ffi::c_void,
        schema as *const core::ffi::c_void,
        ((schema_len.wrapping_add(1)) as size_t)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    );

    res = RegOpenKeyW(
        HKEY_CLASSES_ROOT,
        wszKey as LPCWSTR,
        &raw mut hkey,
    ) as DWORD;
    free(wszKey as *mut core::ffi::c_void);
    if res != ERROR_SUCCESS {
        return MK_E_SYNTAX;
    }

    size = core::mem::size_of::<[WCHAR; 64]>() as DWORD;
    res = RegQueryValueExW(
        hkey,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        &raw mut type_0,
        &raw mut str_clsid as *mut WCHAR as LPBYTE,
        &raw mut size,
    ) as DWORD;
    RegCloseKey(hkey);
    if res != ERROR_SUCCESS || type_0 != REG_SZ {
        WARN!("Could not get protocol CLSID res=%ld\n", res);
        return MK_E_SYNTAX;
    }

    hres = CLSIDFromString(
        &raw mut str_clsid as *mut WCHAR as LPCOLESTR,
        &raw mut clsid,
    );
    if hres < 0 {
        WARN!("CLSIDFromString failed: %08lx\n", hres);
        return hres;
    }

    if !pclsid.is_null() {
        *pclsid = clsid;
    }

    if ret.is_null() {
        return S_OK;
    }

    hres = CoGetClassObject(
        &raw mut clsid,
        CLSCTX_INPROC_SERVER,
        core::ptr::null_mut::<COSERVERINFO>(),
        &raw const IID_IClassFactory,
        ret as *mut LPVOID,
    );
    return if hres >= 0 {
        S_OK
    } else {
        MK_E_SYNTAX
    };
}
#[no_mangle]
pub unsafe extern "C" fn register_namespace(cf: *mut IClassFactory, clsid: *const IID, protocol: LPCWSTR, urlmon_protocol: BOOL) -> HRESULT {
    let mut new_name_space: *mut name_space = core::ptr::null_mut::<name_space>();

    new_name_space = malloc(core::mem::size_of::<name_space>() as size_t) as *mut name_space;

    if urlmon_protocol == 0 {
        IClassFactory_AddRef(cf);
    }
    (*new_name_space).cf = cf;
    (*new_name_space).clsid = *clsid;
    (*new_name_space).urlmon = urlmon_protocol;
    (*new_name_space).protocol = wcsdup(protocol as *const wchar_t) as LPWSTR;

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    list_add_head(core::ptr::addr_of_mut!(name_space_list), core::ptr::addr_of_mut!((*new_name_space).entry));

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

    return S_OK;
}

unsafe extern "C" fn unregister_namespace(mut cf: *mut IClassFactory, mut protocol: LPCWSTR) -> HRESULT {
    let mut iter: *mut name_space = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    iter = (name_space_list.next as *mut u8).sub(core::mem::offset_of!(name_space, entry)) as *mut name_space;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(name_space_list) {
        if (*iter).cf == cf
            && wcsicmp((*iter).protocol as LPCWSTR, protocol) == 0
        {
            list_remove(core::ptr::addr_of_mut!((*iter).entry));

            LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

            if (*iter).urlmon == 0 {
                IClassFactory_Release((*iter).cf);
            }
            free((*iter).protocol as *mut core::ffi::c_void);
            free(iter as *mut core::ffi::c_void);
            return S_OK;
        }
        iter = ((*iter).entry.next as *mut u8).sub(core::mem::offset_of!(name_space, entry)) as *mut name_space;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn is_registered_protocol(url: LPCWSTR) -> BOOL {
    let mut schema_len: DWORD = 0;
    let mut schema: [WCHAR; 64] = [0; 64];
    let mut hres: HRESULT;

    hres = CoInternetParseUrl(url, PARSE_SCHEMA, 0, core::ptr::addr_of_mut!(schema) as LPWSTR, ARRAY_SIZE!(schema) as DWORD, core::ptr::addr_of_mut!(schema_len), 0);
    if hres < 0 {
        return (FALSE) as BOOL;
    }

    return (get_protocol_cf(core::ptr::addr_of_mut!(schema) as LPCWSTR, schema_len, core::ptr::null_mut(), core::ptr::null_mut()) == S_OK) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn get_protocol_info(url: LPCWSTR) -> *mut IInternetProtocolInfo {
    let mut ret: *mut IInternetProtocolInfo = core::ptr::null_mut();
    let mut cf: *mut IClassFactory = core::ptr::null_mut();
    let mut ns: *mut name_space = core::ptr::null_mut();
    let mut schema: [WCHAR; 64] = [0; 64];
    let mut schema_len: DWORD = 0;
    let mut hres: HRESULT;

    hres = CoInternetParseUrl(url, PARSE_SCHEMA, 0, core::ptr::addr_of_mut!(schema) as LPWSTR, ARRAY_SIZE!(schema), core::ptr::addr_of_mut!(schema_len), 0);
    if hres < 0 || schema_len == 0 {
        return core::ptr::null_mut();
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    ns = find_name_space(core::ptr::addr_of_mut!(schema) as *mut WCHAR as LPCWSTR);
    if !ns.is_null() && (*ns).urlmon == 0 {
        hres = IClassFactory_QueryInterface((*ns).cf, core::ptr::addr_of!(IID_IInternetProtocolInfo), core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void);
        if hres < 0 {
            hres = IClassFactory_CreateInstance((*ns).cf, core::ptr::null_mut::<IUnknown>(), core::ptr::addr_of!(IID_IInternetProtocolInfo), core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void);
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

    if !ns.is_null() && hres >= 0 {
        return ret;
    }

    hres = get_protocol_cf(core::ptr::addr_of_mut!(schema) as *mut WCHAR as LPCWSTR, schema_len, core::ptr::null_mut::<CLSID>(), core::ptr::addr_of_mut!(cf));
    if hres < 0 {
        return core::ptr::null_mut();
    }

    hres = IClassFactory_QueryInterface(cf, core::ptr::addr_of!(IID_IInternetProtocolInfo), core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void);
    if hres < 0 {
        IClassFactory_CreateInstance(cf, core::ptr::null_mut::<IUnknown>(), core::ptr::addr_of!(IID_IInternetProtocolInfo), core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void);
    }
    IClassFactory_Release(cf);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn get_protocol_handler(
    mut uri: *mut IUri,
    mut clsid: *mut CLSID,
    mut ret: *mut *mut IClassFactory,
) -> HRESULT {
    let mut ns: *mut name_space = core::ptr::null_mut();
    let mut scheme: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    *ret = core::ptr::null_mut();

    /* FIXME: Avoid GetSchemeName call for known schemes */
    hres = IUri_GetSchemeName(uri, core::ptr::addr_of_mut!(scheme));
    if hres < 0 {
        return hres;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    ns = find_name_space(scheme as LPCWSTR);
    if !ns.is_null() {
        *ret = (*ns).cf;
        IClassFactory_AddRef(*ret);
        if !clsid.is_null() {
            *clsid = (*ns).clsid;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

    hres = if !(*ret).is_null() {
        S_OK
    } else {
        get_protocol_cf(
            scheme as LPCWSTR,
            SysStringLen(scheme) as DWORD,
            clsid,
            ret,
        )
    };
    SysFreeString(scheme);
    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn get_mime_filter(mut mime: LPCWSTR) -> *mut IInternetProtocol {
    let mut cf: *mut IClassFactory = core::ptr::null_mut();
    let mut ret: *mut IInternetProtocol = core::ptr::null_mut();
    let mut iter: *mut mime_filter = core::ptr::null_mut();
    let mut hlist: HKEY = core::ptr::null_mut();
    let mut hfilter: HKEY = core::ptr::null_mut();
    let mut clsidw: [WCHAR; 64] = [0; 64];
    let mut clsid: CLSID = core::mem::zeroed();
    let mut res: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut size: DWORD = 0;
    let mut hres: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    iter = ((*core::ptr::addr_of_mut!(mime_filter_list)).next as *mut u8)
        .sub(core::mem::offset_of!(mime_filter, entry)) as *mut mime_filter;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(mime_filter_list) {
        if wcscmp((*iter).mime, mime) == 0 {
            cf = (*iter).cf;
            break;
        } else {
            iter = ((*iter).entry.next as *mut u8)
                .sub(core::mem::offset_of!(mime_filter, entry)) as *mut mime_filter;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

    if !cf.is_null() {
        hres = IClassFactory_CreateInstance(
            cf,
            core::ptr::null_mut(),
            core::ptr::addr_of!(IID_IInternetProtocol),
            core::ptr::addr_of_mut!(ret) as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            WARN!("CreateInstance failed: %08lx\n", hres);
            return core::ptr::null_mut();
        }

        return ret;
    }

    res = RegOpenKeyW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_C0603E20189A.as_ptr(),
        core::ptr::addr_of_mut!(hlist),
    ) as DWORD;
    if res != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    res = RegOpenKeyW(hlist, mime, core::ptr::addr_of_mut!(hfilter)) as DWORD;
    CloseHandle(hlist as HANDLE);
    if res != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    size = core::mem::size_of::<[WCHAR; 64]>() as DWORD;
    res = RegQueryValueExW(
        hfilter,
        RUSTCONV_WSTR_AFF3436D7481.as_ptr(),
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(type_0),
        core::ptr::addr_of_mut!(clsidw) as *mut WCHAR as *mut BYTE,
        core::ptr::addr_of_mut!(size),
    ) as DWORD;
    CloseHandle(hfilter as HANDLE);
    if res != ERROR_SUCCESS || type_0 != REG_SZ {
        WARN!("Could not get filter CLSID for %s\n", debugstr_w(mime));
        return core::ptr::null_mut();
    }

    hres = CLSIDFromString(
        core::ptr::addr_of_mut!(clsidw) as *mut WCHAR as LPCOLESTR,
        core::ptr::addr_of_mut!(clsid),
    );
    if hres < 0 {
        WARN!("CLSIDFromString failed for %s (%lx)\n", debugstr_w(mime), hres);
        return core::ptr::null_mut();
    }

    hres = CoCreateInstance(
        core::ptr::addr_of_mut!(clsid),
        core::ptr::null_mut(),
        CLSCTX_INPROC_SERVER,
        core::ptr::addr_of!(IID_IInternetProtocol),
        core::ptr::addr_of_mut!(ret) as *mut LPVOID,
    );
    if hres < 0 {
        WARN!("CoCreateInstance failed: %08lx\n", hres);
        return core::ptr::null_mut();
    }

    return ret;
}

unsafe extern "system" fn InternetSession_QueryInterface(iface: *mut IInternetSession, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(core::ptr::addr_of!(IID_IUnknown), riid) != false || IsEqualGUID!(core::ptr::addr_of!(IID_IInternetSession), riid) != false {
        *ppv = iface as *mut core::ffi::c_void;
        IInternetSession_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn InternetSession_AddRef(iface: *mut IInternetSession) -> ULONG {
    URLMON_LockModule();
    return 2;
}

unsafe extern "system" fn InternetSession_Release(iface: *mut IInternetSession) -> ULONG {
    URLMON_UnlockModule();
    return 1;
}

unsafe extern "system" fn InternetSession_RegisterNameSpace(
    mut iface: *mut IInternetSession,
    mut pCF: *mut IClassFactory,
    rclsid: *const CLSID,
    mut pwzProtocol: LPCWSTR,
    mut cPatterns: ULONG,
    mut ppwzPatterns: *const LPCWSTR,
    mut dwReserved: DWORD,
) -> HRESULT {
    TRACE!(
        "(%p %s %s %ld %p %ld)\n",
        pCF,
        debugstr_guid(rclsid as *const _GUID),
        debugstr_w(pwzProtocol as *const WCHAR),
        cPatterns,
        ppwzPatterns,
        dwReserved
    );
    if cPatterns != 0 || !ppwzPatterns.is_null() {
        FIXME!("patterns not supported\n");
    }
    if dwReserved != 0 {
        WARN!("dwReserved = %ld\n", dwReserved);
    }
    if pCF.is_null() || pwzProtocol.is_null() {
        return E_INVALIDARG;
    }
    return register_namespace(pCF, rclsid as *const IID, pwzProtocol, (FALSE) as BOOL);
}

unsafe extern "system" fn InternetSession_UnregisterNameSpace(
    iface: *mut IInternetSession,
    pCF: *mut IClassFactory,
    pszProtocol: LPCWSTR,
) -> HRESULT {
    TRACE!("(%p %s)\n", pCF, debugstr_w(pszProtocol));

    if pCF.is_null() || pszProtocol.is_null() {
        return E_INVALIDARG;
    }

    return unregister_namespace(pCF, pszProtocol);
}

unsafe extern "system" fn InternetSession_RegisterMimeFilter(iface: *mut IInternetSession, pCF: *mut IClassFactory, rclsid: REFCLSID, pwzType: LPCWSTR) -> HRESULT {
    let mut filter: *mut mime_filter;

    filter = malloc(core::mem::size_of::<mime_filter>() as usize) as *mut mime_filter;

    IClassFactory_AddRef(pCF);
    (*filter).cf = pCF;
    (*filter).clsid = *rclsid;
    (*filter).mime = wcsdup(pwzType) as LPWSTR;

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    list_add_head(core::ptr::addr_of_mut!(mime_filter_list), core::ptr::addr_of_mut!((*filter).entry));

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

    return S_OK;
}

unsafe extern "system" fn InternetSession_UnregisterMimeFilter(
    iface: *mut IInternetSession,
    pCF: *mut IClassFactory,
    pwzType: LPCWSTR,
) -> HRESULT {
    let mut iter: *mut mime_filter = core::ptr::null_mut();

    TRACE!("(%p %s)\n", pCF, debugstr_w(pwzType));

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

    iter = ((*core::ptr::addr_of_mut!(mime_filter_list)).next as *mut u8)
        .sub(core::mem::offset_of!(mime_filter, entry)) as *mut mime_filter;
    while core::ptr::addr_of_mut!((*iter).entry) != core::ptr::addr_of_mut!(mime_filter_list) {
        if (*iter).cf == pCF
            && wcscmp((*iter).mime as *const u16, pwzType as *const u16) == 0
        {
            list_remove(core::ptr::addr_of_mut!((*iter).entry));

            LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

            IClassFactory_Release((*iter).cf);
            free((*iter).mime as *mut core::ffi::c_void);
            free(iter as *mut core::ffi::c_void);
            return S_OK;
        }
        iter = ((*iter).entry.next as *mut u8)
            .sub(core::mem::offset_of!(mime_filter, entry)) as *mut mime_filter;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));
    return S_OK;
}

unsafe extern "system" fn InternetSession_CreateBinding(iface: *mut IInternetSession, pBC: LPBC, szUrl: LPCWSTR, pUnkOuter: *mut IUnknown, ppUnk: *mut *mut IUnknown, ppOInetProt: *mut *mut IInternetProtocol, dwOption: DWORD) -> HRESULT {
    let mut protocol: *mut BindProtocol = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if !pBC.is_null() || !pUnkOuter.is_null() || !ppUnk.is_null() || dwOption != 0 {
        FIXME!("Unsupported arguments\n");
    }

    hres = create_binding_protocol(core::ptr::addr_of_mut!(protocol));
    if hres < 0 {
        return hres;
    }

    *ppOInetProt = core::ptr::addr_of_mut!((*protocol).IInternetProtocolEx_iface) as *mut IInternetProtocol;
    return S_OK;
}
unsafe extern "system" fn InternetSession_SetSessionOption(
    iface: *mut IInternetSession,
    dwOption: DWORD,
    pBuffer: LPVOID,
    dwBufferLength: DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    // FIXME("(%08lx %p %ld %ld)\n", dwOption, pBuffer, dwBufferLength, dwReserved);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn CoInternetGetSession(dwSessionMode: DWORD, ppIInternetSession: *mut *mut IInternetSession, dwReserved: DWORD) -> HRESULT {
    if dwSessionMode != 0 {
        ERR!("dwSessionMode=%ld\n", dwSessionMode);
    }
    if dwReserved != 0 {
        ERR!("dwReserved=%ld\n", dwReserved);
    }

    IInternetSession_AddRef(core::ptr::addr_of_mut!(InternetSession));
    *ppIInternetSession = core::ptr::addr_of_mut!(InternetSession);
    return S_OK;
}

unsafe extern "C" fn get_url_encoding(root: HKEY, encoding: *mut DWORD) -> BOOL {
    let mut size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let mut res: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut hkey: HKEY = core::ptr::null_mut();
    res = RegOpenKeyW(
        root,
        RUSTCONV_WSTR_8296D9E8B685.as_ptr(),
        core::ptr::addr_of_mut!(hkey),
    ) as DWORD;
    if res != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }
    res = RegQueryValueExW(
        hkey,
        RUSTCONV_WSTR_33CE0C78399F.as_ptr(),
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!(type_0),
        encoding as LPBYTE,
        core::ptr::addr_of_mut!(size),
    ) as DWORD;
    RegCloseKey(hkey);
    return (res == ERROR_SUCCESS) as BOOL;
}

unsafe extern "C" fn obtain_user_agent(mut version: ::core::ffi::c_uint, mut ret: *mut WCHAR, mut size: size_t) -> size_t {
    let mut is_wow: BOOL = 0;
    let mut quirks: BOOL = (FALSE) as BOOL;
    let mut use_current: BOOL = (FALSE) as BOOL;
    let mut info: OSVERSIONINFOW = core::mem::zeroed();
    info.dwOSVersionInfoSize = core::mem::size_of::<OSVERSIONINFOW>() as DWORD;
    let mut os_type: *const WCHAR = core::ptr::null();
    let mut is_nt: *const WCHAR = core::ptr::null();
    let mut res: DWORD = 0;
    let mut len: size_t = 0;
    let mut key: HKEY = core::ptr::null_mut();

    if (version & UAS_EXACTLEGACY) != 0 {
        version &= !UAS_EXACTLEGACY;
        if version == 7 {
            quirks = (TRUE) as BOOL;
        } else {
            use_current = (TRUE) as BOOL;
            version = 7;
        }
    }

    if version > 11 {
        version = 11;
    }

    if version < 7 || use_current != 0 {
        EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));
        if !user_agent.is_null() {
            len = wcslen(user_agent) + 1;
            memcpy(
                ret as *mut core::ffi::c_void,
                user_agent as *const core::ffi::c_void,
                min!(size, len).wrapping_mul(core::mem::size_of::<WCHAR>()),
            );
        }
        LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));
        if len != 0 {
            return len;
        }
    }

    if version < 7 {
        version = 7;
    }

    swprintf(
        ret,
        size,
        RUSTCONV_WSTR_7223529E8880.as_ptr(),
        if version < 9 {
            RUSTCONV_WSTR_7D0E6A83C42D.as_ptr()
        } else {
            RUSTCONV_WSTR_87B674734BCC.as_ptr()
        },
    );
    len = lstrlenW(ret as LPCWSTR) as size_t;
    if version < 11 {
        swprintf(
            ret.add(len),
            size.wrapping_sub(len),
            RUSTCONV_WSTR_6178F09C43C7.as_ptr(),
            version,
        );
        len += wcslen(ret.add(len)) as size_t;
    }

    GetVersionExW(core::ptr::addr_of_mut!(info));
    is_nt = if info.dwPlatformId == VER_PLATFORM_WIN32_NT {
        RUSTCONV_WSTR_7F8BC6CEE70F.as_ptr()
    } else {
        RUSTCONV_WSTR_96A296D224F2.as_ptr()
    };

    if core::mem::size_of::<*mut core::ffi::c_void>() == 8 as usize {
        // session.c:557 is `#ifdef __x86_64__` "; Win64; x64" `#else` "; Win64": the
        // translation was preprocessed for amd64 and kept only the x64 arm, so arm64 claimed
        // x64 (urlmon_winetest misc: 35 user-agent failures the C does not have).
        #[cfg(target_arch = "x86_64")]
        {
            os_type = RUSTCONV_WSTR_DFA1C94B561B.as_ptr();
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            os_type = WSTR_SEMI_WIN64.as_ptr();
        }
    } else if IsWow64Process(GetCurrentProcess(), core::ptr::addr_of_mut!(is_wow)) != 0 && is_wow != 0 {
        os_type = RUSTCONV_WSTR_ECFABD7DED5C.as_ptr();
    } else {
        os_type = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }

    swprintf(
        ret.add(len),
        size.wrapping_sub(len),
        RUSTCONV_WSTR_FBCB7F382634.as_ptr(),
        is_nt,
        info.dwMajorVersion,
        info.dwMinorVersion,
        os_type,
    );
    len = lstrlenW(ret as LPCWSTR) as size_t;

    if quirks == 0 {
        wcscpy(ret.add(len), RUSTCONV_WSTR_9FC2ED909AC7.as_ptr());
        len += ARRAY_SIZE!(RUSTCONV_WSTR_9FC2ED909AC7) as usize - 1;
    }

    if version < 9 {
        res = RegOpenKeyW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_E741FA32C217.as_ptr(), core::ptr::addr_of_mut!(key)) as DWORD;
        if res == ERROR_SUCCESS {
            let mut value_len: DWORD = 0;
            let mut idx: DWORD = 0;

            idx = 0;
            loop {
                *ret.add(len) = ';' as u32 as WCHAR;
                len += 1;
                *ret.add(len) = ' ' as u32 as WCHAR;
                len += 1;

                value_len = size.wrapping_sub(len).wrapping_sub(2) as DWORD;
                res = RegEnumValueW(
                    key,
                    idx,
                    ret.add(len),
                    core::ptr::addr_of_mut!(value_len),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                ) as DWORD;
                if res != ERROR_SUCCESS {
                    break;
                }

                len += value_len as size_t;
                idx += 1;
            }

            RegCloseKey(key);
            if idx != 0 {
                len -= 2;
            }
        }
    }

    wcscpy(
        ret.add(len),
        if version >= 11 {
            RUSTCONV_WSTR_395C9FA4EFA6.as_ptr()
        } else {
            RUSTCONV_WSTR_4F2D892D6AF4.as_ptr()
        },
    );
    len += wcslen(ret.add(len)) as size_t + 1;

    return len;
}

unsafe extern "C" fn ensure_user_agent() {
    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));
    if user_agent.is_null() {
        let mut buf: [WCHAR; 1024] = [0; 1024];
        obtain_user_agent(
            0,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR,
            (ARRAY_SIZE!(buf)) as size_t,
        );
        user_agent = wcsdup(core::ptr::addr_of_mut!(buf) as *mut WCHAR) as LPWSTR;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));
}
#[no_mangle]
pub unsafe extern "C" fn get_useragent() -> LPWSTR {
    let mut ret: LPWSTR;

    ensure_user_agent();

    EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));
    ret = wcsdup(user_agent as *const WCHAR) as LPWSTR;
    LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn UrlMkGetSessionOption(
    dwOption: DWORD,
    pBuffer: LPVOID,
    dwBufferLength: DWORD,
    pdwBufferLength: *mut DWORD,
    dwReserved: DWORD,
) -> HRESULT {
    if dwReserved != 0 {
        WARN!("dwReserved = %ld\n", dwReserved);
    }

    match dwOption {
        URLMON_OPTION_USERAGENT => {
            let mut hres: HRESULT = E_OUTOFMEMORY;
            let mut size: DWORD = 0;

            if pdwBufferLength.is_null() {
                return E_INVALIDARG;
            }

            EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

            ensure_user_agent();
            if !user_agent.is_null() {
                size = WideCharToMultiByte(
                    CP_ACP as UINT,
                    0 as DWORD,
                    user_agent as LPCWSTR,
                    -(1 as ::core::ffi::c_int),
                    core::ptr::null_mut::<CHAR>(),
                    0 as ::core::ffi::c_int,
                    core::ptr::null::<CHAR>(),
                    core::ptr::null_mut::<BOOL>(),
                ) as DWORD;
                *pdwBufferLength = size;
                if size <= dwBufferLength {
                    if !pBuffer.is_null() {
                        WideCharToMultiByte(
                            CP_ACP as UINT,
                            0 as DWORD,
                            user_agent as LPCWSTR,
                            -(1 as ::core::ffi::c_int),
                            pBuffer as LPSTR,
                            size as ::core::ffi::c_int,
                            core::ptr::null::<CHAR>(),
                            core::ptr::null_mut::<BOOL>(),
                        );
                    } else {
                        hres = E_INVALIDARG;
                    }
                }
            }

            LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));

            /* Tests prove that we have to return E_OUTOFMEMORY on success. */
            return hres;
        }
        URLMON_OPTION_URL_ENCODING => {
            let mut encoding: DWORD = 0 as DWORD;

            if pBuffer.is_null()
                || (dwBufferLength as usize) < ::core::mem::size_of::<DWORD>() as usize
                || pdwBufferLength.is_null()
            {
                return E_INVALIDARG;
            }

            if get_url_encoding(HKEY_CURRENT_USER as HKEY, core::ptr::addr_of_mut!(encoding)) == 0 {
                get_url_encoding(HKEY_LOCAL_MACHINE as HKEY, core::ptr::addr_of_mut!(encoding));
            }

            *pdwBufferLength = ::core::mem::size_of::<DWORD>() as DWORD;
            *(pBuffer as *mut DWORD) = (if encoding != 0 {
                URL_ENCODING_DISABLE_UTF8 as ::core::ffi::c_int
            } else {
                URL_ENCODING_ENABLE_UTF8 as ::core::ffi::c_int
            }) as DWORD;
            return S_OK;
        }
        _ => {
            FIXME!("unsupported option %lx\n", dwOption);
        }
    }

    return E_INVALIDARG;
}

#[no_mangle]
pub unsafe extern "system" fn UrlMkSetSessionOption(
    dwOption: DWORD,
    pBuffer: LPVOID,
    dwBufferLength: DWORD,
    Reserved: DWORD,
) -> HRESULT {
    TRACE!("(%lx %p %lx)\n", dwOption, pBuffer, dwBufferLength);
    match dwOption {
        URLMON_OPTION_USERAGENT => {
            let mut new_user_agent: LPWSTR = core::ptr::null_mut();
            let buf: *mut core::ffi::c_char = pBuffer as *mut core::ffi::c_char;
            let mut len: DWORD;
            let mut size: DWORD;

            if pBuffer.is_null() || dwBufferLength == 0 {
                return E_INVALIDARG;
            }

            len = 0 as DWORD;
            while len < dwBufferLength && *buf.offset(len as isize) as i32 != 0 {
                len = len.wrapping_add(1);
            }

            TRACE!("Setting user agent %s\n", debugstr_an(buf, len as i32));

            size = MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                buf as LPCSTR,
                len as i32,
                core::ptr::null_mut(),
                0 as i32,
            ) as DWORD;
            new_user_agent = malloc(
                (size.wrapping_add(1 as DWORD) as usize)
                    .wrapping_mul(core::mem::size_of::<WCHAR>()),
            ) as LPWSTR;
            if new_user_agent.is_null() {
                return E_OUTOFMEMORY;
            }
            MultiByteToWideChar(
                CP_ACP as UINT,
                0 as DWORD,
                buf as LPCSTR,
                len as i32,
                new_user_agent,
                size as i32,
            );
            *new_user_agent.offset(size as isize) = 0 as WCHAR;

            EnterCriticalSection(core::ptr::addr_of_mut!(session_cs));

            free(user_agent as *mut core::ffi::c_void);
            user_agent = new_user_agent;
            user_agent_set = TRUE as BOOL;
            update_user_agent(user_agent as *mut WCHAR);

            LeaveCriticalSection(core::ptr::addr_of_mut!(session_cs));
        }
        _ => {
            FIXME!("Unknown option %lx\n", dwOption);
            return E_INVALIDARG;
        }
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn ObtainUserAgentString(option: DWORD, ret: *mut CHAR, ret_size: *mut DWORD) -> HRESULT {
    let mut size: DWORD = 0;
    let mut len: DWORD = 0;
    let mut buf: [WCHAR; 1024] = [0; 1024];
    let mut hres: HRESULT = S_OK;

    if ret.is_null() || ret_size.is_null() {
        return E_INVALIDARG;
    }

    len = obtain_user_agent(option, core::ptr::addr_of_mut!(buf) as *mut WCHAR, (ARRAY_SIZE!(buf)) as size_t) as DWORD;
    size = WideCharToMultiByte(
        CP_ACP,
        0,
        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
        len as i32,
        core::ptr::null_mut::<CHAR>(),
        0,
        core::ptr::null::<CHAR>(),
        core::ptr::null_mut::<BOOL>(),
    ) as DWORD;
    if size <= *ret_size {
        WideCharToMultiByte(
            CP_ACP,
            0,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            len as i32,
            ret as LPSTR,
            (*ret_size).wrapping_add(1) as i32,
            core::ptr::null::<CHAR>(),
            core::ptr::null_mut::<BOOL>(),
        );
    } else {
        hres = E_OUTOFMEMORY;
    }

    *ret_size = size;
    return hres;
}

#[no_mangle]
pub unsafe extern "system" fn MapBrowserEmulationModeToUserAgent(arg: *const c_void, ret: *mut *mut WCHAR) -> HRESULT {
    let mut size: DWORD = 0;
    let mut version: DWORD = 0;
    let mut ua: *const WCHAR = core::ptr::null();
    let mut buf: [WCHAR; 1024] = [0; 1024];
    WINE_TRACE!("%p %p: semi-stub\n", arg, ret);
    if user_agent_set != 0 {
        /* Native ignores first arg if custom user agent has been set, doesn't crash even if NULL */
        size = (((wcslen(user_agent as *const WCHAR) as usize) + 1)
            * core::mem::size_of::<WCHAR>()) as DWORD;
        ua = user_agent as *const WCHAR;
    } else {
        *ret = core::ptr::null_mut();

        /* First arg seems to be a pointer to a structure of unknown size, and crashes
           if it's too small (or filled with arbitrary values from the stack). For our
           purposes, we only check first field which seems to be the requested version. */
        version = *(arg as *const DWORD);
        if version == 5 {
            version = 7;
        }
        if version < 7 || version > 11 {
            return E_FAIL;
        }

        size = (obtain_user_agent(
            version as c_uint,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR,
            (ARRAY_SIZE!(buf)) as size_t,
        ) as usize
            * core::mem::size_of::<WCHAR>()) as DWORD;
        ua = core::ptr::addr_of_mut!(buf) as *mut WCHAR;
    }

    *ret = CoTaskMemAlloc(size as SIZE_T) as *mut WCHAR;
    if (*ret).is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        *ret as *mut c_void,
        ua as *const c_void,
        size as usize,
    );
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn free_session() {
    let mut ns_iter: *mut name_space = core::ptr::null_mut();
    let mut ns_last: *mut name_space = core::ptr::null_mut();
    let mut mf_iter: *mut mime_filter = core::ptr::null_mut();
    let mut mf_last: *mut mime_filter = core::ptr::null_mut();
    ns_iter = (name_space_list.next as *mut u8)
        .offset(-(core::mem::offset_of!(name_space, entry) as isize)) as *mut name_space;
    ns_last = ((*ns_iter).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(name_space, entry) as isize)) as *mut name_space;
    while core::ptr::addr_of_mut!((*ns_iter).entry) != core::ptr::addr_of_mut!(name_space_list) {
        if (*ns_iter).urlmon == 0 {
            IClassFactory_Release((*ns_iter).cf);
        }
        free((*ns_iter).protocol as *mut core::ffi::c_void);
        free(ns_iter as *mut core::ffi::c_void);
        ns_iter = ns_last;
        ns_last = ((*ns_iter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(name_space, entry) as isize)) as *mut name_space;
    }
    mf_iter = (mime_filter_list.next as *mut u8)
        .offset(-(core::mem::offset_of!(mime_filter, entry) as isize)) as *mut mime_filter;
    mf_last = ((*mf_iter).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(mime_filter, entry) as isize)) as *mut mime_filter;
    while core::ptr::addr_of_mut!((*mf_iter).entry) != core::ptr::addr_of_mut!(mime_filter_list) {
        IClassFactory_Release((*mf_iter).cf);
        free((*mf_iter).mime as *mut core::ffi::c_void);
        free(mf_iter as *mut core::ffi::c_void);
        mf_iter = mf_last;
        mf_last = ((*mf_iter).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(mime_filter, entry) as isize)) as *mut mime_filter;
    }
    free(user_agent as *mut core::ffi::c_void);
}

// COM vtable tables — generated from session.c by vtbl_gen.py
/// session.c:443 `static const IInternetSessionVtbl InternetSessionVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static InternetSessionVtbl: IInternetSessionVtbl = IInternetSessionVtbl {
    QueryInterface: Some(InternetSession_QueryInterface),
    AddRef: Some(InternetSession_AddRef),
    Release: Some(InternetSession_Release),
    RegisterNameSpace: Some(InternetSession_RegisterNameSpace),
    UnregisterNameSpace: Some(InternetSession_UnregisterNameSpace),
    RegisterMimeFilter: Some(InternetSession_RegisterMimeFilter),
    UnregisterMimeFilter: Some(InternetSession_UnregisterMimeFilter),
    CreateBinding: Some(InternetSession_CreateBinding),
    SetSessionOption: Some(InternetSession_SetSessionOption),
};
