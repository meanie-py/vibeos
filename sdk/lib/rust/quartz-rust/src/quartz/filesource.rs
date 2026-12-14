// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_03474AB8713D: [u16; 24] = [
    0x0077u16, 0x0069, 0x006E, 0x0065, 0x005F, 0x0071, 0x007A, 0x005F, 0x0061, 0x0073,
    0x0079, 0x006E, 0x0063, 0x005F, 0x0072, 0x0065, 0x0061, 0x0064, 0x0065, 0x0072,
    0x005F, 0x0069, 0x006F, 0x0000,
];
pub static RUSTCONV_WSTR_12B02B885586: [u16; 7] = [0x004Fu16, 0x0075, 0x0074, 0x0070, 0x0075, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_8A7837CAF8C9: [u16; 11] = [
    0x0045u16, 0x0078, 0x0074, 0x0065, 0x006E, 0x0073, 0x0069, 0x006F, 0x006E, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_AF6A05AB0190: [u16; 8] = [0x0053u16, 0x0075, 0x0062, 0x0074, 0x0079, 0x0070, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_B5E98B260D38: [u16; 11] = [
    0x004Du16, 0x0065, 0x0064, 0x0069, 0x0061, 0x0020, 0x0054, 0x0079, 0x0070, 0x0065,
    0x0000,
];
pub static RUSTCONV_WSTR_D63A45B97C77: [u16; 14] = [
    0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0020, 0x0046, 0x0069, 0x006C,
    0x0074, 0x0065, 0x0072, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut default_mt: AM_MEDIA_TYPE = _AMMediaType {
    majortype: _GUID {
        Data1: 0xe436eb83 as ::core::ffi::c_uint,
        Data2: 0x524f as ::core::ffi::c_ushort,
        Data3: 0x11ce as ::core::ffi::c_ushort,
        Data4: [
            0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        ],
    },
    subtype: _GUID {
        Data1: 0 as ::core::ffi::c_uint,
        Data2: 0 as ::core::ffi::c_ushort,
        Data3: 0 as ::core::ffi::c_ushort,
        Data4: unsafe { ::core::mem::zeroed() },
    },
    bFixedSizeSamples: (TRUE as i32),
    bTemporalCompression: (FALSE as i32),
    lSampleSize: 1 as ULONG,
    formattype: _GUID {
        Data1: 0 as ::core::ffi::c_uint,
        Data2: 0 as ::core::ffi::c_ushort,
        Data3: 0 as ::core::ffi::c_ushort,
        Data4: unsafe { ::core::mem::zeroed() },
    },
    pUnk: ::core::ptr::null::<IUnknown>() as *mut IUnknown,
    cbFormat: 0 as ULONG,
    pbFormat: ::core::ptr::null::<BYTE>() as *mut BYTE,
};

static mut filter_ops: strmbase_filter_ops = unsafe {
    strmbase_filter_ops {
        filter_get_pin: Some(
            async_reader_get_pin
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    ::core::ffi::c_uint,
                ) -> *mut strmbase_pin,
        ),
        filter_destroy: Some(
            async_reader_destroy as unsafe extern "C" fn(*mut strmbase_filter) -> (),
        ),
        filter_query_interface: Some(
            async_reader_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_filter,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        filter_init_stream: None,
        filter_start_stream: None,
        filter_stop_stream: None,
        filter_cleanup_stream: None,
        filter_wait_state: None,
    }
};

static mut source_ops: strmbase_source_ops = unsafe {
    strmbase_source_ops {
        base: strmbase_pin_ops {
            pin_query_accept: Some(
                source_query_accept
                    as unsafe extern "C" fn(*mut strmbase_pin, *const AM_MEDIA_TYPE) -> HRESULT,
            ),
            pin_get_media_type: Some(
                source_get_media_type
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        ::core::ffi::c_uint,
                        *mut AM_MEDIA_TYPE,
                    ) -> HRESULT,
            ),
            pin_query_interface: Some(
                source_query_interface
                    as unsafe extern "C" fn(
                        *mut strmbase_pin,
                        *const IID,
                        *mut *mut ::core::ffi::c_void,
                    ) -> HRESULT,
            ),
        },
        pfnAttemptConnection: Some(
            FileAsyncReaderPin_AttemptConnection,
        ),
        pfnDecideBufferSize: None,
        pfnDecideAllocator: None,
        source_disconnect: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(quartz): debug channel macro, not emitted.

#[repr(C)]
pub struct request {
    pub sample: *mut IMediaSample,
    pub cookie: DWORD_PTR,
    pub ovl: OVERLAPPED,
}

#[repr(C)]
pub struct async_reader {
    pub filter: strmbase_filter,
    pub IFileSourceFilter_iface: IFileSourceFilter,

    pub source: strmbase_source,
    pub IAsyncReader_iface: IAsyncReader,

    pub pszFileName: LPOLESTR,
    pub mt: AM_MEDIA_TYPE,
    pub file: HANDLE,
    pub port: HANDLE,
    pub io_thread: HANDLE,
    pub file_size: LARGE_INTEGER,
    pub sample_cs: CRITICAL_SECTION,
    pub flushing: BOOL,
    pub requests: *mut request,
    pub max_requests: u32,
    pub sample_cv: CONDITION_VARIABLE,
}
unsafe extern "C" fn impl_from_strmbase_filter(iface: *mut strmbase_filter) -> *mut async_reader {
    return (iface as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(async_reader, filter) as ULONG_PTR)
        as *mut async_reader;
}

unsafe extern "C" fn impl_from_IFileSourceFilter(iface: *mut IFileSourceFilter) -> *mut async_reader {
    return (iface as *mut u8).sub(core::mem::offset_of!(async_reader, IFileSourceFilter_iface)) as *mut async_reader;
}

unsafe extern "C" fn byte_from_hex_char(mut c: WCHAR) -> ::core::ffi::c_int {
    if '0' as i32 <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= '9' as i32 {
        return c as ::core::ffi::c_int - '0' as i32;
    }
    if 'a' as i32 <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'f' as i32 {
        return c as ::core::ffi::c_int - 'a' as i32 + 10 as ::core::ffi::c_int;
    }
    if 'A' as i32 <= c as ::core::ffi::c_int && c as ::core::ffi::c_int <= 'F' as i32 {
        return c as ::core::ffi::c_int - 'A' as i32 + 10 as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}

unsafe extern "C" fn process_pattern_string(mut pattern: *const WCHAR, mut file: HANDLE) -> BOOL {
    let mut size: ULONG = 0;
    let mut offset: ULONG = 0;
    let mut i: ULONG = 0;
    let mut ret_size: ULONG = 0;
    let mut mask: *mut BYTE = core::ptr::null_mut();
    let mut expect: *mut BYTE = core::ptr::null_mut();
    let mut actual: *mut BYTE = core::ptr::null_mut();
    let mut d: core::ffi::c_int = 0;
    let mut ret: BOOL = (TRUE as i32);

    /* format: "offset, size, mask, value" */

    offset = wcstol(pattern, core::ptr::null_mut(), 10 as core::ffi::c_int) as ULONG;

    pattern = wcschr(pattern, ',' as WCHAR);
    if pattern.is_null() {
        return (FALSE) as BOOL;
    }
    pattern = pattern.add(1);

    size = wcstol(pattern, core::ptr::null_mut(), 10 as core::ffi::c_int) as ULONG;
    mask = malloc(size as usize) as *mut BYTE;
    expect = malloc(size as usize) as *mut BYTE;
    memset(mask as *mut core::ffi::c_void, 0xff as core::ffi::c_int, size as usize);

    pattern = wcschr(pattern, ',' as WCHAR);
    if pattern.is_null() {
        free(mask as *mut core::ffi::c_void);
        free(expect as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }
    pattern = pattern.add(1);
    while byte_from_hex_char(*pattern) == -1 && (*pattern != (',' as WCHAR)) {
        pattern = pattern.add(1);
    }

    i = 0;
    loop {
        d = byte_from_hex_char(*pattern);
        if !(d != -1 && (i / 2) < size) {
            break;
        }
        if i % 2 != 0 {
            let p = mask.add((i / 2) as usize);
            *p = (*p as core::ffi::c_int | d) as BYTE;
        } else {
            *mask.add((i / 2) as usize) = (d << 4) as BYTE;
        }
        pattern = pattern.add(1);
        i += 1;
    }

    pattern = wcschr(pattern, ',' as WCHAR);
    if pattern.is_null() {
        free(mask as *mut core::ffi::c_void);
        free(expect as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }
    pattern = pattern.add(1);
    while byte_from_hex_char(*pattern) == -1 && (*pattern != (',' as WCHAR)) {
        pattern = pattern.add(1);
    }

    i = 0;
    loop {
        d = byte_from_hex_char(*pattern);
        if !(d != -1 && (i / 2) < size) {
            break;
        }
        if i % 2 != 0 {
            let p = expect.add((i / 2) as usize);
            *p = (*p as core::ffi::c_int | d) as BYTE;
        } else {
            *expect.add((i / 2) as usize) = (d << 4) as BYTE;
        }
        pattern = pattern.add(1);
        i += 1;
    }

    actual = malloc(size as usize) as *mut BYTE;
    SetFilePointer(file, offset as LONG, core::ptr::null_mut(), FILE_BEGIN as DWORD);
    if ReadFile(
        file,
        actual as PVOID,
        size as DWORD,
        core::ptr::addr_of_mut!(ret_size),
        core::ptr::null_mut(),
    ) == 0
        || ret_size != size
    {
        free(actual as *mut core::ffi::c_void);
        free(expect as *mut core::ffi::c_void);
        free(mask as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < size {
        if (*actual.add(i as usize) as core::ffi::c_int & *mask.add(i as usize) as core::ffi::c_int)
            != *expect.add(i as usize) as core::ffi::c_int
        {
            ret = (FALSE as i32);
            break;
        }
        i += 1;
    }

    free(actual as *mut core::ffi::c_void);
    free(expect as *mut core::ffi::c_void);
    free(mask as *mut core::ffi::c_void);

    /* If there is a following tuple, then we must match that as well. */
    if ret != 0 {
        pattern = wcschr(pattern, ',' as WCHAR);
        if !pattern.is_null() {
            return process_pattern_string(pattern.add(1 as usize), file);
        }
    }

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn get_media_type(filename: *const WCHAR, majortype: *mut GUID, subtype: *mut GUID, source_clsid: *mut GUID) -> BOOL {
    let mut extensions_path: [WCHAR; 278] = [0; 278];
    {
        let init: [WCHAR; 22] = [
            'M' as WCHAR, 'e' as WCHAR, 'd' as WCHAR, 'i' as WCHAR, 'a' as WCHAR,
            ' ' as WCHAR, 'T' as WCHAR, 'y' as WCHAR, 'p' as WCHAR, 'e' as WCHAR,
            '\\' as WCHAR, 'E' as WCHAR, 'x' as WCHAR, 't' as WCHAR, 'e' as WCHAR,
            'n' as WCHAR, 's' as WCHAR, 'i' as WCHAR, 'o' as WCHAR, 'n' as WCHAR,
            's' as WCHAR, '\\' as WCHAR,
        ];
        let mut i: usize = 0;
        while i < 22 {
            extensions_path[i] = init[i];
            i += 1;
        }
    }
    let mut majortype_idx: DWORD = 0;
    let mut size: DWORD = 0;
    let mut ext: *const WCHAR = core::ptr::null();
    let mut parent_key: HKEY = core::ptr::null_mut();
    let mut file: HANDLE = core::ptr::null_mut();

    ext = wcsrchr(filename, '.' as WCHAR) as *const WCHAR;
    if !ext.is_null() {
        let mut guidstr: [WCHAR; 39] = [0; 39];
        let mut key: HKEY = core::ptr::null_mut();

        wcscat(&raw mut extensions_path as *mut WCHAR, ext);
        if RegOpenKeyExW(
            HKEY_CLASSES_ROOT,
            &raw mut extensions_path as *mut WCHAR as LPCWSTR,
            0,
            KEY_READ,
            &raw mut key,
        ) == 0
        {
            size = core::mem::size_of::<[WCHAR; 39]>() as DWORD;
            if !majortype.is_null()
                && RegQueryValueExW(
                    key,
                    RUSTCONV_WSTR_B5E98B260D38.as_ptr(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    &raw mut guidstr as *mut WCHAR as LPBYTE,
                    &raw mut size,
                ) == 0
            {
                CLSIDFromString(
                    &raw mut guidstr as *mut WCHAR as LPCOLESTR,
                    majortype as LPCLSID,
                );
            }

            size = core::mem::size_of::<[WCHAR; 39]>() as DWORD;
            if !subtype.is_null()
                && RegQueryValueExW(
                    key,
                    RUSTCONV_WSTR_AF6A05AB0190.as_ptr(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    &raw mut guidstr as *mut WCHAR as LPBYTE,
                    &raw mut size,
                ) == 0
            {
                CLSIDFromString(
                    &raw mut guidstr as *mut WCHAR as LPCOLESTR,
                    subtype as LPCLSID,
                );
            }

            size = core::mem::size_of::<[WCHAR; 39]>() as DWORD;
            if !source_clsid.is_null()
                && RegQueryValueExW(
                    key,
                    RUSTCONV_WSTR_D63A45B97C77.as_ptr(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    &raw mut guidstr as *mut WCHAR as LPBYTE,
                    &raw mut size,
                ) == 0
            {
                CLSIDFromString(
                    &raw mut guidstr as *mut WCHAR as LPCOLESTR,
                    source_clsid as LPCLSID,
                );
            }

            RegCloseKey(key);
            return (FALSE) as BOOL;
        }
    }

    file = CreateFileW(
        filename,
        GENERIC_READ,
        FILE_SHARE_READ | FILE_SHARE_DELETE,
        core::ptr::null_mut(),
        OPEN_EXISTING,
        0,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        WARN!(
            "Failed to open file %s, error %lu.\n",
            debugstr_w(filename),
            GetLastError()
        );
        return (FALSE) as BOOL;
    }

    if RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        RUSTCONV_WSTR_B5E98B260D38.as_ptr(),
        0,
        KEY_READ,
        &raw mut parent_key,
    ) != 0
    {
        CloseHandle(file);
        return (FALSE) as BOOL;
    }

    majortype_idx = 0;
    loop {
        let mut majortype_str: [WCHAR; 39] = [0; 39];
        let mut majortype_key: HKEY = core::ptr::null_mut();
        let mut subtype_idx: DWORD = 0;

        size = ARRAY_SIZE!(majortype_str) as DWORD;
        if RegEnumKeyExW(
            parent_key,
            majortype_idx,
            &raw mut majortype_str as LPWSTR,
            &raw mut size,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        ) != 0
        {
            break;
        }

        if !(wcscmp( // nolint: cmp-polarity-vs-c (inverted branch: the C `continue`s on equal)
            &raw mut majortype_str as *mut WCHAR,
            RUSTCONV_WSTR_8A7837CAF8C9.as_ptr(),
        ) == 0)
        {
            if !(RegOpenKeyExW(
                parent_key,
                &raw mut majortype_str as *mut WCHAR as LPCWSTR,
                0,
                KEY_READ,
                &raw mut majortype_key,
            ) != 0)
            {
                subtype_idx = 0;
                loop {
                    let mut subtype_str: [WCHAR; 39] =
                        [0; 39];
                    let mut pattern: *mut WCHAR = core::ptr::null_mut();
                    let mut value_idx: DWORD = 0;
                    let mut max_size: DWORD = 0;
                    let mut subtype_key: HKEY = core::ptr::null_mut();

                    size = ARRAY_SIZE!(subtype_str) as DWORD;
                    if RegEnumKeyExW(
                        majortype_key,
                        subtype_idx,
                        &raw mut subtype_str as LPWSTR,
                        &raw mut size,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                    ) != 0
                    {
                        break;
                    }

                    if !(RegOpenKeyExW(
                        majortype_key,
                        &raw mut subtype_str as *mut WCHAR as LPCWSTR,
                        0,
                        KEY_READ,
                        &raw mut subtype_key,
                    ) != 0)
                    {
                        if !(RegQueryInfoKeyW(
                            subtype_key,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                            &raw mut max_size,
                            core::ptr::null_mut(),
                            core::ptr::null_mut(),
                        ) != 0)
                        {
                            pattern = malloc(max_size as size_t) as *mut WCHAR;
                            value_idx = 0;
                            loop {
                                let mut value_name: [WCHAR; 14] =
                                    [0; 14];
                                let mut source_clsid_str: [WCHAR; 39] =
                                    [0; 39];
                                let mut value_len: DWORD = ARRAY_SIZE!(value_name) as DWORD;

                                size = max_size;
                                if RegEnumValueW(
                                    subtype_key,
                                    value_idx,
                                    &raw mut value_name as LPWSTR,
                                    &raw mut value_len,
                                    core::ptr::null_mut(),
                                    core::ptr::null_mut(),
                                    pattern as LPBYTE,
                                    &raw mut max_size,
                                ) != 0
                                {
                                    break;
                                }

                                if !(wcscmp( // nolint: cmp-polarity-vs-c (inverted branch: the C `continue`s on equal)
                                    &raw mut value_name as *mut WCHAR,
                                    RUSTCONV_WSTR_D63A45B97C77.as_ptr(),
                                ) == 0)
                                {
                                    if !(process_pattern_string(pattern, file) == 0) {
                                        if !majortype.is_null() {
                                            CLSIDFromString(
                                                &raw mut majortype_str as *mut WCHAR as LPCOLESTR,
                                                majortype as LPCLSID,
                                            );
                                        }
                                        if !subtype.is_null() {
                                            CLSIDFromString(
                                                &raw mut subtype_str as *mut WCHAR as LPCOLESTR,
                                                subtype as LPCLSID,
                                            );
                                        }
                                        size = core::mem::size_of::<[WCHAR; 39]>()
                                            as DWORD;
                                        if !source_clsid.is_null()
                                            && RegQueryValueExW(
                                                subtype_key,
                                                RUSTCONV_WSTR_D63A45B97C77.as_ptr(),
                                                core::ptr::null_mut(),
                                                core::ptr::null_mut(),
                                                &raw mut source_clsid_str as *mut WCHAR as LPBYTE,
                                                &raw mut size,
                                            ) == 0
                                        {
                                            CLSIDFromString(
                                                &raw mut source_clsid_str as *mut WCHAR
                                                    as LPCOLESTR,
                                                source_clsid as LPCLSID,
                                            );
                                        }

                                        free(pattern as *mut core::ffi::c_void);
                                        RegCloseKey(subtype_key);
                                        RegCloseKey(majortype_key);
                                        RegCloseKey(parent_key);
                                        CloseHandle(file);
                                        return (TRUE) as BOOL;
                                    }
                                }
                                value_idx = value_idx.wrapping_add(1);
                            }

                            free(pattern as *mut core::ffi::c_void);
                            RegCloseKey(subtype_key);
                        }
                    }
                    subtype_idx = subtype_idx.wrapping_add(1);
                }

                RegCloseKey(majortype_key);
            }
        }
        majortype_idx = majortype_idx.wrapping_add(1);
    }

    RegCloseKey(parent_key);
    CloseHandle(file);
    return (FALSE) as BOOL;
}

unsafe extern "C" fn async_reader_get_pin(
    mut iface: *mut strmbase_filter,
    mut index: ::core::ffi::c_uint,
) -> *mut strmbase_pin {
    let mut filter: *mut async_reader = impl_from_strmbase_filter(iface);
    if index == 0 && !(*filter).pszFileName.is_null() {
        return &raw mut (*filter).source.pin;
    }
    return ::core::ptr::null_mut::<strmbase_pin>();
}

unsafe extern "C" fn async_reader_destroy(mut iface: *mut strmbase_filter) {
    let mut filter: *mut async_reader = impl_from_strmbase_filter(iface);
    if !(*filter).pszFileName.is_null() {
        let mut i: ::core::ffi::c_uint = 0;
        if !(*filter).source.pin.peer.is_null() {
            IPin_Disconnect((*filter).source.pin.peer);
        }
        IPin_Disconnect(&raw mut (*filter).source.pin.IPin_iface);
        if !(*filter).requests.is_null() {
            i = 0 as ::core::ffi::c_uint;
            while i < (*filter).max_requests {
                CloseHandle((*(*filter).requests.offset(i as isize)).ovl.hEvent);
                i = i.wrapping_add(1);
            }
            free((*filter).requests as *mut ::core::ffi::c_void);
        }
        CloseHandle((*filter).file);
        strmbase_source_cleanup(&raw mut (*filter).source);

        free((*filter).pszFileName as *mut ::core::ffi::c_void);
        FreeMediaType(&raw mut (*filter).mt);
    }

    (*(*filter).sample_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        0 as DWORD_PTR;
    DeleteCriticalSection(&raw mut (*filter).sample_cs);

    PostQueuedCompletionStatus(
        (*filter).port,
        0 as DWORD,
        1 as ULONG_PTR,
        ::core::ptr::null_mut::<_OVERLAPPED>(),
    );
    WaitForSingleObject((*filter).io_thread, INFINITE as DWORD);
    CloseHandle((*filter).io_thread);
    CloseHandle((*filter).port);

    strmbase_filter_cleanup(&raw mut (*filter).filter);
    free(filter as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn async_reader_query_interface(iface: *mut strmbase_filter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut async_reader = impl_from_strmbase_filter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IFileSourceFilter)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IFileSourceFilter_iface) as *mut core::ffi::c_void;
        IUnknown_AddRef(*out as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn io_thread(arg: *mut core::ffi::c_void) -> DWORD {
    let filter: *mut async_reader = arg as *mut async_reader;
    let mut req: *mut request;
    let mut ovl: *mut OVERLAPPED = core::ptr::null_mut();
    let mut key: ULONG_PTR = core::mem::zeroed();
    let mut size: DWORD = core::mem::zeroed();
    let mut ret: BOOL;

    SetThreadDescription(GetCurrentThread(), RUSTCONV_WSTR_03474AB8713D.as_ptr());

    loop {
        ret = GetQueuedCompletionStatus((*filter).port, &mut size, &mut key, &mut ovl, INFINITE);

        if ret != 0 && key != 0 {
            break;
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));

        req = (ovl as ULONG_PTR).wrapping_sub(core::mem::offset_of!(request, ovl) as ULONG_PTR) as *mut request;

        assert!(req >= (*filter).requests && req < (*filter).requests.add((*filter).max_requests as usize));

        if ret != 0 {
            WakeConditionVariable(core::ptr::addr_of_mut!((*filter).sample_cv));
        } else {
            ERR!("GetQueuedCompletionStatus() returned failure, error %lu.\n", GetLastError());
            (*req).sample = core::ptr::null_mut();
        }

        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn async_reader_create(mut outer: *mut IUnknown, mut out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut async_reader = core::ptr::null_mut::<async_reader>();
    object = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<async_reader>() as size_t) as _,
    ) as *mut async_reader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    strmbase_filter_init(
        &raw mut (*object).filter,
        outer,
        &raw const CLSID_AsyncReader,
        &raw const filter_ops,
    );
    (*object).IFileSourceFilter_iface.lpVtbl = &raw const FileSource_Vtbl;
    (*object).IAsyncReader_iface.lpVtbl = &raw const FileAsyncReader_Vtbl;
    InitializeCriticalSectionEx(
        &raw mut (*object).sample_cs,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*object).sample_cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": FileAsyncReader.sample_cs\0").as_ptr() as DWORD_PTR;
    InitializeConditionVariable(&raw mut (*object).sample_cv);
    (*object).port = CreateIoCompletionPort(
        INVALID_HANDLE_VALUE,
        core::ptr::null_mut(),
        0 as ULONG_PTR,
        0 as DWORD,
    );
    (*object).io_thread = CreateThread(
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        0 as DWORD,
        Some(io_thread),
        object as PVOID,
        0 as DWORD,
        core::ptr::null_mut::<DWORD>(),
    );
    *out = &raw mut (*object).filter.IUnknown_inner;
    return S_OK;
}

unsafe extern "system" fn FileSource_QueryInterface(iface: *mut IFileSourceFilter, riid: *const GUID, ppv: *mut LPVOID) -> HRESULT {
    let filter: *mut async_reader = impl_from_IFileSourceFilter(iface);
    return IBaseFilter_QueryInterface(&raw mut (*filter).filter.IBaseFilter_iface, riid, ppv as *mut *mut ::core::ffi::c_void);
}

unsafe extern "system" fn FileSource_AddRef(iface: *mut IFileSourceFilter) -> ULONG {
    let filter: *mut async_reader = impl_from_IFileSourceFilter(iface);
    return IBaseFilter_AddRef(core::ptr::addr_of_mut!((*filter).filter.IBaseFilter_iface));
}

unsafe extern "system" fn FileSource_Release(iface: *mut IFileSourceFilter) -> ULONG {
    let filter: *mut async_reader = impl_from_IFileSourceFilter(iface);
    return IBaseFilter_Release(core::ptr::addr_of_mut!((*filter).filter.IBaseFilter_iface));
}

unsafe extern "system" fn FileSource_Load(iface: *mut IFileSourceFilter, pszFileName: LPCOLESTR, pmt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut async_reader = impl_from_IFileSourceFilter(iface);
    let mut hFile: HANDLE;

    strmbase_dump_media_type(pmt);

    if pszFileName.is_null() {
        return E_POINTER;
    }

    /* open file */
    /* FIXME: check the sharing values that native uses */
    hFile = CreateFileW(pszFileName, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_DELETE, core::ptr::null_mut(), OPEN_EXISTING, FILE_FLAG_OVERLAPPED, core::ptr::null_mut());

    if hFile == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    if GetFileSizeEx(hFile, core::ptr::addr_of_mut!((*This).file_size)) == 0 {
        WARN!("Could not get file size.\n");
        CloseHandle(hFile);
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    if !(*This).pszFileName.is_null() {
        free((*This).pszFileName as *mut core::ffi::c_void);
        FreeMediaType(core::ptr::addr_of_mut!((*This).mt));
    }

    (*This).pszFileName = wcsdup(pszFileName as *const wchar_t) as LPOLESTR;
    if (*This).pszFileName.is_null() {
        CloseHandle(hFile);
        return E_OUTOFMEMORY;
    }

    strmbase_source_init(core::ptr::addr_of_mut!((*This).source), core::ptr::addr_of_mut!((*This).filter), RUSTCONV_WSTR_12B02B885586.as_ptr(), core::ptr::addr_of!(source_ops));
    BaseFilterImpl_IncrementPinVersion(core::ptr::addr_of_mut!((*This).filter));

    (*This).file = hFile;
    (*This).flushing = (FALSE as i32);
    (*This).requests = core::ptr::null_mut();

    if pmt.is_null() {
        CopyMediaType(core::ptr::addr_of_mut!((*This).mt), core::ptr::addr_of!(default_mt));
        if get_media_type(pszFileName, core::ptr::addr_of_mut!((*This).mt.majortype), core::ptr::addr_of_mut!((*This).mt.subtype), core::ptr::null_mut()) != 0 {
        }
    } else {
        CopyMediaType(core::ptr::addr_of_mut!((*This).mt), pmt);
    }

    return S_OK;
}
unsafe extern "system" fn FileSource_GetCurFile(iface: *mut IFileSourceFilter, ppszFileName: *mut LPOLESTR, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let mut This: *mut async_reader = impl_from_IFileSourceFilter(iface);

    if ppszFileName.is_null() {
        return E_POINTER;
    }

    /* copy file name & media type if available, otherwise clear the outputs */
    if !(*This).pszFileName.is_null() {
        *ppszFileName = CoTaskMemAlloc(
            (wcslen((*This).pszFileName as *const wchar_t) as SIZE_T)
                .wrapping_add(1 as SIZE_T)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as SIZE_T),
        ) as LPOLESTR;
        wcscpy(*ppszFileName, (*This).pszFileName as *const wchar_t);
        if !mt.is_null() {
            CopyMediaType(mt, &raw mut (*This).mt);
        }
    } else {
        *ppszFileName = ::core::ptr::null_mut::<OLECHAR>();
        if !mt.is_null() {
            memset(
                mt as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<AM_MEDIA_TYPE>() as size_t,
            );
        }
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_strmbase_pin(iface: *mut strmbase_pin) -> *mut async_reader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(async_reader, source.pin)) as *mut async_reader;
}

unsafe extern "C" fn impl_from_IAsyncReader(iface: *mut IAsyncReader) -> *mut async_reader {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(async_reader, IAsyncReader_iface)) as *mut async_reader;
}

unsafe extern "C" fn source_query_accept(iface: *mut strmbase_pin, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut async_reader = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(core::ptr::addr_of!((*mt).majortype), core::ptr::addr_of!((*filter).mt.majortype))
        && (!IsEqualGUID!(core::ptr::addr_of!((*mt).subtype), core::ptr::addr_of!(GUID_NULL))
            || IsEqualGUID!(core::ptr::addr_of!((*filter).mt.subtype), core::ptr::addr_of!(GUID_NULL)))
    {
        return S_OK;
    }

    return S_FALSE;
}

unsafe extern "C" fn source_get_media_type(iface: *mut strmbase_pin, index: ::core::ffi::c_uint, mt: *mut AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut async_reader = impl_from_strmbase_pin(iface);

    if index > 1 {
        return VFW_S_NO_MORE_ITEMS;
    }

    if index == 0 {
        CopyMediaType(mt, core::ptr::addr_of_mut!((*filter).mt));
    } else if index == 1 {
        CopyMediaType(mt, core::ptr::addr_of!(default_mt));
    }
    return S_OK;
}

unsafe extern "C" fn source_query_interface(iface: *mut strmbase_pin, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut async_reader = impl_from_strmbase_pin(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAsyncReader)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAsyncReader_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn FileAsyncReaderPin_AttemptConnection(
    This: *mut strmbase_source,
    pReceivePin: *mut IPin,
    pmt: *const AM_MEDIA_TYPE,
) -> HRESULT {
    let mut hr: HRESULT;

    WINE_TRACE!("%p->(%p, %p)\n", This, pReceivePin, pmt);

    if (*(*This).pin.ops)
        .pin_query_accept
        .unwrap_unchecked()(&raw mut (*This).pin, pmt)
        != S_OK
    {
        return VFW_E_TYPE_NOT_ACCEPTED;
    }

    (*This).pin.peer = pReceivePin;
    IPin_AddRef(pReceivePin);
    CopyMediaType(&raw mut (*This).pin.mt, pmt);

    hr = IPin_ReceiveConnection(pReceivePin, &raw mut (*This).pin.IPin_iface, pmt);

    if hr < 0 {
        IPin_Release((*This).pin.peer);
        (*This).pin.peer = core::ptr::null_mut::<IPin>();
        FreeMediaType(&raw mut (*This).pin.mt);
    }

    return hr;
}

unsafe extern "system" fn FileAsyncReader_QueryInterface(iface: *mut IAsyncReader, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn FileAsyncReader_AddRef(mut iface: *mut IAsyncReader) -> ULONG {
    let mut filter: *mut async_reader = impl_from_IAsyncReader(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn FileAsyncReader_Release(iface: *mut IAsyncReader) -> ULONG {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).source.pin.IPin_iface));
}

unsafe extern "system" fn FileAsyncReader_RequestAllocator(
    iface: *mut IAsyncReader,
    preferred: *mut IMemAllocator,
    props: *mut ALLOCATOR_PROPERTIES,
    ret_allocator: *mut *mut IMemAllocator,
) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    let mut allocator: *mut IMemAllocator = core::ptr::null_mut::<IMemAllocator>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    WINE_TRACE!("filter %p, preferred %p, props %p, ret_allocator %p.\n", filter, preferred, props, ret_allocator);

    if (*props).cbAlign == 0 {
        (*props).cbAlign = 1 as LONG;
    }

    *ret_allocator = core::ptr::null_mut::<IMemAllocator>();

    if !preferred.is_null() {
        allocator = preferred;
        IMemAllocator_AddRef(allocator);
    } else {
        hr = CoCreateInstance(
            &raw const CLSID_MemoryAllocator,
            core::ptr::null_mut::<IUnknown>(),
            CLSCTX_INPROC as DWORD,
            &raw const IID_IMemAllocator,
            &raw mut allocator as *mut LPVOID,
        );
        if hr < 0 as HRESULT {
            return hr;
        }
    }

    hr = IMemAllocator_SetProperties(allocator, props, props);
    if hr < 0 as HRESULT {
        IMemAllocator_Release(allocator);
        return hr;
    }

    if !(*filter).requests.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*filter).max_requests {
            CloseHandle((*(*filter).requests.offset(i as isize)).ovl.hEvent);
            i = i.wrapping_add(1);
        }
        free((*filter).requests as *mut ::core::ffi::c_void);
    }

    (*filter).max_requests = (*props).cBuffers as ::core::ffi::c_uint;

    WINE_TRACE!("Maximum request count: %u.\n", (*filter).max_requests);

    (*filter).requests = calloc(
        ((*filter).max_requests as size_t) as _,
        (core::mem::size_of_val(&*(*filter).requests.offset(0 as isize)) as size_t) as _,
    ) as *mut request;

    if (*filter).requests.is_null() {
        IMemAllocator_Release(allocator);
        return E_OUTOFMEMORY as HRESULT;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*filter).max_requests {
        (*(*filter).requests.offset(i as isize)).ovl.hEvent = CreateEventW(
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            TRUE as BOOL,
            FALSE as BOOL,
            core::ptr::null::<WCHAR>(),
        );
        i = i.wrapping_add(1);
    }

    *ret_allocator = allocator;
    return S_OK as HRESULT;
}

unsafe extern "system" fn FileAsyncReader_Request(iface: *mut IAsyncReader, sample: *mut IMediaSample, cookie: DWORD_PTR) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    let mut start: REFERENCE_TIME = 0;
    let mut end: REFERENCE_TIME = 0;
    let mut req: *mut request = core::ptr::null_mut();
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;
    let mut data: *mut BYTE = core::ptr::null_mut();

    if sample.is_null() {
        return E_POINTER;
    }

    hr = IMediaSample_GetTime(sample, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    if hr < 0 {
        return hr;
    }

    if BYTES_FROM_MEDIATIME!(start) >= (*filter).file_size.QuadPart {
        return HRESULT_FROM_WIN32!(ERROR_HANDLE_EOF);
    }

    hr = IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data));
    if hr < 0 {
        return hr;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));
    if (*filter).flushing != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));
        return VFW_E_WRONG_STATE;
    }

    i = 0;
    while i < (*filter).max_requests {
        if (*(*filter).requests.offset(i as isize)).sample.is_null() {
            break;
        }
        i = i.wrapping_add(1);
    }
    assert!(i < (*filter).max_requests);
    req = (*filter).requests.offset(i as isize);

    (*req).ovl.__bindgen_anon_1.__bindgen_anon_1.Offset = BYTES_FROM_MEDIATIME!(start) as DWORD;
    (*req).ovl.__bindgen_anon_1.__bindgen_anon_1.OffsetHigh = (BYTES_FROM_MEDIATIME!(start) >> 32) as DWORD;
    /* No reference is taken. */

    if ReadFile(
        (*filter).file,
        data as PVOID,
        BYTES_FROM_MEDIATIME!(end - start) as DWORD,
        core::ptr::null_mut::<DWORD>(),
        core::ptr::addr_of_mut!((*req).ovl),
    ) != 0
        || GetLastError() == ERROR_IO_PENDING
    {
        hr = S_OK;
        (*req).sample = sample;
        (*req).cookie = cookie;
    } else {
        hr = HRESULT_FROM_WIN32!(GetLastError());
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));
    return hr;
}

unsafe extern "system" fn FileAsyncReader_WaitForNext(
    iface: *mut IAsyncReader,
    timeout: DWORD,
    sample: *mut *mut IMediaSample,
    cookie: *mut DWORD_PTR,
) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    let mut i: ::core::ffi::c_uint;

    *sample = core::ptr::null_mut();
    *cookie = 0;

    EnterCriticalSection(&raw mut (*filter).sample_cs);

    loop {
        if (*filter).flushing != 0 {
            LeaveCriticalSection(&raw mut (*filter).sample_cs);
            return VFW_E_WRONG_STATE;
        }

        i = 0;
        while i < (*filter).max_requests {
            let req: *mut request = (*filter).requests.offset(i as isize);
            let mut size: DWORD = 0;

            if !(*req).sample.is_null()
                && GetOverlappedResult(
                    (*filter).file,
                    &raw mut (*req).ovl,
                    &raw mut size,
                    (FALSE as i32),
                ) != 0
            {
                let mut start: REFERENCE_TIME;
                let mut end: REFERENCE_TIME;

                IMediaSample_SetActualDataLength((*req).sample, (size) as LONG);
                start = MEDIATIME_FROM_BYTES!(
                    (((*req).ovl.__bindgen_anon_1.__bindgen_anon_1.OffsetHigh as ULONGLONG)
                        << 32)
                        + ((*req).ovl.__bindgen_anon_1.__bindgen_anon_1.Offset as ULONGLONG),
                );
                end = start + MEDIATIME_FROM_BYTES!(size);
                IMediaSample_SetTime((*req).sample, &raw mut start, &raw mut end);

                *sample = (*req).sample;
                *cookie = (*req).cookie;
                (*req).sample = core::ptr::null_mut();

                LeaveCriticalSection(&raw mut (*filter).sample_cs);

                return S_OK;
            }
            i = i.wrapping_add(1);
        }

        if !(SleepConditionVariableCS(
            &raw mut (*filter).sample_cv,
            &raw mut (*filter).sample_cs,
            timeout,
        ) != 0)
        {
            break;
        }
    }

    LeaveCriticalSection(&raw mut (*filter).sample_cs);
    return VFW_E_TIMEOUT;
}

unsafe extern "C" fn sync_read(
    file: HANDLE,
    offset: LONGLONG,
    length: LONG,
    buffer: *mut BYTE,
    read_len: *mut DWORD,
) -> BOOL {
    let mut ovl: OVERLAPPED = core::mem::zeroed();
    let mut ret: BOOL;

    ovl.hEvent = (CreateEventW(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        (FALSE) as BOOL,
        core::ptr::null(),
    ) as ULONG_PTR
        | 1 as ULONG_PTR) as HANDLE;
    ovl.__bindgen_anon_1.__bindgen_anon_1.Offset = offset as DWORD;
    ovl.__bindgen_anon_1.__bindgen_anon_1.OffsetHigh = (offset >> 32) as DWORD;

    *read_len = 0 as DWORD;

    ret = ReadFile(
        file,
        buffer as LPVOID,
        length as DWORD,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(ovl),
    );
    if ret != 0 || GetLastError() == ERROR_IO_PENDING as DWORD {
        ret = GetOverlappedResult(
            file,
            core::ptr::addr_of_mut!(ovl),
            read_len as LPDWORD,
            (TRUE as i32),
        );
    }

    TRACE!("Returning %lu bytes.\n", *read_len);

    CloseHandle(ovl.hEvent);
    return ret;
}

unsafe extern "system" fn FileAsyncReader_SyncReadAligned(iface: *mut IAsyncReader, sample: *mut IMediaSample) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    let mut start_time: REFERENCE_TIME = 0;
    let mut end_time: REFERENCE_TIME = 0;
    let mut read_len: DWORD = 0;
    let mut buffer: *mut BYTE = core::ptr::null_mut();
    let mut length: LONG = 0;
    let mut hr: HRESULT = 0;
    let mut ret: BOOL = 0;

    hr = IMediaSample_GetTime(sample, core::ptr::addr_of_mut!(start_time), core::ptr::addr_of_mut!(end_time));

    if hr >= 0 {
        hr = IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(buffer));
    }

    if hr >= 0 {
        length = BYTES_FROM_MEDIATIME!(end_time - start_time) as LONG;
        ret = sync_read(
            (*filter).file,
            BYTES_FROM_MEDIATIME!(start_time) as LONGLONG,
            length,
            buffer,
            core::ptr::addr_of_mut!(read_len),
        );
        if ret != 0 {
            hr = if read_len == length as DWORD {
                S_OK
            } else {
                S_FALSE
            };
        } else if GetLastError() == ERROR_HANDLE_EOF as DWORD {
            hr = S_OK;
        } else {
            hr = HRESULT_FROM_WIN32!(GetLastError());
        }
    }

    if hr >= 0 {
        IMediaSample_SetActualDataLength(sample, read_len as LONG);
    }

    return hr;
}

unsafe extern "system" fn FileAsyncReader_SyncRead(
    iface: *mut IAsyncReader,
    offset: LONGLONG,
    length: LONG,
    buffer: *mut BYTE,
) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    let mut read_len: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut ret: BOOL = 0;

    ret = sync_read(
        (*filter).file,
        offset,
        length,
        buffer,
        core::ptr::addr_of_mut!(read_len),
    );
    if ret != 0 {
        hr = if read_len == length as DWORD {
            S_OK
        } else {
            S_FALSE
        };
    } else if GetLastError() == ERROR_HANDLE_EOF as DWORD {
        hr = S_FALSE;
    } else {
        hr = HRESULT_FROM_WIN32!(GetLastError());
    }

    return hr;
}

