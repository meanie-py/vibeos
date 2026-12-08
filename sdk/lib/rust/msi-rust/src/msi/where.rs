use crate::msi::record::MSI_CreateRecord;
use crate::msi::record::MSI_RecordCopyField;
use crate::msi::record::MSI_RecordGetFieldCount;
use crate::msi::record::MSI_RecordGetInteger;
use crate::msi::record::MSI_RecordGetString;
use crate::msi::record::MSI_RecordsAreFieldsEqual;
use crate::msi::table::TABLE_CreateView;
use crate::msi::string::msi_string2id;
use crate::msi::string::msi_string_lookup;
use crate::msi::msiquery::msi_view_get_row;
use crate::msi::handle::msiobj_addref;
use crate::msi::handle::msiobj_release;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut where_ops: MSIVIEWOPS = unsafe {
    tagMSIVIEWOPS {
        fetch_int: Some(
            WHERE_fetch_int as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut UINT) -> UINT,
        ),
        fetch_stream: Some(
            WHERE_fetch_stream
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, *mut *mut IStream) -> UINT,
        ),
        set_int: Some(
            WHERE_set_int
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, UINT, ::core::ffi::c_int) -> UINT,
        ),
        set_string: Some(
            WHERE_set_string
                as unsafe extern "C" fn(
                    *mut tagMSIVIEW,
                    UINT,
                    UINT,
                    *const WCHAR,
                    ::core::ffi::c_int,
                ) -> UINT,
        ),
        set_stream: Some(
            WHERE_set_stream
                as unsafe extern "C" fn(*mut MSIVIEW, UINT, UINT, *mut IStream) -> UINT,
        ),
        set_row: Some(
            WHERE_set_row
                as unsafe extern "C" fn(*mut tagMSIVIEW, UINT, *mut MSIRECORD, UINT) -> UINT,
        ),
        insert_row: None,
        delete_row: Some(WHERE_delete_row as unsafe extern "C" fn(*mut tagMSIVIEW, UINT) -> UINT),
        execute: Some(
            WHERE_execute as unsafe extern "C" fn(*mut tagMSIVIEW, *mut MSIRECORD) -> UINT,
        ),
        close: Some(WHERE_close as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        get_dimensions: Some(
            WHERE_get_dimensions
                as unsafe extern "C" fn(*mut tagMSIVIEW, *mut UINT, *mut UINT) -> UINT,
        ),
        get_column_info: Some(
            WHERE_get_column_info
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
            WHERE_modify
                as unsafe extern "C" fn(*mut tagMSIVIEW, MSIMODIFY, *mut MSIRECORD, UINT) -> UINT,
        ),
        delete: Some(WHERE_delete as unsafe extern "C" fn(*mut tagMSIVIEW) -> UINT),
        add_ref: None,
        release: None,
        add_column: None,
        sort: Some(WHERE_sort as unsafe extern "C" fn(*mut tagMSIVIEW, *mut column_info) -> UINT),
        drop: None,
    }
};

#[repr(C)]
pub struct row_entry {
    pub wv: *mut tagMSIWHEREVIEW, /* used during sorting */
    pub values: [UINT; 1],
}

#[repr(C)]
pub struct tagMSIORDERINFO {
    pub col_count: UINT,
    pub error: UINT,
    pub columns: [ext_column; 1],
}
pub type MSIORDERINFO = tagMSIORDERINFO;

#[repr(C)]
pub struct tagMSIWHEREVIEW {
    pub view: MSIVIEW,
    pub db: *mut MSIDATABASE,
    pub tables: *mut join_table,
    pub row_count: UINT,
    pub col_count: UINT,
    pub table_count: UINT,
    pub reorder: *mut *mut row_entry,
    pub reorder_size: UINT, /* number of entries available in reorder */
    pub cond: *mut expr,
    pub rec_index: UINT,
    pub order_info: *mut MSIORDERINFO,
}
pub type MSIWHEREVIEW = tagMSIWHEREVIEW;

pub const INITIAL_REORDER_SIZE: i32 = 16;

pub const INVALID_ROW_INDEX: i32 = -1;

pub const CONST_EXPR: i32 = 1; /* comparison to a constant value */

pub const JOIN_TO_CONST_EXPR: i32 = 0x10000; /* comparison to a table involved with
                                                a CONST_EXPR comaprison */

