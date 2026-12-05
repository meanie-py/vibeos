use crate::riched20::context::ME_DestroyContext;
use crate::riched20::list::ME_DestroyDisplayItem;
use crate::riched20::list::ME_FindItemBack;
use crate::riched20::list::ME_FindItemFwd;
use crate::riched20::context::ME_InitContext;
use crate::riched20::list::ME_InsertBefore;
use crate::riched20::list::ME_MakeDI;
use crate::riched20::list::ME_Remove;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_0B7EC92DAFB3: [u16; 7] = [0x0053u16, 0x0079, 0x006D, 0x0062, 0x006F, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];
pub static RUSTCONV_WSTR_8D71B3FAAB82: [u16; 2] = [0x0020u16, 0x0000];
pub static RUSTCONV_WSTR_A9A1CC202B98: [u16; 2] = [0x00B7u16, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];

use core::ffi::c_void;
// para.c:494 `#define EFFECTS_MASK (PFM_RTLPARA|PFM_KEEP|...)` (local to the paragraph-format setter).
const EFFECTS_MASK: DWORD = (PFM_RTLPARA | PFM_KEEP | PFM_KEEPNEXT | PFM_PAGEBREAKBEFORE | PFM_NOLINENUMBER | PFM_NOWIDOWCONTROL | PFM_DONOTHYPHEN | PFM_SIDEBYSIDE | PFM_TABLE) as DWORD;
#[no_mangle]
pub unsafe extern "C" fn para_mark_rewrap(editor: *mut ME_TextEditor, para: *mut ME_Paragraph) {
    (*para).nFlags |= (MEPF_REWRAP as i32);
    para_mark_add(editor, para);
}

