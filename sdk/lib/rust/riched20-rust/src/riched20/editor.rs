// editor.c:4511 `#define MAX_PREFIX_LEN 9` (local to the prefix-matching function).
const MAX_PREFIX_LEN: usize = 9;
use crate::riched20::reader::BeginFile;
use crate::riched20::style::ME_AddRefStyle;
use crate::riched20::style::ME_ApplyStyle;
use crate::riched20::caret::ME_ArrowKey;
use crate::riched20::style::ME_CharFormatFromLogFont;
use crate::riched20::run::ME_CheckCharOffsets;
use crate::riched20::style::ME_ClearTempStyle;
use crate::riched20::undo::ME_CommitCoalescingUndo;
use crate::riched20::undo::ME_CommitUndo;
use crate::riched20::undo::ME_ContinueCoalescingTransaction;
use crate::riched20::caret::ME_DeleteSelection;
use crate::riched20::caret::ME_DeleteTextAtCursor;
use crate::riched20::list::ME_DestroyDisplayItem;
use crate::riched20::style::ME_DestroyStyle;
use crate::riched20::style::ME_DumpStyleToBuf;
use crate::riched20::undo::ME_EmptyUndoStack;
use crate::riched20::string::ME_EndToUnicode;
use crate::riched20::run::ME_GetCharFormat;
use crate::riched20::caret::ME_GetCursorOfs;
use crate::riched20::clipboard::ME_GetDataObject;
use crate::riched20::run::ME_GetDefaultCharFormat;
use crate::riched20::caret::ME_GetSelection;
use crate::riched20::run::ME_GetSelectionCharFormat;
use crate::riched20::caret::ME_GetSelectionInsertStyle;
use crate::riched20::caret::ME_GetSelectionOfs;
use crate::riched20::caret::ME_GetTextLength;
use crate::riched20::caret::ME_GetTextLengthEx;
use crate::riched20::table::ME_InitTableDef;
use crate::riched20::caret::ME_InsertEndRowFromCursor;
use crate::riched20::caret::ME_InsertTextFromCursor;
use crate::riched20::caret::ME_InternalDeleteText;
use crate::riched20::paint::ME_InvalidateSelection;
use crate::riched20::caret::ME_IsSelection;
use crate::riched20::caret::ME_LButtonDown;
use crate::riched20::list::ME_MakeDI;
use crate::riched20::para::ME_MakeFirstParagraph;
use crate::riched20::table::ME_MakeTableDef;
use crate::riched20::caret::ME_MouseMove;
use crate::riched20::caret::ME_MoveCursorChars;
use crate::riched20::caret::ME_MoveCursorWords;
use crate::riched20::run::ME_PointFromChar;
use crate::riched20::undo::ME_Redo;
use crate::riched20::style::ME_ReleaseStyle;
use crate::riched20::paint::ME_Repaint;
use crate::riched20::paint::ME_RewrapRepaint;
use crate::riched20::style::ME_SaveTempStyle;
use crate::riched20::paint::ME_ScrollDown;
use crate::riched20::paint::ME_ScrollLeft;
use crate::riched20::paint::ME_ScrollRight;
use crate::riched20::paint::ME_ScrollUp;
use crate::riched20::wrap::ME_SendRequestResize;
use crate::riched20::caret::ME_SendSelChange;
use crate::riched20::run::ME_SetCharFormat;
use crate::riched20::caret::ME_SetCursorToStart;
use crate::riched20::style::ME_SetDefaultCharFormat;
use crate::riched20::run::ME_SetSelectionCharFormat;
use crate::riched20::paint::ME_SetZoom;
use crate::riched20::writer::ME_StreamOut;
use crate::riched20::string::ME_ToUnicode;
use crate::riched20::undo::ME_Undo;
use crate::riched20::paint::ME_UpdateRepaint;
use crate::riched20::paint::ME_UpdateScrollBar;
use crate::riched20::wrap::ME_WrapMarkedParagraphs;
use crate::riched20::reader::RTFCharToHex;
use crate::riched20::reader::RTFCheckCM;
use crate::riched20::reader::RTFCheckCMM;
use crate::riched20::reader::RTFCheckMM;
use crate::riched20::reader::RTFDestroy;
use crate::riched20::reader::RTFFlushOutputBuffer;
use crate::riched20::reader::RTFGetColor;
use crate::riched20::reader::RTFGetFont;
use crate::riched20::reader::RTFGetToken;
use crate::riched20::reader::RTFInit;
use crate::riched20::reader::RTFRead;
use crate::riched20::reader::RTFReadGroup;
use crate::riched20::reader::RTFRouteToken;
use crate::riched20::reader::RTFSetDestinationCallback;
use crate::riched20::reader::RTFSetEditStream;
use crate::riched20::reader::RTFSetReadHook;
use crate::riched20::reader::RTFSkipGroup;
use crate::riched20::reader::WriterInit;
use crate::riched20::table::cell_first_para;
use crate::riched20::table::cell_next;
use crate::riched20::table::cell_prev;
use crate::riched20::style::cf2w_to_cfany;
use crate::riched20::style::cfany_to_cf2w;
use crate::riched20::caret::create_caret;
use crate::riched20::run::cursor_from_char_ofs;
use crate::riched20::caret::cursor_from_coords;
use crate::riched20::run::cursor_next_run;
use crate::riched20::undo::editor_enable_undo;
use crate::riched20::paint::editor_ensure_visible;
use crate::riched20::para::editor_get_selection_para_fmt;
use crate::riched20::caret::editor_insert_oleobj;
use crate::riched20::para::editor_mark_rewrap_all;
use crate::riched20::para::editor_set_default_para_fmt;
use crate::riched20::para::editor_set_selection_para_fmt;
use crate::riched20::caret::hide_caret;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_destroy;
use crate::riched20::para::para_end_run;
use crate::riched20::para::para_first_row;
use crate::riched20::para::para_first_run;
use crate::riched20::para::para_in_table;
use crate::riched20::para::para_mark_rewrap;
use crate::riched20::para::para_next;
use crate::riched20::para::para_prev;
use crate::riched20::row::row_end_cursor;
use crate::riched20::row::row_first_cursor;
use crate::riched20::row::row_from_cursor;
use crate::riched20::row::row_from_row_number;
use crate::riched20::row::row_next;
use crate::riched20::row::row_next_run;
use crate::riched20::row::row_number_from_char_ofs;
use crate::riched20::run::run_next;
use crate::riched20::run::run_next_all_paras;
use crate::riched20::run::run_prev;
use crate::riched20::run::run_prev_all_paras;
use crate::riched20::paint::scroll_abs;
use crate::riched20::paint::scroll_h_abs;
use crate::riched20::paint::scroll_v_abs;
use crate::riched20::caret::set_selection_cursors;
use crate::riched20::style::style_get_insert_style;
use crate::riched20::table::table_append_row;
use crate::riched20::table::table_handle_tab;
use crate::riched20::table::table_insert_cell;
use crate::riched20::table::table_insert_row_end;
use crate::riched20::table::table_insert_row_start;
use crate::riched20::table::table_insert_row_start_at_para;
use crate::riched20::table::table_move_from_row_start;
use crate::riched20::table::table_row_first_cell;
use crate::riched20::caret::update_caret;
use crate::riched20::wrap::wrap_marked_paras_dc;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_22E264406D75: [u16; 6] = [0x006Eu16, 0x006E, 0x0074, 0x0070, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_253B99552237: [u16; 10] = [0x0070u16, 0x0072, 0x006F, 0x0073, 0x0070, 0x0065, 0x0072, 0x006F, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_43C66C260828: [u16; 2] = [0x000Du16, 0x0000];
pub static RUSTCONV_WSTR_4BD21FA34396: [u16; 6] = [0x0077u16, 0x0061, 0x0069, 0x0073, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_5DBCC383DEC2: [u16; 8] = [0x006Du16, 0x0061, 0x0069, 0x006C, 0x0074, 0x006F, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_68BF066739EC: [u16; 8] = [0x0074u16, 0x0065, 0x006C, 0x006E, 0x0065, 0x0074, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_741E19193FC8: [u16; 7] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_7D4A561C03BE: [u16; 6] = [0x006Eu16, 0x0065, 0x0077, 0x0073, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_914188520D5C: [u16; 5] = [0x0077u16, 0x0077, 0x0077, 0x002E, 0x0000];
pub static RUSTCONV_WSTR_B912FB191F21: [u16; 5] = [0x0066u16, 0x0074, 0x0070, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_BC460036F2EF: [u16; 8] = [0x0067u16, 0x006F, 0x0070, 0x0068, 0x0065, 0x0072, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_DE091877802D: [u16; 6] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x003A, 0x0000];
pub static RUSTCONV_WSTR_F4399664C791: [u16; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_DBD042E87F49: [u16; 17] = [
    0x0052u16, 0x0069, 0x0063, 0x0068, 0x0020, 0x0054, 0x0065, 0x0078, 0x0074, 0x0020,
    0x0046, 0x006F, 0x0072, 0x006D, 0x0061, 0x0074, 0x0000,
];

#[no_mangle]
pub static mut dll_instance: HINSTANCE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

#[no_mangle]
pub static mut me_debug: BOOL = (FALSE as i32);

static mut paste_formats: [paste_format; 4] =
    [
        paste_format {
            fmt: tagFORMATETC {
                cfFormat: -(1 as ::core::ffi::c_int) as CLIPFORMAT,
                ptd: ::core::ptr::null::<DVTARGETDEVICE>() as *mut DVTARGETDEVICE,
                dwAspect: DVASPECT_CONTENT as ::core::ffi::c_int as DWORD,
                lindex: -(1 as ::core::ffi::c_int) as LONG,
                tymed: TYMED_HGLOBAL as ::core::ffi::c_int as DWORD,
            },
            paste: Some(
                paste_rtf
                    as unsafe extern "C" fn(
                        *mut ME_TextEditor,
                        *mut FORMATETC,
                        *mut STGMEDIUM,
                    ) -> HRESULT,
            ),
            name: RUSTCONV_C2R_WSTR_DBD042E87F49.as_ptr() as *const WCHAR,
        },
        paste_format {
            fmt: tagFORMATETC {
                cfFormat: CF_UNICODETEXT as CLIPFORMAT,
                ptd: ::core::ptr::null::<DVTARGETDEVICE>() as *mut DVTARGETDEVICE,
                dwAspect: DVASPECT_CONTENT as ::core::ffi::c_int as DWORD,
                lindex: -(1 as ::core::ffi::c_int) as LONG,
                tymed: TYMED_HGLOBAL as ::core::ffi::c_int as DWORD,
            },
            paste: Some(
                paste_text
                    as unsafe extern "C" fn(
                        *mut ME_TextEditor,
                        *mut FORMATETC,
                        *mut STGMEDIUM,
                    ) -> HRESULT,
            ),
            name: ::core::ptr::null::<WCHAR>(),
        },
        paste_format {
            fmt: tagFORMATETC {
                cfFormat: CF_ENHMETAFILE as CLIPFORMAT,
                ptd: ::core::ptr::null::<DVTARGETDEVICE>() as *mut DVTARGETDEVICE,
                dwAspect: DVASPECT_CONTENT as ::core::ffi::c_int as DWORD,
                lindex: -(1 as ::core::ffi::c_int) as LONG,
                tymed: TYMED_ENHMF as ::core::ffi::c_int as DWORD,
            },
            paste: Some(
                paste_emf
                    as unsafe extern "C" fn(
                        *mut ME_TextEditor,
                        *mut FORMATETC,
                        *mut STGMEDIUM,
                    ) -> HRESULT,
            ),
            name: ::core::ptr::null::<WCHAR>(),
        },
        paste_format {
            fmt: tagFORMATETC {
                cfFormat: 0 as CLIPFORMAT,
                ptd: ::core::ptr::null::<DVTARGETDEVICE>() as *mut DVTARGETDEVICE,
                dwAspect: 0,
                lindex: 0,
                tymed: 0,
            },
            paste: None,
            name: ::core::ptr::null::<WCHAR>(),
        },
    ];

pub const STACK_SIZE_DEFAULT: i32 = 100;

pub const STACK_SIZE_MAX: i32 = 1000;

pub const TEXT_LIMIT_DEFAULT: i32 = 32767;

// static BOOL ME_UpdateLinkAttribute(ME_TextEditor *editor, ME_Cursor *start, int nChars);
// (forward prototype only; the definition is emitted with its function)

#[repr(C)]
pub struct ME_RTFStringStreamStruct {
    pub string: *mut i8,
    pub pos: i32,
    pub length: i32,
}

pub type ME_GlobalDestStruct = tagME_GlobalDestStruct;

pub const DVASPECT_CONTENT: u32 = 1;

#[repr(C)]
pub struct paste_format {
    pub fmt: FORMATETC,
    pub paste: Option<unsafe extern "C" fn(*mut ME_TextEditor, *mut FORMATETC, *mut STGMEDIUM) -> HRESULT>,
    pub name: *const u16,
}

// Stray token `n 0;` at end of the C preamble is not a valid declaration; skipped.
unsafe extern "C" fn ME_MakeText() -> *mut ME_TextBuffer {
    let mut buf: *mut ME_TextBuffer =
        malloc(::core::mem::size_of::<ME_TextBuffer>() as size_t) as *mut ME_TextBuffer;
    let mut p1: *mut ME_DisplayItem = ME_MakeDI(diTextStart);
    let mut p2: *mut ME_DisplayItem = ME_MakeDI(diTextEnd);
    (*p1).prev = ::core::ptr::null_mut::<tagME_DisplayItem>();
    (*p1).next = p2 as *mut tagME_DisplayItem;
    (*p2).prev = p1 as *mut tagME_DisplayItem;
    (*p2).next = ::core::ptr::null_mut::<tagME_DisplayItem>();
    (*p1).member.para.next_para = p2 as *mut tagME_DisplayItem;
    (*p2).member.para.prev_para = p1 as *mut tagME_DisplayItem;
    (*p2).member.para.nCharOfs = 0 as ::core::ffi::c_int;
    (*buf).pFirst = p1;
    (*buf).pLast = p2;
    (*buf).pCharStyle = ::core::ptr::null_mut::<ME_Style>();
    return buf;
}
#[no_mangle]
pub unsafe extern "C" fn editor_first_para(editor: *mut ME_TextEditor) -> *mut ME_Paragraph {
    return para_next(core::ptr::addr_of_mut!((*(*(*editor).pBuffer).pFirst).member.para));
}
#[no_mangle]
pub unsafe extern "C" fn editor_end_para(editor: *mut ME_TextEditor) -> *mut ME_Paragraph {
    return core::ptr::addr_of_mut!((*(*(*editor).pBuffer).pLast).member.para);
}

unsafe extern "C" fn editor_beep(editor: *mut ME_TextEditor, type_: UINT) -> BOOL {
    return (((*editor).props & TXTBIT_ALLOWBEEP as DWORD) != 0
        && MessageBeep(type_) != 0) as BOOL;
}

unsafe extern "C" fn ME_StreamInText(
    mut editor: *mut ME_TextEditor,
    mut dwFormat: DWORD,
    mut stream: *mut ME_InStream,
    mut style: *mut ME_Style,
) -> LRESULT {
    let mut pText: *mut WCHAR = core::ptr::null_mut();
    let mut total_bytes_read: LRESULT = 0;
    let mut is_read: BOOL = (FALSE as i32);
    let mut cp: DWORD = CP_ACP;
    let mut copy: DWORD = 0;
    // Carriage returns at the end of a block wait for the next one: a line feed there belongs to
    // the same line break. The C makes two of it.
    const BREAK: [WCHAR; 3] = [0x0D, 0x0D, 0x0A];
    let mut returns: usize = 0;
    let mut conv_buf: [::core::ffi::c_char; (4 + STREAMIN_BUFFER_SIZE) as _] =
        [0; (4 + STREAMIN_BUFFER_SIZE) as _];
    static bom_utf8: [::core::ffi::c_char; 3] = [
        0xEFu8 as ::core::ffi::c_char,
        0xBBu8 as ::core::ffi::c_char,
        0xBFu8 as ::core::ffi::c_char,
    ];

    TRACE!("%08lx %p\n", dwFormat, stream);

    loop {
        let mut nWideChars: LONG = 0;
        let mut wszText: [WCHAR; (STREAMIN_BUFFER_SIZE + 1) as _] =
            [0; (STREAMIN_BUFFER_SIZE + 1) as _];

        if (*stream).dwSize == 0 {
            ME_StreamInFill(stream);
            if (*(*stream).editstream).dwError != 0 {
                break;
            }
            if (*stream).dwSize == 0 {
                break;
            }
            total_bytes_read += (*stream).dwSize as LRESULT;
        }

        if (dwFormat & SF_UNICODE) == 0 {
            let mut buf: *mut ::core::ffi::c_char =
                core::ptr::addr_of_mut!((*stream).buffer) as *mut ::core::ffi::c_char;
            let mut size: DWORD = (*stream).dwSize;
            let mut end: DWORD = 0;

            if is_read == 0 {
                is_read = (TRUE as i32);
                if (*stream).dwSize >= 3
                    && memcmp(
                        core::ptr::addr_of_mut!((*stream).buffer) as *const ::core::ffi::c_void,
                        core::ptr::addr_of!(bom_utf8) as *const ::core::ffi::c_void,
                        3 as usize,
                    ) == 0
                {
                    cp = CP_UTF8;
                    buf = buf.offset(3 as isize);
                    size = size.wrapping_sub(3);
                }
            }

            if cp == CP_UTF8 {
                if copy != 0 {
                    memcpy(
                        (core::ptr::addr_of_mut!(conv_buf) as *mut ::core::ffi::c_char)
                            .offset(copy as isize) as *mut ::core::ffi::c_void,
                        buf as *const ::core::ffi::c_void,
                        size as usize,
                    );
                    buf = core::ptr::addr_of_mut!(conv_buf) as *mut ::core::ffi::c_char;
                    size = size.wrapping_add(copy);
                    copy = 0; // the C keeps it, and puts old bytes before every later block
                }
                end = size;
                while end > 0 && (*buf.add(end as usize - 1) as u8) & 0xC0 == 0x80 {
                    end -= 1;
                    total_bytes_read -= 1; /* strange, but seems to match windows */
                }
                if end > 0 {
                    let lead = *buf.add(end as usize - 1) as u8;
                    let need: DWORD = match lead {
                        0xC0..=0xDF => 1,
                        0xE0..=0xEF => 2,
                        0xF0..=0xF7 => 3,
                        _ => 0,
                    };
                    if size - end >= need {
                        /* we have enough bytes for this sequence */
                        end = size;
                    } else {
                        /* need more bytes, so don't transcode this sequence */
                        end -= 1;
                    }
                }
                // Only the start of one character waits for the next block: at most 3 bytes.
                if size - end > 3 {
                    end = size;
                }
            } else {
                end = size;
            }

            nWideChars = MultiByteToWideChar(
                cp as UINT,
                0,
                buf as LPCSTR,
                end as ::core::ffi::c_int,
                core::ptr::addr_of_mut!(wszText) as LPWSTR,
                (STREAMIN_BUFFER_SIZE as i32),
            ) as LONG;
            pText = core::ptr::addr_of_mut!(wszText) as *mut WCHAR;

            if cp == CP_UTF8 {
                if end != size {
                    memmove(
                        core::ptr::addr_of_mut!(conv_buf) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        buf.offset(end as isize) as *const ::core::ffi::c_void,
                        size.wrapping_sub(end) as usize,
                    );
                    copy = size.wrapping_sub(end);
                }
            }
        } else {
            nWideChars = ((*stream).dwSize >> 1) as LONG;
            pText = core::ptr::addr_of_mut!((*stream).buffer) as *mut ::core::ffi::c_char
                as *mut WCHAR;
        }

        if returns > 0 && nWideChars > 0 {
            let feed = (*pText == 0x0A) as usize;
            ME_InsertTextFromCursor(
                editor,
                0,
                BREAK[2 - returns..].as_ptr(),
                (returns + feed) as i32,
                style,
            );
            pText = pText.add(feed);
            nWideChars -= feed as LONG;
            returns = 0;
        }
        while returns < 2 && nWideChars > 0 && *pText.add(nWideChars as usize - 1) == 0x0D {
            nWideChars -= 1;
            returns += 1;
        }
        ME_InsertTextFromCursor(
            editor,
            0,
            pText,
            nWideChars,
            style,
        );
        if (*stream).dwSize == 0 {
            break;
        }
        (*stream).dwSize = 0;
        if (1) == 0 {
            break;
        }
    }
    if returns > 0 {
        ME_InsertTextFromCursor(editor, 0, BREAK.as_ptr(), returns as i32, style);
    }
    return total_bytes_read;
}

unsafe extern "C" fn ME_ApplyBorderProperties(
    mut info: *mut RTF_Info,
    mut borderRect: *mut ME_BorderRect,
    mut borderDef: *mut RTFBorder,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut colorNum: ::core::ffi::c_int = 0;
    let mut pBorders: [*mut ME_Border; 4] = [
        &raw mut (*borderRect).top,
        &raw mut (*borderRect).left,
        &raw mut (*borderRect).bottom,
        &raw mut (*borderRect).right,
    ];
    i = 0;
    while i < 4 {
        let mut colorDef: *mut RTFColor = (*info).colorList;
        (*pBorders[i as usize]).width = (*borderDef.offset(i as isize)).width;
        colorNum = (*borderDef.offset(i as isize)).color;
        while !colorDef.is_null() && (*colorDef).rtfCNum != colorNum {
            colorDef = (*colorDef).rtfNextColor;
        }
        if !colorDef.is_null() {
            (*pBorders[i as usize]).colorRef = RGB!(
                (if (*colorDef).rtfCRed >= 0 {
                    (*colorDef).rtfCRed
                } else {
                    0
                }) as BYTE,
                (if (*colorDef).rtfCGreen >= 0 {
                    (*colorDef).rtfCGreen
                } else {
                    0
                }) as BYTE,
                (if (*colorDef).rtfCBlue >= 0 {
                    (*colorDef).rtfCBlue
                } else {
                    0
                }) as BYTE,
            );
        } else {
            (*pBorders[i as usize]).colorRef = RGB!(
                0 as BYTE,
                0 as BYTE,
                0 as BYTE,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_RTFCharAttrHook(info: *mut RTF_Info) {
    let mut fmt: CHARFORMAT2W = core::mem::zeroed();
    fmt.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;
    fmt.dwMask = 0 as DWORD;
    fmt.dwEffects = 0 as DWORD;

    match ((*info).rtfMinor) as u32 {
        rtfPlain => {
            /* FIXME add more flags once they're implemented */
            fmt.dwMask = (CFM_BOLD | CFM_ITALIC | CFM_UNDERLINE | CFM_UNDERLINETYPE | CFM_STRIKEOUT
                | CFM_COLOR | CFM_BACKCOLOR | CFM_SIZE | CFM_WEIGHT) as DWORD;
            fmt.dwEffects = (CFE_AUTOCOLOR | CFE_AUTOBACKCOLOR) as DWORD;
            fmt.yHeight = (12 * 20) as LONG; /* 12pt */
            fmt.wWeight = FW_NORMAL as WORD;
            fmt.bUnderlineType = CFU_UNDERLINE as BYTE;
        }
        rtfBold => {
            fmt.dwMask = (CFM_BOLD | CFM_WEIGHT) as DWORD;
            fmt.dwEffects = (if (*info).rtfParam != 0 {
                CFE_BOLD
            } else {
                0
            }) as DWORD;
            fmt.wWeight = (if (*info).rtfParam != 0 {
                FW_BOLD
            } else {
                FW_NORMAL
            }) as WORD;
        }
        rtfItalic => {
            fmt.dwMask = CFM_ITALIC as DWORD;
            fmt.dwEffects = if (*info).rtfParam != 0 {
                fmt.dwMask
            } else {
                0 as DWORD
            };
        }
        rtfUnderline => {
            fmt.dwMask = (CFM_UNDERLINETYPE | CFM_UNDERLINE) as DWORD;
            fmt.bUnderlineType = CFU_UNDERLINE as BYTE;
            fmt.dwEffects = (if (*info).rtfParam != 0 {
                CFE_UNDERLINE
            } else {
                0
            }) as DWORD;
        }
        rtfDotUnderline => {
            fmt.dwMask = (CFM_UNDERLINETYPE | CFM_UNDERLINE) as DWORD;
            fmt.bUnderlineType = CFU_UNDERLINEDOTTED as BYTE;
            fmt.dwEffects = (if (*info).rtfParam != 0 {
                CFE_UNDERLINE
            } else {
                0
            }) as DWORD;
        }
        rtfDbUnderline => {
            fmt.dwMask = (CFM_UNDERLINETYPE | CFM_UNDERLINE) as DWORD;
            fmt.bUnderlineType = CFU_UNDERLINEDOUBLE as BYTE;
            fmt.dwEffects = (if (*info).rtfParam != 0 {
                CFE_UNDERLINE
            } else {
                0
            }) as DWORD;
        }
        rtfWordUnderline => {
            fmt.dwMask = (CFM_UNDERLINETYPE | CFM_UNDERLINE) as DWORD;
            fmt.bUnderlineType = CFU_UNDERLINEWORD as BYTE;
            fmt.dwEffects = (if (*info).rtfParam != 0 {
                CFE_UNDERLINE
            } else {
                0
            }) as DWORD;
        }
        rtfNoUnderline => {
            fmt.dwMask = CFM_UNDERLINE as DWORD;
            fmt.dwEffects = 0 as DWORD;
        }
        rtfStrikeThru => {
            fmt.dwMask = CFM_STRIKEOUT as DWORD;
            fmt.dwEffects = if (*info).rtfParam != 0 {
                fmt.dwMask
            } else {
                0 as DWORD
            };
        }
        rtfSubScript | rtfSuperScript | rtfSubScrShrink | rtfSuperScrShrink | rtfNoSuperSub => {
            fmt.dwMask = (CFM_SUBSCRIPT | CFM_SUPERSCRIPT) as DWORD;
            if (*info).rtfMinor == (rtfSubScrShrink as i32) {
                fmt.dwEffects = CFE_SUBSCRIPT as DWORD;
            }
            if (*info).rtfMinor == (rtfSuperScrShrink as i32) {
                fmt.dwEffects = CFE_SUPERSCRIPT as DWORD;
            }
            if (*info).rtfMinor == (rtfNoSuperSub as i32) {
                fmt.dwEffects = 0 as DWORD;
            }
        }
        rtfInvisible => {
            fmt.dwMask = CFM_HIDDEN as DWORD;
            fmt.dwEffects = if (*info).rtfParam != 0 {
                fmt.dwMask
            } else {
                0 as DWORD
            };
        }
        rtfBackColor => {
            fmt.dwMask = CFM_BACKCOLOR as DWORD;
            fmt.dwEffects = 0 as DWORD;
            if (*info).rtfParam == 0 {
                fmt.dwEffects = CFE_AUTOBACKCOLOR as DWORD;
            } else if (*info).rtfParam != rtfNoParam {
                let c: *mut RTFColor = RTFGetColor(info, (*info).rtfParam);
                if !c.is_null() && (*c).rtfCBlue >= 0 {
                    fmt.crBackColor = (((*c).rtfCBlue << 16)
                        | ((*c).rtfCGreen << 8)
                        | (*c).rtfCRed) as COLORREF;
                } else {
                    fmt.dwEffects = CFE_AUTOBACKCOLOR as DWORD;
                }
            }
        }
        rtfForeColor => {
            fmt.dwMask = CFM_COLOR as DWORD;
            fmt.dwEffects = 0 as DWORD;
            if (*info).rtfParam == 0 {
                fmt.dwEffects = CFE_AUTOCOLOR as DWORD;
            } else if (*info).rtfParam != rtfNoParam {
                let c_0: *mut RTFColor = RTFGetColor(info, (*info).rtfParam);
                if !c_0.is_null() && (*c_0).rtfCBlue >= 0 {
                    fmt.crTextColor = (((*c_0).rtfCBlue << 16)
                        | ((*c_0).rtfCGreen << 8)
                        | (*c_0).rtfCRed) as COLORREF;
                } else {
                    fmt.dwEffects = CFE_AUTOCOLOR as DWORD;
                }
            }
        }
        rtfFontNum => {
            if (*info).rtfParam != rtfNoParam {
                let f: *mut RTFFont = RTFGetFont(info, (*info).rtfParam);
                if !f.is_null() {
                    MultiByteToWideChar(
                        CP_ACP as UINT,
                        0 as DWORD,
                        (*f).rtfFName as LPCSTR,
                        -(1 as ::core::ffi::c_int),
                        &raw mut fmt.szFaceName as LPWSTR,
                        ARRAY_SIZE!(fmt.szFaceName) as ::core::ffi::c_int,
                    );
                    fmt.szFaceName[(ARRAY_SIZE!(fmt.szFaceName) - 1) as usize] = 0 as WCHAR;
                    fmt.bCharSet = (*f).rtfFCharSet as BYTE;
                    fmt.dwMask = (CFM_FACE | CFM_CHARSET) as DWORD;
                    fmt.bPitchAndFamily =
                        ((*f).rtfFPitch | ((*f).rtfFFamily << 4)) as BYTE;
                }
            }
        }
        rtfFontSize => {
            fmt.dwMask = CFM_SIZE as DWORD;
            if (*info).rtfParam != rtfNoParam {
                fmt.yHeight = ((*info).rtfParam * 10) as LONG;
            }
        }
        _ => {}
    }
    if fmt.dwMask != 0 {
        let mut style2: *mut ME_Style = ::core::ptr::null_mut::<ME_Style>();
        RTFFlushOutputBuffer(info);
        /* FIXME too slow ? how come ? */
        style2 = ME_ApplyStyle((*info).editor, (*info).style, &raw mut fmt);
        ME_ReleaseStyle((*info).style);
        (*info).style = style2;
        (*info).styleChanged = TRUE as BOOL;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_RTFParAttrHook(info: *mut RTF_Info) {
    match ((*info).rtfMinor) as u32 {
        rtfParDef => {
            if (*(*info).editor).bEmulateVersion10() == 0 {
                (*info).borderType = (RTFBorderParaLeft as i32);
            } else {
                (*info).borderType = (RTFBorderParaTop as i32);
            }
            (*info).fmt.dwMask = (PFM_ALIGNMENT
                | PFM_BORDER
                | PFM_LINESPACING
                | PFM_TABSTOPS
                | PFM_OFFSET
                | PFM_RIGHTINDENT
                | PFM_SPACEAFTER
                | PFM_SPACEBEFORE
                | PFM_STARTINDENT
                | PFM_RTLPARA
                | PFM_NUMBERING
                | PFM_NUMBERINGSTART
                | PFM_NUMBERINGSTYLE
                | PFM_NUMBERINGTAB) as DWORD;
            (*info).fmt.wAlignment = PFA_LEFT as WORD;
            (*info).fmt.cTabCount = 0 as SHORT;
            (*info).fmt.dxRightIndent = 0 as LONG;
            (*info).fmt.dxStartIndent = (*info).fmt.dxRightIndent;
            (*info).fmt.dxOffset = (*info).fmt.dxStartIndent;
            (*info).fmt.wBorders = 0 as WORD;
            (*info).fmt.wBorderWidth = (*info).fmt.wBorders;
            (*info).fmt.wBorderSpace = 0 as WORD;
            (*info).fmt.bLineSpacingRule = 0 as BYTE;
            (*info).fmt.dySpaceAfter = 0 as LONG;
            (*info).fmt.dySpaceBefore = (*info).fmt.dySpaceAfter;
            (*info).fmt.dyLineSpacing = 0 as LONG;
            (*info).fmt.wEffects =
                (((*info).fmt.wEffects as ::core::ffi::c_int) & !(PFE_RTLPARA as ::core::ffi::c_int)) as WORD;
            (*info).fmt.wNumbering = 0 as WORD;
            (*info).fmt.wNumberingStart = 0 as WORD;
            (*info).fmt.wNumberingStyle = 0 as WORD;
            (*info).fmt.wNumberingTab = 0 as WORD;
            if (*(*info).editor).bEmulateVersion10() == 0 {
                if !(*info).tableDef.is_null()
                    && !(*(*info).tableDef).row_start.is_null()
                    && (*(*(*info).tableDef).row_start).nFlags & (MEPF_ROWEND as ::core::ffi::c_int) != 0
                {
                    let mut cursor: ME_Cursor = core::mem::zeroed();
                    let mut para: *mut ME_Paragraph = core::ptr::null_mut();
                    RTFFlushOutputBuffer(info);
                    cursor = *(*(*info).editor).pCursors.offset(0 as isize);
                    para = cursor.para;
                    if para == para_next((*(*info).tableDef).row_start)
                        && cursor.nOffset == 0
                        && (*cursor.run).nCharOfs == 0
                    {
                        (*(*info).tableDef).row_start = core::ptr::null_mut();
                        (*info).canInheritInTbl = FALSE as BOOL;
                    }
                }
            } else {
                (*info).fmt.dwMask |= PFM_TABLE as DWORD;
                (*info).fmt.wEffects =
                    (((*info).fmt.wEffects as ::core::ffi::c_int) & !(PFE_TABLE as ::core::ffi::c_int)) as WORD;
            }
        }
        rtfNestLevel => {
            if (*(*info).editor).bEmulateVersion10() == 0 {
                while (*info).rtfParam > (*info).nestingLevel {
                    let mut tableDef: *mut RTFTable = calloc(
                        (1 as usize) as _,
                        (core::mem::size_of::<RTFTable>()) as _,
                    ) as *mut RTFTable;
                    (*tableDef).parent = (*info).tableDef;
                    (*info).tableDef = tableDef;

                    RTFFlushOutputBuffer(info);
                    if !(*tableDef).row_start.is_null()
                        && (*(*tableDef).row_start).nFlags & (MEPF_ROWEND as ::core::ffi::c_int) != 0
                    {
                        let para: *mut ME_Paragraph = para_next((*tableDef).row_start);
                        (*tableDef).row_start = table_insert_row_start_at_para((*info).editor, para);
                    } else {
                        let mut cursor: ME_Cursor = core::mem::zeroed();
                        cursor = *(*(*info).editor).pCursors.offset(0 as isize);
                        if cursor.nOffset != 0 || (*cursor.run).nCharOfs != 0 {
                            ME_InsertTextFromCursor(
                                (*info).editor,
                                0,
                                RUSTCONV_WSTR_43C66C260828.as_ptr(),
                                1,
                                (*info).style,
                            );
                        }
                        (*tableDef).row_start =
                            table_insert_row_start((*info).editor, (*(*info).editor).pCursors);
                    }

                    (*info).nestingLevel += 1;
                }
                (*info).canInheritInTbl = FALSE as BOOL;
            }
        }
        rtfInTable => {
            if (*(*info).editor).bEmulateVersion10() == 0 {
                if (*info).nestingLevel < 1 as ::core::ffi::c_int {
                    let tableDef: *mut RTFTable;
                    let para: *mut ME_Paragraph;

                    if (*info).tableDef.is_null() {
                        (*info).tableDef = calloc(
                            (1 as usize) as _,
                            (core::mem::size_of::<RTFTable>()) as _,
                        ) as *mut RTFTable;
                    }
                    tableDef = (*info).tableDef;
                    RTFFlushOutputBuffer(info);
                    if !(*tableDef).row_start.is_null()
                        && (*(*tableDef).row_start).nFlags & (MEPF_ROWEND as ::core::ffi::c_int) != 0
                    {
                        para = para_next((*tableDef).row_start);
                    } else {
                        para = (*(*(*info).editor).pCursors.offset(0 as isize)).para;
                    }

                    (*tableDef).row_start = table_insert_row_start_at_para((*info).editor, para);

                    (*info).nestingLevel = 1 as ::core::ffi::c_int;
                    (*info).canInheritInTbl = TRUE as BOOL;
                }
                return;
            } else {
                (*info).fmt.dwMask |= PFM_TABLE as DWORD;
                (*info).fmt.wEffects =
                    (((*info).fmt.wEffects as ::core::ffi::c_int) | (PFE_TABLE as ::core::ffi::c_int)) as WORD;
            }
        }
        rtfFirstIndent | rtfLeftIndent => {
            if ((*info).fmt.dwMask & (PFM_STARTINDENT | PFM_OFFSET) as DWORD)
                != (PFM_STARTINDENT | PFM_OFFSET) as DWORD
            {
                let mut fmt: PARAFORMAT2 = core::mem::zeroed();
                fmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
                editor_get_selection_para_fmt((*info).editor, core::ptr::addr_of_mut!(fmt));
                (*info).fmt.dwMask |= (PFM_STARTINDENT | PFM_OFFSET) as DWORD;
                (*info).fmt.dxStartIndent = fmt.dxStartIndent;
                (*info).fmt.dxOffset = fmt.dxOffset;
            }
            if (*info).rtfMinor == (rtfFirstIndent as i32) {
                (*info).fmt.dxStartIndent += (*info).fmt.dxOffset + ((*info).rtfParam as LONG);
                (*info).fmt.dxOffset = -((*info).rtfParam as LONG);
            } else {
                (*info).fmt.dxStartIndent = ((*info).rtfParam as LONG) - (*info).fmt.dxOffset;
            }
        }
        rtfRightIndent => {
            (*info).fmt.dwMask |= PFM_RIGHTINDENT as DWORD;
            (*info).fmt.dxRightIndent = (*info).rtfParam as LONG;
        }
        rtfQuadLeft | rtfQuadJust => {
            (*info).fmt.dwMask |= PFM_ALIGNMENT as DWORD;
            (*info).fmt.wAlignment = PFA_LEFT as WORD;
        }
        rtfQuadRight => {
            (*info).fmt.dwMask |= PFM_ALIGNMENT as DWORD;
            (*info).fmt.wAlignment = PFA_RIGHT as WORD;
        }
        rtfQuadCenter => {
            (*info).fmt.dwMask |= PFM_ALIGNMENT as DWORD;
            (*info).fmt.wAlignment = PFA_CENTER as WORD;
        }
        rtfTabPos => {
            if ((*info).fmt.dwMask & (PFM_TABSTOPS as DWORD)) == 0 {
                let mut fmt: PARAFORMAT2 = core::mem::zeroed();
                fmt.cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
                editor_get_selection_para_fmt((*info).editor, core::ptr::addr_of_mut!(fmt));
                memcpy(
                    core::ptr::addr_of_mut!((*info).fmt.rgxTabs) as *mut ::core::ffi::c_void,
                    core::ptr::addr_of_mut!(fmt.rgxTabs) as *const ::core::ffi::c_void,
                    (fmt.cTabCount as usize)
                        * core::mem::size_of_val(&fmt.rgxTabs[0 as usize]),
                );
                (*info).fmt.cTabCount = fmt.cTabCount;
                (*info).fmt.dwMask |= PFM_TABSTOPS as DWORD;
            }
            if ((*info).fmt.cTabCount as ::core::ffi::c_int) < MAX_TAB_STOPS as ::core::ffi::c_int
                && (*info).rtfParam < 0x1000000 as ::core::ffi::c_int
            {
                let fresh = (*info).fmt.cTabCount;
                (*info).fmt.cTabCount = (*info).fmt.cTabCount + 1;
                (*info).fmt.rgxTabs[fresh as usize] = (*info).rtfParam as LONG;
            }
        }
        rtfKeep => {
            (*info).fmt.dwMask |= PFM_KEEP as DWORD;
            (*info).fmt.wEffects =
                (((*info).fmt.wEffects as ::core::ffi::c_int) | (PFE_KEEP as ::core::ffi::c_int)) as WORD;
        }
        rtfNoWidowControl => {
            (*info).fmt.dwMask |= PFM_NOWIDOWCONTROL as DWORD;
            (*info).fmt.wEffects =
                (((*info).fmt.wEffects as ::core::ffi::c_int) | (PFE_NOWIDOWCONTROL as ::core::ffi::c_int)) as WORD;
        }
        rtfKeepNext => {
            (*info).fmt.dwMask |= PFM_KEEPNEXT as DWORD;
            (*info).fmt.wEffects =
                (((*info).fmt.wEffects as ::core::ffi::c_int) | (PFE_KEEPNEXT as ::core::ffi::c_int)) as WORD;
        }
        rtfSpaceAfter => {
            (*info).fmt.dwMask |= PFM_SPACEAFTER as DWORD;
            (*info).fmt.dySpaceAfter = (*info).rtfParam as LONG;
        }
        rtfSpaceBefore => {
            (*info).fmt.dwMask |= PFM_SPACEBEFORE as DWORD;
            (*info).fmt.dySpaceBefore = (*info).rtfParam as LONG;
        }
        rtfSpaceBetween => {
            (*info).fmt.dwMask |= PFM_LINESPACING as DWORD;
            if (*info).rtfParam > 0 as ::core::ffi::c_int {
                (*info).fmt.dyLineSpacing = (*info).rtfParam as LONG;
                (*info).fmt.bLineSpacingRule = 3 as BYTE;
            } else {
                (*info).fmt.dyLineSpacing = (*info).rtfParam as LONG;
                (*info).fmt.bLineSpacingRule = 4 as BYTE;
            }
        }
        rtfSpaceMultiply => {
            (*info).fmt.dwMask |= PFM_LINESPACING as DWORD;
            (*info).fmt.dyLineSpacing = ((*info).rtfParam * (20 as ::core::ffi::c_int)) as LONG;
            (*info).fmt.bLineSpacingRule = 5 as BYTE;
        }
        rtfParBullet => {
            (*info).fmt.dwMask |= PFM_NUMBERING as DWORD;
            (*info).fmt.wNumbering = PFN_BULLET as WORD;
        }
        rtfParSimple => {
            (*info).fmt.dwMask |= PFM_NUMBERING as DWORD;
            (*info).fmt.wNumbering = 2 as WORD; /* FIXME: MSDN says it's not used ?? */
        }
        rtfBorderLeft => {
            (*info).borderType = (RTFBorderParaLeft as i32);
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) | (1 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderRight => {
            (*info).borderType = (RTFBorderParaRight as i32);
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) | (2 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderTop => {
            (*info).borderType = (RTFBorderParaTop as i32);
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) | (4 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderBottom => {
            (*info).borderType = (RTFBorderParaBottom as i32);
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) | (8 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderSingle => {
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) & !(0x700 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.wBorders = (((*info).fmt.wBorders as ::core::ffi::c_int)
                | ((1 as ::core::ffi::c_int) << (8 as ::core::ffi::c_int)))
                as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderThick => {
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) & !(0x700 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.wBorders = (((*info).fmt.wBorders as ::core::ffi::c_int)
                | ((2 as ::core::ffi::c_int) << (8 as ::core::ffi::c_int)))
                as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderShadow => {
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) & !(0x700 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.wBorders = (((*info).fmt.wBorders as ::core::ffi::c_int)
                | ((10 as ::core::ffi::c_int) << (8 as ::core::ffi::c_int)))
                as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderDouble => {
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) & !(0x700 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.wBorders = (((*info).fmt.wBorders as ::core::ffi::c_int)
                | ((7 as ::core::ffi::c_int) << (8 as ::core::ffi::c_int)))
                as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderDot => {
            (*info).fmt.wBorders =
                (((*info).fmt.wBorders as ::core::ffi::c_int) & !(0x700 as ::core::ffi::c_int)) as WORD;
            (*info).fmt.wBorders = (((*info).fmt.wBorders as ::core::ffi::c_int)
                | ((11 as ::core::ffi::c_int) << (8 as ::core::ffi::c_int)))
                as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderWidth => {
            let borderSide: ::core::ffi::c_int = (*info).borderType & (RTFBorderSideMask as i32);
            let tableDef: *mut RTFTable = (*info).tableDef;
            if ((*info).borderType & (RTFBorderTypeMask as i32)) == (RTFBorderTypeCell as i32) {
                let mut border: *mut RTFBorder = core::ptr::null_mut();
                if !(tableDef.is_null()
                    || (*tableDef).numCellsDefined >= MAX_TABLE_CELLS as ::core::ffi::c_int)
                {
                    border = core::ptr::addr_of_mut!(
                        (*tableDef).cells[(*tableDef).numCellsDefined as usize].border[borderSide as usize]
                    );
                    (*border).width = (*info).rtfParam;
                }
            } else {
                (*info).fmt.wBorderWidth = (*info).rtfParam as WORD;
                (*info).fmt.dwMask |= PFM_BORDER as DWORD;
            }
        }
        rtfBorderSpace => {
            (*info).fmt.wBorderSpace = (*info).rtfParam as WORD;
            (*info).fmt.dwMask |= PFM_BORDER as DWORD;
        }
        rtfBorderColor => {
            let tableDef: *mut RTFTable = (*info).tableDef;
            let borderSide: ::core::ffi::c_int = (*info).borderType & (RTFBorderSideMask as i32);
            let borderType: ::core::ffi::c_int = (*info).borderType & (RTFBorderTypeMask as i32);
            let mut fall_to_row: bool = false;
            match (borderType) as u32 {
                RTFBorderTypePara => {
                    if (*(*info).editor).bEmulateVersion10() == 0 {
                        /* v4.1: break out of the switch */
                    } else {
                        /* v1.0 - 3.0 treat paragraph and row borders the same. */
                        fall_to_row = true;
                    }
                }
                RTFBorderTypeRow => {
                    fall_to_row = true;
                }
                RTFBorderTypeCell => {
                    if !tableDef.is_null()
                        && (*tableDef).numCellsDefined < MAX_TABLE_CELLS as ::core::ffi::c_int
                    {
                        (*tableDef).cells[(*tableDef).numCellsDefined as usize].border[borderSide as usize].color =
                            (*info).rtfParam;
                    }
                }
                _ => {}
            }
            if fall_to_row {
                if !tableDef.is_null() {
                    (*tableDef).border[borderSide as usize].color = (*info).rtfParam;
                }
            }
        }
        rtfRTLPar => {
            (*info).fmt.dwMask |= PFM_RTLPARA as DWORD;
            (*info).fmt.wEffects =
                (((*info).fmt.wEffects as ::core::ffi::c_int) | (PFE_RTLPARA as ::core::ffi::c_int)) as WORD;
        }
        rtfLTRPar => {
            (*info).fmt.dwMask |= PFM_RTLPARA as DWORD;
            (*info).fmt.wEffects =
                (((*info).fmt.wEffects as ::core::ffi::c_int) & !(PFE_RTLPARA as ::core::ffi::c_int)) as WORD;
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_RTFTblAttrHook(info: *mut RTF_Info) {
    match ((*info).rtfMinor) as u32 {
        rtfRowDef => {
            if (*(*info).editor).bEmulateVersion10() == 0 {
                (*info).borderType = 0;
            } else {
                (*info).borderType = (RTFBorderRowTop as i32);
            }
            if (*info).tableDef.is_null() {
                (*info).tableDef = ME_MakeTableDef((*info).editor) as *mut RTFTable;
            } else {
                ME_InitTableDef((*info).editor, (*info).tableDef as *mut RTFTable);
            }
        }
        rtfCellPos => {
            let mut cellNum: ::core::ffi::c_int = 0;
            if (*info).tableDef.is_null() {
                (*info).tableDef = ME_MakeTableDef((*info).editor) as *mut RTFTable;
            }
            cellNum = (*(*info).tableDef).numCellsDefined;
            if !(cellNum >= (MAX_TABLE_CELLS as i32)) {
                (*(*info).tableDef).cells[cellNum as usize].rightBoundary = (*info).rtfParam;
                if cellNum < (MAX_TAB_STOPS as i32) {
                    let mut fmt: *mut PARAFORMAT2 = &raw mut (*(*(*(*info).editor)
                        .pCursors
                        .offset(0 as isize))
                    .para)
                        .fmt;
                    (*fmt).rgxTabs[cellNum as usize] &= !0x00FFFFFF;
                    (*fmt).rgxTabs[cellNum as usize] |=
                        0x00FFFFFF & (*info).rtfParam;
                }
                (*(*info).tableDef).numCellsDefined += 1;
            }
        }
        rtfRowBordTop => {
            (*info).borderType = (RTFBorderRowTop as i32);
        }
        rtfRowBordLeft => {
            (*info).borderType = (RTFBorderRowLeft as i32);
        }
        rtfRowBordBottom => {
            (*info).borderType = (RTFBorderRowBottom as i32);
        }
        rtfRowBordRight => {
            (*info).borderType = (RTFBorderRowRight as i32);
        }
        rtfCellBordTop => {
            (*info).borderType = (RTFBorderCellTop as i32);
        }
        rtfCellBordLeft => {
            (*info).borderType = (RTFBorderCellLeft as i32);
        }
        rtfCellBordBottom => {
            (*info).borderType = (RTFBorderCellBottom as i32);
        }
        rtfCellBordRight => {
            (*info).borderType = (RTFBorderCellRight as i32);
        }
        rtfRowGapH => {
            if !(*info).tableDef.is_null() {
                (*(*info).tableDef).gapH = (*info).rtfParam;
            }
        }
        rtfRowLeftEdge => {
            if !(*info).tableDef.is_null() {
                (*(*info).tableDef).leftEdge = (*info).rtfParam;
            }
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_RTFSpecialCharHook(info: *mut RTF_Info) {
    let mut tableDef: *mut RTFTable = (*info).tableDef;
    // C switch lowered to an arm selector: 1 = rtfCell path, 2 = rtfRow path,
    // 3 = rtfTab/rtfPar path, 0 = no body (includes the v1.0 break cases).
    let arm: u8 = match ((*info).rtfMinor) as u32 {
        rtfNestCell => {
            if (*(*info).editor).bEmulateVersion10() != 0 {
                0
            } else {
                1
            }
        }
        rtfCell => 1,
        rtfNestRow => {
            if (*(*info).editor).bEmulateVersion10() != 0 {
                0
            } else {
                2
            }
        }
        rtfRow => 2,
        rtfTab | rtfPar => 3,
        _ => 0,
    };

    if arm == 1 {
        'cell: {
            if tableDef.is_null() {
                break 'cell;
            }
            RTFFlushOutputBuffer(info);
            if (*(*info).editor).bEmulateVersion10() == 0 {
                if !(*tableDef).row_start.is_null() {
                    if (*info).nestingLevel == 0
                        && (*(*tableDef).row_start).nFlags & (MEPF_ROWEND as i32) != 0
                    {
                        let para: *mut ME_Paragraph = para_next((*tableDef).row_start);
                        (*tableDef).row_start =
                            table_insert_row_start_at_para((*info).editor, para);
                        (*info).nestingLevel = 1;
                    }
                    table_insert_cell((*info).editor, (*(*info).editor).pCursors);
                }
            } else {
                let para: *mut ME_Paragraph =
                    (*(*(*info).editor).pCursors.offset(0 as isize)).para;

                if para_in_table(para) != 0
                    && (*tableDef).numCellsInserted < (*tableDef).numCellsDefined
                {
                    let mut tab: WCHAR = '\t' as WCHAR;
                    ME_InsertTextFromCursor(
                        (*info).editor,
                        0,
                        core::ptr::addr_of_mut!(tab),
                        1,
                        (*info).style,
                    );
                    (*tableDef).numCellsInserted += 1;
                }
            }
        }
    } else if arm == 2 {
        let mut run: *mut ME_Run = core::ptr::null_mut();
        let mut para: *mut ME_Paragraph = core::ptr::null_mut();
        let mut cell: *mut ME_Cell = core::ptr::null_mut();
        let mut i: i32 = 0;
        'row: {
            if tableDef.is_null() {
                break 'row;
            }
            RTFFlushOutputBuffer(info);
            if (*(*info).editor).bEmulateVersion10() == 0 {
                if (*tableDef).row_start.is_null() {
                    break 'row;
                }
                if (*info).nestingLevel == 0
                    && (*(*tableDef).row_start).nFlags & (MEPF_ROWEND as i32) != 0
                {
                    para = para_next((*tableDef).row_start);
                    (*tableDef).row_start =
                        table_insert_row_start_at_para((*info).editor, para);
                    (*info).nestingLevel += 1;
                }
                para = (*tableDef).row_start;
                cell = table_row_first_cell(para);
                assert!(!cell.is_null() && cell_prev(cell).is_null());
                if (*tableDef).numCellsDefined < 1 {
                    /* 2000 twips appears to be the cell size that native richedit uses
                     * when no cell sizes are specified. */
                    let default_size: i32 = 2000;
                    let mut right_boundary: i32 = default_size;
                    (*cell).nRightBoundary = right_boundary;
                    while !cell_next(cell).is_null() {
                        cell = cell_next(cell);
                        right_boundary += default_size;
                        (*cell).nRightBoundary = right_boundary;
                    }
                    para = table_insert_cell((*info).editor, (*(*info).editor).pCursors);
                    cell = para_cell(para);
                    (*cell).nRightBoundary = right_boundary;
                } else {
                    i = 0;
                    while i < (*tableDef).numCellsDefined {
                        let cellDef: *mut RTFCell =
                            core::ptr::addr_of_mut!((*tableDef).cells[i as usize]);
                        (*cell).nRightBoundary = (*cellDef).rightBoundary;
                        ME_ApplyBorderProperties(
                            info,
                            core::ptr::addr_of_mut!((*cell).border),
                            core::ptr::addr_of_mut!((*cellDef).border) as *mut RTFBorder,
                        );
                        cell = cell_next(cell);
                        if cell.is_null() {
                            para = table_insert_cell(
                                (*info).editor,
                                (*(*info).editor).pCursors,
                            );
                            cell = para_cell(para);
                        }
                        i += 1;
                    }
                    /* Cell for table row delimiter is empty */
                    (*cell).nRightBoundary =
                        (*tableDef).cells[(i - 1) as usize].rightBoundary;
                }

                run = para_first_run(cell_first_para(cell));
                if (*(*(*info).editor).pCursors.offset(0 as isize)).run != run
                    || (*(*(*info).editor).pCursors.offset(0 as isize)).nOffset
                        != 0
                {
                    let mut nOfs: i32;
                    let mut nChars: i32;
                    /* Delete inserted cells that aren't defined. */
                    (*(*(*info).editor).pCursors.offset(1 as isize)).run = run;
                    (*(*(*info).editor).pCursors.offset(1 as isize)).para =
                        (*run).para;
                    (*(*(*info).editor).pCursors.offset(1 as isize)).nOffset =
                        0;
                    nOfs = ME_GetCursorOfs(
                        (*(*info).editor).pCursors.offset(1 as isize),
                    );
                    nChars = ME_GetCursorOfs(
                        (*(*info).editor).pCursors.offset(0 as isize),
                    ) - nOfs;
                    ME_InternalDeleteText(
                        (*info).editor,
                        (*(*info).editor).pCursors.offset(1 as isize),
                        nChars,
                        (TRUE) as BOOL,
                    );
                }

                para = table_insert_row_end((*info).editor, (*(*info).editor).pCursors);
                (*para).fmt.dxOffset = abs((*(*info).tableDef).gapH) as LONG;
                (*para).fmt.dxStartIndent = (*(*info).tableDef).leftEdge as LONG;
                ME_ApplyBorderProperties(
                    info,
                    core::ptr::addr_of_mut!((*para).border),
                    core::ptr::addr_of_mut!((*tableDef).border) as *mut RTFBorder,
                );
                (*info).nestingLevel -= 1;
                if (*info).nestingLevel == 0 {
                    if (*info).canInheritInTbl != 0 {
                        (*tableDef).row_start = para;
                    } else {
                        while !(*info).tableDef.is_null() {
                            tableDef = (*info).tableDef;
                            (*info).tableDef = (*tableDef).parent;
                            free((tableDef).cast());
                        }
                    }
                } else {
                    (*info).tableDef = (*tableDef).parent;
                    free((tableDef).cast());
                }
            } else {
                para = (*(*(*info).editor).pCursors.offset(0 as isize)).para;
                (*para).fmt.dxOffset = (*(*info).tableDef).gapH as LONG;
                (*para).fmt.dxStartIndent = (*(*info).tableDef).leftEdge as LONG;

                ME_ApplyBorderProperties(
                    info,
                    core::ptr::addr_of_mut!((*para).border),
                    core::ptr::addr_of_mut!((*tableDef).border) as *mut RTFBorder,
                );
                while (*tableDef).numCellsInserted < (*tableDef).numCellsDefined {
                    let mut tab: WCHAR = '\t' as WCHAR;
                    ME_InsertTextFromCursor(
                        (*info).editor,
                        0,
                        core::ptr::addr_of_mut!(tab),
                        1,
                        (*info).style,
                    );
                    (*tableDef).numCellsInserted += 1;
                }
                (*para).fmt.cTabCount =
                    min!((*tableDef).numCellsDefined, (MAX_TAB_STOPS as i32)) as SHORT;
                if (*tableDef).numCellsDefined == 0 {
                    (*para).fmt.wEffects &= !PFE_TABLE as WORD;
                }
                ME_InsertTextFromCursor(
                    (*info).editor,
                    0,
                    RUSTCONV_WSTR_43C66C260828.as_ptr(),
                    1,
                    (*info).style,
                );
                (*tableDef).numCellsInserted = 0;
            }
        }
    } else if arm == 3 {
        if (*(*info).editor).bEmulateVersion10() != 0 {
            let mut para: *mut ME_Paragraph;

            RTFFlushOutputBuffer(info);
            para = (*(*(*info).editor).pCursors.offset(0 as isize)).para;
            if para_in_table(para) != 0 {
                /* rtfPar is treated like a space within a table. */
                (*info).rtfClass = (rtfText as i32);
                (*info).rtfMajor = ' ' as i32;
            } else if (*info).rtfMinor == (rtfPar as i32) && !tableDef.is_null() {
                (*tableDef).numCellsInserted = 0;
            }
        }
    }
}

unsafe extern "C" fn insert_static_object(
    mut editor: *mut ME_TextEditor,
    mut hemf: HENHMETAFILE,
    mut hbmp: HBITMAP,
    mut sz: *const SIZEL,
) -> HRESULT {
    let mut lpObject: LPOLEOBJECT = core::ptr::null_mut::<IOleObject>();
    let mut lpStorage: LPSTORAGE = core::ptr::null_mut::<IStorage>();
    let mut lpClientSite: LPOLECLIENTSITE = core::ptr::null_mut::<IOleClientSite>();
    let mut lpDataObject: LPDATAOBJECT = core::ptr::null_mut::<IDataObject>();
    let mut lpOleCache: LPOLECACHE = core::ptr::null_mut::<IOleCache>();
    let mut stgm: STGMEDIUM = tagSTGMEDIUM {
        tymed: 0,
        __bindgen_anon_1: tagSTGMEDIUM__bindgen_ty_1 { hBitmap: core::ptr::null_mut::<HBITMAP__>(),
        },
        pUnkForRelease: core::ptr::null_mut::<IUnknown>(),
    };
    let mut fm: FORMATETC = tagFORMATETC {
        cfFormat: 0,
        ptd: core::ptr::null::<DVTARGETDEVICE>() as *mut DVTARGETDEVICE,
        dwAspect: 0,
        lindex: 0,
        tymed: 0,
    };
    let mut clsid: CLSID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut hr: HRESULT = E_FAIL;
    let mut conn: DWORD = 0;
    if !hemf.is_null() {
        stgm.tymed = TYMED_ENHMF as ::core::ffi::c_int as DWORD;
        stgm.__bindgen_anon_1.hEnhMetaFile = hemf;
        fm.cfFormat = CF_ENHMETAFILE as CLIPFORMAT;
    } else if !hbmp.is_null() {
        stgm.tymed = TYMED_GDI as ::core::ffi::c_int as DWORD;
        stgm.__bindgen_anon_1.hBitmap = hbmp;
        fm.cfFormat = CF_BITMAP as CLIPFORMAT;
    } else {
        return E_FAIL;
    }
    stgm.pUnkForRelease = core::ptr::null_mut::<IUnknown>();
    fm.ptd = core::ptr::null_mut::<DVTARGETDEVICE>();
    fm.dwAspect = DVASPECT_CONTENT as ::core::ffi::c_int as DWORD;
    fm.lindex = -(1 as ::core::ffi::c_int) as LONG;
    fm.tymed = stgm.tymed;
    if OleCreateDefaultHandler(
        &raw const GUID_NULL, // C: CLSID_NULL, which guiddef.h #defines as GUID_NULL (no such symbol)
        core::ptr::null_mut::<IUnknown>(),
        &raw const IID_IOleObject,
        &raw mut lpObject as *mut LPVOID,
    ) == S_OK
        && IRichEditOle_GetClientSite((*editor).richole, &raw mut lpClientSite) == S_OK
        && IOleObject_SetClientSite(
            lpObject as *mut IOleObject,
            lpClientSite as *mut IOleClientSite,
        ) == S_OK
        && IOleObject_GetUserClassID(lpObject as *mut IOleObject, &raw mut clsid) == S_OK
        && IOleObject_QueryInterface(
            lpObject as *mut IOleObject,
            &raw const IID_IOleCache,
            &raw mut lpOleCache as *mut *mut ::core::ffi::c_void,
        ) == S_OK
        && IOleCache_Cache(
            lpOleCache as *mut IOleCache,
            &raw mut fm,
            0 as DWORD,
            &raw mut conn,
        ) == S_OK
        && IOleObject_QueryInterface(
            lpObject as *mut IOleObject,
            &raw const IID_IDataObject,
            &raw mut lpDataObject as *mut *mut ::core::ffi::c_void,
        ) == S_OK
        && IDataObject_SetData(
            lpDataObject as *mut IDataObject,
            &raw mut fm,
            &raw mut stgm,
            (TRUE) as BOOL,
        ) == S_OK
    {
        let mut reobject: REOBJECT = _reobject {
            cbStruct: 0,
            cp: 0,
            clsid: _GUID {
                Data1: 0,
                Data2: 0,
                Data3: 0,
                Data4: [0; 8],
            },
            poleobj: core::ptr::null_mut::<IOleObject>(),
            pstg: core::ptr::null_mut::<IStorage>(),
            polesite: core::ptr::null_mut::<IOleClientSite>(),
            sizel: tagSIZE { cx: 0, cy: 0 },
            dvaspect: 0,
            dwFlags: 0,
            dwUser: 0,
        };
        reobject.cbStruct = core::mem::size_of::<REOBJECT>() as DWORD;
        reobject.cp = REO_CP_SELECTION as LONG;
        reobject.clsid = clsid;
        reobject.poleobj = lpObject;
        reobject.pstg = lpStorage;
        reobject.polesite = lpClientSite;
        /* convert from twips to .01 mm */
        reobject.sizel.cx = MulDiv(
            (*sz).cx as ::core::ffi::c_int,
            254 as ::core::ffi::c_int,
            144 as ::core::ffi::c_int,
        ) as LONG;
        reobject.sizel.cy = MulDiv(
            (*sz).cy as ::core::ffi::c_int,
            254 as ::core::ffi::c_int,
            144 as ::core::ffi::c_int,
        ) as LONG;
        reobject.dvaspect = DVASPECT_CONTENT as ::core::ffi::c_int as DWORD;
        reobject.dwFlags = 0 as DWORD; /* FIXME */
        reobject.dwUser = 0 as DWORD;

        hr = editor_insert_oleobj(editor, &raw mut reobject);
    }
    if !lpObject.is_null() {
        IOleObject_Release(lpObject as *mut IOleObject);
    }
    if !lpClientSite.is_null() {
        IOleClientSite_Release(lpClientSite as *mut IOleClientSite);
    }
    if !lpStorage.is_null() {
        IStorage_Release(lpStorage as *mut IStorage);
    }
    if !lpDataObject.is_null() {
        IDataObject_Release(lpDataObject as *mut IDataObject);
    }
    if !lpOleCache.is_null() {
        IOleCache_Release(lpOleCache as *mut IOleCache);
    }
    return hr;
}

unsafe extern "C" fn ME_RTFReadShpPictGroup(info: *mut RTF_Info) {
    let mut level: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    loop {
        RTFGetToken(info);
        if (*info).rtfClass == (rtfEOF as i32) {
            return;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            level -= 1;
            if level == 0 as ::core::ffi::c_int {
                break;
            }
        } else if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
            level += 1;
        } else {
            RTFRouteToken(info);
            if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
                level -= 1;
            }
        }
    }
    RTFRouteToken(info);
    return;
}

unsafe extern "C" fn read_hex_data(info: *mut RTF_Info, out: *mut *mut BYTE) -> DWORD {
    let mut read: DWORD = 0;
    let mut size: DWORD = 1024;
    let mut buf: *mut BYTE;
    let mut val: BYTE;
    let mut flip: BOOL;

    *out = core::ptr::null_mut();

    if (*info).rtfClass != (rtfText as i32) {
        ERR!("Called with incorrect token\n");
        return 0;
    }

    buf = malloc(size as size_t) as *mut BYTE;
    if buf.is_null() {
        return 0;
    }

    val = (*info).rtfMajor as BYTE;
    flip = (TRUE as i32);
    loop {
        RTFGetToken(info);
        if (*info).rtfClass == (rtfEOF as i32) {
            free(buf as *mut ::core::ffi::c_void);
            return 0;
        }
        if (*info).rtfClass != (rtfText as i32) {
            break;
        }
        if flip != 0 {
            if read >= size {
                size = size.wrapping_mul(2);
                buf = realloc(buf as *mut ::core::ffi::c_void, size as size_t) as *mut BYTE;
                if buf.is_null() {
                    return 0;
                }
            }
            let idx = read;
            read = read.wrapping_add(1);
            *buf.offset(idx as isize) = (RTFCharToHex(val as ::core::ffi::c_char)
                * 16
                + RTFCharToHex((*info).rtfMajor as ::core::ffi::c_char))
                as BYTE;
        } else {
            val = (*info).rtfMajor as BYTE;
        }
        flip = (flip == 0) as BOOL;
    }
    if flip != 0 {
        FIXME!("wrong hex string\n");
    }

    *out = buf;
    return read;
}

unsafe extern "C" fn ME_RTFReadPictGroup(info: *mut RTF_Info) {
    const GFX_ENHMETAFILE: u32 = 1;
    const GFX_METAFILE: u32 = 2;
    const GFX_DIB: u32 = 3;

    let mut sz: SIZEL = core::mem::zeroed();
    let mut buffer: *mut BYTE = core::ptr::null_mut();
    let mut size: DWORD = 0;
    let mut mfp: METAFILEPICT = core::mem::zeroed();
    let mut hemf: HENHMETAFILE = core::ptr::null_mut();
    let mut hbmp: HBITMAP = core::ptr::null_mut();
    let mut gfx: u32 = 0 as u32;
    let mut level: core::ffi::c_int = 1;

    mfp.mm = MM_TEXT as LONG;
    sz.cy = 0 as LONG;
    sz.cx = sz.cy;

    loop {
        RTFGetToken(info);

        if (*info).rtfClass == (rtfText as i32) {
            if level == 1 {
                if buffer.is_null() {
                    size = read_hex_data(info, core::ptr::addr_of_mut!(buffer));
                }
            } else {
                RTFSkipGroup(info);
            }
        }

        if (*info).rtfClass == (rtfEOF as i32) {
            return;
        }

        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            level -= 1;
            if level == 0 {
                break;
            }
            continue;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
            level += 1;
            continue;
        }
        if RTFCheckCM(info, (rtfControl as i32), (rtfPictAttr as i32)) == 0 {
            RTFRouteToken(info);
            if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
                level -= 1;
            }
            continue;
        }

        if RTFCheckMM(info, (rtfPictAttr as i32), (rtfWinMetafile as i32)) != 0 {
            mfp.mm = (*info).rtfParam as LONG;
            gfx = GFX_METAFILE;
        } else if RTFCheckMM(info, (rtfPictAttr as i32), (rtfDevIndBitmap as i32)) != 0 {
            if (*info).rtfParam != 0 {
                FIXME!("dibitmap should be 0 (%d)\n", (*info).rtfParam);
            }
            gfx = GFX_DIB;
        } else if RTFCheckMM(info, (rtfPictAttr as i32), (rtfEmfBlip as i32)) != 0 {
            gfx = GFX_ENHMETAFILE;
        } else if RTFCheckMM(info, (rtfPictAttr as i32), (rtfPicWid as i32)) != 0 {
            mfp.xExt = (*info).rtfParam as LONG;
        } else if RTFCheckMM(info, (rtfPictAttr as i32), (rtfPicHt as i32)) != 0 {
            mfp.yExt = (*info).rtfParam as LONG;
        } else if RTFCheckMM(info, (rtfPictAttr as i32), (rtfPicGoalWid as i32)) != 0 {
            sz.cx = (*info).rtfParam as LONG;
        } else if RTFCheckMM(info, (rtfPictAttr as i32), (rtfPicGoalHt as i32)) != 0 {
            sz.cy = (*info).rtfParam as LONG;
        } else {
            FIXME!(
                "Non supported attribute: %d %d %d\n",
                (*info).rtfClass,
                (*info).rtfMajor,
                (*info).rtfMinor
            );
        }
    }

    if !buffer.is_null() {
        match gfx {
            GFX_ENHMETAFILE => {
                hemf = SetEnhMetaFileBits(size as UINT, buffer);
                if !hemf.is_null() {
                    insert_static_object(
                        (*info).editor,
                        hemf,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(sz),
                    );
                }
            }
            GFX_METAFILE => {
                hemf = SetWinMetaFileBits(
                    size as UINT,
                    buffer,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(mfp),
                );
                if !hemf.is_null() {
                    insert_static_object(
                        (*info).editor,
                        hemf,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(sz),
                    );
                }
            }
            GFX_DIB => {
                let bi: *mut BITMAPINFO = buffer as *mut BITMAPINFO;
                let hdc: HDC = GetDC(0 as HWND);
                let mut nc: core::ffi::c_uint = (*bi).bmiHeader.biClrUsed as core::ffi::c_uint;

                /* not quite right, especially for bitfields type of compression */
                if nc == 0 && (*bi).bmiHeader.biBitCount as core::ffi::c_int <= 8 {
                    nc = (1 << ((*bi).bmiHeader.biBitCount as core::ffi::c_int))
                        as core::ffi::c_uint;
                }
                hbmp = CreateDIBitmap(
                    hdc,
                    core::ptr::addr_of_mut!((*bi).bmiHeader),
                    CBM_INIT as DWORD,
                    ((bi.offset(1 as isize) as *mut core::ffi::c_char)
                        .offset(
                            (nc as usize * (core::mem::size_of::<RGBQUAD>() as usize)) as isize,
                        )) as *const core::ffi::c_void,
                    bi,
                    DIB_RGB_COLORS as UINT,
                );
                if !hbmp.is_null() {
                    insert_static_object(
                        (*info).editor,
                        core::ptr::null_mut(),
                        hbmp,
                        core::ptr::addr_of_mut!(sz),
                    );
                }
                ReleaseDC(0 as HWND, hdc);
            }
            _ => {}
        }
    }
    free(buffer as *mut core::ffi::c_void);
    RTFRouteToken(info); /* feed "}" back to router */
    return;
}

unsafe extern "C" fn ME_RTFReadObjectGroup(info: *mut RTF_Info) {
    loop {
        RTFGetToken(info);
        if (*info).rtfClass == (rtfEOF as i32) {
            return;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            break;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
            RTFGetToken(info);
            if (*info).rtfClass == (rtfEOF as i32) {
                return;
            }
            if RTFCheckCMM(info, (rtfControl as i32), (rtfDestination as i32), (rtfObjResult as i32)) != 0 {
                let mut level: i32 = 1;

                while RTFGetToken(info) != (rtfEOF as i32) {
                    if (*info).rtfClass == (rtfGroup as i32) {
                        if (*info).rtfMajor == (rtfBeginGroup as i32) {
                            level += 1;
                        } else if (*info).rtfMajor == (rtfEndGroup as i32) && {
                            level -= 1;
                            level < 0
                        } {
                            break;
                        }
                    }
                    RTFRouteToken(info);
                }
            } else {
                RTFSkipGroup(info);
            }
            continue;
        }
        if RTFCheckCM(info, (rtfControl as i32), (rtfObjAttr as i32)) == 0 {
            WINE_FIXME!("Non supported attribute: %d %d %d\n", (*info).rtfClass, (*info).rtfMajor, (*info).rtfMinor);
            return;
        }
    }
    RTFRouteToken(info);
}

unsafe extern "C" fn ME_RTFReadParnumGroup(mut info: *mut RTF_Info) {
    let mut level: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut type_0: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut indent: WORD = 0 as WORD;
    let mut start: WORD = 1 as WORD;
    let mut txt_before: WCHAR = 0 as WCHAR;
    let mut txt_after: WCHAR = 0 as WCHAR;
    loop {
        RTFGetToken(info);
        if RTFCheckCMM(info, (rtfControl as i32), (rtfDestination as i32), (rtfParNumTextBefore as i32)) != 0
            || RTFCheckCMM(info, (rtfControl as i32), (rtfDestination as i32), (rtfParNumTextAfter as i32)) != 0
        {
            let mut loc: ::core::ffi::c_int = (*info).rtfMinor;
            RTFGetToken(info);
            if (*info).rtfClass == (rtfText as i32) {
                if loc == (rtfParNumTextBefore as i32) {
                    txt_before = (*info).rtfMajor as WCHAR;
                } else {
                    txt_after = (*info).rtfMajor as WCHAR;
                }
                continue;
            }
        }
        if (*info).rtfClass == (rtfEOF as i32) {
            return;
        }
        if RTFCheckCM(info, (rtfGroup as i32), (rtfEndGroup as i32)) != 0 {
            level -= 1;
            if level == 0 as ::core::ffi::c_int {
                break;
            }
        } else if RTFCheckCM(info, (rtfGroup as i32), (rtfBeginGroup as i32)) != 0 {
            level += 1;
        } else {
            if RTFCheckCM(info, (rtfControl as i32), (rtfParAttr as i32)) == 0 {
                continue;
            }
            match ((*info).rtfMinor) as u32 {
                rtfParBullet => {
                    type_0 = PFN_BULLET as ::core::ffi::c_int;
                }
                rtfParNumDecimal => {
                    type_0 = PFN_ARABIC as ::core::ffi::c_int;
                }
                rtfParNumULetter => {
                    type_0 = PFN_UCLETTER as ::core::ffi::c_int;
                }
                rtfParNumURoman => {
                    type_0 = PFN_UCROMAN as ::core::ffi::c_int;
                }
                rtfParNumLLetter => {
                    type_0 = PFN_LCLETTER as ::core::ffi::c_int;
                }
                rtfParNumLRoman => {
                    type_0 = PFN_LCROMAN as ::core::ffi::c_int;
                }
                rtfParNumIndent => {
                    indent = (*info).rtfParam as WORD;
                }
                rtfParNumStartAt => {
                    start = (*info).rtfParam as WORD;
                }
                rtfParLevel | rtfParSimple => {}
                _ => {}
            }
        }
    }
    if type_0 != -(1 as ::core::ffi::c_int) {
        (*info).fmt.dwMask |= (PFM_NUMBERING
            | PFM_NUMBERINGSTART
            | PFM_NUMBERINGSTYLE
            | PFM_NUMBERINGTAB) as DWORD;
        (*info).fmt.wNumbering = type_0 as WORD;
        (*info).fmt.wNumberingStart = start;
        (*info).fmt.wNumberingStyle = PFNS_PAREN as WORD;
        if type_0 != PFN_BULLET as ::core::ffi::c_int {
            if txt_before == 0 as WCHAR
                && txt_after == 0 as WCHAR
            {
                (*info).fmt.wNumberingStyle = PFNS_PLAIN as WORD;
            } else if txt_after == '.' as WCHAR {
                (*info).fmt.wNumberingStyle = PFNS_PERIOD as WORD;
            } else if txt_before == '(' as WCHAR && txt_after == ')' as WCHAR {
                (*info).fmt.wNumberingStyle = PFNS_PARENS as WORD;
            }
        }
        (*info).fmt.wNumberingTab = indent;
    }
    WINE_TRACE!("type %d indent %d start %d txt before %04x txt after %04x\n", type_0, indent as ::core::ffi::c_int, start as ::core::ffi::c_int, txt_before as ::core::ffi::c_int, txt_after as ::core::ffi::c_int);
    RTFRouteToken(info);
}

/// The `\pntext` destination: the paragraph number exactly as written (Wine 44054259),
/// kept in `info.pntext` until the paragraph ends.
unsafe extern "C" fn ME_RTFReadPntextGroup(info: *mut RTF_Info) {
    let mut level = 1;
    let mut buf = [0 as WCHAR; 256];
    let mut buf_len = 0usize;

    ME_DestroyString((*info).pntext);
    (*info).pntext = core::ptr::null_mut();

    loop {
        RTFGetToken(info);

        if (*info).rtfClass == rtfEOF as i32 {
            return;
        }
        if RTFCheckCM(info, rtfGroup as i32, rtfBeginGroup as i32) != 0 {
            level += 1;
            continue;
        }
        if RTFCheckCM(info, rtfGroup as i32, rtfEndGroup as i32) != 0 {
            level -= 1;
            if level == 0 {
                break;
            }
            continue;
        }
        if buf_len >= buf.len() - 1 {
            continue;
        }
        if (*info).rtfClass == rtfText as i32 {
            buf[buf_len] = (*info).rtfMajor as u8 as WCHAR;
            buf_len += 1;
        } else if (*info).rtfClass == rtfControl as i32 && (*info).rtfMajor == rtfSpecialChar as i32 {
            let c: WCHAR = match (*info).rtfMinor as u32 {
                rtfTab => '\t' as WCHAR,
                rtfBullet => 0x2022,
                rtfNoBrkSpace => 0x00A0,
                rtfNoBrkHyphen => 0x2011,
                _ => 0,
            };
            if c != 0 {
                buf[buf_len] = c;
                buf_len += 1;
            }
        }
    }

    (*info).pntext = ME_MakeStringN(buf.as_ptr(), buf_len as i32);

    RTFRouteToken(info);
}

unsafe extern "C" fn ME_RTFReadHook(info: *mut RTF_Info) {
    match ((*info).rtfClass) as u32 {
        rtfGroup => {
            match ((*info).rtfMajor) as u32 {
                rtfBeginGroup => {
                    if (*info).stackTop < (maxStack as i32) {
                        (*info).stack[(*info).stackTop as usize].style = (*info).style;
                        ME_AddRefStyle((*info).style);
                        (*info).stack[(*info).stackTop as usize].codePage = (*info).codePage;
                        (*info).stack[(*info).stackTop as usize].unicodeLength = (*info).unicodeLength;
                    }
                    (*info).stackTop += 1;
                    (*info).styleChanged = (FALSE as i32);
                }
                rtfEndGroup => {
                    RTFFlushOutputBuffer(info);
                    (*info).stackTop -= 1;
                    if (*info).stackTop <= 0 {
                        (*info).rtfClass = (rtfEOF as i32);
                    }
                    if (*info).stackTop < 0 {
                        return;
                    }

                    ME_ReleaseStyle((*info).style);
                    (*info).style = (*info).stack[(*info).stackTop as usize].style;
                    (*info).codePage = (*info).stack[(*info).stackTop as usize].codePage;
                    (*info).unicodeLength = (*info).stack[(*info).stackTop as usize].unicodeLength;
                }
                _ => {}
            }
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_StreamInFill(mut stream: *mut ME_InStream) {
    (*(*stream).editstream).dwError = (*(*stream).editstream)
        .pfnCallback
        .unwrap_unchecked()(
        (*(*stream).editstream).dwCookie,
        core::ptr::addr_of_mut!((*stream).buffer) as *mut ::core::ffi::c_char as LPBYTE,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as LONG,
        core::ptr::addr_of_mut!((*stream).dwSize) as *mut LONG,
    );
    (*stream).dwUsed = 0 as DWORD;
}

unsafe extern "C" fn ME_StreamIn(
    mut editor: *mut ME_TextEditor,
    mut format: DWORD,
    mut stream: *mut EDITSTREAM,
    mut stripLastCR: BOOL,
) -> LRESULT {
    let mut parser: RTF_Info = core::mem::zeroed();
    let mut style: *mut ME_Style = core::ptr::null_mut();
    let mut from: LONG = 0;
    let mut to: LONG = 0;
    let mut nUndoMode: core::ffi::c_int = 0;
    let mut nEventMask: core::ffi::c_int = (*editor).nEventMask;
    let mut inStream: ME_InStream = core::mem::zeroed();
    let mut invalidRTF: BOOL = (FALSE as i32);
    let mut selStart: *mut ME_Cursor = core::ptr::null_mut();
    let mut selEnd: *mut ME_Cursor = core::ptr::null_mut();
    let mut num_read: LRESULT = 0;

    (*editor).nEventMask = 0;

    ME_GetSelectionOfs(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));
    if format & SFF_SELECTION != 0 && (*editor).mode & (TM_RICHTEXT as i32) != 0 {
        ME_GetSelection(editor, core::ptr::addr_of_mut!(selStart), core::ptr::addr_of_mut!(selEnd));
        style = ME_GetSelectionInsertStyle(editor);

        ME_InternalDeleteText(editor, selStart, (to - from) as core::ffi::c_int, (FALSE) as BOOL);

        /* Don't insert text at the end of the table row */
        if (*editor).bEmulateVersion10() == 0 /* v4.1 */ {
            let mut para: *mut ME_Paragraph = (*(*editor).pCursors).para;
            if (*para).nFlags & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int) != 0 {
                para = para_next(para);
                (*(*editor).pCursors.offset(0 as isize)).para = para;
                (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
                (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
            }
            *(*editor).pCursors.offset(1 as isize) =
                *(*editor).pCursors.offset(0 as isize);
        } else {
            /* v1.0 - 3.0 */
            if (*(*(*editor).pCursors.offset(0 as isize)).run).nFlags & (MERF_ENDPARA as i32) != 0
                && para_in_table((*(*editor).pCursors.offset(0 as isize)).para) != 0
            {
                return 0;
            }
        }
    } else {
        style = (*(*editor).pBuffer).pDefaultStyle;
        ME_AddRefStyle(style);
        if format & SFF_SELECTION != 0 {
            ME_GetSelection(editor, core::ptr::addr_of_mut!(selStart), core::ptr::addr_of_mut!(selEnd));
            ME_InternalDeleteText(editor, selStart, (to - from) as core::ffi::c_int, (FALSE) as BOOL);
        } else {
            set_selection_cursors(editor, 0, 0);
            ME_InternalDeleteText(
                editor,
                (*editor).pCursors.offset(1 as isize),
                ME_GetTextLength(editor),
                (FALSE) as BOOL,
            );
        }
        to = 0;
        from = to;
        ME_ClearTempStyle(editor);
        editor_set_default_para_fmt(
            editor,
            core::ptr::addr_of_mut!((*(*(*editor).pCursors.offset(0 as isize)).para).fmt),
        );
    }

    /* Back up undo mode to a local variable */
    nUndoMode = (*editor).nUndoMode as core::ffi::c_int;

    /* Only create an undo if SFF_SELECTION is set */
    if format & SFF_SELECTION == 0 {
        (*editor).nUndoMode = umIgnore;
    }

    inStream.editstream = stream;
    (*inStream.editstream).dwError = 0;
    inStream.dwSize = 0;
    inStream.dwUsed = 0;

    if format & SF_RTF != 0 {
        /* Check if it's really RTF, and if it is not, use plain text */
        ME_StreamInFill(core::ptr::addr_of_mut!(inStream));
        if (*inStream.editstream).dwError == 0 {
            if ((*editor).bEmulateVersion10() == 0
                && strncmp(
                    core::ptr::addr_of_mut!(inStream.buffer) as *mut core::ffi::c_char,
                    b"{\\rtf\0".as_ptr() as *const core::ffi::c_char,
                    5 as size_t,
                ) != 0
                && strncmp(
                    core::ptr::addr_of_mut!(inStream.buffer) as *mut core::ffi::c_char,
                    b"{\\urtf\0".as_ptr() as *const core::ffi::c_char,
                    6 as size_t,
                ) != 0)
                || ((*editor).bEmulateVersion10() != 0
                    && (*(core::ptr::addr_of_mut!(inStream.buffer) as *mut core::ffi::c_char)) as core::ffi::c_int
                        != '{' as core::ffi::c_int)
            {
                invalidRTF = (TRUE as i32);
                (*inStream.editstream).dwError = -(16 as core::ffi::c_int) as DWORD;
            }
        }
    }

    if invalidRTF == 0 && (*inStream.editstream).dwError == 0 {
        let mut start: ME_Cursor = core::mem::zeroed();
        from = ME_GetCursorOfs((*editor).pCursors.offset(0 as isize)) as LONG;
        if format & SF_RTF != 0 {
            /* setup the RTF parser */
            memset(
                core::ptr::addr_of_mut!(parser) as *mut core::ffi::c_void,
                0 as core::ffi::c_int,
                core::mem::size_of::<RTF_Info>() as size_t,
            );
            RTFSetEditStream(core::ptr::addr_of_mut!(parser), core::ptr::addr_of_mut!(inStream));
            parser.rtfFormat = (format & (SF_TEXT | SF_RTF)) as core::ffi::c_int;
            parser.editor = editor;
            parser.style = style;
            WriterInit(core::ptr::addr_of_mut!(parser));
            RTFInit(core::ptr::addr_of_mut!(parser));
            RTFSetReadHook(
                core::ptr::addr_of_mut!(parser),
                Some(ME_RTFReadHook as unsafe extern "C" fn(*mut RTF_Info) -> ()),
            );
            RTFSetDestinationCallback(
                core::ptr::addr_of_mut!(parser),
                (rtfShpPict as i32),
                Some(ME_RTFReadShpPictGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
            );
            RTFSetDestinationCallback(
                core::ptr::addr_of_mut!(parser),
                (rtfPict as i32),
                Some(ME_RTFReadPictGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
            );
            RTFSetDestinationCallback(
                core::ptr::addr_of_mut!(parser),
                (rtfObject as i32),
                Some(ME_RTFReadObjectGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
            );
            RTFSetDestinationCallback(
                core::ptr::addr_of_mut!(parser),
                (rtfParNumbering as i32),
                Some(ME_RTFReadParnumGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
            );
            RTFSetDestinationCallback(
                core::ptr::addr_of_mut!(parser),
                (rtfParNumText as i32),
                Some(ME_RTFReadPntextGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
            );
            if (*parser.editor).bEmulateVersion10() == 0 /* v4.1 */ {
                RTFSetDestinationCallback(
                    core::ptr::addr_of_mut!(parser),
                    (rtfNoNestTables as i32),
                    Some(RTFSkipGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
                );
                RTFSetDestinationCallback(
                    core::ptr::addr_of_mut!(parser),
                    (rtfNestTableProps as i32),
                    Some(RTFReadGroup as unsafe extern "C" fn(*mut RTF_Info) -> ()),
                );
            }
            BeginFile(core::ptr::addr_of_mut!(parser));

            /* do the parsing */
            RTFRead(core::ptr::addr_of_mut!(parser));
            RTFFlushOutputBuffer(core::ptr::addr_of_mut!(parser));
            if (*editor).bEmulateVersion10() == 0 /* v4.1 */ {
                if !parser.tableDef.is_null()
                    && !(*parser.tableDef).row_start.is_null()
                    && (parser.nestingLevel > 0 || parser.canInheritInTbl != 0)
                {
                    /* Delete any incomplete table row at the end of the rich text. */
                    let mut nOfs: core::ffi::c_int = 0;
                    let mut nChars: core::ffi::c_int = 0;
                    let mut para: *mut ME_Paragraph = core::ptr::null_mut();

                    parser.rtfMinor = (rtfRow as i32);
                    /* Complete the table row before deleting it.
                     * By doing it this way we will have the current paragraph format set
                     * properly to reflect that is not in the complete table, and undo items
                     * will be added for this change to the current paragraph format. */
                    if parser.nestingLevel > 0 {
                        while parser.nestingLevel > 1 {
                            ME_RTFSpecialCharHook(core::ptr::addr_of_mut!(parser)); /* Decrements nestingLevel */
                        }
                        para = (*parser.tableDef).row_start;
                        ME_RTFSpecialCharHook(core::ptr::addr_of_mut!(parser));
                    } else {
                        para = (*parser.tableDef).row_start;
                        ME_RTFSpecialCharHook(core::ptr::addr_of_mut!(parser));
                        assert!((*para).nFlags & (MEPF_ROWEND as i32) != 0);
                        para = para_next(para);
                    }

                    (*(*editor).pCursors.offset(1 as isize)).para = para;
                    (*(*editor).pCursors.offset(1 as isize)).run = para_first_run(para);
                    (*(*editor).pCursors.offset(1 as isize)).nOffset = 0;
                    nOfs = ME_GetCursorOfs((*editor).pCursors.offset(1 as isize));
                    nChars = ME_GetCursorOfs((*editor).pCursors.offset(0 as isize)) - nOfs;
                    ME_InternalDeleteText(
                        editor,
                        (*editor).pCursors.offset(1 as isize),
                        nChars,
                        (TRUE) as BOOL,
                    );
                    if !parser.tableDef.is_null() {
                        (*parser.tableDef).row_start = core::ptr::null_mut();
                    }
                }
            }
            RTFDestroy(core::ptr::addr_of_mut!(parser));

            if parser.stackTop > 0 {
                loop {
                    parser.stackTop -= 1;
                    if !(parser.stackTop >= 0) {
                        break;
                    }
                    ME_ReleaseStyle(parser.style);
                    parser.style = parser.stack[parser.stackTop as usize].style;
                }
                if (*inStream.editstream).dwError == 0 {
                    (*inStream.editstream).dwError =
                        HRESULT_FROM_WIN32!(ERROR_HANDLE_EOF as DWORD) as DWORD;
                }
            }

            /* Remove last line break, as mandated by tests. This is not affected by
               CR/LF counters, since RTF streaming presents only \para tokens, which
               are converted according to the standard rules: \r for 2.0, \r\n for 1.0
             */
            if stripLastCR != 0 && format & SFF_SELECTION == 0 {
                let mut newto: core::ffi::c_int = 0;
                ME_GetSelection(editor, core::ptr::addr_of_mut!(selStart), core::ptr::addr_of_mut!(selEnd));
                newto = ME_GetCursorOfs(selEnd);
                if newto as LONG
                    > to + (if (*editor).bEmulateVersion10() != 0 {
                        1
                    } else {
                        0
                    }) as LONG
                {
                    let mut lastchar: [WCHAR; 3] = [0; 3];
                    let mut linebreakSize: core::ffi::c_int = if (*editor).bEmulateVersion10() != 0 {
                        2
                    } else {
                        1
                    };
                    let mut linebreakCursor: ME_Cursor = *selEnd;
                    let mut lastcharCursor: ME_Cursor = *selEnd;
                    let mut cf: CHARFORMAT2W = core::mem::zeroed();

                    /* Set the final eop to the char fmt of the last char */
                    cf.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
                    cf.dwMask = CFM_ALL2 as DWORD;
                    ME_MoveCursorChars(
                        editor,
                        core::ptr::addr_of_mut!(lastcharCursor),
                        -(1 as core::ffi::c_int),
                        (FALSE) as BOOL,
                    );
                    ME_GetCharFormat(
                        editor,
                        core::ptr::addr_of_mut!(lastcharCursor),
                        core::ptr::addr_of_mut!(linebreakCursor),
                        core::ptr::addr_of_mut!(cf),
                    );
                    set_selection_cursors(editor, newto, -(1 as core::ffi::c_int));
                    ME_SetSelectionCharFormat(editor, core::ptr::addr_of_mut!(cf));
                    set_selection_cursors(editor, newto, newto);

                    ME_MoveCursorChars(
                        editor,
                        core::ptr::addr_of_mut!(linebreakCursor),
                        -linebreakSize,
                        (FALSE) as BOOL,
                    );
                    ME_GetTextW(
                        editor,
                        core::ptr::addr_of_mut!(lastchar) as *mut WCHAR,
                        2,
                        core::ptr::addr_of_mut!(linebreakCursor),
                        linebreakSize,
                        (FALSE) as BOOL,
                        (FALSE) as BOOL,
                    );
                    if lastchar[0 as usize] as core::ffi::c_int == '\r' as core::ffi::c_int
                        && (lastchar[1 as usize] as core::ffi::c_int == '\n' as core::ffi::c_int
                            || lastchar[1 as usize] as core::ffi::c_int == '\0' as core::ffi::c_int)
                    {
                        ME_InternalDeleteText(
                            editor,
                            core::ptr::addr_of_mut!(linebreakCursor),
                            linebreakSize,
                            (FALSE) as BOOL,
                        );
                    }
                }
            }
            to = ME_GetCursorOfs((*editor).pCursors.offset(0 as isize)) as LONG;
            num_read = (to - from) as LRESULT;

            style = parser.style;
        } else if format & SF_TEXT != 0 {
            num_read = ME_StreamInText(editor, format, core::ptr::addr_of_mut!(inStream), style);
            to = ME_GetCursorOfs((*editor).pCursors.offset(0 as isize)) as LONG;
        } else {
            ERR!("EM_STREAMIN without SF_TEXT or SF_RTF\n");
        }
        /* put the cursor at the top */
        if format & SFF_SELECTION == 0 {
            set_selection_cursors(editor, 0, 0);
        }
        cursor_from_char_ofs(editor, from, core::ptr::addr_of_mut!(start));
        ME_UpdateLinkAttribute(editor, core::ptr::addr_of_mut!(start), (to - from) as core::ffi::c_int);
    }

    /* Restore saved undo mode */
    (*editor).nUndoMode = nUndoMode as ME_UndoMode;

    /* even if we didn't add an undo, we need to commit anything on the stack */
    ME_CommitUndo(editor);

    /* If SFF_SELECTION isn't set, delete any undos from before we started too */
    if format & SFF_SELECTION == 0 {
        ME_EmptyUndoStack(editor);
    }

    ME_ReleaseStyle(style);
    (*editor).nEventMask = nEventMask;
    ME_UpdateRepaint(editor, (FALSE) as BOOL);
    if format & SFF_SELECTION == 0 {
        ME_ClearTempStyle(editor);
    }
    ME_SendSelChange(editor);
    ME_SendRequestResize(editor, (FALSE) as BOOL);

    return num_read;
}
unsafe extern "system" fn ME_ReadFromRTFString(dwCookie: DWORD_PTR, lpBuff: LPBYTE, cb: LONG, pcb: *mut LONG) -> DWORD {
    let pStruct: *mut ME_RTFStringStreamStruct = dwCookie as *mut ME_RTFStringStreamStruct;
    let mut count: i32;

    count = min!(cb, (*pStruct).length - (*pStruct).pos);
    memmove(
        lpBuff as *mut core::ffi::c_void,
        (*pStruct).string.add((*pStruct).pos as usize) as *const core::ffi::c_void,
        count as usize,
    );
    (*pStruct).pos += count;
    *pcb = count;
    return 0;
}

unsafe extern "C" fn ME_StreamInRTFString(editor: *mut ME_TextEditor, selection: BOOL, string: *mut ::core::ffi::c_char) {
  let mut es: EDITSTREAM = core::mem::zeroed();
  let mut data: ME_RTFStringStreamStruct = core::mem::zeroed();

  data.string = string;
  data.length = strlen(string) as ::core::ffi::c_int;
  data.pos = 0;
  es.dwCookie = core::ptr::addr_of_mut!(data) as DWORD_PTR;
  es.pfnCallback = Some(ME_ReadFromRTFString);
  ME_StreamIn(
    editor,
    (SF_RTF | (if selection != 0 { SFF_SELECTION } else { 0 })) as DWORD,
    core::ptr::addr_of_mut!(es),
    (TRUE) as BOOL,
  );
}

unsafe extern "C" fn ME_FindText(
    editor: *mut ME_TextEditor,
    mut flags: DWORD,
    chrg: *const CHARRANGE,
    text: *const WCHAR,
    chrgText: *mut CHARRANGE,
) -> ::core::ffi::c_int {
    let nLen: ::core::ffi::c_int = lstrlenW(text as LPCWSTR) as ::core::ffi::c_int;
    let nTextLen: ::core::ffi::c_int = ME_GetTextLength(editor) as ::core::ffi::c_int;
    let mut nMin: ::core::ffi::c_int = 0;
    let mut nMax: ::core::ffi::c_int = 0;
    let mut cursor: ME_Cursor = ME_Cursor {
        para: ::core::ptr::null_mut::<ME_Paragraph>(),
        run: ::core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    let mut wLastChar: WCHAR = ' ' as i32 as WCHAR;

    WINE_TRACE!("flags==0x%08lx, chrg->cpMin==%ld, chrg->cpMax==%ld text==%s\n", flags, (*chrg).cpMin, (*chrg).cpMax, debugstr_w(text));
    if flags & !((FR_DOWN | FR_MATCHCASE | FR_WHOLEWORD) as DWORD) != 0 {
        WINE_FIXME!("Flags 0x%08lx not implemented\n", flags & !((FR_DOWN | FR_MATCHCASE | FR_WHOLEWORD) as DWORD));
    }

    nMin = (*chrg).cpMin as ::core::ffi::c_int;
    if (*chrg).cpMax == -(1) as LONG {
        nMax = nTextLen;
    } else {
        nMax = (if (*chrg).cpMax > nTextLen as LONG {
            nTextLen as LONG
        } else {
            (*chrg).cpMax
        }) as ::core::ffi::c_int;
    }

    /* In 1.0 emulation, if cpMax reaches end of text, add the FR_DOWN flag */
    if (*editor).bEmulateVersion10() != 0 && nMax == nTextLen {
        flags |= FR_DOWN as DWORD;
    }

    /* In 1.0 emulation, cpMin must always be no greater than cpMax */
    if (*editor).bEmulateVersion10() != 0 && nMax < nMin {
        if !chrgText.is_null() {
            (*chrgText).cpMin = -(1) as LONG;
            (*chrgText).cpMax = -(1) as LONG;
        }
        return -(1);
    }

    /* when searching up, if cpMin < cpMax, then instead of searching
     * on [cpMin,cpMax], we search on [0,cpMin], otherwise, search on
     * [cpMax, cpMin]. The exception is when cpMax is -1, in which
     * case, it is always bigger than cpMin.
     */
    if (*editor).bEmulateVersion10() == 0 && flags & FR_DOWN as DWORD == 0 {
        let mut nSwap: ::core::ffi::c_int = nMax;

        nMax = if nMin > nTextLen { nTextLen } else { nMin };
        if nMin < nSwap || (*chrg).cpMax == -(1) as LONG {
            nMin = 0;
        } else {
            nMin = nSwap;
        }
    }

    if nLen == 0 || nMin < 0 || nMax < 0 || nMax < nMin {
        if !chrgText.is_null() {
            (*chrgText).cpMax = -(1) as LONG;
            (*chrgText).cpMin = (*chrgText).cpMax;
        }
        return -(1);
    }

    if flags & FR_DOWN as DWORD != 0 {
        /* Forward search */
        /* If possible, find the character before where the search starts */
        if flags & FR_WHOLEWORD as DWORD != 0 && nMin != 0 {
            cursor_from_char_ofs(editor, nMin - 1, &raw mut cursor);
            wLastChar = *get_text(cursor.run, cursor.nOffset);
            ME_MoveCursorChars(
                editor,
                &raw mut cursor,
                1,
                (FALSE) as BOOL,
            );
        } else {
            cursor_from_char_ofs(editor, nMin, &raw mut cursor);
        }

        while !cursor.run.is_null()
            && ME_GetCursorOfs(&raw mut cursor) + nLen <= nMax
        {
            let mut run: *mut ME_Run = cursor.run;
            let mut nCurStart: ::core::ffi::c_int = cursor.nOffset;
            let mut nMatched: ::core::ffi::c_int = 0;

            while !run.is_null()
                && ME_CharCompare(
                    *get_text(run, nCurStart + nMatched),
                    *text.offset(nMatched as isize),
                    (flags & FR_MATCHCASE as DWORD) as ::core::ffi::c_int,
                ) != 0
            {
                if flags & FR_WHOLEWORD as DWORD != 0
                    && iswalnum(wLastChar as wint_t) != 0
                {
                    break;
                }

                nMatched += 1;
                if nMatched == nLen {
                    let mut next_run: *mut ME_Run = run;
                    let mut nNextStart: ::core::ffi::c_int = nCurStart;
                    let mut wNextChar: WCHAR = 0;

                    /* Check to see if next character is a whitespace */
                    if flags & FR_WHOLEWORD as DWORD != 0 {
                        if nCurStart + nMatched == (*run).len {
                            next_run = run_next_all_paras(run);
                            nNextStart = -nMatched;
                        }

                        if !next_run.is_null() {
                            wNextChar = *get_text(next_run, nNextStart + nMatched);
                        } else {
                            wNextChar = ' ' as i32 as WCHAR;
                        }

                        if iswalnum(wNextChar as wint_t) != 0 {
                            break;
                        }
                    }

                    cursor.nOffset += (*cursor.para).nCharOfs + (*cursor.run).nCharOfs;
                    if !chrgText.is_null() {
                        (*chrgText).cpMin = cursor.nOffset as LONG;
                        (*chrgText).cpMax = (cursor.nOffset + nLen) as LONG;
                    }
                    WINE_TRACE!("found at %d-%d\n", cursor.nOffset, cursor.nOffset + nLen);
                    return cursor.nOffset;
                }
                if nCurStart + nMatched == (*run).len {
                    run = run_next_all_paras(run);
                    nCurStart = -nMatched;
                }
            }
            if !run.is_null() {
                wLastChar = *get_text(run, nCurStart + nMatched);
            } else {
                wLastChar = ' ' as i32 as WCHAR;
            }

            cursor.nOffset += 1;
            if cursor.nOffset == (*cursor.run).len {
                if !run_next_all_paras(cursor.run).is_null() {
                    cursor.run = run_next_all_paras(cursor.run);
                    cursor.para = (*cursor.run).para as *mut ME_Paragraph;
                    cursor.nOffset = 0;
                } else {
                    cursor.run = ::core::ptr::null_mut::<ME_Run>();
                }
            }
        }
    } else {
        /* Backward search */
        /* If possible, find the character after where the search ends */
        if flags & FR_WHOLEWORD as DWORD != 0 && nMax < nTextLen - 1 {
            cursor_from_char_ofs(editor, nMax + 1, &raw mut cursor);
            wLastChar = *get_text(cursor.run, cursor.nOffset);
            ME_MoveCursorChars(
                editor,
                &raw mut cursor,
                -(1),
                (FALSE) as BOOL,
            );
        } else {
            cursor_from_char_ofs(editor, nMax, &raw mut cursor);
        }

        while !cursor.run.is_null()
            && ME_GetCursorOfs(&raw mut cursor) - nLen >= nMin
        {
            let mut run_0: *mut ME_Run = cursor.run;
            let mut para: *mut ME_Paragraph = cursor.para;
            let mut nCurEnd: ::core::ffi::c_int = cursor.nOffset;
            let mut nMatched_0: ::core::ffi::c_int = 0;

            if nCurEnd == 0 && !run_prev_all_paras(run_0).is_null() {
                run_0 = run_prev_all_paras(run_0);
                para = (*run_0).para as *mut ME_Paragraph;
                nCurEnd = (*run_0).len;
            }

            while !run_0.is_null()
                && ME_CharCompare(
                    *get_text(
                        run_0,
                        nCurEnd - nMatched_0 - 1,
                    ),
                    *text.offset((nLen - nMatched_0 - 1) as isize),
                    (flags & FR_MATCHCASE as DWORD) as ::core::ffi::c_int,
                ) != 0
            {
                if flags & FR_WHOLEWORD as DWORD != 0
                    && iswalnum(wLastChar as wint_t) != 0
                {
                    break;
                }

                nMatched_0 += 1;
                if nMatched_0 == nLen {
                    let mut prev_run: *mut ME_Run = run_0;
                    let mut nPrevEnd: ::core::ffi::c_int = nCurEnd;
                    let mut wPrevChar: WCHAR = 0;
                    let mut nStart: ::core::ffi::c_int;

                    /* Check to see if previous character is a whitespace */
                    if flags & FR_WHOLEWORD as DWORD != 0 {
                        if nPrevEnd - nMatched_0 == 0 {
                            prev_run = run_prev_all_paras(run_0);
                            if !prev_run.is_null() {
                                nPrevEnd = (*prev_run).len + nMatched_0;
                            }
                        }

                        if !prev_run.is_null() {
                            wPrevChar = *get_text(
                                prev_run,
                                nPrevEnd - nMatched_0 - 1,
                            );
                        } else {
                            wPrevChar = ' ' as i32 as WCHAR;
                        }

                        if iswalnum(wPrevChar as wint_t) != 0 {
                            break;
                        }
                    }

                    nStart = (*para).nCharOfs + (*run_0).nCharOfs + nCurEnd - nMatched_0;
                    if !chrgText.is_null() {
                        (*chrgText).cpMin = nStart as LONG;
                        (*chrgText).cpMax = (nStart + nLen) as LONG;
                    }
                    WINE_TRACE!("found at %d-%d\n", nStart, nStart + nLen);
                    return nStart;
                }
                if nCurEnd - nMatched_0 == 0 {
                    if !run_prev_all_paras(run_0).is_null() {
                        run_0 = run_prev_all_paras(run_0);
                        para = (*run_0).para as *mut ME_Paragraph;
                    }
                    nCurEnd = (*run_0).len + nMatched_0;
                }
            }
            if !run_0.is_null() {
                wLastChar = *get_text(
                    run_0,
                    nCurEnd - nMatched_0 - 1,
                );
            } else {
                wLastChar = ' ' as i32 as WCHAR;
            }

            cursor.nOffset -= 1;
            if cursor.nOffset < 0 {
                if !run_prev_all_paras(cursor.run).is_null() {
                    cursor.run = run_prev_all_paras(cursor.run);
                    cursor.para = (*cursor.run).para as *mut ME_Paragraph;
                    cursor.nOffset = (*cursor.run).len;
                } else {
                    cursor.run = ::core::ptr::null_mut::<ME_Run>();
                }
            }
        }
    }

    WINE_TRACE!("not found\n");
    if !chrgText.is_null() {
        (*chrgText).cpMin = -(1) as LONG;
        (*chrgText).cpMax = (*chrgText).cpMin;
    }
    return -(1);
}

unsafe extern "C" fn ME_GetTextEx(
    mut editor: *mut ME_TextEditor,
    mut ex: *mut GETTEXTEX,
    mut pText: LPARAM,
) -> ::core::ffi::c_int {
    let mut nChars: ::core::ffi::c_int = 0;
    let mut start: ME_Cursor = core::mem::zeroed::<ME_Cursor>();

    if (*ex).cb == 0 || pText == 0 {
        return 0 as ::core::ffi::c_int;
    }

    if ((*ex).flags & (!(GT_SELECTION | GT_USECRLF) as DWORD)) != 0 {
        FIXME!(
            "GETTEXTEX flags 0x%08lx not supported\n",
            (*ex).flags & (!(GT_SELECTION | GT_USECRLF) as DWORD)
        );
    }

    if ((*ex).flags & (GT_SELECTION as DWORD)) != 0 {
        let mut from: LONG = 0;
        let mut to: LONG = 0;
        let mut nStartCur: ::core::ffi::c_int = ME_GetSelectionOfs(
            editor,
            core::ptr::addr_of_mut!(from),
            core::ptr::addr_of_mut!(to),
        );
        start = *(*editor).pCursors.offset(nStartCur as isize);
        nChars = (to - from) as ::core::ffi::c_int;
    } else {
        ME_SetCursorToStart(editor, core::ptr::addr_of_mut!(start));
        nChars = INT_MAX as ::core::ffi::c_int;
    }

    if (*ex).codepage == CP_UNICODE as UINT {
        return ME_GetTextW(
            editor,
            pText as LPWSTR,
            ((*ex).cb as usize)
                .wrapping_div(core::mem::size_of::<WCHAR>() as usize)
                .wrapping_sub(1 as usize) as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(start),
            nChars,
            ((*ex).flags & (GT_USECRLF as DWORD)) as BOOL,
            FALSE as BOOL,
        );
    } else {
        // potentially each char may be a CR, why calculate the exact value with O(N) when
        // we can just take a bigger buffer? :)
        // The above assumption still holds with CR/LF counters, since CR->CRLF expansion
        // occurs only in richedit 2.0 mode, in which line breaks have only one CR
        let mut crlfmul: ::core::ffi::c_int = if ((*ex).flags & (GT_USECRLF as DWORD)) != 0 {
            2 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
        let mut buflen: DWORD = 0;
        let mut buffer: LPWSTR = core::ptr::null_mut::<WCHAR>();
        let mut rc: LRESULT = 0;

        buflen = min!(
            (crlfmul * nChars) as DWORD,
            (*ex).cb.wrapping_sub(1 as DWORD),
        );
        buffer = malloc(
            (buflen.wrapping_add(1 as DWORD) as size_t)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
        ) as LPWSTR;

        nChars = ME_GetTextW(
            editor,
            buffer as *mut WCHAR,
            buflen as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(start),
            nChars,
            ((*ex).flags & (GT_USECRLF as DWORD)) as BOOL,
            FALSE as BOOL,
        );

        rc = WideCharToMultiByte(
            (*ex).codepage,
            0 as DWORD,
            buffer as LPCWSTR,
            nChars + 1 as ::core::ffi::c_int,
            pText as LPSTR,
            (*ex).cb as ::core::ffi::c_int,
            (*ex).lpDefaultChar,
            (*ex).lpUsedDefChar,
        ) as LRESULT;
        if rc != 0 {
            rc -= 1; // do not count 0 terminator
        }

        free(buffer as *mut ::core::ffi::c_void);
        return rc as ::core::ffi::c_int;
    }
}

unsafe extern "C" fn get_text_range(
    mut editor: *mut ME_TextEditor,
    mut buffer: *mut WCHAR,
    mut start: *const ME_Cursor,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if buffer.is_null() {
        return 0;
    }
    return ME_GetTextW(editor, buffer, (INT_MAX as i32), start, len, (FALSE) as BOOL, (FALSE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn set_selection(
    mut editor: *mut ME_TextEditor,
    mut to: ::core::ffi::c_int,
    mut from: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut end: ::core::ffi::c_int = 0;
    WINE_TRACE!("%d - %d\n", to, from);
    if (*editor).bHideSelection == 0 {
        ME_InvalidateSelection(editor);
    }
    end = set_selection_cursors(editor, to, from);
    editor_ensure_visible(
        editor,
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
    );
    if (*editor).bHideSelection == 0 {
        ME_InvalidateSelection(editor);
    }
    update_caret(editor);
    ME_Repaint(editor);
    ME_SendSelChange(editor);
    return end;
}

unsafe extern "system" fn ME_ReadFromHGLOBALUnicode(
    mut dwCookie: DWORD_PTR,
    mut lpBuff: LPBYTE,
    mut cb: LONG,
    mut pcb: *mut LONG,
) -> DWORD {
    let mut pData: *mut ME_GlobalDestStruct = dwCookie as *mut ME_GlobalDestStruct;
    let mut i: ::core::ffi::c_int = 0;
    let mut pSrc: *mut WORD = ::core::ptr::null_mut::<WORD>();
    let mut pDest: *mut WORD = ::core::ptr::null_mut::<WORD>();
    cb = cb >> 1;
    pDest = lpBuff as *mut WORD;
    pSrc = GlobalLock((*pData).hData) as *mut WORD;
    i = 0;
    while (i as LONG) < cb
        && *pSrc.offset(((*pData).nLength + i) as isize) as ::core::ffi::c_int != 0
    {
        *pDest.offset(i as isize) = *pSrc.offset(((*pData).nLength + i) as isize);
        i += 1;
    }
    (*pData).nLength += i;
    *pcb = (2 * i) as LONG;
    GlobalUnlock((*pData).hData);
    return 0;
}

unsafe extern "system" fn ME_ReadFromHGLOBALRTF(
    dwCookie: DWORD_PTR,
    lpBuff: LPBYTE,
    cb: LONG,
    pcb: *mut LONG,
) -> DWORD {
    let mut pData: *mut ME_GlobalDestStruct = dwCookie as *mut ME_GlobalDestStruct;
    let mut i: ::core::ffi::c_int = 0;
    let mut pSrc: *mut BYTE = core::ptr::null_mut();
    let mut pDest: *mut BYTE = core::ptr::null_mut();

    pDest = lpBuff as *mut BYTE;
    pSrc = GlobalLock((*pData).hData) as *mut BYTE;
    i = 0;
    while (i as LONG) < cb && *pSrc.offset(((*pData).nLength + i) as isize) as ::core::ffi::c_int != 0 {
        *pDest.offset(i as isize) = *pSrc.offset(((*pData).nLength + i) as isize);
        i += 1;
    }
    (*pData).nLength += i;
    *pcb = i as LONG;
    GlobalUnlock((*pData).hData);
    return 0;
}

unsafe extern "C" fn paste_rtf(editor: *mut ME_TextEditor, fmt: *mut FORMATETC, med: *mut STGMEDIUM) -> HRESULT {
    let mut es: EDITSTREAM = core::mem::zeroed();
    let mut gds: ME_GlobalDestStruct = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    gds.hData = (*med).__bindgen_anon_1.hGlobal;
    gds.nLength = 0;
    es.dwCookie = core::ptr::addr_of_mut!(gds) as DWORD_PTR;
    es.pfnCallback = Some(ME_ReadFromHGLOBALRTF);
    hr = if ME_StreamIn(
        editor,
        (SF_RTF | SFF_SELECTION) as DWORD,
        core::ptr::addr_of_mut!(es),
        (FALSE) as BOOL,
    ) == 0 as LRESULT
    {
        E_FAIL
    } else {
        S_OK
    };
    ReleaseStgMedium(med as LPSTGMEDIUM);
    return hr;
}

unsafe extern "C" fn paste_text(editor: *mut ME_TextEditor, fmt: *mut FORMATETC, med: *mut STGMEDIUM) -> HRESULT {
    let mut es: EDITSTREAM = _editstream {
        dwCookie: 0,
        dwError: 0,
        pfnCallback: None,
    };
    let mut gds: ME_GlobalDestStruct = tagME_GlobalDestStruct {
        hData: core::ptr::null_mut::<core::ffi::c_void>(),
        nLength: 0,
    };
    let mut hr: HRESULT = 0;
    gds.hData = (*med).__bindgen_anon_1.hGlobal;
    gds.nLength = 0;
    es.dwCookie = core::ptr::addr_of_mut!(gds) as DWORD_PTR;
    es.pfnCallback = Some(ME_ReadFromHGLOBALUnicode);
    hr = if ME_StreamIn(
        editor,
        SF_TEXT | SF_UNICODE | SFF_SELECTION,
        core::ptr::addr_of_mut!(es),
        (FALSE) as BOOL,
    ) == 0
    {
        E_FAIL
    } else {
        S_OK
    };
    ReleaseStgMedium(med as LPSTGMEDIUM);
    return hr;
}

unsafe extern "C" fn paste_emf(editor: *mut ME_TextEditor, fmt: *mut FORMATETC, med: *mut STGMEDIUM) -> HRESULT {
    let mut hr: HRESULT;
    let mut sz: SIZEL = SIZEL { cx: 0, cy: 0 };

    hr = insert_static_object(editor, (*med).__bindgen_anon_1.hEnhMetaFile, core::ptr::null_mut(), &mut sz);
    if hr >= 0 {
        ME_CommitUndo(editor);
        ME_UpdateRepaint(editor, (FALSE) as BOOL);
    } else {
        ReleaseStgMedium(med);
    }

    return hr;
}

unsafe extern "C" fn init_paste_formats() {
    let mut format: *mut paste_format = ::core::ptr::null_mut::<paste_format>();
    static mut done: i32 = 0;
    if done == 0 {
        format = core::ptr::addr_of_mut!(paste_formats) as *mut paste_format;
        while (*format).fmt.cfFormat != 0 {
            if !(*format).name.is_null() {
                (*format).fmt.cfFormat =
                    RegisterClipboardFormatW((*format).name as LPCWSTR) as CLIPFORMAT;
            }
            format = format.offset(1);
        }
        done = 1;
    }
}

unsafe extern "C" fn paste_special(
    editor: *mut ME_TextEditor,
    mut cf: UINT,
    ps: *mut REPASTESPECIAL,
    check_only: BOOL,
) -> BOOL {
    let mut hr: HRESULT;
    let mut med: STGMEDIUM = core::mem::zeroed();
    let mut format: *mut paste_format;
    let mut data: *mut IDataObject = core::ptr::null_mut();

    /* Protect read-only edit control from modification */
    if ((*editor).props & TXTBIT_READONLY) != 0 {
        if check_only == 0 {
            editor_beep(editor, MB_ICONERROR);
        }
        return (FALSE) as BOOL;
    }

    init_paste_formats();

    if !ps.is_null() && (*ps).dwAspect != DVASPECT_CONTENT {
        FIXME!("Ignoring aspect %lx\n", (*ps).dwAspect);
    }

    hr = OleGetClipboard(core::ptr::addr_of_mut!(data));
    if hr != S_OK {
        return (FALSE) as BOOL;
    }

    if cf == CF_TEXT {
        cf = CF_UNICODETEXT;
    }

    hr = S_FALSE;
    'done: {
        format = core::ptr::addr_of_mut!(paste_formats) as *mut paste_format;
        'fmt_loop: while (*format).fmt.cfFormat != 0 {
            'next: {
                if cf != 0 && cf != (*format).fmt.cfFormat as UINT {
                    break 'next;
                }
                hr = IDataObject_QueryGetData(data, core::ptr::addr_of_mut!((*format).fmt));
                if hr == S_OK {
                    if check_only == 0 {
                        hr = IDataObject_GetData(
                            data,
                            core::ptr::addr_of_mut!((*format).fmt),
                            core::ptr::addr_of_mut!(med),
                        );
                        if hr != S_OK {
                            break 'done;
                        }
                        hr = (*format).paste.unwrap_unchecked()(
                            editor,
                            core::ptr::addr_of_mut!((*format).fmt),
                            core::ptr::addr_of_mut!(med),
                        );
                    }
                    break 'fmt_loop;
                }
            }
            format = format.offset(1);
        }
    }

    IDataObject_Release(data);

    (hr == S_OK) as BOOL
}

unsafe extern "C" fn editor_copy(
    mut editor: *mut ME_TextEditor,
    mut start: *mut ME_Cursor,
    mut chars: ::core::ffi::c_int,
    mut data_out: *mut *mut IDataObject,
) -> HRESULT {
    let mut data: *mut IDataObject = ::core::ptr::null_mut::<IDataObject>();
    let mut hr: HRESULT = S_OK;
    if !(*editor).lpOleCallback.is_null() {
        let mut range: CHARRANGE = _charrange { cpMin: 0, cpMax: 0 };
        range.cpMin = ME_GetCursorOfs(start) as LONG;
        range.cpMax = range.cpMin + chars as LONG;
        hr = IRichEditOleCallback_GetClipboardData(
            (*editor).lpOleCallback as *mut IRichEditOleCallback,
            &raw mut range,
            RECO_COPY as DWORD,
            &raw mut data,
        );
    }
    if hr < 0 || data.is_null() {
        hr = ME_GetDataObject(editor, start, chars, &raw mut data);
    }
    if hr >= 0 {
        if !data_out.is_null() {
            *data_out = data;
        } else {
            hr = OleSetClipboard(data as LPDATAOBJECT);
            IDataObject_Release(data);
        }
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn editor_copy_or_cut(
    mut editor: *mut ME_TextEditor,
    mut cut: BOOL,
    mut start: *mut ME_Cursor,
    mut count: ::core::ffi::c_int,
    mut data_out: *mut *mut IDataObject,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    if cut != 0 && ((*editor).props & (TXTBIT_READONLY as DWORD)) != 0 {
        return E_ACCESSDENIED;
    }
    hr = editor_copy(editor, start, count, data_out);
    if (hr >= 0) && cut != 0 {
        ME_InternalDeleteText(editor, start, count, (FALSE) as BOOL);
        ME_CommitUndo(editor);
        ME_UpdateRepaint(editor, (TRUE) as BOOL);
    }
    return hr;
}

unsafe extern "C" fn copy_or_cut(editor: *mut ME_TextEditor, cut: BOOL) -> BOOL {
    let mut hr: HRESULT = 0;
    let mut offs: LONG = 0;
    let mut count: LONG = 0;
    let start_cursor: ::core::ffi::c_int = ME_GetSelectionOfs(
        editor,
        core::ptr::addr_of_mut!(offs),
        core::ptr::addr_of_mut!(count),
    );
    let sel_start: *mut ME_Cursor = (*editor).pCursors.offset(start_cursor as isize) as *mut ME_Cursor;

    if (*editor).password_char != 0 {
        return (FALSE) as BOOL;
    }

    count -= offs;
    hr = editor_copy_or_cut(
        editor,
        cut,
        sel_start,
        count as ::core::ffi::c_int,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        editor_beep(editor, MB_ICONERROR as UINT);
    }

    return (hr >= 0) as ::core::ffi::c_int;
}

unsafe extern "C" fn ME_UpdateSelectionLinkAttribute(editor: *mut ME_TextEditor) {
    let mut start_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut end_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut from: *mut ME_Cursor = core::ptr::null_mut();
    let mut to: *mut ME_Cursor = core::ptr::null_mut();
    let mut start: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };
    let mut num_chars: i32 = 0;

    if (*editor).AutoURLDetect_bEnable == 0 {
        return;
    }

    ME_GetSelection(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));

    /* Find paragraph previous to the one that contains start cursor */
    start_para = (*from).para;
    if !para_prev(start_para).is_null() {
        start_para = para_prev(start_para);
    }

    /* Find paragraph that contains end cursor */
    end_para = para_next((*to).para);

    start.para = start_para;
    start.run = para_first_run(start_para);
    start.nOffset = 0;
    num_chars = (*end_para).nCharOfs - (*start_para).nCharOfs;

    ME_UpdateLinkAttribute(editor, core::ptr::addr_of_mut!(start), num_chars);
}

unsafe extern "C" fn handle_enter(editor: *mut ME_TextEditor) -> BOOL {
    let mut shift_is_down: BOOL = (GetKeyState((VK_SHIFT as i32)) as BOOL) & 0x8000;

    if (*editor).props & TXTBIT_MULTILINE != 0 {
        let mut cursor: ME_Cursor = *(*editor).pCursors.offset(0 as isize);
        let mut para: *mut ME_Paragraph = cursor.para;
        let mut from: LONG = 0;
        let mut to: LONG = 0;
        let mut style: *mut ME_Style = core::ptr::null_mut();
        let mut eop_style: *mut ME_Style = core::ptr::null_mut();

        if (*editor).props & TXTBIT_READONLY != 0 {
            editor_beep(editor, MB_ICONERROR);
            return (TRUE) as BOOL;
        }

        ME_GetSelectionOfs(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));
        if (*editor).nTextLimit as LONG > ME_GetTextLength(editor) as LONG - (to - from) {
            if (*editor).bEmulateVersion10() == 0 {
                if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
                    /* Add a new table row after this row. */
                    para = table_append_row(editor, para);
                    para = para_next(para);
                    (*(*editor).pCursors.offset(0 as isize)).para = para;
                    (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
                    (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                    *(*editor).pCursors.offset(1 as isize) =
                        *(*editor).pCursors.offset(0 as isize);
                    ME_CommitUndo(editor);
                    ME_UpdateRepaint(editor, (FALSE) as BOOL);
                    return (TRUE) as BOOL;
                } else if para == (*(*editor).pCursors.offset(1 as isize)).para
                    && cursor.nOffset + (*cursor.run).nCharOfs == 0
                    && !para_prev(para).is_null()
                    && (*para_prev(para)).nFlags & (MEPF_ROWSTART as i32) != 0
                    && (*para_prev(para)).nCharOfs == 0
                {
                    /* Insert a newline before the table. */
                    para = para_prev(para);
                    (*para).nFlags &= (!MEPF_ROWSTART as ::core::ffi::c_int) as i32;
                    (*(*editor).pCursors.offset(0 as isize)).para = para;
                    (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
                    *(*editor).pCursors.offset(1 as isize) =
                        *(*editor).pCursors.offset(0 as isize);
                    ME_InsertTextFromCursor(
                        editor,
                        0,
                        RUSTCONV_WSTR_43C66C260828.as_ptr(),
                        1,
                        (*(*(*editor).pCursors.offset(0 as isize)).run).style,
                    );
                    para = editor_first_para(editor);
                    editor_set_default_para_fmt(editor, core::ptr::addr_of_mut!((*para).fmt));
                    (*para).nFlags = 0;
                    para_mark_rewrap(editor, para);
                    (*(*editor).pCursors.offset(0 as isize)).para = para;
                    (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
                    *(*editor).pCursors.offset(1 as isize) =
                        *(*editor).pCursors.offset(0 as isize);
                    (*para_next(para)).nFlags |= (MEPF_ROWSTART as i32);
                    ME_CommitCoalescingUndo(editor);
                    ME_UpdateRepaint(editor, (FALSE) as BOOL);
                    return (TRUE) as BOOL;
                }
            } else {
                let mut para: *mut ME_Paragraph = cursor.para;
                if para_in_table(para) != 0 {
                    if (*cursor.run).nFlags & (MERF_ENDPARA as i32) != 0 {
                        if from == to {
                            ME_ContinueCoalescingTransaction(editor);
                            para = table_append_row(editor, para);
                            (*(*editor).pCursors.offset(0 as isize)).para = para;
                            (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
                            (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                            *(*editor).pCursors.offset(1 as isize) =
                                *(*editor).pCursors.offset(0 as isize);
                            ME_CommitCoalescingUndo(editor);
                            ME_UpdateRepaint(editor, (FALSE) as BOOL);
                            return (TRUE) as BOOL;
                        }
                    } else {
                        ME_ContinueCoalescingTransaction(editor);
                        if (*cursor.run).nCharOfs + cursor.nOffset == 0
                            && para_prev(para) != core::ptr::null_mut()
                            && !(para_in_table(para_prev(para)) == 0) == false
                        {
                            /* Insert newline before table */
                            cursor.run = para_end_run(para_prev(para));
                            if !cursor.run.is_null() {
                                (*(*editor).pCursors.offset(0 as isize)).run = cursor.run;
                                (*(*editor).pCursors.offset(0 as isize)).para = para_prev(para);
                            }
                            (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                            *(*editor).pCursors.offset(1 as isize) =
                                *(*editor).pCursors.offset(0 as isize);
                            ME_InsertTextFromCursor(
                                editor,
                                0,
                                RUSTCONV_WSTR_43C66C260828.as_ptr(),
                                1,
                                (*(*(*editor).pCursors.offset(0 as isize)).run).style,
                            );
                        } else {
                            *(*editor).pCursors.offset(1 as isize) =
                                *(*editor).pCursors.offset(0 as isize);
                            para = table_append_row(editor, para);
                            (*(*editor).pCursors.offset(0 as isize)).para = para;
                            (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
                            (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                            *(*editor).pCursors.offset(1 as isize) =
                                *(*editor).pCursors.offset(0 as isize);
                        }
                        ME_CommitCoalescingUndo(editor);
                        ME_UpdateRepaint(editor, (FALSE) as BOOL);
                        return (TRUE) as BOOL;
                    }
                }
            }

            style = style_get_insert_style(editor, (*editor).pCursors);

            /* Normally the new eop style is the insert style, however in a list it is copied from the existing
            eop style (this prevents the list label style changing when the new eop is inserted).
            No extra ref is taken here on eop_style. */
            if (*para).fmt.wNumbering != 0 {
                eop_style = (*(*para).eop_run).style;
            } else {
                eop_style = style;
            }
            ME_ContinueCoalescingTransaction(editor);
            if shift_is_down != 0 {
                ME_InsertEndRowFromCursor(editor, 0);
            } else if (*editor).bEmulateVersion10() == 0 {
                ME_InsertTextFromCursor(
                    editor,
                    0,
                    RUSTCONV_WSTR_43C66C260828.as_ptr(),
                    1,
                    eop_style,
                );
            } else {
                ME_InsertTextFromCursor(
                    editor,
                    0,
                    RUSTCONV_WSTR_80E09B2F645F.as_ptr(),
                    2,
                    eop_style,
                );
            }
            ME_CommitCoalescingUndo(editor);
            SetCursor(core::ptr::null_mut());

            ME_UpdateSelectionLinkAttribute(editor);
            ME_UpdateRepaint(editor, (FALSE) as BOOL);
            ME_SaveTempStyle(editor, style); /* set the temp insert style for the new para */
            ME_ReleaseStyle(style);
        }
        return (TRUE) as BOOL;
    }
    return FALSE;
}

unsafe extern "C" fn ME_KeyDown(editor: *mut ME_TextEditor, nKey: WORD) -> BOOL {
    let ctrl_is_down: BOOL = (GetKeyState((VK_CONTROL as i32)) as BOOL) & 0x8000;
    let shift_is_down: BOOL = (GetKeyState((VK_SHIFT as i32)) as BOOL) & 0x8000;

    if (*editor).bMouseCaptured != 0 {
        return (FALSE) as BOOL;
    }
    if (nKey as ::core::ffi::c_int) != (VK_SHIFT as i32)
        && (nKey as ::core::ffi::c_int) != (VK_CONTROL as i32)
        && (nKey as ::core::ffi::c_int) != (VK_MENU as i32)
    {
        (*editor).nSelectionType = stPosition;
    }

    match (nKey as ::core::ffi::c_int) as u32 {
        VK_LEFT | VK_RIGHT | VK_HOME | VK_END => {
            (*editor).nUDArrowX = -1;
            ME_CommitUndo(editor);
            ME_ArrowKey(editor, (nKey) as _, shift_is_down, ctrl_is_down);
            return (TRUE) as BOOL;
        }
        VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT => {
            ME_CommitUndo(editor);
            ME_ArrowKey(editor, (nKey) as _, shift_is_down, ctrl_is_down);
            return (TRUE) as BOOL;
        }
        VK_BACK | VK_DELETE => {
            (*editor).nUDArrowX = -1;
            if ((*editor).props & TXTBIT_READONLY) != 0 {
                return (FALSE) as BOOL;
            }
            if ME_IsSelection(editor) != 0 {
                ME_DeleteSelection(editor);
                ME_CommitUndo(editor);
            } else if (nKey as ::core::ffi::c_int) == (VK_DELETE as i32) {
                ME_DeleteTextAtCursor(editor, 1, 1);
                ME_CommitUndo(editor);
            } else if ME_ArrowKey(editor, (VK_LEFT as i32), (FALSE) as BOOL, (FALSE) as BOOL) != 0 {
                let mut bDeletionSucceeded: BOOL = 0;
                ME_ContinueCoalescingTransaction(editor);
                bDeletionSucceeded = ME_DeleteTextAtCursor(editor, 1, 1);
                if bDeletionSucceeded == 0 && (*editor).bEmulateVersion10() == 0 {
                    ME_ArrowKey(editor, (VK_RIGHT as i32), (FALSE) as BOOL, (FALSE) as BOOL);
                }
                ME_CommitCoalescingUndo(editor);
            } else {
                return (TRUE) as BOOL;
            }
            table_move_from_row_start(editor);
            ME_UpdateSelectionLinkAttribute(editor);
            ME_UpdateRepaint(editor, (FALSE) as BOOL);
            ME_SendRequestResize(editor, (FALSE) as BOOL);
            return (TRUE) as BOOL;
        }
        VK_RETURN => {
            if (*editor).bEmulateVersion10() == 0 {
                return handle_enter(editor);
            }
        }
        65 => {
            if ctrl_is_down != 0 {
                set_selection(editor, 0, -1);
                return TRUE;
            }
        }
        86 => {
            if ctrl_is_down != 0 {
                return paste_special(
                    editor,
                    0,
                    ::core::ptr::null_mut::<REPASTESPECIAL>(),
                    (FALSE) as BOOL,
                );
            }
        }
        67 | 88 => {
            if ctrl_is_down != 0 {
                return copy_or_cut(
                    editor,
                    ((nKey as ::core::ffi::c_int) == ('X' as i32)) as BOOL,
                );
            }
        }
        90 => {
            if ctrl_is_down != 0 {
                ME_Undo(editor);
                return TRUE;
            }
        }
        89 => {
            if ctrl_is_down != 0 {
                ME_Redo(editor);
                return TRUE;
            }
        }
        _ => {
            if (nKey as ::core::ffi::c_int) != (VK_SHIFT as i32)
                && (nKey as ::core::ffi::c_int) != (VK_CONTROL as i32)
                && (nKey as ::core::ffi::c_int) != 0
                && (nKey as ::core::ffi::c_int) != (VK_MENU as i32)
            {
                (*editor).nUDArrowX = -1;
            }
            if ctrl_is_down != 0 {
                if (nKey as ::core::ffi::c_int) == ('W' as i32) {
                    let mut chf: CHARFORMAT2W = core::mem::zeroed();
                    let mut buf: [::core::ffi::c_char; 2048] = [0; 2048];
                    chf.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;

                    ME_GetSelectionCharFormat(editor, core::ptr::addr_of_mut!(chf));
                    ME_DumpStyleToBuf(core::ptr::addr_of_mut!(chf), buf.as_mut_ptr());
                    MessageBoxA(
                        ::core::ptr::null_mut::<HWND__>(),
                        buf.as_mut_ptr() as LPCSTR,
                        b"Style dump\0".as_ptr() as LPCSTR,
                        MB_OK,
                    );
                }
                if (nKey as ::core::ffi::c_int) == ('Q' as i32) {
                    ME_CheckCharOffsets(editor);
                }
            }
        }
    }
    return FALSE;
}

unsafe extern "C" fn handle_wm_char(
    mut editor: *mut ME_TextEditor,
    mut wstr: WCHAR,
    mut flags: LPARAM,
) -> LRESULT {
    if (*editor).bMouseCaptured != 0 {
        return 0 as LRESULT;
    }
    if (*editor).props & TXTBIT_READONLY as DWORD != 0 {
        editor_beep(editor, MB_ICONERROR as UINT);
        return 0 as LRESULT;
    }
    if (*editor).bEmulateVersion10() != 0 && wstr as ::core::ffi::c_int == '\r' as i32 {
        handle_enter(editor);
    }
    if wstr as ::core::ffi::c_uint >= ' ' as i32 as ::core::ffi::c_uint
        || wstr as ::core::ffi::c_int == '\t' as i32
    {
        let mut cursor: ME_Cursor = *(*editor).pCursors.offset(0 as isize);
        let mut para: *mut ME_Paragraph = cursor.para;
        let mut from: LONG = 0;
        let mut to: LONG = 0;
        let mut ctrl_is_down: BOOL =
            (GetKeyState((VK_CONTROL as i32)) as BOOL) & (0x8000 as BOOL);
        ME_GetSelectionOfs(editor, &raw mut from, &raw mut to);
        if wstr as ::core::ffi::c_int == '\t' as i32
            && !(ctrl_is_down != 0 && (*editor).bEmulateVersion10() == 0)
        {
            let mut selected_row: BOOL = FALSE as BOOL;

            if ME_IsSelection(editor) != 0
                && (*cursor.run).nCharOfs + cursor.nOffset == 0
                && to
                    == ME_GetCursorOfs(
                        (*editor).pCursors.offset(0 as isize)
                            as *mut ME_Cursor,
                    ) as LONG
                && !para_prev(para).is_null()
            {
                para = para_prev(para);
                selected_row = TRUE as BOOL;
            }
            if para_in_table(para) != 0 {
                table_handle_tab(editor, selected_row);
                ME_CommitUndo(editor);
                return 0 as LRESULT;
            }
        } else if (*editor).bEmulateVersion10() == 0 {
            if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
                if from == to {
                    para = para_next(para);
                    if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
                        para = para_next(para);
                    }
                    (*(*editor).pCursors.offset(0 as isize)).para = para;
                    (*(*editor).pCursors.offset(0 as isize)).run =
                        para_first_run(para);
                    (*(*editor).pCursors.offset(0 as isize)).nOffset =
                        0;
                    *(*editor).pCursors.offset(1 as isize) =
                        *(*editor).pCursors.offset(0 as isize);
                }
            }
        } else if para_in_table(para) != 0
            && (*cursor.run).nFlags & (MERF_ENDPARA as i32) != 0
            && from == to
        {
            editor_beep(editor, (1 as u32).wrapping_neg() as UINT);
            return 0 as LRESULT;
        }
        if (*editor).nTextLimit as LONG
            > ME_GetTextLength(editor) as LONG - (to - from)
        {
            let mut style: *mut ME_Style =
                style_get_insert_style(editor, (*editor).pCursors);
            ME_ContinueCoalescingTransaction(editor);
            ME_InsertTextFromCursor(
                editor,
                0,
                &raw mut wstr,
                1,
                style,
            );
            ME_ReleaseStyle(style);
            ME_CommitCoalescingUndo(editor);
            ITextHost_TxSetCursor!(
                (*editor).texthost,
                core::ptr::null_mut(),
                FALSE,
            );
        }

        ME_UpdateSelectionLinkAttribute(editor);
        ME_UpdateRepaint(editor, (FALSE) as BOOL);
    }
    return 0 as LRESULT;
}

unsafe extern "C" fn ME_CalculateClickCount(
    mut editor: *mut ME_TextEditor,
    mut msg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
) -> ::core::ffi::c_int {
    static mut clickNum: ::core::ffi::c_int = 0;
    if msg < WM_MOUSEFIRST as UINT || msg > WM_MOUSELAST as UINT {
        return 0;
    }

    if (msg == WM_LBUTTONDBLCLK as UINT)
        || (msg == WM_RBUTTONDBLCLK as UINT)
        || (msg == WM_MBUTTONDBLCLK as UINT)
        || (msg == WM_XBUTTONDBLCLK as UINT)
    {
        msg = msg.wrapping_sub((WM_LBUTTONDBLCLK - WM_LBUTTONDOWN) as UINT);
    }

    if (msg == WM_LBUTTONDOWN as UINT)
        || (msg == WM_RBUTTONDOWN as UINT)
        || (msg == WM_MBUTTONDOWN as UINT)
        || (msg == WM_XBUTTONDOWN as UINT)
    {
        static mut prevClickMsg: MSG = tagMSG {
            hwnd: ::core::ptr::null_mut(),
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt: tagPOINT { x: 0, y: 0 },
        };
        let mut clickMsg: MSG = tagMSG {
            hwnd: ::core::ptr::null_mut(),
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt: tagPOINT { x: 0, y: 0 },
        };
        /* Compare the editor instead of the hwnd so that the this
         * can still be done for windowless richedit controls. */
        clickMsg.hwnd = editor as HWND;
        clickMsg.message = msg;
        clickMsg.wParam = wParam;
        clickMsg.lParam = lParam;
        clickMsg.time = GetMessageTime() as DWORD;
        clickMsg.pt.x = LOWORD!(lParam as DWORD) as ::core::ffi::c_short as LONG;
        clickMsg.pt.y = HIWORD!(lParam as DWORD) as ::core::ffi::c_short as LONG;
        if (clickNum != 0)
            && (clickMsg.message == prevClickMsg.message)
            && (clickMsg.hwnd == prevClickMsg.hwnd)
            && (clickMsg.wParam == prevClickMsg.wParam)
            && (clickMsg.time.wrapping_sub(prevClickMsg.time) < GetDoubleClickTime() as DWORD)
            && (abs((clickMsg.pt.x - prevClickMsg.pt.x) as ::core::ffi::c_int)
                < GetSystemMetrics(36 /* SM_CXDOUBLECLK */) / 2)
            && (abs((clickMsg.pt.y - prevClickMsg.pt.y) as ::core::ffi::c_int)
                < GetSystemMetrics(37 /* SM_CYDOUBLECLK */) / 2)
        {
            clickNum += 1;
        } else {
            clickNum = 1;
        }
        prevClickMsg = clickMsg;
    } else {
        return 0;
    }
    return clickNum;
}

unsafe extern "C" fn is_link(run: *mut ME_Run) -> BOOL {
    return ((((*(*run).style).fmt.dwMask & (CFM_LINK as DWORD)) != 0)
        && (((*(*run).style).fmt.dwEffects & (CFE_LINK as DWORD)) != 0))
        as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn editor_set_cursor(editor: *mut ME_TextEditor, x: i32, y: i32) {
    let mut pos: ME_Cursor = core::mem::zeroed();
    static mut cursor_arrow: HCURSOR = core::ptr::null_mut();
    static mut cursor_hand: HCURSOR = core::ptr::null_mut();
    static mut cursor_ibeam: HCURSOR = core::ptr::null_mut();
    static mut cursor_reverse: HCURSOR = core::ptr::null_mut();
    let mut cursor: HCURSOR;

    if cursor_arrow.is_null() {
        cursor_arrow = LoadCursorW(core::ptr::null_mut(), MAKEINTRESOURCEW!(IDC_ARROW));
        cursor_hand = LoadCursorW(core::ptr::null_mut(), MAKEINTRESOURCEW!(IDC_HAND));
        cursor_ibeam = LoadCursorW(core::ptr::null_mut(), MAKEINTRESOURCEW!(IDC_IBEAM));
        cursor_reverse = LoadCursorW(dll_instance, MAKEINTRESOURCEW!(OCR_REVERSE));
    }

    cursor = cursor_ibeam;

    if ((*editor).nSelectionType as ::core::ffi::c_uint == stLine as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*editor).bMouseCaptured != 0)
        || ((*editor).bEmulateVersion10() == 0
            && (y as LONG) < (*editor).rcFormat.top
            && (x as LONG) < (*editor).rcFormat.left)
    {
        cursor = cursor_reverse;
    } else if (y as LONG) < (*editor).rcFormat.top || (y as LONG) > (*editor).rcFormat.bottom {
        if (*editor).bEmulateVersion10() != 0 {
            cursor = cursor_arrow;
        } else {
            cursor = cursor_ibeam;
        }
    } else if (x as LONG) < (*editor).rcFormat.left {
        cursor = cursor_reverse;
    } else if cursor_from_coords(editor, x, y, core::ptr::addr_of_mut!(pos)) != 0 {
        let run: *mut ME_Run = pos.run;

        if is_link(run) != 0 {
            cursor = cursor_hand;
        } else if ME_IsSelection(editor) != 0 {
            let mut start: LONG = 0;
            let mut end: LONG = 0;
            let offset: i32 = ME_GetCursorOfs(core::ptr::addr_of_mut!(pos));

            ME_GetSelectionOfs(
                editor,
                core::ptr::addr_of_mut!(start),
                core::ptr::addr_of_mut!(end),
            );
            if start <= offset as LONG && end >= offset as LONG {
                cursor = cursor_arrow;
            }
        }
    }

    ITextHost_TxSetCursor!((*editor).texthost, cursor, (cursor == cursor_ibeam) as i32);
}

unsafe extern "C" fn ME_GetSelectionType(mut editor: *mut ME_TextEditor) -> LONG {
    let mut sel_type: LONG = SEL_EMPTY as LONG;
    let mut start: LONG = 0;
    let mut end: LONG = 0;

    ME_GetSelectionOfs(editor, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    if start == end {
        sel_type = SEL_EMPTY as LONG;
    } else {
        let mut object_count: LONG = 0 as LONG;
        let mut character_count: LONG = 0 as LONG;
        let mut i: core::ffi::c_int = 0;

        i = 0 as core::ffi::c_int;
        while (i as LONG) < end - start {
            let mut cursor: ME_Cursor = core::mem::zeroed();

            cursor_from_char_ofs(
                editor,
                (start + i as LONG) as core::ffi::c_int,
                core::ptr::addr_of_mut!(cursor),
            );
            if !(*cursor.run).reobj.is_null() {
                object_count += 1;
            } else {
                character_count += 1;
            }
            if character_count >= 2 as LONG
                && object_count >= 2 as LONG
            {
                return (SEL_TEXT as LONG)
                    | (SEL_MULTICHAR as LONG)
                    | (SEL_OBJECT as LONG)
                    | (SEL_MULTIOBJECT as LONG);
            }
            i += 1;
        }
        if character_count != 0 {
            sel_type |= SEL_TEXT as LONG;
            if character_count >= 2 as LONG {
                sel_type |= SEL_MULTICHAR as LONG;
            }
        }
        if object_count != 0 {
            sel_type |= SEL_OBJECT as LONG;
            if object_count >= 2 as LONG {
                sel_type |= SEL_MULTIOBJECT as LONG;
            }
        }
    }
    return sel_type;
}

unsafe extern "C" fn ME_ShowContextMenu(editor: *mut ME_TextEditor, x: core::ffi::c_int, y: core::ffi::c_int) -> BOOL {
    let mut selrange: CHARRANGE = core::mem::zeroed();
    let mut menu: HMENU = core::ptr::null_mut();
    let mut seltype: core::ffi::c_int = 0;
    let mut hwnd: HWND = core::ptr::null_mut();
    let mut parent: HWND = core::ptr::null_mut();

    if (*editor).lpOleCallback.is_null() || (*editor).have_texthost2() == 0 {
        return (FALSE) as BOOL;
    }
    if ITextHost2_TxGetWindow!((*editor).texthost, core::ptr::addr_of_mut!(hwnd)) < 0 {
        return (FALSE) as BOOL;
    }
    parent = GetParent(hwnd);
    if parent.is_null() {
        parent = hwnd;
    }

    ME_GetSelectionOfs(editor, core::ptr::addr_of_mut!(selrange.cpMin), core::ptr::addr_of_mut!(selrange.cpMax));
    seltype = ME_GetSelectionType(editor);
    if IRichEditOleCallback_GetContextMenu(
        (*editor).lpOleCallback as *mut IRichEditOleCallback,
        seltype as WORD,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(selrange),
        core::ptr::addr_of_mut!(menu),
    ) >= 0
    {
        TrackPopupMenu(
            menu,
            (TPM_LEFTALIGN | TPM_RIGHTBUTTON) as UINT,
            x,
            y,
            0,
            parent,
            core::ptr::null(),
        );
        DestroyMenu(menu);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeEditor(
    mut texthost: *mut ITextHost,
    mut bEmulateVersion10: BOOL,
) -> *mut ME_TextEditor {
    let mut ed: *mut ME_TextEditor = malloc(
        core::mem::size_of::<ME_TextEditor>() as size_t
    ) as *mut ME_TextEditor;
    let mut i: core::ffi::c_int = 0;
    let mut selbarwidth: LONG = 0;
    let mut hr: HRESULT = 0;
    let mut hdc: HDC = core::ptr::null_mut();

    (*ed).sizeWindow.cy = 0 as LONG;
    (*ed).sizeWindow.cx = (*ed).sizeWindow.cy;
    if ITextHost_QueryInterface(
        texthost,
        &raw const IID_ITextHost2,
        &raw mut (*ed).texthost as *mut *mut core::ffi::c_void,
    ) == S_OK as HRESULT
    {
        ITextHost_Release(texthost);
        (*ed).set_have_texthost2((TRUE as BOOL) as _);
    } else {
        (*ed).texthost = texthost as *mut ITextHost2;
        (*ed).set_have_texthost2((FALSE as BOOL) as _);
    }

    (*ed).set_bEmulateVersion10((bEmulateVersion10) as _);
    (*ed).set_in_place_active((FALSE as BOOL) as _);
    (*ed).total_rows = 0 as core::ffi::c_int;
    ITextHost_TxGetPropertyBits!(
        (*ed).texthost,
        (TXTBIT_RICHTEXT as DWORD
            | TXTBIT_MULTILINE as DWORD
            | TXTBIT_READONLY as DWORD
            | TXTBIT_USEPASSWORD as DWORD
            | TXTBIT_HIDESELECTION as DWORD
            | TXTBIT_SAVESELECTION as DWORD
            | TXTBIT_AUTOWORDSEL as DWORD
            | TXTBIT_VERTICAL as DWORD
            | TXTBIT_WORDWRAP as DWORD
            | TXTBIT_ALLOWBEEP as DWORD
            | TXTBIT_DISABLEDRAG as DWORD),
        &raw mut (*ed).props,
    );
    ITextHost_TxGetScrollBars!((*ed).texthost, &raw mut (*ed).scrollbars);
    (*ed).pBuffer = ME_MakeText();
    (*ed).nZoomDenominator = 0 as core::ffi::c_int;
    (*ed).nZoomNumerator = (*ed).nZoomDenominator;
    (*ed).nAvailWidth = 0 as core::ffi::c_int;
    list_init(&raw mut (*ed).style_list);

    hdc = ITextHost_TxGetDC!((*ed).texthost);
    ME_MakeFirstParagraph(ed, hdc);
    /* The four cursors are for:
     * 0 - The position where the caret is shown
     * 1 - The anchored end of the selection (for normal selection)
     * 2 & 3 - The anchored start and end respectively for word, line,
     * or paragraph selection.
     */
    (*ed).nCursors = 4 as core::ffi::c_int;
    (*ed).pCursors = malloc(
        ((*ed).nCursors as size_t).wrapping_mul(core::mem::size_of::<ME_Cursor>() as size_t)
    ) as *mut ME_Cursor;
    ME_SetCursorToStart(ed, (*ed).pCursors.offset(0 as isize));
    *(*ed).pCursors.offset(1 as isize) =
        *(*ed).pCursors.offset(0 as isize);
    *(*ed).pCursors.offset(2 as isize) =
        *(*ed).pCursors.offset(0 as isize);
    *(*ed).pCursors.offset(3 as isize) =
        *(*ed).pCursors.offset(1 as isize);
    (*ed).nTotalLength = 0 as core::ffi::c_int;
    (*ed).nLastTotalLength = (*ed).nTotalLength;
    (*ed).nTotalWidth = 0 as core::ffi::c_int;
    (*ed).nLastTotalWidth = (*ed).nTotalWidth;
    (*ed).nUDArrowX = -(1 as core::ffi::c_int);
    (*ed).nEventMask = 0 as core::ffi::c_int;
    (*ed).nModifyStep = 0 as core::ffi::c_int;
    (*ed).nTextLimit = TEXT_LIMIT_DEFAULT as core::ffi::c_int;
    list_init(&raw mut (*ed).undo_stack);
    list_init(&raw mut (*ed).redo_stack);
    (*ed).nUndoStackSize = 0 as core::ffi::c_int;
    (*ed).nUndoLimit = STACK_SIZE_DEFAULT as core::ffi::c_int;
    (*ed).nUndoMode = umAddToUndo;
    (*ed).undo_ctl_state = undoActive;
    (*ed).nParagraphs = 1 as core::ffi::c_int;
    (*ed).nLastSelEnd = 0 as LONG;
    (*ed).nLastSelStart = (*ed).nLastSelEnd;
    (*ed).last_sel_end_para =
        (*(*ed).pCursors.offset(0 as isize)).para;
    (*ed).last_sel_start_para = (*ed).last_sel_end_para;
    (*ed).bHideSelection = FALSE as BOOL;
    (*ed).pfnWordBreak = None;
    (*ed).richole = core::ptr::null_mut::<IRichEditOle>();
    (*ed).lpOleCallback = core::ptr::null_mut::<IRichEditOleCallback>();
    (*ed).mode = ((TM_MULTILEVELUNDO | TM_MULTICODEPAGE) as DWORD) as i32;
    (*ed).mode |= (if ((*ed).props & (TXTBIT_RICHTEXT as DWORD)) != 0 {
        TM_RICHTEXT as DWORD
    } else {
        TM_PLAINTEXT as DWORD
    }) as i32;
    (*ed).AutoURLDetect_bEnable = FALSE as BOOL;
    (*ed).bHaveFocus = FALSE as BOOL;
    (*ed).freeze_count = 0 as DWORD;
    (*ed).bMouseCaptured = FALSE as BOOL;
    (*ed).caret_hidden = FALSE as BOOL;
    (*ed).caret_height = 0 as core::ffi::c_int;
    i = 0 as core::ffi::c_int;
    while i < HFONT_CACHE_SIZE as core::ffi::c_int {
        (*ed).pFontCache[i as usize].nRefs = 0 as core::ffi::c_int;
        (*ed).pFontCache[i as usize].nAge = 0 as core::ffi::c_int;
        (*ed).pFontCache[i as usize].hFont = core::ptr::null_mut::<HFONT__>();
        i += 1;
    }

    ME_CheckCharOffsets(ed);
    SetRectEmpty(&raw mut (*ed).rcFormat);
    hr = ITextHost_TxGetSelectionBarWidth!((*ed).texthost, &raw mut selbarwidth);
    /* FIXME: Convert selbarwidth from HIMETRIC to pixels */
    if hr == S_OK as HRESULT && selbarwidth != 0 {
        (*ed).selofs = SELECTIONBAR_WIDTH as DWORD;
    } else {
        (*ed).selofs = 0 as DWORD;
    }
    (*ed).nSelectionType = stPosition;

    (*ed).password_char = 0 as WCHAR;
    if ((*ed).props & (TXTBIT_USEPASSWORD as DWORD)) != 0 {
        ITextHost_TxGetPasswordChar!((*ed).texthost, &raw mut (*ed).password_char);
    }

    (*ed).bWordWrap = (((*ed).props & (TXTBIT_WORDWRAP as DWORD)) != 0
        && ((*ed).props & (TXTBIT_MULTILINE as DWORD)) != 0)
        as core::ffi::c_int as BOOL;

    (*ed).notified_cr.cpMax = 0 as LONG;
    (*ed).notified_cr.cpMin = (*ed).notified_cr.cpMax;

    /* Default scrollbar information */
    (*ed).vert_si.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
    (*ed).vert_si.nMin = 0 as core::ffi::c_int;
    (*ed).vert_si.nMax = 0 as core::ffi::c_int;
    (*ed).vert_si.nPage = 0 as UINT;
    (*ed).vert_si.nPos = 0 as core::ffi::c_int;
    (*ed).set_vert_sb_enabled((0 as core::ffi::c_uint) as _);

    (*ed).horz_si.cbSize = core::mem::size_of::<SCROLLINFO>() as UINT;
    (*ed).horz_si.nMin = 0 as core::ffi::c_int;
    (*ed).horz_si.nMax = 0 as core::ffi::c_int;
    (*ed).horz_si.nPage = 0 as UINT;
    (*ed).horz_si.nPos = 0 as core::ffi::c_int;
    (*ed).set_horz_sb_enabled((0 as core::ffi::c_uint) as _);

    if ((*ed).scrollbars & (ES_DISABLENOSCROLL as DWORD)) != 0 {
        if ((*ed).scrollbars & (WS_VSCROLL as DWORD)) != 0 {
            ITextHost_TxSetScrollRange!(
                (*ed).texthost,
                SB_VERT as INT,
                0 as LONG,
                1 as INT,
                TRUE as BOOL,
            );
            ITextHost_TxEnableScrollBar!(
                (*ed).texthost,
                SB_VERT as INT,
                ESB_DISABLE_BOTH as INT,
            );
        }
        if ((*ed).scrollbars & (WS_HSCROLL as DWORD)) != 0 {
            ITextHost_TxSetScrollRange!(
                (*ed).texthost,
                SB_HORZ as INT,
                0 as LONG,
                1 as INT,
                TRUE as BOOL,
            );
            ITextHost_TxEnableScrollBar!(
                (*ed).texthost,
                SB_HORZ as INT,
                ESB_DISABLE_BOTH as INT,
            );
        }
    }

    (*ed).wheel_remain = 0 as core::ffi::c_int;

    (*ed).back_style = (TXTBACK_OPAQUE as core::ffi::c_int) as u32;
    ITextHost_TxGetBackStyle!((*ed).texthost, &raw mut (*ed).back_style);

    list_init(&raw mut (*ed).reobj_list);
    OleInitialize(core::ptr::null_mut());

    wrap_marked_paras_dc(ed, hdc, FALSE as BOOL);
    ITextHost_TxReleaseDC!((*ed).texthost, hdc);

    return ed;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DestroyEditor(editor: *mut ME_TextEditor) {
    let mut p: *mut ME_DisplayItem = (*(*editor).pBuffer).pFirst;
    let mut pNext: *mut ME_DisplayItem = core::ptr::null_mut();
    let mut s: *mut ME_Style = core::ptr::null_mut();
    let mut cursor2: *mut ME_Style = core::ptr::null_mut();
    let mut i: i32;

    ME_ClearTempStyle(editor);
    ME_EmptyUndoStack(editor);
    (*(*editor).pBuffer).pFirst = core::ptr::null_mut();
    while !p.is_null() {
        pNext = (*p).next as *mut ME_DisplayItem;
        if (*p).type_ as u32 == diParagraph as u32 {
            para_destroy(editor, core::ptr::addr_of_mut!((*p).member.para));
        } else {
            ME_DestroyDisplayItem(p);
        }
        p = pNext;
    }

    s = ((*editor).style_list.next as *mut u8)
        .offset(-(core::mem::offset_of!(ME_Style, entry) as isize)) as *mut ME_Style;
    cursor2 = ((*s).entry.next as *mut u8)
        .offset(-(core::mem::offset_of!(ME_Style, entry) as isize)) as *mut ME_Style;
    while core::ptr::addr_of_mut!((*s).entry) != core::ptr::addr_of_mut!((*editor).style_list) {
        ME_DestroyStyle(s);
        s = cursor2;
        cursor2 = ((*s).entry.next as *mut u8)
            .offset(-(core::mem::offset_of!(ME_Style, entry) as isize)) as *mut ME_Style;
    }

    ME_ReleaseStyle((*(*editor).pBuffer).pDefaultStyle);
    i = 0;
    while i < (HFONT_CACHE_SIZE as i32) {
        if !(*editor).pFontCache[i as usize].hFont.is_null() {
            DeleteObject((*editor).pFontCache[i as usize].hFont as HGDIOBJ);
        }
        i += 1;
    }
    if !(*editor).lpOleCallback.is_null() {
        IRichEditOleCallback_Release((*editor).lpOleCallback as *mut IRichEditOleCallback);
    }

    OleUninitialize();

    free((*editor).pBuffer as *mut core::ffi::c_void);
    free((*editor).pCursors as *mut core::ffi::c_void);
    free(editor as *mut core::ffi::c_void);
}

unsafe extern "C" fn get_default_line_height(editor: *mut ME_TextEditor) -> ::core::ffi::c_int {
    let mut height: ::core::ffi::c_int = 0;

    if !(*editor).pBuffer.is_null() && !(*(*editor).pBuffer).pDefaultStyle.is_null() {
        height = (*(*(*editor).pBuffer).pDefaultStyle).tm.tmHeight as ::core::ffi::c_int;
    }
    if height <= 0 {
        height = 24;
    }

    return height;
}

unsafe extern "C" fn calc_wheel_change(
    remain: *mut ::core::ffi::c_int,
    amount_per_click: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut change: ::core::ffi::c_int =
        ((amount_per_click as f32) * (*remain as f32) / (WHEEL_DELTA as f32)) as ::core::ffi::c_int;
    *remain -= (WHEEL_DELTA * (change) as u32 / (amount_per_click) as u32) as i32;
    return change;
}
#[no_mangle]
pub unsafe extern "C" fn link_notify(editor: *mut ME_TextEditor, msg: UINT, wParam: WPARAM, lParam: LPARAM) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut cursor: ME_Cursor = core::mem::zeroed();
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut info: ENLINK = core::mem::zeroed();

    x = LOWORD!(lParam) as i16 as ::core::ffi::c_int;
    y = HIWORD!(lParam) as i16 as ::core::ffi::c_int;
    if cursor_from_coords(editor, x, y, core::ptr::addr_of_mut!(cursor)) == 0 {
        return;
    }

    if is_link(cursor.run) != 0 {
        /* The clicked run has CFE_LINK set */
        info.nmhdr.hwndFrom = core::ptr::null_mut();
        info.nmhdr.idFrom = 0;
        info.nmhdr.code = EN_LINK;
        info.msg = msg;
        info.wParam = wParam;
        info.lParam = lParam;
        cursor.nOffset = 0;

        /* find the first contiguous run with CFE_LINK set */
        info.chrg.cpMin = ME_GetCursorOfs(core::ptr::addr_of_mut!(cursor)) as LONG;
        run = cursor.run;
        loop {
            run = run_prev(run);
            if !(!run.is_null() && is_link(run) != 0) {
                break;
            }
            info.chrg.cpMin -= (*run).len as LONG;
        }

        /* find the last contiguous run with CFE_LINK set */
        info.chrg.cpMax = (ME_GetCursorOfs(core::ptr::addr_of_mut!(cursor)) + (*cursor.run).len) as LONG;
        run = cursor.run;
        loop {
            run = run_next(run);
            if !(!run.is_null() && is_link(run) != 0) {
                break;
            }
            info.chrg.cpMax += (*run).len as LONG;
        }

        ITextHost_TxNotify!((*editor).texthost, info.nmhdr.code, core::ptr::addr_of_mut!(info) as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_ReplaceSel(
    editor: *mut ME_TextEditor,
    can_undo: BOOL,
    str: *const WCHAR,
    len: ::core::ffi::c_int,
) {
    let mut from: LONG = 0;
    let mut to: LONG = 0;
    let mut nStartCursor: ::core::ffi::c_int = 0;
    let mut style: *mut ME_Style = ::core::ptr::null_mut::<ME_Style>();

    nStartCursor = ME_GetSelectionOfs(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));
    style = ME_GetSelectionInsertStyle(editor);
    ME_InternalDeleteText(
        editor,
        (*editor).pCursors.offset(nStartCursor as isize) as *mut ME_Cursor,
        (to - from) as ::core::ffi::c_int,
        (FALSE) as BOOL,
    );
    ME_InsertTextFromCursor(editor, 0, str, len, style);
    ME_ReleaseStyle(style);
    /* drop temporary style if line end */
    /*
     * FIXME question: does abc\n mean: put abc,
     * clear temp style, put \n? (would require a change)
     */
    if len > 0
        && *str.offset((len - 1) as isize) as ::core::ffi::c_int
            == '\n' as i32
    {
        ME_ClearTempStyle(editor);
    }
    ME_CommitUndo(editor);
    ME_UpdateSelectionLinkAttribute(editor);
    if can_undo == 0 {
        ME_EmptyUndoStack(editor);
    }
    ME_UpdateRepaint(editor, (FALSE) as BOOL);
}

unsafe extern "C" fn ME_SetText(mut editor: *mut ME_TextEditor, mut text: *mut ::core::ffi::c_void, mut unicode: BOOL) {
    let codepage: LONG = if unicode != 0 { (CP_UNICODE as i32) } else { (CP_ACP as i32) };
    let mut textLen: ::core::ffi::c_int = 0;
    let wszText: LPWSTR = ME_ToUnicode(codepage, text as LPVOID, core::ptr::addr_of_mut!(textLen));
    ME_InsertTextFromCursor(
        editor,
        0,
        wszText as *const WCHAR,
        textLen,
        (*(*editor).pBuffer).pDefaultStyle,
    );
    ME_EndToUnicode(codepage, wszText as LPVOID);
}

unsafe extern "C" fn handle_EM_SETCHARFORMAT(
    editor: *mut ME_TextEditor,
    flags: WPARAM,
    fmt_in: *const CHARFORMAT2W,
) -> LRESULT {
    let mut fmt: CHARFORMAT2W = core::mem::zeroed::<CHARFORMAT2W>();
    let mut changed: BOOL = (TRUE as i32);
    let mut start: ME_Cursor = core::mem::zeroed::<ME_Cursor>();
    let mut end: ME_Cursor = core::mem::zeroed::<ME_Cursor>();

    if cfany_to_cf2w(core::ptr::addr_of_mut!(fmt), fmt_in) == 0 {
        return 0;
    }

    if (flags & (SCF_ALL as WPARAM)) != 0 {
        if ((*editor).mode & (TM_PLAINTEXT as i32)) != 0 {
            ME_SetDefaultCharFormat(editor, core::ptr::addr_of_mut!(fmt));
        } else {
            ME_SetCursorToStart(editor, core::ptr::addr_of_mut!(start));
            ME_SetCharFormat(
                editor,
                core::ptr::addr_of_mut!(start),
                core::ptr::null_mut::<ME_Cursor>(),
                core::ptr::addr_of_mut!(fmt),
            );
            (*editor).nModifyStep = 1;
        }
    } else if (flags & (SCF_SELECTION as WPARAM)) != 0 {
        if ((*editor).mode & (TM_PLAINTEXT as i32)) != 0 {
            return 0;
        }
        if (flags & (SCF_WORD as WPARAM)) != 0 {
            end = *(*editor).pCursors.offset(0 as isize);
            ME_MoveCursorWords(editor, core::ptr::addr_of_mut!(end), 1);
            start = end;
            ME_MoveCursorWords(editor, core::ptr::addr_of_mut!(start), -(1));
            ME_SetCharFormat(
                editor,
                core::ptr::addr_of_mut!(start),
                core::ptr::addr_of_mut!(end),
                core::ptr::addr_of_mut!(fmt),
            );
        }
        changed = ME_IsSelection(editor);
        ME_SetSelectionCharFormat(editor, core::ptr::addr_of_mut!(fmt));
        if changed != 0 {
            (*editor).nModifyStep = 1;
        }
    } else {
        /* SCF_DEFAULT */
        ME_SetDefaultCharFormat(editor, core::ptr::addr_of_mut!(fmt));
    }

    ME_CommitUndo(editor);
    if changed != 0 {
        ME_WrapMarkedParagraphs(editor);
        ME_UpdateScrollBar(editor);
    }
    return 1;
}

pub unsafe extern "C" fn editor_handle_message(
    mut editor: *mut ME_TextEditor,
    mut msg: UINT,
    mut wParam: WPARAM,
    mut lParam: LPARAM,
    mut phresult: *mut HRESULT,
) -> LRESULT {
    *phresult = S_OK;
    'sw: {
        'dd: {
            match msg {
                EM_DISPLAYBAND => {
                    FIXME!("EM_DISPLAYBAND: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_FINDWORDBREAK => {
                    FIXME!("EM_FINDWORDBREAK: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_FMTLINES => {
                    FIXME!("EM_FMTLINES: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_FORMATRANGE => {
                    FIXME!("EM_FORMATRANGE: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETBIDIOPTIONS => {
                    FIXME!("EM_GETBIDIOPTIONS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETEDITSTYLE => {
                    FIXME!("EM_GETEDITSTYLE: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETIMECOMPMODE => {
                    FIXME!("EM_GETIMECOMPMODE: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETIMESTATUS => {
                    FIXME!("EM_GETIMESTATUS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETIMESTATUS => {
                    FIXME!("EM_SETIMESTATUS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETLANGOPTIONS => {
                    FIXME!("EM_GETLANGOPTIONS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETREDONAME => {
                    FIXME!("EM_GETREDONAME: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETTYPOGRAPHYOPTIONS => {
                    FIXME!("EM_GETTYPOGRAPHYOPTIONS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETUNDONAME => {
                    FIXME!("EM_GETUNDONAME: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_GETWORDBREAKPROCEX => {
                    FIXME!("EM_GETWORDBREAKPROCEX: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETBIDIOPTIONS => {
                    FIXME!("EM_SETBIDIOPTIONS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETEDITSTYLE => {
                    FIXME!("EM_SETEDITSTYLE: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETLANGOPTIONS => {
                    FIXME!("EM_SETLANGOPTIONS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETMARGINS => {
                    FIXME!("EM_SETMARGINS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETPALETTE => {
                    FIXME!("EM_SETPALETTE: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETTABSTOPS => {
                    FIXME!("EM_SETTABSTOPS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETTYPOGRAPHYOPTIONS => {
                    FIXME!("EM_SETTYPOGRAPHYOPTIONS: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }
                EM_SETWORDBREAKPROCEX => {
                    FIXME!("EM_SETWORDBREAKPROCEX: stub\n");
                    *phresult = S_FALSE;
                    return 0 as LRESULT;
                }

                /* Messages specific to Richedit controls */

                EM_STREAMIN => {
                    return ME_StreamIn(
                        editor,
                        wParam as DWORD,
                        lParam as *mut EDITSTREAM,
                        (TRUE) as BOOL,
                    ) as LRESULT;
                }
                EM_STREAMOUT => {
                    return ME_StreamOut(editor, wParam as DWORD, lParam as *mut EDITSTREAM) as LRESULT;
                }
                EM_EMPTYUNDOBUFFER => {
                    ME_EmptyUndoStack(editor);
                    return 0 as LRESULT;
                }
                EM_GETSEL => {
                    /* Note: wParam/lParam can be NULL */
                    let mut from: LONG = 0;
                    let mut to: LONG = 0;
                    let mut pfrom: *mut LONG = if wParam != 0 {
                        wParam as *mut LONG
                    } else {
                        &raw mut from
                    };
                    let mut pto: *mut LONG = if lParam != 0 {
                        lParam as *mut LONG
                    } else {
                        &raw mut to
                    };
                    ME_GetSelectionOfs(editor, pfrom, pto);
                    if (((*pfrom | *pto) as u32) & 0xFFFF0000u32) != 0 {
                        return -1 as LRESULT;
                    }
                    return MAKELONG!(*pfrom, *pto) as LRESULT;
                }
                EM_EXGETSEL => {
                    let mut pRange: *mut CHARRANGE = lParam as *mut CHARRANGE;
                    ME_GetSelectionOfs(editor, &raw mut (*pRange).cpMin, &raw mut (*pRange).cpMax);

                    return 0 as LRESULT;
                }
                EM_SETUNDOLIMIT => {
                    editor_enable_undo(editor);
                    if (wParam as ::core::ffi::c_int) < 0 {
                        (*editor).nUndoLimit = STACK_SIZE_DEFAULT as ::core::ffi::c_int;
                    } else {
                        (*editor).nUndoLimit = min!(wParam, STACK_SIZE_MAX as WPARAM) as ::core::ffi::c_int;
                    }
                    /* Setting a max stack size keeps wine from getting killed
                      for hogging memory. Windows allocates all this memory at once, so
                      no program would realistically set a value above our maximum. */
                    return (*editor).nUndoLimit as LRESULT;
                }
                EM_CANUNDO => {
                    return (list_empty(&raw mut (*editor).undo_stack) == 0) as LRESULT;
                }
                EM_CANREDO => {
                    return (list_empty(&raw mut (*editor).redo_stack) == 0) as LRESULT;
                }
                WM_UNDO /* FIXME: actually not the same */
                | EM_UNDO => {
                    return ME_Undo(editor) as LRESULT;
                }
                EM_REDO => {
                    return ME_Redo(editor) as LRESULT;
                }
                EM_SETFONTSIZE => {
                    let mut cf: CHARFORMAT2W = core::mem::zeroed();
                    let mut tmp_size: LONG = 0;
                    let mut size: LONG = 0;
                    let mut is_increase: BOOL = ((wParam as LONG) > 0) as ::core::ffi::c_int;

                    if ((*editor).mode & (TM_PLAINTEXT as i32)) != 0 {
                        return (FALSE) as LRESULT;
                    }

                    cf.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
                    cf.dwMask = CFM_SIZE;
                    ME_GetSelectionCharFormat(editor, &raw mut cf);
                    tmp_size = ((cf.yHeight / 20) as WPARAM).wrapping_add(wParam) as LONG;

                    if tmp_size <= 1 {
                        size = 1;
                    } else if tmp_size > 12
                        && tmp_size < 28
                        && tmp_size % 2 != 0
                    {
                        size = tmp_size
                            + (if is_increase != 0 {
                                1
                            } else {
                                -1
                            });
                    } else if tmp_size > 28 && tmp_size < 36 {
                        size = if is_increase != 0 {
                            36
                        } else {
                            28
                        };
                    } else if tmp_size > 36 && tmp_size < 48 {
                        size = if is_increase != 0 {
                            48
                        } else {
                            36
                        };
                    } else if tmp_size > 48 && tmp_size < 72 {
                        size = if is_increase != 0 {
                            72
                        } else {
                            48
                        };
                    } else if tmp_size > 72 && tmp_size < 80 {
                        size = if is_increase != 0 {
                            80
                        } else {
                            72
                        };
                    } else if tmp_size > 80 && tmp_size < 1638 {
                        size = 10
                            * (if is_increase != 0 {
                                tmp_size / 10 + 1
                            } else {
                                tmp_size / 10
                            });
                    } else if tmp_size >= 1638 {
                        size = 1638;
                    } else {
                        size = tmp_size;
                    }

                    cf.yHeight = size * 20; /*  convert twips to points */
                    ME_SetSelectionCharFormat(editor, &raw mut cf);
                    ME_CommitUndo(editor);
                    ME_WrapMarkedParagraphs(editor);
                    ME_UpdateScrollBar(editor);

                    return (TRUE) as LRESULT;
                }
                EM_SETSEL => {
                    return set_selection(editor, (wParam) as i32, (lParam) as i32) as LRESULT;
                }
                EM_SETSCROLLPOS => {
                    let mut point: *mut POINT = lParam as *mut POINT;
                    scroll_abs(
                        editor,
                        (*point).x as ::core::ffi::c_int,
                        (*point).y as ::core::ffi::c_int,
                        (TRUE) as BOOL,
                    );
                    return 0 as LRESULT;
                }
                EM_AUTOURLDETECT => {
                    if wParam == 1 || wParam == 0 {
                        (*editor).AutoURLDetect_bEnable = wParam as BOOL;
                        return 0 as LRESULT;
                    }
                    return (E_INVALIDARG) as LRESULT;
                }
                EM_GETAUTOURLDETECT => {
                    return (*editor).AutoURLDetect_bEnable as LRESULT;
                }
                EM_EXSETSEL => {
                    let mut range: CHARRANGE = *(lParam as *mut CHARRANGE);

                    return set_selection(
                        editor,
                        range.cpMin as ::core::ffi::c_int,
                        range.cpMax as ::core::ffi::c_int,
                    ) as LRESULT;
                }
                EM_SETTEXTEX => {
                    let mut wszText: LPWSTR = core::ptr::null_mut::<WCHAR>();
                    let mut pStruct: *mut SETTEXTEX = wParam as *mut SETTEXTEX;
                    let mut from: LONG = 0;
                    let mut to: LONG = 0;
                    let mut len: ::core::ffi::c_int = 0;
                    let mut style: *mut ME_Style = core::ptr::null_mut::<ME_Style>();
                    let mut bRtf: BOOL = 0;
                    let mut bUnicode: BOOL = 0;
                    let mut bSelection: BOOL = 0;
                    let mut bUTF8: BOOL = 0;
                    let mut oldModify: ::core::ffi::c_int = (*editor).nModifyStep;
                    let utf8_bom: [::core::ffi::c_char; 3] = [
                        0xefu8 as ::core::ffi::c_char,
                        0xbbu8 as ::core::ffi::c_char,
                        0xbfu8 as ::core::ffi::c_char,
                    ];

                    if pStruct.is_null() {
                        return 0 as LRESULT;
                    }

                    /* If we detect ascii rtf at the start of the string,
                     * we know it isn't unicode. */
                    bRtf = (lParam != 0
                        && (strncmp(
                            lParam as *mut ::core::ffi::c_char,
                            b"{\\rtf\0".as_ptr() as *const ::core::ffi::c_char,
                            5,
                        ) == 0
                            || strncmp(
                                lParam as *mut ::core::ffi::c_char,
                                b"{\\urtf\0".as_ptr() as *const ::core::ffi::c_char,
                                6,
                            ) == 0)) as ::core::ffi::c_int as BOOL;
                    bUnicode = (bRtf == 0 && (*pStruct).codepage == CP_UNICODE) as ::core::ffi::c_int as BOOL;
                    bUTF8 = (lParam != 0
                        && strncmp(
                            lParam as *mut ::core::ffi::c_char,
                            utf8_bom.as_ptr(),
                            3,
                        ) == 0) as ::core::ffi::c_int as BOOL;

                    bSelection = (((*pStruct).flags & ST_SELECTION) != 0)
                        as ::core::ffi::c_int as BOOL;
                    if bSelection != 0 {
                        let mut nStartCursor: ::core::ffi::c_int =
                            ME_GetSelectionOfs(editor, &raw mut from, &raw mut to);
                        style = ME_GetSelectionInsertStyle(editor);
                        ME_InternalDeleteText(
                            editor,
                            (*editor).pCursors.offset(nStartCursor as isize) as *mut ME_Cursor,
                            (to - from) as ::core::ffi::c_int,
                            (FALSE) as BOOL,
                        );
                    } else {
                        let mut start: ME_Cursor = core::mem::zeroed();
                        ME_SetCursorToStart(editor, &raw mut start);
                        ME_InternalDeleteText(
                            editor,
                            &raw mut start,
                            ME_GetTextLength(editor),
                            (FALSE) as BOOL,
                        );
                        style = (*(*editor).pBuffer).pDefaultStyle;
                    }

                    if bRtf != 0 {
                        ME_StreamInRTFString(editor, bSelection, lParam as *mut ::core::ffi::c_char);
                        if bSelection != 0 {
                            /* FIXME: The length returned doesn't include the rtf control
                             * characters, only the actual text. */
                            len = if lParam != 0 {
                                strlen(lParam as *mut ::core::ffi::c_char) as ::core::ffi::c_int
                            } else {
                                0
                            };
                        }
                    } else {
                        if bUTF8 != 0 && bUnicode == 0 {
                            wszText = ME_ToUnicode(
                                CP_UTF8 as LONG,
                                (lParam + 3 as LPARAM) as LPVOID,
                                &raw mut len,
                            );
                            ME_InsertTextFromCursor(
                                editor,
                                0 as ::core::ffi::c_int,
                                wszText as *const WCHAR,
                                len,
                                style,
                            );
                            ME_EndToUnicode(CP_UTF8 as LONG, wszText as LPVOID);
                        } else {
                            wszText = ME_ToUnicode(
                                (*pStruct).codepage as LONG,
                                lParam as LPVOID,
                                &raw mut len,
                            );
                            ME_InsertTextFromCursor(
                                editor,
                                0 as ::core::ffi::c_int,
                                wszText as *const WCHAR,
                                len,
                                style,
                            );
                            ME_EndToUnicode((*pStruct).codepage as LONG, wszText as LPVOID);
                        }
                    }

                    if bSelection != 0 {
                        ME_ReleaseStyle(style);
                        ME_UpdateSelectionLinkAttribute(editor);
                    } else {
                        let mut cursor: ME_Cursor = core::mem::zeroed();
                        len = 1 as ::core::ffi::c_int;
                        ME_SetCursorToStart(editor, &raw mut cursor);
                        ME_UpdateLinkAttribute(editor, &raw mut cursor, (INT_MAX as i32));
                    }
                    ME_CommitUndo(editor);
                    if ((*pStruct).flags & ST_KEEPUNDO) == 0 {
                        (*editor).nModifyStep = oldModify;
                        ME_EmptyUndoStack(editor);
                    }
                    ME_UpdateRepaint(editor, (FALSE) as BOOL);
                    return len as LRESULT;
                }
                EM_SELECTIONTYPE => {
                    return ME_GetSelectionType(editor) as LRESULT;
                }
                EM_GETMODIFY => {
                    return (if (*editor).nModifyStep == 0 {
                        0
                    } else {
                        -1
                    }) as LRESULT;
                }
                EM_SETMODIFY => {
                    if wParam != 0 {
                        (*editor).nModifyStep = 1;
                    } else {
                        (*editor).nModifyStep = 0;
                    }

                    return 0 as LRESULT;
                }
                EM_SETEVENTMASK => {
                    let mut nOldMask: DWORD = (*editor).nEventMask as DWORD;

                    (*editor).nEventMask = lParam as ::core::ffi::c_int;
                    return nOldMask as LRESULT;
                }
                EM_GETEVENTMASK => {
                    return (*editor).nEventMask as LRESULT;
                }
                EM_SETCHARFORMAT => {
                    return handle_EM_SETCHARFORMAT(editor, wParam, lParam as *mut CHARFORMAT2W) as LRESULT;
                }
                EM_GETCHARFORMAT => {
                    let mut tmp: CHARFORMAT2W = core::mem::zeroed();
                    let mut dst: *mut CHARFORMAT2W = lParam as *mut CHARFORMAT2W;
                    if (*dst).cbSize as usize != core::mem::size_of::<CHARFORMATA>()
                        && (*dst).cbSize as usize != core::mem::size_of::<CHARFORMATW>()
                        && (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2A>()
                        && (*dst).cbSize as usize != core::mem::size_of::<CHARFORMAT2W>()
                    {
                        return 0 as LRESULT;
                    }
                    tmp.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
                    if wParam == 0 {
                        ME_GetDefaultCharFormat(editor, &raw mut tmp);
                    } else {
                        ME_GetSelectionCharFormat(editor, &raw mut tmp);
                    }
                    cf2w_to_cfany(dst, &raw mut tmp);
                    return tmp.dwMask as LRESULT;
                }
                EM_SETPARAFORMAT => {
                    let mut result: BOOL = editor_set_selection_para_fmt(editor, lParam as *mut PARAFORMAT2);
                    ME_WrapMarkedParagraphs(editor);
                    ME_UpdateScrollBar(editor);
                    ME_CommitUndo(editor);
                    return result as LRESULT;
                }
                EM_GETPARAFORMAT => {
                    editor_get_selection_para_fmt(editor, lParam as *mut PARAFORMAT2);
                    return (*(lParam as *mut PARAFORMAT2)).dwMask as LRESULT;
                }
                EM_GETFIRSTVISIBLELINE => {
                    let mut para: *mut ME_Paragraph = editor_first_para(editor);
                    let mut row: *mut ME_Row = core::ptr::null_mut::<ME_Row>();
                    let mut y: ::core::ffi::c_int = (*editor).vert_si.nPos;
                    let mut count: ::core::ffi::c_int = 0;

                    while !para_next(para).is_null() {
                        if (y as LONG) < (*para).pt.y + (*para).nHeight as LONG {
                            break;
                        }
                        count += (*para).nRows;
                        para = para_next(para);
                    }

                    row = para_first_row(para);
                    while !row.is_null() {
                        if (y as LONG) < (*para).pt.y + (*row).pt.y + (*row).nHeight as LONG {
                            break;
                        }
                        count += 1;
                        row = row_next(row);
                    }
                    return count as LRESULT;
                }
                EM_HIDESELECTION => {
                    (*editor).bHideSelection = (wParam != 0) as ::core::ffi::c_int as BOOL;
                    ME_InvalidateSelection(editor);
                    return 0 as LRESULT;
                }
                EM_LINESCROLL => {
                    if ((*editor).props & TXTBIT_MULTILINE) == 0 {
                        return (FALSE) as LRESULT;
                    }
                    ME_ScrollDown(
                        editor,
                        (lParam * get_default_line_height(editor) as LPARAM) as ::core::ffi::c_int,
                    );
                    return (TRUE) as LRESULT;
                }
                WM_CLEAR => {
                    let mut from: LONG = 0;
                    let mut to: LONG = 0;
                    let mut nStartCursor: ::core::ffi::c_int =
                        ME_GetSelectionOfs(editor, &raw mut from, &raw mut to);
                    ME_InternalDeleteText(
                        editor,
                        (*editor).pCursors.offset(nStartCursor as isize) as *mut ME_Cursor,
                        (to - from) as ::core::ffi::c_int,
                        (FALSE) as BOOL,
                    );
                    ME_CommitUndo(editor);
                    ME_UpdateRepaint(editor, (TRUE) as BOOL);
                    return 0 as LRESULT;
                }
                EM_REPLACESEL => {
                    let mut text: *mut WCHAR = lParam as *mut WCHAR;
                    let mut len: ::core::ffi::c_int = if !text.is_null() {
                        lstrlenW(text as LPCWSTR)
                    } else {
                        0
                    };

                    ME_ReplaceSel(editor, (wParam != 0) as ::core::ffi::c_int, text, len);
                    return len as LRESULT;
                }
                EM_SCROLLCARET => {
                    editor_ensure_visible(
                        editor,
                        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
                    );
                    return 0 as LRESULT;
                }
                WM_SETFONT => {
                    let mut lf: LOGFONTW = core::mem::zeroed();
                    let mut fmt: CHARFORMAT2W = core::mem::zeroed();
                    let mut hDC: HDC = core::ptr::null_mut::<HDC__>();
                    let mut bRepaint: BOOL = LOWORD!(lParam) as BOOL;

                    if wParam == 0 {
                        wParam = GetStockObject((SYSTEM_FONT as i32)) as WPARAM;
                    }

                    if GetObjectW(
                        wParam as HGDIOBJ,
                        core::mem::size_of::<LOGFONTW>() as ::core::ffi::c_int,
                        &raw mut lf as *mut ::core::ffi::c_void,
                    ) == 0
                    {
                        return 0 as LRESULT;
                    }

                    hDC = ITextHost_TxGetDC!((*editor).texthost);
                    ME_CharFormatFromLogFont(hDC, &raw mut lf, &raw mut fmt);
                    ITextHost_TxReleaseDC!((*editor).texthost, hDC);
                    if ((*editor).mode & (TM_RICHTEXT as i32)) != 0 {
                        let mut start: ME_Cursor = core::mem::zeroed();
                        ME_SetCursorToStart(editor, &raw mut start);
                        ME_SetCharFormat(
                            editor,
                            &raw mut start,
                            core::ptr::null_mut::<ME_Cursor>(),
                            &raw mut fmt,
                        );
                    }
                    ME_SetDefaultCharFormat(editor, &raw mut fmt);

                    ME_CommitUndo(editor);
                    editor_mark_rewrap_all(editor);
                    ME_WrapMarkedParagraphs(editor);
                    ME_UpdateScrollBar(editor);
                    if bRepaint != 0 {
                        ME_Repaint(editor);
                    }
                    if ImmIsIME(GetKeyboardLayout(0)) != 0 {
                        let mut hIMC: HIMC = ImmGetContext((*editor).hWnd);
                        ImmSetCompositionFontW(hIMC, &raw mut lf);
                        ImmReleaseContext((*editor).hWnd, hIMC);
                    }
                    return 0 as LRESULT;
                }
                WM_SETTEXT => {
                    let mut cursor: ME_Cursor = core::mem::zeroed();
                    ME_SetCursorToStart(editor, &raw mut cursor);
                    ME_InternalDeleteText(
                        editor,
                        &raw mut cursor,
                        ME_GetTextLength(editor),
                        (FALSE) as BOOL,
                    );
                    if lParam != 0 {
                        /* (blank) */
                        if strncmp(
                            lParam as *mut ::core::ffi::c_char,
                            b"{\\rtf\0".as_ptr() as *const ::core::ffi::c_char,
                            5,
                        ) == 0
                            || strncmp(
                                lParam as *mut ::core::ffi::c_char,
                                b"{\\urtf\0".as_ptr() as *const ::core::ffi::c_char,
                                6,
                            ) == 0
                        {
                            /* Undocumented: WM_SETTEXT supports RTF text */
                            ME_StreamInRTFString(
                                editor,
                                0,
                                lParam as *mut ::core::ffi::c_char,
                            );
                        } else {
                            ME_SetText(
                                editor,
                                lParam as *mut ::core::ffi::c_void,
                                (TRUE) as BOOL,
                            );
                        }
                    } else {
                        TRACE!("WM_SETTEXT - NULL\n");
                    }
                    ME_SetCursorToStart(editor, &raw mut cursor);
                    ME_UpdateLinkAttribute(editor, &raw mut cursor, (INT_MAX as i32));
                    set_selection_cursors(editor, 0, 0);
                    (*editor).nModifyStep = 0;
                    ME_CommitUndo(editor);
                    ME_EmptyUndoStack(editor);
                    ME_UpdateRepaint(editor, (FALSE) as BOOL);
                    return 1 as LRESULT;
                }
                EM_CANPASTE => {
                    return paste_special(
                        editor,
                        0 as UINT,
                        core::ptr::null_mut::<REPASTESPECIAL>(),
                        (TRUE) as BOOL,
                    ) as LRESULT;
                }
                WM_PASTE | WM_MBUTTONDOWN => {
                    wParam = 0;
                    lParam = 0;
                    /* fall through */
                    paste_special(
                        editor,
                        wParam as UINT,
                        lParam as *mut REPASTESPECIAL,
                        (FALSE) as BOOL,
                    );
                    return 0 as LRESULT;
                }
                EM_PASTESPECIAL => {
                    paste_special(
                        editor,
                        wParam as UINT,
                        lParam as *mut REPASTESPECIAL,
                        (FALSE) as BOOL,
                    );
                    return 0 as LRESULT;
                }
                WM_CUT | WM_COPY => {
                    copy_or_cut(editor, (msg == WM_CUT) as BOOL);
                    return 0 as LRESULT;
                }
                WM_GETTEXTLENGTH => {
                    let mut how: GETTEXTLENGTHEX = core::mem::zeroed();
                    how.flags = (GTL_CLOSE
                        | (if (*editor).bEmulateVersion10() != 0 {
                            0
                        } else {
                            GTL_USECRLF
                        })
                        | GTL_NUMCHARS) as DWORD;
                    how.codepage = CP_UNICODE as UINT;
                    return ME_GetTextLengthEx(editor, &raw mut how) as LRESULT;
                }
                EM_GETTEXTLENGTHEX => {
                    return ME_GetTextLengthEx(editor, wParam as *mut GETTEXTLENGTHEX) as LRESULT;
                }
                WM_GETTEXT => {
                    let mut ex: GETTEXTEX = core::mem::zeroed();
                    ex.cb = (wParam as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
                    ex.flags = GT_USECRLF as DWORD;
                    ex.codepage = CP_UNICODE as UINT;
                    ex.lpDefaultChar = core::ptr::null::<CHAR>();
                    ex.lpUsedDefChar = core::ptr::null_mut::<BOOL>();
                    return ME_GetTextEx(editor, &raw mut ex, lParam) as LRESULT;
                }
                EM_GETTEXTEX => {
                    return ME_GetTextEx(editor, wParam as *mut GETTEXTEX, lParam) as LRESULT;
                }
                EM_GETSELTEXT => {
                    let mut nFrom: LONG = 0;
                    let mut nTo: LONG = 0;
                    let mut nStartCur: ::core::ffi::c_int =
                        ME_GetSelectionOfs(editor, &raw mut nFrom, &raw mut nTo);
                    let mut from: *mut ME_Cursor =
                        (*editor).pCursors.offset(nStartCur as isize) as *mut ME_Cursor;
                    return get_text_range(
                        editor,
                        lParam as *mut WCHAR,
                        from,
                        (nTo - nFrom) as ::core::ffi::c_int,
                    ) as LRESULT;
                }
                EM_GETSCROLLPOS => {
                    let mut point: *mut POINT = lParam as *mut POINT;
                    (*point).x = (*editor).horz_si.nPos as LONG;
                    (*point).y = (*editor).vert_si.nPos as LONG;
                    /* 16-bit scaled value is returned as stored in scrollinfo */
                    if (*editor).horz_si.nMax > 0xffff {
                        (*point).x = MulDiv(
                            (*point).x as ::core::ffi::c_int,
                            0xffff,
                            (*editor).horz_si.nMax,
                        ) as LONG;
                    }
                    if (*editor).vert_si.nMax > 0xffff {
                        (*point).y = MulDiv(
                            (*point).y as ::core::ffi::c_int,
                            0xffff,
                            (*editor).vert_si.nMax,
                        ) as LONG;
                    }
                    return 1 as LRESULT;
                }
                EM_GETTEXTRANGE => {
                    let mut rng: *mut TEXTRANGEW = lParam as *mut TEXTRANGEW;
                    let mut start: ME_Cursor = core::mem::zeroed();
                    let mut nStart: ::core::ffi::c_int = (*rng).chrg.cpMin as ::core::ffi::c_int;
                    let mut nEnd: ::core::ffi::c_int = (*rng).chrg.cpMax as ::core::ffi::c_int;
                    let mut textlength: ::core::ffi::c_int = ME_GetTextLength(editor);

                    /* (blank) */
                    if nStart < 0 {
                        return 0 as LRESULT;
                    }
                    if (nStart == 0 && nEnd == -1) || nEnd > textlength {
                        nEnd = textlength;
                    }
                    if nStart >= nEnd {
                        return 0 as LRESULT;
                    }

                    cursor_from_char_ofs(editor, nStart, &raw mut start);
                    return get_text_range(
                        editor,
                        (*rng).lpstrText as *mut WCHAR,
                        &raw mut start,
                        nEnd - nStart,
                    ) as LRESULT;
                }
                EM_GETLINE => {
                    let mut row: *mut ME_Row = core::ptr::null_mut::<ME_Row>();
                    let mut run: *mut ME_Run = core::ptr::null_mut::<ME_Run>();
                    let nMaxChars: ::core::ffi::c_uint = *(lParam as *mut WORD) as ::core::ffi::c_uint;
                    let mut nCharsLeft: ::core::ffi::c_uint = nMaxChars;
                    let mut dest: *mut ::core::ffi::c_char = lParam as *mut ::core::ffi::c_char;
                    let mut start: ME_Cursor = core::mem::zeroed();
                    let mut end: ME_Cursor = core::mem::zeroed();

                    /* (blank) */

                    row = row_from_row_number(editor, wParam as ::core::ffi::c_int);
                    if row.is_null() {
                        return 0 as LRESULT;
                    }

                    row_first_cursor(row, &raw mut start);
                    row_end_cursor(row, &raw mut end, (TRUE) as BOOL);
                    run = start.run;
                    while nCharsLeft != 0 {
                        let mut str: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
                        let mut nCopy: ::core::ffi::c_uint = 0;
                        let ofs: ::core::ffi::c_int = if run == start.run {
                            start.nOffset
                        } else {
                            0
                        };
                        let len: ::core::ffi::c_int = if run == end.run {
                            end.nOffset
                        } else {
                            (*run).len
                        };

                        str = get_text(run, ofs);
                        nCopy = min!(nCharsLeft, len as ::core::ffi::c_uint);

                        memcpy(
                            dest as *mut ::core::ffi::c_void,
                            str as *const ::core::ffi::c_void,
                            (nCopy as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
                        );
                        dest = dest.offset((nCopy as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as isize);
                        nCharsLeft = nCharsLeft.wrapping_sub(nCopy);
                        if run == end.run {
                            break;
                        }
                        run = row_next_run(row, run);
                    }

                    /* append line termination, space allowing */
                    if nCharsLeft > 0 {
                        *(dest as *mut WCHAR) = 0 as WCHAR;
                    }

                    /* (blank) */
                    return (nMaxChars - nCharsLeft) as LRESULT;
                }
                EM_GETLINECOUNT => {
                    let mut count: ::core::ffi::c_int = (*editor).total_rows;
                    let mut prev_run: *mut ME_Run;
                    let mut last_run: *mut ME_Run;

                    last_run = para_end_run(para_prev(editor_end_para(editor)));
                    prev_run = run_prev_all_paras(last_run);

                    if (*editor).bEmulateVersion10() != 0
                        && !prev_run.is_null()
                        && (*last_run).nCharOfs == 0
                        && (*prev_run).len == 1
                        && (*get_text(prev_run, 0) as ::core::ffi::c_int)
                            == '\r' as ::core::ffi::c_int
                    {
                        /* In 1.0 emulation, the last solitary \r at the very end of the text
                           (if one exists) is NOT a line break.
                           FIXME: this is an ugly hack. This should have a more regular model. */
                        count -= 1;
                    }

                    count = max!(1, count);
                    /* (blank) */
                    return count as LRESULT;
                }
                EM_LINEFROMCHAR => {
                    if wParam == (0 as WPARAM).wrapping_sub(1) {
                        wParam = ME_GetCursorOfs(
                            (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
                        ) as WPARAM;
                    }
                    return row_number_from_char_ofs(editor, wParam as ::core::ffi::c_int) as LRESULT;
                }
                EM_EXLINEFROMCHAR => {
                    if lParam == (-(1) as LPARAM) {
                        lParam = ME_GetCursorOfs(
                            (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
                        ) as LPARAM;
                    }
                    return row_number_from_char_ofs(editor, lParam as ::core::ffi::c_int) as LRESULT;
                }
                EM_LINEINDEX => {
                    let mut row: *mut ME_Row;
                    let mut cursor: ME_Cursor = core::mem::zeroed();
                    let mut ofs: ::core::ffi::c_int;

                    if wParam == (0 as WPARAM).wrapping_sub(1) {
                        row = row_from_cursor((*editor).pCursors);
                    } else {
                        row = row_from_row_number(editor, wParam as ::core::ffi::c_int);
                    }
                    if row.is_null() {
                        return -(1) as LRESULT;
                    }

                    row_first_cursor(row, &raw mut cursor);
                    ofs = ME_GetCursorOfs(&raw mut cursor);
                    /* (blank) */
                    return ofs as LRESULT;
                }
                EM_LINELENGTH => {
                    let mut row: *mut ME_Row;
                    let mut start_ofs: ::core::ffi::c_int;
                    let mut end_ofs: ::core::ffi::c_int;
                    let mut cursor: ME_Cursor = core::mem::zeroed();

                    if wParam == (0 as WPARAM).wrapping_sub(1) {
                        let mut from: LONG = 0;
                        let mut to: LONG = 0;
                        ME_GetSelectionOfs(editor, &mut from, &mut to);

                        cursor_from_char_ofs(editor, from, &raw mut cursor);
                        row = row_from_cursor(&raw mut cursor);
                        row_first_cursor(row, &raw mut cursor);
                        let line_start = ME_GetCursorOfs(&raw mut cursor);

                        cursor_from_char_ofs(editor, to, &raw mut cursor);
                        row = row_from_cursor(&raw mut cursor);
                        row_first_cursor(row, &raw mut cursor);
                        let line_end = ME_GetCursorOfs(&raw mut cursor);
                        row_end_cursor(row, &raw mut cursor, FALSE as BOOL);
                        let line_len = ME_GetCursorOfs(&raw mut cursor) - line_end;

                        let result = (from - line_start) + (line_end + line_len - to);
                        WINE_TRACE!("EM_LINELENGTH(-1): sel=%ld..%ld result=%d\n", from, to, result);
                        return result as LRESULT;
                    }
                    if wParam > ME_GetTextLength(editor) as WPARAM {
                        return 0 as LRESULT;
                    }
                    cursor_from_char_ofs(editor, wParam as ::core::ffi::c_int, &raw mut cursor);
                    row = row_from_cursor(&raw mut cursor);
                    row_first_cursor(row, &raw mut cursor);
                    start_ofs = ME_GetCursorOfs(&raw mut cursor);
                    row_end_cursor(row, &raw mut cursor, (FALSE) as BOOL);
                    end_ofs = ME_GetCursorOfs(&raw mut cursor);
                    /* (blank) */
                    return (end_ofs - start_ofs) as LRESULT;
                }
                EM_EXLIMITTEXT => {
                    if (lParam as ::core::ffi::c_int) < 0 {
                        return 0 as LRESULT;
                    }
                    if lParam == 0 {
                        (*editor).nTextLimit = 65536;
                    } else {
                        (*editor).nTextLimit = lParam as ::core::ffi::c_int;
                    }
                    return 0 as LRESULT;
                }
                EM_LIMITTEXT => {
                    if wParam == 0 {
                        (*editor).nTextLimit = 65536;
                    } else {
                        (*editor).nTextLimit = wParam as ::core::ffi::c_int;
                    }
                    return 0 as LRESULT;
                }
                EM_GETLIMITTEXT => {
                    return (*editor).nTextLimit as LRESULT;
                }
                EM_FINDTEXT | EM_FINDTEXTW => {
                    let mut ft: *mut FINDTEXTW = lParam as *mut FINDTEXTW;
                    return ME_FindText(
                        editor,
                        wParam as DWORD,
                        &raw mut (*ft).chrg,
                        (*ft).lpstrText as *const WCHAR,
                        core::ptr::null_mut::<CHARRANGE>(),
                    ) as LRESULT;
                }
                EM_FINDTEXTEX | EM_FINDTEXTEXW => {
                    let mut ex: *mut FINDTEXTEXW = lParam as *mut FINDTEXTEXW;
                    return ME_FindText(
                        editor,
                        wParam as DWORD,
                        &raw mut (*ex).chrg,
                        (*ex).lpstrText as *const WCHAR,
                        &raw mut (*ex).chrgText,
                    ) as LRESULT;
                }
                EM_GETZOOM => {
                    if wParam == 0 || lParam == 0 {
                        return (FALSE) as LRESULT;
                    }
                    *(wParam as *mut ::core::ffi::c_int) = (*editor).nZoomNumerator;
                    *(lParam as *mut ::core::ffi::c_int) = (*editor).nZoomDenominator;
                    return (TRUE) as LRESULT;
                }
                EM_SETZOOM => {
                    return ME_SetZoom(
                        editor,
                        wParam as ::core::ffi::c_int,
                        lParam as ::core::ffi::c_int,
                    ) as LRESULT;
                }
                EM_CHARFROMPOS => {
                    let mut cursor: ME_Cursor = core::mem::zeroed();
                    let mut pt: *mut POINTL = lParam as *mut POINTL;

                    cursor_from_coords(
                        editor,
                        (*pt).x as ::core::ffi::c_int,
                        (*pt).y as ::core::ffi::c_int,
                        &raw mut cursor,
                    );
                    return ME_GetCursorOfs(&raw mut cursor) as LRESULT;
                }
                EM_POSFROMCHAR => {
                    let mut cursor: ME_Cursor = core::mem::zeroed();
                    let mut nCharOfs: ::core::ffi::c_int;
                    let mut nLength: ::core::ffi::c_int;
                    let mut pt: POINTL = POINTL {
                        x: 0 as LONG,
                        y: 0 as LONG,
                    };

                    nCharOfs = wParam as ::core::ffi::c_int;
                    /* detect which API version we're dealing with */
                    if wParam >= 0x40000 {
                        nCharOfs = lParam as ::core::ffi::c_int;
                    }
                    nLength = ME_GetTextLength(editor);
                    nCharOfs = min!(nCharOfs, nLength);
                    nCharOfs = max!(nCharOfs, 0);

                    cursor_from_char_ofs(editor, nCharOfs, &raw mut cursor);
                    pt.y = (*cursor.run).pt.y;
                    pt.x = (*cursor.run).pt.x
                        + ME_PointFromChar(editor, cursor.run, cursor.nOffset, (TRUE) as BOOL) as LONG;
                    pt.y += (*cursor.para).pt.y + (*editor).rcFormat.top;
                    pt.x += (*editor).rcFormat.left;

                    pt.x -= (*editor).horz_si.nPos as LONG;
                    pt.y -= (*editor).vert_si.nPos as LONG;

                    if wParam >= 0x40000 {
                        *(wParam as *mut POINTL) = pt;
                    }

                    return (if wParam >= 0x40000 {
                        0
                    } else {
                        MAKELONG!(pt.x, pt.y)
                    }) as LRESULT;
                }
                WM_LBUTTONDBLCLK | WM_LBUTTONDOWN => {
                    ME_CommitUndo(editor); /* End coalesced undos for typed characters */
                    ITextHost_TxSetFocus!((*editor).texthost);
                    ME_LButtonDown(
                        editor,
                        LOWORD!(lParam) as ::core::ffi::c_short as ::core::ffi::c_int,
                        HIWORD!(lParam) as ::core::ffi::c_short as ::core::ffi::c_int,
                        ME_CalculateClickCount(editor, msg, wParam, lParam),
                    );
                    ITextHost_TxSetCapture!((*editor).texthost, TRUE);
                    (*editor).bMouseCaptured = (TRUE as i32);
                    link_notify(editor, msg, wParam, lParam);
                    break 'sw;
                }
                WM_MOUSEMOVE => {
                    if (*editor).bMouseCaptured != 0 {
                        ME_MouseMove(
                            editor,
                            LOWORD!(lParam) as ::core::ffi::c_short as ::core::ffi::c_int,
                            HIWORD!(lParam) as ::core::ffi::c_short as ::core::ffi::c_int,
                        );
                    } else {
                        link_notify(editor, msg, wParam, lParam);
                    }
                    break 'sw;
                }
                WM_LBUTTONUP => {
                    if (*editor).bMouseCaptured != 0 {
                        ITextHost_TxSetCapture!((*editor).texthost, FALSE);
                        (*editor).bMouseCaptured = (FALSE as i32);
                    }
                    if (*editor).nSelectionType as ::core::ffi::c_uint
                        == stDocument as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        (*editor).nSelectionType = stPosition;
                    } else {
                        link_notify(editor, msg, wParam, lParam);
                    }
                    break 'sw;
                }
                WM_RBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => {
                    ME_CommitUndo(editor); /* End coalesced undos for typed characters */
                    link_notify(editor, msg, wParam, lParam);
                    break 'dd;
                }
                WM_CONTEXTMENU => {
                    if ME_ShowContextMenu(
                        editor,
                        LOWORD!(lParam) as ::core::ffi::c_short as ::core::ffi::c_int,
                        HIWORD!(lParam) as ::core::ffi::c_short as ::core::ffi::c_int,
                    ) == 0
                    {
                        break 'dd;
                    }
                    break 'sw;
                }
                WM_SETFOCUS => {
                    (*editor).bHaveFocus = (TRUE as i32);
                    create_caret(editor);
                    update_caret(editor);
                    ITextHost_TxNotify!(
                        (*editor).texthost,
                        EN_SETFOCUS,
                        core::ptr::null_mut::<::core::ffi::c_void>(),
                    );
                    if (*editor).bHideSelection == 0 && ((*editor).props & TXTBIT_HIDESELECTION) != 0 {
                        ME_InvalidateSelection(editor);
                    }
                    return 0 as LRESULT;
                }
                WM_KILLFOCUS => {
                    ME_CommitUndo(editor); /* End coalesced undos for typed characters */
                    (*editor).bHaveFocus = (FALSE as i32);
                    (*editor).wheel_remain = 0;
                    hide_caret(editor);
                    DestroyCaret();
                    ITextHost_TxNotify!(
                        (*editor).texthost,
                        EN_KILLFOCUS,
                        core::ptr::null_mut::<::core::ffi::c_void>(),
                    );
                    if (*editor).bHideSelection == 0 && ((*editor).props & TXTBIT_HIDESELECTION) != 0 {
                        ME_InvalidateSelection(editor);
                    }
                    return 0 as LRESULT;
                }
                WM_COMMAND => {
                    TRACE!("editor wnd command = %d\n", LOWORD!(wParam) as ::core::ffi::c_int);
                    return 0 as LRESULT;
                }
                WM_KEYDOWN => {
                    if ME_KeyDown(editor, LOWORD!(wParam)) != 0 {
                        return 0 as LRESULT;
                    }
                    break 'dd;
                }
                WM_CHAR => {
                    return handle_wm_char(editor, (wParam) as WCHAR, lParam) as LRESULT;
                }
                WM_UNICHAR => {
                    if wParam == (UNICODE_NOCHAR as WPARAM) {
                        return TRUE as LRESULT;
                    }
                    if wParam <= 0x000fffff {
                        if wParam > 0xffff {
                            /* convert to surrogates */
                            wParam -= 0x10000;
                            handle_wm_char(
                                editor,
                                ((wParam >> 10).wrapping_add(0xd800)) as WCHAR,
                                0 as LPARAM,
                            );
                            handle_wm_char(
                                editor,
                                ((wParam & 0x03ff).wrapping_add(0xdc00)) as WCHAR,
                                0 as LPARAM,
                            );
                        } else {
                            handle_wm_char(editor, wParam as WCHAR, 0 as LPARAM);
                        }
                    }
                    return 0 as LRESULT;
                }
                EM_STOPGROUPTYPING => {
                    ME_CommitUndo(editor); /* End coalesced undos for typed characters */
                    return 0 as LRESULT;
                }
                WM_HSCROLL => {
                    let scrollUnit: ::core::ffi::c_int = 7;

                    match (LOWORD!(wParam) as ::core::ffi::c_int) as u32 {
                        SB_LEFT => {
                            scroll_abs(
                                editor,
                                0,
                                0,
                                (TRUE) as BOOL,
                            );
                        }
                        SB_RIGHT => {
                            scroll_abs(
                                editor,
                                (*editor).horz_si.nMax - (*editor).horz_si.nPage as ::core::ffi::c_int,
                                (*editor).vert_si.nMax - (*editor).vert_si.nPage as ::core::ffi::c_int,
                                (TRUE) as BOOL,
                            );
                        }
                        SB_LINELEFT => {
                            ME_ScrollLeft(editor, scrollUnit);
                        }
                        SB_LINERIGHT => {
                            ME_ScrollRight(editor, scrollUnit);
                        }
                        SB_PAGELEFT => {
                            ME_ScrollLeft(editor, (*editor).sizeWindow.cx);
                        }
                        SB_PAGERIGHT => {
                            ME_ScrollRight(editor, (*editor).sizeWindow.cx);
                        }
                        SB_THUMBTRACK | SB_THUMBPOSITION => {
                            let mut pos: ::core::ffi::c_int = HIWORD!(wParam) as ::core::ffi::c_int;
                            if (*editor).horz_si.nMax > 0xffff {
                                pos = MulDiv(pos, (*editor).horz_si.nMax, 0xffff);
                            }
                            scroll_h_abs(editor, pos, (FALSE) as BOOL);
                        }
                        _ => {}
                    }
                    break 'sw;
                }
                EM_SCROLL /* fall through */
                | WM_VSCROLL => {
                    let mut origNPos: ::core::ffi::c_int;
                    let lineHeight: ::core::ffi::c_int = get_default_line_height(editor);

                    origNPos = (*editor).vert_si.nPos;

                    match (LOWORD!(wParam) as ::core::ffi::c_int) as u32 {
                        SB_TOP => {
                            scroll_abs(
                                editor,
                                0,
                                0,
                                (TRUE) as BOOL,
                            );
                        }
                        SB_BOTTOM => {
                            scroll_abs(
                                editor,
                                (*editor).horz_si.nMax - (*editor).horz_si.nPage as ::core::ffi::c_int,
                                (*editor).vert_si.nMax - (*editor).vert_si.nPage as ::core::ffi::c_int,
                                (TRUE) as BOOL,
                            );
                        }
                        SB_LINEUP => {
                            ME_ScrollUp(editor, lineHeight);
                        }
                        SB_LINEDOWN => {
                            ME_ScrollDown(editor, lineHeight);
                        }
                        SB_PAGEUP => {
                            ME_ScrollUp(editor, (*editor).sizeWindow.cy);
                        }
                        SB_PAGEDOWN => {
                            ME_ScrollDown(editor, (*editor).sizeWindow.cy);
                        }
                        SB_THUMBTRACK | SB_THUMBPOSITION => {
                            let mut pos: ::core::ffi::c_int = HIWORD!(wParam) as ::core::ffi::c_int;
                            if (*editor).vert_si.nMax > 0xffff {
                                pos = MulDiv(pos, (*editor).vert_si.nMax, 0xffff);
                            }
                            scroll_v_abs(editor, pos, (FALSE) as BOOL);
                        }
                        _ => {}
                    }
                    if msg == EM_SCROLL {
                        return (0x00010000
                            | ((((*editor).vert_si.nPos - origNPos) / lineHeight) & 0xffff))
                            as LRESULT;
                    }
                    break 'sw;
                }
                WM_MOUSEWHEEL => {
                    let mut delta: ::core::ffi::c_int = GET_WHEEL_DELTA_WPARAM!(wParam) as ::core::ffi::c_int;
                    let mut ctrl_is_down: BOOL = (GetKeyState((VK_CONTROL as i32)) as BOOL)
                        & 0x8000;

                    /* if scrolling changes direction, ignore left overs */
                    if (delta < 0 && (*editor).wheel_remain < 0)
                        || (delta > 0 && (*editor).wheel_remain > 0)
                    {
                        (*editor).wheel_remain += delta;
                    } else {
                        (*editor).wheel_remain = delta;
                    }

                    if (*editor).wheel_remain != 0 {
                        if ctrl_is_down != 0 {
                            let mut numerator: ::core::ffi::c_int;
                            if (*editor).nZoomNumerator == 0 || (*editor).nZoomDenominator == 0 {
                                numerator = 100;
                            } else {
                                numerator = (*editor).nZoomNumerator * 100
                                    / (*editor).nZoomDenominator;
                            }
                            numerator += calc_wheel_change(
                                &raw mut (*editor).wheel_remain,
                                10,
                            );
                            if numerator >= 10 && numerator <= 500 {
                                ME_SetZoom(editor, numerator, 100);
                            }
                        } else {
                            let mut max_lines: UINT = 3;
                            let mut lines: ::core::ffi::c_int = 0;

                            SystemParametersInfoW(
                                SPI_GETWHEELSCROLLLINES as UINT,
                                0 as UINT,
                                &raw mut max_lines as *mut ::core::ffi::c_void,
                                0 as UINT,
                            );
                            if max_lines != 0 {
                                lines = calc_wheel_change(&raw mut (*editor).wheel_remain, max_lines as ::core::ffi::c_int);
                            }
                            if lines != 0 {
                                ME_ScrollDown(
                                    editor,
                                    -lines * get_default_line_height(editor),
                                );
                            }
                        }
                    }
                    break 'sw;
                }
                EM_REQUESTRESIZE => {
                    ME_SendRequestResize(editor, (TRUE) as BOOL);
                    return 0 as LRESULT;
                }
                /* IME messages to make richedit controls IME aware */
                WM_IME_SETCONTEXT => {
                    /* REACTOS */
                    if false {
                        /* FIXME: Condition */
                        lParam &= !(ISC_SHOWUICOMPOSITIONWINDOW as LPARAM);
                    }

                    if wParam != 0 {
                        let mut hIMC: HIMC = ImmGetContext((*editor).hWnd);
                        let mut pIC: LPINPUTCONTEXTDX = ImmLockIMC(hIMC) as LPINPUTCONTEXTDX;
                        if !pIC.is_null() {
                            (*pIC).dwUIFlags &= !(0x40000);
                            ImmUnlockIMC(hIMC);
                        }
                        if false {
                            /* FIXME: Condition */
                            ImmNotifyIME(
                                hIMC,
                                NI_COMPOSITIONSTR,
                                CPS_CANCEL,
                                0,
                            );
                        }
                        ImmReleaseContext((*editor).hWnd, hIMC);
                    }

                    return DefWindowProcW((*editor).hWnd, msg, wParam, lParam) as LRESULT;
                }
                WM_IME_CONTROL => {
                    return DefWindowProcW((*editor).hWnd, msg, wParam, lParam) as LRESULT;
                }
                WM_IME_SELECT => {
                    return DefWindowProcW((*editor).hWnd, msg, wParam, lParam) as LRESULT;
                }
                WM_IME_COMPOSITIONFULL => {
                    return 0 as LRESULT;
                }
                WM_IME_STARTCOMPOSITION => {
                    /* REACTOS branch active */
                    if true {
                        return DefWindowProcW((*editor).hWnd, msg, wParam, lParam) as LRESULT;
                    }
                    #[cfg(any())] // C: #else of #ifdef __REACTOS__
                    if false {
                        (*editor).imeStartIndex =
                            ME_GetCursorOfs((*editor).pCursors.offset(0 as isize) as *mut ME_Cursor);
                        ME_DeleteSelection(editor);
                        ME_CommitUndo(editor);
                        ME_UpdateRepaint(editor, (FALSE) as BOOL);
                    }
                    return 0 as LRESULT;
                }
                WM_IME_COMPOSITION => {
                    let mut hIMC: HIMC;

                    let style: *mut ME_Style = style_get_insert_style(editor, (*editor).pCursors);
                    hIMC = ITextHost_TxImmGetContext!((*editor).texthost);
                    ME_DeleteSelection(editor);
                    ME_SaveTempStyle(editor, style);
                    if (lParam & ((GCS_RESULTSTR | GCS_COMPSTR) as LPARAM)) != 0 {
                        let mut lpCompStr: LPWSTR = core::ptr::null_mut::<WCHAR>();
                        let mut dwBufLen: DWORD;
                        let mut dwIndex: DWORD = (lParam & GCS_RESULTSTR as LPARAM) as DWORD;
                        if dwIndex == 0 {
                            dwIndex = GCS_COMPSTR;
                        }

                        dwBufLen = ImmGetCompositionStringW(hIMC, dwIndex, core::ptr::null_mut(), 0)
                            as DWORD;
                        lpCompStr = malloc(
                            (dwBufLen as usize).wrapping_add(core::mem::size_of::<WCHAR>()),
                        ) as LPWSTR;
                        ImmGetCompositionStringW(hIMC, dwIndex, lpCompStr as LPVOID, dwBufLen);
                        *lpCompStr.offset((dwBufLen as usize).wrapping_div(core::mem::size_of::<WCHAR>()) as isize) =
                            0 as WCHAR;
                        /* REACTOS: the following block is compiled out */
                        if false {
                            ME_InsertTextFromCursor(
                                editor,
                                0 as ::core::ffi::c_int,
                                lpCompStr as *const WCHAR,
                                (dwBufLen as usize / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
                                style,
                            );
                        }
                        free(lpCompStr as *mut ::core::ffi::c_void);

                        /* REACTOS: the following block is compiled out */
                        // C: the non-__REACTOS__ IME branch (imeStartIndex is absent from the __REACTOS__ layout).
                        #[cfg(any())]
                        if false {
                            if dwIndex == GCS_COMPSTR {
                                set_selection_cursors(
                                    editor,
                                    (*editor).imeStartIndex,
                                    (*editor).imeStartIndex
                                        + (dwBufLen as usize / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
                                );
                            } else {
                                (*editor).imeStartIndex =
                                    ME_GetCursorOfs((*editor).pCursors.offset(0 as isize) as *mut ME_Cursor);
                            }
                        }
                    }
                    ITextHost_TxImmReleaseContext!((*editor).texthost, hIMC);
                    ME_ReleaseStyle(style);
                    ME_CommitUndo(editor);
                    ME_UpdateRepaint(editor, (FALSE) as BOOL);
                    if true {
                        return DefWindowProcW((*editor).hWnd, msg, wParam, lParam) as LRESULT;
                    }
                    return 0 as LRESULT;
                }
                WM_IME_ENDCOMPOSITION => {
                    /* REACTOS branch active */
                    if true {
                        return DefWindowProcW((*editor).hWnd, msg, wParam, lParam) as LRESULT;
                    }
                    ME_DeleteSelection(editor);
                    // C: editor->imeStartIndex = -1; is compiled out under __REACTOS__ (editor.c:4221 #else branch).
                    return 0 as LRESULT;
                }
                EM_GETOLEINTERFACE => {
                    IRichEditOle_AddRef((*editor).richole);
                    *(lParam as *mut *mut IRichEditOle) = (*editor).richole;
                    return 1 as LRESULT;
                }

                EM_SETOLECALLBACK => {
                    if !(*editor).lpOleCallback.is_null() {
                        IRichEditOleCallback_Release((*editor).lpOleCallback as *mut IRichEditOleCallback);
                    }
                    (*editor).lpOleCallback = lParam as *mut IRichEditOleCallback as LPRICHEDITOLECALLBACK;
                    if !(*editor).lpOleCallback.is_null() {
                        IRichEditOleCallback_AddRef((*editor).lpOleCallback as *mut IRichEditOleCallback);
                    }
                    return TRUE as LRESULT;
                }
                EM_GETWORDBREAKPROC => {
                    return ::core::mem::transmute::<EDITWORDBREAKPROCW, LRESULT>((*editor).pfnWordBreak);
                }
                EM_SETWORDBREAKPROC => {
                    let mut pfnOld: EDITWORDBREAKPROCW = (*editor).pfnWordBreak;

                    (*editor).pfnWordBreak = ::core::mem::transmute::<LPARAM, EDITWORDBREAKPROCW>(lParam);
                    return ::core::mem::transmute::<EDITWORDBREAKPROCW, LRESULT>(pfnOld);
                }
                EM_GETTEXTMODE => {
                    return (*editor).mode as LRESULT;
                }
                EM_SETTEXTMODE => {
                    let mut mask: ::core::ffi::c_int = 0;
                    let mut changes: ::core::ffi::c_int = 0;

                    if ME_GetTextLength(editor) != 0
                        || list_empty(&raw mut (*editor).undo_stack) == 0
                        || list_empty(&raw mut (*editor).redo_stack) == 0
                    {
                        return E_UNEXPECTED as LRESULT;
                    }

                    /* Check for mutually exclusive flags in adjacent bits of wParam */
                    if (wParam & ((TM_RICHTEXT | TM_MULTILEVELUNDO | TM_MULTICODEPAGE) as WPARAM))
                        & ((wParam & ((TM_PLAINTEXT | TM_SINGLELEVELUNDO | TM_SINGLECODEPAGE) as WPARAM))
                            << 1)
                        != 0
                    {
                        return E_INVALIDARG as LRESULT;
                    }

                    if (wParam & ((TM_RICHTEXT | TM_PLAINTEXT) as WPARAM)) != 0 {
                        mask |= (TM_RICHTEXT | TM_PLAINTEXT) as i32;
                        changes = (changes as WPARAM
                            | (wParam & ((TM_RICHTEXT | TM_PLAINTEXT) as WPARAM)))
                            as ::core::ffi::c_int;
                        if (wParam & (TM_PLAINTEXT as WPARAM)) != 0 {
                            /* Clear selection since it should be possible to select the
                             * end of text run for rich text */
                            ME_InvalidateSelection(editor);
                            ME_SetCursorToStart(
                                editor,
                                (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
                            );
                            *(*editor).pCursors.offset(1 as isize) =
                                *(*editor).pCursors.offset(0 as isize);
                            /* plain text can only have the default style. */
                            ME_ClearTempStyle(editor);
                            ME_AddRefStyle((*(*editor).pBuffer).pDefaultStyle);
                            ME_ReleaseStyle((*(*(*editor).pCursors.offset(0 as isize)).run).style);
                            (*(*(*editor).pCursors.offset(0 as isize)).run).style =
                                (*(*editor).pBuffer).pDefaultStyle;
                        }
                    }
                    /* FIXME: Currently no support for undo level and code page options */
                    (*editor).mode = ((*editor).mode & !mask) | changes;
                    return 0 as LRESULT;
                }
                EM_SETTARGETDEVICE => {
                    if wParam == 0 {
                        let mut new: BOOL = (lParam == 0 as LPARAM
                            && ((*editor).props & TXTBIT_MULTILINE) != 0)
                            as ::core::ffi::c_int as BOOL;
                        if (*editor).nAvailWidth != 0 || (*editor).bWordWrap != new {
                            (*editor).bWordWrap = new;
                            (*editor).nAvailWidth = 0; /* wrap to client area */
                            ME_RewrapRepaint(editor);
                        }
                    } else {
                        let mut width: ::core::ffi::c_int =
                            max!(0 as LPARAM, lParam) as ::core::ffi::c_int;
                        if ((*editor).props & TXTBIT_MULTILINE) != 0
                            && ((*editor).bWordWrap == 0 || (*editor).nAvailWidth != width)
                        {
                            (*editor).nAvailWidth = width;
                            (*editor).bWordWrap = (TRUE as i32);
                            ME_RewrapRepaint(editor);
                        }
                        FIXME!("EM_SETTARGETDEVICE doesn't use non-NULL target devices\n");
                    }
                    return TRUE as LRESULT;
                }
                _ => {
                    break 'dd;
                }
            }
        }
        /* do_default: */
        *phresult = S_FALSE;
    }
    return 0 as LRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetTextW(
    editor: *mut ME_TextEditor,
    buffer: *mut WCHAR,
    buflen: core::ffi::c_int,
    start: *const ME_Cursor,
    srcChars: core::ffi::c_int,
    bCRLF: BOOL,
    bEOP: BOOL,
) -> core::ffi::c_int {
    fn min(a: core::ffi::c_int, b: core::ffi::c_int) -> core::ffi::c_int {
        if a < b { a } else { b }
    }

    let mut buffer = buffer;
    let mut buflen = buflen;
    let mut srcChars = srcChars;
    let mut bCRLF = bCRLF;
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut next_run: *mut ME_Run = core::ptr::null_mut();
    let pStart: *const WCHAR = buffer;
    let mut str_: *const WCHAR = core::ptr::null();
    let mut nLen: core::ffi::c_int;

    /* bCRLF flag is only honored in 2.0 and up. 1.0 must always return text verbatim */
    if (*editor).bEmulateVersion10() != 0 {
        bCRLF = (FALSE as i32);
    }

    run = (*start).run;
    next_run = run_next_all_paras(run);

    nLen = (*run).len - (*start).nOffset;
    str_ = get_text(run, (*start).nOffset);

    while srcChars != 0 && buflen != 0 && !next_run.is_null() {
        if bCRLF != 0
            && ((*run).nFlags & (MERF_ENDPARA as i32)) != 0
            && (!(*run).nFlags & (MERF_ENDCELL as i32)) != 0
        {
            if buflen == 1 {
                break;
            }
            /* FIXME: native fails to reduce srcChars here for WM_GETTEXT or
             *        EM_GETTEXTEX, however, this is done for copying text which
             *        also uses this function. */
            srcChars -= min(nLen, srcChars);
            nLen = 2;
            str_ = RUSTCONV_WSTR_80E09B2F645F.as_ptr();
        } else {
            nLen = min(nLen, srcChars);
            srcChars -= nLen;
        }

        nLen = min(nLen, buflen);
        buflen -= nLen;

        CopyMemory!(
            buffer as *mut core::ffi::c_void,
            str_ as *const core::ffi::c_void,
            core::mem::size_of::<WCHAR>() * (nLen as usize),
        );

        buffer = buffer.offset(nLen as isize);

        run = next_run;
        next_run = run_next_all_paras(run);

        nLen = (*run).len;
        str_ = get_text(run, 0);
    }
    /* append '\r' to the last paragraph. */
    if run == para_end_run(para_prev(editor_end_para(editor)))
        && bEOP != 0
        && buflen != 0
    {
        *buffer = '\r' as WCHAR;
        buffer = buffer.offset(1);
    }
    *buffer = 0;
    return buffer.offset_from(pStart) as core::ffi::c_int;
}

unsafe extern "C" fn wchar_comp(key: *const core::ffi::c_void, elem: *const core::ffi::c_void) -> core::ffi::c_int {
    return *(key as *const u16) as core::ffi::c_int - *(elem as *const u16) as core::ffi::c_int;
}

unsafe extern "C" fn isurlneutral(mut c: WCHAR) -> BOOL {
    /* NB this list is sorted */
    static neutral_chars: [WCHAR; 18] = [
    0x0021u16, 0x0022, 0x0027, 0x0028, 0x0029, 0x002C, 0x002D, 0x002E, 0x003A, 0x003B,
    0x003C, 0x003E, 0x003F, 0x005B, 0x005D, 0x007B, 0x007D, 0x0000,
];

    /* Some shortcuts */
    if isalnum(c as core::ffi::c_int) != 0 {
        return (FALSE) as BOOL;
    }
    if c > 0x007Du16 {
        return (FALSE) as BOOL;
    }

    return (!bsearch(
        core::ptr::addr_of!(c) as *const core::ffi::c_void,
        core::ptr::addr_of!(neutral_chars) as *const WCHAR as *const core::ffi::c_void,
        (ARRAY_SIZE!(neutral_chars) - 1) as _,
        core::mem::size_of::<WCHAR>(),
        Some(
            wchar_comp
                as unsafe extern "C" fn(
                    *const core::ffi::c_void,
                    *const core::ffi::c_void,
                ) -> core::ffi::c_int,
        ),
    )
    .is_null()) as core::ffi::c_int;
}

unsafe extern "C" fn ME_FindNextURLCandidate(
    editor: *mut ME_TextEditor,
    start: *const ME_Cursor,
    mut nChars: core::ffi::c_int,
    candidate_min: *mut ME_Cursor,
    candidate_max: *mut ME_Cursor,
) -> BOOL {
    let mut cursor: ME_Cursor = *start;
    let mut neutral_end: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };
    let mut space_end: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };
    let mut candidateStarted: BOOL = (FALSE as i32);
    let mut quoted: BOOL = (FALSE as i32);
    let mut c: WCHAR = 0;

    'done: {
        while nChars > 0 {
            let str: *mut WCHAR = get_text(cursor.run, 0);
            let run_len: core::ffi::c_int = (*cursor.run).len;

            nChars -= run_len - cursor.nOffset;

            /* Find start of candidate */
            if candidateStarted == 0 {
                while cursor.nOffset < run_len {
                    c = *str.offset(cursor.nOffset as isize);
                    if iswspace(c) == 0 && isurlneutral(c) == 0 {
                        *candidate_min = cursor;
                        candidateStarted = (TRUE as i32);
                        neutral_end.para = core::ptr::null_mut();
                        space_end.para = core::ptr::null_mut();
                        cursor.nOffset += 1;
                        break;
                    }
                    quoted = (c as core::ffi::c_int == '<' as core::ffi::c_int) as core::ffi::c_int as BOOL;
                    cursor.nOffset += 1;
                }
            }

            /* Find end of candidate */
            if candidateStarted != 0 {
                while cursor.nOffset < run_len {
                    c = *str.offset(cursor.nOffset as isize);
                    if iswspace(c) != 0 {
                        if quoted != 0 && c != '\r' as WCHAR {
                            if space_end.para.is_null() {
                                if !neutral_end.para.is_null() {
                                    space_end = neutral_end;
                                } else {
                                    space_end = cursor;
                                }
                            }
                        } else {
                            break 'done;
                        }
                    } else if isurlneutral(c) != 0 {
                        if quoted != 0 && c == '>' as WCHAR {
                            neutral_end.para = core::ptr::null_mut();
                            space_end.para = core::ptr::null_mut();
                            break 'done;
                        }
                        if neutral_end.para.is_null() {
                            neutral_end = cursor;
                        }
                    } else {
                        neutral_end.para = core::ptr::null_mut();
                    }

                    cursor.nOffset += 1;
                }
            }

            cursor.nOffset = 0;
            if cursor_next_run(core::ptr::addr_of_mut!(cursor), (TRUE) as BOOL) == 0 {
                break 'done;
            }
        }
    }

    if candidateStarted != 0 {
        if !space_end.para.is_null() {
            *candidate_max = space_end;
        } else if !neutral_end.para.is_null() {
            *candidate_max = neutral_end;
        } else {
            *candidate_max = cursor;
        }
        return (TRUE) as BOOL;
    }
    *candidate_min = cursor;
    *candidate_max = *candidate_min;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn ME_IsCandidateAnURL(
    editor: *mut ME_TextEditor,
    start: *const ME_Cursor,
    nChars: c_int,
) -> BOOL {
    #[repr(C)]
    struct prefix_s {
        text: [WCHAR; MAX_PREFIX_LEN + 1],
        length: c_int,
    }
    let wide_text: [*const u16; 12] = [
        RUSTCONV_WSTR_253B99552237.as_ptr(),
        RUSTCONV_WSTR_68BF066739EC.as_ptr(),
        RUSTCONV_WSTR_BC460036F2EF.as_ptr(),
        RUSTCONV_WSTR_5DBCC383DEC2.as_ptr(),
        RUSTCONV_WSTR_741E19193FC8.as_ptr(),
        RUSTCONV_WSTR_DE091877802D.as_ptr(),
        RUSTCONV_WSTR_7D4A561C03BE.as_ptr(),
        RUSTCONV_WSTR_4BD21FA34396.as_ptr(),
        RUSTCONV_WSTR_22E264406D75.as_ptr(),
        RUSTCONV_WSTR_F4399664C791.as_ptr(),
        RUSTCONV_WSTR_914188520D5C.as_ptr(),
        RUSTCONV_WSTR_B912FB191F21.as_ptr(),
    ];
    let wide_len: [c_int; 12] = [
        (ARRAY_SIZE!(RUSTCONV_WSTR_253B99552237) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_68BF066739EC) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_BC460036F2EF) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_5DBCC383DEC2) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_741E19193FC8) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_DE091877802D) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_7D4A561C03BE) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_4BD21FA34396) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_22E264406D75) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_F4399664C791) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_914188520D5C) - 1) as c_int,
        (ARRAY_SIZE!(RUSTCONV_WSTR_B912FB191F21) - 1) as c_int,
    ];
    let mut prefixes: [prefix_s; 12] = core::mem::zeroed();
    let mut k: usize = 0;
    while k < 12 {
        core::ptr::copy_nonoverlapping(
            wide_text[k],
            (*prefixes.as_mut_ptr().add(k)).text.as_mut_ptr(),
            (wide_len[k] as usize) + 1,
        );
        prefixes[k].length = wide_len[k];
        k += 1;
    }
    let mut bufferW: [WCHAR; MAX_PREFIX_LEN + 1] =
        [0; MAX_PREFIX_LEN + 1];
    let mut i: c_uint;

    ME_GetTextW(
        editor,
        core::ptr::addr_of_mut!(bufferW) as *mut WCHAR,
        MAX_PREFIX_LEN as c_int,
        start,
        nChars,
        (FALSE) as BOOL,
        (FALSE) as BOOL,
    );
    i = 0 as c_uint;
    while (i as usize) < ARRAY_SIZE!(prefixes) as usize {
        'next: {
            if nChars < prefixes[i as usize].length {
                break 'next;
            }
            if memcmp(
                prefixes[i as usize].text.as_ptr() as *const c_void,
                core::ptr::addr_of_mut!(bufferW) as *const c_void,
                (prefixes[i as usize].length as size_t)
                    .wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
            ) == 0
            {
                return (TRUE) as BOOL;
            }
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn ME_UpdateLinkAttribute(editor: *mut ME_TextEditor, start: *mut ME_Cursor, mut nChars: ::core::ffi::c_int) -> BOOL {
    let mut modified: BOOL = (FALSE as i32);
    let mut startCur: ME_Cursor = *start;

    if (*editor).AutoURLDetect_bEnable == 0 {
        return (FALSE) as BOOL;
    }

    loop {
        let mut link: CHARFORMAT2W = core::mem::zeroed::<CHARFORMAT2W>();
        let mut candidateStart: ME_Cursor = core::mem::zeroed::<ME_Cursor>();
        let mut candidateEnd: ME_Cursor = core::mem::zeroed::<ME_Cursor>();

        if ME_FindNextURLCandidate(
            editor,
            core::ptr::addr_of_mut!(startCur),
            nChars,
            core::ptr::addr_of_mut!(candidateStart),
            core::ptr::addr_of_mut!(candidateEnd),
        ) != 0
        {
            /* Section before candidate is not an URL */
            let cMin: ::core::ffi::c_int = ME_GetCursorOfs(core::ptr::addr_of_mut!(candidateStart));
            let cMax: ::core::ffi::c_int = ME_GetCursorOfs(core::ptr::addr_of_mut!(candidateEnd));

            if ME_IsCandidateAnURL(editor, core::ptr::addr_of_mut!(candidateStart), cMax - cMin) == 0 {
                candidateStart = candidateEnd;
            }
            nChars -= cMax - ME_GetCursorOfs(core::ptr::addr_of_mut!(startCur));
        } else {
            /* No more candidates until end of selection */
            nChars = 0;
        }

        if startCur.run != candidateStart.run || startCur.nOffset != candidateStart.nOffset {
            /* CFE_LINK effect should be consistently unset */
            link.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;
            ME_GetCharFormat(
                editor,
                core::ptr::addr_of_mut!(startCur),
                core::ptr::addr_of_mut!(candidateStart),
                core::ptr::addr_of_mut!(link),
            );
            if (link.dwMask & CFM_LINK) == 0 || (link.dwEffects & CFE_LINK) != 0 {
                /* CFE_LINK must be unset from this range */
                memset(
                    core::ptr::addr_of_mut!(link) as *mut ::core::ffi::c_void,
                    0,
                    ::core::mem::size_of::<CHARFORMAT2W>() as size_t,
                );
                link.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;
                link.dwMask = CFM_LINK;
                link.dwEffects = 0;
                ME_SetCharFormat(
                    editor,
                    core::ptr::addr_of_mut!(startCur),
                    core::ptr::addr_of_mut!(candidateStart),
                    core::ptr::addr_of_mut!(link),
                );
                /* Update candidateEnd since setting character formats may split
                 * runs, which can cause a cursor to be at an invalid offset within
                 * a split run. */
                while candidateEnd.nOffset >= (*candidateEnd.run).len {
                    candidateEnd.nOffset -= (*candidateEnd.run).len;
                    candidateEnd.run = run_next_all_paras(candidateEnd.run);
                }
                modified = (TRUE as i32);
            }
        }

        if candidateStart.run != candidateEnd.run || candidateStart.nOffset != candidateEnd.nOffset {
            /* CFE_LINK effect should be consistently set */
            link.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;
            ME_GetCharFormat(
                editor,
                core::ptr::addr_of_mut!(candidateStart),
                core::ptr::addr_of_mut!(candidateEnd),
                core::ptr::addr_of_mut!(link),
            );
            if (link.dwMask & CFM_LINK) == 0 || (link.dwEffects & CFE_LINK) == 0 {
                /* CFE_LINK must be set on this range */
                memset(
                    core::ptr::addr_of_mut!(link) as *mut ::core::ffi::c_void,
                    0,
                    ::core::mem::size_of::<CHARFORMAT2W>() as size_t,
                );
                link.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;
                link.dwMask = CFM_LINK;
                link.dwEffects = CFE_LINK;
                ME_SetCharFormat(
                    editor,
                    core::ptr::addr_of_mut!(candidateStart),
                    core::ptr::addr_of_mut!(candidateEnd),
                    core::ptr::addr_of_mut!(link),
                );
                modified = (TRUE as i32);
            }
        }

        startCur = candidateEnd;
        if !(nChars > 0) {
            break;
        }
    }
    return modified;
}
