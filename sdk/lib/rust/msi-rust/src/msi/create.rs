use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut create_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            CREATE_fetch_int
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
            CREATE_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(CREATE_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            CREATE_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            CREATE_get_column_info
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
            CREATE_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(CREATE_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

// WINE_DEFAULT_DEBUG_CHANNEL(msidb): debug-channel registration macro, no Rust declaration emitted.

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct create_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub name: LPCWSTR,
    pub bIsTemp: BOOL,
    pub hold: BOOL,
    pub col_info: *mut column_info,
}

unsafe extern "C" fn CREATE_fetch_int(view: *mut tagMSIVIEW, row: UINT, col: UINT, val: *mut UINT) -> UINT {
    let cv: *mut create_view = view as *mut create_view;
    let _ = (cv, row, col, val);

    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn CREATE_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let mut cv: *mut create_view = view as *mut create_view;
    let mut persist: BOOL = if (*cv).bIsTemp != 0 {
        MSICONDITION_FALSE as BOOL
    } else {
        MSICONDITION_TRUE as BOOL
    };
    TRACE!(
        "%p Table %s (%s)\n",
        cv,
        debugstr_w((*cv).name as *const WCHAR),
        if (*cv).bIsTemp != 0 { "temporary" } else { "permanent" }
    );
    if (*cv).bIsTemp != 0 && (*cv).hold == 0 {
        return ERROR_SUCCESS as UINT;
    }
    return msi_create_table(
        (*cv).db,
        (*cv).name,
        (*cv).col_info,
        persist as MSICONDITION,
        (*cv).hold,
    );
}

unsafe extern "C" fn CREATE_close(view: *mut tagMSIVIEW) -> UINT {
    let cv: *mut create_view = view as *mut create_view;
    let _ = cv;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn CREATE_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let cv: *mut create_view = view as *mut create_view;
    TRACE!("%p %p %p\n", cv, rows, cols);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn CREATE_get_column_info(
    view: *mut tagMSIVIEW,
    n: UINT,
    name: *mut LPCWSTR,
    type_0: *mut UINT,
    temporary: *mut BOOL,
    table_name: *mut LPCWSTR,
) -> UINT {
    let cv: *mut create_view = view as *mut create_view;
    WINE_TRACE!("%p %d %p %p %p %p\n", cv, n, name, type_0, temporary, table_name);
    return ERROR_FUNCTION_FAILED;
}

unsafe extern "C" fn CREATE_modify(view: *mut tagMSIVIEW, eModifyMode: MSIMODIFY, rec: *mut MSIRECORD, row: UINT) -> UINT {
    let cv: *mut create_view = view as *mut create_view;
    TRACE!("%p %d %p\n", cv, eModifyMode as i32, rec);
    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn CREATE_delete(view: *mut tagMSIVIEW) -> UINT {
    let cv: *mut create_view = view as *mut create_view;

    msiobj_release(core::ptr::addr_of_mut!((*(*cv).db).hdr));
    free(cv as *mut core::ffi::c_void);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn check_columns(col_info: *const column_info) -> UINT {
    let mut c1: *const column_info = core::ptr::null::<column_info>();
    let mut c2: *const column_info = core::ptr::null::<column_info>();

    /* check for two columns with the same name */
    c1 = col_info;
    while !c1.is_null() {
        c2 = (*c1).next;
        while !c2.is_null() {
            if wcscmp(
                (*c1).column as *const wchar_t,
                (*c2).column as *const wchar_t,
            ) == 0
            {
                return ERROR_BAD_QUERY_SYNTAX as UINT;
            }
            c2 = (*c2).next;
        }
        c1 = (*c1).next;
    }

    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn CREATE_CreateView(
    mut db: *mut MSIDATABASE,
    mut view: *mut *mut MSIVIEW,
    mut table: LPCWSTR,
    mut col_info: *mut column_info,
    mut hold: BOOL,
) -> UINT {
    let mut cv: *mut create_view = ::core::ptr::null_mut::<create_view>();
    let mut r: UINT = 0;
    let mut col: *mut column_info = ::core::ptr::null_mut::<column_info>();
    let mut temp: BOOL = (TRUE) as BOOL;
    let mut tempprim: BOOL = (FALSE) as BOOL;
    WINE_TRACE!("%p\n", cv);
    r = check_columns(col_info);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    cv = calloc((1 as size_t) as _, (::core::mem::size_of::<create_view>() as size_t) as _) as *mut create_view;
    if cv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    col = col_info;
    while !col.is_null() {
        if (*col).table.is_null() {
            (*col).table = table;
        }
        if (*col).type_ as ::core::ffi::c_int & (MSITYPE_TEMPORARY as i32) == 0 {
            temp = (FALSE) as BOOL;
        } else if (*col).type_ as ::core::ffi::c_int & (MSITYPE_KEY as i32) != 0 {
            tempprim = (TRUE) as BOOL;
        }
        col = (*col).next as *mut column_info;
    }
    if temp == 0 && tempprim != 0 {
        free(cv as *mut ::core::ffi::c_void);
        return ERROR_FUNCTION_FAILED as UINT;
    }
    (*cv).view.ops = &raw const create_ops;
    msiobj_addref(&raw mut (*db).hdr);
    (*cv).db = db;
    (*cv).name = table;
    (*cv).col_info = col_info;
    (*cv).bIsTemp = temp;
    (*cv).hold = hold;
    *view = cv as *mut MSIVIEW;
    return ERROR_SUCCESS as UINT;
}
