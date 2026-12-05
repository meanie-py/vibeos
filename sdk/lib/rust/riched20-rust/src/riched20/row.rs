use crate::riched20::list::ME_FindItemBack;
use crate::riched20::list::ME_FindItemFwd;
use crate::riched20::para::para_first_row;
use crate::riched20::para::para_next;
use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn row_next(row: *mut ME_Row) -> *mut ME_Row {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut();
    item = ME_FindItemFwd(row_get_di(row), diStartRowOrParagraphOrEnd);
    if item.is_null() || (*item).type_ as u32 != diStartRow as u32 {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}
#[no_mangle]
pub unsafe extern "C" fn row_next_all_paras(mut row: *mut ME_Row) -> *mut ME_Row {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut();
    item = ME_FindItemFwd(row_get_di(row), diStartRow);
    if item.is_null() {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}
#[no_mangle]
pub unsafe extern "C" fn row_prev_all_paras(row: *mut ME_Row) -> *mut ME_Row {
    let mut item: *mut ME_DisplayItem;
    item = ME_FindItemBack(row_get_di(row), diStartRow);
    if item.is_null() {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}
#[no_mangle]
pub unsafe extern "C" fn row_first_run(row: *mut ME_Row) -> *mut ME_Run {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut();

    item = ME_FindItemFwd(row_get_di(row), diRunOrStartRow);
    assert!((*item).type_ as u32 == diRun as u32);
    return core::ptr::addr_of_mut!((*item).member.run);
}
#[no_mangle]
pub unsafe extern "C" fn row_next_run(mut row: *mut ME_Row, mut run: *mut ME_Run) -> *mut ME_Run {
    let mut item: *mut ME_DisplayItem = ::core::ptr::null_mut::<ME_DisplayItem>();

    assert!(
        row == core::ptr::addr_of_mut!(
            (*ME_FindItemBack(run_get_di(run), diStartRow)).member.row
        )
    );

    item = ME_FindItemFwd(run_get_di(run), diRunOrStartRow);
    if item.is_null() || (*item).type_ == diStartRow {
        return ::core::ptr::null_mut::<ME_Run>();
    }
    return core::ptr::addr_of_mut!((*item).member.run);
}
#[no_mangle]
pub unsafe extern "C" fn row_from_cursor(cursor: *mut ME_Cursor) -> *mut ME_Row {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut();
    item = ME_FindItemBack(run_get_di((*cursor).run), diStartRow);
    // Before the first wrap there is no diStartRow, and row.c returns `&item->member.row`
    // over a NULL item: a near-NULL pointer that editor_ensure_visible computes eagerly and
    // only dereferences once rows exist. In Rust that place expression on NULL is UB, so
    // LLVM deleted ME_FindItemBack's `di != NULL` exit and the inlined walk read address 0
    // (every i386 riched20 test process crashed in WM_SETTEXT). Return NULL explicitly.
    if item.is_null() {
        return core::ptr::null_mut();
    }
    return core::ptr::addr_of_mut!((*item).member.row);
}
#[no_mangle]
pub unsafe extern "C" fn row_first_cursor(row: *mut ME_Row, cursor: *mut ME_Cursor) {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut();
    item = ME_FindItemFwd(row_get_di(row), diRun);
    (*cursor).run = core::ptr::addr_of_mut!((*item).member.run);
    (*cursor).para = (*(*cursor).run).para as *mut ME_Paragraph;
    (*cursor).nOffset = 0;
}
#[no_mangle]
pub unsafe extern "C" fn row_end_cursor(row: *mut ME_Row, cursor: *mut ME_Cursor, include_eop: BOOL) {
    let mut item: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();
    let mut run: *mut ME_DisplayItem = core::ptr::null_mut::<ME_DisplayItem>();
    item = ME_FindItemFwd(row_get_di(row), diStartRowOrParagraphOrEnd);
    run = ME_FindItemBack(item, diRun);
    (*cursor).run = core::ptr::addr_of_mut!((*run).member.run);
    (*cursor).para = (*(*cursor).run).para as *mut ME_Paragraph;
    (*cursor).nOffset = if (*item).type_ as ::core::ffi::c_uint
        == diStartRow as ::core::ffi::c_int as ::core::ffi::c_uint
        || include_eop != 0
    {
        (*(*cursor).run).len
    } else {
        0
    };
}
#[no_mangle]
pub unsafe extern "C" fn row_para(row: *mut ME_Row) -> *mut ME_Paragraph {
    let mut cursor: ME_Cursor = ME_Cursor {
        para: core::ptr::null_mut::<ME_Paragraph>(),
        run: core::ptr::null_mut::<ME_Run>(),
        nOffset: 0,
    };
    row_first_cursor(row, core::ptr::addr_of_mut!(cursor));
    return cursor.para;
}
#[no_mangle]
pub unsafe extern "C" fn row_from_row_number(editor: *mut ME_TextEditor, row_num: ::core::ffi::c_int) -> *mut ME_Row {
    let mut para: *mut ME_Paragraph = editor_first_para(editor);
    let mut row: *mut ME_Row;
    let mut count: ::core::ffi::c_int = 0;

    while !para_next(para).is_null() && count + (*para).nRows <= row_num {
        count += (*para).nRows;
        para = para_next(para);
    }
    if para_next(para).is_null() {
        return ::core::ptr::null_mut::<ME_Row>();
    }

    row = para_first_row(para);
    while !row.is_null() && count < row_num {
        row = row_next(row);
        count += 1;
    }

    return row;
}
#[no_mangle]
pub unsafe extern "C" fn row_number_from_char_ofs(editor: *mut ME_TextEditor, ofs: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut para: *mut ME_Paragraph = editor_first_para(editor);
    let mut row: *mut ME_Row = ::core::ptr::null_mut::<ME_Row>();
    let mut cursor: ME_Cursor = core::mem::zeroed::<ME_Cursor>();
    let mut row_num: ::core::ffi::c_int = 0;

    while !para_next(para).is_null() && (*para_next(para)).nCharOfs <= ofs {
        row_num += (*para).nRows;
        para = para_next(para);
    }

    if !para_next(para).is_null() {
        row = para_first_row(para);
        while !row.is_null() {
            row_end_cursor(row, &raw mut cursor, (TRUE) as BOOL);
            if ME_GetCursorOfs(&raw mut cursor) > ofs {
                break;
            }
            row_num += 1;
            row = row_next(row);
        }
    }

    return row_num;
}
