use crate::msi::handle::MsiCloseHandle;
use crate::msi::handle::alloc_msi_remote_handle;
use crate::msi::handle::alloc_msihandle;
use crate::msi::handle::alloc_msiobject;
use crate::msi::handle::msi_get_remote;
use crate::msi::install::msi_strncpyW;
use crate::msi::install::msi_strncpyWtoA;
use crate::msi::handle::msihandle2msiinfo;
use crate::msi::handle::msiobj_addref;
use crate::msi::handle::msiobj_lock;
use crate::msi::handle::msiobj_release;
use crate::msi::handle::msiobj_unlock;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_4B5AB02B4D78: [u16; 46] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x0060, 0x005F, 0x0043, 0x006F, 0x006C, 0x0075,
    0x006D, 0x006E, 0x0073, 0x0060, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052, 0x0045,
    0x0020, 0x0060, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0060, 0x0020, 0x003D,
    0x0020, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// `#define COBJMACROS` has no value and no constant form, so it is omitted.
// `WINE_DEFAULT_DEBUG_CHANNEL(msi);` expands to a debug-channel declaration, not a Rust item, so it is omitted.

#[repr(C)]
pub struct primary_key_record_info {
    pub n: DWORD,
    pub rec: *mut MSIRECORD,
}

pub type Pprimary_key_record_info = *mut primary_key_record_info;

