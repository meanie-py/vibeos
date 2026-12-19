use crate::msi::action::msi_get_loaded_component;
use crate::msi::action::msi_get_loaded_file;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0669F19CF893: [u16; 10] = [0x0025u16, 0x0064, 0x003A, 0x0020, 0x005B, 0x0025, 0x0064, 0x005D, 0x0020, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(msi): debug-channel declaration, no Rust equivalent emitted here.
// #define COBJMACROS: preprocessor-only, omitted.
// left_type(x): function-like macro, omitted (inlined at use sites as `(x & 0xF0)`).

pub const FORMAT_NULL: i32 = 0x0001;
pub const FORMAT_LITERAL: i32 = 0x0002;
pub const FORMAT_NUMBER: i32 = 0x0004;
pub const FORMAT_LBRACK: i32 = 0x0010;
pub const FORMAT_LBRACE: i32 = 0x0020;
pub const FORMAT_RBRACK: i32 = 0x0011;
pub const FORMAT_RBRACE: i32 = 0x0021;
pub const FORMAT_ESCAPE: i32 = 0x0040;
pub const FORMAT_PROPNULL: i32 = 0x0080;
pub const FORMAT_ERROR: i32 = 0x1000;
pub const FORMAT_FAIL: i32 = 0x2000;

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct format {
    pub package: *mut MSIPACKAGE,
    pub record: *mut MSIRECORD,
    pub deformatted: LPWSTR,
    pub len: i32,
    pub n: i32,
    pub propfailed: BOOL,
    pub groupfailed: BOOL,
    pub groups: i32,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct form_str {
    pub entry: list,
    pub n: i32,
    pub len: i32,
    pub type_: i32,
    pub propfound: BOOL,
    pub nonprop: BOOL,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct stack {
    pub items: list,
}

unsafe extern "C" fn create_stack() -> *mut stack {
    let mut stack: *mut stack = malloc(core::mem::size_of::<stack>()) as *mut stack;
    list_init(core::ptr::addr_of_mut!((*stack).items));
    return stack;
}

unsafe extern "C" fn free_stack(stack: *mut stack) {
    while list_empty(&raw mut (*stack).items) == 0 {
        let str: *mut form_str = (list_head(&raw mut (*stack).items) as *mut u8)
            .sub(core::mem::offset_of!(form_str, entry)) as *mut form_str;
        list_remove(&raw mut (*str).entry);
        free(str as *mut core::ffi::c_void);
    }

    free(stack as *mut core::ffi::c_void);
}

unsafe extern "C" fn stack_push(stack: *mut stack, str: *mut form_str) {
    list_add_head(
        core::ptr::addr_of_mut!((*stack).items),
        core::ptr::addr_of_mut!((*str).entry),
    );
}

unsafe extern "C" fn stack_pop(stack: *mut stack) -> *mut form_str {
    let mut ret: *mut form_str = core::ptr::null_mut::<form_str>();

    if list_empty(core::ptr::addr_of_mut!((*stack).items)) != 0 {
        return core::ptr::null_mut::<form_str>();
    }

    ret = (list_head(core::ptr::addr_of_mut!((*stack).items)) as *mut u8)
        .sub(core::mem::offset_of!(form_str, entry)) as *mut form_str;
    list_remove(core::ptr::addr_of_mut!((*ret).entry));
    return ret;
}

unsafe extern "C" fn stack_find(stack: *mut stack, type_0: i32) -> *mut form_str {
    let mut str: *mut form_str = core::ptr::null_mut();
    str = ((*stack).items.next as *mut u8)
        .sub(core::mem::offset_of!(form_str, entry)) as *mut form_str;
    while core::ptr::addr_of_mut!((*str).entry) != core::ptr::addr_of_mut!((*stack).items) {
        if (*str).type_ == type_0 {
            return str;
        }
        str = ((*str).entry.next as *mut u8)
            .sub(core::mem::offset_of!(form_str, entry)) as *mut form_str;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn stack_peek(mut stack: *mut stack) -> *mut form_str {
    return (list_head(core::ptr::addr_of_mut!((*stack).items)) as *mut u8).offset(
        -(core::mem::offset_of!(form_str, entry) as isize),
    ) as *mut form_str;
}

unsafe extern "C" fn get_formstr_data(format: *mut format, str: *mut form_str) -> *const WCHAR {
    return (*format).deformatted.offset((*str).n as isize) as *const WCHAR;
}

unsafe extern "C" fn dup_formstr(
    format: *mut format,
    str: *mut form_str,
    ret_len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut val: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

    if (*str).len == 0 {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    val = malloc(
        (((*str).len + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if !val.is_null() {
        memcpy(
            val as *mut ::core::ffi::c_void,
            get_formstr_data(format, str) as *const ::core::ffi::c_void,
            ((*str).len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        );
        *val.offset((*str).len as isize) = 0;
        *ret_len = (*str).len;
    }
    return val;
}

unsafe extern "C" fn deformat_index(
    format: *mut format,
    str: *mut form_str,
    ret_len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut val: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut field: ::core::ffi::c_int = 0;

    val = malloc(
        (((*str).len + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if val.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    lstrcpynW(
        val as LPWSTR,
        get_formstr_data(format, str) as LPCWSTR,
        (*str).len + 1,
    );
    field = wcstol(
        val,
        ::core::ptr::null_mut::<*mut wchar_t>(),
        10,
    ) as ::core::ffi::c_int;
    free(val as *mut ::core::ffi::c_void);

    if MSI_RecordIsNull((*format).record, field as UINT) != 0
        || MSI_RecordGetStringW(
            (*format).record,
            field as UINT,
            ::core::ptr::null_mut::<WCHAR>(),
            ::core::ptr::addr_of_mut!(len),
        ) != 0
    {
        return ::core::ptr::null_mut::<WCHAR>();
    }

    len = len.wrapping_add(1);
    ret = malloc((len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t))
        as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    *ret.offset(0 as isize) = 0 as WCHAR;
    if MSI_RecordGetStringW(
        (*format).record,
        field as UINT,
        ret as LPWSTR,
        ::core::ptr::addr_of_mut!(len),
    ) != 0
    {
        free(ret as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    *ret_len = len as ::core::ffi::c_int;
    return ret;
}

unsafe extern "C" fn deformat_property(
    format: *mut format,
    str: *mut form_str,
    ret_len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut prop: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut len: DWORD = 0;
    let mut r: UINT = 0;

    prop = malloc(
        (((*str).len + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if prop.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    lstrcpynW(
        prop,
        get_formstr_data(format, str),
        (*str).len + 1,
    );

    r = msi_get_property(
        (*(*format).package).db,
        prop,
        ::core::ptr::null_mut::<WCHAR>(),
        ::core::ptr::addr_of_mut!(len),
    );
    if r != ERROR_SUCCESS as UINT && r != ERROR_MORE_DATA as UINT {
        free(prop as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    len = len.wrapping_add(1);
    ret = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if !ret.is_null() {
        msi_get_property(
            (*(*format).package).db,
            prop,
            ret,
            ::core::ptr::addr_of_mut!(len),
        );
    }
    free(prop as *mut ::core::ffi::c_void);
    *ret_len = len as ::core::ffi::c_int;
    return ret;
}

unsafe extern "C" fn deformat_component(format: *mut format, str: *mut form_str, ret_len: *mut ::core::ffi::c_int) -> *mut WCHAR {
    let mut key: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut ret: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut comp: *mut MSICOMPONENT = ::core::ptr::null_mut::<MSICOMPONENT>();
    key = malloc(
        (((*str).len + 1) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if key.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    lstrcpynW(
        key as LPWSTR,
        get_formstr_data(format, str) as LPCWSTR,
        (*str).len + 1,
    );
    comp = msi_get_loaded_component((*format).package, key);
    if comp.is_null() {
        free(key as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<WCHAR>();
    }
    if (*comp).Action as ::core::ffi::c_int == INSTALLSTATE_SOURCE {
        ret = msi_resolve_source_folder(
            (*format).package,
            (*comp).Directory as *const WCHAR,
            ::core::ptr::null_mut::<*mut MSIFOLDER>(),
        );
    } else {
        ret = wcsdup(
            msi_get_target_folder((*format).package, (*comp).Directory as *const WCHAR)
                as *const wchar_t,
        ) as *mut WCHAR;
    }
    if !ret.is_null() {
        *ret_len = lstrlenW(ret as LPCWSTR);
    } else {
        *ret_len = 0;
    }
    free(key as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn deformat_file(
    format: *mut format,
    str: *mut form_str,
    shortname: BOOL,
    ret_len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut key: *mut WCHAR = core::ptr::null_mut();
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut file: *const MSIFILE = core::ptr::null();
    let mut len: DWORD = 0;

    key = malloc(
        (((*str).len + 1) as usize)
            .wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if key.is_null() {
        return core::ptr::null_mut();
    }
    lstrcpynW(
        key as LPWSTR,
        get_formstr_data(format, str) as LPCWSTR,
        (*str).len + 1,
    );

    file = msi_get_loaded_file((*format).package, key);
    'done: {
        if file.is_null() {
            break 'done;
        }
        if shortname == 0 {
            ret = wcsdup((*file).TargetPath as *const wchar_t) as *mut WCHAR;
            if !ret.is_null() {
                len = lstrlenW(ret as LPCWSTR) as DWORD;
            }
            break 'done;
        }
        len = GetShortPathNameW(
            (*file).TargetPath as LPCWSTR,
            core::ptr::null_mut::<WCHAR>(),
            0,
        );
        if len == 0 {
            ret = wcsdup((*file).TargetPath as *const wchar_t) as *mut WCHAR;
            if !ret.is_null() {
                len = lstrlenW(ret as LPCWSTR) as DWORD;
            }
            break 'done;
        }
        len = len.wrapping_add(1);
        ret = malloc(
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
        ) as *mut WCHAR;
        if !ret.is_null() {
            len = GetShortPathNameW((*file).TargetPath as LPCWSTR, ret as LPWSTR, len);
        }
    }

    free(key as *mut ::core::ffi::c_void);
    *ret_len = len as ::core::ffi::c_int;
    return ret;
}

unsafe extern "C" fn deformat_environment(
    format: *mut format,
    str: *mut form_str,
    ret_len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut key: *mut WCHAR;
    let mut ret: *mut WCHAR = core::ptr::null_mut();
    let mut len: DWORD;

    key = malloc(
        (((*str).len + 1) as usize) * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    if key.is_null() {
        return core::ptr::null_mut();
    }
    lstrcpynW(
        key as LPWSTR,
        get_formstr_data(format, str) as LPCWSTR,
        (*str).len + 1,
    );

    len = GetEnvironmentVariableW(key as LPCWSTR, core::ptr::null_mut(), 0);
    if len != 0 {
        len = len.wrapping_add(1);
        ret = malloc((len as usize) * core::mem::size_of::<WCHAR>()) as *mut WCHAR;
        if !ret.is_null() {
            *ret_len = GetEnvironmentVariableW(key as LPCWSTR, ret as LPWSTR, len) as ::core::ffi::c_int;
        }
    }
    free(key as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn deformat_literal(
    format: *mut format,
    str: *mut form_str,
    propfound: *mut BOOL,
    type_: *mut ::core::ffi::c_int,
    len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let data: LPCWSTR = get_formstr_data(format, str) as LPCWSTR;
    let mut replaced: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let ch: ::core::ffi::c_char =
        *data.offset(0 as isize) as ::core::ffi::c_char;

    if ch as i32 == '\\' as i32 {
        (*str).n += 1;
        if (*str).len == 1 {
            (*str).len = 0;
            replaced = ::core::ptr::null_mut::<WCHAR>();
        } else {
            (*str).len = 1;
            replaced = dup_formstr(format, str, len);
        }
    } else if ch as i32 == '~' as i32 {
        if (*str).len != 1 {
            replaced = ::core::ptr::null_mut::<WCHAR>();
        } else {
            replaced = malloc(::core::mem::size_of::<WCHAR>()) as *mut WCHAR;
            if !replaced.is_null() {
                *replaced = 0;
                *len = 0;
            }
        }
    } else if ch as i32 == '%' as i32
        || ch as i32 == '#' as i32
        || ch as i32 == '!' as i32
        || ch as i32 == '$' as i32
    {
        (*str).n += 1;
        (*str).len -= 1;

        match ch as i32 {
            37 => {
                replaced = deformat_environment(format, str, len);
            }
            35 => {
                replaced = deformat_file(format, str, (FALSE) as BOOL, len);
            }
            33 => {
                replaced = deformat_file(format, str, (TRUE) as BOOL, len);
            }
            36 => {
                replaced = deformat_component(format, str, len);
            }
            _ => {}
        }

        *type_ = FORMAT_LITERAL;
    } else {
        replaced = deformat_property(format, str, len);
        *type_ = FORMAT_LITERAL;

        if !replaced.is_null() {
            *propfound = (TRUE as i32);
        } else {
            (*format).propfailed = (TRUE as i32);
        }
    }

    return replaced;
}

unsafe extern "C" fn build_default_format(record: *const MSIRECORD) -> *mut WCHAR {
    let mut i: ::core::ffi::c_int;
    let count: ::core::ffi::c_int = MSI_RecordGetFieldCount(record) as ::core::ffi::c_int;
    let mut ret: *mut WCHAR;
    let mut tmp: *mut WCHAR;
    let mut buf: [WCHAR; 26] = [0 as WCHAR; 26];
    let mut size: DWORD = 1 as DWORD;

    ret = malloc(::core::mem::size_of::<WCHAR>() as size_t) as *mut WCHAR;
    if ret.is_null() {
        return ::core::ptr::null_mut::<WCHAR>();
    }
    *ret.offset(0 as isize) = 0 as WCHAR;

    i = 1 as ::core::ffi::c_int;
    while i <= count {
        size = size.wrapping_add(swprintf(
            buf.as_mut_ptr(),
            (ARRAY_SIZE!(buf)) as _,
            RUSTCONV_WSTR_0669F19CF893.as_ptr(),
            i,
            i,
        ) as DWORD);
        tmp = realloc(
            ret as *mut ::core::ffi::c_void,
            (size as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as *mut WCHAR;
        if tmp.is_null() {
            free(ret as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<WCHAR>();
        }
        ret = tmp;
        lstrcatW(ret as LPWSTR, buf.as_ptr() as LPCWSTR);
        i += 1;
    }
    return ret;
}

unsafe extern "C" fn format_is_number(x: WCHAR) -> BOOL {
    return ((x as i32 >= '0' as i32) && (x as i32 <= '9' as i32)) as BOOL;
}

unsafe extern "C" fn format_str_is_number(mut str: LPWSTR) -> BOOL {
    let mut ptr: LPWSTR = core::ptr::null_mut::<WCHAR>();
    ptr = str;
    while *ptr != 0 {
        if format_is_number(*ptr) == 0 {
            return (FALSE) as BOOL;
        }
        ptr = ptr.offset(1);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn format_is_alpha(x: WCHAR) -> BOOL {
    return (format_is_number(x) == 0
        && x as core::ffi::c_int != '\0' as core::ffi::c_int
        && x as core::ffi::c_int != '[' as core::ffi::c_int
        && x as core::ffi::c_int != ']' as core::ffi::c_int
        && x as core::ffi::c_int != '{' as core::ffi::c_int
        && x as core::ffi::c_int != '}' as core::ffi::c_int) as core::ffi::c_int;
}

unsafe extern "C" fn format_is_literal(x: WCHAR) -> BOOL {
    return (format_is_alpha(x) != 0 || format_is_number(x) != 0) as i32;
}

unsafe extern "C" fn format_lex(
    mut format: *mut format,
    mut out: *mut *mut form_str,
) -> ::core::ffi::c_int {
    let mut type_0: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 1;
    let mut str: *mut form_str = ::core::ptr::null_mut::<form_str>();
    let mut data: LPCWSTR = ::core::ptr::null::<WCHAR>();
    let mut ch: WCHAR = 0;

    *out = ::core::ptr::null_mut::<form_str>();

    if (*format).deformatted.is_null() {
        return FORMAT_NULL;
    }

    *out = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<form_str>() as size_t) as _,
    ) as *mut form_str;
    if (*out).is_null() {
        return FORMAT_FAIL;
    }

    str = *out;
    (*str).n = (*format).n;
    (*str).len = 1;
    data = get_formstr_data(format, str) as LPCWSTR;

    ch = *data.offset(0 as isize);
    match ch as ::core::ffi::c_int {
        123 => {
            // '{'
            type_0 = FORMAT_LBRACE;
        }
        125 => {
            // '}'
            type_0 = FORMAT_RBRACE;
        }
        91 => {
            // '['
            type_0 = FORMAT_LBRACK;
        }
        93 => {
            // ']'
            type_0 = FORMAT_RBRACK;
        }
        126 => {
            // '~'
            type_0 = FORMAT_PROPNULL;
        }
        0 => {
            // '\0'
            type_0 = FORMAT_NULL;
        }
        _ => {
            type_0 = 0;
        }
    }

    if type_0 != 0 {
        (*str).type_ = type_0;
        (*format).n += 1;
        return type_0;
    }

    if ch as ::core::ffi::c_int == '\\' as i32 {
        while *data.offset(len as isize) as ::core::ffi::c_int != 0
            && *data.offset(len as isize) as ::core::ffi::c_int != ']' as i32
        {
            len += 1;
        }

        type_0 = FORMAT_ESCAPE;
    } else if format_is_alpha(ch) != 0 {
        while format_is_literal(*data.offset(len as isize)) != 0 {
            len += 1;
        }

        type_0 = FORMAT_LITERAL;
    } else if format_is_number(ch) != 0 {
        while format_is_number(*data.offset(len as isize)) != 0 {
            len += 1;
        }

        type_0 = FORMAT_NUMBER;

        if *data.offset(len as isize) as ::core::ffi::c_int != ']' as i32 {
            while format_is_literal(*data.offset(len as isize)) != 0 {
                len += 1;
            }

            type_0 = FORMAT_LITERAL;
        }
    } else {
        ERR!("Got unknown character %c(%x)\n", ch as core::ffi::c_uint, ch as core::ffi::c_uint);
        return FORMAT_ERROR;
    }

    (*format).n += len;
    (*str).len = len;
    (*str).type_ = type_0;

    return type_0;
}

unsafe extern "C" fn format_replace(
    format: *mut format,
    propfound: BOOL,
    nonprop: BOOL,
    oldsize: ::core::ffi::c_int,
    type_0: ::core::ffi::c_int,
    replace: *mut WCHAR,
    len: ::core::ffi::c_int,
) -> *mut form_str {
    let mut ret: *mut form_str = ::core::ptr::null_mut::<form_str>();
    let mut str: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut ptr: LPWSTR = ::core::ptr::null_mut::<WCHAR>();
    let mut size: DWORD = 0 as DWORD;
    let mut n: ::core::ffi::c_int = 0;

    if !replace.is_null() {
        if len == 0 {
            size = 1 as DWORD;
        } else {
            size = len as DWORD;
        }
    }

    size = size.wrapping_sub(oldsize as DWORD);
    size = ((*format).len as DWORD)
        .wrapping_add(size)
        .wrapping_add(1 as DWORD);

    if size <= 1 as DWORD {
        free((*format).deformatted as *mut ::core::ffi::c_void);
        (*format).deformatted = ::core::ptr::null_mut::<WCHAR>();
        (*format).len = 0 as ::core::ffi::c_int;
        return ::core::ptr::null_mut::<form_str>();
    }

    str = malloc(
        (size as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as LPWSTR;
    if str.is_null() {
        return ::core::ptr::null_mut::<form_str>();
    }

    *str.offset(0 as isize) = '\0' as i32 as WCHAR;
    memcpy(
        str as *mut ::core::ffi::c_void,
        (*format).deformatted as *const ::core::ffi::c_void,
        ((*format).n as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );
    n = (*format).n;

    if !replace.is_null() {
        if len == 0 {
            let fresh15 = n;
            n = n + 1;
            *str.offset(fresh15 as isize) = 0 as WCHAR;
        } else {
            memcpy(
                str.offset(n as isize) as *mut ::core::ffi::c_void,
                replace as *const ::core::ffi::c_void,
                (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
            );
            n += len;
            *str.offset(n as isize) = 0 as WCHAR;
        }
    }

    ptr = (*format)
        .deformatted
        .offset(((*format).n + oldsize) as isize);
    memcpy(
        str.offset(n as isize) as *mut ::core::ffi::c_void,
        ptr as *const ::core::ffi::c_void,
        ((lstrlenW(ptr as LPCWSTR) + 1 as ::core::ffi::c_int)
            as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    );

    free((*format).deformatted as *mut ::core::ffi::c_void);
    (*format).deformatted = str;
    (*format).len = size.wrapping_sub(1 as DWORD) as ::core::ffi::c_int;

    /* don't reformat the NULL */
    if !replace.is_null() && len == 0 {
        (*format).n += 1;
    }

    if replace.is_null() {
        return ::core::ptr::null_mut::<form_str>();
    }

    ret = calloc(
        (1 as size_t) as _,
        (::core::mem::size_of::<form_str>() as size_t) as _,
    ) as *mut form_str;
    if ret.is_null() {
        return ::core::ptr::null_mut::<form_str>();
    }

    (*ret).len = len;
    (*ret).type_ = type_0;
    (*ret).n = (*format).n;
    (*ret).propfound = propfound;
    (*ret).nonprop = nonprop;

    return ret;
}

unsafe extern "C" fn replace_stack_group(
    format: *mut format,
    values: *mut stack,
    propfound: *mut BOOL,
    nonprop: *mut BOOL,
    oldsize: *mut ::core::ffi::c_int,
    type_0: *mut ::core::ffi::c_int,
    len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut replaced: *mut WCHAR = core::ptr::null_mut();
    let mut content: *mut form_str = core::ptr::null_mut();
    let mut node: *mut form_str = core::ptr::null_mut();
    let mut n: ::core::ffi::c_int;

    *nonprop = (FALSE as i32);
    *propfound = (FALSE as i32);

    node = stack_pop(values);
    n = (*node).n;
    *oldsize = (*node).len;
    free(node as *mut ::core::ffi::c_void);

    loop {
        node = stack_pop(values);
        if node.is_null() {
            break;
        }
        *oldsize += (*node).len;

        if (*node).nonprop != 0 {
            *nonprop = (TRUE as i32);
        }

        if (*node).propfound != 0 {
            *propfound = (TRUE as i32);
        }

        free(node as *mut ::core::ffi::c_void);
    }

    content = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<form_str>() as usize) as _,
    ) as *mut form_str;
    (*content).n = n;
    (*content).len = *oldsize;
    (*content).type_ = FORMAT_LITERAL;

    if (*format).groupfailed == 0
        && (*oldsize == 2
            || ((*format).propfailed != 0 && *nonprop == 0))
    {
        free(content as *mut ::core::ffi::c_void);
        return core::ptr::null_mut();
    } else if *(*format)
        .deformatted
        .offset(((*content).n + 1) as isize)
        == '{' as WCHAR
        && *(*format)
            .deformatted
            .offset(((*content).n + (*content).len - 2) as isize)
            == '}' as WCHAR
    {
        (*format).groupfailed = (FALSE as i32);
        (*content).len = 0;
    } else if *propfound != 0
        && *nonprop == 0
        && (*format).groupfailed == 0
        && (*format).groups == 0
    {
        (*content).n += 1;
        (*content).len -= 2;
    } else {
        if (*format).groups != 0 {
            (*format).groupfailed = (TRUE as i32);
        }
        *nonprop = (TRUE as i32);
    }

    replaced = dup_formstr(format, content, len);
    *type_0 = (*content).type_;
    free(content as *mut ::core::ffi::c_void);

    if (*format).groups == 0 {
        (*format).propfailed = (FALSE as i32);
    }

    return replaced;
}

unsafe extern "C" fn replace_stack_prop(
    format: *mut format,
    values: *mut stack,
    propfound: *mut BOOL,
    nonprop: *mut BOOL,
    oldsize: *mut ::core::ffi::c_int,
    type_0: *mut ::core::ffi::c_int,
    len: *mut ::core::ffi::c_int,
) -> *mut WCHAR {
    let mut replaced: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut content: *mut form_str = core::ptr::null_mut::<form_str>();
    let mut node: *mut form_str = core::ptr::null_mut::<form_str>();
    let mut n: ::core::ffi::c_int = 0;

    *propfound = FALSE as BOOL;
    *nonprop = FALSE as BOOL;

    node = stack_pop(values);
    n = (*node).n;
    *oldsize = (*node).len;
    *type_0 = (*stack_peek(values)).type_;
    free(node as *mut ::core::ffi::c_void);

    loop {
        node = stack_pop(values);
        if node.is_null() {
            break;
        }
        *oldsize += (*node).len;

        if *type_0 != FORMAT_ESCAPE
            && !stack_peek(values).is_null()
            && (*node).type_ != *type_0
        {
            *type_0 = FORMAT_LITERAL;
        }

        free(node as *mut ::core::ffi::c_void);
    }

    content = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<form_str>() as usize) as _,
    ) as *mut form_str;
    (*content).n = n + 1;
    (*content).len = *oldsize - 2;
    (*content).type_ = *type_0;

    if *type_0 == FORMAT_NUMBER && !(*format).record.is_null() {
        replaced = deformat_index(format, content, len);
        if !replaced.is_null() {
            *propfound = TRUE as BOOL;
        } else {
            (*format).propfailed = TRUE as BOOL;
        }

        if !replaced.is_null() {
            *type_0 = if format_str_is_number(replaced as LPWSTR) != 0 {
                FORMAT_NUMBER
            } else {
                FORMAT_LITERAL
            };
        }
    } else if !(*format).package.is_null() {
        replaced = deformat_literal(format, content, propfound, type_0, len);
    } else {
        *nonprop = TRUE as BOOL;
        (*content).n -= 1;
        (*content).len += 2;
        replaced = dup_formstr(format, content, len);
    }

    free(content as *mut ::core::ffi::c_void);
    return replaced;
}

unsafe extern "C" fn replace_stack(
    mut format: *mut format,
    mut stack: *mut stack,
    mut values: *mut stack,
) -> UINT {
    let mut replaced: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut beg: *mut form_str = ::core::ptr::null_mut::<form_str>();
    let mut top: *mut form_str = ::core::ptr::null_mut::<form_str>();
    let mut node: *mut form_str = ::core::ptr::null_mut::<form_str>();
    let mut propfound: BOOL = FALSE as BOOL;
    let mut nonprop: BOOL = FALSE as BOOL;
    let mut group: BOOL = FALSE as BOOL;
    let mut type_0: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut oldsize: ::core::ffi::c_int = 0;

    node = stack_peek(values);
    type_0 = (*node).type_;
    n = (*node).n;

    if type_0 == FORMAT_LBRACK {
        replaced = replace_stack_prop(
            format,
            values,
            &raw mut propfound,
            &raw mut nonprop,
            &raw mut oldsize,
            &raw mut type_0,
            &raw mut len,
        );
    } else if type_0 == FORMAT_LBRACE {
        replaced = replace_stack_group(
            format,
            values,
            &raw mut propfound,
            &raw mut nonprop,
            &raw mut oldsize,
            &raw mut type_0,
            &raw mut len,
        );
        group = TRUE as BOOL;
    }

    (*format).n = n;
    beg = format_replace(format, propfound, nonprop, oldsize, type_0, replaced, len);
    free(replaced as *mut ::core::ffi::c_void);
    if beg.is_null() {
        return ERROR_SUCCESS as UINT;
    }

    (*format).n = (*beg).n + (*beg).len;

    top = stack_peek(stack);
    if !top.is_null() {
        type_0 = (*top).type_;

        if (type_0 == FORMAT_LITERAL || type_0 == FORMAT_NUMBER)
            && type_0 == (*beg).type_
        {
            (*top).len += (*beg).len;

            if group != 0 {
                (*top).nonprop = FALSE as BOOL;
            }

            if type_0 == FORMAT_LITERAL {
                (*top).nonprop = (*beg).nonprop;
            }

            if (*beg).propfound != 0 {
                (*top).propfound = TRUE as BOOL;
            }

            free(beg as *mut ::core::ffi::c_void);
            return ERROR_SUCCESS as UINT;
        }
    }

    stack_push(stack, beg);
    return ERROR_SUCCESS as UINT;
}

unsafe extern "C" fn verify_format(mut data: LPWSTR) -> BOOL {
    let mut count: i32 = 0;
    while *data != 0 {
        // An escaped `\[` is skipped as a pair. Looking back at data[-1] read before the
        // start of the string for a leading `[` (Wine 4a40d91b).
        if *data == '\\' as u16 && *data.offset(1) == '[' as u16 {
            data = data.offset(2);
            continue;
        }
        if *data == '[' as u16 {
            count += 1;
        } else if *data == ']' as u16 {
            count -= 1;
        }
        data = data.offset(1);
    }
    if count > 0 {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn deformat_string_internal(
    mut package: *mut MSIPACKAGE,
    mut ptr: LPCWSTR,
    mut data: *mut *mut WCHAR,
    mut len: *mut DWORD,
    mut record: *mut MSIRECORD,
) -> DWORD {
    let mut format: format = core::mem::zeroed();
    let mut str: *mut form_str = core::ptr::null_mut::<form_str>();
    let mut stack: *mut stack = core::ptr::null_mut::<stack>();
    let mut temp: *mut stack = core::ptr::null_mut::<stack>();
    let mut node: *mut form_str = core::ptr::null_mut::<form_str>();
    let mut type_0: ::core::ffi::c_int = 0;

    if ptr.is_null() {
        *data = core::ptr::null_mut::<WCHAR>();
        *len = 0 as DWORD;
        return ERROR_SUCCESS as DWORD;
    }

    *data = wcsdup(ptr as *const WCHAR) as *mut WCHAR;
    *len = lstrlenW(ptr) as DWORD;

    ZeroMemory!(
        &raw mut format as *mut ::core::ffi::c_void,
        core::mem::size_of::<format>() as usize,
    );
    format.package = package;
    format.record = record;
    format.deformatted = *data as LPWSTR;
    format.len = *len as ::core::ffi::c_int;

    if verify_format(*data) == 0 {
        return ERROR_SUCCESS as DWORD;
    }

    stack = create_stack();
    temp = create_stack();

    loop {
        type_0 = format_lex(&raw mut format, &raw mut str);
        if !(type_0 != FORMAT_NULL) {
            break;
        }
        if type_0 == FORMAT_LBRACK
            || type_0 == FORMAT_LBRACE
            || type_0 == FORMAT_LITERAL
            || type_0 == FORMAT_NUMBER
            || type_0 == FORMAT_ESCAPE
            || type_0 == FORMAT_PROPNULL
        {
            if type_0 == FORMAT_LBRACE {
                format.propfailed = (FALSE as i32);
                format.groups += 1;
            } else if type_0 == FORMAT_ESCAPE
                && stack_find(stack, FORMAT_LBRACK).is_null()
            {
                format.n -= (*str).len - 1;
                (*str).len = 1;
            }

            stack_push(stack, str);
        } else if type_0 == FORMAT_RBRACK || type_0 == FORMAT_RBRACE {
            if type_0 == FORMAT_RBRACE {
                format.groups -= 1;
            }

            stack_push(stack, str);

            if !stack_find(stack, type_0 & 0xF0).is_null() {
                loop {
                    node = stack_pop(stack);
                    stack_push(temp, node);
                    if !((*node).type_ != (type_0 & 0xF0)) {
                        break;
                    }
                }

                replace_stack(&raw mut format, stack, temp);
            }
        }
    }

    *data = format.deformatted as *mut WCHAR;
    *len = format.len as DWORD;

    free(str as *mut ::core::ffi::c_void);
    free_stack(stack);
    free_stack(temp);

    return ERROR_SUCCESS as DWORD;
}
#[no_mangle]
pub unsafe extern "C" fn MSI_FormatRecordW(mut package: *mut MSIPACKAGE, mut record: *mut MSIRECORD, mut buffer: LPWSTR, mut size: LPDWORD) -> UINT {
    let mut format: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut deformated: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut rc: UINT = ERROR_INVALID_PARAMETER as UINT;
    let mut len: DWORD = 0;
    let mut record_deformated: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    let mut field_count: core::ffi::c_int = 0;
    let mut i: core::ffi::c_int = 0;

    'end: {
        dump_record(record);

        format = msi_dup_record_field(record, 0 as INT);
        if format.is_null() {
            format = build_default_format(record);
        }

        field_count = MSI_RecordGetFieldCount(record) as core::ffi::c_int;
        record_deformated = MSI_CloneRecord(record);
        if record_deformated.is_null() {
            rc = ERROR_OUTOFMEMORY as UINT;
            break 'end;
        }
        MSI_RecordSetStringW(record_deformated, 0 as UINT, format as LPCWSTR);
        i = 1 as core::ffi::c_int;
        while i <= field_count {
            if !MSI_RecordGetString(record, i as UINT).is_null() {
                deformat_string_internal(
                    package,
                    MSI_RecordGetString(record, i as UINT) as LPCWSTR,
                    core::ptr::addr_of_mut!(deformated),
                    core::ptr::addr_of_mut!(len),
                    core::ptr::null_mut::<MSIRECORD>(),
                );
                MSI_RecordSetStringW(record_deformated, i as UINT, deformated as LPCWSTR);
                free(deformated as *mut core::ffi::c_void);
            }
            i += 1;
        }

        deformat_string_internal(
            package,
            format as LPCWSTR,
            core::ptr::addr_of_mut!(deformated),
            core::ptr::addr_of_mut!(len),
            record_deformated,
        );
        if !buffer.is_null() {
            if *size > len {
                memcpy(
                    buffer as *mut core::ffi::c_void,
                    deformated as *const core::ffi::c_void,
                    (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                );
                rc = ERROR_SUCCESS as UINT;
                *buffer.add(len as usize) = 0 as WCHAR;
            } else {
                if *size > 0 as DWORD {
                    memcpy(
                        buffer as *mut core::ffi::c_void,
                        deformated as *const core::ffi::c_void,
                        (*size as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                    );
                    *buffer.add(
                        (*size).wrapping_sub(1 as DWORD) as usize,
                    ) = 0 as WCHAR;
                }
                rc = ERROR_MORE_DATA as UINT;
            }
        } else {
            rc = ERROR_SUCCESS as UINT;
        }

        *size = len;
        msiobj_release(core::ptr::addr_of_mut!((*record_deformated).hdr));
    }

    free(format as *mut core::ffi::c_void);
    free(deformated as *mut core::ffi::c_void);
    return rc;
}

#[no_mangle]
pub unsafe extern "system" fn MsiFormatRecordW(
    hInstall: MSIHANDLE,
    hRecord: MSIHANDLE,
    szResult: *mut WCHAR,
    sz: *mut DWORD,
) -> UINT {
    let mut r: UINT = ERROR_INVALID_HANDLE as UINT;
    let mut package: *mut MSIPACKAGE;
    let mut record: *mut MSIRECORD;

    record = msihandle2msiinfo(hRecord, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if record.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    package = msihandle2msiinfo(hInstall, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut value: LPWSTR = core::ptr::null_mut::<WCHAR>();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hInstall);
        if remote != 0 {
            {
                let mut code: DWORD = 0;

                if remote_FormatRecord_guarded(
                    Some(rpc_filter),
                    &raw mut code,
                    &raw mut r,
                    remote,
                    &raw mut (*record).count as *mut wire_record,
                    &raw mut value,
                ) == 0
                {
                    r = code as UINT;
                }
            }

            if r == 0 {
                r = msi_strncpyW(
                    value as *const WCHAR,
                    -(1 as ::core::ffi::c_int),
                    szResult,
                    sz,
                );
            }

            midl_user_free(value as *mut ::core::ffi::c_void);
            msiobj_release(&raw mut (*record).hdr);
            return r;
        }
    }

    if sz.is_null() {
        msiobj_release(&raw mut (*record).hdr);
        if !szResult.is_null() {
            return ERROR_INVALID_PARAMETER as UINT;
        } else {
            return ERROR_SUCCESS as UINT;
        }
    }

    r = MSI_FormatRecordW(package, record, szResult as LPWSTR, sz as LPDWORD);
    msiobj_release(&raw mut (*record).hdr);
    if !package.is_null() {
        msiobj_release(&raw mut (*package).hdr);
    }
    return r;
}

#[no_mangle]
pub unsafe extern "system" fn MsiFormatRecordA(
    hinst: MSIHANDLE,
    hrec: MSIHANDLE,
    buf: *mut ::core::ffi::c_char,
    sz: *mut DWORD,
) -> UINT {
    let mut package: *mut MSIPACKAGE = core::ptr::null_mut();
    let mut rec: *mut MSIRECORD = core::ptr::null_mut();
    let mut value: LPWSTR = core::ptr::null_mut();
    let mut len: DWORD = 0;
    let mut r: UINT = 0;

    TRACE!("%lu, %lu, %p, %p\n", hinst, hrec, buf, sz);

    rec = msihandle2msiinfo(hrec, MSIHANDLETYPE_RECORD as UINT) as *mut MSIRECORD;
    if rec.is_null() {
        return ERROR_INVALID_HANDLE as UINT;
    }

    package = msihandle2msiinfo(hinst, MSIHANDLETYPE_PACKAGE as UINT) as *mut MSIPACKAGE;
    if package.is_null() {
        let mut value: LPWSTR = core::ptr::null_mut();
        let mut remote: MSIHANDLE = 0;

        remote = msi_get_remote(hinst);
        if remote != 0 {
            {
                let mut code: DWORD = 0;

                if remote_FormatRecord_guarded(
                    Some(rpc_filter),
                    core::ptr::addr_of_mut!(code),
                    core::ptr::addr_of_mut!(r),
                    remote,
                    core::ptr::addr_of_mut!((*rec).count) as *mut wire_record,
                    core::ptr::addr_of_mut!(value),
                ) == 0
                {
                    r = code as UINT;
                }
            }

            if r == 0 {
                r = msi_strncpyWtoA(
                    value as *const WCHAR,
                    -(1 as ::core::ffi::c_int),
                    buf,
                    sz,
                    (TRUE) as BOOL,
                );
            }

            midl_user_free(value as *mut ::core::ffi::c_void);
            msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
            return r;
        }
    }

    r = MSI_FormatRecordW(package, rec, core::ptr::null_mut(), core::ptr::addr_of_mut!(len));
    'done: {
        // the sizing call failing must still release rec and package (Wine 4c6b477c)
        if r != ERROR_SUCCESS as UINT {
            break 'done;
        }
        len = len.wrapping_add(1);
        value = malloc(
            (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;
        if value.is_null() {
            break 'done;
        }

        r = MSI_FormatRecordW(package, rec, value, core::ptr::addr_of_mut!(len));
        if r == 0 {
            r = msi_strncpyWtoA(
                value as *const WCHAR,
                len as ::core::ffi::c_int,
                buf,
                sz,
                (FALSE) as BOOL,
            );
        }

        free(value as *mut ::core::ffi::c_void);
    }

    msiobj_release(core::ptr::addr_of_mut!((*rec).hdr));
    if !package.is_null() {
        msiobj_release(core::ptr::addr_of_mut!((*package).hdr));
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn deformat_string(mut package: *mut MSIPACKAGE, mut fmt: LPCWSTR, mut data: *mut *mut WCHAR) -> DWORD {
    let mut len: DWORD = 0;
    let mut rec: *mut MSIRECORD = core::ptr::null_mut::<MSIRECORD>();
    *data = core::ptr::null_mut::<WCHAR>();
    if fmt.is_null() {
        return 0;
    }
    rec = MSI_CreateRecord(1);
    if rec.is_null() {
        return 0;
    }

    MSI_RecordSetStringW(rec, 0, fmt as LPCWSTR);
    MSI_FormatRecordW(package, rec, core::ptr::null_mut::<WCHAR>(), &raw mut len);
    len = len.wrapping_add(1);
    *data = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if (*data).is_null() {
        msiobj_release(&raw mut (*rec).hdr);
        return 0;
    }
    MSI_FormatRecordW(package, rec, *data, &raw mut len);
    msiobj_release(&raw mut (*rec).hdr);
    return len;
}
