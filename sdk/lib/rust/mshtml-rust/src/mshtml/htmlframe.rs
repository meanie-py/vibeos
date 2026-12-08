use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlwindow::search_window_props;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLFrameElement_iface_tids: [tid_t; 10] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLFrameBase_tid,
    IHTMLFrameBase2_tid,
    IHTMLFrameElement3_tid,
    NULL_tid,
];

static mut HTMLFrameElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLFrameElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLFrameElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLFrameElement {
    pub framebase: HTMLFrameBase,
    pub IHTMLFrameElement3_iface: IHTMLFrameElement3,
}

pub type PHTMLFrameElement = *mut HTMLFrameElement;

unsafe extern "system" fn HTMLFrameElement3_QueryInterface(iface: *mut IHTMLFrameElement3, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).framebase.element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLFrameElement3_AddRef(iface: *mut IHTMLFrameElement3) -> ULONG {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).framebase.element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLFrameElement3_Release(iface: *mut IHTMLFrameElement3) -> ULONG {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).framebase.element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLFrameElement3_GetTypeInfoCount(iface: *mut IHTMLFrameElement3, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    return IDispatchEx_GetTypeInfoCount(
        &raw mut (*This)
            .framebase
            .element
            .node
            .event_target
            .dispex
            .IDispatchEx_iface,
        pctinfo,
    );
}
unsafe extern "system" fn HTMLFrameElement3_GetTypeInfo(iface: *mut IHTMLFrameElement3, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).framebase.element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLFrameElement3_GetIDsOfNames(iface: *mut IHTMLFrameElement3, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).framebase.element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}
unsafe extern "system" fn HTMLFrameElement3_Invoke(
    iface: *mut IHTMLFrameElement3,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).framebase.element.node.event_target.dispex.IDispatchEx_iface),
        dispIdMember,
        riid,
        lcid,
        wFlags,
        pDispParams,
        pVarResult,
        pExcepInfo,
        puArgErr,
    );
}

