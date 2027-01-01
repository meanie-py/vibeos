use crate::riched20::context::ME_DestroyContext;
use crate::riched20::context::ME_InitContext;
use crate::riched20::reader::RTFCharSetToCodePage;
use crate::riched20::run::cursor_next_run;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_in_table;
use crate::riched20::para::para_prev;
use crate::riched20::run::run_next_all_paras;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub effect: DWORD,
    pub on: *const ::core::ffi::c_char,
    pub off: *const ::core::ffi::c_char,
}

pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(richedit);  (debug channel registration macro, no Rust declaration emitted)

pub const STREAMOUT_BUFFER_SIZE: usize = 4096;

pub const STREAMOUT_FONTTBL_SIZE: usize = 8192;

pub const STREAMOUT_COLORTBL_SIZE: usize = 1024;

#[repr(C)]
pub struct tagME_OutStream {
    pub stream: *mut EDITSTREAM,
    pub buffer: [i8; STREAMOUT_BUFFER_SIZE],
    pub pos: UINT,
    pub written: UINT,
    pub nCodePage: UINT,
    pub nFontTblLen: UINT,
    pub fonttbl: [ME_FontTableItem; STREAMOUT_FONTTBL_SIZE],
    pub nColorTblLen: UINT,
    pub colortbl: [COLORREF; STREAMOUT_COLORTBL_SIZE],
    pub nDefaultFont: UINT,
    pub nDefaultCodePage: UINT,
    /* nNestingLevel = 0 means we aren't in a cell, 1 means we are in a cell,
     * an greater numbers mean we are in a cell nested within a cell. */
    pub nNestingLevel: UINT,
    pub cur_fmt: CHARFORMAT2W, /* current character format */
}

pub type ME_OutStream = tagME_OutStream;

pub type PME_OutStream = *mut ME_OutStream;

// static BOOL ME_StreamOutRTFText(ME_OutStream *pStream, const WCHAR *text, LONG nChars);
// (forward prototype only; the function is defined by its own translation unit entry)

pub const HEX_BYTES_PER_LINE: i32 = 40;

unsafe extern "C" fn ME_StreamOutInit(
    editor: *mut ME_TextEditor,
    stream: *mut EDITSTREAM,
) -> *mut ME_OutStream {
    let mut pStream: *mut ME_OutStream = calloc(
        1,
        (core::mem::size_of::<ME_OutStream>()) as _,
    ) as *mut ME_OutStream;

    (*pStream).stream = stream;
    (*(*pStream).stream).dwError = 0;
    (*pStream).nColorTblLen = 1;
    (*pStream).cur_fmt.dwEffects = (CFE_AUTOCOLOR | CFE_AUTOBACKCOLOR) as DWORD;
    (*pStream).cur_fmt.bUnderlineType = CFU_UNDERLINE as BYTE;
    return pStream;
}

