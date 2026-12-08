use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::pluginhost::create_plugin_host;
use crate::mshtml::pluginhost::detach_plugin_host;
use crate::mshtml::htmlelem::elem_string_attr_setter;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::pluginhost::get_plugin_disp;
use crate::mshtml::pluginhost::get_plugin_dispid;
use crate::mshtml::pluginhost::invoke_plugin_prop;
use crate::mshtml::pluginhost::notif_container_change;
use crate::mshtml::ifacewrap::wrap_iface;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    static __wine_dbch___default: *mut __wine_debug_channel;
    fn ros_dbg_log( cls: __wine_debug_class, ch: *mut __wine_debug_channel, file: *const ::core::ffi::c_char, func: *const ::core::ffi::c_char, line: ::core::ffi::c_int, fmt: *const ::core::ffi::c_char, ... );
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLObjectElement_iface_tids: [tid_t; 9] = [
    IHTMLObjectElement2_tid,
    IHTMLObjectElement_tid,
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    NULL_tid,
];

static mut HTMLObjectElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLObjectElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLObjectElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLObjectElement {
    pub plugin_container: HTMLPluginContainer,
    pub IHTMLObjectElement_iface: IHTMLObjectElement,
    pub IHTMLObjectElement2_iface: IHTMLObjectElement2,
    pub nsobject: *mut nsIDOMHTMLObjectElement,
}
pub type PHTMLObjectElement = *mut HTMLObjectElement;

static HTMLObjectElement_put_align_FILE: [u8; 0] = [];
unsafe extern "system" fn HTMLObjectElement_QueryInterface(
    mut iface: *mut IHTMLObjectElement,
    riid: *const IID,
    mut ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);

    return IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.IHTMLDOMNode_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLObjectElement_AddRef(iface: *mut IHTMLObjectElement) -> ULONG {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).plugin_container.element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLObjectElement_Release(iface: *mut IHTMLObjectElement) -> ULONG {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).plugin_container.element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLObjectElement_GetTypeInfoCount(iface: *mut IHTMLObjectElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}

