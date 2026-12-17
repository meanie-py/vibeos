use crate::mshtml::editor::handle_edit_event;
use crate::mshtml::editor::handle_edit_load;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut blurW: [PRUnichar; 5] = [
    'b' as i32 as PRUnichar,
    'l' as i32 as PRUnichar,
    'u' as i32 as PRUnichar,
    'r' as i32 as PRUnichar,
    0 as ::core::ffi::c_int as PRUnichar,
];

static mut focusW: [PRUnichar; 6] = [
    'f' as i32 as PRUnichar,
    'o' as i32 as PRUnichar,
    'c' as i32 as PRUnichar,
    'u' as i32 as PRUnichar,
    's' as i32 as PRUnichar,
    0 as ::core::ffi::c_int as PRUnichar,
];

static mut keypressW: [PRUnichar; 9] = [
    'k' as i32 as PRUnichar,
    'e' as i32 as PRUnichar,
    'y' as i32 as PRUnichar,
    'p' as i32 as PRUnichar,
    'r' as i32 as PRUnichar,
    'e' as i32 as PRUnichar,
    's' as i32 as PRUnichar,
    's' as i32 as PRUnichar,
    0 as ::core::ffi::c_int as PRUnichar,
];

static mut loadW: [PRUnichar; 5] = [
    'l' as i32 as PRUnichar,
    'o' as i32 as PRUnichar,
    'a' as i32 as PRUnichar,
    'd' as i32 as PRUnichar,
    0 as ::core::ffi::c_int as PRUnichar,
];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsEventListener {
    pub nsIDOMEventListener_iface: nsIDOMEventListener,
    pub This: *mut nsDocumentEventListener,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct nsDocumentEventListener {
    pub blur_listener: nsEventListener,
    pub focus_listener: nsEventListener,
    pub keypress_listener: nsEventListener,
    pub load_listener: nsEventListener,
    pub htmlevent_listener: nsEventListener,
    pub ref_: LONG,
    pub doc: *mut HTMLDocumentNode,
}
unsafe extern "C" fn release_listener(This: *mut nsDocumentEventListener) -> LONG {
    let ref_ = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as LONG;

    if ref_ == 0 {
        heap_free(This as *mut core::ffi::c_void);
    }

    ref_
}
unsafe extern "C" fn impl_from_nsIDOMEventListener(iface: *mut nsIDOMEventListener) -> *mut nsEventListener {
    (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(nsEventListener, nsIDOMEventListener_iface)
            as ULONG_PTR,
    ) as *mut nsEventListener
}
unsafe extern "system" fn nsDOMEventListener_QueryInterface(
    iface: *mut nsIDOMEventListener,
    riid: nsIIDRef,
    result: *mut *mut core::ffi::c_void,
) -> nsresult {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);

    *result = core::ptr::null_mut();

    if IsEqualGUID!(&raw const IID_nsISupports, riid) != false {
        *result = &raw mut (*This).nsIDOMEventListener_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_nsIDOMEventListener, riid) != false {
        *result = &raw mut (*This).nsIDOMEventListener_iface as *mut core::ffi::c_void;
    }

    if !(*result).is_null() {
        nsIDOMEventListener_AddRef(&raw mut (*This).nsIDOMEventListener_iface);
        return NS_OK;
    }

    return NS_NOINTERFACE;
}
unsafe extern "system" fn nsDOMEventListener_AddRef(iface: *mut nsIDOMEventListener) -> nsrefcnt {
    let mut This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*(*This).This).ref_));

    return ref_0 as nsrefcnt;
}
unsafe extern "system" fn nsDOMEventListener_Release(iface: *mut nsIDOMEventListener) -> nsrefcnt {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);

    return release_listener((*This).This) as nsrefcnt;
}
unsafe extern "C" fn is_doc_child_focus(nscontainer: *mut NSContainer) -> BOOL {
    let mut hwnd: HWND = GetFocus();
    while !hwnd.is_null() && hwnd != (*nscontainer).hwnd {
        hwnd = GetParent(hwnd);
    }
    (hwnd != core::ptr::null_mut()) as BOOL
}
unsafe extern "system" fn handle_blur(iface: *mut nsIDOMEventListener, event: *mut nsIDOMEvent) -> nsresult {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);
    let doc: *mut HTMLDocumentNode = (*(*This).This).doc;
    let mut doc_obj: *mut HTMLDocumentObj = core::ptr::null_mut();

    if doc.is_null() || (*doc).basedoc.doc_obj.is_null() {
        return NS_ERROR_FAILURE;
    }
    doc_obj = (*doc).basedoc.doc_obj;

    if (*doc_obj).focus != 0 && is_doc_child_focus((*doc_obj).nscontainer) == 0 {
        (*doc_obj).focus = (FALSE as i32);
        notif_focus(doc_obj);
    }

    return NS_OK;
}
unsafe extern "system" fn handle_focus(iface: *mut nsIDOMEventListener, event: *mut nsIDOMEvent) -> nsresult {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);
    let doc: *mut HTMLDocumentNode = (*(*This).This).doc;
    let mut doc_obj: *mut HTMLDocumentObj;
    if doc.is_null() {
        return NS_ERROR_FAILURE;
    }
    doc_obj = (*doc).basedoc.doc_obj;
    if (*doc_obj).focus == 0 {
        (*doc_obj).focus = (TRUE as i32);
        notif_focus(doc_obj);
    }
    return NS_OK;
}
unsafe extern "system" fn handle_keypress(iface: *mut nsIDOMEventListener, event: *mut nsIDOMEvent) -> nsresult {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);
    let doc: *mut HTMLDocumentNode = (*(*This).This).doc;
    let mut doc_obj: *mut HTMLDocumentObj = core::ptr::null_mut();

    if doc.is_null() {
        return NS_ERROR_FAILURE;
    }
    doc_obj = (*doc).basedoc.doc_obj;

    update_doc(&raw mut (*doc_obj).basedoc, UPDATE_UI);
    if (*doc_obj).usermode == EDITMODE {
        handle_edit_event(&raw mut (*doc_obj).basedoc, event);
    }

    return NS_OK;
}
unsafe extern "C" fn handle_docobj_load(doc: *mut HTMLDocumentObj) {
    let mut olecmd: *mut IOleCommandTarget = core::ptr::null_mut::<IOleCommandTarget>();
    let mut hres: HRESULT = 0;

    if !(*(*doc).nscontainer).editor_controller.is_null() {
        nsIController_Release((*(*doc).nscontainer).editor_controller);
        (*(*doc).nscontainer).editor_controller = core::ptr::null_mut();
    }

    if (*doc).usermode as ::core::ffi::c_uint == EDITMODE as ::core::ffi::c_uint {
        handle_edit_load(core::ptr::addr_of_mut!((*doc).basedoc));
    }

    if !(*doc).client.is_null() {
        hres = IOleClientSite_QueryInterface(
            (*doc).client,
            core::ptr::addr_of!(IID_IOleCommandTarget),
            &mut olecmd as *mut *mut IOleCommandTarget as *mut *mut ::core::ffi::c_void,
        );
        if hres < 0 {
            olecmd = core::ptr::null_mut();
        }
    }

    if (*doc).download_state != 0 {
        if !olecmd.is_null() {
            let mut progress: VARIANT = core::mem::zeroed();

            V_VT!(core::ptr::addr_of_mut!(progress)) = VT_I4 as VARTYPE;
            V_I4!(core::ptr::addr_of_mut!(progress)) = 0 as LONG;
            IOleCommandTarget_Exec(
                olecmd,
                core::ptr::null(),
                OLECMDID_SETPROGRESSPOS as DWORD,
                OLECMDEXECOPT_DONTPROMPTUSER as DWORD,
                core::ptr::addr_of_mut!(progress),
                core::ptr::null_mut(),
            );
        }

        set_download_state(doc, 0);
    }

    if !olecmd.is_null() {
        IOleCommandTarget_Exec(
            olecmd,
            core::ptr::addr_of!(CGID_ShellDocView),
            103 as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        IOleCommandTarget_Exec(
            olecmd,
            &CGID_MSHTML,
            IDM_PARSECOMPLETE as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        IOleCommandTarget_Exec(
            olecmd,
            core::ptr::null(),
            OLECMDID_HTTPEQUIV_DONE as DWORD,
            0 as DWORD,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );

        IOleCommandTarget_Release(olecmd);
    }
}
unsafe extern "system" fn handle_load(iface: *mut nsIDOMEventListener, event: *mut nsIDOMEvent) -> nsresult {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);
    let doc: *mut HTMLDocumentNode = (*(*This).This).doc;
    let mut doc_obj: *mut HTMLDocumentObj = core::ptr::null_mut();
    let mut nsres: nsresult = NS_OK;

    if doc.is_null() || (*doc).basedoc.window.is_null() {
        return NS_ERROR_FAILURE;
    }
    if !(*doc).basedoc.doc_obj.is_null() && (*(*doc).basedoc.doc_obj).basedoc.doc_node == doc {
        doc_obj = (*doc).basedoc.doc_obj;
    }

    connect_scripts((*doc).window);

    htmldoc_addref(core::ptr::addr_of_mut!((*doc).basedoc));

    if !doc_obj.is_null() {
        handle_docobj_load(doc_obj);
    }

    set_ready_state((*doc).basedoc.window, READYSTATE_COMPLETE);

    if !doc_obj.is_null() {
        if !(*doc_obj).view_sink.is_null() {
            IAdviseSink_OnViewChange((*doc_obj).view_sink, DVASPECT_CONTENT, -1);
        }

        set_statustext(doc_obj, (IDS_STATUS_DONE) as INT, core::ptr::null_mut());

        update_title(doc_obj);
    }

    if !doc_obj.is_null()
        && (*doc_obj).usermode != EDITMODE
        && !(*doc_obj).doc_object_service.is_null()
        && ((*(*doc).basedoc.window).load_flags & BINDING_REFRESH) == 0
    {
        IDocObjectService_FireDocumentComplete(
            (*doc_obj).doc_object_service,
            core::ptr::addr_of_mut!((*(*doc).basedoc.window).base.IHTMLWindow2_iface),
            0,
        );
    }

    if !(*doc).nsdoc.is_null() {
        let mut nsbody: *mut nsIDOMHTMLElement = core::ptr::null_mut();

        flush_pending_tasks((*doc).basedoc.task_magic);

        nsres = nsIDOMHTMLDocument_GetBody((*doc).nsdoc, core::ptr::addr_of_mut!(nsbody));
        if NS_SUCCEEDED!(nsres) && !nsbody.is_null() {
            fire_event(
                doc,
                EVENTID_LOAD,
                (TRUE) as BOOL,
                nsbody as *mut nsIDOMNode,
                event,
                core::ptr::addr_of_mut!((*(*doc).window).base.IDispatchEx_iface) as *mut IDispatch,
            );
            nsIDOMHTMLElement_Release(nsbody);
        }
    } else {
        ERR!(b"NULL nsdoc\n\0".as_ptr() as PCHAR);
        nsres = NS_ERROR_FAILURE;
    }

    htmldoc_release(core::ptr::addr_of_mut!((*doc).basedoc));
    return nsres;
}
unsafe extern "system" fn handle_htmlevent(iface: *mut nsIDOMEventListener, event: *mut nsIDOMEvent) -> nsresult {
    let This: *mut nsEventListener = impl_from_nsIDOMEventListener(iface);
    let doc: *mut HTMLDocumentNode = (*(*This).This).doc;
    let mut type_: *const PRUnichar = core::ptr::null();
    let mut event_target: *mut nsIDOMEventTarget = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut type_str: nsAString = core::mem::zeroed();
    let mut eid: eventid_t = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if doc.is_null() {
        WARN!(b"NULL doc\n\0".as_ptr() as PCHAR);
        return NS_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(type_str), core::ptr::null_mut());
    nsIDOMEvent_GetType(event, core::ptr::addr_of_mut!(type_str));
    nsAString_GetData(core::ptr::addr_of_mut!(type_str), core::ptr::addr_of_mut!(type_));
    eid = str_to_eid(type_ as LPCWSTR);
    nsAString_Finish(core::ptr::addr_of_mut!(type_str));

    nsres = nsIDOMEvent_GetTarget(event, core::ptr::addr_of_mut!(event_target));
    if NS_FAILED!(nsres) || event_target.is_null() {
        ERR!(b"GetEventTarget failed: %08x\n\0".as_ptr() as PCHAR, nsres);
        return NS_OK;
    }

    nsres = nsIDOMEventTarget_QueryInterface(
        event_target,
        core::ptr::addr_of!(IID_nsIDOMNode),
        core::ptr::addr_of_mut!(nsnode) as *mut *mut core::ffi::c_void,
    );
    nsIDOMEventTarget_Release(event_target);
    if NS_FAILED!(nsres) {
        ERR!(b"Could not get nsIDOMNode: %08x\n\0".as_ptr() as PCHAR, nsres);
        return NS_OK;
    }

    fire_event(
        doc,
        eid,
        (TRUE) as BOOL,
        nsnode,
        event,
        core::ptr::null_mut(),
    );

    nsIDOMNode_Release(nsnode);

    return NS_OK;
}
// nsevents.c:311 `#define EVENTLISTENER_VTBL(handler)` -- the shared IUnknown triple plus
// the per-event HandleEvent.
macro_rules! EVENTLISTENER_VTBL {
    ($handler:expr) => {
        nsIDOMEventListenerVtbl {
            QueryInterface: Some(nsDOMEventListener_QueryInterface),
            AddRef: Some(nsDOMEventListener_AddRef),
            Release: Some(nsDOMEventListener_Release),
            HandleEvent: Some($handler),
        }
    };
}

static blur_vtbl: nsIDOMEventListenerVtbl = EVENTLISTENER_VTBL!(handle_blur);
static focus_vtbl: nsIDOMEventListenerVtbl = EVENTLISTENER_VTBL!(handle_focus);
static keypress_vtbl: nsIDOMEventListenerVtbl = EVENTLISTENER_VTBL!(handle_keypress);
static load_vtbl: nsIDOMEventListenerVtbl = EVENTLISTENER_VTBL!(handle_load);
static htmlevent_vtbl: nsIDOMEventListenerVtbl = EVENTLISTENER_VTBL!(handle_htmlevent);

unsafe extern "C" fn init_event(
    target: *mut nsIDOMEventTarget,
    type_: *const PRUnichar,
    listener: *mut nsIDOMEventListener,
    capture: BOOL,
) {
    let mut type_str: nsAString = core::mem::zeroed();
    let nsres: nsresult;
    nsAString_InitDepend(&mut type_str, type_);
    nsres = nsIDOMEventTarget_AddEventListener(target, &mut type_str, listener, (capture) as cpp_bool, (FALSE) as cpp_bool, 1);
    nsAString_Finish(&mut type_str);
    if NS_FAILED!(nsres) {
        ERR!(b"AddEventTarget failed: %08x\n\0".as_ptr() as *const core::ffi::c_char, nsres);
    }
}
unsafe extern "C" fn init_listener(This: *mut nsEventListener, listener: *mut nsDocumentEventListener, vtbl: *const nsIDOMEventListenerVtbl) {
    (*This).nsIDOMEventListener_iface.lpVtbl = vtbl;
    (*This).This = listener;
}
#[no_mangle]
pub unsafe extern "C" fn add_nsevent_listener(doc: *mut HTMLDocumentNode, nsnode: *mut nsIDOMNode, type_: LPCWSTR) {
    let mut target: *mut nsIDOMEventTarget = core::ptr::null_mut();
    let mut nsres: nsresult;
    if !nsnode.is_null() {
        nsres = nsIDOMNode_QueryInterface(
            nsnode,
            &raw const IID_nsIDOMEventTarget,
            &raw mut target as *mut *mut core::ffi::c_void,
        );
    } else {
        nsres = nsIDOMWindow_QueryInterface(
            (*(*doc).basedoc.window).nswindow,
            &raw const IID_nsIDOMEventTarget,
            &raw mut target as *mut *mut core::ffi::c_void,
        );
    }
    if NS_FAILED!(nsres) {
        ERR!(b"Could not get nsIDOMEventTarget interface: %08x\n\0".as_ptr() as PCHAR, nsres);
        return;
    }
    init_event(
        target,
        type_ as *const PRUnichar,
        &raw mut (*(*doc).nsevent_listener).htmlevent_listener.nsIDOMEventListener_iface,
        (TRUE) as BOOL,
    );
    nsIDOMEventTarget_Release(target);
}
unsafe extern "C" fn detach_nslistener(doc: *mut HTMLDocumentNode, type_: *const WCHAR, listener: *mut nsEventListener, is_capture: cpp_bool) {
    let mut target: *mut nsIDOMEventTarget = core::ptr::null_mut();
    let mut type_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if (*doc).basedoc.window.is_null() {
        return;
    }

    nsres = nsIDOMWindow_QueryInterface(
        (*(*doc).basedoc.window).nswindow,
        &raw const IID_nsIDOMEventTarget,
        &raw mut target as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!(b"Could not get nsIDOMEventTarget interface: %08x\n\0".as_ptr() as PCHAR, nsres);
        return;
    }

    nsAString_InitDepend(&raw mut type_str, type_ as *const PRUnichar);
    nsres = nsIDOMEventTarget_RemoveEventListener(
        target,
        &raw mut type_str,
        &raw mut (*listener).nsIDOMEventListener_iface,
        is_capture,
    );
    nsAString_Finish(&raw mut type_str);
    nsIDOMEventTarget_Release(target);
    if NS_FAILED!(nsres) {
        ERR!(b"RemoveEventTarget failed: %08x\n\0".as_ptr() as PCHAR, nsres);
    }
}
#[no_mangle]
pub unsafe extern "C" fn detach_nsevent(doc: *mut HTMLDocumentNode, type_: *const WCHAR) {
    detach_nslistener(doc, type_, &raw mut (*(*doc).nsevent_listener).htmlevent_listener, TRUE as cpp_bool);
}
#[no_mangle]
pub unsafe extern "C" fn release_nsevents(doc: *mut HTMLDocumentNode) {
    let listener: *mut nsDocumentEventListener = ((*doc).nsevent_listener).cast();

    if listener.is_null() {
        return;
    }

    detach_nslistener(
        doc,
        &raw const blurW as *const WCHAR,
        &raw mut (*listener).blur_listener,
        (TRUE) as cpp_bool,
    );
    detach_nslistener(
        doc,
        &raw const focusW as *const WCHAR,
        &raw mut (*listener).focus_listener,
        (TRUE) as cpp_bool,
    );
    detach_nslistener(
        doc,
        &raw const keypressW as *const WCHAR,
        &raw mut (*listener).keypress_listener,
        (FALSE) as cpp_bool,
    );
    detach_nslistener(
        doc,
        &raw const loadW as *const WCHAR,
        &raw mut (*listener).load_listener,
        (TRUE) as cpp_bool,
    );

    (*listener).doc = core::ptr::null_mut::<HTMLDocumentNode>();
    release_listener(listener);
    (*doc).nsevent_listener = (core::ptr::null_mut::<nsDocumentEventListener>()).cast();
}
#[no_mangle]
pub unsafe extern "C" fn init_nsevents(doc: *mut HTMLDocumentNode) {
    let mut listener: *mut nsDocumentEventListener = core::ptr::null_mut::<nsDocumentEventListener>();
    let mut target: *mut nsIDOMEventTarget = core::ptr::null_mut::<nsIDOMEventTarget>();
    let mut nsres: nsresult = 0;

    listener = heap_alloc(core::mem::size_of::<nsDocumentEventListener>() as size_t) as *mut nsDocumentEventListener;
    if listener.is_null() {
        return;
    }

    (*listener).ref_ = 1 as LONG;
    (*listener).doc = doc;

    init_listener(&raw mut (*listener).blur_listener, listener, &raw const blur_vtbl);
    init_listener(&raw mut (*listener).focus_listener, listener, &raw const focus_vtbl);
    init_listener(&raw mut (*listener).keypress_listener, listener, &raw const keypress_vtbl);
    init_listener(&raw mut (*listener).load_listener, listener, &raw const load_vtbl);
    init_listener(&raw mut (*listener).htmlevent_listener, listener, &raw const htmlevent_vtbl);

    (*doc).nsevent_listener = (listener).cast();

    nsres = nsIDOMWindow_QueryInterface(
        (*(*doc).basedoc.window).nswindow,
        &raw const IID_nsIDOMEventTarget,
        &raw mut target as *mut *mut core::ffi::c_void,
    );
    if NS_FAILED!(nsres) {
        ERR!(b"Could not get nsIDOMEventTarget interface: %08x\n\0".as_ptr() as PCHAR, nsres);
        return;
    }

    init_event(
        target,
        &raw const blurW as *const PRUnichar,
        &raw mut (*listener).blur_listener.nsIDOMEventListener_iface,
        (TRUE) as BOOL,
    );
    init_event(
        target,
        &raw const focusW as *const PRUnichar,
        &raw mut (*listener).focus_listener.nsIDOMEventListener_iface,
        (TRUE) as BOOL,
    );
    init_event(
        target,
        &raw const keypressW as *const PRUnichar,
        &raw mut (*listener).keypress_listener.nsIDOMEventListener_iface,
        (FALSE) as BOOL,
    );
    init_event(
        target,
        &raw const loadW as *const PRUnichar,
        &raw mut (*listener).load_listener.nsIDOMEventListener_iface,
        (TRUE) as BOOL,
    );

    nsIDOMEventTarget_Release(target);
}
