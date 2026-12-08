use ntdll_sys::nt::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const NSCMD_ALIGN: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"cmd_align\0") };

pub const NSCMD_BEGINLINE: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"cmd_beginLine\0") };

pub const NSCMD_BOLD: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"cmd_bold\0") };

pub const NSCMD_CHARNEXT: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"cmd_charNext\0") };

pub const NSCMD_CHARPREVIOUS: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"cmd_charPrevious\0")
};

pub const NSCMD_COPY: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"cmd_copy\0") };

pub const NSCMD_CUT: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"cmd_cut\0") };

pub const NSCMD_DELETECHARFORWARD: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"cmd_deleteCharForward\0")
};

pub const NSCMD_DELETEWORDFORWARD: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"cmd_deleteWordForward\0")
};

pub const NSCMD_ENDLINE: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"cmd_endLine\0") };

pub const NSCMD_FONTCOLOR: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"cmd_fontColor\0") };

pub const NSCMD_FONTFACE: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"cmd_fontFace\0") };

pub const NSCMD_INDENT: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"cmd_indent\0") };

pub const NSCMD_INSERTHR: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"cmd_insertHR\0") };

pub const NSCMD_ITALIC: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"cmd_italic\0") };

pub const NSCMD_LINENEXT: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"cmd_lineNext\0") };

pub const NSCMD_LINEPREVIOUS: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"cmd_linePrevious\0")
};

pub const NSCMD_MOVEBOTTOM: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"cmd_moveBottom\0") };

pub const NSCMD_MOVEPAGEDOWN: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"cmd_movePageDown\0")
};

pub const NSCMD_MOVEPAGEUP: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"cmd_movePageUp\0") };

pub const NSCMD_MOVETOP: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"cmd_moveTop\0") };

pub const NSCMD_OL: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"cmd_ol\0") };

pub const NSCMD_OUTDENT: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"cmd_outdent\0") };

pub const NSCMD_PASTE: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"cmd_paste\0") };

pub const NSCMD_SELECTBEGINLINE: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<[u8; 20], [::core::ffi::c_char; 20]>(*b"cmd_selectBeginLine\0")
};

pub const NSCMD_SELECTBOTTOM: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"cmd_selectBottom\0")
};

pub const NSCMD_SELECTCHARNEXT: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"cmd_selectCharNext\0")
};

pub const NSCMD_SELECTCHARPREVIOUS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"cmd_selectCharPrevious\0")
};

pub const NSCMD_SELECTENDLINE: [::core::ffi::c_char; 18] = unsafe {
    ::core::mem::transmute::<[u8; 18], [::core::ffi::c_char; 18]>(*b"cmd_selectEndLine\0")
};

pub const NSCMD_SELECTLINENEXT: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"cmd_selectLineNext\0")
};

pub const NSCMD_SELECTLINEPREVIOUS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"cmd_selectLinePrevious\0")
};

pub const NSCMD_SELECTPAGEDOWN: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"cmd_selectPageDown\0")
};

pub const NSCMD_SELECTPAGEUP: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"cmd_selectPageUp\0")
};

pub const NSCMD_SELECTTOP: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"cmd_selectTop\0") };

pub const NSCMD_SELECTWORDNEXT: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"cmd_selectWordNext\0")
};

pub const NSCMD_SELECTWORDPREVIOUS: [::core::ffi::c_char; 23] = unsafe {
    ::core::mem::transmute::<[u8; 23], [::core::ffi::c_char; 23]>(*b"cmd_selectWordPrevious\0")
};

pub const NSCMD_UL: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"cmd_ul\0") };

pub const NSCMD_UNDERLINE: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"cmd_underline\0") };

pub const NSCMD_WORDNEXT: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"cmd_wordNext\0") };

pub const NSCMD_WORDPREVIOUS: [::core::ffi::c_char; 17] = unsafe {
    ::core::mem::transmute::<[u8; 17], [::core::ffi::c_char; 17]>(*b"cmd_wordPrevious\0")
};

pub const NSSTATE_ATTRIBUTE: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"state_attribute\0") };

pub const NSSTATE_ALL: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"state_all\0") };

pub const NSALIGN_CENTER: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"center\0") };

pub const NSALIGN_LEFT: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"left\0") };

pub const NSALIGN_RIGHT: [::core::ffi::c_char; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [::core::ffi::c_char; 6]>(*b"right\0") };

