use crate::riched20::undo::ME_CommitUndo;
use crate::riched20::run::ME_GetCharFormat;
use crate::riched20::caret::ME_GetCursorOfs;
use crate::riched20::clipboard::ME_GetDataObject;
use crate::riched20::caret::ME_GetSelection;
use crate::riched20::caret::ME_GetSelectionOfs;
use crate::riched20::caret::ME_GetTextLength;
use crate::riched20::caret::ME_InsertTextFromCursor;
use crate::riched20::caret::ME_InternalDeleteText;
use crate::riched20::caret::ME_MoveCursorChars;
use crate::riched20::undo::ME_Redo;
use crate::riched20::style::ME_ReleaseStyle;
use crate::riched20::paint::ME_RewrapRepaint;
use crate::riched20::run::ME_SetCharFormat;
use crate::riched20::undo::ME_Undo;
use crate::riched20::paint::ME_UpdateRepaint;
use crate::riched20::paint::ME_UpdateScrollBar;
use crate::riched20::wrap::ME_WrapMarkedParagraphs;
use crate::riched20::caret::cursor_coords;
use crate::riched20::run::cursor_from_char_ofs;
use crate::riched20::undo::editor_disable_undo;
use crate::riched20::undo::editor_enable_undo;
use crate::riched20::caret::editor_insert_oleobj;
use crate::riched20::para::para_next;
use crate::riched20::run::run_char_ofs;
use crate::riched20::paint::scroll_abs;
use crate::riched20::style::style_get_insert_style;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_E9A72DDF42EB: [u16; 7] = [0x0053u16, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut LIBID_tom: GUID = _GUID {
    Data1: 0x8cc497c9 as ::core::ffi::c_uint,
    Data2: 0xa1df as ::core::ffi::c_ushort,
    Data3: 0x11ce as ::core::ffi::c_ushort,
    Data4: [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ITextServices: GUID = _GUID {
    Data1: 0x8d33f740 as ::core::ffi::c_uint,
    Data2: 0xcf58 as ::core::ffi::c_ushort,
    Data3: 0x11ce as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ITextHost: GUID = _GUID {
    Data1: 0x13e670f4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1a5a as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_ITextHost2: GUID = _GUID {
    Data1: 0x13e670f5 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1a5a as ::core::ffi::c_ushort,
    Data3: 0x11cf as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut typelib: *mut ITypeLib = ::core::ptr::null::<ITypeLib>() as *mut ITypeLib;

static mut tid_ids: [*const IID; 6] =
    [
        &raw const GUID_NULL,
        &raw const IID_ITextDocument,
        &raw const IID_ITextRange,
        &raw const IID_ITextSelection,
        &raw const IID_ITextFont,
        &raw const IID_ITextPara,
    ];

static mut typeinfos: [*mut ITypeInfo; 6] = [::core::ptr::null::<ITypeInfo>() as *mut ITypeInfo; 6];

#[no_mangle]
pub static mut IID_Igetrichole: GUID = _GUID {
    Data1: 0xe3ce5c7a as ::core::ffi::c_uint,
    Data2: 0x8247 as ::core::ffi::c_ushort,
    Data3: 0x4622 as ::core::ffi::c_ushort,
    Data4: [
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut textfont_prop_masks: [[DWORD; 2]; 24] = [
    [CFM_ALLCAPS as DWORD, CFE_ALLCAPS as DWORD],
    [CFM_ANIMATION as DWORD, 0],
    [CFM_BACKCOLOR as DWORD, CFE_AUTOBACKCOLOR as DWORD],
    [CFM_BOLD as DWORD, CFE_BOLD as DWORD],
    [CFM_EMBOSS as DWORD, CFE_EMBOSS as DWORD],
    [CFM_COLOR as DWORD, CFE_AUTOCOLOR as DWORD],
    [CFM_HIDDEN as DWORD, CFE_HIDDEN as DWORD],
    [CFM_IMPRINT as DWORD, CFE_IMPRINT as DWORD],
    [CFM_ITALIC as DWORD, CFE_ITALIC as DWORD],
    [CFM_KERNING as DWORD, 0],
    [CFM_LCID as DWORD, 0],
    [CFM_FACE as DWORD, 0],
    [CFM_OUTLINE as DWORD, CFE_OUTLINE as DWORD],
    [CFM_OFFSET as DWORD, 0],
    [CFM_PROTECTED as DWORD, CFE_PROTECTED as DWORD],
    [CFM_SHADOW as DWORD, CFE_SHADOW as DWORD],
    [CFM_SIZE as DWORD, 0],
    [CFM_SMALLCAPS as DWORD, CFE_SMALLCAPS as DWORD],
    [CFM_SPACING as DWORD, 0],
    [CFM_STRIKEOUT as DWORD, CFE_STRIKEOUT as DWORD],
    [CFM_SUBSCRIPT as DWORD, CFE_SUBSCRIPT as DWORD],
    [CFM_SUPERSCRIPT as DWORD, CFE_SUPERSCRIPT as DWORD],
    [CFM_UNDERLINE as DWORD, CFE_UNDERLINE as DWORD],
    [CFM_WEIGHT as DWORD, 0],
];


// WINE_DEFAULT_DEBUG_CHANNEL(richedit): debug channel handled by the crate's DPRINT macros.

pub const NULL_tid: u32 = 0;
pub const ITextDocument_tid: u32 = 1;
pub const ITextRange_tid: u32 = 2;
pub const ITextSelection_tid: u32 = 3;
pub const ITextFont_tid: u32 = 4;
pub const ITextPara_tid: u32 = 5;
pub const LAST_tid: u32 = 6;

// tid_ids: defined exactly by c2rust's file-scope data -- not emitted here.

#[repr(C)]
pub struct IOleClientSiteImpl {
    pub child: reole_child,
    pub IOleClientSite_iface: IOleClientSite,
    pub IOleInPlaceSite_iface: IOleInPlaceSite,
    pub ref_: LONG,
}

#[repr(C)]
pub struct ITextRangeImpl {
    pub child: reole_child,
    pub ITextRange_iface: ITextRange,
    pub ref_: LONG,
    pub start: LONG,
    pub end: LONG,
}

pub const FONT_ALLCAPS: u32 = 0;
pub const FONT_ANIMATION: u32 = 1;
pub const FONT_BACKCOLOR: u32 = 2;
pub const FONT_BOLD: u32 = 3;
pub const FONT_EMBOSS: u32 = 4;
pub const FONT_FORECOLOR: u32 = 5;
pub const FONT_HIDDEN: u32 = 6;
pub const FONT_ENGRAVE: u32 = 7;
pub const FONT_ITALIC: u32 = 8;
pub const FONT_KERNING: u32 = 9;
pub const FONT_LANGID: u32 = 10;
pub const FONT_NAME: u32 = 11;
pub const FONT_OUTLINE: u32 = 12;
pub const FONT_POSITION: u32 = 13;
pub const FONT_PROTECTED: u32 = 14;
pub const FONT_SHADOW: u32 = 15;
pub const FONT_SIZE: u32 = 16;
pub const FONT_SMALLCAPS: u32 = 17;
pub const FONT_SPACING: u32 = 18;
pub const FONT_STRIKETHROUGH: u32 = 19;
pub const FONT_SUBSCRIPT: u32 = 20;
pub const FONT_SUPERSCRIPT: u32 = 21;
pub const FONT_UNDERLINE: u32 = 22;
pub const FONT_WEIGHT: u32 = 23;
pub const FONT_PROPID_LAST: u32 = 24;
pub const FONT_PROPID_FIRST: u32 = FONT_ALLCAPS;

// textfont_prop_masks: defined exactly by c2rust's file-scope data -- not emitted here.

#[derive(Clone, Copy)]
#[repr(C)]
pub union textfont_prop_val {
    pub f: FLOAT,
    pub l: LONG,
    pub str_: BSTR,
}

pub const RANGE_UPDATE_DELETE: u32 = 0;

#[repr(C)]
pub struct reole_child {
    pub entry: list,
    pub reole: *mut text_services,
}

#[repr(C)]
pub struct ITextFontImpl {
    pub ITextFont_iface: ITextFont,
    pub ref_: LONG,
    pub range: *mut ITextRange,
    pub props: [textfont_prop_val; 24],
    pub get_cache_enabled: BOOL,
    pub set_cache_enabled: BOOL,
}

#[repr(C)]
pub struct ITextParaImpl {
    pub ITextPara_iface: ITextPara,
    pub ref_: LONG,
    pub range: *mut ITextRange,
}

const tomFalse: LONG = 0;
const tomTrue: LONG = -1;


static ITextRange_fnDelete_dummy_unused: u8 = 0;
unsafe extern "C" fn load_typelib() -> HRESULT {
    let mut tl: *mut ITypeLib = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = LoadRegTypeLib(
        core::ptr::addr_of!(LIBID_tom),
        1 as WORD,
        0 as WORD,
        LOCALE_SYSTEM_DEFAULT as LCID,
        core::ptr::addr_of_mut!(tl),
    );
    if hr < 0 as HRESULT {
        ERR!("LoadRegTypeLib failed: %08lx\n", hr);
        return hr;
    }

    if !InterlockedCompareExchangePointer(
        core::ptr::addr_of_mut!(typelib) as *mut *mut core::ffi::c_void,
        tl as *mut core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        ITypeLib_Release(tl);
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn release_typelib() {
    let mut i: ::core::ffi::c_uint;
    if typelib.is_null() {
        return;
    }
    i = 0;
    while (i as usize) < ARRAY_SIZE!(typeinfos) as usize {
        if !typeinfos[i as usize].is_null() {
            ITypeInfo_Release(typeinfos[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    ITypeLib_Release(typelib);
}

unsafe extern "C" fn get_typeinfo(tid: tid_t, typeinfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut hr: HRESULT = 0;

    if typelib.is_null() {
        hr = load_typelib();
    }
    if typelib.is_null() {
        return hr;
    }

    if typeinfos[tid as usize].is_null() {
        let mut ti: *mut ITypeInfo = core::ptr::null_mut();

        hr = ITypeLib_GetTypeInfoOfGuid(typelib, tid_ids[tid as usize], &raw mut ti);
        if hr < 0 {
            ERR!(
                "GetTypeInfoOfGuid(%s) failed: %08lx\n",
                debugstr_guid(tid_ids[tid as usize]),
                hr
            );
            return hr;
        }

        if !InterlockedCompareExchangePointer(
            (&raw mut typeinfos as *mut *mut ITypeInfo).offset(tid as isize) as *mut *mut core::ffi::c_void,
            ti as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            ITypeInfo_Release(ti);
        }
    }

    *typeinfo = typeinfos[tid as usize];
    return S_OK;
}

unsafe extern "C" fn impl_from_IRichEditOle(iface: *mut IRichEditOle) -> *mut text_services {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(text_services, IRichEditOle_iface)) as *mut text_services;
}

unsafe extern "C" fn impl_from_ITextDocument2Old(iface: *mut ITextDocument2Old) -> *mut text_services {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(text_services, ITextDocument2Old_iface)) as *mut text_services;
}

unsafe extern "C" fn impl_from_IOleInPlaceSite(
    iface: *mut IOleInPlaceSite,
) -> *mut IOleClientSiteImpl {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(IOleClientSiteImpl, IOleInPlaceSite_iface),
    ) as *mut IOleClientSiteImpl;
}

unsafe extern "C" fn impl_from_ITextRange(iface: *mut ITextRange) -> *mut ITextRangeImpl {
    return CONTAINING_RECORD!(iface, ITextRangeImpl, ITextRange_iface);
}

unsafe extern "C" fn impl_from_ITextSelection(iface: *mut ITextSelection) -> *mut text_selection {
    return CONTAINING_RECORD!(iface, text_selection, ITextSelection_iface);
}

unsafe extern "C" fn impl_from_ITextFont(iface: *mut ITextFont) -> *mut ITextFontImpl {
    return (iface as *mut u8).sub(core::mem::offset_of!(ITextFontImpl, ITextFont_iface)) as *mut ITextFontImpl;
}

unsafe extern "C" fn impl_from_ITextPara(iface: *mut ITextPara) -> *mut ITextParaImpl {
    return CONTAINING_RECORD!(iface, ITextParaImpl, ITextPara_iface);
}

unsafe extern "C" fn textrange_get_storylength(editor: *mut ME_TextEditor, length: *mut LONG) -> HRESULT {
    if length.is_null() {
        return E_INVALIDARG;
    }
    *length = (ME_GetTextLength(editor) + 1) as LONG;
    return S_OK;
}

unsafe extern "C" fn textranges_update_ranges(
    mut services: *mut text_services,
    mut start: LONG,
    mut end: LONG,
    mut op: range_update_op,
) {
    let mut range: *mut ITextRangeImpl = ::core::ptr::null_mut::<ITextRangeImpl>();
    range = ((*services).rangelist.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(ITextRangeImpl, child.entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut ITextRangeImpl;
    while &raw mut (*range).child.entry != &raw mut (*services).rangelist {
        match op as ::core::ffi::c_uint {
            RANGE_UPDATE_DELETE => {
                /* range fully covered by deleted range - collapse to insertion point */
                if (*range).start >= start && (*range).end <= end {
                    (*range).end = start;
                    (*range).start = (*range).end;
                }
                /* deleted range cuts from the right */
                else if (*range).start < start && (*range).end <= end {
                    (*range).end = start;
                }
                /* deleted range cuts from the left */
                else if (*range).start >= start && (*range).end > end {
                    (*range).start = start;
                    (*range).end -= end - start;
                }
                /* deleted range cuts within */
                else {
                    (*range).end -= end - start;
                }
            }
            _ => {
                FIXME!("unknown update op, %d\n", op as ::core::ffi::c_uint);
            }
        }
        range = ((*range).child.entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(ITextRangeImpl, child.entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut ITextRangeImpl;
    }
}

unsafe extern "C" fn is_equal_textfont_prop_value(propid: textfont_prop_id, left: *mut textfont_prop_val, right: *mut textfont_prop_val) -> BOOL {
    match propid as u32 {
        FONT_ALLCAPS | FONT_ANIMATION | FONT_BACKCOLOR | FONT_BOLD | FONT_EMBOSS | FONT_FORECOLOR | FONT_HIDDEN | FONT_ENGRAVE | FONT_ITALIC | FONT_KERNING | FONT_LANGID | FONT_OUTLINE | FONT_PROTECTED | FONT_SHADOW | FONT_SMALLCAPS | FONT_STRIKETHROUGH | FONT_SUBSCRIPT | FONT_SUPERSCRIPT | FONT_UNDERLINE | FONT_WEIGHT => {
            return ((*left).l == (*right).l) as BOOL;
        }
        FONT_NAME => {
            return (wcscmp((*left).str_, (*right).str_) == 0) as BOOL;
        }
        FONT_POSITION | FONT_SIZE | FONT_SPACING => {
            return ((*left).f == (*right).f) as BOOL;
        }
        _ => {
            FIXME!("unhandled font property %d\n", propid);
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn init_textfont_prop_value(
    mut propid: textfont_prop_id,
    mut v: *mut textfont_prop_val,
) {
    match propid {
        FONT_ALLCAPS
        | FONT_ANIMATION
        | FONT_BACKCOLOR
        | FONT_BOLD
        | FONT_EMBOSS
        | FONT_FORECOLOR
        | FONT_HIDDEN
        | FONT_ENGRAVE
        | FONT_ITALIC
        | FONT_KERNING
        | FONT_LANGID
        | FONT_OUTLINE
        | FONT_PROTECTED
        | FONT_SHADOW
        | FONT_SMALLCAPS
        | FONT_STRIKETHROUGH
        | FONT_SUBSCRIPT
        | FONT_SUPERSCRIPT
        | FONT_UNDERLINE
        | FONT_WEIGHT => {
            (*v).l = tomUndefined as ::core::ffi::c_int as LONG;
            return;
        }
        FONT_NAME => {
            (*v).str_ = ::core::ptr::null_mut::<OLECHAR>();
            return;
        }
        FONT_POSITION
        | FONT_SIZE
        | FONT_SPACING => {
            (*v).f = tomUndefined as ::core::ffi::c_int as FLOAT;
            return;
        }
        _ => {
            WINE_FIXME!("unhandled font property %d\n", propid as ::core::ffi::c_uint);
            (*v).l = tomUndefined as ::core::ffi::c_int as LONG;
            return;
        }
    }
}

unsafe extern "C" fn twips_to_points(value: LONG) -> FLOAT {
    return (value as f64 * 72.0f64 / 1440 as f64) as FLOAT;
}

unsafe extern "C" fn points_to_twips(mut value: FLOAT) -> FLOAT {
    return ((value * (1440 as FLOAT)) as f64 / 72.0f64) as FLOAT;
}

unsafe extern "C" fn get_textfont_prop_for_pos(
    mut services: *const text_services,
    mut pos: ::core::ffi::c_int,
    mut propid: textfont_prop_id,
    mut value: *mut textfont_prop_val,
) -> HRESULT {
    let mut from: ME_Cursor = tagME_Cursor {
        para: ::core::ptr::null_mut::<ME_Paragraph>(),
        run: ::core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    let mut to: ME_Cursor = tagME_Cursor {
        para: ::core::ptr::null_mut::<ME_Paragraph>(),
        run: ::core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    let mut fmt: CHARFORMAT2W = _charformat2w {
        cbSize: 0,
        dwMask: 0,
        dwEffects: 0,
        yHeight: 0,
        yOffset: 0,
        crTextColor: 0,
        bCharSet: 0,
        bPitchAndFamily: 0,
        szFaceName: [0; 32],
        wWeight: 0,
        sSpacing: 0,
        crBackColor: 0,
        lcid: 0,
        dwReserved: 0,
        sStyle: 0,
        wKerning: 0,
        bUnderlineType: 0,
        bAnimation: 0,
        bRevAuthor: 0,
        bReserved1: 0,
    };
    memset(
        &raw mut fmt as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<CHARFORMAT2W>() as size_t,
    );
    fmt.cbSize = ::core::mem::size_of::<CHARFORMAT2W>() as UINT;
    fmt.dwMask = textfont_prop_masks[propid as usize][0 as usize];

    cursor_from_char_ofs((*services).editor, pos, &raw mut from);
    to = from;
    ME_MoveCursorChars(
        (*services).editor,
        &raw mut to,
        1 as ::core::ffi::c_int,
        (FALSE) as BOOL,
    );
    ME_GetCharFormat((*services).editor, &raw mut from, &raw mut to, &raw mut fmt);

    match propid as ::core::ffi::c_uint {
        FONT_ALLCAPS
        | FONT_BOLD
        | FONT_EMBOSS
        | FONT_HIDDEN
        | FONT_ENGRAVE
        | FONT_ITALIC
        | FONT_OUTLINE
        | FONT_PROTECTED
        | FONT_SHADOW
        | FONT_SMALLCAPS
        | FONT_STRIKETHROUGH
        | FONT_SUBSCRIPT
        | FONT_SUPERSCRIPT
        | FONT_UNDERLINE => {
            (*value).l = (if fmt.dwEffects
                & textfont_prop_masks[propid as usize][1 as usize]
                != 0
            {
                tomTrue as ::core::ffi::c_int
            } else {
                tomFalse as ::core::ffi::c_int
            }) as LONG;
        }
        FONT_ANIMATION => {
            (*value).l = fmt.bAnimation as LONG;
        }
        FONT_BACKCOLOR => {
            (*value).l = (if fmt.dwEffects & CFE_AUTOBACKCOLOR as DWORD != 0 {
                GetSysColor((COLOR_WINDOW as i32))
            } else {
                fmt.crBackColor as DWORD
            }) as LONG;
        }
        FONT_FORECOLOR => {
            (*value).l = (if fmt.dwEffects & CFE_AUTOCOLOR as DWORD != 0 {
                GetSysColor((COLOR_WINDOWTEXT as i32))
            } else {
                fmt.crTextColor as DWORD
            }) as LONG;
        }
        FONT_KERNING => {
            (*value).f = twips_to_points(fmt.wKerning as LONG);
        }
        FONT_LANGID => {
            (*value).l = fmt.lcid as LONG;
        }
        FONT_NAME => {
            /* this case is used exclusively by GetName() */
            (*value).str_ = SysAllocString(&raw mut fmt.szFaceName as *mut WCHAR);
            if (*value).str_.is_null() {
                return E_OUTOFMEMORY;
            }
        }
        FONT_POSITION => {
            (*value).f = twips_to_points(fmt.yOffset);
        }
        FONT_SIZE => {
            (*value).f = twips_to_points(fmt.yHeight);
        }
        FONT_SPACING => {
            (*value).f = fmt.sSpacing as FLOAT;
        }
        FONT_WEIGHT => {
            (*value).l = fmt.wWeight as LONG;
        }
        _ => {
            FIXME!("unhandled font property %d\n", propid as ::core::ffi::c_uint);
            return E_FAIL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn get_range_reole(range: *mut ITextRange) -> *const text_services {
    let mut services: *mut text_services = core::ptr::null_mut();
    ITextRange_QueryInterface(
        range,
        core::ptr::addr_of!(IID_Igetrichole),
        core::ptr::addr_of_mut!(services) as *mut *mut core::ffi::c_void,
    );
    return services;
}

unsafe extern "C" fn textrange_set_font(range: *mut ITextRange, font: *mut ITextFont) {
    let mut fmt: CHARFORMAT2W = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut value: LONG = 0;
    let mut str: BSTR = core::ptr::null_mut();
    let mut f: FLOAT = 0.0;

    /* fill format data from font */
    memset(core::ptr::addr_of_mut!(fmt) as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<CHARFORMAT2W>() as usize);
    fmt.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetAllCaps(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_ALLCAPS as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_ALLCAPS as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetBold(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_BOLD as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_BOLD as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetEmboss(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_EMBOSS as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_EMBOSS as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetHidden(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_HIDDEN as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_HIDDEN as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetEngrave(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_IMPRINT as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_IMPRINT as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetItalic(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_ITALIC as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_ITALIC as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetOutline(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_OUTLINE as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_OUTLINE as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetProtected(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_PROTECTED as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_PROTECTED as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetShadow(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_SHADOW as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_SHADOW as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetSmallCaps(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_SMALLCAPS as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_SMALLCAPS as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetStrikeThrough(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_STRIKEOUT as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_STRIKEOUT as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetSubscript(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_SUBSCRIPT as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_SUBSCRIPT as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetSuperscript(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_SUPERSCRIPT as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_SUPERSCRIPT as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetUnderline(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_UNDERLINE as DWORD;
        if value == tomTrue as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_UNDERLINE as DWORD;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetAnimation(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_ANIMATION as DWORD;
        fmt.bAnimation = value as BYTE;
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetBackColor(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_BACKCOLOR as DWORD;
        if value == tomAutoColor as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_AUTOBACKCOLOR as DWORD;
        } else {
            fmt.crBackColor = value as COLORREF;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetForeColor(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_COLOR as DWORD;
        if value == tomAutoColor as core::ffi::c_int as LONG {
            fmt.dwEffects |= CFE_AUTOCOLOR as DWORD;
        } else {
            fmt.crTextColor = value as COLORREF;
        }
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetKerning(font, core::ptr::addr_of_mut!(f));
    if hr == S_OK && f != tomUndefined as core::ffi::c_int as FLOAT {
        fmt.dwMask |= CFM_KERNING as DWORD;
        fmt.wKerning = points_to_twips(f) as WORD;
    }

    value = tomUndefined as core::ffi::c_int as LONG;
    hr = ITextFont_GetLanguageID(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_LCID as DWORD;
        fmt.lcid = value as LCID;
    }

    if ITextFont_GetName(font, core::ptr::addr_of_mut!(str)) == S_OK {
        fmt.dwMask |= CFM_FACE as DWORD;
        lstrcpynW(
            core::ptr::addr_of_mut!(fmt.szFaceName) as LPWSTR,
            str as LPCWSTR,
            (core::mem::size_of::<[WCHAR; 32]>() as usize)
                .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as core::ffi::c_int,
        );
        SysFreeString(str);
    }

    hr = ITextFont_GetPosition(font, core::ptr::addr_of_mut!(f));
    if hr == S_OK && f != tomUndefined as core::ffi::c_int as FLOAT {
        fmt.dwMask |= CFM_OFFSET as DWORD;
        fmt.yOffset = points_to_twips(f) as LONG;
    }

    hr = ITextFont_GetSize(font, core::ptr::addr_of_mut!(f));
    if hr == S_OK && f != tomUndefined as core::ffi::c_int as FLOAT {
        fmt.dwMask |= CFM_SIZE as DWORD;
        fmt.yHeight = points_to_twips(f) as LONG;
    }

    hr = ITextFont_GetSpacing(font, core::ptr::addr_of_mut!(f));
    if hr == S_OK && f != tomUndefined as core::ffi::c_int as FLOAT {
        fmt.dwMask |= CFM_SPACING as DWORD;
        fmt.sSpacing = f as SHORT;
    }

    hr = ITextFont_GetWeight(font, core::ptr::addr_of_mut!(value));
    if hr == S_OK && value != tomUndefined as core::ffi::c_int as LONG {
        fmt.dwMask |= CFM_WEIGHT as DWORD;
        fmt.wWeight = value as WORD;
    }

    if fmt.dwMask != 0 {
        let services: *const text_services = get_range_reole(range);
        let mut from: ME_Cursor = core::mem::zeroed();
        let mut to: ME_Cursor = core::mem::zeroed();
        let mut start: LONG = 0;
        let mut end: LONG = 0;

        ITextRange_GetStart(range, core::ptr::addr_of_mut!(start));
        ITextRange_GetEnd(range, core::ptr::addr_of_mut!(end));

        cursor_from_char_ofs((*services).editor, start as core::ffi::c_int, core::ptr::addr_of_mut!(from));
        cursor_from_char_ofs((*services).editor, end as core::ffi::c_int, core::ptr::addr_of_mut!(to));
        ME_SetCharFormat((*services).editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to), core::ptr::addr_of_mut!(fmt));
        ME_CommitUndo((*services).editor);
        ME_WrapMarkedParagraphs((*services).editor);
        ME_UpdateScrollBar((*services).editor);
    }
}

unsafe extern "C" fn get_textfont_prop(font: *const ITextFontImpl, propid: textfont_prop_id, value: *mut textfont_prop_val) -> HRESULT {
    let mut services: *const text_services = core::ptr::null::<text_services>();
    let mut v: textfont_prop_val = textfont_prop_val { f: 0. };
    let mut start: LONG = 0;
    let mut end: LONG = 0;
    let mut i: LONG = 0;
    let mut hr: HRESULT = 0;

    /* when font is not attached to any range use cached values */
    if (*font).range.is_null() || (*font).get_cache_enabled != 0 {
        *value = (*font).props[propid as usize];
        return S_OK;
    }

    services = get_range_reole((*font).range);
    if services.is_null() {
        return CO_E_RELEASED;
    }

    init_textfont_prop_value(propid, value);

    ITextRange_GetStart((*font).range, core::ptr::addr_of_mut!(start));
    ITextRange_GetEnd((*font).range, core::ptr::addr_of_mut!(end));

    /* iterate trough a range to see if property value is consistent */
    hr = get_textfont_prop_for_pos(services, start as ::core::ffi::c_int, propid, core::ptr::addr_of_mut!(v));
    if hr < 0 {
        return hr;
    }

    i = start + 1;
    while i < end {
        let mut cur: textfont_prop_val = textfont_prop_val { f: 0. };

        hr = get_textfont_prop_for_pos(services, i as ::core::ffi::c_int, propid, core::ptr::addr_of_mut!(cur));
        if hr < 0 {
            return hr;
        }

        if is_equal_textfont_prop_value(propid, core::ptr::addr_of_mut!(v), core::ptr::addr_of_mut!(cur)) == 0 {
            return S_OK;
        }
        i += 1;
    }

    *value = v;
    return S_OK;
}

unsafe extern "C" fn get_textfont_propf(
    font: *const ITextFontImpl,
    propid: textfont_prop_id,
    value: *mut FLOAT,
) -> HRESULT {
    let mut v: textfont_prop_val = textfont_prop_val { f: 0. };
    let mut hr: HRESULT;
    if value.is_null() {
        return E_INVALIDARG;
    }
    hr = get_textfont_prop(font, propid, core::ptr::addr_of_mut!(v));
    *value = v.f;
    return hr;
}

unsafe extern "C" fn get_textfont_propl(
    font: *const ITextFontImpl,
    propid: textfont_prop_id,
    value: *mut LONG,
) -> HRESULT {
    let mut v: textfont_prop_val = textfont_prop_val { f: 0. };
    let mut hr: HRESULT;

    if value.is_null() {
        return E_INVALIDARG;
    }

    hr = get_textfont_prop(font, propid, core::ptr::addr_of_mut!(v));
    *value = v.l;
    return hr;
}

unsafe extern "C" fn set_textfont_prop(font: *mut ITextFontImpl, propid: textfont_prop_id, value: *const textfont_prop_val) -> HRESULT {
    let mut services: *const text_services = core::ptr::null::<text_services>();
    let mut from: ME_Cursor = core::mem::zeroed();
    let mut to: ME_Cursor = core::mem::zeroed();
    let mut fmt: CHARFORMAT2W = core::mem::zeroed();
    let mut start: LONG = 0;
    let mut end: LONG = 0;

    /* when font is not attached to any range use cache */
    if (*font).range.is_null() || (*font).set_cache_enabled != 0 {
        if propid as ::core::ffi::c_uint == FONT_NAME as ::core::ffi::c_uint {
            SysFreeString((*font).props[propid as usize].str_);
            (*font).props[propid as usize].str_ = SysAllocString((*value).str_ as *const OLECHAR);
        } else {
            (*font).props[propid as usize] = *value;
        }
        return S_OK;
    }

    services = get_range_reole((*font).range);
    if services.is_null() {
        return CO_E_RELEASED;
    }

    memset(
        core::ptr::addr_of_mut!(fmt) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<CHARFORMAT2W>() as size_t,
    );
    fmt.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
    fmt.dwMask = textfont_prop_masks[propid as usize][0 as usize];

    match propid as ::core::ffi::c_uint {
        FONT_ALLCAPS
        | FONT_BOLD
        | FONT_EMBOSS
        | FONT_HIDDEN
        | FONT_ENGRAVE
        | FONT_ITALIC
        | FONT_OUTLINE
        | FONT_PROTECTED
        | FONT_SHADOW
        | FONT_SMALLCAPS
        | FONT_STRIKETHROUGH
        | FONT_SUBSCRIPT
        | FONT_SUPERSCRIPT
        | FONT_UNDERLINE => {
            fmt.dwEffects = if (*value).l == tomTrue {
                textfont_prop_masks[propid as usize][1 as usize]
            } else {
                0 as DWORD
            };
        }
        FONT_ANIMATION => {
            fmt.bAnimation = (*value).l as BYTE;
        }
        FONT_BACKCOLOR | FONT_FORECOLOR => {
            if (*value).l == tomAutoColor as LONG {
                fmt.dwEffects = textfont_prop_masks[propid as usize][1 as usize];
            } else if propid as ::core::ffi::c_uint == FONT_BACKCOLOR as ::core::ffi::c_uint {
                fmt.crBackColor = (*value).l as COLORREF;
            } else {
                fmt.crTextColor = (*value).l as COLORREF;
            }
        }
        FONT_KERNING => {
            fmt.wKerning = (*value).f as WORD;
        }
        FONT_LANGID => {
            fmt.lcid = (*value).l as LCID;
        }
        FONT_POSITION => {
            fmt.yOffset = (*value).f as LONG;
        }
        FONT_SIZE => {
            fmt.yHeight = (*value).f as LONG;
        }
        FONT_SPACING => {
            fmt.sSpacing = (*value).f as SHORT;
        }
        FONT_WEIGHT => {
            fmt.wWeight = (*value).l as WORD;
        }
        FONT_NAME => {
            lstrcpynW(
                core::ptr::addr_of_mut!(fmt.szFaceName) as LPWSTR,
                (*value).str_ as LPCWSTR,
                ARRAY_SIZE!(fmt.szFaceName) as ::core::ffi::c_int,
            );
        }
        _ => {
            FIXME!("unhandled font property %d\n", propid as ::core::ffi::c_uint);
            return E_FAIL;
        }
    }

    ITextRange_GetStart((*font).range, core::ptr::addr_of_mut!(start));
    ITextRange_GetEnd((*font).range, core::ptr::addr_of_mut!(end));

    cursor_from_char_ofs((*services).editor, start as ::core::ffi::c_int, core::ptr::addr_of_mut!(from));
    cursor_from_char_ofs((*services).editor, end as ::core::ffi::c_int, core::ptr::addr_of_mut!(to));
    ME_SetCharFormat(
        (*services).editor,
        core::ptr::addr_of_mut!(from),
        core::ptr::addr_of_mut!(to),
        core::ptr::addr_of_mut!(fmt),
    );
    ME_CommitUndo((*services).editor);
    ME_WrapMarkedParagraphs((*services).editor);
    ME_UpdateScrollBar((*services).editor);

    return S_OK;
}

unsafe extern "C" fn set_textfont_propl(font: *mut ITextFontImpl, propid: textfont_prop_id, value: LONG) -> HRESULT {
    let mut v: textfont_prop_val = textfont_prop_val { f: 0. };
    v.l = value;
    return set_textfont_prop(font, propid, &raw mut v);
}

unsafe extern "C" fn set_textfont_propf(
    font: *mut ITextFontImpl,
    propid: textfont_prop_id,
    value: FLOAT,
) -> HRESULT {
    let mut v: textfont_prop_val = core::mem::zeroed();
    v.f = value;
    return set_textfont_prop(font, propid, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn set_textfont_propd(font: *mut ITextFontImpl, propid: textfont_prop_id, mut value: LONG) -> HRESULT {
    let mut v: textfont_prop_val = textfont_prop_val { f: 0. };
    match value {
        -9999999 /* tomUndefined */ => return S_OK,
        -9999998 /* tomToggle */ => {
            let mut oldvalue: LONG = 0;
            get_textfont_propl(font, propid, core::ptr::addr_of_mut!(oldvalue));
            if oldvalue == tomFalse as LONG {
                value = tomTrue as LONG;
            } else if oldvalue == tomTrue as LONG {
                value = tomFalse as LONG;
            } else {
                return E_INVALIDARG;
            }
        }
        -1 /* tomTrue */ | 0 /* tomFalse */ => {}
        _ => return E_INVALIDARG,
    }
    v.l = value;
    return set_textfont_prop(font, propid, core::ptr::addr_of_mut!(v));
}

unsafe extern "C" fn textfont_getname_from_range(mut range: *mut ITextRange, mut ret: *mut BSTR) -> HRESULT {
    let mut services: *const text_services = core::ptr::null();
    let mut v: textfont_prop_val = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut start: LONG = 0;
    services = get_range_reole(range);
    if services.is_null() {
        return CO_E_RELEASED;
    }
    ITextRange_GetStart(range, core::ptr::addr_of_mut!(start));
    hr = get_textfont_prop_for_pos(services, start as i32, FONT_NAME, core::ptr::addr_of_mut!(v));
    *ret = v.str_;
    return hr;
}

unsafe extern "C" fn textfont_cache_range_props(font: *mut ITextFontImpl) {
    let mut propid: textfont_prop_id = FONT_PROPID_FIRST;
    while propid < FONT_PROPID_LAST {
        if propid == FONT_NAME {
            textfont_getname_from_range(
                (*font).range,
                core::ptr::addr_of_mut!((*font).props[propid as usize].str_),
            );
        } else {
            get_textfont_prop(
                font,
                propid,
                core::ptr::addr_of_mut!((*font).props[propid as usize]),
            );
        }
        propid += 1;
    }
}

unsafe extern "C" fn textrange_expand(range: *mut ITextRange, unit: LONG, delta: *mut LONG) -> HRESULT {
    let mut expand_start: LONG = 0;
    let mut expand_end: LONG = 0;
    match unit {
        6 /* tomStory */ => {
            expand_start = 0;
            ITextRange_GetStoryLength(range, core::ptr::addr_of_mut!(expand_end));
        }
        _ => {
            FIXME!("unit %ld is not supported\n", unit);
            return E_NOTIMPL;
        }
    }

    if !delta.is_null() {
        let mut start: LONG = 0;
        let mut end: LONG = 0;
        ITextRange_GetStart(range, core::ptr::addr_of_mut!(start));
        ITextRange_GetEnd(range, core::ptr::addr_of_mut!(end));
        *delta = expand_end - expand_start - (end - start);
    }

    ITextRange_SetStart(range, expand_start);
    ITextRange_SetEnd(range, expand_end);

    return S_OK;
}

unsafe extern "system" fn IRichEditOle_fnQueryInterface(iface: *mut IRichEditOle, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    return IUnknown_QueryInterface((*services).outer_unk, riid, ppvObj);
}

unsafe extern "system" fn IRichEditOle_fnAddRef(iface: *mut IRichEditOle) -> ULONG {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    return IUnknown_AddRef((*services).outer_unk);
}

unsafe extern "system" fn IRichEditOle_fnRelease(iface: *mut IRichEditOle) -> ULONG {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    return IUnknown_Release((*services).outer_unk);
}

unsafe extern "system" fn IRichEditOle_fnActivateAs(iface: *mut IRichEditOle, rclsid: *const CLSID, rclsidAs: *const CLSID) -> HRESULT {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    let _ = (rclsid, rclsidAs);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnContextSensitiveHelp(iface: *mut IRichEditOle, fEnterMode: BOOL) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    let _ = services;
    let _ = fEnterMode;
    return E_NOTIMPL;
}
unsafe extern "system" fn IRichEditOle_fnConvertObject(iface: *mut IRichEditOle, iob: LONG, class: *const CLSID, user_type: LPCSTR) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IOleClientSite(mut iface: *mut IOleClientSite) -> *mut IOleClientSiteImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(IOleClientSiteImpl, IOleClientSite_iface)) as *mut IOleClientSiteImpl;
}

unsafe extern "system" fn IOleClientSite_fnQueryInterface(me: *mut IOleClientSite, riid: *const IID, ppvObj: *mut LPVOID) -> HRESULT {
    let This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(me);

    *ppvObj = core::ptr::null_mut();
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IOleClientSite)) != false
    {
        *ppvObj = me as LPVOID;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IOleWindow)) != false
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IOleInPlaceSite)) != false
    {
        *ppvObj = core::ptr::addr_of_mut!((*This).IOleInPlaceSite_iface) as LPVOID;
    }
    if !(*ppvObj).is_null() {
        IOleClientSite_AddRef(me);
        return S_OK;
    }

    E_NOINTERFACE
}

unsafe extern "system" fn IOleClientSite_fnAddRef(iface: *mut IOleClientSite) -> ULONG {
    let This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    let ref_: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p)->(%lu)\n", This, ref_);
    return ref_;
}

unsafe extern "system" fn IOleClientSite_fnRelease(iface: *mut IOleClientSite) -> ULONG {
    let This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        if !(*This).child.reole.is_null() {
            list_remove(core::ptr::addr_of_mut!((*This).child.entry));
            (*This).child.reole = core::ptr::null_mut();
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}
unsafe extern "system" fn IOleClientSite_fnSaveObject(mut iface: *mut IOleClientSite) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    WINE_FIXME!("stub %p\n", iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleClientSite_fnGetMoniker(
    iface: *mut IOleClientSite,
    dwAssign: DWORD,
    dwWhichMoniker: DWORD,
    ppmk: *mut *mut IMoniker,
) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    WINE_FIXME!("stub %p\n", iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleClientSite_fnGetContainer(
    iface: *mut IOleClientSite,
    ppContainer: *mut *mut IOleContainer,
) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn IOleClientSite_fnShowObject(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleClientSite_fnOnShowWindow(iface: *mut IOleClientSite, fShow: BOOL) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    FIXME!("stub %p\n", iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleClientSite_fnRequestNewObjectLayout(iface: *mut IOleClientSite) -> HRESULT {
    let This: *mut IOleClientSiteImpl = impl_from_IOleClientSite(iface);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    WINE_FIXME!("stub %p\n", iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnQueryInterface(iface: *mut IOleInPlaceSite, riid: REFIID, ppvObj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppvObj);
}

unsafe extern "system" fn IOleInPlaceSite_fnAddRef(iface: *mut IOleInPlaceSite) -> ULONG {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn IOleInPlaceSite_fnRelease(iface: *mut IOleInPlaceSite) -> ULONG {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn IOleInPlaceSite_fnGetWindow(iface: *mut IOleInPlaceSite, window: *mut HWND) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if window.is_null() {
        return E_INVALIDARG;
    }

    if (*(*(*This).child.reole).editor).have_texthost2() == 0 {
        return E_NOTIMPL;
    }
    return ITextHost2_TxGetWindow!((*(*(*This).child.reole).editor).texthost, window);
}

unsafe extern "system" fn IOleInPlaceSite_fnContextSensitiveHelp(iface: *mut IOleInPlaceSite, fEnterMode: BOOL) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    WINE_FIXME!("not implemented: (%p)->(%d)\n", This, fEnterMode);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnCanInPlaceActivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    let _ = This;
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnOnInPlaceActivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    let This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    FIXME!("not implemented: (%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnOnUIActivate(iface: *mut IOleInPlaceSite) -> HRESULT {
    let This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    WINE_FIXME!("not implemented: (%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnGetWindowContext(
    mut iface: *mut IOleInPlaceSite,
    mut ppFrame: *mut *mut IOleInPlaceFrame,
    mut ppDoc: *mut *mut IOleInPlaceUIWindow,
    mut lprcPosRect: LPRECT,
    mut lprcClipRect: LPRECT,
    mut lpFrameInfo: LPOLEINPLACEFRAMEINFO,
) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnScroll(
    mut iface: *mut IOleInPlaceSite,
    mut scrollExtent: SIZE,
) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    FIXME!("not implemented: (%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnOnUIDeactivate(iface: *mut IOleInPlaceSite, fUndoable: BOOL) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    FIXME!("not implemented: (%p)->(%d)\n", This, fUndoable);
    return E_NOTIMPL;
}
unsafe extern "system" fn IOleInPlaceSite_fnOnInPlaceDeactivate(
    iface: *mut IOleInPlaceSite,
) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    WINE_FIXME!("not implemented: (%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnDiscardUndoState(iface: *mut IOleInPlaceSite) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    FIXME!("not implemented: (%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnDeactivateAndUndo(iface: *mut IOleInPlaceSite) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    WINE_FIXME!("not implemented: (%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn IOleInPlaceSite_fnOnPosRectChange(iface: *mut IOleInPlaceSite, lprcPosRect: LPCRECT) -> HRESULT {
    let mut This: *mut IOleClientSiteImpl = impl_from_IOleInPlaceSite(iface);
    WINE_FIXME!("not implemented: (%p)->(%p)\n", This, lprcPosRect);
    return E_NOTIMPL;
}

unsafe extern "C" fn CreateOleClientSite(services: *mut text_services, ret: *mut *mut IOleClientSite) -> HRESULT {
    let mut clientSite: *mut IOleClientSiteImpl =
        malloc(core::mem::size_of::<IOleClientSiteImpl>() as size_t) as *mut IOleClientSiteImpl;

    if clientSite.is_null() {
        return E_OUTOFMEMORY;
    }

    (*clientSite).IOleClientSite_iface.lpVtbl = core::ptr::addr_of!(ocst);
    (*clientSite).IOleInPlaceSite_iface.lpVtbl = core::ptr::addr_of!(olestvt);
    (*clientSite).ref_ = 1;
    (*clientSite).child.reole = services;
    list_add_head(
        core::ptr::addr_of_mut!((*services).clientsites),
        core::ptr::addr_of_mut!((*clientSite).child.entry),
    );

    *ret = core::ptr::addr_of_mut!((*clientSite).IOleClientSite_iface);
    return S_OK;
}

unsafe extern "system" fn IRichEditOle_fnGetClientSite(iface: *mut IRichEditOle, clientsite: *mut *mut IOleClientSite) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);

    TRACE!("(%p)->(%p)\n", services, clientsite);

    if clientsite.is_null() {
        return E_INVALIDARG;
    }

    return CreateOleClientSite(services, clientsite);
}
unsafe extern "system" fn IRichEditOle_fnGetClipboardData(mut iface: *mut IRichEditOle, mut lpchrg: *mut CHARRANGE, mut reco: DWORD, mut lplpdataobj: *mut LPDATAOBJECT) -> HRESULT {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    let mut start: ME_Cursor = tagME_Cursor {
        para: ::core::ptr::null_mut::<ME_Paragraph>(),
        run: ::core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    let mut nChars: ::core::ffi::c_int = 0;
    WINE_TRACE!("(%p,%p,%ld)\n", services, lpchrg, reco);
    if lplpdataobj.is_null() {
        return E_INVALIDARG;
    }
    if lpchrg.is_null() {
        let mut nFrom: LONG = 0;
        let mut nTo: LONG = 0;
        let mut nStartCur: ::core::ffi::c_int =
            ME_GetSelectionOfs((*services).editor, &raw mut nFrom, &raw mut nTo);
        start = *(*(*services).editor).pCursors.offset(nStartCur as isize);
        nChars = (nTo - nFrom) as ::core::ffi::c_int;
    } else {
        cursor_from_char_ofs(
            (*services).editor,
            (*lpchrg).cpMin as ::core::ffi::c_int,
            &raw mut start,
        );
        nChars = ((*lpchrg).cpMax - (*lpchrg).cpMin) as ::core::ffi::c_int;
    }
    return ME_GetDataObject((*services).editor, &raw mut start, nChars, lplpdataobj);
}

unsafe extern "system" fn IRichEditOle_fnGetLinkCount(iface: *mut IRichEditOle) -> LONG {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnGetObject(iface: *mut IRichEditOle, iob: LONG, lpreobject: *mut REOBJECT, dwFlags: DWORD) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    let mut reobj: *mut re_object = core::ptr::null_mut();
    let mut count: LONG = 0;
    WINE_TRACE!("(%p)->(%lx, %p, %lx)\n", services, iob, lpreobject, dwFlags);
    if lpreobject.is_null() || (*lpreobject).cbStruct == 0 {
        return E_INVALIDARG;
    }
    if iob as ::core::ffi::c_ulong == REO_IOB_USE_CP as ::core::ffi::c_ulong {
        let mut cursor: ME_Cursor = ME_Cursor {
            para: core::ptr::null_mut(),
            run: core::ptr::null_mut(),
            nOffset: 0,
        };
        WINE_TRACE!("character offset: %ld\n", (*lpreobject).cp);
        cursor_from_char_ofs(
            (*services).editor,
            (*lpreobject).cp as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(cursor),
        );
        if (*cursor.run).reobj.is_null() {
            return E_INVALIDARG;
        } else {
            reobj = (*cursor.run).reobj;
        }
    } else if iob as ::core::ffi::c_ulong == REO_IOB_SELECTION as ::core::ffi::c_ulong {
        let mut from: *mut ME_Cursor = core::ptr::null_mut();
        let mut to: *mut ME_Cursor = core::ptr::null_mut();
        ME_GetSelection(
            (*services).editor,
            core::ptr::addr_of_mut!(from),
            core::ptr::addr_of_mut!(to),
        );
        if (*(*from).run).reobj.is_null() {
            return E_INVALIDARG;
        } else {
            reobj = (*(*from).run).reobj;
        }
    } else {
        if iob < 0 || iob >= IRichEditOle_GetObjectCount(iface) {
            return E_INVALIDARG;
        }
        reobj = ((*(*services).editor).reobj_list.next as *mut u8)
            .sub(core::mem::offset_of!(re_object, entry)) as *mut re_object;
        while core::ptr::addr_of_mut!((*reobj).entry)
            != core::ptr::addr_of_mut!((*(*services).editor).reobj_list)
        {
            if count == iob {
                break;
            }
            count += 1;
            reobj = ((*reobj).entry.next as *mut u8)
                .sub(core::mem::offset_of!(re_object, entry)) as *mut re_object;
        }
    }
    ME_CopyReObject(
        lpreobject,
        core::ptr::addr_of_mut!((*reobj).obj),
        dwFlags,
    );
    (*lpreobject).cp = run_char_ofs((*reobj).run, 0) as LONG;
    return S_OK;
}

unsafe extern "system" fn IRichEditOle_fnGetObjectCount(mut iface: *mut IRichEditOle) -> LONG {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    WINE_TRACE!("(%p)\n", services);
    return list_count(&raw mut (*(*services).editor).reobj_list) as LONG;
}

unsafe extern "system" fn IRichEditOle_fnHandsOffStorage(iface: *mut IRichEditOle, iob: LONG) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    FIXME!("stub %p\n", services);
    let _ = iob;
    return E_NOTIMPL;
}
unsafe extern "system" fn IRichEditOle_fnImportDataObject(mut iface: *mut IRichEditOle, mut lpdataobj: LPDATAOBJECT, mut cf: CLIPFORMAT, mut hMetaPict: HGLOBAL) -> HRESULT {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    WINE_FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnInPlaceDeactivate(iface: *mut IRichEditOle) -> HRESULT {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnInsertObject(iface: *mut IRichEditOle, reo: *mut REOBJECT) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    let mut hr: HRESULT;

    // TRACE("(%p,%p)\n", services, reo) elided: the C source has no trace statement here.

    if reo.is_null() {
        return E_INVALIDARG;
    }

    if ((*reo).cbStruct as usize) < core::mem::size_of::<REOBJECT>() {
        return STG_E_INVALIDPARAMETER;
    }

    hr = editor_insert_oleobj((*services).editor, reo);
    if hr != S_OK {
        return hr;
    }

    ME_CommitUndo((*services).editor);
    ME_UpdateRepaint((*services).editor, (FALSE) as BOOL);
    return S_OK;
}
unsafe extern "system" fn IRichEditOle_fnSaveCompleted(iface: *mut IRichEditOle, iob: LONG, lpstg: LPSTORAGE) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnSetDvaspect(iface: *mut IRichEditOle, iob: LONG, dvaspect: DWORD) -> HRESULT {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    WINE_FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnSetHostNames(iface: *mut IRichEditOle, lpstrContainerApp: LPCSTR, lpstrContainerObj: LPCSTR) -> HRESULT {
    let services: *mut text_services = impl_from_IRichEditOle(iface);
    WINE_FIXME!("stub %p %s %s\n", services, lpstrContainerApp, lpstrContainerObj);
    return E_NOTIMPL;
}

unsafe extern "system" fn IRichEditOle_fnSetLinkAvailable(iface: *mut IRichEditOle, iob: LONG, fAvailable: BOOL) -> HRESULT {
    let mut services: *mut text_services = impl_from_IRichEditOle(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnQueryInterface(
    me: *mut ITextRange,
    riid: REFIID,
    ppvObj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    *ppvObj = core::ptr::null_mut();
    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_ITextRange)
    {
        *ppvObj = me as *mut core::ffi::c_void;
        ITextRange_AddRef(me);
        return S_OK;
    } else if IsEqualGUID!(riid, &raw const IID_Igetrichole) {
        *ppvObj = (*This).child.reole as *mut core::ffi::c_void;
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn ITextRange_fnAddRef(me: *mut ITextRange) -> ULONG {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ITextRange_fnRelease(me: *mut ITextRange) -> ULONG {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    TRACE!("%p ref=%lu\n", This, ref_0);
    if ref_0 == 0 {
        if !(*This).child.reole.is_null() {
            list_remove(core::ptr::addr_of_mut!((*This).child.entry));
            (*This).child.reole = core::ptr::null_mut();
        }
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn ITextRange_fnGetTypeInfoCount(me: *mut ITextRange, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnGetTypeInfo(me: *mut ITextRange, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut hr: HRESULT = 0;
    // WINE_TRACE("(%p)->(%u,%ld,%p)\n", This, iTInfo, lcid, ppTInfo); (debug logging, omitted: no channel globals in scope)
    hr = get_typeinfo(ITextRange_tid, ppTInfo);
    if hr >= 0 {
        ITypeInfo_AddRef(*ppTInfo);
    }
    return hr;
}

unsafe extern "system" fn ITextRange_fnGetIDsOfNames(
    me: *mut ITextRange,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ITextRange_tid, core::ptr::addr_of_mut!(ti));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(ti, rgszNames, cNames, rgDispId);
    }
    return hr;
}
unsafe extern "system" fn ITextRange_fnInvoke(me: *mut ITextRange, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%ld, %s, %ld, %u, %p, %p, %p, %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as core::ffi::c_int, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(ITextRange_tid, &raw mut ti);
    if (hr) >= 0 {
        hr = ITypeInfo_Invoke(ti, me as PVOID, dispIdMember as MEMBERID, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
    }
    return hr;
}

unsafe extern "system" fn ITextRange_fnGetText(me: *mut ITextRange, str: *mut BSTR) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut editor: *mut ME_TextEditor;
    let mut start: ME_Cursor = core::mem::zeroed();
    let mut end: ME_Cursor = core::mem::zeroed();
    let mut length: core::ffi::c_int;
    let mut bEOP: BOOL;

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if str.is_null() {
        return E_INVALIDARG;
    }

    /* return early for degenerate range */
    if (*This).start == (*This).end {
        *str = core::ptr::null_mut();
        return S_OK;
    }

    editor = (*(*This).child.reole).editor;
    cursor_from_char_ofs(editor, (*This).start, core::ptr::addr_of_mut!(start));
    cursor_from_char_ofs(editor, (*This).end, core::ptr::addr_of_mut!(end));

    length = ((*This).end - (*This).start) as core::ffi::c_int;
    *str = SysAllocStringLen(core::ptr::null_mut(), length as UINT);
    if (*str).is_null() {
        return E_OUTOFMEMORY;
    }

    bEOP = (para_next(para_next(end.para)).is_null()
        && (*This).end > ME_GetTextLength(editor) as LONG) as core::ffi::c_int as BOOL;
    ME_GetTextW(
        editor,
        *str,
        length,
        core::ptr::addr_of_mut!(start),
        length,
        (FALSE) as BOOL,
        bEOP,
    );
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnSetText(me: *mut ITextRange, str: BSTR) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut editor: *mut ME_TextEditor;
    let mut cursor: ME_Cursor = core::mem::zeroed();
    let mut style: *mut ME_Style;
    let mut len: i32;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(str as *const WCHAR));

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    editor = (*(*This).child.reole).editor;

    /* delete only where's something to delete */
    if (*This).start != (*This).end {
        cursor_from_char_ofs(editor, (*This).start, &mut cursor as *mut ME_Cursor);
        ME_InternalDeleteText(
            editor,
            &mut cursor as *mut ME_Cursor,
            ((*This).end - (*This).start),
            (FALSE) as BOOL,
        );
    }

    if str.is_null() || *str == 0 {
        /* will update this range as well */
        textranges_update_ranges(
            (*This).child.reole,
            (*This).start,
            (*This).end,
            RANGE_UPDATE_DELETE,
        );
        return S_OK;
    }

    /* it's safer not to rely on stored BSTR length */
    len = lstrlenW(str as LPCWSTR);
    cursor = *(*editor).pCursors.offset(0 as isize);
    cursor_from_char_ofs(
        editor,
        (*This).start,
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
    );
    style = style_get_insert_style(editor, (*editor).pCursors);
    ME_InsertTextFromCursor(
        editor,
        0,
        str as *const WCHAR,
        len,
        style,
    );
    ME_ReleaseStyle(style);
    *(*editor).pCursors.offset(0 as isize) = cursor;

    if (len as LONG) < (*This).end - (*This).start {
        textranges_update_ranges(
            (*This).child.reole,
            (*This).start + len as LONG,
            (*This).end,
            RANGE_UPDATE_DELETE,
        );
    } else {
        (*This).end = len as LONG - (*This).start;
    }

    return S_OK;
}

unsafe extern "C" fn range_GetChar(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor, pch: *mut LONG) -> HRESULT {
    let mut wch: [WCHAR; 2] = [0; 2];
    ME_GetTextW(editor, core::ptr::addr_of_mut!(wch) as *mut WCHAR, 1, cursor, 1, (FALSE) as BOOL, para_next(para_next((*cursor).para)).is_null() as i32);
    *pch = wch[0] as LONG;

    return S_OK;
}

unsafe extern "system" fn ITextRange_fnGetChar(me: *mut ITextRange, pch: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut editor: *mut ME_TextEditor = core::ptr::null_mut();
    let mut cursor: ME_Cursor = core::mem::zeroed();

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if pch.is_null() {
        return E_INVALIDARG;
    }

    editor = (*(*This).child.reole).editor;
    cursor_from_char_ofs(editor, (*This).start, core::ptr::addr_of_mut!(cursor));
    return range_GetChar(editor, core::ptr::addr_of_mut!(cursor), pch);
}

unsafe extern "system" fn ITextRange_fnSetChar(me: *mut ITextRange, ch: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    WINE_FIXME!("(%p)->(%lx): stub\n", This, ch);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnGetDuplicate(me: *mut ITextRange, ppRange: *mut *mut ITextRange) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if ppRange.is_null() {
        return E_INVALIDARG;
    }

    return CreateITextRange((*This).child.reole, (*This).start, (*This).end, ppRange);
}

unsafe extern "system" fn ITextRange_fnGetFormattedText(me: *mut ITextRange, range: *mut *mut ITextRange) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    FIXME!("(%p)->(%p): stub\n", This, range);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnSetFormattedText(me: *mut ITextRange, range: *mut ITextRange) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%p): stub\n", This, range);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnGetStart(me: *mut ITextRange, start: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    TRACE!("(%p)->(%p)\n", This, start);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if start.is_null() {
        return E_INVALIDARG;
    }

    *start = (*This).start;
    return S_OK;
}

unsafe extern "C" fn textrange_setstart(services: *const text_services, mut value: LONG, start: *mut LONG, end: *mut LONG) -> HRESULT {
    let mut len: ::core::ffi::c_int = 0;

    if value < 0 {
        value = 0;
    }

    if value == *start {
        return S_FALSE;
    }

    if value <= *end {
        *start = value;
        return S_OK;
    }

    len = ME_GetTextLength((*services).editor);
    *end = if value > len as LONG { len as LONG } else { value };
    *start = *end;
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnSetStart(me: *mut ITextRange, value: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_setstart(
        (*This).child.reole,
        value,
        core::ptr::addr_of_mut!((*This).start),
        core::ptr::addr_of_mut!((*This).end),
    );
}

unsafe extern "system" fn ITextRange_fnGetEnd(me: *mut ITextRange, end: *mut LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    TRACE!("(%p)->(%p)\n", This, end);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    if end.is_null() {
        return E_INVALIDARG;
    }
    *end = (*This).end;
    return S_OK;
}

unsafe extern "C" fn textrange_setend(services: *const text_services, value: LONG, start: *mut LONG, end: *mut LONG) -> HRESULT {
    let mut len: ::core::ffi::c_int = 0;

    if value == *end {
        return S_FALSE;
    }

    if value < *start {
        *end = max!(0, value);
        *start = *end;
        return S_OK;
    }

    len = ME_GetTextLength((*services).editor);
    *end = if value > len as LONG {
        len as LONG + 1
    } else {
        value
    };
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnSetEnd(me: *mut ITextRange, value: LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    TRACE!("(%p)->(%ld)\n", This, value);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return textrange_setend(
        (*This).child.reole,
        value,
        core::ptr::addr_of_mut!((*This).start),
        core::ptr::addr_of_mut!((*This).end),
    );
}

unsafe extern "system" fn ITextRange_fnGetFont(me: *mut ITextRange, font: *mut *mut ITextFont) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if font.is_null() {
        return E_INVALIDARG;
    }

    return create_textfont(me, core::ptr::null_mut(), font);
}

unsafe extern "system" fn ITextRange_fnSetFont(me: *mut ITextRange, font: *mut ITextFont) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    TRACE!("(%p)->(%p)\n", This, font);

    if font.is_null() {
        return E_INVALIDARG;
    }

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    textrange_set_font(me, font);
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnGetPara(
    mut me: *mut ITextRange,
    mut para: *mut *mut ITextPara,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_TRACE!("(%p)->(%p)\n", This, para);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    if para.is_null() {
        return E_INVALIDARG;
    }
    return create_textpara(me, para);
}
unsafe extern "system" fn ITextRange_fnSetPara(me: *mut ITextRange, para: *mut ITextPara) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let _ = para;

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnGetStoryLength(me: *mut ITextRange, length: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    TRACE!("(%p)->(%p)\n", This, length);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_get_storylength((*(*This).child.reole).editor, length);
}

unsafe extern "system" fn ITextRange_fnGetStoryType(me: *mut ITextRange, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    TRACE!("(%p)->(%p)\n", This, value);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    if value.is_null() {
        return E_INVALIDARG;
    }

    *value = tomUnknownStory as LONG;
    return S_OK;
}

unsafe extern "C" fn range_Collapse(bStart: LONG, start: *mut LONG, end: *mut LONG) -> HRESULT {
    if *end == *start {
        return S_FALSE;
    }

    if bStart == tomEnd as LONG {
        *start = *end;
    } else {
        *end = *start;
    }
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnCollapse(me: *mut ITextRange, bStart: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    TRACE!("(%p)->(%ld)\n", This, bStart);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return range_Collapse(bStart, core::ptr::addr_of_mut!((*This).start), core::ptr::addr_of_mut!((*This).end));
}

unsafe extern "system" fn ITextRange_fnExpand(me: *mut ITextRange, unit: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    TRACE!("(%p)->(%ld %p)\n", This, unit, delta);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_expand(me, unit, delta);
}

unsafe extern "system" fn ITextRange_fnGetIndex(me: *mut ITextRange, unit: LONG, index: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    FIXME!("(%p)->(%ld %p): stub\n", This, unit, index);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn ITextRange_fnSetIndex(
    me: *mut ITextRange,
    unit: LONG,
    index: LONG,
    extend: LONG,
) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    FIXME!("(%p)->(%ld %ld %ld): stub\n", This, unit, index, extend);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn cp2range(editor: *mut ME_TextEditor, cp1: *mut LONG, cp2: *mut LONG) {
    let mut len: i32 = ME_GetTextLength(editor) + 1;

    *cp1 = max!(*cp1, 0);
    *cp2 = max!(*cp2, 0);
    *cp1 = min!(*cp1, len);
    *cp2 = min!(*cp2, len);
    if *cp1 > *cp2 {
        let mut tmp: i32 = *cp1;
        *cp1 = *cp2;
        *cp2 = tmp;
    }
    if *cp1 == len {
        *cp2 = len - 1;
        *cp1 = *cp2;
    }
}

unsafe extern "system" fn ITextRange_fnSetRange(me: *mut ITextRange, mut anchor: LONG, mut active: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    cp2range(
        (*(*This).child.reole).editor,
        core::ptr::addr_of_mut!(anchor),
        core::ptr::addr_of_mut!(active),
    );
    if anchor == (*This).start && active == (*This).end {
        return S_FALSE;
    }

    (*This).start = anchor;
    (*This).end = active;
    return S_OK;
}

unsafe extern "C" fn textrange_inrange(start: LONG, end: LONG, range: *mut ITextRange, ret: *mut LONG) -> HRESULT {
    const tomTrue: LONG = -1;
    const tomFalse: LONG = 0;
    let mut from: LONG = 0;
    let mut to: LONG = 0;
    let mut v: LONG = 0;
    let mut ret = ret;

    if ret.is_null() {
        ret = core::ptr::addr_of_mut!(v);
    }

    if (ITextRange_GetStart(range, core::ptr::addr_of_mut!(from)) < 0)
        || (ITextRange_GetEnd(range, core::ptr::addr_of_mut!(to)) < 0)
    {
        *ret = tomFalse;
    } else {
        *ret = if start >= from && end <= to { tomTrue } else { tomFalse };
    }
    return if *ret == tomTrue { S_OK } else { S_FALSE };
}

unsafe extern "system" fn ITextRange_fnInRange(
    me: *mut ITextRange,
    range: *mut ITextRange,
    ret: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_TRACE!("(%p)->(%p %p)\n", This, range, ret);
    if !ret.is_null() {
        *ret = 0 /* tomFalse */ as ::core::ffi::c_int as LONG;
    }
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    if range.is_null() {
        return S_FALSE;
    }
    return textrange_inrange((*This).start, (*This).end, range, ret);
}
unsafe extern "system" fn ITextRange_fnInStory(me: *mut ITextRange, pRange: *mut ITextRange, ret: *mut LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    FIXME!("(%p)->(%p): stub\n", This, ret);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "C" fn textrange_isequal(
    start: LONG,
    end: LONG,
    range: *mut ITextRange,
    mut ret: *mut LONG,
) -> HRESULT {
    let mut from: LONG = 0;
    let mut to: LONG = 0;
    let mut v: LONG = 0;

    if ret.is_null() {
        ret = core::ptr::addr_of_mut!(v);
    }

    if (ITextRange_GetStart(range, core::ptr::addr_of_mut!(from)) < 0)
        || (ITextRange_GetEnd(range, core::ptr::addr_of_mut!(to)) < 0)
    {
        *ret = tomFalse;
    } else {
        *ret = if start == from && end == to { tomTrue } else { tomFalse };
    }
    return if *ret == tomTrue {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn ITextRange_fnIsEqual(mut me: *mut ITextRange, mut range: *mut ITextRange, mut ret: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    TRACE!("(%p)->(%p %p)\n", This, range, ret);
    if !ret.is_null() {
        *ret = 0 as LONG; // tomFalse
    }
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    if range.is_null() {
        return S_FALSE;
    }
    return textrange_isequal((*This).start, (*This).end, range, ret);
}

unsafe extern "system" fn ITextRange_fnSelect(me: *mut ITextRange) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    // TRACE("(%p)\n", This);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    set_selection((*(*This).child.reole).editor, (*This).start, (*This).end);
    return S_OK;
}

unsafe extern "C" fn textrange_startof(range: *mut ITextRange, unit: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let mut hr: HRESULT;
    let mut start: LONG = core::mem::zeroed();
    let mut end: LONG = core::mem::zeroed();
    let mut moved: LONG;

    ITextRange_GetStart(range, core::ptr::addr_of_mut!(start));
    ITextRange_GetEnd(range, core::ptr::addr_of_mut!(end));

    match unit {
        1 /* tomCharacter */ => {
            moved = 0;
            if extend == 0 /* tomMove */ {
                if start != end {
                    ITextRange_SetEnd(range, start);
                    moved = -1;
                }
            }
            if !delta.is_null() {
                *delta = moved;
            }
            hr = if moved != 0 { S_OK } else { S_FALSE };
        }
        _ => {
            FIXME!("unit %ld is not supported\n", unit);
            return E_NOTIMPL;
        }
    }
    return hr;
}

unsafe extern "system" fn ITextRange_fnStartOf(me: *mut ITextRange, unit: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_startof(me, unit, extend, delta);
}

unsafe extern "C" fn textrange_endof(
    mut range: *mut ITextRange,
    mut editor: *mut ME_TextEditor,
    mut unit: LONG,
    mut extend: LONG,
    mut delta: *mut LONG,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut old_start: LONG = 0;
    let mut old_end: LONG = 0;
    let mut new_end: LONG = 0;
    let mut moved: LONG = 0;
    ITextRange_GetStart(range, core::ptr::addr_of_mut!(old_start));
    ITextRange_GetEnd(range, core::ptr::addr_of_mut!(old_end));
    match unit {
        1 => {
            moved = 0;
            new_end = old_end;
            if old_end == 0 {
                let mut cursor: ME_Cursor = ME_Cursor {
                    para: core::ptr::null_mut(),
                    run: core::ptr::null_mut(),
                    nOffset: 0,
                };
                cursor_from_char_ofs(editor, old_end, core::ptr::addr_of_mut!(cursor));
                moved = ME_MoveCursorChars(
                    editor,
                    core::ptr::addr_of_mut!(cursor),
                    1,
                    (TRUE) as BOOL,
                ) as LONG;
                new_end = old_end + moved;
            } else if extend == tomMove as LONG && old_start != old_end {
                moved = 1;
            }
            ITextRange_SetEnd(range, new_end);
            if extend == tomMove as LONG {
                ITextRange_SetStart(range, new_end);
            }
            if !delta.is_null() {
                *delta = moved;
            }
            hr = if moved != 0 {
                S_OK
            } else {
                S_FALSE
            };
        }
        _ => {
            FIXME!("unit %ld is not supported\n", unit);
            return E_NOTIMPL;
        }
    }
    return hr;
}

unsafe extern "system" fn ITextRange_fnEndOf(me: *mut ITextRange, unit: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_endof(me, (*(*This).child.reole).editor, unit, extend, delta);
}

unsafe extern "C" fn textrange_move(range: *mut ITextRange, editor: *mut ME_TextEditor, unit: LONG, count: LONG, delta: *mut LONG) -> HRESULT {
    let mut old_start: LONG = 0;
    let mut old_end: LONG = 0;
    let mut new_start: LONG = 0;
    let mut new_end: LONG = 0;
    let mut move_by: LONG = 0;
    let mut moved: LONG = 0;
    let mut hr: HRESULT = S_OK;

    if count == 0 {
        if !delta.is_null() {
            *delta = 0;
        }
        return S_FALSE;
    }

    ITextRange_GetStart(range, core::ptr::addr_of_mut!(old_start));
    ITextRange_GetEnd(range, core::ptr::addr_of_mut!(old_end));
    match unit {
        1 => {
            let mut cursor: ME_Cursor = core::mem::zeroed();

            if count > 0 {
                cursor_from_char_ofs(editor, old_end as ::core::ffi::c_int, core::ptr::addr_of_mut!(cursor));
                move_by = count;
                if old_start != old_end {
                    move_by -= 1;
                }
            } else {
                cursor_from_char_ofs(editor, old_start as ::core::ffi::c_int, core::ptr::addr_of_mut!(cursor));
                move_by = count;
                if old_start != old_end {
                    move_by += 1;
                }
            }
            moved = ME_MoveCursorChars(
                editor,
                core::ptr::addr_of_mut!(cursor),
                move_by as ::core::ffi::c_int,
                (FALSE) as BOOL,
            ) as LONG;
            if count > 0 {
                new_end = old_end + moved;
                new_start = new_end;
                if old_start != old_end {
                    moved += 1;
                }
            } else {
                new_start = old_start + moved;
                new_end = new_start;
                if old_start != old_end {
                    moved -= 1;
                }
            }
            if !delta.is_null() {
                *delta = moved;
            }
        }
        _ => {
            FIXME!("unit %ld is not supported\n", unit);
            return E_NOTIMPL;
        }
    }
    if moved == 0 {
        hr = S_FALSE;
    }
    ITextRange_SetStart(range, new_start);
    ITextRange_SetEnd(range, new_end);

    return hr;
}

unsafe extern "system" fn ITextRange_fnMove(
    me: *mut ITextRange,
    unit: LONG,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_move(me, (*(*This).child.reole).editor, unit, count, delta);
}

unsafe extern "C" fn textrange_movestart(
    mut range: *mut ITextRange,
    mut editor: *mut ME_TextEditor,
    mut unit: LONG,
    mut count: LONG,
    mut delta: *mut LONG,
) -> HRESULT {
    let mut old_start: LONG = 0;
    let mut old_end: LONG = 0;
    let mut new_start: LONG = 0;
    let mut new_end: LONG = 0;
    let mut hr: HRESULT = S_OK;
    if count == 0 {
        if !delta.is_null() {
            *delta = 0;
        }
        return S_FALSE;
    }
    ITextRange_GetStart(range, core::ptr::addr_of_mut!(old_start));
    ITextRange_GetEnd(range, core::ptr::addr_of_mut!(old_end));
    match unit {
        1 => {
            let mut cursor: ME_Cursor = ME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            let mut moved: LONG = 0;
            cursor_from_char_ofs(
                editor,
                old_start as ::core::ffi::c_int,
                core::ptr::addr_of_mut!(cursor),
            );
            moved = ME_MoveCursorChars(
                editor,
                core::ptr::addr_of_mut!(cursor),
                count as ::core::ffi::c_int,
                (FALSE) as BOOL,
            ) as LONG;
            new_start = old_start + moved;
            new_end = old_end;
            if new_end < new_start {
                new_end = new_start;
            }
            if !delta.is_null() {
                *delta = moved;
            }
        }
        _ => {
            FIXME!("unit %ld is not supported\n", unit);
            return E_NOTIMPL;
        }
    }
    if new_start == old_start {
        hr = S_FALSE;
    }
    ITextRange_SetStart(range, new_start);
    ITextRange_SetEnd(range, new_end);

    return hr;
}

unsafe extern "system" fn ITextRange_fnMoveStart(
    me: *mut ITextRange,
    unit: LONG,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_TRACE!("(%p)->(%ld %ld %p)\n", This, unit, count, delta);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return textrange_movestart(me, (*(*This).child.reole).editor, unit, count, delta);
}

unsafe extern "C" fn textrange_moveend(range: *mut ITextRange, editor: *mut ME_TextEditor, unit: LONG, count: LONG, delta: *mut LONG) -> HRESULT {
    let mut old_start: LONG = 0;
    let mut old_end: LONG = 0;
    let mut new_start: LONG = 0;
    let mut new_end: LONG = 0;
    let mut hr: HRESULT = S_OK;

    if count == 0 {
        if !delta.is_null() {
            *delta = 0;
        }
        return S_FALSE;
    }

    ITextRange_GetStart(range, &raw mut old_start);
    ITextRange_GetEnd(range, &raw mut old_end);
    match unit {
        1 /* tomCharacter */ => {
            let mut cursor: ME_Cursor = core::mem::zeroed();
            let mut moved: LONG = 0;

            cursor_from_char_ofs(editor, old_end, &raw mut cursor);
            moved = ME_MoveCursorChars(editor, &raw mut cursor, count, (TRUE) as BOOL) as LONG;
            new_start = old_start;
            new_end = old_end + moved;
            if new_end < new_start {
                new_start = new_end;
            }
            if !delta.is_null() {
                *delta = moved;
            }
        }
        6 /* tomStory */ => {
            if count < 0 {
                new_end = 0;
                new_start = new_end;
            } else {
                new_start = old_start;
                ITextRange_GetStoryLength(range, &raw mut new_end);
            }
            if !delta.is_null() {
                if new_end < old_end {
                    *delta = -1;
                } else if new_end == old_end {
                    *delta = 0;
                } else {
                    *delta = 1;
                }
            }
        }
        _ => {
            FIXME!("unit %ld is not supported\n", unit);
            return E_NOTIMPL;
        }
    }
    if new_end == old_end {
        hr = S_FALSE;
    }
    ITextRange_SetStart(range, new_start);
    ITextRange_SetEnd(range, new_end);

    return hr;
}

unsafe extern "system" fn ITextRange_fnMoveEnd(me: *mut ITextRange, unit: LONG, count: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_moveend(me, (*(*This).child.reole).editor, unit, count, delta);
}
unsafe extern "system" fn ITextRange_fnMoveWhile(
    me: *mut ITextRange,
    charset: *mut VARIANT,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnMoveStartWhile(me: *mut ITextRange, charset: *mut VARIANT, count: LONG, delta: *mut LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnMoveEndWhile(
    me: *mut ITextRange,
    charset: *mut VARIANT,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnMoveUntil(me: *mut ITextRange, charset: *mut VARIANT, count: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnMoveStartUntil(
    me: *mut ITextRange,
    charset: *mut VARIANT,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextRange_fnMoveEndUntil(
    mut me: *mut ITextRange,
    mut charset: *mut VARIANT,
    mut count: LONG,
    mut delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnFindText(
    me: *mut ITextRange,
    text: BSTR,
    count: LONG,
    flags: LONG,
    length: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    FIXME!(
        "(%p)->(%s %ld %lx %p): stub\n",
        This,
        debugstr_w(text as *const WCHAR),
        count,
        flags,
        length
    );

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnFindTextStart(me: *mut ITextRange, text: BSTR, count: LONG, flags: LONG, length: *mut LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%s %ld %lx %p): stub\n", This, debugstr_w(text as *const WCHAR), count, flags, length);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnFindTextEnd(me: *mut ITextRange, text: BSTR, count: LONG, flags: LONG, length: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    FIXME!("(%p)->(%s %ld %lx %p): stub\n", This, debugstr_w(text as *const WCHAR), count, flags, length);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnDelete(
    me: *mut ITextRange,
    unit: LONG,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%ld %ld %p): stub\n", This, unit, count, delta);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn textrange_copy_or_cut(
    range: *mut ITextRange,
    editor: *mut ME_TextEditor,
    cut: BOOL,
    v: *mut VARIANT,
) -> HRESULT {
    let mut start: LONG = 0;
    let mut end: LONG = 0;
    let mut cursor: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };
    let mut data_out: *mut *mut IDataObject = core::ptr::null_mut();

    ITextRange_GetStart(range, core::ptr::addr_of_mut!(start));
    ITextRange_GetEnd(range, core::ptr::addr_of_mut!(end));
    if start == end {
        let prev_end: LONG = end;
        ITextRange_SetEnd(range, MAXLONG as LONG);
        start = 0 as LONG;
        ITextRange_GetEnd(range, core::ptr::addr_of_mut!(end));
        ITextRange_SetEnd(range, prev_end);
    }
    cursor_from_char_ofs(editor, start, core::ptr::addr_of_mut!(cursor));

    if !v.is_null()
        && (V_VT!(v) as ::core::ffi::c_int)
            == ((VT_UNKNOWN | VT_BYREF) as ::core::ffi::c_int)
        && !V_UNKNOWNREF!(v).is_null()
    {
        data_out = V_UNKNOWNREF!(v) as *mut *mut IDataObject;
    }

    return editor_copy_or_cut(
        editor,
        cut,
        core::ptr::addr_of_mut!(cursor),
        (end - start) as ::core::ffi::c_int,
        data_out,
    );
}

unsafe extern "system" fn ITextRange_fnCut(me: *mut ITextRange, v: *mut VARIANT) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    // TRACE("(%p)->(%p)\n", This, v) omitted: trace-channel logging only, no control-flow effect.
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return textrange_copy_or_cut(me, (*(*This).child.reole).editor, (TRUE) as BOOL, v);
}

unsafe extern "system" fn ITextRange_fnCopy(me: *mut ITextRange, v: *mut VARIANT) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_copy_or_cut(me, (*(*This).child.reole).editor, (FALSE) as BOOL, v);
}

unsafe extern "system" fn ITextRange_fnPaste(me: *mut ITextRange, v: *mut VARIANT, format: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnCanPaste(
    me: *mut ITextRange,
    v: *mut VARIANT,
    format: LONG,
    ret: *mut LONG,
) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%s %lx %p): stub\n", This, debugstr_variant(v), format, ret);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnCanEdit(me: *mut ITextRange, ret: *mut LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnChangeCase(me: *mut ITextRange, type_0: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    WINE_FIXME!("(%p)->(%ld): stub\n", This, type_0);
    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnGetPoint(me: *mut ITextRange, type_0: LONG, cx: *mut LONG, cy: *mut LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    FIXME!("(%p)->(%ld %p %p): stub\n", This, type_0, cx, cy);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnSetPoint(me: *mut ITextRange, x: LONG, y: LONG, type_0: LONG, extend: LONG) -> HRESULT {
    let mut This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    FIXME!("(%p)->(%ld %ld %ld %ld): stub\n", This, x, y, type_0, extend);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextRange_fnScrollIntoView(me: *mut ITextRange, value: LONG) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);
    let mut editor: *mut ME_TextEditor = core::ptr::null_mut();
    let mut cursor: ME_Cursor = core::mem::zeroed();
    let mut x: core::ffi::c_int = 0;
    let mut y: core::ffi::c_int = 0;
    let mut height: core::ffi::c_int = 0;

    TRACE!("(%p)->(%ld)\n", This, value);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    editor = (*(*This).child.reole).editor;

    match value {
        32 /* tomStart */ => {
            cursor_from_char_ofs(editor, (*This).start as core::ffi::c_int, core::ptr::addr_of_mut!(cursor));
            cursor_coords(editor, core::ptr::addr_of_mut!(cursor), core::ptr::addr_of_mut!(x), core::ptr::addr_of_mut!(y), core::ptr::addr_of_mut!(height));
        }
        0 /* tomEnd */ => {
            cursor_from_char_ofs(editor, (*This).end as core::ffi::c_int, core::ptr::addr_of_mut!(cursor));
            cursor_coords(editor, core::ptr::addr_of_mut!(cursor), core::ptr::addr_of_mut!(x), core::ptr::addr_of_mut!(y), core::ptr::addr_of_mut!(height));
        }
        _ => {
            FIXME!("bStart value %ld not handled\n", value);
            return E_NOTIMPL;
        }
    }

    scroll_abs(editor, x, y, (TRUE) as BOOL);
    return S_OK;
}

unsafe extern "system" fn ITextRange_fnGetEmbeddedObject(me: *mut ITextRange, ppv: *mut *mut IUnknown) -> HRESULT {
    let This: *mut ITextRangeImpl = impl_from_ITextRange(me);

    if (*This).child.reole.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn TextFont_QueryInterface(iface: *mut ITextFont, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_ITextFont)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDispatch)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *ppv = iface as *mut core::ffi::c_void;
        ITextFont_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn TextFont_AddRef(iface: *mut ITextFont) -> ULONG {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    return ref_0;
}

unsafe extern "system" fn TextFont_Release(iface: *mut ITextFont) -> ULONG {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        if !(*This).range.is_null() {
            ITextRange_Release((*This).range);
        }
        SysFreeString((*This).props[FONT_NAME as usize].str_);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn TextFont_GetTypeInfoCount(iface: *mut ITextFont, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn TextFont_GetTypeInfo(iface: *mut ITextFont, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    let mut hr: HRESULT;

    TRACE!("(%p)->(%u,%ld,%p)\n", This, iTInfo, lcid, ppTInfo);

    hr = get_typeinfo(ITextFont_tid, ppTInfo);
    if hr >= 0 {
        ITypeInfo_AddRef(*ppTInfo);
    }
    return hr;
}

unsafe extern "system" fn TextFont_GetIDsOfNames(iface: *mut ITextFont, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = get_typeinfo(ITextFont_tid, core::ptr::addr_of_mut!(ti));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(ti, rgszNames, cNames, rgDispId);
    }
    return hr;
}

unsafe extern "system" fn TextFont_Invoke(
    iface: *mut ITextFont,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(ITextFont_tid, core::ptr::addr_of_mut!(ti));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            ti,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
    }
    return hr;
}

unsafe extern "system" fn TextFont_GetDuplicate(iface: *mut ITextFont, ret: *mut *mut ITextFont) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);

    if ret.is_null() {
        return E_INVALIDARG;
    }

    *ret = core::ptr::null_mut();
    if !(*This).range.is_null() && get_range_reole((*This).range).is_null() {
        return CO_E_RELEASED;
    }

    return create_textfont(core::ptr::null_mut(), This, ret);
}

unsafe extern "system" fn TextFont_SetDuplicate(iface: *mut ITextFont, pFont: *mut ITextFont) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    FIXME!("(%p)->(%p): stub\n", This, pFont);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextFont_CanChange(iface: *mut ITextFont, ret: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    FIXME!("(%p)->(%p): stub\n", This, ret);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextFont_IsEqual(iface: *mut ITextFont, font: *mut ITextFont, ret: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    FIXME!("(%p)->(%p %p): stub\n", This, font, ret);
    return E_NOTIMPL;
}

unsafe extern "C" fn textfont_reset_to_default(mut font: *mut ITextFontImpl) {
    let mut id: u32 = FONT_PROPID_FIRST as u32;
    while id < (FONT_PROPID_LAST as u32) {
        match id {
            FONT_ALLCAPS
            | FONT_ANIMATION
            | FONT_BOLD
            | FONT_EMBOSS
            | FONT_HIDDEN
            | FONT_ENGRAVE
            | FONT_ITALIC
            | FONT_OUTLINE
            | FONT_PROTECTED
            | FONT_SHADOW
            | FONT_SMALLCAPS
            | FONT_STRIKETHROUGH
            | FONT_SUBSCRIPT
            | FONT_SUPERSCRIPT
            | FONT_UNDERLINE => {
                (*font).props[id as usize].l = tomFalse as LONG;
            }
            FONT_BACKCOLOR | FONT_FORECOLOR => {
                (*font).props[id as usize].l = tomAutoColor as LONG;
            }
            FONT_KERNING
            | FONT_POSITION
            | FONT_SIZE
            | FONT_SPACING => {
                (*font).props[id as usize].f = 0.0f32;
            }
            FONT_LANGID => {
                (*font).props[id as usize].l = GetSystemDefaultLCID() as LONG;
            }
            FONT_NAME => {
                SysFreeString((*font).props[id as usize].str_);
                (*font).props[id as usize].str_ =
                    SysAllocString(RUSTCONV_WSTR_E9A72DDF42EB.as_ptr());
            }
            FONT_WEIGHT => {
                (*font).props[id as usize].l = FW_NORMAL as LONG;
            }
            _ => {
                FIXME!("font property %d not handled\n", id);
            }
        }
        id += 1;
    }
}

unsafe extern "C" fn textfont_reset_to_undefined(font: *mut ITextFontImpl) {
    let mut id: u32 = FONT_PROPID_FIRST;

    while id < FONT_PROPID_LAST {
        match id {
            FONT_ALLCAPS
            | FONT_ANIMATION
            | FONT_BOLD
            | FONT_EMBOSS
            | FONT_HIDDEN
            | FONT_ENGRAVE
            | FONT_ITALIC
            | FONT_OUTLINE
            | FONT_PROTECTED
            | FONT_SHADOW
            | FONT_SMALLCAPS
            | FONT_STRIKETHROUGH
            | FONT_SUBSCRIPT
            | FONT_SUPERSCRIPT
            | FONT_UNDERLINE
            | FONT_BACKCOLOR
            | FONT_FORECOLOR
            | FONT_LANGID
            | FONT_WEIGHT => {
                (*font).props[id as usize].l = tomUndefined as LONG;
            }
            FONT_KERNING
            | FONT_POSITION
            | FONT_SIZE
            | FONT_SPACING => {
                (*font).props[id as usize].f = tomUndefined as FLOAT;
            }
            FONT_NAME => {
            }
            _ => {
                FIXME!("font property %d not handled\n", id);
            }
        }
        id += 1;
    }
}

unsafe extern "C" fn textfont_apply_range_props(font: *mut ITextFontImpl) {
    let mut propid: textfont_prop_id = FONT_PROPID_FIRST;
    while propid < FONT_PROPID_LAST {
        set_textfont_prop(
            font,
            propid,
            core::ptr::addr_of_mut!((*font).props[propid as usize]),
        );
        propid += 1;
    }
}
unsafe extern "system" fn TextFont_Reset(mut iface: *mut ITextFont, mut value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%ld)\n", This, value);
    if !(*This).range.is_null() {
        if get_range_reole((*This).range).is_null() {
            return CO_E_RELEASED;
        }
        match value {
            -9999999 => return E_INVALIDARG,
            3 => {
                textfont_cache_range_props(This);
                (*This).get_cache_enabled = (TRUE as i32);
            }
            2 => {
                (*This).get_cache_enabled = (FALSE as i32);
            }
            1 => {
                (*This).set_cache_enabled = (TRUE as i32);
            }
            0 => {
                (*This).set_cache_enabled = (FALSE as i32);
                textfont_apply_range_props(This);
            }
            10 | 11 => return E_INVALIDARG,
            _ => {
                WINE_FIXME!("reset mode %ld not supported\n", value);
            }
        }
        return S_OK;
    } else {
        match value {
            -9999996 => {
                textfont_reset_to_default(This);
                return S_OK;
            }
            -9999999 => {
                textfont_reset_to_undefined(This);
                return S_OK;
            }
            0 | 1 | 2 | 3 => return S_OK,
            10 | 11 => return E_INVALIDARG,
            _ => {}
        }
    }
    WINE_FIXME!("reset mode %ld not supported\n", value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextFont_GetStyle(mut iface: *mut ITextFont, mut value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    FIXME!("(%p)->(%p): stub\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextFont_SetStyle(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_FIXME!("(%p)->(%ld): stub\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextFont_GetAllCaps(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_ALLCAPS, value);
}

unsafe extern "system" fn TextFont_SetAllCaps(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_ALLCAPS, value);
}

unsafe extern "system" fn TextFont_GetAnimation(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%p)\n", This, value);
    return get_textfont_propl(This, FONT_ANIMATION, value);
}

unsafe extern "system" fn TextFont_SetAnimation(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);

    if value < 0 /* tomNoAnimation */ || value > 8 /* tomAnimationMax */ {
        return E_INVALIDARG;
    }

    return set_textfont_propl(This, FONT_ANIMATION, value);
}

unsafe extern "system" fn TextFont_GetBackColor(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_BACKCOLOR, value);
}

unsafe extern "system" fn TextFont_SetBackColor(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propl(This, FONT_BACKCOLOR, value);
}

unsafe extern "system" fn TextFont_GetBold(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_BOLD, value);
}

unsafe extern "system" fn TextFont_SetBold(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_BOLD, value);
}

unsafe extern "system" fn TextFont_GetEmboss(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_EMBOSS as _, value);
}

unsafe extern "system" fn TextFont_SetEmboss(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_EMBOSS, value);
}

unsafe extern "system" fn TextFont_GetForeColor(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_FORECOLOR, value);
}

unsafe extern "system" fn TextFont_SetForeColor(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propl(This, FONT_FORECOLOR, value);
}

unsafe extern "system" fn TextFont_GetHidden(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return get_textfont_propl(This, FONT_HIDDEN, value);
}

unsafe extern "system" fn TextFont_SetHidden(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_HIDDEN, value);
}

unsafe extern "system" fn TextFont_GetEngrave(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_ENGRAVE, value);
}

unsafe extern "system" fn TextFont_SetEngrave(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_ENGRAVE, value);
}

unsafe extern "system" fn TextFont_GetItalic(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_ITALIC, value);
}

unsafe extern "system" fn TextFont_SetItalic(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_ITALIC, value);
}

unsafe extern "system" fn TextFont_GetKerning(iface: *mut ITextFont, value: *mut FLOAT) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    // TRACE("(%p)->(%p)\n", This, value);
    return get_textfont_propf(This, FONT_KERNING, value);
}

unsafe extern "system" fn TextFont_SetKerning(iface: *mut ITextFont, value: FLOAT) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%.2f)\n", This, value as core::ffi::c_double);
    return set_textfont_propf(This, FONT_KERNING, value);
}

unsafe extern "system" fn TextFont_GetLanguageID(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_LANGID as _, value);
}

unsafe extern "system" fn TextFont_SetLanguageID(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propl(This, FONT_LANGID, value);
}
unsafe extern "system" fn TextFont_GetName(mut iface: *mut ITextFont, mut value: *mut BSTR) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    if value.is_null() {
        return E_INVALIDARG;
    }
    *value = ::core::ptr::null_mut::<OLECHAR>();
    if (*This).range.is_null() {
        if !(*This).props[FONT_NAME as ::core::ffi::c_int as usize]
            .str_
            .is_null()
        {
            *value = SysAllocString(
                (*This).props[FONT_NAME as ::core::ffi::c_int as usize].str_
                    as *const OLECHAR,
            );
        } else {
            *value = SysAllocStringLen(::core::ptr::null::<OLECHAR>(), 0 as UINT);
        }
        return if !(*value).is_null() {
            S_OK
        } else {
            E_OUTOFMEMORY
        };
    }
    return textfont_getname_from_range((*This).range, value);
}

unsafe extern "system" fn TextFont_SetName(iface: *mut ITextFont, value: BSTR) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    let mut v: textfont_prop_val = textfont_prop_val { f: 0.0 };
    TRACE!("(%p)->(%s)\n", This, debugstr_w(value));
    v.str_ = value;
    return set_textfont_prop(This, FONT_NAME, &mut v as *mut textfont_prop_val);
}

unsafe extern "system" fn TextFont_GetOutline(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_OUTLINE, value);
}

unsafe extern "system" fn TextFont_SetOutline(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_OUTLINE, value);
}

unsafe extern "system" fn TextFont_GetPosition(iface: *mut ITextFont, value: *mut FLOAT) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propf(This, FONT_POSITION, value);
}
unsafe extern "system" fn TextFont_SetPosition(iface: *mut ITextFont, value: FLOAT) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%.2f)\n", This, value as core::ffi::c_double);
    return set_textfont_propf(This, FONT_POSITION, value);
}

unsafe extern "system" fn TextFont_GetProtected(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_PROTECTED, value);
}

unsafe extern "system" fn TextFont_SetProtected(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_PROTECTED, value);
}

unsafe extern "system" fn TextFont_GetShadow(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_SHADOW, value);
}

unsafe extern "system" fn TextFont_SetShadow(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_SHADOW, value);
}

unsafe extern "system" fn TextFont_GetSize(mut iface: *mut ITextFont, mut value: *mut FLOAT) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propf(This, FONT_SIZE, value);
}

unsafe extern "system" fn TextFont_SetSize(iface: *mut ITextFont, value: FLOAT) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propf(This, FONT_SIZE, value);
}

unsafe extern "system" fn TextFont_GetSmallCaps(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%p)\n", This, value);
    return get_textfont_propl(This, FONT_SMALLCAPS, value);
}

unsafe extern "system" fn TextFont_SetSmallCaps(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_SMALLCAPS, value);
}

unsafe extern "system" fn TextFont_GetSpacing(iface: *mut ITextFont, value: *mut FLOAT) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propf(This, FONT_SPACING, value);
}

unsafe extern "system" fn TextFont_SetSpacing(iface: *mut ITextFont, value: FLOAT) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%.2f)\n", This, value as core::ffi::c_double);
    return set_textfont_propf(This, FONT_SPACING, value);
}

unsafe extern "system" fn TextFont_GetStrikeThrough(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_STRIKETHROUGH, value);
}

unsafe extern "system" fn TextFont_SetStrikeThrough(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_STRIKETHROUGH, value);
}

unsafe extern "system" fn TextFont_GetSubscript(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, value);
    return get_textfont_propl(This, FONT_SUBSCRIPT, value);
}

unsafe extern "system" fn TextFont_SetSubscript(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_SUBSCRIPT, value);
}

unsafe extern "system" fn TextFont_GetSuperscript(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_SUPERSCRIPT, value);
}

unsafe extern "system" fn TextFont_SetSuperscript(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return set_textfont_propd(This, FONT_SUPERSCRIPT, value);
}

unsafe extern "system" fn TextFont_GetUnderline(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%p)\n", This, value);
    return get_textfont_propl(This, FONT_UNDERLINE, value);
}

unsafe extern "system" fn TextFont_SetUnderline(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propd(This, FONT_UNDERLINE, value);
}

unsafe extern "system" fn TextFont_GetWeight(iface: *mut ITextFont, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    return get_textfont_propl(This, FONT_WEIGHT, value);
}
unsafe extern "system" fn TextFont_SetWeight(iface: *mut ITextFont, value: LONG) -> HRESULT {
    let mut This: *mut ITextFontImpl = impl_from_ITextFont(iface);
    WINE_TRACE!("(%p)->(%ld)\n", This, value);
    return set_textfont_propl(This, FONT_WEIGHT, value);
}

unsafe extern "C" fn create_textfont(range: *mut ITextRange, src: *const ITextFontImpl, ret: *mut *mut ITextFont) -> HRESULT {
    let mut font: *mut ITextFontImpl = core::ptr::null_mut::<ITextFontImpl>();
    *ret = core::ptr::null_mut::<ITextFont>();
    font = malloc(core::mem::size_of::<ITextFontImpl>() as size_t) as *mut ITextFontImpl;
    if font.is_null() {
        return E_OUTOFMEMORY;
    }
    (*font).ITextFont_iface.lpVtbl = core::ptr::addr_of!(textfontvtbl) as _;
    (*font).ref_ = 1;
    if !src.is_null() {
        (*font).range = core::ptr::null_mut::<ITextRange>();
        (*font).get_cache_enabled = (TRUE as i32);
        (*font).set_cache_enabled = (TRUE as i32);
        memcpy(
            core::ptr::addr_of_mut!((*font).props) as *mut core::ffi::c_void,
            core::ptr::addr_of!((*src).props) as *const core::ffi::c_void,
            core::mem::size_of::<[textfont_prop_val; 24]>() as size_t,
        );
        if !(*font).props[FONT_NAME as usize].str_.is_null() {
            (*font).props[FONT_NAME as usize].str_ =
                SysAllocString((*font).props[FONT_NAME as usize].str_ as *const OLECHAR);
        }
    } else {
        (*font).range = range;
        ITextRange_AddRef(range);

        /* cache current properties */
        (*font).get_cache_enabled = (FALSE as i32);
        (*font).set_cache_enabled = (FALSE as i32);
        textfont_cache_range_props(font);
    }

    *ret = core::ptr::addr_of_mut!((*font).ITextFont_iface);
    return S_OK;
}

unsafe extern "system" fn TextPara_QueryInterface(
    iface: *mut ITextPara,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);

    if ((IsEqualIID!(riid, &raw const IID_ITextPara)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IDispatch)) != 0)
        || ((IsEqualIID!(riid, &raw const IID_IUnknown)) != 0)
    {
        *ppv = iface as *mut core::ffi::c_void;
        ITextPara_AddRef(iface);
        return S_OK;
    }

    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn TextPara_AddRef(iface: *mut ITextPara) -> ULONG {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("(%p)->(%lu)\n", This, ref_0);
    return ref_0;
}

unsafe extern "system" fn TextPara_Release(mut iface: *mut ITextPara) -> ULONG {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("(%p)->(%lu)\n", This, ref_0);
    if ref_0 == 0 {
        ITextRange_Release((*This).range);
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn TextPara_GetTypeInfoCount(iface: *mut ITextPara, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn TextPara_GetTypeInfo(iface: *mut ITextPara, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    let mut hr: HRESULT;

    hr = get_typeinfo(ITextPara_tid, ppTInfo);
    if hr >= 0 {
        ITypeInfo_AddRef(*ppTInfo);
    }
    return hr;
}

unsafe extern "system" fn TextPara_GetIDsOfNames(
    iface: *mut ITextPara,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%s, %p, %u, %ld, %p)\n", This, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);

    hr = get_typeinfo(ITextPara_tid, core::ptr::addr_of_mut!(ti));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(ti, rgszNames, cNames, rgDispId as *mut MEMBERID);
    }
    return hr;
}

unsafe extern "system" fn TextPara_Invoke(
    iface: *mut ITextPara,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("(%p)->(%ld, %s, %ld, %u, %p, %p, %p, %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(ITextPara_tid, core::ptr::addr_of_mut!(ti));
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            ti,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
    }
    return hr;
}

unsafe extern "system" fn TextPara_GetDuplicate(
    iface: *mut ITextPara,
    ret: *mut *mut ITextPara,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, ret);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetDuplicate(iface: *mut ITextPara, para: *mut ITextPara) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%p)\n", This, para);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_CanChange(iface: *mut ITextPara, ret: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_IsEqual(iface: *mut ITextPara, para: *mut ITextPara, ret: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    TRACE!("(%p)->(%p %p)\n", This, para, ret);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_Reset(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    if true {
        FIXME!("(%p)->(%ld)\n", This, value);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetStyle(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetStyle(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetAlignment(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    if !value.is_null() {
        *value = 0;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetAlignment(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetHyphenation(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetHyphenation(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetFirstLineIndent(iface: *mut ITextPara, value: *mut FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetKeepTogether(
    iface: *mut ITextPara,
    value: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetKeepTogether(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_GetKeepWithNext(
    mut iface: *mut ITextPara,
    mut value: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetKeepWithNext(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetLeftIndent(iface: *mut ITextPara, value: *mut FLOAT) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_GetLineSpacing(
    mut iface: *mut ITextPara,
    mut value: *mut FLOAT,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetLineSpacingRule(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_GetListAlignment(
    iface: *mut ITextPara,
    value: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_SetListAlignment(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_GetListLevelIndex(
    mut iface: *mut ITextPara,
    mut value: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetListLevelIndex(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetListStart(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetListStart(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetListTab(iface: *mut ITextPara, value: *mut FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_SetListTab(iface: *mut ITextPara, value: FLOAT) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%.2f)\n", This, value as f64);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetListType(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetListType(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetNoLineNumber(
    iface: *mut ITextPara,
    value: *mut LONG,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetNoLineNumber(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_GetPageBreakBefore(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetPageBreakBefore(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetRightIndent(iface: *mut ITextPara, value: *mut FLOAT) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetRightIndent(iface: *mut ITextPara, value: FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%.2f)\n", This, value as ::core::ffi::c_double);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_SetIndents(iface: *mut ITextPara, StartIndent: FLOAT, LeftIndent: FLOAT, RightIndent: FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%.2f %.2f %.2f)\n", This, StartIndent as ::core::ffi::c_double, LeftIndent as ::core::ffi::c_double, RightIndent as ::core::ffi::c_double);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetLineSpacing(
    iface: *mut ITextPara,
    LineSpacingRule: LONG,
    LineSpacing: FLOAT,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld %.2f)\n", This, LineSpacingRule, LineSpacing as core::ffi::c_double);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetSpaceAfter(iface: *mut ITextPara, value: *mut FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetSpaceAfter(
    mut iface: *mut ITextPara,
    mut value: FLOAT,
) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%.2f)\n", This, value as core::ffi::c_double);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetSpaceBefore(iface: *mut ITextPara, value: *mut FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_SetSpaceBefore(iface: *mut ITextPara, value: FLOAT) -> HRESULT {
    let _ = value;
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetWidowControl(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}
unsafe extern "system" fn TextPara_SetWidowControl(iface: *mut ITextPara, value: LONG) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%ld)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetTabCount(iface: *mut ITextPara, value: *mut LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, value);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_AddTab(iface: *mut ITextPara, tbPos: FLOAT, tbAlign: LONG, tbLeader: LONG) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    WINE_FIXME!("(%p)->(%.2f %ld %ld)\n", This, tbPos as core::ffi::c_double, tbAlign, tbLeader);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_ClearAllTabs(iface: *mut ITextPara) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_DeleteTab(iface: *mut ITextPara, pos: FLOAT) -> HRESULT {
    let mut This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    FIXME!("(%p)->(%.2f)\n", This, pos as core::ffi::c_double);
    return E_NOTIMPL;
}

unsafe extern "system" fn TextPara_GetTab(iface: *mut ITextPara, iTab: LONG, ptbPos: *mut FLOAT, ptbAlign: *mut LONG, ptbLeader: *mut LONG) -> HRESULT {
    let This: *mut ITextParaImpl = impl_from_ITextPara(iface);
    let _ = (This, iTab, ptbPos, ptbAlign, ptbLeader);
    return E_NOTIMPL;
}

unsafe extern "C" fn create_textpara(range: *mut ITextRange, ret: *mut *mut ITextPara) -> HRESULT {
    let mut para: *mut ITextParaImpl;

    *ret = core::ptr::null_mut();
    para = malloc(core::mem::size_of::<ITextParaImpl>()) as *mut ITextParaImpl;
    if para.is_null() {
        return E_OUTOFMEMORY;
    }

    (*para).ITextPara_iface.lpVtbl = core::ptr::addr_of!(textparavtbl) as _;
    (*para).ref_ = 1;
    (*para).range = range;
    ITextRange_AddRef(range);

    *ret = core::ptr::addr_of_mut!((*para).ITextPara_iface);
    return S_OK;
}
unsafe extern "system" fn ITextDocument2Old_fnQueryInterface(
    iface: *mut ITextDocument2Old,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    return IUnknown_QueryInterface((*services).outer_unk, riid, ppvObject);
}
unsafe extern "system" fn ITextDocument2Old_fnAddRef(iface: *mut ITextDocument2Old) -> ULONG {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    return IUnknown_AddRef((*services).outer_unk);
}

unsafe extern "system" fn ITextDocument2Old_fnRelease(iface: *mut ITextDocument2Old) -> ULONG {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    return IUnknown_Release((*services).outer_unk);
}

unsafe extern "system" fn ITextDocument2Old_fnGetTypeInfoCount(iface: *mut ITextDocument2Old, pctinfo: *mut UINT) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn ITextDocument2Old_fnGetTypeInfo(
    mut iface: *mut ITextDocument2Old,
    mut iTInfo: UINT,
    mut lcid: LCID,
    mut ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%u,%ld,%p)\n", services, iTInfo, lcid, ppTInfo);

    hr = get_typeinfo(ITextDocument_tid, ppTInfo);
    if hr >= 0 {
        ITypeInfo_AddRef(*ppTInfo);
    }
    return hr;
}

unsafe extern "system" fn ITextDocument2Old_fnGetIDsOfNames(
    mut iface: *mut ITextDocument2Old,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%s, %p, %u, %ld, %p)\n", services, debugstr_guid(riid as *const _GUID), rgszNames, cNames, lcid, rgDispId);
    hr = get_typeinfo(ITextDocument_tid, core::ptr::addr_of_mut!(ti));
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(ti, rgszNames, cNames, rgDispId as *mut MEMBERID);
    }
    return hr;
}

unsafe extern "system" fn ITextDocument2Old_fnInvoke(
    iface: *mut ITextDocument2Old,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%ld, %s, %ld, %u, %p, %p, %p, %p)\n", services, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(ITextDocument_tid, &raw mut ti);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            ti,
            iface as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
    }
    return hr;
}
unsafe extern "system" fn ITextDocument2Old_fnGetName(iface: *mut ITextDocument2Old, pName: *mut BSTR) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetSelection(iface: *mut ITextDocument2Old, selection: *mut *mut ITextSelection) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);

    if selection.is_null() {
        return E_INVALIDARG;
    }

    if (*services).text_selection.is_null() {
        (*services).text_selection = text_selection_create(services);
        if (*services).text_selection.is_null() {
            *selection = core::ptr::null_mut();
            return E_OUTOFMEMORY;
        }
    }

    *selection = core::ptr::addr_of_mut!((*(*services).text_selection).ITextSelection_iface);
    ITextSelection_AddRef(*selection);
    return S_OK;
}

unsafe extern "system" fn ITextDocument2Old_fnGetStoryCount(iface: *mut ITextDocument2Old, pCount: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let _ = services;
    let _ = pCount;
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetStoryRanges(
    iface: *mut ITextDocument2Old,
    ppStories: *mut *mut ITextStoryRanges,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetSaved(iface: *mut ITextDocument2Old, pValue: *mut LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnSetSaved(iface: *mut ITextDocument2Old, Value: LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnGetDefaultTabStop(iface: *mut ITextDocument2Old, pValue: *mut FLOAT) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnSetDefaultTabStop(iface: *mut ITextDocument2Old, Value: f32) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let _ = services;
    let _ = Value;
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnNew(iface: *mut ITextDocument2Old) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnOpen(
    iface: *mut ITextDocument2Old,
    pVar: *mut VARIANT,
    Flags: LONG,
    CodePage: LONG,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnSave(iface: *mut ITextDocument2Old, pVar: *mut VARIANT, Flags: LONG, CodePage: LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnFreeze(iface: *mut ITextDocument2Old, pCount: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);

    if (*(*services).editor).freeze_count < LONG_MAX {
        (*(*services).editor).freeze_count += 1;
    }

    if !pCount.is_null() {
        *pCount = (*(*services).editor).freeze_count as LONG;
    }
    return if (*(*services).editor).freeze_count != 0 {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn ITextDocument2Old_fnUnfreeze(iface: *mut ITextDocument2Old, pCount: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);

    if (*(*services).editor).freeze_count != 0 && {
        (*(*services).editor).freeze_count = (*(*services).editor).freeze_count.wrapping_sub(1);
        (*(*services).editor).freeze_count == 0
    } {
        ME_RewrapRepaint((*services).editor);
    }

    if !pCount.is_null() {
        *pCount = (*(*services).editor).freeze_count as LONG;
    }
    return if (*(*services).editor).freeze_count == 0 {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn ITextDocument2Old_fnBeginEditCollection(iface: *mut ITextDocument2Old) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnEndEditCollection(iface: *mut ITextDocument2Old) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let _ = services;
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnUndo(
    mut iface: *mut ITextDocument2Old,
    mut Count: LONG,
    mut prop: *mut LONG,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let mut actual_undo_count: LONG = 0;
    if !prop.is_null() {
        *prop = 0;
    }
    's_65: {
        match Count {
            0 => {
                editor_disable_undo((*services).editor);
                return S_OK;
            }
            -1 => {}
            -9999995 => {
                if (*(*services).editor).undo_ctl_state as ::core::ffi::c_uint
                    == undoActive as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*(*services).editor).undo_ctl_state = undoSuspended;
                }
                return S_FALSE;
            }
            -9999994 => {
                (*(*services).editor).undo_ctl_state = undoActive;
                return S_FALSE;
            }
            _ => {
                if Count > 0 {
                    break 's_65;
                }
            }
        }
        editor_enable_undo((*services).editor);
        return S_FALSE;
    }
    actual_undo_count = 0;
    while actual_undo_count < Count {
        if ME_Undo((*services).editor) == 0 {
            break;
        }
        actual_undo_count += 1;
    }
    if !prop.is_null() {
        *prop = actual_undo_count;
    }
    return if actual_undo_count == Count {
        S_OK
    } else {
        S_FALSE
    };
}

unsafe extern "system" fn ITextDocument2Old_fnRedo(iface: *mut ITextDocument2Old, Count: LONG, prop: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let mut actual_redo_count: LONG;

    if !prop.is_null() { *prop = 0; }

    actual_redo_count = 0;
    while actual_redo_count < Count {
        if ME_Redo((*services).editor) == 0 { break; }
        actual_redo_count += 1;
    }

    if !prop.is_null() { *prop = actual_redo_count; }
    return if actual_redo_count == Count { S_OK } else { S_FALSE };
}

unsafe extern "C" fn CreateITextRange(services: *mut text_services, start: LONG, end: LONG, ppRange: *mut *mut ITextRange) -> HRESULT {
    let mut txtRge: *mut ITextRangeImpl = malloc(::core::mem::size_of::<ITextRangeImpl>() as size_t) as *mut ITextRangeImpl;

    if txtRge.is_null() {
        return E_OUTOFMEMORY;
    }
    (*txtRge).ITextRange_iface.lpVtbl = core::ptr::addr_of!(trvt);
    (*txtRge).ref_ = 1;
    (*txtRge).child.reole = services;
    (*txtRge).start = start;
    (*txtRge).end = end;
    list_add_head(core::ptr::addr_of_mut!((*services).rangelist), core::ptr::addr_of_mut!((*txtRge).child.entry));
    *ppRange = core::ptr::addr_of_mut!((*txtRge).ITextRange_iface);
    return S_OK;
}

unsafe extern "system" fn ITextDocument2Old_fnRange(
    iface: *mut ITextDocument2Old,
    mut cp1: LONG,
    mut cp2: LONG,
    ppRange: *mut *mut ITextRange,
) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_TRACE!("%p %p %ld %ld\n", services, ppRange, cp1, cp2);
    if ppRange.is_null() {
        return E_INVALIDARG;
    }
    cp2range((*services).editor, &raw mut cp1, &raw mut cp2);
    return CreateITextRange(services, cp1, cp2, ppRange);
}

unsafe extern "system" fn ITextDocument2Old_fnRangeFromPoint(
    iface: *mut ITextDocument2Old,
    x: LONG,
    y: LONG,
    ppRange: *mut *mut ITextRange,
) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("stub %p\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnAttachMsgFilter(iface: *mut ITextDocument2Old, filter: *mut IUnknown) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("(%p)->(%p): stub\n", services, filter);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnSetEffectColor(iface: *mut ITextDocument2Old, index: LONG, cr: COLORREF) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("(%p)->(%ld, 0x%lx): stub\n", services, index, cr);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnGetEffectColor(
    iface: *mut ITextDocument2Old,
    index: LONG,
    cr: *mut COLORREF,
) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p)->(%ld, %p): stub\n", services, index, cr);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetCaretType(iface: *mut ITextDocument2Old, type_0: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", services, type_0);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnSetCaretType(iface: *mut ITextDocument2Old, type_0: LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let _ = services;
    let _ = type_0;
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetImmContext(iface: *mut ITextDocument2Old, context: *mut LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnReleaseImmContext(iface: *mut ITextDocument2Old, context: LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("(%p)->(%ld): stub\n", services, context);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnGetPreferredFont(
    mut iface: *mut ITextDocument2Old,
    mut cp: LONG,
    mut charrep: LONG,
    mut options: LONG,
    mut current_charrep: LONG,
    mut current_fontsize: LONG,
    mut bstr: *mut BSTR,
    mut pitch_family: *mut LONG,
    mut new_fontsize: *mut LONG,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p)->(%ld, %ld, %ld, %ld, %ld, %p, %p, %p): stub\n", services, cp, charrep, options, current_charrep, current_fontsize, bstr, pitch_family, new_fontsize);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetNotificationMode(iface: *mut ITextDocument2Old, mode: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnSetNotificationMode(iface: *mut ITextDocument2Old, mode: LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    let _ = services;
    let _ = mode;

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetClientRect(iface: *mut ITextDocument2Old, type_: LONG, left: *mut LONG, top: *mut LONG, right: *mut LONG, bottom: *mut LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetSelectionEx(iface: *mut ITextDocument2Old, selection: *mut *mut ITextSelection) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);

    FIXME!("(%p)->(%p): stub\n", services, selection);

    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnGetWindow(iface: *mut ITextDocument2Old, hwnd: *mut LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);

    FIXME!("(%p)->(%p): stub\n", services, hwnd);

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnGetFEFlags(
    iface: *mut ITextDocument2Old,
    flags: *mut LONG,
) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p)->(%p): stub\n", services, flags);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnUpdateWindow(iface: *mut ITextDocument2Old) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("(%p): stub\n", services);
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextDocument2Old_fnCheckTextLimit(iface: *mut ITextDocument2Old, cch: LONG, exceed: *mut LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);

    FIXME!("(%p)->(%ld, %p): stub\n", services, cch, exceed);

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnIMEInProgress(iface: *mut ITextDocument2Old, mode: LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p)->(0x%lx): stub\n", services, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnSysBeep(iface: *mut ITextDocument2Old) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p): stub\n", services);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnUpdate(iface: *mut ITextDocument2Old, mode: LONG) -> HRESULT {
    let mut services: *mut text_services = impl_from_ITextDocument2Old(iface);
    WINE_FIXME!("(%p)->(0x%lx): stub\n", services, mode);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextDocument2Old_fnNotify(iface: *mut ITextDocument2Old, notify: LONG) -> HRESULT {
    let services: *mut text_services = impl_from_ITextDocument2Old(iface);
    FIXME!("(%p)->(%ld): stub\n", services, notify);
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnQueryInterface(
    me: *mut ITextSelection,
    riid: *const IID,
    ppvObj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    *ppvObj = core::ptr::null_mut();
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDispatch))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_ITextRange))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_ITextSelection))
    {
        *ppvObj = me as *mut core::ffi::c_void;
        ITextSelection_AddRef(me);
        return S_OK;
    } else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_Igetrichole)) {
        *ppvObj = (*This).services as *mut core::ffi::c_void;
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn ITextSelection_fnAddRef(me: *mut ITextSelection) -> ULONG {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}

unsafe extern "system" fn ITextSelection_fnRelease(me: *mut ITextSelection) -> ULONG {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
    if ref_0 == 0 {
        free(This as *mut core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn ITextSelection_fnGetTypeInfoCount(me: *mut ITextSelection, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn ITextSelection_fnGetTypeInfo(me: *mut ITextSelection, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut hr: HRESULT;

    hr = get_typeinfo(ITextSelection_tid, ppTInfo);
    if hr >= 0 {
        ITypeInfo_AddRef(*ppTInfo);
    }
    return hr;
}

unsafe extern "system" fn ITextSelection_fnGetIDsOfNames(
    mut me: *mut ITextSelection,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0)
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/win32/riched20/richole.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"ITextSelection_fnGetIDsOfNames\0" as *const u8 as *const core::ffi::c_char,
            4650 as core::ffi::c_int,
            b"(%p)->(%s, %p, %u, %ld, %p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_guid(riid as *const _GUID),
            rgszNames,
            cNames,
            lcid,
            rgDispId,
        );
    }
    hr = get_typeinfo(ITextSelection_tid, &raw mut ti);
    if (hr >= 0) {
        hr = ITypeInfo_GetIDsOfNames(ti, rgszNames, cNames, rgDispId as *mut MEMBERID);
    }
    return hr;
}

unsafe extern "system" fn ITextSelection_fnInvoke(
    me: *mut ITextSelection,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut ti: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    WINE_TRACE!("(%p)->(%ld, %s, %ld, %u, %p, %p, %p, %p)\n", This, dispIdMember, debugstr_guid(riid as *const _GUID), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(ITextSelection_tid, core::ptr::addr_of_mut!(ti));
    if (hr >= 0) {
        hr = ITypeInfo_Invoke(
            ti,
            (me).cast(),
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
    }
    return hr;
}

unsafe extern "system" fn ITextSelection_fnGetText(me: *mut ITextSelection, pbstr: *mut BSTR) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut start: *mut ME_Cursor = core::ptr::null_mut();
    let mut end: *mut ME_Cursor = core::ptr::null_mut();
    let mut nChars: core::ffi::c_int = 0;
    let mut endOfs: core::ffi::c_int = 0;
    let mut bEOP: BOOL = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, pbstr);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    if pbstr.is_null() {
        return E_INVALIDARG;
    }
    ME_GetSelection((*(*This).services).editor, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    endOfs = ME_GetCursorOfs(end);
    nChars = endOfs - ME_GetCursorOfs(start);
    if nChars == 0 {
        *pbstr = core::ptr::null_mut();
        return S_OK;
    }
    *pbstr = SysAllocStringLen(core::ptr::null(), nChars as UINT);
    if (*pbstr).is_null() {
        return E_OUTOFMEMORY;
    }
    bEOP = (para_next(para_next((*end).para)).is_null()
        && endOfs > ME_GetTextLength((*(*This).services).editor)) as core::ffi::c_int as BOOL;
    ME_GetTextW(
        (*(*This).services).editor,
        *pbstr,
        nChars,
        start,
        nChars,
        (FALSE) as BOOL,
        bEOP,
    );
    WINE_TRACE!("%s\n", wine_dbgstr_w(*pbstr as *const WCHAR));
    return S_OK;
}

unsafe extern "system" fn ITextSelection_fnSetText(me: *mut ITextSelection, str: BSTR) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut editor: *mut ME_TextEditor = core::ptr::null_mut();
    let mut len: core::ffi::c_int;
    let mut to: LONG = 0;
    let mut from: LONG = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(str as *const WCHAR));

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    editor = (*(*This).services).editor;
    len = lstrlenW(str as LPCWSTR);
    ME_GetSelectionOfs(editor, &raw mut from, &raw mut to);
    ME_ReplaceSel(editor, (FALSE) as BOOL, str as *const WCHAR, len);

    if (len as LONG) < to - from {
        textranges_update_ranges((*This).services as *mut text_services, from, len as LONG, RANGE_UPDATE_DELETE);
    }

    return S_OK;
}

unsafe extern "system" fn ITextSelection_fnGetChar(me: *mut ITextSelection, pch: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut start: *mut ME_Cursor = core::ptr::null_mut();
    let mut end: *mut ME_Cursor = core::ptr::null_mut();

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if pch.is_null() {
        return E_INVALIDARG;
    }

    ME_GetSelection((*(*This).services).editor, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    return range_GetChar((*(*This).services).editor, start, pch);
}

unsafe extern "system" fn ITextSelection_fnSetChar(me: *mut ITextSelection, ch: LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnGetDuplicate(me: *mut ITextSelection, range: *mut *mut ITextRange) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut start: LONG = 0;
    let mut end: LONG = 0;

    TRACE!("(%p)->(%p)\n", This, range);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if range.is_null() {
        return E_INVALIDARG;
    }

    ITextSelection_GetStart(me, core::ptr::addr_of_mut!(start));
    ITextSelection_GetEnd(me, core::ptr::addr_of_mut!(end));
    return CreateITextRange((*This).services, start, end, range);
}

unsafe extern "system" fn ITextSelection_fnGetFormattedText(me: *mut ITextSelection, range: *mut *mut ITextRange) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnSetFormattedText(me: *mut ITextSelection, range: *mut ITextRange) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%p): stub\n", This, range);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    FIXME!("not implemented\n");

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnGetStart(me: *mut ITextSelection, pcpFirst: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut lim: LONG = 0;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if pcpFirst.is_null() {
        return E_INVALIDARG;
    }
    ME_GetSelectionOfs((*(*This).services).editor, pcpFirst, core::ptr::addr_of_mut!(lim));
    return S_OK;
}

unsafe extern "system" fn ITextSelection_fnSetStart(me: *mut ITextSelection, value: LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut start: LONG = 0;
    let mut end: LONG = 0;
    let mut hr: HRESULT;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ME_GetSelectionOfs(
        (*(*This).services).editor,
        core::ptr::addr_of_mut!(start),
        core::ptr::addr_of_mut!(end),
    );
    hr = textrange_setstart(
        (*This).services,
        value,
        core::ptr::addr_of_mut!(start),
        core::ptr::addr_of_mut!(end),
    );
    if hr == S_OK {
        set_selection((*(*This).services).editor, start, end);
    }

    return hr;
}

unsafe extern "system" fn ITextSelection_fnGetEnd(
    mut me: *mut ITextSelection,
    mut pcpLim: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut first: LONG = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, pcpLim);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    if pcpLim.is_null() {
        return E_INVALIDARG;
    }
    ME_GetSelectionOfs((*(*This).services).editor, core::ptr::addr_of_mut!(first), pcpLim);
    return S_OK;
}

unsafe extern "system" fn ITextSelection_fnSetEnd(me: *mut ITextSelection, value: LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut start: LONG = 0;
    let mut end: LONG = 0;
    let mut hr: HRESULT = 0;

    TRACE!("(%p)->(%ld)\n", This, value);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ME_GetSelectionOfs((*(*This).services).editor, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    hr = textrange_setend((*This).services, value, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    if hr == S_OK {
        set_selection((*(*This).services).editor, start, end);
    }

    return hr;
}

unsafe extern "system" fn ITextSelection_fnGetFont(me: *mut ITextSelection, font: *mut *mut ITextFont) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if font.is_null() {
        return E_INVALIDARG;
    }

    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange) as *const IID,
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = create_textfont(range, core::ptr::null_mut(), font);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnSetFont(
    mut me: *mut ITextSelection,
    mut font: *mut ITextFont,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = ::core::ptr::null_mut::<ITextRange>();
    WINE_TRACE!("(%p)->(%p)\n", This, font);
    if font.is_null() {
        return E_INVALIDARG;
    }
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    ITextSelection_QueryInterface(
        me,
        &raw const IID_ITextRange,
        &raw mut range as *mut *mut ::core::ffi::c_void,
    );
    textrange_set_font(range, font);
    ITextRange_Release(range);
    return S_OK;
}
unsafe extern "system" fn ITextSelection_fnGetPara(
    mut me: *mut ITextSelection,
    mut para: *mut *mut ITextPara,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = ::core::ptr::null_mut::<ITextRange>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p)\n", This, para);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    if para.is_null() {
        return E_INVALIDARG;
    }
    ITextSelection_QueryInterface(
        me,
        &raw const IID_ITextRange,
        &raw mut range as *mut *mut ::core::ffi::c_void,
    );
    hr = create_textpara(range, para);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnSetPara(
    me: *mut ITextSelection,
    para: *mut ITextPara,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    FIXME!("(%p)->(%p): stub\n", This, para);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    FIXME!("not implemented\n");
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnGetStoryLength(me: *mut ITextSelection, length: *mut LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return textrange_get_storylength((*(*This).services).editor, length);
}

unsafe extern "system" fn ITextSelection_fnGetStoryType(me: *mut ITextSelection, value: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if value.is_null() {
        return E_INVALIDARG;
    }

    *value = 0; // tomUnknownStory
    return S_OK;
}

unsafe extern "system" fn ITextSelection_fnCollapse(me: *mut ITextSelection, bStart: LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut start: LONG = 0;
    let mut end: LONG = 0;
    let mut hres: HRESULT;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ME_GetSelectionOfs((*(*This).services).editor, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    hres = range_Collapse(bStart, core::ptr::addr_of_mut!(start), core::ptr::addr_of_mut!(end));
    if hres >= 0 {
        set_selection((*(*This).services).editor, start, end);
    }
    return hres;
}

unsafe extern "system" fn ITextSelection_fnExpand(me: *mut ITextSelection, unit: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = core::ptr::null_mut();
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT;

    This = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = textrange_expand(range, unit, delta);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnGetIndex(me: *mut ITextSelection, unit: LONG, index: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnSetIndex(me: *mut ITextSelection, unit: LONG, index: LONG, extend: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%ld %ld %ld): stub\n", This, unit, index, extend);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnSetRange(me: *mut ITextSelection, anchor: LONG, active: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%ld %ld): stub\n", This, anchor, active);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnInRange(me: *mut ITextSelection, range: *mut ITextRange, ret: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut selection: *mut ITextSelection = core::ptr::null_mut::<ITextSelection>();
    let mut start: LONG = 0;
    let mut end: LONG = 0;

    TRACE!("(%p)->(%p %p)\n", This, range, ret);

    if !ret.is_null() {
        *ret = tomFalse as LONG;
    }

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if range.is_null() {
        return S_FALSE;
    }

    ITextRange_QueryInterface(
        range,
        core::ptr::addr_of!(IID_ITextSelection),
        core::ptr::addr_of_mut!(selection) as *mut *mut core::ffi::c_void,
    );
    if selection.is_null() {
        return S_FALSE;
    }
    ITextSelection_Release(selection);

    ITextSelection_GetStart(me, core::ptr::addr_of_mut!(start));
    ITextSelection_GetEnd(me, core::ptr::addr_of_mut!(end));
    return textrange_inrange(start, end, range, ret);
}

unsafe extern "system" fn ITextSelection_fnInStory(me: *mut ITextSelection, range: *mut ITextRange, ret: *mut LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnIsEqual(me: *mut ITextSelection, range: *mut ITextRange, ret: *mut LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut selection: *mut ITextSelection = core::ptr::null_mut();
    let mut start: LONG = 0;
    let mut end: LONG = 0;

    if !ret.is_null() {
        *ret = 0; // tomFalse
    }

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    if range.is_null() {
        return S_FALSE;
    }

    ITextRange_QueryInterface(
        range,
        core::ptr::addr_of!(IID_ITextSelection),
        core::ptr::addr_of_mut!(selection) as *mut *mut core::ffi::c_void,
    );
    if selection.is_null() {
        return S_FALSE;
    }
    ITextSelection_Release(selection);

    ITextSelection_GetStart(me, core::ptr::addr_of_mut!(start));
    ITextSelection_GetEnd(me, core::ptr::addr_of_mut!(end));
    return textrange_isequal(start, end, range, ret);
}

unsafe extern "system" fn ITextSelection_fnSelect(me: *mut ITextSelection) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    /* nothing to do */
    return S_OK;
}
unsafe extern "system" fn ITextSelection_fnStartOf(me: *mut ITextSelection, unit: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%ld %ld %p)\n", This, unit, extend, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = textrange_startof(range, unit, extend, delta);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnEndOf(
    me: *mut ITextSelection,
    unit: LONG,
    extend: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut::<ITextRange>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%ld %ld %p)\n", This, unit, extend, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    ITextSelection_QueryInterface(
        me,
        &raw const IID_ITextRange,
        &raw mut range as *mut *mut core::ffi::c_void,
    );
    hr = textrange_endof(range, (*(*This).services).editor, unit, extend, delta);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnMove(
    me: *mut ITextSelection,
    unit: LONG,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = textrange_movestart(range, (*(*This).services).editor, unit, count, delta);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnMoveStart(
    me: *mut ITextSelection,
    unit: LONG,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = textrange_movestart(range, (*(*This).services).editor, unit, count, delta);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnMoveEnd(me: *mut ITextSelection, unit: LONG, count: LONG, delta: *mut LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut ::core::ffi::c_void,
    );
    hr = textrange_moveend(range, (*(*This).services).editor, unit, count, delta);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnMoveWhile(
    me: *mut ITextSelection,
    charset: *mut VARIANT,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnMoveStartWhile(me: *mut ITextSelection, charset: *mut VARIANT, count: LONG, delta: *mut LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveEndWhile(me: *mut ITextSelection, charset: *mut VARIANT, count: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveUntil(
    me: *mut ITextSelection,
    charset: *mut VARIANT,
    count: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveStartUntil(mut me: *mut ITextSelection, mut charset: *mut VARIANT, mut count: LONG, mut delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnMoveEndUntil(
    mut me: *mut ITextSelection,
    mut charset: *mut VARIANT,
    mut count: LONG,
    mut delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%s %ld %p): stub\n", This, debugstr_variant(charset), count, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnFindText(me: *mut ITextSelection, text: BSTR, count: LONG, flags: LONG, length: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnFindTextStart(me: *mut ITextSelection, text: BSTR, count: LONG, flags: LONG, length: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%s %ld %lx %p): stub\n", This, debugstr_w(text as *const WCHAR), count, flags, length);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnFindTextEnd(me: *mut ITextSelection, text: BSTR, count: LONG, flags: LONG, length: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%s %ld %lx %p): stub\n", This, debugstr_w(text as *const WCHAR), count, flags, length);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnDelete(me: *mut ITextSelection, unit: LONG, count: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnCut(me: *mut ITextSelection, v: *mut VARIANT) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut::<ITextRange>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p): stub\n", This, v);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = textrange_copy_or_cut(
        range,
        (*(*This).services).editor,
        (TRUE) as BOOL,
        v,
    );
    ITextRange_Release(range);
    return hr;
}
unsafe extern "system" fn ITextSelection_fnCopy(me: *mut ITextSelection, v: *mut VARIANT) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    let mut range: *mut ITextRange = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    ITextSelection_QueryInterface(
        me,
        core::ptr::addr_of!(IID_ITextRange),
        core::ptr::addr_of_mut!(range) as *mut *mut core::ffi::c_void,
    );
    hr = textrange_copy_or_cut(range, (*(*This).services).editor, (FALSE) as BOOL, v);
    ITextRange_Release(range);
    return hr;
}

unsafe extern "system" fn ITextSelection_fnPaste(me: *mut ITextSelection, v: *mut VARIANT, format: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%s %lx): stub\n", This, debugstr_variant(v), format);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnCanPaste(
    me: *mut ITextSelection,
    v: *mut VARIANT,
    format: LONG,
    ret: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%s %lx %p): stub\n", This, debugstr_variant(v), format, ret);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnCanEdit(me: *mut ITextSelection, ret: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    FIXME!("(%p)->(%p): stub\n", This, ret);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnChangeCase(me: *mut ITextSelection, type_0: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%ld): stub\n", This, type_0);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnGetPoint(
    me: *mut ITextSelection,
    type_0: LONG,
    cx: *mut LONG,
    cy: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%ld %p %p): stub\n", This, type_0, cx, cy);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnSetPoint(me: *mut ITextSelection, x: LONG, y: LONG, type_0: LONG, extend: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnScrollIntoView(me: *mut ITextSelection, value: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    let _ = value;
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnGetEmbeddedObject(me: *mut ITextSelection, ppv: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%p): stub\n", This, ppv);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnGetFlags(me: *mut ITextSelection, flags: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnSetFlags(me: *mut ITextSelection, flags: LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnGetType(me: *mut ITextSelection, type_: *mut LONG) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%p): stub\n", This, type_);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveLeft(
    me: *mut ITextSelection,
    unit: LONG,
    count: LONG,
    extend: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!(
        "(%p)->(%ld %ld %ld %p): stub\n",
        This,
        unit,
        count,
        extend,
        delta
    );

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveRight(me: *mut ITextSelection, unit: LONG, count: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    FIXME!("(%p)->(%ld %ld %ld %p): stub\n", This, unit, count, extend, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveUp(me: *mut ITextSelection, unit: LONG, count: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    FIXME!("(%p)->(%ld %ld %ld %p): stub\n", This, unit, count, extend, delta);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnMoveDown(
    me: *mut ITextSelection,
    unit: LONG,
    count: LONG,
    extend: LONG,
    delta: *mut LONG,
) -> HRESULT {
    let This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%ld %ld %ld %p): stub\n", This, unit, count, extend, delta);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn ITextSelection_fnHomeKey(
    mut me: *mut ITextSelection,
    mut unit: LONG,
    mut extend: LONG,
    mut delta: *mut LONG,
) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    WINE_FIXME!("(%p)->(%ld %ld %p): stub\n", This, unit, extend, delta);
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnEndKey(me: *mut ITextSelection, unit: LONG, extend: LONG, delta: *mut LONG) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);

    FIXME!("(%p)->(%ld %ld %p): stub\n", This, unit, extend, delta);

    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ITextSelection_fnTypeText(me: *mut ITextSelection, text: BSTR) -> HRESULT {
    let mut This: *mut text_selection = impl_from_ITextSelection(me);
    FIXME!("(%p)->(%s): stub\n", This, debugstr_w(text as *const WCHAR));
    if (*This).services.is_null() {
        return CO_E_RELEASED;
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn text_selection_create(services: *mut text_services) -> *mut text_selection {
    let mut txtSel: *mut text_selection =
        malloc(::core::mem::size_of::<text_selection>() as size_t) as *mut text_selection;
    if txtSel.is_null() {
        return ::core::ptr::null_mut::<text_selection>();
    }
    (*txtSel).ITextSelection_iface.lpVtbl = &raw const tsvt;
    (*txtSel).ref_ = 1 as LONG;
    (*txtSel).services = services;
    return txtSel;
}

unsafe extern "C" fn convert_sizel(c: *const ME_Context, szl: *const SIZEL, sz: *mut SIZE) {
    (*sz).cx = MulDiv((*szl).cx as i32, (*c).dpi.cx as i32, 2540) as LONG;
    (*sz).cy = MulDiv((*szl).cy as i32, (*c).dpi.cy as i32, 2540) as LONG;
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetOLEObjectSize(
    c: *const ME_Context,
    run: *mut ME_Run,
    pSize: *mut SIZE,
) {
    let mut ido: *mut IDataObject = core::ptr::null_mut();
    let mut fmt: FORMATETC = core::mem::zeroed();
    let mut stgm: STGMEDIUM = core::mem::zeroed();
    let mut dibsect: DIBSECTION = core::mem::zeroed();
    let mut emh: ENHMETAHEADER = core::mem::zeroed();

    assert!(((*run).nFlags & (MERF_GRAPHICS as i32)) != 0);
    assert!(!(*run).reobj.is_null());

    if (*(*run).reobj).obj.sizel.cx != 0 || (*(*run).reobj).obj.sizel.cy != 0
    {
        convert_sizel(c, core::ptr::addr_of!((*(*run).reobj).obj.sizel), pSize);
        if (*(*c).editor).nZoomNumerator != 0
        {
            (*pSize).cx = MulDiv((*pSize).cx, (*(*c).editor).nZoomNumerator, (*(*c).editor).nZoomDenominator) as LONG;
            (*pSize).cy = MulDiv((*pSize).cy, (*(*c).editor).nZoomNumerator, (*(*c).editor).nZoomDenominator) as LONG;
        }
        return;
    }

    if (*(*run).reobj).obj.poleobj.is_null()
    {
        (*pSize).cx = 0;
        (*pSize).cy = 0;
        return;
    }

    if IOleObject_QueryInterface(
        (*(*run).reobj).obj.poleobj as *mut IOleObject,
        core::ptr::addr_of!(IID_IDataObject),
        core::ptr::addr_of_mut!(ido) as *mut *mut core::ffi::c_void,
    ) != S_OK
    {
        (*pSize).cx = 0;
        (*pSize).cy = 0;
        return;
    }
    fmt.cfFormat = (CF_BITMAP as u16);
    fmt.ptd = core::ptr::null_mut();
    fmt.dwAspect = DVASPECT_CONTENT;
    fmt.lindex = -1;
    fmt.tymed = TYMED_GDI;
    if IDataObject_GetData(ido, core::ptr::addr_of_mut!(fmt), core::ptr::addr_of_mut!(stgm)) != S_OK
    {
        fmt.cfFormat = (CF_ENHMETAFILE as u16);
        fmt.tymed = TYMED_ENHMF;
        if IDataObject_GetData(ido, core::ptr::addr_of_mut!(fmt), core::ptr::addr_of_mut!(stgm)) != S_OK
        {
            (*pSize).cx = 0;
            (*pSize).cy = 0;
            IDataObject_Release(ido);
            return;
        }
    }
    IDataObject_Release(ido);

    match stgm.tymed {
        TYMED_GDI => {
            GetObjectW(
                stgm.__bindgen_anon_1.hBitmap as HANDLE,
                core::mem::size_of::<DIBSECTION>() as i32,
                core::ptr::addr_of_mut!(dibsect) as LPVOID,
            );
            (*pSize).cx = dibsect.dsBm.bmWidth;
            (*pSize).cy = dibsect.dsBm.bmHeight;
        }
        TYMED_ENHMF => {
            GetEnhMetaFileHeader(
                stgm.__bindgen_anon_1.hEnhMetaFile,
                core::mem::size_of::<ENHMETAHEADER>() as UINT,
                core::ptr::addr_of_mut!(emh),
            );
            (*pSize).cx = emh.rclBounds.right - emh.rclBounds.left;
            (*pSize).cy = emh.rclBounds.bottom - emh.rclBounds.top;
        }
        _ => {
            FIXME!("Unsupported tymed %ld\n", stgm.tymed);
        }
    }
    ReleaseStgMedium(core::ptr::addr_of_mut!(stgm));
    if (*(*c).editor).nZoomNumerator != 0
    {
        (*pSize).cx = MulDiv((*pSize).cx, (*(*c).editor).nZoomNumerator, (*(*c).editor).nZoomDenominator) as LONG;
        (*pSize).cy = MulDiv((*pSize).cy, (*(*c).editor).nZoomNumerator, (*(*c).editor).nZoomDenominator) as LONG;
    }
}
#[no_mangle]
pub unsafe extern "C" fn draw_ole(c: *mut ME_Context, x: c_int, y: c_int, run: *mut ME_Run, selected: BOOL) {
    let mut ido: *mut IDataObject = core::ptr::null_mut();
    let mut ivo: *mut IViewObject = core::ptr::null_mut();
    let mut fmt: FORMATETC = core::mem::zeroed();
    let mut stgm: STGMEDIUM = core::mem::zeroed();
    let mut dibsect: DIBSECTION = core::mem::zeroed();
    let mut emh: ENHMETAHEADER = core::mem::zeroed();
    let mut hMemDC: HDC = core::ptr::null_mut();
    let mut sz: SIZE = core::mem::zeroed();
    let mut has_size: BOOL;
    let mut old_bm: HBITMAP = core::ptr::null_mut();
    let mut rc: RECT = core::mem::zeroed();
    let mut selected = selected;

    ASSERT!(((*run).nFlags & (MERF_GRAPHICS as i32)) != 0);
    ASSERT!(!(*run).reobj.is_null());

    if (*(*run).reobj).obj.poleobj.is_null() {
        return;
    }

    if IOleObject_QueryInterface(
        (*(*run).reobj).obj.poleobj as *mut IOleObject,
        core::ptr::addr_of!(IID_IViewObject),
        core::ptr::addr_of_mut!(ivo) as *mut *mut core::ffi::c_void,
    ) >= 0
    {
        let mut hr: HRESULT;
        let mut bounds: RECTL = core::mem::zeroed();

        convert_sizel(c, core::ptr::addr_of_mut!((*(*run).reobj).obj.sizel), core::ptr::addr_of_mut!(sz));
        if (*(*c).editor).nZoomNumerator != 0 {
            sz.cx = MulDiv(
                sz.cx as c_int,
                (*(*c).editor).nZoomNumerator,
                (*(*c).editor).nZoomDenominator,
            ) as LONG;
            sz.cy = MulDiv(
                sz.cy as c_int,
                (*(*c).editor).nZoomNumerator,
                (*(*c).editor).nZoomDenominator,
            ) as LONG;
        }

        bounds.left = x as LONG;
        bounds.top = y as LONG - sz.cy;
        bounds.right = x as LONG + sz.cx;
        bounds.bottom = y as LONG;

        hr = IViewObject_Draw(
            ivo,
            DVASPECT_CONTENT,
            -1,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            (*c).hDC,
            core::ptr::addr_of_mut!(bounds) as LPCRECTL,
            core::ptr::null(),
            None,
            0,
        );
        if hr < 0 {
            WARN!("failed to draw object: %#08lx\n", hr);
        }

        IViewObject_Release(ivo);
        return;
    }

    if IOleObject_QueryInterface(
        (*(*run).reobj).obj.poleobj as *mut IOleObject,
        core::ptr::addr_of!(IID_IDataObject),
        core::ptr::addr_of_mut!(ido) as *mut *mut core::ffi::c_void,
    ) != S_OK
    {
        FIXME!("Couldn't get interface\n");
        return;
    }

    has_size = (((*(*run).reobj).obj.sizel.cx != 0)
        || ((*(*run).reobj).obj.sizel.cy != 0)) as c_int as BOOL;
    fmt.cfFormat = CF_BITMAP as CLIPFORMAT;
    fmt.ptd = core::ptr::null_mut();
    fmt.dwAspect = DVASPECT_CONTENT as DWORD;
    fmt.lindex = -1 as LONG;
    fmt.tymed = TYMED_GDI as DWORD;
    if IDataObject_GetData(ido, core::ptr::addr_of_mut!(fmt), core::ptr::addr_of_mut!(stgm)) != S_OK {
        fmt.cfFormat = CF_ENHMETAFILE as CLIPFORMAT;
        fmt.tymed = TYMED_ENHMF as DWORD;
        if IDataObject_GetData(ido, core::ptr::addr_of_mut!(fmt), core::ptr::addr_of_mut!(stgm)) != S_OK {
            FIXME!("Couldn't get storage medium\n");
            IDataObject_Release(ido);
            return;
        }
    }
    IDataObject_Release(ido);

    match stgm.tymed {
        TYMED_GDI => {
            GetObjectW(
                stgm.__bindgen_anon_1.hBitmap as HANDLE,
                core::mem::size_of::<DIBSECTION>() as c_int,
                core::ptr::addr_of_mut!(dibsect) as LPVOID,
            );
            hMemDC = CreateCompatibleDC((*c).hDC);
            old_bm = SelectObject(hMemDC, stgm.__bindgen_anon_1.hBitmap as HGDIOBJ) as HBITMAP;
            if has_size != 0 {
                convert_sizel(c, core::ptr::addr_of_mut!((*(*run).reobj).obj.sizel), core::ptr::addr_of_mut!(sz));
            } else {
                sz.cx = dibsect.dsBm.bmWidth;
                sz.cy = dibsect.dsBm.bmHeight;
            }
            if (*(*c).editor).nZoomNumerator != 0 {
                sz.cx = MulDiv(
                    sz.cx as c_int,
                    (*(*c).editor).nZoomNumerator,
                    (*(*c).editor).nZoomDenominator,
                ) as LONG;
                sz.cy = MulDiv(
                    sz.cy as c_int,
                    (*(*c).editor).nZoomNumerator,
                    (*(*c).editor).nZoomDenominator,
                ) as LONG;
            }
            StretchBlt(
                (*c).hDC,
                x,
                (y as LONG - sz.cy) as c_int,
                sz.cx as c_int,
                sz.cy as c_int,
                hMemDC,
                0,
                0,
                dibsect.dsBm.bmWidth as c_int,
                dibsect.dsBm.bmHeight as c_int,
                SRCCOPY as DWORD,
            );

            SelectObject(hMemDC, (old_bm).cast());
            DeleteDC(hMemDC);
        }
        TYMED_ENHMF => {
            GetEnhMetaFileHeader(
                stgm.__bindgen_anon_1.hEnhMetaFile,
                core::mem::size_of::<ENHMETAHEADER>() as UINT,
                core::ptr::addr_of_mut!(emh),
            );
            if has_size != 0 {
                convert_sizel(c, core::ptr::addr_of_mut!((*(*run).reobj).obj.sizel), core::ptr::addr_of_mut!(sz));
            } else {
                sz.cx = emh.rclBounds.right - emh.rclBounds.left;
                sz.cy = emh.rclBounds.bottom - emh.rclBounds.top;
            }
            if (*(*c).editor).nZoomNumerator != 0 {
                sz.cx = MulDiv(
                    sz.cx as c_int,
                    (*(*c).editor).nZoomNumerator,
                    (*(*c).editor).nZoomDenominator,
                ) as LONG;
                sz.cy = MulDiv(
                    sz.cy as c_int,
                    (*(*c).editor).nZoomNumerator,
                    (*(*c).editor).nZoomDenominator,
                ) as LONG;
            }

            rc.left = x as LONG;
            rc.top = y as LONG - sz.cy;
            rc.right = x as LONG + sz.cx;
            rc.bottom = y as LONG;
            PlayEnhMetaFile(
                (*c).hDC,
                stgm.__bindgen_anon_1.hEnhMetaFile,
                core::ptr::addr_of_mut!(rc) as LPCRECT,
            );
        }
        _ => {
            FIXME!("Unsupported tymed %ld\n", stgm.tymed);
            selected = (FALSE as i32);
        }
    }
    ReleaseStgMedium(core::ptr::addr_of_mut!(stgm));

    if selected != 0 && (*(*c).editor).bHideSelection == 0 {
        PatBlt(
            (*c).hDC,
            x,
            (y as LONG - sz.cy) as c_int,
            sz.cx as c_int,
            sz.cy as c_int,
            DSTINVERT as DWORD,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_DeleteReObject(reobj: *mut re_object) {
    if !(*reobj).obj.poleobj.is_null() {
        IOleObject_Release((*reobj).obj.poleobj as *mut IOleObject);
    }
    if !(*reobj).obj.pstg.is_null() {
        IStorage_Release((*reobj).obj.pstg as *mut IStorage);
    }
    if !(*reobj).obj.polesite.is_null() {
        IOleClientSite_Release((*reobj).obj.polesite as *mut IOleClientSite);
    }
    free(reobj as *mut ::core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn ME_CopyReObject(dst: *mut REOBJECT, src: *const REOBJECT, flags: DWORD) {
    *dst = *src;
    (*dst).poleobj = core::ptr::null_mut();
    (*dst).pstg = core::ptr::null_mut();
    (*dst).polesite = core::ptr::null_mut();

    if (flags & (REO_GETOBJ_POLEOBJ as DWORD)) != 0 && !(*src).poleobj.is_null() {
        (*dst).poleobj = (*src).poleobj;
        IOleObject_AddRef((*dst).poleobj as *mut IOleObject);
    }
    if (flags & (REO_GETOBJ_PSTG as DWORD)) != 0 && !(*src).pstg.is_null() {
        (*dst).pstg = (*src).pstg;
        IStorage_AddRef((*dst).pstg as *mut IStorage);
    }
    if (flags & (REO_GETOBJ_POLESITE as DWORD)) != 0 && !(*src).polesite.is_null() {
        (*dst).polesite = (*src).polesite;
        IOleClientSite_AddRef((*dst).polesite as *mut IOleClientSite);
    }
}
#[no_mangle]
pub unsafe extern "C" fn richole_release_children(mut services: *mut text_services) {
    let mut range: *mut ITextRangeImpl = ::core::ptr::null_mut::<ITextRangeImpl>();
    let mut site: *mut IOleClientSiteImpl = ::core::ptr::null_mut::<IOleClientSiteImpl>();
    if !(*services).text_selection.is_null() {
        (*(*services).text_selection).services = ::core::ptr::null_mut::<text_services>();
        ITextSelection_Release(&raw mut (*(*services).text_selection).ITextSelection_iface);
    }
    range = ((*services).rangelist.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(ITextRangeImpl, child.entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut ITextRangeImpl;
    while &raw mut (*range).child.entry != &raw mut (*services).rangelist {
        (*range).child.reole = ::core::ptr::null_mut::<text_services>();
        range = ((*range).child.entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(ITextRangeImpl, child.entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut ITextRangeImpl;
    }
    site = ((*services).clientsites.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(IOleClientSiteImpl, child.entry)
            as ::core::ffi::c_ulonglong as isize),
    ) as *mut IOleClientSiteImpl;
    while &raw mut (*site).child.entry != &raw mut (*services).clientsites {
        (*site).child.reole = ::core::ptr::null_mut::<text_services>();
        site = ((*site).child.entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(IOleClientSiteImpl, child.entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut IOleClientSiteImpl;
    }
}

// COM vtable tables — generated from richole.c by vtbl_gen.py
/// richole.c:1075 `static const IOleClientSiteVtbl ocst`  (slot order: com-sys/bindgen_i386.rs)
pub static ocst: IOleClientSiteVtbl = IOleClientSiteVtbl {
    QueryInterface: Some(IOleClientSite_fnQueryInterface),
    AddRef: Some(IOleClientSite_fnAddRef),
    Release: Some(IOleClientSite_fnRelease),
    SaveObject: Some(IOleClientSite_fnSaveObject),
    GetMoniker: Some(IOleClientSite_fnGetMoniker),
    GetContainer: Some(IOleClientSite_fnGetContainer),
    ShowObject: Some(IOleClientSite_fnShowObject),
    OnShowWindow: Some(IOleClientSite_fnOnShowWindow),
    RequestNewObjectLayout: Some(IOleClientSite_fnRequestNewObjectLayout),
};

/// richole.c:1200 `static const IOleInPlaceSiteVtbl olestvt`  (slot order: com-sys/bindgen_i386.rs)
pub static olestvt: IOleInPlaceSiteVtbl = IOleInPlaceSiteVtbl {
    QueryInterface: Some(IOleInPlaceSite_fnQueryInterface),
    AddRef: Some(IOleInPlaceSite_fnAddRef),
    Release: Some(IOleInPlaceSite_fnRelease),
    GetWindow: Some(IOleInPlaceSite_fnGetWindow),
    ContextSensitiveHelp: Some(IOleInPlaceSite_fnContextSensitiveHelp),
    CanInPlaceActivate: Some(IOleInPlaceSite_fnCanInPlaceActivate),
    OnInPlaceActivate: Some(IOleInPlaceSite_fnOnInPlaceActivate),
    OnUIActivate: Some(IOleInPlaceSite_fnOnUIActivate),
    GetWindowContext: Some(IOleInPlaceSite_fnGetWindowContext),
    Scroll: Some(IOleInPlaceSite_fnScroll),
    OnUIDeactivate: Some(IOleInPlaceSite_fnOnUIDeactivate),
    OnInPlaceDeactivate: Some(IOleInPlaceSite_fnOnInPlaceDeactivate),
    DiscardUndoState: Some(IOleInPlaceSite_fnDiscardUndoState),
    DeactivateAndUndo: Some(IOleInPlaceSite_fnDeactivateAndUndo),
    OnPosRectChange: Some(IOleInPlaceSite_fnOnPosRectChange),
};

/// richole.c:1419 `static const IRichEditOleVtbl re_ole_vtbl`  (slot order: rust:types_amd64.rs)
#[no_mangle]
pub static re_ole_vtbl: IRichEditOleVtbl = IRichEditOleVtbl {
    QueryInterface: Some(IRichEditOle_fnQueryInterface),
    AddRef: Some(IRichEditOle_fnAddRef),
    Release: Some(IRichEditOle_fnRelease),
    GetClientSite: Some(IRichEditOle_fnGetClientSite),
    GetObjectCount: Some(IRichEditOle_fnGetObjectCount),
    GetLinkCount: Some(IRichEditOle_fnGetLinkCount),
    GetObject: Some(IRichEditOle_fnGetObject),
    InsertObject: Some(IRichEditOle_fnInsertObject),
    ConvertObject: Some(IRichEditOle_fnConvertObject),
    ActivateAs: Some(IRichEditOle_fnActivateAs),
    SetHostNames: Some(IRichEditOle_fnSetHostNames),
    SetLinkAvailable: Some(IRichEditOle_fnSetLinkAvailable),
    SetDvaspect: Some(IRichEditOle_fnSetDvaspect),
    HandsOffStorage: Some(IRichEditOle_fnHandsOffStorage),
    SaveCompleted: Some(IRichEditOle_fnSaveCompleted),
    InPlaceDeactivate: Some(IRichEditOle_fnInPlaceDeactivate),
    ContextSensitiveHelp: Some(IRichEditOle_fnContextSensitiveHelp),
    GetClipboardData: Some(IRichEditOle_fnGetClipboardData),
    ImportDataObject: Some(IRichEditOle_fnImportDataObject),
};

/// richole.c:2677 `static const ITextRangeVtbl trvt`  (slot order: rust:types_amd64.rs)
pub static trvt: ITextRangeVtbl = ITextRangeVtbl {
    QueryInterface: Some(ITextRange_fnQueryInterface),
    AddRef: Some(ITextRange_fnAddRef),
    Release: Some(ITextRange_fnRelease),
    GetTypeInfoCount: Some(ITextRange_fnGetTypeInfoCount),
    GetTypeInfo: Some(ITextRange_fnGetTypeInfo),
    GetIDsOfNames: Some(ITextRange_fnGetIDsOfNames),
    Invoke: Some(ITextRange_fnInvoke),
    GetText: Some(ITextRange_fnGetText),
    SetText: Some(ITextRange_fnSetText),
    GetChar: Some(ITextRange_fnGetChar),
    SetChar: Some(ITextRange_fnSetChar),
    GetDuplicate: Some(ITextRange_fnGetDuplicate),
    GetFormattedText: Some(ITextRange_fnGetFormattedText),
    SetFormattedText: Some(ITextRange_fnSetFormattedText),
    GetStart: Some(ITextRange_fnGetStart),
    SetStart: Some(ITextRange_fnSetStart),
    GetEnd: Some(ITextRange_fnGetEnd),
    SetEnd: Some(ITextRange_fnSetEnd),
    GetFont: Some(ITextRange_fnGetFont),
    SetFont: Some(ITextRange_fnSetFont),
    GetPara: Some(ITextRange_fnGetPara),
    SetPara: Some(ITextRange_fnSetPara),
    GetStoryLength: Some(ITextRange_fnGetStoryLength),
    GetStoryType: Some(ITextRange_fnGetStoryType),
    Collapse: Some(ITextRange_fnCollapse),
    Expand: Some(ITextRange_fnExpand),
    GetIndex: Some(ITextRange_fnGetIndex),
    SetIndex: Some(ITextRange_fnSetIndex),
    SetRange: Some(ITextRange_fnSetRange),
    InRange: Some(ITextRange_fnInRange),
    InStory: Some(ITextRange_fnInStory),
    IsEqual: Some(ITextRange_fnIsEqual),
    Select: Some(ITextRange_fnSelect),
    StartOf: Some(ITextRange_fnStartOf),
    EndOf: Some(ITextRange_fnEndOf),
    Move: Some(ITextRange_fnMove),
    MoveStart: Some(ITextRange_fnMoveStart),
    MoveEnd: Some(ITextRange_fnMoveEnd),
    MoveWhile: Some(ITextRange_fnMoveWhile),
    MoveStartWhile: Some(ITextRange_fnMoveStartWhile),
    MoveEndWhile: Some(ITextRange_fnMoveEndWhile),
    MoveUntil: Some(ITextRange_fnMoveUntil),
    MoveStartUntil: Some(ITextRange_fnMoveStartUntil),
    MoveEndUntil: Some(ITextRange_fnMoveEndUntil),
    FindText: Some(ITextRange_fnFindText),
    FindTextStart: Some(ITextRange_fnFindTextStart),
    FindTextEnd: Some(ITextRange_fnFindTextEnd),
    Delete: Some(ITextRange_fnDelete),
    Cut: Some(ITextRange_fnCut),
    Copy: Some(ITextRange_fnCopy),
    Paste: Some(ITextRange_fnPaste),
    CanPaste: Some(ITextRange_fnCanPaste),
    CanEdit: Some(ITextRange_fnCanEdit),
    ChangeCase: Some(ITextRange_fnChangeCase),
    GetPoint: Some(ITextRange_fnGetPoint),
    SetPoint: Some(ITextRange_fnSetPoint),
    ScrollIntoView: Some(ITextRange_fnScrollIntoView),
    GetEmbeddedObject: Some(ITextRange_fnGetEmbeddedObject),
};

/// richole.c:3422 `static const ITextFontVtbl textfontvtbl`  (slot order: rust:types_amd64.rs)
pub static textfontvtbl: ITextFontVtbl = ITextFontVtbl {
    QueryInterface: Some(TextFont_QueryInterface),
    AddRef: Some(TextFont_AddRef),
    Release: Some(TextFont_Release),
    GetTypeInfoCount: Some(TextFont_GetTypeInfoCount),
    GetTypeInfo: Some(TextFont_GetTypeInfo),
    GetIDsOfNames: Some(TextFont_GetIDsOfNames),
    Invoke: Some(TextFont_Invoke),
    GetDuplicate: Some(TextFont_GetDuplicate),
    SetDuplicate: Some(TextFont_SetDuplicate),
    CanChange: Some(TextFont_CanChange),
    IsEqual: Some(TextFont_IsEqual),
    Reset: Some(TextFont_Reset),
    GetStyle: Some(TextFont_GetStyle),
    SetStyle: Some(TextFont_SetStyle),
    GetAllCaps: Some(TextFont_GetAllCaps),
    SetAllCaps: Some(TextFont_SetAllCaps),
    GetAnimation: Some(TextFont_GetAnimation),
    SetAnimation: Some(TextFont_SetAnimation),
    GetBackColor: Some(TextFont_GetBackColor),
    SetBackColor: Some(TextFont_SetBackColor),
    GetBold: Some(TextFont_GetBold),
    SetBold: Some(TextFont_SetBold),
    GetEmboss: Some(TextFont_GetEmboss),
    SetEmboss: Some(TextFont_SetEmboss),
    GetForeColor: Some(TextFont_GetForeColor),
    SetForeColor: Some(TextFont_SetForeColor),
    GetHidden: Some(TextFont_GetHidden),
    SetHidden: Some(TextFont_SetHidden),
    GetEngrave: Some(TextFont_GetEngrave),
    SetEngrave: Some(TextFont_SetEngrave),
    GetItalic: Some(TextFont_GetItalic),
    SetItalic: Some(TextFont_SetItalic),
    GetKerning: Some(TextFont_GetKerning),
    SetKerning: Some(TextFont_SetKerning),
    GetLanguageID: Some(TextFont_GetLanguageID),
    SetLanguageID: Some(TextFont_SetLanguageID),
    GetName: Some(TextFont_GetName),
    SetName: Some(TextFont_SetName),
    GetOutline: Some(TextFont_GetOutline),
    SetOutline: Some(TextFont_SetOutline),
    GetPosition: Some(TextFont_GetPosition),
    SetPosition: Some(TextFont_SetPosition),
    GetProtected: Some(TextFont_GetProtected),
    SetProtected: Some(TextFont_SetProtected),
    GetShadow: Some(TextFont_GetShadow),
    SetShadow: Some(TextFont_SetShadow),
    GetSize: Some(TextFont_GetSize),
    SetSize: Some(TextFont_SetSize),
    GetSmallCaps: Some(TextFont_GetSmallCaps),
    SetSmallCaps: Some(TextFont_SetSmallCaps),
    GetSpacing: Some(TextFont_GetSpacing),
    SetSpacing: Some(TextFont_SetSpacing),
    GetStrikeThrough: Some(TextFont_GetStrikeThrough),
    SetStrikeThrough: Some(TextFont_SetStrikeThrough),
    GetSubscript: Some(TextFont_GetSubscript),
    SetSubscript: Some(TextFont_SetSubscript),
    GetSuperscript: Some(TextFont_GetSuperscript),
    SetSuperscript: Some(TextFont_SetSuperscript),
    GetUnderline: Some(TextFont_GetUnderline),
    SetUnderline: Some(TextFont_SetUnderline),
    GetWeight: Some(TextFont_GetWeight),
    SetWeight: Some(TextFont_SetWeight),
};

/// richole.c:3964 `static const ITextParaVtbl textparavtbl`  (slot order: rust:types_amd64.rs)
pub static textparavtbl: ITextParaVtbl = ITextParaVtbl {
    QueryInterface: Some(TextPara_QueryInterface),
    AddRef: Some(TextPara_AddRef),
    Release: Some(TextPara_Release),
    GetTypeInfoCount: Some(TextPara_GetTypeInfoCount),
    GetTypeInfo: Some(TextPara_GetTypeInfo),
    GetIDsOfNames: Some(TextPara_GetIDsOfNames),
    Invoke: Some(TextPara_Invoke),
    GetDuplicate: Some(TextPara_GetDuplicate),
    SetDuplicate: Some(TextPara_SetDuplicate),
    CanChange: Some(TextPara_CanChange),
    IsEqual: Some(TextPara_IsEqual),
    Reset: Some(TextPara_Reset),
    GetStyle: Some(TextPara_GetStyle),
    SetStyle: Some(TextPara_SetStyle),
    GetAlignment: Some(TextPara_GetAlignment),
    SetAlignment: Some(TextPara_SetAlignment),
    GetHyphenation: Some(TextPara_GetHyphenation),
    SetHyphenation: Some(TextPara_SetHyphenation),
    GetFirstLineIndent: Some(TextPara_GetFirstLineIndent),
    GetKeepTogether: Some(TextPara_GetKeepTogether),
    SetKeepTogether: Some(TextPara_SetKeepTogether),
    GetKeepWithNext: Some(TextPara_GetKeepWithNext),
    SetKeepWithNext: Some(TextPara_SetKeepWithNext),
    GetLeftIndent: Some(TextPara_GetLeftIndent),
    GetLineSpacing: Some(TextPara_GetLineSpacing),
    GetLineSpacingRule: Some(TextPara_GetLineSpacingRule),
    GetListAlignment: Some(TextPara_GetListAlignment),
    SetListAlignment: Some(TextPara_SetListAlignment),
    GetListLevelIndex: Some(TextPara_GetListLevelIndex),
    SetListLevelIndex: Some(TextPara_SetListLevelIndex),
    GetListStart: Some(TextPara_GetListStart),
    SetListStart: Some(TextPara_SetListStart),
    GetListTab: Some(TextPara_GetListTab),
    SetListTab: Some(TextPara_SetListTab),
    GetListType: Some(TextPara_GetListType),
    SetListType: Some(TextPara_SetListType),
    GetNoLineNumber: Some(TextPara_GetNoLineNumber),
    SetNoLineNumber: Some(TextPara_SetNoLineNumber),
    GetPageBreakBefore: Some(TextPara_GetPageBreakBefore),
    SetPageBreakBefore: Some(TextPara_SetPageBreakBefore),
    GetRightIndent: Some(TextPara_GetRightIndent),
    SetRightIndent: Some(TextPara_SetRightIndent),
    SetIndents: Some(TextPara_SetIndents),
    SetLineSpacing: Some(TextPara_SetLineSpacing),
    GetSpaceAfter: Some(TextPara_GetSpaceAfter),
    SetSpaceAfter: Some(TextPara_SetSpaceAfter),
    GetSpaceBefore: Some(TextPara_GetSpaceBefore),
    SetSpaceBefore: Some(TextPara_SetSpaceBefore),
    GetWidowControl: Some(TextPara_GetWidowControl),
    SetWidowControl: Some(TextPara_SetWidowControl),
    GetTabCount: Some(TextPara_GetTabCount),
    AddTab: Some(TextPara_AddTab),
    ClearAllTabs: Some(TextPara_ClearAllTabs),
    DeleteTab: Some(TextPara_DeleteTab),
    GetTab: Some(TextPara_GetTab),
};

/// richole.c:4527 `static const ITextDocument2OldVtbl text_doc2old_vtbl`  (slot order: rust:types_amd64.rs)
#[no_mangle]
pub static text_doc2old_vtbl: ITextDocument2OldVtbl = ITextDocument2OldVtbl {
    QueryInterface: Some(ITextDocument2Old_fnQueryInterface),
    AddRef: Some(ITextDocument2Old_fnAddRef),
    Release: Some(ITextDocument2Old_fnRelease),
    GetTypeInfoCount: Some(ITextDocument2Old_fnGetTypeInfoCount),
    GetTypeInfo: Some(ITextDocument2Old_fnGetTypeInfo),
    GetIDsOfNames: Some(ITextDocument2Old_fnGetIDsOfNames),
    Invoke: Some(ITextDocument2Old_fnInvoke),
    GetName: Some(ITextDocument2Old_fnGetName),
    GetSelection: Some(ITextDocument2Old_fnGetSelection),
    GetStoryCount: Some(ITextDocument2Old_fnGetStoryCount),
    GetStoryRanges: Some(ITextDocument2Old_fnGetStoryRanges),
    GetSaved: Some(ITextDocument2Old_fnGetSaved),
    SetSaved: Some(ITextDocument2Old_fnSetSaved),
    GetDefaultTabStop: Some(ITextDocument2Old_fnGetDefaultTabStop),
    SetDefaultTabStop: Some(ITextDocument2Old_fnSetDefaultTabStop),
    New: Some(ITextDocument2Old_fnNew),
    Open: Some(ITextDocument2Old_fnOpen),
    Save: Some(ITextDocument2Old_fnSave),
    Freeze: Some(ITextDocument2Old_fnFreeze),
    Unfreeze: Some(ITextDocument2Old_fnUnfreeze),
    BeginEditCollection: Some(ITextDocument2Old_fnBeginEditCollection),
    EndEditCollection: Some(ITextDocument2Old_fnEndEditCollection),
    Undo: Some(ITextDocument2Old_fnUndo),
    Redo: Some(ITextDocument2Old_fnRedo),
    Range: Some(ITextDocument2Old_fnRange),
    RangeFromPoint: Some(ITextDocument2Old_fnRangeFromPoint),
    AttachMsgFilter: Some(ITextDocument2Old_fnAttachMsgFilter),
    SetEffectColor: Some(ITextDocument2Old_fnSetEffectColor),
    GetEffectColor: Some(ITextDocument2Old_fnGetEffectColor),
    GetCaretType: Some(ITextDocument2Old_fnGetCaretType),
    SetCaretType: Some(ITextDocument2Old_fnSetCaretType),
    GetImmContext: Some(ITextDocument2Old_fnGetImmContext),
    ReleaseImmContext: Some(ITextDocument2Old_fnReleaseImmContext),
    GetPreferredFont: Some(ITextDocument2Old_fnGetPreferredFont),
    GetNotificationMode: Some(ITextDocument2Old_fnGetNotificationMode),
    SetNotificationMode: Some(ITextDocument2Old_fnSetNotificationMode),
    GetClientRect: Some(ITextDocument2Old_fnGetClientRect),
    GetSelectionEx: Some(ITextDocument2Old_fnGetSelectionEx),
    GetWindow: Some(ITextDocument2Old_fnGetWindow),
    GetFEFlags: Some(ITextDocument2Old_fnGetFEFlags),
    UpdateWindow: Some(ITextDocument2Old_fnUpdateWindow),
    CheckTextLimit: Some(ITextDocument2Old_fnCheckTextLimit),
    IMEInProgress: Some(ITextDocument2Old_fnIMEInProgress),
    SysBeep: Some(ITextDocument2Old_fnSysBeep),
    Update: Some(ITextDocument2Old_fnUpdate),
    Notify: Some(ITextDocument2Old_fnNotify),
};

/// richole.c:5613 `static const ITextSelectionVtbl tsvt`  (slot order: rust:types_amd64.rs)
pub static tsvt: ITextSelectionVtbl = ITextSelectionVtbl {
    QueryInterface: Some(ITextSelection_fnQueryInterface),
    AddRef: Some(ITextSelection_fnAddRef),
    Release: Some(ITextSelection_fnRelease),
    GetTypeInfoCount: Some(ITextSelection_fnGetTypeInfoCount),
    GetTypeInfo: Some(ITextSelection_fnGetTypeInfo),
    GetIDsOfNames: Some(ITextSelection_fnGetIDsOfNames),
    Invoke: Some(ITextSelection_fnInvoke),
    GetText: Some(ITextSelection_fnGetText),
    SetText: Some(ITextSelection_fnSetText),
    GetChar: Some(ITextSelection_fnGetChar),
    SetChar: Some(ITextSelection_fnSetChar),
    GetDuplicate: Some(ITextSelection_fnGetDuplicate),
    GetFormattedText: Some(ITextSelection_fnGetFormattedText),
    SetFormattedText: Some(ITextSelection_fnSetFormattedText),
    GetStart: Some(ITextSelection_fnGetStart),
    SetStart: Some(ITextSelection_fnSetStart),
    GetEnd: Some(ITextSelection_fnGetEnd),
    SetEnd: Some(ITextSelection_fnSetEnd),
    GetFont: Some(ITextSelection_fnGetFont),
    SetFont: Some(ITextSelection_fnSetFont),
    GetPara: Some(ITextSelection_fnGetPara),
    SetPara: Some(ITextSelection_fnSetPara),
    GetStoryLength: Some(ITextSelection_fnGetStoryLength),
    GetStoryType: Some(ITextSelection_fnGetStoryType),
    Collapse: Some(ITextSelection_fnCollapse),
    Expand: Some(ITextSelection_fnExpand),
    GetIndex: Some(ITextSelection_fnGetIndex),
    SetIndex: Some(ITextSelection_fnSetIndex),
    SetRange: Some(ITextSelection_fnSetRange),
    InRange: Some(ITextSelection_fnInRange),
    InStory: Some(ITextSelection_fnInStory),
    IsEqual: Some(ITextSelection_fnIsEqual),
    Select: Some(ITextSelection_fnSelect),
    StartOf: Some(ITextSelection_fnStartOf),
    EndOf: Some(ITextSelection_fnEndOf),
    Move: Some(ITextSelection_fnMove),
    MoveStart: Some(ITextSelection_fnMoveStart),
    MoveEnd: Some(ITextSelection_fnMoveEnd),
    MoveWhile: Some(ITextSelection_fnMoveWhile),
    MoveStartWhile: Some(ITextSelection_fnMoveStartWhile),
    MoveEndWhile: Some(ITextSelection_fnMoveEndWhile),
    MoveUntil: Some(ITextSelection_fnMoveUntil),
    MoveStartUntil: Some(ITextSelection_fnMoveStartUntil),
    MoveEndUntil: Some(ITextSelection_fnMoveEndUntil),
    FindText: Some(ITextSelection_fnFindText),
    FindTextStart: Some(ITextSelection_fnFindTextStart),
    FindTextEnd: Some(ITextSelection_fnFindTextEnd),
    Delete: Some(ITextSelection_fnDelete),
    Cut: Some(ITextSelection_fnCut),
    Copy: Some(ITextSelection_fnCopy),
    Paste: Some(ITextSelection_fnPaste),
    CanPaste: Some(ITextSelection_fnCanPaste),
    CanEdit: Some(ITextSelection_fnCanEdit),
    ChangeCase: Some(ITextSelection_fnChangeCase),
    GetPoint: Some(ITextSelection_fnGetPoint),
    SetPoint: Some(ITextSelection_fnSetPoint),
    ScrollIntoView: Some(ITextSelection_fnScrollIntoView),
    GetEmbeddedObject: Some(ITextSelection_fnGetEmbeddedObject),
    GetFlags: Some(ITextSelection_fnGetFlags),
    SetFlags: Some(ITextSelection_fnSetFlags),
    GetType: Some(ITextSelection_fnGetType),
    MoveLeft: Some(ITextSelection_fnMoveLeft),
    MoveRight: Some(ITextSelection_fnMoveRight),
    MoveUp: Some(ITextSelection_fnMoveUp),
    MoveDown: Some(ITextSelection_fnMoveDown),
    HomeKey: Some(ITextSelection_fnHomeKey),
    EndKey: Some(ITextSelection_fnEndKey),
    TypeText: Some(ITextSelection_fnTypeText),
};
