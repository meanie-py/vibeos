use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut delete_ops: MSIVIEWOPS =
    tagMSIVIEWOPS {
        fetch_int: Some(
            DELETE_fetch_int
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            DELETE_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: None,
        set_string: None,
        set_stream: None,
        set_row: None,
        insert_row: None,
        delete_row: None,
        execute: Some(
            DELETE_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(DELETE_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            DELETE_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            DELETE_get_column_info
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
            DELETE_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(DELETE_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    };

// WINE_DEFAULT_DEBUG_CHANNEL(msidb): debug channel declaration, no Rust equivalent emitted.
#[allow(non_camel_case_types)]
#[repr(C)]
pub struct delete_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub table: *mut MSIVIEW,
}

unsafe extern "C" fn DELETE_fetch_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut dv: *mut delete_view = view as *mut delete_view;
    WINE_TRACE!("%p %d %d %p\n", dv, row, col, val);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn DELETE_fetch_stream(view: *mut tagMSIVIEW, row: UINT, col: UINT, stm: *mut *mut IStream) -> UINT {
    let dv: *mut delete_view = view as *mut delete_view;

    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn DELETE_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let mut dv: *mut delete_view = view as *mut delete_view;
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut rows: UINT = 0;
    let mut cols: UINT = 0;
    WINE_TRACE!("%p %p\n", dv, record);
    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    r = (*(*(*dv).table).ops)
        .execute
        .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW, record);
    if r != ERROR_SUCCESS {
        return r;
    }
    r = (*(*(*dv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        core::ptr::addr_of_mut!(rows),
        core::ptr::addr_of_mut!(cols),
    );
    if r != ERROR_SUCCESS {
        return r;
    }
    WINE_TRACE!("deleting %d rows\n", rows);
    i = 0;
    while i < rows {
        (*(*(*dv).table).ops)
            .delete_row
            // every delete shifts the rest up: delete row 0 `rows` times, not rows 0..rows,
            // which skipped every other row and indexed past the end (Wine b393e597)
            .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW, 0);
        i = i.wrapping_add(1);
    }
    return ERROR_SUCCESS;
}

unsafe extern "C" fn DELETE_close(view: *mut tagMSIVIEW) -> UINT {
    let dv: *mut delete_view = view as *mut delete_view;

    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    return (*(*(*dv).table).ops)
        .close
        .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW);
}

unsafe extern "C" fn DELETE_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let mut dv: *mut delete_view = view as *mut delete_view;
    WINE_TRACE!("%p %p %p\n", dv, rows, cols);
    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    *rows = 0 as UINT;
    return (*(*(*dv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        cols,
    );
}

unsafe extern "C" fn DELETE_get_column_info(
    view: *mut tagMSIVIEW,
    n: UINT,
    name: *mut LPCWSTR,
    type_: *mut UINT,
    temporary: *mut BOOL,
    table_name: *mut LPCWSTR,
) -> UINT {
    let dv: *mut delete_view = view as *mut delete_view;

    TRACE!(
        "%p %d %p %p %p %p\n",
        dv,
        n,
        name,
        type_,
        temporary,
        table_name
    );

    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    return (*(*(*dv).table).ops)
        .get_column_info
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        n,
        name,
        type_,
        temporary,
        table_name,
    );
}

unsafe extern "C" fn DELETE_modify(
    mut view: *mut tagMSIVIEW,
    mut eModifyMode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut dv: *mut delete_view = view as *mut delete_view;
    WINE_TRACE!("%p %d %p\n", dv, eModifyMode as ::core::ffi::c_int, rec);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn DELETE_delete(view: *mut tagMSIVIEW) -> UINT {
    let dv: *mut delete_view = view as *mut delete_view;

    if !(*dv).table.is_null() {
        (*(*(*dv).table).ops)
            .delete
            .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW);
    }

    free(dv as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn DELETE_CreateView(db: *mut MSIDATABASE, view: *mut *mut MSIVIEW, table: *mut MSIVIEW) -> UINT {
    let mut dv: *mut delete_view = core::ptr::null_mut();

    dv = calloc((1 as usize) as _, (core::mem::size_of::<delete_view>() as usize) as _) as *mut delete_view;
    if dv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* fill the structure */
    (*dv).view.ops = &raw const delete_ops;
    (*dv).db = db;
    (*dv).table = table;

    *view = &raw mut (*dv).view;

    return ERROR_SUCCESS as UINT;
}
