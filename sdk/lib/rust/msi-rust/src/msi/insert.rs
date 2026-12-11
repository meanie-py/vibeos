use crate::msi::handle::msiobj_addref;
use crate::msi::handle::msiobj_release;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut insert_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            INSERT_fetch_int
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
            INSERT_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(INSERT_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            INSERT_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            INSERT_get_column_info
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
            INSERT_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(INSERT_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msidb)

#[repr(C)]
pub struct insert_view {
    pub view: MSIVIEW,
    pub table: *mut MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub bIsTemp: BOOL,
    pub sv: *mut MSIVIEW,
    pub vals: *mut column_info,
}

unsafe extern "C" fn INSERT_fetch_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut iv: *mut insert_view = view as *mut insert_view;
    WINE_TRACE!("%p %d %d %p\n", iv, row, col, val);
    return ERROR_FUNCTION_FAILED as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_query_merge_record(fields: UINT, mut vl: *const column_info, rec: *mut MSIRECORD) -> *mut MSIRECORD {
    let mut merged: *mut MSIRECORD = core::ptr::null_mut();
    let mut wildcard_count: DWORD = 1;
    let mut i: DWORD;

    merged = MSI_CreateRecord(fields);
    i = 1;
    'err: {
        while i <= fields as DWORD {
            if vl.is_null() {
                break 'err;
            }
            let ty = (*(*vl).val).type_;
            if ty == (EXPR_SVAL as i32) {
                TRACE!(
                    "field %lu -> %s\n",
                    i,
                    debugstr_w((*(*vl).val).u.sval as *const WCHAR)
                );
                MSI_RecordSetStringW(merged, i as UINT, (*(*vl).val).u.sval);
            } else if ty == (EXPR_IVAL as i32) {
                MSI_RecordSetInteger(merged, i as UINT, (*(*vl).val).u.ival as core::ffi::c_int);
            } else if ty == (EXPR_WILDCARD as i32) {
                if rec.is_null() {
                    break 'err;
                }
                MSI_RecordCopyField(rec, wildcard_count as UINT, merged, i as UINT);
                wildcard_count = wildcard_count.wrapping_add(1);
            } else {
                ERR!("Unknown expression type %d\n", (*(*vl).val).type_);
            }
            vl = (*vl).next;
            i = i.wrapping_add(1);
        }

        return merged;
    }
    msiobj_release(&raw mut (*merged).hdr);
    return core::ptr::null_mut();
}