static mut fontW: [WCHAR; 5] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut sizeW: [WCHAR; 5] = [
    's' as i32 as WCHAR,
    'i' as i32 as WCHAR,
    'z' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

#[no_mangle]
pub static mut editmode_cmds: [cmdtable_t; 20] = unsafe {
    [
        cmdtable_t {
            id: IDM_DELETE as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_delete
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_FONTNAME as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_fontname
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_FONTSIZE as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_fontsize
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_FORECOLOR as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_forecolor
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_BOLD as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_bold
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_ITALIC as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_italic
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_JUSTIFYCENTER as DWORD,
            query: Some(
                query_justify as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_justifycenter
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_JUSTIFYRIGHT as DWORD,
            query: Some(
                query_justify as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_justifyright
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_JUSTIFYLEFT as DWORD,
            query: Some(
                query_justify as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_justifyleft
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_FONT as DWORD,
            query: None,
            exec: Some(
                exec_font
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_UNDERLINE as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_underline
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_HORIZONTALLINE as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_horizontalline
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_ORDERLIST as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_orderlist
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_UNORDERLIST as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_unorderlist
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_INDENT as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_indent
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_OUTDENT as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_outdent
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_COMPOSESETTINGS as DWORD,
            query: None,
            exec: Some(
                exec_composesettings
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_HYPERLINK as DWORD,
            query: Some(
                query_edit_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_hyperlink
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_SETDIRTY as DWORD,
            query: None,
            exec: Some(
                exec_setdirty
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: 0 as DWORD,
            query: None,
            exec: None,
        },
    ]
};

pub const NSCMD_INSERTLINKNOUI: &[u8] = b"cmd_insertLinkNoUI\0";

pub const DOM_VK_LEFT: i32 = 0x25;
pub const DOM_VK_UP: i32 = 0x26;
pub const DOM_VK_RIGHT: i32 = 0x27;
pub const DOM_VK_DOWN: i32 = 0x28;
pub const DOM_VK_DELETE: i32 = 0x2E;
pub const DOM_VK_HOME: i32 = 0x24;
pub const DOM_VK_END: i32 = 0x23;
#[no_mangle]
pub unsafe extern "C" fn set_dirty(This: *mut HTMLDocument, dirty: VARIANT_BOOL) {
    let mut nsres: nsresult;

    if (*(*This).doc_obj).usermode != EDITMODE
        || (*(*This).doc_obj).nscontainer.is_null()
        || (*(*(*This).doc_obj).nscontainer).editor.is_null()
    {
        return;
    }

    if dirty != 0 {
        nsres = nsIEditor_IncrementModificationCount((*(*(*This).doc_obj).nscontainer).editor, 1);
        if NS_FAILED(nsres) {
            ERR!(b"IncrementModificationCount failed: %08x\n\0".as_ptr() as *const core::ffi::c_char, nsres);
        }
    } else {
        nsres = nsIEditor_ResetModificationCount((*(*(*This).doc_obj).nscontainer).editor);
        if NS_FAILED(nsres) {
            ERR!(b"ResetModificationCount failed: %08x\n\0".as_ptr() as *const core::ffi::c_char, nsres);
        }
    }
}
unsafe extern "C" fn do_ns_editor_command(This: *mut NSContainer, cmd: *const core::ffi::c_char) {
    let mut nsres: nsresult;
    if (*This).editor_controller.is_null() {
        return;
    }
    nsres = nsIController_DoCommand((*This).editor_controller, cmd);
    if NS_FAILED(nsres) {
        ERR!(
            b"DoCommand(%s) failed: %08x\n\0".as_ptr() as *const core::ffi::c_char,
            debugstr_a(cmd),
            nsres,
        );
    }
}
unsafe extern "C" fn get_ns_command_state(This: *mut NSContainer, cmd: *const core::ffi::c_char, nsparam: *mut nsICommandParams) -> nsresult {
    let mut cmdmgr: *mut nsICommandManager = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = get_nsinterface((*This).webbrowser as *mut nsISupports, &IID_nsICommandManager, core::ptr::addr_of_mut!(cmdmgr) as *mut *mut core::ffi::c_void);
    if NS_FAILED(nsres) {
        ERR!(b"Could not get nsICommandManager: %08x\n\0".as_ptr() as *const core::ffi::c_char, nsres);
        return nsres;
    }

    nsres = nsICommandManager_GetCommandState(cmdmgr, cmd, (*(*(*This).doc).basedoc.window).nswindow, nsparam);
    if NS_FAILED(nsres) {
        ERR!(b"GetCommandState(%s) failed: %08x\n\0".as_ptr() as *const core::ffi::c_char, debugstr_a(cmd), nsres);
    }

    nsICommandManager_Release(cmdmgr);
    return nsres;
}
unsafe extern "C" fn query_ns_edit_status(This: *mut HTMLDocument, nscmd: *const core::ffi::c_char) -> DWORD {
    let mut nsparam: *mut nsICommandParams = core::ptr::null_mut();
    let mut b: cpp_bool = FALSE as cpp_bool;
    if (*(*This).doc_obj).usermode as core::ffi::c_uint != EDITMODE as core::ffi::c_uint
        || ((*(*This).window).readystate as core::ffi::c_uint) < READYSTATE_INTERACTIVE as core::ffi::c_uint
    {
        return OLECMDF_SUPPORTED as DWORD;
    }
    if !(*(*This).doc_obj).nscontainer.is_null() && !nscmd.is_null() {
        nsparam = create_nscommand_params();
        get_ns_command_state((*(*This).doc_obj).nscontainer, nscmd, nsparam);
        nsICommandParams_GetBooleanValue(nsparam, NSSTATE_ALL.as_ptr(), core::ptr::addr_of_mut!(b));
        nsICommandParams_Release(nsparam);
    }
    return (OLECMDF_SUPPORTED as DWORD
        | OLECMDF_ENABLED as DWORD
        | (if b as core::ffi::c_int != 0 {
            OLECMDF_LATCHED as DWORD
        } else {
            0 as DWORD
        }));
}
unsafe extern "C" fn set_ns_align(This: *mut HTMLDocument, align_str: *const core::ffi::c_char) {
    let mut nsparam: *mut nsICommandParams = core::ptr::null_mut::<nsICommandParams>();
    if (*(*This).doc_obj).nscontainer.is_null() {
        return;
    }
    nsparam = create_nscommand_params();
    nsICommandParams_SetCStringValue(nsparam, NSSTATE_ATTRIBUTE.as_ptr(), align_str);
    do_ns_command(This, NSCMD_ALIGN.as_ptr(), nsparam);
    nsICommandParams_Release(nsparam);
}
unsafe extern "C" fn query_align_status(This: *mut HTMLDocument, align: *const WCHAR) -> DWORD {
    let mut ret: DWORD = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
    let mut justify_str: nsAString = core::mem::zeroed();
    let mut b: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    if (*(*This).doc_obj).usermode != EDITMODE
        || (*(*This).window).readystate < READYSTATE_INTERACTIVE
    {
        return OLECMDF_SUPPORTED;
    }

    nsAString_Init(&raw mut justify_str, align as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_QueryCommandState((*(*This).doc_node).nsdoc, &raw mut justify_str, &raw mut b);
    nsAString_Finish(&raw mut justify_str);
    if NS_SUCCEEDED(nsres) && b != 0 {
        ret |= OLECMDF_LATCHED;
    }

    return ret;
}
unsafe extern "C" fn get_ns_selection(This: *mut HTMLDocument) -> *mut nsISelection {
    let mut nsselection: *mut nsISelection = core::ptr::null_mut();
    let mut nsres: nsresult;
    nsres = nsIDOMWindow_GetSelection((*(*This).window).nswindow, &mut nsselection);
    if NS_FAILED(nsres) {
        ERR!("GetSelection failed %08x\n", nsres);
    }
    nsselection
}
unsafe extern "C" fn remove_child_attr(elem: *mut nsIDOMElement, tag: LPCWSTR, attr_str: *mut nsAString) {
    let mut has_children: cpp_bool = 0;
    let mut child_cnt: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut child_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node_list: *mut nsIDOMNodeList = core::ptr::null_mut();
    let mut node_type: UINT16 = 0;

    nsIDOMElement_HasChildNodes(elem, &raw mut has_children);
    if has_children == 0 {
        return;
    }

    nsIDOMElement_GetChildNodes(elem, &raw mut node_list);
    nsIDOMNodeList_GetLength(node_list, &raw mut child_cnt);

    i = 0;
    while i < child_cnt {
        nsIDOMNodeList_Item(node_list, i, &raw mut child_node);

        nsIDOMNode_GetNodeType(child_node, &raw mut node_type);
        if node_type as ::core::ffi::c_int == ELEMENT_NODE {
            let mut child_elem: *mut nsIDOMElement = core::ptr::null_mut();
            let mut tag_str: nsAString = core::mem::zeroed();
            let mut ctag: *const PRUnichar = core::ptr::null();

            nsIDOMNode_QueryInterface(
                child_node,
                &raw const IID_nsIDOMElement,
                &raw mut child_elem as *mut *mut ::core::ffi::c_void,
            );

            nsAString_Init(&raw mut tag_str, core::ptr::null_mut());
            nsIDOMElement_GetTagName(child_elem, &raw mut tag_str);
            nsAString_GetData(&raw mut tag_str, &raw mut ctag);

            if strcmpiW(ctag, tag) == 0 {
                /* FIXME: remove node if there are no more attributes */
                nsIDOMElement_RemoveAttribute(child_elem, attr_str);
            }

            nsAString_Finish(&raw mut tag_str);

            remove_child_attr(child_elem, tag, attr_str);

            nsIDOMElement_Release(child_elem);
        }

        nsIDOMNode_Release(child_node);
        i = i.wrapping_add(1);
    }

    nsIDOMNodeList_Release(node_list);
}
unsafe extern "C" fn get_font_size(This: *mut HTMLDocument, ret: *mut WCHAR) {
    let nsselection: *mut nsISelection = get_ns_selection(This);
    let mut elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut tmp_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut tag_str: nsAString = core::mem::zeroed();
    let mut tag: LPCWSTR = core::ptr::null();
    let mut node_type: UINT16 = 0;
    let mut nsres: nsresult;

    *ret = 0;

    if nsselection.is_null() {
        return;
    }

    nsISelection_GetFocusNode(nsselection, &mut node);
    nsISelection_Release(nsselection);

    while !node.is_null() {
        nsres = nsIDOMNode_GetNodeType(node, &mut node_type);
        if NS_FAILED(nsres) || node_type == DOCUMENT_NODE {
            break;
        }

        if node_type == ELEMENT_NODE {
            nsIDOMNode_QueryInterface(
                node,
                &IID_nsIDOMHTMLElement,
                &mut elem as *mut *mut nsIDOMHTMLElement as *mut *mut core::ffi::c_void,
            );

            nsAString_Init(&mut tag_str, core::ptr::null());
            nsIDOMHTMLElement_GetTagName(elem, &mut tag_str);
            nsAString_GetData(&mut tag_str, &mut tag);

            if strcmpiW(tag, &raw const fontW as LPCWSTR) == 0 {
                let mut val_str: nsAString = core::mem::zeroed();
                let mut val: *const PRUnichar = core::ptr::null();

                get_elem_attr_value(elem, &raw const sizeW as LPCWSTR, &mut val_str, &mut val);
                if *val != 0 {
                    strcpyW(ret, val);
                }

                nsAString_Finish(&mut val_str);
            }

            nsAString_Finish(&mut tag_str);
            nsIDOMHTMLElement_Release(elem);
        }

        if *ret != 0 {
            break;
        }

        tmp_node = node;
        nsIDOMNode_GetParentNode(node, &mut node);
        nsIDOMNode_Release(tmp_node);
    }

    if !node.is_null() {
        nsIDOMNode_Release(node);
    }
}
unsafe extern "C" fn set_font_size(This: *mut HTMLDocument, size: LPCWSTR) {
    let mut nsselection: *mut nsISelection = core::ptr::null_mut();
    let mut collapsed: cpp_bool = 0;
    let mut elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut range: *mut nsIDOMRange = core::ptr::null_mut();
    let mut range_cnt: LONG = 0;
    let mut size_str: nsAString = core::mem::zeroed();
    let mut val_str: nsAString = core::mem::zeroed();

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!(b"NULL nsdoc\n\0".as_ptr() as PCHAR);
        return;
    }

    nsselection = get_ns_selection(This);
    if nsselection.is_null() {
        return;
    }

    nsISelection_GetRangeCount(nsselection, &raw mut range_cnt);
    if range_cnt != 1 {
        WARN!(b"range_cnt %d not supprted\n\0".as_ptr() as PCHAR, range_cnt);
        if range_cnt == 0 {
            nsISelection_Release(nsselection);
            return;
        }
    }

    create_nselem((*This).doc_node, &raw const fontW as *const WCHAR, &raw mut elem);

    nsAString_InitDepend(&raw mut size_str, &raw const sizeW as *const PRUnichar);
    nsAString_InitDepend(&raw mut val_str, size as *const PRUnichar);

    nsIDOMHTMLElement_SetAttribute(elem, &raw mut size_str, &raw mut val_str);
    nsAString_Finish(&raw mut val_str);

    nsISelection_GetRangeAt(nsselection, 0, &raw mut range);
    nsISelection_GetIsCollapsed(nsselection, &raw mut collapsed);
    nsISelection_RemoveAllRanges(nsselection);

    nsIDOMRange_SurroundContents(range, elem as *mut nsIDOMNode);

    if collapsed != 0 {
        nsISelection_Collapse(nsselection, elem as *mut nsIDOMNode, 0);
    } else {
        remove_child_attr(elem as *mut nsIDOMElement, &raw const fontW as LPCWSTR, &raw mut size_str);
        nsISelection_SelectAllChildren(nsselection, elem as *mut nsIDOMNode);
    }

    nsISelection_Release(nsselection);
    nsIDOMRange_Release(range);
    nsIDOMHTMLElement_Release(elem);

    nsAString_Finish(&raw mut size_str);

    set_dirty(This, VARIANT_TRUE);
}
unsafe extern "C" fn handle_arrow_key(This: *mut HTMLDocument, event: *mut nsIDOMKeyEvent, cmds: *const *const core::ffi::c_char) {
    let mut i: core::ffi::c_int = 0;
    let mut b: cpp_bool = 0;

    nsIDOMKeyEvent_GetCtrlKey(event, core::ptr::addr_of_mut!(b));
    if b != 0 {
        i |= 1;
    }

    nsIDOMKeyEvent_GetShiftKey(event, core::ptr::addr_of_mut!(b));
    if b != 0 {
        i |= 2;
    }

    if !(*cmds.offset(i as isize)).is_null() {
        do_ns_editor_command((*(*This).doc_obj).nscontainer, *cmds.offset(i as isize));
    }

    nsIDOMKeyEvent_PreventDefault(event);
}
#[no_mangle]
pub unsafe extern "C" fn handle_edit_event(mut This: *mut HTMLDocument, mut event: *mut nsIDOMEvent) {
    let mut key_event: *mut nsIDOMKeyEvent = ::core::ptr::null_mut::<nsIDOMKeyEvent>();
    let mut code: UINT32 = 0;
    nsIDOMEvent_QueryInterface(
        event,
        &raw const IID_nsIDOMKeyEvent,
        &raw mut key_event as *mut *mut ::core::ffi::c_void,
    );
    nsIDOMKeyEvent_GetKeyCode(key_event, &raw mut code);
    match code {
        DOM_VK_LEFT => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_CHARPREVIOUS,
                NSCMD_WORDPREVIOUS,
                NSCMD_SELECTCHARPREVIOUS,
                NSCMD_SELECTWORDPREVIOUS,
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    402 as ::core::ffi::c_int,
                    b"left\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        DOM_VK_RIGHT => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_CHARNEXT,
                NSCMD_WORDNEXT,
                NSCMD_SELECTCHARNEXT,
                NSCMD_SELECTWORDNEXT,
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    414 as ::core::ffi::c_int,
                    b"right\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        DOM_VK_UP => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_LINEPREVIOUS,
                NSCMD_MOVEPAGEUP,
                NSCMD_SELECTLINEPREVIOUS,
                NSCMD_SELECTPAGEUP,
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    426 as ::core::ffi::c_int,
                    b"up\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        DOM_VK_DOWN => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_LINENEXT,
                NSCMD_MOVEPAGEDOWN,
                NSCMD_SELECTLINENEXT,
                NSCMD_SELECTPAGEDOWN,
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    438 as ::core::ffi::c_int,
                    b"down\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        DOM_VK_DELETE => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_DELETECHARFORWARD,
                NSCMD_DELETEWORDFORWARD,
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    449 as ::core::ffi::c_int,
                    b"delete\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        DOM_VK_HOME => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_BEGINLINE,
                NSCMD_MOVETOP,
                NSCMD_SELECTBEGINLINE,
                NSCMD_SELECTTOP,
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    461 as ::core::ffi::c_int,
                    b"home\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        DOM_VK_END => {
            static mut cmds: [*const ::core::ffi::c_char; 4] = [
                NSCMD_ENDLINE,
                NSCMD_MOVEBOTTOM,
                NSCMD_SELECTENDLINE,
                NSCMD_SELECTBOTTOM,
            ];
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"handle_edit_event\0" as *const u8 as *const ::core::ffi::c_char,
                    473 as ::core::ffi::c_int,
                    b"end\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            handle_arrow_key(This, key_event, &raw const cmds as *const *const ::core::ffi::c_char);
        }
        _ => {}
    }
    nsIDOMKeyEvent_Release(key_event);
}
#[no_mangle]
pub unsafe extern "C" fn handle_edit_load(This: *mut HTMLDocument) {
    get_editor_controller((*(*This).doc_obj).nscontainer);
}
unsafe extern "C" fn set_ns_fontname(This: *mut HTMLDocument, fontname: *const ::core::ffi::c_char) {
    let nsparam: *mut nsICommandParams = create_nscommand_params();

    nsICommandParams_SetCStringValue(nsparam, NSSTATE_ATTRIBUTE, fontname);
    do_ns_command(This, NSCMD_FONTFACE, nsparam);
    nsICommandParams_Release(nsparam);
}
unsafe extern "C" fn exec_delete(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !(*(*This).doc_obj).nscontainer.is_null() {
        do_ns_editor_command((*(*This).doc_obj).nscontainer, NSCMD_DELETECHARFORWARD.as_ptr());
    }
    update_doc(This, UPDATE_UI as DWORD);
    return S_OK;
}
unsafe extern "C" fn exec_fontname(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if (*(*This).doc_obj).nscontainer.is_null() {
        update_doc(This, UPDATE_UI);
        return E_FAIL;
    }

    if !in_0.is_null() {
        let mut stra: *mut core::ffi::c_char = core::ptr::null_mut();

        if V_VT(in_0) != VT_BSTR {
            return E_INVALIDARG;
        }

        stra = heap_strdupWtoA(V_BSTR(in_0));
        set_ns_fontname(This, stra);
        heap_free(stra as *mut core::ffi::c_void);

        update_doc(This, UPDATE_UI);
    }

    if !out.is_null() {
        let mut nsparam: *mut nsICommandParams = core::ptr::null_mut();
        let mut strw: LPWSTR = core::ptr::null_mut();
        let mut stra: *mut core::ffi::c_char = core::ptr::null_mut();
        let mut len: DWORD = 0;
        let mut nsres: nsresult = 0;

        (*out).n1.n2.vt = VT_BSTR as VARTYPE;
        (*out).n1.n2.n3.bstrVal = core::ptr::null_mut();

        nsparam = create_nscommand_params();

        nsres = get_ns_command_state((*(*This).doc_obj).nscontainer, NSCMD_FONTFACE, nsparam);
        if NS_FAILED(nsres) {
            return S_OK;
        }

        nsICommandParams_GetCStringValue(nsparam, NSSTATE_ATTRIBUTE, core::ptr::addr_of_mut!(stra));
        nsICommandParams_Release(nsparam);

        len = MultiByteToWideChar(
            CP_ACP,
            0,
            stra,
            -1,
            core::ptr::null_mut(),
            0,
        );
        strw = heap_alloc((len as usize) * core::mem::size_of::<WCHAR>()) as LPWSTR;
        MultiByteToWideChar(
            CP_ACP,
            0,
            stra,
            -1,
            strw,
            len as core::ffi::c_int,
        );
        nsfree(stra as *mut core::ffi::c_void);

        (*out).n1.n2.n3.bstrVal = SysAllocString(strw as *const OLECHAR);
        heap_free(strw as *mut core::ffi::c_void);
    }

    S_OK
}
unsafe extern "C" fn exec_forecolor(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    if !in_0.is_null() {
        if V_VT(in_0) == VT_I4 {
            let nsparam: *mut nsICommandParams = create_nscommand_params();
            let mut color_str: [core::ffi::c_char; 10] = [0; 10];

            sprintf(
                color_str.as_mut_ptr(),
                b"#%02x%02x%02x\0".as_ptr() as *const core::ffi::c_char,
                (V_I4(in_0) & 0xff) as core::ffi::c_int,
                ((V_I4(in_0) >> 8) & 0xff) as core::ffi::c_int,
                ((V_I4(in_0) >> 16) & 0xff) as core::ffi::c_int,
            );

            nsICommandParams_SetCStringValue(nsparam, NSSTATE_ATTRIBUTE, color_str.as_mut_ptr());
            do_ns_command(This, NSCMD_FONTCOLOR, nsparam);

            nsICommandParams_Release(nsparam);
        } else {
        }

        update_doc(This, UPDATE_UI);
    }

    if !out.is_null() {
        return E_NOTIMPL;
    }

    return S_OK;
}
unsafe extern "C" fn exec_fontsize(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !out.is_null() {
        let mut val: [WCHAR; 10] = [0; 10];

        get_font_size(This, val.as_mut_ptr());
        *V_VT(out) = VT_I4;
        *V_I4(out) = strtolW(val.as_ptr(), core::ptr::null_mut(), 10);
    }

    if !in_0.is_null() {
        match *V_VT(in_0) {
            VT_I4 => {
                let mut size: [WCHAR; 10] = [0; 10];
                static format: [u16; 3] = [0x0025u16, 0x0064, 0x0000];
                wsprintfW(size.as_mut_ptr(), format.as_ptr(), *V_I4(in_0));
                set_font_size(This, size.as_ptr());
            }
            VT_BSTR => {
                set_font_size(This, V_BSTR(in_0));
            }
            _ => {
                FIXME!("unsupported fontsize %s\n", debugstr_variant(in_0));
            }
        }

        update_doc(This, UPDATE_UI);
    }

    return S_OK;
}

unsafe extern "C" fn exec_font(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    r#in: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%p %p)\n", This, in, out);
    E_NOTIMPL
}
unsafe extern "C" fn exec_bold(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !in_.is_null() || !out.is_null() {
        // FIXME: unsupported args
    }
    if !(*(*This).doc_obj).nscontainer.is_null() {
        do_ns_command(This, NSCMD_BOLD.as_ptr(), core::ptr::null_mut());
    }
    update_doc(This, UPDATE_UI as DWORD);
    return S_OK;
}
unsafe extern "C" fn exec_italic(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !in_.is_null() || !out.is_null() {
    }
    if !(*(*This).doc_obj).nscontainer.is_null() {
        do_ns_command(This, NSCMD_ITALIC, core::ptr::null_mut());
    }
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn query_justify(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    static mut justifycenterW: [PRUnichar; 14] = [
        'j' as u16, 'u' as u16, 's' as u16, 't' as u16, 'i' as u16, 'f' as u16, 'y' as u16,
        'c' as u16, 'e' as u16, 'n' as u16, 't' as u16, 'e' as u16, 'r' as u16,
        0,
    ];
    static mut justifyrightW: [PRUnichar; 13] = [
        'j' as u16, 'u' as u16, 's' as u16, 't' as u16, 'i' as u16, 'f' as u16, 'y' as u16,
        'r' as u16, 'i' as u16, 'g' as u16, 'h' as u16, 't' as u16,
        0,
    ];

    match (*cmd).cmdID {
        IDM_JUSTIFYCENTER => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"query_justify\0" as *const u8 as *const ::core::ffi::c_char,
                    671 as ::core::ffi::c_int,
                    b"(%p) IDM_JUSTIFYCENTER\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    This,
                );
            }
            (*cmd).cmdf = query_align_status(This, &raw const justifycenterW as *const WCHAR);
        }
        IDM_JUSTIFYLEFT => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"query_justify\0" as *const u8 as *const ::core::ffi::c_char,
                    675 as ::core::ffi::c_int,
                    b"(%p) IDM_JUSTIFYLEFT\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    This,
                );
            }
            if (*(*This).doc_obj).usermode as ::core::ffi::c_uint
                != EDITMODE as ::core::ffi::c_uint
                || ((*(*This).window).readystate as ::core::ffi::c_uint)
                    < READYSTATE_INTERACTIVE as ::core::ffi::c_uint
            {
                (*cmd).cmdf = OLECMDF_SUPPORTED as DWORD;
            } else {
                (*cmd).cmdf = (OLECMDF_SUPPORTED as ::core::ffi::c_int
                    | OLECMDF_ENABLED as ::core::ffi::c_int) as DWORD;
            }
        }
        IDM_JUSTIFYRIGHT => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
                != 0
            {
                let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl_1,
                    __dbch_1,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"query_justify\0" as *const u8 as *const ::core::ffi::c_char,
                    683 as ::core::ffi::c_int,
                    b"(%p) IDM_JUSTIFYRIGHT\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    This,
                );
            }
            (*cmd).cmdf = query_align_status(This, &raw const justifyrightW as *const WCHAR);
        }
        _ => {}
    }

    return S_OK;
}
unsafe extern "C" fn exec_justifycenter(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/editor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"exec_justifycenter\0" as *const u8 as *const ::core::ffi::c_char,
            693 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if !in_0.is_null() || !out.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/editor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"exec_justifycenter\0" as *const u8 as *const ::core::ffi::c_char,
                696 as ::core::ffi::c_int,
                b"unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    set_ns_align(This, NSALIGN_CENTER);
    update_doc(This, UPDATE_UI as DWORD);
    return S_OK;
}
unsafe extern "C" fn exec_justifyleft(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !in_.is_null() || !out.is_null() {
    }
    set_ns_align(This, NSALIGN_LEFT);
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn exec_justifyright(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/editor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"exec_justifyright\0" as *const u8 as *const ::core::ffi::c_char,
            717 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if !in_0.is_null() || !out.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/editor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"exec_justifyright\0" as *const u8 as *const ::core::ffi::c_char,
                720 as ::core::ffi::c_int,
                b"unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    set_ns_align(This, NSALIGN_RIGHT);
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn exec_underline(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !in_.is_null() || !out.is_null() {
        FIXME!(b"unsupported args\n\0".as_ptr() as *const core::ffi::c_char);
    }

    do_ns_command(This, NSCMD_UNDERLINE, core::ptr::null_mut());
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn exec_horizontalline(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    if !in_0.is_null() || !out.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/editor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"exec_horizontalline\0" as *const u8 as *const ::core::ffi::c_char,
                744 as ::core::ffi::c_int,
                b"unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    do_ns_command(
        This,
        NSCMD_INSERTHR.as_ptr(),
        core::ptr::null_mut::<nsICommandParams>(),
    );
    update_doc(This, UPDATE_UI as DWORD);
    return S_OK;
}
unsafe extern "C" fn exec_orderlist(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/editor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"exec_orderlist\0" as *const u8 as *const ::core::ffi::c_char,
            753 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if !in_0.is_null() || !out.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/editor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"exec_orderlist\0" as *const u8 as *const ::core::ffi::c_char,
                756 as ::core::ffi::c_int,
                b"unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    do_ns_command(
        This,
        NSCMD_OL,
        ::core::ptr::null_mut::<nsICommandParams>(),
    );
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn exec_unorderlist(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/editor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"exec_unorderlist\0" as *const u8 as *const ::core::ffi::c_char,
            765 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if !in_0.is_null() || !out.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/editor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"exec_unorderlist\0" as *const u8 as *const ::core::ffi::c_char,
                768 as ::core::ffi::c_int,
                b"unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    do_ns_command(
        This,
        NSCMD_UL,
        core::ptr::null_mut(),
    );
    update_doc(This, UPDATE_UI as DWORD);
    return S_OK;
}
unsafe extern "C" fn exec_indent(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if !in_.is_null() || !out.is_null() {
    }

    do_ns_command(This, NSCMD_INDENT, core::ptr::null_mut());
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn exec_outdent(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/editor.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"exec_outdent\0" as *const u8 as *const ::core::ffi::c_char,
            789 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    if !in_.is_null() || !out.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/editor.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"exec_outdent\0" as *const u8 as *const ::core::ffi::c_char,
                792 as ::core::ffi::c_int,
                b"unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    do_ns_command(
        This,
        NSCMD_OUTDENT,
        core::ptr::null_mut::<nsICommandParams>(),
    );
    update_doc(This, UPDATE_UI);
    return S_OK;
}
unsafe extern "C" fn exec_composesettings(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    let mut ptr: *mut WCHAR;

    if !out.is_null() || in_0.is_null() || (*in_0).n1.n2.vt != VT_BSTR as VARTYPE {
        WARN!(b"invalid arg %s\n\0".as_ptr() as PCHAR, debugstr_variant(in_0));
        return E_INVALIDARG;
    }

    TRACE!(b"(%p)->(%x %s)\n\0".as_ptr() as PCHAR, This, cmdexecopt, debugstr_w((*in_0).n1.n2.n3.bstrVal as *const WCHAR));

    update_doc(This, UPDATE_UI as DWORD);

    ptr = (*in_0).n1.n2.n3.bstrVal as *mut WCHAR;
    if *ptr == '1' as u16 {
        exec_bold(This, cmdexecopt, core::ptr::null_mut(), core::ptr::null_mut());
    }
    ptr = strchrW(ptr, ',' as u16);
    if ptr.is_null() {
        return S_OK;
    }

    ptr = ptr.add(1);
    if *ptr == '1' as u16 {
        exec_italic(This, cmdexecopt, core::ptr::null_mut(), core::ptr::null_mut());
    }
    ptr = strchrW(ptr, ',' as u16);
    if ptr.is_null() {
        return S_OK;
    }

    ptr = ptr.add(1);
    if *ptr == '1' as u16 {
        exec_underline(This, cmdexecopt, core::ptr::null_mut(), core::ptr::null_mut());
    }
    ptr = strchrW(ptr, ',' as u16);
    if ptr.is_null() {
        return S_OK;
    }

    ptr = ptr.add(1);
    if isdigitW(*ptr) != 0 {
        let mut v: VARIANT = core::mem::zeroed();

        v.n1.n2.vt = VT_I4 as VARTYPE;
        v.n1.n2.n3.lVal = (*ptr as LONG) - ('0' as LONG);

        exec_fontsize(This, cmdexecopt, &raw mut v, core::ptr::null_mut());
    }
    ptr = strchrW(ptr, ',' as u16);
    if ptr.is_null() {
        return S_OK;
    }

    ptr = ptr.add(1);
    if *ptr != ',' as u16 {
        FIXME!(b"set font color\n\0".as_ptr() as PCHAR);
    }
    ptr = strchrW(ptr, ',' as u16);
    if ptr.is_null() {
        return S_OK;
    }

    ptr = ptr.add(1);
    if *ptr != ',' as u16 {
        FIXME!(b"set background color\n\0".as_ptr() as PCHAR);
    }
    ptr = strchrW(ptr, ',' as u16);
    if ptr.is_null() {
        return S_OK;
    }

    ptr = ptr.add(1);
    if *ptr != 0 {
        let mut v_0: VARIANT = core::mem::zeroed();

        v_0.n1.n2.vt = VT_BSTR as VARTYPE;
        v_0.n1.n2.n3.bstrVal = SysAllocString(ptr);

        exec_fontname(This, cmdexecopt, &raw mut v_0, core::ptr::null_mut());

        SysFreeString(v_0.n1.n2.n3.bstrVal);
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn editor_exec_copy(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    update_doc(This, UPDATE_UI);

    if (*(*This).doc_obj).nscontainer.is_null() {
        return E_FAIL;
    }

    do_ns_editor_command((*(*This).doc_obj).nscontainer, NSCMD_COPY);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn editor_exec_cut(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    update_doc(This, UPDATE_UI);

    if (*(*This).doc_obj).nscontainer.is_null() {
        return E_FAIL;
    }

    do_ns_editor_command((*(*This).doc_obj).nscontainer, NSCMD_CUT);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn editor_exec_paste(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    update_doc(This, UPDATE_UI);
    if (*(*This).doc_obj).nscontainer.is_null() {
        return E_FAIL;
    }
    do_ns_editor_command((*(*This).doc_obj).nscontainer, NSCMD_PASTE);
    return S_OK;
}
unsafe extern "C" fn exec_setdirty(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/editor.c\0".as_ptr() as *const ::core::ffi::c_char,
            b"exec_setdirty\0".as_ptr() as *const ::core::ffi::c_char,
            905 as ::core::ffi::c_int,
            b"(%p)->(%08x %p %p)\n\0".as_ptr() as *const ::core::ffi::c_char,
            This,
            cmdexecopt,
            in_0,
            out,
        );
    }

    if in_0.is_null() {
        return S_OK;
    }

    if V_VT(in_0) == VT_BOOL {
        set_dirty(This, V_BOOL(in_0));
    } else if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/win32/mshtml/editor.c\0".as_ptr() as *const ::core::ffi::c_char,
            b"exec_setdirty\0".as_ptr() as *const ::core::ffi::c_char,
            913 as ::core::ffi::c_int,
            b"unsupported arg %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            debugstr_variant(in_0),
        );
    }

    return S_OK;
}
unsafe extern "C" fn query_edit_status(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    match (*cmd).cmdID {
        IDM_DELETE => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    922 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_DELETE\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_FONTNAME => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    926 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_FONTNAME\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_FONTSIZE => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    930 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_FONTSIZE\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_BOLD => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    934 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_BOLD\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, NSCMD_BOLD);
        }
        IDM_FORECOLOR => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    938 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_FORECOLOR\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_ITALIC => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    942 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_ITALIC\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, NSCMD_ITALIC);
        }
        IDM_UNDERLINE => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    946 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_UNDERLINE\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, NSCMD_UNDERLINE);
        }
        IDM_HORIZONTALLINE => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    950 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_HORIZONTALLINE\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_ORDERLIST => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    954 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_ORDERLIST\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, NSCMD_OL);
        }
        IDM_UNORDERLIST => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    958 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_HORIZONTALLINE\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, NSCMD_UL);
        }
        IDM_INDENT => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    962 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_INDENT\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_OUTDENT => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    966 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_OUTDENT\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        IDM_HYPERLINK => {
            if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int != 0 {
                ros_dbg_log(
                    __WINE_DBCL_TRACE,
                    __wine_dbch___default,
                    b"dll/win32/mshtml/editor.c\0".as_ptr() as *const core::ffi::c_char,
                    b"query_edit_status\0".as_ptr() as *const core::ffi::c_char,
                    970 as core::ffi::c_int,
                    b"CGID_MSHTML: IDM_HYPERLINK\n\0".as_ptr() as *const core::ffi::c_char,
                );
            }
            (*cmd).cmdf = query_ns_edit_status(This, core::ptr::null::<core::ffi::c_char>());
        }
        _ => {}
    }
    return S_OK;
}

