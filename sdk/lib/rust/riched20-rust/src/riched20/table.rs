use crate::riched20::list::ME_FindItemBack;
use crate::riched20::list::ME_FindItemFwd;
use crate::riched20::caret::ME_GetCursorOfs;
use crate::riched20::caret::ME_InsertTextFromCursor;
use crate::riched20::paint::ME_InvalidateSelection;
use crate::riched20::caret::ME_IsSelection;
use crate::riched20::list::ME_MakeDI;
use crate::riched20::caret::ME_MoveCursorChars;
use crate::riched20::style::ME_ReleaseStyle;
use crate::riched20::paint::ME_Repaint;
use crate::riched20::caret::ME_SendSelChange;
use crate::riched20::wrap::ME_WrapMarkedParagraphs;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_end_run;
use crate::riched20::para::para_first_run;
use crate::riched20::para::para_in_table;
use crate::riched20::para::para_next;
use crate::riched20::para::para_prev;
use crate::riched20::para::para_split;
use crate::riched20::run::run_next;
use crate::riched20::run::run_next_all_paras;
use crate::riched20::run::run_prev;
use crate::riched20::run::run_split;
use crate::riched20::style::style_get_insert_style;
use crate::riched20::caret::update_caret;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_80E09B2F645F: [u16; 3] = [0x000Du16, 0x000A, 0x0000];

use core::ffi::c_void;

unsafe extern "C" fn table_insert_end_para(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor, eol_str: *const WCHAR, eol_len: i32, para_flags: i32) -> *mut ME_Paragraph {
    let style: *mut ME_Style = style_get_insert_style(editor, cursor);
    let mut para: *mut ME_Paragraph;

    if (*cursor).nOffset != 0 {
        run_split(editor, cursor);
    }

    para = para_split(editor, (*cursor).run, style, eol_str, eol_len, para_flags);
    ME_ReleaseStyle(style);
    (*cursor).para = para;
    (*cursor).run = para_first_run(para);
    return para;
}
#[no_mangle]
pub unsafe extern "C" fn table_insert_row_start(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) -> *mut ME_Paragraph {
    let mut para: *mut ME_Paragraph;
    para = table_insert_end_para(editor, cursor, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2, (MEPF_ROWSTART as i32));
    return para_prev(para);
}
#[no_mangle]
pub unsafe extern "C" fn table_insert_row_start_at_para(editor: *mut ME_TextEditor, para: *mut ME_Paragraph) -> *mut ME_Paragraph {
    let mut para = para;
    let mut prev_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut end_para: *mut ME_Paragraph = core::ptr::null_mut();
    let mut start_row: *mut ME_Paragraph = core::ptr::null_mut();
    let mut cursor: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut(),
        run: core::ptr::null_mut(),
        nOffset: 0,
    };

    cursor.para = para;
    cursor.run = para_first_run(para);
    cursor.nOffset = 0;

    start_row = table_insert_row_start(editor, core::ptr::addr_of_mut!(cursor));

    end_para = para_next((*(*editor).pCursors.offset(0 as isize)).para);
    prev_para = para_next(start_row);
    para = para_next(prev_para);

    while para != end_para {
        (*para).cell = para_cell(prev_para) as *mut ME_Cell;
        (*para).nFlags |= (MEPF_CELL as i32);
        (*para).nFlags &= (!(MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int)) as i32;
        (*para).fmt.dwMask |= (PFM_TABLE | PFM_TABLEROWDELIMITER) as DWORD;
        (*para).fmt.wEffects = ((*para).fmt.wEffects as i32 | (PFE_TABLE as i32)) as WORD;
        (*para).fmt.wEffects = ((*para).fmt.wEffects as i32 & (!PFE_TABLEROWDELIMITER) as i32) as WORD;
        prev_para = para;
        para = para_next(para);
    }
    return start_row;
}
#[no_mangle]
pub unsafe extern "C" fn table_insert_cell(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) -> *mut ME_Paragraph {
    let mut tab: WCHAR = '\t' as u16;
    return table_insert_end_para(
        editor,
        (*editor).pCursors,
        core::ptr::addr_of_mut!(tab),
        1,
        (MEPF_CELL as i32),
    );
}
#[no_mangle]
pub unsafe extern "C" fn table_insert_row_end(editor: *mut ME_TextEditor, cursor: *mut ME_Cursor) -> *mut ME_Paragraph {
    let mut para: *mut ME_Paragraph = core::ptr::null_mut();
    para = table_insert_end_para(editor, cursor, RUSTCONV_WSTR_80E09B2F645F.as_ptr(), 2, (MEPF_ROWEND as i32));
    return para_prev(para);
}
#[no_mangle]
pub unsafe extern "C" fn table_row_end(mut para: *mut ME_Paragraph) -> *mut ME_Paragraph {
    let mut cell: *mut ME_Cell;
    if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
        return para;
    }
    if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
        para = para_next(para);
    }
    cell = para_cell(para);
    while !cell_next(cell).is_null() {
        cell = cell_next(cell);
    }
    para = core::ptr::addr_of_mut!(
        (*ME_FindItemFwd(cell_get_di(cell), diParagraph)).member.para
    );
    assert!(!para.is_null() && (*para).nFlags & (MEPF_ROWEND as i32) != 0);
    return para;
}