unsafe extern "system" fn FileAsyncReader_Length(iface: *mut IAsyncReader, total: *mut LONGLONG, available: *mut LONGLONG) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);

    TRACE!("iface %p, total %p, available %p.\n", iface, total, available);

    *total = (*filter).file_size.QuadPart;
    *available = *total;

    return S_OK;
}

unsafe extern "system" fn FileAsyncReader_BeginFlush(iface: *mut IAsyncReader) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);
    let mut i: u32;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));

    (*filter).flushing = (TRUE as i32);
    i = 0;
    while i < (*filter).max_requests {
        (*(*filter).requests.offset(i as isize)).sample = core::ptr::null_mut();
        i = i.wrapping_add(1);
    }
    CancelIoEx((*filter).file, core::ptr::null_mut());
    WakeAllConditionVariable(core::ptr::addr_of_mut!((*filter).sample_cv));

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));

    return S_OK;
}

unsafe extern "system" fn FileAsyncReader_EndFlush(iface: *mut IAsyncReader) -> HRESULT {
    let filter: *mut async_reader = impl_from_IAsyncReader(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));

    (*filter).flushing = (FALSE as i32);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).sample_cs));

    return S_OK;
}

// COM vtable tables — generated from filesource.c by vtbl_gen.py
/// filesource.c:542 `static const IFileSourceFilterVtbl FileSource_Vtbl`  (slot order: rust:types_amd64.rs)
pub static FileSource_Vtbl: IFileSourceFilterVtbl = IFileSourceFilterVtbl {
    QueryInterface: Some(FileSource_QueryInterface),
    AddRef: Some(FileSource_AddRef),
    Release: Some(FileSource_Release),
    Load: Some(FileSource_Load),
    GetCurFile: Some(FileSource_GetCurFile),
};

/// filesource.c:934 `static const IAsyncReaderVtbl FileAsyncReader_Vtbl`  (slot order: rust:types_amd64.rs)
pub static FileAsyncReader_Vtbl: IAsyncReaderVtbl = IAsyncReaderVtbl {
    QueryInterface: Some(FileAsyncReader_QueryInterface),
    AddRef: Some(FileAsyncReader_AddRef),
    Release: Some(FileAsyncReader_Release),
    RequestAllocator: Some(FileAsyncReader_RequestAllocator),
    Request: Some(FileAsyncReader_Request),
    WaitForNext: Some(FileAsyncReader_WaitForNext),
    SyncReadAligned: Some(FileAsyncReader_SyncReadAligned),
    SyncRead: Some(FileAsyncReader_SyncRead),
    Length: Some(FileAsyncReader_Length),
    BeginFlush: Some(FileAsyncReader_BeginFlush),
    EndFlush: Some(FileAsyncReader_EndFlush),
};