unsafe extern "C" fn para_create(editor: *mut ME_TextEditor) -> *mut ME_Paragraph {
    let item: *mut ME_DisplayItem = ME_MakeDI(diParagraph);

    editor_set_default_para_fmt(editor, core::ptr::addr_of_mut!((*item).member.para.fmt));
    (*item).member.para.nFlags = (MEPF_REWRAP as i32);

    return core::ptr::addr_of_mut!((*item).member.para);
}
#[no_mangle]
pub unsafe extern "C" fn para_destroy(editor: *mut ME_TextEditor, para: *mut ME_Paragraph) {
    if (*para).nWidth == (*editor).nTotalWidth {
        (*para).nWidth = 0;
        (*editor).nTotalWidth = get_total_width(editor);
    }
    (*editor).total_rows -= (*para).nRows;
    ME_DestroyString((*para).text);
    para_num_clear(core::ptr::addr_of_mut!((*para).para_num));
    para_mark_remove(editor, para);
    ME_DestroyDisplayItem(para_get_di(para));
}
#[no_mangle]
pub unsafe extern "C" fn para_next(para: *mut ME_Paragraph) -> *mut ME_Paragraph {
    if !(*para).next_para.is_null() {
        return core::ptr::addr_of_mut!((*(*para).next_para).member.para);
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn para_prev(para: *mut ME_Paragraph) -> *mut ME_Paragraph {
    if !(*para).prev_para.is_null() && (*(*para).prev_para).type_ == diParagraph {
        return &raw mut (*(*para).prev_para).member.para;
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn get_total_width(editor: *mut ME_TextEditor) -> ::core::ffi::c_int {
    let mut para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut total_width: i32 = 0;
    if !(*(*editor).pBuffer).pFirst.is_null() && !(*(*editor).pBuffer).pLast.is_null() {
        para = core::ptr::addr_of_mut!((*(*(*(*editor).pBuffer).pFirst).next).member.para);
        while para != core::ptr::addr_of_mut!((*(*(*editor).pBuffer).pLast).member.para)
            && !(*para).next_para.is_null()
        {
            total_width = max!(total_width, (*para).nWidth);
            para = core::ptr::addr_of_mut!((*(*para).next_para).member.para);
        }
    }
    return total_width;
}

unsafe extern "C" fn para_mark_compare(
    key: *const ::core::ffi::c_void,
    entry: *const rb_entry,
) -> ::core::ffi::c_int {
    let para: *mut ME_Paragraph = (entry as *mut ::core::ffi::c_char)
        .offset(-(core::mem::offset_of!(ME_Paragraph, marked_entry) as isize))
        as *mut ME_Paragraph;
    return *(key as *mut ::core::ffi::c_int) - (*para).nCharOfs;
}
#[no_mangle]
pub unsafe extern "C" fn para_mark_remove(editor: *mut ME_TextEditor, para: *mut ME_Paragraph) {
    wine_rb_remove_key(
        core::ptr::addr_of_mut!((*editor).marked_paras),
        core::ptr::addr_of_mut!((*para).nCharOfs) as *const core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn para_mark_add(mut editor: *mut ME_TextEditor, mut para: *mut ME_Paragraph) {
    wine_rb_put(
        core::ptr::addr_of_mut!((*editor).marked_paras),
        core::ptr::addr_of_mut!((*para).nCharOfs) as *const core::ffi::c_void,
        core::ptr::addr_of_mut!((*para).marked_entry),
    );
}
#[no_mangle]
pub unsafe extern "C" fn para_first_run(para: *mut ME_Paragraph) -> *mut ME_Run {
    let mut di: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();
    di = para_get_di(para);
    while di != (*para).next_para {
        if (*di).type_ as u32 != diRun as u32 {
            di = (*di).next as *mut ME_DisplayItem;
            continue;
        }
        return core::ptr::addr_of_mut!((*di).member.run);
    }
    ERR!("failed to find run in paragraph\n");
    return core::ptr::null_mut::<ME_Run>();
}

#[no_mangle]
pub unsafe extern "C" fn para_end_run(para: *mut ME_Paragraph) -> *mut ME_Run {
    (*para).eop_run
}
#[no_mangle]
pub unsafe extern "C" fn para_in_table(mut para: *mut ME_Paragraph) -> BOOL {
    return (*para).fmt.wEffects as BOOL & (PFE_TABLE as i32);
}

#[no_mangle]
pub unsafe extern "C" fn para_cell(para: *mut ME_Paragraph) -> *mut ME_Cell {
    (*para).cell
}
#[no_mangle]
pub unsafe extern "C" fn para_first_row(para: *mut ME_Paragraph) -> *mut ME_Row {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();
    item = ME_FindItemFwd(para_get_di(para), diStartRowOrParagraph);
    if item.is_null()
        || (*item).type_ as ::core::ffi::c_uint
            != diStartRow as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return core::ptr::null_mut::<ME_Row>();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}

#[no_mangle]
pub unsafe extern "C" fn para_end_row(mut para: *mut ME_Paragraph) -> *mut ME_Row {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut();
    para = para_next(para);
    item = ME_FindItemBack(para_get_di(para), diStartRowOrParagraph);
    if item.is_null() || (*item).type_ != diStartRow {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeFirstParagraph(editor: *mut ME_TextEditor, hdc: HDC) {
    let mut c: ME_Context = core::mem::zeroed();
    let mut cf: CHARFORMAT2W = core::mem::zeroed();
    let mut host_cf: *const CHARFORMATW = core::ptr::null();
    let mut lf: LOGFONTW = core::mem::zeroed();
    let mut hf: HFONT = core::ptr::null_mut();
    let text: *mut ME_TextBuffer = (*editor).pBuffer;
    let para: *mut ME_Paragraph = para_create(editor);
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut style: *mut ME_Style = core::ptr::null_mut();
    let mut eol_len: i32;

    ME_InitContext(core::ptr::addr_of_mut!(c), editor, hdc);

    hf = GetStockObject((SYSTEM_FONT as i32)) as HFONT;
    assert!(((!hf.is_null() as i32) != 0));
    GetObjectW(hf as HANDLE, core::mem::size_of::<LOGFONTW>() as i32, core::ptr::addr_of_mut!(lf) as LPVOID);
    ZeroMemory!(core::ptr::addr_of_mut!(cf) as *mut core::ffi::c_void, core::mem::size_of::<CHARFORMAT2W>());
    cf.cbSize = core::mem::size_of::<CHARFORMAT2W>() as u32;
    cf.dwMask = CFM_ANIMATION|CFM_BACKCOLOR|CFM_CHARSET|CFM_COLOR|CFM_FACE|CFM_KERNING|CFM_LCID|CFM_OFFSET;
    cf.dwMask |= CFM_REVAUTHOR|CFM_SIZE|CFM_SPACING|CFM_STYLE|CFM_UNDERLINETYPE|CFM_WEIGHT;
    cf.dwMask |= CFM_ALLCAPS|CFM_BOLD|CFM_DISABLED|CFM_EMBOSS|CFM_HIDDEN;
    cf.dwMask |= CFM_IMPRINT|CFM_ITALIC|CFM_LINK|CFM_OUTLINE|CFM_PROTECTED;
    cf.dwMask |= CFM_REVISED|CFM_SHADOW|CFM_SMALLCAPS|CFM_STRIKEOUT;
    cf.dwMask |= CFM_SUBSCRIPT|CFM_UNDERLINE;

    cf.dwEffects = CFE_AUTOCOLOR | CFE_AUTOBACKCOLOR;
    lstrcpyW(core::ptr::addr_of_mut!(cf.szFaceName) as LPWSTR, core::ptr::addr_of_mut!(lf.lfFaceName) as LPCWSTR);
    /* Convert system font height from logical units to twips for cf.yHeight */
    cf.yHeight = (lf.lfHeight * 72 * 1440) / (c.dpi.cy * c.dpi.cy);
    if lf.lfWeight > (FW_NORMAL as i32) {
        cf.dwEffects |= CFE_BOLD;
    }
    cf.wWeight = lf.lfWeight as u16;
    if lf.lfItalic != 0 {
        cf.dwEffects |= CFE_ITALIC;
    }
    if lf.lfUnderline != 0 {
        cf.dwEffects |= CFE_UNDERLINE;
    }
    cf.bUnderlineType = (CFU_UNDERLINE as u8);
    if lf.lfStrikeOut != 0 {
        cf.dwEffects |= CFE_STRIKEOUT;
    }
    cf.bPitchAndFamily = lf.lfPitchAndFamily;
    cf.bCharSet = lf.lfCharSet;
    cf.lcid = GetSystemDefaultLCID();

    style = ME_MakeStyle(core::ptr::addr_of_mut!(cf));
    (*text).pDefaultStyle = style;

    if ITextHost_TxGetCharFormat!((*editor).texthost, core::ptr::addr_of_mut!(host_cf)) == S_OK
    {
        ZeroMemory!(core::ptr::addr_of_mut!(cf) as *mut core::ffi::c_void, core::mem::size_of::<CHARFORMAT2W>());
        cf.cbSize = core::mem::size_of::<CHARFORMAT2W>() as u32;
        cfany_to_cf2w(core::ptr::addr_of_mut!(cf), host_cf as *mut CHARFORMAT2W);
        ME_SetDefaultCharFormat(editor, core::ptr::addr_of_mut!(cf));
    }

    eol_len = if (*editor).bEmulateVersion10() != 0 { 2 } else { 1 };
    (*para).text = ME_MakeStringN(RUSTCONV_WSTR_80E09B2F645F.as_ptr(), eol_len);

    run = run_create(style, (MERF_ENDPARA as i32));
    (*run).nCharOfs = 0;
    (*run).len = eol_len;
    (*run).para = para;
    (*para).eop_run = run;

    ME_InsertBefore((*text).pLast, para_get_di(para));
    ME_InsertBefore((*text).pLast, run_get_di(run));
    (*para).prev_para = (*text).pFirst;
    (*para).next_para = (*text).pLast;
    (*(*text).pFirst).member.para.next_para = para_get_di(para);
    (*(*text).pLast).member.para.prev_para = para_get_di(para);

    (*(*text).pLast).member.para.nCharOfs = if (*editor).bEmulateVersion10() != 0 { 2 } else { 1 };

    wine_rb_init(core::ptr::addr_of_mut!((*editor).marked_paras), Some(para_mark_compare));
    para_mark_add(editor, para);
    ME_DestroyContext(core::ptr::addr_of_mut!(c));
}

unsafe extern "C" fn para_mark_rewrap_paras(
    editor: *mut ME_TextEditor,
    first: *mut ME_Paragraph,
    end: *const ME_Paragraph,
) {
    let mut first = first;
    while first as *const ME_Paragraph != end {
        para_mark_rewrap(editor, first);
        first = para_next(first);
    }
}
#[no_mangle]
pub unsafe extern "C" fn editor_mark_rewrap_all(editor: *mut ME_TextEditor) {
    para_mark_rewrap_paras(editor, editor_first_para(editor), editor_end_para(editor));
}

unsafe extern "C" fn table_update_flags(para: *mut ME_Paragraph) {
    (*para).fmt.dwMask |= (PFM_TABLE | PFM_TABLEROWDELIMITER) as DWORD;

    if !para_cell(para).is_null() {
        (*para).nFlags |= (MEPF_CELL as i32);
    } else {
        (*para).nFlags &= (!MEPF_CELL as ::core::ffi::c_int) as i32;
    }

    if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
        (*para).fmt.wEffects =
            ((*para).fmt.wEffects as ::core::ffi::c_int | (PFE_TABLEROWDELIMITER as i32)) as WORD;
    } else {
        (*para).fmt.wEffects =
            ((*para).fmt.wEffects as ::core::ffi::c_int & (!PFE_TABLEROWDELIMITER) as i32) as WORD;
    }

    if (*para).nFlags & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_CELL as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int) != 0 {
        (*para).fmt.wEffects =
            ((*para).fmt.wEffects as ::core::ffi::c_int | (PFE_TABLE as i32)) as WORD;
    } else {
        (*para).fmt.wEffects =
            ((*para).fmt.wEffects as ::core::ffi::c_int & (!PFE_TABLE) as i32) as WORD;
    }
}

unsafe extern "C" fn para_num_same_list(item: *const PARAFORMAT2, base: *const PARAFORMAT2) -> BOOL {
    return (((*item).wNumbering as i32 == (*base).wNumbering as i32)
        && ((*item).wNumberingStart as i32 == (*base).wNumberingStart as i32)
        && ((*item).wNumberingStyle as i32 == (*base).wNumberingStyle as i32)
        && (((*item).wNumberingStyle as i32 & (PFNS_NEWNUMBER as i32)) == 0)) as BOOL;
}

unsafe extern "C" fn para_num_get_num(mut para: *mut ME_Paragraph) -> ::core::ffi::c_int {
    let mut prev: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();
    let mut num: ::core::ffi::c_int = (*para).fmt.wNumberingStart as ::core::ffi::c_int;
    prev = (*para).prev_para as *mut ME_DisplayItem;
    while (*prev).type_ as ::core::ffi::c_uint
        == diParagraph as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if para_num_same_list(core::ptr::addr_of_mut!((*prev).member.para.fmt), core::ptr::addr_of_mut!((*para).fmt)) == 0 {
            break;
        }
        para = core::ptr::addr_of_mut!((*prev).member.para);
        prev = (*prev).member.para.prev_para as *mut ME_DisplayItem;
        num += 1;
    }
    return num;
}

unsafe extern "C" fn para_num_get_str(
    mut para: *mut ME_Paragraph,
    mut num: WORD,
) -> *mut ME_String {
    /* max 4 Roman letters (representing '8') / decade + '(' + ')' */
    let mut str: *mut ME_String = ME_MakeStringEmpty(
        (20 + 2) as ::core::ffi::c_int,
    );
    let mut p: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    static mut letter_base: [WORD; 4] = [
        1 as WORD,
        26 as WORD,
        (26 * 26) as WORD,
        (26 * 26 * 26) as WORD,
    ];
    /* roman_base should start on a '5' not a '1', otherwise the 'total' code will need adjusting.
       'N' and 'O' are what MS uses for 5000 and 10000, their version doesn't work well above 30000,
       but we'll use 'P' as the obvious extension, this gets us up to 2^16, which is all we care about. */
    static mut roman_base: [(::core::ffi::c_int, ::core::ffi::c_char); 10] = [
        (50000, 'P' as i32 as ::core::ffi::c_char),
        (10000, 'O' as i32 as ::core::ffi::c_char),
        (5000, 'N' as i32 as ::core::ffi::c_char),
        (1000, 'M' as i32 as ::core::ffi::c_char),
        (500, 'D' as i32 as ::core::ffi::c_char),
        (100, 'C' as i32 as ::core::ffi::c_char),
        (50, 'L' as i32 as ::core::ffi::c_char),
        (10, 'X' as i32 as ::core::ffi::c_char),
        (5, 'V' as i32 as ::core::ffi::c_char),
        (1, 'I' as i32 as ::core::ffi::c_char),
    ];
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut letter: WORD = 0;
    let mut total: WORD = 0;
    let mut char_offset: WORD = 0 as WORD;

    if str.is_null() {
        return ::core::ptr::null_mut::<ME_String>();
    }

    p = (*str).szData;

    if ((*para).fmt.wNumberingStyle as ::core::ffi::c_int & 0xf00 as ::core::ffi::c_int)
        == PFNS_PARENS as ::core::ffi::c_int
    {
        let fresh19 = p;
        p = p.offset(1);
        *fresh19 = '(' as WCHAR;
    }

    // arm: 0 = arabic (default), 1 = alpha letters, 2 = roman numerals
    let mut arm: u8 = 0;
    match ((*para).fmt.wNumbering as ::core::ffi::c_int) as u32 {
        PFN_LCLETTER => {
            char_offset = ('a' as i32 - 'A' as i32) as WORD;
            arm = 1;
        }
        PFN_UCLETTER => {
            arm = 1;
        }
        PFN_LCROMAN => {
            char_offset = ('a' as i32 - 'A' as i32) as WORD;
            arm = 2;
        }
        PFN_UCROMAN => {
            arm = 2;
        }
        PFN_ARABIC | _ => {
            arm = 0;
        }
    }

    if arm == 0 {
        p = p.offset(
            swprintf(
                p,
                20 as size_t,
                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                num as ::core::ffi::c_int,
            ) as isize,
        );
    } else if arm == 1 {
        if num == 0 {
            num = 1 as WORD;
        }

        /* This is not base-26 (or 27) as zeros don't count unless they are leading zeros.
           It's simplest to start with the least significant letter, so first calculate how many letters are needed. */
        i = 0 as ::core::ffi::c_int;
        total = 0 as WORD;
        while i < ARRAY_SIZE!(letter_base) as ::core::ffi::c_int {
            total = (total as ::core::ffi::c_int + letter_base[i as usize] as ::core::ffi::c_int) as WORD;
            if (num as ::core::ffi::c_int) < total as ::core::ffi::c_int {
                break;
            }
            i += 1;
        }
        len = i;
        i = 0 as ::core::ffi::c_int;
        while i < len {
            num = (num as ::core::ffi::c_int - letter_base[i as usize] as ::core::ffi::c_int) as WORD;
            letter = ((num as ::core::ffi::c_int / letter_base[i as usize] as ::core::ffi::c_int)
                % 26 as ::core::ffi::c_int) as WORD;
            *p.offset((len - i - 1 as ::core::ffi::c_int) as isize) =
                (letter as ::core::ffi::c_int + 'A' as i32 + char_offset as ::core::ffi::c_int) as WCHAR;
            i += 1;
        }
        p = p.offset(len as isize);
        *p = 0 as WCHAR;
    } else {
        if num == 0 {
            num = 1 as WORD;
        }

        i = 0 as ::core::ffi::c_int;
        while i < ARRAY_SIZE!(roman_base) as ::core::ffi::c_int {
            'body: {
                if i > 0 as ::core::ffi::c_int {
                    if i % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                        /* eg 5000, check for 9000 */
                        total = (roman_base[i as usize].0
                            + 4 as ::core::ffi::c_int
                                * roman_base[(i + 1 as ::core::ffi::c_int) as usize].0)
                            as WORD;
                    } else {
                        /* eg 1000, check for 4000 */
                        total = (4 as ::core::ffi::c_int * roman_base[i as usize].0) as WORD;
                    }

                    if num as ::core::ffi::c_int / total as ::core::ffi::c_int != 0 {
                        let fresh20 = p;
                        p = p.offset(1);
                        *fresh20 = (roman_base
                            [((i & !(1 as ::core::ffi::c_int))
                                + 1 as ::core::ffi::c_int) as usize]
                            .1 as ::core::ffi::c_int
                            + char_offset as ::core::ffi::c_int) as WCHAR;
                        let fresh21 = p;
                        p = p.offset(1);
                        *fresh21 = (roman_base[(i - 1 as ::core::ffi::c_int) as usize].1
                            as ::core::ffi::c_int
                            + char_offset as ::core::ffi::c_int) as WCHAR;
                        num = (num as ::core::ffi::c_int - total as ::core::ffi::c_int) as WORD;
                        break 'body;
                    }
                }

                len = num as ::core::ffi::c_int / roman_base[i as usize].0;
                loop {
                    let fresh22 = len;
                    len = len - 1;
                    if !(fresh22 != 0) {
                        break;
                    }
                    let fresh23 = p;
                    p = p.offset(1);
                    *fresh23 = (roman_base[i as usize].1 as ::core::ffi::c_int
                        + char_offset as ::core::ffi::c_int) as WCHAR;
                    num = (num as ::core::ffi::c_int - roman_base[i as usize].0) as WORD;
                }
            }
            i += 1;
        }
        *p = 0 as WCHAR;
    }

    match ((*para).fmt.wNumberingStyle as ::core::ffi::c_int & 0xf00 as ::core::ffi::c_int) as u32 {
        PFNS_PARENS | PFNS_PAREN => {
            let fresh24 = p;
            p = p.offset(1);
            *fresh24 = ')' as WCHAR;
            *p = 0 as WCHAR;
        }
        PFNS_PERIOD => {
            let fresh25 = p;
            p = p.offset(1);
            *fresh25 = '.' as WCHAR;
            *p = 0 as WCHAR;
        }
        _ => {}
    }

    (*str).nLen = p.offset_from((*str).szData) as ::core::ffi::c_int;
    return str;
}
#[no_mangle]
pub unsafe extern "C" fn para_num_init(c: *mut ME_Context, para: *mut ME_Paragraph) {
    let mut style: *mut ME_Style;
    let mut cf: CHARFORMAT2W = core::mem::zeroed();
    let mut sz: SIZE = core::mem::zeroed();

    if (*para).fmt.wNumbering == 0 {
        return;
    }
    if !(*para).para_num.style.is_null() && !(*para).para_num.text.is_null() {
        return;
    }

    if (*para).para_num.style.is_null() {
        style = (*(*para).eop_run).style;

        if (*para).fmt.wNumbering == (PFN_BULLET as u16) {
            cf.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
            cf.dwMask = (CFM_FACE | CFM_CHARSET) as DWORD;
            lstrcpyW(cf.szFaceName.as_mut_ptr(), RUSTCONV_WSTR_0B7EC92DAFB3.as_ptr());
            cf.bCharSet = SYMBOL_CHARSET as BYTE;
            style = ME_ApplyStyle((*c).editor, style, &raw mut cf);
        } else {
            ME_AddRefStyle(style);
        }

        (*para).para_num.style = style;
    }

    if (*para).para_num.text.is_null() {
        if (*para).fmt.wNumbering != (PFN_BULLET as u16) {
            (*para).para_num.text = para_num_get_str(
                para,
                para_num_get_num(para) as WORD,
            );
        } else {
            (*para).para_num.text =
                ME_MakeStringConst(RUSTCONV_WSTR_A9A1CC202B98.as_ptr(), 1);
        }
    }

    select_style(c, (*para).para_num.style);
    GetTextExtentPointW(
        (*c).hDC,
        (*(*para).para_num.text).szData,
        (*(*para).para_num.text).nLen,
        &raw mut sz,
    );
    (*para).para_num.width = sz.cx;
    GetTextExtentPointW(
        (*c).hDC,
        RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(),
        1,
        &raw mut sz,
    );
    (*para).para_num.width += sz.cx;
}
#[no_mangle]
pub unsafe extern "C" fn para_num_clear(pn: *mut para_num) {
    if !(*pn).style.is_null() {
        ME_ReleaseStyle((*pn).style);
        (*pn).style = core::ptr::null_mut();
    }
    ME_DestroyString((*pn).text);
    (*pn).text = core::ptr::null_mut();
}

unsafe extern "C" fn para_num_clear_list(
    mut editor: *mut ME_TextEditor,
    mut para: *mut ME_Paragraph,
    mut orig_fmt: *const PARAFORMAT2,
) {
    loop {
        para_mark_rewrap(editor, para);
        para_num_clear(&raw mut (*para).para_num);
        if (*(*para).next_para).type_ as ::core::ffi::c_uint
            != 0 as ::core::ffi::c_int as ::core::ffi::c_uint // diParagraph
        {
            break;
        }
        para = &raw mut (*(*para).next_para).member.para;
        if !(para_num_same_list(&raw mut (*para).fmt, orig_fmt) != 0) {
            break;
        }
    }
}

unsafe extern "C" fn para_set_fmt(
    editor: *mut ME_TextEditor,
    para: *mut ME_Paragraph,
    pFmt: *const PARAFORMAT2,
) -> BOOL {
    let mut copy: PARAFORMAT2 = core::mem::zeroed();
    let mut dwMask: DWORD = 0;

    assert!((*para).fmt.cbSize as usize == core::mem::size_of::<PARAFORMAT2>() as usize);
    dwMask = (*pFmt).dwMask;
    if ((*pFmt).cbSize as usize) < core::mem::size_of::<PARAFORMAT>() as usize {
        return (FALSE) as BOOL;
    } else if ((*pFmt).cbSize as usize) < core::mem::size_of::<PARAFORMAT2>() as usize {
        dwMask &= PFM_ALL as DWORD;
    } else {
        dwMask &= PFM_ALL2 as DWORD;
    }

    add_undo_set_para_fmt(editor, para);

    copy = (*para).fmt;

    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wNumbering);
    if (dwMask & (PFM_NUMBERING as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_NUMBERING as DWORD;
        (*para).fmt.wNumbering = (*pFmt).wNumbering;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, dxStartIndent);
    if (dwMask & (PFM_STARTINDENT as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_STARTINDENT as DWORD;
        (*para).fmt.dxStartIndent = (*pFmt).dxStartIndent;
    }
    if (dwMask & (PFM_OFFSETINDENT as DWORD)) != 0 {
        (*para).fmt.dxStartIndent += (*pFmt).dxStartIndent;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, dxRightIndent);
    if (dwMask & (PFM_RIGHTINDENT as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_RIGHTINDENT as DWORD;
        (*para).fmt.dxRightIndent = (*pFmt).dxRightIndent;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, dxOffset);
    if (dwMask & (PFM_OFFSET as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_OFFSET as DWORD;
        (*para).fmt.dxOffset = (*pFmt).dxOffset;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wAlignment);
    if (dwMask & (PFM_ALIGNMENT as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_ALIGNMENT as DWORD;
        (*para).fmt.wAlignment = (*pFmt).wAlignment;
    }
    if (dwMask & (PFM_TABSTOPS as DWORD)) != 0 {
        /* Clamp between 0 and MAX_TAB_STOPS */
        (*para).fmt.cTabCount = max!(
            0 as i32,
            min!((*pFmt).cTabCount as i32, MAX_TAB_STOPS as i32),
        ) as SHORT;
        memcpy(
            core::ptr::addr_of_mut!((*para).fmt.rgxTabs) as *mut ::core::ffi::c_void,
            core::ptr::addr_of!((*pFmt).rgxTabs) as *const ::core::ffi::c_void,
            ((*para).fmt.cTabCount as usize).wrapping_mul(core::mem::size_of::<LONG>()),
        );
    }

    /* we take for granted that PFE_xxx is the hiword of the corresponding PFM_xxx */
    if (dwMask & (EFFECTS_MASK as DWORD)) != 0 {
        (*para).fmt.dwMask |= dwMask & (EFFECTS_MASK as DWORD);
        (*para).fmt.wEffects &= !HIWORD!(dwMask);
        (*para).fmt.wEffects |= (*pFmt).wEffects & HIWORD!(dwMask);
    }

    // COPY_FIELD(COMMENT_TOKEN_ECHO____, dySpaceBefore);
    if (dwMask & (PFM_SPACEBEFORE as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_SPACEBEFORE as DWORD;
        (*para).fmt.dySpaceBefore = (*pFmt).dySpaceBefore;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, dySpaceAfter);
    if (dwMask & (PFM_SPACEAFTER as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_SPACEAFTER as DWORD;
        (*para).fmt.dySpaceAfter = (*pFmt).dySpaceAfter;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, dyLineSpacing);
    if (dwMask & (PFM_LINESPACING as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_LINESPACING as DWORD;
        (*para).fmt.dyLineSpacing = (*pFmt).dyLineSpacing;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, sStyle);
    if (dwMask & (PFM_STYLE as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_STYLE as DWORD;
        (*para).fmt.sStyle = (*pFmt).sStyle;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, bLineSpacingRule);
    if (dwMask & (PFM_LINESPACING as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_LINESPACING as DWORD;
        (*para).fmt.bLineSpacingRule = (*pFmt).bLineSpacingRule;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wShadingWeight);
    if (dwMask & (PFM_SHADING as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_SHADING as DWORD;
        (*para).fmt.wShadingWeight = (*pFmt).wShadingWeight;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wShadingStyle);
    if (dwMask & (PFM_SHADING as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_SHADING as DWORD;
        (*para).fmt.wShadingStyle = (*pFmt).wShadingStyle;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wNumberingStart);
    if (dwMask & (PFM_NUMBERINGSTART as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_NUMBERINGSTART as DWORD;
        (*para).fmt.wNumberingStart = (*pFmt).wNumberingStart;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wNumberingStyle);
    if (dwMask & (PFM_NUMBERINGSTYLE as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_NUMBERINGSTYLE as DWORD;
        (*para).fmt.wNumberingStyle = (*pFmt).wNumberingStyle;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wNumberingTab);
    if (dwMask & (PFM_NUMBERINGTAB as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_NUMBERINGTAB as DWORD;
        (*para).fmt.wNumberingTab = (*pFmt).wNumberingTab;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wBorderSpace);
    if (dwMask & (PFM_BORDER as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_BORDER as DWORD;
        (*para).fmt.wBorderSpace = (*pFmt).wBorderSpace;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wBorderWidth);
    if (dwMask & (PFM_BORDER as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_BORDER as DWORD;
        (*para).fmt.wBorderWidth = (*pFmt).wBorderWidth;
    }
    // COPY_FIELD(COMMENT_TOKEN_ECHO____, wBorders);
    if (dwMask & (PFM_BORDER as DWORD)) != 0 {
        (*para).fmt.dwMask |= PFM_BORDER as DWORD;
        (*para).fmt.wBorders = (*pFmt).wBorders;
    }

    (*para).fmt.dwMask |= dwMask;

    if memcmp(
        core::ptr::addr_of_mut!(copy) as *const ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*para).fmt) as *const ::core::ffi::c_void,
        core::mem::size_of::<PARAFORMAT2>() as usize,
    ) != 0
    {
        para_mark_rewrap(editor, para);
        if ((dwMask & (PFM_NUMBERING as DWORD)) != 0
            && (copy.wNumbering != (*para).fmt.wNumbering))
            || ((dwMask & (PFM_NUMBERINGSTART as DWORD)) != 0
                && (copy.wNumberingStart != (*para).fmt.wNumberingStart))
            || ((dwMask & (PFM_NUMBERINGSTYLE as DWORD)) != 0
                && (copy.wNumberingStyle != (*para).fmt.wNumberingStyle))
        {
            para_num_clear_list(editor, para, core::ptr::addr_of_mut!(copy));
        }
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn para_split(editor: *mut ME_TextEditor, run: *mut ME_Run, style: *mut ME_Style, eol_str: *const WCHAR, eol_len: ::core::ffi::c_int, paraFlags: ::core::ffi::c_int) -> *mut ME_Paragraph {
    let mut new_para: *mut ME_Paragraph = para_create(editor);
    let mut old_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut next_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut end_run: *mut ME_Run = core::ptr::null_mut();
    let mut next_run: *mut ME_Run = core::ptr::null_mut();
    let mut ofs: i32 = 0;
    let mut i: i32 = 0;
    let mut run_flags: i32 = (MERF_ENDPARA as i32);

    if (*editor).bEmulateVersion10() == 0 {
        /* At most 1 of MEPF_CELL, MEPF_ROWSTART, or MEPF_ROWEND should be set. */
        assert!((paraFlags & (!(MEPF_CELL | MEPF_ROWSTART | MEPF_ROWEND)) as i32) == 0);
        assert!((paraFlags & (paraFlags - 1)) == 0);
        if paraFlags == (MEPF_CELL as i32) {
            run_flags |= (MERF_ENDCELL as i32);
        } else if paraFlags == (MEPF_ROWSTART as i32) {
            run_flags |= (MERF_TABLESTART | MERF_HIDDEN) as i32;
        }
    } else {
        /* v1.0 - v3.0 */
        assert!((paraFlags & ((MEPF_CELL | MEPF_ROWSTART | MEPF_ROWEND)) as i32) == 0);
    }

    old_para = (*run).para as *mut ME_Paragraph;
    assert!((*old_para).fmt.cbSize as usize == (core::mem::size_of::<PARAFORMAT2>() as usize));

    /* Clear any cached para numbering following this paragraph */
    if (*old_para).fmt.wNumbering != 0 {
        para_num_clear_list(editor, old_para, &raw mut (*old_para).fmt);
    }

    (*new_para).text = ME_VSplitString((*old_para).text, (*run).nCharOfs);

    end_run = run_create(style, run_flags);
    (*end_run).nCharOfs = (*run).nCharOfs;
    ofs = (*end_run).nCharOfs;
    (*end_run).len = eol_len;
    (*end_run).para = (*run).para;
    ME_AppendString((*old_para).text, eol_str, eol_len);
    next_para = &raw mut (*(*old_para).next_para).member.para;

    add_undo_join_paras(editor, (*old_para).nCharOfs + ofs);

    /* Update selection cursors to point to the correct paragraph. */
    i = 0;
    while i < (*editor).nCursors {
        if (*(*editor).pCursors.offset(i as isize)).para == old_para
            && (*run).nCharOfs <= (*(*(*editor).pCursors.offset(i as isize)).run).nCharOfs
        {
            let fresh26 = &raw mut (*(*editor).pCursors.offset(i as isize)).para;
            *fresh26 = new_para;
        }
        i += 1;
    }

    /* the new paragraph will have a different starting offset, so update its runs */
    next_run = run;
    while !next_run.is_null() {
        (*next_run).nCharOfs -= ofs;
        (*next_run).para = new_para;
        next_run = run_next(next_run);
    }

    (*new_para).nCharOfs = (*old_para).nCharOfs + ofs;
    (*new_para).nCharOfs += eol_len;
    (*new_para).nFlags = 0;
    para_mark_rewrap(editor, new_para);

    /* FIXME initialize format style and call ME_SetParaFormat blah blah */
    (*new_para).fmt = (*old_para).fmt;
    (*new_para).border = (*old_para).border;

    /* insert paragraph into paragraph double linked list */
    (*new_para).prev_para = para_get_di(old_para);
    (*new_para).next_para = para_get_di(next_para);
    (*old_para).next_para = para_get_di(new_para);
    (*next_para).prev_para = para_get_di(new_para);

    /* insert end run of the old paragraph, and new paragraph, into DI double linked list */
    ME_InsertBefore(run_get_di(run), para_get_di(new_para));
    ME_InsertBefore(para_get_di(new_para), run_get_di(end_run));

    /* Fix up the paras' eop_run ptrs */
    (*new_para).eop_run = (*old_para).eop_run;
    (*old_para).eop_run = end_run;

    if (*editor).bEmulateVersion10() == 0 {
        /* v4.1 */
        if paraFlags & (MEPF_ROWSTART | MEPF_CELL) as ::core::ffi::c_int != 0 {
            let mut cell: *mut ME_Cell = cell_create();
            ME_InsertBefore(para_get_di(new_para), cell_get_di(cell));
            (*new_para).cell = cell;
            (*cell).next_cell = core::ptr::null_mut();
            if paraFlags & (MEPF_ROWSTART as i32) != 0 {
                (*old_para).nFlags |= (MEPF_ROWSTART as i32);
                (*cell).prev_cell = core::ptr::null_mut();
                (*cell).parent_cell = (*old_para).cell;
                if !para_cell(old_para).is_null() {
                    (*cell).nNestingLevel =
                        (*para_cell(old_para)).nNestingLevel + 1;
                } else {
                    (*cell).nNestingLevel = 1;
                }
            } else {
                (*cell).prev_cell = (*old_para).cell;
                (*cell_prev(cell)).next_cell = cell;
                assert!(((*old_para).nFlags & (MEPF_CELL as i32)) != 0);
                assert!(((*old_para).nFlags & (MEPF_ROWSTART as i32)) == 0);
                (*cell).nNestingLevel = (*cell_prev(cell)).nNestingLevel;
                (*cell).parent_cell = (*cell_prev(cell)).parent_cell;
            }
        } else if paraFlags & (MEPF_ROWEND as i32) != 0 {
            (*old_para).nFlags |= (MEPF_ROWEND as i32);
            (*old_para).cell = (*(*old_para).cell).parent_cell;
            (*new_para).cell = (*old_para).cell;
            assert!(((*para_prev(old_para)).nFlags & (MEPF_CELL as i32)) != 0);
            assert!(((*para_prev(old_para)).nFlags & (MEPF_ROWSTART as i32)) == 0);
            if (*new_para).cell != (*para_next(new_para)).cell
                && !(*para_next(new_para)).cell.is_null()
                && cell_prev((*para_next(new_para)).cell).is_null()
            {
                /* Row starts just after the row that was ended. */
                (*new_para).nFlags |= (MEPF_ROWSTART as i32);
            }
        } else {
            (*new_para).cell = (*old_para).cell;
        }

        table_update_flags(old_para);
        table_update_flags(new_para);
    }

    /* force rewrap of the */
    if (*(*old_para).prev_para).type_ as u32 == diParagraph as u32 {
        para_mark_rewrap(editor, &raw mut (*(*old_para).prev_para).member.para);
    }

    para_mark_rewrap(editor, &raw mut (*(*new_para).prev_para).member.para);

    /* we've added the end run, so we need to modify nCharOfs in the next paragraphs */
    editor_propagate_char_ofs(editor, next_para, core::ptr::null_mut(), eol_len);
    (*editor).nParagraphs += 1;

    return new_para;
}
#[no_mangle]
pub unsafe extern "C" fn para_join(editor: *mut ME_TextEditor, para: *mut ME_Paragraph, use_first_fmt: BOOL) -> *mut ME_Paragraph {
    let next: *mut ME_Paragraph = para_next(para);
    let mut end_run: *mut ME_Run = core::ptr::null_mut();
    let mut next_first_run: *mut ME_Run;
    let mut tmp_run: *mut ME_Run;
    let mut cell: *mut ME_Cell = core::ptr::null_mut();
    let mut i: core::ffi::c_int;
    let mut end_len: core::ffi::c_int;
    let mut fmt: CHARFORMAT2W = core::mem::zeroed();
    let mut startCur: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };
    let mut endCur: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };
    let mut eol_str: *mut ME_String;

    assert!(!next.is_null() && !para_next(next).is_null());

    /* Clear any cached para numbering following this paragraph */
    if (*para).fmt.wNumbering != 0 {
        para_num_clear_list(editor, para, core::ptr::addr_of_mut!((*para).fmt));
    }

    end_run = para_end_run(para);
    next_first_run = para_first_run(next);

    end_len = (*end_run).len;
    eol_str = ME_VSplitString((*para).text, (*end_run).nCharOfs);
    ME_AppendString((*para).text, (*(*next).text).szData, (*(*next).text).nLen);

    /* null char format operation to store the original char format for the ENDPARA run */
    ME_InitCharFormat2W(core::ptr::addr_of_mut!(fmt));
    startCur.para = para;
    startCur.run = end_run;
    endCur.para = next;
    endCur.run = next_first_run;
    endCur.nOffset = 0;
    startCur.nOffset = endCur.nOffset;

    ME_SetCharFormat(
        editor,
        core::ptr::addr_of_mut!(startCur),
        core::ptr::addr_of_mut!(endCur),
        core::ptr::addr_of_mut!(fmt),
    );

    if (*editor).bEmulateVersion10() == 0 {
        /* v4.1 */
        /* Remove cell boundary if it is between the end paragraph run and the next
         * paragraph display item. */
        if (*para).cell != (*next).cell {
            cell = (*next).cell as *mut ME_Cell;
        }

        /* Table cell/row properties are always moved over from the removed para. */
        (*para).nFlags = (*next).nFlags;
        (*para).cell = (*next).cell;
    }

    add_undo_split_para(editor, next, eol_str, cell);

    if !cell.is_null() {
        ME_Remove(cell_get_di(cell));
        if !cell_prev(cell).is_null() {
            (*cell_prev(cell)).next_cell =
                cell_next(cell) as *mut ME_Cell;
        }
        if !cell_next(cell).is_null() {
            (*cell_next(cell)).prev_cell =
                cell_prev(cell) as *mut ME_Cell;
        }
        ME_DestroyDisplayItem(cell_get_di(cell));
    }

    if use_first_fmt == 0 {
        add_undo_set_para_fmt(editor, para);
        (*para).fmt = (*next).fmt;
        (*para).border = (*next).border;
    }

    /* Update selection cursors so they don't point to the removed end
     * paragraph run, and point to the correct paragraph. */
    i = 0;
    while i < (*editor).nCursors {
        if (*(*editor).pCursors.offset(i as isize)).run == end_run {
            (*(*editor).pCursors.offset(i as isize)).run = next_first_run;
            (*(*editor).pCursors.offset(i as isize)).nOffset = 0;
        } else if (*(*editor).pCursors.offset(i as isize)).para == next {
            (*(*editor).pCursors.offset(i as isize)).para = para;
        }
        i += 1;
    }

    tmp_run = next_first_run;
    while !tmp_run.is_null() {
        (*tmp_run).nCharOfs += (*next).nCharOfs - (*para).nCharOfs - end_len;
        (*tmp_run).para = para;
        tmp_run = run_next(tmp_run);
    }

    /* Fix up the para's eop_run ptr */
    (*para).eop_run = (*next).eop_run;

    ME_Remove(run_get_di(end_run));
    ME_DestroyDisplayItem(run_get_di(end_run));

    if (*editor).last_sel_start_para == next {
        (*editor).last_sel_start_para = para;
    }
    if (*editor).last_sel_end_para == next {
        (*editor).last_sel_end_para = para;
    }

    (*para).next_para = (*next).next_para;
    (*(*next).next_para).member.para.prev_para =
        para_get_di(para) as *mut ME_DisplayItem;
    ME_Remove(para_get_di(next));
    para_destroy(editor, next);

    editor_propagate_char_ofs(
        editor,
        para_next(para),
        core::ptr::null_mut(),
        -end_len,
    );

    ME_CheckCharOffsets(editor);

    (*editor).nParagraphs -= 1;
    para_mark_rewrap(editor, para);
    return para;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DumpParaStyleToBuf(pFmt: *const PARAFORMAT2, buf: *mut ::core::ffi::c_char) {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    p = buf as *mut ::core::ffi::c_char;
    if ((*pFmt).dwMask & (PFM_NUMBERING as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wNumbering as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"Disable auto-hyphen:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_DONOTHYPHEN as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_DONOTHYPHEN as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"No page break in para:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_KEEP as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_KEEP as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"No page break in para & next:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_KEEPNEXT as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_KEEPNEXT as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"No line number:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_NOLINENUMBER as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_NOLINENUMBER as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"No widow & orphan:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_NOWIDOWCONTROL as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_NOWIDOWCONTROL as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"Page break before:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_PAGEBREAKBEFORE as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_PAGEBREAKBEFORE as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"RTL para:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_RTLPARA as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_RTLPARA as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"Side by side:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_SIDEBYSIDE as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_SIDEBYSIDE as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    p = p.offset(sprintf(
        p,
        b"%-22s%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"Table:\0" as *const u8 as *const ::core::ffi::c_char,
        if ((*pFmt).dwMask & (PFM_TABLE as DWORD)) != 0 {
            if ((*pFmt).wEffects as ::core::ffi::c_int & ((PFM_TABLE as ::core::ffi::c_int) >> 16)) != 0 {
                b"yes\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"no\0" as *const u8 as *const ::core::ffi::c_char
            }
        } else {
            b"N/A\0" as *const u8 as *const ::core::ffi::c_char
        },
    ) as isize);
    if ((*pFmt).dwMask & (PFM_OFFSETINDENT as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Offset indent:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dxStartIndent,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Offset indent:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_STARTINDENT as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Start indent:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dxStartIndent,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Start indent:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_RIGHTINDENT as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Right indent:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dxRightIndent,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Right indent:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_OFFSET as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Offset:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dxOffset,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Offset:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_ALIGNMENT as DWORD)) != 0 {
        match ((*pFmt).wAlignment as ::core::ffi::c_int) as u32 {
            PFA_LEFT => {
                p = p.offset(sprintf(
                    p,
                    b"Alignment:            left\n\0" as *const u8 as *const ::core::ffi::c_char,
                ) as isize);
            }
            PFA_RIGHT => {
                p = p.offset(sprintf(
                    p,
                    b"Alignment:            right\n\0" as *const u8 as *const ::core::ffi::c_char,
                ) as isize);
            }
            PFA_CENTER => {
                p = p.offset(sprintf(
                    p,
                    b"Alignment:            center\n\0" as *const u8 as *const ::core::ffi::c_char,
                ) as isize);
            }
            PFA_JUSTIFY => {
                p = p.offset(sprintf(
                    p,
                    b"Alignment:            justify\n\0" as *const u8 as *const ::core::ffi::c_char,
                ) as isize);
            }
            _ => {
                p = p.offset(sprintf(
                    p,
                    b"Alignment:            incorrect %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*pFmt).wAlignment as ::core::ffi::c_int,
                ) as isize);
            }
        }
    } else {
        p = p.offset(sprintf(
            p,
            b"Alignment:            N/A\n\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_TABSTOPS as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Tab Stops:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).cTabCount as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Tab Stops:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_TABSTOPS as DWORD)) != 0 {
        let mut i: ::core::ffi::c_int = 0;
        p = p.offset(sprintf(p, b"\t\0" as *const u8 as *const ::core::ffi::c_char) as isize);
        i = 0;
        while i < (*pFmt).cTabCount as ::core::ffi::c_int {
            p = p.offset(sprintf(
                p,
                b"%lx \0" as *const u8 as *const ::core::ffi::c_char,
                (*pFmt).rgxTabs[i as usize],
            ) as isize);
            i += 1;
        }
        p = p.offset(sprintf(p, b"\n\0" as *const u8 as *const ::core::ffi::c_char) as isize);
    }
    if ((*pFmt).dwMask & (PFM_SPACEBEFORE as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Space Before:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dySpaceBefore,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Space Before:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_SPACEAFTER as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Space After:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dySpaceAfter,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Space After:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_LINESPACING as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Line spacing:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).dyLineSpacing,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Line spacing:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_STYLE as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Text style:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).sStyle as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Text style:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_LINESPACING as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Line spacing rule:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).bLineSpacingRule as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Line spacing rule:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_SHADING as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shading Weight:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wShadingWeight as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shading Weight:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_SHADING as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shading Style:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wShadingStyle as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Shading Style:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_NUMBERINGSTART as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering Start:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wNumberingStart as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering Start:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_NUMBERINGSTYLE as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s0x%x\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering Style:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wNumberingStyle as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering Style:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_NUMBERINGTAB as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering Tab:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wNumberingStyle as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Numbering Tab:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_BORDER as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Border Space:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wBorderSpace as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Border Space:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_BORDER as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Border Width:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wBorderWidth as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Border Width:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    }
    if ((*pFmt).dwMask & (PFM_BORDER as DWORD)) != 0 {
        p = p.offset(sprintf(
            p,
            b"%-22s%u\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Borders:\0" as *const u8 as *const ::core::ffi::c_char,
            (*pFmt).wBorders as ::core::ffi::c_int,
        ) as isize);
    } else {
        p = p.offset(sprintf(
            p,
            b"%-22sN/A\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"Borders:\0" as *const u8 as *const ::core::ffi::c_char,
        ) as isize);
    };
}
#[no_mangle]
pub unsafe extern "C" fn editor_get_selection_paras(editor: *mut ME_TextEditor, para: *mut *mut ME_Paragraph, para_end: *mut *mut ME_Paragraph) {
    let mut pEndCursor: *mut ME_Cursor = (*editor).pCursors.add(1);
    *para = (*(*editor).pCursors.add(0)).para;
    *para_end = (*(*editor).pCursors.add(1)).para;
    if *para == *para_end {
        return;
    }
    if (**para_end).nCharOfs < (**para).nCharOfs {
        let mut tmp: *mut ME_Paragraph = *para;
        *para = *para_end;
        *para_end = tmp;
        pEndCursor = (*editor).pCursors.add(0);
    }
    if (*(*pEndCursor).run).nCharOfs == 0 && (*pEndCursor).nOffset == 0 {
        *para_end = para_prev(*para_end);
    }
}
#[no_mangle]
pub unsafe extern "C" fn editor_set_selection_para_fmt(mut editor: *mut ME_TextEditor, mut fmt: *const PARAFORMAT2) -> BOOL {
    let mut para: *mut ME_Paragraph = core::ptr::null_mut::<ME_Paragraph>();
    let mut para_end: *mut ME_Paragraph = core::ptr::null_mut::<ME_Paragraph>();
    editor_get_selection_paras(editor, core::ptr::addr_of_mut!(para), core::ptr::addr_of_mut!(para_end));
    loop {
        para_set_fmt(editor, para, fmt);
        if para == para_end {
            break;
        }
        para = para_next(para);
        if (1) == 0 {
            break;
        }
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn para_copy_fmt(para: *const ME_Paragraph, fmt: *mut PARAFORMAT2) {
    let size: UINT = (*fmt).cbSize;
    if (*fmt).cbSize as usize >= core::mem::size_of::<PARAFORMAT2>() {
        *fmt = (*para).fmt;
    } else {
        memcpy(
            fmt as *mut core::ffi::c_void,
            core::ptr::addr_of!((*para).fmt) as *const core::ffi::c_void,
            (*fmt).cbSize as usize,
        );
        (*fmt).dwMask &= PFM_ALL as DWORD;
    }
    (*fmt).cbSize = size;
}
#[no_mangle]
pub unsafe extern "C" fn editor_get_selection_para_fmt(editor: *mut ME_TextEditor, fmt: *mut PARAFORMAT2) {
    let mut para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut para_end: *mut ME_Paragraph = core::ptr::null_mut();

    if ((*fmt).cbSize as usize) < core::mem::size_of::<PARAFORMAT>() {
        (*fmt).dwMask = 0 as DWORD;
        return;
    }

    editor_get_selection_paras(editor, core::ptr::addr_of_mut!(para), core::ptr::addr_of_mut!(para_end));

    para_copy_fmt(para, fmt);

    /* Invalidate values that change across the selected paragraphs. */
    while para != para_end {
        para = para_next(para);

        // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wNumbering);
        if (*fmt).wNumbering != (*para).fmt.wNumbering {
            (*fmt).dwMask &= !((PFM_NUMBERING) as DWORD);
        }
        // CHECK_FIELD(COMMENT_TOKEN_ECHO____, dxStartIndent);
        if (*fmt).dxStartIndent != (*para).fmt.dxStartIndent {
            (*fmt).dwMask &= !((PFM_STARTINDENT) as DWORD);
        }
        // CHECK_FIELD(COMMENT_TOKEN_ECHO____, dxRightIndent);
        if (*fmt).dxRightIndent != (*para).fmt.dxRightIndent {
            (*fmt).dwMask &= !((PFM_RIGHTINDENT) as DWORD);
        }
        // CHECK_FIELD(COMMENT_TOKEN_ECHO____, dxOffset);
        if (*fmt).dxOffset != (*para).fmt.dxOffset {
            (*fmt).dwMask &= !((PFM_OFFSET) as DWORD);
        }
        // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wAlignment);
        if (*fmt).wAlignment != (*para).fmt.wAlignment {
            (*fmt).dwMask &= !((PFM_ALIGNMENT) as DWORD);
        }

        if ((*fmt).dwMask & (PFM_TABSTOPS as DWORD)) != 0 {
            if (*fmt).cTabCount != (*para).fmt.cTabCount
                || memcmp(
                    core::ptr::addr_of_mut!((*fmt).rgxTabs) as *const core::ffi::c_void,
                    core::ptr::addr_of_mut!((*para).fmt.rgxTabs) as *const core::ffi::c_void,
                    ((*para).fmt.cTabCount as usize)
                        .wrapping_mul(core::mem::size_of::<core::ffi::c_int>()),
                ) != 0
            {
                (*fmt).dwMask &= !((PFM_TABSTOPS) as DWORD);
            }
        }

        if (*fmt).cbSize as usize >= core::mem::size_of::<PARAFORMAT2>() {
            (*fmt).dwMask &= !((((*fmt).wEffects as core::ffi::c_int
                ^ (*para).fmt.wEffects as core::ffi::c_int)
                << 16) as DWORD);

            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, dySpaceBefore);
            if (*fmt).dySpaceBefore != (*para).fmt.dySpaceBefore {
                (*fmt).dwMask &= !((PFM_SPACEBEFORE) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, dySpaceAfter);
            if (*fmt).dySpaceAfter != (*para).fmt.dySpaceAfter {
                (*fmt).dwMask &= !((PFM_SPACEAFTER) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, dyLineSpacing);
            if (*fmt).dyLineSpacing != (*para).fmt.dyLineSpacing {
                (*fmt).dwMask &= !((PFM_LINESPACING) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, sStyle);
            if (*fmt).sStyle != (*para).fmt.sStyle {
                (*fmt).dwMask &= !((PFM_STYLE) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, bLineSpacingRule);
            if (*fmt).bLineSpacingRule != (*para).fmt.bLineSpacingRule {
                (*fmt).dwMask &= !((PFM_SPACEAFTER) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wShadingWeight);
            if (*fmt).wShadingWeight != (*para).fmt.wShadingWeight {
                (*fmt).dwMask &= !((PFM_SHADING) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wShadingStyle);
            if (*fmt).wShadingStyle != (*para).fmt.wShadingStyle {
                (*fmt).dwMask &= !((PFM_SHADING) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wNumberingStart);
            if (*fmt).wNumberingStart != (*para).fmt.wNumberingStart {
                (*fmt).dwMask &= !((PFM_NUMBERINGSTART) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wNumberingStyle);
            if (*fmt).wNumberingStyle != (*para).fmt.wNumberingStyle {
                (*fmt).dwMask &= !((PFM_NUMBERINGSTYLE) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wNumberingTab);
            if (*fmt).wNumberingTab != (*para).fmt.wNumberingTab {
                (*fmt).dwMask &= !((PFM_NUMBERINGTAB) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wBorderSpace);
            if (*fmt).wBorderSpace != (*para).fmt.wBorderSpace {
                (*fmt).dwMask &= !((PFM_BORDER) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wBorderWidth);
            if (*fmt).wBorderWidth != (*para).fmt.wBorderWidth {
                (*fmt).dwMask &= !((PFM_BORDER) as DWORD);
            }
            // CHECK_FIELD(COMMENT_TOKEN_ECHO____, wBorders);
            if (*fmt).wBorders != (*para).fmt.wBorders {
                (*fmt).dwMask &= !((PFM_BORDER) as DWORD);
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn editor_set_default_para_fmt(editor: *mut ME_TextEditor, pFmt: *mut PARAFORMAT2) {
    let mut host_fmt: *const PARAFORMAT2 = core::ptr::null();
    let mut hr: HRESULT = 0;
    ZeroMemory!(pFmt as *mut core::ffi::c_void, core::mem::size_of::<PARAFORMAT2>());
    (*pFmt).cbSize = core::mem::size_of::<PARAFORMAT2>() as UINT;
    (*pFmt).dwMask = PFM_ALL2;
    (*pFmt).wAlignment = (PFA_LEFT as u16);
    (*pFmt).sStyle = -(1) as SHORT;
    (*pFmt).bOutlineLevel = (TRUE as u8);
    hr = ITextHost_TxGetParaFormat!(
        (*editor).texthost,
        core::ptr::addr_of_mut!(host_fmt) as *mut *const PARAFORMAT,
    );
    if hr >= 0 {
        /* Just use the alignment for now */
        if (*host_fmt).dwMask & PFM_ALIGNMENT != 0 {
            (*pFmt).wAlignment = (*host_fmt).wAlignment;
        }
        ITextHost_OnTxParaFormatChange!((*editor).texthost, pFmt as *mut PARAFORMAT);
    }
}
