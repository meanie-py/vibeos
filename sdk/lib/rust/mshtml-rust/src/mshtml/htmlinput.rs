use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlelem::elem_string_attr_getter;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const core::ffi::c_char, func: *const core::ffi::c_char, line: core::ffi::c_int, fmt: *const core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut forW: [WCHAR; 4] = [
    'f' as i32 as WCHAR,
    'o' as i32 as WCHAR,
    'r' as i32 as WCHAR,
    0 as ::core::ffi::c_int as WCHAR,
];

static mut HTMLInputElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLInputElement_tid,
    NULL_tid,
];

static mut HTMLInputElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLInputElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLInputElement_iface_tids as *const tid_t,
    }
};

static mut HTMLLabelElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLLabelElement_tid,
    NULL_tid,
];

static mut HTMLLabelElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLLabelElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLLabelElement_iface_tids as *const tid_t,
    }
};

static mut HTMLButtonElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLButtonElement_tid,
    NULL_tid,
];

static mut HTMLButtonElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLButtonElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLButtonElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLInputElement {
    pub element: HTMLElement,
    pub IHTMLInputElement_iface: IHTMLInputElement,
    pub IHTMLInputTextElement_iface: IHTMLInputTextElement,
    pub nsinput: *mut nsIDOMHTMLInputElement,
}

// NodeImplVtbl (non-COM function-pointer table), 18 entries; NULL -> null.
pub static HTMLInputElementImplVtbl: [*const (); 18] = [
    HTMLInputElement_QI as *const (),
    HTMLElement_destructor as *const (),
    HTMLElement_cpc as *const (),
    HTMLElement_clone as *const (),
    HTMLElement_handle_event as *const (),
    HTMLElement_get_attr_col as *const (),
    core::ptr::null(),
    HTMLInputElementImpl_fire_event as *const (),
    HTMLInputElementImpl_put_disabled as *const (),
    HTMLInputElementImpl_get_disabled as *const (),
    core::ptr::null(),
    core::ptr::null(),
    core::ptr::null(),
    core::ptr::null(),
    core::ptr::null(),
    HTMLInputElement_traverse as *const (),
    HTMLInputElement_unlink as *const (),
    HTMLInputElement_is_text_edit as *const (),
];

#[repr(C)]
pub struct HTMLLabelElement {
    pub element: HTMLElement,
    pub IHTMLLabelElement_iface: IHTMLLabelElement,
}

// NodeImplVtbl (non-COM function-pointer table), 6 entries.
pub static HTMLLabelElementImplVtbl: [*const (); 6] = [
    HTMLLabelElement_QI as *const (),
    HTMLElement_destructor as *const (),
    HTMLElement_cpc as *const (),
    HTMLElement_clone as *const (),
    HTMLElement_handle_event as *const (),
    HTMLElement_get_attr_col as *const (),
];

#[repr(C)]
pub struct HTMLButtonElement {
    pub element: HTMLElement,
    pub IHTMLButtonElement_iface: IHTMLButtonElement,
    pub nsbutton: *mut nsIDOMHTMLButtonElement,
}

// NodeImplVtbl (non-COM function-pointer table), 18 entries; NULL -> null.
pub static HTMLButtonElementImplVtbl: [*const (); 18] = [
    HTMLButtonElement_QI as *const (),
    HTMLElement_destructor as *const (),
    HTMLElement_cpc as *const (),
    HTMLElement_clone as *const (),
    HTMLElement_handle_event as *const (),
    HTMLElement_get_attr_col as *const (),
    core::ptr::null(),
    core::ptr::null(),
    HTMLButtonElementImpl_put_disabled as *const (),
    HTMLButtonElementImpl_get_disabled as *const (),
    core::ptr::null(),
    core::ptr::null(),
    core::ptr::null(),
    core::ptr::null(),
    core::ptr::null(),
    HTMLButtonElement_traverse as *const (),
    HTMLButtonElement_unlink as *const (),
    HTMLButtonElement_is_text_edit as *const (),
];
unsafe extern "C" fn impl_from_IHTMLInputTextElement(
    iface: *mut IHTMLInputTextElement,
) -> *mut HTMLInputElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLInputElement, IHTMLInputTextElement_iface)) as *mut HTMLInputElement
}

