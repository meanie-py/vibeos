use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlelem::create_nselem;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlnode::get_node;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLOptionElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLOptionElement_tid,
    NULL_tid,
];

static mut HTMLOptionElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLOptionElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLOptionElement_iface_tids as *const tid_t,
    }
};

static mut HTMLOptionElementFactory_iface_tids: [tid_t; 2] =
    [IHTMLOptionElementFactory_tid, NULL_tid];

static mut HTMLOptionElementFactory_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: IHTMLOptionElementFactory_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLOptionElementFactory_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLOptionElement {
    pub element: HTMLElement,
    pub IHTMLOptionElement_iface: IHTMLOptionElement,
    pub nsoption: *mut nsIDOMHTMLOptionElement,
}

static HTMLOptionElement_GetTypeInfo_dummy_unused: u8 = 0;

unsafe extern "system" fn HTMLOptionElement_QueryInterface(iface: *mut IHTMLOptionElement, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLOptionElement_AddRef(iface: *mut IHTMLOptionElement) -> ULONG {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLOptionElement_Release(iface: *mut IHTMLOptionElement) -> ULONG {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLOptionElement_GetTypeInfoCount(iface: *mut IHTMLOptionElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLOptionElement_GetTypeInfo(iface: *mut IHTMLOptionElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLOptionElement_GetIDsOfNames(
    iface: *mut IHTMLOptionElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLOptionElement_Invoke(
    iface: *mut IHTMLOptionElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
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

unsafe extern "system" fn HTMLOptionElement_put_selected(iface: *mut IHTMLOptionElement, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLOptionElement_SetSelected((*This).nsoption, (v != VARIANT_FALSE) as cpp_bool);
    if NS_FAILED(nsres) {
        ERR!("SetSelected failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_get_selected(iface: *mut IHTMLOptionElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut selected: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLOptionElement_GetSelected((*This).nsoption, core::ptr::addr_of_mut!(selected));
    if NS_FAILED(nsres) {
        ERR!("GetSelected failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if selected != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_put_value(iface: *mut IHTMLOptionElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut value_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    nsAString_InitDepend(core::ptr::addr_of_mut!(value_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLOptionElement_SetValue((*This).nsoption, core::ptr::addr_of_mut!(value_str));
    nsAString_Finish(core::ptr::addr_of_mut!(value_str));
    if NS_FAILED(nsres) != 0 {
        ERR!("SetValue failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_get_value(iface: *mut IHTMLOptionElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut value_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    DPRINT1!("(%p)->(%p)\n", This, p);

    nsAString_Init(core::ptr::addr_of_mut!(value_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLOptionElement_GetValue((*This).nsoption, core::ptr::addr_of_mut!(value_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(value_str), p);
}

unsafe extern "system" fn HTMLOptionElement_put_defaultSelected(iface: *mut IHTMLOptionElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut val: cpp_bool;
    let mut selected: cpp_bool;
    let mut nsres: nsresult;

    val = (v == VARIANT_TRUE) as cpp_bool;

    nsres = nsIDOMHTMLOptionElement_GetSelected((*This).nsoption, core::ptr::addr_of_mut!(selected));
    if NS_FAILED(nsres) {
        ERR!("GetSelected failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMHTMLOptionElement_SetDefaultSelected((*This).nsoption, val);
    if NS_FAILED(nsres) {
        ERR!("SetDefaultSelected failed: %08x\n", nsres);
        return E_FAIL;
    }

    if val != selected {
        nsres = nsIDOMHTMLOptionElement_SetSelected((*This).nsoption, selected); /* WinAPI will reserve selected property */
        if NS_FAILED(nsres) {
            ERR!("SetSelected failed: %08x\n", nsres);
            return E_FAIL;
        }
    }

    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_get_defaultSelected(iface: *mut IHTMLOptionElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut val: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_POINTER;
    }
    nsres = nsIDOMHTMLOptionElement_GetDefaultSelected((*This).nsoption, core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) {
        ERR!("GetDefaultSelected failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if val != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_put_index(iface: *mut IHTMLOptionElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmloption.c\0".as_ptr() as *const i8,
            b"HTMLOptionElement_put_index\0".as_ptr() as *const i8,
            207i32,
            b"(%p)->(%d)\n\0".as_ptr() as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLOptionElement_get_index(iface: *mut IHTMLOptionElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut val: LONG = 0;
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_INVALIDARG;
    }

    nsres = nsIDOMHTMLOptionElement_GetIndex((*This).nsoption, core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) {
        ERR!("GetIndex failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = val;
    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_put_text(iface: *mut IHTMLOptionElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut text_node: *mut nsIDOMText = core::ptr::null_mut();
    let mut text_str: nsAString = core::mem::zeroed();
    let mut tmp: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    if (*(*This).element.node.doc).nsdoc.is_null() {
        WARN!("NULL nsdoc\n");
        return E_UNEXPECTED;
    }

    while 1 != 0 {
        let mut child: *mut nsIDOMNode = core::ptr::null_mut();

        nsres = nsIDOMHTMLElement_GetFirstChild((*This).element.nselem, core::ptr::addr_of_mut!(child));
        if NS_FAILED(nsres) || child.is_null() {
            break;
        }

        nsres = nsIDOMHTMLElement_RemoveChild((*This).element.nselem, child, core::ptr::addr_of_mut!(tmp));
        nsIDOMNode_Release(child);
        if NS_SUCCEEDED(nsres) {
            nsIDOMNode_Release(tmp);
        } else {
            ERR!("RemoveChild failed: %08x\n", nsres);
            break;
        }
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(text_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLDocument_CreateTextNode(
        (*(*This).element.node.doc).nsdoc,
        core::ptr::addr_of_mut!(text_str),
        core::ptr::addr_of_mut!(text_node),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(text_str));
    if NS_FAILED(nsres) {
        ERR!("CreateTextNode failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMHTMLElement_AppendChild(
        (*This).element.nselem,
        text_node as *mut nsIDOMNode,
        core::ptr::addr_of_mut!(tmp),
    );
    if NS_SUCCEEDED(nsres) {
        nsIDOMNode_Release(tmp);
    } else {
        ERR!("AppendChild failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLOptionElement_get_text(iface: *mut IHTMLOptionElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut text_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmloption.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLOptionElement_get_text\0" as *const u8 as *const ::core::ffi::c_char,
            286 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(text_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLOptionElement_GetText((*This).nsoption, core::ptr::addr_of_mut!(text_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(text_str), p);
}

unsafe extern "system" fn HTMLOptionElement_get_form(iface: *mut IHTMLOptionElement, p: *mut *mut IHTMLFormElement) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_IHTMLOptionElement(iface);
    let mut nsform: *mut nsIDOMHTMLFormElement = core::ptr::null_mut();
    let mut form_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT = 0;
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_POINTER;
    }

    nsres = nsIDOMHTMLOptionElement_GetForm((*This).nsoption, core::ptr::addr_of_mut!(nsform));
    if NS_FAILED(nsres) != 0 {
        ERR!("GetForm failed: %08x, nsform: %p\n", nsres, nsform);
        *p = core::ptr::null_mut();
        return E_FAIL;
    }
    if nsform.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    nsres = nsIDOMHTMLFormElement_QueryInterface(
        nsform,
        core::ptr::addr_of!(IID_nsIDOMNode),
        core::ptr::addr_of_mut!(form_node) as *mut *mut core::ffi::c_void,
    );
    nsIDOMHTMLFormElement_Release(nsform);
    assert(nsres == NS_OK);

    hres = get_node(
        (*This).element.node.doc,
        form_node,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMNode_Release(form_node);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface),
        core::ptr::addr_of!(IID_IHTMLElement),
        p as *mut *mut core::ffi::c_void,
    );

    node_release(node);
    return hres;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLOptionElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLOptionElement, element.node)) as *mut HTMLOptionElement
}

unsafe extern "C" fn HTMLOptionElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLOptionElement = impl_from_HTMLDOMNode(iface);
    *ppv = core::ptr::null_mut();
    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        if ((*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int)
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmloption.c\0"
                    .as_ptr() as *const core::ffi::c_char,
                b"HTMLOptionElement_QI\0".as_ptr() as *const core::ffi::c_char,
                367 as core::ffi::c_int,
                b"(%p)->(IID_IUnknown %p)\n\0".as_ptr() as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLOptionElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) != 0 {
        if ((*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int)
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmloption.c\0"
                    .as_ptr() as *const core::ffi::c_char,
                b"HTMLOptionElement_QI\0".as_ptr() as *const core::ffi::c_char,
                370 as core::ffi::c_int,
                b"(%p)->(IID_IDispatch %p)\n\0".as_ptr() as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLOptionElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLOptionElement, riid) != 0 {
        if ((*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int)
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/htmloption.c\0"
                    .as_ptr() as *const core::ffi::c_char,
                b"HTMLOptionElement_QI\0".as_ptr() as *const core::ffi::c_char,
                373 as core::ffi::c_int,
                b"(%p)->(IID_IHTMLOptionElement %p)\n\0".as_ptr() as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLOptionElement_iface) as *mut core::ffi::c_void;
    }
    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }
    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLOptionElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let mut This: *mut HTMLOptionElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsoption.is_null() {
        note_cc_edge((*This).nsoption as *mut nsISupports, b"This->nsoption\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLOptionElement_unlink(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLOptionElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsoption.is_null() {
        let mut nsoption: *mut nsIDOMHTMLOptionElement = (*This).nsoption;

        (*This).nsoption = core::ptr::null_mut();
        nsIDOMHTMLOptionElement_Release(nsoption);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLOptionElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLOptionElement = core::ptr::null_mut();
    let mut nsres: nsresult;
    ret = heap_alloc_zero(core::mem::size_of::<HTMLOptionElement>() as size_t) as *mut HTMLOptionElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLOptionElement_iface.lpVtbl = core::ptr::addr_of!(HTMLOptionElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLOptionElementImplVtbl);
    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLOptionElement_dispex));
    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLOptionElement), core::ptr::addr_of_mut!((*ret).nsoption) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);
    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLOptionElementFactory(
    iface: *mut IHTMLOptionElementFactory,
) -> *mut HTMLOptionElementFactory {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLOptionElementFactory, IHTMLOptionElementFactory_iface)) as *mut HTMLOptionElementFactory
}
unsafe extern "system" fn HTMLOptionElementFactory_QueryInterface(
    mut iface: *mut IHTMLOptionElementFactory,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLOptionElementFactory_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLOptionElementFactory_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLOptionElementFactory, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLOptionElementFactory_iface as *mut ::core::ffi::c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        *ppv = core::ptr::null_mut();
        WARN!(
            "(%p)->(%s %p)\n",
            This,
            debugstr_mshtml_guid(riid),
            ppv
        );
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn HTMLOptionElementFactory_AddRef(
    mut iface: *mut IHTMLOptionElementFactory,
) -> ULONG {
    let mut This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmloption.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLOptionElementFactory_AddRef\0" as *const u8 as *const ::core::ffi::c_char,
            493 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}
unsafe extern "system" fn HTMLOptionElementFactory_Release(
    mut iface: *mut IHTMLOptionElementFactory,
) -> ULONG {
    let mut This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    let mut ref_0: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmloption.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLOptionElementFactory_Release\0" as *const u8 as *const ::core::ffi::c_char,
            503 as ::core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            ref_0,
        );
    }
    if ref_0 == 0 {
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free(This as *mut ::core::ffi::c_void);
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLOptionElementFactory_GetTypeInfoCount(iface: *mut IHTMLOptionElementFactory, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLOptionElementFactory_GetTypeInfo(
    iface: *mut IHTMLOptionElementFactory,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLOptionElementFactory_GetIDsOfNames(iface: *mut IHTMLOptionElementFactory, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    return IDispatchEx_GetIDsOfNames(&raw mut (*This).dispex.IDispatchEx_iface, riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLOptionElementFactory_Invoke(iface: *mut IHTMLOptionElementFactory, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    return IDispatchEx_Invoke(&raw mut (*This).dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLOptionElementFactory_create(
    iface: *mut IHTMLOptionElementFactory,
    mut text: VARIANT,
    mut value: VARIANT,
    mut defaultselected: VARIANT,
    mut selected: VARIANT,
    optelem: *mut *mut IHTMLOptionElement,
) -> HRESULT {
    let This: *mut HTMLOptionElementFactory = impl_from_IHTMLOptionElementFactory(iface);
    let mut nselem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT;

    static optionW: [PRUnichar; 7] = [
        'O' as PRUnichar,
        'P' as PRUnichar,
        'T' as PRUnichar,
        'I' as PRUnichar,
        'O' as PRUnichar,
        'N' as PRUnichar,
        0 as PRUnichar,
    ];

    if (*This).window.is_null() || (*(*This).window).doc.is_null() {
        WARN!("NULL doc\n");
        return E_UNEXPECTED;
    }

    *optelem = core::ptr::null_mut();

    hres = create_nselem(
        (*(*This).window).doc,
        &raw const optionW as *const PRUnichar,
        &raw mut nselem,
    );
    if hres < 0 {
        return hres;
    }

    hres = get_node(
        (*(*This).window).doc,
        nselem as *mut nsIDOMNode,
        TRUE,
        &raw mut node,
    );
    nsIDOMHTMLElement_Release(nselem);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(
        &raw mut (*node).IHTMLDOMNode_iface,
        &raw const IID_IHTMLOptionElement,
        optelem as *mut *mut core::ffi::c_void,
    );
    node_release(node);

    if V_VT(&raw mut text) == VT_BSTR {
        IHTMLOptionElement_put_text(*optelem, V_BSTR(&raw mut text));
    } else if V_VT(&raw mut text) != VT_EMPTY {
        FIXME!("Unsupported text %s\n", debugstr_variant(&raw mut text));
    }

    if V_VT(&raw mut value) == VT_BSTR {
        IHTMLOptionElement_put_value(*optelem, V_BSTR(&raw mut value));
    } else if V_VT(&raw mut value) != VT_EMPTY {
        FIXME!("Unsupported value %s\n", debugstr_variant(&raw mut value));
    }

    if V_VT(&raw mut defaultselected) != VT_EMPTY {
        FIXME!(
            "Unsupported defaultselected %s\n",
            debugstr_variant(&raw mut defaultselected)
        );
    }
    if V_VT(&raw mut selected) != VT_EMPTY {
        FIXME!("Unsupported selected %s\n", debugstr_variant(&raw mut selected));
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLOptionElementFactory_Create(
    mut window: *mut HTMLInnerWindow,
    mut ret_ptr: *mut *mut HTMLOptionElementFactory,
) -> HRESULT {
    let mut ret: *mut HTMLOptionElementFactory =
        ::core::ptr::null_mut::<HTMLOptionElementFactory>();
    ret = heap_alloc(core::mem::size_of::<HTMLOptionElementFactory>() as size_t)
        as *mut HTMLOptionElementFactory;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLOptionElementFactory_iface.lpVtbl = core::ptr::addr_of!(HTMLOptionElementFactoryVtbl);
    (*ret).ref_ = 1 as LONG;
    (*ret).window = window;
    init_dispex(
        core::ptr::addr_of_mut!((*ret).dispex),
        core::ptr::addr_of_mut!((*ret).IHTMLOptionElementFactory_iface) as *mut IUnknown,
        core::ptr::addr_of_mut!(HTMLOptionElementFactory_dispex),
    );
    *ret_ptr = ret;
    return S_OK;
}

// COM vtable tables — generated from htmloption.c by vtbl_gen.py
/// htmloption.c:334 `static const IHTMLOptionElementVtbl HTMLOptionElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLOptionElementVtbl: IHTMLOptionElementVtbl = IHTMLOptionElementVtbl {
    QueryInterface: Some(HTMLOptionElement_QueryInterface),
    AddRef: Some(HTMLOptionElement_AddRef),
    Release: Some(HTMLOptionElement_Release),
    GetTypeInfoCount: Some(HTMLOptionElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLOptionElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLOptionElement_GetIDsOfNames),
    Invoke: Some(HTMLOptionElement_Invoke),
    put_selected: Some(HTMLOptionElement_put_selected),
    get_selected: Some(HTMLOptionElement_get_selected),
    put_value: Some(HTMLOptionElement_put_value),
    get_value: Some(HTMLOptionElement_get_value),
    put_defaultSelected: Some(HTMLOptionElement_put_defaultSelected),
    get_defaultSelected: Some(HTMLOptionElement_get_defaultSelected),
    put_index: Some(HTMLOptionElement_put_index),
    get_index: Some(HTMLOptionElement_get_index),
    put_text: Some(HTMLOptionElement_put_text),
    get_text: Some(HTMLOptionElement_get_text),
    get_form: Some(HTMLOptionElement_get_form),
};

/// htmloption.c:405 `static const NodeImplVtbl HTMLOptionElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLOptionElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLOptionElement_QI),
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
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLOptionElement_traverse),
    unlink: Some(HTMLOptionElement_unlink),
    is_text_edit: None,
};

/// htmloption.c:595 `static const IHTMLOptionElementFactoryVtbl HTMLOptionElementFactoryVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLOptionElementFactoryVtbl: IHTMLOptionElementFactoryVtbl = IHTMLOptionElementFactoryVtbl {
    QueryInterface: Some(HTMLOptionElementFactory_QueryInterface),
    AddRef: Some(HTMLOptionElementFactory_AddRef),
    Release: Some(HTMLOptionElementFactory_Release),
    GetTypeInfoCount: Some(HTMLOptionElementFactory_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLOptionElementFactory_GetTypeInfo),
    GetIDsOfNames: Some(HTMLOptionElementFactory_GetIDsOfNames),
    Invoke: Some(HTMLOptionElementFactory_Invoke),
    create: Some(HTMLOptionElementFactory_create),
};
