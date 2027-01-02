use crate::msi::files::msi_create_file;
use crate::msi::files::msi_delete_file;
use crate::msi::files::msi_get_file_attributes;
use crate::msi::files::msi_get_temp_file_name;
use crate::msi::files::msi_move_file;
use crate::msi::files::msi_set_file_attributes;
use crate::msi::action::msi_set_sourcedir_props;
use crate::msi::handle::msiobj_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_1645A6D77C8B: [u16; 10] = [0x0053u16, 0x006F, 0x0075, 0x0072, 0x0063, 0x0065, 0x0044, 0x0069, 0x0072, 0x0000];
pub static RUSTCONV_WSTR_2833F7F0D6B8: [u16; 4] = [0x006Du16, 0x0073, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_9352F4511DA4: [u16; 67] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x004C,
    0x0061, 0x0073, 0x0074, 0x0053, 0x0065, 0x0071, 0x0075, 0x0065, 0x006E, 0x0063,
    0x0065, 0x0060, 0x0020, 0x003E, 0x003D, 0x0020, 0x0025, 0x0064, 0x0020, 0x004F,
    0x0052, 0x0044, 0x0045, 0x0052, 0x0020, 0x0042, 0x0059, 0x0020, 0x0060, 0x0044,
    0x0069, 0x0073, 0x006B, 0x0049, 0x0064, 0x0060, 0x0000,
];
pub static RUSTCONV_WSTR_C637F166C033: [u16; 42] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x004D, 0x0065, 0x0064, 0x0069, 0x0061,
    0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045, 0x0020, 0x0060, 0x0044,
    0x0069, 0x0073, 0x006B, 0x0049, 0x0064, 0x0060, 0x0020, 0x003D, 0x0020, 0x0025,
    0x0064, 0x0000,
];
pub static RUSTCONV_WSTR_F3D9C0C4B625: [u16; 17] = [
    0x004Fu16, 0x0072, 0x0069, 0x0067, 0x0069, 0x006E, 0x0061, 0x006C, 0x0044, 0x0061,
    0x0074, 0x0061, 0x0062, 0x0061, 0x0073, 0x0065, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static mut INSTALLPROPERTY_LASTUSEDSOURCEW: [WCHAR; 15] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'S' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub static mut INSTALLPROPERTY_LASTUSEDTYPEW: [WCHAR; 13] = [
    'L' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    's' as i32 as WCHAR,
    't' as i32 as WCHAR,
    'U' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'T' as i32 as WCHAR,
    'y' as i32 as WCHAR,
    'p' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut package_disk: package_disk = package_disk {
    package: ::core::ptr::null::<MSIPACKAGE>() as *mut MSIPACKAGE,
    id: 0,
};

// #define COBJMACROS: object-like macro with no value, so no declaration is emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug channel name for this translation unit.

#[repr(C)]
pub struct package_disk {
    pub package: *mut MSIPACKAGE,
    pub id: UINT,
}

static mut change_media_unused_guard: u8 = 0;

unsafe extern "C" fn source_matches_volume(mi: *mut MSIMEDIAINFO, source_root: LPCWSTR) -> BOOL {
    let mut volume_name: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut root: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];
    let mut p: *const WCHAR = core::ptr::null();
    let mut len: i32;
    let mut len2: i32;

    lstrcpyW(core::ptr::addr_of_mut!(root) as LPWSTR, source_root);
    PathStripToRootW(core::ptr::addr_of_mut!(root) as LPWSTR);
    PathAddBackslashW(core::ptr::addr_of_mut!(root) as LPWSTR);

    if GetVolumeInformationW(
        core::ptr::addr_of_mut!(root) as *mut WCHAR as LPCWSTR,
        core::ptr::addr_of_mut!(volume_name) as LPWSTR,
        (MAX_PATH + 1) as DWORD,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        0 as DWORD,
    ) == 0
    {
        WARN!(
            "failed to get volume information for %s (%lu)\n",
            debugstr_w(core::ptr::addr_of!(root) as *mut WCHAR),
            GetLastError()
        );
        return (FALSE) as BOOL;
    }

    len = lstrlenW(core::ptr::addr_of_mut!(volume_name) as *mut WCHAR as LPCWSTR);
    len2 = lstrlenW((*mi).volume_label as LPCWSTR);
    if len2 > len {
        return (FALSE) as BOOL;
    }
    p = (core::ptr::addr_of_mut!(volume_name) as *mut WCHAR)
        .offset(len as isize)
        .offset(-(len2 as isize));

    return (wcsicmp((*mi).volume_label as *const WCHAR, p as *const WCHAR) == 0) as BOOL;
}

unsafe extern "C" fn change_media(mut package: *mut MSIPACKAGE, mut mi: *mut MSIMEDIAINFO) -> UINT {
    let mut record: *mut MSIRECORD = core::ptr::null_mut();
    let mut source_dir: LPWSTR = core::ptr::null_mut();
    let mut r: UINT = IDRETRY as UINT;

    source_dir = msi_dup_property((*package).db, RUSTCONV_WSTR_1645A6D77C8B.as_ptr()) as LPWSTR;
    if source_dir.is_null() {
        return ERROR_INSTALL_SOURCE_ABSENT as UINT;
    }
    record = MSI_CreateRecord(2 as UINT) as *mut MSIRECORD;

    while r == IDRETRY as UINT && source_matches_volume(mi, source_dir as LPCWSTR) == 0 {
        MSI_RecordSetStringW(record, 0 as UINT, core::ptr::null::<WCHAR>());
        MSI_RecordSetInteger(record, 1 as UINT, (MSIERR_CABNOTFOUND as i32));
        MSI_RecordSetStringW(record, 2 as UINT, (*mi).disk_prompt as LPCWSTR);
        r = MSI_ProcessMessage(
            package,
            (INSTALLMESSAGE_ERROR as ::core::ffi::c_int | (MB_RETRYCANCEL as i32)) as INSTALLMESSAGE,
            record,
        ) as UINT;
    }

    msiobj_release(core::ptr::addr_of_mut!((*record).hdr));
    free(source_dir as *mut ::core::ffi::c_void);

    return (if r == IDRETRY as UINT {
        ERROR_SUCCESS
    } else {
        ERROR_INSTALL_SOURCE_ABSENT
    }) as UINT;
}

unsafe extern "C" fn get_cabinet_stream(package: *mut MSIPACKAGE, disk_id: UINT) -> *mut MSICABINETSTREAM {
    let mut cab: *mut MSICABINETSTREAM = ((*package).cabinet_streams.next as *mut u8)
        .sub(core::mem::offset_of!(MSICABINETSTREAM, entry)) as *mut MSICABINETSTREAM;
    while core::ptr::addr_of_mut!((*cab).entry) != core::ptr::addr_of_mut!((*package).cabinet_streams) {
        if (*cab).disk_id == disk_id {
            return cab;
        }
        cab = ((*cab).entry.next as *mut u8)
            .sub(core::mem::offset_of!(MSICABINETSTREAM, entry)) as *mut MSICABINETSTREAM;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn cabinet_alloc(cb: ULONG) -> *mut core::ffi::c_void {
    malloc((cb) as _)
}

unsafe extern "C" fn cabinet_free(pv: *mut core::ffi::c_void) {
    free(pv);
}

unsafe extern "C" fn cabinet_open(mut pszFile: *mut ::core::ffi::c_char, mut oflag: ::core::ffi::c_int, mut pmode: ::core::ffi::c_int) -> INT_PTR {
    let mut dwAccess: DWORD = 0 as DWORD;
    let mut dwShareMode: DWORD = 0 as DWORD;
    let mut dwCreateDisposition: DWORD = OPEN_EXISTING as DWORD;
    let mut handle: HANDLE = core::ptr::null_mut::<::core::ffi::c_void>();
    let mut path: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    match (oflag & (_O_ACCMODE as i32)) as u32 {
        _O_RDONLY => {
            dwAccess = GENERIC_READ as DWORD;
            dwShareMode = (FILE_SHARE_READ | FILE_SHARE_DELETE) as DWORD;
        }
        _O_WRONLY => {
            dwAccess = GENERIC_WRITE as DWORD;
            dwShareMode = (FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE) as DWORD;
        }
        _O_RDWR => {
            dwAccess = (GENERIC_READ | GENERIC_WRITE) as DWORD;
            dwShareMode = (FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE) as DWORD;
        }
        _ => {}
    }

    if ((oflag & ((_O_CREAT | _O_EXCL) as i32)) as u32) == (_O_CREAT | _O_EXCL) {
        dwCreateDisposition = CREATE_NEW as DWORD;
    } else if oflag & (_O_CREAT as i32) != 0 {
        dwCreateDisposition = CREATE_ALWAYS as DWORD;
    }

    path = strdupUtoW(pszFile as LPCSTR) as *mut WCHAR;
    handle = CreateFileW(
        path as LPCWSTR,
        dwAccess,
        dwShareMode,
        core::ptr::null_mut::<SECURITY_ATTRIBUTES>(),
        dwCreateDisposition,
        0 as DWORD,
        core::ptr::null_mut(),
    );
    free(path as *mut ::core::ffi::c_void);
    return handle as INT_PTR;
}

unsafe extern "C" fn cabinet_read(hf: INT_PTR, pv: *mut core::ffi::c_void, cb: UINT) -> UINT {
    let handle: HANDLE = hf as HANDLE;
    let mut read: DWORD = 0;

    if ReadFile(
        handle,
        pv as PVOID,
        cb as DWORD,
        core::ptr::addr_of_mut!(read),
        core::ptr::null_mut(),
    ) != 0
    {
        return read as UINT;
    }

    return 0 as UINT;
}

unsafe extern "C" fn cabinet_write(hf: INT_PTR, pv: *mut core::ffi::c_void, cb: UINT) -> UINT {
    let handle: HANDLE = hf as HANDLE;
    let mut written: DWORD = 0;

    if WriteFile(
        handle,
        pv as LPCVOID,
        cb as DWORD,
        core::ptr::addr_of_mut!(written),
        core::ptr::null_mut(),
    ) != 0
    {
        return written as UINT;
    }

    return 0;
}

unsafe extern "C" fn cabinet_close(hf: INT_PTR) -> i32 {
    let handle: HANDLE = hf as HANDLE;
    return if CloseHandle(handle) != 0 { 0 } else { -1 };
}

unsafe extern "C" fn cabinet_seek(hf: INT_PTR, dist: LONG, seektype: core::ffi::c_int) -> LONG {
    let handle: HANDLE = hf as HANDLE;
    /* flags are compatible and so are passed straight through */
    return SetFilePointer(handle, dist, core::ptr::null_mut::<LONG>(), seektype as DWORD) as LONG;
}

unsafe extern "C" fn cabinet_open_stream(
    pszFile: *mut core::ffi::c_char,
    oflag: core::ffi::c_int,
    pmode: core::ffi::c_int,
) -> INT_PTR {
    let mut cab: *mut MSICABINETSTREAM = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();

    cab = get_cabinet_stream(package_disk.package, package_disk.id);
    if cab.is_null() {
        WARN!("failed to get cabinet stream\n");
        return -(1) as INT_PTR;
    }
    if (*cab).storage == (*(*package_disk.package).db).storage {
        let r: UINT = msi_get_stream(
            (*package_disk.package).db,
            (*cab).stream.offset(1 as isize),
            core::ptr::addr_of_mut!(stream),
        );
        if r != ERROR_SUCCESS {
            WARN!("failed to get stream %u\n", r);
            return -(1) as INT_PTR;
        }
    } else {
        /* patch storage */
        let mut hr: HRESULT = 0;
        let mut encoded: *mut WCHAR = core::ptr::null_mut();

        encoded = encode_streamname(
            (FALSE) as BOOL,
            (*cab).stream.offset(1 as isize),
        );
        if encoded.is_null() {
            WARN!("failed to encode stream name\n");
            return -(1) as INT_PTR;
        }
        hr = IStorage_OpenStream(
            (*cab).storage,
            encoded as LPCOLESTR,
            core::ptr::null_mut(),
            (STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(stream),
        );
        free(encoded as *mut core::ffi::c_void);
        if hr < 0 {
            WARN!("failed to open stream %#lx\n", hr);
            return -(1) as INT_PTR;
        }
    }
    return stream as INT_PTR;
}

unsafe extern "C" fn cabinet_read_stream(hf: INT_PTR, pv: *mut core::ffi::c_void, cb: UINT) -> UINT {
    let stm: *mut IStream = hf as *mut IStream;
    let mut read: DWORD = 0;
    let mut hr: HRESULT = 0;

    hr = IStream_Read(stm, pv, cb as ULONG, core::ptr::addr_of_mut!(read));
    if hr == S_OK || hr == S_FALSE {
        return read as UINT;
    }

    return 0;
}

unsafe extern "C" fn cabinet_close_stream(hf: INT_PTR) -> i32 {
    let stm: *mut IStream = hf as *mut IStream;
    IStream_Release(stm);
    return 0;
}

unsafe extern "C" fn cabinet_seek_stream(hf: INT_PTR, dist: LONG, seektype: i32) -> LONG {
    let stm: *mut IStream = hf as *mut IStream;
    let mut move_0: LARGE_INTEGER = core::mem::zeroed();
    let mut newpos: ULARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    move_0.QuadPart = dist as LONGLONG;
    hr = IStream_Seek(stm, move_0, seektype as DWORD, core::ptr::addr_of_mut!(newpos));
    if hr >= 0 as HRESULT {
        if newpos.QuadPart <= MAXLONG as ULONGLONG {
            return newpos.QuadPart as LONG;
        }
        ERR!("Too big!\n");
    }
    return -(1 as LONG);
}

unsafe extern "C" fn media_get_disk_info(package: *mut MSIPACKAGE, mi: *mut MSIMEDIAINFO) -> UINT {
    let mut row: *mut MSIRECORD;
    row = MSI_QueryGetRecord((*package).db, RUSTCONV_WSTR_C637F166C033.as_ptr(), (*mi).disk_id);
    if row.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    (*mi).disk_prompt = wcsdup(MSI_RecordGetString(row, 3) as *const u16) as LPWSTR;
    (*mi).cabinet = wcsdup(MSI_RecordGetString(row, 4) as *const u16) as LPWSTR;
    (*mi).volume_label = wcsdup(MSI_RecordGetString(row, 5) as *const u16) as LPWSTR;

    msiobj_release(core::ptr::addr_of_mut!((*row).hdr));
    return ERROR_SUCCESS;
}

unsafe extern "C" fn cabinet_partial_file(
    mut fdint: FDINOTIFICATIONTYPE,
    mut pfdin: PFDINOTIFICATION,
) -> INT_PTR {
    let mut data: *mut MSICABDATA = (*pfdin).pv as *mut MSICABDATA;
    (*(*data).mi).is_continuous = (FALSE as i32);
    return 0;
}

unsafe extern "C" fn get_cabinet_filename(mi: *mut MSIMEDIAINFO) -> *mut WCHAR {
    let mut len: ::core::ffi::c_int = 0;
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    len = lstrlenW(&raw mut (*mi).sourcedir as *mut WCHAR as LPCWSTR)
        + lstrlenW((*mi).cabinet as LPCWSTR)
        + 1;
    ret = malloc((len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()))
        as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    lstrcpyW(
        ret as LPWSTR,
        &raw mut (*mi).sourcedir as *mut WCHAR as LPCWSTR,
    );
    lstrcatW(ret as LPWSTR, (*mi).cabinet as LPCWSTR);
    return ret;
}

unsafe extern "C" fn cabinet_next_cabinet(fdint: FDINOTIFICATIONTYPE, pfdin: PFDINOTIFICATION) -> INT_PTR {
    let data: *mut MSICABDATA = (*pfdin).pv as *mut MSICABDATA;
    let mi: *mut MSIMEDIAINFO = (*data).mi;
    let mut cabinet_file: LPWSTR = core::ptr::null_mut();
    let cab: LPWSTR = strdupAtoW((*pfdin).psz1 as LPCSTR);
    let mut res: INT_PTR = -1;
    let mut rc: UINT = 0;

    free((*mi).disk_prompt as *mut core::ffi::c_void);
    free((*mi).cabinet as *mut core::ffi::c_void);
    free((*mi).volume_label as *mut core::ffi::c_void);
    (*mi).disk_prompt = core::ptr::null_mut();
    (*mi).cabinet = core::ptr::null_mut();
    (*mi).volume_label = core::ptr::null_mut();

    (*mi).disk_id = (*mi).disk_id.wrapping_add(1);
    (*mi).is_continuous = (TRUE as i32);

    rc = media_get_disk_info((*data).package, mi);
    'done: {
        if rc != ERROR_SUCCESS {
            ERR!("Failed to get next cabinet information: %d\n", rc);
            break 'done;
        }

        if wcsicmp((*mi).cabinet as *const WCHAR, cab as *const WCHAR) != 0 {
            let mut next_cab: *mut core::ffi::c_char = core::ptr::null_mut();
            let mut length: ULONG = 0;

            WARN!("Continuous cabinet %s does not match the next cabinet %s in the media table => use latter one\n", debugstr_w(cab as *const WCHAR), debugstr_w((*mi).cabinet as *const WCHAR));

            /* Use cabinet name from the media table */
            next_cab = strdupWtoA((*mi).cabinet as LPCWSTR) as *mut core::ffi::c_char;
            /* Modify path to cabinet file with full filename (psz3 points to a 256 bytes buffer that can be modified contrary to psz1 and psz2) */
            length = strlen((*pfdin).psz3)
                .wrapping_add(1)
                .wrapping_add(strlen(next_cab))
                .wrapping_add(1) as ULONG;
            if length > 256 {
                WARN!("cannot update next cabinet filename with a string size %lu > 256\n", length);
                free(next_cab as *mut core::ffi::c_void);
                break 'done;
            } else {
                strcat((*pfdin).psz3, b"\\\0".as_ptr() as *const core::ffi::c_char);
                strcat((*pfdin).psz3, next_cab);
            }
            /* Path psz3 and cabinet psz1 are concatenated by FDI so just reset psz1 */
            *(*pfdin).psz1 = 0;
            free(next_cab as *mut core::ffi::c_void);
        }

        cabinet_file = get_cabinet_filename(mi);
        if cabinet_file.is_null() {
            break 'done;
        }

        res = 0;
        if GetFileAttributesW(cabinet_file as LPCWSTR) == INVALID_FILE_ATTRIBUTES {
            if change_media((*data).package, mi) != ERROR_SUCCESS {
                res = -1;
            }
        }
    }

    free(cab as *mut core::ffi::c_void);
    free(cabinet_file as *mut core::ffi::c_void);
    return res;
}

unsafe extern "C" fn cabinet_next_cabinet_stream(fdint: FDINOTIFICATIONTYPE, pfdin: PFDINOTIFICATION) -> INT_PTR {
    let data: *mut MSICABDATA = (*pfdin).pv as *mut MSICABDATA;
    let mi: *mut MSIMEDIAINFO = (*data).mi;
    let mut rc: UINT;

    free((*mi).disk_prompt as *mut core::ffi::c_void);
    free((*mi).cabinet as *mut core::ffi::c_void);
    free((*mi).volume_label as *mut core::ffi::c_void);
    (*mi).disk_prompt = core::ptr::null_mut();
    (*mi).cabinet = core::ptr::null_mut();
    (*mi).volume_label = core::ptr::null_mut();

    (*mi).disk_id += 1;
    (*mi).is_continuous = (TRUE as i32);

    rc = media_get_disk_info((*data).package, mi);
    if rc != ERROR_SUCCESS {
        ERR!("Failed to get next cabinet information: %u\n", rc);
        return -1;
    }
    package_disk.id = (*mi).disk_id;

    return 0;
}

unsafe extern "C" fn cabinet_copy_file(fdint: FDINOTIFICATIONTYPE, pfdin: PFDINOTIFICATION) -> INT_PTR {
    let data: *mut MSICABDATA = (*pfdin).pv as *mut MSICABDATA;
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut path: LPWSTR = core::ptr::null_mut();
    let mut attrs: DWORD = 0;

    'done: {
        (*data).curfile = strdupAtoW((*pfdin).psz1);
        if ((*data).cb.unwrap_unchecked())(
            (*data).package,
            (*data).curfile,
            MSICABEXTRACT_BEGINEXTRACT,
            core::ptr::addr_of_mut!(path),
            core::ptr::addr_of_mut!(attrs),
            (*data).user,
        ) == 0
        {
            /* We're not extracting this file, so free the filename. */
            free((*data).curfile as *mut core::ffi::c_void);
            (*data).curfile = core::ptr::null_mut();
            break 'done;
        }

        attrs = attrs & (FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM);
        if attrs == 0 {
            attrs = FILE_ATTRIBUTE_NORMAL;
        }

        handle = msi_create_file(
            (*data).package,
            path,
            GENERIC_READ | GENERIC_WRITE,
            0,
            CREATE_ALWAYS,
            attrs,
        );
        if handle == INVALID_HANDLE_VALUE {
            let mut err: DWORD = GetLastError();
            let mut attrs2: DWORD = msi_get_file_attributes((*data).package, path);

            if attrs2 == INVALID_FILE_ATTRIBUTES {
                ERR!(
                    "failed to create %s (error %lu)\n",
                    debugstr_w(path),
                    err
                );
                break 'done;
            } else if err == ERROR_ACCESS_DENIED && (attrs2 & FILE_ATTRIBUTE_READONLY) != 0 {
                msi_set_file_attributes((*data).package, path, attrs2 & !(FILE_ATTRIBUTE_READONLY));
                handle = msi_create_file(
                    (*data).package,
                    path,
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    CREATE_ALWAYS,
                    attrs,
                );

                if handle != INVALID_HANDLE_VALUE {
                    break 'done;
                }
                err = GetLastError();
            }
            if err == ERROR_SHARING_VIOLATION || err == ERROR_USER_MAPPED_FILE {
                let mut tmpfileW: *mut WCHAR;
                let mut tmppathW: *mut WCHAR;
                let mut p: *mut WCHAR;
                let mut len: DWORD;

                tmppathW = wcsdup(path);
                if tmppathW.is_null() {
                    // a handle-returning callback: -1 is the error, and `path` is ours to free
                    // (Wine 1f02a18e)
                    free(path as *mut core::ffi::c_void);
                    return -1;
                }
                p = wcsrchr(tmppathW, '\\' as WCHAR) as *mut WCHAR;
                if !p.is_null() {
                    *p = 0 as WCHAR;
                }
                len = (lstrlenW(tmppathW) + 16) as DWORD;
                tmpfileW = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
                if tmpfileW.is_null() {
                    free(tmppathW as *mut core::ffi::c_void);
                    free(path as *mut core::ffi::c_void);
                    return -1;
                }
                if msi_get_temp_file_name(
                    (*data).package,
                    tmppathW,
                    RUSTCONV_WSTR_2833F7F0D6B8.as_ptr(),
                    tmpfileW,
                ) == 0
                {
                    *tmpfileW.offset(0 as isize) = 0 as WCHAR;
                }
                free(tmppathW as *mut core::ffi::c_void);

                handle = msi_create_file(
                    (*data).package,
                    tmpfileW,
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    CREATE_ALWAYS,
                    attrs,
                );

                if handle != INVALID_HANDLE_VALUE
                    && msi_move_file((*data).package, path, core::ptr::null_mut(), MOVEFILE_DELAY_UNTIL_REBOOT) != 0
                    && msi_move_file((*data).package, tmpfileW, path, MOVEFILE_DELAY_UNTIL_REBOOT) != 0
                {
                    (*(*data).package).set_need_reboot_at_end((1) as _);
                } else {
                    WARN!(
                        "failed to schedule rename operation %s (error %lu)\n",
                        debugstr_w(path),
                        GetLastError()
                    );
                    msi_delete_file((*data).package, tmpfileW);
                }
                free(tmpfileW as *mut core::ffi::c_void);
            } else {
                WARN!(
                    "failed to create %s (error %lu)\n",
                    debugstr_w(path),
                    err
                );
            }
        }
    }

    free(path as *mut core::ffi::c_void);

    return handle as INT_PTR;
}

unsafe extern "C" fn cabinet_close_file_info(fdint: FDINOTIFICATIONTYPE, pfdin: PFDINOTIFICATION) -> INT_PTR {
    let mut data: *mut MSICABDATA = (*pfdin).pv as *mut MSICABDATA;
    let mut ft: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut ftLocal: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut handle: HANDLE = (*pfdin).hf as HANDLE;

    (*(*data).mi).is_continuous = (FALSE as i32);

    // FDICopy stops if this fails, and a date that doesn't exist is no reason to.
    if DosDateTimeToFileTime(
        (*pfdin).date as WORD,
        (*pfdin).time as WORD,
        core::ptr::addr_of_mut!(ft),
    ) != 0
        && LocalFileTimeToFileTime(
            core::ptr::addr_of_mut!(ft),
            core::ptr::addr_of_mut!(ftLocal),
        ) != 0
    {
        SetFileTime(
            handle,
            core::ptr::addr_of_mut!(ftLocal),
            core::ptr::null(),
            core::ptr::addr_of_mut!(ftLocal),
        );
    }

    CloseHandle(handle);
    (*data).cb.unwrap_unchecked()(
        (*data).package,
        (*data).curfile as LPCWSTR,
        MSICABEXTRACT_FILEEXTRACTED,
        core::ptr::null_mut::<LPWSTR>(),
        core::ptr::null_mut::<DWORD>(),
        (*data).user,
    );

    free((*data).curfile as *mut core::ffi::c_void);
    (*data).curfile = core::ptr::null_mut::<WCHAR>();

    return 1;
}

unsafe extern "C" fn cabinet_notify(fdint: FDINOTIFICATIONTYPE, pfdin: PFDINOTIFICATION) -> INT_PTR {
    match fdint as ::core::ffi::c_uint {
        1 => {
            // fdintPARTIAL_FILE
            return cabinet_partial_file(fdint, pfdin);
        }
        4 => {
            // fdintNEXT_CABINET
            return cabinet_next_cabinet(fdint, pfdin);
        }
        2 => {
            // fdintCOPY_FILE
            return cabinet_copy_file(fdint, pfdin);
        }
        3 => {
            // fdintCLOSE_FILE_INFO
            return cabinet_close_file_info(fdint, pfdin);
        }
        _ => {
            return 0;
        }
    }
}

unsafe extern "C" fn cabinet_notify_stream(fdint: FDINOTIFICATIONTYPE, pfdin: PFDINOTIFICATION) -> INT_PTR {
    match fdint as ::core::ffi::c_uint {
        1 => {
            return cabinet_partial_file(fdint, pfdin);
        }
        4 => {
            return cabinet_next_cabinet_stream(fdint, pfdin);
        }
        2 => {
            return cabinet_copy_file(fdint, pfdin);
        }
        3 => {
            return cabinet_close_file_info(fdint, pfdin);
        }
        0 => {
            return 0;
        }
        _ => {
            ERR!("Unexpected notification %d\n", fdint);
            return 0;
        }
    }
}

unsafe extern "C" fn extract_cabinet(
    package: *mut MSIPACKAGE,
    mi: *mut MSIMEDIAINFO,
    data: LPVOID,
) -> BOOL {
    let mut cabinet: LPSTR = core::ptr::null_mut();
    let mut cab_path: LPSTR = core::ptr::null_mut();
    let mut hfdi: HFDI = core::ptr::null_mut();
    let mut erf: ERF = ERF {
        erfOper: 0,
        erfType: 0,
        fError: 0,
    };
    let mut ret: BOOL = (FALSE) as BOOL;

    TRACE!(
        "extracting %s disk id %u\n",
        debugstr_w((*mi).cabinet as *const WCHAR),
        (*mi).disk_id
    );

    hfdi = FDICreate(
        Some(cabinet_alloc),
        Some(cabinet_free),
        Some(cabinet_open),
        Some(cabinet_read),
        Some(cabinet_write),
        Some(cabinet_close),
        Some(cabinet_seek),
        0,
        &raw mut erf,
    );
    if hfdi.is_null() {
        ERR!("FDICreate failed\n");
        return (FALSE) as BOOL;
    }

    'done: {
        cabinet = strdupWtoU((*mi).cabinet as LPCWSTR) as LPSTR;
        if cabinet.is_null() {
            break 'done;
        }

        cab_path = strdupWtoU(&raw mut (*mi).sourcedir as *mut WCHAR as LPCWSTR) as LPSTR;
        if cab_path.is_null() {
            break 'done;
        }

        ret = FDICopy(
            hfdi,
            cabinet as *mut ::core::ffi::c_char,
            cab_path as *mut ::core::ffi::c_char,
            0,
            Some(cabinet_notify),
            None,
            data as *mut ::core::ffi::c_void,
        );
        if ret == 0 {
            ERR!("FDICopy failed\n");
        }
    }

    FDIDestroy(hfdi);
    free(cabinet as *mut ::core::ffi::c_void);
    free(cab_path as *mut ::core::ffi::c_void);

    if ret != 0 {
        (*mi).is_extracted = (TRUE as i32);
    }

    return ret;
}

unsafe extern "C" fn extract_cabinet_stream(
    mut package: *mut MSIPACKAGE,
    mut mi: *mut MSIMEDIAINFO,
    mut data: LPVOID,
) -> BOOL {
    static mut filename: [::core::ffi::c_char; 9] = [
        '<' as i32 as ::core::ffi::c_char,
        'S' as i32 as ::core::ffi::c_char,
        'T' as i32 as ::core::ffi::c_char,
        'R' as i32 as ::core::ffi::c_char,
        'E' as i32 as ::core::ffi::c_char,
        'A' as i32 as ::core::ffi::c_char,
        'M' as i32 as ::core::ffi::c_char,
        '>' as i32 as ::core::ffi::c_char,
        0,
    ];
    let mut hfdi: HFDI = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut erf: ERF = ERF {
        erfOper: 0,
        erfType: 0,
        fError: 0,
    };
    let mut ret: BOOL = (FALSE) as BOOL;

    WINE_TRACE!("extracting %s disk id %u\n", debugstr_w((*mi).cabinet as *const WCHAR), (*mi).disk_id);

    hfdi = FDICreate(
        Some(cabinet_alloc as unsafe extern "C" fn(ULONG) -> *mut ::core::ffi::c_void),
        Some(cabinet_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
        Some(
            cabinet_open_stream
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_char,
                    ::core::ffi::c_int,
                    ::core::ffi::c_int,
                ) -> INT_PTR,
        ),
        Some(
            cabinet_read_stream
                as unsafe extern "C" fn(INT_PTR, *mut ::core::ffi::c_void, UINT) -> UINT,
        ),
        Some(
            cabinet_write as unsafe extern "C" fn(INT_PTR, *mut ::core::ffi::c_void, UINT) -> UINT,
        ),
        Some(cabinet_close_stream as unsafe extern "C" fn(INT_PTR) -> ::core::ffi::c_int),
        Some(
            cabinet_seek_stream as unsafe extern "C" fn(INT_PTR, LONG, ::core::ffi::c_int) -> LONG,
        ),
        0,
        core::ptr::addr_of_mut!(erf),
    );
    if hfdi.is_null() {
        ERR!("FDICreate failed\n");
        return (FALSE) as BOOL;
    }

    package_disk.package = package;
    package_disk.id = (*mi).disk_id;

    ret = FDICopy(
        hfdi,
        core::ptr::addr_of_mut!(filename) as *mut ::core::ffi::c_char,
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0,
        Some(
            cabinet_notify_stream
                as unsafe extern "C" fn(FDINOTIFICATIONTYPE, PFDINOTIFICATION) -> INT_PTR,
        ),
        None,
        data as *mut ::core::ffi::c_void,
    );
    if ret == 0 {
        ERR!("FDICopy failed\n");
    }

    FDIDestroy(hfdi);
    if ret != 0 {
        (*mi).is_extracted = (TRUE as i32);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_cabextract(
    mut package: *mut MSIPACKAGE,
    mut mi: *mut MSIMEDIAINFO,
    mut data: LPVOID,
) -> BOOL {
    if *(*mi).cabinet.offset(0 as isize) as i32 == '#' as i32 {
        return extract_cabinet_stream(package, mi, data);
    }
    return extract_cabinet(package, mi, data);
}
#[no_mangle]
pub unsafe extern "C" fn msi_free_media_info(mut mi: *mut MSIMEDIAINFO) {
    free((*mi).disk_prompt as *mut ::core::ffi::c_void);
    free((*mi).cabinet as *mut ::core::ffi::c_void);
    free((*mi).volume_label as *mut ::core::ffi::c_void);
    free((*mi).last_volume as *mut ::core::ffi::c_void);
    free(mi as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn get_drive_type(path: *const WCHAR) -> UINT {
    let mut root: [WCHAR; (MAX_PATH + 1) as _] = [0; (MAX_PATH + 1) as _];

    lstrcpyW(core::ptr::addr_of_mut!(root) as LPWSTR, path as LPCWSTR);
    PathStripToRootW(core::ptr::addr_of_mut!(root) as LPWSTR);
    PathAddBackslashW(core::ptr::addr_of_mut!(root) as LPWSTR);

    return GetDriveTypeW(core::ptr::addr_of_mut!(root) as *mut WCHAR as LPCWSTR);
}

unsafe extern "C" fn get_base_url(db: *mut MSIDATABASE) -> *mut WCHAR {
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let orig_db: *mut WCHAR = msi_dup_property(db, RUSTCONV_WSTR_F3D9C0C4B625.as_ptr());
    if UrlIsW(orig_db as LPCWSTR, URLIS_URL) != 0
        && {
            ret = wcsdup(orig_db) as *mut WCHAR;
            !ret.is_null()
        }
        && {
            p = wcsrchr(ret, '/' as i32 as wchar_t) as *mut WCHAR;
            !p.is_null()
        }
    {
        *p.offset(1 as isize) = 0 as WCHAR;
    }
    free(orig_db as *mut core::ffi::c_void);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_load_media_info(
    mut package: *mut MSIPACKAGE,
    mut Sequence: UINT,
    mut mi: *mut MSIMEDIAINFO,
) -> UINT {
    let mut row: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut source_dir: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut source: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut base_url: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut options: DWORD = 0;
    if Sequence <= (*mi).last_sequence {
        return ERROR_SUCCESS as UINT;
    }
    row = MSI_QueryGetRecord(
        (*package).db,
        RUSTCONV_WSTR_9352F4511DA4.as_ptr() as LPCWSTR,
        Sequence,
    );
    if row.is_null() {
        WINE_TRACE!("Unable to query row\n");
        return ERROR_FUNCTION_FAILED as UINT;
    }
    (*mi).is_extracted = FALSE as BOOL;
    (*mi).disk_id = MSI_RecordGetInteger(row, 1 as UINT) as UINT;
    (*mi).last_sequence = MSI_RecordGetInteger(row, 2 as UINT) as UINT;
    free((*mi).disk_prompt as *mut ::core::ffi::c_void);
    (*mi).disk_prompt = wcsdup(
        MSI_RecordGetString(row, 3 as UINT) as *const wchar_t,
    ) as LPWSTR;
    free((*mi).cabinet as *mut ::core::ffi::c_void);
    (*mi).cabinet = wcsdup(
        MSI_RecordGetString(row, 4 as UINT) as *const wchar_t,
    ) as LPWSTR;
    free((*mi).volume_label as *mut ::core::ffi::c_void);
    (*mi).volume_label = wcsdup(
        MSI_RecordGetString(row, 5 as UINT) as *const wchar_t,
    ) as LPWSTR;
    msiobj_release(&raw mut (*row).hdr);

    msi_set_sourcedir_props(package, FALSE as BOOL);
    source_dir = msi_dup_property(
        (*package).db,
        RUSTCONV_WSTR_1645A6D77C8B.as_ptr() as *const WCHAR,
    );
    lstrcpyW(&raw mut (*mi).sourcedir as LPWSTR, source_dir as LPCWSTR);
    PathAddBackslashW(&raw mut (*mi).sourcedir as LPWSTR);
    (*mi).type_ = get_drive_type(source_dir);

    options = MSICODE_PRODUCT as DWORD;
    if (*mi).type_ == DRIVE_CDROM as UINT || (*mi).type_ == DRIVE_REMOVABLE as UINT {
        source = source_dir;
        options |= MSISOURCETYPE_MEDIA as DWORD;
    } else {
        base_url = get_base_url((*package).db);
        if !base_url.is_null() {
            source = base_url;
            options |= MSISOURCETYPE_URL as DWORD;
        } else {
            source = &raw mut (*mi).sourcedir as *mut WCHAR;
            options |= MSISOURCETYPE_NETWORK as DWORD;
        }
    }

    msi_package_add_media_disk(
        package,
        (*package).Context as DWORD,
        MSICODE_PRODUCT as DWORD,
        (*mi).disk_id as DWORD,
        (*mi).volume_label,
        (*mi).disk_prompt,
    );

    msi_package_add_info(
        package,
        (*package).Context as DWORD,
        options,
        (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr() as LPCWSTR,
        source as LPWSTR,
    );

    WINE_TRACE!("sequence %u -> cabinet %s disk id %u\n", Sequence, debugstr_w((*mi).cabinet as *const WCHAR), (*mi).disk_id);

    free(base_url as *mut ::core::ffi::c_void);
    free(source_dir as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn find_published_source(package: *mut MSIPACKAGE, mi: *mut MSIMEDIAINFO) -> UINT {
    let mut source: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut volume: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut prompt: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
    let mut volumesz: DWORD = 0;
    let mut promptsz: DWORD = 0;
    let mut index: DWORD = 0;
    let mut size: DWORD = 0;
    let mut id: DWORD = 0;
    let mut last_type: [WCHAR; 2] = [0; 2];
    let mut r: UINT = 0;

    size = 2;
    r = MsiSourceListGetInfoW(
        (*package).ProductCode as LPCWSTR,
        core::ptr::null_mut(),
        (*package).Context,
        MSICODE_PRODUCT,
        (INSTALLPROPERTY_LASTUSEDTYPEW).as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!(last_type) as LPWSTR,
        core::ptr::addr_of_mut!(size),
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    size = MAX_PATH;
    r = MsiSourceListGetInfoW(
        (*package).ProductCode as LPCWSTR,
        core::ptr::null_mut(),
        (*package).Context,
        MSICODE_PRODUCT,
        (INSTALLPROPERTY_LASTUSEDSOURCEW).as_ptr() as LPCWSTR,
        core::ptr::addr_of_mut!(source) as LPWSTR,
        core::ptr::addr_of_mut!(size),
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    if last_type[0 as usize] == 'n' as WCHAR {
        let mut cabinet_file: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
        let mut check_all: BOOL = (FALSE) as BOOL;

        loop {
            index = 0;
            volumesz = MAX_PATH;
            loop {
                let fresh15 = index;
                index = index.wrapping_add(1);
                if !(MsiSourceListEnumSourcesW(
                    (*package).ProductCode as LPCWSTR,
                    core::ptr::null_mut(),
                    (*package).Context,
                    MSISOURCETYPE_NETWORK,
                    fresh15,
                    core::ptr::addr_of_mut!(volume) as LPWSTR,
                    core::ptr::addr_of_mut!(volumesz),
                ) == ERROR_SUCCESS)
                {
                    break;
                }
                if check_all != 0
                    || wcsnicmp(
                        core::ptr::addr_of_mut!(source) as *mut WCHAR,
                        core::ptr::addr_of_mut!(volume) as *mut WCHAR,
                        lstrlenW(core::ptr::addr_of_mut!(source) as LPCWSTR) as usize,
                    ) == 0
                {
                    lstrcpyW(
                        core::ptr::addr_of_mut!(cabinet_file) as LPWSTR,
                        core::ptr::addr_of_mut!(volume) as *mut WCHAR as LPCWSTR,
                    );
                    PathAddBackslashW(core::ptr::addr_of_mut!(cabinet_file) as LPWSTR);
                    lstrcatW(
                        core::ptr::addr_of_mut!(cabinet_file) as LPWSTR,
                        (*mi).cabinet as LPCWSTR,
                    );

                    if GetFileAttributesW(
                        core::ptr::addr_of_mut!(cabinet_file) as *mut WCHAR as LPCWSTR,
                    ) == INVALID_FILE_ATTRIBUTES
                    {
                        volumesz = MAX_PATH;
                        if check_all == 0 {
                            break;
                        }
                        continue;
                    }

                    lstrcpyW(
                        core::ptr::addr_of_mut!((*mi).sourcedir) as LPWSTR,
                        core::ptr::addr_of_mut!(volume) as *mut WCHAR as LPCWSTR,
                    );
                    PathAddBackslashW(core::ptr::addr_of_mut!((*mi).sourcedir) as LPWSTR);
                    WINE_TRACE!("Found network source %s\n", debugstr_w(core::ptr::addr_of_mut!((*mi).sourcedir) as *mut WCHAR));
                    return ERROR_SUCCESS;
                }
            }

            if check_all == 0 {
                check_all = (TRUE) as BOOL;
            } else {
                break;
            }
        }
    }

    index = 0;
    volumesz = MAX_PATH;
    promptsz = MAX_PATH;
    loop {
        let fresh16 = index;
        index = index.wrapping_add(1);
        if !(MsiSourceListEnumMediaDisksW(
            (*package).ProductCode as LPCWSTR,
            core::ptr::null_mut(),
            (*package).Context,
            MSICODE_PRODUCT,
            fresh16,
            core::ptr::addr_of_mut!(id),
            core::ptr::addr_of_mut!(volume) as LPWSTR,
            core::ptr::addr_of_mut!(volumesz),
            core::ptr::addr_of_mut!(prompt) as LPWSTR,
            core::ptr::addr_of_mut!(promptsz),
        ) == ERROR_SUCCESS)
        {
            break;
        }
        (*mi).disk_id = id as UINT;
        free((*mi).volume_label as *mut core::ffi::c_void);
        volumesz = volumesz.wrapping_add(1);
        (*mi).volume_label = malloc(
            (volumesz as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        ) as LPWSTR;
        if (*mi).volume_label.is_null() {
            return ERROR_OUTOFMEMORY;
        }
        lstrcpyW(
            (*mi).volume_label as LPWSTR,
            core::ptr::addr_of_mut!(volume) as *mut WCHAR as LPCWSTR,
        );

        free((*mi).disk_prompt as *mut core::ffi::c_void);
        promptsz = promptsz.wrapping_add(1);
        (*mi).disk_prompt = malloc(
            (promptsz as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        ) as LPWSTR;
        if (*mi).disk_prompt.is_null() {
            return ERROR_OUTOFMEMORY;
        }
        lstrcpyW(
            (*mi).disk_prompt as LPWSTR,
            core::ptr::addr_of_mut!(prompt) as *mut WCHAR as LPCWSTR,
        );

        if source_matches_volume(mi, core::ptr::addr_of_mut!(source) as *mut WCHAR as LPCWSTR) != 0 {
            /* FIXME: what about SourceDir */
            lstrcpyW(
                core::ptr::addr_of_mut!((*mi).sourcedir) as LPWSTR,
                core::ptr::addr_of_mut!(source) as *mut WCHAR as LPCWSTR,
            );
            PathAddBackslashW(core::ptr::addr_of_mut!((*mi).sourcedir) as LPWSTR);
            return ERROR_SUCCESS;
        }
    }

    return ERROR_FUNCTION_FAILED;
}
#[no_mangle]
pub unsafe extern "C" fn ready_media(
    mut package: *mut MSIPACKAGE,
    mut compressed: BOOL,
    mut mi: *mut MSIMEDIAINFO,
) -> UINT {
    let mut rc: UINT = 0;
    let mut cabinet_file: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    /* media info for continuous cabinet is already loaded */
    if (*mi).is_continuous != 0 {
        return ERROR_SUCCESS;
    }

    if !(*mi).cabinet.is_null() {
        let mut base_url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

        /* cabinet is internal, no checks needed */
        if *(*mi).cabinet.offset(0 as isize) == '#' as WCHAR {
            return ERROR_SUCCESS;
        }

        cabinet_file = get_cabinet_filename(mi);
        if cabinet_file.is_null() {
            return ERROR_OUTOFMEMORY;
        }

        /* package should be downloaded */
        if compressed != 0
            && GetFileAttributesW(cabinet_file as LPCWSTR) == INVALID_FILE_ATTRIBUTES
            && {
                base_url = get_base_url((*package).db);
                !base_url.is_null()
            }
        {
            let mut temppath: [WCHAR; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut p: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
            let mut url: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

            free(cabinet_file as *mut ::core::ffi::c_void);
            url = realloc(
                base_url as *mut ::core::ffi::c_void,
                ((wcslen(base_url) as usize)
                    + (wcslen((*mi).cabinet as *const WCHAR) as usize)
                    + (1 as usize))
                    * core::mem::size_of::<WCHAR>(),
            ) as *mut WCHAR;
            if url.is_null() {
                free(base_url as *mut ::core::ffi::c_void);
                return ERROR_OUTOFMEMORY;
            }
            lstrcatW(url as LPWSTR, (*mi).cabinet as LPCWSTR);
            rc = msi_download_file(url as LPCWSTR, core::ptr::addr_of_mut!(temppath) as LPWSTR);
            if rc != ERROR_SUCCESS {
                ERR!(
                    "failed to download %s (%u)\n",
                    debugstr_w(url as LPCWSTR),
                    rc
                );
                free(url as *mut ::core::ffi::c_void);
                return rc;
            }
            p = wcsrchr(core::ptr::addr_of_mut!(temppath) as *mut WCHAR, '\\' as WCHAR)
                as *mut WCHAR;
            if !p.is_null() {
                *p = 0 as WCHAR;
            }
            lstrcpyW(
                core::ptr::addr_of_mut!((*mi).sourcedir) as LPWSTR,
                core::ptr::addr_of_mut!(temppath) as *mut WCHAR as LPCWSTR,
            );
            PathAddBackslashW(core::ptr::addr_of_mut!((*mi).sourcedir) as LPWSTR);
            free((*mi).cabinet as *mut ::core::ffi::c_void);
            (*mi).cabinet = wcsdup(p.offset(1 as isize)) as LPWSTR;

            free(url as *mut ::core::ffi::c_void);
            return ERROR_SUCCESS;
        }
    }
    /* check volume matches, change media if not */
    if !(*mi).volume_label.is_null() {
        /* assume first volume is in the drive */
        if !(*mi).last_volume.is_null()
            && wcsicmp((*mi).last_volume as *const WCHAR, (*mi).volume_label as *const WCHAR) != 0
        {
            let mut source: *mut WCHAR =
                msi_dup_property((*package).db, RUSTCONV_WSTR_1645A6D77C8B.as_ptr());
            let mut match_0: BOOL = source_matches_volume(mi, source as LPCWSTR);
            free(source as *mut ::core::ffi::c_void);

            if match_0 == 0
                && ((*mi).type_ == DRIVE_CDROM || (*mi).type_ == DRIVE_REMOVABLE)
            {
                rc = change_media(package, mi);
                if rc != ERROR_SUCCESS {
                    free(cabinet_file as *mut ::core::ffi::c_void);
                    return rc;
                }
            }
        }

        free((*mi).last_volume as *mut ::core::ffi::c_void);
        (*mi).last_volume = wcsdup((*mi).volume_label as *const WCHAR) as LPWSTR;
    }
    if !(*mi).cabinet.is_null() {
        if compressed != 0
            && GetFileAttributesW(cabinet_file as LPCWSTR) == INVALID_FILE_ATTRIBUTES
        {
            rc = find_published_source(package, mi);
            if rc != ERROR_SUCCESS {
                ERR!(
                    "cabinet not found: %s\n",
                    debugstr_w(cabinet_file as LPCWSTR)
                );
                free(cabinet_file as *mut ::core::ffi::c_void);
                return ERROR_INSTALL_FAILURE;
            }
        }
    }
    free(cabinet_file as *mut ::core::ffi::c_void);
    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn msi_add_cabinet_stream(mut package: *mut MSIPACKAGE, mut disk_id: UINT, mut storage: *mut IStorage, mut name: *const WCHAR) -> UINT {
    let mut cab: *mut MSICABINETSTREAM = core::ptr::null_mut();
    let mut item: *mut MSICABINETSTREAM = core::ptr::null_mut();
    WINE_TRACE!("%p, %u, %p, %s\n", package, disk_id, storage, debugstr_w(name));
    item = ((*package).cabinet_streams.next as *mut u8)
        .offset(-(core::mem::offset_of!(MSICABINETSTREAM, entry) as isize))
        as *mut MSICABINETSTREAM;
    while core::ptr::addr_of_mut!((*item).entry)
        != core::ptr::addr_of_mut!((*package).cabinet_streams)
    {
        if (*item).disk_id == disk_id {
            WINE_TRACE!("duplicate disk id %u\n", disk_id);
            return ERROR_FUNCTION_FAILED;
        }
        item = ((*item).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(MSICABINETSTREAM, entry) as isize))
            as *mut MSICABINETSTREAM;
    }
    cab = malloc(core::mem::size_of::<MSICABINETSTREAM>() as size_t)
        as *mut MSICABINETSTREAM;
    if cab.is_null() {
        return ERROR_OUTOFMEMORY;
    }
    (*cab).stream = malloc(
        ((wcslen(name as *const wchar_t) as size_t)
            .wrapping_add(1 as size_t))
            .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if (*cab).stream.is_null() {
        free(cab as *mut ::core::ffi::c_void);
        return ERROR_OUTOFMEMORY;
    }
    lstrcpyW((*cab).stream as LPWSTR, name as LPCWSTR);
    (*cab).disk_id = disk_id;
    (*cab).storage = storage;
    IStorage_AddRef(storage);
    list_add_tail(
        core::ptr::addr_of_mut!((*package).cabinet_streams),
        core::ptr::addr_of_mut!((*cab).entry),
    );

    return ERROR_SUCCESS;
}
