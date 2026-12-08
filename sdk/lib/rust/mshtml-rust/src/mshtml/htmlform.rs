use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlelem::get_elem_attr_value;
use crate::mshtml::htmlnode::get_node;
use crate::mshtml::htmlanchor::get_target_window;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLFormElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLFormElement_tid,
    NULL_tid,
];

static mut HTMLFormElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLFormElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLFormElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLFormElement {
    pub element: HTMLElement,
    pub IHTMLFormElement_iface: IHTMLFormElement,
    pub nsform: *mut nsIDOMHTMLFormElement,
}

static HTMLFORMELEMENT_GET_DIR_FILE: &[u8] = b"dll/win32/mshtml/htmlform.c\0";

unsafe extern "C" fn htmlform_item(This: *mut HTMLFormElement, i: ::core::ffi::c_int, ret: *mut *mut IDispatch) -> HRESULT {
    let mut elements: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut item: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    nsres = nsIDOMHTMLFormElement_GetElements((*This).nsform, &raw mut elements);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsres = nsIDOMHTMLCollection_Item(elements, i as UINT32, &raw mut item);
    nsIDOMHTMLCollection_Release(elements);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    if !item.is_null() {
        hres = get_node((*This).element.node.doc, item, TRUE, &raw mut node);
        if hres < 0 {
            return hres;
        }

        nsIDOMNode_Release(item);
        *ret = &raw mut (*node).IHTMLDOMNode_iface as *mut IDispatch;
    } else {
        *ret = core::ptr::null_mut();
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLFormElement(
    iface: *mut IHTMLFormElement,
) -> *mut HTMLFormElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFormElement, IHTMLFormElement_iface)) as *mut HTMLFormElement
}

unsafe extern "system" fn HTMLFormElement_QueryInterface(
    iface: *mut IHTMLFormElement,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);

    return IHTMLDOMNode_QueryInterface(&raw mut (*This).element.node.IHTMLDOMNode_iface, riid, ppv);
}

