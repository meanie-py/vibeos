use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inf_value {
    pub entry: list,
    pub key: *mut i8,
    pub value: *mut i8,
    pub section: *mut inf_section,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inf_section {
    pub entry: list,
    pub name: *mut i8,
    pub values: list,
    pub file: *mut inf_file,
}

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inf_file {
    pub content: *mut i8,
    pub size: DWORD,
    pub sections: list,
}

unsafe extern "C" fn inf_value_free(value: *mut inf_value) {
    heap_free((value).cast());
}

unsafe extern "C" fn inf_section_free(section: *mut inf_section) {
    let mut val: *mut inf_value = core::ptr::null_mut::<inf_value>();
    let mut val_next: *mut inf_value = core::ptr::null_mut::<inf_value>();
    val = ((*section).values.next as *mut u8).sub(core::mem::offset_of!(inf_value, entry)) as *mut inf_value;
    val_next = ((*val).entry.next as *mut u8).sub(core::mem::offset_of!(inf_value, entry)) as *mut inf_value;
    while core::ptr::addr_of_mut!((*val).entry) != core::ptr::addr_of_mut!((*section).values) {
        list_remove(core::ptr::addr_of_mut!((*val).entry));
        inf_value_free(val);
        val = val_next;
        val_next = ((*val).entry.next as *mut u8).sub(core::mem::offset_of!(inf_value, entry)) as *mut inf_value;
    }
    heap_free(section as *mut core::ffi::c_void);
}

unsafe extern "C" fn get_substitution(inf: *mut inf_file, name: *const core::ffi::c_char, len: core::ffi::c_int) -> *const core::ffi::c_char {
    let mut sec: *mut inf_section = core::ptr::null_mut();
    let mut value: *mut inf_value = core::ptr::null_mut();
    sec = inf_get_section(inf, b"Strings\0".as_ptr() as *const core::ffi::c_char);
    if sec.is_null() {
        return core::ptr::null();
    }
    while inf_section_next_value(sec, core::ptr::addr_of_mut!(value)) != 0 {
        if strlen((*value).key) == len as usize
            && strncasecmp((*value).key, name, len as usize) == 0
        {
            return (*value).value;
        }
    }
    return core::ptr::null();
}

unsafe extern "C" fn expand_variables_buffer(
    mut inf: *mut inf_file,
    mut str: *const ::core::ffi::c_char,
    mut output: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut p: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    let mut var_start: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    let mut var_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut substitution: *const ::core::ffi::c_char = core::ptr::null::<::core::ffi::c_char>();
    p = str;
    while *p != 0 {
        if *p as ::core::ffi::c_int != '%' as i32 {
            if !var_start.is_null() {
                var_len += 1;
            } else {
                if !output.is_null() {
                    let fresh15 = output;
                    output = output.offset(1);
                    *fresh15 = *p;
                }
                len += 1;
            }
        } else if var_start.is_null() {
            var_start = p;
            var_len = 0 as ::core::ffi::c_int;
        } else if var_len == 0 {
            if !output.is_null() {
                let fresh16 = output;
                output = output.offset(1);
                *fresh16 = '%' as i32 as ::core::ffi::c_char;
            }
            len += 1 as ::core::ffi::c_int;
            var_start = core::ptr::null::<::core::ffi::c_char>();
        } else {
            substitution = get_substitution(
                inf,
                var_start.offset(1 as ::core::ffi::c_int as isize),
                var_len,
            );
            if substitution.is_null() {
                if !output.is_null() {
                    memcpy(
                        output as *mut ::core::ffi::c_void,
                        var_start as *const ::core::ffi::c_void,
                        (var_len + 2 as ::core::ffi::c_int) as usize,
                    );
                    output = output.offset(
                        (var_len + 2 as ::core::ffi::c_int) as isize,
                    );
                }
                len += var_len + 2 as ::core::ffi::c_int;
            } else {
                let mut sub_len: ::core::ffi::c_int =
                    strlen(substitution) as ::core::ffi::c_int;
                if !output.is_null() {
                    memcpy(
                        output as *mut ::core::ffi::c_void,
                        substitution as *const ::core::ffi::c_void,
                        sub_len as usize,
                    );
                    output = output.offset(sub_len as isize);
                }
                len += sub_len;
            }
            var_start = core::ptr::null::<::core::ffi::c_char>();
        }
        p = p.offset(1);
    }
    if !output.is_null() {
        *output = 0 as ::core::ffi::c_char;
    }
    return len + 1 as ::core::ffi::c_int;
}

unsafe extern "C" fn expand_variables(
    mut inf: *mut inf_file,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: ::core::ffi::c_int = 0;
    len = expand_variables_buffer(inf, str, ::core::ptr::null_mut::<::core::ffi::c_char>());
    buffer = heap_alloc(len as usize) as *mut ::core::ffi::c_char;
    if len == 0 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    expand_variables_buffer(inf, str, buffer);
    return buffer;
}
#[no_mangle]
pub unsafe extern "C" fn inf_free(inf: *mut inf_file) {
    let mut sec: *mut inf_section = core::ptr::null_mut();
    let mut sec_next: *mut inf_section = core::ptr::null_mut();
    sec = ((*inf).sections.next as *mut u8)
        .sub(core::mem::offset_of!(inf_section, entry)) as *mut inf_section;
    sec_next = ((*sec).entry.next as *mut u8)
        .sub(core::mem::offset_of!(inf_section, entry)) as *mut inf_section;
    while core::ptr::addr_of_mut!((*sec).entry) != core::ptr::addr_of_mut!((*inf).sections) {
        list_remove(core::ptr::addr_of_mut!((*sec).entry));
        inf_section_free(sec);
        sec = sec_next;
        sec_next = ((*sec).entry.next as *mut u8)
            .sub(core::mem::offset_of!(inf_section, entry)) as *mut inf_section;
    }
    heap_free((*inf).content as *mut core::ffi::c_void);
    heap_free(inf as *mut core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn inf_next_section(inf: *mut inf_file, sec: *mut *mut inf_section) -> BOOL {
    let mut next_entry: *mut list = ::core::ptr::null_mut::<list>();
    let mut cur_position: *mut list = ::core::ptr::null_mut::<list>();
    if !(*sec).is_null() {
        cur_position = core::ptr::addr_of_mut!((**sec).entry);
    } else {
        cur_position = core::ptr::addr_of_mut!((*inf).sections);
    }
    next_entry = list_next(core::ptr::addr_of_mut!((*inf).sections), cur_position);
    if next_entry.is_null() {
        return (FALSE) as BOOL;
    }
    *sec = (next_entry as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(inf_section, entry) as ULONG_PTR)
        as *mut inf_section;
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn inf_get_section(
    inf: *mut inf_file,
    name: *const core::ffi::c_char,
) -> *mut inf_section {
    let mut sec: *mut inf_section = core::ptr::null_mut();
    while inf_next_section(inf, core::ptr::addr_of_mut!(sec)) != 0 {
        if strcasecmp((*sec).name, name) == 0 {
            return sec;
        }
    }

    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn inf_section_get_name(section: *mut inf_section) -> *mut i8 {
    return strdupA((*section).name);
}
#[no_mangle]
pub unsafe extern "C" fn inf_section_next_value(sec: *mut inf_section, value: *mut *mut inf_value) -> BOOL {
    let mut next_entry: *mut list;
    let mut cur_position: *mut list;

    if !(*value).is_null() {
        cur_position = core::ptr::addr_of_mut!((**value).entry);
    } else {
        cur_position = core::ptr::addr_of_mut!((*sec).values);
    }

    next_entry = list_next(core::ptr::addr_of_mut!((*sec).values), cur_position);
    if next_entry.is_null() {
        return (FALSE) as BOOL;
    }

    *value = CONTAINING_RECORD!(next_entry, inf_value, entry);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn inf_get_value(sec: *mut inf_section, key: *const core::ffi::c_char) -> *mut inf_value {
    let mut value: *mut inf_value = core::ptr::null_mut();

    while inf_section_next_value(sec, core::ptr::addr_of_mut!(value)) != 0 {
        if !(strcasecmp((*value).key, key) != 0) {
            return value;
        }
    }

    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn inf_value_get_key(value: *mut inf_value) -> *mut i8 {
    return strdupA((*value).key);
}
#[no_mangle]
pub unsafe extern "C" fn inf_value_get_value(value: *mut inf_value) -> *mut c_char {
    return expand_variables((*(*value).section).file, (*value).value);
}
#[no_mangle]
pub unsafe extern "C" fn trim(
    mut str: *mut ::core::ffi::c_char,
    mut last_chr: *mut *mut ::core::ffi::c_char,
    mut strip_quotes: BOOL,
) -> *mut ::core::ffi::c_char {
    let mut last: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    while *str != 0 {
        if *str as ::core::ffi::c_int != '\t' as i32 && *str as ::core::ffi::c_int != ' ' as i32 {
            break;
        }
        str = str.offset(1);
    }
    if *str == 0 {
        if !last_chr.is_null() {
            *last_chr = str;
        }
        return str;
    }
    last = str.offset(strlen(str) as isize - 1);
    while last > str {
        if *last as ::core::ffi::c_int != '\t' as i32 && *last as ::core::ffi::c_int != ' ' as i32 {
            break;
        }
        *last = 0 as ::core::ffi::c_char;
        last = last.offset(-1);
    }
    if strip_quotes != 0 && last != str {
        if *last as ::core::ffi::c_int == '"' as i32 && *str as ::core::ffi::c_int == '"' as i32 {
            str = str.offset(1);
            *last = 0 as ::core::ffi::c_char;
        }
    }
    if !last_chr.is_null() {
        *last_chr = last;
    }
    return str;
}

unsafe extern "C" fn get_next_line(str: *mut *mut ::core::ffi::c_char, last_chr: *mut *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut in_next_line: BOOL = (FALSE) as BOOL;
    let mut start: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut next: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();

    start = *str;
    if start.is_null() || *start == 0 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }

    next = start;
    while *next != 0 {
        if *next as ::core::ffi::c_int == '\n' as i32 || *next as ::core::ffi::c_int == '\r' as i32 {
            *next = 0;
            in_next_line = (TRUE) as BOOL;
        } else if in_next_line != 0 {
            break;
        }
        next = next.offset(1);
    }

    *str = next;
    return trim(start, last_chr, (FALSE) as BOOL);
}

unsafe extern "C" fn inf_section_parse(inf: *mut inf_file, mut line: *mut ::core::ffi::c_char, mut last_chr: *mut ::core::ffi::c_char, section: *mut *mut inf_section) -> HRESULT {
    let mut sec: *mut inf_section = core::ptr::null_mut();
    let mut comment: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut name: *mut ::core::ffi::c_char = core::ptr::null_mut();

    if *line as ::core::ffi::c_int != '[' as i32 {
        return S_OK;
    }

    line = line.offset(1);

    comment = strchr(line, ';' as i32);
    if !comment.is_null() {
        *comment = 0 as ::core::ffi::c_char;
        line = trim(line, core::ptr::addr_of_mut!(last_chr), (FALSE) as BOOL);
    }

    if *last_chr as ::core::ffi::c_int != ']' as i32 {
        return S_OK;
    }

    *last_chr = 0 as ::core::ffi::c_char;
    name = trim(line, core::ptr::null_mut::<*mut ::core::ffi::c_char>(), (FALSE) as BOOL);
    if name.is_null() {
        return S_OK;
    }

    sec = heap_alloc_zero((core::mem::size_of::<inf_section>() as SIZE_T) as _) as *mut inf_section;
    if sec.is_null() {
        return E_OUTOFMEMORY;
    }

    (*sec).name = name;
    (*sec).file = inf;
    list_init(core::ptr::addr_of_mut!((*sec).values));

    list_add_tail(core::ptr::addr_of_mut!((*inf).sections), core::ptr::addr_of_mut!((*sec).entry));

    *section = sec;
    return S_OK;
}

unsafe extern "C" fn inf_value_parse(sec: *mut inf_section, line: *mut core::ffi::c_char) -> HRESULT {
    let mut key_val: *mut inf_value = core::ptr::null_mut::<inf_value>();
    let mut key: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    let mut value: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();
    let mut del: *mut core::ffi::c_char = core::ptr::null_mut::<core::ffi::c_char>();

    del = strchr(line, '=' as i32);
    if del.is_null() {
        return S_OK;
    }

    *del = 0 as core::ffi::c_char;
    key = line;
    value = del.offset(1 as isize);

    key = trim(
        key,
        core::ptr::null_mut::<*mut core::ffi::c_char>(),
        (FALSE) as BOOL,
    );
    value = trim(
        value,
        core::ptr::null_mut::<*mut core::ffi::c_char>(),
        (TRUE) as BOOL,
    );

    key_val = heap_alloc_zero((core::mem::size_of::<inf_value>() as SIZE_T) as _) as *mut inf_value;
    if key_val.is_null() {
        return E_OUTOFMEMORY;
    }

    (*key_val).key = key;
    (*key_val).value = value;
    (*key_val).section = sec;

    list_add_tail(
        core::ptr::addr_of_mut!((*sec).values),
        core::ptr::addr_of_mut!((*key_val).entry),
    );
    return S_OK;
}

unsafe extern "C" fn inf_process_content(inf: *mut inf_file) -> HRESULT {
    let mut section: *mut inf_section = core::ptr::null_mut();
    let mut content: *mut core::ffi::c_char = (*inf).content;
    let mut line: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut last_chr: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;

    while hr >= 0 && {
        line = get_next_line(core::ptr::addr_of_mut!(content), core::ptr::addr_of_mut!(last_chr));
        !line.is_null()
    } {
        if *line == '[' as core::ffi::c_char {
            hr = inf_section_parse(inf, line, last_chr, core::ptr::addr_of_mut!(section));
        } else if !strchr(line, '=' as core::ffi::c_int).is_null() && !section.is_null() {
            hr = inf_value_parse(section, line);
        }
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn inf_load(path: *const core::ffi::c_char, inf_file: *mut *mut inf_file) -> HRESULT {
    let mut file_size: LARGE_INTEGER = core::mem::zeroed();
    let mut inf: *mut inf_file = core::ptr::null_mut();
    let mut hr: HRESULT = E_FAIL;
    let mut file: HANDLE = core::ptr::null_mut();
    let mut read: DWORD = 0;

    file = CreateFileA(path as LPCSTR, GENERIC_READ, 0, core::ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if file == INVALID_HANDLE_VALUE {
        return E_FAIL;
    }

    'error: {
        inf = heap_alloc_zero((core::mem::size_of::<inf_file>() as SIZE_T) as _) as *mut inf_file;
        if inf.is_null() {
            break 'error;
        }

        if GetFileSizeEx(file, core::ptr::addr_of_mut!(file_size)) == 0 {
            break 'error;
        }

        (*inf).size = file_size.QuadPart as DWORD;

        (*inf).content = heap_alloc_zero(((*inf).size as SIZE_T) as _) as *mut core::ffi::c_char;
        if (*inf).content.is_null() {
            break 'error;
        }

        list_init(core::ptr::addr_of_mut!((*inf).sections));

        if ReadFile(file, (*inf).content as PVOID, (*inf).size, core::ptr::addr_of_mut!(read), core::ptr::null_mut()) == 0 || read != (*inf).size {
            break 'error;
        }

        hr = inf_process_content(inf);
        if hr < 0 {
            break 'error;
        }

        CloseHandle(file);
        *inf_file = inf;
        return S_OK;
    }

    // error:
    if !inf.is_null() {
        inf_free(inf);
    }
    CloseHandle(file);
    return hr;
}
