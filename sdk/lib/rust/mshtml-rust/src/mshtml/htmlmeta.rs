use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlelem::elem_string_attr_getter;
use crate::mshtml::htmlelem::elem_string_attr_setter;
use crate::mshtml::htmlevent::fire_event;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}
extern "system" {
    fn debugstr_w(s: *const WCHAR) -> *const ::core::ffi::c_char;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut charsetW: [WCHAR; 8] = [
    'c' as i32 as WCHAR,
    'h' as i32 as WCHAR,
    'a' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    's' as i32 as WCHAR,
    'e' as i32 as WCHAR,
    't' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut HTMLMetaElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLMetaElement_tid,
    NULL_tid,
];

static mut HTMLMetaElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLMetaElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLMetaElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLMetaElement {
    pub element: HTMLElement,
    pub IHTMLMetaElement_iface: IHTMLMetaElement,
}

pub type PHTMLMetaElement = *mut HTMLMetaElement;

unsafe extern "system" fn HTMLMetaElement_QueryInterface(iface: *mut IHTMLMetaElement, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLMetaElement_AddRef(iface: *mut IHTMLMetaElement) -> ULONG {
    let This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLMetaElement_Release(iface: *mut IHTMLMetaElement) -> ULONG {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLMetaElement_GetTypeInfoCount(iface: *mut IHTMLMetaElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLMetaElement_GetTypeInfo(iface: *mut IHTMLMetaElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLMetaElement_GetIDsOfNames(iface: *mut IHTMLMetaElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLMetaElement_Invoke(iface: *mut IHTMLMetaElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLMetaElement_put_httpEquiv(iface: *mut IHTMLMetaElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLMetaElement_get_httpEquiv(iface: *mut IHTMLMetaElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    static httpEquivW: [PRUnichar; 11] = [
        'h' as u16,
        't' as u16,
        't' as u16,
        'p' as u16,
        '-' as u16,
        'e' as u16,
        'q' as u16,
        'u' as u16,
        'i' as u16,
        'v' as u16,
        0,
    ];

    return elem_string_attr_getter(
        core::ptr::addr_of_mut!((*This).element),
        core::ptr::addr_of!(httpEquivW) as *const WCHAR,
        TRUE,
        p,
    );
}

unsafe extern "system" fn HTMLMetaElement_put_content(
    iface: *mut IHTMLMetaElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlmeta.c\0"
                as *const u8 as *const i8,
            b"HTMLMetaElement_put_content\0" as *const u8 as *const i8,
            104i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLMetaElement_get_content(
    mut iface: *mut IHTMLMetaElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    static contentW: [PRUnichar; 8] = [
        'c' as u16,
        'o' as u16,
        'n' as u16,
        't' as u16,
        'e' as u16,
        'n' as u16,
        't' as u16,
        0 as PRUnichar,
    ];
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlmeta.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLMetaElement_get_content\0" as *const u8 as *const ::core::ffi::c_char,
            113 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return elem_string_attr_getter(
        core::ptr::addr_of_mut!((*This).element),
        core::ptr::addr_of!(contentW) as *const WCHAR,
        TRUE,
        p,
    );
}
unsafe extern "system" fn HTMLMetaElement_put_name(iface: *mut IHTMLMetaElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlmeta.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLMetaElement_put_name\0" as *const u8 as *const ::core::ffi::c_char,
            121 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLMetaElement_get_name(iface: *mut IHTMLMetaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    static nameW: [PRUnichar; 5] = ['n' as u16, 'a' as u16, 'm' as u16, 'e' as u16, 0];

    return elem_string_attr_getter(core::ptr::addr_of_mut!((*This).element), core::ptr::addr_of!(nameW) as *const WCHAR, TRUE, p);
}
unsafe extern "system" fn HTMLMetaElement_put_url(iface: *mut IHTMLMetaElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlmeta.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLMetaElement_put_url\0" as *const u8 as *const ::core::ffi::c_char,
            138 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLMetaElement_get_url(iface: *mut IHTMLMetaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLMetaElement_put_charset(iface: *mut IHTMLMetaElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlmeta.c\0"
                as *const u8 as *const i8,
            b"HTMLMetaElement_put_charset\0" as *const u8 as *const i8,
            155i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return elem_string_attr_setter(
        core::ptr::addr_of_mut!((*This).element),
        core::ptr::addr_of!(charsetW) as *const WCHAR,
        v as *const WCHAR,
    );
}

unsafe extern "system" fn HTMLMetaElement_get_charset(iface: *mut IHTMLMetaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLMetaElement = impl_from_IHTMLMetaElement(iface);

    return elem_string_attr_getter(&raw mut (*This).element, &raw const charsetW as *const WCHAR, TRUE, p);
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLMetaElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLMetaElement, element.node)) as *mut HTMLMetaElement
}

unsafe extern "C" fn HTMLMetaElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLMetaElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLMetaElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLMetaElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLMetaElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLMetaElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLMetaElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLMetaElement = impl_from_HTMLDOMNode(iface);

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).element.node));
}
#[no_mangle]
pub unsafe extern "C" fn HTMLMetaElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLMetaElement = core::ptr::null_mut();

    ret = heap_alloc_zero(core::mem::size_of::<HTMLMetaElement>()) as *mut HTMLMetaElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLMetaElement_iface.lpVtbl = &raw const HTMLMetaElementVtbl;
    (*ret).element.node.vtbl = &raw const HTMLMetaElementImplVtbl;

    HTMLElement_Init(
        &raw mut (*ret).element,
        doc,
        nselem,
        &raw mut HTMLMetaElement_dispex,
    );

    *elem = &raw mut (*ret).element;
    return S_OK;
}

// COM vtable tables — generated from htmlmeta.c by vtbl_gen.py
/// htmlmeta.c:169 `static const IHTMLMetaElementVtbl HTMLMetaElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLMetaElementVtbl: IHTMLMetaElementVtbl = IHTMLMetaElementVtbl {
    QueryInterface: Some(HTMLMetaElement_QueryInterface),
    AddRef: Some(HTMLMetaElement_AddRef),
    Release: Some(HTMLMetaElement_Release),
    GetTypeInfoCount: Some(HTMLMetaElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLMetaElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLMetaElement_GetIDsOfNames),
    Invoke: Some(HTMLMetaElement_Invoke),
    put_httpEquiv: Some(HTMLMetaElement_put_httpEquiv),
    get_httpEquiv: Some(HTMLMetaElement_get_httpEquiv),
    put_content: Some(HTMLMetaElement_put_content),
    get_content: Some(HTMLMetaElement_get_content),
    put_name: Some(HTMLMetaElement_put_name),
    get_name: Some(HTMLMetaElement_get_name),
    put_url: Some(HTMLMetaElement_put_url),
    get_url: Some(HTMLMetaElement_get_url),
    put_charset: Some(HTMLMetaElement_put_charset),
    get_charset: Some(HTMLMetaElement_get_charset),
};

/// htmlmeta.c:222 `static const NodeImplVtbl HTMLMetaElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLMetaElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLMetaElement_QI),
    destructor: Some(HTMLMetaElement_destructor),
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
