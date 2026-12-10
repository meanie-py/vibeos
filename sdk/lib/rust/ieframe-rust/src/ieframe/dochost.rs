use crate::ieframe::events::ConnectionPointContainer_Destroy;
use crate::ieframe::events::ConnectionPointContainer_Init;
use crate::ieframe::client::DocHost_ClientSite_Init;
use crate::ieframe::client::DocHost_ClientSite_Release;
use crate::ieframe::frame::DocHost_Frame_Init;
use crate::ieframe::iehtmlwnd::IEHTMLWindow_Init;
use crate::ieframe::shellbrowser::NewWindowManager_Init;
use crate::ieframe::events::call_sink;
use crate::ieframe::shelluihelper::create_shell_ui_helper;
use crate::ieframe::navigate::handle_navigation_error;
use crate::ieframe::navigate::notify_download_state;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut CGID_DocHostCmdPriv: GUID = _GUID {
    Data1: 0x214d4 as ::core::ffi::c_long as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut doc_view_atom: ATOM = 0 as ATOM;

pub const DOCHOST_DOCCANNAVIGATE: i32 = 0;

pub const CMDID_EXPLORER_UPDATEHISTORY: u32 = 38;

#[repr(C)]
pub struct ready_state_task_t {
    pub header: task_header_t,
    pub doc: *mut IUnknown,
    pub ready_state: READYSTATE,
}
pub type Pready_state_task_t = *mut ready_state_task_t;
#[no_mangle]
pub unsafe extern "C" fn push_dochost_task(This: *mut DocHost, task: *mut task_header_t, proc_: task_proc_t, destr: task_destr_t, send: BOOL) {
    let mut is_empty: BOOL = 0;
    (*task).proc_ = proc_;
    (*task).destr = destr;
    is_empty = list_empty(&raw mut (*This).task_queue) as BOOL;
    list_add_tail(&raw mut (*This).task_queue, &raw mut (*task).entry);
    if send != 0 {
        SendMessageW(
            (*This).frame_hwnd,
            WM_DOCHOSTTASK as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
    } else if is_empty != 0 {
        PostMessageW(
            (*This).frame_hwnd,
            WM_DOCHOSTTASK as UINT,
            0 as WPARAM,
            0 as LPARAM,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn process_dochost_tasks(This: *mut DocHost) -> LRESULT {
    let mut task: *mut task_header_t;
    while list_empty(&raw mut (*This).task_queue) == 0 {
        task = ((*This).task_queue.next as *mut u8)
            .offset(-(core::mem::offset_of!(task_header_t, entry) as isize))
            as *mut task_header_t;
        list_remove(&raw mut (*task).entry);

        (((*task).proc_).unwrap_unchecked())(This, task);
        (((*task).destr).unwrap_unchecked())(task);
    }

    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn abort_dochost_tasks(This: *mut DocHost, proc: task_proc_t) {
    let mut task: *mut task_header_t;
    let mut cursor: *mut task_header_t;

    task = ((*This).task_queue.next as *mut u8).sub(core::mem::offset_of!(task_header_t, entry)) as *mut task_header_t;
    cursor = ((*task).entry.next as *mut u8).sub(core::mem::offset_of!(task_header_t, entry)) as *mut task_header_t;
    while core::ptr::addr_of_mut!((*task).entry) != core::ptr::addr_of_mut!((*This).task_queue) {
        if !(proc.is_some() && proc != (*task).proc_) {
            list_remove(core::ptr::addr_of_mut!((*task).entry));
            ((*task).destr.unwrap_unchecked())(task as *mut _);
        }
        task = cursor;
        cursor = ((*task).entry.next as *mut u8).sub(core::mem::offset_of!(task_header_t, entry)) as *mut task_header_t;
    }
}

#[no_mangle]
pub unsafe extern "C" fn on_commandstate_change(doc_host: *mut DocHost, command: LONG, enable: BOOL) {
    TRACE!("command=%ld enable=%d\n", command, enable);
    let mut dispparams: DISPPARAMS = core::mem::zeroed();
    let mut params: [VARIANTARG; 2] = core::mem::zeroed();

    dispparams.cArgs = 2;
    dispparams.cNamedArgs = 0;
    dispparams.rgdispidNamedArgs = core::ptr::null_mut();
    dispparams.rgvarg = params.as_mut_ptr();

    V_VT!(params.as_mut_ptr()) = VT_BOOL;
    V_BOOL!(params.as_mut_ptr()) = if enable != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    V_VT!(params.as_mut_ptr().add(1)) = (VT_I4 as u16);
    V_I4!(params.as_mut_ptr().add(1)) = command;

    call_sink((*doc_host).cps.wbe2, (DISPID_COMMANDSTATECHANGE) as DISPID, &mut dispparams as *mut DISPPARAMS);

    ((*(*doc_host).container_vtbl).on_command_state_change.unwrap_unchecked())(doc_host, command, enable);
}
#[no_mangle]
pub unsafe extern "C" fn update_navigation_commands(dochost: *mut DocHost) {
    let pos: ::core::ffi::c_uint =
        if (*dochost).travellog.loading_pos == -1 {
            (*dochost).travellog.position
        } else {
            (*dochost).travellog.loading_pos as ::core::ffi::c_uint
        };

    on_commandstate_change(
        dochost,
        CSC_NAVIGATEBACK as LONG,
        (pos > 0) as ::core::ffi::c_int,
    );
    on_commandstate_change(
        dochost,
        CSC_NAVIGATEFORWARD as LONG,
        (pos < (*dochost).travellog.length) as ::core::ffi::c_int,
    );
}

unsafe extern "C" fn notif_complete(This: *mut DocHost, dispid: DISPID) {
    let mut dispparams: DISPPARAMS = core::mem::zeroed();
    let mut params: [VARIANTARG; 2] = core::mem::zeroed();
    let mut url: VARIANT = core::mem::zeroed();

    dispparams.cArgs = 2;
    dispparams.cNamedArgs = 0;
    dispparams.rgdispidNamedArgs = core::ptr::null_mut();
    dispparams.rgvarg = params.as_mut_ptr();

    V_VT!(params.as_mut_ptr()) = (VT_BYREF | (VT_VARIANT as i32)) as VARTYPE;
    V_BYREF!(params.as_mut_ptr()) = &mut url as *mut VARIANT as PVOID;

    V_VT!(params.as_mut_ptr().add(1)) = VT_DISPATCH as VARTYPE;
    V_DISPATCH!(params.as_mut_ptr().add(1)) = (*This).wb as *mut IDispatch;

    V_VT!(&mut url) = VT_BSTR as VARTYPE;
    V_BSTR!(&mut url) = SysAllocString((*This).url as *const OLECHAR);

    call_sink((*This).cps.wbe2, dispid, &mut dispparams);

    SysFreeString(V_BSTR!(&mut url));
}

unsafe extern "C" fn object_available(This: *mut DocHost) {
    TRACE!("(%p)\n", This);
    let mut hlink: *mut IHlinkTarget = core::ptr::null_mut::<IHlinkTarget>();
    let mut hres: HRESULT;

    if (*This).document.is_null() {
        WARN!("document == NULL\n");
        return;
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &raw const IID_IHlinkTarget,
        &raw mut hlink as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        hres = IHlinkTarget_Navigate(hlink, 0, core::ptr::null());
        IHlinkTarget_Release(hlink);
        if hres < 0 {
            FIXME!("Navigate failed\n");
        }
    } else {
        let mut ole_object: *mut IOleObject = core::ptr::null_mut::<IOleObject>();
        let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

        hres = IUnknown_QueryInterface(
            (*This).document,
            &raw const IID_IOleObject,
            &raw mut ole_object as *mut *mut core::ffi::c_void,
        );
        if hres < 0 {
            return;
        }

        GetClientRect((*This).hwnd, &raw mut rect);
        hres = IOleObject_DoVerb(
            ole_object,
            OLEIVERB_SHOW,
            core::ptr::null_mut(),
            &raw mut (*This).IOleClientSite_iface,
            -1,
            (*This).hwnd,
            &raw mut rect,
        );
        IOleObject_Release(ole_object);
        if hres < 0 {
            FIXME!("DoVerb failed: %08lx\n", hres);
        }
    }
}

unsafe extern "C" fn get_doc_ready_state(This: *mut DocHost, ret: *mut READYSTATE) -> HRESULT {
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: core::ptr::null_mut(),
        rgdispidNamedArgs: core::ptr::null_mut(),
        cArgs: 0,
        cNamedArgs: 0,
    };
    let mut disp: *mut IDispatch = core::ptr::null_mut();
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut var: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(
        (*This).document,
        &raw const IID_IDispatch,
        &raw mut disp as *mut *mut core::ffi::c_void,
    );
    if ((hres) < 0) {
        return hres;
    }

    hres = IDispatch_Invoke(
        disp,
        DISPID_READYSTATE as DISPID,
        &raw const IID_NULL,
        LOCALE_SYSTEM_DEFAULT,
        DISPATCH_PROPERTYGET as WORD,
        &raw mut dp,
        &raw mut var,
        &raw mut ei,
        core::ptr::null_mut(),
    );
    IDispatch_Release(disp);
    if ((hres) < 0) {
        WARN!("Invoke(DISPID_READYSTATE failed: %08lx\n", hres);
        return hres;
    }

    if V_VT!(&raw mut var) != (VT_I4 as u16) {
        WARN!("V_VT(var) = %d\n", V_VT!(&raw mut var) as i32);
        VariantClear(&raw mut var);
        return E_FAIL;
    }

    *ret = V_I4!(&raw mut var) as READYSTATE;
    S_OK
}

unsafe extern "C" fn advise_prop_notif(This: *mut DocHost, set: BOOL) {
    let mut cp_container: *mut IConnectionPointContainer = core::ptr::null_mut();
    let mut cp: *mut IConnectionPoint = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface(
        (*This).document,
        &IID_IConnectionPointContainer as *const GUID,
        &mut cp_container as *mut *mut IConnectionPointContainer as *mut *mut core::ffi::c_void,
    );
    if hres < 0 {
        return;
    }

    hres = IConnectionPointContainer_FindConnectionPoint(cp_container, &IID_IPropertyNotifySink as *const GUID, &mut cp);
    IConnectionPointContainer_Release(cp_container);
    if hres < 0 {
        return;
    }

    if set != 0 {
        hres = IConnectionPoint_Advise(
            cp,
            &mut (*This).IPropertyNotifySink_iface as *mut _ as *mut IUnknown,
            &mut (*This).prop_notif_cookie,
        );
    } else {
        hres = IConnectionPoint_Unadvise(cp, (*This).prop_notif_cookie);
    }
    IConnectionPoint_Release(cp);

    if hres >= 0 {
        (*This).is_prop_notif = set;
    }
}
#[no_mangle]
pub unsafe extern "C" fn set_doc_state(This: *mut DocHost, doc_state: READYSTATE) {
    (*This).doc_state = doc_state;
    if doc_state as u32 > (*This).ready_state as u32 {
        (*This).ready_state = doc_state;
    }
}

unsafe extern "C" fn update_ready_state(This: *mut DocHost, ready_state: READYSTATE) {
    if ready_state as u32 > READYSTATE_LOADING as u32 && (*This).travellog.loading_pos != -1 {
        WARN!("histupdate not notified\n");
        (*This).travellog.position = (*This).travellog.loading_pos as u32;
        (*This).travellog.loading_pos = -1;
    }

    if ready_state as u32 > READYSTATE_LOADING as u32 && (*This).doc_state as u32 <= READYSTATE_LOADING as u32 && (*This).browser_service.is_null() {
        notif_complete(This, DISPID_NAVIGATECOMPLETE2 as DISPID);
    }

    if ready_state as u32 == READYSTATE_COMPLETE as u32 && ((*This).doc_state as u32) < READYSTATE_COMPLETE as u32 {
        set_doc_state(This, READYSTATE_COMPLETE);
        if (*This).browser_service.is_null() {
            notif_complete(This, DISPID_DOCUMENTCOMPLETE as DISPID);
        }
    } else {
        set_doc_state(This, ready_state);
    }
}

unsafe extern "C" fn ready_state_task_destr(_task: *mut task_header_t) {
    let task: *mut ready_state_task_t = _task as *mut ready_state_task_t;
    IUnknown_Release((*task).doc);
    free(task as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn ready_state_proc(this: *mut DocHost, _task: *mut task_header_t) {
    let task: *mut ready_state_task_t = _task as *mut ready_state_task_t;
    if (*task).doc == (*this).document {
        update_ready_state(this, (*task).ready_state);
    }
}

unsafe extern "C" fn push_ready_state_task(This: *mut DocHost, ready_state: READYSTATE) {
    let task: *mut ready_state_task_t =
        malloc(core::mem::size_of::<ready_state_task_t>() as size_t) as *mut ready_state_task_t;

    IUnknown_AddRef((*This).document);
    (*task).doc = (*This).document;
    (*task).ready_state = ready_state;

    push_dochost_task(
        This,
        core::ptr::addr_of_mut!((*task).header),
        Some(ready_state_proc as unsafe extern "C" fn(*mut DocHost, *mut task_header_t)),
        Some(ready_state_task_destr as unsafe extern "C" fn(*mut task_header_t)),
        (FALSE) as BOOL,
    );
}

unsafe extern "C" fn object_available_task_destr(task: *mut task_header_t) {
    free((task).cast());
}

unsafe extern "C" fn object_available_proc(This: *mut DocHost, task: *mut task_header_t) {
    let _ = task;
    object_available(This);
}
#[no_mangle]
pub unsafe extern "C" fn dochost_object_available(This: *mut DocHost, doc: *mut IUnknown) -> HRESULT {
    let mut ready_state: READYSTATE = READYSTATE_UNINITIALIZED;
    let mut task: *mut task_header_t = core::ptr::null_mut();
    let mut oleobj: *mut IOleObject = core::ptr::null_mut();
    let mut hres: HRESULT = 0;

    IUnknown_AddRef(doc);
    (*This).document = doc;

    hres = IUnknown_QueryInterface(doc, &IID_IOleObject, &mut oleobj as *mut *mut IOleObject as *mut *mut core::ffi::c_void);
    if hres >= 0 {
        let mut clsid: CLSID = core::mem::zeroed();

        hres = IOleObject_GetUserClassID(oleobj, &mut clsid);
        if hres >= 0 {
            TRACE!(
                "Got clsid %s\n",
                if IsEqualGUID!(&clsid, &CLSID_HTMLDocument) {
                    b"CLSID_HTMLDocument\0".as_ptr() as *const core::ffi::c_char
                } else {
                    debugstr_guid(&mut clsid)
                }
            );
        }

        hres = IOleObject_SetClientSite(oleobj, &mut (*This).IOleClientSite_iface);
        if hres < 0 {
            FIXME!("SetClientSite failed: %08lx\n", hres);
        }

        IOleObject_Release(oleobj);
    } else {
    }

    /* FIXME: Call SetAdvise */

    task = malloc(core::mem::size_of::<task_header_t>()) as *mut task_header_t;
    push_dochost_task(
        This,
        task,
        Some(object_available_proc),
        Some(object_available_task_destr),
        (FALSE) as BOOL,
    );

    hres = get_doc_ready_state(This, &mut ready_state);
    if hres >= 0 {
        if ready_state == READYSTATE_COMPLETE {
            push_ready_state_task(This, READYSTATE_COMPLETE);
        }
        if ready_state != READYSTATE_COMPLETE || !(*This).doc_navigate.is_null() {
            advise_prop_notif(This, (TRUE) as BOOL);
        }
    } else if (*This).doc_navigate.is_null() {
        /* If we can't get document's ready state, there is not much we can do.
         * Assume that document is complete at this point. */
        push_ready_state_task(This, READYSTATE_COMPLETE);
    }

    S_OK
}

unsafe extern "C" fn resize_document(This: *mut DocHost, width: LONG, height: LONG) -> LRESULT {
    TRACE!("(%p)->(%ld %ld)\n", This, width, height);
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };

    if !(*This).view.is_null() {
        IOleDocumentView_SetRect((*This).view, &mut rect);
    }

    return 0;
}
unsafe extern "system" fn doc_view_proc(
    hwnd: HWND,
    msg: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
) -> LRESULT {
    let mut This: *mut DocHost;

    static wszTHIS: [u16; 5] = [0x0054u16, 0x0048, 0x0049, 0x0053, 0x0000];

    if msg == WM_CREATE {
        This = *(lParam as *mut *mut DocHost);
        SetPropW(hwnd, wszTHIS.as_ptr(), This as HANDLE);
    } else {
        This = GetPropW(hwnd, wszTHIS.as_ptr()) as *mut DocHost;
    }

    match msg {
        WM_SIZE => {
            return resize_document(
                This,
                LOWORD!(lParam as usize) as LONG,
                HIWORD!(lParam as usize) as LONG,
            );
        }
        _ => {}
    }

    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

unsafe extern "C" fn free_travellog_entry(entry: *mut travellog_entry_t) {
    if !(*entry).stream.is_null() {
        IStream_Release((*entry).stream);
        (*entry).stream = core::ptr::null_mut();
    }
    free((*entry).url as *mut core::ffi::c_void);
    (*entry).url = core::ptr::null_mut();
}

unsafe extern "C" fn get_travellog_stream(This: *mut DocHost) -> *mut IStream {
    let mut persist_history: *mut IPersistHistory = core::ptr::null_mut::<IPersistHistory>();
    let mut stream: *mut IStream = core::ptr::null_mut::<IStream>();
    let mut hres: HRESULT;

    hres = IUnknown_QueryInterface((*This).document, &raw const IID_IPersistHistory, &raw mut persist_history as *mut *mut core::ffi::c_void);
    if hres < 0 {
        return core::ptr::null_mut::<IStream>();
    }

    hres = CreateStreamOnHGlobal(core::ptr::null_mut(), (TRUE) as BOOL, &raw mut stream);
    if hres >= 0 {
        hres = IPersistHistory_SaveHistory(persist_history, stream);
    }
    IPersistHistory_Release(persist_history);
    if hres < 0 {
        IStream_Release(stream);
        return core::ptr::null_mut::<IStream>();
    }

    stream
}

unsafe extern "C" fn dump_travellog(This: *mut DocHost) {
    let mut i: u32 = 0 as u32;
    while i < (*This).travellog.length {
        TRACE!(
            "%d: %s %s\n",
            i,
            if i == (*This).travellog.position { "=>" } else { "  " },
            debugstr_w((*(*This).travellog.log.offset(i as isize)).url)
        );
        i = i.wrapping_add(1);
    }
    if i == (*This).travellog.position {
        TRACE!("%d: =>\n", i);
    }
}

unsafe extern "C" fn update_travellog(This: *mut DocHost) {
    let mut new_entry: *mut travellog_entry_t;

    static about_schemeW: [WCHAR; 6] = [0x0061u16, 0x0062, 0x006F, 0x0075, 0x0074, 0x003A];

    if !(*This).url.is_null()
        && wcsnicmp((*This).url, about_schemeW.as_ptr(), (ARRAY_SIZE!(about_schemeW)) as _) == 0
    {
        return;
    }

    if (*This).travellog.log.is_null() {
        (*This).travellog.log = malloc(
            4 * core::mem::size_of::<travellog_entry_t>(),
        ) as *mut travellog_entry_t;
        if (*This).travellog.log.is_null() {
            return;
        }

        (*This).travellog.size = 4;
    } else if (*This).travellog.size < (*This).travellog.position.wrapping_add(1) {
        let mut new_travellog: *mut travellog_entry_t;

        new_travellog = realloc(
            (*This).travellog.log as *mut core::ffi::c_void,
            ((*This).travellog.size.wrapping_mul(2) as usize)
                .wrapping_mul(core::mem::size_of::<travellog_entry_t>()),
        ) as *mut travellog_entry_t;
        if new_travellog.is_null() {
            return;
        }

        (*This).travellog.log = new_travellog;
        (*This).travellog.size = (*This).travellog.size.wrapping_mul(2);
    }

    if (*This).travellog.loading_pos == -(1) {
        while (*This).travellog.length > (*This).travellog.position {
            (*This).travellog.length = (*This).travellog.length.wrapping_sub(1);
            free_travellog_entry((*This).travellog.log.offset((*This).travellog.length as isize));
        }
    }

    new_entry = (*This).travellog.log.offset((*This).travellog.position as isize);

    (*new_entry).url = wcsdup((*This).url as *const WCHAR) as *mut WCHAR;

    if (*new_entry).url.is_null() {
        return;
    }

    (*new_entry).stream = get_travellog_stream(This);

    if (*This).travellog.loading_pos == -(1) {
        (*This).travellog.position = (*This).travellog.position.wrapping_add(1);
        (*(*This).travellog.log.offset((*This).travellog.position as isize)).stream =
            core::ptr::null_mut::<IStream>();
        (*(*This).travellog.log.offset((*This).travellog.position as isize)).url =
            core::ptr::null_mut::<WCHAR>();
    } else {
        (*This).travellog.position = (*This).travellog.loading_pos as core::ffi::c_uint;
        (*This).travellog.loading_pos = -(1);
    }
    if (*This).travellog.position > (*This).travellog.length {
        (*This).travellog.length = (*This).travellog.position;
    }

    dump_travellog(This);
}
#[no_mangle]
pub unsafe extern "C" fn create_doc_view_hwnd(This: *mut DocHost) {
    let mut rect: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    static mut wszShell_DocObject_View: [u16; 21] = [
    0x0053u16, 0x0068, 0x0065, 0x006C, 0x006C, 0x0020, 0x0044, 0x006F, 0x0063, 0x004F,
    0x0062, 0x006A, 0x0065, 0x0063, 0x0074, 0x0020, 0x0056, 0x0069, 0x0065, 0x0077,
    0x0000,
];

    if doc_view_atom == 0 {
        static mut wndclass: WNDCLASSEXW = WNDCLASSEXW {
            cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_PARENTDC,
            lpfnWndProc: Some(doc_view_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: core::ptr::null_mut(),
            hIcon: core::ptr::null_mut(),
            hCursor: core::ptr::null_mut(),
            hbrBackground: (COLOR_WINDOW + 1) as HBRUSH,
            lpszMenuName: core::ptr::null(),
            lpszClassName: core::ptr::addr_of!(wszShell_DocObject_View) as *const u16,
            hIconSm: core::ptr::null_mut(),
        };

        wndclass.hInstance = ieframe_instance;

        doc_view_atom = RegisterClassExW(core::ptr::addr_of_mut!(wndclass));
    }

    ((*(*This).container_vtbl).get_docobj_rect.unwrap_unchecked())(This, core::ptr::addr_of_mut!(rect));

    (*This).hwnd = CreateWindowExW(
        0,
        core::ptr::addr_of!(wszShell_DocObject_View) as *const u16,
        core::ptr::addr_of!(wszShell_DocObject_View) as *const u16,
        WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN | WS_TABSTOP,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        (*This).frame_hwnd,
        core::ptr::null_mut(),
        ieframe_instance,
        This as *mut core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn deactivate_document(This: *mut DocHost) {
    let mut winobj: *mut IOleInPlaceObjectWindowless = core::ptr::null_mut();
    let mut oleobj: *mut IOleObject = core::ptr::null_mut();
    let mut hlink: *mut IHlinkTarget = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*This).document.is_null() {
        return;
    }

    if !(*This).doc_navigate.is_null() {
        IUnknown_Release((*This).doc_navigate);
        (*This).doc_navigate = core::ptr::null_mut();
    }

    if (*This).is_prop_notif != 0 {
        advise_prop_notif(This, (FALSE) as BOOL);
    }

    if !(*This).view.is_null() {
        IOleDocumentView_UIActivate((*This).view, (FALSE) as BOOL);
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &IID_IOleInPlaceObjectWindowless,
        &mut winobj as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IOleInPlaceObjectWindowless_InPlaceDeactivate(winobj);
        IOleInPlaceObjectWindowless_Release(winobj);
    }

    if !(*This).view.is_null() {
        IOleDocumentView_Show((*This).view, (FALSE) as BOOL);
        IOleDocumentView_CloseView((*This).view, 0);
        IOleDocumentView_SetInPlaceSite((*This).view, core::ptr::null_mut());
        IOleDocumentView_Release((*This).view);
        (*This).view = core::ptr::null_mut();
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &IID_IOleObject,
        &mut oleobj as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IOleObject_Close(oleobj, OLECLOSE_NOSAVE);
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &IID_IHlinkTarget,
        &mut hlink as *mut _ as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IHlinkTarget_SetBrowseContext(hlink, core::ptr::null_mut());
        IHlinkTarget_Release(hlink);
    }

    if !oleobj.is_null() {
        let mut client_site: *mut IOleClientSite = core::ptr::null_mut();

        IOleObject_GetClientSite(oleobj, &mut client_site);
        if !client_site.is_null() {
            if client_site == core::ptr::addr_of_mut!((*This).IOleClientSite_iface) {
                IOleObject_SetClientSite(oleobj, core::ptr::null_mut());
            }
            IOleClientSite_Release(client_site);
        }

        IOleObject_Release(oleobj);
    }

    IUnknown_Release((*This).document);
    (*This).document = core::ptr::null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn refresh_document(This: *mut DocHost, level: *const VARIANT) -> HRESULT {
    let mut cmdtrg: *mut IOleCommandTarget = core::ptr::null_mut();
    let mut vin: VARIANT = core::mem::zeroed();
    let mut vout: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    if !level.is_null() && (V_VT!(level) != (VT_I4 as u16) || (V_I4!(level)) as u32 != REFRESH_NORMAL) {
        FIXME!("Unsupported refresh level %s\n", debugstr_variant(level));
    }

    if (*This).document.is_null() {
        return E_FAIL;
    }

    hres = IUnknown_QueryInterface((*This).document, &IID_IOleCommandTarget, &mut cmdtrg as *mut _ as *mut *mut core::ffi::c_void);
    if ((hres) < 0) {
        return hres;
    }

    V_VT!(&mut vin) = VT_EMPTY;
    V_VT!(&mut vout) = VT_EMPTY;
    hres = IOleCommandTarget_Exec(cmdtrg, core::ptr::null(), OLECMDID_REFRESH, OLECMDEXECOPT_PROMPTUSER, &mut vin, &mut vout);
    IOleCommandTarget_Release(cmdtrg);
    if ((hres) < 0) {
        return hres;
    }

    VariantClear(&mut vout);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn activate_document(This: *mut DocHost) {
    let mut oleobj: *mut IOleObject = core::ptr::null_mut();
    let mut hlink: *mut IHlinkTarget = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*This).document.is_null() {
        return;
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &raw const IID_IHlinkTarget,
        &raw mut hlink as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IHlinkTarget_Navigate(hlink, 0 as DWORD, core::ptr::null::<WCHAR>());
        IHlinkTarget_Release(hlink);
    }

    hres = IUnknown_QueryInterface(
        (*This).document,
        &raw const IID_IOleObject,
        &raw mut oleobj as *mut *mut core::ffi::c_void,
    );
    if hres >= 0 {
        IOleObject_DoVerb(
            oleobj,
            OLEIVERB_SHOW,
            core::ptr::null_mut::<tagMSG>(),
            core::ptr::null_mut::<IOleClientSite>(),
            -(1 as LONG),
            core::ptr::null_mut(),
            core::ptr::null::<RECT>(),
        );
        IOleObject_Release(oleobj);
    }

    refresh_document(This, core::ptr::null::<VARIANT>());

    if !(*This).view.is_null() {
        IOleDocumentView_UIActivate((*This).view, (TRUE) as BOOL);
    }
}
#[no_mangle]
pub unsafe extern "C" fn release_dochost_client(This: *mut DocHost) {
    if !(*This).hwnd.is_null() {
        DestroyWindow((*This).hwnd);
        (*This).hwnd = core::ptr::null_mut();
    }

    if !(*This).hostui.is_null() {
        IDocHostUIHandler_Release((*This).hostui);
        (*This).hostui = core::ptr::null_mut();
    }

    if !(*This).client_disp.is_null() {
        IDispatch_Release((*This).client_disp);
        (*This).client_disp = core::ptr::null_mut();
    }

    if !(*This).frame.is_null() {
        IOleInPlaceFrame_Release((*This).frame);
        (*This).frame = core::ptr::null_mut();
    }

    if !(*This).olecmd.is_null() {
        IOleCommandTarget_Release((*This).olecmd);
        (*This).olecmd = core::ptr::null_mut();
    }
}

unsafe extern "C" fn impl_from_IOleCommandTarget(iface: *mut IOleCommandTarget) -> *mut DocHost {
    CONTAINING_RECORD!(iface, DocHost, IOleCommandTarget_iface)
}

unsafe extern "system" fn ClOleCommandTarget_QueryInterface(
    iface: *mut IOleCommandTarget,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleCommandTarget(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn ClOleCommandTarget_AddRef(iface: *mut IOleCommandTarget) -> ULONG {
    let This: *mut DocHost = impl_from_IOleCommandTarget(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn ClOleCommandTarget_Release(iface: *mut IOleCommandTarget) -> ULONG {
    let This: *mut DocHost = impl_from_IOleCommandTarget(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn ClOleCommandTarget_QueryStatus(iface: *mut IOleCommandTarget, pguidCmdGroup: *const GUID, cCmds: ULONG, prgCmds: *mut OLECMD, pCmdText: *mut OLECMDTEXT) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleCommandTarget(iface);
    let mut i: ULONG;

    i = 0;
    while !prgCmds.is_null() && i < cCmds {
        TRACE!("unsupported command %lu (%lx)\n", (*prgCmds.offset(i as isize)).cmdID, (*prgCmds.offset(i as isize)).cmdf);
        i += 1;
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn ClOleCommandTarget_Exec(iface: *mut IOleCommandTarget, pguidCmdGroup: *const GUID, nCmdID: DWORD, nCmdexecopt: DWORD, pvaIn: *mut VARIANT, pvaOut: *mut VARIANT) -> HRESULT {
    let This: *mut DocHost = impl_from_IOleCommandTarget(iface);

    if pguidCmdGroup.is_null() {
        match nCmdID {
            OLECMDID_UPDATECOMMANDS => {
                if (*This).olecmd.is_null() {
                    return E_NOTIMPL;
                }
                return IOleCommandTarget_Exec((*This).olecmd, pguidCmdGroup, nCmdID, nCmdexecopt, pvaIn, pvaOut);
            }
            OLECMDID_SETDOWNLOADSTATE => {
                if !pvaIn.is_null() && V_VT!(pvaIn) == (VT_I4 as u16) {
                    (*This).busy = if V_I4!(pvaIn) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
                }
                if !(*This).olecmd.is_null() {
                    return IOleCommandTarget_Exec((*This).olecmd, pguidCmdGroup, nCmdID, nCmdexecopt, pvaIn, pvaOut);
                }

                if pvaIn.is_null() || V_VT!(pvaIn) != (VT_I4 as u16) {
                    return E_INVALIDARG;
                }

                notify_download_state(This, V_I4!(pvaIn));
                return S_OK;
            }
            _ => {
                TRACE!("Unimplemented cmdid %ld\n", nCmdID);
                return E_NOTIMPL;
            }
        }
    }

    if IsEqualGUID!(pguidCmdGroup, &CGID_DocHostCmdPriv) {
        match (nCmdID) as i32 {
            DOCHOST_DOCCANNAVIGATE => {
                if pvaIn.is_null() || V_VT!(pvaIn) != VT_UNKNOWN {
                    return E_INVALIDARG;
                }

                if !(*This).doc_navigate.is_null() {
                    IUnknown_Release((*This).doc_navigate);
                }
                IUnknown_AddRef(V_UNKNOWN!(pvaIn));
                (*This).doc_navigate = V_UNKNOWN!(pvaIn);
                return S_OK;
            }

            1 => {
                let mut win2: *mut IHTMLWindow2 = core::ptr::null_mut();
                let sa: *mut SAFEARRAY = V_ARRAY!(pvaIn);
                let mut status_code: VARIANT = core::mem::zeroed();
                let mut url: VARIANT = core::mem::zeroed();
                let mut htmlwindow: VARIANT = core::mem::zeroed();
                let mut ind: LONG;
                let mut hres: HRESULT;

                if V_VT!(pvaIn) != VT_ARRAY || sa.is_null() || (SafeArrayGetDim(sa) != 1) {
                    return E_INVALIDARG;
                }

                ind = 0;
                hres = SafeArrayGetElement(sa, &mut ind, &mut status_code as *mut _ as *mut core::ffi::c_void);
                if (hres < 0) || V_VT!(&mut status_code) != (VT_I4 as u16) {
                    return E_INVALIDARG;
                }

                ind = 1;
                hres = SafeArrayGetElement(sa, &mut ind, &mut url as *mut _ as *mut core::ffi::c_void);
                if (hres < 0) || V_VT!(&mut url) != (VT_BSTR as u16) {
                    return E_INVALIDARG;
                }

                ind = 3;
                hres = SafeArrayGetElement(sa, &mut ind, &mut htmlwindow as *mut _ as *mut core::ffi::c_void);
                if (hres < 0) || V_VT!(&mut htmlwindow) != VT_UNKNOWN || V_UNKNOWN!(&mut htmlwindow).is_null() {
                    return E_INVALIDARG;
                }

                hres = IUnknown_QueryInterface(V_UNKNOWN!(&mut htmlwindow), &IID_IHTMLWindow2, &mut win2 as *mut _ as *mut *mut core::ffi::c_void);
                if hres < 0 {
                    return E_INVALIDARG;
                }

                handle_navigation_error(This, V_I4!(&mut status_code), V_BSTR!(&mut url), win2);
                IHTMLWindow2_Release(win2);
                return S_OK;
            }

            _ => {
                TRACE!("unsupported command %ld of CGID_DocHostCmdPriv\n", nCmdID);
                return E_NOTIMPL;
            }
        }
    }

    if IsEqualGUID!(pguidCmdGroup, &CGID_Explorer) {
        match nCmdID {
            CMDID_EXPLORER_UPDATEHISTORY => {
                update_travellog(This);
                update_navigation_commands(This);
                return S_OK;
            }

            _ => {
                TRACE!("Unimplemented cmdid %ld of CGID_Explorer\n", nCmdID);
                return E_NOTIMPL;
            }
        }
    }

    if IsEqualGUID!(pguidCmdGroup, &CGID_ShellDocView) {
        match nCmdID {
            _ => {
                TRACE!("Unimplemented cmdid %ld of CGID_ShellDocView\n", nCmdID);
                return E_NOTIMPL;
            }
        }
    }

    if IsEqualGUID!(&CGID_DocHostCommandHandler, pguidCmdGroup) {
        if (*This).olecmd.is_null() {
            return E_NOTIMPL;
        }
        return IOleCommandTarget_Exec((*This).olecmd, pguidCmdGroup, nCmdID, nCmdexecopt, pvaIn, pvaOut);
    }

    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IDocHostUIHandler2(iface: *mut IDocHostUIHandler2) -> *mut DocHost {
    return CONTAINING_RECORD!(iface, DocHost, IDocHostUIHandler2_iface);
}

unsafe extern "system" fn DocHostUIHandler_QueryInterface(
    iface: *mut IDocHostUIHandler2,
    riid: *const GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    return IOleClientSite_QueryInterface(core::ptr::addr_of_mut!((*This).IOleClientSite_iface), riid, ppv);
}

unsafe extern "system" fn DocHostUIHandler_AddRef(iface: *mut IDocHostUIHandler2) -> ULONG {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn DocHostUIHandler_Release(iface: *mut IDocHostUIHandler2) -> ULONG {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn DocHostUIHandler_ShowContextMenu(iface: *mut IDocHostUIHandler2, dwID: DWORD, ppt: *mut POINT, pcmdtReserved: *mut IUnknown, pdispReserved: *mut IDispatch) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%ld %p %p %p)\n", This, dwID, ppt, pcmdtReserved, pdispReserved);
    let mut hres: HRESULT;

    if !(*This).hostui.is_null() {
        hres = IDocHostUIHandler_ShowContextMenu((*This).hostui, dwID, ppt, pcmdtReserved, pdispReserved);
        if hres == S_OK {
            return S_OK;
        }
    }

    E_NOTIMPL
}

unsafe extern "system" fn DocHostUIHandler_GetHostInfo(iface: *mut IDocHostUIHandler2, pInfo: *mut DOCHOSTUIINFO) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%p)\n", This, pInfo);
    let mut hres: HRESULT;

    if !(*This).hostui.is_null() {
        hres = IDocHostUIHandler_GetHostInfo((*This).hostui, pInfo);
        if ((hres) >= 0) {
            return hres;
        }
    }

    (*pInfo).dwFlags = DOCHOSTUIFLAG_DISABLE_HELP_MENU | DOCHOSTUIFLAG_OPENNEWWIN
        | DOCHOSTUIFLAG_URL_ENCODING_ENABLE_UTF8 | DOCHOSTUIFLAG_ENABLE_INPLACE_NAVIGATION
        | DOCHOSTUIFLAG_IME_ENABLE_RECONVERSION;
    return S_OK;
}

unsafe extern "system" fn DocHostUIHandler_ShowUI(iface: *mut IDocHostUIHandler2, dwID: DWORD, pActiveObject: *mut IOleInPlaceActiveObject, pCommandTarget: *mut IOleCommandTarget, pFrame: *mut IOleInPlaceFrame, pDoc: *mut IOleInPlaceUIWindow) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)->(%ld %p %p %p %p)\n", This, dwID, pActiveObject, pCommandTarget, pFrame, pDoc);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocHostUIHandler_HideUI(iface: *mut IDocHostUIHandler2) -> HRESULT {
    let mut This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocHostUIHandler_UpdateUI(iface: *mut IDocHostUIHandler2) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)\n", This);

    if (*This).hostui.is_null() {
        return S_FALSE;
    }

    return IDocHostUIHandler_UpdateUI((*This).hostui);
}

unsafe extern "system" fn DocHostUIHandler_EnableModeless(iface: *mut IDocHostUIHandler2, fEnable: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)->(%x)\n", This, fEnable);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocHostUIHandler_OnDocWindowActivate(iface: *mut IDocHostUIHandler2, fActivate: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)->(%x)\n", This, fActivate);
    E_NOTIMPL
}

unsafe extern "system" fn DocHostUIHandler_OnFrameWindowActivate(iface: *mut IDocHostUIHandler2, fActivate: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)->(%x)\n", This, fActivate);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocHostUIHandler_ResizeBorder(iface: *mut IDocHostUIHandler2, prcBorder: LPCRECT, pUIWindow: *mut IOleInPlaceUIWindow, fRameWindow: BOOL) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        FIXME!("(%p)->(%p %p %X)\n", This, prcBorder, pUIWindow, fRameWindow);
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn DocHostUIHandler_TranslateAccelerator(iface: *mut IDocHostUIHandler2, lpMsg: LPMSG, pguidCmdGroup: *const GUID, nCmdID: DWORD) -> HRESULT {
    let mut This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%p %p %ld)\n", This, lpMsg, pguidCmdGroup, nCmdID);
    let mut hr: HRESULT = S_FALSE;
    if !(*This).hostui.is_null() {
        hr = IDocHostUIHandler_TranslateAccelerator((*This).hostui, lpMsg, pguidCmdGroup, nCmdID);
    }
    return hr;
}

unsafe extern "system" fn DocHostUIHandler_GetOptionKeyPath(iface: *mut IDocHostUIHandler2, pchKey: *mut LPOLESTR, dw: DWORD) -> HRESULT {
    let mut This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%p %ld)\n", This, pchKey, dw);

    if !(*This).hostui.is_null() {
        return IDocHostUIHandler_GetOptionKeyPath((*This).hostui, pchKey, dw);
    }

    return S_OK;
}

unsafe extern "system" fn DocHostUIHandler_GetDropTarget(iface: *mut IDocHostUIHandler2, pDropTarget: *mut IDropTarget, ppDropTarget: *mut *mut IDropTarget) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocHostUIHandler_GetExternal(iface: *mut IDocHostUIHandler2, ppDispatch: *mut *mut IDispatch) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%p)\n", This, ppDispatch);

    if !(*This).hostui.is_null() {
        return IDocHostUIHandler_GetExternal((*This).hostui, ppDispatch);
    }

    if (*This).shell_ui_helper.is_null() {
        let mut hres: HRESULT;

        hres = create_shell_ui_helper(&raw mut (*This).shell_ui_helper);
        if 0 > hres {
            return hres;
        }
    }

    *ppDispatch = (*This).shell_ui_helper as *mut IDispatch;
    IDispatch_AddRef(*ppDispatch);
    return S_OK;
}
unsafe extern "system" fn DocHostUIHandler_TranslateUrl(
    iface: *mut IDocHostUIHandler2,
    dwTranslate: DWORD,
    pchURLIn: *mut OLECHAR,
    ppchURLOut: *mut *mut OLECHAR,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%ld %s %p)\n", This, dwTranslate, debugstr_w(pchURLIn), ppchURLOut);

    if !(*This).hostui.is_null() {
        return IDocHostUIHandler_TranslateUrl((*This).hostui, dwTranslate, pchURLIn, ppchURLOut);
    }

    return S_FALSE;
}

unsafe extern "system" fn DocHostUIHandler_FilterDataObject(iface: *mut IDocHostUIHandler2, pDO: *mut IDataObject, ppDORet: *mut *mut IDataObject) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    FIXME!("(%p)->(%p %p)\n", This, pDO, ppDORet);
    return E_NOTIMPL;
}

unsafe extern "system" fn DocHostUIHandler_GetOverrideKeyPath(iface: *mut IDocHostUIHandler2, pchKey: *mut LPOLESTR, dw: DWORD) -> HRESULT {
    let This: *mut DocHost = impl_from_IDocHostUIHandler2(iface);
    TRACE!("(%p)->(%p %ld)\n", This, pchKey, dw);
    let mut handler: *mut IDocHostUIHandler2 = core::ptr::null_mut();
    let mut hres: HRESULT;

    if (*This).hostui.is_null() {
        return S_OK;
    }

    hres = IDocHostUIHandler_QueryInterface((*This).hostui, &IID_IDocHostUIHandler2,
                                            &mut handler as *mut *mut IDocHostUIHandler2 as *mut *mut core::ffi::c_void);
    if ((hres) >= 0) {
        hres = IDocHostUIHandler2_GetOverrideKeyPath(handler, pchKey, dw);
        IDocHostUIHandler2_Release(handler);
        return hres;
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IPropertyNotifySink(iface: *mut IPropertyNotifySink) -> *mut DocHost {
    CONTAINING_RECORD!(iface, DocHost, IPropertyNotifySink_iface)
}

unsafe extern "system" fn PropertyNotifySink_QueryInterface(
    iface: *mut IPropertyNotifySink,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut DocHost = impl_from_IPropertyNotifySink(iface);
    return IOleClientSite_QueryInterface(&raw mut (*This).IOleClientSite_iface, riid, ppv);
}

unsafe extern "system" fn PropertyNotifySink_AddRef(iface: *mut IPropertyNotifySink) -> ULONG {
    let This: *mut DocHost = impl_from_IPropertyNotifySink(iface);
    return IOleClientSite_AddRef(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}

unsafe extern "system" fn PropertyNotifySink_Release(iface: *mut IPropertyNotifySink) -> ULONG {
    let This: *mut DocHost = impl_from_IPropertyNotifySink(iface);
    return IOleClientSite_Release(core::ptr::addr_of_mut!((*This).IOleClientSite_iface));
}
unsafe extern "system" fn PropertyNotifySink_OnChanged(iface: *mut IPropertyNotifySink, dispID: DISPID) -> HRESULT {
    let This: *mut DocHost = impl_from_IPropertyNotifySink(iface);
    TRACE!("(%p)->(%ld)\n", This, dispID);

    match dispID {
        DISPID_READYSTATE => {
            let mut ready_state: READYSTATE = Default::default();
            let mut hres: HRESULT;

            hres = get_doc_ready_state(This, &mut ready_state);
            if hres < 0 {
                return hres;
            }

            if ready_state == READYSTATE_COMPLETE && (*This).doc_navigate.is_null() {
                advise_prop_notif(This, (FALSE) as BOOL);
            }

            update_ready_state(This, ready_state);
        }
        _ => {
            FIXME!("unimplemented dispid %ld\n", dispID);
            return E_NOTIMPL;
        }
    }

    S_OK
}
unsafe extern "system" fn PropertyNotifySink_OnRequestEdit(iface: *mut IPropertyNotifySink, dispID: DISPID) -> HRESULT {
    let This: *mut DocHost = impl_from_IPropertyNotifySink(iface);
    FIXME!("(%p)->(%ld)\n", This, dispID);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn DocHost_Init(This: *mut DocHost, wb: *mut IWebBrowser2, container: *const IDocHostContainerVtbl) {
    (*This).IDocHostUIHandler2_iface.lpVtbl = &raw const DocHostUIHandler2Vtbl;
    (*This).IOleCommandTarget_iface.lpVtbl = &raw const OleCommandTargetVtbl;
    (*This).IPropertyNotifySink_iface.lpVtbl = &raw const PropertyNotifySinkVtbl;

    (*This).wb = wb;
    (*This).container_vtbl = container;

    (*This).ready_state = READYSTATE_UNINITIALIZED;
    list_init(&raw mut (*This).task_queue);

    (*This).travellog.loading_pos = -1;

    DocHost_ClientSite_Init(This);
    DocHost_Frame_Init(This);

    ConnectionPointContainer_Init(&raw mut (*This).cps, wb as *mut IUnknown);
    IEHTMLWindow_Init(This);
    NewWindowManager_Init(This);
}
#[no_mangle]
pub unsafe extern "C" fn DocHost_Release(This: *mut DocHost) {
    if !(*This).shell_ui_helper.is_null() {
        IShellUIHelper2_Release((*This).shell_ui_helper);
    }

    abort_dochost_tasks(This, None);
    release_dochost_client(This);
    DocHost_ClientSite_Release(This);

    ConnectionPointContainer_Destroy(&raw mut (*This).cps);

    while (*This).travellog.length != 0 {
        (*This).travellog.length = (*This).travellog.length.wrapping_sub(1);
        free_travellog_entry(
            (*This)
                .travellog
                .log
                .offset((*This).travellog.length as isize),
        );
    }
    free((*This).travellog.log as *mut ::core::ffi::c_void);

    free((*This).url as *mut ::core::ffi::c_void);
}

// COM vtable tables — generated from dochost.c by vtbl_gen.py
/// dochost.c:813 `static const IOleCommandTargetVtbl OleCommandTargetVtbl`  (slot order: rust:types_amd64.rs)
pub static OleCommandTargetVtbl: IOleCommandTargetVtbl = IOleCommandTargetVtbl {
    QueryInterface: Some(ClOleCommandTarget_QueryInterface),
    AddRef: Some(ClOleCommandTarget_AddRef),
    Release: Some(ClOleCommandTarget_Release),
    QueryStatus: Some(ClOleCommandTarget_QueryStatus),
    Exec: Some(ClOleCommandTarget_Exec),
};

/// dochost.c:1047 `static const IDocHostUIHandler2Vtbl DocHostUIHandler2Vtbl`  (slot order: rust:types_amd64.rs)
pub static DocHostUIHandler2Vtbl: IDocHostUIHandler2Vtbl = IDocHostUIHandler2Vtbl {
    QueryInterface: Some(DocHostUIHandler_QueryInterface),
    AddRef: Some(DocHostUIHandler_AddRef),
    Release: Some(DocHostUIHandler_Release),
    ShowContextMenu: Some(DocHostUIHandler_ShowContextMenu),
    GetHostInfo: Some(DocHostUIHandler_GetHostInfo),
    ShowUI: Some(DocHostUIHandler_ShowUI),
    HideUI: Some(DocHostUIHandler_HideUI),
    UpdateUI: Some(DocHostUIHandler_UpdateUI),
    EnableModeless: Some(DocHostUIHandler_EnableModeless),
    OnDocWindowActivate: Some(DocHostUIHandler_OnDocWindowActivate),
    OnFrameWindowActivate: Some(DocHostUIHandler_OnFrameWindowActivate),
    ResizeBorder: Some(DocHostUIHandler_ResizeBorder),
    TranslateAccelerator: Some(DocHostUIHandler_TranslateAccelerator),
    GetOptionKeyPath: Some(DocHostUIHandler_GetOptionKeyPath),
    GetDropTarget: Some(DocHostUIHandler_GetDropTarget),
    GetExternal: Some(DocHostUIHandler_GetExternal),
    TranslateUrl: Some(DocHostUIHandler_TranslateUrl),
    FilterDataObject: Some(DocHostUIHandler_FilterDataObject),
    GetOverrideKeyPath: Some(DocHostUIHandler_GetOverrideKeyPath),
};

/// dochost.c:1129 `static const IPropertyNotifySinkVtbl PropertyNotifySinkVtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static PropertyNotifySinkVtbl: IPropertyNotifySinkVtbl = IPropertyNotifySinkVtbl {
    QueryInterface: Some(PropertyNotifySink_QueryInterface),
    AddRef: Some(PropertyNotifySink_AddRef),
    Release: Some(PropertyNotifySink_Release),
    OnChanged: Some(PropertyNotifySink_OnChanged),
    OnRequestEdit: Some(PropertyNotifySink_OnRequestEdit),
};