unsafe extern "C" fn ME_StreamOutFlush(mut pStream: *mut ME_OutStream) -> BOOL {
    let mut nWritten: LONG = 0;
    let mut stream: *mut EDITSTREAM = (*pStream).stream;
    if (*pStream).pos != 0 {
        WINE_TRACE!("sending %u bytes\n", (*pStream).pos);
        nWritten = (*pStream).pos as LONG;
        (*stream).dwError = (*stream).pfnCallback.unwrap_unchecked()(
            (*stream).dwCookie,
            core::ptr::addr_of_mut!((*pStream).buffer) as *mut ::core::ffi::c_char as LPBYTE,
            (*pStream).pos as LONG,
            core::ptr::addr_of_mut!(nWritten),
        );
        WINE_TRACE!("error=%lu written=%lu\n", (*stream).dwError, nWritten);
        if nWritten == 0 || (*stream).dwError != 0 {
            return (FALSE) as BOOL;
        }
    }
    if nWritten as UINT == (*pStream).pos {
        (*pStream).written = (*pStream).written.wrapping_add(nWritten as UINT);
    }
    (*pStream).pos = 0;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ME_StreamOutFree(pStream: *mut ME_OutStream) -> LONG {
    let written: LONG = (*pStream).written as LONG;

    free(pStream as *mut core::ffi::c_void);
    return written;
}

unsafe extern "C" fn ME_StreamOutMove(
    mut pStream: *mut ME_OutStream,
    mut buffer: *const ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> BOOL {
    while len != 0 {
        let mut space: ::core::ffi::c_int =
            (STREAMOUT_BUFFER_SIZE as UINT).wrapping_sub((*pStream).pos) as ::core::ffi::c_int;
        let mut fit: ::core::ffi::c_int = min!(space, len);
        TRACE!(
            "%u:%u:%s\n",
            (*pStream).pos,
            fit,
            debugstr_an(buffer, fit)
        );
        memmove(
            (core::ptr::addr_of_mut!((*pStream).buffer) as *mut ::core::ffi::c_char)
                .offset((*pStream).pos as isize) as *mut ::core::ffi::c_void,
            buffer as *const ::core::ffi::c_void,
            fit as size_t,
        );
        len -= fit;
        buffer = buffer.offset(fit as isize);
        (*pStream).pos = (*pStream).pos.wrapping_add(fit as UINT);
        if (*pStream).pos == STREAMOUT_BUFFER_SIZE as UINT {
            if ME_StreamOutFlush(pStream) == 0 {
                return FALSE as BOOL;
            }
        }
    }
    return TRUE as BOOL;
}

#[no_mangle]
unsafe extern "C" fn ME_StreamOutPrint_v(pStream: *mut ME_OutStream, format: *const i8, ap_list: *mut ::core::ffi::c_void) -> BOOL {
    let mut string: [i8; STREAMOUT_BUFFER_SIZE] = [0; STREAMOUT_BUFFER_SIZE];
    let mut len: i32;
    let mut valist: va_list = *(ap_list as *mut va_list);


    len = vsnprintf(string.as_mut_ptr(), core::mem::size_of::<[i8; STREAMOUT_BUFFER_SIZE]>(), format, valist);


    return ME_StreamOutMove(pStream, string.as_ptr(), len);
}



unsafe extern "C" fn ME_StreamOutHexData(stream: *mut ME_OutStream, data: *const BYTE, len: UINT) -> BOOL {
    let mut data = data;
    let mut len = len;
    let mut line: [::core::ffi::c_char; (HEX_BYTES_PER_LINE * 2 + 1) as usize] = [0; (HEX_BYTES_PER_LINE * 2 + 1) as usize];
    let mut size: UINT;
    let mut i: UINT;
    static hex: [u8; 17] = *b"0123456789abcdef\0";
    while len != 0 {
        size = min!(len, (HEX_BYTES_PER_LINE as u32));
        i = 0;
        while i < size {
            line[(i * 2) as usize] =
                hex[((*data >> 4) & 0xf) as usize] as ::core::ffi::c_char;
            line[(i * 2 + 1) as usize] =
                hex[(*data & 0xf) as usize] as ::core::ffi::c_char;
            data = data.offset(1);
            i = i.wrapping_add(1);
        }
        line[(size * 2) as usize] = '\n' as i32 as ::core::ffi::c_char;
        if ME_StreamOutMove(
            stream,
            line.as_ptr(),
            (size * 2 + 1) as ::core::ffi::c_int,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        len = len.wrapping_sub(size);
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ME_StreamOutRTFHeader(pStream: *mut ME_OutStream, dwFormat: ::core::ffi::c_int) -> BOOL {
    let mut cCharSet: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut nCodePage: UINT = 0;
    let mut language: LANGID = 0;
    let mut success: BOOL = 0;
    if dwFormat & (SF_USECODEPAGE as i32) != 0 {
        let mut info: CPINFOEXW = core::mem::zeroed();
        match (HIWORD!(dwFormat as DWORD) as ::core::ffi::c_int) as u32 {
            CP_ACP => {
                cCharSet = b"ansi\0" as *const u8 as *const ::core::ffi::c_char;
                nCodePage = GetACP();
            }
            CP_OEMCP => {
                nCodePage = GetOEMCP();
                if nCodePage == 437 {
                    cCharSet = b"pc\0" as *const u8 as *const ::core::ffi::c_char;
                } else if nCodePage == 850 {
                    cCharSet = b"pca\0" as *const u8 as *const ::core::ffi::c_char;
                } else {
                    cCharSet = b"ansi\0" as *const u8 as *const ::core::ffi::c_char;
                }
            }
            CP_UTF8 => {
                nCodePage = CP_UTF8;
            }
            _ => {
                if HIWORD!(dwFormat as DWORD) as ::core::ffi::c_int == (CP_MACCP as i32) {
                    cCharSet = b"mac\0" as *const u8 as *const ::core::ffi::c_char;
                    nCodePage = 10000; /* MacRoman */
                } else {
                    cCharSet = b"ansi\0" as *const u8 as *const ::core::ffi::c_char;
                    nCodePage = 1252; /* Latin-1 */
                }
                if GetCPInfoExW(
                    HIWORD!(dwFormat as DWORD) as UINT,
                    0,
                    core::ptr::addr_of_mut!(info),
                ) != 0
                {
                    nCodePage = info.CodePage;
                }
            }
        }
    } else {
        cCharSet = b"ansi\0" as *const u8 as *const ::core::ffi::c_char;
        /* TODO: If the original document contained an \ansicpg value, retain it.
         * Otherwise, M$ richedit emits a codepage number determined from the
         * charset of the default font here. Anyway, this value is not used by
         * the reader... */
        nCodePage = GetACP();
    }
    if nCodePage == CP_UTF8 {
        success = ME_StreamOutPrint(
            pStream,
            b"{\\urtf\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        success = ME_StreamOutPrint(
            pStream,
            b"{\\rtf1\\%s\\ansicpg%u\\uc1\0" as *const u8 as *const ::core::ffi::c_char,
            cCharSet,
            nCodePage,
        );
    }

    if success == 0 {
        return (FALSE) as BOOL;
    }

    (*pStream).nDefaultCodePage = nCodePage;

    /* FIXME: This should be a document property */
    /* TODO: handle SFF_PLAINRTF */
    language = GetUserDefaultLangID();
    if ME_StreamOutPrint(
        pStream,
        b"\\deff0\\deflang%u\\deflangfe%u\0" as *const u8 as *const ::core::ffi::c_char,
        language as ::core::ffi::c_int,
        language as ::core::ffi::c_int,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    /* FIXME: This should be a document property */
    (*pStream).nDefaultFont = 0;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn add_font_to_fonttbl(mut stream: *mut ME_OutStream, mut style: *mut ME_Style) {
    let mut table: *mut ME_FontTableItem = core::ptr::addr_of_mut!((*stream).fonttbl) as *mut ME_FontTableItem;
    let mut fmt: *mut CHARFORMAT2W = core::ptr::addr_of_mut!((*style).fmt);
    let mut face: *mut WCHAR = core::ptr::addr_of_mut!((*fmt).szFaceName) as *mut WCHAR;
    let mut charset: BYTE = if ((*fmt).dwMask & (CFM_CHARSET as DWORD)) != 0 {
        (*fmt).bCharSet
    } else {
        DEFAULT_CHARSET as BYTE
    };
    let mut i: ::core::ffi::c_int;

    if ((*fmt).dwMask & (CFM_FACE as DWORD)) != 0 {
        i = 0 as ::core::ffi::c_int;
        while (i as UINT) < (*stream).nFontTblLen {
            if (*table.offset(i as isize)).bCharSet == charset
                && ((*table.offset(i as isize)).szFaceName == face
                    || wcscmp((*table.offset(i as isize)).szFaceName, face) == 0)
            {
                break;
            }
            i += 1;
        }

        if (i as UINT) == (*stream).nFontTblLen && i < (STREAMOUT_FONTTBL_SIZE as ::core::ffi::c_int) {
            (*table.offset(i as isize)).bCharSet = charset;
            (*table.offset(i as isize)).szFaceName = face;
            (*stream).nFontTblLen = (*stream).nFontTblLen.wrapping_add(1);
        }
    }
}

unsafe extern "C" fn find_font_in_fonttbl(
    mut stream: *mut ME_OutStream,
    mut fmt: *mut CHARFORMAT2W,
    mut idx: *mut ::core::ffi::c_uint,
) -> BOOL {
    let mut facename: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut i: ::core::ffi::c_int = 0;
    *idx = 0 as ::core::ffi::c_uint;
    if (*fmt).dwMask & (CFM_FACE as DWORD) != 0 {
        facename = &raw mut (*fmt).szFaceName as *mut WCHAR;
    } else {
        facename = (&raw mut (*stream).fonttbl[0 as usize].szFaceName) as *mut WCHAR;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as UINT) < (*stream).nFontTblLen {
        if facename == (&raw mut (*stream).fonttbl[i as usize].szFaceName) as *mut WCHAR
            || wcscmp(
                facename,
                (&raw mut (*stream).fonttbl[i as usize].szFaceName) as *mut WCHAR,
            ) == 0
        {
            if (*fmt).dwMask & (CFM_CHARSET as DWORD) == 0
                || (*fmt).bCharSet as ::core::ffi::c_int
                    == (*stream).fonttbl[i as usize].bCharSet as ::core::ffi::c_int
            {
                *idx = i as ::core::ffi::c_uint;
                break;
            }
        }
        i += 1;
    }
    return ((i as UINT) < (*stream).nFontTblLen) as BOOL;
}

unsafe extern "C" fn add_color_to_colortbl(stream: *mut ME_OutStream, color: COLORREF) {
    let mut i: ::core::ffi::c_int = 1;
    while (i as UINT) < (*stream).nColorTblLen {
        if (*stream).colortbl[i as usize] == color {
            break;
        }
        i += 1;
    }
    if i as UINT == (*stream).nColorTblLen && ((i) as u32) < (STREAMOUT_COLORTBL_SIZE as UINT) {
        (*stream).colortbl[i as usize] = color;
        (*stream).nColorTblLen = (*stream).nColorTblLen.wrapping_add(1);
    }
}

unsafe extern "C" fn find_color_in_colortbl(stream: *mut ME_OutStream, color: COLORREF, idx: *mut ::core::ffi::c_uint) -> BOOL {
    let mut i: ::core::ffi::c_int = 0;
    *idx = 0;
    i = 1;
    while (i as UINT) < (*stream).nColorTblLen {
        if (*stream).colortbl[i as usize] == color {
            *idx = i as ::core::ffi::c_uint;
            break;
        }
        i += 1;
    }
    return ((i as UINT) < (*stream).nFontTblLen) as BOOL;
}

unsafe extern "C" fn stream_out_font_and_colour_tbls(
    mut pStream: *mut ME_OutStream,
    mut first: *mut ME_Run,
    mut last: *mut ME_Run,
) -> BOOL {
    let mut run: *mut ME_Run = first;
    let mut table: *mut ME_FontTableItem =
        core::ptr::addr_of_mut!((*pStream).fonttbl) as *mut ME_FontTableItem;
    let mut i: ::core::ffi::c_uint = 0;
    let mut cell: *mut ME_Cell = core::ptr::null_mut();
    let mut prev_para: *mut ME_Paragraph = core::ptr::null_mut();
    loop {
        let fmt: *mut CHARFORMAT2W = core::ptr::addr_of_mut!((*(*run).style).fmt);

        add_font_to_fonttbl(pStream, (*run).style);

        if ((*fmt).dwMask & (CFM_COLOR as DWORD)) != 0
            && ((*fmt).dwEffects & (CFE_AUTOCOLOR as DWORD)) == 0
        {
            add_color_to_colortbl(pStream, (*fmt).crTextColor);
        }
        if ((*fmt).dwMask & (CFM_BACKCOLOR as DWORD)) != 0
            && ((*fmt).dwEffects & (CFE_AUTOBACKCOLOR as DWORD)) == 0
        {
            add_color_to_colortbl(pStream, (*fmt).crBackColor);
        }

        if (*run).para != prev_para {
            /* check for any para numbering text */
            if (*(*run).para).fmt.wNumbering != 0 {
                add_font_to_fonttbl(pStream, (*(*run).para).para_num.style);
            }

            cell = para_cell((*run).para);
            if !cell.is_null() {
                let borders: [*mut ME_Border; 4 as usize] = [
                    core::ptr::addr_of_mut!((*cell).border.top),
                    core::ptr::addr_of_mut!((*cell).border.left),
                    core::ptr::addr_of_mut!((*cell).border.bottom),
                    core::ptr::addr_of_mut!((*cell).border.right),
                ];
                i = 0 as ::core::ffi::c_uint;
                while i < 4 as ::core::ffi::c_uint {
                    if (*borders[i as usize]).width > 0 as ::core::ffi::c_int {
                        add_color_to_colortbl(pStream, (*borders[i as usize]).colorRef);
                    }
                    i = i.wrapping_add(1);
                }
            }

            prev_para = (*run).para;
        }

        if run == last {
            break;
        }
        run = run_next_all_paras(run);
        if run.is_null() {
            break;
        }
    }

    if ME_StreamOutPrint(pStream, b"{\\fonttbl\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*pStream).nFontTblLen {
        if (*table.offset(i as isize)).bCharSet as ::core::ffi::c_int
            != DEFAULT_CHARSET as ::core::ffi::c_int
        {
            if ME_StreamOutPrint(
                pStream,
                b"{\\f%u\\fcharset%u \0" as *const u8 as *const ::core::ffi::c_char,
                i,
                (*table.offset(i as isize)).bCharSet as ::core::ffi::c_int,
            ) == 0
            {
                return (FALSE) as BOOL;
            }
        } else if ME_StreamOutPrint(
            pStream,
            b"{\\f%u \0" as *const u8 as *const ::core::ffi::c_char,
            i,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        if ME_StreamOutRTFText(
            pStream,
            (*table.offset(i as isize)).szFaceName,
            -(1 as ::core::ffi::c_int) as LONG,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
        if ME_StreamOutPrint(pStream, b";}\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            return (FALSE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    if ME_StreamOutPrint(pStream, b"}\r\n\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }

    /* Output the color table */
    if ME_StreamOutPrint(pStream, b"{\\colortbl;\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return FALSE;
    } /* first entry is auto-color */
    i = 1 as ::core::ffi::c_uint;
    while i < (*pStream).nColorTblLen {
        if ME_StreamOutPrint(
            pStream,
            b"\\red%u\\green%u\\blue%u;\0" as *const u8 as *const ::core::ffi::c_char,
            (*pStream).colortbl[i as usize] & (0xFF as COLORREF),
            ((*pStream).colortbl[i as usize] >> (8 as COLORREF))
                & (0xFF as COLORREF),
            ((*pStream).colortbl[i as usize] >> (16 as COLORREF))
                & (0xFF as COLORREF),
        ) == 0
        {
            return FALSE;
        }
        i = i.wrapping_add(1);
    }
    if ME_StreamOutPrint(pStream, b"}\r\n\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        return FALSE;
    }

    return TRUE;
}

unsafe extern "C" fn stream_out_table_props(
    editor: *mut ME_TextEditor,
    pStream: *mut ME_OutStream,
    para: *mut ME_Paragraph,
) -> BOOL {
    let mut cell: *mut ME_Cell = core::ptr::null_mut();
    let mut props: [::core::ffi::c_char; STREAMOUT_BUFFER_SIZE] = [0; STREAMOUT_BUFFER_SIZE];
    let mut i: ::core::ffi::c_int = 0;
    let sideChar: [::core::ffi::c_char; 4] = [
        't' as ::core::ffi::c_char,
        'l' as ::core::ffi::c_char,
        'b' as ::core::ffi::c_char,
        'r' as ::core::ffi::c_char,
    ];

    if ME_StreamOutPrint(pStream, b"\\trowd\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }
    if (*editor).bEmulateVersion10() == 0 {
        /* v4.1 */
        let pFmt: *mut PARAFORMAT2 = &raw mut (*table_row_end(para)).fmt;
        cell = table_row_first_cell(para);
        ASSERT!(!cell.is_null());
        if (*pFmt).dxOffset != 0 {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\trgaph%ld\0".as_ptr() as *const ::core::ffi::c_char,
                (*pFmt).dxOffset,
            );
        }
        if (*pFmt).dxStartIndent != 0 {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\trleft%ld\0".as_ptr() as *const ::core::ffi::c_char,
                (*pFmt).dxStartIndent,
            );
        }
        loop {
            let borders: [*mut ME_Border; 4] = [
                &raw mut (*cell).border.top,
                &raw mut (*cell).border.left,
                &raw mut (*cell).border.bottom,
                &raw mut (*cell).border.right,
            ];
            i = 0;
            while i < 4 {
                if (*borders[i as usize]).width != 0 {
                    let mut idx: ::core::ffi::c_uint = 0;
                    let crColor: COLORREF = (*borders[i as usize]).colorRef;
                    sprintf(
                        (&raw mut props as *mut ::core::ffi::c_char).offset(
                            strlen(&raw mut props as *mut ::core::ffi::c_char)
                                as isize,
                        ),
                        b"\\clbrdr%c\0".as_ptr() as *const ::core::ffi::c_char,
                        sideChar[i as usize] as ::core::ffi::c_int,
                    );
                    sprintf(
                        (&raw mut props as *mut ::core::ffi::c_char).offset(
                            strlen(&raw mut props as *mut ::core::ffi::c_char)
                                as isize,
                        ),
                        b"\\brdrs\0".as_ptr() as *const ::core::ffi::c_char,
                    );
                    sprintf(
                        (&raw mut props as *mut ::core::ffi::c_char).offset(
                            strlen(&raw mut props as *mut ::core::ffi::c_char)
                                as isize,
                        ),
                        b"\\brdrw%d\0".as_ptr() as *const ::core::ffi::c_char,
                        (*borders[i as usize]).width,
                    );
                    if find_color_in_colortbl(pStream, crColor, &raw mut idx) != 0 {
                        sprintf(
                            (&raw mut props as *mut ::core::ffi::c_char).offset(
                                strlen(&raw mut props as *mut ::core::ffi::c_char)
                                    as isize,
                            ),
                            b"\\brdrcf%u\0".as_ptr() as *const ::core::ffi::c_char,
                            idx,
                        );
                    }
                }
                i += 1;
            }
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\cellx%d\0".as_ptr() as *const ::core::ffi::c_char,
                (*cell).nRightBoundary,
            );
            cell = cell_next(cell);
            if cell_next(cell).is_null() {
                break;
            }
        }
    } else {
        /* v1.0 - 3.0 */
        let borders_0: [*const ME_Border; 4] = [
            &raw mut (*para).border.top as *const ME_Border,
            &raw mut (*para).border.left as *const ME_Border,
            &raw mut (*para).border.bottom as *const ME_Border,
            &raw mut (*para).border.right as *const ME_Border,
        ];
        let pFmt_0: *mut PARAFORMAT2 = &raw mut (*para).fmt;

        ASSERT!(
            ((*para).nFlags
                & ((MEPF_ROWSTART | MEPF_ROWEND | MEPF_CELL)) as i32)
                == 0
        );
        if (*pFmt_0).dxOffset != 0 {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\trgaph%ld\0".as_ptr() as *const ::core::ffi::c_char,
                (*pFmt_0).dxOffset,
            );
        }
        if (*pFmt_0).dxStartIndent != 0 {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\trleft%ld\0".as_ptr() as *const ::core::ffi::c_char,
                (*pFmt_0).dxStartIndent,
            );
        }
        i = 0;
        while i < 4 {
            if (*borders_0[i as usize]).width != 0 {
                let mut idx_0: ::core::ffi::c_uint = 0;
                let crColor_0: COLORREF = (*borders_0[i as usize]).colorRef;
                sprintf(
                    (&raw mut props as *mut ::core::ffi::c_char).offset(
                        strlen(&raw mut props as *mut ::core::ffi::c_char)
                            as isize,
                    ),
                    b"\\trbrdr%c\0".as_ptr() as *const ::core::ffi::c_char,
                    sideChar[i as usize] as ::core::ffi::c_int,
                );
                sprintf(
                    (&raw mut props as *mut ::core::ffi::c_char).offset(
                        strlen(&raw mut props as *mut ::core::ffi::c_char)
                            as isize,
                    ),
                    b"\\brdrs\0".as_ptr() as *const ::core::ffi::c_char,
                );
                sprintf(
                    (&raw mut props as *mut ::core::ffi::c_char).offset(
                        strlen(&raw mut props as *mut ::core::ffi::c_char)
                            as isize,
                    ),
                    b"\\brdrw%d\0".as_ptr() as *const ::core::ffi::c_char,
                    (*borders_0[i as usize]).width,
                );
                if find_color_in_colortbl(pStream, crColor_0, &raw mut idx_0) != 0 {
                    sprintf(
                        (&raw mut props as *mut ::core::ffi::c_char).offset(
                            strlen(&raw mut props as *mut ::core::ffi::c_char)
                                as isize,
                        ),
                        b"\\brdrcf%u\0".as_ptr() as *const ::core::ffi::c_char,
                        idx_0,
                    );
                }
            }
            i += 1;
        }
        i = 0;
        while i < (*pFmt_0).cTabCount as ::core::ffi::c_int {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\cellx%ld\0".as_ptr() as *const ::core::ffi::c_char,
                (*pFmt_0).rgxTabs[i as usize] & 0x00FFFFFF as LONG,
            );
            i += 1;
        }
    }
    if ME_StreamOutPrint(pStream, &raw mut props as *mut ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }
    props[0 as usize] = '\0' as ::core::ffi::c_char;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn stream_out_para_num(stream: *mut ME_OutStream, para: *mut ME_Paragraph, pn_dest: BOOL) -> BOOL {
    let fmt_label: *const core::ffi::c_char = b"{\\*\\pn\\pnlvlbody\\pnf%u\\pnindent%d\\pnstart%d%s%s}\0".as_ptr() as *const core::ffi::c_char;
    let fmt_bullet: *const core::ffi::c_char = b"{\\*\\pn\\pnlvlblt\\pnf%u\\pnindent%d{\\pntxtb\\'b7}}\0".as_ptr() as *const core::ffi::c_char;
    let dec: *const core::ffi::c_char = b"\\pndec\0".as_ptr() as *const core::ffi::c_char;
    let lcltr: *const core::ffi::c_char = b"\\pnlcltr\0".as_ptr() as *const core::ffi::c_char;
    let ucltr: *const core::ffi::c_char = b"\\pnucltr\0".as_ptr() as *const core::ffi::c_char;
    let lcrm: *const core::ffi::c_char = b"\\pnlcrm\0".as_ptr() as *const core::ffi::c_char;
    let ucrm: *const core::ffi::c_char = b"\\pnucrm\0".as_ptr() as *const core::ffi::c_char;
    let period: *const core::ffi::c_char = b"{\\pntxta.}\0".as_ptr() as *const core::ffi::c_char;
    let paren: *const core::ffi::c_char = b"{\\pntxta)}\0".as_ptr() as *const core::ffi::c_char;
    let parens: *const core::ffi::c_char = b"{\\pntxtb(}{\\pntxta)}\0".as_ptr() as *const core::ffi::c_char;
    let mut type_0: *const core::ffi::c_char = core::ptr::null();
    let mut style: *const core::ffi::c_char = b"\0".as_ptr() as *const core::ffi::c_char;
    let mut idx: core::ffi::c_uint = 0;

    find_font_in_fonttbl(stream, core::ptr::addr_of_mut!((*(*para).para_num.style).fmt), core::ptr::addr_of_mut!(idx));

    if ME_StreamOutPrint(stream, b"{\\pntext\\f%u \0".as_ptr() as *const core::ffi::c_char, idx) == 0 {
        return (FALSE) as BOOL;
    }
    if ME_StreamOutRTFText(
        stream,
        (*(*para).para_num.text).szData as *const u16,
        (*(*para).para_num.text).nLen as LONG,
    ) == 0
    {
        return (FALSE) as BOOL;
    }
    if ME_StreamOutPrint(stream, b"\\tab}\0".as_ptr() as *const core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }

    if pn_dest == 0 {
        return (TRUE) as BOOL;
    }

    if (*para).fmt.wNumbering as core::ffi::c_int == (PFN_BULLET as i32) {
        if ME_StreamOutPrint(
            stream,
            fmt_bullet,
            idx,
            (*para).fmt.wNumberingTab as core::ffi::c_int,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
    } else {
        match ((*para).fmt.wNumbering as core::ffi::c_int) as u32 {
            PFN_LCLETTER => {
                type_0 = lcltr;
            }
            PFN_UCLETTER => {
                type_0 = ucltr;
            }
            PFN_LCROMAN => {
                type_0 = lcrm;
            }
            PFN_UCROMAN => {
                type_0 = ucrm;
            }
            PFN_ARABIC | _ => {
                type_0 = dec;
            }
        }
        match (((*para).fmt.wNumberingStyle as core::ffi::c_int) & (0xf00)) as u32 {
            PFNS_PERIOD => {
                style = period;
            }
            PFNS_PAREN => {
                style = paren;
            }
            PFNS_PARENS => {
                style = parens;
            }
            _ => {}
        }

        if ME_StreamOutPrint(
            stream,
            fmt_label,
            idx,
            (*para).fmt.wNumberingTab as core::ffi::c_int,
            (*para).fmt.wNumberingStart as core::ffi::c_int,
            type_0,
            style,
        ) == 0
        {
            return (FALSE) as BOOL;
        }
    }
    return TRUE;
}

unsafe extern "C" fn stream_out_para_props(
    editor: *mut ME_TextEditor,
    pStream: *mut ME_OutStream,
    para: *mut ME_Paragraph,
) -> BOOL {
    let fmt: *mut PARAFORMAT2 = &raw mut (*para).fmt;
    let mut props: [::core::ffi::c_char; STREAMOUT_BUFFER_SIZE] = [0; STREAMOUT_BUFFER_SIZE];
    let props_ptr: *mut ::core::ffi::c_char = &raw mut props as *mut ::core::ffi::c_char;
    let mut i: ::core::ffi::c_int = 0;
    let prev_para: *mut ME_Paragraph = para_prev(para);

    if (*editor).bEmulateVersion10() == 0 {
        if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
            (*pStream).nNestingLevel = (*pStream).nNestingLevel.wrapping_add(1);
            if (*pStream).nNestingLevel == 1 as UINT {
                if stream_out_table_props(editor, pStream, para) == 0 {
                    return (FALSE) as BOOL;
                }
            }
            return (TRUE) as BOOL;
        } else if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
            (*pStream).nNestingLevel = (*pStream).nNestingLevel.wrapping_sub(1);
            if (*pStream).nNestingLevel >= 1 as UINT {
                if ME_StreamOutPrint(
                    pStream,
                    b"{\\*\\nesttableprops\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0
                {
                    return (FALSE) as BOOL;
                }
                if stream_out_table_props(editor, pStream, para) == 0 {
                    return (FALSE) as BOOL;
                }
                if ME_StreamOutPrint(
                    pStream,
                    b"\\nestrow}{\\nonesttables\\par}\r\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) == 0
                {
                    return (FALSE) as BOOL;
                }
            } else if ME_StreamOutPrint(
                pStream,
                b"\\row\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                return (FALSE) as BOOL;
            }
            return TRUE;
        }
    } else {
        if (*para).fmt.dwMask & PFM_TABLE as DWORD != 0
            && (*para).fmt.wEffects as ::core::ffi::c_int & PFE_TABLE as ::core::ffi::c_int != 0
        {
            if stream_out_table_props(editor, pStream, para) == 0 {
                return FALSE;
            }
        }
    }

    if !prev_para.is_null()
        && memcmp(
            fmt as *const ::core::ffi::c_void,
            &raw mut (*prev_para).fmt as *const ::core::ffi::c_void,
            ::core::mem::size_of::<PARAFORMAT2>() as size_t,
        ) == 0
    {
        if (*fmt).wNumbering != 0 {
            return stream_out_para_num(pStream, para, FALSE as ::core::ffi::c_int);
        }
        return TRUE;
    }

    if ME_StreamOutPrint(
        pStream,
        b"\\pard\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        return FALSE;
    }

    if (*fmt).wNumbering != 0 {
        if stream_out_para_num(pStream, para, TRUE as ::core::ffi::c_int) == 0 {
            return FALSE;
        }
    }

    if (*editor).bEmulateVersion10() == 0 {
        if (*pStream).nNestingLevel > 0 as UINT {
            strcat(
                props_ptr,
                b"\\intbl\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if (*pStream).nNestingLevel > 1 as UINT {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\itap%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*pStream).nNestingLevel,
            );
        }
    } else {
        if (*fmt).dwMask & PFM_TABLE as DWORD != 0
            && (*fmt).wEffects as ::core::ffi::c_int & PFE_TABLE as ::core::ffi::c_int != 0
        {
            strcat(
                props_ptr,
                b"\\intbl\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }

    /* TODO: PFM_BORDER. M$ does not emit any keywords for these properties, and
     * when streaming border keywords in, PFM_BORDER is set, but wBorder field is
     * set very different from the documentation.
     * (Tested with RichEdit 5.50.25.0601) */

    if (*fmt).dwMask & PFM_ALIGNMENT as DWORD != 0 {
        match ((*fmt).wAlignment as ::core::ffi::c_int) as u32 {
            PFA_LEFT => {
                /* Default alignment: not emitted */
            }
            PFA_RIGHT => {
                strcat(
                    props_ptr,
                    b"\\qr\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            PFA_CENTER => {
                strcat(
                    props_ptr,
                    b"\\qc\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            PFA_JUSTIFY => {
                strcat(
                    props_ptr,
                    b"\\qj\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {}
        }
    }

    if (*fmt).dwMask & PFM_LINESPACING as DWORD != 0 {
        /* FIXME: MSDN says that the bLineSpacingRule field is controlled by the
         * PFM_SPACEAFTER flag. Is that true? I don't believe so. */
        match (*fmt).bLineSpacingRule as ::core::ffi::c_int {
            0 => {
                /* Single spacing */
                strcat(
                    props_ptr,
                    b"\\sl-240\\slmult1\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            1 => {
                /* 1.5 spacing */
                strcat(
                    props_ptr,
                    b"\\sl-360\\slmult1\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            2 => {
                /* Double spacing */
                strcat(
                    props_ptr,
                    b"\\sl-480\\slmult1\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            3 => {
                sprintf(
                    props_ptr.add(strlen(props_ptr) as usize),
                    b"\\sl%ld\\slmult0\0" as *const u8 as *const ::core::ffi::c_char,
                    (*fmt).dyLineSpacing,
                );
            }
            4 => {
                sprintf(
                    props_ptr.add(strlen(props_ptr) as usize),
                    b"\\sl-%ld\\slmult0\0" as *const u8 as *const ::core::ffi::c_char,
                    (*fmt).dyLineSpacing,
                );
            }
            5 => {
                sprintf(
                    props_ptr.add(strlen(props_ptr) as usize),
                    b"\\sl-%ld\\slmult1\0" as *const u8 as *const ::core::ffi::c_char,
                    (*fmt).dyLineSpacing * 240 as LONG / 20 as LONG,
                );
            }
            _ => {}
        }
    }

    if (*fmt).dwMask & PFM_DONOTHYPHEN as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_DONOTHYPHEN as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\hyph0\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_KEEP as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_KEEP as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\keep\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_KEEPNEXT as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_KEEPNEXT as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\keepn\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_NOLINENUMBER as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_NOLINENUMBER as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\noline\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_NOWIDOWCONTROL as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_NOWIDOWCONTROL as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\nowidctlpar\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_PAGEBREAKBEFORE as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_PAGEBREAKBEFORE as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\pagebb\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_RTLPARA as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_RTLPARA as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\rtlpar\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if (*fmt).dwMask & PFM_SIDEBYSIDE as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_SIDEBYSIDE as ::core::ffi::c_int != 0
    {
        strcat(
            props_ptr,
            b"\\sbys\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    if !((*editor).bEmulateVersion10() as ::core::ffi::c_int != 0 /* v1.0 - 3.0 */
        && (*fmt).dwMask & PFM_TABLE as DWORD != 0
        && (*fmt).wEffects as ::core::ffi::c_int & PFE_TABLE as ::core::ffi::c_int != 0)
    {
        if (*fmt).dxOffset != 0 {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\li%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*fmt).dxOffset,
            );
        }
        if (*fmt).dxStartIndent != 0 {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\fi%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*fmt).dxStartIndent,
            );
        }
        if (*fmt).dxRightIndent != 0 {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\ri%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*fmt).dxRightIndent,
            );
        }
        if (*fmt).dwMask & PFM_TABSTOPS as DWORD != 0 {
            static mut leader: [*const ::core::ffi::c_char; 6] = [
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                b"\\tldot\0" as *const u8 as *const ::core::ffi::c_char,
                b"\\tlhyph\0" as *const u8 as *const ::core::ffi::c_char,
                b"\\tlul\0" as *const u8 as *const ::core::ffi::c_char,
                b"\\tlth\0" as *const u8 as *const ::core::ffi::c_char,
                b"\\tleq\0" as *const u8 as *const ::core::ffi::c_char,
            ];

            i = 0 as ::core::ffi::c_int;
            while i < (*fmt).cTabCount as ::core::ffi::c_int {
                match ((*fmt).rgxTabs[i as usize] >> 24) & 0xf {
                    1 => {
                        strcat(
                            props_ptr,
                            b"\\tqc\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    2 => {
                        strcat(
                            props_ptr,
                            b"\\tqr\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    3 => {
                        strcat(
                            props_ptr,
                            b"\\tqdec\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    4 => {
                        /* Word bar tab (vertical bar). Handled below */
                    }
                    _ => {}
                }
                if ((*fmt).rgxTabs[i as usize] as ULONG >> 28) <= 5 as ULONG {
                    strcat(
                        props_ptr,
                        leader[((*fmt).rgxTabs[i as usize] as ULONG >> 28) as usize],
                    );
                }
                sprintf(
                    props_ptr.add(strlen(props_ptr) as usize),
                    b"\\tx%ld\0" as *const u8 as *const ::core::ffi::c_char,
                    (*fmt).rgxTabs[i as usize] & 0x00FFFFFF as LONG,
                );
                i += 1;
            }
        }
    }

    if (*fmt).dySpaceAfter != 0 {
        sprintf(
            props_ptr.add(strlen(props_ptr) as usize),
            b"\\sa%ld\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).dySpaceAfter,
        );
    }
    if (*fmt).dySpaceBefore != 0 {
        sprintf(
            props_ptr.add(strlen(props_ptr) as usize),
            b"\\sb%ld\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).dySpaceBefore,
        );
    }
    if (*fmt).sStyle as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        sprintf(
            props_ptr.add(strlen(props_ptr) as usize),
            b"\\s%d\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).sStyle as ::core::ffi::c_int,
        );
    }

    if (*fmt).dwMask & PFM_SHADING as DWORD != 0 {
        static mut style: [*const ::core::ffi::c_char; 16] = [
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdkhoriz\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdkvert\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdkfdiag\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdkbdiag\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdkcross\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdkdcross\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bghoriz\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgvert\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgfdiag\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgbdiag\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgcross\0" as *const u8 as *const ::core::ffi::c_char,
            b"\\bgdcross\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        ];
        if (*fmt).wShadingWeight != 0 {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\shading%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*fmt).wShadingWeight as ::core::ffi::c_int,
            );
        }
        if (*fmt).wShadingStyle as ::core::ffi::c_int & 0xF as ::core::ffi::c_int != 0 {
            strcat(
                props_ptr,
                style[((*fmt).wShadingStyle as ::core::ffi::c_int & 0xF as ::core::ffi::c_int) as usize],
            );
        }
        if ((*fmt).wShadingStyle as ::core::ffi::c_int >> 4) & 0xf as ::core::ffi::c_int != 0 {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\cfpat%d\0" as *const u8 as *const ::core::ffi::c_char,
                ((*fmt).wShadingStyle as ::core::ffi::c_int >> 4) & 0xf as ::core::ffi::c_int,
            );
        }
        if ((*fmt).wShadingStyle as ::core::ffi::c_int >> 8) & 0xf as ::core::ffi::c_int != 0 {
            sprintf(
                props_ptr.add(strlen(props_ptr) as usize),
                b"\\cbpat%d\0" as *const u8 as *const ::core::ffi::c_char,
                ((*fmt).wShadingStyle as ::core::ffi::c_int >> 8) & 0xf as ::core::ffi::c_int,
            );
        }
    }

    if *props_ptr != 0 {
        strcat(
            props_ptr,
            b" \0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    if *props_ptr != 0
        && ME_StreamOutPrint(pStream, props_ptr) == 0
    {
        return FALSE;
    }

    return TRUE;
}

unsafe extern "C" fn ME_StreamOutRTFCharProps(
    mut pStream: *mut ME_OutStream,
    mut fmt: *mut CHARFORMAT2W,
) -> BOOL {
    let mut props: [::core::ffi::c_char; STREAMOUT_BUFFER_SIZE] = [0; STREAMOUT_BUFFER_SIZE];
    let mut i: ::core::ffi::c_uint = 0;
    let mut old_fmt: *mut CHARFORMAT2W = &raw mut (*pStream).cur_fmt;
    static mut effects: [C2RustUnnamed_17; 12] = [
        C2RustUnnamed_17 {
            effect: CFE_ALLCAPS as DWORD,
            on: b"\\caps\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\caps0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_BOLD as DWORD,
            on: b"\\b\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\b0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_DISABLED as DWORD,
            on: b"\\disabled\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\disabled0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_EMBOSS as DWORD,
            on: b"\\embo\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\embo0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_HIDDEN as DWORD,
            on: b"\\v\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\v0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_IMPRINT as DWORD,
            on: b"\\impr\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\impr0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_ITALIC as DWORD,
            on: b"\\i\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\i0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_OUTLINE as DWORD,
            on: b"\\outl\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\outl0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_PROTECTED as DWORD,
            on: b"\\protect\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\protect0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_SHADOW as DWORD,
            on: b"\\shad\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\shad0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_SMALLCAPS as DWORD,
            on: b"\\scaps\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\scaps0\0" as *const u8 as *const ::core::ffi::c_char,
        },
        C2RustUnnamed_17 {
            effect: CFE_STRIKEOUT as DWORD,
            on: b"\\strike\0" as *const u8 as *const ::core::ffi::c_char,
            off: b"\\strike0\0" as *const u8 as *const ::core::ffi::c_char,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_17; 12]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_17>() as usize)
    {
        if ((*old_fmt).dwEffects ^ (*fmt).dwEffects) & effects[i as usize].effect != 0 {
            strcat(
                &raw mut props as *mut ::core::ffi::c_char,
                if (*fmt).dwEffects & effects[i as usize].effect != 0 {
                    effects[i as usize].on
                } else {
                    effects[i as usize].off
                },
            );
        }
        i = i.wrapping_add(1);
    }
    if ((*old_fmt).dwEffects ^ (*fmt).dwEffects) & CFE_AUTOBACKCOLOR as DWORD != 0
        || (*fmt).dwEffects & CFE_AUTOBACKCOLOR as DWORD == 0
            && (*old_fmt).crBackColor != (*fmt).crBackColor
    {
        if (*fmt).dwEffects & CFE_AUTOBACKCOLOR as DWORD != 0 {
            i = 0 as ::core::ffi::c_uint;
        } else {
            find_color_in_colortbl(pStream, (*fmt).crBackColor, &raw mut i);
        }
        sprintf(
            (&raw mut props as *mut ::core::ffi::c_char).offset(
                strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
            ),
            b"\\highlight%u\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
    }
    if ((*old_fmt).dwEffects ^ (*fmt).dwEffects) & CFE_AUTOCOLOR as DWORD != 0
        || (*fmt).dwEffects & CFE_AUTOCOLOR as DWORD == 0
            && (*old_fmt).crTextColor != (*fmt).crTextColor
    {
        if (*fmt).dwEffects & CFE_AUTOCOLOR as DWORD != 0 {
            i = 0 as ::core::ffi::c_uint;
        } else {
            find_color_in_colortbl(pStream, (*fmt).crTextColor, &raw mut i);
        }
        sprintf(
            (&raw mut props as *mut ::core::ffi::c_char).offset(
                strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
            ),
            b"\\cf%u\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
    }

    if (*old_fmt).bAnimation as ::core::ffi::c_int != (*fmt).bAnimation as ::core::ffi::c_int {
        sprintf(
            (&raw mut props as *mut ::core::ffi::c_char).offset(
                strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
            ),
            b"\\animtext%u\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).bAnimation as ::core::ffi::c_int,
        );
    }
    if (*old_fmt).wKerning as ::core::ffi::c_int != (*fmt).wKerning as ::core::ffi::c_int {
        sprintf(
            (&raw mut props as *mut ::core::ffi::c_char).offset(
                strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
            ),
            b"\\kerning%u\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).wKerning as ::core::ffi::c_int,
        );
    }

    if (*old_fmt).lcid != (*fmt).lcid {
        if LOWORD!((*fmt).lcid) as ::core::ffi::c_int == 1024 {
            strcat(
                &raw mut props as *mut ::core::ffi::c_char,
                b"\\noproof\\lang1024\\langnp1024\\langfe1024\\langfenp1024\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\lang%u\0" as *const u8 as *const ::core::ffi::c_char,
                LOWORD!((*fmt).lcid) as ::core::ffi::c_int,
            );
        }
    }

    if (*old_fmt).yOffset != (*fmt).yOffset {
        if (*fmt).yOffset >= 0 as LONG {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\up%ld\0" as *const u8 as *const ::core::ffi::c_char,
                (*fmt).yOffset,
            );
        } else {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\dn%ld\0" as *const u8 as *const ::core::ffi::c_char,
                -(*fmt).yOffset,
            );
        }
    }
    if (*old_fmt).yHeight != (*fmt).yHeight {
        sprintf(
            (&raw mut props as *mut ::core::ffi::c_char).offset(
                strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
            ),
            b"\\fs%ld\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).yHeight / 10 as LONG,
        );
    }
    if (*old_fmt).sSpacing as ::core::ffi::c_int != (*fmt).sSpacing as ::core::ffi::c_int {
        sprintf(
            (&raw mut props as *mut ::core::ffi::c_char).offset(
                strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
            ),
            b"\\expnd%u\\expndtw%u\0" as *const u8 as *const ::core::ffi::c_char,
            (*fmt).sSpacing as ::core::ffi::c_int / 5 as ::core::ffi::c_int,
            (*fmt).sSpacing as ::core::ffi::c_int,
        );
    }
    if ((*old_fmt).dwEffects ^ (*fmt).dwEffects)
        & (CFM_SUBSCRIPT | CFM_SUPERSCRIPT) as DWORD
        != 0
    {
        if (*fmt).dwEffects & CFE_SUBSCRIPT as DWORD != 0 {
            strcat(
                &raw mut props as *mut ::core::ffi::c_char,
                b"\\sub\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if (*fmt).dwEffects & CFE_SUPERSCRIPT as DWORD != 0 {
            strcat(
                &raw mut props as *mut ::core::ffi::c_char,
                b"\\super\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            strcat(
                &raw mut props as *mut ::core::ffi::c_char,
                b"\\nosupersub\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if ((*old_fmt).dwEffects ^ (*fmt).dwEffects) & CFE_UNDERLINE as DWORD != 0
        || (*old_fmt).bUnderlineType as ::core::ffi::c_int
            != (*fmt).bUnderlineType as ::core::ffi::c_int
    {
        let mut type_0: BYTE = (if (*fmt).dwEffects & CFE_UNDERLINE as DWORD != 0 {
            (*fmt).bUnderlineType as ::core::ffi::c_int
        } else {
            CFU_UNDERLINENONE as ::core::ffi::c_int
        }) as BYTE;
        match (type_0 as ::core::ffi::c_int) as u32 {
            CFU_UNDERLINE => {
                strcat(
                    &raw mut props as *mut ::core::ffi::c_char,
                    b"\\ul\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            CFU_UNDERLINEDOTTED => {
                strcat(
                    &raw mut props as *mut ::core::ffi::c_char,
                    b"\\uld\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            CFU_UNDERLINEDOUBLE => {
                strcat(
                    &raw mut props as *mut ::core::ffi::c_char,
                    b"\\uldb\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            CFU_UNDERLINEWORD => {
                strcat(
                    &raw mut props as *mut ::core::ffi::c_char,
                    b"\\ulw\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            CFU_CF1UNDERLINE | CFU_UNDERLINENONE | _ => {
                strcat(
                    &raw mut props as *mut ::core::ffi::c_char,
                    b"\\ulnone\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }

    if wcscmp(
        &raw mut (*old_fmt).szFaceName as *mut WCHAR,
        &raw mut (*fmt).szFaceName as *mut WCHAR,
    ) != 0
        || (*old_fmt).bCharSet as ::core::ffi::c_int != (*fmt).bCharSet as ::core::ffi::c_int
    {
        if find_font_in_fonttbl(pStream, fmt, &raw mut i) != 0 {
            sprintf(
                (&raw mut props as *mut ::core::ffi::c_char).offset(
                    strlen(&raw mut props as *mut ::core::ffi::c_char) as isize,
                ),
                b"\\f%u\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );

            /* In UTF-8 mode, charsets/codepages are not used */
            if (*pStream).nDefaultCodePage != CP_UTF8 as UINT {
                if (*pStream).fonttbl[i as usize].bCharSet as ::core::ffi::c_int
                    == (DEFAULT_CHARSET as i32)
                {
                    (*pStream).nCodePage = (*pStream).nDefaultCodePage;
                } else {
                    (*pStream).nCodePage = RTFCharSetToCodePage(
                        core::ptr::null_mut(),
                        (*pStream).fonttbl[i as usize].bCharSet as ::core::ffi::c_int,
                    ) as UINT;
                }
            }
        }
    }
    if *(&raw mut props as *mut ::core::ffi::c_char) != 0 {
        strcat(
            &raw mut props as *mut ::core::ffi::c_char,
            b" \0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if ME_StreamOutPrint(pStream, &raw mut props as *mut ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }
    *old_fmt = *fmt;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ME_StreamOutRTFText(
    mut pStream: *mut ME_OutStream,
    mut text: *const WCHAR,
    mut nChars: LONG,
) -> BOOL {
    let mut buffer: [::core::ffi::c_char; STREAMOUT_BUFFER_SIZE] = [0; STREAMOUT_BUFFER_SIZE];
    let mut pos: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fit: ::core::ffi::c_int;
    let mut nBytes: ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int;

    if nChars == -(1 as LONG) {
        nChars = lstrlenW(text as LPCWSTR) as LONG;
    }

    while nChars != 0 {
        /* In UTF-8 mode, font charsets are not used. */
        if (*pStream).nDefaultCodePage == CP_UTF8 as UINT {
            /* 6 is the maximum character length in UTF-8 */
            fit = min!(
                nChars,
                (STREAMOUT_BUFFER_SIZE / 6) as LONG,
            ) as ::core::ffi::c_int;
            // Not between a pair of surrogates.
            if fit < nChars && *text.add(fit as usize - 1) & 0xFC00 == 0xD800 {
                fit -= 1;
            }
            nBytes = WideCharToMultiByte(
                CP_UTF8 as UINT,
                0 as DWORD,
                text as LPCWSTR,
                fit,
                ::core::ptr::addr_of_mut!(buffer) as LPSTR,
                STREAMOUT_BUFFER_SIZE as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                ::core::ptr::null_mut::<BOOL>(),
            );
            nChars -= fit as LONG;
            text = text.offset(fit as isize);
            i = 0 as ::core::ffi::c_int;
            while i < nBytes {
                if buffer[i as usize] as ::core::ffi::c_int == '{' as ::core::ffi::c_int
                    || buffer[i as usize] as ::core::ffi::c_int == '}' as ::core::ffi::c_int
                    || buffer[i as usize] as ::core::ffi::c_int == '\\' as ::core::ffi::c_int
                {
                    if ME_StreamOutPrint(
                        pStream,
                        b"%.*s\\\0".as_ptr() as *const ::core::ffi::c_char,
                        i - pos,
                        (::core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char)
                            .offset(pos as isize),
                    ) == 0
                    {
                        return FALSE as BOOL;
                    }
                    pos = i;
                }
                i += 1;
            }
            if pos < nBytes {
                if ME_StreamOutMove(
                    pStream,
                    (::core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char)
                        .offset(pos as isize),
                    nBytes - pos,
                ) == 0
                {
                    return FALSE as BOOL;
                }
            }
            pos = 0 as ::core::ffi::c_int;
        } else if (*text as ::core::ffi::c_int) < 128 as ::core::ffi::c_int {
            if *text as ::core::ffi::c_int == '{' as ::core::ffi::c_int
                || *text as ::core::ffi::c_int == '}' as ::core::ffi::c_int
                || *text as ::core::ffi::c_int == '\\' as ::core::ffi::c_int
            {
                buffer[pos as usize] = '\\' as ::core::ffi::c_char;
                pos += 1;
            }
            buffer[pos as usize] = *text as ::core::ffi::c_char;
            pos += 1;
            text = text.offset(1);
            nChars -= 1;
        } else {
            let mut unknown: BOOL = FALSE as BOOL;
            let mut letter: [::core::ffi::c_char; 3] =
                [0; 3];

            /* FIXME: In the MS docs for WideCharToMultiByte there is a big list of
             * codepages including CP_SYMBOL for which the last parameter must be set
             * to NULL for the function to succeed. But in Wine we need to care only
             * about CP_SYMBOL */
            nBytes = WideCharToMultiByte(
                (*pStream).nCodePage,
                0 as DWORD,
                text as LPCWSTR,
                1 as ::core::ffi::c_int,
                ::core::ptr::addr_of_mut!(letter) as LPSTR,
                3 as ::core::ffi::c_int,
                ::core::ptr::null::<CHAR>(),
                if (*pStream).nCodePage == CP_SYMBOL as UINT {
                    ::core::ptr::null_mut::<BOOL>()
                } else {
                    ::core::ptr::addr_of_mut!(unknown)
                },
            );
            if unknown != 0 {
                pos += sprintf(
                    (::core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char)
                        .offset(pos as isize),
                    b"\\u%d?\0".as_ptr() as *const ::core::ffi::c_char,
                    *text as ::core::ffi::c_short as ::core::ffi::c_int,
                );
            } else if (letter[0] as BYTE as ::core::ffi::c_int) < 128 as ::core::ffi::c_int {
                if letter[0] as ::core::ffi::c_int == '{' as ::core::ffi::c_int
                    || letter[0] as ::core::ffi::c_int == '}' as ::core::ffi::c_int
                    || letter[0] as ::core::ffi::c_int == '\\' as ::core::ffi::c_int
                {
                    buffer[pos as usize] = '\\' as ::core::ffi::c_char;
                    pos += 1;
                }
                buffer[pos as usize] = letter[0];
                pos += 1;
            } else {
                i = 0 as ::core::ffi::c_int;
                while i < nBytes {
                    pos += sprintf(
                        (::core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char)
                            .offset(pos as isize),
                        b"\\'%02x\0".as_ptr() as *const ::core::ffi::c_char,
                        letter[i as usize] as BYTE as ::core::ffi::c_int,
                    );
                    i += 1;
                }
            }
            text = text.offset(1);
            nChars -= 1;
        }
        if pos >= STREAMOUT_BUFFER_SIZE as ::core::ffi::c_int - 11 as ::core::ffi::c_int {
            if ME_StreamOutMove(
                pStream,
                ::core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char,
                pos,
            ) == 0
            {
                return FALSE as BOOL;
            }
            pos = 0 as ::core::ffi::c_int;
        }
    }
    return ME_StreamOutMove(
        pStream,
        ::core::ptr::addr_of_mut!(buffer) as *mut ::core::ffi::c_char,
        pos,
    );
}

unsafe extern "C" fn stream_out_graphics(
    editor: *mut ME_TextEditor,
    stream: *mut ME_OutStream,
    run: *mut ME_Run,
) -> BOOL {
    let mut data: *mut IDataObject = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut fmt: FORMATETC = FORMATETC {
        cfFormat: CF_ENHMETAFILE as CLIPFORMAT,
        ptd: core::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT as DWORD,
        lindex: -(1 as LONG),
        tymed: TYMED_ENHMF as DWORD,
    };
    let mut med: STGMEDIUM = core::mem::zeroed();
    med.tymed = TYMED_NULL as DWORD;
    let mut ret: BOOL = FALSE as BOOL;
    let mut emf_bits: *mut ENHMETAHEADER = core::ptr::null_mut();
    let mut size: UINT = 0;
    let mut goal: SIZE = core::mem::zeroed();
    let mut pic: SIZE = core::mem::zeroed();
    let mut c: ME_Context = core::mem::zeroed();
    let mut hdc: HDC = core::ptr::null_mut();

    hr = IOleObject_QueryInterface(
        (*(*run).reobj).obj.poleobj as *mut IOleObject,
        core::ptr::addr_of!(IID_IDataObject),
        core::ptr::addr_of_mut!(data) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 as HRESULT {
        return FALSE as BOOL;
    }

    hdc = ITextHost_TxGetDC!((*editor).texthost);
    ME_InitContext(core::ptr::addr_of_mut!(c), editor, hdc);
    hr = IDataObject_QueryGetData(data, core::ptr::addr_of_mut!(fmt));

    'done: {
        if hr != S_OK as HRESULT {
            break 'done;
        }

        hr = IDataObject_GetData(
            data,
            core::ptr::addr_of_mut!(fmt),
            core::ptr::addr_of_mut!(med),
        );
        if hr < 0 as HRESULT {
            break 'done;
        }
        if med.tymed != TYMED_ENHMF as DWORD {
            break 'done;
        }

        size = GetEnhMetaFileBits(
            med.__bindgen_anon_1.hEnhMetaFile,
            0 as UINT,
            core::ptr::null_mut(),
        );
        if (size as usize) < core::mem::offset_of!(ENHMETAHEADER, cbPixelFormat) {
            break 'done;
        }

        emf_bits = malloc(size as size_t) as *mut ENHMETAHEADER;
        if emf_bits.is_null() {
            break 'done;
        }

        size = GetEnhMetaFileBits(
            med.__bindgen_anon_1.hEnhMetaFile,
            size,
            emf_bits as LPBYTE,
        );
        if (size as usize) < core::mem::offset_of!(ENHMETAHEADER, cbPixelFormat) {
            break 'done;
        }

        /* size_in_pixels = (frame_size / 100) * szlDevice / szlMillimeters
           pic = size_in_pixels * 2540 / dpi */
        pic.cx = MulDiv(
            ((*emf_bits).rclFrame.right - (*emf_bits).rclFrame.left) as core::ffi::c_int,
            ((*emf_bits).szlDevice.cx * 254 as LONG) as core::ffi::c_int,
            ((*emf_bits).szlMillimeters.cx * c.dpi.cx * 10 as LONG)
                as core::ffi::c_int,
        ) as LONG;
        pic.cy = MulDiv(
            ((*emf_bits).rclFrame.bottom - (*emf_bits).rclFrame.top) as core::ffi::c_int,
            ((*emf_bits).szlDevice.cy * 254 as LONG) as core::ffi::c_int,
            ((*emf_bits).szlMillimeters.cy * c.dpi.cy * 10 as LONG)
                as core::ffi::c_int,
        ) as LONG;

        /* convert goal size to twips */
        goal.cx = MulDiv(
            (*(*run).reobj).obj.sizel.cx as core::ffi::c_int,
            144 as core::ffi::c_int,
            254 as core::ffi::c_int,
        ) as LONG;
        goal.cy = MulDiv(
            (*(*run).reobj).obj.sizel.cy as core::ffi::c_int,
            144 as core::ffi::c_int,
            254 as core::ffi::c_int,
        ) as LONG;

        if ME_StreamOutPrint(
            stream,
            b"{\\*\\shppict{\\pict\\emfblip\\picw%d\\pich%d\\picwgoal%d\\pichgoal%d\n\0".as_ptr()
                as *const core::ffi::c_char,
            pic.cx,
            pic.cy,
            goal.cx,
            goal.cy,
        ) == 0
        {
            break 'done;
        }

        if ME_StreamOutHexData(stream, emf_bits as *mut BYTE, size) == 0 {
            break 'done;
        }

        if ME_StreamOutPrint(
            stream,
            b"}}\n\0".as_ptr() as *const core::ffi::c_char,
        ) == 0
        {
            break 'done;
        }

        ret = TRUE as BOOL;
    }

    // done:
    ME_DestroyContext(core::ptr::addr_of_mut!(c));
    ITextHost_TxReleaseDC!((*editor).texthost, hdc);
    free(emf_bits as *mut core::ffi::c_void);
    ReleaseStgMedium(core::ptr::addr_of_mut!(med));
    IDataObject_Release(data);
    return ret;
}

unsafe extern "C" fn ME_StreamOutRTF(
    editor: *mut ME_TextEditor,
    pStream: *mut ME_OutStream,
    start: *const ME_Cursor,
    mut nChars: i32,
    dwFormat: i32,
) -> BOOL {
    let mut cursor: ME_Cursor = *start;
    let mut prev_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut endCur: ME_Cursor = cursor;

    ME_MoveCursorChars(editor, core::ptr::addr_of_mut!(endCur), nChars, (TRUE) as BOOL);

    if ME_StreamOutRTFHeader(pStream, dwFormat) == 0 {
        return (FALSE) as BOOL;
    }

    if stream_out_font_and_colour_tbls(pStream, cursor.run, endCur.run) == 0 {
        return (FALSE) as BOOL;
    }

    /* TODO: stylesheet table */

    if ME_StreamOutPrint(pStream, b"{\\*\\generator Wine Riched20 2.0;}\r\n\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
        return (FALSE) as BOOL;
    }

    /* TODO: information group */

    /* TODO: document formatting properties */

    /* FIXME: We have only one document section */

    /* TODO: section formatting properties */

    loop {
        if cursor.para != prev_para {
            prev_para = cursor.para;
            if stream_out_para_props(editor, pStream, cursor.para) == 0 {
                return (FALSE) as BOOL;
            }
        }

        if cursor.run == endCur.run && endCur.nOffset == 0 {
            break;
        }

        /* TODO: emit embedded objects */
        TRACE!("flags %xh\n", (*cursor.run).nFlags);

        if !((*cursor.para).nFlags & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int) != 0) {
            if (*cursor.run).nFlags & (MERF_GRAPHICS as i32) != 0 {
                if stream_out_graphics(editor, pStream, cursor.run) == 0 {
                    return (FALSE) as BOOL;
                }
            } else if (*cursor.run).nFlags & (MERF_TAB as i32) != 0 {
                if (*editor).bEmulateVersion10() != 0 /* v1.0 - 3.0 */
                    && para_in_table(cursor.para) != 0
                {
                    if ME_StreamOutPrint(pStream, b"\\cell \0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                        return (FALSE) as BOOL;
                    }
                } else {
                    if ME_StreamOutPrint(pStream, b"\\tab \0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                        return FALSE;
                    }
                }
            } else if (*cursor.run).nFlags & (MERF_ENDCELL as i32) != 0 {
                if (*pStream).nNestingLevel > 1 {
                    if ME_StreamOutPrint(pStream, b"\\nestcell \0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                        return FALSE;
                    }
                } else {
                    if ME_StreamOutPrint(pStream, b"\\cell \0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                        return FALSE;
                    }
                }
                nChars -= 1;
            } else if (*cursor.run).nFlags & (MERF_ENDPARA as i32) != 0 {
                if ME_StreamOutRTFCharProps(pStream, core::ptr::addr_of_mut!((*(*cursor.run).style).fmt)) == 0 {
                    return FALSE;
                }

                if para_in_table(cursor.para) != 0
                    && !((*cursor.para).nFlags & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int | MEPF_CELL as ::core::ffi::c_int) != 0)
                {
                    if ME_StreamOutPrint(pStream, b"\\row\r\n\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                        return FALSE;
                    }
                } else {
                    if ME_StreamOutPrint(pStream, b"\\par\r\n\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                        return FALSE;
                    }
                }
                /* Skip as many characters as required by current line break */
                nChars = max!(0, nChars - (*cursor.run).len);
            } else if (*cursor.run).nFlags & (MERF_ENDROW as i32) != 0 {
                if ME_StreamOutPrint(pStream, b"\\line\r\n\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                    return FALSE;
                }
                nChars -= 1;
            } else {
                let mut nEnd: i32;

                /* style debug trace */
                TRACE!("style %p\n", (*cursor.run).style);

                if ME_StreamOutRTFCharProps(pStream, core::ptr::addr_of_mut!((*(*cursor.run).style).fmt)) == 0 {
                    return FALSE;
                }

                nEnd = if cursor.run == endCur.run {
                    endCur.nOffset
                } else {
                    (*cursor.run).len
                };
                if ME_StreamOutRTFText(
                    pStream,
                    get_text(cursor.run, cursor.nOffset),
                    nEnd - cursor.nOffset,
                ) == 0
                {
                    return FALSE;
                }
                cursor.nOffset = 0;
            }
        }

        if !(cursor.run != endCur.run && cursor_next_run(core::ptr::addr_of_mut!(cursor), (TRUE) as BOOL) != 0) {
            break;
        }
    }

    if ME_StreamOutMove(pStream, b"}\0\0".as_ptr() as *const ::core::ffi::c_char, 2) == 0 {
        return FALSE;
    }
    return TRUE;
}

unsafe extern "C" fn ME_StreamOutText(editor: *mut ME_TextEditor, pStream: *mut ME_OutStream, start: *const ME_Cursor, mut nChars: ::core::ffi::c_int, dwFormat: DWORD) -> BOOL {
    let mut cursor: ME_Cursor = *start;
    let mut nLen: ::core::ffi::c_int = 0;
    let mut nCodePage: UINT = CP_ACP;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut nBufLen: ::core::ffi::c_int = 0;
    let mut success: BOOL = (TRUE as i32);

    if cursor.run.is_null() {
        return (FALSE) as BOOL;
    }

    if (dwFormat & SF_USECODEPAGE) != 0 {
        nCodePage = HIWORD!(dwFormat) as UINT;
    }

    /* TODO: Handle SF_TEXTIZED */

    while success != 0 && nChars != 0 && !cursor.run.is_null() {
        nLen = min!(nChars, (*cursor.run).len - cursor.nOffset);

        if (*editor).bEmulateVersion10() == 0 && ((*cursor.run).nFlags & (MERF_ENDPARA as i32)) != 0 {
            /* richedit 2.0 - all line breaks are \r\n */
            if (dwFormat & SF_UNICODE) != 0 {
                success = ME_StreamOutMove(
                    pStream,
                    RUSTCONV_WSTR_80E09B2F645F.as_ptr() as *const ::core::ffi::c_char,
                    (2 as ::core::ffi::c_int)
                        * (::core::mem::size_of::<WCHAR>() as ::core::ffi::c_int),
                );
            } else {
                success = ME_StreamOutMove(
                    pStream,
                    b"\r\n\0".as_ptr() as *const ::core::ffi::c_char,
                    2 as ::core::ffi::c_int,
                );
            }
        } else {
            if (dwFormat & SF_UNICODE) != 0 {
                success = ME_StreamOutMove(
                    pStream,
                    get_text(cursor.run, cursor.nOffset) as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<WCHAR>() as ::core::ffi::c_int) * nLen,
                );
            } else {
                let mut nSize: ::core::ffi::c_int = 0;

                // The paragraph's text in one go: a run can end inside a pair of surrogates. The C takes each run.
                let text = get_text(cursor.run, cursor.nOffset);
                loop {
                    let next = run_next(cursor.run);
                    if nLen >= nChars
                        || next.is_null()
                        || ((*editor).bEmulateVersion10() == 0
                            && ((*next).nFlags & (MERF_ENDPARA as i32)) != 0)
                    {
                        break;
                    }
                    cursor.run = next;
                    nLen = min!(nChars, nLen + (*next).len);
                }

                nSize = WideCharToMultiByte(
                    nCodePage,
                    0,
                    text as LPCWSTR,
                    nLen,
                    ::core::ptr::null_mut(),
                    0,
                    ::core::ptr::null(),
                    ::core::ptr::null_mut(),
                );
                if nSize > nBufLen {
                    buffer = realloc(buffer as *mut ::core::ffi::c_void, nSize as usize)
                        as *mut ::core::ffi::c_char;
                    if buffer.is_null() {
                        (*(*pStream).stream).dwError = ERROR_NOT_ENOUGH_MEMORY;
                        return (FALSE) as BOOL;
                    }
                    nBufLen = nSize;
                }
                WideCharToMultiByte(
                    nCodePage,
                    0,
                    text as LPCWSTR,
                    nLen,
                    buffer as LPSTR,
                    nSize,
                    ::core::ptr::null(),
                    ::core::ptr::null_mut(),
                );
                success = ME_StreamOutMove(pStream, buffer, nSize);
            }
        }

        nChars -= nLen;
        cursor.nOffset = 0;
        cursor.run = run_next_all_paras(cursor.run);
    }

    free(buffer as *mut ::core::ffi::c_void);
    return success;
}
#[no_mangle]
pub unsafe extern "C" fn ME_StreamOutRange(
    mut editor: *mut ME_TextEditor,
    mut dwFormat: DWORD,
    mut start: *const ME_Cursor,
    mut nChars: ::core::ffi::c_int,
    mut stream: *mut EDITSTREAM,
) -> LRESULT {
    let mut pStream: *mut ME_OutStream = ME_StreamOutInit(editor, stream);

    if dwFormat & SF_RTF as DWORD != 0 {
        ME_StreamOutRTF(
            editor,
            pStream,
            start,
            nChars,
            dwFormat as ::core::ffi::c_int,
        );
    } else if dwFormat & SF_TEXT as DWORD != 0
        || dwFormat & SF_TEXTIZED as DWORD != 0
    {
        ME_StreamOutText(editor, pStream, start, nChars, dwFormat);
    }
    if (*(*pStream).stream).dwError == 0 {
        ME_StreamOutFlush(pStream);
    }
    return ME_StreamOutFree(pStream) as LRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn ME_StreamOut(editor: *mut ME_TextEditor, dwFormat: DWORD, stream: *mut EDITSTREAM) -> LRESULT {
    let mut start: ME_Cursor = ME_Cursor {
        para: ::core::ptr::null_mut::<ME_Paragraph>(),
        run: ::core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    let mut nChars: ::core::ffi::c_int = 0;
    if dwFormat & SFF_SELECTION as DWORD != 0 {
        let mut nStart: LONG = 0;
        let mut nTo: LONG = 0;
        start = *(*editor).pCursors.offset(
            ME_GetSelectionOfs(
                editor,
                ::core::ptr::addr_of_mut!(nStart),
                ::core::ptr::addr_of_mut!(nTo),
            ) as isize,
        );
        nChars = (nTo - nStart) as ::core::ffi::c_int;
    } else {
        ME_SetCursorToStart(editor, ::core::ptr::addr_of_mut!(start));
        nChars = ME_GetTextLength(editor);
        /* Generate an end-of-paragraph at the end of SCF_ALL RTF output */
        if dwFormat & SF_RTF as DWORD != 0 {
            nChars += 1;
        }
    }
    return ME_StreamOutRange(
        editor,
        dwFormat,
        ::core::ptr::addr_of_mut!(start),
        nChars,
        stream,
    );
}
