use crate::mshtml::oleobj::HTMLDocument_LockContainer;
use crate::mshtml::oleobj::call_docview_84;
use crate::mshtml::conpoint::call_property_onchanged;
use crate::mshtml::nsio::create_doc_uri;
use crate::mshtml::htmlwindow::create_pending_window;
use crate::mshtml::editor::editor_is_dirty;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::oleobj::get_client_disp_property;
use crate::mshtml::nsio::get_uri_nofrag;
use crate::mshtml::nsio::load_nsuri;
use crate::mshtml::nsembed::nsAString_Finish;
use crate::mshtml::nsembed::nsAString_GetData;
use crate::mshtml::nsembed::nsAString_Init;
use crate::mshtml::nsembed::nsnode_to_nsstring;
use crate::mshtml::task::push_task;
use crate::mshtml::task::remove_target_tasks;
use crate::mshtml::editor::set_dirty;
use crate::mshtml::main::set_statustext;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub const SZ_HTML_CLIENTSITE_OBJECTPARAM: [WCHAR; 39] = [
    '{' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '4' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    '6' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '3' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '5' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    '1' as i32 as WCHAR,
    'd' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '8' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '-' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    '9' as i32 as WCHAR,
    '0' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'c' as i32 as WCHAR,
    '}' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut about_blankW: [WCHAR; 12] = [
    'a' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'u' as i32 as WCHAR,
    't' as i32 as WCHAR,
    ':' as i32 as WCHAR,
    'b' as i32 as WCHAR,
    'l' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'n' as i32 as WCHAR,
    'k' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

pub const CMDID_EXPLORER_UPDATEHISTORY: u32 = 38;

#[repr(C)]
pub struct download_proc_task_t {
    pub header: task_t,
    pub doc: *mut HTMLDocumentObj,
    pub set_download: BOOL,
    pub url: LPOLESTR,
}
pub type Pdownload_proc_task_t = *mut download_proc_task_t;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct readystate_task_t {
    pub header: task_t,
    pub window: *mut HTMLOuterWindow,
}
pub type Preadystate_task_t = *mut readystate_task_t;


unsafe extern "C" fn use_gecko_script(window: *mut HTMLOuterWindow) -> BOOL {
    let mut zone: DWORD = 0;
    let mut hres: HRESULT = 0;
    hres = IInternetSecurityManager_MapUrlToZone(
        (*window).secmgr,
        (*window).url as LPCWSTR,
        core::ptr::addr_of_mut!(zone),
        0,
    );
    if hres < 0 {
        WARN!(
            "Could not map %s to zone: %08x\n",
            debugstr_w((*window).url as *const WCHAR),
            hres
        );
        return (TRUE) as BOOL;
    }

    return (zone == (URLZONE_UNTRUSTED) as u32) as BOOL;
}

unsafe extern "C" fn notify_travellog_update(doc: *mut HTMLDocumentObj) {
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();
    let mut hres: HRESULT;

    if (*doc).webbrowser.is_null() {
        return;
    }

    hres = IOleClientSite_QueryInterface(
        (*doc).client,
        core::ptr::addr_of!(IID_IOleCommandTarget),
        core::ptr::addr_of_mut!(cmdtrg) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        let mut vin: VARIANT = core::mem::zeroed::<VARIANT>();

        V_VT!(core::ptr::addr_of_mut!(vin)) = VT_I4 as VARTYPE;
        *V_I4(core::ptr::addr_of_mut!(vin)) = 0 as LONG;

        IOleCommandTarget_Exec(
            cmdtrg,
            core::ptr::addr_of!(CGID_Explorer),
            CMDID_EXPLORER_UPDATEHISTORY as DWORD,
            0 as DWORD,
            core::ptr::addr_of_mut!(vin),
            core::ptr::null_mut::<VARIANT>(),
        );
        IOleCommandTarget_Release(cmdtrg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_current_uri(window: *mut HTMLOuterWindow, uri: *mut IUri) {
    if !(*window).uri.is_null() {
        IUri_Release((*window).uri);
        (*window).uri = core::ptr::null_mut::<IUri>();
    }

    if !(*window).uri_nofrag.is_null() {
        IUri_Release((*window).uri_nofrag);
        (*window).uri_nofrag = core::ptr::null_mut::<IUri>();
    }

    SysFreeString((*window).url);
    (*window).url = core::ptr::null_mut::<OLECHAR>();

    if uri.is_null() {
        return;
    }

    IUri_AddRef(uri);
    (*window).uri = uri;

    (*window).uri_nofrag = get_uri_nofrag(uri);
    if (*window).uri_nofrag.is_null() {
        WINE_FIXME!("get_uri_nofrag failed\n");
        IUri_AddRef(uri);
        (*window).uri_nofrag = uri;
    }

    IUri_GetDisplayUri(uri, &raw mut (*window).url);
}
#[no_mangle]
pub unsafe extern "C" fn set_current_mon(This: *mut HTMLOuterWindow, mon: *mut IMoniker, flags: DWORD) {
    let mut uri_container: *mut IUriContainer = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if !(*This).mon.is_null() {
        if !(*This).doc_obj.is_null() && (flags & (BINDING_REPLACE | BINDING_REFRESH)) == 0 {
            if This == (*(*This).doc_obj).basedoc.window {
                notify_travellog_update((*This).doc_obj);
            } else {
                TRACE!("Skipping travellog update for frame navigation.\n");
            }
        }
        IMoniker_Release((*This).mon);
        (*This).mon = core::ptr::null_mut();
    }

    (*This).load_flags = flags;
    if mon.is_null() {
        return;
    }

    IMoniker_AddRef(mon);
    (*This).mon = mon;

    hres = IMoniker_QueryInterface(
        mon,
        core::ptr::addr_of!(IID_IUriContainer),
        core::ptr::addr_of_mut!(uri_container) as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IUriContainer_GetIUri(uri_container, core::ptr::addr_of_mut!(uri));
        IUriContainer_Release(uri_container);
        if hres != S_OK {
            WARN!("GetIUri failed: %08x\n", hres);
            uri = core::ptr::null_mut();
        }
    }

    if uri.is_null() {
        let mut url: *mut WCHAR = core::ptr::null_mut();

        hres = IMoniker_GetDisplayName(
            mon,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(url),
        );
        if hres >= 0 {
            hres = create_uri(url, 0, core::ptr::addr_of_mut!(uri));
            if hres < 0 {
                WARN!("CrateUri failed: %08x\n", hres);
                set_current_uri(This, core::ptr::null_mut());
                (*This).url = SysAllocString(url);
                CoTaskMemFree(url as LPVOID);
                return;
            }
            CoTaskMemFree(url as LPVOID);
        } else {
            WARN!("GetDisplayName failed: %08x\n", hres);
        }
    }

    set_current_uri(This, uri);
    if !uri.is_null() {
        IUri_Release(uri);
    }
    set_script_mode(
        This,
        (if use_gecko_script(This) != 0 {
            SCRIPTMODE_GECKO
        } else {
            SCRIPTMODE_ACTIVESCRIPT
        }) as SCRIPTMODE,
    );
}
#[no_mangle]
pub unsafe extern "C" fn create_uri(uri_str: *const WCHAR, flags: DWORD, uri: *mut *mut IUri) -> HRESULT {
    return CreateUri(uri_str as LPCWSTR, flags | Uri_CREATE_ALLOW_IMPLICIT_FILE_SCHEME, 0, uri);
}
#[no_mangle]
pub unsafe extern "C" fn create_relative_uri(window: *mut HTMLOuterWindow, rel_uri: *const WCHAR, uri: *mut *mut IUri) -> HRESULT {
    return if !(*window).uri.is_null() {
        CoInternetCombineUrlEx((*window).uri, rel_uri as LPCWSTR, (URL_ESCAPE_SPACES_ONLY | URL_DONT_ESCAPE_EXTRA_INFO) as DWORD, uri, 0 as DWORD_PTR)
    } else {
        create_uri(rel_uri, 0 as DWORD, uri)
    };
}
#[no_mangle]
pub unsafe extern "C" fn set_download_state(doc: *mut HTMLDocumentObj, state: ::core::ffi::c_int) {
    if !(*doc).client.is_null() {
        let mut olecmd: *mut IOleCommandTarget = ::core::ptr::null_mut::<IOleCommandTarget>();
        let mut hres: HRESULT;

        hres = IOleClientSite_QueryInterface(
            (*doc).client,
            &raw const IID_IOleCommandTarget,
            &raw mut olecmd as *mut *mut ::core::ffi::c_void,
        );
        if hres >= 0 {
            let mut var: VARIANT = ::core::mem::zeroed();

            V_VT!(&raw mut var) = (VT_I4 as u16);
            *V_I4(&raw mut var) = state as LONG;

            IOleCommandTarget_Exec(
                olecmd,
                ::core::ptr::null::<GUID>(),
                OLECMDID_SETDOWNLOADSTATE,
                OLECMDEXECOPT_DONTPROMPTUSER,
                &raw mut var,
                ::core::ptr::null_mut::<VARIANT>(),
            );
            IOleCommandTarget_Release(olecmd);
        }
    }

    (*doc).download_state = state as INT;
}

unsafe extern "C" fn set_progress_proc(_task: *mut task_t) {
    let task: *mut docobj_task_t = _task as *mut docobj_task_t;
    let mut olecmd: *mut IOleCommandTarget = core::ptr::null_mut();
    let doc: *mut HTMLDocumentObj = (*task).doc;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)\n", doc);

    if !(*doc).client.is_null() {
        IOleClientSite_QueryInterface(
            (*doc).client,
            core::ptr::addr_of!(IID_IOleCommandTarget),
            core::ptr::addr_of_mut!(olecmd) as *mut *mut core::ffi::c_void,
        );
    }

    if !olecmd.is_null() {
        let mut progress_max: VARIANT = core::mem::zeroed();
        let mut progress: VARIANT = core::mem::zeroed();

        progress_max.n1.n2.vt = VT_I4 as VARTYPE;
        progress_max.n1.n2.n3.lVal = 0 as LONG; /* FIXME */
        IOleCommandTarget_Exec(
            olecmd,
            core::ptr::null::<GUID>(),
            OLECMDID_SETPROGRESSMAX as DWORD,
            OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
            core::ptr::addr_of_mut!(progress_max),
            core::ptr::null_mut::<VARIANT>(),
        );

        progress.n1.n2.vt = VT_I4 as VARTYPE;
        progress.n1.n2.n3.lVal = 0 as LONG; /* FIXME */
        IOleCommandTarget_Exec(
            olecmd,
            core::ptr::null::<GUID>(),
            OLECMDID_SETPROGRESSPOS as DWORD,
            OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
            core::ptr::addr_of_mut!(progress),
            core::ptr::null_mut::<VARIANT>(),
        );
        IOleCommandTarget_Release(olecmd);
    }

    if (*doc).usermode as core::ffi::c_uint == EDITMODE as core::ffi::c_uint
        && !(*doc).hostui.is_null()
    {
        let mut hostinfo: DOCHOSTUIINFO = core::mem::zeroed();

        memset(
            core::ptr::addr_of_mut!(hostinfo) as *mut core::ffi::c_void,
            0 as core::ffi::c_int,
            core::mem::size_of::<DOCHOSTUIINFO>() as size_t,
        );
        hostinfo.cbSize = core::mem::size_of::<DOCHOSTUIINFO>() as ULONG;
        hres = IDocHostUIHandler_GetHostInfo((*doc).hostui, core::ptr::addr_of_mut!(hostinfo));
        if hres >= 0 as HRESULT {
            /* FIXME: use hostinfo */
            TRACE!(
                "hostinfo = {%u %08x %08x %s %s}\n",
                hostinfo.cbSize,
                hostinfo.dwFlags,
                hostinfo.dwDoubleClick,
                debugstr_w(hostinfo.pchHostCss),
                debugstr_w(hostinfo.pchHostNS)
            );
        }
    }
}

unsafe extern "C" fn set_downloading_proc(_task: *mut task_t) {
    let task: *mut download_proc_task_t = _task as *mut download_proc_task_t;
    let doc: *mut HTMLDocumentObj = (*task).doc;
    let mut hres: HRESULT;

    TRACE!("(%p)\n", doc);

    set_statustext(doc, (IDS_STATUS_DOWNLOADINGFROM) as INT, (*task).url);

    if (*task).set_download != 0 {
        set_download_state(doc, 1);
    }

    if (*doc).client.is_null() {
        return;
    }

    if !(*doc).view_sink.is_null() {
        IAdviseSink_OnViewChange(
            (*doc).view_sink,
            DVASPECT_CONTENT as DWORD,
            -(1 as LONG),
        );
    }

    if !(*doc).hostui.is_null() {
        let mut drop_target: *mut IDropTarget = core::ptr::null_mut::<IDropTarget>();

        hres = IDocHostUIHandler_GetDropTarget(
            (*doc).hostui,
            core::ptr::null_mut::<IDropTarget>(), /* FIXME */
            &mut drop_target,
        );
        if (hres >= 0) && !drop_target.is_null() {
            FIXME!("Use IDropTarget\n");
            IDropTarget_Release(drop_target);
        }
    }
}

unsafe extern "C" fn set_downloading_task_destr(_task: *mut task_t) {
    let task: *mut download_proc_task_t = _task as *mut download_proc_task_t;
    CoTaskMemFree((*task).url as LPVOID);
    heap_free(task as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn prepare_for_binding(mut This: *mut HTMLDocument, mut mon: *mut IMoniker, mut flags: DWORD) {
    let mut hres: HRESULT = 0;
    if !(*(*This).doc_obj).client.is_null() {
        let mut silent: VARIANT = core::mem::zeroed();
        let mut offline: VARIANT = core::mem::zeroed();

        hres = get_client_disp_property((*(*This).doc_obj).client, DISPID_AMBIENT_SILENT, &raw mut silent);
        if hres >= 0 {
            if V_VT!(&raw mut silent) != (VT_BOOL as u16) {
                WARN!("silent = %s\n", debugstr_variant(&raw mut silent));
            } else if V_BOOL(&raw mut silent) != 0 {
                FIXME!("silent == true\n");
            }
        }

        hres = get_client_disp_property(
            (*(*This).doc_obj).client,
            DISPID_AMBIENT_OFFLINEIFNOTCONNECTED,
            &raw mut offline,
        );
        if hres >= 0 {
            if V_VT!(&raw mut offline) != (VT_BOOL as u16) {
                WARN!("offline = %s\n", debugstr_variant(&raw mut offline));
            } else if V_BOOL(&raw mut offline) != 0 {
                FIXME!("offline == true\n");
            }
        }
    }

    if !(*(*This).window).mon.is_null() {
        update_doc(This, UPDATE_TITLE | UPDATE_UI);
    } else {
        update_doc(This, UPDATE_TITLE);
        set_current_mon((*This).window, mon, flags);
    }

    if !(*(*This).doc_obj).client.is_null() {
        let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();

        hres = IOleClientSite_QueryInterface(
            (*(*This).doc_obj).client,
            &raw const IID_IOleCommandTarget,
            &raw mut cmdtrg as *mut *mut core::ffi::c_void,
        );
        if hres >= 0 {
            let mut var: VARIANT = core::mem::zeroed();
            let mut out: VARIANT = core::mem::zeroed();

            if (flags & BINDING_NAVIGATED) != 0 {
                V_VT!(&raw mut var) = VT_UNKNOWN;
                V_UNKNOWN(&raw mut var) = &raw mut (*(*This).window).base.IHTMLWindow2_iface as *mut IUnknown;
                V_VT!(&raw mut out) = (VT_EMPTY as u16);
                hres = IOleCommandTarget_Exec(
                    cmdtrg,
                    &raw const CGID_ShellDocView,
                    63,
                    0,
                    &raw mut var,
                    &raw mut out,
                );
                if hres >= 0 {
                    VariantClear(&raw mut out);
                }
            } else if (flags & BINDING_FROMHIST) == 0 {
                V_VT!(&raw mut var) = (VT_I4 as u16);
                V_I4(&raw mut var) = 0;
                IOleCommandTarget_Exec(
                    cmdtrg,
                    &raw const CGID_ShellDocView,
                    37,
                    0,
                    &raw mut var,
                    core::ptr::null_mut::<VARIANT>(),
                );
            }

            IOleCommandTarget_Release(cmdtrg);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_moniker(
    window: *mut HTMLOuterWindow,
    mon: *mut IMoniker,
    nav_uri: *mut IUri,
    pibc: *mut IBindCtx,
    async_bsc: *mut nsChannelBSC,
    set_download: BOOL,
) -> HRESULT {
    let mut download_task: *mut download_proc_task_t = core::ptr::null_mut();
    let mut doc_obj: *mut HTMLDocumentObj = core::ptr::null_mut();
    let mut bscallback: *mut nsChannelBSC = core::ptr::null_mut();
    let mut nsuri: *mut nsWineURI = core::ptr::null_mut();
    let mut url: LPOLESTR = core::ptr::null_mut();
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut hres: HRESULT;

    if !(*window).doc_obj.is_null() && (*(*window).doc_obj).basedoc.window == window {
        doc_obj = (*window).doc_obj;
    }

    hres = IMoniker_GetDisplayName(mon, pibc, core::ptr::null_mut(), core::ptr::addr_of_mut!(url));
    if hres < 0 {
        WARN!("GetDiaplayName failed: %08x\n", hres);
        return hres;
    }

    if !nav_uri.is_null() {
        uri = nav_uri;
    } else {
        hres = create_uri(url as *const WCHAR, 0, core::ptr::addr_of_mut!(uri));
        if hres < 0 {
            CoTaskMemFree(url as LPVOID);
            return hres;
        }
    }

    set_ready_state(window, READYSTATE_LOADING);

    hres = create_doc_uri(window, uri, (core::ptr::addr_of_mut!(nsuri)).cast());
    if nav_uri.is_null() {
        IUri_Release(uri);
    }
    if hres >= 0 {
        if !async_bsc.is_null() {
            bscallback = async_bsc;
        } else {
            hres = create_channelbsc(
                mon,
                core::ptr::null::<WCHAR>(),
                core::ptr::null_mut::<BYTE>(),
                0,
                TRUE,
                core::ptr::addr_of_mut!(bscallback),
            );
        }
    }

    if hres >= 0 {
        if !(*(*window).base.inner_window).doc.is_null() {
            remove_target_tasks((*(*window).base.inner_window).task_magic);
        }
        abort_window_bindings((*window).base.inner_window);

        hres = load_nsuri(
            window,
            (nsuri).cast(),
            core::ptr::null_mut::<nsIInputStream>(),
            bscallback,
            LOAD_FLAGS_BYPASS_CACHE,
        );
        nsISupports_Release(nsuri as *mut nsISupports);
        if hres >= 0 {
            hres = create_pending_window(window, bscallback);
        }
        if bscallback != async_bsc {
            IBindStatusCallback_Release(core::ptr::addr_of_mut!((*bscallback).bsc.IBindStatusCallback_iface));
        }
    }

    if hres < 0 {
        CoTaskMemFree(url as LPVOID);
        return hres;
    }

    if !doc_obj.is_null() {
        HTMLDocument_LockContainer(doc_obj, (TRUE) as BOOL);

        if !(*doc_obj).frame.is_null() {
            let mut task: *mut docobj_task_t = core::ptr::null_mut();

            task = heap_alloc(core::mem::size_of::<docobj_task_t>() as size_t) as *mut docobj_task_t;
            (*task).doc = doc_obj;
            hres = push_task(
                core::ptr::addr_of_mut!((*task).header),
                Some(set_progress_proc as unsafe extern "C" fn(*mut task_t) -> ()),
                None,
                (*doc_obj).basedoc.task_magic,
            );
            if hres < 0 {
                CoTaskMemFree(url as LPVOID);
                return hres;
            }
        }

        download_task = heap_alloc(core::mem::size_of::<download_proc_task_t>() as size_t)
            as *mut download_proc_task_t;
        (*download_task).doc = doc_obj;
        (*download_task).set_download = set_download;
        (*download_task).url = url;
        return push_task(
            core::ptr::addr_of_mut!((*download_task).header),
            Some(set_downloading_proc as unsafe extern "C" fn(*mut task_t) -> ()),
            Some(set_downloading_task_destr as unsafe extern "C" fn(*mut task_t) -> ()),
            (*doc_obj).basedoc.task_magic,
        );
    }

    return S_OK;
}

unsafe extern "C" fn notif_readystate(mut window: *mut HTMLOuterWindow) {
    (*window).readystate_pending = FALSE;

    if !(*window).doc_obj.is_null() && (*(*window).doc_obj).basedoc.window == window {
        call_property_onchanged(
            core::ptr::addr_of_mut!((*(*window).doc_obj).basedoc.cp_container),
            DISPID_READYSTATE,
        );
    }

    fire_event(
        (*(*window).base.inner_window).doc,
        EVENTID_READYSTATECHANGE,
        (FALSE) as BOOL,
        (*(*(*window).base.inner_window).doc).node.nsnode,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );

    if !(*window).frame_element.is_null() {
        fire_event(
            (*(*window).frame_element).element.node.doc,
            EVENTID_READYSTATECHANGE,
            (TRUE) as BOOL,
            (*(*window).frame_element).element.node.nsnode,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
    }
}

unsafe extern "C" fn notif_readystate_proc(_task: *mut task_t) {
    let task: *mut readystate_task_t = _task as *mut readystate_task_t;
    notif_readystate((*task).window);
}

unsafe extern "C" fn notif_readystate_destr(_task: *mut task_t) {
    let task: *mut readystate_task_t = _task as *mut readystate_task_t;
    IHTMLWindow2_Release(core::ptr::addr_of_mut!((*(*task).window).base.IHTMLWindow2_iface));
}
#[no_mangle]
pub unsafe extern "C" fn set_ready_state(window: *mut HTMLOuterWindow, readystate: READYSTATE) {
    let mut prev_state: READYSTATE = (*window).readystate;

    (*window).readystate = readystate;

    if (*window).readystate_locked != 0 {
        let mut task: *mut readystate_task_t = core::ptr::null_mut();
        let mut hres: HRESULT;

        if (*window).readystate_pending != 0 || prev_state == readystate {
            return;
        }

        task = heap_alloc(core::mem::size_of::<readystate_task_t>() as size_t) as *mut readystate_task_t;
        if task.is_null() {
            return;
        }

        IHTMLWindow2_AddRef(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
        (*task).window = window;

        hres = push_task(
            core::ptr::addr_of_mut!((*task).header),
            notif_readystate_proc as unsafe extern "C" fn(*mut task_t) -> (),
            notif_readystate_destr as unsafe extern "C" fn(*mut task_t) -> (),
            (*window).task_magic,
        );
        if hres >= 0 {
            (*window).readystate_pending = TRUE;
        }
        return;
    }

    notif_readystate(window);
}

unsafe extern "C" fn get_doc_string(This: *mut HTMLDocumentNode, str: *mut *mut ::core::ffi::c_char) -> HRESULT {
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut strw: LPCWSTR = core::ptr::null();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*This).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    nsres = nsIDOMHTMLDocument_QueryInterface(
        (*This).nsdoc,
        core::ptr::addr_of!(IID_nsIDOMNode),
        core::ptr::addr_of_mut!(nsnode) as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!("Could not get nsIDOMNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
    hres = nsnode_to_nsstring(nsnode, core::ptr::addr_of_mut!(nsstr));
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
        return hres;
    }

    nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(strw));

    TRACE!("%s\n", debugstr_w(strw as *const WCHAR));
    *str = heap_strdupWtoA(strw);

    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));

    if (*str).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistMoniker(
    iface: *mut IPersistMoniker,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IPersistMoniker_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn PersistMoniker_QueryInterface(iface: *mut IPersistMoniker, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn PersistMoniker_AddRef(iface: *mut IPersistMoniker) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    return htmldoc_addref(This);
}
unsafe extern "system" fn PersistMoniker_Release(iface: *mut IPersistMoniker) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn PersistMoniker_GetClassID(iface: *mut IPersistMoniker, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    return IPersistFile_GetClassID(core::ptr::addr_of_mut!((*This).IPersistFile_iface), pClassID);
}
unsafe extern "system" fn PersistMoniker_IsDirty(mut iface: *mut IPersistMoniker) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    WINE_TRACE!("(%p)\n", This);
    return IPersistStreamInit_IsDirty(core::ptr::addr_of_mut!((*This).IPersistStreamInit_iface));
}

unsafe extern "system" fn PersistMoniker_Load(
    iface: *mut IPersistMoniker,
    fFullyAvailable: BOOL,
    pimkName: *mut IMoniker,
    pibc: LPBC,
    grfMode: DWORD,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    let mut hres: HRESULT = 0;

    if !pibc.is_null() {
        let mut unk: *mut IUnknown = core::ptr::null_mut();

        hres = IBindCtx_GetObjectParam(pibc, (SZ_HTML_CLIENTSITE_OBJECTPARAM).as_mut_ptr() as LPOLESTR, &mut unk);
        if (hres >= 0) && !unk.is_null() {
            let mut client: *mut IOleClientSite = core::ptr::null_mut();

            hres = IUnknown_QueryInterface(
                unk,
                core::ptr::addr_of!(IID_IOleClientSite),
                &mut client as *mut *mut IOleClientSite as *mut *mut core::ffi::c_void,
            );
            if hres >= 0 {
                IOleObject_SetClientSite(core::ptr::addr_of_mut!((*This).IOleObject_iface), client);
                IOleClientSite_Release(client);
            }

            IUnknown_Release(unk);
        }
    }

    prepare_for_binding(This, pimkName, FALSE);
    call_docview_84((*This).doc_obj);
    hres = set_moniker(
        (*This).window,
        pimkName,
        core::ptr::null_mut(),
        pibc,
        core::ptr::null_mut(),
        (TRUE) as BOOL,
    );
    if hres < 0 {
        return hres;
    }

    return start_binding(
        (*(*This).window).pending_window,
        (*(*(*This).window).pending_window).bscallback as *mut BSCallback,
        pibc,
    );
}
unsafe extern "system" fn PersistMoniker_Save(
    iface: *mut IPersistMoniker,
    pimkName: *mut IMoniker,
    pbc: LPBC,
    fRemember: BOOL,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    WINE_FIXME!("(%p)->(%p %p %x)\n", This, pimkName, pbc, fRemember);
    return E_NOTIMPL;
}
unsafe extern "system" fn PersistMoniker_SaveCompleted(
    mut iface: *mut IPersistMoniker,
    mut pimkName: *mut IMoniker,
    mut pibc: LPBC,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);
    WINE_FIXME!("(%p)->(%p %p)\n", This, pimkName, pibc);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistMoniker_GetCurMoniker(iface: *mut IPersistMoniker, ppimkName: *mut *mut IMoniker) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistMoniker(iface);

    if (*This).window.is_null() || (*(*This).window).mon.is_null() {
        return E_UNEXPECTED;
    }

    IMoniker_AddRef((*(*This).window).mon);
    *ppimkName = (*(*This).window).mon;
    return S_OK;
}

unsafe extern "C" fn impl_from_IMonikerProp(
    iface: *mut IMonikerProp,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IMonikerProp_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn MonikerProp_QueryInterface(iface: *mut IMonikerProp, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IMonikerProp(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn MonikerProp_AddRef(iface: *mut IMonikerProp) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IMonikerProp(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn MonikerProp_Release(iface: *mut IMonikerProp) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IMonikerProp(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn MonikerProp_PutProperty(
    iface: *mut IMonikerProp,
    mkp: MONIKERPROPERTY,
    val: LPCWSTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IMonikerProp(iface);

    TRACE!("(%p)->(%d %s)\n", This, mkp, debugstr_w(val as *const WCHAR));

    match mkp {
        MIMETYPEPROP => {
            heap_free((*(*This).doc_obj).mime as *mut ::core::ffi::c_void);
            (*(*This).doc_obj).mime = heap_strdupW(val);
        }
        CLASSIDPROP => {}
        _ => {
            FIXME!("mkp %d\n", mkp);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IPersistFile(
    iface: *mut IPersistFile,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IPersistFile_iface)) as *mut HTMLDocument
}
unsafe extern "system" fn PersistFile_QueryInterface(iface: *mut IPersistFile, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn PersistFile_AddRef(iface: *mut IPersistFile) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn PersistFile_Release(iface: *mut IPersistFile) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn PersistFile_GetClassID(iface: *mut IPersistFile, pClassID: *mut CLSID) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistFile(iface);

    if pClassID.is_null() {
        return E_INVALIDARG;
    }

    *pClassID = CLSID_HTMLDocument as CLSID;
    return S_OK;
}

unsafe extern "system" fn PersistFile_IsDirty(iface: *mut IPersistFile) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    WINE_TRACE!("(%p)\n", This);
    return IPersistStreamInit_IsDirty(core::ptr::addr_of_mut!((*This).IPersistStreamInit_iface));
}

unsafe extern "system" fn PersistFile_Load(
    mut iface: *mut IPersistFile,
    mut pszFileName: LPCOLESTR,
    mut dwMode: DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    WINE_FIXME!("(%p)->(%s %08x)\n", This, debugstr_w(pszFileName as *const WCHAR), dwMode);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistFile_Save(
    iface: *mut IPersistFile,
    pszFileName: LPCOLESTR,
    fRemember: BOOL,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    let mut str: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut written: DWORD = 0 as DWORD;
    let mut file: HANDLE = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!(
        "(%p)->(%s %x)\n",
        This,
        debugstr_w(pszFileName as *const WCHAR),
        fRemember
    );

    file = CreateFileW(
        pszFileName as LPCWSTR,
        GENERIC_WRITE as DWORD,
        0 as DWORD,
        core::ptr::null_mut(),
        CREATE_ALWAYS as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        WARN!("Could not create file: %u\n", GetLastError());
        return E_FAIL;
    }

    hres = get_doc_string((*This).doc_node, core::ptr::addr_of_mut!(str));
    if hres >= 0 {
        WriteFile(
            file,
            str as LPCVOID,
            strlen(str) as DWORD,
            core::ptr::addr_of_mut!(written),
            core::ptr::null_mut(),
        );
    }

    CloseHandle(file);
    return hres;
}

unsafe extern "system" fn PersistFile_SaveCompleted(
    iface: *mut IPersistFile,
    pszFileName: LPCOLESTR,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_w(pszFileName as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistFile_GetCurFile(iface: *mut IPersistFile, pszFileName: *mut LPOLESTR) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistFile(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IPersistStreamInit(
    iface: *mut IPersistStreamInit,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IPersistStreamInit_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn PersistStreamInit_QueryInterface(iface: *mut IPersistStreamInit, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    return htmldoc_query_interface(This, riid, ppv);
}

unsafe extern "system" fn PersistStreamInit_AddRef(iface: *mut IPersistStreamInit) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn PersistStreamInit_Release(iface: *mut IPersistStreamInit) -> ULONG {
    let This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn PersistStreamInit_GetClassID(
    iface: *mut IPersistStreamInit,
    pClassID: *mut CLSID,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    return IPersistFile_GetClassID(core::ptr::addr_of_mut!((*This).IPersistFile_iface), pClassID);
}

unsafe extern "system" fn PersistStreamInit_IsDirty(iface: *mut IPersistStreamInit) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);

    if (*(*This).doc_obj).usermode == EDITMODE {
        return editor_is_dirty(This);
    }

    return S_FALSE;
}

unsafe extern "system" fn PersistStreamInit_Load(
    iface: *mut IPersistStreamInit,
    pStm: LPSTREAM,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut hres: HRESULT;

    TRACE!("(%p)->(%p)\n", This, pStm);

    hres = CreateURLMoniker(
        core::ptr::null_mut(),
        core::ptr::addr_of!(about_blankW) as LPCWSTR,
        core::ptr::addr_of_mut!(mon),
    );
    if hres < 0 {
        WARN!("CreateURLMoniker failed: %08x\n", hres);
        return hres;
    }

    prepare_for_binding(This, mon, FALSE as DWORD);
    hres = set_moniker(
        (*This).window,
        mon,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        (TRUE) as BOOL,
    );
    if hres < 0 {
        return hres;
    }

    hres = channelbsc_load_stream((*(*This).window).pending_window, mon, pStm as *mut IStream);
    IMoniker_Release(mon);
    return hres;
}

unsafe extern "system" fn PersistStreamInit_Save(
    iface: *mut IPersistStreamInit,
    pStm: LPSTREAM,
    fClearDirty: BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    let mut str: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut written: DWORD = 0;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%p %x)\n", This, pStm, fClearDirty);

    hres = get_doc_string((*This).doc_node, core::ptr::addr_of_mut!(str));
    if hres < 0 {
        return hres;
    }

    hres = IStream_Write(
        pStm as *mut IStream,
        str as *const core::ffi::c_void,
        strlen(str) as ULONG,
        core::ptr::addr_of_mut!(written),
    );
    if hres < 0 {
        FIXME!("Write failed: %08x\n", hres);
    }

    heap_free(str as *mut core::ffi::c_void);

    if fClearDirty != 0 {
        set_dirty(This, VARIANT_FALSE);
    }

    return S_OK;
}
unsafe extern "system" fn PersistStreamInit_GetSizeMax(
    iface: *mut IPersistStreamInit,
    pcbSize: *mut ULARGE_INTEGER,
) -> HRESULT {
    let This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistStreamInit_InitNew(iface: *mut IPersistStreamInit) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistStreamInit(iface);
    let mut mon: *mut IMoniker = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = CreateURLMoniker(
        core::ptr::null_mut(),
        core::ptr::addr_of!(about_blankW) as LPCWSTR,
        core::ptr::addr_of_mut!(mon),
    );
    if hres < 0 {
        WARN!("CreateURLMoniker failed: %08x\n", hres);
        return hres;
    }

    prepare_for_binding(This, mon, FALSE as DWORD);
    hres = set_moniker(
        (*This).window,
        mon,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        FALSE as BOOL,
    );
    if hres < 0 {
        return hres;
    }

    hres = channelbsc_load_stream(
        (*(*This).window).pending_window,
        mon,
        core::ptr::null_mut(),
    );
    IMoniker_Release(mon);
    return hres;
}

unsafe extern "C" fn impl_from_IPersistHistory(
    iface: *mut IPersistHistory,
) -> *mut HTMLDocument {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDocument, IPersistHistory_iface)) as *mut HTMLDocument
}

unsafe extern "system" fn PersistHistory_QueryInterface(iface: *mut IPersistHistory, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    return htmldoc_query_interface(This, riid, ppv);
}
unsafe extern "system" fn PersistHistory_AddRef(iface: *mut IPersistHistory) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    return htmldoc_addref(This);
}

unsafe extern "system" fn PersistHistory_Release(iface: *mut IPersistHistory) -> ULONG {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    return htmldoc_release(This);
}

unsafe extern "system" fn PersistHistory_GetClassID(iface: *mut IPersistHistory, pClassID: *mut CLSID) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    return IPersistFile_GetClassID(core::ptr::addr_of_mut!((*This).IPersistFile_iface), pClassID);
}

unsafe extern "system" fn PersistHistory_LoadHistory(
    mut iface: *mut IPersistHistory,
    mut pStream: *mut IStream,
    mut pbc: *mut IBindCtx,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    let mut str_len: ULONG = 0;
    let mut read: ULONG = 0;
    let mut uri_str: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut uri: *mut IUri = ::core::ptr::null_mut::<IUri>();
    let mut hres: HRESULT = 0;
    WINE_TRACE!("(%p)->(%p %p)\n", This, pStream, pbc);
    if (*This).window.is_null() {
        WINE_FIXME!("No current window\n");
        return E_UNEXPECTED;
    }
    if !pbc.is_null() {
        WINE_FIXME!("pbc not supported\n");
    }
    if !(*(*This).doc_obj).client.is_null() {
        let mut cmdtrg: *mut IOleCommandTarget = ::core::ptr::null_mut::<IOleCommandTarget>();
        hres = IOleClientSite_QueryInterface(
            (*(*This).doc_obj).client,
            &raw const IID_IOleCommandTarget,
            &raw mut cmdtrg as *mut *mut ::core::ffi::c_void,
        );
        if hres >= 0 {
            IOleCommandTarget_Exec(
                cmdtrg,
                &raw const CGID_ShellDocView,
                138,
                0,
                ::core::ptr::null_mut::<VARIANT>(),
                ::core::ptr::null_mut::<VARIANT>(),
            );
            IOleCommandTarget_Release(cmdtrg);
        }
    }
    hres = IStream_Read(
        pStream,
        &raw mut str_len as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ULONG>() as ULONG,
        &raw mut read,
    );
    if hres < 0 {
        return hres;
    }
    if read as usize != ::core::mem::size_of::<ULONG>() as usize {
        return E_FAIL;
    }
    uri_str = heap_alloc(
        (str_len.wrapping_add(1 as ULONG) as size_t)
            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if uri_str.is_null() {
        return E_OUTOFMEMORY;
    }
    hres = IStream_Read(
        pStream,
        uri_str as *mut ::core::ffi::c_void,
        (str_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize) as ULONG,
        &raw mut read,
    );
    if hres >= 0
        && read as usize
            != (str_len as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
    {
        hres = E_FAIL;
    }
    if hres >= 0 {
        *uri_str.offset(str_len as isize) = 0 as WCHAR;
        hres = create_uri(
            uri_str,
            0 as DWORD,
            &raw mut uri,
        );
    }
    heap_free(uri_str as *mut ::core::ffi::c_void);
    if hres < 0 {
        return hres;
    }
    hres = load_uri(
        (*This).window,
        uri,
        BINDING_FROMHIST as DWORD,
    );
    IUri_Release(uri);
    return hres;
}

unsafe extern "system" fn PersistHistory_SaveHistory(iface: *mut IPersistHistory, pStream: *mut IStream) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    let mut len: ULONG = 0;
    let mut written: ULONG = 0;
    let mut display_uri: BSTR = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    if (*This).window.is_null() || (*(*This).window).uri.is_null() {
        return E_FAIL;
    }

    /* NOTE: The format we store is *not* compatible with native MSHTML. We currently
     * store only URI of the page (as a length followed by a string) */
    hres = IUri_GetDisplayUri((*(*This).window).uri, core::ptr::addr_of_mut!(display_uri));
    if hres < 0 {
        return hres;
    }

    len = SysStringLen(display_uri) as ULONG;
    hres = IStream_Write(
        pStream,
        core::ptr::addr_of_mut!(len) as *const core::ffi::c_void,
        core::mem::size_of::<ULONG>() as ULONG,
        core::ptr::addr_of_mut!(written),
    );
    if hres >= 0 {
        hres = IStream_Write(
            pStream,
            display_uri as *const core::ffi::c_void,
            (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()) as ULONG,
            core::ptr::addr_of_mut!(written),
        );
    }
    SysFreeString(display_uri);
    return hres;
}
unsafe extern "system" fn PersistHistory_SetPositionCookie(
    iface: *mut IPersistHistory,
    dwPositioncookie: DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    WINE_FIXME!("(%p)->(%x)\n", This, dwPositioncookie);
    return E_NOTIMPL;
}

unsafe extern "system" fn PersistHistory_GetPositionCookie(
    iface: *mut IPersistHistory,
    pdwPositioncookie: *mut DWORD,
) -> HRESULT {
    let mut This: *mut HTMLDocument = impl_from_IPersistHistory(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, pdwPositioncookie);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDocument_Persist_Init(This: *mut HTMLDocument) {
    (*This).IPersistMoniker_iface.lpVtbl = core::ptr::addr_of!(PersistMonikerVtbl);
    (*This).IPersistFile_iface.lpVtbl = core::ptr::addr_of!(PersistFileVtbl);
    (*This).IMonikerProp_iface.lpVtbl = core::ptr::addr_of!(MonikerPropVtbl);
    (*This).IPersistStreamInit_iface.lpVtbl = core::ptr::addr_of!(PersistStreamInitVtbl);
    (*This).IPersistHistory_iface.lpVtbl = core::ptr::addr_of!(PersistHistoryVtbl);
}

// COM vtable tables — generated from persist.c by vtbl_gen.py
/// persist.c:636 `static const IPersistMonikerVtbl PersistMonikerVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistMonikerVtbl: IPersistMonikerVtbl = IPersistMonikerVtbl {
    QueryInterface: Some(PersistMoniker_QueryInterface),
    AddRef: Some(PersistMoniker_AddRef),
    Release: Some(PersistMoniker_Release),
    GetClassID: Some(PersistMoniker_GetClassID),
    IsDirty: Some(PersistMoniker_IsDirty),
    Load: Some(PersistMoniker_Load),
    Save: Some(PersistMoniker_Save),
    SaveCompleted: Some(PersistMoniker_SaveCompleted),
    GetCurMoniker: Some(PersistMoniker_GetCurMoniker),
};

/// persist.c:698 `static const IMonikerPropVtbl MonikerPropVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static MonikerPropVtbl: IMonikerPropVtbl = IMonikerPropVtbl {
    QueryInterface: Some(MonikerProp_QueryInterface),
    AddRef: Some(MonikerProp_AddRef),
    Release: Some(MonikerProp_Release),
    PutProperty: Some(MonikerProp_PutProperty),
};

/// persist.c:800 `static const IPersistFileVtbl PersistFileVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistFileVtbl: IPersistFileVtbl = IPersistFileVtbl {
    QueryInterface: Some(PersistFile_QueryInterface),
    AddRef: Some(PersistFile_AddRef),
    Release: Some(PersistFile_Release),
    GetClassID: Some(PersistFile_GetClassID),
    IsDirty: Some(PersistFile_IsDirty),
    Load: Some(PersistFile_Load),
    Save: Some(PersistFile_Save),
    SaveCompleted: Some(PersistFile_SaveCompleted),
    GetCurFile: Some(PersistFile_GetCurFile),
};

/// persist.c:936 `static const IPersistStreamInitVtbl PersistStreamInitVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PersistStreamInitVtbl: IPersistStreamInitVtbl = IPersistStreamInitVtbl {
    QueryInterface: Some(PersistStreamInit_QueryInterface),
    AddRef: Some(PersistStreamInit_AddRef),
    Release: Some(PersistStreamInit_Release),
    GetClassID: Some(PersistStreamInit_GetClassID),
    IsDirty: Some(PersistStreamInit_IsDirty),
    Load: Some(PersistStreamInit_Load),
    Save: Some(PersistStreamInit_Save),
    GetSizeMax: Some(PersistStreamInit_GetSizeMax),
    InitNew: Some(PersistStreamInit_InitNew),
};

/// persist.c:1078 `static const IPersistHistoryVtbl PersistHistoryVtbl`  (slot order: rust:types_amd64.rs)
pub static PersistHistoryVtbl: IPersistHistoryVtbl = IPersistHistoryVtbl {
    QueryInterface: Some(PersistHistory_QueryInterface),
    AddRef: Some(PersistHistory_AddRef),
    Release: Some(PersistHistory_Release),
    GetClassID: Some(PersistHistory_GetClassID),
    LoadHistory: Some(PersistHistory_LoadHistory),
    SaveHistory: Some(PersistHistory_SaveHistory),
    SetPositionCookie: Some(PersistHistory_SetPositionCookie),
    GetPositionCookie: Some(PersistHistory_GetPositionCookie),
};