#[no_mangle]
pub unsafe extern "C" fn table_row_start(mut para: *mut ME_Paragraph) -> *mut ME_Paragraph {
    let mut cell: *mut ME_Cell;

    if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
        return para;
    }
    if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
        para = para_prev(para);
    }
    cell = para_cell(para);

    while !cell_prev(cell).is_null() {
        cell = cell_prev(cell);
    }

    para = core::ptr::addr_of_mut!(
        (*ME_FindItemBack(
            cell_get_di(cell),
            diParagraph,
        ))
        .member
        .para
    );
    assert!(!para.is_null() && ((*para).nFlags & (MEPF_ROWSTART as i32)) != 0);
    return para;
}
#[no_mangle]
pub unsafe extern "C" fn table_outer_para(mut para: *mut ME_Paragraph) -> *mut ME_Paragraph {
    if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
        para = para_prev(para);
    }
    while !para_cell(para).is_null() {
        para = table_row_start(para);
        if para_cell(para).is_null() {
            break;
        }
        para = core::ptr::addr_of_mut!(
            (*ME_FindItemBack(
                cell_get_di(para_cell(para)),
                diParagraph,
            ))
            .member
            .para
        );
    }
    return para;
}
#[no_mangle]
pub unsafe extern "C" fn table_row_first_cell(mut para: *mut ME_Paragraph) -> *mut ME_Cell {
    if para_in_table(para) == 0 {
        return core::ptr::null_mut::<ME_Cell>();
    }
    para = para_next(table_row_start(para));
    return para_cell(para);
}
#[no_mangle]
pub unsafe extern "C" fn table_row_end_cell(mut para: *mut ME_Paragraph) -> *mut ME_Cell {
    if para_in_table(para) == 0 {
        return core::ptr::null_mut();
    }
    para = para_prev(table_row_end(para));
    return cell_next(para_cell(para));
}
#[no_mangle]
pub unsafe extern "C" fn cell_create() -> *mut ME_Cell {
    let mut item: *mut ME_DisplayItem = ME_MakeDI(diCell);
    return core::ptr::addr_of_mut!((*item).member.cell);
}

#[no_mangle]
pub unsafe extern "C" fn cell_next(cell: *mut ME_Cell) -> *mut ME_Cell {
    (*cell).next_cell
}

