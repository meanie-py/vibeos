use crate::wbemprox::class::destroy_array;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_3DCED121AA6F: [u16; 6] = [0x0025u16, 0x0049, 0x0036, 0x0034, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_653BDF2DAF65: [u16; 6] = [0x0046u16, 0x0041, 0x004C, 0x0053, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_9896841D0A6A: [u16; 5] = [0x0022u16, 0x0025, 0x0073, 0x0022, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_CCF4C3B558C8: [u16; 5] = [0x0054u16, 0x0052, 0x0055, 0x0045, 0x0000];
pub static RUSTCONV_WSTR_EAFE2DCE91A2: [u16; 6] = [0x0025u16, 0x0049, 0x0036, 0x0034, 0x0075, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub Flags: DWORD,
    pub CreatorBackTraceIndexHigh: WORD,
    pub SpareWORD: WORD,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
    pub WineDebugString: DWORD_PTR,
    pub Spare: [DWORD_PTR; 1],
    pub c2rust_unnamed: C2RustUnnamed_4,
}

static mut table_debug: CRITICAL_SECTION_DEBUG = unsafe { _RTL_CRITICAL_SECTION_DEBUG {
        Type: 0 as WORD,
        CreatorBackTraceIndex: 0 as WORD,
        CriticalSection: &raw mut table_list_cs,
        ProcessLocksList: _LIST_ENTRY {
            Flink: &raw mut table_debug.ProcessLocksList,
            Blink: &raw mut table_debug.ProcessLocksList,
        },
        EntryCount: 0 as DWORD,
        ContentionCount: 0 as DWORD,
        __bindgen_anon_1: _RTL_CRITICAL_SECTION_DEBUG__bindgen_ty_1 { Spare: [0; 1] },
    }};

static mut table_list_cs: CRITICAL_SECTION = unsafe {
    _RTL_CRITICAL_SECTION {
        DebugInfo: &raw const table_debug as PRTL_CRITICAL_SECTION_DEBUG,
        LockCount: -(1 as LONG),
        RecursionCount: 0 as LONG,
        OwningThread: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        LockSemaphore: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
        SpinCount: 0 as ULONG_PTR,
    }
};

// COBJMACROS: flag-only #define with no value, no Rust constant emitted.
// WINE_DEFAULT_DEBUG_CHANNEL(wbemprox): debug-channel macro, handled by the DPRINT!/ERR!/WARN! macros in the crate.
// static CRITICAL_SECTION table_list_cs: defined by c2rust file-scope data, not emitted here.
#[no_mangle]
pub unsafe extern "C" fn get_column_index(
    table: *const table,
    name: *const WCHAR,
    column: *mut UINT,
) -> HRESULT {
    let mut i: UINT;
    i = 0;
    while i < (*table).num_cols {
        if wcsicmp((*(*table).columns.add(i as usize)).name, name) == 0 {
            *column = i;
            return S_OK;
        }
        i = i.wrapping_add(1);
    }
    return (WBEM_E_INVALID_QUERY) as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn get_type_size(type_0: CIMTYPE) -> UINT {
    if ((type_0 as u32) & CIM_FLAG_ARRAY) != 0 {
        return core::mem::size_of::<*mut core::ffi::c_void>() as UINT;
    }

    match (type_0) as u32 {
        CIM_BOOLEAN => {
            return core::mem::size_of::<core::ffi::c_int>() as UINT;
        }
        CIM_SINT8 | CIM_UINT8 => {
            return core::mem::size_of::<INT8>() as UINT;
        }
        CIM_SINT16 | CIM_UINT16 => {
            return core::mem::size_of::<INT16>() as UINT;
        }
        CIM_SINT32 | CIM_UINT32 => {
            return core::mem::size_of::<INT32>() as UINT;
        }
        CIM_SINT64 | CIM_UINT64 => {
            return core::mem::size_of::<INT64>() as UINT;
        }
        CIM_DATETIME | CIM_REFERENCE | CIM_STRING => {
            return core::mem::size_of::<*mut WCHAR>() as UINT;
        }
        CIM_REAL32 => {
            return core::mem::size_of::<FLOAT>() as UINT;
        }
        _ => {
            ERR!("unhandled type %lu\n", type_0);
        }
    }

    return core::mem::size_of::<LONGLONG>() as UINT;
}

unsafe extern "C" fn get_column_size(table: *const table, column: UINT) -> UINT {
    return get_type_size(((*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT) as CIMTYPE);
}

unsafe extern "C" fn get_column_offset(table: *const table, column: UINT) -> UINT {
    let mut i: UINT = 0;
    let mut offset: UINT = 0;
    while i < column {
        offset = offset.wrapping_add(get_column_size(table, i));
        i = i.wrapping_add(1);
    }
    return offset;
}

unsafe extern "C" fn get_row_size(table: *const table) -> UINT {
    return get_column_offset(table, (*table).num_cols.wrapping_sub(1)).wrapping_add(get_column_size(table, (*table).num_cols.wrapping_sub(1)));
}
#[no_mangle]
pub unsafe extern "C" fn get_value(
    mut table: *const table,
    mut row: UINT,
    mut column: UINT,
    mut val: *mut LONGLONG,
) -> HRESULT {
    let mut col_offset: UINT = 0;
    let mut row_size: UINT = 0;
    let mut ptr: *const BYTE = core::ptr::null::<BYTE>();

    col_offset = get_column_offset(table, column);
    row_size = get_row_size(table);
    ptr = (*table)
        .data
        .offset(row.wrapping_mul(row_size) as isize)
        .offset(col_offset as isize);

    if (*(*table).columns.offset(column as isize)).type_ & CIM_FLAG_ARRAY as UINT != 0 {
        *val = *(ptr as *const *const core::ffi::c_void) as INT_PTR as LONGLONG;
        return S_OK;
    }

    match (*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT {
        CIM_BOOLEAN => {
            *val = *(ptr as *const core::ffi::c_int) as LONGLONG;
        }
        CIM_DATETIME | CIM_REFERENCE | CIM_STRING => {
            *val = *(ptr as *const *const WCHAR) as INT_PTR as LONGLONG;
        }
        CIM_SINT8 => {
            *val = *(ptr as *const INT8) as LONGLONG;
        }
        CIM_UINT8 => {
            *val = *(ptr as *const UINT8) as LONGLONG;
        }
        CIM_SINT16 => {
            *val = *(ptr as *const INT16) as LONGLONG;
        }
        CIM_UINT16 => {
            *val = *(ptr as *const UINT16) as LONGLONG;
        }
        CIM_SINT32 => {
            *val = *(ptr as *const INT32) as LONGLONG;
        }
        CIM_UINT32 => {
            *val = *(ptr as *const UINT32) as LONGLONG;
        }
        CIM_SINT64 => {
            *val = *(ptr as *const INT64) as LONGLONG;
        }
        CIM_UINT64 => {
            *val = *(ptr as *const UINT64) as LONGLONG;
        }
        CIM_REAL32 => {
            memcpy(
                val as *mut core::ffi::c_void,
                ptr as *const core::ffi::c_void,
                core::mem::size_of::<FLOAT>() as size_t,
            );
        }
        _ => {
            ERR!(
                "invalid column type %u\n",
                (*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT
            );
            *val = 0 as LONGLONG;
        }
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_value_bstr(table: *const table, row: UINT, column: UINT) -> BSTR {
    let mut val: LONGLONG = 0;
    let mut ret: BSTR = core::ptr::null_mut();
    let mut number: [WCHAR; 22] = [0; 22];
    let mut len: UINT = 0;

    if (*(*table).columns.offset(column as isize)).type_ & CIM_FLAG_ARRAY != 0 {
        FIXME!("array to string conversion not handled\n");
        return core::ptr::null_mut();
    }
    if get_value(table, row, column, core::ptr::addr_of_mut!(val)) != S_OK {
        return core::ptr::null_mut();
    }

    match (*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK {
        CIM_BOOLEAN => {
            if val != 0 {
                return SysAllocString(RUSTCONV_WSTR_CCF4C3B558C8.as_ptr());
            } else {
                return SysAllocString(RUSTCONV_WSTR_653BDF2DAF65.as_ptr());
            }
        }
        CIM_DATETIME | CIM_REFERENCE | CIM_STRING => {
            if val == 0 {
                return core::ptr::null_mut();
            }
            len = (lstrlenW(val as INT_PTR as *const WCHAR) + 2) as UINT;
            ret = SysAllocStringLen(core::ptr::null(), len);
            if ret.is_null() {
                return core::ptr::null_mut();
            }
            swprintf(
                ret as *mut wchar_t,
                len.wrapping_add(1) as size_t,
                RUSTCONV_WSTR_9896841D0A6A.as_ptr() as *const wchar_t,
                val as INT_PTR as *const WCHAR,
            );
            return ret;
        }
        CIM_SINT16 | CIM_SINT32 => {
            swprintf(
                number.as_mut_ptr() as *mut wchar_t,
                ARRAY_SIZE!(number) as size_t,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr() as *const wchar_t,
                val,
            );
            return SysAllocString(number.as_mut_ptr());
        }
        CIM_UINT16 | CIM_UINT32 => {
            swprintf(
                number.as_mut_ptr() as *mut wchar_t,
                ARRAY_SIZE!(number) as size_t,
                RUSTCONV_WSTR_69A283E639E4.as_ptr() as *const wchar_t,
                val,
            );
            return SysAllocString(number.as_mut_ptr());
        }
        CIM_SINT64 => {
            wsprintfW(number.as_mut_ptr(), RUSTCONV_WSTR_3DCED121AA6F.as_ptr(), val);
            return SysAllocString(number.as_mut_ptr());
        }
        CIM_UINT64 => {
            wsprintfW(number.as_mut_ptr(), RUSTCONV_WSTR_EAFE2DCE91A2.as_ptr(), val);
            return SysAllocString(number.as_mut_ptr());
        }
        _ => {
            FIXME!(
                "unhandled column type %u\n",
                (*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK
            );
        }
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn set_value(
    table: *const table,
    row: UINT,
    column: UINT,
    val: LONGLONG,
    type_0: CIMTYPE,
) -> HRESULT {
    let mut col_offset: UINT = 0;
    let mut row_size: UINT = 0;
    let mut ptr: *mut BYTE = core::ptr::null_mut::<BYTE>();

    if ((*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT) != type_0 as UINT {
        return (WBEM_E_TYPE_MISMATCH) as HRESULT;
    }

    col_offset = get_column_offset(table, column);
    row_size = get_row_size(table);
    ptr = (*table)
        .data
        .offset(row.wrapping_mul(row_size) as isize)
        .offset(col_offset as isize);

    match (*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT {
        CIM_DATETIME | CIM_REFERENCE | CIM_STRING => {
            *(ptr as *mut *mut WCHAR) = val as INT_PTR as *mut WCHAR;
        }
        CIM_SINT8 => {
            *(ptr as *mut INT8) = val as INT8;
        }
        CIM_UINT8 => {
            *(ptr as *mut UINT8) = val as UINT8;
        }
        CIM_SINT16 => {
            *(ptr as *mut INT16) = val as INT16;
        }
        CIM_UINT16 => {
            *(ptr as *mut UINT16) = val as UINT16;
        }
        CIM_SINT32 => {
            *(ptr as *mut INT32) = val as INT32;
        }
        CIM_UINT32 => {
            *(ptr as *mut UINT32) = val as UINT32;
        }
        CIM_SINT64 => {
            *(ptr as *mut INT64) = val as INT64;
        }
        CIM_UINT64 => {
            *(ptr as *mut UINT64) = val as UINT64;
        }
        _ => {
            FIXME!("unhandled column type %lu\n", type_0);
            return (WBEM_E_FAILED) as HRESULT;
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_method(
    table: *const table,
    name: *const WCHAR,
    func: *mut class_method,
) -> HRESULT {
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    i = 0;
    while i < (*table).num_rows {
        j = 0;
        while j < (*table).num_cols {
            if ((*(*table).columns.add(j as usize)).type_ & COL_FLAG_METHOD) != 0
                && wcsicmp((*(*table).columns.add(j as usize)).name, name) == 0
            {
                let mut hr: HRESULT = 0;
                let mut val: LONGLONG = 0;
                hr = get_value(table, i, j, core::ptr::addr_of_mut!(val));
                if hr != S_OK {
                    return hr;
                }
                *func = ::core::mem::transmute::<INT_PTR, class_method>(val as INT_PTR);
                return S_OK;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return (WBEM_E_INVALID_METHOD) as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn free_row_values(table: *const table, row: UINT) {
    let mut i: UINT = 0 as UINT;
    let mut type_0: UINT = 0;
    let mut val: LONGLONG = 0;
    while i < (*table).num_cols {
        if ((*(*table).columns.offset(i as isize)).type_ & (COL_FLAG_DYNAMIC as UINT)) != 0 {
            type_0 = (*(*table).columns.offset(i as isize)).type_ & (COL_TYPE_MASK as UINT);
            if type_0 == (CIM_STRING as UINT)
                || type_0 == (CIM_DATETIME as UINT)
                || type_0 == (CIM_REFERENCE as UINT)
            {
                if get_value(table, row, i, core::ptr::addr_of_mut!(val)) == (S_OK as HRESULT) {
                    free(val as INT_PTR as *mut core::ffi::c_void);
                }
            } else if (type_0 & (CIM_FLAG_ARRAY as UINT)) != 0 {
                if get_value(table, row, i, core::ptr::addr_of_mut!(val)) == (S_OK as HRESULT) {
                    destroy_array(
                        val as INT_PTR as *mut core::ffi::c_void as *mut array,
                        (type_0 & (CIM_TYPE_MASK as UINT)) as CIMTYPE,
                    );
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn free_columns(columns: *mut column, num_cols: UINT) {
    let mut i: UINT;
    i = 0;
    while i < num_cols {
        free((*columns.offset(i as isize)).name as *mut WCHAR as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free(columns as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn free_table(table: *mut table) {
    let mut i: UINT = 0;

    free((*table).name as *mut WCHAR as *mut ::core::ffi::c_void);
    i = 0;
    while i < (*table).num_rows {
        free_row_values(table, i);
        i = i.wrapping_add(1);
    }
    free((*table).data as *mut ::core::ffi::c_void);
    free_columns((*table).columns as *mut column, (*table).num_cols);
    free(table as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn release_table(table: *mut table) {
    if InterlockedDecrement(core::ptr::addr_of_mut!((*table).refs) as *mut i32) == 0 {
        free_table(table);
    }
}
#[no_mangle]
pub unsafe extern "C" fn grab_table(mut table: *mut table) -> *mut table {
    InterlockedIncrement(core::ptr::addr_of_mut!((*table).refs) as *mut core::ffi::c_long);
    return table;
}
#[no_mangle]
pub unsafe extern "C" fn alloc_table() -> *mut table {
    let mut table: *mut table = core::ptr::null_mut();
    table = calloc((1 as usize) as _, (core::mem::size_of::<table>() as usize) as _) as *mut table;
    if table.is_null() {
        return core::ptr::null_mut();
    }
    list_init(core::ptr::addr_of_mut!((*table).entry));
    (*table).refs = 1 as LONG;
    return table;
}

unsafe extern "C" fn dup_columns(src: *const column, count: UINT) -> *mut column {
    let mut dst: *mut column = ::core::ptr::null_mut::<column>();
    let mut i: ::core::ffi::c_int;
    dst = calloc((count as usize) as _, (::core::mem::size_of::<column>() as usize) as _) as *mut column;
    if dst.is_null() {
        return ::core::ptr::null_mut::<column>();
    }
    i = 0;
    while (i as UINT) < count {
        (*dst.offset(i as isize)).name = wcsdup((*src.offset(i as isize)).name as *const WCHAR);
        if (*dst.offset(i as isize)).name.is_null() {
            while i >= 0 {
                free((*dst.offset(i as isize)).name as *mut ::core::ffi::c_void);
                i -= 1;
            }
            free(dst as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<column>();
        }
        (*dst.offset(i as isize)).type_ = (*src.offset(i as isize)).type_;
        i += 1;
    }
    dst
}

unsafe extern "C" fn dup_table(src: *const table) -> *mut table {
    let mut dst: *mut table;
    dst = alloc_table();
    if dst.is_null() {
        return core::ptr::null_mut();
    }
    (*dst).name = wcsdup((*src).name as *const wchar_t);
    if (*dst).name.is_null() {
        free_table(dst);
        return core::ptr::null_mut();
    }
    (*dst).columns = dup_columns((*src).columns, (*src).num_cols);
    if (*dst).columns.is_null() {
        free_table(dst);
        return core::ptr::null_mut();
    }
    (*dst).num_cols = (*src).num_cols;
    if !(*src).data.is_null() {
        let mut size: UINT = get_row_size(src).wrapping_mul((*src).num_rows);
        (*dst).data = malloc(size as size_t) as *mut BYTE;
        if (*dst).data.is_null() {
            free_table(dst);
            return core::ptr::null_mut();
        }
        memcpy(
            (*dst).data as *mut core::ffi::c_void,
            (*src).data as *const core::ffi::c_void,
            size as size_t,
        );
        (*dst).num_rows_allocated = (*src).num_rows;
        (*dst).num_rows = (*dst).num_rows_allocated;
    }
    (*dst).fill = (*src).fill;
    return dst;
}
#[no_mangle]
pub unsafe extern "C" fn create_table(mut ns: wbm_namespace, mut name: *const WCHAR) -> *mut table {
    let mut iter: *mut table = ::core::ptr::null_mut::<table>();
    let mut table: *mut table = ::core::ptr::null_mut::<table>();
    if ns as ::core::ffi::c_uint == WBEMPROX_NAMESPACE_LAST as ::core::ffi::c_uint {
        return ::core::ptr::null_mut::<table>();
    }
    EnterCriticalSection(&raw mut table_list_cs);
    iter = ((*table_list[ns as usize]).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(table, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut table;
    while &raw mut (*iter).entry != table_list[ns as usize] {
        if !name.is_null()
            && wcsicmp((*iter).name as *const wchar_t, name as *const wchar_t) == 0
        {
            table = dup_table(iter);
            if !table.is_null() {
                WINE_TRACE!("returning %p\n", table);
                LeaveCriticalSection(&raw mut table_list_cs);
                return table;
            }
        }
        iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(table, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut table;
    }
    LeaveCriticalSection(&raw mut table_list_cs);
    return ::core::ptr::null_mut::<table>();
}
#[no_mangle]
pub unsafe extern "C" fn add_table(mut ns: wbm_namespace, mut table: *mut table) -> BOOL {
    let mut iter: *mut table = ::core::ptr::null_mut::<table>();
    if ns as ::core::ffi::c_uint == WBEMPROX_NAMESPACE_LAST as ::core::ffi::c_uint {
        return (FALSE) as BOOL;
    }
    EnterCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
    iter = ((*table_list[ns as usize]).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(table, entry) as ::core::ffi::c_ulonglong as isize),
    ) as *mut table;
    while core::ptr::addr_of_mut!((*iter).entry) != table_list[ns as usize] {
        if wcsicmp((*iter).name as *const wchar_t, (*table).name as *const wchar_t)
            == 0
        {
            LeaveCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
            return (FALSE) as BOOL;
        }
        iter = ((*iter).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(table, entry) as ::core::ffi::c_ulonglong as isize),
        ) as *mut table;
    }
    list_add_tail(table_list[ns as usize], core::ptr::addr_of_mut!((*table).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn get_method_name(
    ns: wbm_namespace,
    class: *const WCHAR,
    index: UINT,
) -> BSTR {
    let mut table: *mut table = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!(table_list_cs));

    table = ((*table_list[ns as usize]).next as *mut u8)
        .offset(-(core::mem::offset_of!(table, entry) as isize)) as *mut table;
    while core::ptr::addr_of_mut!((*table).entry) != table_list[ns as usize] {
        if wcsicmp((*table).name as *const WCHAR, class as *const WCHAR) == 0 {
            let mut i: UINT = 0;
            let mut count: UINT = 0 as UINT;
            i = 0 as UINT;
            while i < (*table).num_cols {
                if ((*(*table).columns.offset(i as isize)).type_ & COL_FLAG_METHOD as UINT) != 0 {
                    let fresh17 = count;
                    count = count.wrapping_add(1);
                    if index == fresh17 {
                        let ret: BSTR = SysAllocString(
                            (*(*table).columns.offset(i as isize)).name as *const OLECHAR,
                        );
                        LeaveCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
                        return ret;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        table = ((*table).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(table, entry) as isize)) as *mut table;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
    return core::ptr::null_mut::<OLECHAR>();
}
#[no_mangle]
pub unsafe extern "C" fn get_first_key_property(ns: wbm_namespace, class: *const WCHAR) -> *mut WCHAR {
    let mut table: *mut table = core::ptr::null_mut();
    EnterCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
    let head = table_list[ns as usize];
    table = ((*head).next as *mut u8).offset(-(core::mem::offset_of!(table, entry) as isize)) as *mut table;
    while core::ptr::addr_of_mut!((*table).entry) != head {
        if wcsicmp((*table).name as *const wchar_t, class as *const wchar_t) == 0 {
            let mut i: UINT = 0;
            while i < (*table).num_cols {
                if ((*(*table).columns.offset(i as isize)).type_ & (COL_FLAG_KEY as UINT)) != 0 {
                    let mut ret: *mut WCHAR =
                        wcsdup((*(*table).columns.offset(i as isize)).name as *const wchar_t)
                            as *mut WCHAR;
                    LeaveCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
                    return ret;
                }
                i = i.wrapping_add(1);
            }
        }
        table = ((*table).entry.next as *mut u8).offset(-(core::mem::offset_of!(table, entry) as isize)) as *mut table;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!(table_list_cs));
    return core::ptr::null_mut();
}
