use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::dispex::dispex_query_interface;
use crate::mshtml::dispex::get_dispid_type;
use crate::mshtml::htmlelem::get_elem_attr_value_by_dispid;
use crate::mshtml::dispex::init_dispex;
use crate::mshtml::dispex::release_dispex;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLDOMAttribute_iface_tids: [tid_t; 3] =
    [IHTMLDOMAttribute_tid, IHTMLDOMAttribute2_tid, NULL_tid];

static mut HTMLDOMAttribute_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLDOMAttribute_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLDOMAttribute_iface_tids as *const tid_t,
    }
};

static HTMLDOMATTRIBUTE_ADDREF_FILE: [u8; 0] = [];

unsafe extern "system" fn HTMLDOMAttribute_QueryInterface(iface: *mut IHTMLDOMAttribute, riid: REFIID, ppv: *mut *mut c_void) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);

    TRACE!("(%p)->(%s %p)\n", This, debugstr_mshtml_guid(riid), ppv);

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IHTMLDOMAttribute_iface as *mut c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDOMAttribute, riid) {
        *ppv = &raw mut (*This).IHTMLDOMAttribute_iface as *mut c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLDOMAttribute2, riid) {
        *ppv = &raw mut (*This).IHTMLDOMAttribute2_iface as *mut c_void;
    } else if dispex_query_interface(&raw mut (*This).dispex, riid, ppv) != 0 {
        return if !(*ppv).is_null() {
            S_OK
        } else {
            E_NOINTERFACE
        };
    } else {
        WARN!("%s not supported\n", debugstr_mshtml_guid(riid));
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn HTMLDOMAttribute_AddRef(iface: *mut IHTMLDOMAttribute) -> ULONG {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    let mut ref_0: LONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as LONG;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDOMAttribute_AddRef\0" as *const u8 as *const core::ffi::c_char,
            56 as core::ffi::c_int,
            b"(%p) ref=%d\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            ref_0,
        );
    }
    return ref_0 as ULONG;
}

unsafe extern "system" fn HTMLDOMAttribute_Release(iface: *mut IHTMLDOMAttribute) -> ULONG {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    let ref_: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_));

    if ref_ == 0 {
        assert((*This).elem.is_null());
        release_dispex(core::ptr::addr_of_mut!((*This).dispex));
        heap_free((*This).name);
        heap_free(This);
    }

    return ref_ as ULONG;
}

