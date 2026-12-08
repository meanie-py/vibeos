use crate::riched20::string::ME_CallWordBreakProc;
use crate::riched20::run::ME_CharFromPoint;
use crate::riched20::run::ME_CheckCharOffsets;
use crate::riched20::style::ME_ClearTempStyle;
use crate::riched20::context::ME_DestroyContext;
use crate::riched20::list::ME_DestroyDisplayItem;
use crate::riched20::run::ME_GetSelectionCharFormat;
use crate::riched20::context::ME_InitContext;
use crate::riched20::run::ME_PointFromChar;
use crate::riched20::run::ME_PointFromCharContext;
use crate::riched20::style::ME_ReleaseStyle;
use crate::riched20::list::ME_Remove;
use crate::riched20::string::ME_StrDeleteV;
use crate::riched20::undo::add_undo_insert_run;
use crate::riched20::run::cursor_from_char_ofs;
use crate::riched20::run::editor_propagate_char_ofs;
use crate::riched20::para::editor_set_default_para_fmt;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_end_row;
use crate::riched20::para::para_end_run;
use crate::riched20::para::para_first_row;
use crate::riched20::para::para_first_run;
use crate::riched20::para::para_join;
use crate::riched20::para::para_mark_rewrap;
use crate::riched20::para::para_next;
use crate::riched20::para::para_prev;
use crate::riched20::para::para_split;
use crate::riched20::row::row_end_cursor;
use crate::riched20::row::row_first_cursor;
use crate::riched20::row::row_first_run;
use crate::riched20::row::row_from_cursor;
use crate::riched20::row::row_next;
use crate::riched20::row::row_next_all_paras;
use crate::riched20::row::row_next_run;
use crate::riched20::row::row_para;
use crate::riched20::row::row_prev_all_paras;
use crate::riched20::run::run_insert;
use crate::riched20::run::run_next;
use crate::riched20::run::run_prev;
use crate::riched20::run::run_prev_all_paras;
use crate::riched20::run::run_split;
use crate::riched20::style::style_get_insert_style;
use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn ME_SetCursorToStart(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) {
    (*cursor).para = editor_first_para(editor);
    (*cursor).run = para_first_run((*cursor).para);
    (*cursor).nOffset = 0;
}