unsafe extern "C" fn free_reorder(wv: *mut MSIWHEREVIEW) {
    let mut i: UINT;

    if (*wv).reorder.is_null() {
        return;
    }

    i = 0;
    while i < (*wv).row_count {
        free(*(*wv).reorder.offset(i as isize) as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }

    free((*wv).reorder as *mut core::ffi::c_void);
    (*wv).reorder = core::ptr::null_mut();
    (*wv).reorder_size = 0;
    (*wv).row_count = 0;
}

unsafe extern "C" fn init_reorder(wv: *mut MSIWHEREVIEW) -> UINT {
    let mut new: *mut *mut row_entry = calloc(
        (INITIAL_REORDER_SIZE as size_t) as _,
        (core::mem::size_of::<*mut row_entry>() as size_t) as _,
    ) as *mut *mut row_entry;
    if new.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    free_reorder(wv);

    (*wv).reorder = new;
    (*wv).reorder_size = INITIAL_REORDER_SIZE as UINT;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn find_row(wv: *mut MSIWHEREVIEW, row: UINT, values: *mut *mut UINT) -> UINT {
    if row >= (*wv).row_count {
        return ERROR_NO_MORE_ITEMS as UINT;
    }
    *values = core::ptr::addr_of_mut!((**(*wv).reorder.add(row as usize)).values) as *mut UINT;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn add_row(wv: *mut MSIWHEREVIEW, vals: *mut UINT) -> UINT {
    let mut new: *mut row_entry = core::ptr::null_mut();

    if (*wv).reorder_size <= (*wv).row_count {
        let mut new_reorder: *mut *mut row_entry = core::ptr::null_mut();
        let mut newsize: UINT = (*wv).reorder_size.wrapping_mul(2 as UINT);

        new_reorder = realloc(
            (*wv).reorder as *mut core::ffi::c_void,
            (newsize as usize).wrapping_mul(core::mem::size_of::<*mut row_entry>()),
        ) as *mut *mut row_entry;
        if new_reorder.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
        memset(
            new_reorder.offset((*wv).reorder_size as isize) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            (newsize.wrapping_sub((*wv).reorder_size) as usize)
                .wrapping_mul(core::mem::size_of::<*mut row_entry>()),
        );

        (*wv).reorder = new_reorder;
        (*wv).reorder_size = newsize;
    }

    new = malloc(
        core::mem::offset_of!(row_entry, values).wrapping_add(
            ((*wv).table_count as usize).wrapping_mul(core::mem::size_of::<UINT>()),
        ),
    ) as *mut row_entry;

    if new.is_null() {
        return ERROR_OUTOFMEMORY as UINT;
    }

    let fresh19 = (*wv).row_count;
    (*wv).row_count = (*wv).row_count.wrapping_add(1);
    *(*wv).reorder.offset(fresh19 as isize) = new;

    memcpy(
        core::ptr::addr_of_mut!((*new).values) as *mut UINT as *mut core::ffi::c_void,
        vals as *const core::ffi::c_void,
        ((*wv).table_count as usize).wrapping_mul(core::mem::size_of::<UINT>()),
    );
    (*new).wv = wv as *mut tagMSIWHEREVIEW;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn find_table(wv: *mut MSIWHEREVIEW, mut col: UINT, table_col: *mut UINT) -> *mut join_table {
    let mut table: *mut join_table = (*wv).tables;

    if col == 0 || col > (*wv).col_count {
        return core::ptr::null_mut();
    }

    while col > (*table).col_count {
        col -= (*table).col_count;
        table = (*table).next;
        ASSERT!(!table.is_null());
    }

    *table_col = col;
    return table;
}

unsafe extern "C" fn parse_column(
    wv: *mut MSIWHEREVIEW,
    column: *mut ext_column,
    column_type: *mut UINT,
) -> UINT {
    let mut table = (*wv).tables;
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    loop {
        'body: {
            let mut table_name: LPCWSTR = core::ptr::null::<WCHAR>();
            if !(*column).unparsed.table.is_null() {
                r = (*(*(*table).view).ops)
                    .get_column_info
                    .unwrap_unchecked()(
                    (*table).view,
                    1,
                    core::ptr::null_mut::<LPCWSTR>(),
                    core::ptr::null_mut::<UINT>(),
                    core::ptr::null_mut::<BOOL>(),
                    core::ptr::addr_of_mut!(table_name),
                );
                if r != ERROR_SUCCESS {
                    return r;
                }
                if wcscmp(
                    table_name as *const WCHAR,
                    (*column).unparsed.table as *const WCHAR,
                ) != 0
                {
                    break 'body;
                }
            }

            i = 1;
            while i <= (*table).col_count {
                let mut col_name: LPCWSTR = core::ptr::null::<WCHAR>();
                r = (*(*(*table).view).ops)
                    .get_column_info
                    .unwrap_unchecked()(
                    (*table).view,
                    i,
                    core::ptr::addr_of_mut!(col_name),
                    column_type,
                    core::ptr::null_mut::<BOOL>(),
                    core::ptr::null_mut::<LPCWSTR>(),
                );
                if r != ERROR_SUCCESS {
                    return r;
                }

                if wcscmp(
                    col_name as *const WCHAR,
                    (*column).unparsed.column as *const WCHAR,
                ) != 0
                {
                    i = i.wrapping_add(1);
                    continue;
                }
                (*column).parsed.column = i;
                (*column).parsed.table = table as _;
                return ERROR_SUCCESS;
            }
        }
        table = (*table).next;
        if table.is_null() {
            break;
        }
    }

    WARN!(
        "Couldn't find column %s.%s\n",
        debugstr_w((*column).unparsed.table as *const WCHAR),
        debugstr_w((*column).unparsed.column as *const WCHAR)
    );
    return ERROR_BAD_QUERY_SYNTAX;
}

unsafe extern "C" fn WHERE_fetch_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = core::ptr::null_mut::<join_table>();
    let mut rows: *mut UINT = core::ptr::null_mut::<UINT>();
    let mut r: UINT = 0;
    WINE_TRACE!("%p %d %d %p\n", wv, row, col, val);
    if (*wv).tables.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    r = find_row(wv, row, core::ptr::addr_of_mut!(rows));
    if r != ERROR_SUCCESS {
        return r;
    }
    table = find_table(wv, col, core::ptr::addr_of_mut!(col));
    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    return (*(*(*table).view).ops)
        .fetch_int
        .unwrap_unchecked()(
        (*table).view as *mut tagMSIVIEW,
        *rows.offset((*table).table_index as isize),
        col,
        val,
    );
}

unsafe extern "C" fn WHERE_fetch_stream(view: *mut tagMSIVIEW, row: UINT, col: UINT, stm: *mut *mut IStream) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = core::ptr::null_mut::<join_table>();
    let mut rows: *mut UINT = core::ptr::null_mut::<UINT>();
    let mut r: UINT = 0;
    let mut col = col;

    if (*wv).tables.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = find_row(wv, row, core::ptr::addr_of_mut!(rows));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    table = find_table(wv, col, core::ptr::addr_of_mut!(col));
    if table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    return (*(*(*table).view).ops)
        .fetch_stream
        .unwrap_unchecked()(
        (*table).view as *mut tagMSIVIEW,
        *rows.offset((*table).table_index as isize),
        col,
        stm,
    );
}

unsafe extern "C" fn WHERE_set_int(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut val: ::core::ffi::c_int,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = core::ptr::null_mut::<join_table>();
    let mut rows: *mut UINT = core::ptr::null_mut::<UINT>();
    let mut r: UINT = 0;
    WINE_TRACE!("view %p, row %u, col %u, val %d.\n", wv, row, col, val);
    r = find_row(wv, row, core::ptr::addr_of_mut!(rows));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    table = find_table(wv, col, core::ptr::addr_of_mut!(col));
    if table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*(*table).view).ops)
        .set_int
        .unwrap_unchecked()(
        (*table).view as *mut tagMSIVIEW,
        *rows.offset((*table).table_index as isize),
        col,
        val,
    );
}

