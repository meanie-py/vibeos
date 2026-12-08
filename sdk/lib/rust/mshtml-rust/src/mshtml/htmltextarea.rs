use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlnode::get_node;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLTextAreaElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLTextAreaElement_tid,
    NULL_tid,
];

static mut HTMLTextAreaElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLTextAreaElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLTextAreaElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLTextAreaElement {
    pub element: HTMLElement,
    pub IHTMLTextAreaElement_iface: IHTMLTextAreaElement,
    pub nstextarea: *mut nsIDOMHTMLTextAreaElement,
}

unsafe extern "system" fn HTMLTextAreaElement_QueryInterface(
    iface: *mut IHTMLTextAreaElement,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);

    return IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLTextAreaElement_AddRef(iface: *mut IHTMLTextAreaElement) -> ULONG {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTextAreaElement_Release(iface: *mut IHTMLTextAreaElement) -> ULONG {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLTextAreaElement_GetTypeInfoCount(iface: *mut IHTMLTextAreaElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLTextAreaElement_GetTypeInfo(iface: *mut IHTMLTextAreaElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLTextAreaElement_GetIDsOfNames(
    iface: *mut IHTMLTextAreaElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLTextAreaElement_Invoke(iface: *mut IHTMLTextAreaElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLTextAreaElement_get_type(iface: *mut IHTMLTextAreaElement, p: *mut BSTR) -> HRESULT {
    static textareaW: [u16; 9] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x0061, 0x0072, 0x0065, 0x0061, 0x0000];

    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);

    *p = SysAllocString(core::ptr::addr_of!(textareaW) as *const u16);
    if (*p).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLTextAreaElement_put_value(
    iface: *mut IHTMLTextAreaElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut value_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    nsAString_InitDepend(&raw mut value_str, v as *const PRUnichar);
    nsres = nsIDOMHTMLTextAreaElement_SetValue((*This).nstextarea, &raw mut value_str);
    nsAString_Finish(&raw mut value_str);
    if NS_FAILED(nsres) {
        ERR!("SetValue failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTextAreaElement_get_value(
    iface: *mut IHTMLTextAreaElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut value_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);
    nsAString_Init(
        core::ptr::addr_of_mut!(value_str),
        core::ptr::null::<PRUnichar>(),
    );
    nsres = nsIDOMHTMLTextAreaElement_GetValue((*This).nstextarea, core::ptr::addr_of_mut!(value_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(value_str), p);
}

unsafe extern "system" fn HTMLTextAreaElement_put_name(iface: *mut IHTMLTextAreaElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    DPRINT1!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_get_name(
    mut iface: *mut IHTMLTextAreaElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut name_str: nsAString = nsAString {
        v: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        d1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        d2: 0,
        d3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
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
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextAreaElement_get_name\0" as *const u8 as *const ::core::ffi::c_char,
            147 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(name_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTextAreaElement_GetName((*This).nstextarea, core::ptr::addr_of_mut!(name_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(name_str), p);
}

unsafe extern "system" fn HTMLTextAreaElement_put_status(
    iface: *mut IHTMLTextAreaElement,
    v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const i8,
            b"HTMLTextAreaElement_put_status\0" as *const u8 as *const i8,
            157 as i32,
            b"(%p)->()\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_get_status(iface: *mut IHTMLTextAreaElement, p: *mut VARIANT) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_put_disabled(iface: *mut IHTMLTextAreaElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_get_disabled(
    iface: *mut IHTMLTextAreaElement,
    p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextAreaElement_get_disabled\0" as *const u8
                as *const ::core::ffi::c_char,
            178 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_get_form(
    iface: *mut IHTMLTextAreaElement,
    p: *mut *mut IHTMLFormElement,
) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut nsform: *mut nsIDOMHTMLFormElement = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const i8,
            b"HTMLTextAreaElement_get_form\0" as *const u8 as *const i8,
            191 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }

    nsres = nsIDOMHTMLTextAreaElement_GetForm((*This).nstextarea, core::ptr::addr_of_mut!(nsform));
    assert(nsres == NS_OK);

    if nsform.is_null() {
        *p = core::ptr::null_mut();
        return S_OK;
    }

    nsres = nsIDOMHTMLFormElement_QueryInterface(
        nsform,
        core::ptr::addr_of!(IID_nsIDOMNode),
        core::ptr::addr_of_mut!(nsnode) as *mut *mut core::ffi::c_void,
    );
    nsIDOMHTMLFormElement_Release(nsform);
    assert(nsres == NS_OK);

    hres = get_node(
        (*This).element.node.doc,
        nsnode,
        TRUE,
        core::ptr::addr_of_mut!(node),
    );
    nsIDOMNode_Release(nsnode);
    if hres < 0 {
        return hres;
    }

    hres = IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface),
        core::ptr::addr_of!(IID_IHTMLFormElement),
        p as *mut *mut core::ffi::c_void,
    );
    IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface));
    return hres;
}

unsafe extern "system" fn HTMLTextAreaElement_put_defaultValue(
    iface: *mut IHTMLTextAreaElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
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
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTextAreaElement_put_defaultValue\0" as *const u8
                as *const core::ffi::c_char,
            221 as core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMHTMLTextAreaElement_SetDefaultValue((*This).nstextarea, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    return if NS_SUCCEEDED(nsres) {
        S_OK
    } else {
        E_FAIL
    };
}
unsafe extern "system" fn HTMLTextAreaElement_get_defaultValue(iface: *mut IHTMLTextAreaElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    TRACE!("(%p)->(%p)\n", This, p);
    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLTextAreaElement_GetDefaultValue((*This).nstextarea, core::ptr::addr_of_mut!(nsstr));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}

unsafe extern "system" fn HTMLTextAreaElement_select(iface: *mut IHTMLTextAreaElement) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0".as_ptr() as *const i8,
            b"HTMLTextAreaElement_select\0".as_ptr() as *const i8,
            245 as i32,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_put_onchange(
    mut iface: *mut IHTMLTextAreaElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextAreaElement_put_onchange\0" as *const u8
                as *const ::core::ffi::c_char,
            252 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_get_onchange(
    iface: *mut IHTMLTextAreaElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0".as_ptr() as *const i8,
            b"HTMLTextAreaElement_get_onchange\0".as_ptr() as *const i8,
            259i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_put_onselect(iface: *mut IHTMLTextAreaElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_get_onselect(
    iface: *mut IHTMLTextAreaElement,
    p: *mut VARIANT,
) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0".as_ptr() as *const i8,
            b"HTMLTextAreaElement_get_onselect\0".as_ptr() as *const i8,
            273i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_put_readOnly(iface: *mut IHTMLTextAreaElement, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLTextAreaElement_SetReadOnly((*This).nstextarea, (v as i32 != VARIANT_FALSE) as i32 as cpp_bool);
    if NS_FAILED(nsres) {
        ERR!("SetReadOnly failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLTextAreaElement_get_readOnly(iface: *mut IHTMLTextAreaElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    let mut b: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLTextAreaElement_GetReadOnly((*This).nstextarea, core::ptr::addr_of_mut!(b));
    if NS_FAILED(nsres) {
        ERR!("GetReadOnly failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if b != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLTextAreaElement_put_rows(iface: *mut IHTMLTextAreaElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0".as_ptr() as *const i8,
            b"HTMLTextAreaElement_put_rows\0".as_ptr() as *const i8,
            314i32,
            b"(%p)->(%d)\n\0".as_ptr() as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_get_rows(iface: *mut IHTMLTextAreaElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int)
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLTextAreaElement_get_rows\0" as *const u8 as *const core::ffi::c_char,
            321 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_put_cols(
    mut iface: *mut IHTMLTextAreaElement,
    mut v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextAreaElement_put_cols\0" as *const u8 as *const ::core::ffi::c_char,
            328 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_get_cols(iface: *mut IHTMLTextAreaElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_put_wrap(
    mut iface: *mut IHTMLTextAreaElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLTextAreaElement_put_wrap\0" as *const u8 as *const ::core::ffi::c_char,
            342 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLTextAreaElement_get_wrap(
    mut iface: *mut IHTMLTextAreaElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmltextarea.c\0"
                as *const u8 as *const i8,
            b"HTMLTextAreaElement_get_wrap\0" as *const u8 as *const i8,
            349 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLTextAreaElement_createTextRange(iface: *mut IHTMLTextAreaElement, range: *mut *mut IHTMLTxtRange) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_IHTMLTextAreaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLTextAreaElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLTextAreaElement, element.node)) as *mut HTMLTextAreaElement
}

unsafe extern "C" fn HTMLTextAreaElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLTextAreaElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmltextarea.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLTextAreaElement_QI\0" as *const u8 as *const core::ffi::c_char,
                409 as core::ffi::c_int,
                b"(%p)->(IID_IUnknown %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IHTMLTextAreaElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmltextarea.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLTextAreaElement_QI\0" as *const u8 as *const core::ffi::c_char,
                412 as core::ffi::c_int,
                b"(%p)->(IID_IDispatch %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IHTMLTextAreaElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLTextAreaElement, riid) {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/win32/mshtml/htmltextarea.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLTextAreaElement_QI\0" as *const u8 as *const core::ffi::c_char,
                415 as core::ffi::c_int,
                b"(%p)->(IID_IHTMLTextAreaElement %p)\n\0" as *const u8 as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = &raw mut (*This).IHTMLTextAreaElement_iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
}

unsafe extern "C" fn HTMLTextAreaElementImpl_put_disabled(iface: *mut HTMLDOMNode, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_HTMLDOMNode(iface);
    return IHTMLTextAreaElement_put_disabled(core::ptr::addr_of_mut!((*This).IHTMLTextAreaElement_iface), v);
}

unsafe extern "C" fn HTMLTextAreaElementImpl_get_disabled(iface: *mut HTMLDOMNode, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLTextAreaElement = impl_from_HTMLDOMNode(iface);
    return IHTMLTextAreaElement_get_disabled(core::ptr::addr_of_mut!((*This).IHTMLTextAreaElement_iface), p);
}

unsafe extern "C" fn HTMLTextAreaElement_is_text_edit(iface: *mut HTMLDOMNode) -> BOOL {
    TRUE
}

unsafe extern "C" fn HTMLTextAreaElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let This: *mut HTMLTextAreaElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nstextarea.is_null() {
        note_cc_edge((*This).nstextarea as *mut nsISupports, b"This->nstextarea\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLTextAreaElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLTextAreaElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nstextarea.is_null() {
        let nstextarea: *mut nsIDOMHTMLTextAreaElement = (*This).nstextarea;

        (*This).nstextarea = core::ptr::null_mut();
        nsIDOMHTMLTextAreaElement_Release(nstextarea);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLTextAreaElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLTextAreaElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLTextAreaElement>() as usize)
        as *mut HTMLTextAreaElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLTextAreaElement_iface.lpVtbl = core::ptr::addr_of!(HTMLTextAreaElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLTextAreaElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLTextAreaElement_dispex),
    );

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLTextAreaElement),
        core::ptr::addr_of_mut!((*ret).nstextarea) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmltextarea.c by vtbl_gen.py
/// htmltextarea.c:361 `static const IHTMLTextAreaElementVtbl HTMLTextAreaElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTextAreaElementVtbl: IHTMLTextAreaElementVtbl = IHTMLTextAreaElementVtbl {
    QueryInterface: Some(HTMLTextAreaElement_QueryInterface),
    AddRef: Some(HTMLTextAreaElement_AddRef),
    Release: Some(HTMLTextAreaElement_Release),
    GetTypeInfoCount: Some(HTMLTextAreaElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLTextAreaElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLTextAreaElement_GetIDsOfNames),
    Invoke: Some(HTMLTextAreaElement_Invoke),
    get_type: Some(HTMLTextAreaElement_get_type),
    put_value: Some(HTMLTextAreaElement_put_value),
    get_value: Some(HTMLTextAreaElement_get_value),
    put_name: Some(HTMLTextAreaElement_put_name),
    get_name: Some(HTMLTextAreaElement_get_name),
    put_status: Some(HTMLTextAreaElement_put_status),
    get_status: Some(HTMLTextAreaElement_get_status),
    put_disabled: Some(HTMLTextAreaElement_put_disabled),
    get_disabled: Some(HTMLTextAreaElement_get_disabled),
    get_form: Some(HTMLTextAreaElement_get_form),
    put_defaultValue: Some(HTMLTextAreaElement_put_defaultValue),
    get_defaultValue: Some(HTMLTextAreaElement_get_defaultValue),
    select: Some(HTMLTextAreaElement_select),
    put_onchange: Some(HTMLTextAreaElement_put_onchange),
    get_onchange: Some(HTMLTextAreaElement_get_onchange),
    put_onselect: Some(HTMLTextAreaElement_put_onselect),
    get_onselect: Some(HTMLTextAreaElement_get_onselect),
    put_readOnly: Some(HTMLTextAreaElement_put_readOnly),
    get_readOnly: Some(HTMLTextAreaElement_get_readOnly),
    put_rows: Some(HTMLTextAreaElement_put_rows),
    get_rows: Some(HTMLTextAreaElement_get_rows),
    put_cols: Some(HTMLTextAreaElement_put_cols),
    get_cols: Some(HTMLTextAreaElement_get_cols),
    put_wrap: Some(HTMLTextAreaElement_put_wrap),
    get_wrap: Some(HTMLTextAreaElement_get_wrap),
    createTextRange: Some(HTMLTextAreaElement_createTextRange),
};

/// htmltextarea.c:464 `static const NodeImplVtbl HTMLTextAreaElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLTextAreaElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLTextAreaElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: Some(HTMLTextAreaElementImpl_put_disabled),
    get_disabled: Some(HTMLTextAreaElementImpl_get_disabled),
    get_document: None,
    get_readystate: None,
    get_dispid: None,
    invoke: None,
    bind_to_tree: None,
    traverse: Some(HTMLTextAreaElement_traverse),
    unlink: Some(HTMLTextAreaElement_unlink),
    is_text_edit: Some(HTMLTextAreaElement_is_text_edit),
};
