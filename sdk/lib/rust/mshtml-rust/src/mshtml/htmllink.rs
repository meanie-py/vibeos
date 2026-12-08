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

static mut HTMLLinkElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLLinkElement_tid,
    NULL_tid,
];

static mut HTMLLinkElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLLinkElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLLinkElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLLinkElement {
    pub element: HTMLElement,
    pub IHTMLLinkElement_iface: IHTMLLinkElement,
    pub nslink: *mut nsIDOMHTMLLinkElement,
}
unsafe extern "system" fn HTMLLinkElement_QueryInterface(
    mut iface: *mut IHTMLLinkElement,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IHTMLDOMNode_QueryInterface(
        &raw mut (*This).element.node.IHTMLDOMNode_iface,
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLLinkElement_AddRef(iface: *mut IHTMLLinkElement) -> ULONG {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLLinkElement_Release(iface: *mut IHTMLLinkElement) -> ULONG {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLLinkElement_GetTypeInfoCount(iface: *mut IHTMLLinkElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLLinkElement_GetTypeInfo(iface: *mut IHTMLLinkElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLLinkElement_GetIDsOfNames(iface: *mut IHTMLLinkElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLLinkElement_Invoke(iface: *mut IHTMLLinkElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);

    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLLinkElement_put_href(iface: *mut IHTMLLinkElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut href_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(href_str), v);
    nsres = nsIDOMHTMLLinkElement_SetHref((*This).nslink, core::ptr::addr_of_mut!(href_str));
    nsAString_Finish(core::ptr::addr_of_mut!(href_str));

    return if NS_SUCCEEDED(nsres) {
        S_OK
    } else {
        E_FAIL
    };
}

unsafe extern "system" fn HTMLLinkElement_get_href(
    iface: *mut IHTMLLinkElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut href_str: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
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
            b"dll/win32/mshtml/htmllink.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLLinkElement_get_href\0" as *const u8 as *const core::ffi::c_char,
            112 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut href_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLLinkElement_GetHref((*This).nslink, &raw mut href_str);
    return return_nsstr(nsres, &raw mut href_str, p);
}

unsafe extern "system" fn HTMLLinkElement_put_rel(iface: *mut IHTMLLinkElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut rel_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(&mut rel_str as *mut nsAString, v as *const PRUnichar);
    nsres = nsIDOMHTMLLinkElement_SetRel((*This).nslink, &mut rel_str as *mut nsAString);
    nsAString_Finish(&mut rel_str as *mut nsAString);

    return if NS_SUCCEEDED(nsres) { S_OK } else { E_FAIL };
}

unsafe extern "system" fn HTMLLinkElement_get_rel(iface: *mut IHTMLLinkElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut rel_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    DPRINT1!("(%p)->(%p)\n", This, p);

    nsAString_Init(&raw mut rel_str, core::ptr::null_mut());
    nsres = nsIDOMHTMLLinkElement_GetRel((*This).nslink, &raw mut rel_str);
    return return_nsstr(nsres, &raw mut rel_str, p);
}

unsafe extern "system" fn HTMLLinkElement_put_rev(iface: *mut IHTMLLinkElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMHTMLLinkElement_SetRev((*This).nslink, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        ERR!("SetRev failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLLinkElement_get_rev(
    mut iface: *mut IHTMLLinkElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLinkElement_get_rev\0" as *const u8 as *const ::core::ffi::c_char,
            172 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLLinkElement_GetRev((*This).nslink, core::ptr::addr_of_mut!(nsstr));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}

unsafe extern "system" fn HTMLLinkElement_put_type(iface: *mut IHTMLLinkElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut type_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(type_str), v);
    nsres = nsIDOMHTMLLinkElement_SetType((*This).nslink, core::ptr::addr_of_mut!(type_str));
    nsAString_Finish(core::ptr::addr_of_mut!(type_str));

    if NS_SUCCEEDED(nsres) {
        S_OK
    } else {
        E_FAIL
    }
}

unsafe extern "system" fn HTMLLinkElement_get_type(iface: *mut IHTMLLinkElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut type_str: nsAString = core::mem::zeroed();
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
            b"dll/win32/mshtml/htmllink.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLLinkElement_get_type\0" as *const u8 as *const core::ffi::c_char,
            200 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }

    nsAString_Init(core::ptr::addr_of_mut!(type_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLLinkElement_GetType((*This).nslink, core::ptr::addr_of_mut!(type_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(type_str), p);
}

unsafe extern "system" fn HTMLLinkElement_get_readyState(iface: *mut IHTMLLinkElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLLinkElement_put_onreadystatechange(iface: *mut IHTMLLinkElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0" as *const u8 as *const i8,
            b"HTMLLinkElement_put_onreadystatechange\0" as *const u8 as *const i8,
            217i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_get_onreadystatechange(iface: *mut IHTMLLinkElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0" as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLinkElement_get_onreadystatechange\0" as *const u8 as *const ::core::ffi::c_char,
            224 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_put_onload(iface: *mut IHTMLLinkElement, v: VARIANT) -> HRESULT {
    let mut v = v;
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLinkElement_put_onload\0" as *const u8 as *const ::core::ffi::c_char,
            231 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_get_onload(iface: *mut IHTMLLinkElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_put_onerror(iface: *mut IHTMLLinkElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0".as_ptr() as *const i8,
            b"HTMLLinkElement_put_onerror\0".as_ptr() as *const i8,
            245i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_get_onerror(iface: *mut IHTMLLinkElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLinkElement_get_onerror\0" as *const u8 as *const ::core::ffi::c_char,
            252 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_get_styleSheet(
    iface: *mut IHTMLLinkElement,
    p: *mut *mut IHTMLStyleSheet,
) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLinkElement_put_disabled(
    mut iface: *mut IHTMLLinkElement,
    mut v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut nsres: nsresult = 0;
    TRACE!("(%p)->(%x)\n", This, v as i32);
    nsres = nsIDOMHTMLLinkElement_SetDisabled((*This).nslink, ((v != 0) as i32) as cpp_bool);
    return if nsres >= 0 {
        S_OK
    } else {
        E_FAIL
    };
}

unsafe extern "system" fn HTMLLinkElement_get_disabled(iface: *mut IHTMLLinkElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut ret: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLLinkElement_GetDisabled((*This).nslink, core::ptr::addr_of_mut!(ret));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    *p = if ret != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLLinkElement_put_media(iface: *mut IHTMLLinkElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut nsres: nsresult = 0;
    let mut str: nsAString = core::mem::zeroed();

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);

    nsres = nsIDOMHTMLLinkElement_SetMedia((*This).nslink, core::ptr::addr_of_mut!(str));
    nsAString_Finish(core::ptr::addr_of_mut!(str));

    if NS_FAILED(nsres) {
        ERR!("Set Media(%s) failed: %08x\n", debugstr_w(v as *const WCHAR), nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLLinkElement_get_media(iface: *mut IHTMLLinkElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_IHTMLLinkElement(iface);
    let mut nsres: nsresult = 0;
    let mut str: nsAString = core::mem::zeroed::<nsAString>();
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmllink.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLLinkElement_get_media\0" as *const u8 as *const ::core::ffi::c_char,
            316 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLLinkElement_GetMedia((*This).nslink, core::ptr::addr_of_mut!(str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(str), p);
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLLinkElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLinkElement, element.node)) as *mut HTMLLinkElement
}

unsafe extern "C" fn HTMLLinkElement_QI(iface: *mut HTMLDOMNode, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLLinkElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLLinkElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLLinkElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLLinkElementImpl_put_disabled(
    iface: *mut HTMLDOMNode,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_HTMLDOMNode(iface);
    return IHTMLLinkElement_put_disabled(core::ptr::addr_of_mut!((*This).IHTMLLinkElement_iface), v);
}

unsafe extern "C" fn HTMLLinkElementImpl_get_disabled(iface: *mut HTMLDOMNode, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLLinkElement = impl_from_HTMLDOMNode(iface);
    return IHTMLLinkElement_get_disabled(core::ptr::addr_of_mut!((*This).IHTMLLinkElement_iface), p);
}

unsafe extern "C" fn HTMLLinkElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLLinkElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nslink.is_null() {
        note_cc_edge((*This).nslink as *mut nsISupports, b"This->nslink\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLLinkElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLLinkElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nslink.is_null() {
        let nslink: *mut nsIDOMHTMLLinkElement = (*This).nslink;

        (*This).nslink = core::ptr::null_mut();
        nsIDOMHTMLLinkElement_Release(nslink);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLLinkElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLLinkElement = core::ptr::null_mut();
    let mut nsres: nsresult;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLLinkElement>()) as *mut HTMLLinkElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLLinkElement_iface.lpVtbl = core::ptr::addr_of!(HTMLLinkElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLLinkElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLLinkElement_dispex),
    );

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLLinkElement),
        core::ptr::addr_of_mut!((*ret).nslink) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmllink.c by vtbl_gen.py
/// htmllink.c:324 `static const IHTMLLinkElementVtbl HTMLLinkElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLLinkElementVtbl: IHTMLLinkElementVtbl = IHTMLLinkElementVtbl {
    QueryInterface: Some(HTMLLinkElement_QueryInterface),
    AddRef: Some(HTMLLinkElement_AddRef),
    Release: Some(HTMLLinkElement_Release),
    GetTypeInfoCount: Some(HTMLLinkElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLLinkElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLLinkElement_GetIDsOfNames),
    Invoke: Some(HTMLLinkElement_Invoke),
    put_href: Some(HTMLLinkElement_put_href),
    get_href: Some(HTMLLinkElement_get_href),
    put_rel: Some(HTMLLinkElement_put_rel),
    get_rel: Some(HTMLLinkElement_get_rel),
    put_rev: Some(HTMLLinkElement_put_rev),
    get_rev: Some(HTMLLinkElement_get_rev),
    put_type: Some(HTMLLinkElement_put_type),
    get_type: Some(HTMLLinkElement_get_type),
    get_readyState: Some(HTMLLinkElement_get_readyState),
    put_onreadystatechange: Some(HTMLLinkElement_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLLinkElement_get_onreadystatechange),
    put_onload: Some(HTMLLinkElement_put_onload),
    get_onload: Some(HTMLLinkElement_get_onload),
    put_onerror: Some(HTMLLinkElement_put_onerror),
    get_onerror: Some(HTMLLinkElement_get_onerror),
    get_styleSheet: Some(HTMLLinkElement_get_styleSheet),
    put_disabled: Some(HTMLLinkElement_put_disabled),
    get_disabled: Some(HTMLLinkElement_get_disabled),
    put_media: Some(HTMLLinkElement_put_media),
    get_media: Some(HTMLLinkElement_get_media),
};

/// htmllink.c:405 `static const NodeImplVtbl HTMLLinkElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLLinkElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLLinkElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: Some(HTMLLinkElementImpl_put_disabled),
    get_disabled: Some(HTMLLinkElementImpl_get_disabled),
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLLinkElement_traverse),
    unlink: Some(HTMLLinkElement_unlink),
    is_text_edit: None,
};
