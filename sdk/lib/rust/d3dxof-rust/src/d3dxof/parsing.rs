use crate::d3dxof::mszip::mszip_decompress;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static CLSIDFMT: [::core::ffi::c_char; 51] = unsafe {
    ::core::mem::transmute::<[u8; 51], [::core::ffi::c_char; 51]>(
        *b"<%08X-%04X-%04X-%02X%02X-%02X%02X%02X%02X%02X%02X>\0",
    )
};

// WINE_DEFAULT_DEBUG_CHANNEL(d3dxof_parsing): debug-channel declaration handled by the crate's DPRINT/TRACE macros; no Rust item emitted.

// MAKEFOUR(a,b,c,d) is function-like; its values are inlined below.

pub const XOFFILE_FORMAT_MAGIC: u32 = 0x20666f78; // MAKEFOUR('x','o','f',' ')
pub const XOFFILE_FORMAT_VERSION_302: u32 = 0x32303330; // MAKEFOUR('0','3','0','2')
pub const XOFFILE_FORMAT_VERSION_303: u32 = 0x33303330; // MAKEFOUR('0','3','0','3')
pub const XOFFILE_FORMAT_BINARY: u32 = 0x206e6962; // MAKEFOUR('b','i','n',' ')
pub const XOFFILE_FORMAT_TEXT: u32 = 0x20747874; // MAKEFOUR('t','x','t',' ')
pub const XOFFILE_FORMAT_BINARY_MSZIP: u32 = 0x70697a62; // MAKEFOUR('b','z','i','p')
pub const XOFFILE_FORMAT_TEXT_MSZIP: u32 = 0x70697a74; // MAKEFOUR('t','z','i','p')
pub const XOFFILE_FORMAT_COMPRESSED: u32 = 0x20706d63; // MAKEFOUR('c','m','p',' ')
pub const XOFFILE_FORMAT_FLOAT_BITS_32: u32 = 0x32333030; // MAKEFOUR('0','0','3','2')
pub const XOFFILE_FORMAT_FLOAT_BITS_64: u32 = 0x34363030; // MAKEFOUR('0','0','6','4')

pub const TOKEN_ERROR: i32 = 0xffff;
pub const TOKEN_NONE: i32 = 0;
pub const TOKEN_NAME: i32 = 1;
pub const TOKEN_STRING: i32 = 2;
pub const TOKEN_INTEGER: i32 = 3;
pub const TOKEN_GUID: i32 = 5;
pub const TOKEN_INTEGER_LIST: i32 = 6;
pub const TOKEN_FLOAT_LIST: i32 = 7;
pub const TOKEN_OBRACE: i32 = 10;
pub const TOKEN_CBRACE: i32 = 11;
pub const TOKEN_OPAREN: i32 = 12;
pub const TOKEN_CPAREN: i32 = 13;
pub const TOKEN_OBRACKET: i32 = 14;
pub const TOKEN_CBRACKET: i32 = 15;
pub const TOKEN_OANGLE: i32 = 16;
pub const TOKEN_CANGLE: i32 = 17;
pub const TOKEN_DOT: i32 = 18;
pub const TOKEN_COMMA: i32 = 19;
pub const TOKEN_SEMICOLON: i32 = 20;
pub const TOKEN_TEMPLATE: i32 = 31;
pub const TOKEN_WORD: i32 = 40;
pub const TOKEN_DWORD: i32 = 41;
pub const TOKEN_FLOAT: i32 = 42;
pub const TOKEN_DOUBLE: i32 = 43;
pub const TOKEN_CHAR: i32 = 44;
pub const TOKEN_UCHAR: i32 = 45;
pub const TOKEN_SWORD: i32 = 46;
pub const TOKEN_SDWORD: i32 = 47;
pub const TOKEN_VOID: i32 = 48;
pub const TOKEN_LPSTR: i32 = 49;
pub const TOKEN_UNICODE: i32 = 50;
pub const TOKEN_CSTRING: i32 = 51;
pub const TOKEN_ARRAY: i32 = 52;

// static BOOL parse_object_parts(parse_buffer * buf, BOOL allow_optional);
// Function prototype: skipped here (functions are emitted by the per-function pass).