unsafe extern "system" fn hyperlink_dlgproc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> INT_PTR {
    static wszOther: [WCHAR; 8] = [0x0028u16, 0x006F, 0x0074, 0x0068, 0x0065, 0x0072, 0x0029, 0x0000];
    static wszFile: [WCHAR; 6] = [0x0066u16, 0x0069, 0x006C, 0x0065, 0x003A, 0x0000];
    static wszFtp: [WCHAR; 5] = [0x0066u16, 0x0074, 0x0070, 0x003A, 0x0000];
    static wszHttp: [WCHAR; 6] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x003A, 0x0000];
    static wszHttps: [WCHAR; 7] = [0x0068u16, 0x0074, 0x0074, 0x0070, 0x0073, 0x003A, 0x0000];
    static wszMailto: [WCHAR; 8] = [0x006Du16, 0x0061, 0x0069, 0x006C, 0x0074, 0x006F, 0x003A, 0x0000];
    static wszNews: [WCHAR; 6] = [0x006Eu16, 0x0065, 0x0077, 0x0073, 0x003A, 0x0000];

    match msg {
        WM_INITDIALOG => {
            let mut def_idx: INT = 0;
            let hwndCB: HWND = GetDlgItem(hwnd, IDC_TYPE as INT);
            let hwndURL: HWND = GetDlgItem(hwnd, IDC_URL as INT);
            let mut len: INT = 0;

            SetWindowLongPtrW(hwnd, DWLP_USER as INT, lparam);

            SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszOther as *const WCHAR as LPARAM,
            );
            SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszFile as *const WCHAR as LPARAM,
            );
            SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszFtp as *const WCHAR as LPARAM,
            );
            def_idx = SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszHttp as *const WCHAR as LPARAM,
            ) as INT;
            SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszHttps as *const WCHAR as LPARAM,
            );
            SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszMailto as *const WCHAR as LPARAM,
            );
            SendMessageW(
                hwndCB,
                CB_INSERTSTRING as UINT,
                (-(1 as INT)) as WPARAM,
                &raw const wszNews as *const WCHAR as LPARAM,
            );
            SendMessageW(
                hwndCB,
                CB_SETCURSEL as UINT,
                def_idx as WPARAM,
                0 as LPARAM,
            );

            /* force the updating of the URL edit box */
            SendMessageW(
                hwnd,
                WM_COMMAND as UINT,
                MAKEWPARAM(IDC_TYPE, CBN_SELCHANGE) as WPARAM,
                hwndCB as LPARAM,
            );

            SetFocus(hwndURL);
            len = SendMessageW(
                hwndURL,
                WM_GETTEXTLENGTH as UINT,
                0 as WPARAM,
                0 as LPARAM,
            ) as INT;
            SendMessageW(
                hwndURL,
                EM_SETSEL as UINT,
                0 as WPARAM,
                len as LPARAM,
            );

            return FALSE as INT_PTR;
        }
        WM_COMMAND => {
            if wparam == MAKEWPARAM(IDCANCEL, BN_CLICKED) as WPARAM {
                EndDialog(hwnd, wparam as INT_PTR);
                return TRUE as INT_PTR;
            }
            if wparam == MAKEWPARAM(IDOK, BN_CLICKED) as WPARAM {
                let url: *mut BSTR =
                    GetWindowLongPtrW(hwnd, DWLP_USER as INT) as *mut BSTR;
                let hwndURL: HWND = GetDlgItem(hwnd, IDC_URL as INT);
                let len: INT = GetWindowTextLengthW(hwndURL) as INT;
                *url = SysAllocStringLen(
                    core::ptr::null(),
                    (len + 1 as INT) as UINT,
                );
                GetWindowTextW(
                    hwndURL,
                    *url,
                    len + 1 as INT,
                );
                EndDialog(hwnd, wparam as INT_PTR);
                return TRUE as INT_PTR;
            }
            if wparam == MAKEWPARAM(IDC_TYPE, CBN_SELCHANGE) as WPARAM {
                let hwndURL: HWND = GetDlgItem(hwnd, IDC_URL as INT);
                let mut item: INT = 0;
                let mut len: INT = 0;
                let mut type_: LPWSTR = core::ptr::null_mut();
                let mut url: LPWSTR = core::ptr::null_mut();
                let mut p: LPWSTR = core::ptr::null_mut();
                static wszSlashSlash: [WCHAR; 2] = [0x002Fu16, 0x002F];

                /* get string of currently selected hyperlink type */
                item = SendMessageW(
                    lparam as HWND,
                    CB_GETCURSEL as UINT,
                    0 as WPARAM,
                    0 as LPARAM,
                ) as INT;
                len = SendMessageW(
                    lparam as HWND,
                    CB_GETLBTEXTLEN as UINT,
                    item as WPARAM,
                    0 as LPARAM,
                ) as INT;
                type_ = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    ((len + 1 as INT) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                ) as LPWSTR;
                SendMessageW(
                    lparam as HWND,
                    CB_GETLBTEXT as UINT,
                    item as WPARAM,
                    type_ as LPARAM,
                );

                if strcmpW(type_, &raw const wszOther as *const WCHAR) == 0 {
                    *type_ = 0;
                }

                /* get current URL */
                len = GetWindowTextLengthW(hwndURL) as INT;
                url = HeapAlloc(
                    GetProcessHeap(),
                    0 as DWORD,
                    ((len as SIZE_T)
                        .wrapping_add(strlenW(type_) as SIZE_T)
                        .wrapping_add(3 as SIZE_T))
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                ) as LPWSTR;
                GetWindowTextW(hwndURL, url, len + 1 as INT);

                /* strip off old protocol */
                p = strchrW(url, ':' as WCHAR);
                if !p.is_null()
                    && *p.offset(1 as isize) == '/' as WCHAR
                    && *p.offset(2 as isize) == '/' as WCHAR
                {
                    p = p.offset(3 as isize);
                }
                if p.is_null() {
                    p = url;
                }
                memmove(
                    url.offset(if *type_ != 0 {
                        strlenW(type_) as isize + 2 as isize
                    } else {
                        0 as isize
                    }) as *mut core::ffi::c_void,
                    p as *const core::ffi::c_void,
                    (((len + 1 as INT) as isize - p.offset_from(url)) as SIZE_T)
                        .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                );

                /* add new protocol */
                if *type_ != 0 {
                    memcpy(
                        url as *mut core::ffi::c_void,
                        type_ as *const core::ffi::c_void,
                        ((strlenW(type_) + 1 as INT) as SIZE_T)
                            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
                    );
                    if strcmpW(type_, &raw const wszMailto as *const WCHAR) != 0
                        && strcmpW(type_, &raw const wszNews as *const WCHAR) != 0
                    {
                        memcpy(
                            url.offset(strlenW(type_) as isize) as *mut core::ffi::c_void,
                            &raw const wszSlashSlash as *const WCHAR as *const core::ffi::c_void,
                            core::mem::size_of::<[WCHAR; 2]>() as SIZE_T,
                        );
                    }
                }

                SetWindowTextW(hwndURL, url as LPCWSTR);

                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    url as PVOID,
                );
                HeapFree(
                    GetProcessHeap(),
                    0 as DWORD,
                    type_ as PVOID,
                );
                return TRUE as INT_PTR;
            }
            return FALSE as INT_PTR;
        }
        WM_CLOSE => {
            EndDialog(hwnd, IDCANCEL as INT_PTR);
            return TRUE as INT_PTR;
        }
        _ => return FALSE as INT_PTR,
    }
}
unsafe extern "C" fn exec_hyperlink(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    let mut href_str: nsAString = core::mem::zeroed();
    let mut ns_url: nsAString = core::mem::zeroed();
    let mut html_editor: *mut nsIHTMLEditor = core::ptr::null_mut();
    let mut anchor_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut insert_link_at_caret: cpp_bool = 0;
    let mut nsselection: *mut nsISelection = core::ptr::null_mut();
    let mut url: BSTR = core::ptr::null_mut();
    let mut ret: INT;
    let mut hres: HRESULT = E_FAIL;

    static mut aW: [u16; 2] = [0x0061u16, 0x0000];
    static mut hrefW: [u16; 5] = [0x0068u16, 0x0072, 0x0065, 0x0066, 0x0000];

    if cmdexecopt == OLECMDEXECOPT_DONTPROMPTUSER {
        if in_0.is_null() || V_VT(in_0) != VT_BSTR {
            WARN!(b"invalid arg\n\0".as_ptr() as PCHAR);
            return E_INVALIDARG;
        }
        url = V_BSTR(in_0);
    } else {
        ret = DialogBoxParamW(
            hInst,
            MAKEINTRESOURCEW(IDD_HYPERLINK),
            core::ptr::null_mut(),
            Some(hyperlink_dlgproc),
            core::ptr::addr_of_mut!(url) as LPARAM,
        ) as INT;
        if ret != IDOK {
            return OLECMDERR_E_CANCELED;
        }
    }

    if (*(*This).doc_node).nsdoc.is_null() {
        WARN!(b"NULL nsdoc\n\0".as_ptr() as PCHAR);
        return E_UNEXPECTED;
    }

    nsselection = get_ns_selection(This);
    if nsselection.is_null() {
        return E_FAIL;
    }

    /* create an element for the link */
    create_nselem((*This).doc_node, core::ptr::addr_of_mut!(aW) as *const WCHAR, core::ptr::addr_of_mut!(anchor_elem));

    nsAString_InitDepend(core::ptr::addr_of_mut!(href_str), core::ptr::addr_of_mut!(hrefW) as *const PRUnichar);
    nsAString_InitDepend(core::ptr::addr_of_mut!(ns_url), url as *const PRUnichar);
    nsIDOMHTMLElement_SetAttribute(anchor_elem, core::ptr::addr_of_mut!(href_str), core::ptr::addr_of_mut!(ns_url));
    nsAString_Finish(core::ptr::addr_of_mut!(href_str));

    nsISelection_GetIsCollapsed(nsselection, core::ptr::addr_of_mut!(insert_link_at_caret));

    /* create an element with text of URL */
    if insert_link_at_caret != 0 {
        let mut unused_node: *mut nsIDOMNode = core::ptr::null_mut();
        let mut text_node: *mut nsIDOMText = core::ptr::null_mut();

        nsIDOMHTMLDocument_CreateTextNode((*(*This).doc_node).nsdoc, core::ptr::addr_of_mut!(ns_url), core::ptr::addr_of_mut!(text_node));

        /* wrap the <a> tags around the text element */
        nsIDOMHTMLElement_AppendChild(anchor_elem, text_node as *mut nsIDOMNode, core::ptr::addr_of_mut!(unused_node));
        nsIDOMText_Release(text_node);
        nsIDOMNode_Release(unused_node);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(ns_url));

    nsIEditor_QueryInterface(
        (*(*(*This).doc_obj).nscontainer).editor,
        core::ptr::addr_of!(IID_nsIHTMLEditor),
        core::ptr::addr_of_mut!(html_editor) as *mut *mut core::ffi::c_void,
    );
    if !html_editor.is_null() {
        let mut nsres: nsresult;

        if insert_link_at_caret != 0 {
            /* add them to the document at the caret position */
            nsres = nsIHTMLEditor_InsertElementAtSelection(html_editor, anchor_elem as *mut nsIDOMElement, FALSE);
            nsISelection_SelectAllChildren(nsselection, anchor_elem as *mut nsIDOMNode);
        } else {
            /* add them around the selection using the magic provided to us by nsIHTMLEditor */
            nsres = nsIHTMLEditor_InsertLinkAroundSelection(html_editor, anchor_elem as *mut nsIDOMElement);
        }

        nsIHTMLEditor_Release(html_editor);
        hres = if NS_SUCCEEDED(nsres) { S_OK } else { E_FAIL };
    }

    nsISelection_Release(nsselection);
    nsIDOMHTMLElement_Release(anchor_elem);

    if cmdexecopt != OLECMDEXECOPT_DONTPROMPTUSER {
        SysFreeString(url);
    }

    return hres;
}
#[no_mangle]
pub unsafe extern "C" fn init_editor(This: *mut HTMLDocument) {
    update_doc(This, UPDATE_UI as DWORD);

    set_ns_fontname(This, b"Times New Roman\0".as_ptr() as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn editor_is_dirty(This: *mut HTMLDocument) -> HRESULT {
    let mut modified: cpp_bool = 0;

    if (*(*This).doc_obj).nscontainer.is_null() || (*(*(*This).doc_obj).nscontainer).editor.is_null() {
        return S_FALSE;
    }

    nsIEditor_GetDocumentModified((*(*(*This).doc_obj).nscontainer).editor, &mut modified);

    if modified != 0 { S_OK } else { S_FALSE }
}
#[no_mangle]
pub unsafe extern "C" fn setup_edit_mode(doc: *mut HTMLDocumentObj) -> HRESULT {
    let mut mon: *mut IMoniker = core::ptr::null_mut::<IMoniker>();
    let mut hres: HRESULT;
    if (*doc).usermode == EDITMODE {
        return S_OK;
    }
    (*doc).usermode = EDITMODE;
    if !(*(*doc).basedoc.window).mon.is_null() {
        let mut clsid: CLSID = IID_NULL;
        hres = IMoniker_GetClassID((*(*doc).basedoc.window).mon, &raw mut clsid);
        if hres >= 0 {
        }
    }
    if !(*doc).frame.is_null() {
        IOleInPlaceFrame_SetStatusText((*doc).frame, core::ptr::null::<OLECHAR>());
    }
    (*(*doc).basedoc.window).readystate = READYSTATE_UNINITIALIZED;
    if !(*doc).client.is_null() {
        let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();
        hres = IOleClientSite_QueryInterface(
            (*doc).client,
            &raw const IID_IOleCommandTarget,
            &raw mut cmdtrg as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            let mut var: VARIANT = core::mem::zeroed();
            var.n1.n2.vt = VT_I4 as VARTYPE;
            var.n1.n2.n3.lVal = 0 as LONG;
            IOleCommandTarget_Exec(
                cmdtrg,
                &raw const CGID_ShellDocView,
                37 as DWORD,
                0 as DWORD,
                &raw mut var,
                core::ptr::null_mut::<VARIANT>(),
            );
            IOleCommandTarget_Release(cmdtrg);
        }
    }
    if !(*doc).hostui.is_null() {
        let mut hostinfo: DOCHOSTUIINFO = core::mem::zeroed();
        memset(
            &raw mut hostinfo as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<DOCHOSTUIINFO>() as size_t,
        );
        hostinfo.cbSize = core::mem::size_of::<DOCHOSTUIINFO>() as ULONG;
        hres = IDocHostUIHandler_GetHostInfo((*doc).hostui, &raw mut hostinfo);
        if hres >= 0 {
            if (*__wine_dbch___default).flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/win32/mshtml/editor.c\0"
                        as *const u8 as *const core::ffi::c_char,
                    b"setup_edit_mode\0" as *const u8 as *const core::ffi::c_char,
                    1270 as core::ffi::c_int,
                    b"hostinfo = {%u %08x %08x %s %s}\n\0" as *const u8
                        as *const core::ffi::c_char,
                    hostinfo.cbSize,
                    hostinfo.dwFlags,
                    hostinfo.dwDoubleClick,
                    debugstr_w(hostinfo.pchHostCss),
                    debugstr_w(hostinfo.pchHostNS),
                );
            }
        }
    }
    update_doc(&raw mut (*doc).basedoc, UPDATE_UI as DWORD);
    if !(*(*doc).basedoc.window).mon.is_null() {
        remove_target_tasks((*doc).basedoc.task_magic);
        mon = (*(*doc).basedoc.window).mon;
        IMoniker_AddRef(mon);
    } else {
        static about_blankW: [WCHAR; 12] = [
    0x0061u16, 0x0062, 0x006F, 0x0075, 0x0074, 0x003A, 0x0062, 0x006C, 0x0061, 0x006E,
    0x006B, 0x0000,
];
        hres = CreateURLMoniker(
            core::ptr::null_mut::<IMoniker>(),
            &raw const about_blankW as LPCWSTR,
            &raw mut mon,
        );
        if hres < 0 {
            return hres;
        }
    }
    hres = IPersistMoniker_Load(
        &raw mut (*doc).basedoc.IPersistMoniker_iface,
        TRUE as BOOL,
        mon,
        core::ptr::null_mut::<IBindCtx>(),
        0 as DWORD,
    );
    IMoniker_Release(mon);
    if hres < 0 {
        return hres;
    }
    if (*doc).ui_active != 0 {
        if !(*doc).ip_window.is_null() {
            call_set_active_object((*doc).ip_window, core::ptr::null_mut::<IOleInPlaceActiveObject>());
        }
        if !(*doc).hostui.is_null() {
            IDocHostUIHandler_HideUI((*doc).hostui);
        }
    }
    if (*doc).ui_active != 0 {
        let mut rcBorderWidths: RECT = core::mem::zeroed();
        if !(*doc).hostui.is_null() {
            IDocHostUIHandler_ShowUI(
                (*doc).hostui,
                DOCHOSTUITYPE_AUTHOR as DWORD,
                &raw mut (*doc).basedoc.IOleInPlaceActiveObject_iface,
                &raw mut (*doc).basedoc.IOleCommandTarget_iface,
                (*doc).frame,
                (*doc).ip_window,
            );
        }
        if !(*doc).ip_window.is_null() {
            call_set_active_object(
                (*doc).ip_window,
                &raw mut (*doc).basedoc.IOleInPlaceActiveObject_iface,
            );
        }
        memset(
            &raw mut rcBorderWidths as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<RECT>() as size_t,
        );
        if !(*doc).frame.is_null() {
            IOleInPlaceFrame_SetBorderSpace((*doc).frame, &raw mut rcBorderWidths as LPCBORDERWIDTHS);
        }
    }
    return S_OK;
}
