use crate::riched20::style::ME_AddRefStyle;
use crate::riched20::string::ME_DestroyString;
use crate::riched20::style::ME_ReleaseStyle;
use crate::riched20::run::ME_SetCharFormat;
use crate::riched20::run::cursor_from_char_ofs;
use crate::riched20::para::para_cell;
use crate::riched20::para::para_join;
use crate::riched20::para::para_mark_rewrap;
use crate::riched20::para::para_split;
use crate::riched20::run::run_insert;
use crate::riched20::run::run_split;
use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn destroy_undo_item(undo: *mut undo_item) {
    match (*undo).type_ {
        undo_insert_run => {
            free(((*undo).u.insert_run.str_).cast());
            ME_ReleaseStyle((*undo).u.insert_run.style);
        }
        undo_split_para => {
            ME_DestroyString((*undo).u.split_para.eol_str);
        }
        _ => {}
    }

    free(undo as *mut core::ffi::c_void);
}

unsafe extern "C" fn empty_redo_stack(editor: *mut ME_TextEditor) {
    let mut cursor: *mut undo_item = core::ptr::null_mut::<undo_item>();
    let mut cursor2: *mut undo_item = core::ptr::null_mut::<undo_item>();
    cursor = ((*editor).redo_stack.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    cursor2 = ((*cursor).entry.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    while core::ptr::addr_of_mut!((*cursor).entry) != core::ptr::addr_of_mut!((*editor).redo_stack) {
        list_remove(core::ptr::addr_of_mut!((*cursor).entry));
        destroy_undo_item(cursor);
        cursor = cursor2;
        cursor2 = ((*cursor).entry.next as *mut u8)
            .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_EmptyUndoStack(editor: *mut ME_TextEditor) {
    let mut cursor: *mut undo_item;
    let mut cursor2: *mut undo_item;
    if (*editor).nUndoMode == umIgnore {
        return;
    }
    TRACE!("Emptying undo stack\n");
    (*editor).nUndoStackSize = 0;
    cursor = ((*editor).undo_stack.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    cursor2 = ((*cursor).entry.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    while &raw mut (*cursor).entry != &raw mut (*editor).undo_stack {
        list_remove(&raw mut (*cursor).entry);
        destroy_undo_item(cursor);
        cursor = cursor2;
        cursor2 = ((*cursor).entry.next as *mut u8)
            .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    }
    empty_redo_stack(editor);
}

unsafe extern "C" fn add_undo(editor: *mut ME_TextEditor, type_0: undo_type) -> *mut undo_item {
    let mut undo: *mut undo_item = core::ptr::null_mut();
    let mut item: *mut undo_item = core::ptr::null_mut();
    let mut head: *mut list = core::ptr::null_mut();

    if editor_undo_ignored(editor) != 0 {
        return core::ptr::null_mut();
    }
    if (*editor).nUndoLimit == 0 {
        return core::ptr::null_mut();
    }

    undo = malloc(core::mem::size_of::<undo_item>() as size_t) as *mut undo_item;
    if undo.is_null() {
        return core::ptr::null_mut();
    }
    (*undo).type_ = type_0;

    if (*editor).nUndoMode as u32 == umAddToUndo as i32 as u32
        || (*editor).nUndoMode as u32 == umAddBackToUndo as i32 as u32
    {
        head = list_head(core::ptr::addr_of_mut!((*editor).undo_stack));
        if !head.is_null() {
            item = (head as *mut u8).sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
            if (*item).type_ as u32 == undo_potential_end_transaction as i32 as u32 {
                (*item).type_ = undo_end_transaction;
            }
        }

        if (*editor).nUndoMode as u32 == umAddToUndo as i32 as u32 {
            TRACE!("Pushing id=%d to undo stack, deleting redo stack\n", type_0 as u32);
        } else {
            TRACE!("Pushing id=%d to undo stack\n", type_0 as u32);
        }

        list_add_head(
            core::ptr::addr_of_mut!((*editor).undo_stack),
            core::ptr::addr_of_mut!((*undo).entry),
        );

        if type_0 as u32 == undo_end_transaction as i32 as u32
            || type_0 as u32 == undo_potential_end_transaction as i32 as u32
        {
            (*editor).nUndoStackSize += 1;
        }

        if (*editor).nUndoStackSize > (*editor).nUndoLimit {
            let mut cursor2: *mut undo_item = core::ptr::null_mut();
            /* remove oldest undo from stack */
            // LIST_FOR_EACH_ENTRY_SAFE_REV( item, cursor2, &editor->undo_stack, struct undo_item, entry )
            item = ((*editor).undo_stack.prev as *mut u8)
                .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
            cursor2 = ((*item).entry.prev as *mut u8)
                .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
            while core::ptr::addr_of_mut!((*item).entry)
                != core::ptr::addr_of_mut!((*editor).undo_stack)
            {
                let done: BOOL = ((*item).type_ as u32 == undo_end_transaction as i32 as u32) as i32;
                list_remove(core::ptr::addr_of_mut!((*item).entry));
                destroy_undo_item(item);
                if done != 0 {
                    break;
                }
                item = cursor2;
                cursor2 = ((*item).entry.prev as *mut u8)
                    .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
            }
            (*editor).nUndoStackSize -= 1;
        }

        /* any new operation (not redo) clears the redo stack */
        if (*editor).nUndoMode as u32 == umAddToUndo as i32 as u32 {
            empty_redo_stack(editor);
        }
    } else if (*editor).nUndoMode as u32 == umAddToRedo as i32 as u32 {
        TRACE!("Pushing id=%d to redo stack\n", type_0 as u32);
        list_add_head(
            core::ptr::addr_of_mut!((*editor).redo_stack),
            core::ptr::addr_of_mut!((*undo).entry),
        );
    }

    return undo;
}
#[no_mangle]
pub unsafe extern "C" fn add_undo_insert_run(editor: *mut ME_TextEditor, pos: ::core::ffi::c_int, str: *const WCHAR, len: ::core::ffi::c_int, flags: ::core::ffi::c_int, style: *mut ME_Style) -> BOOL {
    let undo: *mut undo_item = add_undo(editor, undo_insert_run);
    if undo.is_null() {
        return (FALSE) as BOOL;
    }
    (*undo).u.insert_run.str_ = malloc(
        ((len + 1) as usize).wrapping_mul(::core::mem::size_of::<WCHAR>())
    ) as *mut WCHAR;
    if (*undo).u.insert_run.str_.is_null() {
        ME_EmptyUndoStack(editor);
        return (FALSE) as BOOL;
    }
    memcpy(
        (*undo).u.insert_run.str_ as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        (len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>()),
    );
    *(*undo).u.insert_run.str_.offset(len as isize) = 0 as WCHAR;
    (*undo).u.insert_run.pos = pos;
    (*undo).u.insert_run.len = len;
    (*undo).u.insert_run.flags = flags as DWORD;
    (*undo).u.insert_run.style = style;
    ME_AddRefStyle(style);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_undo_set_para_fmt(editor: *mut ME_TextEditor, para: *const ME_Paragraph) -> BOOL {
    let undo: *mut undo_item = add_undo(editor, undo_set_para_fmt);
    if undo.is_null() {
        return (FALSE) as BOOL;
    }

    (*undo).u.set_para_fmt.pos = (*para).nCharOfs;
    (*undo).u.set_para_fmt.fmt = (*para).fmt;
    (*undo).u.set_para_fmt.border = (*para).border;

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn add_undo_set_char_fmt(
    editor: *mut ME_TextEditor,
    pos: core::ffi::c_int,
    len: core::ffi::c_int,
    fmt: *const CHARFORMAT2W,
) -> BOOL {
    let undo: *mut undo_item = add_undo(editor, undo_set_char_fmt);
    if undo.is_null() {
        return (FALSE) as BOOL;
    }

    (*undo).u.set_char_fmt.pos = pos;
    (*undo).u.set_char_fmt.len = len;
    (*undo).u.set_char_fmt.fmt = *fmt;

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_undo_join_paras(editor: *mut ME_TextEditor, pos: i32) -> BOOL {
    let undo: *mut undo_item = add_undo(editor, undo_join_paras);
    if undo.is_null() {
        return (FALSE) as BOOL;
    }

    (*undo).u.join_paras.pos = pos;
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_undo_split_para(
    mut editor: *mut ME_TextEditor,
    mut para: *const ME_Paragraph,
    mut eol_str: *mut ME_String,
    mut cell: *const ME_Cell,
) -> BOOL {
    let mut undo: *mut undo_item = add_undo(editor, undo_split_para);
    if undo.is_null() {
        return (FALSE) as BOOL;
    }
    (*undo).u.split_para.pos = (*para).nCharOfs - (*eol_str).nLen;
    (*undo).u.split_para.eol_str = eol_str;
    (*undo).u.split_para.fmt = (*para).fmt;
    (*undo).u.split_para.border = (*para).border;
    (*undo).u.split_para.flags = ((*(*para).prev_para).member.para.nFlags & (!MEPF_CELL as ::core::ffi::c_int) as i32) as DWORD;
    if !cell.is_null() {
        (*undo).u.split_para.cell_border = (*cell).border;
        (*undo).u.split_para.cell_right_boundary = (*cell).nRightBoundary;
    }
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn add_undo_delete_run(editor: *mut ME_TextEditor, pos: i32, len: i32) -> BOOL {
    let undo: *mut undo_item = add_undo(editor, undo_delete_run);
    if undo.is_null() {
        return (FALSE) as BOOL;
    }

    (*undo).u.delete_run.pos = pos;
    (*undo).u.delete_run.len = len;

    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_CommitUndo(editor: *mut ME_TextEditor) {
    let mut item: *mut undo_item = core::ptr::null_mut();
    let mut head: *mut list = core::ptr::null_mut();

    if editor_undo_ignored(editor) != 0 {
        return;
    }

    assert!((*editor).nUndoMode as core::ffi::c_uint == umAddToUndo as core::ffi::c_uint);

    /* no transactions, no need to commit */
    head = list_head(core::ptr::addr_of_mut!((*editor).undo_stack));
    if head.is_null() {
        return;
    }

    /* no need to commit empty transactions */
    item = (head as *mut u8).sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    if (*item).type_ as core::ffi::c_uint == undo_end_transaction as core::ffi::c_uint {
        return;
    }

    if (*item).type_ as core::ffi::c_uint == undo_potential_end_transaction as core::ffi::c_uint {
        (*item).type_ = undo_end_transaction;
        return;
    }

    add_undo(editor, undo_end_transaction);
}
#[no_mangle]
pub unsafe extern "C" fn ME_ContinueCoalescingTransaction(editor: *mut ME_TextEditor) {
    let mut item: *mut undo_item = core::ptr::null_mut::<undo_item>();
    let mut head: *mut list = core::ptr::null_mut::<list>();

    if editor_undo_ignored(editor) != 0 {
        return;
    }

    assert!((*editor).nUndoMode == umAddToUndo);

    head = list_head(core::ptr::addr_of_mut!((*editor).undo_stack));
    if head.is_null() {
        return;
    }

    item = LIST_ENTRY!(head, undo_item, entry) as *mut undo_item;
    if (*item).type_ == undo_potential_end_transaction {
        list_remove(core::ptr::addr_of_mut!((*item).entry));
        (*editor).nUndoStackSize -= 1;
        destroy_undo_item(item);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_CommitCoalescingUndo(editor: *mut ME_TextEditor) {
    let mut item: *mut undo_item = core::ptr::null_mut();
    let mut head: *mut list = core::ptr::null_mut();

    if editor_undo_ignored(editor) != 0 {
        return;
    }

    assert!((*editor).nUndoMode == umAddToUndo);

    head = list_head(core::ptr::addr_of_mut!((*editor).undo_stack));
    if head.is_null() {
        return;
    }

    /* no need to commit empty transactions */
    item = (head as *mut u8).sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    if (*item).type_ == undo_end_transaction
        || (*item).type_ == undo_potential_end_transaction
    {
        return;
    }

    add_undo(editor, undo_potential_end_transaction);
}

unsafe extern "C" fn ME_PlayUndoItem(editor: *mut ME_TextEditor, undo: *mut undo_item) {
    if editor_undo_ignored(editor) != 0 {
        return;
    }
    match (*undo).type_ as u32 {
        6 | 7 => {
            assert!(false);
            let mut tmp: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            cursor_from_char_ofs(editor, (*undo).u.set_para_fmt.pos, core::ptr::addr_of_mut!(tmp));
            add_undo_set_para_fmt(editor, tmp.para);
            (*tmp.para).fmt = (*undo).u.set_para_fmt.fmt;
            (*tmp.para).border = (*undo).u.set_para_fmt.border;
            para_mark_rewrap(editor, tmp.para);
        }
        4 => {
            let mut tmp: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            cursor_from_char_ofs(editor, (*undo).u.set_para_fmt.pos, core::ptr::addr_of_mut!(tmp));
            add_undo_set_para_fmt(editor, tmp.para);
            (*tmp.para).fmt = (*undo).u.set_para_fmt.fmt;
            (*tmp.para).border = (*undo).u.set_para_fmt.border;
            para_mark_rewrap(editor, tmp.para);
        }
        5 => {
            let mut start: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            let mut end: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            cursor_from_char_ofs(editor, (*undo).u.set_char_fmt.pos, core::ptr::addr_of_mut!(start));
            end = start;
            ME_MoveCursorChars(
                editor,
                core::ptr::addr_of_mut!(end),
                (*undo).u.set_char_fmt.len,
                (FALSE) as BOOL,
            );
            ME_SetCharFormat(
                editor,
                core::ptr::addr_of_mut!(start),
                core::ptr::addr_of_mut!(end),
                core::ptr::addr_of_mut!((*undo).u.set_char_fmt.fmt),
            );
        }
        0 => {
            let mut tmp: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            cursor_from_char_ofs(editor, (*undo).u.insert_run.pos, core::ptr::addr_of_mut!(tmp));
            run_insert(
                editor,
                core::ptr::addr_of_mut!(tmp),
                (*undo).u.insert_run.style,
                (*undo).u.insert_run.str_,
                (*undo).u.insert_run.len,
                ((*undo).u.insert_run.flags) as i32,
            );
        }
        1 => {
            let mut tmp: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            cursor_from_char_ofs(editor, (*undo).u.delete_run.pos, core::ptr::addr_of_mut!(tmp));
            ME_InternalDeleteText(
                editor,
                core::ptr::addr_of_mut!(tmp),
                (*undo).u.delete_run.len,
                (TRUE) as BOOL,
            );
        }
        2 => {
            let mut tmp: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            cursor_from_char_ofs(editor, (*undo).u.join_paras.pos, core::ptr::addr_of_mut!(tmp));
            para_join(editor, tmp.para, (TRUE) as BOOL);
        }
        3 => {
            let mut tmp: ME_Cursor = tagME_Cursor {
                para: core::ptr::null_mut::<ME_Paragraph>(),
                run: core::ptr::null_mut::<ME_Run>(),
                nOffset: 0,
            };
            let mut this_para: *mut ME_Paragraph = core::ptr::null_mut::<ME_Paragraph>();
            let mut new_para: *mut ME_Paragraph = core::ptr::null_mut::<ME_Paragraph>();
            let mut bFixRowStart: BOOL = 0;
            let mut paraFlags: i32 = ((*undo).u.split_para.flags
                & (MEPF_ROWSTART | MEPF_CELL | MEPF_ROWEND))
                as i32;

            cursor_from_char_ofs(editor, (*undo).u.split_para.pos, core::ptr::addr_of_mut!(tmp));
            if tmp.nOffset != 0 {
                run_split(editor, core::ptr::addr_of_mut!(tmp));
            }
            this_para = tmp.para;
            bFixRowStart = ((*this_para).nFlags & (MEPF_ROWSTART as i32)) as BOOL;
            if bFixRowStart != 0 {
                (*this_para).nFlags &= (!MEPF_ROWSTART as ::core::ffi::c_int) as i32;
            }
            new_para = para_split(
                editor,
                tmp.run,
                (*tmp.run).style,
                (*(*undo).u.split_para.eol_str).szData,
                (*(*undo).u.split_para.eol_str).nLen,
                paraFlags,
            );
            if bFixRowStart != 0 {
                (*new_para).nFlags |= (MEPF_ROWSTART as i32);
            }
            (*new_para).fmt = (*undo).u.split_para.fmt;
            (*new_para).border = (*undo).u.split_para.border;
            if paraFlags != 0 {
                (*para_cell(new_para)).nRightBoundary = (*undo).u.split_para.cell_right_boundary;
                (*para_cell(new_para)).border = (*undo).u.split_para.cell_border;
            }
        }
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_Undo(editor: *mut ME_TextEditor) -> BOOL {
    let mut nMode: ME_UndoMode = (*editor).nUndoMode;
    let mut head: *mut list;
    let mut undo: *mut undo_item;
    let mut cursor2: *mut undo_item;

    if editor_undo_ignored(editor) != 0 {
        return (FALSE) as BOOL;
    }
    assert!(nMode == umAddToUndo || nMode == umIgnore);

    head = list_head(core::ptr::addr_of_mut!((*editor).undo_stack));
    if head.is_null() {
        return (FALSE) as BOOL;
    }

    /* watch out for uncommitted transactions ! */
    undo = (head as *mut u8).sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    assert!((*undo).type_ == undo_end_transaction
        || (*undo).type_ == undo_potential_end_transaction);

    (*editor).nUndoMode = umAddToRedo;

    list_remove(core::ptr::addr_of_mut!((*undo).entry));
    destroy_undo_item(undo);

    undo = ((*editor).undo_stack.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    cursor2 = ((*undo).entry.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    while core::ptr::addr_of_mut!((*undo).entry) != core::ptr::addr_of_mut!((*editor).undo_stack) {
        if (*undo).type_ == undo_end_transaction {
            break;
        }
        ME_PlayUndoItem(editor, undo);
        list_remove(core::ptr::addr_of_mut!((*undo).entry));
        destroy_undo_item(undo);
        undo = cursor2;
        cursor2 = ((*undo).entry.next as *mut u8)
            .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    }

    table_move_from_row_start(editor);
    add_undo(editor, undo_end_transaction);
    (*editor).nUndoStackSize -= 1;
    (*editor).nUndoMode = nMode;
    ME_UpdateRepaint(editor, (FALSE) as BOOL);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn ME_Redo(editor: *mut ME_TextEditor) -> BOOL {
    let nMode: ME_UndoMode = (*editor).nUndoMode;
    let mut head: *mut list = core::ptr::null_mut::<list>();
    let mut undo: *mut undo_item = core::ptr::null_mut::<undo_item>();
    let mut cursor2: *mut undo_item = core::ptr::null_mut::<undo_item>();

    assert!(nMode == umAddToUndo || nMode == umIgnore);

    if editor_undo_ignored(editor) != 0 {
        return (FALSE) as BOOL;
    }

    head = list_head(core::ptr::addr_of_mut!((*editor).redo_stack));
    if head.is_null() {
        return (FALSE) as BOOL;
    }

    /* watch out for uncommitted transactions ! */
    undo = (head as *mut u8).sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    assert!((*undo).type_ == undo_end_transaction);

    (*editor).nUndoMode = umAddBackToUndo;
    list_remove(core::ptr::addr_of_mut!((*undo).entry));
    destroy_undo_item(undo);

    undo = ((*editor).redo_stack.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    cursor2 = ((*undo).entry.next as *mut u8)
        .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    while core::ptr::addr_of_mut!((*undo).entry) != core::ptr::addr_of_mut!((*editor).redo_stack) {
        if (*undo).type_ == undo_end_transaction {
            break;
        }
        ME_PlayUndoItem(editor, undo);
        list_remove(core::ptr::addr_of_mut!((*undo).entry));
        destroy_undo_item(undo);
        undo = cursor2;
        cursor2 = ((*undo).entry.next as *mut u8)
            .sub(core::mem::offset_of!(undo_item, entry)) as *mut undo_item;
    }

    table_move_from_row_start(editor);
    add_undo(editor, undo_end_transaction);
    (*editor).nUndoMode = nMode;
    ME_UpdateRepaint(editor, (FALSE) as BOOL);
    return (TRUE) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn editor_disable_undo(editor: *mut ME_TextEditor) {
    ME_EmptyUndoStack(editor);
    (*editor).undo_ctl_state = undoDisabled;
}
#[no_mangle]
pub unsafe extern "C" fn editor_enable_undo(editor: *mut ME_TextEditor) {
    if (*editor).undo_ctl_state == undoDisabled {
        (*editor).undo_ctl_state = undoActive;
    }
}