unsafe extern "C" fn MSI_CloseView(mut arg: *mut MSIOBJECTHDR) {
    let mut query: *mut MSIQUERY = arg as *mut MSIQUERY;
    let mut ptr: *mut list = core::ptr::null_mut::<list>();
    let mut t: *mut list = core::ptr::null_mut::<list>();
    if !(*query).view.is_null() && (*(*(*query).view).ops).delete.is_some() {
        (*(*(*query).view).ops)
            .delete
            .unwrap_unchecked()((*query).view as *mut tagMSIVIEW);
    }
    msiobj_release(core::ptr::addr_of_mut!((*(*query).db).hdr));
    ptr = (*query).mem.next;
    t = (*ptr).next;
    while ptr != core::ptr::addr_of_mut!((*query).mem) {
        free(ptr as *mut core::ffi::c_void);
        ptr = t;
        t = (*ptr).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn VIEW_find_column(mut table: *mut MSIVIEW, mut name: LPCWSTR, mut table_name: LPCWSTR, mut n: *mut UINT) -> UINT {
    let mut col_name: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut haystack_table_name: LPCWSTR = core::ptr::null::<WCHAR>();
    let mut i: UINT = 0;
    let mut count: UINT = 0;
    let mut r: UINT = 0;
    r = (*(*table).ops).get_dimensions.unwrap_unchecked()(
        table as *mut tagMSIVIEW,
        core::ptr::null_mut::<UINT>(),
        core::ptr::addr_of_mut!(count),
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    i = 1 as UINT;
    while i <= count {
        let mut x: INT = 0;
        r = (*(*table).ops).get_column_info.unwrap_unchecked()(
            table as *mut tagMSIVIEW,
            i,
            core::ptr::addr_of_mut!(col_name),
            core::ptr::null_mut::<UINT>(),
            core::ptr::null_mut::<BOOL>(),
            core::ptr::addr_of_mut!(haystack_table_name),
        );
        if r != ERROR_SUCCESS as UINT {
            return r;
        }
        x = wcscmp(name as *const wchar_t, col_name as *const wchar_t) as INT;
        if !table_name.is_null() {
            x |= wcscmp(
                table_name as *const wchar_t,
                haystack_table_name as *const wchar_t,
            ) as INT;
        }
        if x == 0 {
            *n = i;
            return ERROR_SUCCESS as UINT;
        }
        i = i.wrapping_add(1);
    }
    return ERROR_INVALID_PARAMETER as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseOpenViewA(
    hdb: MSIHANDLE,
    szQuery: *const i8,
    phView: *mut MSIHANDLE,
) -> UINT {
    let mut r: UINT = 0;
    let mut szwQuery: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    TRACE!("%lu, %s, %p\n", hdb, debugstr_a(szQuery), phView);
    if !szQuery.is_null() {
        szwQuery = strdupAtoW(szQuery as LPCSTR) as *mut WCHAR;
        if szwQuery.is_null() {
            return ERROR_FUNCTION_FAILED;
        }
    } else {
        szwQuery = core::ptr::null_mut::<WCHAR>();
    }
    r = MsiDatabaseOpenViewW(hdb, szwQuery as LPCWSTR, phView);
    free(szwQuery as *mut ::core::ffi::c_void);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_DatabaseOpenViewW(db: *mut MSIDATABASE, szQuery: LPCWSTR, pView: *mut *mut MSIQUERY) -> UINT {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut r: UINT;

    /* pre allocate a handle to hold a pointer to the view */
    query = alloc_msiobject(
        MSIHANDLETYPE_VIEW as UINT,
        ::core::mem::size_of::<MSIQUERY>() as UINT,
        Some(MSI_CloseView as unsafe extern "C" fn(*mut MSIOBJECTHDR) -> ()),
    ) as *mut MSIQUERY;
    if query.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }

    msiobj_addref(core::ptr::addr_of_mut!((*db).hdr));
    (*query).db = db;
    list_init(core::ptr::addr_of_mut!((*query).mem));

    r = MSI_ParseSQL(
        db,
        szQuery as LPCWSTR,
        core::ptr::addr_of_mut!((*query).view),
        core::ptr::addr_of_mut!((*query).mem),
    );
    if r == ERROR_SUCCESS as UINT {
        msiobj_addref(core::ptr::addr_of_mut!((*query).hdr));
        *pView = query;
    }

    msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_OpenQuery_v(
    mut db: *mut MSIDATABASE,
    mut view: *mut *mut MSIQUERY,
    mut fmt: LPCWSTR,
    ap_list: *mut ::core::ffi::c_void,
) -> UINT {
    let mut r: UINT = 0;
    let mut size: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
    let mut res: ::core::ffi::c_int = 0;
    let mut query: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    loop {
        let mut va: va_list = *(ap_list as *mut va_list);
        query = malloc(
            (size as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize),
        ) as LPWSTR;

        res = vswprintf(
            query as *mut WCHAR,
            size as usize,
            fmt as *const WCHAR,
            va,
        );

        if res == -(1 as ::core::ffi::c_int) {
            size *= 2 as ::core::ffi::c_int;
        } else if res >= size {
            size = res + 1 as ::core::ffi::c_int;
        } else {
            break;
        }
        free(query as *mut ::core::ffi::c_void);
    }
    r = MSI_DatabaseOpenViewW(db, query as *const WCHAR, view);
    free(query as *mut ::core::ffi::c_void);
    return r;
}


#[no_mangle]
pub unsafe extern "C" fn MSI_IterateRecords(view: *mut MSIQUERY, count: LPDWORD, func: record_func, param: LPVOID) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT;
    let mut n: UINT = 0;
    let mut max: UINT = 0;

    r = MSI_ViewExecute(view, core::ptr::null_mut());
    if r != ERROR_SUCCESS {
        return r;
    }

    if !count.is_null() {
        max = *count as UINT;
    }

    /* iterate a query */
    n = 0;
    while max == 0 || n < max {
        r = MSI_ViewFetch(view, core::ptr::addr_of_mut!(rec));
        if r != ERROR_SUCCESS {
            break;
        }
        if func.is_some() {
            r = (func.unwrap_unchecked())(rec, param);
        }
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        if r != ERROR_SUCCESS {
            break;
        }
        n = n.wrapping_add(1);
    }

    MSI_ViewClose(view);

    if !count.is_null() {
        *count = n as DWORD;
    }

    if r == ERROR_NO_MORE_ITEMS {
        r = ERROR_SUCCESS;
    }

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_QueryGetRecord_v(mut db: *mut MSIDATABASE, mut fmt: LPCWSTR, ap_list: *mut ::core::ffi::c_void) -> *mut MSIRECORD {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut view: *mut MSIQUERY = core::ptr::null_mut();
    let mut r: UINT = 0;
    let mut size: c_int = 100 as c_int;
    let mut res: c_int;
    let mut query: LPWSTR;

    /* construct the string */
    loop {
        let mut va: va_list = *(ap_list as *mut va_list);
        query = malloc((size as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as LPWSTR;


        res = vswprintf(query as *mut WCHAR, size as size_t, fmt as *const WCHAR, va);

        if res == -1 {
            size *= 2 as c_int;
        } else if res >= size {
            size = res + 1 as c_int;
        } else {
            break;
        }
        free(query as *mut c_void);
    }
    /* perform the query */
    r = MSI_DatabaseOpenViewW(db, query as *const WCHAR, &raw mut view);
    free(query as *mut c_void);

    if r == ERROR_SUCCESS as UINT {
        MSI_ViewExecute(view, core::ptr::null_mut());
        MSI_ViewFetch(view, &raw mut rec);
        MSI_ViewClose(view);
        msiobj_release(&raw mut (*view).hdr);
    }
    return rec;
}



#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseOpenViewW(
    mut hdb: MSIHANDLE,
    mut szQuery: LPCWSTR,
    mut phView: *mut MSIHANDLE,
) -> UINT {
    let mut db: *mut MSIDATABASE = core::ptr::null_mut::<MSIDATABASE>();
    let mut query: *mut MSIQUERY = core::ptr::null_mut::<MSIQUERY>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%s %p\n", debugstr_w(szQuery as *const WCHAR), phView);
    if phView.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if szQuery.is_null() {
        return ERROR_BAD_QUERY_SYNTAX as UINT;
    }
    db = msihandle2msiinfo(hdb, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
    if db.is_null() {
        let mut remote: MSIHANDLE = 0;
        let mut remote_view: MSIHANDLE = 0;
        remote = msi_get_remote(hdb);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_DatabaseOpenView_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut ret,
            remote,
            szQuery,
            &raw mut remote_view,
        ) == 0
        {
            ret = code as UINT;
        }
        if ret == 0 {
            *phView = alloc_msi_remote_handle(remote_view);
        }
        return ret;
    }
    ret = MSI_DatabaseOpenViewW(db, szQuery as *const WCHAR, &raw mut query);
    if ret == ERROR_SUCCESS as UINT {
        *phView = alloc_msihandle(&raw mut (*query).hdr);
        if *phView == 0 {
            ret = ERROR_NOT_ENOUGH_MEMORY as UINT;
        }
        msiobj_release(&raw mut (*query).hdr);
    }
    msiobj_release(&raw mut (*db).hdr);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn msi_view_refresh_row(mut db: *mut MSIDATABASE, mut view: *mut MSIVIEW, mut row: UINT, mut rec: *mut MSIRECORD) -> UINT {
    let mut row_count: UINT = 0 as UINT;
    let mut col_count: UINT = 0 as UINT;
    let mut i: UINT = 0;
    let mut ival: UINT = 0;
    let mut ret: UINT = 0;
    let mut type_: UINT = 0;
    ret = (*(*view).ops)
        .get_dimensions
        .unwrap_unchecked()(
        view,
        core::ptr::addr_of_mut!(row_count),
        core::ptr::addr_of_mut!(col_count),
    );
    if ret != 0 {
        return ret;
    }
    if col_count == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    i = 1 as UINT;
    while i <= col_count {
        ret = (*(*view).ops)
            .get_column_info
            .unwrap_unchecked()(
            view,
            i,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(type_),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if ret != 0 {
            ERR!("Error getting column type for %d\n", i);
        } else if MSITYPE_IS_BINARY!(type_) != false {
            let mut stm: *mut IStream = core::ptr::null_mut();
            ret = (*(*view).ops)
                .fetch_stream
                .unwrap_unchecked()(
                view,
                row,
                i,
                core::ptr::addr_of_mut!(stm),
            );
            if ret == (ERROR_SUCCESS as UINT) && !stm.is_null() {
                MSI_RecordSetIStream(rec, i, stm);
                IStream_Release(stm);
            } else {
                WARN!("failed to get stream\n");
            }
        } else {
            ret = (*(*view).ops).fetch_int.unwrap_unchecked()(
                view,
                row,
                i,
                core::ptr::addr_of_mut!(ival),
            );
            if ret != 0 {
                ERR!("Error fetching data for %d\n", i);
            } else {
                if type_ & (MSITYPE_VALID as UINT) == 0 {
                    ERR!("Invalid type!\n");
                }
                if type_ & (MSITYPE_STRING as UINT) != 0 {
                    let mut len: i32 = 0;
                    let mut sval: *const WCHAR =
                        msi_string_lookup((*db).strings as *const _, ival, core::ptr::addr_of_mut!(len));
                    msi_record_set_string(rec, i, sval, len);
                } else {
                    if (type_ & (MSI_DATASIZEMASK as UINT)) == (2 as UINT) {
                        MSI_RecordSetInteger(
                            rec,
                            i,
                            (if ival != 0 {
                                ival.wrapping_sub(
                                    (1 as UINT)
                                        << (15 as UINT),
                                )
                            } else {
                                MSI_NULL_INTEGER as UINT
                            }) as i32,
                        );
                    } else {
                        MSI_RecordSetInteger(
                            rec,
                            i,
                            ival.wrapping_sub(
                                (1 as UINT)
                                    << (31 as UINT),
                            ) as i32,
                        );
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn msi_view_get_row(db: *mut MSIDATABASE, view: *mut MSIVIEW, row: UINT, rec: *mut *mut MSIRECORD) -> UINT {
    let mut row_count: UINT = 0;
    let mut col_count: UINT = 0;
    let mut r: UINT;
    let mut object: *mut MSIRECORD;

    r = (*(*view).ops)
        .get_dimensions
        .unwrap_unchecked()(
        view as *mut tagMSIVIEW,
        core::ptr::addr_of_mut!(row_count),
        core::ptr::addr_of_mut!(col_count),
    );
    if r != 0 {
        return r;
    }

    if row >= row_count {
        return ERROR_NO_MORE_ITEMS;
    }

    object = MSI_CreateRecord(col_count);
    if object.is_null() {
        return ERROR_OUTOFMEMORY;
    }

    r = msi_view_refresh_row(db, view, row, object);
    if r != 0 {
        msiobj_release(core::ptr::addr_of_mut!((*object).hdr));
    } else {
        *rec = object;
    }

    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ViewFetch(mut query: *mut MSIQUERY, mut prec: *mut *mut MSIRECORD) -> UINT {
    let mut view: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    let mut r: UINT = 0;
    WINE_TRACE!("%p %p\n", query, prec);
    view = (*query).view;
    if view.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = msi_view_get_row((*query).db, view, (*query).row, prec);
    if r == ERROR_SUCCESS as UINT {
        (*query).row = (*query).row.wrapping_add(1);
        (**prec).cookie = (query as ULONG_PTR) as UINT64;
        MSI_RecordSetInteger(*prec, 0 as UINT, 1 as ::core::ffi::c_int);
    } else if r == ERROR_NO_MORE_ITEMS as UINT {
        /* end of view; reset cursor to first row */
        (*query).row = 0 as UINT;
    }

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiViewFetch(hView: MSIHANDLE, record: *mut MSIHANDLE) -> UINT {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: UINT = 0;

    TRACE!("%lu, %p\n", hView, record);

    if record.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    *record = 0;

    query = msihandle2msiinfo(hView, MSIHANDLETYPE_VIEW) as *mut MSIQUERY;
    if query.is_null() {
        let mut wire_rec: *mut wire_record = core::ptr::null_mut();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hView);
        if remote == 0 {
            return ERROR_INVALID_HANDLE;
        }

        {
            let mut code: DWORD = 0;

            if remote_ViewFetch_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(ret),
                remote,
                core::ptr::addr_of_mut!(wire_rec),
            ) == 0
            {
                ret = code as UINT;
            }
        }

        if ret == 0 {
            ret = unmarshal_record(wire_rec, record);
            free_remote_record(wire_rec);
        }
        return ret;
    }

    ret = MSI_ViewFetch(query, core::ptr::addr_of_mut!(rec));
    if ret == ERROR_SUCCESS {
        *record = alloc_msihandle(core::ptr::addr_of_mut!((*rec).hdr));
        if *record == 0 {
            ret = ERROR_NOT_ENOUGH_MEMORY;
        }
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }
    msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ViewClose(mut query: *mut MSIQUERY) -> UINT {
    let mut view: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p\n", query);
    view = (*query).view;
    if view.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if (*(*view).ops).close.is_none() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    return (*(*view).ops).close.unwrap_unchecked()(view as *mut tagMSIVIEW);
}

#[no_mangle]
pub unsafe extern "system" fn MsiViewClose(mut hView: MSIHANDLE) -> UINT {
    let mut query: *mut MSIQUERY = ::core::ptr::null_mut::<MSIQUERY>();
    let mut ret: UINT = 0;
    WINE_TRACE!("%lu\n", hView);
    query = msihandle2msiinfo(hView, MSIHANDLETYPE_VIEW as UINT) as *mut MSIQUERY;
    if query.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hView);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_ViewClose_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut ret,
            remote,
        ) == 0
        {
            ret = code as UINT;
        }
        return ret;
    }
    ret = MSI_ViewClose(query);
    msiobj_release(&raw mut (*query).hdr);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ViewExecute(mut query: *mut MSIQUERY, mut rec: *mut MSIRECORD) -> UINT {
    let mut view: *mut MSIVIEW = core::ptr::null_mut::<MSIVIEW>();
    WINE_TRACE!("%p %p\n", query, rec);
    view = (*query).view;
    if view.is_null() {
        return ERROR_FUNCTION_FAILED;
    }
    if (*(*view).ops).execute.is_none() {
        return ERROR_FUNCTION_FAILED;
    }
    (*query).row = 0;
    return (*(*view).ops).execute.unwrap_unchecked()(
        view as *mut tagMSIVIEW,
        rec,
    );
}

#[no_mangle]
pub unsafe extern "system" fn MsiViewExecute(hView: MSIHANDLE, hRec: MSIHANDLE) -> UINT {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut ret: UINT = 0;

    if hRec != 0 {
        rec = msihandle2msiinfo(hRec, MSIHANDLETYPE_RECORD) as *mut MSIRECORD;
        if rec.is_null() {
            return ERROR_INVALID_HANDLE as UINT;
        }
    }

    query = msihandle2msiinfo(hView, MSIHANDLETYPE_VIEW) as *mut MSIQUERY;
    if query.is_null() {
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hView);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        {
            let mut code: DWORD = 0;

            if remote_ViewExecute_guarded(
                Some(rpc_filter),
                &mut code,
                &mut ret,
                remote,
                if !rec.is_null() {
                    core::ptr::addr_of_mut!((*rec).count) as *mut wire_record
                } else {
                    core::ptr::null_mut::<wire_record>()
                },
            ) == 0
            {
                ret = code as UINT;
            }
        }

        if !rec.is_null() {
            msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        }
        return ret;
    }

    msiobj_lock(core::ptr::addr_of_mut!((*rec).hdr));
    ret = MSI_ViewExecute(query, rec);
    msiobj_unlock(core::ptr::addr_of_mut!((*rec).hdr));

    msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
    if !rec.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    }

    return ret;
}

unsafe extern "C" fn set_record_type_string(
    rec: *mut MSIRECORD,
    field: UINT,
    type_0: UINT,
    temporary: BOOL,
) -> UINT {
    let mut szType: [WCHAR; 0x10 as usize] = [0 as WCHAR; 0x10 as usize];

    if MSITYPE_IS_BINARY!(type_0) != false {
        szType[0 as usize] = 'v' as WCHAR;
    } else if (type_0 & MSITYPE_LOCALIZABLE) != 0 {
        szType[0 as usize] = 'l' as WCHAR;
    } else if (type_0 & MSITYPE_UNKNOWN) != 0 {
        szType[0 as usize] = 'f' as WCHAR;
    } else if (type_0 & MSITYPE_STRING) != 0 {
        if temporary != 0 {
            szType[0 as usize] = 'g' as WCHAR;
        } else {
            szType[0 as usize] = 's' as WCHAR;
        }
    } else {
        if temporary != 0 {
            szType[0 as usize] = 'j' as WCHAR;
        } else {
            szType[0 as usize] = 'i' as WCHAR;
        }
    }

    if (type_0 & MSITYPE_NULLABLE) != 0 {
        szType[0 as usize] &= !(0x20 as WCHAR);
    }

    swprintf(
        core::ptr::addr_of_mut!(szType[1 as usize]),
        (ARRAY_SIZE!(szType) - 1) as size_t,
        RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
        (type_0 & 0xff) as UINT,
    );

    return MSI_RecordSetStringW(rec, field, core::ptr::addr_of_mut!(szType) as *mut WCHAR as LPCWSTR);
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ViewGetColumnInfo(
    mut query: *mut MSIQUERY,
    mut info: MSICOLINFO,
    mut prec: *mut *mut MSIRECORD,
) -> UINT {
    let mut r: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut i: UINT = 0;
    let mut count: UINT = 0 as UINT;
    let mut type_0: UINT = 0;
    let mut rec: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut view: *mut MSIVIEW = (*query).view;
    let mut name: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut temporary: BOOL = 0;
    if view.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if (*(*view).ops).get_dimensions.is_none() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = (*(*view).ops)
        .get_dimensions
        .unwrap_unchecked()(
        view as *mut tagMSIVIEW,
        ::core::ptr::null_mut::<UINT>(),
        &raw mut count,
    );
    if r != ERROR_SUCCESS as UINT {
        return r;
    }
    if count == 0 {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    rec = MSI_CreateRecord(count);
    if rec.is_null() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    i = 0 as UINT;
    while i < count {
        name = ::core::ptr::null::<WCHAR>();
        r = (*(*view).ops)
            .get_column_info
            .unwrap_unchecked()(
            view as *mut tagMSIVIEW,
            i.wrapping_add(1 as UINT),
            &raw mut name,
            &raw mut type_0,
            &raw mut temporary,
            ::core::ptr::null_mut::<LPCWSTR>(),
        );
        if r == ERROR_SUCCESS as UINT {
            if info as ::core::ffi::c_uint == MSICOLINFO_NAMES as ::core::ffi::c_uint {
                MSI_RecordSetStringW(rec, i.wrapping_add(1 as UINT), name);
            } else {
                set_record_type_string(
                    rec,
                    i.wrapping_add(1 as UINT),
                    type_0,
                    temporary,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    *prec = rec;
    return ERROR_SUCCESS as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn MsiViewGetColumnInfo(
    mut hView: MSIHANDLE,
    mut info: MSICOLINFO,
    mut hRec: *mut MSIHANDLE,
) -> UINT {
    let mut query: *mut MSIQUERY = ::core::ptr::null_mut::<MSIQUERY>();
    let mut rec: *mut MSIRECORD = ::core::ptr::null_mut::<MSIRECORD>();
    let mut r: UINT = 0;
    WINE_TRACE!("%lu, %d, %p\n", hView, info as ::core::ffi::c_uint, hRec);
    if hRec.is_null() {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    if info as ::core::ffi::c_uint != MSICOLINFO_NAMES as ::core::ffi::c_uint
        && info as ::core::ffi::c_uint != MSICOLINFO_TYPES as ::core::ffi::c_uint
    {
        return ERROR_INVALID_PARAMETER as UINT;
    }
    query = msihandle2msiinfo(hView, MSIHANDLETYPE_VIEW as UINT) as *mut MSIQUERY;
    if query.is_null() {
        let mut wire_rec: *mut wire_record = ::core::ptr::null_mut::<wire_record>();
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hView);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_ViewGetColumnInfo_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut r,
            remote,
            info,
            &raw mut wire_rec,
        ) == 0
        {
            r = code as UINT;
        }
        if r == 0 {
            r = unmarshal_record(wire_rec, hRec);
            free_remote_record(wire_rec);
        }
        return r;
    }
    r = MSI_ViewGetColumnInfo(query, info, &raw mut rec);
    if r == ERROR_SUCCESS as UINT {
        *hRec = alloc_msihandle(&raw mut (*rec).hdr);
        if *hRec == 0 {
            r = ERROR_NOT_ENOUGH_MEMORY as UINT;
        }
        msiobj_release(&raw mut (*rec).hdr);
    }
    msiobj_release(&raw mut (*query).hdr);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_ViewModify(mut query: *mut MSIQUERY, mut mode: MSIMODIFY, mut rec: *mut MSIRECORD) -> UINT {
    let mut view: *mut MSIVIEW = ::core::ptr::null_mut::<MSIVIEW>();
    let mut r: UINT = 0;
    if query.is_null() || rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }
    view = (*query).view;
    if view.is_null() || (*(*view).ops).modify.is_none() {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    if mode as ::core::ffi::c_int == MSIMODIFY_UPDATE as ::core::ffi::c_int
        && (*rec).cookie != (query as ULONG_PTR) as _
    {
        return ERROR_FUNCTION_FAILED as UINT;
    }
    r = (*(*view).ops).modify.unwrap_unchecked()(
        view as *mut tagMSIVIEW,
        mode,
        rec,
        (*query).row.wrapping_sub(1 as UINT),
    );
    if mode as ::core::ffi::c_int == MSIMODIFY_DELETE as ::core::ffi::c_int
        && r == ERROR_SUCCESS as UINT
    {
        (*query).row = (*query).row.wrapping_sub(1);
    }
    return r;
}
#[no_mangle]
pub unsafe extern "system" fn MsiViewModify(hView: MSIHANDLE, eModifyMode: MSIMODIFY, hRecord: MSIHANDLE) -> UINT {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut r: UINT = ERROR_FUNCTION_FAILED;

    TRACE!("%lu, %#x, %lu\n", hView, eModifyMode as i32, hRecord);

    rec = msihandle2msiinfo(hRecord, MSIHANDLETYPE_RECORD) as *mut MSIRECORD;

    if rec.is_null() {
        return ERROR_INVALID_HANDLE;
    }

    query = msihandle2msiinfo(hView, MSIHANDLETYPE_VIEW) as *mut MSIQUERY;
    if query.is_null() {
        let mut wire_refreshed: *mut wire_record = core::ptr::null_mut::<wire_record>();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hView);
        if remote == 0 {
            return ERROR_INVALID_HANDLE;
        }

        {
            let mut code: DWORD = 0;

            if remote_ViewModify_guarded(
                Some(rpc_filter),
                core::ptr::addr_of_mut!(code),
                core::ptr::addr_of_mut!(r),
                remote,
                eModifyMode,
                core::ptr::addr_of_mut!((*rec).count) as *mut wire_record,
                core::ptr::addr_of_mut!(wire_refreshed),
            ) == 0
            {
                r = code as UINT;
            }
        }

        if r == 0 && (eModifyMode == MSIMODIFY_REFRESH || eModifyMode == MSIMODIFY_SEEK) {
            r = copy_remote_record(wire_refreshed, hRecord);
            free_remote_record(wire_refreshed);
        }

        msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
        return r;
    }

    r = MSI_ViewModify(query, eModifyMode, rec);

    msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiViewGetErrorW(
    handle: MSIHANDLE,
    buffer: *mut WCHAR,
    buflen: *mut DWORD,
) -> MSIDBERROR {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut column: *const WCHAR = core::ptr::null();
    let mut r: MSIDBERROR = MSIDBERROR_NOERROR;
    WINE_TRACE!("%lu, %p, %p\n", handle, buffer, buflen);

    if buflen.is_null() {
        return MSIDBERROR_INVALIDARG;
    }

    query = msihandle2msiinfo(handle, MSIHANDLETYPE_VIEW as UINT) as *mut MSIQUERY;
    if query.is_null() {
        let mut remote_column: *mut WCHAR = core::ptr::null_mut();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(handle);
        if remote == 0 {
            return MSIDBERROR_INVALIDARG;
        }

        if *buflen == 0 {
            return MSIDBERROR_FUNCTIONERROR;
        }

        let mut code: DWORD = 0;
        if remote_ViewGetError_guarded(
            Some(rpc_filter),
            core::ptr::addr_of_mut!(code),
            core::ptr::addr_of_mut!(r),
            remote,
            core::ptr::addr_of_mut!(remote_column),
        ) == 0
        {
            r = code as MSIDBERROR;
        }

        if msi_strncpyW(
            if !remote_column.is_null() {
                remote_column as *const WCHAR
            } else {
                RUSTCONV_WSTR_96A296D224F2.as_ptr()
            },
            -(1),
            buffer,
            buflen,
        ) == ERROR_MORE_DATA as UINT
        {
            r = MSIDBERROR_MOREDATA;
        }

        if !remote_column.is_null() {
            midl_user_free(remote_column as *mut ::core::ffi::c_void);
        }

        return r;
    }

    r = (*(*query).view).error;
    if r as u64 != 0 {
        column = (*(*query).view).error_column;
    } else {
        column = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }

    if msi_strncpyW(column, -(1), buffer, buflen)
        == ERROR_MORE_DATA as UINT
    {
        r = MSIDBERROR_MOREDATA;
    }

    msiobj_release(core::ptr::addr_of_mut!((*query).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiViewGetErrorA(handle: MSIHANDLE, buffer: *mut i8, buflen: *mut DWORD) -> MSIDBERROR {
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut column: *const WCHAR = core::ptr::null();
    let mut r: MSIDBERROR = 0;

    TRACE!("%lu, %p, %p\n", handle, buffer, buflen);

    if buflen.is_null() {
        return MSIDBERROR_INVALIDARG;
    }

    query = msihandle2msiinfo(handle, MSIHANDLETYPE_VIEW) as *mut MSIQUERY;
    if query.is_null() {
        let mut remote_column: *mut WCHAR = core::ptr::null_mut();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(handle);
        if remote == 0 {
            return MSIDBERROR_INVALIDARG;
        }

        if *buflen == 0 {
            return MSIDBERROR_FUNCTIONERROR;
        }

        {
            let mut code: DWORD = 0;

            if remote_ViewGetError_guarded(Some(rpc_filter), &raw mut code, &raw mut r, remote, &raw mut remote_column) == 0 {
                r = code as MSIDBERROR;
            }
        }

        if msi_strncpyWtoA(
            if !remote_column.is_null() { remote_column as *const WCHAR } else { RUSTCONV_WSTR_96A296D224F2.as_ptr() },
            -1,
            buffer,
            buflen,
            (FALSE) as BOOL,
        ) == ERROR_MORE_DATA
        {
            r = MSIDBERROR_MOREDATA;
        }

        if !remote_column.is_null() {
            midl_user_free(remote_column as *mut core::ffi::c_void);
        }

        return r;
    }

    r = (*(*query).view).error;
    if r != 0 {
        column = (*(*query).view).error_column;
    } else {
        column = RUSTCONV_WSTR_96A296D224F2.as_ptr();
    }

    if msi_strncpyWtoA(column, -1, buffer, buflen, (FALSE) as BOOL) == ERROR_MORE_DATA {
        r = MSIDBERROR_MOREDATA;
    }

    msiobj_release(&raw mut (*query).hdr);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiGetLastErrorRecord() -> MSIHANDLE {
    // FIXME("\n");
    0
}
#[no_mangle]
pub unsafe extern "C" fn MSI_DatabaseApplyTransformW(db: *mut MSIDATABASE, transform: LPCWSTR, error_cond: ::core::ffi::c_int) -> UINT {
    let mut hr: HRESULT = 0;
    let mut ret: UINT = ERROR_FUNCTION_FAILED as UINT;
    let mut stg: *mut IStorage = core::ptr::null_mut();
    let mut stat: STATSTG = core::mem::zeroed();

    if *transform == (':' as u16) {
        hr = IStorage_OpenStorage(
            (*db).storage,
            transform.offset(1 as isize),
            core::ptr::null_mut(),
            STGM_SHARE_EXCLUSIVE as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            core::ptr::addr_of_mut!(stg),
        );
        if hr < 0 as HRESULT {
            WARN!("failed to open substorage transform %#lx\n", hr);
            return ERROR_FUNCTION_FAILED as UINT;
        }
    } else {
        hr = StgOpenStorage(
            transform as *const OLECHAR,
            core::ptr::null_mut(),
            (STGM_DIRECT | STGM_READ | STGM_SHARE_DENY_WRITE) as DWORD,
            core::ptr::null_mut(),
            0 as DWORD,
            core::ptr::addr_of_mut!(stg),
        );
        if hr < 0 as HRESULT {
            WARN!("failed to open file transform %#lx\n", hr);
            return ERROR_FUNCTION_FAILED as UINT;
        }
    }

    hr = IStorage_Stat(
        stg,
        core::ptr::addr_of_mut!(stat),
        STATFLAG_NONAME as DWORD,
    );
    'end: {
        if hr < 0 as HRESULT {
            break 'end;
        }
        if !IsEqualGUID!(
            core::ptr::addr_of!(stat.clsid),
            core::ptr::addr_of!(CLSID_MsiTransform),
        ) {
            break 'end;
        }
        if TRACE_ON!(__wine_dbch_msi) != 0 {
            enum_stream_names(stg);
        }

        ret = msi_table_apply_transform(db, stg, error_cond);
    }

    IStorage_Release(stg);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseApplyTransformW(
    hdb: MSIHANDLE,
    transform: *const WCHAR,
    error_cond: i32,
) -> UINT {
    let mut db: *mut MSIDATABASE = core::ptr::null_mut();
    let mut r: UINT;
    if (error_cond & !(MSITRANSFORM_ERROR_VIEWTRANSFORM as i32)) != 0 {
        FIXME!("ignoring error conditions\n");
    }
    db = msihandle2msiinfo(hdb, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
    if db.is_null() {
        return ERROR_INVALID_HANDLE;
    }
    r = MSI_DatabaseApplyTransformW(db, transform, error_cond);
    msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseApplyTransformA(hdb: MSIHANDLE, transform: *const core::ffi::c_char, error_cond: core::ffi::c_int) -> UINT {
    let mut wstr: *mut WCHAR;
    let mut ret: UINT;

    wstr = strdupAtoW(transform as LPCSTR) as *mut WCHAR;
    if !transform.is_null() && wstr.is_null() {
        return ERROR_NOT_ENOUGH_MEMORY as UINT;
    }

    ret = MsiDatabaseApplyTransformW(hdb, wstr as *const WCHAR, error_cond);
    free(wstr as *mut core::ffi::c_void);
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseGenerateTransformA(
    hdb: MSIHANDLE,
    hdbref: MSIHANDLE,
    szTransformFile: *const i8,
    iReserved1: i32,
    iReserved2: i32,
) -> UINT {
    // FIXME( "%lu, %lu, %s, %d, %d\n", hdb, hdbref, debugstr_a(szTransformFile), iReserved1, iReserved2 );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseGenerateTransformW(
    hdb: MSIHANDLE,
    hdbref: MSIHANDLE,
    szTransformFile: *const WCHAR,
    iReserved1: i32,
    iReserved2: i32,
) -> UINT {
    // FIXME( "%lu, %lu, %s, %d, %d\n", hdb, hdbref, debugstr_w(szTransformFile), iReserved1, iReserved2 );
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseCommit(hdb: MSIHANDLE) -> UINT {
    let mut db: *mut MSIDATABASE;
    let mut r: UINT;

    db = msihandle2msiinfo(hdb, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
    if db.is_null() {
        let mut remote: MSIHANDLE;

        remote = msi_get_remote(hdb);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }

        WARN!("not allowed during a custom action!\n");

        return ERROR_SUCCESS as UINT;
    }

    if (*db).mode == MSI_OPEN_READONLY as UINT {
        msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
        return ERROR_SUCCESS as UINT;
    }

    /* FIXME: lock the database */

    r = msi_commit_streams(db);
    if r != ERROR_SUCCESS as UINT {
        ERR!("Failed to commit streams!\n");
    } else {
        r = MSI_CommitTables(db);
        if r != ERROR_SUCCESS as UINT {
            ERR!("Failed to commit tables!\n");
        }
    }

    /* FIXME: unlock the database */

    msiobj_release(core::ptr::addr_of_mut!((*db).hdr));

    if r == ERROR_SUCCESS as UINT {
        free((*db).deletefile as *mut core::ffi::c_void);
        (*db).deletefile = core::ptr::null_mut();
    }

    return r;
}

unsafe extern "C" fn primary_key_iterator(
    mut rec: *mut MSIRECORD,
    mut param: *mut ::core::ffi::c_void,
) -> UINT {
    let mut info: *mut primary_key_record_info = param as *mut primary_key_record_info;
    let mut name: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut table: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut type_: DWORD = 0;
    type_ = MSI_RecordGetInteger(rec, 4) as DWORD;
    if type_ & MSITYPE_KEY as DWORD != 0 {
        (*info).n = (*info).n.wrapping_add(1);
        if !(*info).rec.is_null() {
            if (*info).n == 1 as DWORD {
                table = MSI_RecordGetString(rec, 1) as LPCWSTR;
                MSI_RecordSetStringW((*info).rec, 0, table);
            }
            name = MSI_RecordGetString(rec, 3) as LPCWSTR;
            MSI_RecordSetStringW((*info).rec, (*info).n as UINT, name);
        }
    }
    return ERROR_SUCCESS as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_DatabaseGetPrimaryKeys(
    db: *mut MSIDATABASE,
    table: *const WCHAR,
    prec: *mut *mut MSIRECORD,
) -> UINT {
    let mut info: primary_key_record_info = primary_key_record_info {
        n: 0,
        rec: core::ptr::null_mut(),
    };
    let mut query: *mut MSIQUERY = core::ptr::null_mut();
    let mut r: UINT;

    if TABLE_Exists(db, table) == 0 {
        return ERROR_INVALID_TABLE;
    }

    r = MSI_OpenQuery(
        db,
        core::ptr::addr_of_mut!(query),
        RUSTCONV_WSTR_4B5AB02B4D78.as_ptr(),
        table,
    );
    if r != ERROR_SUCCESS {
        return r;
    }

    /* count the number of primary key records */
    info.n = 0;
    info.rec = core::ptr::null_mut();
    r = MSI_IterateRecords(
        query,
        core::ptr::null_mut(),
        Some(primary_key_iterator as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT),
        core::ptr::addr_of_mut!(info) as LPVOID,
    );
    if r == ERROR_SUCCESS {
        TRACE!("found %lu primary keys\n", info.n);

        /* allocate a record and fill in the names of the tables */
        info.rec = MSI_CreateRecord(info.n);
        info.n = 0;
        r = MSI_IterateRecords(
            query,
            core::ptr::null_mut(),
            Some(primary_key_iterator as unsafe extern "C" fn(*mut MSIRECORD, *mut core::ffi::c_void) -> UINT),
            core::ptr::addr_of_mut!(info) as LPVOID,
        );
        if r == ERROR_SUCCESS {
            *prec = info.rec;
        } else {
            msiobj_release(core::ptr::addr_of_mut!((*info.rec).hdr));
        }
    }
    msiobj_release(core::ptr::addr_of_mut!((*query).hdr));

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseGetPrimaryKeysW(
    mut hdb: MSIHANDLE,
    mut table: *const WCHAR,
    mut phRec: *mut MSIHANDLE,
) -> UINT {
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut db: *mut MSIDATABASE = core::ptr::null_mut::<MSIDATABASE>();
    let mut r: UINT = 0;
    TRACE!(
        "%lu, %s, %p\n",
        hdb,
        debugstr_w(table),
        phRec
    );
    db = msihandle2msiinfo(hdb, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
    if db.is_null() {
        let mut wire_rec: *mut wire_record = core::ptr::null_mut::<wire_record>();
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hdb);
        if remote == 0 {
            return ERROR_INVALID_HANDLE as UINT;
        }
        let mut code: DWORD = 0;
        if remote_DatabaseGetPrimaryKeys_guarded(
            Some(rpc_filter),
            &raw mut code,
            &raw mut r,
            remote,
            table as LPCWSTR,
            &raw mut wire_rec,
        ) == 0
        {
            r = code as UINT;
        }
        if r == 0 {
            r = unmarshal_record(wire_rec, phRec);
            free_remote_record(wire_rec);
        }
        return r;
    }
    r = MSI_DatabaseGetPrimaryKeys(db, table, &raw mut rec);
    if r == ERROR_SUCCESS as UINT {
        *phRec = alloc_msihandle(&raw mut (*rec).hdr);
        if *phRec == 0 {
            r = ERROR_NOT_ENOUGH_MEMORY as UINT;
        }
        msiobj_release(&raw mut (*rec).hdr);
    }
    msiobj_release(&raw mut (*db).hdr);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseGetPrimaryKeysA(
    mut hdb: MSIHANDLE,
    mut table: *const ::core::ffi::c_char,
    mut phRec: *mut MSIHANDLE,
) -> UINT {
    let mut szwTable: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut r: UINT = 0;
    WINE_TRACE!("%lu, %s, %p\n", hdb, debugstr_a(table), phRec);
    if !table.is_null() {
        szwTable = strdupAtoW(table as LPCSTR) as *mut WCHAR;
        if szwTable.is_null() {
            return ERROR_OUTOFMEMORY as UINT;
        }
    }
    r = MsiDatabaseGetPrimaryKeysW(hdb, szwTable as *const WCHAR, phRec);
    free(szwTable as *mut ::core::ffi::c_void);
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseIsTablePersistentA(hDatabase: MSIHANDLE, szTableName: *const i8) -> MSICONDITION {
    let mut szwTableName: *mut WCHAR = core::ptr::null_mut();
    let r: MSICONDITION;
    if !szTableName.is_null() {
        szwTableName = strdupAtoW(szTableName as LPCSTR) as *mut WCHAR;
        if szwTableName.is_null() {
            return MSICONDITION_ERROR;
        }
    }
    r = MsiDatabaseIsTablePersistentW(hDatabase, szwTableName as *const WCHAR);
    free(szwTableName as *mut core::ffi::c_void);

    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiDatabaseIsTablePersistentW(
    mut hDatabase: MSIHANDLE,
    mut szTableName: *const WCHAR,
) -> MSICONDITION {
    let mut db: *mut MSIDATABASE = core::ptr::null_mut::<MSIDATABASE>();
    let mut r: MSICONDITION = MSICONDITION_FALSE;
    WINE_TRACE!("%lu, %s\n", hDatabase, debugstr_w(szTableName));
    db = msihandle2msiinfo(hDatabase, MSIHANDLETYPE_DATABASE as UINT) as *mut MSIDATABASE;
    if db.is_null() {
        let mut remote: MSIHANDLE = 0;
        remote = msi_get_remote(hDatabase);
        if remote == 0 {
            return MSICONDITION_ERROR;
        }
        if remote_DatabaseIsTablePersistent_guarded(
            Some(rpc_filter),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::addr_of_mut!(r),
            remote,
            szTableName as LPCWSTR,
        ) == 0
        {
            r = MSICONDITION_ERROR;
        }
        return r;
    }
    r = MSI_DatabaseIsTablePersistent(db, szTableName as LPCWSTR);
    msiobj_release(core::ptr::addr_of_mut!((*db).hdr));
    return r;
}

#[no_mangle]
pub unsafe extern "C" fn s_remote_ViewClose(view: MSIHANDLE) -> UINT {
    MsiViewClose(view)
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_ViewExecute(view: MSIHANDLE, remote_rec: *mut wire_record) -> UINT {
    let mut rec: MSIHANDLE = 0;
    let mut r: UINT;

    r = unmarshal_record(remote_rec, core::ptr::addr_of_mut!(rec));
    if r != 0 {
        return r;
    }

    r = MsiViewExecute(view, rec);

    MsiCloseHandle(rec);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_ViewFetch(view: MSIHANDLE, rec: *mut *mut wire_record) -> UINT {
    let mut handle: MSIHANDLE = 0;
    let r: UINT = MsiViewFetch(view, core::ptr::addr_of_mut!(handle));
    *rec = core::ptr::null_mut();
    if r == 0 {
        *rec = marshal_record(handle);
    }
    MsiCloseHandle(handle);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_ViewGetColumnInfo(view: MSIHANDLE, info: MSICOLINFO, rec: *mut *mut wire_record) -> UINT {
    let mut handle: MSIHANDLE = 0;
    let mut r: UINT = MsiViewGetColumnInfo(view, info, core::ptr::addr_of_mut!(handle));
    *rec = core::ptr::null_mut();
    if r == 0 {
        *rec = marshal_record(handle);
    }
    MsiCloseHandle(handle);
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_ViewGetError(mut view: MSIHANDLE, mut column: *mut LPWSTR) -> MSIDBERROR {
    let mut empty: [WCHAR; 1] = [0; 1];
    let mut size: DWORD = 1 as DWORD;
    let mut r: UINT;

    r = MsiViewGetErrorW(view, empty.as_mut_ptr(), core::ptr::addr_of_mut!(size)) as UINT;
    if r == MSIDBERROR_MOREDATA as UINT {
        size += 1;
        *column = midl_user_allocate(((size as usize) * core::mem::size_of::<WCHAR>()) as SIZE_T) as LPWSTR;
        if (*column).is_null() {
            return MSIDBERROR_FUNCTIONERROR as MSIDBERROR;
        }
        r = MsiViewGetErrorW(view, *column, core::ptr::addr_of_mut!(size)) as UINT;
    }
    return r as MSIDBERROR;
}
#[no_mangle]
pub unsafe extern "C" fn s_remote_ViewModify(view: MSIHANDLE, mode: MSIMODIFY, remote_rec: *mut wire_record, remote_refreshed: *mut *mut wire_record) -> UINT {
    let mut handle: MSIHANDLE = 0;
    let mut r: UINT;

    r = unmarshal_record(remote_rec, core::ptr::addr_of_mut!(handle));
    if r != 0 {
        return r;
    }

    r = MsiViewModify(view, mode, handle);
    *remote_refreshed = core::ptr::null_mut();
    if r == 0 && (mode == MSIMODIFY_REFRESH || mode == MSIMODIFY_SEEK) {
        *remote_refreshed = marshal_record(handle);
    }

    MsiCloseHandle(handle);
    return r;
}
