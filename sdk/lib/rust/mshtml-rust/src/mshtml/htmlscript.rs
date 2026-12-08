use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlnode::get_node;
use crate::mshtml::htmlelem::get_readystate_string;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLScriptElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLScriptElement_tid,
    NULL_tid,
];

static mut HTMLScriptElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLScriptElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLScriptElement_iface_tids as *const tid_t,
    }
};

// No file-scope declarations to emit: both `static const` items are COM/vtable tables (`HTMLScriptElementVtbl`, `HTMLScriptElementImplVtbl`), which are generated from the bindgen structs, and the `HTMLScriptElement_iface_tids` and `HTMLScriptElement_dispex` data is defined by c2rust's file-scope output.

unsafe extern "system" fn HTMLScriptElement_QueryInterface(iface: *mut IHTMLScriptElement, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}
unsafe extern "system" fn HTMLScriptElement_AddRef(iface: *mut IHTMLScriptElement) -> ULONG {
    let This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLScriptElement_Release(iface: *mut IHTMLScriptElement) -> ULONG {
    let This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLScriptElement_GetTypeInfoCount(iface: *mut IHTMLScriptElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLScriptElement_GetTypeInfo(iface: *mut IHTMLScriptElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLScriptElement_GetIDsOfNames(iface: *mut IHTMLScriptElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLScriptElement_Invoke(iface: *mut IHTMLScriptElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLScriptElement_put_src(iface: *mut IHTMLScriptElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut window: *mut HTMLInnerWindow = core::ptr::null_mut();
    let mut parent: *mut nsIDOMNode = core::ptr::null_mut();
    let mut src_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if (*This).element.node.doc.is_null() || (*(*This).element.node.doc).window.is_null() {
        WARN!("no windoow\n");
        return E_UNEXPECTED;
    }

    window = (*(*This).element.node.doc).window;

    nsAString_InitDepend(core::ptr::addr_of_mut!(src_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLScriptElement_SetSrc((*This).nsscript, core::ptr::addr_of_mut!(src_str));
    nsAString_Finish(core::ptr::addr_of_mut!(src_str));
    if NS_FAILED(nsres) {
        ERR!("SetSrc failed: %08x\n", nsres);
        return E_FAIL;
    }

    if (*This).parsed != 0 {
        WARN!("already parsed\n");
        return S_OK;
    }

    if (*window).parser_callback_cnt != 0 {
        let mut queue: *mut script_queue_entry_t = core::ptr::null_mut();

        queue = heap_alloc(core::mem::size_of::<script_queue_entry_t>() as size_t)
            as *mut script_queue_entry_t;
        if queue.is_null() {
            return E_OUTOFMEMORY;
        }

        IHTMLScriptElement_AddRef(core::ptr::addr_of_mut!((*This).IHTMLScriptElement_iface));
        (*queue).script = This;

        list_add_tail(
            core::ptr::addr_of_mut!((*window).script_queue),
            core::ptr::addr_of_mut!((*queue).entry),
        );
        return S_OK;
    }

    nsres = nsIDOMHTMLElement_GetParentNode((*This).element.nselem, core::ptr::addr_of_mut!(parent));
    if NS_FAILED(nsres) || parent.is_null() {
        (*This).parse_on_bind = TRUE;
        return S_OK;
    }

    nsIDOMNode_Release(parent);
    doc_insert_script(window, This);
    return S_OK;
}

unsafe extern "system" fn HTMLScriptElement_get_src(
    iface: *mut IHTMLScriptElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut src_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLScriptElement_get_src\0" as *const u8 as *const core::ffi::c_char,
            142 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut src_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLScriptElement_GetSrc((*This).nsscript, &raw mut src_str);
    return return_nsstr(nsres, &raw mut src_str, p);
}

unsafe extern "system" fn HTMLScriptElement_put_htmlFor(iface: *mut IHTMLScriptElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLScriptElement_put_htmlFor\0" as *const u8 as *const ::core::ffi::c_char,
            152 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScriptElement_get_htmlFor(iface: *mut IHTMLScriptElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLScriptElement_get_htmlFor\0" as *const u8 as *const ::core::ffi::c_char,
            159 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScriptElement_put_event(iface: *mut IHTMLScriptElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLScriptElement_put_event\0" as *const u8 as *const ::core::ffi::c_char,
            166 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLScriptElement_get_event(
    mut iface: *mut IHTMLScriptElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLScriptElement_get_event\0" as *const u8 as *const ::core::ffi::c_char,
            173 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLScriptElement_put_text(iface: *mut IHTMLScriptElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut window: *mut HTMLInnerWindow = core::ptr::null_mut();
    let mut parent: *mut nsIDOMNode = core::ptr::null_mut();
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if (*This).element.node.doc.is_null() || (*(*This).element.node.doc).window.is_null() {
        WARN!("no windoow\n");
        return E_UNEXPECTED;
    }

    window = (*(*This).element.node.doc).window;

    nsAString_InitDepend(&mut text_str, v as *const PRUnichar);
    nsres = nsIDOMHTMLScriptElement_SetText((*This).nsscript, &mut text_str);
    nsAString_Finish(&mut text_str);
    if NS_FAILED(nsres) != 0 {
        ERR!("SetSrc failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMHTMLElement_GetParentNode((*This).element.nselem, &mut parent);
    if NS_FAILED(nsres) != 0 || parent.is_null() {
        (*This).parse_on_bind = TRUE;
        return S_OK;
    }

    nsIDOMNode_Release(parent);
    doc_insert_script(window, This);
    return S_OK;
}
unsafe extern "system" fn HTMLScriptElement_get_text(
    iface: *mut IHTMLScriptElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut nsstr: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_TRACE as core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLScriptElement_get_text\0" as *const u8 as *const core::ffi::c_char,
            220 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLScriptElement_GetText((*This).nsscript, core::ptr::addr_of_mut!(nsstr));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}

unsafe extern "system" fn HTMLScriptElement_put_defer(iface: *mut IHTMLScriptElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut hr: HRESULT = S_OK;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLScriptElement_SetDefer((*This).nsscript, (v != VARIANT_FALSE) as cpp_bool);
    if NS_FAILED(nsres) {
        hr = E_FAIL;
    }

    return hr;
}

unsafe extern "system" fn HTMLScriptElement_get_defer(
    iface: *mut IHTMLScriptElement,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut defer: cpp_bool = FALSE;
    let mut nsres: nsresult;

    if p.is_null() {
        return E_INVALIDARG;
    }

    nsres = nsIDOMHTMLScriptElement_GetDefer((*This).nsscript, core::ptr::addr_of_mut!(defer));
    if NS_FAILED(nsres) {
        ERR!("GetSrc failed: %08x\n", nsres);
    }

    *p = if defer != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    return S_OK;
}

unsafe extern "system" fn HTMLScriptElement_get_readyState(iface: *mut IHTMLScriptElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_readystate_string((*This).readystate, p);
}

unsafe extern "system" fn HTMLScriptElement_put_onerror(iface: *mut IHTMLScriptElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    DPRINT1!(
        "(%p)->(%s) semi-stub\n",
        This,
        debugstr_variant(core::ptr::addr_of_mut!(v))
    );
    return set_node_event(
        core::ptr::addr_of_mut!((*This).element.node),
        EVENTID_ERROR,
        core::ptr::addr_of_mut!(v),
    );
}

unsafe extern "system" fn HTMLScriptElement_get_onerror(iface: *mut IHTMLScriptElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    return get_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_ERROR, p);
}

unsafe extern "system" fn HTMLScriptElement_put_type(iface: *mut IHTMLScriptElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut nstype_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(nstype_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLScriptElement_SetType((*This).nsscript, core::ptr::addr_of_mut!(nstype_str));
    if NS_FAILED(nsres) {
        ERR!("SetType failed: %08x\n", nsres);
    }
    nsAString_Finish(core::ptr::addr_of_mut!(nstype_str));

    return S_OK;
}
unsafe extern "system" fn HTMLScriptElement_get_type(
    iface: *mut IHTMLScriptElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_IHTMLScriptElement(iface);
    let mut nstype_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlscript.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLScriptElement_get_type\0" as *const u8 as *const core::ffi::c_char,
            316 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut nstype_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLScriptElement_GetType((*This).nsscript, &raw mut nstype_str);
    return return_nsstr(nsres, &raw mut nstype_str, p);
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLScriptElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLScriptElement, element.node)) as *mut HTMLScriptElement
}

unsafe extern "C" fn HTMLScriptElement_QI(
    iface: *mut HTMLDOMNode,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLScriptElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLScriptElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLScriptElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLScriptElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLScriptElement_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLScriptElement_get_readystate(iface: *mut HTMLDOMNode, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLScriptElement = impl_from_HTMLDOMNode(iface);

    return IHTMLScriptElement_get_readyState(core::ptr::addr_of_mut!((*This).IHTMLScriptElement_iface), p);
}

unsafe extern "C" fn HTMLScriptElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLScriptElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsscript.is_null() {
        note_cc_edge((*This).nsscript as *mut nsISupports, b"This->nsscript\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLScriptElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLScriptElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsscript.is_null() {
        let nsscript: *mut nsIDOMHTMLScriptElement = (*This).nsscript;

        (*This).nsscript = core::ptr::null_mut();
        nsIDOMHTMLScriptElement_Release(nsscript);
    }
}
#[no_mangle]
pub unsafe extern "C" fn script_elem_from_nsscript(
    doc: *mut HTMLDocumentNode,
    nsscript: *mut nsIDOMHTMLScriptElement,
    ret: *mut *mut HTMLScriptElement,
) -> HRESULT {
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsIDOMHTMLScriptElement_QueryInterface(
        nsscript,
        core::ptr::addr_of!(IID_nsIDOMNode),
        core::ptr::addr_of_mut!(nsnode) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    hres = get_node(
        doc,
        nsnode,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    assert((*node).vtbl == core::ptr::addr_of!(HTMLScriptElementImplVtbl));
    *ret = impl_from_HTMLDOMNode(node);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLScriptElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLScriptElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLScriptElement>() as size_t) as *mut HTMLScriptElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLScriptElement_iface.lpVtbl = core::ptr::addr_of!(HTMLScriptElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLScriptElementImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLScriptElement_dispex));

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLScriptElement), core::ptr::addr_of_mut!((*ret).nsscript) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlscript.c by vtbl_gen.py
/// htmlscript.c:323 `static const IHTMLScriptElementVtbl HTMLScriptElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLScriptElementVtbl: IHTMLScriptElementVtbl = IHTMLScriptElementVtbl {
    QueryInterface: Some(HTMLScriptElement_QueryInterface),
    AddRef: Some(HTMLScriptElement_AddRef),
    Release: Some(HTMLScriptElement_Release),
    GetTypeInfoCount: Some(HTMLScriptElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLScriptElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLScriptElement_GetIDsOfNames),
    Invoke: Some(HTMLScriptElement_Invoke),
    put_src: Some(HTMLScriptElement_put_src),
    get_src: Some(HTMLScriptElement_get_src),
    put_htmlFor: Some(HTMLScriptElement_put_htmlFor),
    get_htmlFor: Some(HTMLScriptElement_get_htmlFor),
    put_event: Some(HTMLScriptElement_put_event),
    get_event: Some(HTMLScriptElement_get_event),
    put_text: Some(HTMLScriptElement_put_text),
    get_text: Some(HTMLScriptElement_get_text),
    put_defer: Some(HTMLScriptElement_put_defer),
    get_defer: Some(HTMLScriptElement_get_defer),
    get_readyState: Some(HTMLScriptElement_get_readyState),
    put_onerror: Some(HTMLScriptElement_put_onerror),
    get_onerror: Some(HTMLScriptElement_get_onerror),
    put_type: Some(HTMLScriptElement_put_type),
    get_type: Some(HTMLScriptElement_get_type),
};

/// htmlscript.c:405 `static const NodeImplVtbl HTMLScriptElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLScriptElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLScriptElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: Some(HTMLScriptElement_get_readystate),
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLScriptElement_traverse),
    unlink: Some(HTMLScriptElement_unlink),
    is_text_edit: None,
};
