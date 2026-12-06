use crate::riched20::context::ME_DestroyContext;
use crate::riched20::string::ME_DestroyString;
use crate::riched20::caret::ME_GetSelectionOfs;
use crate::riched20::caret::ME_GetTextLength;
use crate::riched20::context::ME_InitContext;
use crate::riched20::string::ME_MakeStringR;
use crate::riched20::run::ME_PointFromChar;
use crate::riched20::run::ME_PointFromCharContext;
use crate::riched20::wrap::ME_SendRequestResize;
use crate::riched20::caret::ME_SendSelChange;
use crate::riched20::wrap::ME_WrapMarkedParagraphs;
use crate::riched20::para::editor_get_selection_paras;
use crate::riched20::para::editor_mark_rewrap_all;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_first_row;
use crate::riched20::para::para_first_run;
use crate::riched20::para::para_in_table;
use crate::riched20::para::para_next;
use crate::riched20::para::para_prev;
use crate::riched20::wrap::para_range_invalidate;
use crate::riched20::row::row_from_cursor;
use crate::riched20::run::run_char_ofs;
use crate::riched20::style::select_style;
use crate::riched20::caret::update_caret;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_20D1A3149E35: [u16; 8] = [0x0072u16, 0x006F, 0x0077, 0x005B, 0x0025, 0x0064, 0x005D, 0x0000];
pub static RUSTCONV_WSTR_87BCD6296A16: [u16; 12] = [
    0x005Bu16, 0x0025, 0x0064, 0x003A, 0x0025, 0x0078, 0x005D, 0x0020, 0x0025, 0x006C,
    0x0073, 0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    // paint.c:502 `unsigned width : 8, pen_style : 4, dble : 1;` packed little-endian into 16 bits.
    pub width_pen_style_dble: [u8; 2],
    pub c2rust_padding: [u8; 2],
}

// Hand-written bit accessors (the `bitfield` attribute macro is not available in this crate).
// const fn: the table below is a static initializer that calls them.
impl C2RustUnnamed_17 {
    #[inline(always)]
    const fn bits(&self) -> u16 {
        u16::from_le_bytes(self.width_pen_style_dble)
    }
    #[inline(always)]
    const fn put_bits(&mut self, mask: u16, shift: u32, v: ::core::ffi::c_uint) {
        let b = (self.bits() & !mask) | (((v as u16) << shift) & mask);
        self.width_pen_style_dble = b.to_le_bytes();
    }
    #[inline(always)]
    pub const fn width(&self) -> ::core::ffi::c_uint {
        (self.bits() & 0x00ff) as ::core::ffi::c_uint
    }
    #[inline(always)]
    pub const fn pen_style(&self) -> ::core::ffi::c_uint {
        ((self.bits() >> 8) & 0x000f) as ::core::ffi::c_uint
    }
    #[inline(always)]
    pub const fn dble(&self) -> ::core::ffi::c_uint {
        ((self.bits() >> 12) & 0x0001) as ::core::ffi::c_uint
    }
    #[inline(always)]
    pub const fn set_width(&mut self, v: ::core::ffi::c_uint) {
        self.put_bits(0x00ff, 0, v);
    }
    #[inline(always)]
    pub const fn set_pen_style(&mut self, v: ::core::ffi::c_uint) {
        self.put_bits(0x0f00, 8, v);
    }
    #[inline(always)]
    pub const fn set_dble(&mut self, v: ::core::ffi::c_uint) {
        self.put_bits(0x1000, 12, v);
    }
}

