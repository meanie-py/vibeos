use crate::mshtml::htmlnode::HTMLDOMNode_Init;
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

extern "C" {
    static __wine_dbch___default: *mut __wine_debug_channel;
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLCommentElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLCommentElement_tid,
    NULL_tid,
];

static mut HTMLCommentElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLCommentElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLCommentElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
#[allow(non_snake_case)]
pub struct HTMLCommentElement {
    pub element: HTMLElement,
    pub IHTMLCommentElement_iface: IHTMLCommentElement,
}

unsafe extern "system" fn HTMLCommentElement_QueryInterface(iface: *mut IHTMLCommentElement, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLCommentElement_AddRef(iface: *mut IHTMLCommentElement) -> ULONG {
    let This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLCommentElement_Release(iface: *mut IHTMLCommentElement) -> ULONG {
    let This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLCommentElement_GetTypeInfoCount(iface: *mut IHTMLCommentElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLCommentElement_GetTypeInfo(iface: *mut IHTMLCommentElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLCommentElement_GetIDsOfNames(iface: *mut IHTMLCommentElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLCommentElement_Invoke(iface: *mut IHTMLCommentElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLCommentElement_put_text(iface: *mut IHTMLCommentElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcomment.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCommentElement_put_text\0" as *const u8 as *const ::core::ffi::c_char,
            88 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLCommentElement_get_text(iface: *mut IHTMLCommentElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return IHTMLElement_get_outerHTML(core::ptr::addr_of_mut!((*This).element.IHTMLElement_iface), p);
}

unsafe extern "system" fn HTMLCommentElement_put_atomic(iface: *mut IHTMLCommentElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    DPRINT1!("(%p)->(%d)\n", This, v);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLCommentElement_get_atomic(iface: *mut IHTMLCommentElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLCommentElement = impl_from_IHTMLCommentElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlcomment.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLCommentElement_get_atomic\0" as *const u8 as *const ::core::ffi::c_char,
            111 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLCommentElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLCommentElement, element.node)) as *mut HTMLCommentElement
}

unsafe extern "C" fn HTMLCommentElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLCommentElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLCommentElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLCommentElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLCommentElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLCommentElement = impl_from_HTMLDOMNode(iface);

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLCommentElement_Create(doc: *mut HTMLDocumentNode, nsnode: *mut nsIDOMNode, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLCommentElement;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLCommentElement>() as usize) as *mut HTMLCommentElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLCommentElementImplVtbl);
    (*ret).IHTMLCommentElement_iface.lpVtbl = core::ptr::addr_of!(HTMLCommentElementVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, core::ptr::null_mut(), core::ptr::addr_of_mut!(HTMLCommentElement_dispex));
    HTMLDOMNode_Init(doc, core::ptr::addr_of_mut!((*ret).element.node), nsnode);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlcomment.c by vtbl_gen.py
/// htmlcomment.c:115 `static const IHTMLCommentElementVtbl HTMLCommentElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLCommentElementVtbl: IHTMLCommentElementVtbl = IHTMLCommentElementVtbl {
    QueryInterface: Some(HTMLCommentElement_QueryInterface),
    AddRef: Some(HTMLCommentElement_AddRef),
    Release: Some(HTMLCommentElement_Release),
    GetTypeInfoCount: Some(HTMLCommentElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLCommentElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLCommentElement_GetIDsOfNames),
    Invoke: Some(HTMLCommentElement_Invoke),
    put_text: Some(HTMLCommentElement_put_text),
    get_text: Some(HTMLCommentElement_get_text),
    put_atomic: Some(HTMLCommentElement_put_atomic),
    get_atomic: Some(HTMLCommentElement_get_atomic),
};

/// htmlcomment.c:158 `static const NodeImplVtbl HTMLCommentElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLCommentElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLCommentElement_QI),
    destructor: Some(HTMLCommentElement_destructor),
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