unsafe extern "system" fn HTMLInputElement_QueryInterface(iface: *mut IHTMLInputElement, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLInputElement_AddRef(iface: *mut IHTMLInputElement) -> ULONG {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLInputElement_Release(iface: *mut IHTMLInputElement) -> ULONG {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLInputElement_GetTypeInfoCount(iface: *mut IHTMLInputElement, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLInputElement_GetTypeInfo(iface: *mut IHTMLInputElement, iTInfo: UINT32, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLInputElement_GetIDsOfNames(iface: *mut IHTMLInputElement, riid: *const IID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IDispatchEx_GetIDsOfNames(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), riid, rgszNames, cNames, lcid, rgDispId);
}

unsafe extern "system" fn HTMLInputElement_Invoke(iface: *mut IHTMLInputElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return IDispatchEx_Invoke(&raw mut (*This).element.node.event_target.dispex.IDispatchEx_iface, dispIdMember, riid, lcid, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
}
unsafe extern "system" fn HTMLInputElement_put_type(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut type_str: nsAString = core::mem::zeroed();
    let nsres: nsresult;

    /*
     * FIXME:
     * On IE setting type works only on dynamically created elements before adding them to DOM tree.
     */
    nsAString_InitDepend(core::ptr::addr_of_mut!(type_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLInputElement_SetType((*This).nsinput, core::ptr::addr_of_mut!(type_str));
    nsAString_Finish(core::ptr::addr_of_mut!(type_str));
    if NS_FAILED(nsres) {
        ERR!("SetType failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLInputElement_get_type(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut type_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_get_type\0" as *const u8 as *const ::core::ffi::c_char,
            131 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(type_str), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLInputElement_GetType((*This).nsinput, core::ptr::addr_of_mut!(type_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(type_str), p);
}

unsafe extern "system" fn HTMLInputElement_put_value(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut val_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    nsAString_InitDepend(core::ptr::addr_of_mut!(val_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLInputElement_SetValue((*This).nsinput, core::ptr::addr_of_mut!(val_str));
    nsAString_Finish(core::ptr::addr_of_mut!(val_str));
    if NS_FAILED(nsres) {
        ERR!("SetValue failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_value(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut value_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_Init(core::ptr::addr_of_mut!(value_str), core::ptr::null_mut());
    nsres = nsIDOMHTMLInputElement_GetValue((*This).nsinput, core::ptr::addr_of_mut!(value_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(value_str), p);
}

unsafe extern "system" fn HTMLInputElement_put_name(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLInputElement_SetName((*This).nsinput, core::ptr::addr_of_mut!(name_str));
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) {
        ERR!("SetName failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_name(
    iface: *mut IHTMLInputElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut name_str: nsAString = core::mem::zeroed();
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
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_get_name\0" as *const u8 as *const ::core::ffi::c_char,
            193 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(
        core::ptr::addr_of_mut!(name_str),
        core::ptr::null::<PRUnichar>(),
    );
    nsres = nsIDOMHTMLInputElement_GetName((*This).nsinput, core::ptr::addr_of_mut!(name_str));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(name_str), p);
}

unsafe extern "system" fn HTMLInputElement_put_status(iface: *mut IHTMLInputElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        DPRINT1!("(%p)->(%x)\n", This, v as i32);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_status(
    mut iface: *mut IHTMLInputElement,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_disabled(iface: *mut IHTMLInputElement, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLInputElement_SetDisabled((*This).nsinput, (v != VARIANT_FALSE) as cpp_bool);
    if NS_FAILED(nsres) {
        ERR!("SetDisabled failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_disabled(iface: *mut IHTMLInputElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut disabled: cpp_bool = FALSE;

    nsIDOMHTMLInputElement_GetDisabled((*This).nsinput, core::ptr::addr_of_mut!(disabled));

    *p = if (disabled as i32) != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_form(iface: *mut IHTMLInputElement, p: *mut *mut IHTMLFormElement) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsform: *mut nsIDOMHTMLFormElement = core::ptr::null_mut();
    let mut form_node: *mut nsIDOMNode = core::ptr::null_mut();
    let mut node: *mut HTMLDOMNode = core::ptr::null_mut();
    let mut hres: HRESULT;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLInputElement_GetForm((*This).nsinput, core::ptr::addr_of_mut!(nsform));
    if NS_FAILED(nsres) || nsform.is_null() {
        ERR!("GetForm failed: %08x, nsform: %p\n", nsres, nsform);
        *p = core::ptr::null_mut();
        return E_FAIL;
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

unsafe extern "system" fn HTMLInputElement_put_size(iface: *mut IHTMLInputElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut val: UINT32 = v as UINT32;
    let mut nsres: nsresult;

    if v <= 0 {
        return CTL_E_INVALIDPROPERTYVALUE;
    }

    nsres = nsIDOMHTMLInputElement_SetSize((*This).nsinput, val);
    if NS_FAILED(nsres) {
        ERR!("Set Size(%u) failed: %08x\n", val, nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_size(iface: *mut IHTMLInputElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut val: UINT32 = 0;
    let mut nsres: nsresult = 0;

    if p.is_null() {
        return E_INVALIDARG;
    }

    nsres = nsIDOMHTMLInputElement_GetSize((*This).nsinput, core::ptr::addr_of_mut!(val));
    if NS_FAILED(nsres) {
        ERR!("Get Size failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = val as LONG;
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_put_maxLength(iface: *mut IHTMLInputElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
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
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_maxLength\0" as *const u8 as *const ::core::ffi::c_char,
            316 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }

    nsres = nsIDOMHTMLInputElement_SetMaxLength((*This).nsinput, v);
    if NS_FAILED(nsres) {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/mshtml/htmlinput.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"HTMLInputElement_put_maxLength\0" as *const u8
                    as *const ::core::ffi::c_char,
                321 as ::core::ffi::c_int,
                b"SetMaxLength failed\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_maxLength(iface: *mut IHTMLInputElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut max_length: LONG = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLInputElement_GetMaxLength((*This).nsinput, core::ptr::addr_of_mut!(max_length));
    assert!(nsres == NS_OK);

    /* Gecko reports -1 as default value, while MSHTML uses INT_MAX */
    *p = if max_length == -1 { INT_MAX } else { max_length };
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_select(iface: *mut IHTMLInputElement) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLInputElement_Select((*This).nsinput);
    if NS_FAILED(nsres) {
        ERR!("Select failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_put_onchange(iface: *mut IHTMLInputElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);

    return set_node_event(&raw mut (*This).element.node, EVENTID_CHANGE, &raw mut v);
}

unsafe extern "system" fn HTMLInputElement_get_onchange(iface: *mut IHTMLInputElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return get_node_event(core::ptr::addr_of_mut!((*This).element.node), EVENTID_CHANGE, p);
}

unsafe extern "system" fn HTMLInputElement_put_onselect(iface: *mut IHTMLInputElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_onselect(iface: *mut IHTMLInputElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_defaultValue(
    iface: *mut IHTMLInputElement,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsstr: nsAString = nsAString {
        v: core::ptr::null_mut(),
        d1: core::ptr::null_mut(),
        d2: 0,
        d3: core::ptr::null_mut(),
    };
    let mut nsres: nsresult = 0;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMHTMLInputElement_SetDefaultValue((*This).nsinput, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        ERR!("SetValue failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_defaultValue(
    iface: *mut IHTMLInputElement,
    p: *mut BSTR,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsstr: nsAString = __WIDL_nsiface_generated_name_0000000B {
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
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_get_defaultValue\0" as *const u8 as *const ::core::ffi::c_char,
            417 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLInputElement_GetDefaultValue((*This).nsinput, core::ptr::addr_of_mut!(nsstr));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}

unsafe extern "system" fn HTMLInputElement_put_readOnly(iface: *mut IHTMLInputElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLInputElement_SetReadOnly((*This).nsinput, v != VARIANT_FALSE);
    if NS_FAILED(nsres) {
        ERR!("Set ReadOnly Failed: %08x\n", nsres);
        return E_FAIL;
    }
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_readOnly(iface: *mut IHTMLInputElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsres: nsresult = 0;
    let mut b: cpp_bool = 0;

    nsres = nsIDOMHTMLInputElement_GetReadOnly((*This).nsinput, core::ptr::addr_of_mut!(b));
    if NS_FAILED(nsres) {
        ERR!("Get ReadOnly Failed: %08x\n", nsres);
        return E_FAIL;
    }
    *p = if b != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_createTextRange(iface: *mut IHTMLInputElement, range: *mut *mut IHTMLTxtRange) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, range);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_put_indeterminate(iface: *mut IHTMLInputElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    DPRINT1!("(%p)->(%x)\n", This, v as i32);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_get_indeterminate(
    mut iface: *mut IHTMLInputElement,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_defaultChecked(iface: *mut IHTMLInputElement, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLInputElement_SetDefaultChecked((*This).nsinput, v != VARIANT_FALSE);
    if NS_FAILED(nsres) {
        ERR!("SetDefaultChecked failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLInputElement_get_defaultChecked(iface: *mut IHTMLInputElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut default_checked: cpp_bool = FALSE;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLInputElement_GetDefaultChecked((*This).nsinput, core::ptr::addr_of_mut!(default_checked));
    if NS_FAILED(nsres) {
        ERR!("GetDefaultChecked failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if default_checked { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_put_checked(iface: *mut IHTMLInputElement, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLInputElement_SetChecked((*This).nsinput, v != VARIANT_FALSE);
    if NS_FAILED(nsres) {
        ERR!("SetChecked failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_checked(iface: *mut IHTMLInputElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut checked: cpp_bool = 0;
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLInputElement_GetChecked((*This).nsinput, core::ptr::addr_of_mut!(checked));
    if NS_FAILED(nsres) {
        ERR!("GetChecked failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if checked != 0 { VARIANT_TRUE } else { VARIANT_FALSE };

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_put_border(iface: *mut IHTMLInputElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_get_border(iface: *mut IHTMLInputElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_put_vspace(iface: *mut IHTMLInputElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_vspace\0" as *const u8 as *const ::core::ffi::c_char,
            563 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_vspace(iface: *mut IHTMLInputElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0" as *const u8 as *const i8,
            b"HTMLInputElement_get_vspace\0" as *const u8 as *const i8,
            570i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_hspace(
    iface: *mut IHTMLInputElement,
    v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_FIXME as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_hspace\0" as *const u8 as *const ::core::ffi::c_char,
            577 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_hspace(
    iface: *mut IHTMLInputElement,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLInputElement_get_hspace\0" as *const u8 as *const core::ffi::c_char,
            584 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_alt(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_alt\0" as *const u8 as *const ::core::ffi::c_char,
            591 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_alt(
    mut iface: *mut IHTMLInputElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_get_alt\0" as *const u8 as *const ::core::ffi::c_char,
            598 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_src(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v);
    nsres = nsIDOMHTMLInputElement_SetSrc((*This).nsinput, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    if NS_FAILED(nsres) {
        ERR!("SetSrc failed: %08x\n", nsres);
    }

    return S_OK;
}

unsafe extern "system" fn HTMLInputElement_get_src(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    let mut src: *const PRUnichar = core::ptr::null();
    let mut src_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    nsAString_Init(core::ptr::addr_of_mut!(src_str), core::ptr::null());
    nsres = nsIDOMHTMLInputElement_GetSrc((*This).nsinput, core::ptr::addr_of_mut!(src_str));
    if NS_FAILED(nsres) {
        ERR!("GetSrc failed: %08x\n", nsres);
        return E_FAIL;
    }

    nsAString_GetData(core::ptr::addr_of_mut!(src_str), core::ptr::addr_of_mut!(src));
    hres = nsuri_to_url(src as LPCWSTR, FALSE, p);
    nsAString_Finish(core::ptr::addr_of_mut!(src_str));

    return hres;
}

unsafe extern "system" fn HTMLInputElement_put_lowsrc(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32) != 0 {
        DPRINT1!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_get_lowsrc(
    mut iface: *mut IHTMLInputElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0".as_ptr() as *const i8,
            b"HTMLInputElement_get_lowsrc\0".as_ptr() as *const i8,
            653,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_put_vrml(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_vrml\0" as *const u8 as *const ::core::ffi::c_char,
            660 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_vrml(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0".as_ptr() as *const i8,
            b"HTMLInputElement_get_vrml\0".as_ptr() as *const i8,
            667i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_put_dynsrc(
    mut iface: *mut IHTMLInputElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_dynsrc\0" as *const u8 as *const ::core::ffi::c_char,
            674 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_dynsrc(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0" as *const u8 as *const i8,
            b"HTMLInputElement_get_dynsrc\0" as *const u8 as *const i8,
            681i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_readyState(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_get_readyState\0" as *const u8 as *const ::core::ffi::c_char,
            688 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_get_complete(iface: *mut IHTMLInputElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_loop(
    mut iface: *mut IHTMLInputElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputElement_put_loop\0" as *const u8 as *const ::core::ffi::c_char,
            702 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_loop(
    iface: *mut IHTMLInputElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputElement_get_loop\0" as *const u8 as *const i8,
            709i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_align(
    iface: *mut IHTMLInputElement,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputElement_put_align\0" as *const u8 as *const i8,
            716i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_align(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_put_onload(iface: *mut IHTMLInputElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0".as_ptr() as *const i8,
            b"HTMLInputElement_put_onload\0".as_ptr() as *const i8,
            730 as i32,
            b"(%p)->()\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_onload(iface: *mut IHTMLInputElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0" as *const u8 as *const i8,
            b"HTMLInputElement_get_onload\0" as *const u8 as *const i8,
            737i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_onerror(iface: *mut IHTMLInputElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0" as *const u8 as *const i8,
            b"HTMLInputElement_put_onerror\0" as *const u8 as *const i8,
            744i32,
            b"(%p)->()\n\0" as *const u8 as *const i8,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_onerror(iface: *mut IHTMLInputElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_onabort(iface: *mut IHTMLInputElement, v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    DPRINT1!("(%p)->()\n", This);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_onabort(iface: *mut IHTMLInputElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_width(
    iface: *mut IHTMLInputElement,
    v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputElement_put_width\0" as *const u8 as *const i8,
            772 as i32,
            b"(%p)->(%d)\n\0" as *const u8 as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputElement_get_width(
    mut iface: *mut IHTMLInputElement,
    mut p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLInputElement_get_width\0" as *const u8 as *const core::ffi::c_char,
            779 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_height(iface: *mut IHTMLInputElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_height(iface: *mut IHTMLInputElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_put_start(iface: *mut IHTMLInputElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0".as_ptr() as *const i8,
            b"HTMLInputElement_put_start\0".as_ptr() as *const i8,
            800 as i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputElement_get_start(iface: *mut IHTMLInputElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0".as_ptr() as *const i8,
            b"HTMLInputElement_get_start\0".as_ptr() as *const i8,
            807i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLInputTextElement_QueryInterface(
    mut iface: *mut IHTMLInputTextElement,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLDOMNode_QueryInterface(
        &raw mut (*This).element.node.IHTMLDOMNode_iface,
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLInputTextElement_AddRef(iface: *mut IHTMLInputTextElement) -> ULONG {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLInputTextElement_Release(iface: *mut IHTMLInputTextElement) -> ULONG {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLInputTextElement_GetTypeInfoCount(iface: *mut IHTMLInputTextElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLInputTextElement_GetTypeInfo(
    iface: *mut IHTMLInputTextElement,
    iTInfo: UINT32,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    return IDispatchEx_GetTypeInfo(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        iTInfo,
        lcid,
        ppTInfo,
    );
}
unsafe extern "system" fn HTMLInputTextElement_GetIDsOfNames(
    mut iface: *mut IHTMLInputTextElement,
    riid: *const IID,
    mut rgszNames: *mut LPOLESTR,
    mut cNames: UINT,
    mut lcid: LCID,
    mut rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLInputTextElement_Invoke(
    iface: *mut IHTMLInputTextElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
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

unsafe extern "system" fn HTMLInputTextElement_get_type(iface: *mut IHTMLInputTextElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0" as *const u8 as *const i8,
            b"HTMLInputTextElement_get_type\0" as *const u8 as *const i8,
            943 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_type(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}

unsafe extern "system" fn HTMLInputTextElement_put_value(
    iface: *mut IHTMLInputTextElement,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as i32 & ((1i32) << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputTextElement_put_value\0" as *const u8 as *const i8,
            952 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return IHTMLInputElement_put_value(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}

unsafe extern "system" fn HTMLInputTextElement_get_value(
    mut iface: *mut IHTMLInputTextElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_get_value\0" as *const u8 as *const ::core::ffi::c_char,
            961 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_value(&raw mut (*This).IHTMLInputElement_iface, p);
}

unsafe extern "system" fn HTMLInputTextElement_put_name(
    iface: *mut IHTMLInputTextElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputTextElement_put_name\0" as *const u8 as *const i8,
            970 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return IHTMLInputElement_put_name(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}

unsafe extern "system" fn HTMLInputTextElement_get_name(
    iface: *mut IHTMLInputTextElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputTextElement_get_name\0" as *const u8 as *const i8,
            979 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_name(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}

unsafe extern "system" fn HTMLInputTextElement_put_status(
    iface: *mut IHTMLInputTextElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_put_status\0" as *const u8 as *const ::core::ffi::c_char,
            987 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputTextElement_get_status(
    mut iface: *mut IHTMLInputTextElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_TRACE as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputTextElement_get_status\0" as *const u8 as *const i8,
            994 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLInputTextElement_put_disabled(
    mut iface: *mut IHTMLInputTextElement,
    mut v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputTextElement_put_disabled\0" as *const u8 as *const i8,
            1002 as i32,
            b"(%p)->(%x)\n\0" as *const u8 as *const i8,
            This,
            v as i32,
        );
    }
    return IHTMLInputElement_put_disabled(&raw mut (*This).IHTMLInputElement_iface, v);
}

unsafe extern "system" fn HTMLInputTextElement_get_disabled(
    mut iface: *mut IHTMLInputTextElement,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_get_disabled\0" as *const u8 as *const ::core::ffi::c_char,
            1011 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_disabled(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}
unsafe extern "system" fn HTMLInputTextElement_get_form(iface: *mut IHTMLInputTextElement, p: *mut *mut IHTMLFormElement) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLInputElement_get_form(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}
unsafe extern "system" fn HTMLInputTextElement_put_defaultValue(
    mut iface: *mut IHTMLInputTextElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_put_defaultValue\0" as *const u8 as *const ::core::ffi::c_char,
            1029 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return IHTMLInputElement_put_defaultValue(&raw mut (*This).IHTMLInputElement_iface, v);
}

unsafe extern "system" fn HTMLInputTextElement_get_defaultValue(iface: *mut IHTMLInputTextElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_get_defaultValue\0" as *const u8 as *const ::core::ffi::c_char,
            1038 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_defaultValue(&raw mut (*This).IHTMLInputElement_iface, p);
}

unsafe extern "system" fn HTMLInputTextElement_put_size(
    iface: *mut IHTMLInputTextElement,
    v: LONG,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_TRACE as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLInputTextElement_put_size\0" as *const u8 as *const i8,
            1047i32,
            b"(%p)->(%d)\n\0" as *const u8 as *const i8,
            This,
            v,
        );
    }
    return IHTMLInputElement_put_size(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}

unsafe extern "system" fn HTMLInputTextElement_get_size(
    iface: *mut IHTMLInputTextElement,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_get_size\0" as *const u8 as *const ::core::ffi::c_char,
            1056 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_size(&raw mut (*This).IHTMLInputElement_iface, p);
}
unsafe extern "system" fn HTMLInputTextElement_put_maxLength(iface: *mut IHTMLInputTextElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_put_maxLength\0" as *const u8 as *const ::core::ffi::c_char,
            1065 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v,
        );
    }
    return IHTMLInputElement_put_maxLength(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}
unsafe extern "system" fn HTMLInputTextElement_get_maxLength(iface: *mut IHTMLInputTextElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLInputElement_get_maxLength(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}

unsafe extern "system" fn HTMLInputTextElement_select(iface: *mut IHTMLInputTextElement) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_TRACE as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0".as_ptr() as *const i8,
            b"HTMLInputTextElement_select\0".as_ptr() as *const i8,
            1083 as i32,
            b"(%p)\n\0".as_ptr() as *const i8,
            This,
        );
    }
    return IHTMLInputElement_select(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface));
}
unsafe extern "system" fn HTMLInputTextElement_put_onchange(
    mut iface: *mut IHTMLInputTextElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_put_onchange\0" as *const u8 as *const ::core::ffi::c_char,
            1092 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return IHTMLInputElement_put_onchange(&raw mut (*This).IHTMLInputElement_iface, v);
}

unsafe extern "system" fn HTMLInputTextElement_get_onchange(
    mut iface: *mut IHTMLInputTextElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_get_onchange\0" as *const u8 as *const ::core::ffi::c_char,
            1101 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_onchange(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}
unsafe extern "system" fn HTMLInputTextElement_put_onselect(
    mut iface: *mut IHTMLInputTextElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_put_onselect\0" as *const u8 as *const ::core::ffi::c_char,
            1110 as ::core::ffi::c_int,
            b"(%p)->()\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return IHTMLInputElement_put_onselect(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}
unsafe extern "system" fn HTMLInputTextElement_get_onselect(
    mut iface: *mut IHTMLInputTextElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLInputTextElement_get_onselect\0" as *const u8 as *const ::core::ffi::c_char,
            1119 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLInputElement_get_onselect(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}
unsafe extern "system" fn HTMLInputTextElement_put_readOnly(
    iface: *mut IHTMLInputTextElement,
    v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLInputTextElement_put_readOnly\0" as *const u8 as *const core::ffi::c_char,
            1128 as core::ffi::c_int,
            b"(%p)->(%x)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            v as core::ffi::c_int,
        );
    }
    return IHTMLInputElement_put_readOnly(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}
unsafe extern "system" fn HTMLInputTextElement_get_readOnly(iface: *mut IHTMLInputTextElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLInputElement_get_readOnly(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}

unsafe extern "system" fn HTMLInputTextElement_createTextRange(iface: *mut IHTMLInputTextElement, range: *mut *mut IHTMLTxtRange) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_IHTMLInputTextElement(iface);

    return IHTMLInputElement_createTextRange(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), range);
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLInputElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLInputElement, element.node)) as *mut HTMLInputElement
}

unsafe extern "C" fn HTMLInputElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IUnknown), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IDispatch), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLInputElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLInputTextElement), riid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLInputTextElement_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef(*ppv as *mut IUnknown);
        return S_OK;
    }

    return HTMLElement_QI(core::ptr::addr_of_mut!((*This).element.node), riid, ppv);
}

unsafe extern "C" fn HTMLInputElementImpl_fire_event(
    iface: *mut HTMLDOMNode,
    eid: DWORD,
    handled: *mut BOOL,
) -> HRESULT {
    let This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);

    if eid == EVENTID_CLICK {
        let mut nsres: nsresult = 0;

        *handled = TRUE;

        nsres = nsIDOMHTMLElement_Click((*This).element.nselem);
        if NS_FAILED(nsres) {
            ERR!("Click failed: %08x\n", nsres);
            return E_FAIL;
        }
    }

    return S_OK;
}

unsafe extern "C" fn HTMLInputElementImpl_put_disabled(
    mut iface: *mut HTMLDOMNode,
    mut v: VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);
    return IHTMLInputElement_put_disabled(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), v);
}

unsafe extern "C" fn HTMLInputElementImpl_get_disabled(iface: *mut HTMLDOMNode, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);
    return IHTMLInputElement_get_disabled(core::ptr::addr_of_mut!((*This).IHTMLInputElement_iface), p);
}

unsafe extern "C" fn HTMLInputElement_is_text_edit(iface: *mut HTMLDOMNode) -> BOOL {
    let mut This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);
    let mut type_: *const PRUnichar = core::ptr::null();
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut ret: BOOL = FALSE;

    static mut buttonW: [u16; 7] = [0x0062u16, 0x0075, 0x0074, 0x0074, 0x006F, 0x006E, 0x0000];
    static mut hiddenW: [u16; 7] = [0x0068u16, 0x0069, 0x0064, 0x0064, 0x0065, 0x006E, 0x0000];
    static mut passwordW: [u16; 9] = [0x0070u16, 0x0061, 0x0073, 0x0073, 0x0077, 0x006F, 0x0072, 0x0064, 0x0000];
    static mut resetW: [u16; 6] = [0x0072u16, 0x0065, 0x0073, 0x0065, 0x0074, 0x0000];
    static mut submitW: [u16; 7] = [0x0073u16, 0x0075, 0x0062, 0x006D, 0x0069, 0x0074, 0x0000];
    static mut textW: [u16; 5] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x0000];

    nsAString_Init(core::ptr::addr_of_mut!(nsstr), core::ptr::null());
    nsres = nsIDOMHTMLInputElement_GetType((*This).nsinput, core::ptr::addr_of_mut!(nsstr));
    if NS_SUCCEEDED(nsres) {
        nsAString_GetData(core::ptr::addr_of_mut!(nsstr), core::ptr::addr_of_mut!(type_));
        ret = (strcmpW(type_, core::ptr::addr_of!(buttonW) as *const u16) == 0
            || strcmpW(type_, core::ptr::addr_of!(hiddenW) as *const u16) == 0
            || strcmpW(type_, core::ptr::addr_of!(passwordW) as *const u16) == 0
            || strcmpW(type_, core::ptr::addr_of!(resetW) as *const u16) == 0
            || strcmpW(type_, core::ptr::addr_of!(submitW) as *const u16) == 0
            || strcmpW(type_, core::ptr::addr_of!(textW) as *const u16) == 0) as BOOL;
    }
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    return ret;
}

unsafe extern "C" fn HTMLInputElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsinput.is_null() {
        note_cc_edge(
            (*This).nsinput as *mut nsISupports,
            b"This->nsinput\0".as_ptr() as *const i8,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLInputElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLInputElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsinput.is_null() {
        let nsinput: *mut nsIDOMHTMLInputElement = (*This).nsinput;

        (*This).nsinput = core::ptr::null_mut();
        nsIDOMHTMLInputElement_Release(nsinput);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLInputElement_Create(doc: *mut HTMLDocumentNode, nselem: *mut nsIDOMHTMLElement, elem: *mut *mut HTMLElement) -> HRESULT {
    let mut ret: *mut HTMLInputElement = core::ptr::null_mut();
    let mut nsres: nsresult;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLInputElement>()) as *mut HTMLInputElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLInputElement_iface.lpVtbl = core::ptr::addr_of!(HTMLInputElementVtbl);
    (*ret).IHTMLInputTextElement_iface.lpVtbl = core::ptr::addr_of!(HTMLInputTextElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLInputElementImplVtbl);

    HTMLElement_Init(core::ptr::addr_of_mut!((*ret).element), doc, nselem, core::ptr::addr_of_mut!(HTMLInputElement_dispex));

    nsres = nsIDOMHTMLElement_QueryInterface(nselem, core::ptr::addr_of!(IID_nsIDOMHTMLInputElement), core::ptr::addr_of_mut!((*ret).nsinput) as *mut *mut core::ffi::c_void);
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLLabelElement(
    iface: *mut IHTMLLabelElement,
) -> *mut HTMLLabelElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLabelElement, IHTMLLabelElement_iface)) as *mut HTMLLabelElement
}
unsafe extern "system" fn HTMLLabelElement_QueryInterface(
    mut iface: *mut IHTMLLabelElement,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return IHTMLDOMNode_QueryInterface(
        &raw mut (*This).element.node.IHTMLDOMNode_iface,
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLLabelElement_AddRef(iface: *mut IHTMLLabelElement) -> ULONG {
    let mut This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLLabelElement_Release(iface: *mut IHTMLLabelElement) -> u32 {
    let mut This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLLabelElement_GetTypeInfoCount(iface: *mut IHTMLLabelElement, pctinfo: *mut UINT32) -> HRESULT {
    let This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLLabelElement_GetTypeInfo(iface: *mut IHTMLLabelElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLLabelElement_GetIDsOfNames(
    iface: *mut IHTMLLabelElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLLabelElement_Invoke(
    iface: *mut IHTMLLabelElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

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

unsafe extern "system" fn HTMLLabelElement_put_htmlFor(iface: *mut IHTMLLabelElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);
    let mut for_str: nsAString = core::mem::zeroed();
    let mut val_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;

    nsAString_InitDepend(
        core::ptr::addr_of_mut!(for_str),
        core::ptr::addr_of!(forW) as *const PRUnichar,
    );
    nsAString_InitDepend(core::ptr::addr_of_mut!(val_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLElement_SetAttribute(
        (*This).element.nselem,
        core::ptr::addr_of_mut!(for_str),
        core::ptr::addr_of_mut!(val_str),
    );
    nsAString_Finish(core::ptr::addr_of_mut!(for_str));
    nsAString_Finish(core::ptr::addr_of_mut!(val_str));
    if NS_FAILED(nsres) {
        ERR!("SetAttribute failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLLabelElement_get_htmlFor(iface: *mut IHTMLLabelElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);

    return elem_string_attr_getter(core::ptr::addr_of_mut!((*This).element), core::ptr::addr_of!(forW) as *const WCHAR, FALSE, p);
}

unsafe extern "system" fn HTMLLabelElement_put_accessKey(
    mut iface: *mut IHTMLLabelElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLLabelElement_get_accessKey(
    iface: *mut IHTMLLabelElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLLabelElement = impl_from_IHTMLLabelElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLLabelElement_get_accessKey\0" as *const u8 as *const i8,
            1461i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn label_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLLabelElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLLabelElement, element.node)) as *mut HTMLLabelElement
}

unsafe extern "C" fn HTMLLabelElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLLabelElement = label_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLLabelElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLLabelElement, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLLabelElement_iface as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn HTMLLabelElement_Create(
    mut doc: *mut HTMLDocumentNode,
    mut nselem: *mut nsIDOMHTMLElement,
    mut elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLLabelElement = core::ptr::null_mut::<HTMLLabelElement>();
    ret = heap_alloc_zero(core::mem::size_of::<HTMLLabelElement>() as usize)
        as *mut HTMLLabelElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLLabelElement_iface.lpVtbl = core::ptr::addr_of!(HTMLLabelElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLLabelElementImplVtbl);
    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLLabelElement_dispex),
    );
    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

unsafe extern "C" fn impl_from_IHTMLButtonElement(
    iface: *mut IHTMLButtonElement,
) -> *mut HTMLButtonElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLButtonElement, IHTMLButtonElement_iface)) as *mut HTMLButtonElement
}

unsafe extern "system" fn HTMLButtonElement_QueryInterface(
    mut iface: *mut IHTMLButtonElement,
    riid: *const IID,
    mut ppv: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

    return IHTMLDOMNode_QueryInterface(
        &raw mut (*This).element.node.IHTMLDOMNode_iface,
        riid,
        ppv,
    );
}
unsafe extern "system" fn HTMLButtonElement_AddRef(iface: *mut IHTMLButtonElement) -> ULONG {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLButtonElement_Release(iface: *mut IHTMLButtonElement) -> ULONG {
    let This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLButtonElement_GetTypeInfoCount(iface: *mut IHTMLButtonElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}
unsafe extern "system" fn HTMLButtonElement_GetTypeInfo(iface: *mut IHTMLButtonElement, iTInfo: UINT32, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLButtonElement_GetIDsOfNames(
    iface: *mut IHTMLButtonElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT32,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}
unsafe extern "system" fn HTMLButtonElement_Invoke(
    iface: *mut IHTMLButtonElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);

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

unsafe extern "system" fn HTMLButtonElement_get_type(
    mut iface: *mut IHTMLButtonElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLButtonElement_get_type\0" as *const u8 as *const ::core::ffi::c_char,
            1614 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLButtonElement_put_value(
    mut iface: *mut IHTMLButtonElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLButtonElement_put_value\0" as *const u8 as *const ::core::ffi::c_char,
            1621 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLButtonElement_get_value(iface: *mut IHTMLButtonElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLButtonElement_put_name(iface: *mut IHTMLButtonElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    let mut name_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    TRACE!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));

    nsAString_InitDepend(core::ptr::addr_of_mut!(name_str), v as *const PRUnichar);
    nsres = nsIDOMHTMLButtonElement_SetName((*This).nsbutton, core::ptr::addr_of_mut!(name_str));
    nsAString_Finish(core::ptr::addr_of_mut!(name_str));
    if NS_FAILED(nsres) != 0 {
        ERR!("SetName failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLButtonElement_get_name(
    iface: *mut IHTMLButtonElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    let mut name_str: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut nsres: nsresult = 0;
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_TRACE as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLButtonElement_get_name\0" as *const u8 as *const core::ffi::c_char,
            1657 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(&raw mut name_str, core::ptr::null::<PRUnichar>());
    nsres = nsIDOMHTMLButtonElement_GetName((*This).nsbutton, &raw mut name_str);
    return return_nsstr(nsres, &raw mut name_str, p);
}

unsafe extern "system" fn HTMLButtonElement_put_status(
    mut iface: *mut IHTMLButtonElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLButtonElement_put_status\0" as *const u8 as *const ::core::ffi::c_char,
            1667 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_variant(core::ptr::addr_of_mut!(v)),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLButtonElement_get_status(
    mut iface: *mut IHTMLButtonElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << 2i32 != 0 {
        // __WINE_DBCL_FIXME == 2
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: u32 = 2;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                .as_ptr() as *const i8,
            b"HTMLButtonElement_get_status\0".as_ptr() as *const i8,
            1674i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLButtonElement_put_disabled(iface: *mut IHTMLButtonElement, v: VARIANT_BOOL) -> HRESULT {
    let This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    let mut nsres: nsresult;

    nsres = nsIDOMHTMLButtonElement_SetDisabled((*This).nsbutton, (v != 0) as ::core::ffi::c_int as cpp_bool);
    if NS_FAILED(nsres) {
        ERR!("SetDisabled failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn HTMLButtonElement_get_disabled(iface: *mut IHTMLButtonElement, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    let mut disabled: cpp_bool = 0;
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLButtonElement_GetDisabled((*This).nsbutton, core::ptr::addr_of_mut!(disabled));
    if NS_FAILED(nsres) {
        ERR!("GetDisabled failed: %08x\n", nsres);
        return E_FAIL;
    }

    *p = if disabled != 0 { VARIANT_TRUE } else { VARIANT_FALSE };
    return S_OK;
}

unsafe extern "system" fn HTMLButtonElement_get_form(
    iface: *mut IHTMLButtonElement,
    p: *mut *mut IHTMLFormElement,
) -> HRESULT {
    let This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLButtonElement_createTextRange(
    mut iface: *mut IHTMLButtonElement,
    mut range: *mut *mut IHTMLTxtRange,
) -> HRESULT {
    let mut This: *mut HTMLButtonElement = impl_from_IHTMLButtonElement(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlinput.c\0"
                as *const u8 as *const i8,
            b"HTMLButtonElement_createTextRange\0" as *const u8 as *const i8,
            1722 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            range,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn button_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLButtonElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLButtonElement, element.node)) as *mut HTMLButtonElement
}

unsafe extern "C" fn HTMLButtonElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut HTMLButtonElement = button_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLButtonElement_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLButtonElement, riid) != 0 {
        *ppv = (&raw mut (*This).IHTMLButtonElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(&raw mut (*This).element.node, riid, ppv);
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLButtonElementImpl_put_disabled(iface: *mut HTMLDOMNode, v: VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLButtonElement = button_from_HTMLDOMNode(iface);
    return IHTMLButtonElement_put_disabled(core::ptr::addr_of_mut!((*This).IHTMLButtonElement_iface), v);
}

unsafe extern "C" fn HTMLButtonElementImpl_get_disabled(iface: *mut HTMLDOMNode, p: *mut VARIANT_BOOL) -> HRESULT {
    let mut This: *mut HTMLButtonElement = button_from_HTMLDOMNode(iface);
    return IHTMLButtonElement_get_disabled(core::ptr::addr_of_mut!((*This).IHTMLButtonElement_iface), p);
}

unsafe extern "C" fn HTMLButtonElement_is_text_edit(iface: *mut HTMLDOMNode) -> BOOL {
    TRUE
}

unsafe extern "C" fn HTMLButtonElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let This: *mut HTMLButtonElement = button_from_HTMLDOMNode(iface);

    if !(*This).nsbutton.is_null() {
        note_cc_edge(
            (*This).nsbutton as *mut nsISupports,
            b"This->nsbutton\0" as *const u8 as *const ::core::ffi::c_char,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLButtonElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLButtonElement = button_from_HTMLDOMNode(iface);

    if !(*This).nsbutton.is_null() {
        let nsbutton: *mut nsIDOMHTMLButtonElement = (*This).nsbutton;

        (*This).nsbutton = core::ptr::null_mut();
        nsIDOMHTMLButtonElement_Release(nsbutton);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HTMLButtonElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLButtonElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLButtonElement>() as size_t) as *mut HTMLButtonElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLButtonElement_iface.lpVtbl = &raw const HTMLButtonElementVtbl;
    (*ret).element.node.vtbl = &raw const HTMLButtonElementImplVtbl;

    HTMLElement_Init(
        &raw mut (*ret).element,
        doc,
        nselem,
        &raw mut HTMLButtonElement_dispex,
    );

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        &raw const IID_nsIDOMHTMLButtonElement,
        &raw mut (*ret).nsbutton as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    *elem = &raw mut (*ret).element;
    return S_OK;
}

// COM vtable tables — generated from htmlinput.c by vtbl_gen.py
/// htmlinput.c:811 `static const IHTMLInputElementVtbl HTMLInputElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLInputElementVtbl: IHTMLInputElementVtbl = IHTMLInputElementVtbl {
    QueryInterface: Some(HTMLInputElement_QueryInterface),
    AddRef: Some(HTMLInputElement_AddRef),
    Release: Some(HTMLInputElement_Release),
    GetTypeInfoCount: Some(HTMLInputElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLInputElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLInputElement_GetIDsOfNames),
    Invoke: Some(HTMLInputElement_Invoke),
    put_type: Some(HTMLInputElement_put_type),
    get_type: Some(HTMLInputElement_get_type),
    put_value: Some(HTMLInputElement_put_value),
    get_value: Some(HTMLInputElement_get_value),
    put_name: Some(HTMLInputElement_put_name),
    get_name: Some(HTMLInputElement_get_name),
    put_status: Some(HTMLInputElement_put_status),
    get_status: Some(HTMLInputElement_get_status),
    put_disabled: Some(HTMLInputElement_put_disabled),
    get_disabled: Some(HTMLInputElement_get_disabled),
    get_form: Some(HTMLInputElement_get_form),
    put_size: Some(HTMLInputElement_put_size),
    get_size: Some(HTMLInputElement_get_size),
    put_maxLength: Some(HTMLInputElement_put_maxLength),
    get_maxLength: Some(HTMLInputElement_get_maxLength),
    select: Some(HTMLInputElement_select),
    put_onchange: Some(HTMLInputElement_put_onchange),
    get_onchange: Some(HTMLInputElement_get_onchange),
    put_onselect: Some(HTMLInputElement_put_onselect),
    get_onselect: Some(HTMLInputElement_get_onselect),
    put_defaultValue: Some(HTMLInputElement_put_defaultValue),
    get_defaultValue: Some(HTMLInputElement_get_defaultValue),
    put_readOnly: Some(HTMLInputElement_put_readOnly),
    get_readOnly: Some(HTMLInputElement_get_readOnly),
    createTextRange: Some(HTMLInputElement_createTextRange),
    put_indeterminate: Some(HTMLInputElement_put_indeterminate),
    get_indeterminate: Some(HTMLInputElement_get_indeterminate),
    put_defaultChecked: Some(HTMLInputElement_put_defaultChecked),
    get_defaultChecked: Some(HTMLInputElement_get_defaultChecked),
    put_checked: Some(HTMLInputElement_put_checked),
    get_checked: Some(HTMLInputElement_get_checked),
    put_border: Some(HTMLInputElement_put_border),
    get_border: Some(HTMLInputElement_get_border),
    put_vspace: Some(HTMLInputElement_put_vspace),
    get_vspace: Some(HTMLInputElement_get_vspace),
    put_hspace: Some(HTMLInputElement_put_hspace),
    get_hspace: Some(HTMLInputElement_get_hspace),
    put_alt: Some(HTMLInputElement_put_alt),
    get_alt: Some(HTMLInputElement_get_alt),
    put_src: Some(HTMLInputElement_put_src),
    get_src: Some(HTMLInputElement_get_src),
    put_lowsrc: Some(HTMLInputElement_put_lowsrc),
    get_lowsrc: Some(HTMLInputElement_get_lowsrc),
    put_vrml: Some(HTMLInputElement_put_vrml),
    get_vrml: Some(HTMLInputElement_get_vrml),
    put_dynsrc: Some(HTMLInputElement_put_dynsrc),
    get_dynsrc: Some(HTMLInputElement_get_dynsrc),
    get_readyState: Some(HTMLInputElement_get_readyState),
    get_complete: Some(HTMLInputElement_get_complete),
    put_loop: Some(HTMLInputElement_put_loop),
    get_loop: Some(HTMLInputElement_get_loop),
    put_align: Some(HTMLInputElement_put_align),
    get_align: Some(HTMLInputElement_get_align),
    put_onload: Some(HTMLInputElement_put_onload),
    get_onload: Some(HTMLInputElement_get_onload),
    put_onerror: Some(HTMLInputElement_put_onerror),
    get_onerror: Some(HTMLInputElement_get_onerror),
    put_onabort: Some(HTMLInputElement_put_onabort),
    get_onabort: Some(HTMLInputElement_get_onabort),
    put_width: Some(HTMLInputElement_put_width),
    get_width: Some(HTMLInputElement_get_width),
    put_height: Some(HTMLInputElement_put_height),
    get_height: Some(HTMLInputElement_get_height),
    put_start: Some(HTMLInputElement_put_start),
    get_start: Some(HTMLInputElement_get_start),
};

/// htmlinput.c:1151 `static const IHTMLInputTextElementVtbl HTMLInputTextElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLInputTextElementVtbl: IHTMLInputTextElementVtbl = IHTMLInputTextElementVtbl {
    QueryInterface: Some(HTMLInputTextElement_QueryInterface),
    AddRef: Some(HTMLInputTextElement_AddRef),
    Release: Some(HTMLInputTextElement_Release),
    GetTypeInfoCount: Some(HTMLInputTextElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLInputTextElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLInputTextElement_GetIDsOfNames),
    Invoke: Some(HTMLInputTextElement_Invoke),
    get_type: Some(HTMLInputTextElement_get_type),
    put_value: Some(HTMLInputTextElement_put_value),
    get_value: Some(HTMLInputTextElement_get_value),
    put_name: Some(HTMLInputTextElement_put_name),
    get_name: Some(HTMLInputTextElement_get_name),
    put_status: Some(HTMLInputTextElement_put_status),
    get_status: Some(HTMLInputTextElement_get_status),
    put_disabled: Some(HTMLInputTextElement_put_disabled),
    get_disabled: Some(HTMLInputTextElement_get_disabled),
    get_form: Some(HTMLInputTextElement_get_form),
    put_defaultValue: Some(HTMLInputTextElement_put_defaultValue),
    get_defaultValue: Some(HTMLInputTextElement_get_defaultValue),
    put_size: Some(HTMLInputTextElement_put_size),
    get_size: Some(HTMLInputTextElement_get_size),
    put_maxLength: Some(HTMLInputTextElement_put_maxLength),
    get_maxLength: Some(HTMLInputTextElement_get_maxLength),
    select: Some(HTMLInputTextElement_select),
    put_onchange: Some(HTMLInputTextElement_put_onchange),
    get_onchange: Some(HTMLInputTextElement_get_onchange),
    put_onselect: Some(HTMLInputTextElement_put_onselect),
    get_onselect: Some(HTMLInputTextElement_get_onselect),
    put_readOnly: Some(HTMLInputTextElement_put_readOnly),
    get_readOnly: Some(HTMLInputTextElement_get_readOnly),
    createTextRange: Some(HTMLInputTextElement_createTextRange),
};

/// htmlinput.c:1465 `static const IHTMLLabelElementVtbl HTMLLabelElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLLabelElementVtbl: IHTMLLabelElementVtbl = IHTMLLabelElementVtbl {
    QueryInterface: Some(HTMLLabelElement_QueryInterface),
    AddRef: Some(HTMLLabelElement_AddRef),
    Release: Some(HTMLLabelElement_Release),
    GetTypeInfoCount: Some(HTMLLabelElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLLabelElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLLabelElement_GetIDsOfNames),
    Invoke: Some(HTMLLabelElement_Invoke),
    put_htmlFor: Some(HTMLLabelElement_put_htmlFor),
    get_htmlFor: Some(HTMLLabelElement_get_htmlFor),
    put_accessKey: Some(HTMLLabelElement_put_accessKey),
    get_accessKey: Some(HTMLLabelElement_get_accessKey),
};

/// htmlinput.c:1726 `static const IHTMLButtonElementVtbl HTMLButtonElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLButtonElementVtbl: IHTMLButtonElementVtbl = IHTMLButtonElementVtbl {
    QueryInterface: Some(HTMLButtonElement_QueryInterface),
    AddRef: Some(HTMLButtonElement_AddRef),
    Release: Some(HTMLButtonElement_Release),
    GetTypeInfoCount: Some(HTMLButtonElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLButtonElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLButtonElement_GetIDsOfNames),
    Invoke: Some(HTMLButtonElement_Invoke),
    get_type: Some(HTMLButtonElement_get_type),
    put_value: Some(HTMLButtonElement_put_value),
    get_value: Some(HTMLButtonElement_get_value),
    put_name: Some(HTMLButtonElement_put_name),
    get_name: Some(HTMLButtonElement_get_name),
    put_status: Some(HTMLButtonElement_put_status),
    get_status: Some(HTMLButtonElement_get_status),
    put_disabled: Some(HTMLButtonElement_put_disabled),
    get_disabled: Some(HTMLButtonElement_get_disabled),
    get_form: Some(HTMLButtonElement_get_form),
    createTextRange: Some(HTMLButtonElement_createTextRange),
};