unsafe extern "C" fn WHERE_set_string(view: *mut tagMSIVIEW, row: UINT, mut col: UINT, val: *const WCHAR, len: i32) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = core::ptr::null_mut();
    let mut rows: *mut UINT = core::ptr::null_mut();
    let mut r: UINT;

    TRACE!("view %p, row %u, col %u, val %s.\n", wv, row, col, debugstr_wn(val, len));

    r = find_row(wv, row, core::ptr::addr_of_mut!(rows));
    if r != ERROR_SUCCESS {
        return r;
    }

    table = find_table(wv, col, core::ptr::addr_of_mut!(col));
    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    return (*(*(*table).view).ops)
        .set_string
        .unwrap_unchecked()(
        (*table).view as *mut tagMSIVIEW,
        *rows.offset((*table).table_index as isize),
        col,
        val,
        len,
    );
}

unsafe extern "C" fn WHERE_set_stream(
    mut view: *mut MSIVIEW,
    mut row: UINT,
    mut col: UINT,
    mut stream: *mut IStream,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = ::core::ptr::null_mut::<join_table>();
    let mut rows: *mut UINT = ::core::ptr::null_mut::<UINT>();
    let mut r: UINT = 0;
    WINE_TRACE!("view %p, row %u, col %u, stream %p.\n", wv, row, col, stream);
    r = find_row(wv, row, &raw mut rows);
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    table = find_table(wv, col, &raw mut col);
    if table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*(*table).view).ops)
        .set_stream
        .unwrap_unchecked()(
        (*table).view as *mut tagMSIVIEW,
        *rows.offset((*table).table_index as isize),
        col,
        stream,
    );
}

unsafe extern "C" fn WHERE_set_row(
    mut view: *mut tagMSIVIEW,
    mut row: UINT,
    mut rec: *mut MSIRECORD,
    mut mask: UINT,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut i: UINT = 0;
    let mut r: UINT = 0;
    let mut offset: UINT = 0;
    let mut table: *mut join_table = (*wv).tables;
    let mut rows: *mut UINT = core::ptr::null_mut::<UINT>();
    let mut mask_copy: UINT = mask;

    if (*wv).tables.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    r = find_row(wv, row, &raw mut rows);
    if r != ERROR_SUCCESS {
        return r;
    }

    if mask >= (1 << (*wv).col_count) {
        return ERROR_INVALID_PARAMETER;
    }

    loop {
        i = 0;
        while i < (*table).col_count {
            let mut type_0: UINT = 0;
            if !((mask_copy & (1 << i)) == 0) {
                r = (*(*(*table).view).ops)
                    .get_column_info
                    .unwrap_unchecked()(
                    (*table).view as *mut tagMSIVIEW,
                    i.wrapping_add(1),
                    core::ptr::null_mut::<LPCWSTR>(),
                    &raw mut type_0,
                    core::ptr::null_mut::<BOOL>(),
                    core::ptr::null_mut::<LPCWSTR>(),
                );
                if r != ERROR_SUCCESS {
                    return r;
                }
                if type_0 & MSITYPE_KEY != 0 {
                    return ERROR_FUNCTION_FAILED;
                }
            }
            i = i.wrapping_add(1);
        }
        mask_copy >>= (*table).col_count;
        if !(mask_copy != 0 && {
            table = (*table).next;
            !table.is_null()
        }) {
            break;
        }
    }

    table = (*wv).tables;
    loop {
        'body: {
            let col_count: UINT = (*table).col_count;
            let mut i_0: UINT = 0;
            let mut reduced: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
            let mut reduced_mask: UINT = (mask >> offset)
                & ((1 << col_count) - 1);

            if reduced_mask == 0 {
                offset = offset.wrapping_add(col_count);
                break 'body;
            }

            reduced = MSI_CreateRecord(col_count);
            if reduced.is_null() {
                return ERROR_FUNCTION_FAILED;
            }

            i_0 = 1;
            while i_0 <= col_count {
                r = MSI_RecordCopyField(rec, i_0.wrapping_add(offset), reduced, i_0);
                if r != ERROR_SUCCESS {
                    break;
                }
                i_0 = i_0.wrapping_add(1);
            }

            offset = offset.wrapping_add(col_count);

            if r == ERROR_SUCCESS {
                r = (*(*(*table).view).ops)
                    .set_row
                    .unwrap_unchecked()(
                    (*table).view as *mut tagMSIVIEW,
                    *rows.offset((*table).table_index as isize),
                    reduced,
                    reduced_mask,
                );
            }

            msiobj_release(&raw mut (*reduced).hdr);
        }
        table = (*table).next;
        if table.is_null() {
            break;
        }
    }
    return r;
}

unsafe extern "C" fn WHERE_delete_row(view: *mut tagMSIVIEW, row: UINT) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut r: UINT = 0;
    let mut rows: *mut UINT = core::ptr::null_mut();

    if (*wv).tables.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    r = find_row(wv, row, core::ptr::addr_of_mut!(rows));
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    if (*wv).table_count > 1 as UINT {
        return ERROR_CALL_NOT_IMPLEMENTED as UINT;
    }

    return (*(*(*(*wv).tables).view).ops)
        .delete_row
        .unwrap_unchecked()(
        (*(*wv).tables).view as *mut tagMSIVIEW,
        *rows.offset(0 as isize),
    );
}

unsafe extern "C" fn INT_evaluate_binary(
    wv: *mut MSIWHEREVIEW,
    rows: *const UINT,
    expr: *const complex_expr,
    val: *mut INT,
    record: *mut MSIRECORD,
) -> INT {
    let mut rl: UINT;
    let mut rr: UINT;
    let mut lval: INT = core::mem::zeroed();
    let mut rval: INT = core::mem::zeroed();

    rl = WHERE_evaluate(wv, rows, (*expr).left, core::ptr::addr_of_mut!(lval), record);
    if rl != ERROR_SUCCESS && rl != ERROR_CONTINUE {
        return rl as INT;
    }
    rr = WHERE_evaluate(wv, rows, (*expr).right, core::ptr::addr_of_mut!(rval), record);
    if rr != ERROR_SUCCESS && rr != ERROR_CONTINUE {
        return rr as INT;
    }

    if rl == ERROR_CONTINUE || rr == ERROR_CONTINUE {
        if rl == rr {
            *val = TRUE as INT;
            return ERROR_CONTINUE as INT;
        }

        if (*expr).op == OP_AND {
            if (rl == ERROR_CONTINUE && rval == 0) || (rr == ERROR_CONTINUE && lval == 0) {
                *val = FALSE as INT;
                return ERROR_SUCCESS as INT;
            }
        } else if (*expr).op == OP_OR {
            if (rl == ERROR_CONTINUE && rval != 0) || (rr == ERROR_CONTINUE && lval != 0) {
                *val = TRUE as INT;
                return ERROR_SUCCESS as INT;
            }
        }

        *val = TRUE as INT;
        return ERROR_CONTINUE as INT;
    }

    match (*expr).op {
        OP_EQ => {
            *val = (lval == rval) as INT;
        }
        OP_AND => {
            *val = (lval != 0 && rval != 0) as INT;
        }
        OP_OR => {
            *val = (lval != 0 || rval != 0) as INT;
        }
        OP_GT => {
            *val = (lval > rval) as INT;
        }
        OP_LT => {
            *val = (lval < rval) as INT;
        }
        OP_LE => {
            *val = (lval <= rval) as INT;
        }
        OP_GE => {
            *val = (lval >= rval) as INT;
        }
        OP_NE => {
            *val = (lval != rval) as INT;
        }
        _ => {
            ERR!("Unknown operator %d\n", (*expr).op);
            return ERROR_FUNCTION_FAILED as INT;
        }
    }

    return ERROR_SUCCESS as INT;
}