unsafe extern "system" fn HTMLObjectElement_GetTypeInfo(iface: *mut IHTMLObjectElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLObjectElement_GetIDsOfNames(
    iface: *mut IHTMLObjectElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLObjectElement_Invoke(iface: *mut IHTMLObjectElement, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    return IDispatchEx_Invoke(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface),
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

unsafe extern "system" fn HTMLObjectElement_get_object(iface: *mut IHTMLObjectElement, p: *mut *mut IDispatch) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);

    return get_plugin_disp(core::ptr::addr_of_mut!((*This).plugin_container), p);
}

unsafe extern "system" fn HTMLObjectElement_get_classid(
    mut iface: *mut IHTMLObjectElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_classid\0" as *const u8 as *const ::core::ffi::c_char,
            104 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLObjectElement2_get_classid(&raw mut (*This).IHTMLObjectElement2_iface, p);
}

unsafe extern "system" fn HTMLObjectElement_get_data(
    iface: *mut IHTMLObjectElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int
        & ((1 as ::core::ffi::c_int) << (__WINE_DBCL_TRACE as ::core::ffi::c_int)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_data\0" as *const u8 as *const ::core::ffi::c_char,
            113 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return IHTMLObjectElement2_get_data(core::ptr::addr_of_mut!((*This).IHTMLObjectElement2_iface), p);
}

unsafe extern "system" fn HTMLObjectElement_put_recordset(
    mut iface: *mut IHTMLObjectElement,
    mut v: *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const i8,
            b"HTMLObjectElement_put_recordset\0" as *const u8 as *const i8,
            121 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_recordset(
    mut iface: *mut IHTMLObjectElement,
    mut p: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_recordset\0" as *const u8 as *const ::core::ffi::c_char,
            128 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_align(
    iface: *mut IHTMLObjectElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_put_align\0" as *const u8 as *const ::core::ffi::c_char,
            135 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLObjectElement_get_align(
    mut iface: *mut IHTMLObjectElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_align\0" as *const u8 as *const ::core::ffi::c_char,
            142 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_name(iface: *mut IHTMLObjectElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut nsstr: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    nsAString_InitDepend(core::ptr::addr_of_mut!(nsstr), v as *const PRUnichar);
    nsres = nsIDOMHTMLObjectElement_SetName((*This).nsobject, core::ptr::addr_of_mut!(nsstr));
    nsAString_Finish(core::ptr::addr_of_mut!(nsstr));
    return if NS_SUCCEEDED(nsres) != 0 {
        S_OK
    } else {
        E_FAIL
    };
}
unsafe extern "system" fn HTMLObjectElement_get_name(
    mut iface: *mut IHTMLObjectElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut nsstr: nsAString = nsAString {
        v: core::ptr::null_mut::<core::ffi::c_void>(),
        d1: core::ptr::null_mut::<core::ffi::c_void>(),
        d2: 0,
        d3: core::ptr::null_mut::<core::ffi::c_void>(),
    };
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
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLObjectElement_get_name\0" as *const u8 as *const core::ffi::c_char,
            166 as core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            p,
        );
    }
    nsAString_Init(
        core::ptr::addr_of_mut!(nsstr),
        core::ptr::null::<PRUnichar>(),
    );
    nsres = nsIDOMHTMLObjectElement_GetName((*This).nsobject, core::ptr::addr_of_mut!(nsstr));
    return return_nsstr(nsres, core::ptr::addr_of_mut!(nsstr), p);
}

unsafe extern "system" fn HTMLObjectElement_put_codeBase(
    iface: *mut IHTMLObjectElement,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const i8,
            b"HTMLObjectElement_put_codeBase\0" as *const u8 as *const i8,
            176 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLObjectElement_get_codeBase(iface: *mut IHTMLObjectElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0".as_ptr() as *const i8,
            b"HTMLObjectElement_get_codeBase\0".as_ptr() as *const i8,
            183 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_codeType(
    mut iface: *mut IHTMLObjectElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as i32 & ((1 as i32) << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const i8,
            b"HTMLObjectElement_put_codeType\0" as *const u8 as *const i8,
            190 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_codeType(iface: *mut IHTMLObjectElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int & ((1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0".as_ptr() as *const core::ffi::c_char,
            b"HTMLObjectElement_get_codeType\0".as_ptr() as *const core::ffi::c_char,
            197 as core::ffi::c_int,
            b"(%p)->(%p)\n\0".as_ptr() as *const core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLObjectElement_put_code(
    mut iface: *mut IHTMLObjectElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_put_code\0" as *const u8 as *const ::core::ffi::c_char,
            204 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_code(iface: *mut IHTMLObjectElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_code\0" as *const u8 as *const ::core::ffi::c_char,
            211 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLObjectElement_get_BaseHref(
    iface: *mut IHTMLObjectElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const i8,
            b"HTMLObjectElement_get_BaseHref\0" as *const u8 as *const i8,
            218 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_type(iface: *mut IHTMLObjectElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0".as_ptr() as *const i8,
            b"HTMLObjectElement_put_type\0".as_ptr() as *const i8,
            225i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_type(iface: *mut IHTMLObjectElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as ::core::ffi::c_int & ((1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int)) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_type\0" as *const u8 as *const ::core::ffi::c_char,
            232 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_form(
    iface: *mut IHTMLObjectElement,
    p: *mut *mut IHTMLFormElement,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as i32) & ((1 as i32) << (__WINE_DBCL_FIXME as i32)) != 0 {
        let __dbch: *mut core::ffi::c_void = __wine_dbch___default as *mut core::ffi::c_void;
        let __dbcl: u32 = __WINE_DBCL_FIXME as u32;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                .as_ptr() as *const i8,
            b"HTMLObjectElement_get_form\0".as_ptr() as *const i8,
            239,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_width(
    mut iface: *mut IHTMLObjectElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut width_str: nsAString = core::mem::zeroed();
    let mut buf: [PRUnichar; 12] = [0; 12];
    let mut nsres: nsresult = 0;

    if V_VT(&raw mut v) == VT_I4 {
        static formatW: [WCHAR; 3] = [0x0025u16, 0x0064, 0x0000];
        sprintfW(
            (&raw mut buf) as *mut PRUnichar,
            (&raw const formatW) as *const WCHAR,
            V_I4(&raw mut v),
        );
    } else {
        FIXME!("unimplemented for arg %s\n", debugstr_variant(&raw mut v));
        return E_NOTIMPL;
    }

    nsAString_InitDepend(&raw mut width_str, (&raw mut buf) as *mut PRUnichar);
    nsres = nsIDOMHTMLObjectElement_SetWidth((*This).nsobject, &raw mut width_str);
    nsAString_Finish(&raw mut width_str);
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    notif_container_change(&raw mut (*This).plugin_container, DISPID_UNKNOWN);
    return S_OK;
}

unsafe extern "system" fn HTMLObjectElement_get_width(iface: *mut IHTMLObjectElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut width_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult = 0;
    let mut hres: HRESULT = 0;

    TRACE!("(%p)->(%p)\n", This, p);

    nsAString_Init(&raw mut width_str, core::ptr::null());
    nsres = nsIDOMHTMLObjectElement_GetWidth((*This).nsobject, &raw mut width_str);
    if NS_SUCCEEDED(nsres) {
        let mut width: *const PRUnichar = core::ptr::null();

        nsAString_GetData(&raw mut width_str, &raw mut width);
        (*p).n1.n2.vt = VT_BSTR as VARTYPE;
        (*p).n1.n2.n3.bstrVal = SysAllocString(width as *const OLECHAR);
        hres = if !(*p).n1.n2.n3.bstrVal.is_null() {
            S_OK
        } else {
            E_OUTOFMEMORY
        };
    } else {
        ERR!("GetWidth failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(&raw mut width_str);
    return hres;
}

unsafe extern "system" fn HTMLObjectElement_put_height(iface: *mut IHTMLObjectElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut height_str: nsAString = core::mem::zeroed();
    let mut buf: [PRUnichar; 12] = [0; 12];
    let mut nsres: nsresult = 0;

    match V_VT(core::ptr::addr_of_mut!(v)) as i32 {
        VT_I4 => {
            let formatW: [WCHAR; 3] = [0x0025u16, 0x0064, 0x0000];
            sprintfW(buf.as_mut_ptr(), formatW.as_ptr(), V_I4(core::ptr::addr_of_mut!(v)));
        }
        _ => {
            FIXME!("unimplemented for arg %s\n", debugstr_variant(core::ptr::addr_of_mut!(v)));
            return E_NOTIMPL;
        }
    }

    nsAString_InitDepend(core::ptr::addr_of_mut!(height_str), buf.as_mut_ptr());
    nsres = nsIDOMHTMLObjectElement_SetHeight((*This).nsobject, core::ptr::addr_of_mut!(height_str));
    nsAString_Finish(core::ptr::addr_of_mut!(height_str));
    if NS_FAILED(nsres) {
        return E_FAIL;
    }

    notif_container_change(core::ptr::addr_of_mut!((*This).plugin_container), DISPID_UNKNOWN);
    return S_OK;
}

unsafe extern "system" fn HTMLObjectElement_get_height(iface: *mut IHTMLObjectElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut height_str: nsAString = core::mem::zeroed::<nsAString>();
    let mut nsres: nsresult;
    let mut hres: HRESULT;

    TRACE!("(%p)->(%p)\n", This, p);

    nsAString_Init(core::ptr::addr_of_mut!(height_str), core::ptr::null());
    nsres = nsIDOMHTMLObjectElement_GetHeight((*This).nsobject, core::ptr::addr_of_mut!(height_str));
    if NS_SUCCEEDED(nsres) {
        let mut height: *const PRUnichar;

        nsAString_GetData(core::ptr::addr_of_mut!(height_str), core::ptr::addr_of_mut!(height));
        *V_VT(p) = VT_BSTR as VARTYPE;
        *V_BSTR(p) = SysAllocString(height as *const OLECHAR);
        hres = if !(*V_BSTR(p)).is_null() { S_OK } else { E_OUTOFMEMORY };
    } else {
        ERR!("GetHeight failed: %08x\n", nsres);
        hres = E_FAIL;
    }

    nsAString_Finish(core::ptr::addr_of_mut!(height_str));
    return hres;
}
unsafe extern "system" fn HTMLObjectElement_get_readyState(
    iface: *mut IHTMLObjectElement,
    p: *mut LONG,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_readyState\0" as *const u8 as *const ::core::ffi::c_char,
            364 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_onreadystatechange(iface: *mut IHTMLObjectElement, mut v: VARIANT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_variant(core::ptr::addr_of_mut!(v)));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_onreadystatechange(
    mut iface: *mut IHTMLObjectElement,
    mut p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_get_onreadystatechange\0" as *const u8
                as *const ::core::ffi::c_char,
            378 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_onerror(
    iface: *mut IHTMLObjectElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0".as_ptr() as *const i8,
            b"HTMLObjectElement_put_onerror\0".as_ptr() as *const i8,
            385i32,
            b"(%p)->(%s)\n\0".as_ptr() as *const i8,
            This,
            debugstr_variant(&raw mut v),
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLObjectElement_get_onerror(
    iface: *mut IHTMLObjectElement,
    p: *mut VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                .as_ptr() as *const i8,
            b"HTMLObjectElement_get_onerror\0".as_ptr() as *const i8,
            392i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_altHtml(iface: *mut IHTMLObjectElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_put_altHtml\0" as *const u8 as *const ::core::ffi::c_char,
            399 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_altHtml(
    iface: *mut IHTMLObjectElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                .as_ptr() as *const i8,
            b"HTMLObjectElement_get_altHtml\0".as_ptr() as *const i8,
            406i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_put_vspace(iface: *mut IHTMLObjectElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if ((*__wine_dbch___default).flags as core::ffi::c_int
        & ((1 as core::ffi::c_int) << (__WINE_DBCL_FIXME as core::ffi::c_int))) != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"HTMLObjectElement_put_vspace\0" as *const u8 as *const core::ffi::c_char,
            413 as core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const core::ffi::c_char,
            This,
            v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_vspace(iface: *mut IHTMLObjectElement, p: *mut LONG) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    let mut nsres: nsresult = 0;

    nsres = nsIDOMHTMLObjectElement_GetVspace((*This).nsobject, p);
    if NS_FAILED(nsres) {
        ERR!("GetVspace failed: %08x\n", nsres);
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn HTMLObjectElement_put_hspace(iface: *mut IHTMLObjectElement, v: LONG) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    DPRINT1!("(%p)->(%d)\n", This, v);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement_get_hspace(iface: *mut IHTMLObjectElement, p: *mut LONG) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0".as_ptr() as *const i8,
            b"HTMLObjectElement_get_hspace\0".as_ptr() as *const i8,
            443i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IHTMLObjectElement2(
    iface: *mut IHTMLObjectElement2,
) -> *mut HTMLObjectElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLObjectElement, IHTMLObjectElement2_iface)) as *mut HTMLObjectElement
}
unsafe extern "system" fn HTMLObjectElement2_QueryInterface(
    iface: *mut IHTMLObjectElement2,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);

    return IHTMLDOMNode_QueryInterface(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.IHTMLDOMNode_iface),
        riid,
        ppv,
    );
}

unsafe extern "system" fn HTMLObjectElement2_AddRef(iface: *mut IHTMLObjectElement2) -> ULONG {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).plugin_container.element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLObjectElement2_Release(iface: *mut IHTMLObjectElement2) -> ULONG {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).plugin_container.element.node.IHTMLDOMNode_iface));
}
unsafe extern "system" fn HTMLObjectElement2_GetTypeInfoCount(iface: *mut IHTMLObjectElement2, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    return IDispatchEx_GetTypeInfoCount(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface),
        pctinfo,
    );
}
unsafe extern "system" fn HTMLObjectElement2_GetTypeInfo(iface: *mut IHTMLObjectElement2, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}
unsafe extern "system" fn HTMLObjectElement2_GetIDsOfNames(
    iface: *mut IHTMLObjectElement2,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).plugin_container.element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLObjectElement2_Invoke(
    iface: *mut IHTMLObjectElement2,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    return IDispatchEx_Invoke(
        &raw mut (*This)
            .plugin_container
            .element
            .node
            .event_target
            .dispex
            .IDispatchEx_iface,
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

unsafe extern "system" fn HTMLObjectElement2_namedRecordset(
    iface: *mut IHTMLObjectElement2,
    dataMember: BSTR,
    hierarchy: *mut VARIANT,
    ppRecordset: *mut *mut IDispatch,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement2_namedRecordset\0" as *const u8 as *const ::core::ffi::c_char,
            555 as ::core::ffi::c_int,
            b"(%p)->(%s %p %p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(dataMember as *const WCHAR),
            hierarchy,
            ppRecordset,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement2_put_classid(
    iface: *mut IHTMLObjectElement2,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    let mut hres: HRESULT;

    static classidW: [WCHAR; 8] = [0x0063u16, 0x006C, 0x0061, 0x0073, 0x0073, 0x0069, 0x0064, 0x0000];

    DPRINT1!(
        "(%p)->(%s) semi-stub\n",
        This,
        debugstr_w(v as *const WCHAR)
    );

    hres = elem_string_attr_setter(
        core::ptr::addr_of_mut!((*This).plugin_container.element),
        core::ptr::addr_of!(classidW) as *const WCHAR,
        v as *const WCHAR,
    );
    if hres < 0 {
        return hres;
    }

    if !(*This).plugin_container.plugin_host.is_null() {
        DPRINT1!("Host already associated.\n");
        return E_NOTIMPL;
    }

    /*
     * NOTE:
     * If the element is not yet in DOM tree, we should embed it as soon as it's added.
     * However, Gecko for some reason decides not to create NP plugin in this case,
     * so this won't work.
     */

    return create_plugin_host(
        (*This).plugin_container.element.node.doc,
        core::ptr::addr_of_mut!((*This).plugin_container),
    );
}
unsafe extern "system" fn HTMLObjectElement2_get_classid(iface: *mut IHTMLObjectElement2, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement2_put_data(
    iface: *mut IHTMLObjectElement2,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    if (*__wine_dbch___default).flags as i32
        & (1i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const i8,
            b"HTMLObjectElement2_put_data\0" as *const u8 as *const i8,
            597i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLObjectElement2_get_data(
    iface: *mut IHTMLObjectElement2,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_IHTMLObjectElement2(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement2_get_data\0" as *const u8 as *const ::core::ffi::c_char,
            604 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLObjectElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLObjectElement, plugin_container.element.node)) as *mut HTMLObjectElement
}

unsafe extern "C" fn HTMLObjectElement_QI(iface: *mut HTMLDOMNode, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);

    if IsEqualGUID(&raw const IID_IUnknown, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLObjectElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IDispatch, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLObjectElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLObjectElement, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLObjectElement_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_IHTMLObjectElement2, riid) != 0 {
        *ppv = &raw mut (*This).IHTMLObjectElement2_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID(&raw const IID_HTMLPluginContainer, riid) != 0 {
        /* Special pseudo-interface returning HTMLPluginContainse struct. */
        *ppv = &raw mut (*This).plugin_container as *mut core::ffi::c_void;
        node_addref(&raw mut (*This).plugin_container.element.node);
        return S_OK;
    } else {
        let mut hres: HRESULT = 0;

        hres = HTMLElement_QI(&raw mut (*This).plugin_container.element.node, riid, ppv);
        if hres == E_NOINTERFACE
            && !(*This).plugin_container.plugin_host.is_null()
            && !(*(*This).plugin_container.plugin_host).plugin_unk.is_null()
        {
            let mut plugin_iface: *mut IUnknown = core::ptr::null_mut::<IUnknown>();
            let mut ret: *mut IUnknown = core::ptr::null_mut::<IUnknown>();

            hres = IUnknown_QueryInterface(
                (*(*This).plugin_container.plugin_host).plugin_unk,
                riid,
                &raw mut plugin_iface as *mut *mut core::ffi::c_void,
            );
            if hres == S_OK {
                hres = wrap_iface(
                    plugin_iface,
                    &raw mut (*This).IHTMLObjectElement_iface as *mut IUnknown,
                    &raw mut ret,
                );
                IUnknown_Release(plugin_iface);
                if hres < 0 {
                    return hres;
                }

                *ppv = ret as *mut core::ffi::c_void;
                return S_OK;
            }
        }

        return hres;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLObjectElement_destructor(iface: *mut HTMLDOMNode) {
    let mut This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);

    if !(*This).plugin_container.plugin_host.is_null() {
        detach_plugin_host((*This).plugin_container.plugin_host);
    }

    HTMLElement_destructor(core::ptr::addr_of_mut!((*This).plugin_container.element.node));
}

unsafe extern "C" fn HTMLObjectElement_get_readystate(iface: *mut HTMLDOMNode, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn HTMLObjectElement_get_dispid(
    iface: *mut HTMLDOMNode,
    name: BSTR,
    grfdex: DWORD,
    pid: *mut DISPID,
) -> HRESULT {
    let This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);

    return get_plugin_dispid(core::ptr::addr_of_mut!((*This).plugin_container), name, pid);
}

unsafe extern "C" fn HTMLObjectElement_invoke(
    iface: *mut HTMLDOMNode,
    id: DISPID,
    lcid: LCID,
    flags: WORD,
    params: *mut DISPPARAMS,
    res: *mut VARIANT,
    ei: *mut EXCEPINFO,
    caller: *mut IServiceProvider,
) -> HRESULT {
    let mut This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlobject.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLObjectElement_invoke\0" as *const u8 as *const ::core::ffi::c_char,
            706 as ::core::ffi::c_int,
            b"(%p)->(%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            id,
        );
    }
    return invoke_plugin_prop(
        core::ptr::addr_of_mut!((*This).plugin_container),
        id,
        lcid,
        flags,
        params,
        res,
        ei,
    );
}

unsafe extern "C" fn HTMLObjectElement_traverse(
    iface: *mut HTMLDOMNode,
    cb: *mut nsCycleCollectionTraversalCallback,
) {
    let This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsobject.is_null() {
        note_cc_edge(
            (*This).nsobject as *mut nsISupports,
            b"This->nsobject\0".as_ptr() as *const i8,
            cb,
        );
    }
}

unsafe extern "C" fn HTMLObjectElement_unlink(iface: *mut HTMLDOMNode) {
    let This: *mut HTMLObjectElement = impl_from_HTMLDOMNode(iface);

    if !(*This).nsobject.is_null() {
        let nsobject: *mut nsIDOMHTMLObjectElement = (*This).nsobject;

        (*This).nsobject = core::ptr::null_mut();
        nsIDOMHTMLObjectElement_Release(nsobject);
    }
}

#[no_mangle]
pub unsafe extern "C" fn HTMLObjectElement_Create(
    doc: *mut HTMLDocumentNode,
    nselem: *mut nsIDOMHTMLElement,
    elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLObjectElement = core::ptr::null_mut();
    let mut nsres: nsresult = 0;

    ret = heap_alloc_zero(core::mem::size_of::<HTMLObjectElement>()) as *mut HTMLObjectElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }

    (*ret).IHTMLObjectElement_iface.lpVtbl = core::ptr::addr_of!(HTMLObjectElementVtbl);
    (*ret).IHTMLObjectElement2_iface.lpVtbl = core::ptr::addr_of!(HTMLObjectElement2Vtbl);
    (*ret).plugin_container.element.node.vtbl = core::ptr::addr_of!(HTMLObjectElementImplVtbl);

    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).plugin_container.element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLObjectElement_dispex),
    );

    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLObjectElement),
        core::ptr::addr_of_mut!((*ret).nsobject) as *mut *mut core::ffi::c_void,
    );
    assert(nsres == NS_OK);

    *elem = core::ptr::addr_of_mut!((*ret).plugin_container.element);
    return S_OK;
}

// COM vtable tables — generated from htmlobject.c by vtbl_gen.py
/// htmlobject.c:447 `static const IHTMLObjectElementVtbl HTMLObjectElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLObjectElementVtbl: IHTMLObjectElementVtbl = IHTMLObjectElementVtbl {
    QueryInterface: Some(HTMLObjectElement_QueryInterface),
    AddRef: Some(HTMLObjectElement_AddRef),
    Release: Some(HTMLObjectElement_Release),
    GetTypeInfoCount: Some(HTMLObjectElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLObjectElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLObjectElement_GetIDsOfNames),
    Invoke: Some(HTMLObjectElement_Invoke),
    get_object: Some(HTMLObjectElement_get_object),
    get_classid: Some(HTMLObjectElement_get_classid),
    get_data: Some(HTMLObjectElement_get_data),
    putref_recordset: Some(HTMLObjectElement_put_recordset),
    get_recordset: Some(HTMLObjectElement_get_recordset),
    put_align: Some(HTMLObjectElement_put_align),
    get_align: Some(HTMLObjectElement_get_align),
    put_name: Some(HTMLObjectElement_put_name),
    get_name: Some(HTMLObjectElement_get_name),
    put_codeBase: Some(HTMLObjectElement_put_codeBase),
    get_codeBase: Some(HTMLObjectElement_get_codeBase),
    put_codeType: Some(HTMLObjectElement_put_codeType),
    get_codeType: Some(HTMLObjectElement_get_codeType),
    put_code: Some(HTMLObjectElement_put_code),
    get_code: Some(HTMLObjectElement_get_code),
    get_BaseHref: Some(HTMLObjectElement_get_BaseHref),
    put_type: Some(HTMLObjectElement_put_type),
    get_type: Some(HTMLObjectElement_get_type),
    get_form: Some(HTMLObjectElement_get_form),
    put_width: Some(HTMLObjectElement_put_width),
    get_width: Some(HTMLObjectElement_get_width),
    put_height: Some(HTMLObjectElement_put_height),
    get_height: Some(HTMLObjectElement_get_height),
    get_readyState: Some(HTMLObjectElement_get_readyState),
    put_onreadystatechange: Some(HTMLObjectElement_put_onreadystatechange),
    get_onreadystatechange: Some(HTMLObjectElement_get_onreadystatechange),
    put_onerror: Some(HTMLObjectElement_put_onerror),
    get_onerror: Some(HTMLObjectElement_get_onerror),
    put_altHtml: Some(HTMLObjectElement_put_altHtml),
    get_altHtml: Some(HTMLObjectElement_get_altHtml),
    put_vspace: Some(HTMLObjectElement_put_vspace),
    get_vspace: Some(HTMLObjectElement_get_vspace),
    put_hspace: Some(HTMLObjectElement_put_hspace),
    get_hspace: Some(HTMLObjectElement_get_hspace),
};

/// htmlobject.c:608 `static const IHTMLObjectElement2Vtbl HTMLObjectElement2Vtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLObjectElement2Vtbl: IHTMLObjectElement2Vtbl = IHTMLObjectElement2Vtbl {
    QueryInterface: Some(HTMLObjectElement2_QueryInterface),
    AddRef: Some(HTMLObjectElement2_AddRef),
    Release: Some(HTMLObjectElement2_Release),
    GetTypeInfoCount: Some(HTMLObjectElement2_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLObjectElement2_GetTypeInfo),
    GetIDsOfNames: Some(HTMLObjectElement2_GetIDsOfNames),
    Invoke: Some(HTMLObjectElement2_Invoke),
    namedRecordset: Some(HTMLObjectElement2_namedRecordset),
    put_classid: Some(HTMLObjectElement2_put_classid),
    get_classid: Some(HTMLObjectElement2_get_classid),
    put_data: Some(HTMLObjectElement2_put_data),
    get_data: Some(HTMLObjectElement2_get_data),
};

/// htmlobject.c:731 `static const NodeImplVtbl HTMLObjectElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLObjectElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLObjectElement_QI),
    destructor: Some(HTMLObjectElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLElement_handle_event),
    get_attr_col: Some(HTMLElement_get_attr_col),
    get_event_target_ptr: None,
    fire_event: None,
    put_disabled: None,
    get_disabled: None,
    get_document: None,
    get_readystate: Some(HTMLObjectElement_get_readystate),
    get_dispid: Some(HTMLObjectElement_get_dispid),
    invoke: Some(HTMLObjectElement_invoke),
    bind_to_tree: None,
    traverse: Some(HTMLObjectElement_traverse),
    unlink: Some(HTMLObjectElement_unlink),
    is_text_edit: None,
};
