use crate::wbemprox::class::EnumWbemClassObject_create;
use crate::wbemprox::class::destroy_array;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0B89D569C3F3: [u16; 5] = [0x0054u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_11BF324B77A7: [u16; 6] = [0x0025u16, 0x0073, 0x002E, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_2A2BA4ED3242: [u16; 7] = [0x005Fu16, 0x005F, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000];
pub static RUSTCONV_WSTR_2EA111B9F81F: [u16; 2] = [0x005Bu16, 0x0000];
pub static RUSTCONV_WSTR_3DCED121AA6F: [u16; 6] = [0x0025u16, 0x0049, 0x0036, 0x0034, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_50C513698848: [u16; 6] = [0x0025u16, 0x0073, 0x003D, 0x0025, 0x0073, 0x0000];
pub static RUSTCONV_WSTR_58D3394901F6: [u16; 8] = [0x005Fu16, 0x005F, 0x0047, 0x0045, 0x004E, 0x0055, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_5F37308D9698: [u16; 13] = [
    0x005Fu16, 0x005F, 0x0044, 0x0045, 0x0052, 0x0049, 0x0056, 0x0041, 0x0054, 0x0049,
    0x004F, 0x004E, 0x0000,
];
pub static RUSTCONV_WSTR_60F3492FB3CB: [u16; 11] = [
    0x0052u16, 0x004F, 0x004F, 0x0054, 0x005C, 0x0043, 0x0049, 0x004D, 0x0056, 0x0032,
    0x0000,
];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_69B67D5091D6: [u16; 11] = [
    0x005Cu16, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x003A, 0x0025, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_7867ED176693: [u16; 8] = [0x005Fu16, 0x005F, 0x0043, 0x004C, 0x0041, 0x0053, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_84693FD0A0C8: [u16; 11] = [
    0x0041u16, 0x0073, 0x0073, 0x006F, 0x0063, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_8D4BB356BC27: [u16; 10] = [0x005Fu16, 0x005F, 0x0052, 0x0045, 0x004C, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_C1ACD37B084D: [u16; 12] = [
    0x005Fu16, 0x005F, 0x004E, 0x0041, 0x004D, 0x0045, 0x0053, 0x0050, 0x0041, 0x0043,
    0x0045, 0x0000,
];
pub static RUSTCONV_WSTR_C47EC634686F: [u16; 11] = [
    0x0041u16, 0x006E, 0x0074, 0x0065, 0x0063, 0x0065, 0x0064, 0x0065, 0x006E, 0x0074,
    0x0000,
];
pub static RUSTCONV_WSTR_D941F4A3DAAB: [u16; 17] = [
    0x005Fu16, 0x005F, 0x0050, 0x0052, 0x004F, 0x0050, 0x0045, 0x0052, 0x0054, 0x0059,
    0x005F, 0x0043, 0x004F, 0x0055, 0x004E, 0x0054, 0x0000,
];
pub static RUSTCONV_WSTR_E78250D9092C: [u16; 9] = [0x005Cu16, 0x005C, 0x0025, 0x0073, 0x005C, 0x0025, 0x0073, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_EAFE2DCE91A2: [u16; 6] = [0x0025u16, 0x0049, 0x0036, 0x0034, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_F92732F4E83D: [u16; 9] = [0x005Fu16, 0x005F, 0x0053, 0x0045, 0x0052, 0x0056, 0x0045, 0x0052, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_2A2BA4ED3242: [u16; 7] = [0x005Fu16, 0x005F, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000];
pub static RUSTCONV_C2R_WSTR_58D3394901F6: [u16; 8] = [0x005Fu16, 0x005F, 0x0047, 0x0045, 0x004E, 0x0055, 0x0053, 0x0000];
pub static RUSTCONV_C2R_WSTR_5F37308D9698: [u16; 13] = [
    0x005Fu16, 0x005F, 0x0044, 0x0045, 0x0052, 0x0049, 0x0056, 0x0041, 0x0054, 0x0049,
    0x004F, 0x004E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_7867ED176693: [u16; 8] = [0x005Fu16, 0x005F, 0x0043, 0x004C, 0x0041, 0x0053, 0x0053, 0x0000];
pub static RUSTCONV_C2R_WSTR_8D4BB356BC27: [u16; 10] = [0x005Fu16, 0x005F, 0x0052, 0x0045, 0x004C, 0x0050, 0x0041, 0x0054, 0x0048, 0x0000];
pub static RUSTCONV_C2R_WSTR_C1ACD37B084D: [u16; 12] = [
    0x005Fu16, 0x005F, 0x004E, 0x0041, 0x004D, 0x0045, 0x0053, 0x0050, 0x0041, 0x0043,
    0x0045, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D941F4A3DAAB: [u16; 17] = [
    0x005Fu16, 0x005F, 0x0050, 0x0052, 0x004F, 0x0050, 0x0045, 0x0052, 0x0054, 0x0059,
    0x005F, 0x0043, 0x004F, 0x0055, 0x004E, 0x0054, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_F92732F4E83D: [u16; 9] = [0x005Fu16, 0x005F, 0x0053, 0x0045, 0x0052, 0x0056, 0x0045, 0x0052, 0x0000];

#[no_mangle]
pub static mut system_props: [*const WCHAR; 8] = unsafe {
    [
        RUSTCONV_C2R_WSTR_58D3394901F6.as_ptr(),
        RUSTCONV_C2R_WSTR_7867ED176693.as_ptr(),
        RUSTCONV_C2R_WSTR_8D4BB356BC27.as_ptr(),
        RUSTCONV_C2R_WSTR_D941F4A3DAAB.as_ptr(),
        RUSTCONV_C2R_WSTR_5F37308D9698.as_ptr(),
        RUSTCONV_C2R_WSTR_F92732F4E83D.as_ptr(),
        RUSTCONV_C2R_WSTR_C1ACD37B084D.as_ptr(),
        RUSTCONV_C2R_WSTR_2A2BA4ED3242.as_ptr(),
    ]
};

#[no_mangle]
pub static mut system_prop_count: ::core::ffi::c_uint = (::core::mem::size_of::<[*const WCHAR; 8]>() as usize)
        .wrapping_div(::core::mem::size_of::<*const WCHAR>() as usize)
        as ::core::ffi::c_uint;

unsafe extern "C" fn append_table(view: *mut view, table: *mut table) -> HRESULT {
    let mut tmp: *mut *mut table = ::core::ptr::null_mut::<*mut table>();
    tmp = realloc(
        (*view).table as *mut ::core::ffi::c_void,
        (((*view).table_count.wrapping_add(1)) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut table>()),
    ) as *mut *mut table;
    if tmp.is_null() {
        return E_OUTOFMEMORY;
    }
    (*view).table = tmp;
    let fresh16 = (*view).table_count;
    (*view).table_count = (*view).table_count.wrapping_add(1);
    *(*view).table.add(fresh16 as usize) = table;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_view(
    mut type_0: view_type,
    mut ns: wbm_namespace,
    mut path: *const WCHAR,
    mut keywordlist: *const keyword,
    mut class: *const WCHAR,
    mut proplist: *const property,
    mut cond: *const expr,
    mut ret: *mut *mut view,
) -> HRESULT {
    let mut view: *mut view = calloc(
        1,
        (core::mem::size_of::<view>()) as _,
    ) as *mut view;

    if view.is_null() {
        return E_OUTOFMEMORY;
    }

    match type_0 as u32 {
        VIEW_TYPE_ASSOCIATORS => {
            (*view).path = path;
            (*view).keywordlist = keywordlist;
        }
        VIEW_TYPE_SELECT => {
            let mut table: *mut table = create_table(ns, class);
            let mut hr: HRESULT = 0;

            if !table.is_null() && {
                hr = append_table(view, table);
                hr != S_OK
            } {
                release_table(table);
                free(view as *mut core::ffi::c_void);
                return hr;
            } else if table.is_null() && ns as u32 == WBEMPROX_NAMESPACE_LAST {
                free(view as *mut core::ffi::c_void);
                return (WBEM_E_INVALID_CLASS) as HRESULT;
            } else if table.is_null() && !class.is_null() {
                (*view).status = (WBEM_E_INVALID_CLASS) as i32;
            }
            (*view).proplist = proplist;
            (*view).cond = cond;
        }
        _ => {
            ERR!("unhandled type %u\n", type_0 as u32);
            free(view as *mut core::ffi::c_void);
            return E_INVALIDARG;
        }
    }

    (*view).type_ = type_0;
    (*view).ns = ns;
    *ret = view;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn destroy_view(mut view: *mut view) {
    let mut i: ULONG;
    if view.is_null() {
        return;
    }
    i = 0;
    while i < (*view).table_count {
        release_table(*(*view).table.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free((*view).table as *mut ::core::ffi::c_void);
    free((*view).result as *mut ::core::ffi::c_void);
    free(view as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn eval_like(mut text: *const WCHAR, mut pattern: *const WCHAR) -> BOOL {
    if !(wcsstr(pattern, RUSTCONV_WSTR_2EA111B9F81F.as_ptr())).is_null() {
        FIXME!("character ranges (i.e. [abc], [^a-z]) are not supported\n");
    }
    while *text != 0 {
        if *pattern.offset(0 as isize) == '\\' as u16
            && *pattern.offset(1 as isize) == '\\' as u16
        {
            pattern = pattern.offset(1);
        }
        if *pattern == '%' as u16 {
            while *pattern == '%' as u16 {
                pattern = pattern.offset(1);
            }
            if *pattern == 0 {
                return (TRUE) as BOOL;
            }
            while eval_like(text, pattern) == 0 && *text != 0 {
                text = text.offset(1);
            }
            return (*text != 0) as BOOL;
        }
        if *pattern != '_' as u16
            && towupper(*text) != towupper(*pattern)
        {
            return (FALSE) as BOOL;
        }
        text = text.offset(1);
        pattern = pattern.offset(1);
    }
    while *pattern == '%' as u16 {
        pattern = pattern.offset(1);
    }
    return (*pattern == 0) as BOOL;
}

unsafe extern "C" fn eval_strcmp(
    mut op: UINT,
    mut lstr: *const WCHAR,
    mut rstr: *const WCHAR,
    mut val: *mut LONGLONG,
) -> HRESULT {
    if lstr.is_null() || rstr.is_null() {
        *val = 0 as LONGLONG;
        return S_OK as HRESULT;
    }
    match op {
        OP_EQ => {
            *val = (wcsicmp(lstr, rstr) == 0) as LONGLONG;
        }
        OP_GT => {
            *val = (wcsicmp(lstr, rstr) > 0) as LONGLONG;
        }
        OP_LT => {
            *val = (wcsicmp(lstr, rstr) < 0) as LONGLONG;
        }
        OP_LE => {
            *val = (wcsicmp(lstr, rstr) <= 0) as LONGLONG;
        }
        OP_GE => {
            *val = (wcsicmp(lstr, rstr) >= 0) as LONGLONG;
        }
        OP_NE => {
            *val = wcsicmp(lstr, rstr) as LONGLONG;
        }
        OP_LIKE => {
            *val = eval_like(lstr, rstr) as LONGLONG;
        }
        _ => {
            ERR!("unhandled operator %u\n", op);
            return WBEM_E_INVALID_QUERY as HRESULT;
        }
    }
    return S_OK as HRESULT;
}

unsafe extern "C" fn is_int(type_: CIMTYPE) -> BOOL {
    match (type_) as u32 {
        CIM_SINT8
        | CIM_SINT16
        | CIM_SINT32
        | CIM_SINT64
        | CIM_UINT8
        | CIM_UINT16
        | CIM_UINT32
        | CIM_UINT64 => return (TRUE as i32),
        _ => return (FALSE as i32),
    }
}

unsafe extern "C" fn is_strcmp(expr: *const complex_expr, ltype: UINT, rtype: UINT) -> BOOL {
    if (ltype == CIM_STRING || is_int(ltype as CIMTYPE) != 0)
        && (*(*expr).left).type_ as ::core::ffi::c_uint == EXPR_PROPVAL as ::core::ffi::c_uint
        && (*(*expr).right).type_ as ::core::ffi::c_uint == EXPR_SVAL as ::core::ffi::c_uint
    {
        return (TRUE) as BOOL;
    } else if (rtype == CIM_STRING || is_int(rtype as CIMTYPE) != 0)
        && (*(*expr).right).type_ as ::core::ffi::c_uint == EXPR_PROPVAL as ::core::ffi::c_uint
        && (*(*expr).left).type_ as ::core::ffi::c_uint == EXPR_SVAL as ::core::ffi::c_uint
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_boolcmp(
    mut expr: *const complex_expr,
    mut ltype: UINT,
    mut rtype: UINT,
) -> BOOL {
    if ltype == CIM_BOOLEAN as UINT
        && (*(*expr).left).type_ as ::core::ffi::c_uint == EXPR_PROPVAL as ::core::ffi::c_uint
        && ((*(*expr).right).type_ as ::core::ffi::c_uint == EXPR_SVAL as ::core::ffi::c_uint
            || (*(*expr).right).type_ as ::core::ffi::c_uint == EXPR_BVAL as ::core::ffi::c_uint)
    {
        return TRUE as BOOL;
    } else if rtype == CIM_BOOLEAN as UINT
        && (*(*expr).right).type_ as ::core::ffi::c_uint == EXPR_PROPVAL as ::core::ffi::c_uint
        && ((*(*expr).left).type_ as ::core::ffi::c_uint == EXPR_SVAL as ::core::ffi::c_uint
            || (*(*expr).left).type_ as ::core::ffi::c_uint == EXPR_BVAL as ::core::ffi::c_uint)
    {
        return TRUE as BOOL;
    }
    return FALSE as BOOL;
}

unsafe extern "C" fn eval_boolcmp(
    mut op: UINT,
    mut lval: LONGLONG,
    mut rval: LONGLONG,
    mut ltype: UINT,
    mut rtype: UINT,
    mut val: *mut LONGLONG,
) -> HRESULT {
    if ltype == CIM_STRING {
        lval = (if !(wcsicmp(
            lval as INT_PTR as *const WCHAR,
            RUSTCONV_WSTR_0B89D569C3F3.as_ptr(),
        ) != 0)
        {
            -(1)
        } else {
            0
        }) as LONGLONG;
    } else if rtype == CIM_STRING {
        rval = (if !(wcsicmp(
            rval as INT_PTR as *const WCHAR,
            RUSTCONV_WSTR_0B89D569C3F3.as_ptr(),
        ) != 0)
        {
            -(1)
        } else {
            0
        }) as LONGLONG;
    }

    match op {
        OP_EQ => {
            *val = (lval == rval) as ::core::ffi::c_int as LONGLONG;
        }
        OP_NE => {
            *val = (lval != rval) as ::core::ffi::c_int as LONGLONG;
        }
        _ => {
            ERR!("unhandled operator %u\n", op);
            return (WBEM_E_INVALID_QUERY) as HRESULT;
        }
    }
    return S_OK;
}

unsafe extern "C" fn is_refcmp(
    mut expr: *const complex_expr,
    mut ltype: UINT,
    mut rtype: UINT,
) -> BOOL {
    if ltype == CIM_REFERENCE
        && (*(*expr).left).type_ == EXPR_PROPVAL
        && (*(*expr).right).type_ == EXPR_SVAL
    {
        return (TRUE) as BOOL;
    } else if rtype == CIM_REFERENCE
        && (*(*expr).right).type_ == EXPR_PROPVAL
        && (*(*expr).left).type_ == EXPR_SVAL
    {
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn eval_refcmp(
    mut op: UINT,
    mut lstr: *const WCHAR,
    mut rstr: *const WCHAR,
    mut val: *mut LONGLONG,
) -> HRESULT {
    if lstr.is_null() || rstr.is_null() {
        *val = 0;
        return S_OK;
    }
    match op {
        OP_EQ => {
            *val = (wcsicmp(lstr, rstr) == 0) as LONGLONG;
        }
        OP_NE => {
            *val = wcsicmp(lstr, rstr) as LONGLONG;
        }
        _ => {
            ERR!("unhandled operator %u\n", op);
            return (WBEM_E_INVALID_QUERY) as HRESULT;
        }
    }
    return S_OK;
}

unsafe extern "C" fn resolve_type(left: UINT, right: UINT) -> UINT {
    if left == CIM_SINT8
        || left == CIM_SINT16
        || left == CIM_SINT32
        || left == CIM_SINT64
        || left == CIM_UINT8
        || left == CIM_UINT16
        || left == CIM_UINT32
        || left == CIM_UINT64
    {
        if right == CIM_SINT8
            || right == CIM_SINT16
            || right == CIM_SINT32
            || right == CIM_SINT64
            || right == CIM_UINT8
            || right == CIM_UINT16
            || right == CIM_UINT32
            || right == CIM_UINT64
        {
            return CIM_UINT64;
        }
        // inner default: break
    } else if left == CIM_STRING {
        if right == CIM_STRING {
            return CIM_STRING;
        }
    } else if left == CIM_BOOLEAN {
        if right == CIM_BOOLEAN {
            return CIM_BOOLEAN;
        }
    } else if left == CIM_REFERENCE {
        if right == CIM_REFERENCE {
            return CIM_REFERENCE;
        }
    }
    // default: break
    return CIM_ILLEGAL;
}

unsafe extern "C" fn format_int(
    mut buf: *mut WCHAR,
    mut len: UINT,
    mut type_0: CIMTYPE,
    mut val: LONGLONG,
) -> *const WCHAR {
    match (type_0) as u32 {
        CIM_SINT8 | CIM_SINT16 | CIM_SINT32 => {
            swprintf(buf, (len) as _, RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(), val);
            return buf;
        }
        CIM_UINT8 | CIM_UINT16 | CIM_UINT32 => {
            swprintf(buf, (len) as _, RUSTCONV_WSTR_69A283E639E4.as_ptr(), val);
            return buf;
        }
        CIM_SINT64 => {
            wsprintfW(buf, RUSTCONV_WSTR_3DCED121AA6F.as_ptr(), val);
            return buf;
        }
        CIM_UINT64 => {
            wsprintfW(buf, RUSTCONV_WSTR_EAFE2DCE91A2.as_ptr(), val);
            return buf;
        }
        _ => {
            ERR!("unhandled type %lu\n", type_0);
            return core::ptr::null::<WCHAR>();
        }
    }
}

unsafe extern "C" fn eval_binary(
    table: *const table,
    row: UINT,
    expr: *const complex_expr,
    val: *mut LONGLONG,
    type_0: *mut UINT,
) -> HRESULT {
    let mut lret: HRESULT;
    let mut rret: HRESULT;
    let mut lval: LONGLONG = core::mem::zeroed();
    let mut rval: LONGLONG = core::mem::zeroed();
    let mut ltype: UINT = core::mem::zeroed();
    let mut rtype: UINT = core::mem::zeroed();
    lret = eval_cond(table, row, (*expr).left, &raw mut lval, &raw mut ltype);
    rret = eval_cond(table, row, (*expr).right, &raw mut rval, &raw mut rtype);
    if lret != S_OK || rret != S_OK {
        return (WBEM_E_INVALID_QUERY) as HRESULT;
    }
    *type_0 = resolve_type(ltype, rtype);
    if is_strcmp(expr, ltype, rtype) != 0 {
        let mut lstr: *const WCHAR = core::ptr::null::<WCHAR>();
        let mut rstr: *const WCHAR = core::ptr::null::<WCHAR>();
        let mut lbuf: [WCHAR; 21] = [0; 21];
        let mut rbuf: [WCHAR; 21] = [0; 21];
        if is_int(ltype as CIMTYPE) != 0 {
            lstr = format_int(
                &raw mut lbuf as *mut WCHAR,
                (core::mem::size_of::<[WCHAR; 21]>()
                    / core::mem::size_of::<WCHAR>()) as UINT,
                ltype as CIMTYPE,
                lval,
            );
        } else {
            lstr = lval as INT_PTR as *const WCHAR;
        }
        if is_int(rtype as CIMTYPE) != 0 {
            rstr = format_int(
                &raw mut rbuf as *mut WCHAR,
                (core::mem::size_of::<[WCHAR; 21]>()
                    / core::mem::size_of::<WCHAR>()) as UINT,
                rtype as CIMTYPE,
                rval,
            );
        } else {
            rstr = rval as INT_PTR as *const WCHAR;
        }
        return eval_strcmp((*expr).op as UINT, lstr, rstr, val);
    }
    if is_boolcmp(expr, ltype, rtype) != 0 {
        return eval_boolcmp((*expr).op as UINT, lval, rval, ltype, rtype, val);
    }
    if is_refcmp(expr, ltype, rtype) != 0 {
        return eval_refcmp(
            (*expr).op as UINT,
            rval as INT_PTR as *const WCHAR,
            lval as INT_PTR as *const WCHAR,
            val,
        );
    }
    match (*expr).op as UINT {
        OP_EQ => {
            *val = (lval == rval) as LONGLONG;
        }
        OP_AND => {
            *val = (lval != 0 && rval != 0) as LONGLONG;
        }
        OP_OR => {
            *val = (lval != 0 || rval != 0) as LONGLONG;
        }
        OP_GT => {
            *val = (lval > rval) as LONGLONG;
        }
        OP_LT => {
            *val = (lval < rval) as LONGLONG;
        }
        OP_LE => {
            *val = (lval <= rval) as LONGLONG;
        }
        OP_GE => {
            *val = (lval >= rval) as LONGLONG;
        }
        OP_NE => {
            *val = (lval != rval) as LONGLONG;
        }
        _ => {
            ERR!("unhandled operator %u\n", (*expr).op);
            return (WBEM_E_INVALID_QUERY) as HRESULT;
        }
    }
    return S_OK;
}

unsafe extern "C" fn eval_unary(
    table: *const table,
    row: UINT,
    expr: *const complex_expr,
    val: *mut LONGLONG,
    type_0: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut column: UINT = 0;
    let mut lval: LONGLONG = 0;

    if (*expr).op as UINT == OP_NOT {
        hr = eval_cond(table, row, (*expr).left, &raw mut lval, type_0);
        if hr != S_OK {
            return hr;
        }
        *val = (lval == 0) as LONGLONG;
        return S_OK;
    }

    hr = get_column_index(table, (*(*(*expr).left).u.propval).name, &raw mut column);
    if hr != S_OK {
        return hr;
    }

    hr = get_value(table, row, column, &raw mut lval);
    if hr != S_OK {
        return hr;
    }

    match (*expr).op as UINT {
        OP_ISNULL => {
            *val = (lval == 0) as LONGLONG;
        }
        OP_NOTNULL => {
            *val = lval;
        }
        _ => {
            ERR!("unknown operator %u\n", (*expr).op as UINT);
            return (WBEM_E_INVALID_QUERY) as HRESULT;
        }
    }

    *type_0 = (*(*table).columns.offset(column as isize)).type_ & CIM_TYPE_MASK;
    return S_OK;
}

unsafe extern "C" fn eval_propval(
    table: *const table,
    row: UINT,
    propval: *const property,
    val: *mut LONGLONG,
    type_0: *mut UINT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut column: UINT = core::mem::zeroed();
    hr = get_column_index(table, (*propval).name, core::ptr::addr_of_mut!(column));
    if hr != S_OK {
        return hr;
    }
    *type_0 = (*(*table).columns.offset(column as isize)).type_ & CIM_TYPE_MASK as UINT;
    return get_value(table, row, column, val);
}
#[no_mangle]
pub unsafe extern "C" fn eval_cond(table: *const table, row: UINT, cond: *const expr, val: *mut LONGLONG, type_0: *mut UINT) -> HRESULT {
    if cond.is_null() {
        *val = 1;
        *type_0 = CIM_UINT64;
        return S_OK;
    }
    match (*cond).type_ {
        EXPR_COMPLEX => {
            return eval_binary(table, row, core::ptr::addr_of!((*cond).u.expr), val, type_0);
        }
        EXPR_UNARY => {
            return eval_unary(table, row, core::ptr::addr_of!((*cond).u.expr), val, type_0);
        }
        EXPR_PROPVAL => {
            return eval_propval(table, row, (*cond).u.propval, val, type_0);
        }
        EXPR_SVAL => {
            *val = (*cond).u.sval as INT_PTR as LONGLONG;
            *type_0 = CIM_STRING;
            return S_OK;
        }
        EXPR_IVAL => {
            *val = (*cond).u.ival as LONGLONG;
            *type_0 = CIM_UINT64;
            return S_OK;
        }
        EXPR_BVAL => {
            *val = (*cond).u.ival as LONGLONG;
            *type_0 = CIM_BOOLEAN;
            return S_OK;
        }
        _ => {
            ERR!("invalid expression type\n");
        }
    }
    return (WBEM_E_INVALID_QUERY) as HRESULT;
}

unsafe extern "C" fn build_assoc_query(class: *const WCHAR, class_len: UINT) -> *mut WCHAR {
    static fmtW: [u16; 45] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x002A, 0x0020, 0x0046,
    0x0052, 0x004F, 0x004D, 0x0020, 0x005F, 0x005F, 0x0041, 0x0053, 0x0053, 0x004F,
    0x0043, 0x0049, 0x0041, 0x0054, 0x004F, 0x0052, 0x0053, 0x0020, 0x0057, 0x0048,
    0x0045, 0x0052, 0x0045, 0x0020, 0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x003D,
    0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
    let mut len: UINT = class_len.wrapping_add(core::mem::size_of::<[u16; 45]>() as UINT / core::mem::size_of::<WCHAR>() as UINT);
    let mut ret: *mut WCHAR = core::ptr::null_mut::<WCHAR>();

    ret = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut::<WCHAR>();
    }
    swprintf(ret, len as usize, core::ptr::addr_of!(fmtW) as *const WCHAR, class);
    return ret;
}

unsafe extern "C" fn create_assoc_enum(ns: wbm_namespace, class: *const WCHAR, class_len: UINT, iter: *mut *mut IEnumWbemClassObject) -> HRESULT {
    let mut query: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    query = build_assoc_query(class, class_len);
    if query.is_null() { return E_OUTOFMEMORY; }
    hr = exec_query(ns, query, iter);
    free(query as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn build_antecedent_query(assocclass: *const WCHAR, dependent: *const WCHAR) -> *mut WCHAR {
    static fmtW: [WCHAR; 47] = [
    0x0053u16, 0x0045, 0x004C, 0x0045, 0x0043, 0x0054, 0x0020, 0x0041, 0x006E, 0x0074,
    0x0065, 0x0063, 0x0065, 0x0064, 0x0065, 0x006E, 0x0074, 0x0020, 0x0046, 0x0052,
    0x004F, 0x004D, 0x0020, 0x0025, 0x0073, 0x0020, 0x0057, 0x0048, 0x0045, 0x0052,
    0x0045, 0x0020, 0x0044, 0x0065, 0x0070, 0x0065, 0x006E, 0x0064, 0x0065, 0x006E,
    0x0074, 0x003D, 0x0027, 0x0025, 0x0073, 0x0027, 0x0000,
];
    let len: UINT = (lstrlenW(assocclass as LPCWSTR) as UINT)
        .wrapping_add(lstrlenW(dependent as LPCWSTR) as UINT)
        .wrapping_add(ARRAY_SIZE!(fmtW) as UINT);
    let mut ret: *mut WCHAR;

    ret = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    swprintf(
        ret as *mut wchar_t,
        len as size_t,
        core::ptr::addr_of!(fmtW) as *const wchar_t,
        assocclass,
        dependent,
    );
    return ret;
}

unsafe extern "C" fn build_servername() -> BSTR {
    let mut server: [WCHAR; (MAX_COMPUTERNAME_LENGTH + 1) as _] = [0; (MAX_COMPUTERNAME_LENGTH + 1) as _];
    let mut p: *mut WCHAR;
    let mut len: DWORD = ARRAY_SIZE!(server) as DWORD;

    if GetComputerNameW(core::ptr::addr_of_mut!(server) as LPWSTR, core::ptr::addr_of_mut!(len)) == 0 {
        return core::ptr::null_mut();
    }
    p = core::ptr::addr_of_mut!(server) as *mut WCHAR;
    while *p != 0 {
        *p = towupper(*p) as WCHAR;
        p = p.add(1);
    }
    return SysAllocString(core::ptr::addr_of_mut!(server) as *mut WCHAR);
}

unsafe extern "C" fn build_namespace() -> BSTR {
    return SysAllocString( RUSTCONV_WSTR_60F3492FB3CB.as_ptr() );
}

unsafe extern "C" fn build_canonical_path(relpath: *const WCHAR) -> *mut WCHAR {
    let mut server: BSTR;
    let mut namespace: BSTR;
    let mut ret: *mut WCHAR;
    let mut len: UINT;
    let mut i: UINT;

    server = build_servername();
    if server.is_null() {
        return core::ptr::null_mut();
    }
    namespace = build_namespace();
    if namespace.is_null() {
        SysFreeString(server);
        return core::ptr::null_mut();
    }

    len = (ARRAY_SIZE!(RUSTCONV_WSTR_E78250D9092C) as UINT)
        .wrapping_add(SysStringLen(server) as UINT)
        .wrapping_add(SysStringLen(namespace) as UINT)
        .wrapping_add(lstrlenW(relpath as LPCWSTR) as UINT);
    ret = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if !ret.is_null() {
        len = swprintf(
            ret as *mut wchar_t,
            len as usize,
            RUSTCONV_WSTR_E78250D9092C.as_ptr() as *const wchar_t,
            server,
            namespace,
        ) as UINT;
        i = 0 as UINT;
        while i < lstrlenW(relpath as LPCWSTR) as UINT {
            if *relpath.offset(i as isize) == '\'' as WCHAR {
                let fresh0 = len;
                len = len.wrapping_add(1);
                *ret.offset(fresh0 as isize) = '"' as WCHAR;
            } else {
                let fresh1 = len;
                len = len.wrapping_add(1);
                *ret.offset(fresh1 as isize) = *relpath.offset(i as isize);
            }
            i = i.wrapping_add(1);
        }
        *ret.offset(len as isize) = 0 as WCHAR;
    }

    SysFreeString(server);
    SysFreeString(namespace);
    return ret;
}

unsafe extern "C" fn get_antecedent(mut ns: wbm_namespace, mut assocclass: *const WCHAR, mut dependent: *const WCHAR, mut ret: *mut BSTR) -> HRESULT {
    let mut fullpath: *mut WCHAR = core::ptr::null_mut();
    let mut str: *mut WCHAR = core::ptr::null_mut();
    let mut iter: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
    let mut hr: HRESULT = E_OUTOFMEMORY;
    let mut count: ULONG = 0;
    let mut var: VARIANT = core::mem::zeroed();

    fullpath = build_canonical_path(dependent);
    if fullpath.is_null() {
        return E_OUTOFMEMORY;
    }
    'done: {
        str = build_antecedent_query(assocclass, fullpath);
        if str.is_null() {
            break 'done;
        }
        hr = exec_query(ns, str, core::ptr::addr_of_mut!(iter));
        if hr != S_OK {
            break 'done;
        }

        IEnumWbemClassObject_Next(
            iter,
            (WBEM_INFINITE) as LONG,
            1,
            core::ptr::addr_of_mut!(obj),
            core::ptr::addr_of_mut!(count),
        );
        if count == 0 {
            *ret = core::ptr::null_mut();
            break 'done;
        }

        hr = IWbemClassObject_Get(
            obj,
            RUSTCONV_WSTR_C47EC634686F.as_ptr(),
            0,
            core::ptr::addr_of_mut!(var),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        IWbemClassObject_Release(obj);
        if hr != S_OK {
            break 'done;
        }
        *ret = V_BSTR!(core::ptr::addr_of_mut!(var));
    }

    if !iter.is_null() {
        IEnumWbemClassObject_Release(iter);
    }
    free(str as *mut core::ffi::c_void);
    free(fullpath as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn do_query(
    mut ns: wbm_namespace,
    mut str: *const WCHAR,
    mut ret_query: *mut *mut query,
) -> HRESULT {
    let mut query: *mut query = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    query = create_query(ns);
    if query.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = parse_query(
        ns,
        str,
        core::ptr::addr_of_mut!((*query).view),
        core::ptr::addr_of_mut!((*query).mem),
    );
    if hr != S_OK || {
        hr = execute_view((*query).view);
        hr != S_OK
    } {
        release_query(query);
        return hr;
    }
    *ret_query = query;
    return S_OK;
}

unsafe extern "C" fn get_antecedent_table(
    mut ns: wbm_namespace,
    mut assocclass: *const WCHAR,
    mut dependent: *const WCHAR,
    mut table: *mut *mut table,
) -> HRESULT {
    let mut antecedent: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut path: *mut path = core::ptr::null_mut::<path>();
    let mut str: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut query: *mut query = core::ptr::null_mut::<query>();
    let mut hr: HRESULT = 0;

    hr = get_antecedent(ns, assocclass, dependent, core::ptr::addr_of_mut!(antecedent));
    if hr != S_OK {
        return hr;
    }
    if antecedent.is_null() {
        *table = core::ptr::null_mut::<table>();
        return S_OK;
    }
    'done: {
        hr = parse_path(antecedent as *const WCHAR, core::ptr::addr_of_mut!(path));
        if hr != S_OK {
            break 'done;
        }
        str = query_from_path(path);
        if str.is_null() {
            hr = E_OUTOFMEMORY;
            break 'done;
        }

        hr = do_query(ns, str, core::ptr::addr_of_mut!(query));
        if hr != S_OK {
            break 'done;
        }
        if (*(*query).view).table_count != 0 {
            *table = grab_table(
                *(*(*query).view).table.offset(0 as isize)
            );
        } else {
            *table = core::ptr::null_mut::<table>();
        }
    }

    if !query.is_null() {
        release_query(query);
    }
    free_path(path);
    SysFreeString(antecedent);
    free(str as *mut ::core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn exec_assoc_view(view: *mut view) -> HRESULT {
    let mut iter: *mut IEnumWbemClassObject = core::ptr::null_mut();
    let mut path: *mut path = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !(*view).keywordlist.is_null() {
        FIXME!("ignoring keywords\n");
    }
    hr = parse_path((*view).path, &raw mut path);
    if hr != S_OK {
        return hr;
    }

    'done: {
        hr = create_assoc_enum((*view).ns, (*path).class, (*path).class_len, &raw mut iter);
        if hr != S_OK {
            break 'done;
        }
        loop {
            let mut count: ULONG = 0;
            let mut obj: *mut IWbemClassObject = core::ptr::null_mut();
            let mut table: *mut table = core::ptr::null_mut();
            let mut var: VARIANT = core::mem::zeroed();

            IEnumWbemClassObject_Next(
                iter,
                (WBEM_INFINITE) as LONG,
                1,
                &raw mut obj,
                &raw mut count,
            );
            if count == 0 {
                break;
            }

            hr = IWbemClassObject_Get(
                obj,
                RUSTCONV_WSTR_84693FD0A0C8.as_ptr(),
                0,
                &raw mut var,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if hr != S_OK {
                IWbemClassObject_Release(obj);
                break 'done;
            }
            IWbemClassObject_Release(obj);

            hr = get_antecedent_table(
                (*view).ns,
                V_BSTR!(&raw mut var),
                (*view).path,
                &raw mut table,
            );
            VariantClear(&raw mut var);
            if hr != S_OK {
                break 'done;
            }

            if !table.is_null() {
                hr = append_table(view, table);
                if hr != S_OK {
                    release_table(table);
                    break 'done;
                }
            }
        }

        if (*view).table_count != 0 {
            (*view).result = calloc(
                ((*view).table_count as size_t) as _,
                (core::mem::size_of::<UINT>() as size_t) as _,
            ) as *mut UINT;
            if (*view).result.is_null() {
                hr = E_OUTOFMEMORY;
            } else {
                (*view).result_count = (*view).table_count;
            }
        }
    }

    if !iter.is_null() {
        IEnumWbemClassObject_Release(iter);
    }
    free_path(path);
    return hr;
}

unsafe extern "C" fn exec_select_view(mut view: *mut view) -> HRESULT {
    let mut i: UINT = 0;
    let mut j: UINT = 0 as UINT;
    let mut len: UINT = 0;
    let mut status: fill_status = FILL_STATUS_UNFILTERED;
    let mut table: *mut table = ::core::ptr::null_mut::<table>();
    if (*view).table_count == 0 {
        return S_OK;
    }
    table = *(*view).table.offset(0 as isize);
    if (*table).fill.is_some() {
        status = (*table).fill.unwrap_unchecked()(table, (*view).cond);
    }
    if status as ::core::ffi::c_int == FILL_STATUS_FAILED as ::core::ffi::c_int {
        return WBEM_E_FAILED as HRESULT;
    }
    if (*table).num_rows == 0 {
        return S_OK;
    }
    len = min!((*table).num_rows, 16 as UINT);
    (*view).result = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<UINT>() as size_t),
    ) as *mut UINT;
    if (*view).result.is_null() {
        return E_OUTOFMEMORY;
    }
    i = 0 as UINT;
    while i < (*table).num_rows {
        let mut hr: HRESULT = 0;
        let mut val: LONGLONG = 0 as LONGLONG;
        let mut type_0: UINT = 0;
        if j >= len {
            let mut tmp: *mut UINT = ::core::ptr::null_mut::<UINT>();
            len = len.wrapping_mul(2 as UINT);
            tmp = realloc(
                (*view).result as *mut ::core::ffi::c_void,
                (len as size_t).wrapping_mul(::core::mem::size_of::<UINT>() as size_t),
            ) as *mut UINT;
            if tmp.is_null() {
                return E_OUTOFMEMORY;
            }
            (*view).result = tmp;
        }
        if status as ::core::ffi::c_int == FILL_STATUS_FILTERED as ::core::ffi::c_int {
            val = 1 as LONGLONG;
        } else {
            hr = eval_cond(
                table,
                i,
                (*view).cond,
                ::core::ptr::addr_of_mut!(val),
                ::core::ptr::addr_of_mut!(type_0),
            );
            if hr != S_OK {
                return hr;
            }
        }
        if val != 0 {
            let fresh15 = j;
            j = j.wrapping_add(1);
            *(*view).result.offset(fresh15 as isize) = i;
        }
        i = i.wrapping_add(1);
    }
    (*view).result_count = j;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn execute_view(view: *mut view) -> HRESULT {
    match (*view).type_ as u32 {
        VIEW_TYPE_ASSOCIATORS => {
            return exec_assoc_view(view);
        }
        VIEW_TYPE_SELECT => {
            return exec_select_view(view);
        }
        _ => {
            ERR!("unhandled type %u\n", (*view).type_);
            return E_INVALIDARG;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn create_query(ns: wbm_namespace) -> *mut query {
    let mut query: *mut query = core::ptr::null_mut::<query>();
    query = malloc(::core::mem::size_of::<query>() as size_t) as *mut query;
    if query.is_null() {
        return core::ptr::null_mut::<query>();
    }
    list_init(core::ptr::addr_of_mut!((*query).mem));
    (*query).ns = ns;
    (*query).refs = 1;
    return query;
}
#[no_mangle]
pub unsafe extern "C" fn free_query(query: *mut query) {
    let mut mem: *mut list = core::ptr::null_mut();
    let mut next: *mut list = core::ptr::null_mut();
    if query.is_null() {
        return;
    }
    destroy_view((*query).view);
    mem = (*query).mem.next;
    next = (*mem).next;
    while mem != core::ptr::addr_of_mut!((*query).mem) {
        free(mem as *mut core::ffi::c_void);
        mem = next;
        next = (*mem).next;
    }
    free(query as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn addref_query(query: *mut query) -> *mut query {
    InterlockedIncrement(core::ptr::addr_of_mut!((*query).refs) as *mut i32);
    return query;
}
#[no_mangle]
pub unsafe extern "C" fn release_query(query: *mut query) {
    if InterlockedDecrement(core::ptr::addr_of_mut!((*query).refs) as *mut i32) == 0 {
        free_query(query);
    }
}
#[no_mangle]
pub unsafe extern "C" fn exec_query(ns: wbm_namespace, str: *const WCHAR, result: *mut *mut IEnumWbemClassObject) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut query: *mut query;

    *result = core::ptr::null_mut();
    query = create_query(ns);
    if query.is_null() {
        return E_OUTOFMEMORY;
    }
    'done: {
        hr = parse_query(
            ns,
            str,
            core::ptr::addr_of_mut!((*query).view),
            core::ptr::addr_of_mut!((*query).mem),
        );
        if hr != S_OK {
            break 'done;
        }
        hr = execute_view((*query).view);
        if hr != S_OK {
            break 'done;
        }
        hr = EnumWbemClassObject_create(query, result as *mut LPVOID);
    }
    release_query(query);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn is_result_prop(view: *const view, name: *const WCHAR) -> BOOL {
    let mut prop: *const property = (*view).proplist;
    if prop.is_null() {
        return (TRUE) as BOOL;
    }
    while !prop.is_null() {
        if wcsicmp((*prop).name, name) == 0 {
            return (TRUE) as BOOL;
        }
        prop = (*prop).next;
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_system_prop(name: *const WCHAR) -> BOOL {
    return (*name.offset(0 as isize) == '_' as u16
        && *name.offset(1 as isize) == '_' as u16) as BOOL;
}

unsafe extern "C" fn build_proplist(
    mut table: *const table,
    mut row: UINT,
    mut count: UINT,
    mut len: *mut UINT,
) -> BSTR {
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut offset: UINT = 0;
    let mut values: *mut BSTR = core::ptr::null_mut::<BSTR>();
    let mut ret: BSTR = core::ptr::null_mut::<OLECHAR>();

    values = malloc(
        (count as size_t).wrapping_mul(core::mem::size_of::<BSTR>() as size_t),
    ) as *mut BSTR;
    if values.is_null() {
        return core::ptr::null_mut::<OLECHAR>();
    }

    j = 0 as UINT;
    *len = j;
    i = 0 as UINT;
    while i < (*table).num_cols {
        if ((*(*table).columns.offset(i as isize)).type_ & (COL_FLAG_KEY as UINT)) != 0 {
            let mut name: *const WCHAR = (*(*table).columns.offset(i as isize)).name;
            *values.offset(j as isize) = get_value_bstr(table, row, i);
            *len = (*len).wrapping_add(
                (lstrlenW(RUSTCONV_WSTR_50C513698848.as_ptr())
                    + lstrlenW(name as LPCWSTR)
                    + lstrlenW(*values.offset(j as isize) as LPCWSTR)) as UINT,
            );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    ret = SysAllocStringLen(core::ptr::null::<OLECHAR>(), *len);
    if !ret.is_null() {
        offset = 0 as UINT;
        j = offset;
        i = 0 as UINT;
        while i < (*table).num_cols {
            if ((*(*table).columns.offset(i as isize)).type_ & (COL_FLAG_KEY as UINT)) != 0 {
                let mut name_0: *const WCHAR = (*(*table).columns.offset(i as isize)).name;
                offset = offset.wrapping_add(swprintf(
                    ret.offset(offset as isize),
                    (*len).wrapping_sub(offset) as size_t,
                    RUSTCONV_WSTR_50C513698848.as_ptr(),
                    name_0,
                    *values.offset(j as isize),
                ) as UINT);
                if j < count.wrapping_sub(1 as UINT) {
                    let fresh21 = offset;
                    offset = offset.wrapping_add(1);
                    *ret.offset(fresh21 as isize) = ',' as i32 as OLECHAR;
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }

    i = 0 as UINT;
    while i < count {
        SysFreeString(*values.offset(i as isize));
        i = i.wrapping_add(1);
    }
    free(values as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn count_key_columns(table: *const table) -> UINT {
    let mut i: UINT = 0 as UINT;
    let mut num_keys: UINT = 0 as UINT;
    while i < (*table).num_cols {
        if (*(*table).columns.offset(i as isize)).type_ & (COL_FLAG_KEY) as UINT != 0 {
            num_keys = num_keys.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return num_keys;
}

unsafe extern "C" fn build_relpath(view: *const view, table_index: UINT, result_index: UINT, name: *const WCHAR) -> BSTR {
    let mut class: BSTR = core::ptr::null_mut();
    let mut proplist: BSTR = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut table: *mut table = *(*view).table.offset(table_index as isize);
    let mut row: UINT = *(*view).result.offset(result_index as isize);
    let mut num_keys: UINT = 0;
    let mut len: UINT = 0;

    if !(*view).proplist.is_null() {
        return core::ptr::null_mut();
    }

    'done: {
        class = SysAllocString((**(*view).table.offset(table_index as isize)).name as *const OLECHAR);
        if class.is_null() {
            return core::ptr::null_mut();
        }

        num_keys = count_key_columns(table);
        if num_keys == 0 {
            return class;
        }

        proplist = build_proplist(table, row, num_keys, core::ptr::addr_of_mut!(len));
        if proplist.is_null() {
            break 'done;
        }

        len = len.wrapping_add(
            (lstrlenW(RUSTCONV_WSTR_11BF324B77A7.as_ptr()) as UINT)
                .wrapping_add(SysStringLen(class)),
        );
        ret = SysAllocStringLen(core::ptr::null::<OLECHAR>(), len);
        if ret.is_null() {
            break 'done;
        }
        swprintf(ret, (len) as _, RUSTCONV_WSTR_11BF324B77A7.as_ptr(), class, proplist);
    }

    SysFreeString(class);
    SysFreeString(proplist);
    return ret;
}

unsafe extern "C" fn build_path(view: *const view, table_index: UINT, result_index: UINT, name: *const WCHAR) -> BSTR {
    let mut server: BSTR = core::ptr::null_mut();
    let mut namespace: BSTR = core::ptr::null_mut();
    let mut relpath: BSTR = core::ptr::null_mut();
    let mut ret: BSTR = core::ptr::null_mut();
    let mut len: UINT = 0;

    if !(*view).proplist.is_null() {
        return core::ptr::null_mut();
    }

    server = build_servername();
    if server.is_null() {
        return core::ptr::null_mut();
    }

    'done: {
        namespace = build_namespace();
        if namespace.is_null() {
            break 'done;
        }
        relpath = build_relpath(view, table_index, result_index, name);
        if relpath.is_null() {
            break 'done;
        }

        len = (lstrlenW(RUSTCONV_WSTR_69B67D5091D6.as_ptr()) as UINT)
            .wrapping_add(SysStringLen(server))
            .wrapping_add(SysStringLen(namespace))
            .wrapping_add(SysStringLen(relpath));
        ret = SysAllocStringLen(core::ptr::null_mut(), len);
        if ret.is_null() {
            break 'done;
        }
        swprintf(ret, (len) as _, RUSTCONV_WSTR_69B67D5091D6.as_ptr(), server, namespace, relpath);
    }

    SysFreeString(server);
    SysFreeString(namespace);
    SysFreeString(relpath);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn is_method(table: *const table, column: UINT) -> BOOL {
    return ((*(*table).columns.add(column as usize)).type_ & COL_FLAG_METHOD as UINT) as BOOL;
}

unsafe extern "C" fn count_properties(table: *const table) -> UINT {
    let mut i: UINT = 0;
    let mut num_props: UINT = 0;
    while i < (*table).num_cols {
        if is_method(table, i) == 0 {
            num_props = num_props.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return num_props;
}

unsafe extern "C" fn count_result_properties(mut view: *const view, mut table_index: UINT) -> UINT {
    let mut prop: *const property = (*view).proplist;
    let mut count: UINT = 0;
    if prop.is_null() {
        return count_properties(*(*view).table.offset(table_index as isize));
    }
    count = 1;
    loop {
        prop = (*prop).next;
        if prop.is_null() {
            break;
        }
        count = count.wrapping_add(1);
    }
    return count;
}

unsafe extern "C" fn get_system_propval(
    view: *const view,
    table_index: UINT,
    result_index: UINT,
    name: *const WCHAR,
    ret: *mut VARIANT,
    type_: *mut CIMTYPE,
    flavor: *mut LONG,
) -> HRESULT {
    if !flavor.is_null() {
        *flavor = (WBEM_FLAVOR_ORIGIN_SYSTEM) as i32;
    }

    if wcsicmp(name, RUSTCONV_WSTR_7867ED176693.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_BSTR as u16);
            (*ret).n1.n2.n3.bstrVal = SysAllocString((**(*view).table.add(table_index as usize)).name);
        }
        if !type_.is_null() {
            *type_ = (CIM_STRING) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_58D3394901F6.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_I4 as u16);
            (*ret).n1.n2.n3.lVal = (WBEM_GENUS_INSTANCE) as i32; /* FIXME */
        }
        if !type_.is_null() {
            *type_ = (CIM_SINT32) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_C1ACD37B084D.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_BSTR as u16);
            (*ret).n1.n2.n3.bstrVal = if !(*view).proplist.is_null() {
                core::ptr::null_mut()
            } else {
                build_namespace()
            };
            if (*ret).n1.n2.n3.bstrVal.is_null() {
                (*ret).n1.n2.vt = (VT_NULL as u16);
            }
        }
        if !type_.is_null() {
            *type_ = (CIM_STRING) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_2A2BA4ED3242.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_BSTR as u16);
            (*ret).n1.n2.n3.bstrVal = build_path(view, table_index, result_index, name);
            if (*ret).n1.n2.n3.bstrVal.is_null() {
                (*ret).n1.n2.vt = (VT_NULL as u16);
            }
        }
        if !type_.is_null() {
            *type_ = (CIM_STRING) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_D941F4A3DAAB.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_I4 as u16);
            (*ret).n1.n2.n3.lVal = (count_result_properties(view, table_index)) as i32;
        }
        if !type_.is_null() {
            *type_ = (CIM_SINT32) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_8D4BB356BC27.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_BSTR as u16);
            (*ret).n1.n2.n3.bstrVal = build_relpath(view, table_index, result_index, name);
            if (*ret).n1.n2.n3.bstrVal.is_null() {
                (*ret).n1.n2.vt = (VT_NULL as u16);
            }
        }
        if !type_.is_null() {
            *type_ = (CIM_STRING) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_F92732F4E83D.as_ptr()) == 0 {
        if !ret.is_null() {
            (*ret).n1.n2.vt = (VT_BSTR as u16);
            (*ret).n1.n2.n3.bstrVal = if !(*view).proplist.is_null() {
                core::ptr::null_mut()
            } else {
                build_servername()
            };
            if (*ret).n1.n2.n3.bstrVal.is_null() {
                (*ret).n1.n2.vt = (VT_NULL as u16);
            }
        }
        if !type_.is_null() {
            *type_ = (CIM_STRING) as i32;
        }
        return S_OK;
    }
    if wcsicmp(name, RUSTCONV_WSTR_5F37308D9698.as_ptr()) == 0 {
        if !ret.is_null() {
            let mut sa: *mut SAFEARRAY = core::ptr::null_mut();
            sa = SafeArrayCreateVector((VT_BSTR as u16), 0, 0);
            if !sa.is_null() {
            } else {
                return E_OUTOFMEMORY;
            }
            (*ret).n1.n2.vt = (VT_BSTR | (VT_ARRAY as i32)) as u16;
            (*ret).n1.n2.n3.parray = sa;
        }
        if !type_.is_null() {
            *type_ = (CIM_STRING | CIM_FLAG_ARRAY) as i32;
        }
        return S_OK;
    }

    FIXME!("system property %s not implemented\n", debugstr_w(name));
    return (WBEM_E_NOT_FOUND) as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn to_vartype(mut type_0: CIMTYPE) -> VARTYPE {
    match (type_0) as u32 {
        CIM_BOOLEAN => return (VT_BOOL as u16),

        CIM_STRING | CIM_REFERENCE | CIM_DATETIME => {
            return (VT_BSTR) as VARTYPE;
        }

        CIM_SINT8 => return (VT_I1 as u16),
        CIM_UINT8 => return (VT_UI1 as u16),
        CIM_SINT16 => return (VT_I2 as u16),

        CIM_UINT16 | CIM_SINT32 | CIM_UINT32 => {
            return (VT_I4) as VARTYPE;
        }

        CIM_SINT64 => return (VT_I8 as u16),
        CIM_UINT64 => return (VT_UI8 as u16),

        CIM_REAL32 => return (VT_R4 as u16),

        _ => {
            ERR!("unhandled type %lu\n", type_0);
        }
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn to_safearray(
    array: *const array,
    basetype: CIMTYPE,
) -> *mut SAFEARRAY {
    let mut ret: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let vartype: VARTYPE = to_vartype(basetype);
    let mut i: LONG = 0;
    if array.is_null() || {
        ret = SafeArrayCreateVector(vartype, 0, (*array).count as ULONG);
        ret.is_null()
    } {
        return core::ptr::null_mut::<SAFEARRAY>();
    }
    i = 0;
    while (i as UINT) < (*array).count {
        let mut ptr: *mut core::ffi::c_void = ((*array).ptr as *mut core::ffi::c_char)
            .offset((i as UINT).wrapping_mul((*array).elem_size) as isize)
            as *mut core::ffi::c_void;
        if vartype == (VT_BSTR as VARTYPE) {
            let str: BSTR = SysAllocString(*(ptr as *const *const WCHAR));
            if str.is_null()
                || SafeArrayPutElement(ret, &raw mut i, str as *mut core::ffi::c_void)
                    != S_OK
            {
                SysFreeString(str);
                SafeArrayDestroy(ret);
                return core::ptr::null_mut::<SAFEARRAY>();
            }
            SysFreeString(str);
        } else {
            let mut v: UINT32 = 0;
            if vartype == (VT_I4 as VARTYPE) && (basetype) as u32 == CIM_UINT16 {
                v = *(ptr as *mut UINT16) as UINT32;
                ptr = &raw mut v as *mut core::ffi::c_void;
            }
            if SafeArrayPutElement(ret, &raw mut i, ptr) != S_OK {
                SafeArrayDestroy(ret);
                return core::ptr::null_mut::<SAFEARRAY>();
            }
        }
        i += 1;
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn set_variant(mut type_0: VARTYPE, mut val: LONGLONG, mut val_ptr: *mut ::core::ffi::c_void, mut ret: *mut VARIANT) {
    if (type_0 as i32 & (VT_ARRAY as i32)) != 0 {
        (*ret).n1.n2.vt = type_0;
        (*ret).n1.n2.n3.parray = val_ptr as *mut SAFEARRAY;
        return;
    }
    let sw: i32 = type_0 as i32;
    if sw == VT_BOOL {
        (*ret).n1.n2.n3.boolVal = val as VARIANT_BOOL;
    } else if sw == VT_BSTR {
        (*ret).n1.n2.n3.bstrVal = val_ptr as BSTR;
    } else if sw == VT_I1 {
        (*ret).n1.n2.n3.cVal = val as core::ffi::c_schar;
    } else if sw == VT_UI1 {
        (*ret).n1.n2.n3.bVal = val as BYTE;
    } else if sw == VT_I2 {
        (*ret).n1.n2.n3.iVal = val as SHORT;
    } else if sw == VT_UI2 {
        (*ret).n1.n2.n3.uiVal = val as USHORT;
    } else if sw == VT_I4 {
        (*ret).n1.n2.n3.lVal = val as LONG;
    } else if sw == VT_UI4 {
        (*ret).n1.n2.n3.ulVal = val as ULONG;
    } else if sw == VT_NULL {
    } else if sw == VT_R4 {
        (*ret).n1.n2.n3.fltVal = *(core::ptr::addr_of_mut!(val) as *mut FLOAT);
    } else {
        ERR!("unhandled variant type %u\n", type_0 as u32);
        return;
    }
    (*ret).n1.n2.vt = type_0;
}

unsafe extern "C" fn map_view_index(
    view: *const view,
    index: UINT,
    table_index: *mut UINT,
    result_index: *mut UINT,
) -> HRESULT {
    if (*view).table.is_null() {
        return (WBEM_E_NOT_FOUND) as HRESULT;
    }

    match (*view).type_ {
        VIEW_TYPE_SELECT => {
            *table_index = 0;
            *result_index = index;
        }

        VIEW_TYPE_ASSOCIATORS => {
            *result_index = index;
            *table_index = *result_index;
        }

        _ => {
            ERR!("unhandled view type %u\n", (*view).type_);
            return (WBEM_E_FAILED) as HRESULT;
        }
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn get_view_table(view: *const view, index: UINT) -> *mut table {
    match (*view).type_ as UINT {
        VIEW_TYPE_SELECT => {
            return *(*view).table.offset(0 as isize);
        }
        VIEW_TYPE_ASSOCIATORS => {
            return *(*view).table.offset(index as isize);
        }
        _ => {
            ERR!("unhandled view type %u\n", (*view).type_);
            return core::ptr::null_mut::<table>();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn get_propval(view: *const view, index: UINT, name: *const WCHAR, ret: *mut VARIANT, type_: *mut CIMTYPE, flavor: *mut LONG) -> HRESULT {
    let mut hr: HRESULT;
    let mut column: UINT = 0;
    let mut row: UINT = 0;
    let mut table_index: UINT = 0;
    let mut result_index: UINT = 0;
    let mut table: *mut table = core::ptr::null_mut();
    let mut vartype: VARTYPE;
    let mut val_ptr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut val: LONGLONG = 0;

    hr = map_view_index(view, index, &raw mut table_index, &raw mut result_index);
    if hr != S_OK {
        return hr;
    }

    if is_system_prop(name) != 0 {
        return get_system_propval(view, table_index, result_index, name, ret, type_, flavor);
    }
    if (*view).result_count == 0 || is_result_prop(view, name) == 0 {
        return (WBEM_E_NOT_FOUND) as HRESULT;
    }

    table = *(*view).table.offset(table_index as isize);
    hr = get_column_index(table, name, &raw mut column);
    if hr != S_OK || is_method(table, column) != 0 {
        return (WBEM_E_NOT_FOUND) as HRESULT;
    }

    row = *(*view).result.offset(result_index as isize);
    hr = get_value(table, row, column, &raw mut val);
    if hr != S_OK {
        return hr;
    }

    if !type_.is_null() {
        *type_ = ((*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT) as CIMTYPE;
    }
    if !flavor.is_null() {
        *flavor = 0 as LONG;
    }

    if ret.is_null() {
        return S_OK;
    }

    vartype = to_vartype(
        ((*(*table).columns.offset(column as isize)).type_ & CIM_TYPE_MASK as UINT) as CIMTYPE,
    );
    if (*(*table).columns.offset(column as isize)).type_ & CIM_FLAG_ARRAY as UINT != 0 {
        let basetype: CIMTYPE =
            ((*(*table).columns.offset(column as isize)).type_ & CIM_TYPE_MASK as UINT) as CIMTYPE;

        val_ptr = to_safearray(val as *const array, basetype) as *mut core::ffi::c_void;
        if val_ptr.is_null() {
            vartype = VT_NULL as VARTYPE;
        } else {
            vartype = (vartype as core::ffi::c_int | VT_ARRAY as core::ffi::c_int) as VARTYPE;
        }
        set_variant(vartype, val, val_ptr, ret);
        return S_OK;
    }

    match (*(*table).columns.offset(column as isize)).type_ & COL_TYPE_MASK as UINT {
        CIM_STRING | CIM_REFERENCE | CIM_DATETIME => {
            if val != 0 {
                vartype = VT_BSTR as VARTYPE;
                val_ptr = SysAllocString(val as *const OLECHAR) as *mut core::ffi::c_void;
            } else {
                vartype = VT_NULL as VARTYPE;
            }
        }
        CIM_SINT64 => {
            vartype = VT_BSTR as VARTYPE;
            val_ptr = get_value_bstr(table, row, column) as *mut core::ffi::c_void;
        }
        CIM_UINT64 => {
            vartype = VT_BSTR as VARTYPE;
            val_ptr = get_value_bstr(table, row, column) as *mut core::ffi::c_void;
        }
        CIM_BOOLEAN
        | CIM_SINT8
        | CIM_UINT8
        | CIM_SINT16
        | CIM_UINT16
        | CIM_SINT32
        | CIM_UINT32
        | CIM_REAL32 => {}
        _ => {
            ERR!(
                "unhandled column type %u\n",
                (*(*table).columns.offset(column as isize)).type_
            );
            return (WBEM_E_FAILED) as HRESULT;
        }
    }

    set_variant(vartype, val, val_ptr, ret);
    return S_OK;
}

unsafe extern "C" fn to_cimtype(type_0: VARTYPE) -> CIMTYPE {
    match (type_0) as i32 {
        VT_BOOL => {
            return (CIM_BOOLEAN) as CIMTYPE;
        }
        VT_BSTR => {
            return (CIM_STRING) as CIMTYPE;
        }
        VT_I1 => {
            return (CIM_SINT8) as CIMTYPE;
        }
        VT_UI1 => {
            return (CIM_UINT8) as CIMTYPE;
        }
        VT_I2 => {
            return (CIM_SINT16) as CIMTYPE;
        }
        VT_UI2 => {
            return (CIM_UINT16) as CIMTYPE;
        }
        VT_I4 => {
            return (CIM_SINT32) as CIMTYPE;
        }
        VT_UI4 => {
            return (CIM_UINT32) as CIMTYPE;
        }
        VT_I8 => {
            return (CIM_SINT64) as CIMTYPE;
        }
        VT_UI8 => {
            return (CIM_UINT64) as CIMTYPE;
        }
        _ => {
            ERR!("unhandled type %u\n", type_0 as core::ffi::c_uint);
        }
    }
    return 0;
}

unsafe extern "C" fn to_array(var: *mut VARIANT, type_0: *mut CIMTYPE) -> *mut array {
    let mut ret: *mut array = core::ptr::null_mut::<array>();
    let mut bound: LONG = 0;
    let mut i: LONG = 0;
    let mut vartype: VARTYPE = 0;
    let mut basetype: CIMTYPE = 0;

    if SafeArrayGetVartype(V_ARRAY!(var), core::ptr::addr_of_mut!(vartype)) != S_OK {
        return core::ptr::null_mut::<array>();
    }
    basetype = to_cimtype(vartype);
    if basetype == 0 {
        return core::ptr::null_mut::<array>();
    }
    if SafeArrayGetUBound(V_ARRAY!(var), 1, core::ptr::addr_of_mut!(bound)) != S_OK {
        return core::ptr::null_mut::<array>();
    }
    ret = malloc(core::mem::size_of::<array>() as size_t) as *mut array;
    if ret.is_null() {
        return core::ptr::null_mut::<array>();
    }

    (*ret).count = (bound + 1) as UINT;
    (*ret).elem_size = get_type_size(basetype);
    (*ret).ptr = calloc(((*ret).count as size_t) as _, ((*ret).elem_size as size_t) as _);
    if (*ret).ptr.is_null() {
        free(ret as *mut core::ffi::c_void);
        return core::ptr::null_mut::<array>();
    }

    i = 0;
    while (i as UINT) < (*ret).count {
        let ptr: *mut core::ffi::c_void = ((*ret).ptr as *mut core::ffi::c_char)
            .offset((i as UINT).wrapping_mul((*ret).elem_size) as isize)
            as *mut core::ffi::c_void;
        if vartype == (VT_BSTR as VARTYPE) {
            let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
            if SafeArrayGetElement(
                V_ARRAY!(var),
                core::ptr::addr_of_mut!(i),
                core::ptr::addr_of_mut!(str) as *mut core::ffi::c_void,
            ) != S_OK
            {
                destroy_array(ret, basetype);
                return core::ptr::null_mut::<array>();
            }
            *(ptr as *mut *mut WCHAR) = wcsdup(str as *const wchar_t) as *mut WCHAR;
            SysFreeString(str);
            if (*(ptr as *mut *mut WCHAR)).is_null() {
                destroy_array(ret, basetype);
                return core::ptr::null_mut::<array>();
            }
        } else if SafeArrayGetElement(V_ARRAY!(var), core::ptr::addr_of_mut!(i), ptr) != S_OK {
            destroy_array(ret, basetype);
            return core::ptr::null_mut::<array>();
        }
        i += 1;
    }

    *type_0 = (basetype | (CIM_FLAG_ARRAY) as i32) as CIMTYPE;
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn to_longlong(
    var: *mut VARIANT,
    val: *mut LONGLONG,
    type_0: *mut CIMTYPE,
) -> HRESULT {
    if var.is_null() {
        *val = 0;
        return S_OK;
    }
    if (V_VT!(var) & VT_ARRAY) != 0 {
        *val = to_array(var, type_0) as INT_PTR as LONGLONG;
        if *val == 0 {
            return E_OUTOFMEMORY;
        }
        return S_OK;
    }
    match (V_VT!(var)) as i32 {
        VT_BOOL => {
            *val = V_BOOL!(var) as LONGLONG;
            *type_0 = (CIM_BOOLEAN) as i32;
        }
        VT_BSTR => {
            *val = wcsdup(V_BSTR!(var) as *const wchar_t) as INT_PTR as LONGLONG;
            if *val == 0 {
                return E_OUTOFMEMORY;
            }
            *type_0 = (CIM_STRING) as i32;
        }
        VT_I2 => {
            *val = V_I2!(var) as LONGLONG;
            *type_0 = (CIM_SINT16) as i32;
        }
        VT_UI2 => {
            *val = V_UI2!(var) as LONGLONG;
            *type_0 = (CIM_UINT16) as i32;
        }
        VT_I4 => {
            *val = V_I4!(var) as LONGLONG;
            *type_0 = (CIM_SINT32) as i32;
        }
        VT_UI4 => {
            *val = V_UI4!(var) as LONGLONG;
            *type_0 = (CIM_UINT32) as i32;
        }
        VT_NULL => {
            *val = 0;
        }
        _ => {
            ERR!("unhandled type %u\n", V_VT!(var) as c_uint); // C promotes the VARTYPE to int
            return (WBEM_E_FAILED) as HRESULT;
        }
    }
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn put_propval(
    view: *const view,
    index: UINT,
    name: *const WCHAR,
    var: *mut VARIANT,
    mut type_0: CIMTYPE,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut row: UINT = 0;
    let mut column: UINT = 0;
    let mut table_index: UINT = 0;
    let mut result_index: UINT = 0;
    let mut table: *mut table;
    let mut val: LONGLONG = 0;

    hr = map_view_index(
        view,
        index,
        core::ptr::addr_of_mut!(table_index),
        core::ptr::addr_of_mut!(result_index),
    );
    if hr != S_OK {
        return hr;
    }

    table = *(*view).table.offset(table_index as isize);
    hr = get_column_index(table, name, core::ptr::addr_of_mut!(column));
    if hr != S_OK {
        WINE_FIXME!("no support for creating new properties\n");
        return (WBEM_E_FAILED) as HRESULT;
    }
    if is_method(table, column) != 0
        || ((*(*table).columns.offset(column as isize)).type_ & (COL_FLAG_DYNAMIC as UINT)) == 0
    {
        return (WBEM_E_FAILED) as HRESULT;
    }

    hr = to_longlong(
        var,
        core::ptr::addr_of_mut!(val),
        core::ptr::addr_of_mut!(type_0),
    );
    if hr != S_OK {
        return hr;
    }

    row = *(*view).result.offset(result_index as isize);
    return set_value(table, row, column, val, type_0);
}
#[no_mangle]
pub unsafe extern "C" fn get_properties(
    view: *const view,
    index: UINT,
    flags: LONG,
    props: *mut *mut SAFEARRAY,
) -> HRESULT {
    let mut sa: *mut SAFEARRAY = core::ptr::null_mut::<SAFEARRAY>();
    let mut str: BSTR = core::ptr::null_mut::<OLECHAR>();
    let mut i: UINT = 0;
    let mut table_index: UINT = 0;
    let mut result_index: UINT = 0;
    let mut count: UINT = 0;
    let mut table: *mut table = core::ptr::null_mut::<table>();
    let mut hr: HRESULT = 0;
    let mut j: LONG = 0;

    hr = map_view_index(view, index, core::ptr::addr_of_mut!(table_index), core::ptr::addr_of_mut!(result_index));
    if hr != S_OK {
        return hr;
    }
    table = *(*view).table.offset(table_index as isize);

    if (flags & (WBEM_FLAG_NONSYSTEM_ONLY as LONG)) == 0 {
        count = count.wrapping_add(system_prop_count);
    }
    if (flags & (WBEM_FLAG_SYSTEM_ONLY as LONG)) == 0 {
        i = 0;
        while i < (*table).num_cols {
            if is_method(table, i) == 0
                && is_result_prop(view, (*(*table).columns.offset(i as isize)).name) != 0
            {
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }

    sa = SafeArrayCreateVector(
        (VT_BSTR as u16),
        0,
        count as ULONG,
    );
    if sa.is_null() {
        return E_OUTOFMEMORY;
    }

    if (flags & (WBEM_FLAG_NONSYSTEM_ONLY as LONG)) == 0 {
        j = 0;
        while (j as UINT) < system_prop_count {
            str = SysAllocString(system_props[j as usize]);
            if str.is_null()
                || SafeArrayPutElement(sa, core::ptr::addr_of_mut!(j), str as *mut core::ffi::c_void) != S_OK
            {
                SysFreeString(str);
                SafeArrayDestroy(sa);
                return E_OUTOFMEMORY;
            }
            SysFreeString(str);
            j += 1;
        }
    }
    if (flags & (WBEM_FLAG_SYSTEM_ONLY as LONG)) == 0 {
        i = 0;
        while i < (*table).num_cols {
            if !(is_method(table, i) != 0
                || is_result_prop(view, (*(*table).columns.offset(i as isize)).name) == 0)
            {
                str = SysAllocString((*(*table).columns.offset(i as isize)).name as *const OLECHAR);
                if str.is_null()
                    || SafeArrayPutElement(sa, core::ptr::addr_of_mut!(j), str as *mut core::ffi::c_void) != S_OK
                {
                    SysFreeString(str);
                    SafeArrayDestroy(sa);
                    return E_OUTOFMEMORY;
                }
                SysFreeString(str);
                j += 1;
            }
            i = i.wrapping_add(1);
        }
    }

    *props = sa;
    return S_OK;
}
