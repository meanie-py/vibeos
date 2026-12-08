use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlnode::get_node;
use crate::mshtml::htmlelem::unsafe_impl_from_IHTMLElement;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLSelectElement_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLSelectElement_tid,
    NULL_tid,
];

static mut HTMLSelectElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLSelectElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLSelectElement_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLSelectElement {
    pub element: HTMLElement,
    pub IHTMLSelectElement_iface: IHTMLSelectElement,
    pub nsselect: *mut nsIDOMHTMLSelectElement,
}
pub type PHTMLSelectElement = *mut HTMLSelectElement;

pub const MSHTML_DISPID_CUSTOM_MIN: i32 = 0x60000000; // from mshtml dispex headers
pub const DISPID_OPTIONCOL_0: i32 = MSHTML_DISPID_CUSTOM_MIN;

unsafe extern "C" fn htmlselect_item(This: *mut HTMLSelectElement, i: i32, ret: *mut *mut IDispatch) -> HRESULT {
    let mut nscol: *mut nsIDOMHTMLOptionsCollection = core::ptr::null_mut();
    let mut nsnode: *mut nsIDOMNode = core::ptr::null_mut();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsres = nsIDOMHTMLSelectElement_GetOptions((*This).nsselect, core::ptr::addr_of_mut!(nscol));
    if NS_FAILED(nsres) {
        ERR!("GetOptions failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsres = nsIDOMHTMLOptionsCollection_Item(nscol, i as UINT32, core::ptr::addr_of_mut!(nsnode));
    nsIDOMHTMLOptionsCollection_Release(nscol);
    if NS_FAILED(nsres) {
        ERR!("Item failed: %08x\n", nsres);
        return E_FAIL;
    }

    if !nsnode.is_null() {
        let mut node: *mut HTMLDOMNode = core::ptr::null_mut();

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

        *ret = core::ptr::addr_of_mut!((*node).IHTMLDOMNode_iface) as *mut IDispatch;
    } else {
        *ret = core::ptr::null_mut();
    }
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_QueryInterface(iface: *mut IHTMLSelectElement, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLSelectElement_AddRef(iface: *mut IHTMLSelectElement) -> ULONG {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLSelectElement_Release(iface: *mut IHTMLSelectElement) -> ULONG {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLSelectElement_GetTypeInfoCount(iface: *mut IHTMLSelectElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLSelectElement_GetTypeInfo(iface: *mut IHTMLSelectElement, iTInfo: UINT32, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLSelectElement_GetIDsOfNames(iface: *mut IHTMLSelectElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLSelectElement_Invoke(iface: *mut IHTMLSelectElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);

    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}

unsafe extern "system" fn HTMLSelectElement_put_size(iface: *mut IHTMLSelectElement, v: LONG) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let nsres: nsresult;

    if v < 0 {
        return CTL_E_INVALIDPROPERTYVALUE;
    }

    nsres = nsIDOMHTMLSelectElement_SetSize((*This).nsselect, v as UINT32);
    if NS_FAILED(nsres) {
        ERR!("SetSize failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_size(iface: *mut IHTMLSelectElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut val: DWORD = 0;
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);
    if p.is_null() {
        return E_INVALIDARG;
    }

    nsres = nsIDOMHTMLSelectElement_GetSize((*This).nsselect, core::ptr::addr_of_mut!(val));
    if (nsres as core::ffi::c_uint & 0x80000000 as core::ffi::c_uint) != 0 {
        ERR!("GetSize failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = val as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_put_multiple(
    iface: *mut IHTMLSelectElement,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLSelectElement_SetMultiple((*This).nsselect, (v != 0) as cpp_bool);
    assert(nsres == NS_OK);
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_multiple(iface: *mut IHTMLSelectElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut val: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLSelectElement_GetMultiple((*This).nsselect, core::ptr::addr_of_mut!(val));
    assert(nsres == NS_OK);

    *p = if val != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_put_name(iface: *mut IHTMLSelectElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    nsAString_InitDepend(core::ptr::addr_of_mut!(str), v as *const PRUnichar);
    nsres = nsIDOMHTMLSelectElement_SetName((*This).nsselect, core::ptr::addr_of_mut!(str));
    nsAString_Finish(core::ptr::addr_of_mut!(str));

    if NS_FAILED(nsres) {
        ERR!("SetName failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_name(
    iface: *mut IHTMLSelectElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    nsAString_Init(core::ptr::addr_of_mut!(name_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLSelectElement_GetName((*This).nsselect, core::ptr::addr_of_mut!(name_str));

    return return_nsstr(nsres, core::ptr::addr_of_mut!(name_str), p);
}

unsafe extern "system" fn HTMLSelectElement_get_options(
    iface: *mut IHTMLSelectElement,
    p: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlselect.c\0"
                as *const u8 as *const i8,
            b"HTMLSelectElement_get_options\0" as *const u8 as *const i8,
            226 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }

    *p = core::ptr::addr_of_mut!((*This).IHTMLSelectElement_iface) as *mut IDispatch;
    IDispatch_AddRef(*p);
    return S_OK;
}
unsafe extern "system" fn HTMLSelectElement_put_onchange(
    mut iface: *mut IHTMLSelectElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlselect.c\0"
                .as_ptr() as *const i8,
            b"HTMLSelectElement_put_onchange\0".as_ptr() as *const i8,
            237 as i32,
            b"(%p)->()\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return set_node_event(
        core::ptr::addr_of_mut!((*This).element.node),
        EVENTID_CHANGE,
        core::ptr::addr_of_mut!(v),
    );
}

unsafe extern "system" fn HTMLSelectElement_get_onchange(
    iface: *mut IHTMLSelectElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlselect.c\0"
                as *const u8 as *const i8,
            b"HTMLSelectElement_get_onchange\0" as *const u8 as *const i8,
            245i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLSelectElement_put_selectedIndex(iface: *mut IHTMLSelectElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLSelectElement_SetSelectedIndex((*This).nsselect, v);
    if NS_FAILED(nsres) != 0 {
        ERR!("SetSelectedIndex failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_selectedIndex(iface: *mut IHTMLSelectElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsres: nsresult;

    TRACE!("(%p)->(%p)\n", This, p);
    nsres = nsIDOMHTMLSelectElement_GetSelectedIndex((*This).nsselect, p);
    if NS_FAILED(nsres) {
        ERR!("GetSelectedIndex failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLSelectElement_get_type(iface: *mut IHTMLSelectElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut type_str: nsAString = __WIDL_nsiface_generated_name_0000000B {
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
            b"dll/win32/mshtml/htmlselect.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLSelectElement_get_type\0" as *const u8 as *const ::core::ffi::c_char,
            285 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut type_str, ::core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLSelectElement_GetType((*This).nsselect, &raw mut type_str);
    return return_nsstr(nsres, &raw mut type_str, p);
}

unsafe extern "system" fn HTMLSelectElement_put_value(iface: *mut IHTMLSelectElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut value_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(value_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLSelectElement_SetValue((*This).nsselect, core::ptr::addr_of_mut!(value_str));
    nsAString_Finish(core::ptr::addr_of_mut!(value_str));
    if NS_FAILED(nsres) != 0 {
        ERR!("SetValue failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_value(
    mut iface: *mut IHTMLSelectElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut value_str: nsAString = __WIDL_nsiface_generated_name_0000000B {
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
            b"dll/win32/mshtml/htmlselect.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLSelectElement_get_value\0" as *const u8 as *const ::core::ffi::c_char,
            315 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(
        core::ptr::addr_of_mut!(value_str),
        core::ptr::null::<PRUnichar>(),
    );
    nsres = nsIDOMHTMLSelectElement_GetValue((*This).nsselect, core::ptr::addr_of_mut!(value_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(value_str), p);
}

unsafe extern "system" fn HTMLSelectElement_put_disabled(iface: *mut IHTMLSelectElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLSelectElement_SetDisabled(
        (*This).nsselect,
        ((v as i32 != VARIANT_FALSE) as i32) as cpp_bool,
    );
    if NS_FAILED(nsres) {
        ERR!("SetDisabled failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_disabled(
    mut iface: *mut IHTMLSelectElement,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut disabled: cpp_bool = FALSE;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLSelectElement_GetDisabled((*This).nsselect, core::ptr::addr_of_mut!(disabled));
    if NS_FAILED(nsres) {
        ERR!("GetDisabled failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if disabled {
        VARIANT_TRUE
    } else {
        VARIANT_FALSE
    };
    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_form(iface: *mut IHTMLSelectElement, p: *mut *mut IHTMLFormElement) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsform: *mut nsIDOMHTMLFormElement = core::ptr::null_mut();
    let mut form_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT;
    let mut nsres: nsresult;

    if p.is_null() {
        return E_POINTER;
    }

    nsres = nsIDOMHTMLSelectElement_GetForm((*This).nsselect, core::ptr::addr_of_mut!(nsform));
    if NS_FAILED(nsres) {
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

unsafe extern "system" fn HTMLSelectElement_add(iface: *mut IHTMLSelectElement, element: *mut IHTMLElement, mut before: VARIANT) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsvariant: *mut nsIWritableVariant = core::ptr::null_mut();
    let mut element_obj: *mut HTMLElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    element_obj = unsafe_impl_from_IHTMLElement(element);
    if element_obj.is_null() {
        return E_INVALIDARG;
    }

    nsvariant = create_nsvariant();
    if nsvariant.is_null() {
        return E_FAIL;
    }

    match V_VT(core::ptr::addr_of_mut!(before)) as i32 {
        VT_EMPTY | VT_ERROR => {
            nsres = nsIWritableVariant_SetAsEmpty(nsvariant);
        }
        VT_I2 => {
            nsres = nsIWritableVariant_SetAsInt16(nsvariant, V_I2(core::ptr::addr_of_mut!(before)));
        }
        _ => {
            FIXME!("unhandled before %s\n", debugstr_variant(core::ptr::addr_of_mut!(before)));
            nsIWritableVariant_Release(nsvariant);
            return E_NOTIMPL;
        }
    }

    if NS_SUCCEEDED(nsres) {
        nsres = nsIDOMHTMLSelectElement_Add((*This).nsselect, (*element_obj).nselem, nsvariant as *mut nsIVariant);
    }
    nsIWritableVariant_Release(nsvariant);
    if NS_FAILED(nsres) {
        ERR!("Add failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_remove(iface: *mut IHTMLSelectElement, index: LONG) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsres: nsresult;
    if index < 0 {
        return E_INVALIDARG;
    }

    nsres = nsIDOMHTMLSelectElement_select_Remove((*This).nsselect, index);
    if NS_FAILED(nsres) {
        ERR!("Remove failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}
unsafe extern "system" fn HTMLSelectElement_put_length(iface: *mut IHTMLSelectElement, v: LONG) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLSelectElement_SetLength((*This).nsselect, v as UINT32);
    if NS_FAILED(nsres) {
        ERR!("SetLength failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get_length(iface: *mut IHTMLSelectElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    let mut length: UINT32 = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLSelectElement_GetLength((*This).nsselect, core::ptr::addr_of_mut!(length));
    if NS_FAILED(nsres) {
        ERR!("GetLength failed: %08x\n", nsres);
    }

    *p = length as LONG;

    return S_OK;
}

unsafe extern "system" fn HTMLSelectElement_get__newEnum(iface: *mut IHTMLSelectElement, p: *mut *mut IUnknown) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLSelectElement_item(
    iface: *mut IHTMLSelectElement,
    name: VARIANT,
    index: VARIANT,
    pdisp: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlselect.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLSelectElement_item\0" as *const u8 as *const ::core::ffi::c_char,
            502 as ::core::ffi::c_int,
            b"(%p)->(%s %s %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(name)),
            debugstr_variant(core::ptr::addr_of_mut!(index)),
            pdisp,
        );
    }

    if pdisp.is_null() {
        return E_POINTER;
    }
    *pdisp = core::ptr::null_mut::<IDispatch>();

    if V_VT(core::ptr::addr_of_mut!(name)) == VT_I4 {
        if V_I4(core::ptr::addr_of_mut!(name)) < 0 {
            return E_INVALIDARG;
        }
        return htmlselect_item(
            This,
            V_I4(core::ptr::addr_of_mut!(name)) as ::core::ffi::c_int,
            pdisp,
        );
    }

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/win32/mshtml/htmlselect.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLSelectElement_item\0" as *const u8 as *const ::core::ffi::c_char,
            514 as ::core::ffi::c_int,
            b"Unsupported args\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLSelectElement_tags(
    mut iface: *mut IHTMLSelectElement,
    mut tagName: VARIANT,
    mut pdisp: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_IHTMLSelectElement(iface);
    DPRINT1!("(%p)->(v %p)\n", This, pdisp);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLSelectElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLSelectElement, element.node)) as *mut HTMLSelectElement
}

unsafe extern "C" fn HTMLSelectElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) {
        *ppv = &raw mut (*This).IHTMLSelectElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) {
        *ppv = &raw mut (*This).IHTMLSelectElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLSelectElement, riid) {
        *ppv = &raw mut (*This).IHTMLSelectElement_iface as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
}

unsafe extern "C" fn HTMLSelectElementImpl_put_disabled(
    mut iface: *mut HTMLDOMNode,
    mut v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_HTMLDOMNode(iface);
    return IHTMLSelectElement_put_disabled(core::ptr::addr_of_mut!((*This).IHTMLSelectElement_iface), v);
}

unsafe extern "C" fn HTMLSelectElementImpl_get_disabled(
    mut iface: *mut HTMLDOMNode,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLSelectElement = impl_from_HTMLDOMNode(iface);
    return IHTMLSelectElement_get_disabled(core::ptr::addr_of_mut!((*This).IHTMLSelectElement_iface), p);
}

unsafe extern "C" fn HTMLSelectElement_get_dispid(mut iface: *mut HTMLDOMNode, mut name: BSTR, mut flags: DWORD, mut dispid: *mut DISPID) -> HRESULT {
    let mut ptr: *const WCHAR = core::ptr::null::<WCHAR>();
    let mut idx: DWORD = 0 as DWORD;
    ptr = name as *const WCHAR;
    while *ptr != 0 && isdigitW(*ptr) != 0 {
        idx = idx
            .wrapping_mul(10 as DWORD)
            .wrapping_add((*ptr as i32 - '0' as i32) as DWORD);
        if idx > MSHTML_CUSTOM_DISPID_CNT as DWORD {
            WARN!("too big idx\n");
            return DISP_E_UNKNOWNNAME as HRESULT;
        }
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        return DISP_E_UNKNOWNNAME as HRESULT;
    }
    *dispid = (DISPID_OPTIONCOL_0 as DWORD).wrapping_add(idx) as DISPID;
    return S_OK as HRESULT;
}

unsafe extern "C" fn HTMLSelectElement_invoke(
    iface: *mut HTMLDOMNode,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let This: *mut HTMLSelectElement = impl_from_HTMLDOMNode(iface);

    match flags {
        DISPATCH_PROPERTYGET => {
            let mut ret: *mut IDispatch = core::ptr::null_mut();
            let mut hres: HRESULT;

            hres = htmlselect_item(This, (id as i32) - DISPID_OPTIONCOL_0, core::ptr::addr_of_mut!(ret));
            if hres < 0 {
                return hres;
            }

            if !ret.is_null() {
                *V_VT(res) = VT_DISPATCH as VARTYPE;
                *V_DISPATCH(res) = ret;
            } else {
                *V_VT(res) = VT_NULL as VARTYPE;
            }
        }

        _ => {
            FIXME!("unimplemented flags %x\n", flags);
            return E_NOTIMPL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn HTMLSelectElement_traverse(iface: *mut HTMLDOMNode, cb: *mut nsCycleCollectionTraversalCallback) {
    let This: *mut HTMLSelectElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsselect.is_null() {
        note_cc_edge((*This).nsselect as *mut nsISupports, b"This->nsselect\0".as_ptr() as *const ::core::ffi::c_char, cb);
    }
}

unsafe extern "C" fn HTMLSelectElement_unlink(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLSelectElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsselect.is_null() {
        let mut nsselect: *mut nsIDOMHTMLSelectElement = (*This).nsselect;

        (*This).nsselect = core::ptr::null_mut();
        nsIDOMHTMLSelectElement_Release(nsselect);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLSelectElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLSelectElement = core::ptr::null_mut();
    let mut nsres: nsresult;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLSelectElement>()) as *mut HTMLSelectElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLSelectElement_iface.lpVtbl = core::ptr::addr_of!(HTMLSelectElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLSelectElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLSelectElement_dispex),
    );

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLSelectElement),
        core::ptr::addr_of_mut!((*ret).nsselect) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlselect.c by vtbl_gen.py
/// htmlselect.c:526 `static const IHTMLSelectElementVtbl HTMLSelectElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLSelectElementVtbl: IHTMLSelectElementVtbl = IHTMLSelectElementVtbl {
    QueryInterface: Some(HTMLSelectElement_QueryInterface),
    AddRef: Some(HTMLSelectElement_AddRef),
    Release: Some(HTMLSelectElement_Release),
    GetTypeInfoCount: Some(HTMLSelectElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLSelectElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLSelectElement_GetIDsOfNames),
    Invoke: Some(HTMLSelectElement_Invoke),
    put_size: Some(HTMLSelectElement_put_size),
    get_size: Some(HTMLSelectElement_get_size),
    put_multiple: Some(HTMLSelectElement_put_multiple),
    get_multiple: Some(HTMLSelectElement_get_multiple),
    put_name: Some(HTMLSelectElement_put_name),
    get_name: Some(HTMLSelectElement_get_name),
    get_options: Some(HTMLSelectElement_get_options),
    put_onchange: Some(HTMLSelectElement_put_onchange),
    get_onchange: Some(HTMLSelectElement_get_onchange),
    put_selectedIndex: Some(HTMLSelectElement_put_selectedIndex),
    get_selectedIndex: Some(HTMLSelectElement_get_selectedIndex),
    get_type: Some(HTMLSelectElement_get_type),
    put_value: Some(HTMLSelectElement_put_value),
    get_value: Some(HTMLSelectElement_get_value),
    put_disabled: Some(HTMLSelectElement_put_disabled),
    get_disabled: Some(HTMLSelectElement_get_disabled),
    get_form: Some(HTMLSelectElement_get_form),
    add: Some(HTMLSelectElement_add),
    remove: Some(HTMLSelectElement_remove),
    put_length: Some(HTMLSelectElement_put_length),
    get_length: Some(HTMLSelectElement_get_length),
    get__newEnum: Some(HTMLSelectElement_get__newEnum),
    item: Some(HTMLSelectElement_item),
    tags: Some(HTMLSelectElement_tags),
};

/// htmlselect.c:676 `static const NodeImplVtbl HTMLSelectElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLSelectElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLSelectElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: Some(HTMLSelectElementImpl_put_disabled),
    get_disabled: Some(HTMLSelectElementImpl_get_disabled),
    get_document: None,
    get_readystate: None,
    get_dispid: Some(HTMLSelectElement_get_dispid),
    invoke: Some(HTMLSelectElement_invoke),
    bind_to_tree: None,
    traverse: Some(HTMLSelectElement_traverse),
    unlink: Some(HTMLSelectElement_unlink),
    is_text_edit: None,
};