unsafe extern "C" fn expr_fetch_value(
    mut expr: *const ext_column,
    mut rows: *const UINT,
    mut val: *mut UINT,
) -> UINT {
    let mut table: *mut join_table = (*expr).parsed.table as *mut join_table;
    if *rows.offset((*table).table_index as isize) == INVALID_ROW_INDEX as UINT {
        *val = 1 as UINT;
        return ERROR_CONTINUE as UINT;
    }
    return (*(*(*table).view).ops)
        .fetch_int
        .unwrap_unchecked()(
        (*table).view,
        *rows.offset((*table).table_index as isize),
        (*expr).parsed.column,
        val,
    );
}

unsafe extern "C" fn INT_evaluate_unary( wv: *mut MSIWHEREVIEW, rows: *const UINT, expr: *const complex_expr, val: *mut INT, record: *mut MSIRECORD, ) -> UINT { let mut r: UINT; let mut lval: UINT = core::mem::zeroed(); r = expr_fetch_value(core::ptr::addr_of_mut!((*(*expr).left).u.column), rows, core::ptr::addr_of_mut!(lval)); if r != ERROR_SUCCESS { return r; } match (*expr).op { OP_ISNULL => { *val = (lval == 0) as INT; } OP_NOTNULL => { *val = lval as INT; } _ => { ERR!("Unknown operator %d\n", (*expr).op); return ERROR_FUNCTION_FAILED; } } return ERROR_SUCCESS; }

unsafe extern "C" fn STRING_evaluate(
    wv: *mut MSIWHEREVIEW,
    rows: *const UINT,
    expr: *const expr,
    record: *const MSIRECORD,
    str: *mut *const WCHAR,
) -> UINT {
    let mut val: UINT = 0;
    let mut r: UINT = ERROR_SUCCESS;

    match ((*expr).type_) as u32 {
        EXPR_COL_NUMBER_STRING => {
            r = expr_fetch_value(core::ptr::addr_of!((*expr).u.column), rows, core::ptr::addr_of_mut!(val));
            if r == ERROR_SUCCESS {
                *str = msi_string_lookup((*(*wv).db).strings as *const _, val, core::ptr::null_mut());
            } else {
                *str = core::ptr::null::<WCHAR>();
            }
        }
        EXPR_SVAL => {
            *str = (*expr).u.sval as *const WCHAR;
        }
        EXPR_WILDCARD => {
            (*wv).rec_index = (*wv).rec_index.wrapping_add(1);
            *str = MSI_RecordGetString(record, (*wv).rec_index);
        }
        _ => {
            ERR!("Invalid expression type\n");
            r = ERROR_FUNCTION_FAILED;
            *str = core::ptr::null::<WCHAR>();
        }
    }
    return r;
}

