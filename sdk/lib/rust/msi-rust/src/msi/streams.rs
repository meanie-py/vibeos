use crate::msi::record::MSI_RecordGetIStream;
use crate::msi::record::MSI_RecordGetString;
use crate::msi::storages::storage;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_05F3C233D307: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0061, 0x0000];
pub static RUSTCONV_WSTR_1F2D26CC766D: [u16; 9] = [0x005Fu16, 0x0053, 0x0074, 0x0072, 0x0065, 0x0061, 0x006D, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_76E480513E2C: [u16; 5] = [0x004Eu16, 0x0061, 0x006D, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_C24F3C21003A: [u16; 20] = [
    0x0005u16, 0x0053, 0x0075, 0x006D, 0x006D, 0x0061, 0x0072, 0x0079, 0x0049, 0x006E,
    0x0066, 0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];

use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut streams_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            STREAMS_fetch_int
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            STREAMS_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: None,
        set_string: Some(
            STREAMS_set_string
                as unsafe extern "C" fn(
                    *mut tagMSIVIEW,
                    UINT,
                    UINT,
                    *const WCHAR,
                    ::core::ffi::c_int,
                ) -> UINT,
        ),
        set_stream: Some(
            STREAMS_set_stream
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, *mut IStream) -> UINT,
        ),
        set_row: Some(
            STREAMS_set_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, *mut MSIRECORD, UINT) -> UINT,
        ),
        insert_row: Some(
            STREAMS_insert_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD, UINT, BOOL) -> UINT,
        ),
        delete_row: Some(STREAMS_delete_row as unsafe extern "C" fn(*mut tagMSIVIEW, UINT) -> UINT),
        execute: Some(
            STREAMS_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(STREAMS_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            STREAMS_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            STREAMS_get_column_info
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
            STREAMS_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(STREAMS_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

// #define COBJMACROS (no Rust equivalent; omitted)
// WINE_DEFAULT_DEBUG_CHANNEL(msidb); (debug channel declaration; omitted)

pub const NUM_STREAMS_COLS: u32 = 2;

#[repr(C)]
pub struct streams_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub num_cols: UINT,
}

unsafe extern "C" fn streams_resize_table(mut db: *mut MSIDATABASE, mut size: UINT) -> BOOL {
    if (*db).num_streams_allocated == 0 {
        (*db).streams = calloc(
            (size as usize) as _,
            (core::mem::size_of::<MSISTREAM>() as usize) as _,
        ) as *mut MSISTREAM;
        if (*db).streams.is_null() {
            return (FALSE) as BOOL;
        }
        (*db).num_streams_allocated = size;
        return (TRUE) as BOOL;
    }
    while size >= (*db).num_streams_allocated {
        let mut tmp: *mut MSISTREAM = core::ptr::null_mut::<MSISTREAM>();
        let mut new_size: UINT = (*db).num_streams_allocated.wrapping_mul(2);
        tmp = realloc(
            (*db).streams as *mut core::ffi::c_void,
            (new_size as usize).wrapping_mul(core::mem::size_of::<MSISTREAM>() as usize),
        ) as *mut MSISTREAM;
        if tmp.is_null() {
            return (FALSE) as BOOL;
        }
        memset(
            tmp.add((*db).num_streams_allocated as usize) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            (new_size.wrapping_sub((*db).num_streams_allocated) as usize)
                .wrapping_mul(core::mem::size_of::<MSISTREAM>() as usize),
        );
        (*db).streams = tmp;
        (*db).num_streams_allocated = new_size;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn STREAMS_fetch_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut sv: *mut streams_view = view as *mut streams_view;
    WINE_TRACE!("(%p, %d, %d, %p)\n", view, row, col, val);
    if col != 1 as UINT {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if row >= (*(*sv).db).num_streams {
        return ERROR_NO_MORE_ITEMS as UINT;
    }
    *val = (*(*(*sv).db).streams.offset(row as isize)).str_index;
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STREAMS_fetch_stream(
    view: *mut tagMSIVIEW,
    row: UINT,
    col: UINT,
    stm: *mut *mut IStream,
) -> UINT {
    let sv: *mut streams_view = view as *mut streams_view;
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT;

    if row >= (*(*sv).db).num_streams {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    pos.QuadPart = 0 as LONGLONG;
    hr = IStream_Seek(
        (*(*(*sv).db).streams.offset(row as isize)).stream,
        pos,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 as HRESULT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    *stm = (*(*(*sv).db).streams.offset(row as isize)).stream;
    IStream_AddRef(*stm);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STREAMS_set_string(
    view: *mut tagMSIVIEW,
    row: UINT,
    col: UINT,
    val: *const WCHAR,
    len: i32,
) -> UINT {
    ERR!("Cannot modify primary key.\n");
    ERROR_FUNCTION_FAILED
}

unsafe extern "C" fn STREAMS_set_stream(
    view: *mut MSIVIEW,
    row: UINT,
    col: UINT,
    stream: *mut IStream,
) -> UINT {
    let sv: *mut streams_view = view as *mut streams_view;
    let mut prev: *mut IStream = core::ptr::null_mut();

    prev = (*(*(*sv).db).streams.offset(row as isize)).stream;
    (*(*(*sv).db).streams.offset(row as isize)).stream = stream;
    IStream_AddRef(stream);
    if !prev.is_null() {
        IStream_Release(prev);
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STREAMS_set_row(view: *mut tagMSIVIEW, row: UINT, rec: *mut MSIRECORD, mask: UINT) -> UINT {
    let sv: *mut streams_view = view as *mut streams_view;
    WINE_TRACE!("(%p, %d, %p, %08x)\n", view, row, rec, mask);

    if row > (*(*sv).db).num_streams || mask >= (1 << (*sv).num_cols) {
        return ERROR_INVALID_PARAMETER;
    }

    if mask & 1 != 0 {
        let name: *const WCHAR = MSI_RecordGetString(rec, 1);

        if name.is_null() {
            return ERROR_INVALID_PARAMETER;
        }
        (*(*(*sv).db).streams.offset(row as isize)).str_index = (msi_add_string(
            ((*(*sv).db).strings).cast(),
            name,
            -1,
            (FALSE) as BOOL,
        )) as u32;
    }
    if mask & 2 != 0 {
        let mut old: *mut IStream = ::core::ptr::null_mut::<IStream>();
        let mut new: *mut IStream = ::core::ptr::null_mut::<IStream>();
        let mut hr: HRESULT = 0;
        let mut r: UINT = 0;

        r = MSI_RecordGetIStream(rec, 2, core::ptr::addr_of_mut!(new));
        if r != ERROR_SUCCESS {
            return r;
        }

        old = (*(*(*sv).db).streams.offset(row as isize)).stream;
        hr = IStream_QueryInterface(
            new,
            core::ptr::addr_of!(IID_IStream),
            core::ptr::addr_of_mut!((*(*(*sv).db).streams.offset(row as isize)).stream)
                as *mut *mut core::ffi::c_void,
        );
        IStream_Release(new);
        if (hr) < 0 {
            return ERROR_FUNCTION_FAILED;
        }
        if !old.is_null() {
            IStream_Release(old);
        }
    }

    ERROR_SUCCESS
}

unsafe extern "C" fn streams_find_row(sv: *mut streams_view, rec: *mut MSIRECORD, row: *mut UINT) -> UINT {
    let mut str: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut id: UINT = 0;
    let mut val: UINT = 0;

    str = MSI_RecordGetString(rec, 1);
    r = msi_string2id((*(*sv).db).strings as *const string_table, str, -1, &mut id);
    if r != ERROR_SUCCESS {
        return r;
    }

    i = 0;
    while i < (*(*sv).db).num_streams {
        STREAMS_fetch_int(core::ptr::addr_of_mut!((*sv).view), i, 1, &mut val);

        if val == id {
            if !row.is_null() {
                *row = i;
            }
            return ERROR_SUCCESS;
        }
        i = i.wrapping_add(1);
    }

    return ERROR_FUNCTION_FAILED;
}

unsafe extern "C" fn STREAMS_insert_row(
    view: *mut tagMSIVIEW,
    rec: *mut MSIRECORD,
    mut row: UINT,
    temporary: BOOL,
) -> UINT {
    let sv: *mut streams_view = view as *mut streams_view;
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let num_rows: UINT = (*(*sv).db).num_streams.wrapping_add(1 as UINT);
    WINE_TRACE!("(%p, %p, %d, %d)\n", view, rec, row, temporary);

    r = streams_find_row(sv, rec, ::core::ptr::null_mut::<UINT>());
    if r == ERROR_SUCCESS as UINT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if streams_resize_table((*sv).db, num_rows) == 0 {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if row == (0 as UINT).wrapping_sub(1 as UINT) {
        row = num_rows.wrapping_sub(1 as UINT);
    }

    /* shift the rows to make room for the new row */
    i = num_rows.wrapping_sub(1 as UINT);
    while i > row {
        *(*(*sv).db).streams.offset(i as isize) = *(*(*sv).db)
            .streams
            .offset(i.wrapping_sub(1 as UINT) as isize);
        i = i.wrapping_sub(1);
    }

    r = STREAMS_set_row(
        view,
        row,
        rec,
        ((1 as UINT) << (*sv).num_cols).wrapping_sub(1 as UINT),
    );
    if r == ERROR_SUCCESS as UINT {
        (*(*sv).db).num_streams = num_rows;
    }

    return r;
}

unsafe extern "C" fn STREAMS_delete_row(mut view: *mut tagMSIVIEW, mut row: UINT) -> UINT {
    let mut db: *mut MSIDATABASE = (*(view as *mut streams_view)).db;
    let mut i: UINT = 0;
    let mut num_rows: UINT = (*db).num_streams.wrapping_sub(1 as UINT);
    let mut name: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let mut encname: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p %d)\n", view, row);
    if (*db).num_streams == 0 || row > num_rows {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    name = msi_string_lookup(
        (*db).strings as *const string_table,
        (*(*db).streams.offset(row as isize)).str_index,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    encname = encode_streamname((FALSE) as BOOL, name);
    if encname.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    IStream_Release((*(*db).streams.offset(row as isize)).stream);
    i = row;
    while i < num_rows {
        *(*db).streams.offset(i as isize) =
            *(*db).streams.offset(i.wrapping_add(1 as UINT) as isize);
        i = i.wrapping_add(1);
    }
    (*db).num_streams = num_rows;
    hr = IStorage_DestroyElement((*db).storage, encname as LPCOLESTR);
    free(encname as *mut ::core::ffi::c_void);
    return (if hr < 0 {
        ERROR_FUNCTION_FAILED
    } else {
        ERROR_SUCCESS
    }) as UINT;
}

unsafe extern "C" fn STREAMS_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    // TRACE("(%p, %p)\n", view, record);
    ERROR_SUCCESS
}

unsafe extern "C" fn STREAMS_close(view: *mut tagMSIVIEW) -> UINT {
    // TRACE("(%p)\n", view);
    ERROR_SUCCESS
}

unsafe extern "C" fn STREAMS_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let mut sv: *mut streams_view = view as *mut streams_view;
    TRACE!("(%p, %p, %p)\n", view, rows, cols);
    if !cols.is_null() {
        *cols = (*sv).num_cols;
    }
    if !rows.is_null() {
        *rows = (*(*sv).db).num_streams;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn STREAMS_get_column_info(
    mut view: *mut tagMSIVIEW,
    mut n: UINT,
    mut name: *mut LPCWSTR,
    mut type_0: *mut UINT,
    mut temporary: *mut BOOL,
    mut table_name: *mut LPCWSTR,
) -> UINT {
    let mut sv: *mut streams_view = view as *mut streams_view;
    WINE_TRACE!("(%p, %d, %p, %p, %p, %p)\n", view, n, name, type_0, temporary, table_name);
    if n == 0 || n > (*sv).num_cols {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    match n {
        x if x == 1 as UINT => {
            if !name.is_null() {
                *name = RUSTCONV_WSTR_76E480513E2C.as_ptr();
            }
            if !type_0.is_null() {
                *type_0 = (MSITYPE_STRING | MSITYPE_VALID | MAX_STREAM_NAME_LEN) as UINT;
            }
        }
        x if x == 2 as UINT => {
            if !name.is_null() {
                *name = RUSTCONV_WSTR_05F3C233D307.as_ptr();
            }
            if !type_0.is_null() {
                *type_0 = (MSITYPE_STRING | MSITYPE_VALID | MSITYPE_NULLABLE) as UINT;
            }
        }
        _ => {}
    }
    if !table_name.is_null() {
        *table_name = RUSTCONV_WSTR_1F2D26CC766D.as_ptr();
    }
    if !temporary.is_null() {
        *temporary = FALSE as BOOL;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn streams_modify_update(view: *mut tagMSIVIEW, rec: *mut MSIRECORD) -> UINT {
    let sv: *mut streams_view = view as *mut streams_view;
    let mut r: UINT = 0;
    let mut row: UINT = 0;

    r = streams_find_row(sv, rec, core::ptr::addr_of_mut!(row));
    if r != ERROR_SUCCESS as UINT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    return STREAMS_set_row(
        view,
        row,
        rec,
        ((1 as UINT) << (*sv).num_cols) - (1 as UINT),
    );
}

unsafe extern "C" fn streams_modify_assign(view: *mut tagMSIVIEW, rec: *mut MSIRECORD) -> UINT {
    let sv: *mut streams_view = view as *mut streams_view;
    let mut r: UINT;

    r = streams_find_row(sv, rec, core::ptr::null_mut());
    if r == ERROR_SUCCESS as UINT {
        return streams_modify_update(view, rec);
    }

    return STREAMS_insert_row(view, rec, (-(1 as i32)) as UINT, (FALSE) as BOOL);
}

unsafe extern "C" fn STREAMS_modify(
    mut view: *mut tagMSIVIEW,
    mut eModifyMode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut r: UINT = 0;
    WINE_TRACE!("%p %d %p\n", view, eModifyMode as ::core::ffi::c_int, rec);
    match eModifyMode as ::core::ffi::c_int {
        MSIMODIFY_ASSIGN => {
            r = streams_modify_assign(view, rec);
        }
        MSIMODIFY_INSERT => {
            r = STREAMS_insert_row(
                view,
                rec,
                (-(1 as ::core::ffi::c_int)) as UINT,
                FALSE as BOOL,
            );
        }
        MSIMODIFY_UPDATE => {
            r = streams_modify_update(view, rec);
        }
        MSIMODIFY_DELETE => {
            r = STREAMS_delete_row(view, row.wrapping_sub(1 as UINT));
        }
        MSIMODIFY_VALIDATE_NEW
        | MSIMODIFY_INSERT_TEMPORARY
        | MSIMODIFY_REFRESH
        | MSIMODIFY_REPLACE
        | MSIMODIFY_MERGE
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

unsafe extern "C" fn STREAMS_delete(view: *mut tagMSIVIEW) -> UINT {
    let mut sv: *mut streams_view = view as *mut streams_view;
    WINE_TRACE!("(%p)\n", view);
    free(sv as *mut core::ffi::c_void);
    return ERROR_SUCCESS;
}

unsafe extern "C" fn open_stream(
    db: *mut MSIDATABASE,
    name: *const WCHAR,
    stream: *mut *mut IStream,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = IStorage_OpenStream(
        (*db).storage,
        name as LPCOLESTR,
        core::ptr::null_mut(),
        (STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD,
        0 as DWORD,
        stream,
    );
    if hr < 0 {
        let mut transform: *mut MSITRANSFORM = core::ptr::null_mut();

        // LIST_FOR_EACH_ENTRY(transform, &db->transforms, COMMENT_TOKEN_ECHO____, entry)
        transform = ((*db).transforms.next as *mut u8).sub(core::mem::offset_of!(
            MSITRANSFORM,
            entry
        )) as *mut MSITRANSFORM;
        while core::ptr::addr_of_mut!((*transform).entry)
            != core::ptr::addr_of_mut!((*db).transforms)
        {
            hr = IStorage_OpenStream(
                (*transform).stg,
                name as LPCOLESTR,
                core::ptr::null_mut(),
                (STGM_READ | STGM_SHARE_EXCLUSIVE) as DWORD,
                0 as DWORD,
                stream,
            );
            if hr >= 0 {
                break;
            }
            transform = ((*transform).entry.next as *mut u8).sub(core::mem::offset_of!(
                MSITRANSFORM,
                entry
            )) as *mut MSITRANSFORM;
        }
    }
    return hr;
}
unsafe extern "C" fn find_stream(db: *mut MSIDATABASE, name: *const WCHAR) -> *mut MSISTREAM {
    let mut r: UINT = 0;
    let mut id: UINT = 0;
    let mut i: UINT = 0;

    r = msi_string2id((*db).strings as *const _, name, -1, core::ptr::addr_of_mut!(id));
    if r != ERROR_SUCCESS {
        return core::ptr::null_mut();
    }

    i = 0;
    while i < (*db).num_streams {
        if (*(*db).streams.offset(i as isize)).str_index == id {
            return (*db).streams.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn append_stream(db: *mut MSIDATABASE, name: *const WCHAR, stream: *mut IStream) -> UINT {
    let mut i: UINT = (*db).num_streams;

    if streams_resize_table(db, (*db).num_streams + 1) == 0 {
        return ERROR_OUTOFMEMORY as UINT;
    }

    (*(*db).streams.add(i as usize)).str_index = msi_add_string(((*db).strings).cast(), name, -1, (FALSE) as BOOL) as UINT;
    (*(*db).streams.add(i as usize)).stream = stream;
    (*db).num_streams += 1;

    TRACE!("added %s\n", debugstr_w(name));

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn load_streams(db: *mut MSIDATABASE) -> UINT {
    let mut decoded: [WCHAR; (MAX_STREAM_NAME_LEN + 1) as _] = [0; (MAX_STREAM_NAME_LEN + 1) as _];
    let mut stgenum: *mut IEnumSTATSTG = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut count: ULONG = 0;
    let mut r: UINT = ERROR_SUCCESS as UINT;
    let mut stream: *mut IStream = core::ptr::null_mut();

    hr = IStorage_EnumElements(
        (*db).storage,
        0 as DWORD,
        core::ptr::null_mut(),
        0 as DWORD,
        core::ptr::addr_of_mut!(stgenum),
    );
    if hr < 0 as HRESULT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    loop {
        count = 0 as ULONG;
        hr = IEnumSTATSTG_Next(
            stgenum,
            1 as ULONG,
            core::ptr::addr_of_mut!(stat),
            core::ptr::addr_of_mut!(count),
        );
        if hr < 0 as HRESULT || count == 0 {
            break;
        }

        /* table streams are not in the _Streams table */
        if stat.type_ != STGTY_STREAM as DWORD
            || *stat.pwcsName == 0x4840 as WCHAR
        {
            CoTaskMemFree(stat.pwcsName as LPVOID);
            continue;
        }
        decode_streamname(
            stat.pwcsName as LPCWSTR,
            core::ptr::addr_of_mut!(decoded) as *mut WCHAR as LPWSTR,
        );
        if !find_stream(db, core::ptr::addr_of_mut!(decoded) as *mut WCHAR).is_null() {
            CoTaskMemFree(stat.pwcsName as LPVOID);
            continue;
        }

        hr = open_stream(
            db,
            stat.pwcsName as *const WCHAR,
            core::ptr::addr_of_mut!(stream),
        );
        CoTaskMemFree(stat.pwcsName as LPVOID);
        if hr < 0 as HRESULT {
            ERR!("unable to open stream %#lx\n", hr);
            r = ERROR_FUNCTION_FAILED as UINT;
            break;
        }

        r = append_stream(
            db,
            core::ptr::addr_of_mut!(decoded) as *mut WCHAR as *const WCHAR,
            stream,
        );
        if r != ERROR_SUCCESS as UINT {
            break;
        }
    }

    IEnumSTATSTG_Release(stgenum);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn msi_get_stream(mut db: *mut MSIDATABASE, mut name: *const WCHAR, mut ret: *mut *mut IStream) -> UINT {
    let mut stream: *mut MSISTREAM = core::ptr::null_mut::<MSISTREAM>();
    let mut encname: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut r: UINT = 0;

    stream = find_stream(db, name);
    if !stream.is_null() {
        let mut pos: LARGE_INTEGER = core::mem::zeroed();

        pos.QuadPart = 0 as LONGLONG;
        hr = IStream_Seek(
            (*stream).stream,
            pos,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if hr < 0 as HRESULT {
            return ERROR_FUNCTION_FAILED as UINT;
        }

        *ret = (*stream).stream;
        IStream_AddRef(*ret);
        return ERROR_SUCCESS as UINT;
    }

    encname = encode_streamname((FALSE) as BOOL, name);
    if encname.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    hr = open_stream(db, encname, ret);
    free(encname as *mut core::ffi::c_void);
    if hr < 0 as HRESULT {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = append_stream(db, name, *ret);
    if r != ERROR_SUCCESS as UINT {
        IStream_Release(*ret);
        return r;
    }

    IStream_AddRef(*ret);
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn STREAMS_CreateView(db: *mut MSIDATABASE, view: *mut *mut MSIVIEW) -> UINT {
    let mut sv: *mut streams_view = core::ptr::null_mut::<streams_view>();
    let mut r: UINT = 0;

    r = load_streams(db);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    sv = calloc((1 as size_t) as _, (core::mem::size_of::<streams_view>() as size_t) as _) as *mut streams_view;
    if sv.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    (*sv).view.ops = core::ptr::addr_of!(streams_ops);
    (*sv).num_cols = NUM_STREAMS_COLS as UINT;
    (*sv).db = db;

    *view = sv as *mut MSIVIEW;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn write_stream(dst: *mut IStream, src: *mut IStream) -> HRESULT {
    let mut hr: HRESULT;
    let mut buf: [core::ffi::c_char; 4096] = [0; 4096];
    let mut stat: STATSTG = core::mem::zeroed();
    let mut pos: LARGE_INTEGER = core::mem::zeroed();
    let mut count: ULONG = core::mem::zeroed();
    let mut size: UINT;

    hr = IStream_Stat(src, core::ptr::addr_of_mut!(stat), STATFLAG_NONAME as DWORD);
    if hr < 0 {
        return hr;
    }

    hr = IStream_SetSize(dst, stat.cbSize);
    if hr < 0 {
        return hr;
    }

    pos.QuadPart = 0;
    hr = IStream_Seek(
        dst,
        pos,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hr;
    }

    loop {
        size = min!(
            core::mem::size_of::<[core::ffi::c_char; 4096]>(),
            stat.cbSize.QuadPart as usize,
        ) as UINT;
        hr = IStream_Read(
            src,
            buf.as_mut_ptr() as *mut core::ffi::c_void,
            size as ULONG,
            core::ptr::addr_of_mut!(count),
        );
        if hr < 0 || count != size as ULONG {
            WARN!("failed to read stream: %#lx\n", hr);
            return E_INVALIDARG;
        }
        stat.cbSize.QuadPart = stat.cbSize.QuadPart.wrapping_sub(count as ULONGLONG);
        if count != 0 {
            size = count as UINT;
            hr = IStream_Write(
                dst,
                buf.as_mut_ptr() as *const core::ffi::c_void,
                size as ULONG,
                core::ptr::addr_of_mut!(count),
            );
            if hr < 0 || count != size as ULONG {
                WARN!("failed to write stream: %#lx\n", hr);
                return E_INVALIDARG;
            }
        }
        if stat.cbSize.QuadPart == 0 {
            break;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn msi_commit_streams(db: *mut MSIDATABASE) -> UINT {
    let mut i: UINT;
    let mut name: *const WCHAR;
    let mut encname: *mut WCHAR;
    let mut stream: *mut IStream;
    let mut hr: HRESULT;

    i = 0;
    while i < (*db).num_streams {
        'body: {
            name = msi_string_lookup((*db).strings as *const _, (*(*db).streams.offset(i as isize)).str_index, core::ptr::null_mut());
            if wcscmp(name, RUSTCONV_WSTR_C24F3C21003A.as_ptr()) == 0 {
                break 'body;
            }

            encname = encode_streamname((FALSE) as BOOL, name);
            if encname.is_null() {
                return ERROR_OUTOFMEMORY;
            }

            stream = core::ptr::null_mut();
            hr = IStorage_CreateStream(
                (*db).storage,
                encname as *const u16,
                STGM_WRITE | STGM_SHARE_EXCLUSIVE,
                0,
                0,
                core::ptr::addr_of_mut!(stream),
            );
            if hr >= 0 {
                hr = write_stream(stream, (*(*db).streams.offset(i as isize)).stream);
                if hr < 0 {
                    ERR!(
                        "failed to write stream %s (hr = %#lx)\n",
                        debugstr_w(encname),
                        hr
                    );
                    free(encname as *mut core::ffi::c_void);
                    IStream_Release(stream);
                    return ERROR_FUNCTION_FAILED;
                }
                hr = IStream_Commit(stream, 0);
                IStream_Release(stream);
                if hr < 0 {
                    ERR!(
                        "failed to commit stream %s (hr = %#lx)\n",
                        debugstr_w(encname),
                        hr
                    );
                    free(encname as *mut core::ffi::c_void);
                    return ERROR_FUNCTION_FAILED;
                }
            } else if hr != STG_E_FILEALREADYEXISTS {
                ERR!(
                    "failed to create stream %s (hr = %#lx)\n",
                    debugstr_w(encname),
                    hr
                );
                free(encname as *mut core::ffi::c_void);
                return ERROR_FUNCTION_FAILED;
            }
            free(encname as *mut core::ffi::c_void);
        }
        i = i.wrapping_add(1);
    }

    return ERROR_SUCCESS;
}
