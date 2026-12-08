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

static mut HTMLGenericElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLGenericElement_tid,
    NULL_tid,
];

static mut HTMLGenericElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLGenericElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLGenericElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLGenericElement {
    pub element: HTMLElement,
    pub IHTMLGenericElement_iface: IHTMLGenericElement,
}

pub type PHTMLGenericElement = *mut HTMLGenericElement;

unsafe extern "system" fn HTMLGenericElement_QueryInterface(iface: *mut IHTMLGenericElement, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLGenericElement_AddRef(iface: *mut IHTMLGenericElement) -> ULONG {
    let mut This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLGenericElement_Release(iface: *mut IHTMLGenericElement) -> ULONG {
    let This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLGenericElement_GetTypeInfoCount(mut iface: *mut IHTMLGenericElement, mut pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLGenericElement_GetTypeInfo(
    iface: *mut IHTMLGenericElement,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLGenericElement_GetIDsOfNames(iface: *mut IHTMLGenericElement, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLGenericElement_Invoke(iface: *mut IHTMLGenericElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);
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

unsafe extern "system" fn HTMLGenericElement_get_recordset(iface: *mut IHTMLGenericElement, p: *mut *mut IDispatch) -> HRESULT {
    let This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLGenericElement_namedRecordset(
    iface: *mut IHTMLGenericElement,
    dataMember: BSTR,
    hierarchy: *mut VARIANT,
    ppRecordset: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLGenericElement = impl_from_IHTMLGenericElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlgeneric.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLGenericElement_namedRecordset\0" as *const u8 as *const ::core::ffi::c_char,
            95 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(dataMember as *const WCHAR),
            hierarchy,
            ppRecordset,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLGenericElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLGenericElement, element.node)) as *mut HTMLGenericElement
}

unsafe extern "C" fn HTMLGenericElement_QI(iface: *mut HTMLDOMNode, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLGenericElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLGenericElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLGenericElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLGenericElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLGenericElement = impl_from_HTMLDOMNode(iface);

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLGenericElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLGenericElement = core::ptr::null_mut();

    ret = heap_alloc_zero(core::mem::size_of::<HTMLGenericElement>()) as *mut HTMLGenericElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLGenericElement_iface.lpVtbl = core::ptr::addr_of!(HTMLGenericElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLGenericElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLGenericElement_dispex),
    );

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlgeneric.c by vtbl_gen.py
/// htmlgeneric.c:99 `static const IHTMLGenericElementVtbl HTMLGenericElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLGenericElementVtbl: IHTMLGenericElementVtbl = IHTMLGenericElementVtbl {
    QueryInterface: Some(HTMLGenericElement_QueryInterface),
    AddRef: Some(HTMLGenericElement_AddRef),
    Release: Some(HTMLGenericElement_Release),
    GetTypeInfoCount: Some(HTMLGenericElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLGenericElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLGenericElement_GetIDsOfNames),
    Invoke: Some(HTMLGenericElement_Invoke),
    get_recordset: Some(HTMLGenericElement_get_recordset),
    namedRecordset: Some(HTMLGenericElement_namedRecordset),
};

/// htmlgeneric.c:140 `static const NodeImplVtbl HTMLGenericElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLGenericElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLGenericElement_QI),
    destructor: Some(HTMLGenericElement_destructor),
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