#[no_mangle]
pub unsafe extern "C" fn cell_prev(cell: *mut ME_Cell) -> *mut ME_Cell {
    (*cell).prev_cell
}
#[no_mangle]
pub unsafe extern "C" fn cell_first_para(cell: *mut ME_Cell) -> *mut ME_Paragraph {
    return &raw mut (*ME_FindItemFwd(cell_get_di(cell), diParagraph)).member.para;
}
#[no_mangle]
pub unsafe extern "C" fn cell_end_para(cell: *mut ME_Cell) -> *mut ME_Paragraph {
    let next: *mut ME_Cell = cell_next(cell);

    if next.is_null() { return cell_first_para(cell); } /* End of row */

    return core::ptr::addr_of_mut!(
        (*ME_FindItemBack(cell_get_di(next), diParagraph)).member.para
    );
}
#[no_mangle]
pub unsafe extern "C" fn table_protect_partial_deletion(
    editor: *mut ME_TextEditor,
    c: *mut ME_Cursor,
    num_chars: *mut i32,
) {
    let start_ofs: i32 = ME_GetCursorOfs(c);
    let mut c2: ME_Cursor = *c;
    let mut this_para: *mut ME_Paragraph = (*c).para;
    let mut end_para: *mut ME_Paragraph = core::ptr::null_mut();

    ME_MoveCursorChars(editor, core::ptr::addr_of_mut!(c2), *num_chars, (FALSE) as BOOL);
    end_para = c2.para;
    if ((*c2.run).nFlags & (MERF_ENDPARA as i32)) != 0
    {
        /* End offset might be in the middle of the end paragraph run.
         * If this is the case, then we need to use the next paragraph as the last
         * paragraphs.
         */
        let remaining: i32 = start_ofs + *num_chars - (*c2.run).nCharOfs - (*end_para).nCharOfs;
        if remaining != 0
        {
            assert!(remaining < (*c2.run).len);
            end_para = para_next(end_para);
        }
    }
    if (*editor).bEmulateVersion10() == 0 /* v4.1 */
    {
        if para_cell(this_para) != para_cell(end_para)
            || (((*this_para).nFlags | (*end_para).nFlags) & (MEPF_ROWSTART as ::core::ffi::c_int | MEPF_ROWEND as ::core::ffi::c_int)) != 0
        {
            while this_para != end_para
            {
                let mut next_para: *mut ME_Paragraph = para_next(this_para);
                let mut truancate_del: i32 = (FALSE as i32);
                if ((*this_para).nFlags & (MEPF_ROWSTART as i32)) != 0
                {
                    /* The following while loop assumes that next_para is MEPF_ROWSTART,
                     * so moving back one paragraph lets it be processed as the start
                     * of the row. */
                    next_para = this_para;
                    this_para = para_prev(this_para);
                }
                else if para_cell(next_para) != para_cell(this_para)
                    || ((*this_para).nFlags & (MEPF_ROWEND as i32)) != 0
                {
                    /* Start of the deletion from after the start of the table row. */
                    truancate_del = (TRUE as i32);
                }
                while truancate_del == 0 && ((*next_para).nFlags & (MEPF_ROWSTART as i32)) != 0
                {
                    next_para = para_next(table_row_end(next_para));
                    if (*next_para).nCharOfs > start_ofs + *num_chars
                    {
                        /* End of deletion is not past the end of the table row. */
                        next_para = para_next(this_para);
                        /* Delete the end paragraph preceding the table row if the
                         * preceding table row will be empty. */
                        if (*this_para).nCharOfs >= start_ofs
                        {
                            next_para = para_next(next_para);
                        }
                        truancate_del = (TRUE as i32);
                    }
                    else
                    {
                        this_para = para_prev(next_para);
                    }
                }
                if truancate_del != 0
                {
                    let end_run: *mut ME_Run = para_end_run(para_prev(next_para));
                    let mut new_chars: i32 = (*next_para).nCharOfs - start_ofs - (*end_run).len;
                    new_chars = max!(new_chars, 0);
                    assert!(new_chars <= *num_chars);
                    *num_chars = new_chars;
                    break;
                }
                this_para = next_para;
            }
        }
    }
    else /* v1.0 - 3.0 */
    {
        let mut run: *mut ME_Run = core::ptr::null_mut();
        let mut chars_to_boundary: i32 = 0;

        if ((*this_para).nCharOfs != start_ofs || this_para == end_para)
            && para_in_table(this_para) != 0
        {
            run = (*c).run;
            /* Find the next tab or end paragraph to use as a delete boundary */
            while ((*run).nFlags & (MERF_TAB as ::core::ffi::c_int | MERF_ENDPARA as ::core::ffi::c_int)) == 0
            {
                run = run_next(run);
            }
            chars_to_boundary = (*run).nCharOfs - (*(*c).run).nCharOfs - (*c).nOffset;
            *num_chars = min!(*num_chars, chars_to_boundary);
        }
        else if para_in_table(end_para) != 0
        {
            /* The deletion starts from before the row, so don't join it with
             * previous non-empty paragraphs. */
            let mut cur_para: *mut ME_Paragraph = core::ptr::null_mut();
            run = core::ptr::null_mut();
            if start_ofs > (*this_para).nCharOfs
            {
                cur_para = para_prev(end_para);
                run = para_end_run(cur_para);
            }
            if run.is_null()
            {
                cur_para = end_para;
                run = para_first_run(end_para);
            }
            if !run.is_null()
            {
                chars_to_boundary = (*cur_para).nCharOfs + (*run).nCharOfs - start_ofs;
                if chars_to_boundary >= 0
                {
                    *num_chars = min!(*num_chars, chars_to_boundary);
                }
            }
        }
        if *num_chars < 0
        {
            *num_chars = 0;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn table_append_row(editor: *mut ME_TextEditor, table_row: *mut ME_Paragraph) -> *mut ME_Paragraph {
    let mut endl: WCHAR = '\r' as WCHAR;
    let mut tab: WCHAR = '\t' as WCHAR;
    let mut run: *mut ME_Run = core::ptr::null_mut();
    let mut i: core::ffi::c_int = 0;

    if (*editor).bEmulateVersion10() == 0 {
        let mut new_cell: *mut ME_Cell = core::ptr::null_mut();
        let mut cell: *mut ME_Cell = core::ptr::null_mut();
        let mut para: *mut ME_Paragraph = core::ptr::null_mut();
        let mut prev_table_end: *mut ME_Paragraph = core::ptr::null_mut();
        let mut new_row_start: *mut ME_Paragraph = core::ptr::null_mut();

        cell = table_row_first_cell(table_row);
        prev_table_end = table_row_end(table_row);
        para = para_next(prev_table_end);
        run = para_first_run(para);
        (*(*editor).pCursors.offset(0 as isize)).para = para;
        (*(*editor).pCursors.offset(0 as isize)).run = run;
        (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
        *(*editor).pCursors.offset(1 as isize) =
            *(*editor).pCursors.offset(0 as isize);
        new_row_start = table_insert_row_start(editor, (*editor).pCursors);
        new_cell = table_row_first_cell(new_row_start);
        /* Copy cell properties */
        (*new_cell).nRightBoundary = (*cell).nRightBoundary;
        (*new_cell).border = (*cell).border;
        while !cell_next(cell).is_null() {
            cell = cell_next(cell);
            para = table_insert_cell(editor, (*editor).pCursors);
            new_cell = para_cell(para);
            /* Copy cell properties */
            (*new_cell).nRightBoundary = (*cell).nRightBoundary;
            (*new_cell).border = (*cell).border;
        }
        para = table_insert_row_end(editor, (*editor).pCursors);
        (*para).fmt = (*prev_table_end).fmt;
        /* return the table row start for the inserted paragraph */
        return new_row_start;
    } else {
        /* v1.0 - 3.0 */
        run = para_end_run(table_row);
        assert!(para_in_table(table_row) != 0);
        (*(*editor).pCursors.offset(0 as isize)).para = table_row;
        (*(*editor).pCursors.offset(0 as isize)).run = run;
        (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
        *(*editor).pCursors.offset(1 as isize) =
            *(*editor).pCursors.offset(0 as isize);
        ME_InsertTextFromCursor(
            editor,
            0,
            core::ptr::addr_of_mut!(endl),
            1,
            (*run).style,
        );
        run = (*(*editor).pCursors.offset(0 as isize)).run;
        i = 0;
        while i < (*table_row).fmt.cTabCount as core::ffi::c_int {
            ME_InsertTextFromCursor(
                editor,
                0,
                core::ptr::addr_of_mut!(tab),
                1,
                (*run).style,
            );
            i += 1;
        }

        return para_next(table_row);
    }
}

unsafe extern "C" fn table_select_next_cell_or_append(editor: *mut ME_TextEditor, mut run: *mut ME_Run) {
    let mut para: *mut ME_Paragraph = (*run).para;
    let mut cell: *mut ME_Cell = core::ptr::null_mut();
    let mut i: i32 = 0;

    assert!(para_in_table( para ) != 0);
    if (*editor).bEmulateVersion10() == 0 {
        if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
            cell = para_cell( para_next( para ) );
        } else if (*para).nFlags & (MEPF_ROWEND as i32) != 0 {
            cell = para_cell( para_prev( para ) );
        } else {
            cell = para_cell( para );
        }

        if !cell_next( cell ).is_null() && !cell_next( cell_next( cell ) ).is_null() {
            cell = cell_next( cell );
        } else {
            para = para_next( table_row_end( para ) );
            if (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
                cell = para_cell( para_next( para ) );
            } else {
                para = para_prev( para );
                para = table_append_row( editor, table_row_start( para ) );
                para = para_next( para );
                (*(*editor).pCursors.offset(0 as isize)).para = para;
                (*(*editor).pCursors.offset(0 as isize)).run = para_first_run( para );
                (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                *(*editor).pCursors.offset(1 as isize) =
                    *(*editor).pCursors.offset(0 as isize);
                ME_WrapMarkedParagraphs(editor);
                return;
            }
        }
        (*(*editor).pCursors.offset(1 as isize)).para = cell_first_para( cell );
        (*(*editor).pCursors.offset(1 as isize)).run =
            para_first_run( (*(*editor).pCursors.offset(1 as isize)).para );
        (*(*editor).pCursors.offset(1 as isize)).nOffset = 0;
        (*(*editor).pCursors.offset(0 as isize)).para = cell_end_para( cell );
        (*(*editor).pCursors.offset(0 as isize)).run =
            para_end_run( (*(*editor).pCursors.offset(0 as isize)).para );
        (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
    } else {
        if (*run).nFlags & (MERF_ENDPARA as i32) != 0 && para_in_table( para_next( para ) ) != 0 {
            run = run_next_all_paras( run );
            assert!(!run.is_null());
        }
        i = 0;
        while i < 2 {
            while (*run).nFlags & (MERF_TAB as i32) == 0 {
                if run_next( run ).is_null() {
                    para = para_next( (*run).para );
                    if para_in_table( para ) != 0 {
                        run = para_first_run( para );
                        (*(*editor).pCursors.offset(0 as isize)).para = para;
                        (*(*editor).pCursors.offset(0 as isize)).run = run;
                        (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                        i = 1;
                    } else {
                        para = table_append_row( editor, para_prev( para ) );
                        (*(*editor).pCursors.offset(0 as isize)).para = para;
                        (*(*editor).pCursors.offset(0 as isize)).run = para_first_run( para );
                        (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
                        *(*editor).pCursors.offset(1 as isize) =
                            *(*editor).pCursors.offset(0 as isize);
                        ME_WrapMarkedParagraphs(editor);
                        return;
                    }
                } else {
                    run = run_next( run );
                }
            }
            if i == 0 {
                run = run_next_all_paras( run );
            }
            (*(*editor).pCursors.offset(i as isize)).run = run;
            (*(*editor).pCursors.offset(i as isize)).para = (*run).para;
            (*(*editor).pCursors.offset(i as isize)).nOffset = 0;
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn table_handle_tab(editor: *mut ME_TextEditor, selected_row: BOOL) {
    /* FIXME: Shift tab should move to the previous cell. */
    let mut fromCursor: ME_Cursor = core::mem::zeroed();
    let mut toCursor: ME_Cursor = core::mem::zeroed();
    ME_InvalidateSelection(editor);
    {
        let mut from: core::ffi::c_int = 0;
        let mut to: core::ffi::c_int = 0;
        from = ME_GetCursorOfs((*editor).pCursors.add(0 as usize));
        to = ME_GetCursorOfs((*editor).pCursors.add(1 as usize));
        if from <= to {
            fromCursor = *(*editor).pCursors.add(0 as usize);
            toCursor = *(*editor).pCursors.add(1 as usize);
        } else {
            fromCursor = *(*editor).pCursors.add(1 as usize);
            toCursor = *(*editor).pCursors.add(0 as usize);
        }
    }
    if (*editor).bEmulateVersion10() == 0 {
        if para_in_table(toCursor.para) == 0 {
            *(*editor).pCursors.add(0 as usize) = toCursor;
            *(*editor).pCursors.add(1 as usize) = toCursor;
        } else {
            table_select_next_cell_or_append(editor, toCursor.run);
        }
    } else {
        /* v1.0 - 3.0 */
        if para_in_table(fromCursor.para) == 0 {
            *(*editor).pCursors.add(0 as usize) = fromCursor;
            *(*editor).pCursors.add(1 as usize) = fromCursor;
            /* FIXME: For some reason the caret is shown at the start of the
             *        previous paragraph in v1.0 to v3.0 */
        } else if selected_row != 0 || para_in_table(toCursor.para) == 0 {
            table_select_next_cell_or_append(editor, fromCursor.run);
        } else {
            let mut run: *mut ME_Run = run_prev(toCursor.run);

            if ME_IsSelection(editor) != 0
                && toCursor.nOffset == 0
                && !run.is_null()
                && ((*run).nFlags & (MERF_TAB as i32)) != 0
            {
                table_select_next_cell_or_append(editor, run);
            } else {
                table_select_next_cell_or_append(editor, toCursor.run);
            }
        }
    }
    ME_InvalidateSelection(editor);
    ME_Repaint(editor);
    update_caret(editor);
    ME_SendSelChange(editor);
}
#[no_mangle]
pub unsafe extern "C" fn table_move_from_row_start(editor: *mut ME_TextEditor) {
    let mut para: *mut ME_Paragraph = (*(*editor).pCursors.offset(0 as isize)).para;
    if para == (*(*editor).pCursors.offset(1 as isize)).para && (*para).nFlags & (MEPF_ROWSTART as i32) != 0 {
        para = para_next(para);
        (*(*editor).pCursors.offset(0 as isize)).para = para;
        (*(*editor).pCursors.offset(0 as isize)).run = para_first_run(para);
        (*(*editor).pCursors.offset(0 as isize)).nOffset = 0;
        *(*editor).pCursors.offset(1 as isize) = *(*editor).pCursors.offset(0 as isize);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeTableDef(editor: *mut ME_TextEditor) -> *mut RTFTable {
    let mut tableDef: *mut RTFTable = calloc(
        (1 as usize) as _,
        (core::mem::size_of::<RTFTable>() as usize) as _,
    ) as *mut RTFTable;

    if (*editor).bEmulateVersion10() == 0 {
        /* v4.1 */
        (*tableDef).gapH = 10;
    }
    return tableDef;
}
#[no_mangle]
pub unsafe extern "C" fn ME_InitTableDef(editor: *mut ME_TextEditor, tableDef: *mut RTFTable) {
    ZeroMemory!(
        core::ptr::addr_of_mut!((*tableDef).cells) as *mut core::ffi::c_void,
        core::mem::size_of::<[RTFCell; 63]>(),
    );
    ZeroMemory!(
        core::ptr::addr_of_mut!((*tableDef).border) as *mut core::ffi::c_void,
        core::mem::size_of::<[RTFBorder; 6]>(),
    );
    (*tableDef).numCellsDefined = 0;
    (*tableDef).leftEdge = 0;
    if (*editor).bEmulateVersion10() == 0 {
        (*tableDef).gapH = 10;
    } else {
        (*tableDef).gapH = 0;
    }
}
