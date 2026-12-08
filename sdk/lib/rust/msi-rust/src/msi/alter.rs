use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut alter_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            ALTER_fetch_int as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            ALTER_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: None,
        set_string: None,
        set_stream: None,
        set_row: None,
        insert_row: None,
        delete_row: None,
        execute: Some(
            ALTER_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(ALTER_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            ALTER_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            ALTER_get_column_info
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
            ALTER_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(ALTER_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msidb);  -- debug channel declaration, handled by the crate's DPRINT macros

#[repr(C)]
pub struct alter_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub table: *mut MSIVIEW,
    pub colinfo: *mut column_info,
    pub hold: INT,
}

unsafe extern "C" fn ALTER_fetch_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut av: *mut alter_view = view as *mut alter_view;
    WINE_TRACE!("%p %d %d %p\n", av, row, col, val);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn ALTER_fetch_stream(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut stm: *mut *mut IStream,
) -> UINT {
    let mut av: *mut alter_view = view as *mut alter_view;
    WINE_TRACE!("%p %d %d %p\n", av, row, col, stm);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn ALTER_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let av: *mut alter_view = view as *mut alter_view;
    let mut ref_0: UINT = 0;
    if !(*av).colinfo.is_null() {
        return (*(*(*av).table).ops)
            .add_column
            .unwrap_unchecked()(
            (*av).table as *mut tagMSIVIEW,
            (*(*av).colinfo).column,
            (*(*av).colinfo).type_,
            ((*av).hold == 1) as ::core::ffi::c_int,
        );
    }
    if (*av).hold == 1 {
        (*(*(*av).table).ops)
            .add_ref
            .unwrap_unchecked()((*av).table as *mut tagMSIVIEW);
    } else if (*av).hold == -1 {
        ref_0 = (*(*(*av).table).ops)
            .release
            .unwrap_unchecked()((*av).table as *mut tagMSIVIEW);
        if ref_0 == 0 {
            (*av).table = ::core::ptr::null_mut::<MSIVIEW>();
        }
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn ALTER_close(view: *mut tagMSIVIEW) -> UINT {
    let av: *mut alter_view = view as *mut alter_view;
    let _ = av;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn ALTER_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let mut av: *mut alter_view = view as *mut alter_view;
    TRACE!("%p %p %p\n", av, rows, cols);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn ALTER_get_column_info(view: *mut tagMSIVIEW, n: UINT, name: *mut LPCWSTR, type_: *mut UINT, temporary: *mut BOOL, table_name: *mut LPCWSTR) -> UINT {
    let av: *mut alter_view = view as *mut alter_view;

    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn ALTER_modify(
    mut view: *mut tagMSIVIEW,
    mut eModifyMode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut av: *mut alter_view = view as *mut alter_view;
    WINE_TRACE!("%p %d %p\n", av, eModifyMode as ::core::ffi::c_int, rec);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn ALTER_delete(view: *mut tagMSIVIEW) -> UINT {
    let av: *mut alter_view = view as *mut alter_view;

    if !(*av).table.is_null() {
        ((*(*(*av).table).ops).delete.unwrap_unchecked())((*av).table as *mut tagMSIVIEW);
    }
    free(av as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn ALTER_CreateView(
    mut db: *mut MSIDATABASE,
    mut view: *mut *mut MSIVIEW,
    mut name: LPCWSTR,
    mut colinfo: *mut column_info,
    mut hold: ::core::ffi::c_int,
) -> UINT {
    let mut av: *mut alter_view = ::core::ptr::null_mut::<alter_view>();
    let mut r: UINT = 0;
    av = calloc((1 as size_t) as _, (::core::mem::size_of::<alter_view>() as size_t) as _) as *mut alter_view;
    if av.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = TABLE_CreateView(db, name, core::ptr::addr_of_mut!((*av).table));
    if r != ERROR_SUCCESS as UINT {
        free(av as *mut ::core::ffi::c_void);
        return r;
    }
    if !colinfo.is_null() {
        (*colinfo).table = name;
    }
    (*av).view.ops = core::ptr::addr_of!(alter_ops);
    (*av).db = db;
    (*av).hold = hold as INT;
    (*av).colinfo = colinfo;
    *view = core::ptr::addr_of_mut!((*av).view);
    return ERROR_SUCCESS as UINT;
}
