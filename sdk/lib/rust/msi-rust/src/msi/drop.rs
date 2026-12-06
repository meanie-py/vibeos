use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut drop_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: None,
        fetch_stream: None,
        set_int: None,
        set_string: None,
        set_stream: None,
        set_row: None,
        insert_row: None,
        delete_row: None,
        execute: Some(
            DROP_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(DROP_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            DROP_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: None,
        modify: None,
        delete: Some(DROP_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msidb): debug-channel registration macro, handled by the DPRINT macros in the crate.

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct drop_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub table: *mut MSIVIEW,
    pub colinfo: *mut column_info,
    pub hold: INT,
}

unsafe extern "C" fn DROP_execute(mut view: *mut tagMSIVIEW, mut record: *mut MSIRECORD) -> UINT {
    let mut dv: *mut drop_view = view as *mut drop_view;
    let mut r: UINT = 0;
    TRACE!("%p %p\n", dv, record);
    if (*dv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = (*(*(*dv).table).ops)
        .execute
        .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW, record);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    return (*(*(*dv).table).ops)
        .drop
        .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW);
}

unsafe extern "C" fn DROP_close(view: *mut tagMSIVIEW) -> UINT {
    let dv: *mut drop_view = view as *mut drop_view;
    let _ = dv;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn DROP_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let dv: *mut drop_view = view as *mut drop_view;

    return ERROR_FUNCTION_FAILED;
}

unsafe extern "C" fn DROP_delete(view: *mut tagMSIVIEW) -> UINT {
    let mut dv: *mut drop_view = view as *mut drop_view;

    if !(*dv).table.is_null() {
        (*(*(*dv).table).ops)
            .delete
            .unwrap_unchecked()((*dv).table as *mut tagMSIVIEW);
    }

    free(dv as *mut core::ffi::c_void);

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn DROP_CreateView(
    mut db: *mut MSIDATABASE,
    mut view: *mut *mut MSIVIEW,
    mut name: LPCWSTR,
) -> UINT {
    let mut dv: *mut drop_view = core::ptr::null_mut::<drop_view>();
    let mut r: UINT = 0;
    WINE_TRACE!("%p %s\n", view, debugstr_w(name as *const WCHAR));
    dv = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<drop_view>() as size_t) as _,
    ) as *mut drop_view;
    if dv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = TABLE_CreateView(db, name, core::ptr::addr_of_mut!((*dv).table));
    if r != ERROR_SUCCESS as UINT {
        free(dv as *mut core::ffi::c_void);
        return r;
    }
    (*dv).view.ops = core::ptr::addr_of!(drop_ops);
    (*dv).db = db;
    *view = dv as *mut MSIVIEW;
    return ERROR_SUCCESS as UINT;
}
