use crate::msi::record::MSI_RecordGetIStream;
use crate::msi::record::MSI_RecordGetString;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_05F3C233D307: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0061, 0x0000];
pub static RUSTCONV_WSTR_76E480513E2C: [u16; 5] = [0x004Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_EB6D012B590E: [u16; 10] = [0x005Fu16, 0x0053, 0x0074, 0x006F, 0x0072, 0x0061, 0x0067, 0x0065, 0x0073, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut STORAGE: storage = storage {
    str_index: 0,
    storage: ::core::ptr::null::<IStorage>() as *mut IStorage,
};

static mut storages_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            STORAGES_fetch_int
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            STORAGES_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: None,
        set_string: Some(
            STORAGES_set_string
                as unsafe extern "C" fn(
                    *mut tagMSIVIEW,
                    UINT,
                    UINT,
                    *const WCHAR,
                    ::core::ffi::c_int,
                ) -> UINT,
        ),
        set_stream: Some(
            STORAGES_set_stream
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, *mut IStream) -> UINT,
        ),
        set_row: Some(
            STORAGES_set_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, *mut MSIRECORD, UINT) -> UINT,
        ),
        insert_row: Some(
            STORAGES_insert_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD, UINT, BOOL) -> UINT,
        ),
        delete_row: Some(
            STORAGES_delete_row as unsafe extern "C" fn(*mut tagMSIVIEW, UINT) -> UINT,
        ),
        execute: Some(
            STORAGES_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(STORAGES_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            STORAGES_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            STORAGES_get_column_info
                as unsafe extern "C" fn(
                    *mut tagMSIVIEW,
                    UINT,
                    *mut LPCWSTR,
                    *mut UINT,
                    *mut BOOL,
                    *mut LPCWSTR,
                ) -> UINT,
        ),
        modify: Some(
            STORAGES_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(STORAGES_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

pub const NUM_STORAGES_COLS: u32 = 2;

pub const MAX_STORAGES_NAME_LEN: u32 = 62;

#[repr(C)]
pub struct storage {
    pub str_index: UINT,
    pub storage: *mut IStorage,
}

#[repr(C)]
pub struct storages_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub storages: *mut storage,
    pub max_storages: UINT,
    pub num_rows: UINT,
    pub row_size: UINT,
}

unsafe extern "C" fn storages_set_table_size(mut sv: *mut storages_view, mut size: UINT) -> BOOL {
    if size >= (*sv).max_storages {
        (*sv).max_storages = (*sv).max_storages.wrapping_mul(2);
        (*sv).storages = realloc(
            (*sv).storages as *mut ::core::ffi::c_void,
            ((*sv).max_storages as usize).wrapping_mul(::core::mem::size_of::<storage>()),
        ) as *mut storage;
        if (*sv).storages.is_null() {
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn STORAGES_fetch_int(
    view: *mut tagMSIVIEW,
    row: UINT,
    col: UINT,
    val: *mut UINT,
) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;

    if col != 1 as UINT {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    if row >= (*sv).num_rows {
        return ERROR_NO_MORE_ITEMS as UINT;
    }

    *val = (*(*sv).storages.offset(row as isize)).str_index;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STORAGES_fetch_stream(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut stm: *mut *mut IStream,
) -> UINT {
    let mut sv: *mut storages_view = view as *mut storages_view;
    WINE_TRACE!("(%p, %d, %d, %p)\n", view, row, col, stm);
    if row >= (*sv).num_rows {
        return ERROR_FUNCTION_FAILED;
    }
    return ERROR_INVALID_DATA;
}

unsafe extern "C" fn STORAGES_set_string(
    view: *mut tagMSIVIEW,
    row: UINT,
    col: UINT,
    val: *const WCHAR,
    len: i32,
) -> UINT {
    ERR!("Cannot modify primary key.\n");
    ERROR_FUNCTION_FAILED
}

unsafe extern "C" fn stream_to_storage(stm: *mut IStream, stg: *mut *mut IStorage) -> HRESULT {
    let mut lockbytes: *mut ILockBytes = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut data: LPVOID = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut size: DWORD;
    let mut read: DWORD = 0;
    let mut offset: ULARGE_INTEGER = core::mem::zeroed();

    hr = IStream_Stat(stm, core::ptr::addr_of_mut!(stat), STATFLAG_NONAME as DWORD);
    if hr < 0 {
        return hr;
    }

    if (stat.cbSize.QuadPart >> 32) != 0 {
        ERR!("Storage is too large\n");
        return E_FAIL;
    }

    size = stat.cbSize.QuadPart as DWORD;
    data = malloc(size as size_t) as LPVOID;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = IStream_Read(stm, data, size as ULONG, core::ptr::addr_of_mut!(read));
    if hr < 0 || read != size {
        // goto done
        free(data);
        if !lockbytes.is_null() {
            ILockBytes_Release(lockbytes);
        }
        return hr;
    }

    hr = CreateILockBytesOnHGlobal(
        core::ptr::null_mut(),
        (TRUE) as BOOL,
        core::ptr::addr_of_mut!(lockbytes),
    );
    if hr < 0 {
        // goto done
        free(data);
        if !lockbytes.is_null() {
            ILockBytes_Release(lockbytes);
        }
        return hr;
    }

    ZeroMemory!(
        core::ptr::addr_of_mut!(offset) as *mut core::ffi::c_void,
        core::mem::size_of::<ULARGE_INTEGER>(),
    );
    hr = ILockBytes_WriteAt(
        lockbytes,
        offset,
        data as *const core::ffi::c_void,
        size as ULONG,
        core::ptr::addr_of_mut!(read),
    );
    if hr < 0 || read != size {
        // goto done
        free(data);
        if !lockbytes.is_null() {
            ILockBytes_Release(lockbytes);
        }
        return hr;
    }

    hr = StgOpenStorageOnILockBytes(
        lockbytes,
        core::ptr::null_mut(),
        (STGM_READWRITE | STGM_SHARE_DENY_NONE) as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        stg,
    );
    if hr < 0 {
        // goto done
        free(data);
        if !lockbytes.is_null() {
            ILockBytes_Release(lockbytes);
        }
        return hr;
    }

    // done:
    free(data);
    if !lockbytes.is_null() {
        ILockBytes_Release(lockbytes);
    }
    return hr;
}

unsafe extern "C" fn STORAGES_set_stream(
    mut view: *mut MSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut stream: *mut IStream,
) -> UINT {
    let mut sv: *mut storages_view = view as *mut storages_view;
    let mut stg: *mut IStorage = core::ptr::null_mut::<IStorage>();
    let mut substg: *mut IStorage = core::ptr::null_mut::<IStorage>();
    let mut prev: *mut IStorage = core::ptr::null_mut::<IStorage>();
    let mut name: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut r: UINT = 0;
    WINE_TRACE!("view %p, row %u, col %u, stream %p.\n", view, row, col, stream);

    r = stream_to_storage(stream, core::ptr::addr_of_mut!(stg)) as UINT;
    if r != 0 {
        return r;
    }

    name = msi_string_lookup(
        (*(*sv).db).strings as *const _,
        (*(*sv).storages.offset(row as isize)).str_index,
        core::ptr::null_mut::<::core::ffi::c_int>(),
    );

    hr = IStorage_CreateStorage(
        (*(*sv).db).storage,
        name as LPCWSTR,
        (STGM_WRITE | STGM_SHARE_EXCLUSIVE) as DWORD,
        0 as DWORD,
        0 as DWORD,
        core::ptr::addr_of_mut!(substg),
    );
    if hr < 0 {
        IStorage_Release(stg);
        return ERROR_FUNCTION_FAILED as UINT;
    }

    hr = IStorage_CopyTo(
        stg,
        0 as DWORD,
        core::ptr::null::<IID>(),
        core::ptr::null_mut::<*mut OLECHAR>(),
        substg,
    );
    if hr < 0 {
        IStorage_Release(substg);
        IStorage_Release(stg);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    IStorage_Release(substg);

    prev = (*(*sv).storages.offset(row as isize)).storage;
    (*(*sv).storages.offset(row as isize)).storage = stg;
    if !prev.is_null() {
        IStorage_Release(prev);
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STORAGES_set_row(view: *mut tagMSIVIEW, row: UINT, rec: *mut MSIRECORD, mask: UINT) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;
    let mut stg: *mut IStorage = core::ptr::null_mut();
    let mut substg: *mut IStorage = core::ptr::null_mut();
    let mut prev: *mut IStorage = core::ptr::null_mut();
    let mut stm: *mut IStream = core::ptr::null_mut();
    let mut name: LPWSTR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut r: UINT = ERROR_FUNCTION_FAILED;

    WINE_TRACE!("(%p, %p)\n", view, rec);

    if row >= (*sv).num_rows {
        return ERROR_FUNCTION_FAILED;
    }

    r = MSI_RecordGetIStream(rec, 2, core::ptr::addr_of_mut!(stm));
    if r != ERROR_SUCCESS {
        return r;
    }

    r = stream_to_storage(stm, core::ptr::addr_of_mut!(stg)) as UINT;
    if r != ERROR_SUCCESS {
        IStream_Release(stm);
        return r;
    }

    name = wcsdup(MSI_RecordGetString(rec, 1) as *const wchar_t) as LPWSTR;
    if name.is_null() {
        r = ERROR_OUTOFMEMORY;
    } else {
        hr = IStorage_CreateStorage(
            (*(*sv).db).storage,
            name as LPCOLESTR,
            (STGM_WRITE | STGM_SHARE_EXCLUSIVE) as DWORD,
            0,
            0,
            core::ptr::addr_of_mut!(substg),
        );
        if hr < 0 {
            r = ERROR_FUNCTION_FAILED;
        } else {
            hr = IStorage_CopyTo(
                stg,
                0,
                core::ptr::null::<IID>(),
                core::ptr::null_mut::<*mut OLECHAR>(),
                substg,
            );
            if hr < 0 {
                r = ERROR_FUNCTION_FAILED;
            } else {
                prev = (*(*sv).storages.offset(row as isize)).storage;
                (*(*sv).storages.offset(row as isize)).str_index = msi_add_string(
                    ((*(*sv).db).strings).cast(),
                    name as *const WCHAR,
                    -1,
                    (FALSE) as BOOL,
                ) as UINT;
                IStorage_AddRef(stg);
                (*(*sv).storages.offset(row as isize)).storage = stg;
                if !prev.is_null() {
                    IStorage_Release(prev);
                }
            }
        }
    }

    free(name as *mut ::core::ffi::c_void);

    if !substg.is_null() {
        IStorage_Release(substg);
    }
    IStorage_Release(stg);
    IStream_Release(stm);

    r
}

unsafe extern "C" fn STORAGES_insert_row(view: *mut tagMSIVIEW, rec: *mut MSIRECORD, mut row: UINT, temporary: BOOL) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;

    (*sv).num_rows = (*sv).num_rows.wrapping_add(1);
    if storages_set_table_size(sv, (*sv).num_rows) == 0 {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if row == (-(1 as ::core::ffi::c_int)) as UINT {
        row = (*sv).num_rows.wrapping_sub(1 as UINT);
    }

    memset(
        (*sv).storages.offset(row as isize) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<storage>() as usize,
    );

    /* FIXME have to readjust rows */

    return STORAGES_set_row(view, row, rec, 0 as UINT);
}

unsafe extern "C" fn STORAGES_delete_row(view: *mut tagMSIVIEW, row: UINT) -> UINT {
    // FIXME("(%p %d): stub!\n", view, row);
    ERROR_SUCCESS
}

unsafe extern "C" fn STORAGES_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    // TRACE("(%p, %p)\n", view, record);
    ERROR_SUCCESS
}

unsafe extern "C" fn STORAGES_close(view: *mut tagMSIVIEW) -> UINT {
    // TRACE("(%p)\n", view);
    ERROR_SUCCESS
}

unsafe extern "C" fn STORAGES_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;

    if !cols.is_null() {
        *cols = NUM_STORAGES_COLS as UINT;
    }
    if !rows.is_null() {
        *rows = (*sv).num_rows;
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STORAGES_get_column_info(
    view: *mut tagMSIVIEW,
    n: UINT,
    name: *mut LPCWSTR,
    type_: *mut UINT,
    temporary: *mut BOOL,
    table_name: *mut LPCWSTR,
) -> UINT {
    if n == 0 || n > NUM_STORAGES_COLS {
        return ERROR_INVALID_PARAMETER as UINT;
    }

    match n {
        1 => {
            if !name.is_null() {
                *name = RUSTCONV_WSTR_76E480513E2C.as_ptr();
            }
            if !type_.is_null() {
                *type_ = (MSITYPE_STRING | MSITYPE_VALID | MAX_STORAGES_NAME_LEN) as UINT;
            }
        }
        2 => {
            if !name.is_null() {
                *name = RUSTCONV_WSTR_05F3C233D307.as_ptr();
            }
            if !type_.is_null() {
                *type_ = (MSITYPE_STRING | MSITYPE_VALID | MSITYPE_NULLABLE) as UINT;
            }
        }
        _ => {}
    }
    if !table_name.is_null() {
        *table_name = RUSTCONV_WSTR_EB6D012B590E.as_ptr();
    }
    if !temporary.is_null() {
        *temporary = FALSE as BOOL;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn storages_find_row(sv: *mut storages_view, rec: *mut MSIRECORD, row: *mut UINT) -> UINT {
    let mut str: LPCWSTR;
    let mut r: UINT;
    let mut i: UINT;
    let mut id: UINT = 0;
    let mut data: UINT = 0;

    str = MSI_RecordGetString(rec, 1 as UINT) as LPCWSTR;
    r = msi_string2id(
        (*(*sv).db).strings as *const _,
        str as *const WCHAR,
        -(1 as ::core::ffi::c_int),
        &raw mut id,
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    i = 0 as UINT;
    while i < (*sv).num_rows {
        STORAGES_fetch_int(
            core::ptr::addr_of_mut!((*sv).view),
            i,
            1 as UINT,
            &raw mut data,
        );

        if data == id {
            *row = i;
            return ERROR_SUCCESS as UINT;
        }
        i = i.wrapping_add(1);
    }

    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn storages_modify_update(view: *mut tagMSIVIEW, rec: *mut MSIRECORD) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;
    let mut r: UINT;
    let mut row: UINT = 0;

    r = storages_find_row(sv, rec, core::ptr::addr_of_mut!(row));
    if r != (ERROR_SUCCESS as UINT) {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    return STORAGES_set_row(view, row, rec, 0 as UINT);
}

unsafe extern "C" fn storages_modify_assign(view: *mut tagMSIVIEW, rec: *mut MSIRECORD) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;
    let mut r: UINT;
    let mut row: UINT;
    row = 0;
    r = storages_find_row(sv, rec, core::ptr::addr_of_mut!(row));
    if r == ERROR_SUCCESS as UINT {
        return storages_modify_update(view, rec);
    }

    return STORAGES_insert_row(
        view,
        rec,
        -(1 as ::core::ffi::c_int) as UINT,
        FALSE as BOOL,
    );
}

unsafe extern "C" fn STORAGES_modify(
    mut view: *mut tagMSIVIEW,
    mut eModifyMode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut r: UINT = 0;
    WINE_TRACE!("%p %d %p\n", view, eModifyMode as ::core::ffi::c_int, rec);
    match eModifyMode as ::core::ffi::c_int {
        MSIMODIFY_ASSIGN => {
            r = storages_modify_assign(view, rec);
        }
        MSIMODIFY_INSERT => {
            r = STORAGES_insert_row(
                view,
                rec,
                -(1 as ::core::ffi::c_int) as UINT,
                FALSE as ::core::ffi::c_int,
            );
        }
        MSIMODIFY_UPDATE => {
            r = storages_modify_update(view, rec);
        }
        MSIMODIFY_VALIDATE_NEW
        | MSIMODIFY_INSERT_TEMPORARY
        | MSIMODIFY_REFRESH
        | MSIMODIFY_REPLACE
        | MSIMODIFY_MERGE
        | MSIMODIFY_DELETE
        | MSIMODIFY_VALIDATE
        | MSIMODIFY_VALIDATE_FIELD
        | MSIMODIFY_VALIDATE_DELETE => {
            WINE_FIXME!("%p %d %p - mode not implemented\n", view, eModifyMode as ::core::ffi::c_int, rec);
            r = ERROR_CALL_NOT_IMPLEMENTED as UINT;
        }
        _ => {
            r = ERROR_INVALID_DATA as UINT;
        }
    }
    return r;
}

unsafe extern "C" fn STORAGES_delete(view: *mut tagMSIVIEW) -> UINT {
    let sv: *mut storages_view = view as *mut storages_view;
    let mut i: UINT = 0;
    while i < (*sv).num_rows {
        if !(*(*sv).storages.offset(i as isize)).storage.is_null() {
            IStorage_Release((*(*sv).storages.offset(i as isize)).storage);
        }
        i = i.wrapping_add(1);
    }
    free((*sv).storages as *mut core::ffi::c_void);
    (*sv).storages = core::ptr::null_mut();
    free(sv as *mut core::ffi::c_void);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn add_storages_to_table(sv: *mut storages_view) -> INT {
    let mut stgenum: *mut IEnumSTATSTG = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut count: UINT = 0;
    let mut size: ULONG = 0;

    hr = IStorage_EnumElements(
        (*(*sv).db).storage,
        0,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(stgenum),
    );
    if hr < 0 {
        return -(1);
    }

    (*sv).max_storages = 1;
    (*sv).storages = malloc(core::mem::size_of::<storage>()) as *mut storage;
    if (*sv).storages.is_null() {
        return -(1);
    }

    loop {
        size = 0;
        hr = IEnumSTATSTG_Next(
            stgenum,
            1,
            core::ptr::addr_of_mut!(stat),
            core::ptr::addr_of_mut!(size),
        );
        if hr < 0 || size == 0 {
            break;
        }

        if stat.type_ != STGTY_STORAGE {
            CoTaskMemFree(stat.pwcsName as LPVOID);
            continue;
        }

        count = count.wrapping_add(1);
        if storages_set_table_size(sv, count) == 0 {
            count = (1 as u32).wrapping_neg() as UINT;
            break;
        }

        (*(*sv).storages.offset((count - 1) as isize)).str_index =
            msi_add_string(
                ((*(*sv).db).strings).cast(),
                stat.pwcsName as *const WCHAR,
                -(1),
                (FALSE) as BOOL,
            ) as UINT;
        (*(*sv).storages.offset((count - 1) as isize)).storage =
            core::ptr::null_mut();

        IStorage_OpenStorage(
            (*(*sv).db).storage,
            stat.pwcsName as LPCOLESTR,
            core::ptr::null_mut(),
            STGM_READ | STGM_SHARE_EXCLUSIVE,
            core::ptr::null_mut(),
            0,
            core::ptr::addr_of_mut!(
                (*(*sv).storages.offset((count - 1) as isize)).storage
            ),
        );
        CoTaskMemFree(stat.pwcsName as LPVOID);
    }

    IEnumSTATSTG_Release(stgenum);
    return count as INT;
}
#[no_mangle]
pub unsafe extern "C" fn STORAGES_CreateView(db: *mut MSIDATABASE, view: *mut *mut MSIVIEW) -> UINT {
    let mut sv: *mut storages_view;
    let mut rows: INT;

    sv = calloc(1, (core::mem::size_of::<storages_view>()) as _) as *mut storages_view;
    if sv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    (*sv).view.ops = core::ptr::addr_of!(storages_ops);
    (*sv).db = db;

    rows = add_storages_to_table(sv);
    if rows < 0 as INT {
        free(sv as *mut core::ffi::c_void);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    (*sv).num_rows = rows as UINT;

    *view = sv as *mut MSIVIEW;

    return ERROR_SUCCESS as UINT;
}
