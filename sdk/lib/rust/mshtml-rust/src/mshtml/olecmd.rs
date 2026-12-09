use crate::mshtml::editor::editor_exec_copy;
use crate::mshtml::editor::editor_exec_cut;
use crate::mshtml::editor::editor_exec_paste;
use crate::mshtml::nsembed::get_nsinterface;
use crate::mshtml::main::get_shdoclc;
use crate::mshtml::task::push_task;
use crate::mshtml::nsembed::set_viewer_zoom;
use crate::mshtml::editor::setup_edit_mode;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub cmdf: OLECMDF,
    pub func: Option<
        unsafe extern "C" fn(*mut HTMLDocument, DWORD, *mut VARIANT, *mut VARIANT) -> HRESULT,
    >,
}

pub const NSCMD_COPY: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"cmd_copy\0") };

pub const NSCMD_SELECTALL: [::core::ffi::c_char; 14] =
    unsafe { ::core::mem::transmute::<[u8; 14], [::core::ffi::c_char; 14]>(*b"cmd_selectAll\0") };

static mut exec_table: [C2RustUnnamed_18; 64] = unsafe {
    [
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_open
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_new
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_save
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_save_as
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_save_copy_as
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_print
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_print_preview
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_page_setup
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_spell
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_properties
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_cut
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_copy
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_paste
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_paste_special
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_undo
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_rendo
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_select_all
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_clear_selection
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_zoom
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_get_zoom_range
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_refresh
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_stop
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_stop_download
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: (OLECMDF_SUPPORTED as ::core::ffi::c_int | OLECMDF_ENABLED as ::core::ffi::c_int)
                as OLECMDF,
            func: Some(
                exec_find
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_delete
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_enable_interaction
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_on_unload
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_show_page_setup
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_show_print
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_close
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_set_print_template
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: OLECMDF_SUPPORTED,
            func: Some(
                exec_get_print_template
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: None,
        },
        C2RustUnnamed_18 {
            cmdf: 0 as OLECMDF,
            func: Some(
                exec_optical_zoom
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
    ]
};

static mut base_cmds: [cmdtable_t; 13] = unsafe {
    [
        cmdtable_t {
            id: IDM_COPY as DWORD,
            query: Some(
                query_mshtml_copy
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_mshtml_copy
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_PASTE as DWORD,
            query: Some(
                query_mshtml_paste
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_mshtml_paste
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_CUT as DWORD,
            query: Some(
                query_mshtml_cut as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_mshtml_cut
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_SELECTALL as DWORD,
            query: Some(
                query_selall_status
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_select_all
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_BROWSEMODE as DWORD,
            query: None,
            exec: Some(
                exec_browsemode
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_EDITMODE as DWORD,
            query: None,
            exec: Some(
                exec_editmode
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_PRINT as DWORD,
            query: Some(
                query_enabled_stub
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: Some(
                exec_print
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_HTMLEDITMODE as DWORD,
            query: None,
            exec: Some(
                exec_htmleditmode
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_BASELINEFONT3 as DWORD,
            query: None,
            exec: Some(
                exec_baselinefont3
                    as unsafe extern "C" fn(
                        *mut HTMLDocument,
                        DWORD,
                        *mut VARIANT,
                        *mut VARIANT,
                    ) -> HRESULT,
            ),
        },
        cmdtable_t {
            id: IDM_BLOCKDIRLTR as DWORD,
            query: Some(
                query_enabled_stub
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: None,
        },
        cmdtable_t {
            id: IDM_BLOCKDIRRTL as DWORD,
            query: Some(
                query_enabled_stub
                    as unsafe extern "C" fn(*mut HTMLDocument, *mut OLECMD) -> HRESULT,
            ),
            exec: None,
        },
        cmdtable_t {
            id: IDM_RESPECTVISIBILITY_INDESIGN as DWORD,
            query: None,
            exec: Some(
                exec_respectvisibility_indesign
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


#[repr(C)]
#[derive(Copy, Clone)]
pub struct refresh_task_t {
    pub header: task_t,
    pub window: *mut HTMLOuterWindow,
}

pub type Prefresh_task_t = *mut refresh_task_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct exec_table_entry {
    pub cmdf: OLECMDF,
    pub func: Option<unsafe extern "C" fn(*mut HTMLDocument, DWORD, *mut VARIANT, *mut VARIANT) -> HRESULT>,
}
#[no_mangle]
pub unsafe extern "C" fn do_ns_command(
    This: *mut HTMLDocument,
    cmd: *const core::ffi::c_char,
    nsparam: *mut nsICommandParams,
) {
    let mut cmdmgr: *mut nsICommandManager = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if (*This).doc_obj.is_null() || (*(*This).doc_obj).nscontainer.is_null() {
        return;
    }

    nsres = get_nsinterface(
        (*(*(*This).doc_obj).nscontainer).webbrowser as *mut nsISupports,
        core::ptr::addr_of!(IID_nsICommandManager),
        core::ptr::addr_of_mut!(cmdmgr) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsICommandManager: %08x\n", nsres);
        return;
    }

    nsres = nsICommandManager_DoCommand(cmdmgr, cmd, nsparam, (*(*This).window).nswindow);
    if NS_FAILED!(nsres) {
        ERR!(
            "DoCommand(%s) failed: %08x\n",
            debugstr_a(cmd),
            nsres
        );
    }

    nsICommandManager_Release(cmdmgr);
}

unsafe extern "C" fn get_clipboard_commands(doc: *mut HTMLDocument) -> *mut nsIClipboardCommands {
    let mut clipboard_commands: *mut nsIClipboardCommands = core::ptr::null_mut();
    let mut doc_shell: *mut nsIDocShell = core::ptr::null_mut();
    let mut nsres: nsresult;

    nsres = get_nsinterface(
        (*(*doc).window).nswindow as *mut nsISupports,
        core::ptr::addr_of!(IID_nsIDocShell),
        core::ptr::addr_of_mut!(doc_shell) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIDocShell interface\n");
        return core::ptr::null_mut();
    }

    nsres = nsIDocShell_QueryInterface(
        doc_shell,
        core::ptr::addr_of!(IID_nsIClipboardCommands),
        core::ptr::addr_of_mut!(clipboard_commands) as *mut *mut core::ffi::c_void,
    );
    nsIDocShell_Release(doc_shell);
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIClipboardCommands interface\n");
        return core::ptr::null_mut();
    }

    return clipboard_commands;
}

unsafe extern "C" fn impl_from_IOleCommandTarget(
    iface: *mut IOleCommandTarget,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IOleCommandTarget_iface)) as *mut HTMLDocument
}

unsafe extern "C" fn exec_open(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_new(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_save(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_save_as(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_save_copy_as(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn set_head_text(mut settings: *mut nsIPrintSettings, mut template: LPCWSTR, mut head: BOOL, mut pos: ::core::ffi::c_int) -> nsresult {
    if head != 0 {
        match pos {
            0 => {
                return nsIPrintSettings_SetHeaderStrLeft(settings, template as *const PRUnichar);
            }
            1 => {
                return nsIPrintSettings_SetHeaderStrRight(settings, template as *const PRUnichar);
            }
            2 => {
                return nsIPrintSettings_SetHeaderStrCenter(settings, template as *const PRUnichar);
            }
            _ => {}
        }
    } else {
        match pos {
            0 => {
                return nsIPrintSettings_SetFooterStrLeft(settings, template as *const PRUnichar);
            }
            1 => {
                return nsIPrintSettings_SetFooterStrRight(settings, template as *const PRUnichar);
            }
            2 => {
                return nsIPrintSettings_SetFooterStrCenter(settings, template as *const PRUnichar);
            }
            _ => {}
        }
    }
    return NS_OK;
}

unsafe extern "C" fn set_print_template(settings: *mut nsIPrintSettings, template: LPCWSTR, head: BOOL) {
    let mut nstemplate: [PRUnichar; 200] = [0; 200];
    let mut p: *mut PRUnichar = core::ptr::addr_of_mut!(nstemplate) as *mut PRUnichar;
    let mut ptr: LPCWSTR = template;
    let mut pos: i32 = 0;

    while *ptr != 0 {
        if *ptr != '&' as PRUnichar {
            let fresh15 = ptr;
            ptr = ptr.offset(1);
            let fresh16 = p;
            p = p.offset(1);
            *fresh16 = *fresh15;
            continue;
        }

        ptr = ptr.offset(1);
        match *ptr as i32 {
            38 => {
                // '&'
                let fresh17 = p;
                p = p.offset(1);
                *fresh17 = '&' as PRUnichar;
                let fresh18 = p;
                p = p.offset(1);
                *fresh18 = '&' as PRUnichar;
                ptr = ptr.offset(1);
            }
            98 => {
                // 'b': change align
                ptr = ptr.offset(1);
                *p = 0;
                set_head_text(settings, core::ptr::addr_of_mut!(nstemplate) as *mut PRUnichar as LPCWSTR, head, pos);
                p = core::ptr::addr_of_mut!(nstemplate) as *mut PRUnichar;
                pos += 1;
            }
            100 => {
                // 'd': short date
                let mut systime: SYSTEMTIME = core::mem::zeroed();
                GetLocalTime(core::ptr::addr_of_mut!(systime));
                GetDateFormatW(
                    LOCALE_SYSTEM_DEFAULT,
                    0,
                    core::ptr::addr_of_mut!(systime),
                    core::ptr::null::<WCHAR>(),
                    p,
                    (core::mem::size_of::<[PRUnichar; 200]>())
                        .wrapping_sub(
                            (p.offset_from(core::ptr::addr_of_mut!(nstemplate) as *mut PRUnichar) as isize as usize)
                                .wrapping_mul(core::mem::size_of::<WCHAR>()),
                        ) as i32,
                );
                p = p.offset(strlenW(p) as isize);
                ptr = ptr.offset(1);
            }
            112 => {
                // 'p': page number
                let fresh19 = p;
                p = p.offset(1);
                *fresh19 = '&' as PRUnichar;
                let fresh20 = p;
                p = p.offset(1);
                *fresh20 = 'P' as PRUnichar;
                ptr = ptr.offset(1);
            }
            80 => {
                // 'P': page count
                let fresh21 = p;
                p = p.offset(1);
                *fresh21 = '?' as PRUnichar; // FIXME
                ptr = ptr.offset(1);
            }
            117 => {
                // 'u'
                let fresh22 = p;
                p = p.offset(1);
                *fresh22 = '&' as PRUnichar;
                let fresh23 = p;
                p = p.offset(1);
                *fresh23 = 'U' as PRUnichar;
                ptr = ptr.offset(1);
            }
            119 => {
                // 'w': FIXME set window title
                ptr = ptr.offset(1);
            }
            _ => {
                let fresh24 = p;
                p = p.offset(1);
                *fresh24 = '&' as PRUnichar;
                let fresh25 = ptr;
                ptr = ptr.offset(1);
                let fresh26 = p;
                p = p.offset(1);
                *fresh26 = *fresh25;
            }
        }
    }

    *p = 0;
    set_head_text(settings, core::ptr::addr_of_mut!(nstemplate) as *mut PRUnichar as LPCWSTR, head, pos);

    loop {
        pos += 1;
        if !(pos < 3) {
            break;
        }
        set_head_text(settings, p as LPCWSTR, head, pos);
    }
}

unsafe extern "C" fn set_default_templates(settings: *mut nsIPrintSettings) {
    let mut buf: [WCHAR; 64] = [0; 64];

    static empty: [PRUnichar; 1] = [0];

    nsIPrintSettings_SetHeaderStrLeft(settings, core::ptr::addr_of!(empty) as *const PRUnichar);
    nsIPrintSettings_SetHeaderStrRight(settings, core::ptr::addr_of!(empty) as *const PRUnichar);
    nsIPrintSettings_SetHeaderStrCenter(settings, core::ptr::addr_of!(empty) as *const PRUnichar);
    nsIPrintSettings_SetFooterStrLeft(settings, core::ptr::addr_of!(empty) as *const PRUnichar);
    nsIPrintSettings_SetFooterStrRight(settings, core::ptr::addr_of!(empty) as *const PRUnichar);
    nsIPrintSettings_SetFooterStrCenter(settings, core::ptr::addr_of!(empty) as *const PRUnichar);

    if LoadStringW(
        get_shdoclc(),
        IDS_PRINT_HEADER_TEMPLATE as UINT,
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        (core::mem::size_of::<[WCHAR; 64]>()
            / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
    ) != 0
    {
        set_print_template(
            settings,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            (TRUE) as BOOL,
        );
    }

    if LoadStringW(
        get_shdoclc(),
        IDS_PRINT_FOOTER_TEMPLATE as UINT,
        core::ptr::addr_of_mut!(buf) as LPWSTR,
        (core::mem::size_of::<[WCHAR; 64]>()
            / core::mem::size_of::<WCHAR>()) as ::core::ffi::c_int,
    ) != 0
    {
        set_print_template(
            settings,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            (FALSE) as BOOL,
        );
    }
}

unsafe extern "C" fn exec_print(This: *mut HTMLDocument, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
    let mut nsprint: *mut nsIWebBrowserPrint = core::ptr::null_mut();
    let mut settings: *mut nsIPrintSettings = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if !pvaOut.is_null() {
        FIXME!("unsupported pvaOut\n");
    }

    if (*(*This).doc_obj).nscontainer.is_null() {
        return S_OK;
    }

    nsres = get_nsinterface(
        (*(*(*This).doc_obj).nscontainer).webbrowser as *mut nsISupports,
        core::ptr::addr_of!(IID_nsIWebBrowserPrint),
        core::ptr::addr_of_mut!(nsprint) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIWebBrowserPrint: %08x\n", nsres);
        return S_OK;
    }

    // #ifdef __REACTOS__ path (active in this build)
    if true {
        ERR!("Aborting print, to work around CORE-16884\n");
        nsIWebBrowserPrint_Release(nsprint);
        return S_OK;
    }

    nsres = nsIWebBrowserPrint_GetGlobalPrintSettings(nsprint, core::ptr::addr_of_mut!(settings));
    if NS_FAILED!(nsres) {
        ERR!("GetCurrentPrintSettings failed: %08x\n", nsres);
    }

    set_default_templates(settings);

    if !pvaIn.is_null() {
        let __sw_vt: VARTYPE = V_VT!(pvaIn);
        if (__sw_vt) as i32 == (VT_BYREF | VT_ARRAY) {
            let mut opts: *mut VARIANT = core::ptr::null_mut();
            let mut opts_cnt: DWORD = 0;

            if (*V_ARRAY(pvaIn)).cDims != 1 {
                WARN!("cDims = %d\n", (*V_ARRAY(pvaIn)).cDims);
            }

            SafeArrayAccessData(
                V_ARRAY(pvaIn),
                core::ptr::addr_of_mut!(opts) as *mut *mut core::ffi::c_void,
            );
            opts_cnt = (*V_ARRAY(pvaIn)).rgsabound[0 as usize].cElements;

            if opts_cnt >= 1 {
                let __sw_opts0: VARTYPE = V_VT!(opts);
                if __sw_opts0 == (VT_BSTR as VARTYPE) {
                    TRACE!("setting footer %s\n", debugstr_w(V_BSTR!(opts)));
                    set_print_template(settings, V_BSTR!(opts), (TRUE) as BOOL);
                } else if __sw_opts0 == (VT_NULL as VARTYPE) {
                    // break
                } else {
                    WARN!("opts = %s\n", debugstr_variant(opts));
                }
            }

            if opts_cnt >= 2 {
                let __sw_opts1: VARTYPE = V_VT!(opts.add(1 as usize));
                if __sw_opts1 == (VT_BSTR as VARTYPE) {
                    TRACE!(
                        "setting footer %s\n",
                        debugstr_w(V_BSTR!(opts.add(1 as usize)))
                    );
                    set_print_template(
                        settings,
                        V_BSTR!(opts.add(1 as usize)),
                        (FALSE) as BOOL,
                    );
                } else if __sw_opts1 == (VT_NULL as VARTYPE) {
                    // break
                } else {
                    WARN!(
                        "opts[1] = %s\n",
                        debugstr_variant(opts.add(1 as usize))
                    );
                }
            }

            if opts_cnt >= 3 {
                FIXME!("Unsupported opts_cnt %d\n", opts_cnt);
            }

            SafeArrayUnaccessData(V_ARRAY(pvaIn));
        } else {
            FIXME!("unsupported arg %s\n", debugstr_variant(pvaIn));
        }
    }

    nsres = nsIWebBrowserPrint_Print(nsprint, settings, core::ptr::null_mut());
    if NS_FAILED!(nsres) {
        ERR!("Print failed: %08x\n", nsres);
    }

    nsIWebBrowserPrint_Release(nsprint);

    return S_OK;
}

unsafe extern "C" fn exec_print_preview(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_page_setup(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_spell(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_properties(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_cut(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_copy(mut This: *mut HTMLDocument, mut nCmdexecopt: DWORD, mut pvaIn: *mut VARIANT, mut pvaOut: *mut VARIANT) -> HRESULT {
    do_ns_command(This, (NSCMD_COPY).as_ptr(), core::ptr::null_mut::<nsICommandParams>());
    return S_OK;
}

unsafe extern "C" fn exec_paste(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_paste_special(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_undo(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_rendo(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_select_all(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    in_0: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    if !in_0.is_null() || !out.is_null() {
        FIXME!("unsupported args\n");
    }

    if !(*(*This).doc_obj).nscontainer.is_null() {
        do_ns_command(This, (NSCMD_SELECTALL).as_ptr(), core::ptr::null_mut());
    }

    update_doc(This, UPDATE_UI);
    return S_OK;
}

unsafe extern "C" fn exec_clear_selection(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_zoom(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_get_zoom_range(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn refresh_proc(mut _task: *mut task_t) {
    let mut task: *mut refresh_task_t = _task as *mut refresh_task_t;
    let mut window: *mut HTMLOuterWindow = (*task).window;
    WINE_TRACE!("%p\n", window);
    (*window).readystate = READYSTATE_UNINITIALIZED;
    if !(*window).doc_obj.is_null() && !(*(*window).doc_obj).client_cmdtrg.is_null() {
        let mut var: VARIANT = tagVARIANT {
            n1: tagVARIANT__bindgen_ty_1 { n2: __tagVARIANT {
                    vt: 0,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    n3: tagVARIANT__bindgen_ty_1___tagVARIANT__bindgen_ty_1 { cVal: 0 },
                },
            },
        };
        V_VT!(&raw mut var) = VT_I4 as VARTYPE;
        *V_I4(&raw mut var) = 0 as LONG;
        IOleCommandTarget_Exec(
            (*(*window).doc_obj).client_cmdtrg,
            &raw const CGID_ShellDocView,
            37 as DWORD,
            0 as DWORD,
            &raw mut var,
            ::core::ptr::null_mut::<VARIANT>(),
        );
    }
    load_uri(
        (*task).window,
        (*(*task).window).uri,
        (BINDING_REFRESH | BINDING_NOFRAG) as DWORD,
    );
}

unsafe extern "C" fn refresh_destr(_task: *mut task_t) {
    let task: *mut refresh_task_t = _task as *mut refresh_task_t;
    IHTMLWindow2_Release(core::ptr::addr_of_mut!((*(*task).window).base.IHTMLWindow2_iface));
    heap_free((task).cast());
}

unsafe extern "C" fn exec_refresh(This: *mut HTMLDocument, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
    let mut task: *mut refresh_task_t = core::ptr::null_mut::<refresh_task_t>();
    let mut hres: HRESULT = 0;
    if !(*(*This).doc_obj).client.is_null() {
        let mut olecmd: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();
        hres = IOleClientSite_QueryInterface(
            (*(*This).doc_obj).client,
            core::ptr::addr_of!(IID_IOleCommandTarget),
            core::ptr::addr_of_mut!(olecmd) as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            hres = IOleCommandTarget_Exec(
                olecmd,
                core::ptr::addr_of!(CGID_DocHostCommandHandler),
                2300 as DWORD,
                nCmdexecopt,
                pvaIn,
                pvaOut,
            );
            IOleCommandTarget_Release(olecmd);
            if hres >= 0 {
                return S_OK;
            }
        }
    }
    if (*This).window.is_null() {
        return E_UNEXPECTED;
    }
    task = heap_alloc(core::mem::size_of::<refresh_task_t>() as size_t) as *mut refresh_task_t;
    if task.is_null() {
        return E_OUTOFMEMORY;
    }
    IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*(*This).window).base.IHTMLWindow2_iface));
    (*task).window = (*This).window;
    return push_task(
        core::ptr::addr_of_mut!((*task).header),
        Some(refresh_proc as unsafe extern "C" fn(*mut task_t) -> ()),
        Some(refresh_destr as unsafe extern "C" fn(*mut task_t) -> ()),
        (*(*This).window).task_magic,
    );
}

unsafe extern "C" fn exec_stop(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_stop_download(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_find(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_delete(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_enable_interaction(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_on_unload(This: *mut HTMLDocument, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
    if !pvaOut.is_null() {
        V_VT!(pvaOut) = (VT_BOOL as u16);
        *V_BOOL(pvaOut) = VARIANT_TRUE;
    }

    return S_OK;
}

unsafe extern "C" fn exec_show_page_setup(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_show_print(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_close(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_set_print_template(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_get_print_template(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%d %p %p)\n", This, nCmdexecopt, pvaIn, pvaOut);
    E_NOTIMPL
}

unsafe extern "C" fn exec_optical_zoom(
    This: *mut HTMLDocument,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    if pvaIn.is_null() || V_VT!(pvaIn) != (VT_I4 as u16) {
        return E_NOTIMPL;
    }

    set_viewer_zoom(
        (*(*This).doc_obj).nscontainer,
        (V_I4(pvaIn) as f32) / (100 as f32),
    );
    return S_OK;
}

unsafe extern "C" fn query_mshtml_copy(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    (*cmd).cmdf = OLECMDF_SUPPORTED | OLECMDF_ENABLED;
    return S_OK;
}

unsafe extern "C" fn exec_mshtml_copy(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    if (*(*This).doc_obj).usermode as ::core::ffi::c_uint == EDITMODE as ::core::ffi::c_uint {
        return editor_exec_copy(This, cmdexecopt, in_0, out);
    }
    do_ns_command(This, (NSCMD_COPY).as_ptr(), ::core::ptr::null_mut::<nsICommandParams>());
    return S_OK;
}

unsafe extern "C" fn query_mshtml_cut(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    (*cmd).cmdf = (OLECMDF_SUPPORTED | OLECMDF_ENABLED) as DWORD;
    return S_OK;
}

unsafe extern "C" fn exec_mshtml_cut(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    let mut clipboard_commands: *mut nsIClipboardCommands = core::ptr::null_mut();
    let mut nsres: nsresult;

    if (*(*This).doc_obj).usermode == EDITMODE {
        return editor_exec_cut(This, cmdexecopt, in_, out);
    }

    clipboard_commands = get_clipboard_commands(This);
    if clipboard_commands.is_null() {
        return E_UNEXPECTED;
    }

    nsres = nsIClipboardCommands_CutSelection(clipboard_commands);
    nsIClipboardCommands_Release(clipboard_commands);
    if NS_FAILED!(nsres) {
        ERR!("Paste failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn query_mshtml_paste(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    (*cmd).cmdf = (OLECMDF_SUPPORTED | OLECMDF_ENABLED) as DWORD;
    return S_OK;
}

unsafe extern "C" fn exec_mshtml_paste(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    in_: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    let mut clipboard_commands: *mut nsIClipboardCommands = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%08x %p %p)\n", This, cmdexecopt, in_, out);

    if (*(*This).doc_obj).usermode == EDITMODE {
        return editor_exec_paste(This, cmdexecopt, in_, out);
    }

    clipboard_commands = get_clipboard_commands(This);
    if clipboard_commands.is_null() {
        return E_UNEXPECTED;
    }

    nsres = nsIClipboardCommands_Paste(clipboard_commands);
    nsIClipboardCommands_Release(clipboard_commands);
    if NS_FAILED!(nsres) {
        ERR!("Paste failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "C" fn query_selall_status(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    (*cmd).cmdf = ((OLECMDF_SUPPORTED | OLECMDF_ENABLED) as DWORD);
    return S_OK;
}

unsafe extern "C" fn exec_browsemode(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    WARN!("(%p)->(%08x %p %p)\n", This, cmdexecopt, in_, out);

    if !in_.is_null() || !out.is_null() {
        FIXME!("unsupported args\n");
    }

    (*(*This).doc_obj).usermode = BROWSEMODE;

    return S_OK;
}

unsafe extern "C" fn exec_editmode(This: *mut HTMLDocument, cmdexecopt: DWORD, in_: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    TRACE!("(%p)->(%08x %p %p)\n", This, cmdexecopt, in_, out);

    if !in_.is_null() || !out.is_null() {
        FIXME!("unsupported args\n");
    }

    return setup_edit_mode((*This).doc_obj);
}

unsafe extern "C" fn exec_htmleditmode(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    r#in: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%08x %p %p)\n", This, cmdexecopt, in, out);
    S_OK
}

unsafe extern "C" fn exec_baselinefont3(
    This: *mut HTMLDocument,
    cmdexecopt: DWORD,
    r#in: *mut VARIANT,
    out: *mut VARIANT,
) -> HRESULT {
    // FIXME("(%p)->(%08x %p %p)\n", This, cmdexecopt, in, out);
    S_OK
}

unsafe extern "C" fn exec_respectvisibility_indesign(This: *mut HTMLDocument, cmdexecopt: DWORD, in_0: *mut VARIANT, out: *mut VARIANT) -> HRESULT {
    /* This is turned on by default in Gecko. */
    if in_0.is_null() || V_VT!(in_0) != (VT_BOOL as u16) || V_BOOL(in_0) == 0 {
        FIXME!("Unsupported argument %s\n", debugstr_variant(in_0));
    }

    return S_OK;
}

unsafe extern "C" fn query_enabled_stub(This: *mut HTMLDocument, cmd: *mut OLECMD) -> HRESULT {
    match (*cmd).cmdID {
        IDM_PRINT => {
            FIXME!("CGID_MSHTML: IDM_PRINT\n");
            (*cmd).cmdf = (OLECMDF_SUPPORTED | OLECMDF_ENABLED) as DWORD;
        }
        IDM_BLOCKDIRLTR => {
            FIXME!("CGID_MSHTML: IDM_BLOCKDIRLTR\n");
            (*cmd).cmdf = (OLECMDF_SUPPORTED | OLECMDF_ENABLED) as DWORD;
        }
        IDM_BLOCKDIRRTL => {
            FIXME!("CGID_MSHTML: IDM_BLOCKDIRRTL\n");
            (*cmd).cmdf = (OLECMDF_SUPPORTED | OLECMDF_ENABLED) as DWORD;
        }
        _ => {}
    }

    return S_OK;
}

unsafe extern "system" fn OleCommandTarget_QueryInterface(iface: *mut IOleCommandTarget, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IOleCommandTarget(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn OleCommandTarget_AddRef(iface: *mut IOleCommandTarget) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IOleCommandTarget(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn OleCommandTarget_Release(iface: *mut IOleCommandTarget) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IOleCommandTarget(iface);
    return htmldoc_release(This);
}

unsafe extern "C" fn query_from_table(
    mut This: *mut HTMLDocument,
    mut cmdtable: *const cmdtable_t,
    mut cmd: *mut OLECMD,
) -> HRESULT {
    let mut iter: *const cmdtable_t = cmdtable;
    (*cmd).cmdf = 0 as DWORD;
    while (*iter).id != 0 && (*iter).id != (*cmd).cmdID {
        iter = iter.offset(1);
    }
    if (*iter).id == 0 || (*iter).query.is_none() {
        return OLECMDERR_E_NOTSUPPORTED;
    }
    return (*iter).query.unwrap_unchecked()(This, cmd);
}

unsafe extern "system" fn OleCommandTarget_QueryStatus(
    iface: *mut IOleCommandTarget,
    pguidCmdGroup: *const GUID,
    cCmds: ULONG,
    prgCmds: *mut OLECMD,
    pCmdText: *mut OLECMDTEXT,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleCommandTarget(iface);
    let mut hres: HRESULT;

    TRACE!("(%p)->(%s %d %p %p)\n", This, debugstr_guid(pguidCmdGroup), cCmds, prgCmds, pCmdText);
    if !pCmdText.is_null() {
        FIXME!("Unsupported pCmdText\n");
    }
    if cCmds == 0 {
        return S_OK;
    }

    if pguidCmdGroup.is_null() {
        let mut i: ULONG = 0;
        while i < cCmds {
            if (*prgCmds.offset(i as isize)).cmdID < OLECMDID_OPEN
                || (*prgCmds.offset(i as isize)).cmdID as usize >= exec_table.len()
            {
                WARN!("Unsupported cmdID = %d\n", (*prgCmds.offset(i as isize)).cmdID);
                (*prgCmds.offset(i as isize)).cmdf = 0;
            } else {
                if (*prgCmds.offset(i as isize)).cmdID == OLECMDID_OPEN
                    || (*prgCmds.offset(i as isize)).cmdID == OLECMDID_NEW
                {
                    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
                    let mut olecmd: OLECMD = OLECMD { cmdID: 0, cmdf: 0 };

                    (*prgCmds.offset(i as isize)).cmdf = OLECMDF_SUPPORTED;
                    if !(*(*This).doc_obj).client.is_null() {
                        hres = IOleClientSite_QueryInterface(
                            (*(*This).doc_obj).client,
                            &raw const IID_IOleCommandTarget,
                            &raw mut cmdtrg as *mut *mut core::ffi::c_void,
                        );
                        if hres >= 0 {
                            olecmd.cmdID = (*prgCmds.offset(i as isize)).cmdID;
                            olecmd.cmdf = 0;

                            hres = IOleCommandTarget_QueryStatus(
                                cmdtrg,
                                core::ptr::null::<GUID>(),
                                1,
                                &raw mut olecmd,
                                core::ptr::null_mut::<OLECMDTEXT>(),
                            );
                            if hres >= 0 && olecmd.cmdf != 0 {
                                (*prgCmds.offset(i as isize)).cmdf = olecmd.cmdf;
                            }
                        }
                    } else {
                        ERR!("This->client == NULL, native would crash\n");
                    }
                } else {
                    (*prgCmds.offset(i as isize)).cmdf =
                        exec_table[(*prgCmds.offset(i as isize)).cmdID as usize].cmdf as DWORD;
                    TRACE!(
                        "cmdID = %d  returning %x\n",
                        (*prgCmds.offset(i as isize)).cmdID,
                        (*prgCmds.offset(i as isize)).cmdf
                    );
                }
            }
            i = i.wrapping_add(1);
        }

        return if (*prgCmds.offset((cCmds - 1) as isize)).cmdf
            & OLECMDF_SUPPORTED
            != 0
        {
            S_OK
        } else {
            OLECMDERR_E_NOTSUPPORTED
        };
    }

    if IsEqualGUID!(&raw const CGID_MSHTML, pguidCmdGroup) != false {
        let mut i: ULONG = 0;
        while i < cCmds {
            hres = query_from_table(
                This,
                &raw const base_cmds as *const cmdtable_t,
                prgCmds.offset(i as isize),
            );
            if hres == OLECMDERR_E_NOTSUPPORTED {
                hres = query_from_table(
                    This,
                    &raw const editmode_cmds as *const cmdtable_t,
                    prgCmds.offset(i as isize),
                );
            }
            if hres == OLECMDERR_E_NOTSUPPORTED {
                FIXME!(
                    "CGID_MSHTML: unsupported cmdID %d\n",
                    (*prgCmds.offset(i as isize)).cmdID
                );
            }
            i = i.wrapping_add(1);
        }

        return if (*prgCmds.offset((cCmds - 1) as isize)).cmdf
            & OLECMDF_SUPPORTED
            != 0
        {
            S_OK
        } else {
            OLECMDERR_E_NOTSUPPORTED
        };
    }

    FIXME!("Unsupported pguidCmdGroup %s\n", debugstr_guid(pguidCmdGroup));
    return OLECMDERR_E_UNKNOWNGROUP;
}

unsafe extern "C" fn exec_from_table(
    mut This: *mut HTMLDocument,
    mut cmdtable: *const cmdtable_t,
    mut cmdid: DWORD,
    mut cmdexecopt: DWORD,
    mut in_0: *mut VARIANT,
    mut out: *mut VARIANT,
) -> HRESULT {
    let mut iter: *const cmdtable_t = cmdtable;
    while (*iter).id != 0 && (*iter).id != cmdid {
        iter = iter.offset(1);
    }
    if (*iter).id == 0 || (*iter).exec.is_none() {
        return OLECMDERR_E_NOTSUPPORTED;
    }
    return (*iter).exec.unwrap_unchecked()(This, cmdexecopt, in_0, out);
}

unsafe extern "system" fn OleCommandTarget_Exec(
    iface: *mut IOleCommandTarget,
    pguidCmdGroup: *const GUID,
    nCmdID: DWORD,
    nCmdexecopt: DWORD,
    pvaIn: *mut VARIANT,
    pvaOut: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IOleCommandTarget(iface);

    if pguidCmdGroup.is_null() {
        if nCmdID < OLECMDID_OPEN as DWORD
            || nCmdID as usize
                >= (core::mem::size_of_val(&exec_table) / core::mem::size_of_val(&exec_table[0]))
            || exec_table[nCmdID as usize].func.is_none()
        {
            WARN!("Unsupported cmdID = %d\n", nCmdID);
            return OLECMDERR_E_NOTSUPPORTED;
        }

        return exec_table[nCmdID as usize]
            .func
            .unwrap_unchecked()(This, nCmdexecopt, pvaIn, pvaOut);
    } else if IsEqualGUID!(core::ptr::addr_of!(CGID_Explorer), pguidCmdGroup) {
        FIXME!("unsupported nCmdID %d of CGID_Explorer group\n", nCmdID);
        TRACE!("%p %p\n", pvaIn, pvaOut);
        return OLECMDERR_E_NOTSUPPORTED;
    } else if IsEqualGUID!(core::ptr::addr_of!(CGID_ShellDocView), pguidCmdGroup) {
        FIXME!("unsupported nCmdID %d of CGID_ShellDocView group\n", nCmdID);
        return OLECMDERR_E_NOTSUPPORTED;
    } else if IsEqualGUID!(core::ptr::addr_of!(CGID_MSHTML), pguidCmdGroup) {
        let mut hres: HRESULT = exec_from_table(
            This,
            core::ptr::addr_of!(base_cmds) as *const cmdtable_t,
            nCmdID,
            nCmdexecopt,
            pvaIn,
            pvaOut,
        );
        if hres == OLECMDERR_E_NOTSUPPORTED {
            hres = exec_from_table(
                This,
                core::ptr::addr_of!(editmode_cmds) as *const cmdtable_t,
                nCmdID,
                nCmdexecopt,
                pvaIn,
                pvaOut,
            );
        }
        if hres == OLECMDERR_E_NOTSUPPORTED {
            FIXME!("unsupported nCmdID %d of CGID_MSHTML group\n", nCmdID);
        }
        return hres;
    }

    return OLECMDERR_E_UNKNOWNGROUP;
}
#[no_mangle]
pub unsafe extern "C" fn show_context_menu(
    This: *mut HTMLDocumentObj,
    dwID: DWORD,
    ppt: *mut POINT,
    elem: *mut IDispatch,
) {
    let mut menu_res: HMENU;
    let mut menu: HMENU;
    let mut cmdid: DWORD;

    if !(*This).hostui.is_null()
        && S_OK
            == IDocHostUIHandler_ShowContextMenu(
                (*This).hostui,
                dwID,
                ppt,
                core::ptr::addr_of_mut!((*This).basedoc.IOleCommandTarget_iface) as *mut IUnknown,
                elem,
            )
    {
        return;
    }

    menu_res = LoadMenuW(
        get_shdoclc(),
        MAKEINTRESOURCEW!(IDR_BROWSE_CONTEXT_MENU) as LPCWSTR,
    );
    menu = GetSubMenu(menu_res, dwID as core::ffi::c_int);

    cmdid = TrackPopupMenu(
        menu,
        (TPM_LEFTALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD) as UINT,
        (*ppt).x as core::ffi::c_int,
        (*ppt).y as core::ffi::c_int,
        0 as core::ffi::c_int,
        (*This).hwnd,
        core::ptr::null::<RECT>(),
    ) as DWORD;
    DestroyMenu(menu_res);

    if cmdid != 0 {
        IOleCommandTarget_Exec(
            core::ptr::addr_of_mut!((*This).basedoc.IOleCommandTarget_iface),
            core::ptr::addr_of!(CGID_MSHTML),
            cmdid,
            0 as DWORD,
            core::ptr::null_mut::<VARIANT>(),
            core::ptr::null_mut::<VARIANT>(),
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_OleCmd_Init(This: *mut HTMLDocument) {
    (*This).IOleCommandTarget_iface.lpVtbl = core::ptr::addr_of!(OleCommandTargetVtbl);
}

// COM vtable tables — generated from olecmd.c by vtbl_gen.py
/// olecmd.c:928 `static const IOleCommandTargetVtbl OleCommandTargetVtbl`  (slot order: rust:types_amd64.rs)
pub static OleCommandTargetVtbl: IOleCommandTargetVtbl = IOleCommandTargetVtbl {
    QueryInterface: Some(OleCommandTarget_QueryInterface),
    AddRef: Some(OleCommandTarget_AddRef),
    Release: Some(OleCommandTarget_Release),
    QueryStatus: Some(OleCommandTarget_QueryStatus),
    Exec: Some(OleCommandTarget_Exec),
};