static mut border_details: [C2RustUnnamed_17; 12] = [
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(0 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(1 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(2 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(3 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(4 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(6 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(8 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(1 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(TRUE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(2 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(TRUE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(3 as ::core::ffi::c_uint);
            init.set_pen_style(PS_SOLID as ::core::ffi::c_uint);
            init.set_dble(TRUE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(1 as ::core::ffi::c_uint);
            init.set_pen_style(PS_DOT as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
        {
            let mut init = C2RustUnnamed_17 {
                width_pen_style_dble: [0; 2],
                c2rust_padding: [0; 2],
            };
            init.set_width(2 as ::core::ffi::c_uint);
            init.set_pen_style(PS_DASH as ::core::ffi::c_uint);
            init.set_dble(FALSE as ::core::ffi::c_uint);
            init
        },
    ];

static mut pen_colors: [COLORREF; 16] = [
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0xff as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0xff as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0xff as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0xff as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0xff as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0xff as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0xff as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0xff as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0xff as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0xff as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0xff as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0xff as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0x80 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0x80 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0x80 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0x80 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0x80 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0x80 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0x80 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0x80 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0x80 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0x80 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0x80 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0x80 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0x80 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
    (0xc0 as ::core::ffi::c_int as BYTE as ::core::ffi::c_int
        | (0xc0 as ::core::ffi::c_int as BYTE as WORD as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as DWORD
        | (0xc0 as ::core::ffi::c_int as BYTE as DWORD) << 16 as ::core::ffi::c_int,
];

#[allow(non_upper_case_globals, non_camel_case_types)]
#[allow(non_upper_case_globals, non_camel_case_types)]
#[allow(non_upper_case_globals, non_camel_case_types)]

// Anonymous C bitfield struct {unsigned width:8, pen_style:4, dble:1;}
// Rust has no bitfields; each bitfield is widened to its own u32 field.
#[repr(C)]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct BorderDetail {
    pub width: u32,
    pub pen_style: u32,
    pub dble: u32,
}

unsafe extern "C" fn editor_opaque(editor: *mut ME_TextEditor) -> BOOL {
    return ((*editor).back_style as ::core::ffi::c_uint
        != TXTBACK_TRANSPARENT as ::core::ffi::c_int as ::core::ffi::c_uint)
        as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn editor_draw(
    mut editor: *mut ME_TextEditor,
    mut hDC: HDC,
    mut update: *const RECT,
) {
    let mut para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut c: ME_Context = core::mem::zeroed();
    let mut cell: *mut ME_Cell = core::ptr::null_mut();
    let mut ys: ::core::ffi::c_int;
    let mut ye: ::core::ffi::c_int;
    let mut oldRgn: HRGN = core::ptr::null_mut();
    let mut rc: RECT = core::mem::zeroed();
    let mut client: RECT = core::mem::zeroed();
    let mut brush: HBRUSH = CreateSolidBrush((*(*(*editor).texthost).lpVtbl)
        .TxGetSysColor
        .unwrap_unchecked()(
        (*editor).texthost,
        (COLOR_WINDOW as i32),
    ));

    ME_InitContext(core::ptr::addr_of_mut!(c), editor, hDC);
    if update.is_null() {
        client = c.rcView;
        client.left -= ((*editor).selofs) as i32;
        update = core::ptr::addr_of!(client);
    }

    oldRgn = CreateRectRgn(
        0,
        0,
        0,
        0,
    );
    if GetClipRgn(hDC, oldRgn) == 0 {
        DeleteObject(oldRgn as HGDIOBJ);
        oldRgn = core::ptr::null_mut();
    }
    IntersectClipRect(
        hDC,
        (*update).left,
        (*update).top,
        (*update).right,
        (*update).bottom,
    );

    brush = SelectObject(hDC, brush as HGDIOBJ) as HBRUSH;
    SetBkMode(hDC, (TRANSPARENT as i32));

    para = editor_first_para(editor);
    /* This context point is an offset for the paragraph positions stored
     * during wrapping. It shouldn't be modified during painting. */
    c.pt.x = c.rcView.left - (*editor).horz_si.nPos;
    c.pt.y = c.rcView.top - (*editor).vert_si.nPos;
    while !para_next(para).is_null() {
        ys = c.pt.y + (*para).pt.y;
        cell = para_cell(para);
        if !cell.is_null() && para == cell_end_para(cell) {
            ye = c.pt.y + (*cell).pt.y + (*cell).nHeight;
        } else {
            ye = ys + (*para).nHeight;
        }

        if !cell.is_null()
            && ((*para).nFlags & (MEPF_ROWEND as i32)) == 0
            && para == cell_first_para(cell)
        {
            /* the border shifts the text down */
            ys -= (*para_cell(para)).yTextOffset;
        }

        /* Draw the paragraph if any of the paragraph is in the update region. */
        if ys < (*update).bottom && ye > (*update).top {
            draw_paragraph(core::ptr::addr_of_mut!(c), para);
        }
        para = para_next(para);
    }
    if editor_opaque(editor) != 0 {
        if c.pt.y + (*editor).nTotalLength < c.rcView.bottom {
            /* space after the end of the text */
            rc.top = c.pt.y + (*editor).nTotalLength;
            rc.left = c.rcView.left;
            rc.bottom = c.rcView.bottom;
            rc.right = c.rcView.right;
            if IntersectRect(
                core::ptr::addr_of_mut!(rc),
                core::ptr::addr_of!(rc),
                update,
            ) != 0
            {
                PatBlt(
                    hDC,
                    rc.left,
                    rc.top,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    PATCOPY,
                );
            }
        }
        if (*editor).selofs != 0 {
            /* selection bar */
            rc.left = c.rcView.left - ((*editor).selofs) as i32;
            rc.top = c.rcView.top;
            rc.right = c.rcView.left;
            rc.bottom = c.rcView.bottom;
            if IntersectRect(
                core::ptr::addr_of_mut!(rc),
                core::ptr::addr_of!(rc),
                update,
            ) != 0
            {
                PatBlt(
                    hDC,
                    rc.left,
                    rc.top,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    PATCOPY,
                );
            }
        }
    }

    DeleteObject(SelectObject(hDC, brush as HGDIOBJ));
    SelectClipRgn(hDC, oldRgn);
    if !oldRgn.is_null() {
        DeleteObject(oldRgn as HGDIOBJ);
    }
    ME_DestroyContext(core::ptr::addr_of_mut!(c));

    if (*editor).in_place_active() != 0 {
        if (*editor).nTotalLength != (*editor).nLastTotalLength
            || (*editor).nTotalWidth != (*editor).nLastTotalWidth
        {
            ME_SendRequestResize(editor, (FALSE) as BOOL);
        }
        (*editor).nLastTotalLength = (*editor).nTotalLength;
        (*editor).nLastTotalWidth = (*editor).nTotalWidth;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_Repaint(mut editor: *mut ME_TextEditor) {
    if ME_WrapMarkedParagraphs(editor) != 0 {
        ME_UpdateScrollBar(editor);
        FIXME!("ME_Repaint had to call ME_WrapMarkedParagraphs\n");
    }
    if (*editor).freeze_count == 0 {
        ITextHost_TxViewChange!((*editor).texthost, TRUE);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_UpdateRepaint(editor: *mut ME_TextEditor, update_now: BOOL) {
    /* Should be called whenever the contents of the control have changed */
    let mut wrappedParagraphs: BOOL;

    wrappedParagraphs = ME_WrapMarkedParagraphs(editor);
    if wrappedParagraphs != 0 {
        ME_UpdateScrollBar(editor);
    }

    /* Ensure that the cursor is visible */
    editor_ensure_visible(
        editor,
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
    );

    update_caret(editor);

    if (*editor).freeze_count == 0 {
        ITextHost_TxViewChange!((*editor).texthost, update_now);
    }

    ME_SendSelChange(editor);

    if ((*editor).nEventMask & (ENM_CHANGE as i32)) != 0 {
        (*editor).nEventMask &= (!ENM_CHANGE) as i32;
        ITextHost_TxNotify!(
            (*editor).texthost,
            EN_CHANGE as DWORD,
            core::ptr::null_mut::<core::ffi::c_void>(),
        );
        (*editor).nEventMask |= (ENM_CHANGE as i32);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_RewrapRepaint(editor: *mut ME_TextEditor) {
    editor_mark_rewrap_all(editor);
    ME_WrapMarkedParagraphs(editor);
    ME_UpdateScrollBar(editor);
    ME_Repaint(editor);
}
#[no_mangle]
pub unsafe extern "C" fn ME_twips2pointsX(c: *const ME_Context, x: i32) -> i32 {
    if (*(*c).editor).nZoomNumerator == 0 {
        return (x * (*c).dpi.cx / 1440) as i32;
    } else {
        return (x * (*c).dpi.cx * (*(*c).editor).nZoomNumerator / 1440
            / (*(*c).editor).nZoomDenominator) as i32;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_twips2pointsY(
    mut c: *const ME_Context,
    mut y: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if (*(*c).editor).nZoomNumerator == 0 as ::core::ffi::c_int {
        return (y as LONG * (*c).dpi.cy / 1440 as LONG) as ::core::ffi::c_int;
    } else {
        return (y as LONG * (*c).dpi.cy * (*(*c).editor).nZoomNumerator as LONG
            / 1440 as LONG
            / (*(*c).editor).nZoomDenominator as LONG) as ::core::ffi::c_int;
    };
}

unsafe extern "C" fn calc_y_offset(
    c: *const ME_Context,
    style: *mut ME_Style,
) -> ::core::ffi::c_int {
    let mut offs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut twips: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*style).fmt.dwMask & (*style).fmt.dwEffects & CFM_OFFSET as DWORD != 0 {
        twips = (*style).fmt.yOffset as ::core::ffi::c_int;
    }
    if (*style).fmt.dwMask & (*style).fmt.dwEffects
        & (CFM_SUPERSCRIPT | CFM_SUBSCRIPT) as DWORD
        != 0
    {
        if (*style).fmt.dwEffects & CFE_SUPERSCRIPT as DWORD != 0 {
            twips = ((*style).fmt.yHeight / 3 as LONG) as ::core::ffi::c_int;
        }
        if (*style).fmt.dwEffects & CFE_SUBSCRIPT as DWORD != 0 {
            twips = (-(*style).fmt.yHeight / 12 as LONG) as ::core::ffi::c_int;
        }
    }
    if twips != 0 {
        offs = ME_twips2pointsY(c, twips);
    }
    return offs;
}

unsafe extern "C" fn get_text_color(
    c: *mut ME_Context,
    style: *mut ME_Style,
    highlight: BOOL,
) -> COLORREF {
    let mut color: COLORREF = 0;
    if highlight != 0 {
        color = ITextHost_TxGetSysColor!((*(*c).editor).texthost, COLOR_HIGHLIGHTTEXT as ::core::ffi::c_int);
    } else if ((*style).fmt.dwMask & CFM_LINK) != 0
        && ((*style).fmt.dwEffects & CFE_LINK) != 0
    {
        color = RGB!(0, 0, 255);
    } else if ((*style).fmt.dwMask & CFM_COLOR) != 0
        && ((*style).fmt.dwEffects & CFE_AUTOCOLOR) != 0
    {
        color = ITextHost_TxGetSysColor!((*(*c).editor).texthost, COLOR_WINDOWTEXT as ::core::ffi::c_int);
    } else {
        color = (*style).fmt.crTextColor;
    }
    return color;
}

unsafe extern "C" fn get_back_color(
    c: *mut ME_Context,
    style: *mut ME_Style,
    highlight: BOOL,
) -> COLORREF {
    let mut color: COLORREF;
    if highlight != 0 {
        color = ITextHost_TxGetSysColor!((*(*c).editor).texthost, COLOR_HIGHLIGHT as ::core::ffi::c_int);
    } else if ((*style).fmt.dwMask & CFM_BACKCOLOR) != 0
        && ((*style).fmt.dwEffects & CFE_AUTOBACKCOLOR) == 0
    {
        color = (*style).fmt.crBackColor;
    } else {
        color = ITextHost_TxGetSysColor!((*(*c).editor).texthost, COLOR_WINDOW as ::core::ffi::c_int);
    }
    return color;
}

unsafe extern "C" fn get_underline_pen(style: *mut ME_Style, color: COLORREF) -> HPEN {
    if ((*style).fmt.dwEffects & CFE_LINK) != 0 {
        return CreatePen((PS_SOLID as i32), 1, color);
    }

    /* Choose the pen type for underlining the text. */
    if ((*style).fmt.dwEffects & CFE_UNDERLINE) != 0 {
        match ((*style).fmt.bUnderlineType as i32) as u32 {
            CFU_UNDERLINE | CFU_UNDERLINEWORD | CFU_UNDERLINEDOUBLE => {
                /* native seems to map it to simple underline (MSDN) */
                return CreatePen((PS_SOLID as i32), 1, color);
            }
            CFU_UNDERLINEDOTTED => {
                return CreatePen((PS_DOT as i32), 1, color);
            }
            CFU_CF1UNDERLINE | CFU_UNDERLINENONE => {
                /* this type is supported in the font, do nothing */
            }
            _ => {
                FIXME!("Unknown underline type (%u)\n", (*style).fmt.bUnderlineType as core::ffi::c_uint);
                /* fall through */
                /* this type is supported in the font, do nothing */
            }
        }
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn draw_underline(
    c: *mut ME_Context,
    run: *mut ME_Run,
    x: ::core::ffi::c_int,
    y: ::core::ffi::c_int,
    color: COLORREF,
) {
    let mut pen: HPEN = get_underline_pen((*run).style, color);
    if !pen.is_null() {
        let old_pen: HPEN = SelectObject((*c).hDC, pen as HGDIOBJ) as HPEN;
        MoveToEx((*c).hDC, x, y + 1, core::ptr::null_mut());
        LineTo((*c).hDC, x + (*run).nWidth, y + 1);
        SelectObject((*c).hDC, old_pen as HGDIOBJ);
        DeleteObject(pen as HGDIOBJ);
    }
    return;
}

unsafe extern "C" fn draw_space(
    c: *mut ME_Context,
    run: *mut ME_Run,
    x: ::core::ffi::c_int,
    y: ::core::ffi::c_int,
    mut selected: BOOL,
    actually_draw: BOOL,
    ymin: ::core::ffi::c_int,
    cy: ::core::ffi::c_int,
) {
    let hdc: HDC = (*c).hDC;
    let mut old_style_selected: BOOL = (FALSE as i32);
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut back_color: COLORREF = 0;

    SetRect(core::ptr::addr_of_mut!(rect), x, ymin, x + (*run).nWidth, ymin + cy);

    if (*(*c).editor).bHideSelection != 0
        || ((*(*c).editor).bHaveFocus == 0 && ((*(*c).editor).props & TXTBIT_HIDESELECTION) != 0)
    {
        selected = (FALSE as i32);
    }
    if (*(*c).editor).bEmulateVersion10() != 0 {
        old_style_selected = selected;
        selected = (FALSE as i32);
    }

    if selected != 0 {
        back_color = ITextHost_TxGetSysColor!((*(*c).editor).texthost, COLOR_HIGHLIGHT as ::core::ffi::c_int);
    }

    if actually_draw != 0 {
        let text_color: COLORREF = get_text_color(c, (*run).style, selected);
        let mut old_text: COLORREF;
        // C leaves old_back indeterminate when !selected, but it is only read under `if selected`.
        let mut old_back: COLORREF = 0;
        let y_offset: ::core::ffi::c_int = calc_y_offset(c, (*run).style);
        static space: [WCHAR; 1] = [0x0020u16];

        select_style(c, (*run).style);
        old_text = SetTextColor(hdc, text_color);
        if selected != 0 {
            old_back = SetBkColor(hdc, back_color);
        }

        ExtTextOutW(
            hdc,
            x,
            y - y_offset,
            (if selected != 0 {
                ETO_OPAQUE
            } else {
                0
            }) as UINT,
            core::ptr::addr_of_mut!(rect),
            core::ptr::addr_of!(space) as LPCWSTR,
            1 as UINT,
            core::ptr::addr_of_mut!((*run).nWidth),
        );

        if selected != 0 {
            SetBkColor(hdc, old_back);
        }
        SetTextColor(hdc, old_text);

        draw_underline(c, run, x, y - y_offset, text_color);
    } else if selected != 0 {
        let brush: HBRUSH = CreateSolidBrush(back_color);
        FillRect(hdc, core::ptr::addr_of_mut!(rect), brush);
        DeleteObject((brush).cast());
    }

    if old_style_selected != 0 {
        PatBlt(hdc, x, ymin, (*run).nWidth, cy, DSTINVERT);
    }
}

unsafe extern "C" fn get_selection_rect(
    c: *mut ME_Context,
    run: *mut ME_Run,
    mut from: ::core::ffi::c_int,
    mut to: ::core::ffi::c_int,
    cy: ::core::ffi::c_int,
    r: *mut RECT,
) {
    from = max!(0, from);
    to = min!((*run).len, to);
    (*r).left = ME_PointFromCharContext(c, run, from, (TRUE) as BOOL) as LONG;
    (*r).top = 0 as LONG;
    (*r).right = ME_PointFromCharContext(c, run, to, (TRUE) as BOOL) as LONG;
    (*r).bottom = cy as LONG;
    return;
}

unsafe extern "C" fn draw_text(
    c: *mut ME_Context,
    run: *mut ME_Run,
    x: ::core::ffi::c_int,
    y: ::core::ffi::c_int,
    selected: BOOL,
    sel_rect: *mut RECT,
) {
    let text_color: COLORREF = get_text_color(c, (*run).style, selected);
    let back_color: COLORREF = get_back_color(c, (*run).style, selected);
    let mut old_text: COLORREF = 0;
    let mut old_back: COLORREF = 0;
    let mut text: *const WCHAR = get_text(run, 0);
    let mut masked: *mut ME_String = ::core::ptr::null_mut::<ME_String>();
    let paint_bg: BOOL = (selected != 0
        || (((*(*run).style).fmt.dwMask & (CFM_BACKCOLOR as DWORD)) != 0
            && ((CFE_AUTOBACKCOLOR as DWORD) & (*(*run).style).fmt.dwEffects) == 0))
        as ::core::ffi::c_int;

    if (*(*c).editor).password_char != 0 {
        masked = ME_MakeStringR((*(*c).editor).password_char, (*run).len);
        text = (*masked).szData;
    }

    old_text = SetTextColor((*c).hDC, text_color);
    if paint_bg != 0 {
        old_back = SetBkColor((*c).hDC, back_color);
    }

    if ((*(*run).para).nFlags & (MEPF_COMPLEX as ::core::ffi::c_int)) != 0 {
        ScriptTextOut(
            (*c).hDC,
            ::core::ptr::addr_of_mut!((*(*run).style).script_cache),
            x,
            y,
            (if paint_bg != 0 {
                ETO_OPAQUE
            } else {
                0
            }) as UINT,
            sel_rect,
            ::core::ptr::addr_of_mut!((*run).script_analysis),
            ::core::ptr::null::<WCHAR>(),
            0,
            (*run).glyphs,
            (*run).num_glyphs,
            (*run).advances,
            ::core::ptr::null::<::core::ffi::c_int>(),
            (*run).offsets,
        );
    } else {
        ExtTextOutW(
            (*c).hDC,
            x,
            y,
            (if paint_bg != 0 {
                ETO_OPAQUE
            } else {
                0
            }) as UINT,
            sel_rect,
            text as LPCWSTR,
            (*run).len as UINT,
            ::core::ptr::null::<INT>(),
        );
    }

    if paint_bg != 0 {
        SetBkColor((*c).hDC, old_back);
    }
    SetTextColor((*c).hDC, old_text);

    draw_underline(c, run, x, y, text_color);

    ME_DestroyString(masked);
    return;
}

unsafe extern "C" fn draw_text_with_style(
    c: *mut ME_Context,
    run: *mut ME_Run,
    x: core::ffi::c_int,
    y: core::ffi::c_int,
    nSelFrom: core::ffi::c_int,
    nSelTo: core::ffi::c_int,
    ymin: core::ffi::c_int,
    cy: core::ffi::c_int,
) {
    let hDC: HDC = (*c).hDC;
    let mut yOffset: core::ffi::c_int = 0;
    let mut selected: BOOL = (nSelFrom < (*run).len
        && nSelTo >= 0
        && nSelFrom < nSelTo
        && (*(*c).editor).bHideSelection == 0
        && ((*(*c).editor).bHaveFocus != 0
            || ((*(*c).editor).props & (TXTBIT_HIDESELECTION as DWORD)) == 0))
        as BOOL;
    let mut old_style_selected: BOOL = (FALSE as i32);
    let mut sel_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut clip: HRGN = core::ptr::null_mut();
    let mut sel_rgn: HRGN = core::ptr::null_mut();

    yOffset = calc_y_offset(c, (*run).style);

    if selected != 0 {
        get_selection_rect(c, run, nSelFrom, nSelTo, cy, core::ptr::addr_of_mut!(sel_rect));
        OffsetRect(core::ptr::addr_of_mut!(sel_rect), x, ymin);

        if (*(*c).editor).bEmulateVersion10() != 0 {
            old_style_selected = (TRUE as i32);
            selected = (FALSE as i32);
        } else {
            sel_rgn = CreateRectRgnIndirect(core::ptr::addr_of_mut!(sel_rect));
            clip = CreateRectRgn(
                0,
                0,
                0,
                0,
            );
            if GetClipRgn(hDC, clip) != 1 {
                DeleteObject(clip as HGDIOBJ);
                clip = core::ptr::null_mut();
            }
        }
    }

    select_style(c, (*run).style);

    if !sel_rgn.is_null() {
        ExtSelectClipRgn(hDC, sel_rgn, (RGN_DIFF as i32));
    }

    if ((*(*run).style).fmt.dwEffects & (CFE_AUTOBACKCOLOR as DWORD)) == 0
        && ((*(*run).style).fmt.dwMask & (CFM_BACKCOLOR as DWORD)) != 0
    {
        let mut tmp_rect: RECT = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        get_selection_rect(
            c,
            run,
            0,
            (*run).len,
            cy,
            core::ptr::addr_of_mut!(tmp_rect),
        );
        OffsetRect(core::ptr::addr_of_mut!(tmp_rect), x, ymin);
        draw_text(
            c,
            run,
            x,
            y - yOffset,
            (FALSE) as BOOL,
            core::ptr::addr_of_mut!(tmp_rect),
        );
    } else {
        draw_text(
            c,
            run,
            x,
            y - yOffset,
            (FALSE) as BOOL,
            core::ptr::null_mut(),
        );
    }

    if !sel_rgn.is_null() {
        ExtSelectClipRgn(hDC, clip, (RGN_COPY as i32));
        ExtSelectClipRgn(hDC, sel_rgn, (RGN_AND as i32));
        draw_text(
            c,
            run,
            x,
            y - yOffset,
            (TRUE) as BOOL,
            core::ptr::addr_of_mut!(sel_rect),
        );
        ExtSelectClipRgn(hDC, clip, (RGN_COPY as i32));
        if !clip.is_null() {
            DeleteObject(clip as HGDIOBJ);
        }
        DeleteObject(sel_rgn as HGDIOBJ);
    }

    if old_style_selected != 0 {
        PatBlt(
            hDC,
            sel_rect.left,
            ymin,
            sel_rect.right - sel_rect.left,
            cy,
            DSTINVERT as DWORD,
        );
    }
}

unsafe extern "C" fn ME_DebugWrite(hDC: HDC, pt: *const POINT, szText: LPCWSTR) {
    let align: i32 = SetTextAlign(hDC, TA_LEFT | TA_TOP) as i32;
    let hFont: HGDIOBJ = SelectObject(hDC, GetStockObject((DEFAULT_GUI_FONT as i32)));
    let color: COLORREF = SetTextColor(hDC, RGB!(128, 128, 128));
    TextOutW(hDC, (*pt).x as i32, (*pt).y as i32, szText, lstrlenW(szText));
    SelectObject(hDC, hFont);
    SetTextAlign(hDC, align as u32);
    SetTextColor(hDC, color);
}

unsafe extern "C" fn draw_run(
    mut c: *mut ME_Context,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut cursor: *mut ME_Cursor,
) {
    let mut row: *mut ME_Row = ::core::ptr::null_mut::<ME_Row>();
    let mut run: *mut ME_Run = (*cursor).run;
    let mut runofs: ::core::ffi::c_int = run_char_ofs(run, (*cursor).nOffset);
    let mut nSelFrom: LONG = 0;
    let mut nSelTo: LONG = 0;
    if ((*run).nFlags & (MERF_HIDDEN as i32)) != 0 {
        return;
    }
    row = row_from_cursor(cursor);
    ME_GetSelectionOfs(
        (*c).editor,
        core::ptr::addr_of_mut!(nSelFrom),
        core::ptr::addr_of_mut!(nSelTo),
    );
    if ((*run).nFlags & (MERF_ENDPARA as i32)) != 0 {
        if (runofs as LONG) >= nSelFrom && (runofs as LONG) < nSelTo {
            draw_space(
                c,
                run,
                x,
                y,
                (TRUE) as BOOL,
                (FALSE) as BOOL,
                ((*c).pt.y + (*(*run).para).pt.y + (*row).pt.y) as ::core::ffi::c_int,
                (*row).nHeight,
            );
        }
        return;
    }
    if ((*run).nFlags & (MERF_TAB as ::core::ffi::c_int | MERF_ENDCELL as ::core::ffi::c_int)) != 0 {
        let mut selected: BOOL = ((runofs as LONG) >= nSelFrom
            && (runofs as LONG) < nSelTo) as ::core::ffi::c_int;
        draw_space(
            c,
            run,
            x,
            y,
            selected,
            (TRUE) as BOOL,
            ((*c).pt.y + (*(*run).para).pt.y + (*row).pt.y) as ::core::ffi::c_int,
            (*row).nHeight,
        );
        return;
    }
    if ((*run).nFlags & (MERF_GRAPHICS as i32)) != 0 {
        draw_ole(
            c,
            x,
            y,
            run,
            ((runofs as LONG) >= nSelFrom && (runofs as LONG) < nSelTo) as ::core::ffi::c_int,
        );
    } else {
        draw_text_with_style(
            c,
            run,
            x,
            y,
            (nSelFrom - (runofs as LONG)) as ::core::ffi::c_int,
            (nSelTo - (runofs as LONG)) as ::core::ffi::c_int,
            ((*c).pt.y + (*(*run).para).pt.y + (*row).pt.y) as ::core::ffi::c_int,
            (*row).nHeight,
        );
    }
}

unsafe extern "C" fn ME_GetBorderPenWidth(c: *const ME_Context, idx: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut width: ::core::ffi::c_int = border_details[idx as usize].width() as ::core::ffi::c_int;
    if (*c).dpi.cx != 96 {
        width = MulDiv(
            width,
            (*c).dpi.cx as ::core::ffi::c_int,
            96,
        );
    }
    if (*(*c).editor).nZoomNumerator != 0 {
        width = MulDiv(
            width,
            (*(*c).editor).nZoomNumerator,
            (*(*c).editor).nZoomDenominator,
        );
    }
    return width;
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetParaBorderWidth(
    c: *const ME_Context,
    flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let idx: ::core::ffi::c_int = (flags >> 8) & 0xF;
    let mut width: ::core::ffi::c_int;

    if (idx as usize) >= ARRAY_SIZE!(border_details) as usize {
        return 0;
    }
    width = ME_GetBorderPenWidth(c, idx);
    if border_details[idx as usize].dble() != 0 {
        width = width * 2 + 1;
    }
    return width;
}

unsafe extern "C" fn ME_DrawParaDecoration(
    c: *mut ME_Context,
    para: *mut ME_Paragraph,
    y: ::core::ffi::c_int,
    bounds: *mut RECT,
) {
    #[allow(non_snake_case)]
    unsafe fn DD(
        wBorders: ::core::ffi::c_int,
        x: ::core::ffi::c_int,
        pen_width: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int {
        if wBorders & x != 0 {
            pen_width + 1
        } else {
            0
        }
    }

    let mut idx: ::core::ffi::c_int;
    let mut border_width: ::core::ffi::c_int;
    let mut top_border: ::core::ffi::c_int;
    let mut bottom_border: ::core::ffi::c_int;
    let mut rc: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hasParaBorder: BOOL;

    SetRectEmpty(bounds);
    if (*para).fmt.dwMask & ((PFM_BORDER | PFM_SPACEBEFORE | PFM_SPACEAFTER) as DWORD) == 0 {
        return;
    }

    bottom_border = 0 as ::core::ffi::c_int;
    top_border = bottom_border;
    border_width = top_border;
    idx = ((*para).fmt.wBorders as ::core::ffi::c_int >> 8)
        & 0xF;
    hasParaBorder = (!(((*(*c).editor).bEmulateVersion10() as ::core::ffi::c_int != 0)
        && ((*para).fmt.dwMask & (PFM_TABLE as DWORD) != 0)
        && (((*para).fmt.wEffects as ::core::ffi::c_int & (PFE_TABLE as i32)) != 0))
        && ((*para).fmt.dwMask & (PFM_BORDER as DWORD) != 0)
        && idx != 0
        && (((*para).fmt.wBorders as ::core::ffi::c_int & 0xF) != 0))
        as ::core::ffi::c_int as BOOL;
    if hasParaBorder != 0 {
        /* FIXME: wBorders is not stored as MSDN says in v1.0 - 4.1 of richedit
         * controls. It actually stores the paragraph or row border style. Although
         * the value isn't used for drawing, it is used for streaming out rich text.
         *
         * wBorders stores the border style for each side (top, left, bottom, right)
         * using nibble (4 bits) to store each border style.  The rich text format
         * control words, and their associated value are the following:
         *   \brdrdash       0
         *   \brdrdashsm     1
         *   \brdrdb         2
         *   \brdrdot        3
         *   \brdrhair       4
         *   \brdrs          5
         *   \brdrth         6
         *   \brdrtriple     7
         *
         * The order of the sides stored actually differs from v1.0 to 3.0 and v4.1.
         * The mask corresponding to each side for the version are the following:
         *     mask       v1.0-3.0    v4.1
         *     0x000F     top         left
         *     0x00F0     left        top
         *     0x0F00     bottom      right
         *     0xF000     right       bottom
         */
        if (*para).fmt.wBorders as ::core::ffi::c_int & 0x00B0 != 0 {
            FIXME!(
                "Unsupported border flags %x\n",
                (*para).fmt.wBorders as ::core::ffi::c_int
            );
        }
        border_width = ME_GetParaBorderWidth(c, (*para).fmt.wBorders as ::core::ffi::c_int);
        if (*para).fmt.wBorders as ::core::ffi::c_int & 4 != 0 {
            top_border = border_width;
        }
        if (*para).fmt.wBorders as ::core::ffi::c_int & 8 != 0 {
            bottom_border = border_width;
        }
    }

    if (*para).fmt.dwMask & (PFM_SPACEBEFORE as DWORD) != 0 {
        (*bounds).top = ME_twips2pointsY(c, (*para).fmt.dySpaceBefore as ::core::ffi::c_int) as LONG;
        if editor_opaque((*c).editor) != 0 {
            rc.left = (*c).rcView.left;
            rc.right = (*c).rcView.right;
            rc.top = y as LONG;
            rc.bottom = y as LONG + (*bounds).top + top_border as LONG;
            PatBlt(
                (*c).hDC,
                rc.left as ::core::ffi::c_int,
                rc.top as ::core::ffi::c_int,
                (rc.right - rc.left) as ::core::ffi::c_int,
                (rc.bottom - rc.top) as ::core::ffi::c_int,
                PATCOPY as DWORD,
            );
        }
    }

    if (*para).fmt.dwMask & (PFM_SPACEAFTER as DWORD) != 0 {
        (*bounds).bottom = ME_twips2pointsY(c, (*para).fmt.dySpaceAfter as ::core::ffi::c_int) as LONG;
        if editor_opaque((*c).editor) != 0 {
            rc.left = (*c).rcView.left;
            rc.right = (*c).rcView.right;
            rc.bottom = (y + (*para).nHeight) as LONG;
            rc.top = rc.bottom - (*bounds).bottom - bottom_border as LONG;
            PatBlt(
                (*c).hDC,
                rc.left as ::core::ffi::c_int,
                rc.top as ::core::ffi::c_int,
                (rc.right - rc.left) as ::core::ffi::c_int,
                (rc.bottom - rc.top) as ::core::ffi::c_int,
                PATCOPY as DWORD,
            );
        }
    }

    /* Native richedit doesn't support paragraph borders in v1.0 - 4.1,
     * but might support it in later versions. */
    if hasParaBorder != 0 {
        let mut pen_width: ::core::ffi::c_int;
        let mut rightEdge: ::core::ffi::c_int;
        let mut pencr: COLORREF;
        let mut pen: HPEN = ::core::ptr::null_mut::<HPEN__>();
        let mut oldpen: HPEN = ::core::ptr::null_mut::<HPEN__>();
        let mut pt: POINT = POINT { x: 0, y: 0 };

        if (*para).fmt.wBorders as ::core::ffi::c_int & 64 != 0 {
            /* autocolor */
            pencr = ITextHost_TxGetSysColor!(
                (*(*c).editor).texthost,
                COLOR_WINDOWTEXT as ::core::ffi::c_int,
            );
        } else {
            pencr = pen_colors[(((*para).fmt.wBorders as ::core::ffi::c_int
                >> 12)
                & 0xF) as usize];
        }

        rightEdge = ((*c).pt.x
            + max!(
                (*(*c).editor).sizeWindow.cx,
                (*(*c).editor).nTotalWidth as LONG,
            )) as ::core::ffi::c_int;

        pen_width = ME_GetBorderPenWidth(c, idx);
        pen = CreatePen(
            border_details[idx as usize].pen_style() as ::core::ffi::c_int,
            pen_width,
            pencr,
        );
        oldpen = SelectObject((*c).hDC, pen as HGDIOBJ) as HPEN;
        MoveToEx(
            (*c).hDC,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            core::ptr::addr_of_mut!(pt),
        );

        /* before & after spaces are not included in border */

        /* helper to draw the double lines in case of corner */

        if (*para).fmt.wBorders as ::core::ffi::c_int & 1 != 0 {
            MoveToEx(
                (*c).hDC,
                (*c).pt.x as ::core::ffi::c_int,
                (y as LONG + (*bounds).top) as ::core::ffi::c_int,
                ::core::ptr::null_mut::<POINT>(),
            );
            LineTo(
                (*c).hDC,
                (*c).pt.x as ::core::ffi::c_int,
                ((y + (*para).nHeight) as LONG - (*bounds).bottom) as ::core::ffi::c_int,
            );
            if border_details[idx as usize].dble() != 0 {
                rc.left = (*c).pt.x + 1 as LONG;
                rc.right = rc.left + border_width as LONG;
                rc.top = y as LONG + (*bounds).top;
                rc.bottom = (y + (*para).nHeight) as LONG - (*bounds).bottom;
                PatBlt(
                    (*c).hDC,
                    rc.left as ::core::ffi::c_int,
                    rc.top as ::core::ffi::c_int,
                    (rc.right - rc.left) as ::core::ffi::c_int,
                    (rc.bottom - rc.top) as ::core::ffi::c_int,
                    PATCOPY as DWORD,
                );
                MoveToEx(
                    (*c).hDC,
                    ((*c).pt.x + pen_width as LONG + 1 as LONG) as ::core::ffi::c_int,
                    (y as LONG
                        + (*bounds).top
                        + DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            4,
                            pen_width,
                        ) as LONG) as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<POINT>(),
                );
                LineTo(
                    (*c).hDC,
                    ((*c).pt.x + pen_width as LONG + 1 as LONG) as ::core::ffi::c_int,
                    ((y + (*para).nHeight) as LONG
                        - (*bounds).bottom
                        - DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            8,
                            pen_width,
                        ) as LONG) as ::core::ffi::c_int,
                );
            }
            (*bounds).left += border_width as LONG;
        }
        if (*para).fmt.wBorders as ::core::ffi::c_int & 2 != 0 {
            MoveToEx(
                (*c).hDC,
                rightEdge - 1 as ::core::ffi::c_int,
                (y as LONG + (*bounds).top) as ::core::ffi::c_int,
                ::core::ptr::null_mut::<POINT>(),
            );
            LineTo(
                (*c).hDC,
                rightEdge - 1 as ::core::ffi::c_int,
                ((y + (*para).nHeight) as LONG - (*bounds).bottom) as ::core::ffi::c_int,
            );
            if border_details[idx as usize].dble() != 0 {
                rc.left = (rightEdge - pen_width - 1 as ::core::ffi::c_int) as LONG;
                rc.right = rc.left + pen_width as LONG;
                rc.top = y as LONG + (*bounds).top;
                rc.bottom = (y + (*para).nHeight) as LONG - (*bounds).bottom;
                PatBlt(
                    (*c).hDC,
                    rc.left as ::core::ffi::c_int,
                    rc.top as ::core::ffi::c_int,
                    (rc.right - rc.left) as ::core::ffi::c_int,
                    (rc.bottom - rc.top) as ::core::ffi::c_int,
                    PATCOPY as DWORD,
                );
                MoveToEx(
                    (*c).hDC,
                    rightEdge
                        - 1 as ::core::ffi::c_int
                        - pen_width
                        - 1 as ::core::ffi::c_int,
                    (y as LONG
                        + (*bounds).top
                        + DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            4,
                            pen_width,
                        ) as LONG) as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<POINT>(),
                );
                LineTo(
                    (*c).hDC,
                    rightEdge
                        - 1 as ::core::ffi::c_int
                        - pen_width
                        - 1 as ::core::ffi::c_int,
                    ((y + (*para).nHeight) as LONG
                        - (*bounds).bottom
                        - DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            8,
                            pen_width,
                        ) as LONG) as ::core::ffi::c_int,
                );
            }
            (*bounds).right += border_width as LONG;
        }
        if (*para).fmt.wBorders as ::core::ffi::c_int & 4 != 0 {
            MoveToEx(
                (*c).hDC,
                (*c).pt.x as ::core::ffi::c_int,
                (y as LONG + (*bounds).top) as ::core::ffi::c_int,
                ::core::ptr::null_mut::<POINT>(),
            );
            LineTo(
                (*c).hDC,
                rightEdge,
                (y as LONG + (*bounds).top) as ::core::ffi::c_int,
            );
            if border_details[idx as usize].dble() != 0 {
                MoveToEx(
                    (*c).hDC,
                    ((*c).pt.x
                        + DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            1,
                            pen_width,
                        ) as LONG) as ::core::ffi::c_int,
                    (y as LONG
                        + (*bounds).top
                        + pen_width as LONG
                        + 1 as LONG) as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<POINT>(),
                );
                LineTo(
                    (*c).hDC,
                    rightEdge
                        - DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            2,
                            pen_width,
                        ),
                    (y as LONG
                        + (*bounds).top
                        + pen_width as LONG
                        + 1 as LONG) as ::core::ffi::c_int,
                );
            }
            (*bounds).top += border_width as LONG;
        }
        if (*para).fmt.wBorders as ::core::ffi::c_int & 8 != 0 {
            MoveToEx(
                (*c).hDC,
                (*c).pt.x as ::core::ffi::c_int,
                ((y + (*para).nHeight) as LONG
                    - (*bounds).bottom
                    - 1 as LONG) as ::core::ffi::c_int,
                ::core::ptr::null_mut::<POINT>(),
            );
            LineTo(
                (*c).hDC,
                rightEdge,
                ((y + (*para).nHeight) as LONG
                    - (*bounds).bottom
                    - 1 as LONG) as ::core::ffi::c_int,
            );
            if border_details[idx as usize].dble() != 0 {
                MoveToEx(
                    (*c).hDC,
                    ((*c).pt.x
                        + DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            1,
                            pen_width,
                        ) as LONG) as ::core::ffi::c_int,
                    ((y + (*para).nHeight) as LONG
                        - (*bounds).bottom
                        - 1 as LONG
                        - pen_width as LONG
                        - 1 as LONG) as ::core::ffi::c_int,
                    ::core::ptr::null_mut::<POINT>(),
                );
                LineTo(
                    (*c).hDC,
                    rightEdge
                        - DD(
                            (*para).fmt.wBorders as ::core::ffi::c_int,
                            2,
                            pen_width,
                        ),
                    ((y + (*para).nHeight) as LONG
                        - (*bounds).bottom
                        - 1 as LONG
                        - pen_width as LONG
                        - 1 as LONG) as ::core::ffi::c_int,
                );
            }
            (*bounds).bottom += border_width as LONG;
        }

        MoveToEx(
            (*c).hDC,
            pt.x as ::core::ffi::c_int,
            pt.y as ::core::ffi::c_int,
            ::core::ptr::null_mut::<POINT>(),
        );
        SelectObject((*c).hDC, oldpen as HGDIOBJ);
        DeleteObject(pen as HGDIOBJ);
    }
}

unsafe extern "C" fn draw_table_borders(mut c: *mut ME_Context, mut para: *mut ME_Paragraph) {
    if (*(*c).editor).bEmulateVersion10() == 0 {
        if !para_cell(para).is_null() {
            let mut rc: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            let mut cell: *mut ME_Cell = para_cell(para);
            let mut after_row: *mut ME_Paragraph = core::ptr::null_mut();
            let mut pen: HPEN = core::ptr::null_mut();
            let mut oldPen: HPEN = core::ptr::null_mut();
            let mut logBrush: LOGBRUSH = LOGBRUSH { lbStyle: 0, lbColor: 0, lbHatch: 0 };
            let mut brush: HBRUSH = core::ptr::null_mut();
            let mut color: COLORREF = 0;
            let mut oldPt: POINT = POINT { x: 0, y: 0 };
            let mut width: i32 = 0;
            let mut atTop: BOOL = (para == cell_first_para(cell)) as BOOL;
            let mut atBottom: BOOL = (para == cell_end_para(cell)) as BOOL;
            let mut top: i32 = (*c).pt.y + (if atTop != 0 { (*cell).pt.y } else { (*para).pt.y });
            let mut bottom: i32 = if atBottom != 0 {
                (*c).pt.y + (*cell).pt.y + (*cell).nHeight
            } else {
                top + (*para).nHeight
                    + (if atTop != 0 { (*cell).yTextOffset } else { 0 })
            };
            rc.left = (*c).pt.x + (*cell).pt.x;
            rc.right = rc.left + (*cell).nWidth;
            if atTop != 0 {
                /* Erase gap before text if not all borders are the same height. */
                width = max!(ME_twips2pointsY(c, (*cell).border.top.width), 1);
                rc.top = top + width;
                width = (*cell).yTextOffset - width;
                rc.bottom = rc.top + width;
                if width != 0 && editor_opaque((*c).editor) != 0 {
                    PatBlt(
                        (*c).hDC,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        PATCOPY as DWORD,
                    );
                }
            }
            /* Draw cell borders.
             * The order borders are draw in is left, top, bottom, right in order
             * to be consistent with native richedit.  This is noticeable from the
             * overlap of borders of different colours. */
            if ((*para).nFlags & (MEPF_ROWEND as i32)) == 0 {
                rc.top = top;
                rc.bottom = bottom;
                if (*cell).border.left.width > 0 {
                    color = (*cell).border.left.colorRef;
                    width = max!(ME_twips2pointsX(c, (*cell).border.left.width), 1);
                } else {
                    color = RGB!(192, 192, 192);
                    width = 1;
                }
                logBrush.lbStyle = BS_SOLID;
                logBrush.lbColor = color;
                logBrush.lbHatch = 0;
                pen = ExtCreatePen(
                    (PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_FLAT | PS_JOIN_MITER) as DWORD,
                    width as DWORD,
                    core::ptr::addr_of_mut!(logBrush),
                    0 as DWORD,
                    core::ptr::null::<DWORD>(),
                );
                oldPen = SelectObject((*c).hDC, pen as HGDIOBJ) as HPEN;
                MoveToEx((*c).hDC, rc.left, rc.top, core::ptr::addr_of_mut!(oldPt));
                LineTo((*c).hDC, rc.left, rc.bottom);
                SelectObject((*c).hDC, oldPen as HGDIOBJ);
                DeleteObject(pen as HGDIOBJ);
                MoveToEx((*c).hDC, oldPt.x, oldPt.y, core::ptr::null_mut());
            }

            if atTop != 0 {
                if (*cell).border.top.width > 0 {
                    brush = CreateSolidBrush((*cell).border.top.colorRef);
                    width = max!(ME_twips2pointsY(c, (*cell).border.top.width), 1);
                } else {
                    brush = GetStockObject((LTGRAY_BRUSH as i32)) as HBRUSH;
                    width = 1;
                }
                rc.top = top;
                rc.bottom = rc.top + width;
                FillRect((*c).hDC, core::ptr::addr_of_mut!(rc), brush);
                if (*cell).border.top.width > 0 {
                    DeleteObject(brush as HGDIOBJ);
                }
            }

            /* Draw the bottom border if at the last paragraph in the cell, and when
             * in the last row of the table. */
            if atBottom != 0 {
                let mut oldLeft: i32 = rc.left;
                width = max!(ME_twips2pointsY(c, (*cell).border.bottom.width), 1);
                after_row = para_next(table_row_end(para));
                if ((*after_row).nFlags & (MEPF_ROWSTART as i32)) != 0 {
                    let mut next_end: *mut ME_Cell = core::ptr::null_mut();
                    next_end = table_row_end_cell(after_row);
                    assert!(!next_end.is_null() && cell_next(next_end).is_null());
                    rc.left = (*c).pt.x + (*next_end).pt.x;
                }
                if rc.left < rc.right {
                    if (*cell).border.bottom.width > 0 {
                        brush = CreateSolidBrush((*cell).border.bottom.colorRef);
                    } else {
                        brush = GetStockObject((LTGRAY_BRUSH as i32)) as HBRUSH;
                    }
                    rc.bottom = bottom;
                    rc.top = rc.bottom - width;
                    FillRect((*c).hDC, core::ptr::addr_of_mut!(rc), brush);
                    if (*cell).border.bottom.width > 0 {
                        DeleteObject(brush as HGDIOBJ);
                    }
                }
                rc.left = oldLeft;
            }

            /* Right border only drawn if at the end of the table row. */
            if cell_next(cell_next(cell)).is_null()
                && ((*para).nFlags & (MEPF_ROWSTART as i32)) == 0
            {
                rc.top = top;
                rc.bottom = bottom;
                if (*cell).border.right.width > 0 {
                    color = (*cell).border.right.colorRef;
                    width = max!(ME_twips2pointsX(c, (*cell).border.right.width), 1);
                } else {
                    color = RGB!(192, 192, 192);
                    width = 1;
                }
                logBrush.lbStyle = BS_SOLID;
                logBrush.lbColor = color;
                logBrush.lbHatch = 0;
                pen = ExtCreatePen(
                    (PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_FLAT | PS_JOIN_MITER) as DWORD,
                    width as DWORD,
                    core::ptr::addr_of_mut!(logBrush),
                    0 as DWORD,
                    core::ptr::null::<DWORD>(),
                );
                oldPen = SelectObject((*c).hDC, pen as HGDIOBJ) as HPEN;
                MoveToEx(
                    (*c).hDC,
                    rc.right - 1,
                    rc.top,
                    core::ptr::addr_of_mut!(oldPt),
                );
                LineTo((*c).hDC, rc.right - 1, rc.bottom);
                SelectObject((*c).hDC, oldPen as HGDIOBJ);
                DeleteObject(pen as HGDIOBJ);
                MoveToEx((*c).hDC, oldPt.x, oldPt.y, core::ptr::null_mut());
            }
        }
    } else {
        /* v1.0 - 3.0 */
        /* Draw simple table border */
        if para_in_table(para) != 0 {
            let mut pen: HPEN = core::ptr::null_mut();
            let mut oldpen: HPEN = core::ptr::null_mut();
            let mut i: i32 = 0;
            let mut firstX: i32 = 0;
            let mut startX: i32 = 0;
            let mut endX: i32 = 0;
            let mut rowY: i32 = 0;
            let mut rowBottom: i32 = 0;
            let mut nHeight: i32 = 0;
            let mut oldPt: POINT = POINT { x: 0, y: 0 };

            pen = CreatePen((PS_SOLID as i32), 0, (*para).border.top.colorRef);
            oldpen = SelectObject((*c).hDC, pen as HGDIOBJ) as HPEN;

            /* Find the start relative to the text */
            // paint.c:871 reads para_first_run(para)->pt.x unchecked: a paragraph always holds at
            // least its end-of-paragraph run, so NULL means a corrupt run list (para_first_run has
            // already ERR'd). The C faults on the NULL read; this stops with that reason instead of
            // leaving the optimizer a bare trap to place.
            let first = para_first_run(para);
            if first.is_null() {
                panic!("editor_draw: paragraph has no run");
            }
            firstX = (*c).pt.x + (*first).pt.x;
            /* Go back by the horizontal gap, which is stored in dxOffset */
            firstX -= ME_twips2pointsX(c, (*para).fmt.dxOffset);
            /* The left edge, stored in dxStartIndent affected just the first edge */
            startX = firstX - ME_twips2pointsX(c, (*para).fmt.dxStartIndent);
            rowY = (*c).pt.y + (*para).pt.y;
            if ((*para).fmt.dwMask & PFM_SPACEBEFORE) != 0 {
                rowY += ME_twips2pointsY(c, (*para).fmt.dySpaceBefore);
            }
            nHeight = (*para_first_row(para)).nHeight;
            rowBottom = rowY + nHeight;

            /* Draw horizontal lines */
            MoveToEx((*c).hDC, firstX, rowY, core::ptr::addr_of_mut!(oldPt));
            i = (*para).fmt.cTabCount as i32 - 1;
            endX = startX
                + ME_twips2pointsX(c, (*para).fmt.rgxTabs[i as usize] & 0x00ffffff)
                + 1;
            LineTo((*c).hDC, endX, rowY);
            /* The bottom of the row only needs to be drawn if the next row is
             * not a table. */
            if !(para_next(para) != core::ptr::null_mut()
                && para_in_table(para_next(para)) != 0
                && (*para).nRows == 1)
            {
                /* Decrement rowBottom to draw the bottom line within the row, and
                 * to not draw over this line when drawing the vertical lines. */
                rowBottom -= 1;
                MoveToEx((*c).hDC, firstX, rowBottom, core::ptr::null_mut());
                LineTo((*c).hDC, endX, rowBottom);
            }

            /* Draw vertical lines */
            MoveToEx((*c).hDC, firstX, rowY, core::ptr::null_mut());
            LineTo((*c).hDC, firstX, rowBottom);
            i = 0;
            while i < (*para).fmt.cTabCount as i32 {
                let mut rightBoundary: i32 = (*para).fmt.rgxTabs[i as usize] & 0x00ffffff;
                endX = startX + ME_twips2pointsX(c, rightBoundary);
                MoveToEx((*c).hDC, endX, rowY, core::ptr::null_mut());
                LineTo((*c).hDC, endX, rowBottom);
                i += 1;
            }

            MoveToEx((*c).hDC, oldPt.x, oldPt.y, core::ptr::null_mut());
            SelectObject((*c).hDC, oldpen as HGDIOBJ);
            DeleteObject(pen as HGDIOBJ);
        }
    }
}

unsafe extern "C" fn draw_para_number(c: *mut ME_Context, para: *mut ME_Paragraph) {
    let mut x: core::ffi::c_int = 0;
    let mut y: core::ffi::c_int = 0;
    let mut old_text: COLORREF = 0;
    if (*para).fmt.wNumbering != 0 {
        select_style(c, (*para).para_num.style);
        old_text = SetTextColor(
            (*c).hDC,
            get_text_color(c, (*para).para_num.style, (FALSE) as BOOL),
        );

        x = ((*c).pt.x + (*para).para_num.pt.x) as core::ffi::c_int;
        y = ((*c).pt.y + (*para).pt.y + (*para).para_num.pt.y) as core::ffi::c_int;

        ExtTextOutW(
            (*c).hDC,
            x,
            y,
            0,
            core::ptr::null::<RECT>(),
            (*(*para).para_num.text).szData as LPCWSTR,
            (*(*para).para_num.text).nLen as UINT,
            core::ptr::null::<INT>(),
        );

        SetTextColor((*c).hDC, old_text);
    }
}

unsafe extern "C" fn draw_paragraph(mut c: *mut ME_Context, mut para: *mut ME_Paragraph) {
    let mut align: core::ffi::c_int = SetTextAlign((*c).hDC, TA_BASELINE) as core::ffi::c_int;
    let mut p: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();
    let mut cell: *mut ME_Cell = core::ptr::null_mut::<ME_Cell>();
    let mut run: *mut ME_Run = core::ptr::null_mut::<ME_Run>();
    let mut rc: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut bounds: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let mut y: core::ffi::c_int = 0;
    let mut height: core::ffi::c_int = 0;
    let mut baseline: core::ffi::c_int = 0;
    let mut no: core::ffi::c_int = 0;
    let mut visible: BOOL = (FALSE as i32);

    rc.left = (*c).pt.x;
    rc.right = (*c).rcView.right;

    y = (*c).pt.y + (*para).pt.y;
    cell = para_cell(para);
    if !cell.is_null() {
        rc.left = (*c).pt.x + (*cell).pt.x;
        rc.right = rc.left + (*cell).nWidth as LONG;
    }
    if ((*para).nFlags & (MEPF_ROWSTART as i32)) != 0 {
        cell = table_row_first_cell(para);
        rc.right = (*c).pt.x + (*cell).pt.x;
    } else if ((*para).nFlags & (MEPF_ROWEND as i32)) != 0 {
        cell = table_row_end_cell(para);
        rc.left = (*c).pt.x + (*cell).pt.x + (*cell).nWidth as LONG;
    }
    ME_DrawParaDecoration(c, para, y, core::ptr::addr_of_mut!(bounds));
    y = (y as LONG + bounds.top) as core::ffi::c_int;
    if bounds.left != 0 || bounds.right != 0 {
        rc.left = if rc.left > (*c).pt.x + bounds.left {
            rc.left
        } else {
            (*c).pt.x + bounds.left
        };
        rc.right = if rc.right
            < (*c).pt.x - bounds.right
                + (if (*(*c).editor).sizeWindow.cx > (*(*c).editor).nTotalWidth as LONG {
                    (*(*c).editor).sizeWindow.cx
                } else {
                    (*(*c).editor).nTotalWidth as LONG
                })
        {
            rc.right
        } else {
            (*c).pt.x - bounds.right
                + (if (*(*c).editor).sizeWindow.cx > (*(*c).editor).nTotalWidth as LONG {
                    (*(*c).editor).sizeWindow.cx
                } else {
                    (*(*c).editor).nTotalWidth as LONG
                })
        };
    }

    p = (*para_get_di(para)).next as *mut ME_DisplayItem;
    while p != para_get_di(para_next(para)) {
        match (*p).type_ as core::ffi::c_uint {
            2 => {
                assert!(((FALSE) != 0));
            }
            5 => {
                y += height;
                rc.top = y as LONG;
                if ((*para).nFlags & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int)) != 0 {
                    rc.bottom = (y + (*para).nHeight) as LONG;
                } else {
                    rc.bottom = (y + (*p).member.row.nHeight) as LONG;
                }
                visible = RectVisible((*c).hDC, core::ptr::addr_of_mut!(rc) as LPCRECT);
                if editor_opaque((*c).editor) != 0 && visible != 0 {
                    PatBlt(
                        (*c).hDC,
                        rc.left,
                        rc.top,
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        PATCOPY,
                    );
                }
                if bounds.right != 0 {
                    /* If scrolled to the right past the end of the text, then
                     * there may be space to the right of the paragraph border. */
                    let mut after_bdr: RECT = rc;
                    after_bdr.left = rc.right + bounds.right;
                    after_bdr.right = (*c).rcView.right;
                    if editor_opaque((*c).editor) != 0
                        && RectVisible((*c).hDC, core::ptr::addr_of_mut!(after_bdr) as LPCRECT) != 0
                    {
                        PatBlt(
                            (*c).hDC,
                            after_bdr.left,
                            after_bdr.top,
                            after_bdr.right - after_bdr.left,
                            after_bdr.bottom - after_bdr.top,
                            PATCOPY,
                        );
                    }
                }
                if me_debug != 0 {
                    let mut buf: [WCHAR; 128] = [0; 128];
                    let mut pt: POINT = (*c).pt;
                    wsprintfW(core::ptr::addr_of_mut!(buf) as LPWSTR, RUSTCONV_WSTR_20D1A3149E35.as_ptr(), no);
                    pt.y = (12 + y) as LONG;
                    ME_DebugWrite((*c).hDC, core::ptr::addr_of_mut!(pt), core::ptr::addr_of_mut!(buf) as LPCWSTR);
                }

                height = (*p).member.row.nHeight;
                baseline = (*p).member.row.nBaseline;
            }
            4 => {
                assert!((((!para.is_null()) as core::ffi::c_int) != 0));
                run = core::ptr::addr_of_mut!((*p).member.run);
                if visible != 0 && me_debug != 0 {
                    let mut rc: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    rc.left = (*c).pt.x + (*run).pt.x;
                    rc.right = rc.left + (*run).nWidth as LONG;
                    rc.top = (*c).pt.y + (*para).pt.y + (*run).pt.y;
                    rc.bottom = rc.top + height as LONG;

                    FrameRect(
                        (*c).hDC,
                        core::ptr::addr_of_mut!(rc) as LPCRECT,
                        GetSysColorBrush((COLOR_GRAYTEXT as i32)),
                    );
                }
                if visible != 0 {
                    let mut cursor: ME_Cursor = ME_Cursor {
                        para: core::ptr::null_mut::<ME_Paragraph>(),
                        run: core::ptr::null_mut::<ME_Run>(),
                        nOffset: 0,
                    };

                    cursor.run = run;
                    cursor.para = para;
                    cursor.nOffset = 0;
                    draw_run(
                        c,
                        (*c).pt.x + (*run).pt.x,
                        (*c).pt.y + (*para).pt.y + (*run).pt.y + baseline as LONG as core::ffi::c_int,
                        core::ptr::addr_of_mut!(cursor),
                    );
                }
                if me_debug != 0 {
                    let mut buf: [WCHAR; 2560] = [0; 2560];
                    let mut pt: POINT = POINT { x: 0, y: 0 };
                    pt.x = (*c).pt.x + (*run).pt.x;
                    pt.y = (*c).pt.y + (*para).pt.y + (*run).pt.y;
                    wsprintfW(
                        core::ptr::addr_of_mut!(buf) as LPWSTR,
                        RUSTCONV_WSTR_87BCD6296A16.as_ptr(),
                        no,
                        (*p).member.run.nFlags,
                        get_text(core::ptr::addr_of_mut!((*p).member.run), 0),
                    );
                    ME_DebugWrite((*c).hDC, core::ptr::addr_of_mut!(pt), core::ptr::addr_of_mut!(buf) as LPCWSTR);
                }
            }
            _ => {}
        }
        no += 1;
        p = (*p).next as *mut ME_DisplayItem;
    }

    if editor_opaque((*c).editor) != 0 && !para_cell(para).is_null() {
        /* Clear any space at the bottom of the cell after the text. */
        rc.top = (*c).pt.y + (*para).pt.y + (*para).nHeight as LONG;
        rc.bottom = (*c).pt.y + (*cell).pt.y + (*cell).nHeight as LONG;
        PatBlt(
            (*c).hDC,
            rc.left,
            rc.top,
            rc.right - rc.left,
            rc.bottom - rc.top,
            PATCOPY,
        );
    }

    draw_table_borders(c, para);
    draw_para_number(c, para);

    SetTextAlign((*c).hDC, align as UINT);
}

unsafe extern "C" fn enable_show_scrollbar(editor: *mut ME_TextEditor, bar: INT, enable: BOOL) {
    if enable != 0 || (*editor).scrollbars & ES_DISABLENOSCROLL as DWORD != 0 {
        ITextHost_TxEnableScrollBar!(
            (*editor).texthost,
            bar,
            if enable != 0 { 0 as INT } else { ESB_DISABLE_BOTH as INT },
        );
    }
    if (*editor).scrollbars & ES_DISABLENOSCROLL as DWORD == 0 {
        ITextHost_TxShowScrollBar!((*editor).texthost, bar, enable);
    }
}

unsafe extern "C" fn set_scroll_range_pos(
    mut editor: *mut ME_TextEditor,
    mut bar: INT,
    mut info: *mut SCROLLINFO,
    mut set_range: BOOL,
    mut notify: BOOL,
) {
    let mut max_pos: LONG = (*info).nMax as LONG;
    let mut pos: LONG = (*info).nPos as LONG;

    /* Scale the scrollbar info to 16-bit values. */
    if max_pos > 0xffff {
        pos = MulDiv(
            pos as INT,
            0xffff as INT,
            max_pos as INT,
        ) as LONG;
        max_pos = 0xffff as LONG;
    }
    if set_range != 0 {
        ITextHost_TxSetScrollRange!(
            (*editor).texthost,
            bar,
            0 as INT,
            max_pos as INT,
            FALSE as BOOL,
        );
    }
    ITextHost_TxSetScrollPos!(
        (*editor).texthost,
        bar,
        pos as INT,
        TRUE as BOOL,
    );

    if notify != 0 && ((*editor).nEventMask & ENM_SCROLL as ::core::ffi::c_int) != 0 {
        ITextHost_TxNotify!(
            (*editor).texthost,
            (if bar == SB_VERT as INT {
                EN_VSCROLL
            } else {
                EN_HSCROLL
            }) as DWORD,
            core::ptr::null_mut::<core::ffi::c_void>(),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn scroll_abs(editor: *mut ME_TextEditor, mut x: ::core::ffi::c_int, mut y: ::core::ffi::c_int, notify: BOOL) {
    let mut scrollX: c_int = 0;
    let mut scrollY: c_int = 0;

    if (*editor).horz_si.nPos != x {
        x = min!(x, (*editor).horz_si.nMax);
        x = max!(x, (*editor).horz_si.nMin);
        scrollX = (*editor).horz_si.nPos - x;
        (*editor).horz_si.nPos = x;
        set_scroll_range_pos(editor, (SB_HORZ) as INT, core::ptr::addr_of_mut!((*editor).horz_si), (FALSE) as BOOL, notify);
    }

    if (*editor).vert_si.nPos != y {
        y = min!(y, (*editor).vert_si.nMax - ((*editor).vert_si.nPage as c_int));
        y = max!(y, (*editor).vert_si.nMin);
        scrollY = (*editor).vert_si.nPos - y;
        (*editor).vert_si.nPos = y;
        set_scroll_range_pos(editor, (SB_VERT) as INT, core::ptr::addr_of_mut!((*editor).vert_si), (FALSE) as BOOL, notify);
    }

    if abs(scrollX) as LONG > (*editor).sizeWindow.cx || abs(scrollY) as LONG > (*editor).sizeWindow.cy {
        ITextHost_TxInvalidateRect!((*editor).texthost, core::ptr::null(), TRUE);
    } else {
        ITextHost_TxScrollWindowEx!(
            (*editor).texthost,
            scrollX,
            scrollY,
            core::ptr::addr_of!((*editor).rcFormat),
            core::ptr::addr_of!((*editor).rcFormat),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            SW_INVALIDATE,
        );
    }
    ME_UpdateScrollBar(editor);
    ME_Repaint(editor);
}
#[no_mangle]
pub unsafe extern "C" fn scroll_h_abs(editor: *mut ME_TextEditor, x: ::core::ffi::c_int, notify: BOOL) {
    scroll_abs(editor, x, (*editor).vert_si.nPos, notify);
}
#[no_mangle]
pub unsafe extern "C" fn scroll_v_abs(editor: *mut ME_TextEditor, y: ::core::ffi::c_int, notify: BOOL) {
    scroll_abs(editor, (*editor).horz_si.nPos, y, notify);
}
#[no_mangle]
pub unsafe extern "C" fn ME_ScrollUp(editor: *mut ME_TextEditor, cy: ::core::ffi::c_int) {
    scroll_v_abs(editor, (*editor).vert_si.nPos - cy, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn ME_ScrollDown(editor: *mut ME_TextEditor, cy: ::core::ffi::c_int) {
    scroll_v_abs(editor, (*editor).vert_si.nPos + cy, (TRUE) as BOOL);
}

#[no_mangle]
pub unsafe extern "C" fn ME_ScrollLeft(editor: *mut ME_TextEditor, cx: ::core::ffi::c_int) {
    scroll_h_abs(editor, (*editor).horz_si.nPos - cx, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn ME_ScrollRight(editor: *mut ME_TextEditor, cx: ::core::ffi::c_int) {
    scroll_h_abs(editor, (*editor).horz_si.nPos + cx, (TRUE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn ME_UpdateScrollBar(editor: *mut ME_TextEditor) {
    /* Note that this is the only function that should ever call
     * SetScrollInfo with SIF_PAGE or SIF_RANGE. */
    let mut enable: BOOL = 0;

    if ME_WrapMarkedParagraphs(editor) != 0 {
        FIXME!("ME_UpdateScrollBar had to call ME_WrapMarkedParagraphs\n");
    }

    /* Update horizontal scrollbar */
    enable = (((*editor).nTotalWidth > (*editor).sizeWindow.cx) as i32) as BOOL;
    if (*editor).horz_si.nPos != 0 && enable == 0 {
        scroll_h_abs(editor, 0, (TRUE) as BOOL);
        /* ME_HScrollAbs will call this function, so nothing else needs to be done here. */
        return;
    }

    if ((*editor).scrollbars & WS_HSCROLL) != 0
        && (((enable == 0) as i32) ^ (((*editor).horz_sb_enabled() == 0) as i32)) != 0
    {
        (*editor).set_horz_sb_enabled((enable) as _);
        enable_show_scrollbar(editor, (SB_HORZ) as INT, enable);
    }

    if (*editor).horz_si.nMax != (*editor).nTotalWidth
        || (*editor).horz_si.nPage != (*editor).sizeWindow.cx as UINT
    {
        (*editor).horz_si.nMax = (*editor).nTotalWidth;
        (*editor).horz_si.nPage = (*editor).sizeWindow.cx as UINT;

        if (enable != 0 || (*editor).horz_sb_enabled() != 0)
            && ((*editor).scrollbars & WS_HSCROLL) != 0
        {
            set_scroll_range_pos(
                editor,
                (SB_HORZ) as INT,
                core::ptr::addr_of_mut!((*editor).horz_si),
                (TRUE) as BOOL,
                (TRUE) as BOOL,
            );
        }
    }

    /* Update vertical scrollbar */
    enable = ((((*editor).nTotalLength > (*editor).sizeWindow.cy)
        && ((*editor).props & TXTBIT_MULTILINE) != 0) as i32) as BOOL;

    if (*editor).vert_si.nPos != 0 && enable == 0 {
        scroll_v_abs(editor, 0, (TRUE) as BOOL);
        /* ME_VScrollAbs will call this function, so nothing else needs to be done here. */
        return;
    }

    if ((*editor).scrollbars & WS_VSCROLL) != 0
        && (((enable == 0) as i32) ^ (((*editor).vert_sb_enabled() == 0) as i32)) != 0
    {
        (*editor).set_vert_sb_enabled((enable) as _);
        enable_show_scrollbar(editor, (SB_VERT) as INT, enable);
    }

    if (*editor).vert_si.nMax != (*editor).nTotalLength
        || (*editor).vert_si.nPage != (*editor).sizeWindow.cy as UINT
    {
        (*editor).vert_si.nMax = (*editor).nTotalLength;
        (*editor).vert_si.nPage = (*editor).sizeWindow.cy as UINT;

        if (enable != 0 || (*editor).vert_sb_enabled() != 0)
            && ((*editor).scrollbars & WS_VSCROLL) != 0
        {
            set_scroll_range_pos(
                editor,
                (SB_VERT) as INT,
                core::ptr::addr_of_mut!((*editor).vert_si),
                (TRUE) as BOOL,
                (TRUE) as BOOL,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn editor_ensure_visible(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) {
    let mut run: *mut ME_Run = (*cursor).run;
    let mut row: *mut ME_Row = row_from_cursor(cursor);
    let mut para: *mut ME_Paragraph = (*cursor).para;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut yheight: i32 = 0;

    if (*editor).in_place_active() == 0 {
        return;
    }

    if ((*editor).scrollbars & ES_AUTOHSCROLL) != 0 {
        x = (*run).pt.x + ME_PointFromChar(editor, run, (*cursor).nOffset, (TRUE) as BOOL);
        if x > (*editor).horz_si.nPos + (*editor).sizeWindow.cx {
            x = x + 1 - (*editor).sizeWindow.cx;
        } else if x > (*editor).horz_si.nPos {
            x = (*editor).horz_si.nPos;
        }

        if ((!(*editor).scrollbars) & ES_AUTOVSCROLL) != 0 {
            scroll_h_abs(editor, x, (TRUE) as BOOL);
            return;
        }
    } else {
        if ((!(*editor).scrollbars) & ES_AUTOVSCROLL) != 0 {
            return;
        }
        x = (*editor).horz_si.nPos;
    }

    y = (*para).pt.y + (*row).pt.y;
    yheight = (*row).nHeight;

    if y < (*editor).vert_si.nPos {
        scroll_abs(editor, x, y, (TRUE) as BOOL);
    } else if y + yheight > (*editor).vert_si.nPos + (*editor).sizeWindow.cy {
        scroll_abs(editor, x, y + yheight - (*editor).sizeWindow.cy, (TRUE) as BOOL);
    } else if x != (*editor).horz_si.nPos {
        scroll_abs(editor, x, (*editor).vert_si.nPos, (TRUE) as BOOL);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_InvalidateSelection(editor: *mut ME_TextEditor) {
    let mut sel_start: *mut ME_Paragraph = core::ptr::null_mut();
    let mut sel_end: *mut ME_Paragraph = core::ptr::null_mut();
    let mut repaint_start: *mut ME_Paragraph = core::ptr::null_mut();
    let mut repaint_end: *mut ME_Paragraph = core::ptr::null_mut();
    let mut nStart: LONG = 0;
    let mut nEnd: LONG = 0;
    let len: core::ffi::c_int = ME_GetTextLength(editor);

    ME_GetSelectionOfs(editor, core::ptr::addr_of_mut!(nStart), core::ptr::addr_of_mut!(nEnd));
    /* if both old and new selection are 0-char (= caret only), then
    there's no (inverted) area to be repainted, neither old nor new */
    if nStart == nEnd && (*editor).nLastSelStart == (*editor).nLastSelEnd {
        return;
    }
    ME_WrapMarkedParagraphs(editor);
    editor_get_selection_paras(
        editor,
        core::ptr::addr_of_mut!(sel_start),
        core::ptr::addr_of_mut!(sel_end),
    );

    /* last selection markers aren't always updated, which means
     * they can point past the end of the document */
    if (*editor).nLastSelStart > len as LONG || (*editor).nLastSelEnd > len as LONG {
        repaint_start = editor_first_para(editor);
        repaint_end = para_prev(editor_end_para(editor));
    } else {
        /* if the start part of selection is being expanded or contracted... */
        if nStart < (*editor).nLastSelStart {
            repaint_start = sel_start;
            repaint_end = (*editor).last_sel_start_para;
        } else if nStart > (*editor).nLastSelStart {
            repaint_start = (*editor).last_sel_start_para;
            repaint_end = sel_start;
        }

        /* if the end part of selection is being contracted or expanded... */
        if nEnd < (*editor).nLastSelEnd {
            if repaint_start.is_null() {
                repaint_start = sel_end;
            }
            repaint_end = (*editor).last_sel_end_para;
        } else if nEnd > (*editor).nLastSelEnd {
            if repaint_start.is_null() {
                repaint_start = (*editor).last_sel_end_para;
            }
            repaint_end = sel_end;
        }
    }

    if !repaint_start.is_null() {
        para_range_invalidate(editor, repaint_start, repaint_end);
    }
    /* remember the last invalidated position */
    ME_GetSelectionOfs(
        editor,
        core::ptr::addr_of_mut!((*editor).nLastSelStart),
        core::ptr::addr_of_mut!((*editor).nLastSelEnd),
    );
    editor_get_selection_paras(
        editor,
        core::ptr::addr_of_mut!((*editor).last_sel_start_para),
        core::ptr::addr_of_mut!((*editor).last_sel_end_para),
    );
}
#[no_mangle]
pub unsafe extern "C" fn ME_SetZoom(editor: *mut ME_TextEditor, numerator: ::core::ffi::c_int, denominator: ::core::ffi::c_int) -> BOOL {
    /* TODO: Zoom images and objects */

    if numerator == 0 && denominator == 0
    {
        (*editor).nZoomDenominator = 0;
        (*editor).nZoomNumerator = (*editor).nZoomDenominator;
        return (TRUE) as BOOL;
    }
    if numerator <= 0 || denominator <= 0
    {
        return (FALSE) as BOOL;
    }
    if numerator * 64 <= denominator || numerator / denominator >= 64
    {
        return (FALSE) as BOOL;
    }

    (*editor).nZoomNumerator = numerator;
    (*editor).nZoomDenominator = denominator;

    ME_RewrapRepaint(editor);
    return (TRUE) as BOOL;
}
