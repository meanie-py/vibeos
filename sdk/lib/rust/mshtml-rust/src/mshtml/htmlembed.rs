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
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLEmbedElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLEmbedElement_tid,
    NULL_tid,
];

static mut HTMLEmbedElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLEmbed_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLEmbedElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLEmbedElement {
    pub element: HTMLElement,
    pub IHTMLEmbedElement_iface: IHTMLEmbedElement,
}

pub type PHTMLEmbedElement = *mut HTMLEmbedElement;

unsafe extern "system" fn HTMLEmbedElement_QueryInterface(
    iface: *mut IHTMLEmbedElement,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLEmbedElement_AddRef(iface: *mut IHTMLEmbedElement) -> ULONG {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLEmbedElement_Release(iface: *mut IHTMLEmbedElement) -> ULONG {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLEmbedElement_GetTypeInfoCount(iface: *mut IHTMLEmbedElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLEmbedElement_GetTypeInfo(iface: *mut IHTMLEmbedElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLEmbedElement_GetIDsOfNames(
    iface: *mut IHTMLEmbedElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLEmbedElement_Invoke(iface: *mut IHTMLEmbedElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLEmbedElement_put_hidden(iface: *mut IHTMLEmbedElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_hidden(iface: *mut IHTMLEmbedElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_palete(
    iface: *mut IHTMLEmbedElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const i8,
            b"HTMLEmbedElement_get_palete\0" as *const u8 as *const i8,
            102i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_pluginspage(
    mut iface: *mut IHTMLEmbedElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEmbedElement_get_pluginspage\0" as *const u8 as *const ::core::ffi::c_char,
            109 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_put_src(iface: *mut IHTMLEmbedElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLEmbedElement_put_src\0" as *const u8 as *const ::core::ffi::c_char,
            116 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const u16),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_src(iface: *mut IHTMLEmbedElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_put_units(
    iface: *mut IHTMLEmbedElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const i8,
            b"HTMLEmbedElement_put_units\0" as *const u8 as *const i8,
            130 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_units(
    iface: *mut IHTMLEmbedElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const i8,
            b"HTMLEmbedElement_get_units\0" as *const u8 as *const i8,
            137i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_put_name(iface: *mut IHTMLEmbedElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_name(iface: *mut IHTMLEmbedElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    let _ = p;
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_put_width(iface: *mut IHTMLEmbedElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0".as_ptr() as *const i8,
            b"HTMLEmbedElement_put_width\0".as_ptr() as *const i8,
            158 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_width(
    iface: *mut IHTMLEmbedElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const i8,
            b"HTMLEmbedElement_get_width\0" as *const u8 as *const i8,
            165i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_put_height(iface: *mut IHTMLEmbedElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const i8,
            b"HTMLEmbedElement_put_height\0" as *const u8 as *const i8,
            172i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLEmbedElement_get_height(
    iface: *mut IHTMLEmbedElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLEmbedElement = impl_from_IHTMLEmbedElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlembed.c\0"
                as *const u8 as *const i8,
            b"HTMLEmbedElement_get_height\0" as *const u8 as *const i8,
            179i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLEmbedElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLEmbedElement, element.node)) as *mut HTMLEmbedElement
}

unsafe extern "C" fn HTMLEmbedElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLEmbedElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IHTMLEmbedElement_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) {
        *ppv = &raw mut (*This).IHTMLEmbedElement_iface as *mut ::core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLEmbedElement, riid) {
        *ppv = &raw mut (*This).IHTMLEmbedElement_iface as *mut ::core::ffi::c_void;
    } else {
        return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLEmbedElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLEmbedElement = impl_from_HTMLDOMNode(iface);

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLEmbedElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLEmbedElement = core::ptr::null_mut::<HTMLEmbedElement>();
    ret = heap_alloc_zero(core::mem::size_of::<HTMLEmbedElement>() as size_t)
        as *mut HTMLEmbedElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLEmbedElement_iface.lpVtbl = core::ptr::addr_of!(HTMLEmbedElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLEmbedElementImplVtbl);
    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLEmbedElement_dispex),
    );
    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlembed.c by vtbl_gen.py
/// htmlembed.c:183 `static const IHTMLEmbedElementVtbl HTMLEmbedElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLEmbedElementVtbl: IHTMLEmbedElementVtbl = IHTMLEmbedElementVtbl {
    QueryInterface: Some(HTMLEmbedElement_QueryInterface),
    AddRef: Some(HTMLEmbedElement_AddRef),
    Release: Some(HTMLEmbedElement_Release),
    GetTypeInfoCount: Some(HTMLEmbedElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLEmbedElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLEmbedElement_GetIDsOfNames),
    Invoke: Some(HTMLEmbedElement_Invoke),
    put_hidden: Some(HTMLEmbedElement_put_hidden),
    get_hidden: Some(HTMLEmbedElement_get_hidden),
    get_palette: Some(HTMLEmbedElement_get_palete),
    get_pluginspage: Some(HTMLEmbedElement_get_pluginspage),
    put_src: Some(HTMLEmbedElement_put_src),
    get_src: Some(HTMLEmbedElement_get_src),
    put_units: Some(HTMLEmbedElement_put_units),
    get_units: Some(HTMLEmbedElement_get_units),
    put_name: Some(HTMLEmbedElement_put_name),
    get_name: Some(HTMLEmbedElement_get_name),
    put_width: Some(HTMLEmbedElement_put_width),
    get_width: Some(HTMLEmbedElement_get_width),
    put_height: Some(HTMLEmbedElement_put_height),
    get_height: Some(HTMLEmbedElement_get_height),
};

/// htmlembed.c:239 `static const NodeImplVtbl HTMLEmbedElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLEmbedElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLEmbedElement_QI),
    destructor: Some(HTMLEmbedElement_destructor),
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