unsafe extern "C" fn ME_SetCursorToEnd(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor, final_eop: BOOL) {
    (*cursor).para = para_prev(editor_end_para(editor));
    (*cursor).run = para_end_run((*cursor).para);
    (*cursor).nOffset = if final_eop != 0 {
        (*(*cursor).run).len
    } else {
        0
    };
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetSelectionOfs(editor: *mut ME_TextEditor, from: *mut LONG, to: *mut LONG) -> ::core::ffi::c_int {
    *from = ME_GetCursorOfs((*editor).pCursors.offset(0 as isize) as *mut ME_Cursor) as LONG;
    *to = ME_GetCursorOfs((*editor).pCursors.offset(1 as isize) as *mut ME_Cursor) as LONG;

    if *from > *to {
        let mut tmp: LONG = *from;
        *from = *to;
        *to = tmp;
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetSelection(editor: *mut ME_TextEditor, from: *mut *mut ME_Cursor, to: *mut *mut ME_Cursor) -> ::core::ffi::c_int {
    let from_ofs: ::core::ffi::c_int = ME_GetCursorOfs(
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
    );
    let to_ofs: ::core::ffi::c_int = ME_GetCursorOfs(
        (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
    );
    let mut swap: BOOL = (from_ofs > to_ofs) as BOOL;

    if from_ofs == to_ofs {
        /* If cursor[0] is at the beginning of a run and cursor[1] at the end
           of the prev run then we need to swap. */
        if (*(*editor).pCursors.offset(0 as isize)).nOffset
            < (*(*editor).pCursors.offset(1 as isize)).nOffset
        {
            swap = TRUE as BOOL;
        }
    }

    if swap == 0 {
        *from = (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor;
        *to = (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor;
        return 0 as ::core::ffi::c_int;
    } else {
        *from = (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor;
        *to = (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor;
        return 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetTextLength(mut editor: *mut ME_TextEditor) -> ::core::ffi::c_int {
    let mut cursor: ME_Cursor = tagME_Cursor {
        para: core::ptr::null_mut::<ME_Paragraph>(),
        run: core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    ME_SetCursorToEnd(editor, core::ptr::addr_of_mut!(cursor), (FALSE) as BOOL);
    return ME_GetCursorOfs(core::ptr::addr_of_mut!(cursor));
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetTextLengthEx(editor: *mut ME_TextEditor, how: *const GETTEXTLENGTHEX) -> ::core::ffi::c_int {
    let mut length: ::core::ffi::c_int;

    if ((*how).flags & GTL_PRECISE as DWORD != 0)
        && ((*how).flags & GTL_CLOSE as DWORD != 0)
    {
        return E_INVALIDARG as ::core::ffi::c_int;
    }
    if ((*how).flags & GTL_NUMCHARS as DWORD != 0)
        && ((*how).flags & GTL_NUMBYTES as DWORD != 0)
    {
        return E_INVALIDARG as ::core::ffi::c_int;
    }

    length = ME_GetTextLength(editor);

    if ((*editor).props & TXTBIT_MULTILINE as DWORD != 0)
        && ((*how).flags & GTL_USECRLF as DWORD != 0)
        && ((*editor).bEmulateVersion10() == 0)
    {
        length += (*editor).nParagraphs - 1 as ::core::ffi::c_int;
    }

    if ((*how).flags & GTL_NUMBYTES as DWORD != 0)
        || (((*how).flags & GTL_PRECISE as DWORD != 0)
            && !((*how).flags & GTL_NUMCHARS as DWORD != 0))
    {
        let mut cpinfo: CPINFO = core::mem::zeroed();

        if (*how).codepage == 1200 as UINT {
            return length * 2 as ::core::ffi::c_int;
        }
        if (*how).flags & GTL_PRECISE as DWORD != 0 {
            FIXME!("GTL_PRECISE flag unsupported. Using GTL_CLOSE\n");
        }
        if GetCPInfo((*how).codepage, &raw mut cpinfo) != 0 {
            return (length as UINT).wrapping_mul(cpinfo.MaxCharSize) as ::core::ffi::c_int;
        }
        ERR!("Invalid codepage %u\n", (*how).codepage);
        return E_INVALIDARG as ::core::ffi::c_int;
    }
    return length;
}
#[no_mangle]
pub unsafe extern "C" fn set_selection_cursors(editor: *mut ME_TextEditor, mut from: ::core::ffi::c_int, mut to: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut selectionEnd: ::core::ffi::c_int = 0;
    let len: ::core::ffi::c_int = ME_GetTextLength(editor) as ::core::ffi::c_int;

    /* all negative values are effectively the same */
    if from < 0 {
        from = -1;
    }
    if to < 0 {
        to = -1;
    }

    /* select all */
    if from == 0 && to == -1 {
        ME_SetCursorToStart(
            editor,
            (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
        );
        ME_SetCursorToEnd(
            editor,
            (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
            (TRUE) as BOOL,
        );
        return len + 1;
    }

    /* if both values are equal and also out of bound, that means to */
    /* put the selection at the end of the text */
    if from == to && (to < 0 || to > len) {
        selectionEnd = 1;
    } else {
        /* if from is negative and to is positive then selection is */
        /* deselected and caret moved to end of the current selection */
        if from < 0 {
            let mut start: LONG = 0;
            let mut end: LONG = 0;
            ME_GetSelectionOfs(
                editor,
                core::ptr::addr_of_mut!(start),
                core::ptr::addr_of_mut!(end),
            );
            if start != end {
                if end > len as LONG {
                    (*(*editor).pCursors.offset(0 as isize)).nOffset =
                        0;
                    end -= 1;
                }
                *(*editor).pCursors.offset(1 as isize) =
                    *(*editor).pCursors.offset(0 as isize);
            }
            return end as ::core::ffi::c_int;
        }

        /* adjust to if it's a negative value */
        if to < 0 {
            to = len + 1;
        }

        /* flip from and to if they are reversed */
        if from > to {
            let mut tmp: ::core::ffi::c_int = from;
            from = to;
            to = tmp;
        }

        /* after fiddling with the values, we find from > len && to > len */
        if from > len {
            selectionEnd = 1;
        }
        /* special case with to too big */
        else if to > len {
            to = len + 1;
        }
    }

    if selectionEnd != 0 {
        ME_SetCursorToEnd(
            editor,
            (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
            (FALSE) as BOOL,
        );
        *(*editor).pCursors.offset(1 as isize) =
            *(*editor).pCursors.offset(0 as isize);
        return len;
    }

    cursor_from_char_ofs(
        editor,
        from,
        (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
    );
    *(*editor).pCursors.offset(0 as isize) =
        *(*editor).pCursors.offset(1 as isize);
    ME_MoveCursorChars(
        editor,
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
        to - from,
        (FALSE) as BOOL,
    );
    /* Selection is not allowed in the middle of an end paragraph run. */
    if (*(*(*editor).pCursors.offset(1 as isize)).run).nFlags
        & (MERF_ENDPARA as i32)
        != 0
    {
        (*(*editor).pCursors.offset(1 as isize)).nOffset =
            0;
    }
    if (*(*(*editor).pCursors.offset(0 as isize)).run).nFlags
        & (MERF_ENDPARA as i32)
        != 0
    {
        if to > len {
            (*(*editor).pCursors.offset(0 as isize)).nOffset =
                (*(*(*editor).pCursors.offset(0 as isize)).run).len;
        } else {
            (*(*editor).pCursors.offset(0 as isize)).nOffset =
                0;
        }
    }
    return to;
}
#[no_mangle]
pub unsafe extern "C" fn cursor_coords(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor, x: *mut ::core::ffi::c_int, y: *mut ::core::ffi::c_int, height: *mut ::core::ffi::c_int) {
    let mut row: *mut ME_Row;
    let mut run: *mut ME_Run = (*cursor).run;
    let mut para: *mut ME_Paragraph = (*cursor).para;
    let mut size_run: *mut ME_Run = run;
    let mut prev: *mut ME_Run = core::ptr::null_mut();
    let mut c: ME_Context = core::mem::zeroed();
    let mut run_x: i32;
    let hdc: HDC = ITextHost_TxGetDC!((*editor).texthost);

    assert!(((!(*para).nFlags & (MEPF_REWRAP as i32)) != 0));

    row = row_from_cursor(cursor);

    ME_InitContext(core::ptr::addr_of_mut!(c), editor, hdc);

    if (*cursor).nOffset == 0 && ({
        prev = run_prev(run);
        !prev.is_null()
    }) {
        size_run = prev;
    }

    run_x = ME_PointFromCharContext(
        core::ptr::addr_of_mut!(c),
        run,
        (*cursor).nOffset,
        (TRUE) as BOOL,
    );

    *height = (*size_run).nAscent + (*size_run).nDescent;
    *x = (c.rcView.left + (*run).pt.x + run_x as LONG - (*editor).horz_si.nPos as LONG) as i32;
    *y = (c.rcView.top + (*para).pt.y + (*row).nBaseline as LONG + (*run).pt.y
        - (*size_run).nAscent as LONG
        - (*editor).vert_si.nPos as LONG) as i32;
    ME_DestroyContext(core::ptr::addr_of_mut!(c));
    ITextHost_TxReleaseDC!((*editor).texthost, hdc);
    return;
}
#[no_mangle]
pub unsafe extern "C" fn create_caret(editor: *mut ME_TextEditor) {
    let mut x: core::ffi::c_int = 0;
    let mut y: core::ffi::c_int = 0;
    let mut height: core::ffi::c_int = 0;

    cursor_coords(
        editor,
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
        core::ptr::addr_of_mut!(x),
        core::ptr::addr_of_mut!(y),
        core::ptr::addr_of_mut!(height),
    );
    ITextHost_TxCreateCaret!(
        (*editor).texthost,
        core::ptr::null_mut(),
        0,
        height,
    );
    (*editor).caret_height = height;
    (*editor).caret_hidden = (TRUE as i32);
}
#[no_mangle]
pub unsafe extern "C" fn show_caret(mut editor: *mut ME_TextEditor) {
    ITextHost_TxShowCaret!((*editor).texthost, TRUE);
    (*editor).caret_hidden = (FALSE as i32);
}
#[no_mangle]
pub unsafe extern "C" fn hide_caret(editor: *mut ME_TextEditor) {
    /* calls to HideCaret are cumulative; do so only once */
    if (*editor).caret_hidden == 0 {
        ITextHost_TxShowCaret!((*editor).texthost, FALSE);
        (*editor).caret_hidden = (TRUE as i32);
    }
}
#[no_mangle]
pub unsafe extern "C" fn update_caret(editor: *mut ME_TextEditor) {
    let mut x: core::ffi::c_int = 0;
    let mut y: core::ffi::c_int = 0;
    let mut height: core::ffi::c_int = 0;

    if (*editor).bHaveFocus == 0 {
        return;
    }
    if ME_IsSelection(editor) == 0 {
        cursor_coords(
            editor,
            (*editor).pCursors.add(0 as usize),
            core::ptr::addr_of_mut!(x),
            core::ptr::addr_of_mut!(y),
            core::ptr::addr_of_mut!(height),
        );
        if height != (*editor).caret_height {
            create_caret(editor);
        }
        x = min!(x as LONG, (*editor).rcFormat.right - 1 as LONG) as core::ffi::c_int;
        ITextHost_TxSetCaretPos!((*editor).texthost, x, y);
        show_caret(editor);
    } else {
        hide_caret(editor);
    }
    if ImmIsIME(GetKeyboardLayout(0)) != 0 {
        let hIMC: HIMC = ImmGetContext((*editor).hWnd);
        if !hIMC.is_null() {
            let mut fmt: CHARFORMAT2W = core::mem::zeroed::<CHARFORMAT2W>();
            let mut lf: LOGFONTW = core::mem::zeroed::<LOGFONTW>();
            let mut CompForm: COMPOSITIONFORM = core::mem::zeroed::<COMPOSITIONFORM>();
            let pt: POINT = POINT {
                x: x as LONG,
                y: y as LONG,
            };

            CompForm.ptCurrentPos = pt;
            if ((*editor).styleFlags & ES_MULTILINE) != 0 {
                CompForm.dwStyle = CFS_RECT as DWORD;
                CompForm.rcArea = (*editor).rcFormat;
            } else {
                CompForm.dwStyle = CFS_POINT as DWORD;
                SetRectEmpty(core::ptr::addr_of_mut!(CompForm.rcArea));
            }
            ImmSetCompositionWindow(hIMC, core::ptr::addr_of_mut!(CompForm));

            fmt.cbSize = core::mem::size_of::<CHARFORMAT2W>() as UINT;
            ME_GetSelectionCharFormat(editor, core::ptr::addr_of_mut!(fmt));

            ZeroMemory!(
                core::ptr::addr_of_mut!(lf) as *mut core::ffi::c_void,
                core::mem::size_of::<LOGFONTW>(),
            );
            lf.lfCharSet = DEFAULT_CHARSET as BYTE;
            if (fmt.dwMask & CFM_SIZE as DWORD) != 0 {
                let hdc: HDC = CreateCompatibleDC(core::ptr::null_mut());
                lf.lfHeight = -MulDiv(
                    fmt.yHeight as core::ffi::c_int,
                    GetDeviceCaps(hdc, (LOGPIXELSY as i32)),
                    1440,
                ) as LONG;
                DeleteDC(hdc);
            }
            if (fmt.dwMask & CFM_CHARSET as DWORD) != 0 {
                lf.lfCharSet = fmt.bCharSet;
            }
            if (fmt.dwMask & CFM_FACE as DWORD) != 0 {
                lstrcpynW(
                    core::ptr::addr_of_mut!(lf.lfFaceName) as LPWSTR,
                    core::ptr::addr_of_mut!(fmt.szFaceName) as *mut WCHAR as LPCWSTR,
                    ARRAY_SIZE!(lf.lfFaceName) as core::ffi::c_int,
                );
            }
            ImmSetCompositionFontW(hIMC, core::ptr::addr_of_mut!(lf));

            ImmReleaseContext((*editor).hWnd, hIMC);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_InternalDeleteText(editor: *mut ME_TextEditor, start: *mut ME_Cursor, mut nChars: ::core::ffi::c_int, bForce: BOOL) -> BOOL {
    let mut c: ME_Cursor = *start;
    let mut nOfs: ::core::ffi::c_int = ME_GetCursorOfs(start);
    let mut text_len: ::core::ffi::c_int = ME_GetTextLength(editor);
    let mut shift: ::core::ffi::c_int = 0;
    let totalChars: ::core::ffi::c_int = nChars;
    let mut start_para: *mut ME_Paragraph = ::core::ptr::null_mut::<ME_Paragraph>();
    let mut delete_all: BOOL = (FALSE as i32);

    /* Prevent deletion past last end of paragraph run. */
    nChars = min!(nChars, text_len - nOfs);
    if nChars == text_len {
        delete_all = (TRUE as i32);
    }
    start_para = c.para;

    if bForce == 0 {
        table_protect_partial_deletion(editor, &raw mut c, &raw mut nChars);
        if nChars == 0 {
            return (FALSE) as BOOL;
        }
    }

    while nChars > 0 {
        let mut run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
        cursor_from_char_ofs(editor, nOfs + nChars, &raw mut c);
        if c.nOffset == 0 {
            /* We aren't deleting anything in this run, so we will go back to the
             * last run we are deleting text in. */
            c.run = run_prev_all_paras(c.run);
            c.para = (*c.run).para as *mut ME_Paragraph;
            c.nOffset = (*c.run).len;
        }
        run = c.run;
        if (*run).nFlags & (MERF_ENDPARA as i32) != 0 {
            let eollen: ::core::ffi::c_int = (*c.run).len;
            let mut keepFirstParaFormat: BOOL;

            if para_next(para_next(c.para)).is_null() {
                return (TRUE) as BOOL;
            }

            keepFirstParaFormat = (totalChars == nChars
                && nChars <= eollen
                && (*run).nCharOfs != 0) as ::core::ffi::c_int as BOOL;
            if (*editor).bEmulateVersion10() == 0 {
                /* v4.1 */
                let this_para: *mut ME_Paragraph = (*run).para as *mut ME_Paragraph;
                let next_para: *mut ME_Paragraph = para_next(this_para);

                /* The end of paragraph before a table row is only deleted if there
                 * is nothing else on the line before it. */
                if this_para == start_para && (*next_para).nFlags & (MEPF_ROWSTART as i32) != 0 {
                    /* If the paragraph will be empty, then it should be deleted, however
                     * it still might have text right now which would inherit the
                     * MEPF_STARTROW property if we joined it right now.
                     * Instead we will delete it after the preceding text is deleted. */
                    if nOfs > (*this_para).nCharOfs {
                        /* Skip this end of line. */
                        nChars -= if eollen < nChars { eollen } else { nChars };
                        continue;
                    }
                    keepFirstParaFormat = (TRUE as i32);
                }
            }
            para_join(editor, c.para, keepFirstParaFormat);
            /* ME_SkipAndPropagateCharOffset(p->pRun, shift); */
            ME_CheckCharOffsets(editor);
            nChars -= if eollen < nChars { eollen } else { nChars };
            continue;
        } else {
            let mut cursor: ME_Cursor;
            let nCharsToDelete: ::core::ffi::c_int = min!(nChars, c.nOffset);
            let mut i: ::core::ffi::c_int;

            c.nOffset -= nCharsToDelete;

            para_mark_rewrap(editor, (*c.run).para as *mut ME_Paragraph);

            cursor = c;
            /* nChars is the number of characters that should be deleted from the
               PRECEDING runs (these BEFORE cursor.pRun)
               nCharsToDelete is a number of chars to delete from THIS run */
            nChars -= nCharsToDelete;
            shift -= nCharsToDelete;

            /* nOfs is a character offset (from the start of the document
               to the current (deleted) run */
            add_undo_insert_run(
                editor,
                nOfs + nChars,
                get_text(run, c.nOffset),
                nCharsToDelete,
                (*run).nFlags,
                (*run).style,
            );

            ME_StrDeleteV(
                (*(*run).para).text,
                (*run).nCharOfs + c.nOffset,
                nCharsToDelete,
            );
            (*run).len -= nCharsToDelete;

            /* update cursors (including c) */
            i = -1;
            while i < (*editor).nCursors {
                let mut pThisCur: *mut ME_Cursor = (*editor).pCursors.offset(i as isize);
                if i == -1 {
                    pThisCur = &raw mut c;
                }
                if (*pThisCur).run == cursor.run {
                    if (*pThisCur).nOffset > cursor.nOffset {
                        if (*pThisCur).nOffset - cursor.nOffset < nCharsToDelete {
                            (*pThisCur).nOffset = cursor.nOffset;
                        } else {
                            (*pThisCur).nOffset -= nCharsToDelete;
                        }
                        assert!((*pThisCur).nOffset >= 0);
                        assert!((*pThisCur).nOffset <= (*run).len);
                    }
                    if (*pThisCur).nOffset == (*run).len {
                        (*pThisCur).run = run_next((*pThisCur).run);
                        assert!(!(*pThisCur).run.is_null());
                        (*pThisCur).nOffset = 0;
                    }
                }
                i += 1;
            }

            /* c = updated data now */

            if c.run == cursor.run {
                (*c.run).nCharOfs -= shift;
            }
            editor_propagate_char_ofs(editor, ::core::ptr::null_mut::<ME_Paragraph>(), c.run, shift);

            if (*cursor.run).len == 0 {
                ME_Remove(run_get_di(cursor.run));
                ME_DestroyDisplayItem(run_get_di(cursor.run));
            }

            shift = 0;
            continue;
        }
    }
    if delete_all != 0 {
        editor_set_default_para_fmt(editor, &raw mut (*start_para).fmt);
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DeleteTextAtCursor(editor: *mut ME_TextEditor, nCursor: ::core::ffi::c_int, nChars: ::core::ffi::c_int) -> BOOL {
    assert!(nCursor >= 0 && nCursor < (*editor).nCursors);
    /* text operations set modified state */
    (*editor).nModifyStep = 1;
    return ME_InternalDeleteText(editor, (*editor).pCursors.offset(nCursor as isize), nChars, (FALSE) as BOOL);
}

unsafe extern "C" fn create_re_object(reo: *const REOBJECT, run: *mut ME_Run) -> *mut re_object {
    let mut reobj: *mut re_object =
        malloc(core::mem::size_of::<re_object>() as usize) as *mut re_object;

    if reobj.is_null() {
        WARN!("Fail to allocate re_object.\n");
        return core::ptr::null_mut();
    }
    ME_CopyReObject(
        core::ptr::addr_of_mut!((*reobj).obj),
        reo,
        REO_GETOBJ_ALL_INTERFACES as DWORD,
    );
    (*reobj).run = run;
    return reobj;
}
#[no_mangle]
pub unsafe extern "C" fn editor_insert_oleobj(editor: *mut ME_TextEditor, reo: *const REOBJECT) -> HRESULT {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut prev: *mut ME_Run = core::ptr::null_mut();
    let space: WCHAR = 32 as WCHAR;
    let mut reobj_prev: *mut re_object = core::ptr::null_mut();
    let mut cursor: *mut ME_Cursor = core::ptr::null_mut();
    let mut cursor_from_ofs: ME_Cursor = core::mem::zeroed();
    let mut style: *mut ME_Style = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut extent: SIZEL = SIZEL { cx: 0, cy: 0 };

    if !(*editor).lpOleCallback.is_null() {
        hr = IRichEditOleCallback_QueryInsertObject(
            (*editor).lpOleCallback as *mut IRichEditOleCallback,
            &raw const (*reo).clsid as LPCLSID,
            (*reo).pstg,
            REO_CP_SELECTION as LONG,
        );
        if hr != S_OK as HRESULT {
            return hr;
        }
    }

    extent = (*reo).sizel;
    if extent.cx == 0 && extent.cy == 0 && !(*reo).poleobj.is_null() {
        hr = IOleObject_GetExtent(
            (*reo).poleobj as *mut IOleObject,
            DVASPECT_CONTENT as DWORD,
            &raw mut extent,
        );
        if hr < 0 as HRESULT {
            extent.cx = 0 as LONG;
            extent.cy = 0 as LONG;
        }
    }

    if (*reo).cp == REO_CP_SELECTION as LONG {
        cursor = (*editor).pCursors;
    } else {
        cursor_from_char_ofs(editor, (*reo).cp, &raw mut cursor_from_ofs);
        cursor = &raw mut cursor_from_ofs;
    }
    // VIBEOS divergence from caret.c: the C inserts the graphics run, then writes
    // `run->reobj->obj.sizel` through create_re_object's result, which is NULL when the
    // allocation fails -- a NULL write (the optimizer proves it and emits a trap). The object
    // is allocated FIRST here, so out-of-memory returns E_OUTOFMEMORY with the document untouched.
    let reobj: *mut re_object = create_re_object(reo, core::ptr::null_mut());
    if reobj.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    style = style_get_insert_style(editor, cursor);

    if ME_IsSelection(editor) != 0 {
        ME_DeleteSelection(editor);
    }

    run = run_insert(
        editor,
        cursor,
        style,
        &raw const space,
        1 as i32,
        MERF_GRAPHICS as i32,
    );

    (*reobj).run = run;
    (*run).reobj = reobj;
    (*(*run).reobj).obj.sizel = extent;

    prev = run;
    loop {
        prev = run_prev_all_paras(prev);
        if prev.is_null() {
            break;
        }
        if (*prev).reobj.is_null() {
            continue;
        }
        reobj_prev = (*prev).reobj;
        break;
    }
    if !reobj_prev.is_null() {
        list_add_after(&raw mut (*reobj_prev).entry, &raw mut (*(*run).reobj).entry);
    } else {
        list_add_head(&raw mut (*editor).reobj_list, &raw mut (*(*run).reobj).entry);
    }

    ME_ReleaseStyle(style);
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn ME_InsertEndRowFromCursor(editor: *mut ME_TextEditor, nCursor: ::core::ffi::c_int) {
    let space: WCHAR = ' ' as WCHAR;
    let cursor: *mut ME_Cursor = (*editor).pCursors.offset(nCursor as isize);
    let style: *mut ME_Style = style_get_insert_style(editor, cursor);

    /* FIXME no no no */
    if ME_IsSelection(editor) != 0 {
        ME_DeleteSelection(editor);
    }

    run_insert(
        editor,
        cursor,
        style,
        core::ptr::addr_of!(space),
        1,
        (MERF_ENDROW as i32),
    );

    ME_ReleaseStyle(style);
}
#[no_mangle]
pub unsafe extern "C" fn ME_InsertTextFromCursor(editor: *mut ME_TextEditor, nCursor: ::core::ffi::c_int, mut str: *const WCHAR, mut len: ::core::ffi::c_int, style: *mut ME_Style) {
    let mut pos: *const WCHAR = ::core::ptr::null::<WCHAR>();
    let cursor: *mut ME_Cursor = (*editor).pCursors.offset(nCursor as isize);
    let mut oldLen: ::core::ffi::c_int = 0;

    /* FIXME really HERE ? */
    if ME_IsSelection(editor) != 0 {
        ME_DeleteSelection(editor);
    }

    oldLen = ME_GetTextLength(editor);

    /* text operations set modified state */
    (*editor).nModifyStep = 1;

    assert!(!style.is_null());

    if len == -1 {
        len = lstrlenW(str as LPCWSTR);
    }

    /* grow the text limit to fit our text */
    if (*editor).nTextLimit < oldLen + len {
        (*editor).nTextLimit = oldLen + len;
    }

    pos = str;

    while len != 0 {
        /* FIXME this sucks - no respect for unicode (what else can be a line separator in unicode?) */
        while ((pos.offset_from(str) as ::core::ffi::c_int) < len)
            && (*pos as ::core::ffi::c_int != '\r' as ::core::ffi::c_int)
            && (*pos as ::core::ffi::c_int != '\n' as ::core::ffi::c_int)
            && (*pos as ::core::ffi::c_int != '\t' as ::core::ffi::c_int)
        {
            pos = pos.offset(1);
        }

        if pos != str {
            /* handle text */
            run_insert(editor, cursor, style, str, pos.offset_from(str) as ::core::ffi::c_int, 0);
        } else if *pos as ::core::ffi::c_int == '\t' as ::core::ffi::c_int {
            /* handle tabs */
            let tab: WCHAR = '\t' as WCHAR;
            run_insert(editor, cursor, style, ::core::ptr::addr_of!(tab), 1, (MERF_TAB as i32));
            pos = pos.offset(1);
        } else {
            /* handle EOLs */
            let mut end_run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
            let mut run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
            let mut prev: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
            let mut new_para: *mut ME_Paragraph = ::core::ptr::null_mut::<ME_Paragraph>();
            let mut eol_len: ::core::ffi::c_int = 0;

            /* Check if new line is allowed for this control */
            if (*editor).props & TXTBIT_MULTILINE == 0 {
                break;
            }

            /* Find number of CR and LF in end of paragraph run */
            if *pos as ::core::ffi::c_int == '\r' as ::core::ffi::c_int {
                if len > 1
                    && *pos.offset(1 as isize) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int
                {
                    eol_len = 2;
                } else if len > 2
                    && *pos.offset(1 as isize) as ::core::ffi::c_int == '\r' as ::core::ffi::c_int
                    && *pos.offset(2 as isize) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int
                {
                    eol_len = 3;
                } else {
                    eol_len = 1;
                }
            } else {
                assert!(*pos as ::core::ffi::c_int == '\n' as ::core::ffi::c_int);
                eol_len = 1;
            }
            pos = pos.offset(eol_len as isize);

            if (*editor).bEmulateVersion10() == 0 && eol_len == 3 {
                /* handle special \r\r\n sequence (richedit 2.x and higher only) */
                let space: WCHAR = ' ' as WCHAR;
                run_insert(editor, cursor, style, ::core::ptr::addr_of!(space), 1, 0);
            } else {
                let cr: WCHAR = '\r' as WCHAR;
                let mut eol_str: *const WCHAR = str;

                if (*editor).bEmulateVersion10() == 0 {
                    eol_str = ::core::ptr::addr_of!(cr);
                    eol_len = 1;
                }

                if (*cursor).nOffset == (*(*cursor).run).len {
                    run = run_next((*cursor).run);
                    if run.is_null() {
                        run = (*cursor).run;
                    }
                } else {
                    if (*cursor).nOffset != 0 {
                        run_split(editor, cursor);
                    }
                    run = (*cursor).run;
                }

                new_para = para_split(editor, run, style, eol_str, eol_len, 0);
                end_run = para_end_run(para_prev(new_para));

                /* Move any cursors that were at the end of the previous run to the beginning of the new para */
                prev = run_prev(end_run);
                if !prev.is_null() {
                    let mut i: ::core::ffi::c_int = 0;
                    while i < (*editor).nCursors {
                        if (*(*editor).pCursors.offset(i as isize)).run == prev
                            && (*(*editor).pCursors.offset(i as isize)).nOffset == (*prev).len
                        {
                            (*(*editor).pCursors.offset(i as isize)).para = new_para;
                            (*(*editor).pCursors.offset(i as isize)).run = run;
                            (*(*editor).pCursors.offset(i as isize)).nOffset = 0;
                        }
                        i += 1;
                    }
                }
            }
        }
        len -= pos.offset_from(str) as ::core::ffi::c_int;
        str = pos;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_MoveCursorChars(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor, mut nRelOfs: ::core::ffi::c_int, final_eop: BOOL) -> ::core::ffi::c_int {
    (*cursor).nOffset += nRelOfs;
    if (*cursor).nOffset < 0 {
        (*cursor).nOffset += (*(*cursor).run).nCharOfs;
        if (*cursor).nOffset >= 0 {
            loop {
                (*cursor).run = run_prev((*cursor).run);
                if !((*cursor).nOffset < (*(*cursor).run).nCharOfs) {
                    break;
                }
            }
            (*cursor).nOffset -= (*(*cursor).run).nCharOfs;
            return nRelOfs;
        }
        (*cursor).nOffset += (*(*cursor).para).nCharOfs;
        if (*cursor).nOffset <= 0 {
            nRelOfs -= (*cursor).nOffset;
            ME_SetCursorToStart(editor, cursor);
            return nRelOfs;
        }
        loop {
            (*cursor).para = para_prev((*cursor).para);
            if !((*cursor).nOffset < (*(*cursor).para).nCharOfs) {
                break;
            }
        }
        (*cursor).nOffset -= (*(*cursor).para).nCharOfs;
        (*cursor).run = para_end_run((*cursor).para);
        while (*cursor).nOffset < (*(*cursor).run).nCharOfs {
            (*cursor).run = run_prev((*cursor).run);
        }
        (*cursor).nOffset -= (*(*cursor).run).nCharOfs;
    } else if (*cursor).nOffset >= (*(*cursor).run).len {
        let mut next_para: *mut ME_Paragraph = ::core::ptr::null_mut::<ME_Paragraph>();
        let mut new_offset: ::core::ffi::c_int = 0;
        new_offset = ME_GetCursorOfs(cursor);
        next_para = para_next((*cursor).para);
        if new_offset < (*next_para).nCharOfs {
            loop {
                (*cursor).nOffset -= (*(*cursor).run).len;
                (*cursor).run = run_next((*cursor).run);
                if !((*cursor).nOffset >= (*(*cursor).run).len) {
                    break;
                }
            }
            return nRelOfs;
        }
        if new_offset >= ME_GetTextLength(editor) + (if final_eop != 0 { 1 } else { 0 }) {
            ME_SetCursorToEnd(editor, cursor, final_eop);
            nRelOfs -= new_offset - (ME_GetTextLength(editor) + (if final_eop != 0 { 1 } else { 0 }));
            return nRelOfs;
        }
        loop {
            (*cursor).para = next_para;
            next_para = para_next(next_para);
            if !(new_offset >= (*next_para).nCharOfs) {
                break;
            }
        }
        (*cursor).nOffset = new_offset - (*(*cursor).para).nCharOfs;
        (*cursor).run = para_first_run((*cursor).para);
        while (*cursor).nOffset >= (*(*cursor).run).len {
            (*cursor).nOffset -= (*(*cursor).run).len;
            (*cursor).run = run_next((*cursor).run);
        }
    }
    return nRelOfs;
}
#[no_mangle]
pub unsafe extern "C" fn ME_MoveCursorWords(mut editor: *mut ME_TextEditor, mut cursor: *mut ME_Cursor, mut nRelOfs: ::core::ffi::c_int) -> BOOL {
    let mut run: *mut ME_Run = (*cursor).run;
    let mut other_run: *mut ME_Run = ::core::ptr::null_mut::<ME_Run>();
    let mut para: *mut ME_Paragraph = (*cursor).para;
    let mut nOffset: ::core::ffi::c_int = (*cursor).nOffset;
    if nRelOfs == -1 {
        loop {
            nOffset = ME_CallWordBreakProc(
                editor,
                get_text(run, 0),
                (*run).len as INT,
                nOffset as INT,
                (WB_MOVEWORDLEFT) as INT,
            );
            if nOffset != 0 {
                break;
            }
            other_run = run_prev(run);
            if !other_run.is_null() {
                if ME_CallWordBreakProc(
                    editor,
                    get_text(other_run, 0),
                    (*other_run).len as INT,
                    (*other_run).len as INT - 1,
                    (WB_ISDELIMITER) as INT,
                ) != 0
                    && (*run).nFlags & (MERF_ENDPARA as i32) == 0
                    && !((*cursor).run == run && (*cursor).nOffset == 0)
                    && ME_CallWordBreakProc(
                        editor,
                        get_text(run, 0),
                        (*run).len as INT,
                        0,
                        (WB_ISDELIMITER) as INT,
                    ) == 0
                {
                    break;
                }
                run = other_run;
                nOffset = (*other_run).len;
            } else {
                if (*cursor).run == run && (*cursor).nOffset == 0 {
                    para = (*run).para as *mut ME_Paragraph;
                    /* Skip empty start of table row paragraph */
                    if !para_prev(para).is_null()
                        && (*para_prev(para)).nFlags & (MEPF_ROWSTART as i32) != 0
                    {
                        para = para_prev(para);
                    }
                    /* Paragraph breaks are treated as separate words */
                    if para_prev(para).is_null() {
                        return (FALSE) as BOOL;
                    }
                    para = para_prev(para);
                    run = para_end_run(para);
                }
                break;
            }
        }
    } else {
        /* Forward movement */
        let mut last_delim: BOOL = (FALSE as i32);

        loop {
            if last_delim != 0
                && ME_CallWordBreakProc(
                    editor,
                    get_text(run, 0),
                    (*run).len as INT,
                    nOffset as INT,
                    (WB_ISDELIMITER) as INT,
                ) == 0
            {
                break;
            }
            nOffset = ME_CallWordBreakProc(
                editor,
                get_text(run, 0),
                (*run).len as INT,
                nOffset as INT,
                (WB_MOVEWORDRIGHT) as INT,
            );
            if nOffset < (*run).len {
                break;
            }
            other_run = run_next(run);
            if !other_run.is_null() {
                last_delim = ME_CallWordBreakProc(
                    editor,
                    get_text(run, 0),
                    (*run).len as INT,
                    nOffset as INT - 1,
                    (WB_ISDELIMITER) as INT,
                ) as BOOL;
                run = other_run;
                nOffset = 0;
            } else {
                let mut other_para: *mut ME_Paragraph = para_next(para);
                if para_next(other_para).is_null() {
                    if (*cursor).run == run {
                        return (FALSE) as BOOL;
                    }
                    nOffset = 0;
                    break;
                }
                if (*other_para).nFlags & (MEPF_ROWSTART as i32) != 0 {
                    other_para = para_next(other_para);
                }
                if (*cursor).run == run {
                    para = other_para;
                    run = para_first_run(para);
                }
                nOffset = 0;
                break;
            }
        }
    }
    (*cursor).para = para;
    (*cursor).run = run;
    (*cursor).nOffset = nOffset;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn ME_SelectByType(editor: *mut ME_TextEditor, selectionType: ME_SelectionType) {
    (*editor).nSelectionType = selectionType;
    match selectionType as ::core::ffi::c_uint {
        0 => {}
        1 => {
            ME_MoveCursorWords(
                editor,
                (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
                (1) as ::core::ffi::c_int,
            );
            *(*editor).pCursors.offset(1 as isize) =
                *(*editor).pCursors.offset(0 as isize);
            ME_MoveCursorWords(
                editor,
                (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
                -(1 as ::core::ffi::c_int),
            );
        }
        3 => {
            *(*editor).pCursors.offset(1 as isize) =
                *(*editor).pCursors.offset(0 as isize);

            (*(*editor).pCursors.offset(0 as isize)).run =
                para_end_run(
                    (*(*editor).pCursors.offset(0 as isize)).para,
                );
            (*(*editor).pCursors.offset(0 as isize)).para =
                (*(*(*editor).pCursors.offset(0 as isize)).run).para
                    as *mut ME_Paragraph;
            (*(*editor).pCursors.offset(0 as isize)).nOffset =
                (*(*(*editor).pCursors.offset(0 as isize)).run).len;

            (*(*editor).pCursors.offset(1 as isize)).run =
                para_first_run(
                    (*(*editor).pCursors.offset(1 as isize)).para,
                );
            (*(*editor).pCursors.offset(1 as isize)).nOffset =
                0 as ::core::ffi::c_int;
        }
        2 => {
            let mut row: *mut ME_Row = row_from_cursor((*editor).pCursors);

            row_first_cursor(
                row,
                (*editor).pCursors.offset(1 as isize),
            );
            row_end_cursor(
                row,
                (*editor).pCursors,
                TRUE as ::core::ffi::c_int,
            );
        }
        4 => {
            /* Select everything with cursor anchored from the start of the text */
            ME_SetCursorToStart(
                editor,
                (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
            );
            ME_SetCursorToEnd(
                editor,
                (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
                TRUE as ::core::ffi::c_int,
            );
        }
        _ => {
            assert!(false);
        }
    }
    /* Store the anchor positions for extending the selection. */
    *(*editor).pCursors.offset(2 as isize) =
        *(*editor).pCursors.offset(0 as isize);
    *(*editor).pCursors.offset(3 as isize) =
        *(*editor).pCursors.offset(1 as isize);
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetCursorOfs(cursor: *const ME_Cursor) -> ::core::ffi::c_int {
    return (*(*cursor).para).nCharOfs + (*(*cursor).run).nCharOfs + (*cursor).nOffset;
}

unsafe extern "C" fn pixel_pos_in_table_row(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut para: *mut ME_Paragraph,
) -> *mut ME_Paragraph {
    let mut cell: *mut ME_Cell;
    let mut next_cell: *mut ME_Cell;

    assert!((*para).nFlags & (MEPF_ROWSTART as i32) != 0);
    cell = table_row_first_cell(para);
    assert!(!cell.is_null());

    /* find the cell we are in */
    loop {
        next_cell = cell_next(cell);
        if next_cell.is_null() {
            break;
        }
        if (x as LONG) < (*next_cell).pt.x {
            para = cell_first_para(cell);
            /* Found the cell, but there might be multiple paragraphs in
             * the cell, so need to search down the cell for the paragraph. */
            while cell == para_cell(para) {
                if (y as LONG) < (*para).pt.y + (*para).nHeight as LONG {
                    if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
                        return pixel_pos_in_table_row(x, y, para);
                    } else {
                        return para;
                    }
                }
                para = para_next(para);
            }
            /* Past the end of the cell, so go back to the last cell paragraph */
            return para_prev(para);
        }
        cell = next_cell;
    }
    /* Return table row delimiter */
    para = table_row_end(para);
    assert!((*para).nFlags & (MEPF_ROWEND as i32) != 0);
    assert!((*para).fmt.dwMask & PFM_TABLEROWDELIMITER != 0);
    assert!((*para).fmt.wEffects as ::core::ffi::c_int & (PFE_TABLEROWDELIMITER as i32) != 0);
    return para;
}

unsafe extern "C" fn row_cursor(
    editor: *mut ME_TextEditor,
    row: *mut ME_Row,
    mut x: ::core::ffi::c_int,
    cursor: *mut ME_Cursor,
) -> BOOL {
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut last: *mut ME_Run = core::ptr::null_mut();
    let mut exact: BOOL = (TRUE as i32);

    if (x as LONG) < (*row).pt.x {
        x = (*row).pt.x as ::core::ffi::c_int;
        exact = (FALSE as i32);
    }

    run = row_first_run(row);
    assert!(!run.is_null());
    (*cursor).nOffset = 0;
    loop {
        if (x as LONG) >= (*run).pt.x && (x as LONG) < (*run).pt.x + (*run).nWidth as LONG {
            (*cursor).nOffset = ME_CharFromPoint(
                editor,
                (x as LONG - (*run).pt.x) as ::core::ffi::c_int,
                run,
                (TRUE) as BOOL,
                (TRUE) as BOOL,
            );
            (*cursor).run = run;
            (*cursor).para = (*run).para as *mut ME_Paragraph;
            return exact;
        }
        last = run;
        run = row_next_run(row, run);
        if run.is_null() {
            break;
        }
    }

    run = last;

    (*cursor).run = run;
    (*cursor).para = (*run).para as *mut ME_Paragraph;
    return (FALSE) as BOOL;
}

unsafe extern "C" fn cursor_from_virtual_coords(
    editor: *mut ME_TextEditor,
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    result: *mut ME_Cursor,
    final_eop: BOOL,
) -> BOOL {
    let mut para: *mut ME_Paragraph = editor_first_para(editor);
    let mut row: *mut ME_Row = ::core::ptr::null_mut::<ME_Row>();
    let mut next_row: *mut ME_Row = ::core::ptr::null_mut::<ME_Row>();
    let mut isExact: BOOL = (TRUE as i32);

    x = (x as LONG - (*editor).rcFormat.left) as ::core::ffi::c_int;
    y = (y as LONG - (*editor).rcFormat.top) as ::core::ffi::c_int;

    /* find paragraph */
    while !para_next(para).is_null() {
        if (y as LONG) < (*para).pt.y + (*para).nHeight as LONG {
            if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
                para = pixel_pos_in_table_row(x, y, para);
            }
            y = (y as LONG - (*para).pt.y) as ::core::ffi::c_int;
            row = para_first_row(para);
            break;
        } else if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
            para = table_row_end(para);
        }
        para = para_next(para);
    }

    /* find row */
    while !row.is_null() {
        if (y as LONG) < (*row).pt.y + (*row).nHeight as LONG {
            break;
        }
        next_row = row_next(row);
        if next_row.is_null() {
            break;
        }
        row = next_row;
    }

    if row.is_null() && final_eop == 0 && !para_prev(para).is_null() {
        /* The position is below the last paragraph, so the last row will be used
         * rather than the end of the text, so the x position will be used to
         * determine the offset closest to the pixel position. */
        isExact = (FALSE as i32);
        row = para_end_row(para_prev(para));
    }

    if !row.is_null() {
        return (row_cursor(editor, row, x, result) != 0 && isExact != 0) as BOOL;
    }

    ME_SetCursorToEnd(editor, result, (TRUE) as BOOL);
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cursor_from_coords(editor: *mut ME_TextEditor, mut x: ::core::ffi::c_int, mut y: ::core::ffi::c_int, cursor: *mut ME_Cursor) -> BOOL {
    x += (*editor).horz_si.nPos;
    y += (*editor).vert_si.nPos;
    return cursor_from_virtual_coords(editor, x, y, cursor, (FALSE) as BOOL);
}

unsafe extern "C" fn ME_ExtendAnchorSelection(mut editor: *mut ME_TextEditor) {
    let mut tmp_cursor: ME_Cursor = tagME_Cursor {
        para: ::core::ptr::null_mut::<ME_Paragraph>(),
        run: ::core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    let mut curOfs: ::core::ffi::c_int = 0;
    let mut anchorStartOfs: ::core::ffi::c_int = 0;
    let mut anchorEndOfs: ::core::ffi::c_int = 0;
    if (*editor).nSelectionType as ::core::ffi::c_uint
        == stPosition as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*editor).nSelectionType as ::core::ffi::c_uint
            == stDocument as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    curOfs = ME_GetCursorOfs(
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor
    );
    anchorStartOfs = ME_GetCursorOfs(
        (*editor).pCursors.offset(3 as isize) as *mut ME_Cursor
    );
    anchorEndOfs = ME_GetCursorOfs(
        (*editor).pCursors.offset(2 as isize) as *mut ME_Cursor
    );

    tmp_cursor = *(*editor).pCursors.offset(0 as isize);
    *(*editor).pCursors.offset(0 as isize) =
        *(*editor).pCursors.offset(2 as isize);
    *(*editor).pCursors.offset(1 as isize) =
        *(*editor).pCursors.offset(3 as isize);
    if curOfs < anchorStartOfs {
        *(*editor).pCursors.offset(1 as isize) = tmp_cursor;
        match (*editor).nSelectionType as ::core::ffi::c_uint {
            1 => {
                ME_MoveCursorWords(
                    editor,
                    (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
                    -(1 as ::core::ffi::c_int),
                );
            }
            2 => {
                let mut row: *mut ME_Row = row_from_cursor(
                    (*editor).pCursors.offset(1 as isize)
                        as *mut ME_Cursor,
                );
                row_first_cursor(
                    row,
                    (*editor).pCursors.offset(1 as isize)
                        as *mut ME_Cursor,
                );
            }
            3 => {
                let ref mut fresh18 =
                    (*(*editor).pCursors.offset(1 as isize)).run;
                *fresh18 = para_first_run(
                    (*(*editor).pCursors.offset(1 as isize)).para,
                );
                (*(*editor).pCursors.offset(1 as isize)).nOffset =
                    0 as ::core::ffi::c_int;
            }
            _ => {}
        }
    } else if curOfs >= anchorEndOfs {
        *(*editor).pCursors.offset(0 as isize) = tmp_cursor;
        match (*editor).nSelectionType as ::core::ffi::c_uint {
            1 => {
                ME_MoveCursorWords(
                    editor,
                    (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
                    1 as ::core::ffi::c_int,
                );
            }
            2 => {
                let mut row_0: *mut ME_Row = row_from_cursor((*editor).pCursors);
                row_end_cursor(
                    row_0,
                    (*editor).pCursors,
                    TRUE as ::core::ffi::c_int,
                );
            }
            3 => {
                let ref mut fresh19 =
                    (*(*editor).pCursors.offset(0 as isize)).run;
                *fresh19 = para_end_run(
                    (*(*editor).pCursors.offset(0 as isize)).para,
                );
                let ref mut fresh20 =
                    (*(*editor).pCursors.offset(0 as isize)).para;
                *fresh20 = (*(*(*editor).pCursors.offset(0 as isize)).run)
                    .para as *mut ME_Paragraph;
                (*(*editor).pCursors.offset(0 as isize)).nOffset =
                    (*(*(*editor).pCursors.offset(0 as isize)).run).len;
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_LButtonDown(editor: *mut ME_TextEditor, mut x: ::core::ffi::c_int, mut y: ::core::ffi::c_int, clickNum: ::core::ffi::c_int) {
    let mut tmp_cursor: ME_Cursor = core::mem::zeroed();
    let mut is_selection: BOOL = (FALSE as i32);
    let mut is_shift: BOOL = 0;

    (*editor).nUDArrowX = -(1);

    x += (*editor).horz_si.nPos;
    y += (*editor).vert_si.nPos;

    tmp_cursor = *(*editor).pCursors.offset(0 as isize);
    is_selection = ME_IsSelection(editor);
    is_shift = ((GetKeyState((VK_SHIFT as i32)) as ::core::ffi::c_int) < 0)
        as ::core::ffi::c_int as BOOL;

    cursor_from_virtual_coords(
        editor,
        x,
        y,
        (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
        (FALSE) as BOOL,
    );

    if x as LONG >= (*editor).rcFormat.left || is_shift != 0 {
        if clickNum > 1 {
            *(*editor).pCursors.offset(1 as isize) =
                *(*editor).pCursors.offset(0 as isize);
            if is_shift != 0 {
                if x as LONG >= (*editor).rcFormat.left {
                    ME_SelectByType(editor, stWord);
                } else {
                    ME_SelectByType(editor, stParagraph);
                }
            } else if clickNum % 2 == 0 {
                ME_SelectByType(editor, stWord);
            } else {
                ME_SelectByType(editor, stParagraph);
            }
        } else if is_shift == 0 {
            (*editor).nSelectionType = stPosition;
            *(*editor).pCursors.offset(1 as isize) =
                *(*editor).pCursors.offset(0 as isize);
        } else if is_selection == 0 {
            (*editor).nSelectionType = stPosition;
            *(*editor).pCursors.offset(1 as isize) = tmp_cursor;
        } else if (*editor).nSelectionType as ::core::ffi::c_uint
            != stPosition as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            ME_ExtendAnchorSelection(editor);
        }
    } else if clickNum < 2 {
        ME_SelectByType(editor, stLine);
    } else if clickNum % 2 == 0 || is_shift != 0 {
        ME_SelectByType(editor, stParagraph);
    } else {
        ME_SelectByType(editor, stDocument);
    }
    ME_InvalidateSelection(editor);
    update_caret(editor);
    ME_SendSelChange(editor);
}
#[no_mangle]
pub unsafe extern "C" fn ME_MouseMove(editor: *mut ME_TextEditor, mut x: ::core::ffi::c_int, mut y: ::core::ffi::c_int) {
    let mut tmp_cursor: ME_Cursor = core::mem::zeroed();

    if (*editor).nSelectionType as ::core::ffi::c_uint
        == stDocument as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    x += (*editor).horz_si.nPos;
    y += (*editor).vert_si.nPos;

    tmp_cursor = *(*editor).pCursors.offset(0 as isize);
    /* FIXME: do something with the return value of cursor_from_virtual_coords */
    cursor_from_virtual_coords(
        editor,
        x,
        y,
        core::ptr::addr_of_mut!(tmp_cursor),
        (TRUE) as BOOL,
    );

    ME_InvalidateSelection(editor);
    *(*editor).pCursors.offset(0 as isize) = tmp_cursor;
    ME_ExtendAnchorSelection(editor);

    if (*editor).nSelectionType as ::core::ffi::c_uint
        != stPosition as ::core::ffi::c_int as ::core::ffi::c_uint
        && memcmp(
            (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor
                as *const ::core::ffi::c_void,
            (*editor).pCursors.offset(3 as isize) as *mut ME_Cursor
                as *const ::core::ffi::c_void,
            core::mem::size_of::<ME_Cursor>() as usize,
        ) != 0
    {
        /* The scroll the cursor towards the other end, since it was the one
         * extended by ME_ExtendAnchorSelection */
        editor_ensure_visible(
            editor,
            (*editor).pCursors.offset(1 as isize) as *mut ME_Cursor,
        );
    } else {
        editor_ensure_visible(
            editor,
            (*editor).pCursors.offset(0 as isize) as *mut ME_Cursor,
        );
    }

    ME_InvalidateSelection(editor);
    update_caret(editor);
    ME_SendSelChange(editor);
}

unsafe extern "C" fn ME_GetXForArrow(
    mut editor: *mut ME_TextEditor,
    mut pCursor: *mut ME_Cursor,
) -> ::core::ffi::c_int {
    let mut run: *mut ME_Run = (*pCursor).run;
    let mut x: ::core::ffi::c_int = 0;
    if (*editor).nUDArrowX != -1 {
        x = (*editor).nUDArrowX;
    } else {
        x = (*run).pt.x as ::core::ffi::c_int;
        x += ME_PointFromChar(editor, run, (*pCursor).nOffset, (TRUE) as BOOL);
        (*editor).nUDArrowX = x;
    }
    return x;
}

unsafe extern "C" fn cursor_move_line(
    mut editor: *mut ME_TextEditor,
    mut cursor: *mut ME_Cursor,
    mut up: BOOL,
    mut extend: BOOL,
) {
    let mut old_para: *mut ME_Paragraph = (*cursor).para;
    let mut new_para: *mut ME_Paragraph = ::core::ptr::null_mut::<ME_Paragraph>();
    let mut row: *mut ME_Row = row_from_cursor(cursor);
    let mut x: ::core::ffi::c_int = ME_GetXForArrow(editor, cursor);
    if up != 0 {
        row = row_prev_all_paras(row);
        if row.is_null() {
            if extend != 0 {
                ME_SetCursorToStart(editor, cursor);
            }
            return;
        }
        new_para = row_para(row);
        if ((*old_para).nFlags & (MEPF_ROWEND as i32)) != 0
            || (!para_cell(old_para).is_null()
                && para_cell(old_para) != para_cell(new_para))
        {
            new_para = para_prev(table_row_start(old_para));
            if new_para.is_null() {
                return;
            }
            row = para_first_row(new_para);
        }
        if ((*new_para).nFlags & (MEPF_ROWEND as i32)) != 0 {
            let mut cell: *mut ME_Cell = table_row_end_cell(new_para);
            while x < (*cell).pt.x && !cell_prev(cell).is_null() {
                cell = cell_prev(cell);
            }
            if !cell_next(cell).is_null() {
                row = para_end_row(cell_end_para(cell));
            }
        }
    } else {
        row = row_next_all_paras(row);
        if row.is_null() {
            if extend != 0 {
                ME_SetCursorToEnd(editor, cursor, (TRUE) as BOOL);
            }
            return;
        }
        new_para = row_para(row);
        if ((*old_para).nFlags & (MEPF_ROWSTART as i32)) != 0
            || (!para_cell(old_para).is_null()
                && para_cell(old_para) != para_cell(new_para))
        {
            new_para = para_next(table_row_end(old_para));
            if para_next(new_para).is_null() {
                return;
            }
            row = para_first_row(new_para);
        }
        if ((*new_para).nFlags & (MEPF_ROWSTART as i32)) != 0 {
            let mut cell_0: *mut ME_Cell = table_row_first_cell(new_para);
            while !cell_next(cell_0).is_null()
                && x >= (*cell_next(cell_0)).pt.x
            {
                cell_0 = cell_next(cell_0);
            }
            row = para_first_row(cell_first_para(cell_0));
        }
    }
    if row.is_null() {
        return;
    }
    row_cursor(editor, row, x, cursor);
}

unsafe extern "C" fn ME_ArrowPageUp(mut editor: *mut ME_TextEditor, mut cursor: *mut ME_Cursor) {
    let mut row: *mut ME_Row = para_first_row(editor_first_para(editor));
    let mut last_row: *mut ME_Row = core::ptr::null_mut();
    let mut x: i32 = 0;
    let mut yd: i32 = 0;
    let mut old_scroll_pos: i32 = (*editor).vert_si.nPos;

    if (*editor).vert_si.nPos < (*row).nHeight {
        ME_SetCursorToStart(editor, cursor);
        /* Native clears seems to clear this x value on page up at the top
         * of the text, but not on page down at the end of the text.
         * Doesn't make sense, but we try to be bug for bug compatible. */
        (*editor).nUDArrowX = -1;
    } else {
        x = ME_GetXForArrow(editor, cursor);
        row = row_from_cursor(cursor);

        ME_ScrollUp(editor, (*editor).sizeWindow.cy as i32);
        /* Only move the cursor by the amount scrolled. */
        yd = (*(*cursor).para).pt.y + (*row).pt.y + (*editor).vert_si.nPos - old_scroll_pos;
        last_row = row;

        loop {
            row = row_prev_all_paras(row);
            if row.is_null() {
                break;
            }
            if (*row_para(row)).pt.y + (*row).pt.y < yd {
                break;
            }
            last_row = row;
        }

        row_cursor(editor, last_row, x, cursor);
    }
}

unsafe extern "C" fn ME_ArrowPageDown(mut editor: *mut ME_TextEditor, mut cursor: *mut ME_Cursor) {
    let mut row: *mut ME_Row = para_end_row(para_prev(editor_end_para(editor)));
    let mut last_row: *mut ME_Row = ::core::ptr::null_mut::<ME_Row>();
    let mut x: ::core::ffi::c_int = 0;
    let mut yd: ::core::ffi::c_int = 0;
    let mut old_scroll_pos: ::core::ffi::c_int = (*editor).vert_si.nPos;
    x = ME_GetXForArrow(editor, cursor);
    if (*editor).vert_si.nPos as LONG
        >= (*row_para(row)).pt.y + (*row).pt.y - (*editor).sizeWindow.cy
    {
        ME_SetCursorToEnd(editor, cursor, (FALSE) as BOOL);
    } else {
        row = row_from_cursor(cursor);

        /* For native richedit controls:
         * v1.0 - v3.1 can only scroll down as far as the scrollbar lets us
         * v4.1 can scroll past this position here. */
        ME_ScrollDown(editor, (*editor).sizeWindow.cy as ::core::ffi::c_int);
        /* Only move the cursor by the amount scrolled. */
        yd = ((*(*cursor).para).pt.y + (*row).pt.y + (*editor).vert_si.nPos as LONG
            - old_scroll_pos as LONG) as ::core::ffi::c_int;
        last_row = row;

        loop {
            row = row_next_all_paras(row);
            if row.is_null() {
                break;
            }
            if (*row_para(row)).pt.y + (*row).pt.y >= yd as LONG {
                break;
            }
            last_row = row;
        }

        row_cursor(editor, last_row, x, cursor);
    }
}

unsafe extern "C" fn ME_ArrowHome(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) {
    let row: *mut ME_Row = row_from_cursor(cursor);

    row_first_cursor(row, cursor);
}

unsafe extern "C" fn ME_ArrowCtrlHome(editor: *mut ME_TextEditor, pCursor: *mut ME_Cursor) {
    ME_SetCursorToStart(editor, pCursor);
}

unsafe extern "C" fn ME_ArrowEnd(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) {
    let row: *mut ME_Row = row_from_cursor(cursor);

    row_end_cursor(row, cursor, (FALSE) as BOOL);
}

unsafe extern "C" fn ME_ArrowCtrlEnd(editor: *mut ME_TextEditor, pCursor: *mut ME_Cursor) {
    ME_SetCursorToEnd(editor, pCursor, (FALSE) as BOOL);
}
#[no_mangle]
pub unsafe extern "C" fn ME_IsSelection(editor: *mut ME_TextEditor) -> BOOL {
    return ((*(*editor).pCursors.offset(0 as isize)).run
        != (*(*editor).pCursors.offset(1 as isize)).run
        || (*(*editor).pCursors.offset(0 as isize)).nOffset
            != (*(*editor).pCursors.offset(1 as isize)).nOffset)
        as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DeleteSelection(editor: *mut ME_TextEditor) {
    let mut from: LONG = 0;
    let mut to: LONG = 0;
    let nStartCursor: ::core::ffi::c_int = ME_GetSelectionOfs(
        editor,
        core::ptr::addr_of_mut!(from),
        core::ptr::addr_of_mut!(to),
    );
    let nEndCursor: ::core::ffi::c_int = nStartCursor ^ 1;
    ME_DeleteTextAtCursor(editor, nStartCursor, to - from);
    *(*editor).pCursors.offset(nEndCursor as isize) =
        *(*editor).pCursors.offset(nStartCursor as isize);
}
#[no_mangle]
pub unsafe extern "C" fn ME_GetSelectionInsertStyle(editor: *mut ME_TextEditor) -> *mut ME_Style {
    return style_get_insert_style(editor, (*editor).pCursors);
}
#[no_mangle]
pub unsafe extern "C" fn ME_SendSelChange(editor: *mut ME_TextEditor) {
    let mut sc: SELCHANGE = core::mem::zeroed();

    sc.nmhdr.hwndFrom = core::ptr::null_mut();
    sc.nmhdr.idFrom = 0 as UINT_PTR;
    sc.nmhdr.code = EN_SELCHANGE as UINT;
    ME_GetSelectionOfs(
        editor,
        core::ptr::addr_of_mut!(sc.chrg.cpMin),
        core::ptr::addr_of_mut!(sc.chrg.cpMax),
    );
    sc.seltyp = SEL_EMPTY as WORD;
    if sc.chrg.cpMin != sc.chrg.cpMax {
        sc.seltyp = (sc.seltyp as ::core::ffi::c_int | SEL_TEXT as ::core::ffi::c_int) as WORD;
    }
    if sc.chrg.cpMin < sc.chrg.cpMax + 1 as LONG {
        sc.seltyp = (sc.seltyp as ::core::ffi::c_int | SEL_MULTICHAR as ::core::ffi::c_int) as WORD;
    }

    if sc.chrg.cpMin != (*editor).notified_cr.cpMin || sc.chrg.cpMax != (*editor).notified_cr.cpMax
    {
        ME_ClearTempStyle(editor);

        (*editor).notified_cr = sc.chrg;

        if (*editor).nEventMask & ENM_SELCHANGE as ::core::ffi::c_int != 0 {
            WINE_TRACE!("cpMin=%ld cpMax=%ld seltyp=%d (%s %s)\n", sc.chrg.cpMin, sc.chrg.cpMax, sc.seltyp as ::core::ffi::c_int, if sc.seltyp as ::core::ffi::c_int & 0x1 as ::core::ffi::c_int != 0 { b"SEL_TEXT\0" as *const u8 as *const ::core::ffi::c_char } else { b"\0" as *const u8 as *const ::core::ffi::c_char }, if sc.seltyp as ::core::ffi::c_int & 0x4 as ::core::ffi::c_int != 0 { b"SEL_MULTICHAR\0" as *const u8 as *const ::core::ffi::c_char } else { b"\0" as *const u8 as *const ::core::ffi::c_char });
            ITextHost_TxNotify!(
                (*editor).texthost,
                sc.nmhdr.code as DWORD,
                core::ptr::addr_of_mut!(sc) as *mut ::core::ffi::c_void,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_ArrowKey(editor: *mut ME_TextEditor, nVKey: ::core::ffi::c_int, extend: BOOL, ctrl: BOOL) -> BOOL {
    let mut nCursor: c_int = 0;
    let mut p: *mut ME_Cursor = (*editor).pCursors.offset(nCursor as isize) as *mut ME_Cursor;
    let mut tmp_curs: ME_Cursor = *p;
    let mut success: BOOL = (FALSE as i32);

    ME_CheckCharOffsets(editor);
    match (nVKey) as u32 {
        VK_LEFT => {
            if ctrl != 0 {
                success = ME_MoveCursorWords(editor, core::ptr::addr_of_mut!(tmp_curs), -(1));
            } else {
                success = ME_MoveCursorChars(editor, core::ptr::addr_of_mut!(tmp_curs), -(1), extend) as BOOL;
            }
        }
        VK_RIGHT => {
            if ctrl != 0 {
                success = ME_MoveCursorWords(editor, core::ptr::addr_of_mut!(tmp_curs), 1);
            } else {
                success = ME_MoveCursorChars(editor, core::ptr::addr_of_mut!(tmp_curs), 1, extend) as BOOL;
            }
        }
        VK_UP => {
            cursor_move_line(editor, core::ptr::addr_of_mut!(tmp_curs), (TRUE) as BOOL, extend);
        }
        VK_DOWN => {
            cursor_move_line(editor, core::ptr::addr_of_mut!(tmp_curs), (FALSE) as BOOL, extend);
        }
        VK_PRIOR => {
            ME_ArrowPageUp(editor, core::ptr::addr_of_mut!(tmp_curs));
        }
        VK_NEXT => {
            ME_ArrowPageDown(editor, core::ptr::addr_of_mut!(tmp_curs));
        }
        VK_HOME => {
            if ctrl != 0 {
                ME_ArrowCtrlHome(editor, core::ptr::addr_of_mut!(tmp_curs));
            } else {
                ME_ArrowHome(editor, core::ptr::addr_of_mut!(tmp_curs));
            }
        }
        VK_END => {
            if ctrl != 0 {
                ME_ArrowCtrlEnd(editor, core::ptr::addr_of_mut!(tmp_curs));
            } else {
                ME_ArrowEnd(editor, core::ptr::addr_of_mut!(tmp_curs));
            }
        }
        _ => {}
    }

    if extend == 0 {
        *(*editor).pCursors.offset(1 as isize) = tmp_curs;
    }
    *p = tmp_curs;

    ME_InvalidateSelection(editor);
    ME_Repaint(editor);
    hide_caret(editor);
    editor_ensure_visible(editor, core::ptr::addr_of_mut!(tmp_curs));
    update_caret(editor);
    ME_SendSelChange(editor);
    return success;
}