unsafe extern "system" fn HTMLDOMAttribute_GetTypeInfoCount(iface: *mut IHTMLDOMAttribute, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLDOMAttribute_GetTypeInfo(
    iface: *mut IHTMLDOMAttribute,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLDOMAttribute_GetIDsOfNames(iface: *mut IHTMLDOMAttribute, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLDOMAttribute_Invoke(iface: *mut IHTMLDOMAttribute, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLDOMAttribute_get_nodeName(iface: *mut IHTMLDOMAttribute, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);

    if (*This).elem.is_null() {
        if (*This).name.is_null() {
            return E_FAIL;
        }

        *p = SysAllocString((*This).name);
        return if !(*p).is_null() { S_OK } else { E_OUTOFMEMORY };
    }

    return IDispatchEx_GetMemberName(&raw mut (*(*This).elem).node.event_target.dispex.IDispatchEx_iface, (*This).dispid, p);
}

unsafe extern "system" fn HTMLDOMAttribute_put_nodeValue(iface: *mut IHTMLDOMAttribute, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    let mut dispidNamed: DISPID = DISPID_PROPERTYPUT;
    let mut dp: DISPPARAMS = DISPPARAMS {
        rgvarg: &raw mut v,
        rgdispidNamedArgs: &raw mut dispidNamed,
        cArgs: 1 as UINT,
        cNamedArgs: 1 as UINT,
    };
    let mut ei: EXCEPINFO = core::mem::zeroed();
    let mut ret: VARIANT = core::mem::zeroed();

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute_put_nodeValue\0" as *const u8 as *const ::core::ffi::c_char,
            136 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    if (*This).elem.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlattr.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLDOMAttribute_put_nodeValue\0" as *const u8
                    as *const ::core::ffi::c_char,
                139 as ::core::ffi::c_int,
                b"NULL This->elem\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_UNEXPECTED;
    }
    memset(
        &raw mut ei as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<EXCEPINFO>() as size_t,
    );
    return IDispatchEx_InvokeEx(
        &raw mut (*(*This).elem).node.event_target.dispex.IDispatchEx_iface,
        (*This).dispid,
        LOCALE_SYSTEM_DEFAULT,
        DISPATCH_PROPERTYPUT as WORD,
        &raw mut dp,
        &raw mut ret,
        &raw mut ei,
        core::ptr::null_mut(),
    );
}

unsafe extern "system" fn HTMLDOMAttribute_get_nodeValue(iface: *mut IHTMLDOMAttribute, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    if (*This).elem.is_null() {
        return E_UNEXPECTED;
    }
    return get_elem_attr_value_by_dispid((*This).elem, (*This).dispid, 0, p);
}

unsafe extern "system" fn HTMLDOMAttribute_get_specified(iface: *mut IHTMLDOMAttribute, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute(iface);
    let mut nsattr: *mut nsIDOMAttr = core::ptr::null_mut();
    let mut nsname: nsAString = core::mem::zeroed();
    let mut name: BSTR = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*This).elem.is_null() || (*(*This).elem).nselem.is_null() {
        return E_UNEXPECTED;
    }

    if get_dispid_type((*This).dispid) != DISPEXPROP_BUILTIN {
        *p = VARIANT_TRUE;
        return S_OK;
    }

    hres = IDispatchEx_GetMemberName(
        core::ptr::addr_of_mut!((*(*This).elem).node.event_target.dispex.IDispatchEx_iface),
        (*This).dispid,
        core::ptr::addr_of_mut!(name),
    );
    if hres < 0 {
        return hres;
    }

    /* FIXME: This is not exactly right, we have some attributes that don't map directly to Gecko attributes. */
    nsAString_InitDepend(core::ptr::addr_of_mut!(nsname), name);
    nsres = nsIDOMHTMLElement_GetAttributeNode(
        (*(*This).elem).nselem,
        core::ptr::addr_of_mut!(nsname),
        core::ptr::addr_of_mut!(nsattr),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(nsname));
    SysFreeString(name);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    /* If the Gecko attribute node can be found, we know that the attribute is specified.
       There is no point in calling GetSpecified */
    if !nsattr.is_null() {
        nsIDOMAttr_Release(nsattr);
        *p = VARIANT_TRUE;
    } else {
        *p = VARIANT_FALSE;
    }
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLDOMAttribute2(
    iface: *mut IHTMLDOMAttribute2,
) -> *mut HTMLDOMAttribute {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLDOMAttribute, IHTMLDOMAttribute2_iface)) as *mut HTMLDOMAttribute
}

unsafe extern "system" fn HTMLDOMAttribute2_QueryInterface(iface: *mut IHTMLDOMAttribute2, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IHTMLDOMAttribute_QueryInterface(core::ptr::addr_of_mut!((*This).IHTMLDOMAttribute_iface), riid, ppv);
}

unsafe extern "system" fn HTMLDOMAttribute2_AddRef(iface: *mut IHTMLDOMAttribute2) -> ULONG {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IHTMLDOMAttribute_AddRef(core::ptr::addr_of_mut!((*This).IHTMLDOMAttribute_iface));
}