unsafe extern "C" fn STRCMP_Evaluate(
    wv: *mut MSIWHEREVIEW,
    rows: *const UINT,
    expr: *const complex_expr,
    val: *mut INT,
    record: *const MSIRECORD,
) -> UINT {
    let mut sr: ::core::ffi::c_int;
    let mut l_str: *const WCHAR = core::mem::zeroed();
    let mut r_str: *const WCHAR = core::mem::zeroed();
    let mut r: UINT;

    *val = TRUE as INT;
    r = STRING_evaluate(wv, rows, (*expr).left, record, core::ptr::addr_of_mut!(l_str));
    if r == ERROR_CONTINUE as UINT {
        return r;
    }
    r = STRING_evaluate(wv, rows, (*expr).right, record, core::ptr::addr_of_mut!(r_str));
    if r == ERROR_CONTINUE as UINT {
        return r;
    }

    if l_str == r_str || ((l_str.is_null() || *l_str == 0) && (r_str.is_null() || *r_str == 0)) {
        sr = 0 as ::core::ffi::c_int;
    } else if !l_str.is_null() && r_str.is_null() {
        sr = 1 as ::core::ffi::c_int;
    } else if !r_str.is_null() && l_str.is_null() {
        sr = -(1 as ::core::ffi::c_int);
    } else {
        sr = wcscmp(l_str as *const wchar_t, r_str as *const wchar_t);
    }

    *val = (((*expr).op == OP_EQ as UINT
        && sr == 0 as ::core::ffi::c_int)
        || ((*expr).op == OP_NE as UINT
            && sr != 0 as ::core::ffi::c_int)) as ::core::ffi::c_int as INT;

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn WHERE_evaluate(
    wv: *mut MSIWHEREVIEW,
    rows: *const UINT,
    cond: *mut expr,
    val: *mut INT,
    record: *mut MSIRECORD,
) -> UINT {
    let mut r: UINT = 0;
    let mut tval: UINT = 0;

    if cond.is_null() {
        *val = TRUE as INT;
        return ERROR_SUCCESS as UINT;
    }

    match ((*cond).type_) as u32 {
        EXPR_COL_NUMBER => {
            r = expr_fetch_value(
                core::ptr::addr_of_mut!((*cond).u.column),
                rows,
                core::ptr::addr_of_mut!(tval),
            );
            if r != ERROR_SUCCESS as UINT {
                return r;
            }
            *val = tval.wrapping_sub(0x8000 as UINT) as INT;
            return ERROR_SUCCESS as UINT;
        }

        EXPR_COL_NUMBER32 => {
            r = expr_fetch_value(
                core::ptr::addr_of_mut!((*cond).u.column),
                rows,
                core::ptr::addr_of_mut!(tval),
            );
            if r != ERROR_SUCCESS as UINT {
                return r;
            }
            *val = (tval as core::ffi::c_uint)
                .wrapping_sub(0x80000000 as core::ffi::c_uint) as INT;
            return r;
        }

        EXPR_UVAL => {
            *val = (*cond).u.uval as INT;
            return ERROR_SUCCESS as UINT;
        }

        EXPR_COMPLEX => {
            return INT_evaluate_binary(
                wv,
                rows,
                core::ptr::addr_of_mut!((*cond).u.expr),
                val,
                record,
            ) as UINT;
        }

        EXPR_UNARY => {
            return INT_evaluate_unary(
                wv,
                rows,
                core::ptr::addr_of_mut!((*cond).u.expr),
                val,
                record,
            );
        }

        EXPR_STRCMP => {
            return STRCMP_Evaluate(
                wv,
                rows,
                core::ptr::addr_of_mut!((*cond).u.expr),
                val,
                record,
            );
        }

        EXPR_WILDCARD => {
            (*wv).rec_index = (*wv).rec_index.wrapping_add(1);
            *val = MSI_RecordGetInteger(record, (*wv).rec_index) as INT;
            return ERROR_SUCCESS as UINT;
        }

        _ => {
            ERR!("Invalid expression type\n");
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }

    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn check_condition(wv: *mut MSIWHEREVIEW, record: *mut MSIRECORD, tables: *mut *mut join_table, table_rows: *mut UINT) -> UINT {
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut val: INT;
    *table_rows.offset((**tables).table_index as isize) = 0 as UINT;
    while *table_rows.offset((**tables).table_index as isize) < (**tables).row_count {
        val = 0 as INT;
        (*wv).rec_index = 0 as UINT;
        r = WHERE_evaluate(wv, table_rows as *const UINT, (*wv).cond, core::ptr::addr_of_mut!(val), record);
        if r != ERROR_SUCCESS as UINT && r != ERROR_CONTINUE as UINT {
            break;
        }
        if val != 0 {
            if !(*tables.offset(1 as isize)).is_null() {
                r = check_condition(wv, record, tables.offset(1 as isize), table_rows);
                if r != ERROR_SUCCESS as UINT {
                    break;
                }
            } else {
                if r != ERROR_SUCCESS as UINT {
                    break;
                }
                add_row(wv, table_rows);
            }
        }
        let fresh18 = *table_rows.offset((**tables).table_index as isize);
        *table_rows.offset((**tables).table_index as isize) = fresh18.wrapping_add(1);
    }
    *table_rows.offset((**tables).table_index as isize) = INVALID_ROW_INDEX as UINT;
    return r;
}

unsafe extern "C" fn compare_entry(
    left: *const ::core::ffi::c_void,
    right: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let le: *const row_entry = *(left as *const *const row_entry);
    let re: *const row_entry = *(right as *const *const row_entry);
    let wv: *const MSIWHEREVIEW = (*le).wv;
    let order: *mut MSIORDERINFO = (*wv).order_info;
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut r: UINT = 0;
    let mut l_val: UINT = 0;
    let mut r_val: UINT = 0;

    assert!((*le).wv == (*re).wv);

    if !order.is_null() {
        i = 0;
        while i < (*order).col_count {
            let column: *const ext_column = (core::ptr::addr_of_mut!((*order).columns)
                as *mut ext_column)
                .offset(i as isize);
            let table: *mut join_table = (*column).parsed.table as *mut join_table;

            r = (*(*(*table).view).ops)
                .fetch_int
                .unwrap_unchecked()(
                (*table).view as *mut tagMSIVIEW,
                *(core::ptr::addr_of!((*le).values) as *const UINT)
                    .offset((*table).table_index as isize),
                (*column).parsed.column,
                core::ptr::addr_of_mut!(l_val),
            );
            if r != ERROR_SUCCESS {
                (*order).error = r;
                return 0 as ::core::ffi::c_int;
            }

            r = (*(*(*table).view).ops)
                .fetch_int
                .unwrap_unchecked()(
                (*table).view as *mut tagMSIVIEW,
                *(core::ptr::addr_of!((*re).values) as *const UINT)
                    .offset((*table).table_index as isize),
                (*column).parsed.column,
                core::ptr::addr_of_mut!(r_val),
            );
            if r != ERROR_SUCCESS {
                (*order).error = r;
                return 0 as ::core::ffi::c_int;
            }

            if l_val != r_val {
                return if l_val < r_val {
                    -(1 as ::core::ffi::c_int)
                } else {
                    1 as ::core::ffi::c_int
                };
            }
            i = i.wrapping_add(1);
        }
    }

    j = 0;
    while j < (*wv).table_count {
        if *(core::ptr::addr_of!((*le).values) as *const UINT).offset(j as isize)
            != *(core::ptr::addr_of!((*re).values) as *const UINT).offset(j as isize)
        {
            return if *(core::ptr::addr_of!((*le).values) as *const UINT).offset(j as isize)
                < *(core::ptr::addr_of!((*re).values) as *const UINT).offset(j as isize)
            {
                -(1 as ::core::ffi::c_int)
            } else {
                1 as ::core::ffi::c_int
            };
        }
        j = j.wrapping_add(1);
    }
    return 0 as ::core::ffi::c_int;
}

unsafe extern "C" fn add_to_array(mut array: *mut *mut join_table, mut elem: *mut join_table) {
    while !(*array).is_null() && *array != elem {
        array = array.offset(1);
    }
    if (*array).is_null() {
        *array = elem;
    }
}

unsafe extern "C" fn in_array(mut array: *mut *mut join_table, mut elem: *mut join_table) -> BOOL {
    while !(*array).is_null() && *array != elem {
        array = array.offset(1);
    }
    return (*array != core::ptr::null_mut()) as i32;
}

unsafe extern "C" fn reorder_check(
    expr: *const expr,
    ordered_tables: *mut *mut join_table,
    process_joins: BOOL,
    lastused: *mut *mut join_table,
) -> UINT {
    let mut res: UINT = 0;

    match ((*expr).type_) as u32 {
        EXPR_WILDCARD | EXPR_SVAL | EXPR_UVAL => {
            return 0;
        }
        EXPR_COL_NUMBER | EXPR_COL_NUMBER32 | EXPR_COL_NUMBER_STRING => {
            if in_array(
                ordered_tables,
                (*expr).u.column.parsed.table as *mut join_table,
            ) != 0
            {
                return (JOIN_TO_CONST_EXPR) as UINT;
            }
            *lastused = (*expr).u.column.parsed.table as *mut join_table;
            return (CONST_EXPR) as UINT;
        }
        EXPR_STRCMP | EXPR_COMPLEX => {
            res = reorder_check(
                (*expr).u.expr.right,
                ordered_tables,
                process_joins,
                lastused,
            );
            /* fall through */
        }
        EXPR_UNARY => {}
        _ => {
            ERR!("Unknown expr type: %i\n", (*expr).type_);
            assert!(0 != 0);
            return 0x1000000;
        }
    }

    res = res.wrapping_add(reorder_check(
        (*expr).u.expr.left,
        ordered_tables,
        process_joins,
        lastused,
    ));
    if res == 0 {
        return 0;
    }
    if res == (CONST_EXPR as UINT) {
        add_to_array(ordered_tables, *lastused);
    }
    if process_joins != 0 && res == ((JOIN_TO_CONST_EXPR + CONST_EXPR)) as u32 {
        add_to_array(ordered_tables, *lastused);
    }
    return res;
}

unsafe extern "C" fn ordertables(mut wv: *mut MSIWHEREVIEW) -> *mut *mut join_table {
    let mut table: *mut join_table = ::core::ptr::null_mut::<join_table>();
    let mut tables: *mut *mut join_table = ::core::ptr::null_mut::<*mut join_table>();
    tables = calloc(
        ((*wv).table_count.wrapping_add(1 as UINT) as size_t) as _,
        (::core::mem::size_of::<*mut join_table>() as size_t) as _,
    ) as *mut *mut join_table;
    if !(*wv).cond.is_null() {
        table = ::core::ptr::null_mut::<join_table>();
        reorder_check((*wv).cond, tables, (FALSE) as BOOL, &raw mut table);
        table = ::core::ptr::null_mut::<join_table>();
        reorder_check((*wv).cond, tables, (TRUE) as BOOL, &raw mut table);
    }
    table = (*wv).tables;
    while !table.is_null() {
        add_to_array(tables, table);
        table = (*table).next;
    }
    return tables;
}

unsafe extern "C" fn WHERE_execute(view: *mut tagMSIVIEW, record: *mut MSIRECORD) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut r: UINT;
    let mut table: *mut join_table = (*wv).tables;
    let mut rows: *mut UINT;
    let mut ordered_tables: *mut *mut join_table;
    let mut i: UINT = 0;

    TRACE!("%p %p\n", wv, record);

    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    r = init_reorder(wv);
    if r != ERROR_SUCCESS {
        return r;
    }

    loop {
        (*(*(*table).view).ops)
            .execute
            .unwrap_unchecked()(
            (*table).view as *mut tagMSIVIEW,
            ::core::ptr::null_mut::<MSIRECORD>(),
        );

        r = (*(*(*table).view).ops)
            .get_dimensions
            .unwrap_unchecked()(
            (*table).view as *mut tagMSIVIEW,
            &raw mut (*table).row_count,
            ::core::ptr::null_mut::<UINT>(),
        );
        if r != ERROR_SUCCESS {
            ERR!("failed to get table dimensions\n");
            return r;
        }

        /* each table must have at least one row */
        if (*table).row_count == 0 {
            return ERROR_SUCCESS;
        }

        table = (*table).next;
        if table.is_null() {
            break;
        }
    }

    ordered_tables = ordertables(wv);

    rows = malloc(
        ((*wv).table_count as size_t).wrapping_mul(::core::mem::size_of::<UINT>() as size_t),
    ) as *mut UINT;
    i = 0;
    while i < (*wv).table_count {
        *rows.offset(i as isize) = (INVALID_ROW_INDEX) as u32;
        i = i.wrapping_add(1);
    }

    r = check_condition(wv, record, ordered_tables, rows);

    if !(*wv).order_info.is_null() {
        (*(*wv).order_info).error = ERROR_SUCCESS;
    }

    qsort(
        (*wv).reorder as *mut ::core::ffi::c_void,
        (*wv).row_count as size_t,
        ::core::mem::size_of::<*mut row_entry>() as size_t,
        Some(
            compare_entry
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );

    if !(*wv).order_info.is_null() {
        r = (*(*wv).order_info).error;
    }

    free(rows as *mut ::core::ffi::c_void);
    free(ordered_tables as *mut ::core::ffi::c_void);
    return r;
}

unsafe extern "C" fn WHERE_close(mut view: *mut tagMSIVIEW) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = (*wv).tables;
    if table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    loop {
        (*(*(*table).view).ops)
            .close
            .unwrap_unchecked()((*table).view as *mut tagMSIVIEW);
        table = (*table).next;
        if table.is_null() {
            break;
        }
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn WHERE_get_dimensions(
    mut view: *mut tagMSIVIEW,
    mut rows: *mut UINT,
    mut cols: *mut UINT,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    WINE_TRACE!("%p %p %p\n", wv, rows, cols);
    if (*wv).tables.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if !rows.is_null() {
        if (*wv).reorder.is_null() {
            return ERROR_FUNCTION_FAILED as UINT;
        }
        *rows = (*wv).row_count;
    }
    if !cols.is_null() {
        *cols = (*wv).col_count;
    }
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn WHERE_get_column_info(
    mut view: *mut tagMSIVIEW,
    mut n: UINT,
    mut name: *mut LPCWSTR,
    mut type_0: *mut UINT,
    mut temporary: *mut BOOL,
    mut table_name: *mut LPCWSTR,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = core::ptr::null_mut::<join_table>();

    if (*wv).tables.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    table = find_table(wv, n, core::ptr::addr_of_mut!(n));
    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    return (*(*(*table).view).ops)
        .get_column_info
        .unwrap_unchecked()(
        (*table).view as *mut tagMSIVIEW,
        n,
        name,
        type_0,
        temporary,
        table_name,
    );
}

unsafe extern "C" fn join_find_row(
    wv: *mut MSIWHEREVIEW,
    rec: *mut MSIRECORD,
    row: *mut UINT,
) -> UINT {
    let mut str: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut r: UINT;
    let mut i: UINT;
    let mut id: UINT = 0;
    let mut data: UINT = 0;

    str = MSI_RecordGetString(rec, 1 as UINT) as LPCWSTR;
    r = msi_string2id(
        (*(*wv).db).strings as *const string_table,
        str as *const WCHAR,
        -(1 as ::core::ffi::c_int),
        core::ptr::addr_of_mut!(id),
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }

    i = 0 as UINT;
    while i < (*wv).row_count {
        WHERE_fetch_int(
            core::ptr::addr_of_mut!((*wv).view),
            i,
            1 as UINT,
            core::ptr::addr_of_mut!(data),
        );

        if data == id {
            *row = i;
            return ERROR_SUCCESS as UINT;
        }
        i = i.wrapping_add(1);
    }

    return ERROR_FUNCTION_FAILED as UINT;
}

unsafe extern "C" fn join_modify_update(view: *mut tagMSIVIEW, rec: *mut MSIRECORD) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut r: UINT;
    let mut row: UINT = 0;
    let mut i: UINT;
    let mut mask: UINT = 0;
    let mut current: *mut MSIRECORD = core::ptr::null_mut();

    r = join_find_row(wv, rec, core::ptr::addr_of_mut!(row));
    if r != ERROR_SUCCESS {
        return r;
    }

    r = msi_view_get_row((*wv).db, view, row, core::ptr::addr_of_mut!(current));
    if r != ERROR_SUCCESS {
        return r;
    }

    assert!(MSI_RecordGetFieldCount(rec) == MSI_RecordGetFieldCount(current));

    i = MSI_RecordGetFieldCount(rec);
    while i > 0 {
        if MSI_RecordsAreFieldsEqual(rec, current, i) == 0 {
            mask |= 1 << i.wrapping_sub(1);
        }
        i = i.wrapping_sub(1);
    }
    msiobj_release(core::ptr::addr_of_mut!((*current).hdr));

    return WHERE_set_row(view, row, rec, mask);
}

unsafe extern "C" fn WHERE_modify(
    view: *mut tagMSIVIEW,
    eModifyMode: MSIMODIFY,
    rec: *mut MSIRECORD,
    mut row: UINT,
) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let table: *mut join_table = (*wv).tables;
    let mut r: UINT;

    if table.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    if (*table).next.is_null() {
        let mut rows: *mut UINT = core::ptr::null_mut::<UINT>();

        if find_row(wv, row, core::ptr::addr_of_mut!(rows)) == ERROR_SUCCESS as UINT {
            row = *rows.offset(0 as isize);
        } else {
            row = -(1 as ::core::ffi::c_int) as UINT;
        }

        return (*(*(*table).view).ops)
            .modify
            .unwrap_unchecked()(
            (*table).view as *mut tagMSIVIEW,
            eModifyMode,
            rec,
            row,
        );
    }

    match eModifyMode as ::core::ffi::c_int {
        MSIMODIFY_UPDATE => return join_modify_update(view, rec),

        MSIMODIFY_ASSIGN
        | MSIMODIFY_DELETE
        | MSIMODIFY_INSERT
        | MSIMODIFY_INSERT_TEMPORARY
        | MSIMODIFY_MERGE
        | MSIMODIFY_REPLACE
        | MSIMODIFY_SEEK
        | MSIMODIFY_VALIDATE
        | MSIMODIFY_VALIDATE_DELETE
        | MSIMODIFY_VALIDATE_FIELD
        | MSIMODIFY_VALIDATE_NEW => {
            r = ERROR_FUNCTION_FAILED as UINT;
        }

        MSIMODIFY_REFRESH => {
            r = ERROR_CALL_NOT_IMPLEMENTED as UINT;
        }

        _ => {
            WARN!(
                "%p %d %p %u - unknown mode\n",
                view,
                eModifyMode as ::core::ffi::c_int,
                rec,
                row
            );
            r = ERROR_INVALID_PARAMETER as UINT;
        }
    }

    return r;
}

unsafe extern "C" fn WHERE_delete(view: *mut tagMSIVIEW) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let mut table: *mut join_table = (*wv).tables;

    while !table.is_null() {
        let mut next: *mut join_table = core::ptr::null_mut::<join_table>();
        (*(*(*table).view).ops)
            .delete
            .unwrap_unchecked()((*table).view);
        (*table).view = core::ptr::null_mut::<MSIVIEW>();
        next = (*table).next;
        free(table as *mut core::ffi::c_void);
        table = next;
    }
    (*wv).tables = core::ptr::null_mut::<join_table>();
    (*wv).table_count = 0;

    free_reorder(wv);

    free((*wv).order_info as *mut core::ffi::c_void);
    (*wv).order_info = core::ptr::null_mut::<MSIORDERINFO>();

    msiobj_release(core::ptr::addr_of_mut!((*(*wv).db).hdr));
    free(wv as *mut core::ffi::c_void);

    return ERROR_SUCCESS;
}

unsafe extern "C" fn WHERE_sort(view: *mut tagMSIVIEW, columns: *mut column_info) -> UINT {
    let wv: *mut MSIWHEREVIEW = view as *mut MSIWHEREVIEW;
    let table: *mut join_table = (*wv).tables;
    let mut column: *mut column_info = columns;
    let mut orderinfo: *mut MSIORDERINFO = core::ptr::null_mut::<MSIORDERINFO>();
    let mut r: UINT = 0;
    let mut count: UINT = 0;
    let mut i: UINT;

    if table.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    while !column.is_null() {
        count = count.wrapping_add(1);
        column = (*column).next as *mut column_info;
    }

    if count == 0 {
        return ERROR_SUCCESS;
    }

    orderinfo = malloc(
        (FIELD_OFFSET!(MSIORDERINFO, columns[count as usize]) as usize) as size_t,
    ) as *mut MSIORDERINFO;
    if orderinfo.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    (*orderinfo).col_count = count;

    column = columns;

    'error: {
        i = 0;
        while i < count {
            let ec: *mut ext_column =
                (&raw mut (*orderinfo).columns as *mut ext_column).offset(i as isize);
            (*ec).unparsed.column = (*column).column;
            (*ec).unparsed.table = (*column).table;

            r = parse_column(wv, ec, core::ptr::null_mut::<UINT>());
            if r != ERROR_SUCCESS {
                break 'error;
            }
            i = i.wrapping_add(1);
        }

        (*wv).order_info = orderinfo;

        return ERROR_SUCCESS;
    }
    // error:
    free(orderinfo as *mut core::ffi::c_void);
    return r;
}

unsafe extern "C" fn WHERE_VerifyCondition(
    wv: *mut MSIWHEREVIEW,
    cond: *mut expr,
    valid: *mut UINT,
) -> UINT {
    let mut r: UINT = 0;

    'sw: {
        match ((*cond).type_) as u32 {
            EXPR_COLUMN => {
                let mut type_0: UINT = 0;

                *valid = FALSE;

                r = parse_column(wv, &raw mut (*cond).u.column, &raw mut type_0);
                if r != ERROR_SUCCESS {
                    break 'sw;
                }

                if type_0 & MSITYPE_STRING != 0 {
                    (*cond).type_ = (EXPR_COL_NUMBER_STRING as i32);
                } else if (type_0 & 0xff) == 4 {
                    (*cond).type_ = (EXPR_COL_NUMBER32 as i32);
                } else {
                    (*cond).type_ = (EXPR_COL_NUMBER as i32);
                }

                *valid = TRUE;
                break 'sw;
            }
            EXPR_COMPLEX => {
                r = WHERE_VerifyCondition(wv, (*cond).u.expr.left, valid);
                if r != ERROR_SUCCESS {
                    return r;
                }
                if *valid == 0 {
                    return ERROR_SUCCESS;
                }
                r = WHERE_VerifyCondition(wv, (*cond).u.expr.right, valid);
                if r != ERROR_SUCCESS {
                    return r;
                }

                /* check the type of the comparison */
                if (*(*cond).u.expr.left).type_ == (EXPR_SVAL as i32)
                    || (*(*cond).u.expr.left).type_ == (EXPR_COL_NUMBER_STRING as i32)
                    || (*(*cond).u.expr.right).type_ == (EXPR_SVAL as i32)
                    || (*(*cond).u.expr.right).type_ == (EXPR_COL_NUMBER_STRING as i32)
                {
                    match (*cond).u.expr.op {
                        OP_EQ | OP_NE => {}
                        _ => {
                            *valid = FALSE;
                            return ERROR_INVALID_PARAMETER;
                        }
                    }

                    /* FIXME: check we're comparing a string to a column */

                    (*cond).type_ = (EXPR_STRCMP as i32);
                }

                break 'sw;
            }
            EXPR_UNARY => {
                if (*(*cond).u.expr.left).type_ != (EXPR_COLUMN as i32) {
                    *valid = FALSE;
                    return ERROR_INVALID_PARAMETER;
                }
                r = WHERE_VerifyCondition(wv, (*cond).u.expr.left, valid);
                if r != ERROR_SUCCESS {
                    return r;
                }
                break 'sw;
            }
            EXPR_IVAL => {
                *valid = 1;
                (*cond).type_ = (EXPR_UVAL as i32);
                (*cond).u.uval = ((*cond).u.ival) as u32;
                break 'sw;
            }
            EXPR_WILDCARD => {
                *valid = 1;
                break 'sw;
            }
            EXPR_SVAL => {
                *valid = 1;
                break 'sw;
            }
            _ => {
                ERR!("Invalid expression type\n");
                *valid = 0;
                break 'sw;
            }
        }
    }

    return ERROR_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn WHERE_CreateView(
    db: *mut MSIDATABASE,
    view: *mut *mut MSIVIEW,
    mut tables: LPWSTR,
    cond: *mut expr,
) -> UINT {
    let mut wv: *mut MSIWHEREVIEW = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut valid: UINT = 0;
    let mut ptr: *mut WCHAR = core::ptr::null_mut();

    wv = calloc(1, (core::mem::size_of::<MSIWHEREVIEW>()) as _)
        as *mut MSIWHEREVIEW;
    if wv.is_null() {
        return ERROR_FUNCTION_FAILED;
    }

    /* fill the structure */
    (*wv).view.ops = core::ptr::addr_of!(where_ops);
    msiobj_addref(core::ptr::addr_of_mut!((*db).hdr));
    (*wv).db = db;
    (*wv).cond = cond;

    'end: {
        while *tables != 0 {
            let mut table: *mut join_table = core::ptr::null_mut();

            ptr = wcschr(tables as *const WCHAR, (' ' as u16)) as *mut WCHAR;
            if !ptr.is_null() {
                *ptr = 0;
            }

            table = malloc(core::mem::size_of::<join_table>()) as *mut join_table;
            if table.is_null() {
                r = ERROR_OUTOFMEMORY;
                break 'end;
            }

            r = TABLE_CreateView(db, tables as LPCWSTR, core::ptr::addr_of_mut!((*table).view));
            if r != ERROR_SUCCESS {
                WARN!("can't create table: %s\n", debugstr_w(tables as *const WCHAR));
                free(table as *mut core::ffi::c_void);
                r = ERROR_BAD_QUERY_SYNTAX;
                break 'end;
            }

            r = (*(*(*table).view).ops)
                .get_dimensions
                .unwrap_unchecked()(
                (*table).view as *mut tagMSIVIEW,
                core::ptr::null_mut::<UINT>(),
                core::ptr::addr_of_mut!((*table).col_count),
            );
            if r != ERROR_SUCCESS {
                ERR!("can't get table dimensions\n");
                (*(*(*table).view).ops)
                    .delete
                    .unwrap_unchecked()((*table).view as *mut tagMSIVIEW);
                free(table as *mut core::ffi::c_void);
                break 'end;
            }

            (*wv).col_count = (*wv).col_count.wrapping_add((*table).col_count);
            let fresh = (*wv).table_count;
            (*wv).table_count = fresh.wrapping_add(1);
            (*table).table_index = fresh;

            (*table).next = (*wv).tables;
            (*wv).tables = table;

            if ptr.is_null() {
                break;
            }

            tables = ptr.add(1 as usize) as LPWSTR;
        }

        if !cond.is_null() {
            r = WHERE_VerifyCondition(wv, cond, core::ptr::addr_of_mut!(valid));
            if r != ERROR_SUCCESS {
                break 'end;
            }
            if valid == 0 {
                r = ERROR_FUNCTION_FAILED;
                break 'end;
            }
        }

        *view = wv as *mut MSIVIEW;

        return ERROR_SUCCESS;
    }

    // end:
    WHERE_delete(core::ptr::addr_of_mut!((*wv).view));

    return r;
}