unsafe extern "C" fn get_primitive_string(token: DWORD) -> *const ::core::ffi::c_char {
    match (token) as i32 {
        TOKEN_WORD => {
            return b"WORD\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_DWORD => {
            return b"DWORD\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_FLOAT => {
            return b"FLOAT\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_DOUBLE => {
            return b"DOUBLE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_CHAR => {
            return b"CHAR\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_UCHAR => {
            return b"UCHAR\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_SWORD => {
            return b"SWORD\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_SDWORD => {
            return b"SDWORD\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_VOID => {
            return b"VOID\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_LPSTR => {
            return b"STRING\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_UNICODE => {
            return b"UNICODE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        TOKEN_CSTRING => {
            return b"CSTRING \0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {}
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}

unsafe extern "C" fn dump_template(mut templates_array: *mut xtemplate, mut ptemplate: *mut xtemplate) {
    let mut j: ULONG = 0;
    let mut k: ULONG = 0;
    let mut clsid: *mut GUID = core::ptr::null_mut();

    clsid = core::ptr::addr_of_mut!((*ptemplate).class_id);
    wine_dbg_printf(
        b"template %s\n\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!((*ptemplate).name) as *mut core::ffi::c_char,
    );
    wine_dbg_printf(b"{\n\0".as_ptr() as *const core::ffi::c_char);
    wine_dbg_printf(
        (CLSIDFMT).as_ptr(),
        (*clsid).Data1,
        (*clsid).Data2 as core::ffi::c_int,
        (*clsid).Data3 as core::ffi::c_int,
        (*clsid).Data4[0 as usize] as core::ffi::c_int,
        (*clsid).Data4[1 as usize] as core::ffi::c_int,
        (*clsid).Data4[2 as usize] as core::ffi::c_int,
        (*clsid).Data4[3 as usize] as core::ffi::c_int,
        (*clsid).Data4[4 as usize] as core::ffi::c_int,
        (*clsid).Data4[5 as usize] as core::ffi::c_int,
        (*clsid).Data4[6 as usize] as core::ffi::c_int,
        (*clsid).Data4[7 as usize] as core::ffi::c_int,
    );

    j = 0;
    while j < (*ptemplate).nb_members {
        if (*ptemplate).members[j as usize].nb_dims != 0 {
            wine_dbg_printf(b"array \0".as_ptr() as *const core::ffi::c_char);
        }
        if (*ptemplate).members[j as usize].type_ == (TOKEN_NAME as u32) {
            wine_dbg_printf(
                b"%s \0".as_ptr() as *const core::ffi::c_char,
                core::ptr::addr_of_mut!(
                    (*templates_array.offset(
                        (*ptemplate).members[j as usize].idx_template as isize,
                    ))
                    .name
                ) as *mut core::ffi::c_char,
            );
        } else {
            wine_dbg_printf(
                b"%s \0".as_ptr() as *const core::ffi::c_char,
                get_primitive_string((*ptemplate).members[j as usize].type_),
            );
        }
        wine_dbg_printf(
            b"%s\0".as_ptr() as *const core::ffi::c_char,
            core::ptr::addr_of_mut!((*ptemplate).members[j as usize].name) as *mut core::ffi::c_char,
        );

        k = 0;
        while k < (*ptemplate).members[j as usize].nb_dims {
            if (*ptemplate).members[j as usize].dim_fixed[k as usize] != 0 {
                wine_dbg_printf(
                    b"[%ld]\0".as_ptr() as *const core::ffi::c_char,
                    (*ptemplate).members[j as usize].dim_value[k as usize],
                );
            } else {
                wine_dbg_printf(
                    b"[%s]\0".as_ptr() as *const core::ffi::c_char,
                    core::ptr::addr_of_mut!(
                        (*ptemplate).members[(*ptemplate).members[j as usize].dim_value[k as usize] as usize]
                            .name
                    ) as *mut core::ffi::c_char,
                );
            }
            k = k.wrapping_add(1);
        }
        wine_dbg_printf(b";\n\0".as_ptr() as *const core::ffi::c_char);
        j = j.wrapping_add(1);
    }

    if (*ptemplate).open != 0 {
        wine_dbg_printf(b"[...]\n\0".as_ptr() as *const core::ffi::c_char);
    } else if (*ptemplate).nb_children != 0 {
        wine_dbg_printf(
            b"[%s\0".as_ptr() as *const core::ffi::c_char,
            core::ptr::addr_of_mut!((*ptemplate).children[0 as usize])
                as *mut core::ffi::c_char,
        );
        j = 1;
        while j < (*ptemplate).nb_children {
            wine_dbg_printf(
                b",%s\0".as_ptr() as *const core::ffi::c_char,
                core::ptr::addr_of_mut!((*ptemplate).children[j as usize]) as *mut core::ffi::c_char,
            );
            j = j.wrapping_add(1);
        }
        wine_dbg_printf(b"]\n\0".as_ptr() as *const core::ffi::c_char);
    }
    wine_dbg_printf(b"}\n\0".as_ptr() as *const core::ffi::c_char);
}

unsafe extern "C" fn read_bytes(buf: *mut parse_buffer, data: LPVOID, size: DWORD) -> BOOL {
    if (*buf).rem_bytes < size {
        return (FALSE) as BOOL;
    }
    memcpy(data as *mut ::core::ffi::c_void, (*buf).buffer as *const ::core::ffi::c_void, size as usize);
    (*buf).buffer = (*buf).buffer.offset(size as isize);
    (*buf).rem_bytes -= size;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn rewind_bytes(buf: *mut parse_buffer, size: DWORD) {
    (*buf).buffer = (*buf).buffer.offset(-(size as isize));
    (*buf).rem_bytes = (*buf).rem_bytes.wrapping_add(size);
}
#[no_mangle]
pub unsafe extern "C" fn parse_header(buf: *mut parse_buffer, decomp_buffer_ptr: *mut *mut BYTE) -> HRESULT {
    let mut header: [DWORD; 4] = [0; 4];

    if read_bytes(
        buf,
        core::ptr::addr_of_mut!(header) as *mut DWORD as LPVOID,
        core::mem::size_of::<[DWORD; 4]>() as DWORD,
    ) == 0
    {
        return DXFILEERR_BADFILETYPE;
    }

    if TRACE_ON!(__wine_dbch_d3dxof_parsing) != 0
    {
        let mut string: [::core::ffi::c_char; 17] = [0; 17];
        memcpy(
            core::ptr::addr_of_mut!(string) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            core::ptr::addr_of_mut!(header) as *mut DWORD as *const ::core::ffi::c_void,
            16 as usize,
        );
        string[16 as usize] = 0 as ::core::ffi::c_char;
        TRACE!("header = '%s'\n", core::ptr::addr_of_mut!(string) as *mut ::core::ffi::c_char);
    }

    if header[0 as usize] != XOFFILE_FORMAT_MAGIC
    {
        return DXFILEERR_BADFILETYPE;
    }

    if header[1 as usize] != XOFFILE_FORMAT_VERSION_302
        && header[1 as usize] != XOFFILE_FORMAT_VERSION_303
    {
        return DXFILEERR_BADFILEVERSION;
    }

    if header[2 as usize] != XOFFILE_FORMAT_BINARY
        && header[2 as usize] != XOFFILE_FORMAT_TEXT
        && header[2 as usize] != XOFFILE_FORMAT_BINARY_MSZIP
        && header[2 as usize] != XOFFILE_FORMAT_TEXT_MSZIP
    {
        WARN!(
            "File type %s unknown\n",
            debugstr_fourcc(header[2 as usize]),
        );
        return DXFILEERR_BADFILETYPE;
    }

    if header[3 as usize] != XOFFILE_FORMAT_FLOAT_BITS_32
        && header[3 as usize] != XOFFILE_FORMAT_FLOAT_BITS_64
    {
        return DXFILEERR_BADFILEFLOATSIZE;
    }

    (*buf).txt = (header[2 as usize] == XOFFILE_FORMAT_TEXT
        || header[2 as usize] == XOFFILE_FORMAT_TEXT_MSZIP) as ::core::ffi::c_int as BOOL;

    if header[2 as usize] == XOFFILE_FORMAT_BINARY_MSZIP
        || header[2 as usize] == XOFFILE_FORMAT_TEXT_MSZIP
    {
        let mut err: ::core::ffi::c_int = 0;
        let mut decomp_file_size: DWORD = 0;
        let mut decomp_chunk_size: WORD = 0;
        let mut comp_chunk_size: WORD = 0;
        let mut decomp_buffer: LPBYTE = core::ptr::null_mut::<BYTE>();

        if read_bytes(
            buf,
            core::ptr::addr_of_mut!(decomp_file_size) as LPVOID,
            core::mem::size_of::<DWORD>() as DWORD,
        ) == 0
        {
            return DXFILEERR_BADFILETYPE;
        }

        /* Does not take xof header into account */
        decomp_file_size = decomp_file_size.wrapping_sub(16 as DWORD);

        decomp_buffer = HeapAlloc(
            GetProcessHeap(),
            0 as DWORD,
            decomp_file_size as SIZE_T,
        ) as LPBYTE;
        if decomp_buffer.is_null()
        {
            ERR!("Out of memory\n");
            return DXFILEERR_BADALLOC;
        }
        *decomp_buffer_ptr = decomp_buffer as *mut BYTE;

        while (*buf).rem_bytes != 0
        {
            if read_bytes(
                buf,
                core::ptr::addr_of_mut!(decomp_chunk_size) as LPVOID,
                core::mem::size_of::<WORD>() as DWORD,
            ) == 0
            {
                return DXFILEERR_BADFILETYPE;
            }
            if read_bytes(
                buf,
                core::ptr::addr_of_mut!(comp_chunk_size) as LPVOID,
                core::mem::size_of::<WORD>() as DWORD,
            ) == 0
            {
                return DXFILEERR_BADFILETYPE;
            }

            err = mszip_decompress(
                comp_chunk_size as ::core::ffi::c_int,
                decomp_chunk_size as ::core::ffi::c_int,
                (*buf).buffer as *mut ::core::ffi::c_char,
                decomp_buffer as *mut ::core::ffi::c_char,
            );
            if err != 0
            {
                WARN!("Error while decompressing MSZIP chunk %d\n", err);
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    decomp_buffer as PVOID,
                );
                return DXFILEERR_BADALLOC;
            }
            (*buf).rem_bytes = (*buf).rem_bytes.wrapping_sub(comp_chunk_size as DWORD);
            (*buf).buffer = (*buf).buffer.offset(comp_chunk_size as ::core::ffi::c_int as isize);
            decomp_buffer = decomp_buffer.offset(decomp_chunk_size as ::core::ffi::c_int as isize);
        }

        if (decomp_buffer.offset_from(*decomp_buffer_ptr) as ::core::ffi::c_longlong)
            != decomp_file_size as ::core::ffi::c_longlong
        {
            ERR!(
                "Size of all decompressed chunks (%Iu) does not match decompressed file size (%lu).\n",
                decomp_buffer.offset_from(*decomp_buffer_ptr) as ::core::ffi::c_longlong,
                decomp_file_size,
            );
        }

        /* Use decompressed data */
        (*buf).buffer = *decomp_buffer_ptr as LPBYTE;
        (*buf).rem_bytes = decomp_file_size;
    }

    return S_OK;
}

unsafe extern "C" fn dump_TOKEN(token: WORD) {
    match (token) as i32 {
        TOKEN_NAME => { TRACE!("%s\n", stringify!(TOKEN_NAME)); }
        TOKEN_STRING => { TRACE!("%s\n", stringify!(TOKEN_STRING)); }
        TOKEN_INTEGER => { TRACE!("%s\n", stringify!(TOKEN_INTEGER)); }
        TOKEN_GUID => { TRACE!("%s\n", stringify!(TOKEN_GUID)); }
        TOKEN_INTEGER_LIST => { TRACE!("%s\n", stringify!(TOKEN_INTEGER_LIST)); }
        TOKEN_FLOAT_LIST => { TRACE!("%s\n", stringify!(TOKEN_FLOAT_LIST)); }
        TOKEN_OBRACE => { TRACE!("%s\n", stringify!(TOKEN_OBRACE)); }
        TOKEN_CBRACE => { TRACE!("%s\n", stringify!(TOKEN_CBRACE)); }
        TOKEN_OPAREN => { TRACE!("%s\n", stringify!(TOKEN_OPAREN)); }
        TOKEN_CPAREN => { TRACE!("%s\n", stringify!(TOKEN_CPAREN)); }
        TOKEN_OBRACKET => { TRACE!("%s\n", stringify!(TOKEN_OBRACKET)); }
        TOKEN_CBRACKET => { TRACE!("%s\n", stringify!(TOKEN_CBRACKET)); }
        TOKEN_OANGLE => { TRACE!("%s\n", stringify!(TOKEN_OANGLE)); }
        TOKEN_CANGLE => { TRACE!("%s\n", stringify!(TOKEN_CANGLE)); }
        TOKEN_DOT => { TRACE!("%s\n", stringify!(TOKEN_DOT)); }
        TOKEN_COMMA => { TRACE!("%s\n", stringify!(TOKEN_COMMA)); }
        TOKEN_SEMICOLON => { TRACE!("%s\n", stringify!(TOKEN_SEMICOLON)); }
        TOKEN_TEMPLATE => { TRACE!("%s\n", stringify!(TOKEN_TEMPLATE)); }
        TOKEN_WORD => { TRACE!("%s\n", stringify!(TOKEN_WORD)); }
        TOKEN_DWORD => { TRACE!("%s\n", stringify!(TOKEN_DWORD)); }
        TOKEN_FLOAT => { TRACE!("%s\n", stringify!(TOKEN_FLOAT)); }
        TOKEN_DOUBLE => { TRACE!("%s\n", stringify!(TOKEN_DOUBLE)); }
        TOKEN_CHAR => { TRACE!("%s\n", stringify!(TOKEN_CHAR)); }
        TOKEN_UCHAR => { TRACE!("%s\n", stringify!(TOKEN_UCHAR)); }
        TOKEN_SWORD => { TRACE!("%s\n", stringify!(TOKEN_SWORD)); }
        TOKEN_SDWORD => { TRACE!("%s\n", stringify!(TOKEN_SDWORD)); }
        TOKEN_VOID => { TRACE!("%s\n", stringify!(TOKEN_VOID)); }
        TOKEN_LPSTR => { TRACE!("%s\n", stringify!(TOKEN_LPSTR)); }
        TOKEN_UNICODE => { TRACE!("%s\n", stringify!(TOKEN_UNICODE)); }
        TOKEN_CSTRING => { TRACE!("%s\n", stringify!(TOKEN_CSTRING)); }
        TOKEN_ARRAY => { TRACE!("%s\n", stringify!(TOKEN_ARRAY)); }
        _ => {
            if false {
                TRACE!("Unknown token %d\n", token as core::ffi::c_uint);
            }
        }
    }
}

unsafe extern "C" fn is_space(c: ::core::ffi::c_char) -> BOOL {
    match c as ::core::ffi::c_int {
        0x00 | 0x0D | 0x0A | 32 | 9 => {
            return (TRUE) as BOOL;
        }
        _ => {}
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_operator(mut c: ::core::ffi::c_char) -> BOOL {
    match c as ::core::ffi::c_int {
        123 | 125 | 91 | 93 | 40 | 41 | 60 | 62 | 44 | 59 => return (TRUE as i32),
        _ => {}
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn is_separator(c: i8) -> BOOL {
    return (is_space(c) != 0 || is_operator(c) != 0) as BOOL;
}

unsafe extern "C" fn get_operator_token(c: ::core::ffi::c_char) -> WORD {
    match c as ::core::ffi::c_int {
        123 => return TOKEN_OBRACE as WORD,
        125 => return TOKEN_CBRACE as WORD,
        91 => return TOKEN_OBRACKET as WORD,
        93 => return TOKEN_CBRACKET as WORD,
        40 => return TOKEN_OPAREN as WORD,
        41 => return TOKEN_CPAREN as WORD,
        60 => return TOKEN_OANGLE as WORD,
        62 => return TOKEN_CANGLE as WORD,
        44 => return TOKEN_COMMA as WORD,
        59 => return TOKEN_SEMICOLON as WORD,
        _ => {}
    }
    return 0 as WORD;
}

unsafe extern "C" fn is_keyword(buf: *mut parse_buffer, keyword: *const ::core::ffi::c_char) -> BOOL {
    let mut tmp: [::core::ffi::c_char; 8] = [0; 8];
    let mut len: DWORD = strlen(keyword) as DWORD;

    if read_bytes(buf, core::ptr::addr_of_mut!(tmp) as LPVOID, len) == 0 {
        return (FALSE) as BOOL;
    }
    if _strnicmp(core::ptr::addr_of!(tmp) as *const ::core::ffi::c_char, keyword, len as usize) != 0 {
        rewind_bytes(buf, len);
        return (FALSE) as BOOL;
    }

    if read_bytes(buf, core::ptr::addr_of_mut!(tmp) as LPVOID, 1) == 0 {
        return (TRUE) as BOOL;
    }
    if is_separator(tmp[0]) != 0 {
        rewind_bytes(buf, 1);
        return (TRUE) as BOOL;
    }
    rewind_bytes(buf, len.wrapping_add(1));
    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_keyword_token(buf: *mut parse_buffer) -> WORD {
    if is_keyword(buf, b"template\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return (TOKEN_TEMPLATE) as WORD;
    }
    if is_keyword(buf, b"WORD\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return (TOKEN_WORD) as WORD;
    }
    if is_keyword(buf, b"DWORD\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return (TOKEN_DWORD) as WORD;
    }
    if is_keyword(buf, b"FLOAT\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return (TOKEN_FLOAT) as WORD;
    }
    if is_keyword(buf, b"DOUBLE\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return (TOKEN_DOUBLE) as WORD;
    }
    if is_keyword(buf, b"CHAR\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return (TOKEN_CHAR) as WORD;
    }
    if is_keyword(buf, b"UCHAR\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_UCHAR as WORD;
    }
    if is_keyword(buf, b"SWORD\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_SWORD as WORD;
    }
    if is_keyword(buf, b"SDWORD\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_SDWORD as WORD;
    }
    if is_keyword(buf, b"VOID\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_VOID as WORD;
    }
    if is_keyword(buf, b"STRING\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_LPSTR as WORD;
    }
    if is_keyword(buf, b"UNICODE\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_UNICODE as WORD;
    }
    if is_keyword(buf, b"CSTRING\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_CSTRING as WORD;
    }
    if is_keyword(buf, b"array\0".as_ptr() as *const core::ffi::c_char) != 0 {
        return TOKEN_ARRAY as WORD;
    }

    return 0;
}

unsafe extern "C" fn is_guid(buf: *mut parse_buffer) -> BOOL {
    let mut tmp: [::core::ffi::c_char; 50] = [0; 50];
    let mut pos: DWORD = 1;
    let mut class_id: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut tab: [DWORD; 10] = [0; 10];
    let mut ret: ::core::ffi::c_int;

    if (*buf).rem_bytes < 38 || *(*buf).buffer as ::core::ffi::c_int != '<' as i32 {
        return (FALSE) as BOOL;
    }
    tmp[0] = '<' as i32 as ::core::ffi::c_char;
    while (pos as usize)
        < (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as usize)
            .wrapping_sub(2 as usize)
        && *(*buf).buffer.offset(pos as isize) as ::core::ffi::c_int != '>' as i32
    {
        tmp[pos as usize] = *(*buf).buffer.offset(pos as isize) as ::core::ffi::c_char;
        pos = pos.wrapping_add(1);
    }
    let fresh15 = pos;
    pos = pos.wrapping_add(1);
    tmp[fresh15 as usize] = '>' as i32 as ::core::ffi::c_char;
    tmp[pos as usize] = 0 as ::core::ffi::c_char;
    if pos != 38 {
        WINE_TRACE!("Wrong guid %s (%lu).\n", core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char, pos);
        return (FALSE) as BOOL;
    }
    (*buf).buffer = (*buf).buffer.offset(pos as isize);
    (*buf).rem_bytes = (*buf).rem_bytes.wrapping_sub(pos);

    ret = sscanf(
        core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char,
        b"<%08lx-%04lx-%04lx-%02lx%02lx-%02lx%02lx%02lx%02lx%02lx%02lx>\0" as *const u8
            as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(class_id.Data1),
        core::ptr::addr_of_mut!(tab) as *mut DWORD,
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(1),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(2),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(3),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(4),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(5),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(6),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(7),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(8),
        (core::ptr::addr_of_mut!(tab) as *mut DWORD).add(9),
    );
    if ret != 11 {
        WINE_TRACE!("Wrong guid %s (%lu).\n", core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char, pos);
        return (FALSE) as BOOL;
    }

    class_id.Data2 = tab[0] as ::core::ffi::c_ushort;
    class_id.Data3 = tab[1] as ::core::ffi::c_ushort;
    class_id.Data4[0] = tab[2] as ::core::ffi::c_uchar;
    class_id.Data4[1] = tab[3] as ::core::ffi::c_uchar;
    class_id.Data4[2] = tab[4] as ::core::ffi::c_uchar;
    class_id.Data4[3] = tab[5] as ::core::ffi::c_uchar;
    class_id.Data4[4] = tab[6] as ::core::ffi::c_uchar;
    class_id.Data4[5] = tab[7] as ::core::ffi::c_uchar;
    class_id.Data4[6] = tab[8] as ::core::ffi::c_uchar;
    class_id.Data4[7] = tab[9] as ::core::ffi::c_uchar;

    *(core::ptr::addr_of_mut!((*buf).value) as *mut BYTE as *mut GUID) = class_id;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn is_name(buf: *mut parse_buffer) -> BOOL {
    let mut tmp: [::core::ffi::c_char; 512] = [0; 512];
    let mut pos: DWORD = 0 as DWORD;
    let mut c: ::core::ffi::c_char = 0;
    let mut error: BOOL = FALSE as BOOL;
    while pos < (*buf).rem_bytes && {
        c = *(*buf).buffer.offset(pos as isize) as ::core::ffi::c_char;
        is_separator(c) == 0
    } {
        if !(c as ::core::ffi::c_int >= 'a' as i32 && c as ::core::ffi::c_int <= 'z' as i32
            || c as ::core::ffi::c_int >= 'A' as i32 && c as ::core::ffi::c_int <= 'Z' as i32
            || c as ::core::ffi::c_int >= '0' as i32 && c as ::core::ffi::c_int <= '9' as i32
            || c as ::core::ffi::c_int == '_' as i32
            || c as ::core::ffi::c_int == '-' as i32)
        {
            error = TRUE as BOOL;
        }
        if (pos as usize) < (512 as usize) {
            tmp[pos as usize] = c;
        }
        pos = pos.wrapping_add(1);
    }
    tmp[min!(
        pos as usize,
        (512 as usize).wrapping_sub(1 as usize),
    ) as usize] = 0 as ::core::ffi::c_char;

    if error != 0 {
        WINE_TRACE!("Wrong name %s\n", core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char);
        return FALSE as BOOL;
    }

    (*buf).buffer = (*buf).buffer.offset(pos as isize);
    (*buf).rem_bytes = (*buf).rem_bytes.wrapping_sub(pos);

    WINE_TRACE!("Found name %s\n", core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char);

    strcpy(
        core::ptr::addr_of_mut!((*buf).value) as *mut BYTE as *mut ::core::ffi::c_char,
        core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char,
    );

    return TRUE as BOOL;
}

unsafe extern "C" fn is_float(buf: *mut parse_buffer) -> BOOL {
    let mut tmp: [::core::ffi::c_char; 512] = [0; 512];
    let mut pos: DWORD = 0 as DWORD;
    let mut c: ::core::ffi::c_char = 0;
    let mut decimal: ::core::ffi::c_float = 0.0;
    let mut dot: BOOL = FALSE as BOOL;
    while pos < (*buf).rem_bytes && {
        c = *(*buf).buffer.offset(pos as isize) as ::core::ffi::c_char;
        is_separator(c) == 0
    } {
        if !((pos == 0 && c as ::core::ffi::c_int == '-' as i32)
            || (c as ::core::ffi::c_int >= '0' as i32 && c as ::core::ffi::c_int <= '9' as i32)
            || (dot == 0 && c as ::core::ffi::c_int == '.' as i32))
        {
            return FALSE as BOOL;
        }
        if c as ::core::ffi::c_int == '.' as i32 {
            dot = TRUE as BOOL;
        }
        if (pos as usize) < 512 {
            tmp[pos as usize] = c;
        }
        pos = pos.wrapping_add(1);
    }
    tmp[min!(
        pos as usize,
        512 - 1,
    )] = 0 as ::core::ffi::c_char;

    (*buf).buffer = (*buf).buffer.offset(pos as isize);
    (*buf).rem_bytes = (*buf).rem_bytes.wrapping_sub(pos);

    sscanf(
        core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_char,
        b"%f\0".as_ptr() as *const ::core::ffi::c_char,
        core::ptr::addr_of_mut!(decimal),
    );

    *(core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_float) = decimal;

    return TRUE as BOOL;
}

unsafe extern "C" fn is_integer(mut buf: *mut parse_buffer) -> BOOL {
    let mut tmp: [core::ffi::c_char; 512] = [0; 512];
    let mut pos: DWORD = 0;
    let mut c: core::ffi::c_char = 0;
    let mut integer: DWORD = 0;
    while pos < (*buf).rem_bytes && {
        c = *(*buf).buffer.offset(pos as isize) as core::ffi::c_char;
        is_separator(c) == 0
    } {
        if !((c as i32) >= ('0' as i32) && (c as i32) <= ('9' as i32)) {
            return (FALSE) as BOOL;
        }
        if (pos as usize) < core::mem::size_of::<[core::ffi::c_char; 512]>() {
            tmp[pos as usize] = c;
        }
        pos = pos.wrapping_add(1);
    }
    tmp[min!(
        pos as usize,
        core::mem::size_of::<[core::ffi::c_char; 512]>() - 1,
    ) as usize] = 0 as core::ffi::c_char;

    (*buf).buffer = (*buf).buffer.offset(pos as isize);
    (*buf).rem_bytes = (*buf).rem_bytes.wrapping_sub(pos);

    sscanf(
        core::ptr::addr_of_mut!(tmp) as *mut core::ffi::c_char,
        b"%ld\0".as_ptr() as *const core::ffi::c_char,
        core::ptr::addr_of_mut!(integer),
    );

    *(core::ptr::addr_of_mut!((*buf).value) as *mut DWORD) = integer;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn is_string(buf: *mut parse_buffer) -> BOOL {
    let mut tmp: [::core::ffi::c_char; 512] = [0; 512];
    let mut pos: DWORD = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut ok: BOOL = (FALSE) as BOOL;

    if *(*buf).buffer as ::core::ffi::c_int != '"' as ::core::ffi::c_int {
        return (FALSE) as BOOL;
    }

    while pos.wrapping_add(1) < (*buf).rem_bytes {
        c = (*(*buf)
            .buffer
            .add(pos.wrapping_add(1) as usize)) as i8;
        if c as ::core::ffi::c_int == '"' as ::core::ffi::c_int {
            ok = (TRUE) as BOOL;
            break;
        }
        if pos < 512 {
            tmp[pos as usize] = c;
        }
        pos = pos.wrapping_add(1);
    }
    tmp[min!(pos, 512 - 1) as usize] = 0;

    if ok == 0 {
        return (FALSE) as BOOL;
    }

    (*buf).buffer = (*buf).buffer.add(pos.wrapping_add(2) as usize);
    (*buf).rem_bytes = (*buf).rem_bytes.wrapping_sub(pos.wrapping_add(2));

    strcpy(
        &raw mut (*buf).value as *mut BYTE as *mut ::core::ffi::c_char,
        &raw mut tmp as *mut ::core::ffi::c_char,
    );

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_TOKEN(buf: *mut parse_buffer) -> WORD {
    let mut token: WORD = 0;
    if (*buf).txt != 0 {
        while (1) != 0 {
            let mut c: c_char = 0;
            if read_bytes(buf, core::ptr::addr_of_mut!(c) as LPVOID, 1) == 0 {
                return (TOKEN_NONE) as WORD;
            }
            if (c as c_int == '#' as c_int) || (c as c_int == '/' as c_int) {
                /* Handle comment (# or //) */
                if c as c_int == '/' as c_int {
                    if read_bytes(buf, core::ptr::addr_of_mut!(c) as LPVOID, 1) == 0 {
                        return (TOKEN_ERROR) as WORD;
                    }
                    if c as c_int != '/' as c_int {
                        return (TOKEN_ERROR) as WORD;
                    }
                }
                c = 0;
                while c as c_int != 0x0A {
                    if read_bytes(buf, core::ptr::addr_of_mut!(c) as LPVOID, 1) == 0 {
                        return (TOKEN_NONE) as WORD;
                    }
                }
                continue;
            }
            if is_space(c) != 0 {
                continue;
            }
            if is_operator(c) != 0 && (c as c_int != '<' as c_int) {
                token = get_operator_token(c);
                break;
            } else if c as c_int == '.' as c_int {
                token = (TOKEN_DOT) as WORD;
                break;
            } else {
                rewind_bytes(buf, 1);

                token = get_keyword_token(buf);
                if token != 0 {
                    break;
                }

                if is_guid(buf) != 0 {
                    token = (TOKEN_GUID) as WORD;
                    break;
                }
                if is_integer(buf) != 0 {
                    token = (TOKEN_INTEGER) as WORD;
                    break;
                }
                if is_float(buf) != 0 {
                    token = (TOKEN_FLOAT) as WORD;
                    break;
                }
                if is_string(buf) != 0 {
                    token = (TOKEN_LPSTR) as WORD;
                    break;
                }
                if is_name(buf) != 0 {
                    token = (TOKEN_NAME) as WORD;
                    break;
                }

                return (TOKEN_ERROR) as WORD;
            }
        }
    } else {
        if (*buf).list_nb_elements == 0 {
            if read_bytes(buf, core::ptr::addr_of_mut!(token) as LPVOID, 2) == 0 {
                return (TOKEN_NONE) as WORD;
            }

            /* Convert integer and float list into separate elements */
            if token == (TOKEN_INTEGER_LIST as WORD) {
                if read_bytes(buf, core::ptr::addr_of_mut!((*buf).list_nb_elements) as LPVOID, 4) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                token = (TOKEN_INTEGER) as WORD;
                (*buf).list_type_float = (FALSE as i32);
            } else if token == (TOKEN_FLOAT_LIST as WORD) {
                if read_bytes(buf, core::ptr::addr_of_mut!((*buf).list_nb_elements) as LPVOID, 4) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                token = (TOKEN_FLOAT) as WORD;
                (*buf).list_type_float = (TRUE as i32);
            }
        }

        if (*buf).list_nb_elements != 0 {
            if (*buf).list_separator != 0 {
                (*buf).list_nb_elements = (*buf).list_nb_elements.wrapping_sub(1);
                (*buf).list_separator = (FALSE as i32);
                /* Insert separator between each value, and since list does not accept separator at the end
                   use a comma so any extra separator will generate an error */
                token = (TOKEN_COMMA) as WORD;
            } else {
                let mut value: DWORD = 0;

                if read_bytes(buf, core::ptr::addr_of_mut!(value) as LPVOID, 4) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                *(core::ptr::addr_of_mut!((*buf).value) as *mut DWORD) = value;

                (*buf).list_separator = (TRUE as i32);
                /* Convert list into a series of their basic type counterpart */
                token = if (*buf).list_type_float != 0 {
                    (TOKEN_FLOAT as u16)
                } else {
                    (TOKEN_INTEGER as u16)
                };
            }
            dump_TOKEN(token);
            return token;
        }

        match token as c_int {
            TOKEN_NAME => {
                let mut count: DWORD = 0;
                let name: *mut c_char = core::ptr::addr_of_mut!((*buf).value) as *mut c_char;

                if read_bytes(buf, core::ptr::addr_of_mut!(count) as LPVOID, 4) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                if read_bytes(buf, name as LPVOID, count) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                *name.add(count as usize) = 0;
            }
            TOKEN_INTEGER => {
                let mut integer: DWORD = 0;

                if read_bytes(buf, core::ptr::addr_of_mut!(integer) as LPVOID, 4) == 0 {
                    return TOKEN_ERROR as WORD;
                }

                *(core::ptr::addr_of_mut!((*buf).value) as *mut DWORD) = integer;
            }
            TOKEN_GUID => {
                let mut strguid: [c_char; 39] = [0; 39];
                let mut class_id: GUID = core::mem::zeroed();

                if read_bytes(buf, core::ptr::addr_of_mut!(class_id) as LPVOID, 16) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                sprintf(
                    strguid.as_mut_ptr(),
                    (CLSIDFMT).as_ptr(),
                    class_id.Data1,
                    class_id.Data2 as c_int,
                    class_id.Data3 as c_int,
                    class_id.Data4[0 as usize] as c_int,
                    class_id.Data4[1 as usize] as c_int,
                    class_id.Data4[2 as usize] as c_int,
                    class_id.Data4[3 as usize] as c_int,
                    class_id.Data4[4 as usize] as c_int,
                    class_id.Data4[5 as usize] as c_int,
                    class_id.Data4[6 as usize] as c_int,
                    class_id.Data4[7 as usize] as c_int,
                );

                *(core::ptr::addr_of_mut!((*buf).value) as *mut GUID) = class_id;
            }
            TOKEN_STRING => {
                let mut count: DWORD = 0;
                let string: *mut c_char = core::ptr::addr_of_mut!((*buf).value) as *mut c_char;

                if read_bytes(buf, core::ptr::addr_of_mut!(count) as LPVOID, 4) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                if read_bytes(buf, string as LPVOID, count) == 0 {
                    return TOKEN_ERROR as WORD;
                }
                *string.add(count as usize) = 0;

                token = (TOKEN_LPSTR) as WORD;
            }
            TOKEN_OBRACE
            | TOKEN_CBRACE
            | TOKEN_OPAREN
            | TOKEN_CPAREN
            | TOKEN_OBRACKET
            | TOKEN_CBRACKET
            | TOKEN_OANGLE
            | TOKEN_CANGLE
            | TOKEN_DOT
            | TOKEN_COMMA
            | TOKEN_SEMICOLON
            | TOKEN_TEMPLATE
            | TOKEN_WORD
            | TOKEN_DWORD
            | TOKEN_FLOAT
            | TOKEN_DOUBLE
            | TOKEN_CHAR
            | TOKEN_UCHAR
            | TOKEN_SWORD
            | TOKEN_SDWORD
            | TOKEN_VOID
            | TOKEN_LPSTR
            | TOKEN_UNICODE
            | TOKEN_CSTRING
            | TOKEN_ARRAY => {}
            _ => return TOKEN_ERROR as WORD,
        }
    }

    dump_TOKEN(token);

    return token;
}

unsafe extern "C" fn get_TOKEN(buf: *mut parse_buffer) -> WORD {
    if (*buf).token_present != 0 {
        (*buf).token_present = (FALSE as i32);
        return (*buf).current_token;
    }

    (*buf).current_token = parse_TOKEN(buf);

    return (*buf).current_token;
}

unsafe extern "C" fn check_TOKEN(buf: *mut parse_buffer) -> WORD {
    if (*buf).token_present != 0 {
        return (*buf).current_token;
    }
    (*buf).current_token = parse_TOKEN(buf);
    (*buf).token_present = (TRUE as i32);

    return (*buf).current_token;
}

unsafe extern "C" fn is_primitive_type(token: WORD) -> BOOL {
    let mut ret: BOOL;
    if token == TOKEN_WORD as WORD
        || token == TOKEN_DWORD as WORD
        || token == TOKEN_FLOAT as WORD
        || token == TOKEN_DOUBLE as WORD
        || token == TOKEN_CHAR as WORD
        || token == TOKEN_UCHAR as WORD
        || token == TOKEN_SWORD as WORD
        || token == TOKEN_SDWORD as WORD
        || token == TOKEN_LPSTR as WORD
        || token == TOKEN_UNICODE as WORD
        || token == TOKEN_CSTRING as WORD
    {
        ret = TRUE as BOOL;
    } else {
        ret = FALSE as BOOL;
    }
    return ret;
}

unsafe extern "C" fn parse_template_option_info(mut buf: *mut parse_buffer) -> BOOL {
    let mut cur_template: *mut xtemplate = (&raw mut (*(*buf).pdxf).xtemplates as *mut xtemplate)
        .offset((*(*buf).pdxf).nb_xtemplates as isize)
        as *mut xtemplate;
    if check_TOKEN(buf) as ::core::ffi::c_int == TOKEN_DOT {
        get_TOKEN(buf);
        if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_DOT {
            return (FALSE) as BOOL;
        }
        if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_DOT {
            return (FALSE) as BOOL;
        }
        (*cur_template).open = TRUE as BOOL;
    } else {
        loop {
            if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_NAME {
                return (FALSE) as BOOL;
            }
            strcpy(
                &raw mut *(&raw mut (*cur_template).children as *mut [::core::ffi::c_char; 40])
                    .offset((*cur_template).nb_children as isize)
                    as *mut ::core::ffi::c_char,
                &raw mut (*buf).value as *mut BYTE as *mut ::core::ffi::c_char,
            );
            if check_TOKEN(buf) as ::core::ffi::c_int == TOKEN_GUID {
                get_TOKEN(buf);
            }
            (*cur_template).nb_children = (*cur_template).nb_children.wrapping_add(1);
            if check_TOKEN(buf) as ::core::ffi::c_int != TOKEN_COMMA {
                break;
            }
            get_TOKEN(buf);
        }
        (*cur_template).open = FALSE as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_template_members_list(buf: *mut parse_buffer) -> BOOL {
    let mut idx_member: ::core::ffi::c_int = 0;
    let mut cur_member: *mut member;

    while 1 != 0 {
        let mut array: BOOL = (FALSE) as BOOL;
        let mut nb_dims: ::core::ffi::c_int = 0;
        cur_member = core::ptr::addr_of_mut!(
            (*(*buf).pdxf).xtemplates[(*(*buf).pdxf).nb_xtemplates as usize].members[idx_member as usize]
        );

        if check_TOKEN(buf) == (TOKEN_ARRAY as u16) {
            get_TOKEN(buf);
            array = (TRUE) as BOOL;
        }

        if check_TOKEN(buf) == (TOKEN_NAME as u16) {
            (*cur_member).type_ = get_TOKEN(buf) as DWORD;
            if strcmp(
                core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_char,
                b"indexColor\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                /* Case sensitive legacy type indexColor is described in the first template */
                (*cur_member).idx_template = 0;
            } else {
                (*cur_member).idx_template = 1;
                while ((*cur_member).idx_template as ULONG) < (*(*buf).pdxf).nb_xtemplates {
                    if stricmp(
                        core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_char,
                        core::ptr::addr_of_mut!(
                            (*(*buf).pdxf).xtemplates[(*cur_member).idx_template as usize].name
                        ) as *mut ::core::ffi::c_char,
                    ) == 0
                    {
                        break;
                    }
                    (*cur_member).idx_template += 1;
                }
                if ((*cur_member).idx_template as ULONG) == (*(*buf).pdxf).nb_xtemplates {
                    WARN!(
                        "Reference to a nonexistent template '%s'\n",
                        core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_char
                    );
                    return (FALSE) as BOOL;
                }
            }
        } else if is_primitive_type(check_TOKEN(buf)) != 0 {
            (*cur_member).type_ = get_TOKEN(buf) as DWORD;
        } else {
            break;
        }

        if get_TOKEN(buf) != (TOKEN_NAME as u16) {
            return (FALSE) as BOOL;
        }
        strcpy(
            core::ptr::addr_of_mut!((*cur_member).name) as *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_char,
        );

        if array != 0 {
            while check_TOKEN(buf) == (TOKEN_OBRACKET as u16) {
                if nb_dims >= (MAX_ARRAY_DIM as i32) {
                    return (FALSE) as BOOL;
                }
                get_TOKEN(buf);
                if check_TOKEN(buf) == (TOKEN_INTEGER as u16) {
                    get_TOKEN(buf);
                    (*cur_member).dim_fixed[nb_dims as usize] = (TRUE as i32);
                    (*cur_member).dim_value[nb_dims as usize] =
                        *(core::ptr::addr_of_mut!((*buf).value) as *mut DWORD) as ULONG;
                } else {
                    let mut i: ::core::ffi::c_int = 0;
                    if get_TOKEN(buf) != (TOKEN_NAME as u16) {
                        return (FALSE) as BOOL;
                    }
                    i = 0;
                    while i < idx_member {
                        if strcmp(
                            core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_char,
                            core::ptr::addr_of_mut!(
                                (*(*buf).pdxf).xtemplates[(*(*buf).pdxf).nb_xtemplates as usize].members[i as usize].name
                            ) as *mut ::core::ffi::c_char,
                        ) == 0
                        {
                            if (*(*buf).pdxf).xtemplates[(*(*buf).pdxf).nb_xtemplates as usize].members[i as usize].nb_dims != 0 {
                                ERR!("Array cannot be used to specify variable array size\n");
                                return (FALSE) as BOOL;
                            }
                            if (*(*buf).pdxf).xtemplates[(*(*buf).pdxf).nb_xtemplates as usize].members[i as usize].type_
                                != (TOKEN_DWORD as u32)
                            {
                                return (FALSE) as BOOL;
                            }
                            break;
                        }
                        i += 1;
                    }
                    if i == idx_member {
                        ERR!(
                            "Reference to unknown member %s\n",
                            core::ptr::addr_of_mut!((*buf).value) as *mut ::core::ffi::c_char
                        );
                        return FALSE as BOOL;
                    }
                    (*cur_member).dim_fixed[nb_dims as usize] = (FALSE as i32);
                    (*cur_member).dim_value[nb_dims as usize] = i as ULONG;
                }
                if get_TOKEN(buf) != (TOKEN_CBRACKET as u16) {
                    return FALSE as BOOL;
                }
                nb_dims += 1;
            }
            if nb_dims == 0 {
                return FALSE as BOOL;
            }
            (*cur_member).nb_dims = nb_dims as ULONG;
        }
        if get_TOKEN(buf) != (TOKEN_SEMICOLON as u16) {
            return FALSE as BOOL;
        }

        idx_member += 1;
    }

    (*(*buf).pdxf).xtemplates[(*(*buf).pdxf).nb_xtemplates as usize].nb_members = idx_member as ULONG;

    return TRUE as BOOL;
}

unsafe extern "C" fn parse_template_parts(buf: *mut parse_buffer) -> BOOL {
    if parse_template_members_list(buf) == 0 {
        return (FALSE) as BOOL;
    }
    if check_TOKEN(buf) as core::ffi::c_int == TOKEN_OBRACKET {
        get_TOKEN(buf);
        if parse_template_option_info(buf) == 0 {
            return (FALSE) as BOOL;
        }
        if get_TOKEN(buf) as core::ffi::c_int != TOKEN_CBRACKET {
            return (FALSE) as BOOL;
        }
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_template(buf: *mut parse_buffer) -> BOOL {
    if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_TEMPLATE {
        return (FALSE) as BOOL;
    }
    if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_NAME {
        return (FALSE) as BOOL;
    }
    strcpy(
        &raw mut (*(&raw mut (*(*buf).pdxf).xtemplates as *mut xtemplate)
            .offset((*(*buf).pdxf).nb_xtemplates as isize))
        .name as *mut ::core::ffi::c_char,
        &raw mut (*buf).value as *mut BYTE as *mut ::core::ffi::c_char,
    );
    if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_OBRACE {
        return (FALSE) as BOOL;
    }
    if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_GUID {
        return (FALSE) as BOOL;
    }
    (*(*buf).pdxf).xtemplates[(*(*buf).pdxf).nb_xtemplates as usize].class_id =
        *(&raw mut (*buf).value as *mut BYTE as *mut GUID);
    if parse_template_parts(buf) == 0 {
        return (FALSE) as BOOL;
    }
    if get_TOKEN(buf) as ::core::ffi::c_int != TOKEN_CBRACE {
        return (FALSE) as BOOL;
    }
    WINE_TRACE!("%lu - %s - %s\n", (*(*buf).pdxf).nb_xtemplates, &raw mut (*(&raw mut (*(*buf).pdxf).xtemplates as *mut xtemplate) .offset((*(*buf).pdxf).nb_xtemplates as isize)) .name as *mut ::core::ffi::c_char, debugstr_guid( &raw mut (*(&raw mut (*(*buf).pdxf).xtemplates as *mut xtemplate) .offset((*(*buf).pdxf).nb_xtemplates as isize)) .class_id, ));
    (*(*buf).pdxf).nb_xtemplates = (*(*buf).pdxf).nb_xtemplates.wrapping_add(1);

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn parse_templates(buf: *mut parse_buffer, templates_only: BOOL) -> BOOL {
    while check_TOKEN(buf) != (TOKEN_NONE as u16) {
        if templates_only != 0 && (check_TOKEN(buf) != (TOKEN_TEMPLATE as u16)) {
            return (TRUE) as BOOL;
        }
        if parse_template(buf) == 0 {
            WARN!("Template is not correct\n");
            return (FALSE) as BOOL;
        } else {
            if TRACE_ON!(__wine_dbch_d3dxof_parsing) != 0 {
                dump_template(
                    core::ptr::addr_of_mut!((*(*buf).pdxf).xtemplates) as *mut xtemplate,
                    (core::ptr::addr_of_mut!((*(*buf).pdxf).xtemplates) as *mut xtemplate)
                        .offset((*(*buf).pdxf).nb_xtemplates.wrapping_sub(1) as isize)
                        as *mut xtemplate,
                );
            }
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn check_buffer(buf: *mut parse_buffer, size: ULONG) -> BOOL {
    if (*buf).cur_pos_data.wrapping_add(size) > (*buf).capacity {
        let mut pdata: LPBYTE = core::ptr::null_mut();
        let new_capacity: ULONG = if (*buf).capacity != 0 {
            2 * (*buf).capacity
        } else {
            100000
        };

        pdata = HeapAlloc(GetProcessHeap(), 0, new_capacity as SIZE_T) as LPBYTE;
        if pdata.is_null() {
            return (FALSE) as BOOL;
        }
        memcpy(
            pdata as *mut core::ffi::c_void,
            (*buf).pdata as *const core::ffi::c_void,
            (*buf).cur_pos_data as usize,
        );
        HeapFree(GetProcessHeap(), 0, (*buf).pdata as PVOID);
        (*buf).capacity = new_capacity;
        (*buf).pdata = pdata;
        (*(*(*buf).pxo).root).pdata = pdata;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_object_members_list(buf: *mut parse_buffer) -> BOOL {
    let mut token: DWORD = 0;
    let mut i: ULONG = 0;
    let mut pt: *mut xtemplate = (*buf).pxt[(*buf).level as usize];

    (*(*buf).pxo).nb_members = (*pt).nb_members;

    while i < (*pt).nb_members {
        let mut k: ULONG = 0;
        let mut nb_elems: ULONG = 1;
        let mut basic_type: BOOL = (TRUE) as BOOL;

        (*(*buf).pxo).members[i as usize].name = ((*pt).members[i as usize].name).as_mut_ptr();
        (*(*buf).pxo).members[i as usize].start = (*buf).cur_pos_data;

        k = 0;
        while k < (*pt).members[i as usize].nb_dims {
            if (*pt).members[i as usize].dim_fixed[k as usize] != 0 {
                nb_elems = nb_elems.wrapping_mul((*pt).members[i as usize].dim_value[k as usize]);
            } else {
                nb_elems = (nb_elems as core::ffi::c_uint).wrapping_mul(
                    *((*(*(*buf).pxo).root).pdata.offset(
                        (*(*buf).pxo).members[(*pt).members[i as usize].dim_value[k as usize] as usize].start as isize,
                    ) as *mut DWORD) as core::ffi::c_uint,
                ) as ULONG;
            }
            k = k.wrapping_add(1);
        }

        k = 0;
        while k < nb_elems {
            if (*pt).members[i as usize].type_ == (TOKEN_NAME as u32) {
                let mut j: ULONG = 0;

                basic_type = (FALSE) as BOOL;
                (*buf).level = (*buf).level.wrapping_add(1);

                j = 0;
                while j < (*(*buf).pdxf).nb_xtemplates {
                    if stricmp(
                        ((*(*buf).pdxf).xtemplates[(*pt).members[i as usize].idx_template as usize].name).as_ptr(),
                        ((*(*buf).pdxf).xtemplates[j as usize].name).as_ptr(),
                    ) == 0
                    {
                        (*buf).pxt[(*buf).level as usize] =
                            core::ptr::addr_of_mut!((*(*buf).pdxf).xtemplates[j as usize]);
                        break;
                    } else {
                        j = j.wrapping_add(1);
                    }
                }
                if j == (*(*buf).pdxf).nb_xtemplates {
                    ERR!(
                        "Unknown template %s\n",
                        core::ptr::addr_of_mut!((*buf).value) as *mut core::ffi::c_char
                    );
                    (*buf).level = (*buf).level.wrapping_sub(1);
                    return (FALSE) as BOOL;
                }

                // Diverges from the C: an element of a template-typed member (`array Vec3
                // pts[n]`) has no xobject of its own, so parse_object_parts runs on THIS
                // object and the C lets it overwrite our member table -- nb_members becomes
                // Vec3's 3 and members[0..3] become x/y/z. GetData("kind") then fails on the
                // object, and a later `array T a[n]` sizes itself from the wrong member's
                // start. The element's entries are never visible anywhere, so restore ours.
                let saved_nb_members = (*(*buf).pxo).nb_members;
                let saved_members = core::ptr::read(&raw const (*(*buf).pxo).members);
                if parse_object_parts(buf, (FALSE) as BOOL) == 0 {
                    (*buf).level = (*buf).level.wrapping_sub(1);
                    return (FALSE) as BOOL;
                }
                (*(*buf).pxo).nb_members = saved_nb_members;
                core::ptr::write(&raw mut (*(*buf).pxo).members, saved_members);
                (*buf).level = (*buf).level.wrapping_sub(1);
            } else {
                token = check_TOKEN(buf) as DWORD;
                if token == (TOKEN_INTEGER as DWORD) {
                    get_TOKEN(buf);

                    /* Assume larger size */
                    if check_buffer(buf, 4) == 0 {
                        return (FALSE) as BOOL;
                    }
                    if (*pt).members[i as usize].type_ == (TOKEN_WORD as u32) {
                        *((*buf).pdata.offset((*buf).cur_pos_data as isize) as *mut WORD) =
                            *(core::ptr::addr_of_mut!((*buf).value) as *mut DWORD) as WORD;
                        (*buf).cur_pos_data = (*buf).cur_pos_data.wrapping_add(2);
                    } else if (*pt).members[i as usize].type_ == (TOKEN_DWORD as u32) {
                        *((*buf).pdata.offset((*buf).cur_pos_data as isize) as *mut DWORD) =
                            *(core::ptr::addr_of_mut!((*buf).value) as *mut DWORD);
                        (*buf).cur_pos_data = (*buf).cur_pos_data.wrapping_add(4);
                    } else {
                        return (FALSE) as BOOL;
                    }
                } else if token == (TOKEN_FLOAT as DWORD) {
                    get_TOKEN(buf);

                    if check_buffer(buf, 4) == 0 {
                        return (FALSE) as BOOL;
                    }
                    if (*pt).members[i as usize].type_ == (TOKEN_FLOAT as u32) {
                        *((*buf).pdata.offset((*buf).cur_pos_data as isize) as *mut f32) =
                            *(core::ptr::addr_of_mut!((*buf).value) as *mut f32);
                        (*buf).cur_pos_data = (*buf).cur_pos_data.wrapping_add(4);
                    } else {
                        return (FALSE) as BOOL;
                    }
                } else if token == (TOKEN_LPSTR as DWORD) {
                    get_TOKEN(buf);

                    if check_buffer(
                        buf,
                        core::mem::size_of::<LPSTR>() as ULONG,
                    ) == 0
                    {
                        return FALSE as BOOL;
                    }
                    if (*pt).members[i as usize].type_ == (TOKEN_LPSTR as u32) {
                        let mut len: i32 = strlen(
                            core::ptr::addr_of_mut!((*buf).value) as *mut core::ffi::c_char,
                        ) as i32
                            + 1;
                        if ((*buf).cur_pstrings.offset_from((*buf).pstrings) as i64) + (len as i64)
                            > (MAX_STRINGS_BUFFER as i64)
                        {
                            return FALSE as BOOL;
                        }
                        strcpy(
                            (*buf).cur_pstrings as *mut core::ffi::c_char,
                            core::ptr::addr_of_mut!((*buf).value) as *mut core::ffi::c_char,
                        );
                        *((*buf).pdata.offset((*buf).cur_pos_data as isize) as *mut LPCSTR) =
                            (*buf).cur_pstrings as LPCSTR;
                        (*buf).cur_pstrings = (*buf).cur_pstrings.offset(len as isize);
                        (*buf).cur_pos_data = (*buf)
                            .cur_pos_data
                            .wrapping_add(core::mem::size_of::<LPSTR>() as ULONG);
                    } else {
                        return FALSE as BOOL;
                    }
                } else {
                    WARN!("Unexpected token %ld.\n", token);
                    return FALSE as BOOL;
                }
            }

            if basic_type != 0 {
                /* Handle separator only for basic types */
                token = check_TOKEN(buf) as DWORD;
                if token != (TOKEN_COMMA as DWORD) && token != (TOKEN_SEMICOLON as DWORD) {
                    return FALSE as BOOL;
                }
                /* Allow multi-semicolons + single comma separator */
                while check_TOKEN(buf) as i32 == TOKEN_SEMICOLON as i32 {
                    get_TOKEN(buf);
                }
                if check_TOKEN(buf) as i32 == TOKEN_COMMA as i32 {
                    get_TOKEN(buf);
                }
            }

            k = k.wrapping_add(1);
        }

        (*(*buf).pxo).members[i as usize].size =
            (*buf).cur_pos_data.wrapping_sub((*(*buf).pxo).members[i as usize].start);
        i = i.wrapping_add(1);
    }

    return TRUE as BOOL;
}

unsafe extern "C" fn parse_object_parts(mut buf: *mut parse_buffer, mut allow_optional: BOOL) -> BOOL {
    (*(*buf).pxo).nb_children = 0 as ULONG;

    if parse_object_members_list(buf) == 0 {
        return FALSE as BOOL;
    }

    if allow_optional != 0 {
        (*(*buf).pxo).size = (*buf).cur_pos_data.wrapping_sub((*(*buf).pxo).pos_data) as DWORD;

        while 1 != 0 {
            if check_TOKEN(buf) as i32 == TOKEN_OBRACE as i32 {
                let mut i: ULONG = 0;
                let mut j: ULONG = 0;
                get_TOKEN(buf);
                if get_TOKEN(buf) as i32 != TOKEN_NAME as i32 {
                    return FALSE as BOOL;
                }
                if get_TOKEN(buf) as i32 != TOKEN_CBRACE as i32 {
                    return FALSE as BOOL;
                }

                TRACE!(
                    "Found optional reference %s\n",
                    core::ptr::addr_of_mut!((*buf).value) as *mut BYTE as *mut i8
                );

                i = 0 as ULONG;
                's_71: while i < (*buf).nb_pxo_globals.wrapping_add(1 as ULONG) {
                    j = 0 as ULONG;
                    while j
                        < (*(*(*buf).pxo_globals.offset(i as isize))
                            .offset(0 as isize))
                        .nb_subobjects
                    {
                        if strcmp(
                            core::ptr::addr_of_mut!(
                                (*(*(*buf).pxo_globals.offset(i as isize)).offset(j as isize)).name
                            ) as *mut i8,
                            core::ptr::addr_of_mut!((*buf).value) as *mut BYTE as *mut i8,
                        ) == 0
                        {
                            break 's_71;
                        }
                        j = j.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                if i == (*buf).nb_pxo_globals.wrapping_add(1 as ULONG) {
                    ERR!(
                        "Reference to unknown object %s\n",
                        core::ptr::addr_of_mut!((*buf).value) as *mut BYTE as *mut i8
                    );
                    return FALSE as BOOL;
                }

                if (*(*(*buf).pxo).root).nb_subobjects >= MAX_SUBOBJECTS as ULONG {
                    FIXME!("Too many sub-objects\n");
                    return FALSE as BOOL;
                }

                let fresh16 = (*(*(*buf).pxo).root).nb_subobjects;
                (*(*(*buf).pxo).root).nb_subobjects =
                    (*(*(*buf).pxo).root).nb_subobjects.wrapping_add(1);
                (*(*buf).pxo).children[(*(*buf).pxo).nb_children as usize] =
                    (*buf).pxo_tab.offset(fresh16 as isize) as *mut xobject as *mut _xobject;
                (*(*(*buf).pxo).children[(*(*buf).pxo).nb_children as usize]).ptarget =
                    (*(*buf).pxo_globals.offset(i as isize)).offset(j as isize) as *mut xobject
                        as *mut _xobject;
                (*(*(*buf).pxo).children[(*(*buf).pxo).nb_children as usize]).binary =
                    FALSE as BOOL;
                (*(*buf).pxo).nb_children = (*(*buf).pxo).nb_children.wrapping_add(1);
            } else if check_TOKEN(buf) as i32 == TOKEN_NAME as i32 {
                let mut pxo: *mut xobject = (*buf).pxo;

                if (*(*(*buf).pxo).root).nb_subobjects >= MAX_SUBOBJECTS as ULONG {
                    FIXME!("Too many sub-objects\n");
                    return FALSE as BOOL;
                }

                (*(*buf).pxo).children[(*(*buf).pxo).nb_children as usize] = (*buf)
                    .pxo_tab
                    .offset((*(*(*buf).pxo).root).nb_subobjects as isize)
                    as *mut xobject
                    as *mut _xobject;
                (*buf).pxo =
                    (*(*buf).pxo).children[(*(*buf).pxo).nb_children as usize] as *mut xobject;
                (*(*pxo).root).nb_subobjects = (*(*pxo).root).nb_subobjects.wrapping_add(1);

                TRACE!(
                    "Enter optional %s\n",
                    core::ptr::addr_of_mut!((*buf).value) as *mut BYTE as *mut i8
                );

                (*buf).level = (*buf).level.wrapping_add(1);
                if parse_object(buf) == 0 {
                    (*buf).level = (*buf).level.wrapping_sub(1);
                    return FALSE as BOOL;
                }
                (*buf).level = (*buf).level.wrapping_sub(1);
                (*buf).pxo = pxo;
                (*(*buf).pxo).nb_children = (*(*buf).pxo).nb_children.wrapping_add(1);
            } else {
                break;
            }
        }
    }

    if (*(*buf).pxo).nb_children > MAX_CHILDREN as ULONG {
        FIXME!(
            "Too many children: %lu.\n",
            (*(*buf).pxo).nb_children
        );
        return FALSE as BOOL;
    }

    return TRUE as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn parse_object(buf: *mut parse_buffer) -> BOOL {
    let mut i: ULONG = 0;
    (*(*buf).pxo).pos_data = (*buf).cur_pos_data;
    (*(*buf).pxo).ptarget = core::ptr::null_mut();
    (*(*buf).pxo).binary = (FALSE as i32);
    (*(*buf).pxo).root = (*buf).pxo_tab as *mut _xobject;

    if get_TOKEN(buf) as i32 != TOKEN_NAME {
        return (FALSE) as BOOL;
    }

    /* To do template lookup */
    i = 0;
    while i < (*(*buf).pdxf).nb_xtemplates {
        if stricmp(
            core::ptr::addr_of_mut!((*buf).value) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!((*(core::ptr::addr_of_mut!((*(*buf).pdxf).xtemplates) as *mut xtemplate).offset(i as isize)).name)
                as *mut core::ffi::c_char,
        ) == 0
        {
            (*buf).pxt[(*buf).level as usize] =
                (core::ptr::addr_of_mut!((*(*buf).pdxf).xtemplates) as *mut xtemplate).offset(i as isize)
                    as *mut xtemplate;
            memcpy(
                core::ptr::addr_of_mut!((*(*buf).pxo).type_) as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!((*(core::ptr::addr_of_mut!((*(*buf).pdxf).xtemplates) as *mut xtemplate).offset(i as isize)).class_id)
                    as *const core::ffi::c_void,
                16 as usize,
            );
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if i == (*(*buf).pdxf).nb_xtemplates {
        ERR!(
            "Unknown template %s\n",
            core::ptr::addr_of_mut!((*buf).value) as *mut core::ffi::c_char
        );
        return (FALSE) as BOOL;
    }

    if check_TOKEN(buf) as i32 == TOKEN_NAME {
        get_TOKEN(buf);
        strcpy(
            core::ptr::addr_of_mut!((*(*buf).pxo).name) as *mut core::ffi::c_char,
            core::ptr::addr_of_mut!((*buf).value) as *mut core::ffi::c_char,
        );
    } else {
        (*(*buf).pxo).name[0 as usize] = 0 as core::ffi::c_char;
    }

    if get_TOKEN(buf) as i32 != TOKEN_OBRACE {
        return (FALSE) as BOOL;
    }
    if check_TOKEN(buf) as i32 == TOKEN_GUID {
        get_TOKEN(buf);
        memcpy(
            core::ptr::addr_of_mut!((*(*buf).pxo).class_id) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*buf).value) as *const core::ffi::c_void,
            16 as usize,
        );
    } else {
        memset(
            core::ptr::addr_of_mut!((*(*buf).pxo).class_id) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            16 as usize,
        );
    }

    if parse_object_parts(buf, (TRUE) as BOOL) == 0 {
        return (FALSE) as BOOL;
    }
    if get_TOKEN(buf) as i32 != TOKEN_CBRACE {
        return (FALSE) as BOOL;
    }

    /* For seeking to a possibly eof to avoid parsing another object next time */
    check_TOKEN(buf);

    return (TRUE) as BOOL;
}
