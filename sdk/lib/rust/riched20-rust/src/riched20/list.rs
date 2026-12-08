use crate::prelude::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn ME_InsertBefore(diWhere: *mut ME_DisplayItem, diWhat: *mut ME_DisplayItem) {
    (*diWhat).next = diWhere;
    (*diWhat).prev = (*diWhere).prev;

    (*(*diWhere).prev).next = diWhat;
    (*(*diWhat).next).prev = diWhat;
}
#[no_mangle]
pub unsafe extern "C" fn ME_Remove(diWhere: *mut ME_DisplayItem) {
    let diNext: *mut ME_DisplayItem = (*diWhere).next;
    let diPrev: *mut ME_DisplayItem = (*diWhere).prev;
    assert!(!diNext.is_null());
    assert!(!diPrev.is_null());
    (*diPrev).next = diNext;
    (*diNext).prev = diPrev;
}

unsafe extern "C" fn ME_DITypesEqual(type_0: ME_DIType, nTypeOrClass: ME_DIType) -> BOOL {
    match nTypeOrClass as u32 {
        9 => {
            return (type_0 as u32 == diRun as u32 || type_0 as u32 == diParagraph as u32) as i32;
        }
        10 => {
            return (type_0 as u32 == diRun as u32 || type_0 as u32 == diStartRow as u32) as i32;
        }
        11 => {
            return (type_0 as u32 == diTextEnd as u32 || type_0 as u32 == diParagraph as u32) as i32;
        }
        7 => {
            return (type_0 as u32 == diStartRow as u32 || type_0 as u32 == diParagraph as u32) as i32;
        }
        8 => {
            return (type_0 as u32 == diStartRow as u32
                || type_0 as u32 == diParagraph as u32
                || type_0 as u32 == diTextEnd as u32) as i32;
        }
        12 => {
            return (type_0 as u32 == diRun as u32
                || type_0 as u32 == diParagraph as u32
                || type_0 as u32 == diTextEnd as u32) as i32;
        }
        _ => {
            return (type_0 as u32 == nTypeOrClass as u32) as i32;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ME_FindItemBack(mut di: *mut ME_DisplayItem, mut nTypeOrClass: ME_DIType) -> *mut ME_DisplayItem {
    if di.is_null() {
        return core::ptr::null_mut();
    }
    di = (*di).prev as *mut ME_DisplayItem;
    while !di.is_null() {
        if ME_DITypesEqual((*di).type_, nTypeOrClass) != 0 {
            return di;
        }
        di = (*di).prev as *mut ME_DisplayItem;
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn ME_FindItemBackOrHere(mut di: *mut ME_DisplayItem, mut nTypeOrClass: ME_DIType) -> *mut ME_DisplayItem {
    while !di.is_null() {
        if ME_DITypesEqual((*di).type_, nTypeOrClass) != 0 {
            return di;
        }
        di = (*di).prev as *mut ME_DisplayItem;
    }
    return core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn ME_FindItemFwd(mut di: *mut ME_DisplayItem, mut nTypeOrClass: ME_DIType) -> *mut ME_DisplayItem {
    if di.is_null() {
        return core::ptr::null_mut();
    }
    di = (*di).next;
    while !di.is_null() {
        if ME_DITypesEqual((*di).type_, nTypeOrClass) != 0 {
            return di;
        }
        di = (*di).next;
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn ME_GetDITypeName(type_0: ME_DIType) -> *const core::ffi::c_char {
    match type_0 as u32 {
        2 => return b"diParagraph\0".as_ptr() as *const core::ffi::c_char,
        4 => return b"diRun\0".as_ptr() as *const core::ffi::c_char,
        3 => return b"diCell\0".as_ptr() as *const core::ffi::c_char,
        1 => return b"diTextStart\0".as_ptr() as *const core::ffi::c_char,
        6 => return b"diTextEnd\0".as_ptr() as *const core::ffi::c_char,
        5 => return b"diStartRow\0".as_ptr() as *const core::ffi::c_char,
        _ => return b"?\0".as_ptr() as *const core::ffi::c_char,
    };
}
#[no_mangle]
pub unsafe extern "C" fn ME_DestroyDisplayItem(item: *mut ME_DisplayItem) {
    if false {
        TRACE!("type=%s\n", ME_GetDITypeName((*item).type_));
    }
    if (*item).type_ as ::core::ffi::c_uint == diRun as ::core::ffi::c_uint {
        if !(*item).member.run.reobj.is_null() {
            list_remove(core::ptr::addr_of_mut!((*(*item).member.run.reobj).entry));
            ME_DeleteReObject((*item).member.run.reobj);
        }
        free((*item).member.run.glyphs as *mut ::core::ffi::c_void);
        free((*item).member.run.clusters as *mut ::core::ffi::c_void);
        ME_ReleaseStyle((*item).member.run.style);
    }
    free(item as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ME_MakeDI(type_0: ME_DIType) -> *mut ME_DisplayItem {
    let mut item: *mut ME_DisplayItem = calloc(1, (core::mem::size_of::<ME_DisplayItem>()) as _) as *mut ME_DisplayItem;

    (*item).type_ = type_0;
    (*item).prev = (*item).next;
    (*item).next = core::ptr::null_mut();
    return item;
}
#[no_mangle]
pub unsafe extern "C" fn ME_DumpDocument(buffer: *mut ME_TextBuffer) {
    /* FIXME this is useless, */
    let mut pItem: *mut ME_DisplayItem = (*buffer).pFirst;

    while !pItem.is_null() {
        match (*pItem).type_ as u32 {
            1 => {
                /* diTextStart */
                TRACE!("Start\n");
            }
            3 => {
                /* diCell */
                TRACE!(
                    "Cell(level=%d%s)\n",
                    (*pItem).member.cell.nNestingLevel,
                    if (*pItem).member.cell.next_cell.is_null() {
                        b", END\0" as *const u8 as *const ::core::ffi::c_char
                    } else if (*pItem).member.cell.prev_cell.is_null() {
                        b", START\0" as *const u8 as *const ::core::ffi::c_char
                    } else {
                        b"\0" as *const u8 as *const ::core::ffi::c_char
                    }
                );
            }
            2 => {
                /* diParagraph */
                TRACE!("Paragraph(ofs=%d)\n", (*pItem).member.para.nCharOfs);
                if (*pItem).member.para.nFlags & (MEPF_ROWSTART as i32) != 0 {
                    TRACE!(" - (Table Row Start)\n");
                }
                if (*pItem).member.para.nFlags & (MEPF_ROWEND as i32) != 0 {
                    TRACE!(" - (Table Row End)\n");
                }
            }
            5 => {
                /* diStartRow */
                TRACE!(" - StartRow\n");
            }
            4 => {
                /* diRun */
                TRACE!(
                    " - Run(%s, %d, flags=%x)\n",
                    debugstr_run(core::ptr::addr_of_mut!((*pItem).member.run)),
                    (*pItem).member.run.nCharOfs,
                    (*pItem).member.run.nFlags
                );
            }
            6 => {
                /* diTextEnd */
                TRACE!("End(ofs=%d)\n", (*pItem).member.para.nCharOfs);
            }
            _ => {}
        }
        pItem = (*pItem).next as *mut ME_DisplayItem;
    }
}
