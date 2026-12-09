use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLStyleElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLStyleElement_tid,
    NULL_tid,
];

static mut HTMLStyleElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLStyleElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLStyleElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct HTMLStyleElement {
    pub element: HTMLElement,
    pub IHTMLStyleElement_iface: IHTMLStyleElement,
    pub nsstyle: *mut nsIDOMHTMLStyleElement,
    pub style_sheet: *mut IHTMLStyleSheet,
}

unsafe extern "system" fn HTMLStyleElement_QueryInterface(
    iface: *mut IHTMLStyleElement,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLStyleElement_AddRef(iface: *mut IHTMLStyleElement) -> ULONG {
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLStyleElement_Release(iface: *mut IHTMLStyleElement) -> ULONG {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLStyleElement_GetTypeInfoCount(iface: *mut IHTMLStyleElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLStyleElement_GetTypeInfo(iface: *mut IHTMLStyleElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLStyleElement_GetIDsOfNames(iface: *mut IHTMLStyleElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLStyleElement_Invoke(iface: *mut IHTMLStyleElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface,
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

unsafe extern "system" fn HTMLStyleElement_put_type(iface: *mut IHTMLStyleElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    let mut type_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(type_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLStyleElement_SetType((*This).nsstyle, core::ptr::addr_of_mut!(type_str));
    nsAString_Finish(core::ptr::addr_of_mut!(type_str));
    if NS_FAILED!(nsres) {
        ERR!("SetType failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLStyleElement_get_type(
    iface: *mut IHTMLStyleElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    WINE_TRACE!("(%p)->(%p)\n", This, p);

    nsAString_Init(&mut nsstr, core::ptr::null::<u16>());
    nsres = nsIDOMHTMLStyleElement_GetType((*This).nsstyle, &mut nsstr);
    return return_nsstr(nsres, &mut nsstr, p);
}

unsafe extern "system" fn HTMLStyleElement_get_readyState(iface: *mut IHTMLStyleElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyleElement_put_onreadystatechange(
    mut iface: *mut IHTMLStyleElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_get_onreadystatechange(
    iface: *mut IHTMLStyleElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_put_onload(
    iface: *mut IHTMLStyleElement,
    v: VARIANT,
) -> HRESULT {
    let mut v = v;
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLStyleElement_get_onload(iface: *mut IHTMLStyleElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_put_onerror(iface: *mut IHTMLStyleElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_get_onerror(iface: *mut IHTMLStyleElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_get_styleSheet(iface: *mut IHTMLStyleElement, p: *mut *mut IHTMLStyleSheet) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    WINE_TRACE!("(%p)->(%p)\n", This, p);

    if (*This).nsstyle.is_null() {
        return E_FAIL;
    }

    if (*This).style_sheet.is_null() {
        let mut ss: *mut nsIDOMStyleSheet = core::ptr::null_mut::<nsIDOMStyleSheet>();
        let mut nsres: nsresult = 0;

        nsres = nsIDOMHTMLStyleElement_GetDOMStyleSheet((*This).nsstyle, core::ptr::addr_of_mut!(ss));
        assert(nsres == NS_OK);

        if !ss.is_null() {
            (*This).style_sheet = HTMLStyleSheet_Create(ss);
            nsIDOMStyleSheet_Release(ss);
            if (*This).style_sheet.is_null() {
                return E_OUTOFMEMORY;
            }
        }
    }

    if !(*This).style_sheet.is_null() {
        IHTMLStyleSheet_AddRef((*This).style_sheet);
    }
    *p = (*This).style_sheet;
    return S_OK;
}

unsafe extern "system" fn HTMLStyleElement_put_disabled(iface: *mut IHTMLStyleElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    FIXME!("(%p)->(%x)\n", This, v as i32);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_get_disabled(iface: *mut IHTMLStyleElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLStyleElement_put_media(iface: *mut IHTMLStyleElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    let mut media_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(media_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLStyleElement_SetMedia((*This).nsstyle, core::ptr::addr_of_mut!(media_str));
    nsAString_Finish(core::ptr::addr_of_mut!(media_str));
    if NS_FAILED!(nsres) {
        ERR!("SetMedia failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLStyleElement_get_media(iface: *mut IHTMLStyleElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLStyleElement = impl_from_IHTMLStyleElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(&mut nsstr as *mut nsAString, core::ptr::null());
    nsres = nsIDOMHTMLStyleElement_GetMedia((*This).nsstyle, &mut nsstr as *mut nsAString);
    return return_nsstr(nsres, &mut nsstr as *mut nsAString, p);
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLStyleElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleElement, element.node)) as *mut HTMLStyleElement
}

unsafe extern "C" fn HTMLStyleElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLStyleElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID!(&raw const IID_IUnknown, riid) {
        WINE_TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = &raw mut (*This).IHTMLStyleElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IDispatch, riid) {
        WINE_TRACE!("(%p)->(IID_IDispatch %p)\n", This, ppv);
        *ppv = &raw mut (*This).IHTMLStyleElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&raw const IID_IHTMLStyleElement, riid) {
        WINE_TRACE!("(%p)->(IID_IHTMLStyleElement %p)\n", This, ppv);
        *ppv = &raw mut (*This).IHTMLStyleElement_iface as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLStyleElement_destructor(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLStyleElement = impl_from_HTMLDOMNode(iface);

    if !(*This).style_sheet.is_null() {
        IHTMLStyleSheet_Release((*This).style_sheet);
        (*This).style_sheet = core::ptr::null_mut();
    }

    HTMLElement_destructor(iface);
}

unsafe extern "C" fn HTMLStyleElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let mut This: *mut HTMLStyleElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsstyle.is_null() {
        (note_cc_edge.unwrap_unchecked())((*This).nsstyle as *mut nsISupports, b"This->nsstyle\0".as_ptr() as *const ::core::ffi::c_char, cb);
    }
}

unsafe extern "C" fn HTMLStyleElement_unlink(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLStyleElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsstyle.is_null() {
        let mut nsstyle: *mut nsIDOMHTMLStyleElement = (*This).nsstyle;

        (*This).nsstyle = core::ptr::null_mut();
        nsIDOMHTMLStyleElement_Release(nsstyle);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLStyleElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLStyleElement = core::ptr::null_mut();
    let mut nsres: nsresult;
    ret = heap_alloc_zero(core::mem::size_of::<HTMLStyleElement>()) as *mut HTMLStyleElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLStyleElement_iface.lpVtbl = core::ptr::addr_of!(HTMLStyleElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLStyleElementImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLStyleElement_dispex));

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLStyleElement), core::ptr::addr_of_mut!((*ret).nsstyle) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlstyleelem.c by vtbl_gen.py
/// htmlstyleelem.c:245 `static const IHTMLStyleElementVtbl HTMLStyleElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLStyleElementVtbl: IHTMLStyleElementVtbl = IHTMLStyleElementVtbl {
    QueryInterface: Some(HTMLStyleElement_QueryInterface),
    AddRef: Some(HTMLStyleElement_AddRef),
    Release: Some(HTMLStyleElement_Release),
    GetTypeInfoCount: Some(HTMLStyleElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLStyleElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLStyleElement_GetIDsOfNames),
    Invoke: Some(HTMLStyleElement_Invoke),
    put_type: Some(HTMLStyleElement_put_type),
    get_type: Some(HTMLStyleElement_get_type),
    get_readyState: Some(HTMLStyleElement_get_readyState),
    put_onreadystatechange: Some(HTMLStyleElement_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLStyleElement_get_onreadystatechange),
    put_onload: Some(HTMLStyleElement_put_onload),
    get_onload: Some(HTMLStyleElement_get_onload),
    put_onerror: Some(HTMLStyleElement_put_onerror),
    get_onerror: Some(HTMLStyleElement_get_onerror),
    get_styleSheet: Some(HTMLStyleElement_get_styleSheet),
    put_disabled: Some(HTMLStyleElement_put_disabled),
    get_disabled: Some(HTMLStyleElement_get_disabled),
    put_media: Some(HTMLStyleElement_put_media),
    get_media: Some(HTMLStyleElement_get_media),
};

/// htmlstyleelem.c:327 `static const NodeImplVtbl HTMLStyleElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static mut HTMLStyleElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLStyleElement_QI),
    destructor: Some(HTMLStyleElement_destructor),
    cpc_entries: (HTMLElement_cpc).as_ptr(),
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
    traverse: Some(HTMLStyleElement_traverse),
    unlink: Some(HTMLStyleElement_unlink),
    is_text_edit: None,
};

unsafe fn impl_from_IHTMLStyleElement(iface: *mut IHTMLStyleElement) -> *mut HTMLStyleElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLStyleElement, IHTMLStyleElement_iface)) as *mut HTMLStyleElement
}
