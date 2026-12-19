use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut distinct_ops: MSIVIEWOPS =
    tagMSIVIEWOPS {
        fetch_int: Some(
            DISTINCT_fetch_int
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: None,
        set_int: None,
        set_string: None,
        set_stream: None,
        set_row: None,
        insert_row: None,
        delete_row: None,
        execute: Some(
            DISTINCT_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(DISTINCT_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            DISTINCT_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            DISTINCT_get_column_info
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
            DISTINCT_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(DISTINCT_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    };

// WINE_DEFAULT_DEBUG_CHANNEL(msidb): debug-channel macro, no Rust declaration emitted.

#[repr(C)]
pub struct distinct_set {
    pub val: u32,
    pub count: u32,
    pub row: u32,
    pub nextrow: *mut distinct_set,
    pub nextcol: *mut distinct_set,
}

#[repr(C)]
pub struct distinct_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub table: *mut MSIVIEW,
    pub row_count: u32,
    pub translation: *mut u32,
}

unsafe extern "C" fn distinct_insert(mut x: *mut *mut distinct_set, mut val: UINT, mut row: UINT) -> *mut *mut distinct_set {
    /* horrible O(n) find */
    while !(*x).is_null() {
        if (**x).val == val {
            (**x).count += 1;
            return x;
        }
        x = &raw mut (**x).nextrow;
    }

    /* nothing found, so add one */
    *x = malloc(core::mem::size_of::<distinct_set>() as size_t) as *mut distinct_set;
    if !(*x).is_null() {
        (**x).val = val;
        (**x).count = 1 as UINT;
        (**x).row = row;
        (**x).nextrow = core::ptr::null_mut::<distinct_set>();
        (**x).nextcol = core::ptr::null_mut::<distinct_set>();
    }
    return x;
}

unsafe extern "C" fn distinct_free(mut x: *mut distinct_set) {
    while !x.is_null() {
        let mut next: *mut distinct_set = (*x).nextrow;
        distinct_free((*x).nextcol);
        free(x as *mut core::ffi::c_void);
        x = next;
    }
}

unsafe extern "C" fn DISTINCT_fetch_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut dv: *mut distinct_view = view as *mut distinct_view;
    WINE_TRACE!("%p %d %d %p\n", dv, row, col, val);
    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if row >= (*dv).row_count {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    row = *(*dv).translation.offset(row as isize);
    return (*(*(*dv).table).ops)
        .fetch_int
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW, row, col, val
    );
}

unsafe extern "C" fn DISTINCT_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let dv: *mut distinct_view = view as *mut distinct_view;
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut r_count: UINT = 0;
    let mut c_count: UINT = 0;
    let mut rowset: *mut distinct_set = core::ptr::null_mut();

    TRACE!("%p %p\n", view, record);

    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = (*(*(*dv).table).ops)
        .execute
        .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW, record);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    r = (*(*(*dv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        core::ptr::addr_of_mut!(r_count),
        core::ptr::addr_of_mut!(c_count),
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    (*dv).translation = malloc(
        (r_count as usize).wrapping_mul(core::mem::size_of::<UINT>()),
    ) as *mut UINT;
    if (*dv).translation.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* build it */
    // A re-execute starts a fresh translation array: a stale row_count indexed past it
    // (Wine 04d87dcc, heap overflow).
    (*dv).row_count = 0;
    i = 0 as UINT;
    while i < r_count {
        let mut x: *mut *mut distinct_set = core::ptr::addr_of_mut!(rowset);

        j = 1 as UINT;
        while j <= c_count {
            let mut val: UINT = 0 as UINT;
            r = (*(*(*dv).table).ops)
                .fetch_int
                .unwrap_unchecked()(
                (*dv).table as *mut tagMSIVIEW,
                i,
                j,
                core::ptr::addr_of_mut!(val),
            );
            if r != ERROR_SUCCESS as UINT {
                ERR!("Failed to fetch int at %d %d\n", i, j);
                distinct_free(rowset);
                return r;
            }
            x = distinct_insert(x, val, i);
            if (*x).is_null() {
                ERR!("Failed to insert at %d %d\n", i, j);
                distinct_free(rowset);
                return ERROR_FUNCTION_FAILED as UINT;
            }
            if j != c_count {
                x = core::ptr::addr_of_mut!((**x).nextcol);
            }
            j = j.wrapping_add(1);
        }

        /* check if it was distinct and if so, include it */
        if (**x).row == i {
            TRACE!("Row %d -> %d\n", (*dv).row_count, i);
            let fresh15 = (*dv).row_count;
            (*dv).row_count = (*dv).row_count.wrapping_add(1);
            *(*dv).translation.add(fresh15 as usize) = i;
        }
        i = i.wrapping_add(1);
    }

    distinct_free(rowset);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn DISTINCT_close(view: *mut tagMSIVIEW) -> UINT {
    let dv: *mut distinct_view = view as *mut distinct_view;

    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    free((*dv).translation as *mut core::ffi::c_void);
    (*dv).translation = core::ptr::null_mut::<UINT>();
    (*dv).row_count = 0;

    return (*(*(*dv).table).ops)
        .close
        .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW);
}

unsafe extern "C" fn DISTINCT_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let dv: *mut distinct_view = view as *mut distinct_view;

    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if !rows.is_null() {
        if (*dv).translation.is_null() {
            return ERROR_FUNCTION_FAILED as UINT;
        }
        *rows = (*dv).row_count;
    }

    return (*(*(*dv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        cols,
    );
}

unsafe extern "C" fn DISTINCT_get_column_info(
    view: *mut tagMSIVIEW,
    n: UINT,
    name: *mut LPCWSTR,
    type_0: *mut UINT,
    temporary: *mut BOOL,
    table_name: *mut LPCWSTR,
) -> UINT {
    let dv: *mut distinct_view = view as *mut distinct_view;
    TRACE!(
        "%p %d %p %p %p %p\n",
        dv,
        n,
        name,
        type_0,
        temporary,
        table_name
    );
    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    return (*(*(*dv).table).ops)
        .get_column_info
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        n,
        name,
        type_0,
        temporary,
        table_name,
    );
}

unsafe extern "C" fn DISTINCT_modify(
    mut view: *mut tagMSIVIEW,
    mut eModifyMode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut dv: *mut distinct_view = view as *mut distinct_view;
    WINE_TRACE!("%p %d %p\n", dv, eModifyMode as ::core::ffi::c_int, rec);
    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*(*dv).table).ops)
        .modify
        .unwrap_unchecked()(
        (*dv).table as *mut tagMSIVIEW,
        eModifyMode,
        rec,
        row,
    );
}

unsafe extern "C" fn DISTINCT_delete(view: *mut tagMSIVIEW) -> UINT {
    let dv: *mut distinct_view = view as *mut distinct_view;

    if !(*dv).table.is_null() {
        ((*(*(*dv).table).ops).delete.unwrap_unchecked())((*dv).table as *mut tagMSIVIEW);
    }

    free((*dv).translation as *mut core::ffi::c_void);
    msiobj_release(core::ptr::addr_of_mut!((*(*dv).db).hdr));
    free(dv as *mut core::ffi::c_void);

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn DISTINCT_CreateView(db: *mut MSIDATABASE, view: *mut *mut MSIVIEW, table: *mut MSIVIEW) -> UINT {
    let mut dv: *mut distinct_view = core::ptr::null_mut();
    let mut count: UINT = 0;
    let mut r: UINT;

    r = ((*(*table).ops).get_dimensions.unwrap_unchecked())(
        table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(count),
    );
    if r != ERROR_SUCCESS {
        ERR!("can't get table dimensions\n");
        return r;
    }

    dv = calloc(1, (core::mem::size_of::<distinct_view>()) as _) as *mut distinct_view;
    if dv.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    /* fill the structure */
    (*dv).view.ops = core::ptr::addr_of!(distinct_ops);
    msiobj_addref(core::ptr::addr_of_mut!((*db).hdr));
    (*dv).db = db;
    (*dv).table = table;
    (*dv).translation = core::ptr::null_mut();
    (*dv).row_count = 0;
    *view = dv as *mut MSIVIEW;

    return ERROR_SUCCESS;
}
