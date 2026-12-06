use crate::riched20::context::ME_DestroyContext;
use crate::riched20::list::ME_DestroyDisplayItem;
use crate::riched20::list::ME_DumpDocument;
use crate::riched20::list::ME_FindItemFwd;
use crate::riched20::context::ME_InitContext;
use crate::riched20::list::ME_InsertBefore;
use crate::riched20::list::ME_MakeDI;
use crate::riched20::list::ME_Remove;
use crate::riched20::para::para_first_run;
use crate::riched20::para::para_mark_add;
use crate::riched20::para::para_mark_remove;
use crate::riched20::para::para_mark_rewrap;
use crate::riched20::para::para_next;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_8D71B3FAAB82: [u16; 2] = [0x0020u16, 0x0000];

use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn cursor_next_run(cursor: *mut ME_Cursor, all_para: BOOL) -> BOOL {
    let mut p: *mut ME_DisplayItem = (*run_get_di((*cursor).run)).next as *mut ME_DisplayItem;
    while (*p).type_ as ::core::ffi::c_uint != diTextEnd as ::core::ffi::c_uint {
        if (*p).type_ as ::core::ffi::c_uint == diParagraph as ::core::ffi::c_uint && all_para == 0 {
            return (FALSE) as BOOL;
        } else if (*p).type_ as ::core::ffi::c_uint == diRun as ::core::ffi::c_uint {
            (*cursor).run = core::ptr::addr_of_mut!((*p).member.run);
            (*cursor).para = (*(*cursor).run).para as *mut ME_Paragraph;
            (*cursor).nOffset = 0;
            return (TRUE) as BOOL;
        }
        p = (*p).next as *mut ME_DisplayItem;
    }
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cursor_prev_run(cursor: *mut ME_Cursor, all_para: BOOL) -> BOOL {
    let mut p: *mut ME_DisplayItem = (*run_get_di((*cursor).run)).prev as *mut ME_DisplayItem;
    while (*p).type_ as ::core::ffi::c_uint
        != diTextStart as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*p).type_ as ::core::ffi::c_uint
            == diParagraph as ::core::ffi::c_int as ::core::ffi::c_uint
            && all_para == 0
        {
            return (FALSE) as BOOL;
        } else if (*p).type_ as ::core::ffi::c_uint
            == diRun as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*cursor).run = &raw mut (*p).member.run;
            (*cursor).para = (*(*cursor).run).para as *mut ME_Paragraph;
            (*cursor).nOffset = 0;
            return (TRUE) as BOOL;
        }
        p = (*p).prev as *mut ME_DisplayItem;
    }
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn run_next(run: *mut ME_Run) -> *mut ME_Run {
    let mut cursor: ME_Cursor = core::mem::zeroed();
    cursor.run = run;
    cursor.para = (*run).para;
    cursor.nOffset = 0;

    if cursor_next_run(core::ptr::addr_of_mut!(cursor), (FALSE) as BOOL) != 0 {
        return cursor.run;
    }

    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn run_prev(mut run: *mut ME_Run) -> *mut ME_Run {
    let mut cursor: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut::<ME_Paragraph>(),
        run: core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    cursor.run = run;
    cursor.para = (*run).para;
    cursor.nOffset = 0;
    if cursor_prev_run(core::ptr::addr_of_mut!(cursor), (FALSE) as BOOL) != 0 {
        return cursor.run;
    }
    return core::ptr::null_mut::<ME_Run>();
}
#[no_mangle]
pub unsafe extern "C" fn run_next_all_paras(run: *mut ME_Run) -> *mut ME_Run {
    let mut cursor: ME_Cursor = core::mem::zeroed();

    cursor.run = run;
    cursor.para = (*run).para as *mut ME_Paragraph;
    cursor.nOffset = 0;

    if cursor_next_run(core::ptr::addr_of_mut!(cursor), (TRUE) as BOOL) != 0 {
        return cursor.run;
    }

    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn run_prev_all_paras(mut run: *mut ME_Run) -> *mut ME_Run {
    let mut cursor: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };

    cursor.run = run;
    cursor.para = (*run).para;
    cursor.nOffset = 0;

    if cursor_prev_run(core::ptr::addr_of_mut!(cursor), (TRUE) as BOOL) != 0 {
        return cursor.run;
    }

    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn ME_CanJoinRuns(run1: *const ME_Run, run2: *const ME_Run) -> BOOL {
    if (((*run1).nFlags | (*run2).nFlags) & (MERF_NOJOIN as i32)) != 0 {
        return (FALSE) as BOOL;
    }
    if (*run1).style != (*run2).style {
        return (FALSE) as BOOL;
    }
    if ((*run1).nFlags & (MERF_STYLEFLAGS as i32)) != ((*run2).nFlags & (MERF_STYLEFLAGS as i32)) {
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn editor_propagate_char_ofs(editor: *mut ME_TextEditor, mut para: *mut ME_Paragraph, mut run: *mut ME_Run, shift: ::core::ffi::c_int) {
    if !((para.is_null() as i32) ^ (run.is_null() as i32) != 0) {
        _assert(
            b"!para ^ !run\0".as_ptr() as *const i8,
            b"dll/win32/riched20/run.c\0".as_ptr() as *const i8,
            149 as u32,
        );
    }

    if !run.is_null() {
        para = para_next((*run).para as *mut ME_Paragraph);
        loop {
            (*run).nCharOfs += shift;
            run = run_next(run);
            if run.is_null() {
                break;
            }
        }
    }

    loop {
        /* update position in marked tree, if added */
        if (*para).nFlags & (MEPF_REWRAP as i32) != 0 {
            para_mark_remove(editor, para);
        }
        (*para).nCharOfs += shift;
        if (*para).nFlags & (MEPF_REWRAP as i32) != 0 {
            para_mark_add(editor, para);
        }
        para = para_next(para);
        if para.is_null() {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_CheckCharOffsets(editor: *mut ME_TextEditor) {
    let mut p: *mut ME_DisplayItem = (*(*editor).pBuffer).pFirst;
    let mut ofs: ::core::ffi::c_int = 0;
    let mut ofsp: ::core::ffi::c_int = 0;

    if ((TRACE_ON!(__wine_dbch_richedit_check)) == 0) {
        return;
    }

    WINE_TRACE_!(__wine_dbch_richedit_check,b"Checking begin\n\0".as_ptr() as *const ::core::ffi::c_char);
    if ((TRACE_ON!(__wine_dbch_richedit_lists)) != 0) {
        WINE_TRACE_!(__wine_dbch_richedit_lists,b"---\n\0".as_ptr() as *const ::core::ffi::c_char);
        ME_DumpDocument((*editor).pBuffer);
    }
    loop {
        p = ME_FindItemFwd(p, diRunOrParagraphOrEnd);
        match (*p).type_ as ::core::ffi::c_uint {
            // diTextEnd
            6 => {
                WINE_TRACE_!(__wine_dbch_richedit_check,
                    b"tend, real ofsp = %d, counted = %d\n\0".as_ptr() as *const ::core::ffi::c_char,
                    (*p).member.para.nCharOfs,
                    ofsp + ofs,
                );
                assert!(ofsp + ofs == (*p).member.para.nCharOfs);
                WINE_TRACE_!(__wine_dbch_richedit_check,b"Checking finished\n\0".as_ptr() as *const ::core::ffi::c_char);
                return;
            }
            // diParagraph
            2 => {
                WINE_TRACE_!(__wine_dbch_richedit_check,
                    b"para, real ofsp = %d, counted = %d\n\0".as_ptr() as *const ::core::ffi::c_char,
                    (*p).member.para.nCharOfs,
                    ofsp + ofs,
                );
                assert!(ofsp + ofs == (*p).member.para.nCharOfs);
                ofsp = (*p).member.para.nCharOfs;
                ofs = 0;
            }
            // diRun
            4 => {
                WINE_TRACE_!(__wine_dbch_richedit_check,
                    b"run, real ofs = %d (+ofsp = %d), counted = %d, len = %d, txt = %s, flags=%08x, fx&mask = %08lx\n\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    (*p).member.run.nCharOfs,
                    (*p).member.run.nCharOfs + ofsp,
                    ofsp + ofs,
                    (*p).member.run.len,
                    debugstr_run(core::ptr::addr_of_mut!((*p).member.run)),
                    (*p).member.run.nFlags,
                    (*(*p).member.run.style).fmt.dwMask & (*(*p).member.run.style).fmt.dwEffects,
                );
                assert!(ofs == (*p).member.run.nCharOfs);
                assert!((((*p).member.run.len) != 0));
                ofs += (*p).member.run.len;
            }
            // diCell
            3 => {
                WINE_TRACE_!(__wine_dbch_richedit_check,b"cell\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            _ => {
                assert!(false);
            }
        }
        if (1) == 0 {
            break;
        }
    }
    WINE_TRACE_!(__wine_dbch_richedit_check,b"Checking finished\n\0".as_ptr() as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn run_char_ofs(run: *mut ME_Run, ofs: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return (*(*run).para).nCharOfs + (*run).nCharOfs + ofs;
}
#[no_mangle]
pub unsafe extern "C" fn cursor_from_char_ofs(editor: *mut ME_TextEditor, mut char_ofs: ::core::ffi::c_int, cursor: *mut ME_Cursor) {
    let mut para: *mut ME_Paragraph;
    let mut run: *mut ME_Run;

    char_ofs = min!(max!(char_ofs, 0), ME_GetTextLength(editor));

    /* Find the paragraph at the offset. */
    para = editor_first_para(editor);
    while (*para_next(para)).nCharOfs <= char_ofs {
        para = para_next(para);
    }

    char_ofs -= (*para).nCharOfs;

    /* Find the run at the offset. */
    run = para_first_run(para);
    while !(run_next(run)).is_null() && (*run_next(run)).nCharOfs <= char_ofs {
        run = run_next(run);
    }

    char_ofs -= (*run).nCharOfs;

    (*cursor).para = para;
    (*cursor).run = run;
    (*cursor).nOffset = char_ofs;
}
#[no_mangle]
pub unsafe extern "C" fn run_join(editor: *mut ME_TextEditor, run: *mut ME_Run) {
    let next: *mut ME_Run = run_next(run);
    let mut i: i32 = 0;

    assert!(!run.is_null());
    assert!((*run).nCharOfs != -1);
    para_mark_rewrap(editor, (*run).para as *mut ME_Paragraph);

    /* Update all cursors so that they don't contain the soon deleted run */
    i = 0;
    while i < (*editor).nCursors {
        if (*(*editor).pCursors.offset(i as isize)).run == next {
            (*(*editor).pCursors.offset(i as isize)).run = run;
            (*(*editor).pCursors.offset(i as isize)).nOffset += (*run).len;
        }
        i += 1;
    }

    (*run).len += (*next).len;
    ME_Remove(run_get_di(next));
    ME_DestroyDisplayItem(run_get_di(next));
    ME_UpdateRunFlags(editor, run);
    ME_CheckCharOffsets(editor);
}
#[no_mangle]
pub unsafe extern "C" fn run_split(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) -> *mut ME_Run {
    let mut run: *mut ME_Run = (*cursor).run;
    let mut new_run: *mut ME_Run = core::ptr::null_mut();
    let mut i: i32;
    let mut nOffset: i32 = (*cursor).nOffset;

    assert!(((*run).nFlags & (MERF_NONTEXT as i32)) == 0);

    new_run = run_create((*run).style, (*run).nFlags & MERF_SPLITMASK as ::core::ffi::c_int);
    (*new_run).nCharOfs = (*run).nCharOfs + nOffset;
    (*new_run).len = (*run).len - nOffset;
    (*new_run).para = (*run).para;
    (*run).len = nOffset;
    (*cursor).run = new_run;
    (*cursor).nOffset = 0;

    ME_InsertBefore(
        (*run_get_di(run)).next as *mut ME_DisplayItem,
        run_get_di(new_run),
    );

    ME_UpdateRunFlags(editor, run);
    ME_UpdateRunFlags(editor, new_run);
    i = 0;
    while i < (*editor).nCursors {
        if (*(*editor).pCursors.offset(i as isize)).run == run
            && (*(*editor).pCursors.offset(i as isize)).nOffset >= nOffset
        {
            let fresh16 = &mut (*(*editor).pCursors.offset(i as isize)).run;
            *fresh16 = new_run;
            (*(*editor).pCursors.offset(i as isize)).nOffset -= nOffset;
        }
        i += 1;
    }
    para_mark_rewrap(editor, (*run).para as *mut ME_Paragraph);
    return run;
}
#[no_mangle]
pub unsafe extern "C" fn run_create(
    s: *mut ME_Style,
    flags: ::core::ffi::c_int,
) -> *mut ME_Run {
    let item: *mut ME_DisplayItem = ME_MakeDI(diRun);
    let run: *mut ME_Run = core::ptr::addr_of_mut!((*item).member.run);

    if item.is_null() {
        return core::ptr::null_mut();
    }

    ME_AddRefStyle(s);
    (*run).style = s;
    (*run).reobj = core::ptr::null_mut();
    (*run).nFlags = flags;
    (*run).nCharOfs = -(1);
    (*run).len = 0;
    (*run).para = core::ptr::null_mut();
    (*run).num_glyphs = 0;
    (*run).max_glyphs = 0;
    (*run).glyphs = core::ptr::null_mut();
    (*run).vis_attrs = core::ptr::null_mut();
    (*run).advances = core::ptr::null_mut();
    (*run).offsets = core::ptr::null_mut();
    (*run).max_clusters = 0;
    (*run).clusters = core::ptr::null_mut();
    return run;
}
#[no_mangle]
pub unsafe extern "C" fn run_insert(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor, style: *mut ME_Style, str: *const WCHAR, len: ::core::ffi::c_int, flags: ::core::ffi::c_int) -> *mut ME_Run {
    let mut insert_before: *mut ME_Run = (*cursor).run;
    let mut run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
    let mut prev: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
    if (*cursor).nOffset != 0 {
        if (*cursor).nOffset == (*insert_before).len {
            insert_before = run_next_all_paras(insert_before);
            if insert_before.is_null() {
                insert_before = (*cursor).run;
            }
        } else {
            run_split(editor, cursor);
            insert_before = (*cursor).run;
        }
    }
    add_undo_delete_run(
        editor,
        (*(*insert_before).para).nCharOfs + (*insert_before).nCharOfs,
        len,
    );
    run = run_create(style, flags);
    (*run).nCharOfs = (*insert_before).nCharOfs;
    (*run).len = len;
    (*run).para = (*insert_before).para;
    ME_InsertString((*(*run).para).text, (*run).nCharOfs, str, len);
    ME_InsertBefore(
        run_get_di(insert_before),
        run_get_di(run),
    );
    WINE_TRACE!("Shift length:%d\n", len);
    editor_propagate_char_ofs(
        editor,
        ::core::ptr::null_mut::<ME_Paragraph>(),
        insert_before,
        len,
    );
    para_mark_rewrap(editor, (*insert_before).para as *mut ME_Paragraph);

    /* Move any cursors that were at the end of the previous run to the end of the inserted run */
    prev = run_prev_all_paras(run);
    if !prev.is_null() {
        let mut i: ::core::ffi::c_int = 0;
        while i < (*editor).nCursors {
            if (*(*editor).pCursors.offset(i as isize)).run == prev
                && (*(*editor).pCursors.offset(i as isize)).nOffset == (*prev).len
            {
                (*(*editor).pCursors.offset(i as isize)).run = run;
                (*(*editor).pCursors.offset(i as isize)).nOffset = len;
            }
            i += 1;
        }
    }
    return run;
}

unsafe extern "C" fn run_is_splittable(run: *const ME_Run) -> BOOL {
    let mut str: *mut WCHAR = get_text(run, 0);
    let mut p: *mut WCHAR = core::ptr::null_mut();
    let mut i: i32 = 0;
    let mut found_ink: BOOL = (FALSE as i32);
    i = 0;
    p = str;
    while i < (*run).len {
        if ME_IsWSpace(*p) != 0 {
            if found_ink != 0 {
                return (TRUE) as BOOL;
            }
        } else {
            found_ink = (TRUE as i32);
        }
        i += 1;
        p = p.offset(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn run_is_entirely_ws(run: *const ME_Run) -> BOOL {
    let mut str: *mut WCHAR = get_text(run, 0);
    let mut p: *mut WCHAR;
    let mut i: core::ffi::c_int;

    i = 0;
    p = str;
    while i < (*run).len {
        if ME_IsWSpace(*p) == 0 {
            return (FALSE) as BOOL;
        }
        i += 1;
        p = p.offset(1);
    }

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_UpdateRunFlags(editor: *mut ME_TextEditor, run: *mut ME_Run) {
    assert!((*run).nCharOfs >= 0);

    if RUN_IS_HIDDEN!(run) != false || ((*run).nFlags & (MERF_TABLESTART as i32)) != 0 {
        (*run).nFlags |= (MERF_HIDDEN as i32);
    } else {
        (*run).nFlags &= (!MERF_HIDDEN as ::core::ffi::c_int) as i32;
    }

    if run_is_splittable(run) != 0 {
        (*run).nFlags |= (MERF_SPLITTABLE as i32);
    } else {
        (*run).nFlags &= (!MERF_SPLITTABLE as ::core::ffi::c_int) as i32;
    }

    if ((*run).nFlags & (MERF_NOTEXT as i32)) == 0 {
        if run_is_entirely_ws(run) != 0 {
            (*run).nFlags |= (MERF_WHITESPACE as ::core::ffi::c_int | MERF_STARTWHITE as ::core::ffi::c_int | MERF_ENDWHITE as ::core::ffi::c_int) as i32;
        } else {
            (*run).nFlags &= (!MERF_WHITESPACE as ::core::ffi::c_int) as i32;

            if ME_IsWSpace(*get_text(run, 0)) != 0 {
                (*run).nFlags |= (MERF_STARTWHITE as i32);
            } else {
                (*run).nFlags &= (!MERF_STARTWHITE as ::core::ffi::c_int) as i32;
            }

            if ME_IsWSpace(*get_text(run, (*run).len - 1)) != 0 {
                (*run).nFlags |= (MERF_ENDWHITE as i32);
            } else {
                (*run).nFlags &= (!MERF_ENDWHITE as ::core::ffi::c_int) as i32;
            }
        }
    } else {
        (*run).nFlags &= (!(MERF_WHITESPACE as ::core::ffi::c_int | MERF_STARTWHITE as ::core::ffi::c_int | MERF_ENDWHITE as ::core::ffi::c_int)) as i32;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_CharFromPointContext(mut c: *mut ME_Context, mut cx: ::core::ffi::c_int, mut run: *mut ME_Run, mut closest: BOOL, mut visual_order: BOOL) -> ::core::ffi::c_int {
    let mut mask_text: *mut ME_String = ::core::ptr::null_mut::<ME_String>();
    let mut str: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut fit: ::core::ffi::c_int = 0;
    let mut sz: SIZE = tagSIZE { cx: 0, cy: 0 };
    let mut sz2: SIZE = tagSIZE { cx: 0, cy: 0 };
    let mut sz3: SIZE = tagSIZE { cx: 0, cy: 0 };
    if (*run).len == 0 || cx <= 0 {
        return 0;
    }
    if (*run).nFlags & (MERF_TAB as ::core::ffi::c_int | MERF_ENDCELL as ::core::ffi::c_int) != 0 {
        if closest == 0 || cx < (*run).nWidth / 2 {
            return 0;
        }
        return 1;
    }
    if (*run).nFlags & (MERF_GRAPHICS as i32) != 0 {
        let mut sz_0: SIZE = tagSIZE { cx: 0, cy: 0 };
        ME_GetOLEObjectSize(c, run, &raw mut sz_0);
        if closest == 0 || (cx as LONG) < sz_0.cx / 2 {
            return 0;
        }
        return 1;
    }
    if (*(*run).para).nFlags & (MEPF_COMPLEX as i32) != 0 {
        let mut cp: ::core::ffi::c_int = 0;
        let mut trailing: ::core::ffi::c_int = 0;
        if visual_order != 0 && (*run).script_analysis.fRTL() as ::core::ffi::c_int != 0 {
            cx = (*run).nWidth - cx - 1;
        }
        ScriptXtoCP(
            cx,
            (*run).len,
            (*run).num_glyphs,
            (*run).clusters,
            (*run).vis_attrs,
            (*run).advances,
            &raw mut (*run).script_analysis,
            &raw mut cp,
            &raw mut trailing,
        );
        WINE_TRACE!("x %d cp %d trailing %d (run width %d) rtl %d log order %d\n", cx, cp, trailing, (*run).nWidth, (*run).script_analysis.fRTL() as ::core::ffi::c_int, (*run).script_analysis.fLogicalOrder() as ::core::ffi::c_int);
        return if closest != 0 { cp + trailing } else { cp };
    }
    if (*(*c).editor).password_char != 0 {
        mask_text = ME_MakeStringR((*(*c).editor).password_char, (*run).len);
        str = (*mask_text).szData;
    } else {
        str = get_text(run, 0);
    }
    select_style(c, (*run).style);
    GetTextExtentExPointW(
        (*c).hDC,
        str as LPCWSTR,
        (*run).len,
        cx,
        &raw mut fit,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        &raw mut sz,
    );
    if closest != 0 && fit != (*run).len {
        GetTextExtentPoint32W((*c).hDC, str as LPCWSTR, fit, &raw mut sz2);
        GetTextExtentPoint32W(
            (*c).hDC,
            str as LPCWSTR,
            fit + 1,
            &raw mut sz3,
        );
        if cx as LONG >= (sz2.cx + sz3.cx) / 2 {
            fit = fit + 1;
        }
    }
    ME_DestroyString(mask_text);
    return fit;
}
#[no_mangle]
pub unsafe extern "C" fn ME_CharFromPoint(editor: *mut ME_TextEditor, cx: ::core::ffi::c_int, run: *mut ME_Run, closest: BOOL, visual_order: BOOL) -> ::core::ffi::c_int {
    let mut c: ME_Context = core::mem::zeroed();
    let mut ret: i32;
    let hdc: HDC = ITextHost_TxGetDC!((*editor).texthost);

    ME_InitContext(core::ptr::addr_of_mut!(c), editor, hdc);
    ret = ME_CharFromPointContext(core::ptr::addr_of_mut!(c), cx, run, closest, visual_order);
    ME_DestroyContext(core::ptr::addr_of_mut!(c));
    ITextHost_TxReleaseDC!((*editor).texthost, hdc);
    return ret;
}

unsafe extern "C" fn ME_GetTextExtent(c: *mut ME_Context, szText: LPCWSTR, nChars: i32, s: *mut ME_Style, size: *mut SIZE) {
    if !(*c).hDC.is_null() {
        select_style(c, s);
        GetTextExtentPoint32W((*c).hDC, szText, nChars, size);
    } else {
        (*size).cx = 0;
        (*size).cy = 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_PointFromCharContext(c: *mut ME_Context, pRun: *mut ME_Run, mut nOffset: ::core::ffi::c_int, visual_order: BOOL) -> ::core::ffi::c_int {
    let mut size: SIZE = SIZE { cx: 0, cy: 0 };
    let mut mask_text: *mut ME_String = ::core::ptr::null_mut::<ME_String>();
    let mut str: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    if (*pRun).nFlags & (MERF_GRAPHICS as i32) != 0 {
        if nOffset != 0 {
            ME_GetOLEObjectSize(c, pRun, &raw mut size);
        }
        return (nOffset != 0) as ::core::ffi::c_int;
    } else if (*pRun).nFlags & (MERF_ENDPARA as i32) != 0 {
        nOffset = 0;
    }
    if (*(*pRun).para).nFlags & (MEPF_COMPLEX as i32) != 0 {
        let mut x: ::core::ffi::c_int = 0;
        ScriptCPtoX(
            nOffset,
            (FALSE) as BOOL,
            (*pRun).len,
            (*pRun).num_glyphs,
            (*pRun).clusters,
            (*pRun).vis_attrs,
            (*pRun).advances,
            &raw mut (*pRun).script_analysis,
            &raw mut x,
        );
        if visual_order != 0 && (*pRun).script_analysis.fRTL() as ::core::ffi::c_int != 0 {
            x = (*pRun).nWidth - x - 1;
        }
        return x;
    }
    if (*(*c).editor).password_char != 0 {
        mask_text = ME_MakeStringR((*(*c).editor).password_char, (*pRun).len);
        str = (*mask_text).szData;
    } else {
        str = get_text(pRun, 0);
    }
    ME_GetTextExtent(c, str as LPCWSTR, nOffset, (*pRun).style, &raw mut size);
    ME_DestroyString(mask_text);
    return size.cx as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ME_PointFromChar(editor: *mut ME_TextEditor, pRun: *mut ME_Run, nOffset: ::core::ffi::c_int, visual_order: BOOL) -> ::core::ffi::c_int {
    let mut c: ME_Context = core::mem::zeroed();
    let mut ret: ::core::ffi::c_int;
    let hdc: HDC = ITextHost_TxGetDC!((*editor).texthost);

    ME_InitContext(core::ptr::addr_of_mut!(c), editor, hdc);
    ret = ME_PointFromCharContext(core::ptr::addr_of_mut!(c), pRun, nOffset, visual_order);
    ME_DestroyContext(core::ptr::addr_of_mut!(c));
    ITextHost_TxReleaseDC!((*editor).texthost, hdc);

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetRunSizeCommon(c: *mut ME_Context, para: *const ME_Paragraph, run: *mut ME_Run, mut nLen: ::core::ffi::c_int, startx: ::core::ffi::c_int, pAscent: *mut ::core::ffi::c_int, pDescent: *mut ::core::ffi::c_int) -> SIZE {
  let mut size: SIZE = core::mem::zeroed();

  nLen = min!(nLen, (*run).len);

  if (*run).nFlags & (MERF_ENDPARA as i32) != 0
  {
      nLen = min!(nLen, 1);
      ME_GetTextExtent(c, RUSTCONV_WSTR_8D71B3FAAB82.as_ptr(), nLen, (*run).style, core::ptr::addr_of_mut!(size));
  }
  else if (*para).nFlags & (MEPF_COMPLEX as i32) != 0
  {
      size.cx = (*run).nWidth as LONG;
  }
  else if (*(*c).editor).password_char != 0
  {
    let szMasked: *mut ME_String = ME_MakeStringR((*(*c).editor).password_char, nLen);
    ME_GetTextExtent(c, (*szMasked).szData as LPCWSTR, nLen, (*run).style, core::ptr::addr_of_mut!(size));
    ME_DestroyString(szMasked);
  }
  else
  {
    ME_GetTextExtent(c, get_text(run, 0) as LPCWSTR, nLen, (*run).style, core::ptr::addr_of_mut!(size));
  }
  *pAscent = (*(*run).style).tm.tmAscent as i32;
  *pDescent = (*(*run).style).tm.tmDescent as i32;
  size.cy = (*pAscent + *pDescent) as LONG;

  if (*run).nFlags & (MERF_TAB as i32) != 0
  {
    let mut pos: i32 = 0;
    let mut i: i32 = 0;
    let mut ppos: i32 = 0;
    let mut shift: i32 = 0;
    let pFmt: *const PARAFORMAT2 = core::ptr::addr_of!((*para).fmt);

    if (*(*c).editor).bEmulateVersion10() != 0 && /* v1.0 - 3.0 */
        ((*pFmt).dwMask & PFM_TABLE) != 0 && ((*pFmt).wEffects as i32 & (PFE_TABLE as i32)) != 0
    {
      /* The horizontal gap shifts the tab positions to leave the gap. */
      shift = (*pFmt).dxOffset * 2;
    }
    loop {
      if i < (*pFmt).cTabCount as i32
      {
        /* Only one side of the horizontal gap is needed at the end of
         * the table row. */
        if i == (*pFmt).cTabCount as i32 - 1
        {
          shift = shift >> 1;
        }
        pos = shift + ((*pFmt).rgxTabs[i as usize] & 0x00FFFFFF);
        i += 1;
      }
      else
      {
        pos += (lDefaultTab - ((pos % (lDefaultTab as i32))) as u32) as i32;
      }
      ppos = ME_twips2pointsX(c, pos);
      if ppos > startx + (*run).pt.x {
        size.cx = ppos - startx - (*run).pt.x;
        break;
      }
      if (1) == 0 {
        break;
      }
    }
    size.cy = (*pAscent + *pDescent) as LONG;
    return size;
  }
  if (*run).nFlags & (MERF_GRAPHICS as i32) != 0
  {
    ME_GetOLEObjectSize(c, run, core::ptr::addr_of_mut!(size));
    if size.cy > *pAscent as LONG
    {
      *pAscent = size.cy as i32;
    }
    /* descent is unchanged */
    return size;
  }
  return size;
}
#[no_mangle]
pub unsafe extern "C" fn ME_SetSelectionCharFormat(editor: *mut ME_TextEditor, pFmt: *mut CHARFORMAT2W) {
    if ME_IsSelection(editor) == 0 {
        let mut s: *mut ME_Style;
        if (*(*editor).pBuffer).pCharStyle.is_null() {
            (*(*editor).pBuffer).pCharStyle = style_get_insert_style(editor, (*editor).pCursors);
        }
        s = ME_ApplyStyle(editor, (*(*editor).pBuffer).pCharStyle, pFmt);
        ME_ReleaseStyle((*(*editor).pBuffer).pCharStyle);
        (*(*editor).pBuffer).pCharStyle = s;
    } else {
        let mut from: *mut ME_Cursor = core::ptr::null_mut();
        let mut to: *mut ME_Cursor = core::ptr::null_mut();
        ME_GetSelection(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));
        ME_SetCharFormat(editor, from, to, pFmt);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_SetCharFormat(editor: *mut ME_TextEditor, start: *mut ME_Cursor, end: *mut ME_Cursor, fmt: *mut CHARFORMAT2W) {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut start_run: *mut ME_Run = (*start).run;
    let mut end_run: *mut ME_Run = core::ptr::null_mut();

    if !end.is_null() && (*start).run == (*end).run && (*start).nOffset == (*end).nOffset {
        return;
    }

    if (*start).nOffset == (*(*start).run).len {
        start_run = run_next_all_paras((*start).run);
    } else if (*start).nOffset != 0 {
        /* run_split() may or may not update the cursors, depending on whether they
         * are selection cursors, but we need to make sure they are valid. */
        let split_offset: core::ffi::c_int = (*start).nOffset;
        let split_run: *mut ME_Run = run_split(editor, start);
        start_run = (*start).run;
        if !end.is_null() && (*end).run == split_run {
            (*end).run = (*start).run;
            (*end).nOffset -= split_offset;
        }
    }

    if !end.is_null() {
        if (*end).nOffset == (*(*end).run).len {
            end_run = run_next_all_paras((*end).run);
        } else {
            if (*end).nOffset != 0 {
                run_split(editor, end);
            }
            end_run = (*end).run;
        }
    }

    run = start_run;
    while run != end_run {
        let new_style: *mut ME_Style = ME_ApplyStyle(editor, (*run).style, fmt);
        let para: *mut ME_Paragraph = (*run).para as *mut ME_Paragraph;

        add_undo_set_char_fmt(
            editor,
            (*para).nCharOfs + (*run).nCharOfs,
            (*run).len,
            core::ptr::addr_of_mut!((*(*run).style).fmt),
        );
        ME_ReleaseStyle((*run).style);
        (*run).style = new_style;

        /* The para numbering style depends on the eop style */
        if ((*run).nFlags & (MERF_ENDPARA as i32)) != 0 && !(*para).para_num.style.is_null() {
            ME_ReleaseStyle((*para).para_num.style);
            (*para).para_num.style = core::ptr::null_mut();
        }
        para_mark_rewrap(editor, para);

        run = run_next_all_paras(run);
    }
}

unsafe extern "C" fn run_copy_char_fmt(run: *mut ME_Run, fmt: *mut CHARFORMAT2W) {
    ME_CopyCharFormat(fmt, core::ptr::addr_of_mut!((*(*run).style).fmt));
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetDefaultCharFormat(editor: *mut ME_TextEditor, pFmt: *mut CHARFORMAT2W) {
    ME_CopyCharFormat(pFmt, core::ptr::addr_of_mut!((*(*(*editor).pBuffer).pDefaultStyle).fmt));
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetSelectionCharFormat(editor: *mut ME_TextEditor, pFmt: *mut CHARFORMAT2W) {
    let mut from: *mut ME_Cursor = core::ptr::null_mut();
    let mut to: *mut ME_Cursor = core::ptr::null_mut();
    if ME_IsSelection(editor) == 0 && !(*(*editor).pBuffer).pCharStyle.is_null() {
        ME_CopyCharFormat(pFmt, core::ptr::addr_of_mut!((*(*(*editor).pBuffer).pCharStyle).fmt));
        return;
    }
    ME_GetSelection(editor, core::ptr::addr_of_mut!(from), core::ptr::addr_of_mut!(to));
    ME_GetCharFormat(editor, from, to, pFmt);
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetCharFormat(editor: *mut ME_TextEditor, from: *const ME_Cursor, to: *const ME_Cursor, fmt: *mut CHARFORMAT2W) {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut run_end: *mut ME_Run = core::ptr::null_mut();
    let mut prev_run: *mut ME_Run = core::ptr::null_mut();
    let mut tmp: CHARFORMAT2W = core::mem::zeroed();

    run = (*from).run;
    /* special case - if selection is empty, take previous char's formatting */
    if (*from).run == (*to).run && (*from).nOffset == (*to).nOffset {
        if (*from).nOffset == 0 {
            prev_run = run_prev(run);
            if !prev_run.is_null() {
                run = prev_run;
            }
        }
        run_copy_char_fmt(run, fmt);
        return;
    }

    run_end = (*to).run;
    if (*to).nOffset == 0 {
        run_end = run_prev_all_paras(run_end);
    }

    run_copy_char_fmt(run, fmt);

    if run == run_end {
        return;
    }

    loop {
        /* FIXME add more style feature comparisons */
        let dwAttribs: DWORD = (CFM_SIZE as DWORD)
            | (CFM_FACE as DWORD)
            | (CFM_COLOR as DWORD)
            | (CFM_UNDERLINETYPE as DWORD);
        let dwEffects: DWORD = (CFM_BOLD as DWORD)
            | (CFM_ITALIC as DWORD)
            | (CFM_UNDERLINE as DWORD)
            | (CFM_STRIKEOUT as DWORD)
            | (CFM_PROTECTED as DWORD)
            | (CFM_LINK as DWORD)
            | (CFM_SUPERSCRIPT as DWORD);

        run = run_next_all_paras(run);

        memset(
            core::ptr::addr_of_mut!(tmp) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            core::mem::size_of::<CHARFORMAT2W>() as size_t,
        );
        tmp.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
        run_copy_char_fmt(run, core::ptr::addr_of_mut!(tmp));

        assert!(((((tmp.dwMask & dwAttribs) == dwAttribs) as ::core::ffi::c_int) != 0));

        /* reset flags that differ */
        if ((*fmt).dwMask & (CFM_FACE as DWORD)) != 0 {
            if (tmp.dwMask & (CFM_FACE as DWORD)) == 0 {
                (*fmt).dwMask &= !(CFM_FACE as DWORD);
            } else if wcscmp(
                core::ptr::addr_of_mut!((*fmt).szFaceName) as *mut WCHAR,
                core::ptr::addr_of_mut!(tmp.szFaceName) as *mut WCHAR,
            ) != 0
                || (*fmt).bPitchAndFamily as ::core::ffi::c_int
                    != tmp.bPitchAndFamily as ::core::ffi::c_int
            {
                (*fmt).dwMask &= !(CFM_FACE as DWORD);
            }
        }
        if (*fmt).yHeight != tmp.yHeight {
            (*fmt).dwMask &= !(CFM_SIZE as DWORD);
        }
        if (*fmt).bUnderlineType as ::core::ffi::c_int != tmp.bUnderlineType as ::core::ffi::c_int {
            (*fmt).dwMask &= !(CFM_UNDERLINETYPE as DWORD);
        }
        if ((*fmt).dwMask & (CFM_COLOR as DWORD)) != 0 {
            if !(((*fmt).dwEffects & (CFE_AUTOCOLOR as DWORD))
                & (tmp.dwEffects & (CFE_AUTOCOLOR as DWORD)))
                != 0
            {
                if (*fmt).crTextColor != tmp.crTextColor {
                    (*fmt).dwMask &= !(CFM_COLOR as DWORD);
                }
            }
        }

        (*fmt).dwMask &= !(((*fmt).dwEffects ^ tmp.dwEffects) & dwEffects);
        (*fmt).dwEffects = tmp.dwEffects;

        if !(run != run_end) {
            break;
        }
    }
}