unsafe extern "system" fn HTMLFrameElement3_get_contentDocument(iface: *mut IHTMLFrameElement3, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    let mut doc: *mut IHTMLDocument2 = core::ptr::null_mut();
    let mut hres: HRESULT;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframe.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameElement3_get_contentDocument\0" as *const u8 as *const ::core::ffi::c_char,
            91 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    if (*This).framebase.content_window.is_null() {
        if ((*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlframe.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLFrameElement3_get_contentDocument\0" as *const u8
                    as *const ::core::ffi::c_char,
                94 as ::core::ffi::c_int,
                b"NULL window\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_FAIL;
    }
    hres = IHTMLWindow2_get_document(
        core::ptr::addr_of_mut!((*(*This).framebase.content_window).base.IHTMLWindow2_iface),
        core::ptr::addr_of_mut!(doc),
    );
    if hres < 0 {
        return hres;
    }
    *p = if !doc.is_null() {
        doc as *mut IDispatch
    } else {
        core::ptr::null_mut()
    };
    return S_OK;
}

unsafe extern "system" fn HTMLFrameElement3_put_src(
    mut iface: *mut IHTMLFrameElement3,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframe.c\0"
                as *const u8 as *const i8,
            b"HTMLFrameElement3_put_src\0" as *const u8 as *const i8,
            109 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameElement3_get_src(iface: *mut IHTMLFrameElement3, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameElement3_put_longDesc(
    iface: *mut IHTMLFrameElement3,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframe.c\0"
                as *const u8 as *const i8,
            b"HTMLFrameElement3_put_longDesc\0" as *const u8 as *const i8,
            123 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameElement3_get_longDesc(iface: *mut IHTMLFrameElement3, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    if (*__wine_dbch___default).flags as i32 & (1 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframe.c\0".as_ptr() as *const i8,
            b"HTMLFrameElement3_get_longDesc\0".as_ptr() as *const i8,
            130i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFrameElement3_put_frameBorder(
    mut iface: *mut IHTMLFrameElement3,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframe.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameElement3_put_frameBorder\0" as *const u8 as *const ::core::ffi::c_char,
            137 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFrameElement3_get_frameBorder(
    mut iface: *mut IHTMLFrameElement3,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_IHTMLFrameElement3(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlframe.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFrameElement3_get_frameBorder\0" as *const u8 as *const ::core::ffi::c_char,
            144 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLFrameElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFrameElement, framebase.element.node)) as *mut HTMLFrameElement
}

unsafe extern "C" fn HTMLFrameElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);
    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLFrameElement3), riid) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmlframe.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLFrameElement_QI\0" as *const u8 as *const core::ffi::c_char,
                175 as core::ffi::c_int,
                b"(%p)->(IID_IHTMLFrameElement3 %p)\n\0" as *const u8
                    as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFrameElement3_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLFrameBase_QI(core::ptr::addr_of_mut!((*This).framebase), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLFrameElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    HTMLFrameBase_destructor(core::ptr::addr_of_mut!((*This).framebase));
}

unsafe extern "C" fn HTMLFrameElement_get_document(iface: *mut HTMLDOMNode, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    if (*This).framebase.content_window.is_null()
        || (*(*(*This).framebase.content_window).base.inner_window).doc.is_null()
    {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    *p = core::ptr::addr_of_mut!((*(*(*(*This).framebase.content_window).base.inner_window).doc).basedoc.IHTMLDocument2_iface) as *mut IDispatch;
    IDispatch_AddRef(*p);
    return S_OK;
}

unsafe extern "C" fn HTMLFrameElement_get_readystate(iface: *mut HTMLDOMNode, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    return IHTMLFrameBase2_get_readyState(core::ptr::addr_of_mut!((*This).framebase.IHTMLFrameBase2_iface), p);
}

unsafe extern "C" fn HTMLFrameElement_get_dispid(
    iface: *mut HTMLDOMNode,
    name: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    if (*This).framebase.content_window.is_null() {
        return DISP_E_UNKNOWNNAME;
    }

    return search_window_props(
        (*(*This).framebase.content_window).base.inner_window,
        name,
        grfdex,
        pid,
    );
}

unsafe extern "C" fn HTMLFrameElement_invoke(iface: *mut HTMLDOMNode, id: DISPID, lcid: LCID, flags: WORD, params: *mut DISPPARAMS, res: *mut VARIANT, ei: *mut EXCEPINFO, caller: *mut IServiceProvider) -> HRESULT {
    let mut This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    if (*This).framebase.content_window.is_null() {
        ERR!("no content window to invoke on\n");
        return E_FAIL;
    }

    return IDispatchEx_InvokeEx(
        core::ptr::addr_of_mut!((*(*This).framebase.content_window).base.IDispatchEx_iface),
        id,
        lcid,
        flags,
        params,
        res,
        ei,
        caller,
    );
}

unsafe extern "C" fn HTMLFrameElement_bind_to_tree(iface: *mut HTMLDOMNode) -> HRESULT {
    let This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);
    let mut nsdoc: *mut nsIDOMDocument = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsIDOMHTMLFrameElement_GetContentDocument((*This).framebase.nsframe, core::ptr::addr_of_mut!(nsdoc));
    if NS_FAILED(nsres) || nsdoc.is_null() {
        ERR!("GetContentDocument failed: %08x\n", nsres);
        return E_FAIL;
    }

    hres = set_frame_doc(core::ptr::addr_of_mut!((*This).framebase), nsdoc);
    nsIDOMDocument_Release(nsdoc);
    return hres;
}

unsafe extern "C" fn HTMLFrameElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let mut This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    if !(*This).framebase.nsframe.is_null() {
        note_cc_edge(
            (*This).framebase.nsframe as *mut nsISupports,
            b"This->nsframe\0".as_ptr() as *const ::core::ffi::c_char,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLFrameElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLFrameElement = impl_from_HTMLDOMNode(iface);

    if !(*This).framebase.nsframe.is_null() {
        let nsframe: *mut nsIDOMHTMLFrameElement = (*This).framebase.nsframe;

        (*This).framebase.nsframe = core::ptr::null_mut();
        nsIDOMHTMLFrameElement_Release(nsframe);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLFrameElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLFrameElement = core::ptr::null_mut();

    ret = heap_alloc_zero(core::mem::size_of::<HTMLFrameElement>()) as *mut HTMLFrameElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).framebase.element.node.vtbl = core::ptr::addr_of!(HTMLFrameElementImplVtbl);
    (*ret).IHTMLFrameElement3_iface.lpVtbl = core::ptr::addr_of!(HTMLFrameElement3Vtbl);

    HTMLFrameBase_Init(
        core::ptr::addr_of_mut!((*ret).framebase),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLFrameElement_dispex),
    );

    *elem = core::ptr::addr_of_mut!((*ret).framebase.element);
    return S_OK;
}

// COM vtable tables — generated from htmlframe.c by vtbl_gen.py
/// htmlframe.c:148 `static const IHTMLFrameElement3Vtbl HTMLFrameElement3Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFrameElement3Vtbl: IHTMLFrameElement3Vtbl = IHTMLFrameElement3Vtbl {
    QueryInterface: Some(HTMLFrameElement3_QueryInterface),
    AddRef: Some(HTMLFrameElement3_AddRef),
    Release: Some(HTMLFrameElement3_Release),
    GetTypeInfoCount: Some(HTMLFrameElement3_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLFrameElement3_GetTypeInfo),
    GetIDsOfNames: Some(HTMLFrameElement3_GetIDsOfNames),
    Invoke: Some(HTMLFrameElement3_Invoke),
    get_contentDocument: Some(HTMLFrameElement3_get_contentDocument),
    put_src: Some(HTMLFrameElement3_put_src),
    get_src: Some(HTMLFrameElement3_get_src),
    put_longDesc: Some(HTMLFrameElement3_put_longDesc),
    get_longDesc: Some(HTMLFrameElement3_get_longDesc),
    put_frameBorder: Some(HTMLFrameElement3_put_frameBorder),
    get_frameBorder: Some(HTMLFrameElement3_get_frameBorder),
};

/// htmlframe.c:276 `static const NodeImplVtbl HTMLFrameElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFrameElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLFrameElement_QI),
    destructor: Some(HTMLFrameElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: Some(HTMLFrameElement_get_document),
    get_readystate: Some(HTMLFrameElement_get_readystate),
    get_dispid: Some(HTMLFrameElement_get_dispid),
    invoke: Some(HTMLFrameElement_invoke),
    bind_to_tree: Some(HTMLFrameElement_bind_to_tree),
    traverse: Some(HTMLFrameElement_traverse),
    unlink: Some(HTMLFrameElement_unlink),
    is_text_edit: None,
};
