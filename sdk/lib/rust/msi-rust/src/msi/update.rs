use crate::msi::record::MSI_CreateRecord;
use crate::msi::record::MSI_RecordCopyField;
use crate::msi::record::MSI_RecordGetFieldCount;
use crate::msi::select::SELECT_CreateView;
use crate::msi::table::TABLE_CreateView;
use crate::msi::insert::msi_query_merge_record;
use crate::msi::select::msi_select_update;
use crate::msi::handle::msiobj_addref;
use crate::msi::handle::msiobj_release;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut update_ops: MSIVIEWOPS =
    tagMSIVIEWOPS {
        fetch_int: Some(
            UPDATE_fetch_int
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
            UPDATE_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(UPDATE_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            UPDATE_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            UPDATE_get_column_info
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
            UPDATE_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(UPDATE_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    };

// WINE_DEFAULT_DEBUG_CHANNEL(msidb)
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "msidb";

#[repr(C)]
pub struct update_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub wv: *mut MSIVIEW,
    pub vals: *mut column_info,
}

unsafe extern "C" fn UPDATE_fetch_int(view: *mut tagMSIVIEW, row: UINT, col: UINT, val: *mut UINT) -> UINT {
    let uv: *mut update_view = view as *mut update_view;
    TRACE!("%p %d %d %p\n", uv, row, col, val);
    return ERROR_FUNCTION_FAILED;
}

unsafe extern "C" fn UPDATE_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let uv: *mut update_view = view as *mut update_view;
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut col_count: UINT = 0;
    let mut row_count: UINT = 0;
    let mut values: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut where_0: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut wv: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    let mut cols_count: UINT = 0;
    let mut where_count: UINT = 0;
    let mut col: *mut column_info = (*uv).vals;

    WINE_TRACE!("%p %p\n", uv, record);

    /* extract the where markers from the record */
    if !record.is_null() {
        r = MSI_RecordGetFieldCount(record);

        i = 0;
        while !col.is_null() {
            i = i.wrapping_add(1);
            col = (*col).next as *mut column_info;
        }

        cols_count = i;
        // more SET columns than record fields: `r - i` underflowed (Wine 7b48b54c)
        if cols_count > r {
            return ERROR_FUNCTION_FAILED as UINT;
        }
        where_count = r.wrapping_sub(i);

        if where_count > 0 {
            where_0 = MSI_CreateRecord(where_count);

            if !where_0.is_null() {
                i = 1;
                while i <= where_count {
                    MSI_RecordCopyField(record, cols_count.wrapping_add(i), where_0, i);
                    i = i.wrapping_add(1);
                }
            }
        }
    }

    wv = (*uv).wv;
    'done: {
        if wv.is_null() {
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }

        r = (*(*wv).ops).execute.unwrap_unchecked()(
            wv as *mut tagMSIVIEW,
            where_0,
        );
        WINE_TRACE!("tv execute returned %x\n", r);
        if r != 0 {
            break 'done;
        }

        r = (*(*wv).ops).get_dimensions.unwrap_unchecked()(
            wv as *mut tagMSIVIEW,
            &raw mut row_count,
            &raw mut col_count,
        );
        if r != 0 {
            break 'done;
        }

        values = msi_query_merge_record(col_count, (*uv).vals, record);
        if values.is_null() {
            r = ERROR_FUNCTION_FAILED;
            break 'done;
        }

        i = 0;
        while i < row_count {
            r = msi_select_update(wv, values, i);
            if r != ERROR_SUCCESS {
                break;
            }
            i = i.wrapping_add(1);
        }
    }

    if !where_0.is_null() {
        msiobj_release(&raw mut (*where_0).hdr);
    }
    if !values.is_null() {
        msiobj_release(&raw mut (*values).hdr);
    }

    return r;
}

unsafe extern "C" fn UPDATE_close(view: *mut tagMSIVIEW) -> UINT {
    let mut uv: *mut update_view = view as *mut update_view;
    let mut wv: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    TRACE!("%p\n", uv);
    wv = (*uv).wv;
    if wv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*wv).ops).close.unwrap_unchecked()(wv as *mut tagMSIVIEW);
}

unsafe extern "C" fn UPDATE_get_dimensions(view: *mut MSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let mut uv: *mut update_view = view as *mut update_view;
    let mut wv: *mut MSIVIEW = core::ptr::null_mut();
    TRACE!("%p %p %p\n", uv, rows, cols);
    wv = (*uv).wv;
    if wv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*wv).ops)
        .get_dimensions
        .unwrap_unchecked()(wv as *mut MSIVIEW, rows, cols);
}

unsafe extern "C" fn UPDATE_get_column_info(view: *mut tagMSIVIEW, n: UINT, name: *mut LPCWSTR, type_0: *mut UINT, temporary: *mut BOOL, table_name: *mut LPCWSTR) -> UINT {
    let uv: *mut update_view = view as *mut update_view;
    let mut wv: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    TRACE!("%p %d %p %p %p %p\n", uv, n, name, type_0, temporary, table_name);
    wv = (*uv).wv;
    if wv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*wv).ops).get_column_info.unwrap_unchecked()(wv as *mut tagMSIVIEW, n, name, type_0, temporary, table_name);
}

unsafe extern "C" fn UPDATE_modify(view: *mut tagMSIVIEW, eModifyMode: MSIMODIFY, rec: *mut MSIRECORD, row: UINT) -> UINT {
    let mut uv: *mut update_view = view as *mut update_view;

    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn UPDATE_delete(view: *mut tagMSIVIEW) -> UINT {
    let uv: *mut update_view = view as *mut update_view;
    let mut wv: *mut MSIVIEW;

    wv = (*uv).wv;
    if !wv.is_null() {
        ((*(*wv).ops).delete.unwrap_unchecked())(wv as *mut tagMSIVIEW);
    }
    msiobj_release(core::ptr::addr_of_mut!((*(*uv).db).hdr));
    free(uv as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn UPDATE_CreateView(
    mut db: *mut MSIDATABASE,
    mut view: *mut *mut MSIVIEW,
    mut table: LPWSTR,
    mut columns: *mut column_info,
    mut expr: *mut expr,
) -> UINT {
    let mut uv: *mut update_view = ::core::ptr::null_mut::<update_view>();
    let mut r: UINT = 0;
    let mut sv: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    let mut wv: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p\n", uv);
    if !expr.is_null() {
        r = WHERE_CreateView(db, &raw mut wv, table, expr);
    } else {
        r = TABLE_CreateView(db, table as LPCWSTR, &raw mut wv);
    }
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    r = SELECT_CreateView(db, &raw mut sv, wv, columns);
    if r != ERROR_SUCCESS as UINT {
        (*(*wv).ops).delete.unwrap_unchecked()(wv as *mut tagMSIVIEW);
        return r;
    }
    uv = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<update_view>() as size_t) as _,
    ) as *mut update_view;
    if uv.is_null() {
        (*(*wv).ops).delete.unwrap_unchecked()(wv as *mut tagMSIVIEW);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    (*uv).view.ops = &raw const update_ops;
    msiobj_addref(&raw mut (*db).hdr);
    (*uv).db = db;
    (*uv).vals = columns;
    (*uv).wv = sv;
    *view = uv as *mut MSIVIEW;
    return ERROR_SUCCESS as UINT;
}