unsafe extern "C" fn columns_in_order(iv: *mut insert_view, col_count: UINT) -> BOOL {
    let mut a: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut b: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut i: UINT = 1;
    i = 1;
    while i <= col_count {
        (*(*(*iv).sv).ops)
            .get_column_info
            .unwrap_unchecked()(
            (*iv).sv as *mut tagMSIVIEW,
            i,
            core::ptr::addr_of_mut!(a),
            core::ptr::null_mut::<UINT>(),
            core::ptr::null_mut::<BOOL>(),
            core::ptr::null_mut::<LPCWSTR>(),
        );
        (*(*(*iv).table).ops)
            .get_column_info
            .unwrap_unchecked()(
            (*iv).table as *mut tagMSIVIEW,
            i,
            core::ptr::addr_of_mut!(b),
            core::ptr::null_mut::<UINT>(),
            core::ptr::null_mut::<BOOL>(),
            core::ptr::null_mut::<LPCWSTR>(),
        );
        if wcscmp(a as *const wchar_t, b as *const wchar_t) != 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn arrange_record(iv: *mut insert_view, values: *mut *mut MSIRECORD) -> UINT {
    let mut padded: *mut MSIRECORD = core::ptr::null_mut();
    let mut col_count: UINT = 0;
    let mut val_count: UINT = 0;
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut colidx: UINT = 0;
    let mut a: LPCWSTR = core::ptr::null();
    let mut b: LPCWSTR = core::ptr::null();

    r = (*(*(*iv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*iv).table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(col_count),
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    val_count = MSI_RecordGetFieldCount(*values);

    /* check to see if the columns are arranged already
     * to avoid unnecessary copying
     */
    if col_count == val_count && columns_in_order(iv, col_count) != 0 {
        return ERROR_SUCCESS;
    }

    padded = MSI_CreateRecord(col_count);
    if padded.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    let goto_err: bool = 'scan: {
        colidx = 1;
        while colidx <= val_count {
            r = (*(*(*iv).sv).ops)
                .get_column_info
                .unwrap_unchecked()(
                (*iv).sv as *mut tagMSIVIEW,
                colidx,
                core::ptr::addr_of_mut!(a),
                core::ptr::null_mut::<UINT>(),
                core::ptr::null_mut::<BOOL>(),
                core::ptr::null_mut::<LPCWSTR>(),
            );
            if r != ERROR_SUCCESS {
                break 'scan true;
            }

            i = 1;
            while i <= col_count {
                r = (*(*(*iv).table).ops)
                    .get_column_info
                    .unwrap_unchecked()(
                    (*iv).table as *mut tagMSIVIEW,
                    i,
                    core::ptr::addr_of_mut!(b),
                    core::ptr::null_mut::<UINT>(),
                    core::ptr::null_mut::<BOOL>(),
                    core::ptr::null_mut::<LPCWSTR>(),
                );
                if r != ERROR_SUCCESS {
                    break 'scan true;
                }

                if wcscmp(a, b) != 0 { // nolint: cmp-polarity-vs-c (the C's `if (!wcscmp) {copy; break}` with the for-step moved into this arm)
                    i = i.wrapping_add(1);
                } else {
                    MSI_RecordCopyField(*values, colidx, padded, i);
                    break;
                }
            }
            colidx = colidx.wrapping_add(1);
        }
        false
    };

    if goto_err {
        // err:
        msiobj_release(core::ptr::addr_of_mut!((*padded).hdr));
        return r;
    }

    msiobj_release(core::ptr::addr_of_mut!((**values).hdr));
    *values = padded;
    return ERROR_SUCCESS;
}

unsafe extern "C" fn row_has_null_primary_keys(
    mut iv: *mut insert_view,
    mut row: *mut MSIRECORD,
) -> BOOL {
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut col_count: UINT = 0;
    let mut type_0: UINT = 0;
    r = (*(*(*iv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*iv).table as *mut tagMSIVIEW,
        ::core::ptr::null_mut::<UINT>(),
        &raw mut col_count,
    );
    if r != ERROR_SUCCESS {
        return (FALSE) as BOOL;
    }
    i = 1;
    while i <= col_count {
        r = (*(*(*iv).table).ops)
            .get_column_info
            .unwrap_unchecked()(
            (*iv).table as *mut tagMSIVIEW,
            i,
            ::core::ptr::null_mut::<LPCWSTR>(),
            &raw mut type_0,
            ::core::ptr::null_mut::<BOOL>(),
            ::core::ptr::null_mut::<LPCWSTR>(),
        );
        if r != ERROR_SUCCESS {
            return (FALSE) as BOOL;
        }
        if (type_0 & MSITYPE_KEY) != 0 {
            if MSI_RecordIsNull(row, i) != 0 {
                return (TRUE) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn INSERT_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let iv: *mut insert_view = view as *mut insert_view;
    let mut r: UINT = 0;
    let mut row: UINT = -(1 as ::core::ffi::c_int) as UINT;
    let mut col_count: UINT = 0 as UINT;
    let mut sv: *mut MSIVIEW;
    let mut values: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();

    sv = (*iv).sv;
    if sv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = (*(*sv).ops).execute.unwrap_unchecked()(
        sv as *mut tagMSIVIEW,
        core::ptr::null_mut(),
    );
    if r != 0 {
        return r;
    }

    r = (*(*sv).ops).get_dimensions.unwrap_unchecked()(
        sv as *mut tagMSIVIEW,
        ::core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(col_count),
    );

    'err: {
        if r != 0 {
            break 'err;
        }

        /*
         * Merge the wildcard values into the list of values provided
         * in the query, and create a record containing both.
         */
        values = msi_query_merge_record(col_count, (*iv).vals, record);
        if values.is_null() {
            break 'err;
        }

        r = arrange_record(iv, core::ptr::addr_of_mut!(values));
        if r != ERROR_SUCCESS as UINT {
            break 'err;
        }

        /* rows with NULL primary keys are inserted at the beginning of the table */
        if row_has_null_primary_keys(iv, values) != 0 {
            row = 0 as UINT;
        }

        r = (*(*(*iv).table).ops).insert_row.unwrap_unchecked()(
            (*iv).table as *mut tagMSIVIEW,
            values,
            row,
            (*iv).bIsTemp,
        );
    }

    if !values.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*values).hdr));
    }

    return r;
}

unsafe extern "C" fn INSERT_close(mut view: *mut tagMSIVIEW) -> UINT {
    let mut iv: *mut insert_view = view as *mut insert_view;
    let mut sv: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p\n", iv);
    sv = (*iv).sv;
    if sv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*sv).ops).close.unwrap_unchecked()(sv as *mut tagMSIVIEW);
}