unsafe extern "system" fn HTMLFormElement_AddRef(iface: *mut IHTMLFormElement) -> ULONG {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLFormElement_Release(iface: *mut IHTMLFormElement) -> ULONG {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLFormElement_GetTypeInfoCount(iface: *mut IHTMLFormElement, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLFormElement_GetTypeInfo(
    iface: *mut IHTMLFormElement,
    iTInfo: UINT32,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}

unsafe extern "system" fn HTMLFormElement_GetIDsOfNames(iface: *mut IHTMLFormElement, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLFormElement_Invoke(iface: *mut IHTMLFormElement, dispIdMember: DISPID, riid: REFIID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    return IDispatchEx_Invoke(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLFormElement_put_action(iface: *mut IHTMLFormElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut action_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(action_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLFormElement_SetAction((*This).nsform, core::ptr::addr_of_mut!(action_str));
    nsAString_Finish(core::ptr::addr_of_mut!(action_str));
    if NS_FAILED(nsres) {
        ERR!("SetAction failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLFormElement_get_action(iface: *mut IHTMLFormElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut action_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(action_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLFormElement_GetAction((*This).nsform, core::ptr::addr_of_mut!(action_str));
    if NS_SUCCEEDED(nsres) {
        let mut action: *const PRUnichar = core::ptr::null::<PRUnichar>();
        nsAString_GetData(core::ptr::addr_of_mut!(action_str), core::ptr::addr_of_mut!(action));
        hres = nsuri_to_url(action as LPCWSTR, FALSE, p);
    } else {
        ERR!("GetAction failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(action_str));
    return hres;
}

unsafe extern "system" fn HTMLFormElement_put_dir(iface: *mut IHTMLFormElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const i8,
            b"HTMLFormElement_put_dir\0" as *const u8 as *const i8,
            169i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            wine_dbgstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFormElement_get_dir(
    mut iface: *mut IHTMLFormElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLFormElement_get_dir\0" as *const u8 as *const core::ffi::c_char,
            176 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFormElement_put_encoding(
    iface: *mut IHTMLFormElement,
    v: BSTR,
) -> HRESULT {
    static urlencodedW: [WCHAR; 34] = [
    0x0061u16, 0x0070, 0x0070, 0x006C, 0x0069, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x002F, 0x0078, 0x002D, 0x0077, 0x0077, 0x0077, 0x002D, 0x0066, 0x006F,
    0x0072, 0x006D, 0x002D, 0x0075, 0x0072, 0x006C, 0x0065, 0x006E, 0x0063, 0x006F,
    0x0064, 0x0065, 0x0064, 0x0000,
];
    static dataW: [WCHAR; 20] = [
    0x006Du16, 0x0075, 0x006C, 0x0074, 0x0069, 0x0070, 0x0061, 0x0072, 0x0074, 0x002F,
    0x0066, 0x006F, 0x0072, 0x006D, 0x002D, 0x0064, 0x0061, 0x0074, 0x0061, 0x0000,
];
    static plainW: [WCHAR; 11] = [
    0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0070, 0x006C, 0x0061, 0x0069, 0x006E,
    0x0000,
];

    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut encoding_str: nsAString = __WIDL_nsiface_generated_name_0000000B {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;

    if lstrcmpiW(v as LPCWSTR, &raw const urlencodedW as LPCWSTR) != 0
        && lstrcmpiW(v as LPCWSTR, &raw const dataW as LPCWSTR) != 0
        && lstrcmpiW(v as LPCWSTR, &raw const plainW as LPCWSTR) != 0
    {
        WARN!("incorrect enctype\n");
        return E_INVALIDARG;
    }

    nsAString_InitDepend(&raw mut encoding_str, v as *const PRUnichar);
    nsres = nsIDOMHTMLFormElement_SetEnctype((*This).nsform, &raw mut encoding_str);
    nsAString_Finish(&raw mut encoding_str);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLFormElement_get_encoding(
    mut iface: *mut IHTMLFormElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut encoding_str: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;
    TRACE!("(%p)->(%p)\n", This, p);
    nsAString_Init(&raw mut encoding_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLFormElement_GetEnctype((*This).nsform, &raw mut encoding_str);
    return return_nsstr(nsres, &raw mut encoding_str, p);
}

unsafe extern "system" fn HTMLFormElement_put_method(iface: *mut IHTMLFormElement, v: BSTR) -> HRESULT {
    static postW: [u16; 5] = [0x0050u16, 0x004F, 0x0053, 0x0054, 0x0000];
    static getW: [u16; 4] = [0x0047u16, 0x0045, 0x0054, 0x0000];

    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut method_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    if lstrcmpiW(v as LPCWSTR, core::ptr::addr_of!(postW) as LPCWSTR) != 0
        && lstrcmpiW(v as LPCWSTR, core::ptr::addr_of!(getW) as LPCWSTR) != 0
    {
        WARN!("unrecognized method\n");
        return E_INVALIDARG;
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(method_str), v as *const u16);
    nsres = nsIDOMHTMLFormElement_SetMethod((*This).nsform, core::ptr::addr_of_mut!(method_str));
    nsAString_Finish(core::ptr::addr_of_mut!(method_str));
    if NS_FAILED(nsres) != 0 {
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLFormElement_get_method(
    iface: *mut IHTMLFormElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut method_str: nsAString = nsAString {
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
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLFormElement_get_method\0" as *const u8 as *const core::ffi::c_char,
            252 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }

    nsAString_Init(core::ptr::addr_of_mut!(method_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLFormElement_GetMethod((*This).nsform, core::ptr::addr_of_mut!(method_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(method_str), p);
}
unsafe extern "system" fn HTMLFormElement_get_elements(
    mut iface: *mut IHTMLFormElement,
    mut p: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_get_elements\0" as *const u8 as *const ::core::ffi::c_char,
            263 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    *p = &raw mut (*This).IHTMLFormElement_iface as *mut IDispatch;
    IDispatch_AddRef(*p);
    return S_OK;
}

unsafe extern "system" fn HTMLFormElement_put_target(iface: *mut IHTMLFormElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);

    nsres = nsIDOMHTMLFormElement_SetTarget((*This).nsform, core::ptr::addr_of_mut!(str));

    nsAString_Finish(core::ptr::addr_of_mut!(str));
    if NS_FAILED(nsres) {
        ERR!("Set Target(%s) failed: %08x\n", wine_dbgstr_w(v as *const WCHAR), nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLFormElement_get_target(
    mut iface: *mut IHTMLFormElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut str: nsAString = nsAString {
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
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_get_target\0" as *const u8 as *const ::core::ffi::c_char,
            297 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut str, ::core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLFormElement_GetTarget((*This).nsform, &raw mut str);
    return return_nsstr(nsres, &raw mut str, p);
}
unsafe extern "system" fn HTMLFormElement_put_name(
    mut iface: *mut IHTMLFormElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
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
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_put_name\0" as *const u8 as *const ::core::ffi::c_char,
            311 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            wine_dbgstr_w(v as *const WCHAR),
        );
    }
    nsAString_InitDepend(&raw mut name_str, v as *const PRUnichar);
    nsres = nsIDOMHTMLFormElement_SetName((*This).nsform, &raw mut name_str);
    nsAString_Finish(&raw mut name_str);
    if NS_FAILED(nsres) != 0 {
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLFormElement_get_name(iface: *mut IHTMLFormElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const i8,
            b"HTMLFormElement_get_name\0" as *const u8 as *const i8,
            328 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut name_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLFormElement_GetName((*This).nsform, &raw mut name_str);
    return return_nsstr(nsres, &raw mut name_str, p);
}

unsafe extern "system" fn HTMLFormElement_put_onsubmit(
    mut iface: *mut IHTMLFormElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_put_onsubmit\0" as *const u8 as *const ::core::ffi::c_char,
            339 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return set_node_event(
        &raw mut (*This).element.node,
        EVENTID_SUBMIT,
        &raw mut v,
    );
}

unsafe extern "system" fn HTMLFormElement_get_onsubmit(
    mut iface: *mut IHTMLFormElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_get_onsubmit\0" as *const u8 as *const ::core::ffi::c_char,
            348 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return get_node_event(&raw mut (*This).element.node, EVENTID_SUBMIT, p);
}
unsafe extern "system" fn HTMLFormElement_put_onreset(iface: *mut IHTMLFormElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_put_onreset\0" as *const u8 as *const ::core::ffi::c_char,
            356 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFormElement_get_onreset(
    mut iface: *mut IHTMLFormElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0".as_ptr() as *const i8,
            b"HTMLFormElement_get_onreset\0".as_ptr() as *const i8,
            363i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFormElement_submit(iface: *mut IHTMLFormElement) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut this_window: *mut HTMLOuterWindow = core::ptr::null_mut();
    let mut action_uri_str: nsAString = core::mem::zeroed();
    let mut target_str: nsAString = core::mem::zeroed();
    let mut method_str: nsAString = core::mem::zeroed();
    let mut post_stream: *mut nsIInputStream = core::ptr::null_mut();
    let mut is_post_submit: BOOL = FALSE;
    let mut uri: *mut IUri = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;
    let mut use_new_window: BOOL = FALSE;

    if !(*This).element.node.doc.is_null() {
        let doc: *mut HTMLDocumentNode = (*This).element.node.doc;
        if !(*doc).window.is_null() && !(*(*doc).window).base.outer_window.is_null() {
            this_window = (*(*doc).window).base.outer_window;
        }
    }
    if this_window.is_null() {
        return S_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(target_str), core::ptr::null());
    nsres = nsIDOMHTMLFormElement_GetTarget((*This).nsform, core::ptr::addr_of_mut!(target_str));
    if NS_SUCCEEDED(nsres) != 0 {
        window = get_target_window(
            this_window,
            core::ptr::addr_of_mut!(target_str),
            core::ptr::addr_of_mut!(use_new_window),
        );
    }

    if window.is_null() && use_new_window == 0 {
        nsAString_Finish(core::ptr::addr_of_mut!(target_str));
        return S_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(method_str), core::ptr::null());
    nsres = nsIDOMHTMLFormElement_GetMethod((*This).nsform, core::ptr::addr_of_mut!(method_str));
    if NS_SUCCEEDED(nsres) != 0 {
        let mut method: *const PRUnichar = core::ptr::null();

        static mut postW: [u16; 5] = [
            'p' as u16,
            'o' as u16,
            's' as u16,
            't' as u16,
            0,
        ];

        nsAString_GetData(
            core::ptr::addr_of_mut!(method_str),
            core::ptr::addr_of_mut!(method),
        );
        is_post_submit = (strcmpiW(method, core::ptr::addr_of!(postW) as *const PRUnichar) == 0) as BOOL;
    }
    nsAString_Finish(core::ptr::addr_of_mut!(method_str));

    /*
     * FIXME: We currently use our submit implementation for POST submit. We should always use it.
     */
    if !window.is_null() && is_post_submit == 0 {
        nsres = nsIDOMHTMLFormElement_Submit((*This).nsform);
        nsAString_Finish(core::ptr::addr_of_mut!(target_str));
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
        if NS_FAILED(nsres) != 0 {
            ERR!("Submit failed: %08x\n", nsres);
            return E_FAIL;
        }

        return S_OK;
    }

    nsAString_Init(core::ptr::addr_of_mut!(action_uri_str), core::ptr::null());
    nsres = nsIDOMHTMLFormElement_GetFormData(
        (*This).nsform,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(action_uri_str),
        core::ptr::addr_of_mut!(post_stream),
    );
    if NS_SUCCEEDED(nsres) != 0 {
        let mut action_uri: *const PRUnichar = core::ptr::null();

        nsAString_GetData(
            core::ptr::addr_of_mut!(action_uri_str),
            core::ptr::addr_of_mut!(action_uri),
        );
        hres = create_uri(
            action_uri as *const WCHAR,
            0,
            core::ptr::addr_of_mut!(uri),
        );
    } else {
        ERR!("GetFormData failed: %08x\n", nsres);
        hres = E_FAIL;
    }
    nsAString_Finish(core::ptr::addr_of_mut!(action_uri_str));
    if hres >= 0 {
        let mut target: *const PRUnichar = core::ptr::null();

        nsAString_GetData(
            core::ptr::addr_of_mut!(target_str),
            core::ptr::addr_of_mut!(target),
        );
        hres = submit_form(window, target as *const WCHAR, uri, post_stream);
        IUri_Release(uri);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(target_str));
    if !window.is_null() {
        IHTMLWindow2_Release(core::ptr::addr_of_mut!((*window).base.IHTMLWindow2_iface));
    }
    if !post_stream.is_null() {
        nsIInputStream_Release(post_stream);
    }
    return hres;
}

unsafe extern "system" fn HTMLFormElement_reset(mut iface: *mut IHTMLFormElement) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut nsres: nsresult = 0;
    nsres = nsIDOMHTMLFormElement_Reset((*This).nsform);
    if NS_FAILED(nsres) != 0 {
        ERR!("Reset failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLFormElement_put_length(
    mut iface: *mut IHTMLFormElement,
    mut v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_put_length\0" as *const u8 as *const ::core::ffi::c_char,
            475 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFormElement_get_length(iface: *mut IHTMLFormElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLFormElement_GetLength((*This).nsform, p);
    if NS_FAILED(nsres) {
        ERR!("GetLength failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLFormElement__newEnum(
    iface: *mut IHTMLFormElement,
    p: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement__newEnum\0" as *const u8 as *const ::core::ffi::c_char,
            498 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLFormElement_item(
    iface: *mut IHTMLFormElement,
    name: VARIANT,
    index: VARIANT,
    pdisp: *mut *mut IDispatch,
) -> HRESULT {
    let mut name = name;
    let mut index = index;
    let This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);

    if pdisp.is_null() {
        return E_INVALIDARG;
    }
    *pdisp = core::ptr::null_mut::<IDispatch>();

    if V_VT(core::ptr::addr_of_mut!(name)) == VT_I4 {
        if V_I4(core::ptr::addr_of_mut!(name)) < 0 {
            return E_INVALIDARG;
        }
        return htmlform_item(This, V_I4(core::ptr::addr_of_mut!(name)), pdisp);
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLFormElement_tags(
    mut iface: *mut IHTMLFormElement,
    mut tagName: VARIANT,
    mut pdisp: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_IHTMLFormElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlform.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLFormElement_tags\0" as *const u8 as *const ::core::ffi::c_char,
            527 as ::core::ffi::c_int,
            b"(%p)->(v %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            pdisp,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLFormElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLFormElement, element.node)) as *mut HTMLFormElement
}

unsafe extern "C" fn HTMLFormElement_QI(
    iface: *mut HTMLDOMNode,
    riid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        TRACE!("(%p)->(IID_IUnknown %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFormElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        TRACE!("(%p)->(IID_IDispatch %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFormElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLFormElement), riid) != 0 {
        TRACE!("(%p)->(IID_IHTMLFormElement %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFormElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(DIID_DispHTMLFormElement), riid) != 0 {
        TRACE!("(%p)->(DIID_DispHTMLFormElement %p)\n", This, ppv);
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLFormElement_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLFormElement_get_dispid(
    iface: *mut HTMLDOMNode,
    name: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_HTMLDOMNode(iface);
    let mut elements: *mut nsIDOMHTMLCollection = core::ptr::null_mut();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut name_str: nsAString = core::mem::zeroed();
    let mut len: UINT32 = 0;
    let mut i: UINT32 = 0;
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = DISP_E_UNKNOWNNAME;

    static mut nameW: [PRUnichar; 5] = [
        'n' as PRUnichar,
        'a' as PRUnichar,
        'm' as PRUnichar,
        'e' as PRUnichar,
        0,
    ];

    nsres = nsIDOMHTMLFormElement_GetElements((*This).nsform, core::ptr::addr_of_mut!(elements));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    nsres = nsIDOMHTMLCollection_GetLength(elements, core::ptr::addr_of_mut!(len));
    if NS_FAILED(nsres) {
        nsIDOMHTMLCollection_Release(elements);
        return E_FAIL;
    }

    if len > MSHTML_CUSTOM_DISPID_CNT as UINT32 {
        len = MSHTML_CUSTOM_DISPID_CNT as UINT32;
    }

    /* FIXME: Implement in more generic way */
    if '0' as WCHAR <= *name && *name <= '9' as WCHAR {
        let mut end_ptr: *mut WCHAR = core::ptr::null_mut();

        i = strtoulW(name, core::ptr::addr_of_mut!(end_ptr), 10 as ::core::ffi::c_int) as UINT32;
        if *end_ptr == 0 && i < len {
            *pid = (MSHTML_DISPID_CUSTOM_MIN as UINT32).wrapping_add(i) as DISPID;
            return S_OK;
        }
    }

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
    i = 0 as UINT32;
    while i < len {
        let mut nsitem: *mut nsIDOMNode = core::ptr::null_mut();
        let mut nshtml_elem: *mut nsIDOMHTMLElement = core::ptr::null_mut();
        let mut str: *const PRUnichar = core::ptr::null();

        nsres = nsIDOMHTMLCollection_Item(elements, i, core::ptr::addr_of_mut!(nsitem));
        if NS_FAILED(nsres) {
            hres = E_FAIL;
            break;
        }

        nsres = nsIDOMNode_QueryInterface(
            nsitem,
            core::ptr::addr_of!(IID_nsIDOMHTMLElement),
            core::ptr::addr_of_mut!(nshtml_elem) as *mut *mut ::core::ffi::c_void,
        );
        nsIDOMNode_Release(nsitem);
        if NS_FAILED(nsres) {
            hres = E_FAIL;
            break;
        }

        /* compare by id attr */
        nsres = nsIDOMHTMLElement_GetId(nshtml_elem, core::ptr::addr_of_mut!(nsstr));
        if NS_FAILED(nsres) {
            nsIDOMHTMLElement_Release(nshtml_elem);
            hres = E_FAIL;
            break;
        }
        nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(str));
        if strcmpiW(str, name) == 0 {
            nsIDOMHTMLElement_Release(nshtml_elem);
            /* FIXME: using index for dispid */
            *pid = (MSHTML_DISPID_CUSTOM_MIN as UINT32).wrapping_add(i) as DISPID;
            hres = S_OK;
            break;
        }

        /* compare by name attr */
        nsres = get_elem_attr_value(
            nshtml_elem,
            core::ptr::addr_of!(nameW) as *const WCHAR,
            core::ptr::addr_of_mut!(name_str),
            core::ptr::addr_of_mut!(str),
        );
        nsIDOMHTMLElement_Release(nshtml_elem);
        if NS_SUCCEEDED(nsres) {
            if strcmpiW(str, name) == 0 {
                nsAString_Finish(core::ptr::addr_of_mut!(name_str));
                /* FIXME: using index for dispid */
                *pid = (MSHTML_DISPID_CUSTOM_MIN as UINT32).wrapping_add(i) as DISPID;
                hres = S_OK;
                break;
            }
            nsAString_Finish(core::ptr::addr_of_mut!(name_str));
        }

        i = i.wrapping_add(1);
    }

    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    nsIDOMHTMLCollection_Release(elements);
    return hres;
}
unsafe extern "C" fn HTMLFormElement_invoke(
    iface: *mut HTMLDOMNode,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut HTMLFormElement = impl_from_HTMLDOMNode(iface);
    let mut ret: *mut IDispatch = core::ptr::null_mut();
    let mut hres: HRESULT;

    hres = htmlform_item(This, id - MSHTML_DISPID_CUSTOM_MIN, core::ptr::addr_of_mut!(ret));
    if hres < 0 {
        return hres;
    }

    if !ret.is_null() {
        (*res).n1.n2.vt = VT_DISPATCH as VARTYPE;
        (*res).n1.n2.n3.pdispVal = ret;
    } else {
        (*res).n1.n2.vt = VT_NULL as VARTYPE;
    }
    return S_OK;
}

unsafe extern "C" fn HTMLFormElement_handle_event(
    mut iface: *mut HTMLDOMNode,
    mut eid: DWORD,
    mut event: *mut nsIDOMEvent,
    mut prevent_default: *mut BOOL,
) -> HRESULT {
    let mut This: *mut HTMLFormElement = impl_from_HTMLDOMNode(iface);

    if eid == EVENTID_SUBMIT as DWORD {
        *prevent_default = TRUE as BOOL;
        return IHTMLFormElement_submit(core::ptr::addr_of_mut!((*This).IHTMLFormElement_iface));
    }

    return HTMLElement_handle_event(core::ptr::addr_of_mut!((*This).element.node), eid, event, prevent_default);
}

unsafe extern "C" fn HTMLFormElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLFormElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsform.is_null() {
        note_cc_edge((*This).nsform as *mut nsISupports, b"This->nsform\0".as_ptr() as *const i8, cb);
    }
}

unsafe extern "C" fn HTMLFormElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLFormElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsform.is_null() {
        let nsform: *mut nsIDOMHTMLFormElement = (*This).nsform;

        (*This).nsform = core::ptr::null_mut();
        nsIDOMHTMLFormElement_Release(nsform);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLFormElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLFormElement;
    let mut nsres: nsresult;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLFormElement>() as size_t) as *mut HTMLFormElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLFormElement_iface.lpVtbl = core::ptr::addr_of!(HTMLFormElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLFormElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLFormElement_dispex),
    );

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLFormElement),
        core::ptr::addr_of_mut!((*ret).nsform) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlform.c by vtbl_gen.py
/// htmlform.c:531 `static const IHTMLFormElementVtbl HTMLFormElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFormElementVtbl: IHTMLFormElementVtbl = IHTMLFormElementVtbl {
    QueryInterface: Some(HTMLFormElement_QueryInterface),
    AddRef: Some(HTMLFormElement_AddRef),
    Release: Some(HTMLFormElement_Release),
    GetTypeInfoCount: Some(HTMLFormElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLFormElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLFormElement_GetIDsOfNames),
    Invoke: Some(HTMLFormElement_Invoke),
    put_action: Some(HTMLFormElement_put_action),
    get_action: Some(HTMLFormElement_get_action),
    put_dir: Some(HTMLFormElement_put_dir),
    get_dir: Some(HTMLFormElement_get_dir),
    put_encoding: Some(HTMLFormElement_put_encoding),
    get_encoding: Some(HTMLFormElement_get_encoding),
    put_method: Some(HTMLFormElement_put_method),
    get_method: Some(HTMLFormElement_get_method),
    get_elements: Some(HTMLFormElement_get_elements),
    put_target: Some(HTMLFormElement_put_target),
    get_target: Some(HTMLFormElement_get_target),
    put_name: Some(HTMLFormElement_put_name),
    get_name: Some(HTMLFormElement_get_name),
    put_onsubmit: Some(HTMLFormElement_put_onsubmit),
    get_onsubmit: Some(HTMLFormElement_get_onsubmit),
    put_onreset: Some(HTMLFormElement_put_onreset),
    get_onreset: Some(HTMLFormElement_get_onreset),
    submit: Some(HTMLFormElement_submit),
    reset: Some(HTMLFormElement_reset),
    put_length: Some(HTMLFormElement_put_length),
    get_length: Some(HTMLFormElement_get_length),
    get__newEnum: Some(HTMLFormElement__newEnum),
    item: Some(HTMLFormElement_item),
    tags: Some(HTMLFormElement_tags),
};

/// htmlform.c:752 `static const NodeImplVtbl HTMLFormElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLFormElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLFormElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLFormElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: None,
    get_dispid: Some(HTMLFormElement_get_dispid),
    invoke: Some(HTMLFormElement_invoke),
    bind_to_tree: None,
    traverse: Some(HTMLFormElement_traverse),
    unlink: Some(HTMLFormElement_unlink),
    is_text_edit: None,
};
