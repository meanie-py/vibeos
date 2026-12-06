use crate::msi::record::MSI_CreateRecord;
use crate::msi::record::MSI_RecordCopyField;
use crate::msi::record::MSI_RecordGetIStream;
use crate::msi::record::MSI_RecordGetInteger;
use crate::msi::msiquery::VIEW_find_column;
use crate::msi::record::msi_record_get_string;
use crate::msi::msiquery::msi_view_refresh_row;
use crate::msi::handle::msiobj_release;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut select_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            SELECT_fetch_int
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            SELECT_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: None,
        set_string: None,
        set_stream: None,
        set_row: Some(
            SELECT_set_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, *mut MSIRECORD, UINT) -> UINT,
        ),
        insert_row: Some(
            SELECT_insert_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD, UINT, BOOL) -> UINT,
        ),
        delete_row: None,
        execute: Some(
            SELECT_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(SELECT_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            SELECT_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            SELECT_get_column_info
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
            SELECT_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(SELECT_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: None,
        drop: None,
    }
};

#[repr(C)]
pub struct select_view {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub table: *mut MSIVIEW,
    pub num_cols: UINT,
    pub max_cols: UINT,
    pub cols: [UINT; 1],
}

unsafe extern "C" fn translate_record(sv: *mut select_view, in_0: *mut MSIRECORD, out: *mut *mut MSIRECORD) -> UINT {
    let mut r: UINT = 0;
    let mut col_count: UINT = 0;
    let mut i: UINT = 0;
    let mut object: *mut MSIRECORD = core::ptr::null_mut();
    r = ((*(*(*sv).table).ops).get_dimensions.unwrap_unchecked())(
        (*sv).table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(col_count),
    );
    if r != 0 {
        return r;
    }
    object = MSI_CreateRecord(col_count);
    if object.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }
    i = 0 as UINT;
    while i < (*sv).num_cols {
        r = MSI_RecordCopyField(
            in_0,
            i.wrapping_add(1 as UINT),
            object,
            *(core::ptr::addr_of_mut!((*sv).cols) as *mut UINT).offset(i as isize),
        );
        if r != 0 {
            msiobj_release(core::ptr::addr_of_mut!((*object).hdr));
            return r;
        }
        i = i.wrapping_add(1);
    }
    *out = object;
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn SELECT_fetch_int(
    view: *mut tagMSIVIEW,
    row: UINT,
    mut col: UINT,
    val: *mut UINT,
) -> UINT {
    let sv: *mut select_view = view as *mut select_view;
    WINE_TRACE!("%p %d %d %p\n", sv, row, col, val);
    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if col == 0 || col > (*sv).num_cols {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    col = *(&raw mut (*sv).cols as *mut UINT).offset(col.wrapping_sub(1 as UINT) as isize);
    if col == 0 {
        *val = 0 as UINT;
        return ERROR_SUCCESS as UINT;
    }
    return (*(*(*sv).table).ops)
        .fetch_int
        .unwrap_unchecked()(
        (*sv).table as *mut tagMSIVIEW, row, col, val
    );
}

unsafe extern "C" fn SELECT_fetch_stream(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut stm: *mut *mut IStream,
) -> UINT {
    let mut sv: *mut select_view = view as *mut select_view;

    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if col == 0 || col > (*sv).num_cols {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    col = *(core::ptr::addr_of_mut!((*sv).cols) as *mut UINT).offset(col.wrapping_sub(1 as UINT) as isize);
    if col == 0 {
        *stm = core::ptr::null_mut::<IStream>();
        return ERROR_SUCCESS as UINT;
    }
    return (*(*(*sv).table).ops)
        .fetch_stream
        .unwrap_unchecked()(
        (*sv).table as *mut tagMSIVIEW, row, col, stm
    );
}

unsafe extern "C" fn SELECT_set_row(view: *mut tagMSIVIEW, row: UINT, rec: *mut MSIRECORD, mask: UINT) -> UINT {
    let mut sv: *mut select_view = view as *mut select_view;
    let mut i: UINT = 0;
    let mut expanded_mask: UINT = 0;
    let mut r: UINT = ERROR_SUCCESS;
    let mut col_count: UINT = 0;
    let mut expanded: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    if mask >= (1 << (*sv).num_cols) {
        return ERROR_INVALID_PARAMETER;
    }
    r = ((*(*(*sv).table).ops).get_dimensions.unwrap_unchecked())(
        (*sv).table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(col_count),
    );
    if r != 0 {
        return r;
    }
    expanded = MSI_CreateRecord(col_count);
    if expanded.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    i = 0;
    while i < (*sv).num_cols {
        let col: UINT = *(core::ptr::addr_of_mut!((*sv).cols) as *mut UINT).offset(i as isize);
        r = MSI_RecordCopyField(rec, i.wrapping_add(1), expanded, col);
        if r != ERROR_SUCCESS {
            break;
        }
        let col2: UINT = *(core::ptr::addr_of_mut!((*sv).cols) as *mut UINT).offset(i as isize);
        expanded_mask |= 1 << (col2.wrapping_sub(1));
        i = i.wrapping_add(1);
    }
    if r == ERROR_SUCCESS {
        r = ((*(*(*sv).table).ops).set_row.unwrap_unchecked())(
            (*sv).table as *mut tagMSIVIEW,
            row,
            expanded,
            expanded_mask,
        );
    }
    msiobj_release(core::ptr::addr_of_mut!((*expanded).hdr));
    return r;
}

unsafe extern "C" fn SELECT_insert_row(
    view: *mut tagMSIVIEW,
    record: *mut MSIRECORD,
    row: UINT,
    temporary: BOOL,
) -> UINT {
    let sv: *mut select_view = view as *mut select_view;
    let mut table_cols: UINT = 0;
    let mut r: UINT = 0;
    let mut outrec: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = (*(*(*sv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*sv).table as *mut tagMSIVIEW,
        ::core::ptr::null_mut::<UINT>(),
        &raw mut table_cols,
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    r = translate_record(sv, record, &raw mut outrec);
    if r != 0 {
        return r;
    }
    r = (*(*(*sv).table).ops)
        .insert_row
        .unwrap_unchecked()(
        (*sv).table as *mut tagMSIVIEW,
        outrec,
        row,
        temporary,
    );
    msiobj_release(&raw mut (*outrec).hdr);
    return r;
}

unsafe extern "C" fn SELECT_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let sv: *mut select_view = view as *mut select_view;

    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    return (*(*(*sv).table).ops)
        .execute
        .unwrap_unchecked()((*sv).table as *mut tagMSIVIEW, record);
}

unsafe extern "C" fn SELECT_close(view: *mut tagMSIVIEW) -> UINT {
    let sv: *mut select_view = view as *mut select_view;

    TRACE!("%p\n", sv);

    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    return (*(*(*sv).table).ops)
        .close
        .unwrap_unchecked()((*sv).table as *mut tagMSIVIEW);
}

unsafe extern "C" fn SELECT_get_dimensions(view: *mut tagMSIVIEW, rows: *mut UINT, cols: *mut UINT) -> UINT {
    let mut sv: *mut select_view = view as *mut select_view;
    TRACE!("%p %p %p\n", sv, rows, cols);
    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    if !cols.is_null() {
        *cols = (*sv).num_cols;
    }
    return (*(*(*sv).table).ops)
        .get_dimensions
        .unwrap_unchecked()(
        (*sv).table as *mut tagMSIVIEW,
        rows,
        ::core::ptr::null_mut::<UINT>(),
    );
}

unsafe extern "C" fn SELECT_get_column_info(
    view: *mut tagMSIVIEW,
    mut n: UINT,
    name: *mut LPCWSTR,
    type_: *mut UINT,
    temporary: *mut BOOL,
    table_name: *mut LPCWSTR,
) -> UINT {
    let sv: *mut select_view = view as *mut select_view;

    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    if n == 0 || n > (*sv).num_cols {
        return ERROR_FUNCTION_FAILED;
    }

    n = *(&raw mut (*sv).cols as *mut UINT).offset(n.wrapping_sub(1) as isize);
    if n == 0 {
        if !name.is_null() {
            *name = RUSTCONV_WSTR_96A296D224F2.as_ptr();
        }
        if !type_.is_null() {
            *type_ = MSITYPE_UNKNOWN | MSITYPE_VALID;
        }
        if !temporary.is_null() {
            *temporary = (FALSE as i32);
        }
        if !table_name.is_null() {
            *table_name = RUSTCONV_WSTR_96A296D224F2.as_ptr();
        }
        return ERROR_SUCCESS;
    }

    return (*(*(*sv).table).ops)
        .get_column_info
        .unwrap_unchecked()(
        (*sv).table as *mut tagMSIVIEW,
        n,
        name,
        type_,
        temporary,
        table_name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn msi_select_update(view: *mut MSIVIEW, rec: *mut MSIRECORD, row: UINT) -> UINT {
    let mut sv: *mut select_view = view as *mut select_view;
    let mut r: UINT = 0;
    let mut i: UINT = 0;
    let mut col: UINT = 0;
    let mut type_0: UINT = 0;
    let mut val: UINT = 0;
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    let mut str: LPCWSTR = core::ptr::null::<WCHAR>();

    i = 0 as UINT;
    while i < (*sv).num_cols {
        col = *(core::ptr::addr_of_mut!((*sv).cols) as *mut UINT).offset(i as isize);

        r = SELECT_get_column_info(
            view as *mut tagMSIVIEW,
            i.wrapping_add(1 as UINT),
            core::ptr::null_mut::<LPCWSTR>(),
            core::ptr::addr_of_mut!(type_0),
            core::ptr::null_mut::<BOOL>(),
            core::ptr::null_mut::<LPCWSTR>(),
        );
        if r != ERROR_SUCCESS as UINT {
            ERR!("Failed to get column information: %d\n", r);
            return r;
        }

        if MSITYPE_IS_BINARY!(type_0) != false {
            if MSI_RecordGetIStream(
                rec,
                i.wrapping_add(1 as UINT),
                core::ptr::addr_of_mut!(stream),
            ) != 0
            {
                return ERROR_FUNCTION_FAILED as UINT;
            }
            r = (*(*(*sv).table).ops)
                .set_stream
                .unwrap_unchecked()(
                (*sv).table as *mut tagMSIVIEW,
                row,
                col,
                stream,
            );
            IStream_Release(stream);
        } else if (type_0 & MSITYPE_STRING as UINT) != 0 {
            let mut len: core::ffi::c_int = 0;
            str = msi_record_get_string(
                rec,
                i.wrapping_add(1 as UINT),
                core::ptr::addr_of_mut!(len),
            ) as LPCWSTR;
            r = (*(*(*sv).table).ops)
                .set_string
                .unwrap_unchecked()(
                (*sv).table as *mut tagMSIVIEW,
                row,
                col,
                str as *const WCHAR,
                len,
            );
        } else {
            val = MSI_RecordGetInteger(
                rec,
                i.wrapping_add(1 as UINT),
            ) as UINT;
            r = (*(*(*sv).table).ops)
                .set_int
                .unwrap_unchecked()(
                (*sv).table as *mut tagMSIVIEW,
                row,
                col,
                val as core::ffi::c_int,
            );
        }

        if r != ERROR_SUCCESS as UINT {
            ERR!("Failed to modify record: %d\n", r);
            return r;
        }
        i = i.wrapping_add(1);
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn SELECT_modify(
    mut view: *mut tagMSIVIEW,
    mut mode: MSIMODIFY,
    mut rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let mut sv: *mut select_view = view as *mut select_view;
    let mut table_rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT = 0;

    if (*sv).table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* Tests demonstrate that UPDATE only affects the columns selected and that
     * others are left unchanged; however, ASSIGN overwrites unselected columns
     * to NULL. Similarly, MERGE matches all unselected columns as NULL rather
     * than just ignoring them. */

    match mode as i32 {
        MSIMODIFY_REFRESH => {
            return msi_view_refresh_row((*sv).db, view as *mut MSIVIEW, row, rec);
        }
        MSIMODIFY_UPDATE => {
            return msi_select_update(view as *mut MSIVIEW, rec, row);
        }
        MSIMODIFY_INSERT
        | MSIMODIFY_ASSIGN
        | MSIMODIFY_MERGE
        | MSIMODIFY_INSERT_TEMPORARY
        | MSIMODIFY_VALIDATE_NEW => {
            r = translate_record(sv, rec, core::ptr::addr_of_mut!(table_rec));
            if r != 0 {
                return r;
            }

            r = (*(*(*sv).table).ops)
                .modify
                .unwrap_unchecked()(
                (*sv).table as *mut tagMSIVIEW,
                mode,
                table_rec,
                row,
            );
            msiobj_release(core::ptr::addr_of_mut!((*table_rec).hdr));
            return r;
        }
        MSIMODIFY_DELETE => {
            return (*(*(*sv).table).ops)
                .modify
                .unwrap_unchecked()(
                (*sv).table as *mut tagMSIVIEW,
                mode,
                rec,
                row,
            );
        }
        _ => {
            FIXME!("unhandled mode %d\n", mode);
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }
}

unsafe extern "C" fn SELECT_delete(view: *mut tagMSIVIEW) -> UINT {
    let sv: *mut select_view = view as *mut select_view;

    if !(*sv).table.is_null() {
        ((*(*(*sv).table).ops).delete).unwrap_unchecked()((*sv).table);
    }
    (*sv).table = core::ptr::null_mut();

    free(sv as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn SELECT_AddColumn(sv: *mut select_view, name: *const WCHAR, table_name: *const WCHAR) -> UINT {
    let mut r: UINT = 0;
    let mut n: UINT = 0;
    let mut table: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();

    if (*sv).view.ops != &raw const select_ops {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    table = (*sv).table;
    if table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if (*(*table).ops).get_dimensions.is_none() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if (*(*table).ops).get_column_info.is_none() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if (*sv).num_cols >= (*sv).max_cols {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if *name.offset(0 as isize) == 0 {
        n = 0 as UINT;
    } else {
        r = VIEW_find_column(table, name as LPCWSTR, table_name as LPCWSTR, &raw mut n);
        if r != ERROR_SUCCESS as UINT {
            return r;
        }
    }

    *(core::ptr::addr_of_mut!((*sv).cols) as *mut UINT).offset((*sv).num_cols as isize) = n;

    (*sv).num_cols = (*sv).num_cols.wrapping_add(1);

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn select_count_columns(mut col: *const column_info) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int;
    n = 0;
    while !col.is_null() {
        n += 1;
        col = (*col).next;
    }
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn SELECT_CreateView(mut db: *mut MSIDATABASE, mut view: *mut *mut MSIVIEW, mut table: *mut MSIVIEW, mut columns: *const column_info) -> UINT {
    let mut sv: *mut select_view = core::ptr::null_mut();
    let mut count: UINT = 0 as UINT;
    let mut r: UINT = ERROR_SUCCESS as UINT;

    count = select_count_columns(columns) as UINT;

    sv = calloc(
        (1 as usize) as _,
        ((core::mem::offset_of!(select_view, cols) + (count as usize) * core::mem::size_of::<UINT>()) as usize) as _,
    ) as *mut select_view;
    if sv.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    /* fill the structure */
    (*sv).view.ops = &raw const select_ops;
    (*sv).db = db;
    (*sv).table = table;
    (*sv).num_cols = 0 as UINT;
    (*sv).max_cols = count;

    while !columns.is_null() {
        r = SELECT_AddColumn(
            sv,
            (*columns).column as *const WCHAR,
            (*columns).table as *const WCHAR,
        );
        if r != 0 {
            break;
        }
        columns = (*columns).next;
    }

    if r == ERROR_SUCCESS as UINT {
        *view = &raw mut (*sv).view;
    } else {
        free(sv as *mut core::ffi::c_void);
    }

    return r;
}