unsafe extern "system" fn HTMLDOMAttribute2_Release(iface: *mut IHTMLDOMAttribute2) -> ULONG {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IHTMLDOMAttribute_Release(core::ptr::addr_of_mut!((*This).IHTMLDOMAttribute_iface));
}
unsafe extern "system" fn HTMLDOMAttribute2_GetTypeInfoCount(iface: *mut IHTMLDOMAttribute2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLDOMAttribute2_GetTypeInfo(iface: *mut IHTMLDOMAttribute2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLDOMAttribute2_GetIDsOfNames(iface: *mut IHTMLDOMAttribute2, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLDOMAttribute2_Invoke(
    iface: *mut IHTMLDOMAttribute2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).dispex.IDispatchEx_iface),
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
unsafe extern "system" fn HTMLDOMAttribute2_get_name(
    mut iface: *mut IHTMLDOMAttribute2,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute2_get_name\0" as *const u8 as *const ::core::ffi::c_char,
            277 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_put_value(
    mut iface: *mut IHTMLDOMAttribute2,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute2_put_value\0" as *const u8 as *const ::core::ffi::c_char,
            284 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const u16),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_value(iface: *mut IHTMLDOMAttribute2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    let mut val: VARIANT = core::mem::zeroed();
    let mut hres: HRESULT;

    if (*This).elem.is_null() {
        return E_UNEXPECTED;
    }

    hres = get_elem_attr_value_by_dispid(
        (*This).elem,
        (*This).dispid,
        ATTRFLAG_ASSTRING,
        core::ptr::addr_of_mut!(val),
    );
    if hres < 0 {
        return hres;
    }

    assert(V_VT(core::ptr::addr_of_mut!(val)) == VT_BSTR);
    *p = V_BSTR(core::ptr::addr_of_mut!(val));
    if (*p).is_null() && {
        *p = SysAllocStringLen(core::ptr::null(), 0);
        (*p).is_null()
    } {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_expando(iface: *mut IHTMLDOMAttribute2, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);

    *p = (if get_dispid_type((*This).dispid) == DISPEXPROP_BUILTIN {
        VARIANT_FALSE
    } else {
        VARIANT_TRUE
    }) as VARIANT_BOOL;
    return S_OK;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_nodeType(
    iface: *mut IHTMLDOMAttribute2,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const i8,
            b"HTMLDOMAttribute2_get_nodeType\0" as *const u8 as *const i8,
            325 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_parentNode(
    mut iface: *mut IHTMLDOMAttribute2,
    mut p: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute2_get_parentNode\0" as *const u8 as *const ::core::ffi::c_char,
            332 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_get_childNodes(iface: *mut IHTMLDOMAttribute2, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_firstChild(
    mut iface: *mut IHTMLDOMAttribute2,
    mut p: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const i8,
            b"HTMLDOMAttribute2_get_firstChild\0" as *const u8 as *const i8,
            346 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_lastChild(
    mut iface: *mut IHTMLDOMAttribute2,
    mut p: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDOMAttribute2_get_lastChild\0" as *const u8 as *const core::ffi::c_char,
            353 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_get_previousSibling(
    iface: *mut IHTMLDOMAttribute2,
    p: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute2_get_previousSibling\0" as *const u8 as *const ::core::ffi::c_char,
            360 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_get_nextSibling(
    mut iface: *mut IHTMLDOMAttribute2,
    mut p: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute2_get_nextSibling\0" as *const u8 as *const ::core::ffi::c_char,
            367 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_get_attributes(
    iface: *mut IHTMLDOMAttribute2,
    p: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLDOMAttribute2_get_attributes\0" as *const u8 as *const core::ffi::c_char,
            374 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_get_ownerDocument(
    mut iface: *mut IHTMLDOMAttribute2,
    mut p: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLDOMAttribute2_get_ownerDocument\0" as *const u8 as *const ::core::ffi::c_char,
            381 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_insertBefore(iface: *mut IHTMLDOMAttribute2, newChild: *mut IHTMLDOMNode, refChild: VARIANT, node: *mut *mut IHTMLDOMNode) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLDOMAttribute2_replaceChild(
    iface: *mut IHTMLDOMAttribute2,
    newChild: *mut IHTMLDOMNode,
    oldChild: *mut IHTMLDOMNode,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0".as_ptr() as *const i8,
            b"HTMLDOMAttribute2_replaceChild\0".as_ptr() as *const i8,
            397 as i32,
            b"(%p)->(%p %p %p)\n\0".as_ptr() as *const i8,
            This,
            newChild,
            oldChild,
            node,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_removeChild(
    iface: *mut IHTMLDOMAttribute2,
    oldChild: *mut IHTMLDOMNode,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_appendChild(
    iface: *mut IHTMLDOMAttribute2,
    newChild: *mut IHTMLDOMNode,
    node: *mut *mut IHTMLDOMNode,
) -> HRESULT {
    let This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlattr.c\0".as_ptr() as *const i8,
            b"HTMLDOMAttribute2_appendChild\0".as_ptr() as *const i8,
            413 as i32,
            b"(%p)->(%p %p)\n\0".as_ptr() as *const i8,
            This,
            newChild,
            node,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_hasChildNodes(
    iface: *mut IHTMLDOMAttribute2,
    fChildren: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLDOMAttribute2_cloneNode(iface: *mut IHTMLDOMAttribute2, fDeep: VARIANT_BOOL, clonedNode: *mut *mut IHTMLDOMAttribute) -> HRESULT {
    let mut This: *mut HTMLDOMAttribute = impl_from_IHTMLDOMAttribute2(iface);
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLDOMAttribute_Create(
    name: *const WCHAR,
    elem: *mut HTMLElement,
    dispid: DISPID,
    attr: *mut *mut HTMLDOMAttribute,
) -> HRESULT {
    let mut col: *mut HTMLAttributeCollection = core::ptr::null_mut();
    let mut ret: *mut HTMLDOMAttribute = core::ptr::null_mut();
    let mut hres: HRESULT;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLDOMAttribute>() as size_t) as *mut HTMLDOMAttribute;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLDOMAttribute_iface.lpVtbl = &raw const HTMLDOMAttributeVtbl;
    (*ret).IHTMLDOMAttribute2_iface.lpVtbl = &raw const HTMLDOMAttribute2Vtbl;
    (*ret).ref_ = 1;
    (*ret).dispid = dispid;
    (*ret).elem = elem;

    init_dispex(
        &raw mut (*ret).dispex,
        &raw mut (*ret).IHTMLDOMAttribute_iface as *mut IUnknown,
        &raw mut HTMLDOMAttribute_dispex,
    );

    /* For attributes attached to an element, (elem,dispid) pair should be valid used for its operation. */
    if !elem.is_null() {
        hres = HTMLElement_get_attr_col(&raw mut (*elem).node, &raw mut col);
        if hres < 0 {
            IHTMLDOMAttribute_Release(&raw mut (*ret).IHTMLDOMAttribute_iface);
            return hres;
        }
        IHTMLAttributeCollection_Release(&raw mut (*col).IHTMLAttributeCollection_iface);

        list_add_tail(
            &raw mut (*(*elem).attrs).attrs,
            &raw mut (*ret).entry,
        );
    }

    /* For detached attributes we may still do most operations if we have its name available. */
    if !name.is_null() {
        (*ret).name = heap_strdupW(name as LPCWSTR) as *mut WCHAR;
        if (*ret).name.is_null() {
            IHTMLDOMAttribute_Release(&raw mut (*ret).IHTMLDOMAttribute_iface);
            return E_OUTOFMEMORY;
        }
    }

    *attr = ret;
    return S_OK;
}

// COM vtable tables — generated from htmlattr.c by vtbl_gen.py
/// htmlattr.c:207 `static const IHTMLDOMAttributeVtbl HTMLDOMAttributeVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMAttributeVtbl: IHTMLDOMAttributeVtbl = IHTMLDOMAttributeVtbl {
    QueryInterface: Some(HTMLDOMAttribute_QueryInterface),
    AddRef: Some(HTMLDOMAttribute_AddRef),
    Release: Some(HTMLDOMAttribute_Release),
    GetTypeInfoCount: Some(HTMLDOMAttribute_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMAttribute_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMAttribute_GetIDsOfNames),
    Invoke: Some(HTMLDOMAttribute_Invoke),
    get_nodeName: Some(HTMLDOMAttribute_get_nodeName),
    put_nodeValue: Some(HTMLDOMAttribute_put_nodeValue),
    get_nodeValue: Some(HTMLDOMAttribute_get_nodeValue),
    get_specified: Some(HTMLDOMAttribute_get_specified),
};

/// htmlattr.c:432 `static const IHTMLDOMAttribute2Vtbl HTMLDOMAttribute2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLDOMAttribute2Vtbl: IHTMLDOMAttribute2Vtbl = IHTMLDOMAttribute2Vtbl {
    QueryInterface: Some(HTMLDOMAttribute2_QueryInterface),
    AddRef: Some(HTMLDOMAttribute2_AddRef),
    Release: Some(HTMLDOMAttribute2_Release),
    GetTypeInfoCount: Some(HTMLDOMAttribute2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLDOMAttribute2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLDOMAttribute2_GetIDsOfNames),
    Invoke: Some(HTMLDOMAttribute2_Invoke),
    get_name: Some(HTMLDOMAttribute2_get_name),
    put_value: Some(HTMLDOMAttribute2_put_value),
    get_value: Some(HTMLDOMAttribute2_get_value),
    get_expando: Some(HTMLDOMAttribute2_get_expando),
    get_nodeType: Some(HTMLDOMAttribute2_get_nodeType),
    get_parentNode: Some(HTMLDOMAttribute2_get_parentNode),
    get_childNodes: Some(HTMLDOMAttribute2_get_childNodes),
    get_firstChild: Some(HTMLDOMAttribute2_get_firstChild),
    get_lastChild: Some(HTMLDOMAttribute2_get_lastChild),
    get_previousSibling: Some(HTMLDOMAttribute2_get_previousSibling),
    get_nextSibling: Some(HTMLDOMAttribute2_get_nextSibling),
    get_attributes: Some(HTMLDOMAttribute2_get_attributes),
    get_ownerDocument: Some(HTMLDOMAttribute2_get_ownerDocument),
    insertBefore: Some(HTMLDOMAttribute2_insertBefore),
    replaceChild: Some(HTMLDOMAttribute2_replaceChild),
    removeChild: Some(HTMLDOMAttribute2_removeChild),
    appendChild: Some(HTMLDOMAttribute2_appendChild),
    hasChildNodes: Some(HTMLDOMAttribute2_hasChildNodes),
    cloneNode: Some(HTMLDOMAttribute2_cloneNode),
};