unsafe extern "C" fn INSERT_get_dimensions(
    view: *mut tagMSIVIEW,
    rows: *mut UINT,
    cols: *mut UINT,
) -> UINT {
    let mut iv: *mut insert_view = view as *mut insert_view;
    let mut sv: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p %p %p\n", iv, rows, cols);
    sv = (*iv).sv;
    if sv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*sv).ops)
        .get_dimensions
        .unwrap_unchecked()(sv as *mut tagMSIVIEW, rows, cols);
}

unsafe extern "C" fn INSERT_get_column_info(
    mut view: *mut tagMSIVIEW,
    mut n: UINT,
    mut name: *mut LPCWSTR,
    mut type_0: *mut UINT,
    mut temporary: *mut BOOL,
    mut table_name: *mut LPCWSTR,
) -> UINT {
    let mut iv: *mut insert_view = view as *mut insert_view;
    let mut sv: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p %d %p %p %p %p\n", iv, n, name, type_0, temporary, table_name);
    sv = (*iv).sv;
    if sv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*sv).ops)
        .get_column_info
        .unwrap_unchecked()(
        sv as *mut tagMSIVIEW,
        n,
        name,
        type_0,
        temporary,
        table_name,
    );
}

unsafe extern "C" fn INSERT_modify(
    view: *mut tagMSIVIEW,
    eModifyMode: MSIMODIFY,
    rec: *mut MSIRECORD,
    row: UINT,
) -> UINT {
    let mut iv: *mut insert_view = view as *mut insert_view;
    WINE_TRACE!("%p %d %p\n", iv, eModifyMode as i32, rec);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn INSERT_delete(view: *mut tagMSIVIEW) -> UINT {
    let iv: *mut insert_view = view as *mut insert_view;
    let mut sv: *mut MSIVIEW = core::ptr::null_mut();

    sv = (*iv).sv;
    if !sv.is_null() {
        (*(*sv).ops).delete.unwrap_unchecked()(sv as *mut tagMSIVIEW);
    }
    msiobj_release(core::ptr::addr_of_mut!((*(*iv).db).hdr));
    free(iv as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn count_column_info(mut ci: *const column_info) -> UINT {
    let mut n: UINT = 0;
    while !ci.is_null() {
        n = n.wrapping_add(1);
        ci = (*ci).next;
    }
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn INSERT_CreateView(
    mut db: *mut MSIDATABASE,
    mut view: *mut *mut MSIVIEW,
    mut table: LPCWSTR,
    mut columns: *mut column_info,
    mut values: *mut column_info,
    mut temp: BOOL,
) -> UINT {
    let mut iv: *mut insert_view = ::core::ptr::null_mut::<insert_view>();
    let mut r: UINT = 0;
    let mut tv: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    let mut sv: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p\n", iv);
    /* there should be one value for each column */
    if count_column_info(columns) != count_column_info(values) {
        return ERROR_BAD_QUERY_SYNTAX as UINT;
    }
    r = TABLE_CreateView(db, table, &raw mut tv);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    r = SELECT_CreateView(db, &raw mut sv, tv, columns);
    if r != ERROR_SUCCESS as UINT {
        if !tv.is_null() {
            (*(*tv).ops).delete.unwrap_unchecked()(tv as *mut tagMSIVIEW);
        }
        return r;
    }
    iv = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<insert_view>() as size_t) as _,
    ) as *mut insert_view;
    if iv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    /* fill the structure */
    (*iv).view.ops = &raw const insert_ops;
    msiobj_addref(&raw mut (*db).hdr);
    (*iv).table = tv;
    (*iv).db = db;
    (*iv).vals = values;
    (*iv).bIsTemp = temp;
    (*iv).sv = sv;
    *view = iv as *mut MSIVIEW;
    return ERROR_SUCCESS as UINT;
}
