use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLTitleElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLTitleElement_tid,
    NULL_tid,
];

static mut HTMLTitleElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLTitleElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLTitleElement_iface_tids as *const tid_t,
    }
};

static mut HTMLHeadElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLHeadElement_tid,
    NULL_tid,
];

static mut HTMLHeadElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLHeadElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLHeadElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLTitleElement {
    pub element: HTMLElement,
    pub IHTMLTitleElement_iface: IHTMLTitleElement,
}
pub type PHTMLTitleElement = *mut HTMLTitleElement;

#[repr(C)]
pub struct HTMLHeadElement {
    pub element: HTMLElement,
    pub IHTMLHeadElement_iface: IHTMLHeadElement,
}
pub type PHTMLHeadElement = *mut HTMLHeadElement;

static HTMLHeadElement_put_profile_NOTE: () = ();

unsafe extern "system" fn HTMLTitleElement_QueryInterface(iface: *mut IHTMLTitleElement, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLTitleElement_AddRef(iface: *mut IHTMLTitleElement) -> ULONG {
    let This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTitleElement_Release(iface: *mut IHTMLTitleElement) -> ULONG {
    let This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTitleElement_GetTypeInfoCount(iface: *mut IHTMLTitleElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTitleElement_GetTypeInfo(iface: *mut IHTMLTitleElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLTitleElement_GetIDsOfNames(iface: *mut IHTMLTitleElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLTitleElement_Invoke(iface: *mut IHTMLTitleElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLTitleElement_put_text(iface: *mut IHTMLTitleElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlhead.c\0".as_ptr() as *const i8,
            b"HTMLTitleElement_put_text\0".as_ptr() as *const i8,
            92i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTitleElement_get_text(iface: *mut IHTMLTitleElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLTitleElement = impl_from_IHTMLTitleElement(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLTitleElement_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLTitleElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTitleElement, element.node)) as *mut HTMLTitleElement
}

unsafe extern "C" fn HTMLTitleElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLTitleElement = HTMLTitleElement_from_HTMLDOMNode(iface);

    if IsEqualGUID(&raw const IID_IHTMLTitleElement, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLTitleElement_iface as *mut ::core::ffi::c_void;
    } else {
        return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLTitleElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLTitleElement = HTMLTitleElement_from_HTMLDOMNode(iface);
    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTitleElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLTitleElement;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLTitleElement>() as usize) as *mut HTMLTitleElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLTitleElement_iface.lpVtbl = core::ptr::addr_of!(HTMLTitleElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLTitleElementImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLTitleElement_dispex));

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLHeadElement(
    iface: *mut IHTMLHeadElement,
) -> *mut HTMLHeadElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLHeadElement, IHTMLHeadElement_iface)) as *mut HTMLHeadElement
}

unsafe extern "system" fn HTMLHeadElement_QueryInterface(
    iface: *mut IHTMLHeadElement,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}
unsafe extern "system" fn HTMLHeadElement_AddRef(iface: *mut IHTMLHeadElement) -> ULONG {
    let mut This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLHeadElement_Release(iface: *mut IHTMLHeadElement) -> ULONG {
    let This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLHeadElement_GetTypeInfoCount(
    mut iface: *mut IHTMLHeadElement,
    mut pctinfo: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IDispatchEx_GetTypeInfoCount(
        &raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface,
        pctinfo,
    );
}

unsafe extern "system" fn HTMLHeadElement_GetTypeInfo(iface: *mut IHTMLHeadElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLHeadElement_GetIDsOfNames(
    iface: *mut IHTMLHeadElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLHeadElement_Invoke(
    iface: *mut IHTMLHeadElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);

    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn HTMLHeadElement_put_profile(iface: *mut IHTMLHeadElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlhead.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLHeadElement_put_profile\0" as *const u8 as *const ::core::ffi::c_char,
            252 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLHeadElement_get_profile(
    iface: *mut IHTMLHeadElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLHeadElement = impl_from_IHTMLHeadElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlhead.c\0"
                as *const u8 as *const i8,
            b"HTMLHeadElement_get_profile\0" as *const u8 as *const i8,
            259 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLHeadElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLHeadElement, element.node)) as *mut HTMLHeadElement
}

unsafe extern "C" fn HTMLHeadElement_QI(iface: *mut HTMLDOMNode, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLHeadElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLHeadElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLHeadElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLHeadElement_destructor(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLHeadElement = impl_from_HTMLDOMNode(iface);

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLHeadElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLHeadElement = core::ptr::null_mut();

    ret = heap_alloc_zero(core::mem::size_of::<HTMLHeadElement>()) as *mut HTMLHeadElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLHeadElement_iface.lpVtbl = core::ptr::addr_of!(HTMLHeadElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLHeadElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLHeadElement_dispex),
    );

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlhead.c by vtbl_gen.py
/// htmlhead.c:103 `static const IHTMLTitleElementVtbl HTMLTitleElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTitleElementVtbl: IHTMLTitleElementVtbl = IHTMLTitleElementVtbl {
    QueryInterface: Some(HTMLTitleElement_QueryInterface),
    AddRef: Some(HTMLTitleElement_AddRef),
    Release: Some(HTMLTitleElement_Release),
    GetTypeInfoCount: Some(HTMLTitleElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTitleElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTitleElement_GetIDsOfNames),
    Invoke: Some(HTMLTitleElement_Invoke),
    put_text: Some(HTMLTitleElement_put_text),
    get_text: Some(HTMLTitleElement_get_text),
};

/// htmlhead.c:142 `static const NodeImplVtbl HTMLTitleElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTitleElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLTitleElement_QI),
    destructor: Some(HTMLTitleElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: None,
    unlink: None,
    is_text_edit: None,
};

/// htmlhead.c:263 `static const IHTMLHeadElementVtbl HTMLHeadElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLHeadElementVtbl: IHTMLHeadElementVtbl = IHTMLHeadElementVtbl {
    QueryInterface: Some(HTMLHeadElement_QueryInterface),
    AddRef: Some(HTMLHeadElement_AddRef),
    Release: Some(HTMLHeadElement_Release),
    GetTypeInfoCount: Some(HTMLHeadElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLHeadElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLHeadElement_GetIDsOfNames),
    Invoke: Some(HTMLHeadElement_Invoke),
    put_profile: Some(HTMLHeadElement_put_profile),
    get_profile: Some(HTMLHeadElement_get_profile),
};

/// htmlhead.c:302 `static const NodeImplVtbl HTMLHeadElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLHeadElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLHeadElement_QI),
    destructor: Some(HTMLHeadElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: None,
    unlink: None,
    is_text_edit: None,
};
