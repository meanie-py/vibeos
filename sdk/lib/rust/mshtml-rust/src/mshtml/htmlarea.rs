use crate::mshtml::htmlelem::HTMLElement_Init;
use crate::mshtml::htmlelem::HTMLElement_QI;
use crate::mshtml::htmlelem::HTMLElement_clone;
use crate::mshtml::htmlelem::HTMLElement_destructor;
use crate::mshtml::htmlelem::HTMLElement_get_attr_col;
use crate::mshtml::htmlelem::HTMLElement_handle_event;
use crate::mshtml::htmlevent::fire_event;
use crate::mshtml::htmlanchor::handle_link_click_event;
use ntdll_sys::nt::*;
use ntdll_sys::nt::tier1::*;
use core::ffi::c_void;

extern "C" {
    fn ros_dbg_log( dbcl: __wine_debug_class, dbch: *mut __wine_debug_channel, file: *const i8, func: *const i8, line: i32, fmt: *const i8, ... );
    static __wine_dbch___default: *mut __wine_debug_channel;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut HTMLAreaElement_iface_tids: [tid_t; 8] = [
    IHTMLDOMNode_tid,
    IHTMLDOMNode2_tid,
    IHTMLElement_tid,
    IHTMLElement2_tid,
    IHTMLElement3_tid,
    IHTMLElement4_tid,
    IHTMLAreaElement_tid,
    NULL_tid,
];

static mut HTMLAreaElement_dispex: dispex_static_data_t = unsafe {
    dispex_static_data_t {
        vtbl: ::core::ptr::null::<dispex_static_data_vtbl_t>(),
        disp_tid: DispHTMLAreaElement_tid,
        data: ::core::ptr::null::<dispex_data_t>() as *mut dispex_data_t,
        iface_tids: &raw const HTMLAreaElement_iface_tids as *const tid_t,
    }
};

#[repr(C)]
pub struct HTMLAreaElement {
    pub element: HTMLElement,
    pub IHTMLAreaElement_iface: IHTMLAreaElement,
    pub nsarea: *mut nsIDOMHTMLAreaElement,
}

pub type PHTMLAreaElement = *mut HTMLAreaElement;

const __WINE_DBCL_FIXME: u32 = 2; // wine debug class index for FIXME

unsafe extern "system" fn HTMLAreaElement_QueryInterface(iface: *mut IHTMLAreaElement, riid: *const IID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);

    return IHTMLDOMNode_QueryInterface(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface), riid, ppv);
}

unsafe extern "system" fn HTMLAreaElement_AddRef(iface: *mut IHTMLAreaElement) -> ULONG {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);

    return IHTMLDOMNode_AddRef(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLAreaElement_Release(iface: *mut IHTMLAreaElement) -> ULONG {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);

    return IHTMLDOMNode_Release(core::ptr::addr_of_mut!((*This).element.node.IHTMLDOMNode_iface));
}

unsafe extern "system" fn HTMLAreaElement_GetTypeInfoCount(iface: *mut IHTMLAreaElement, pctinfo: *mut UINT) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return IDispatchEx_GetTypeInfoCount(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), pctinfo);
}

unsafe extern "system" fn HTMLAreaElement_GetTypeInfo(iface: *mut IHTMLAreaElement, iTInfo: UINT, lcid: LCID, ppTInfo: *mut *mut ITypeInfo) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return IDispatchEx_GetTypeInfo(core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface), iTInfo, lcid, ppTInfo);
}

unsafe extern "system" fn HTMLAreaElement_GetIDsOfNames(
    iface: *mut IHTMLAreaElement,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return IDispatchEx_GetIDsOfNames(
        core::ptr::addr_of_mut!((*This).element.node.event_target.dispex.IDispatchEx_iface),
        riid,
        rgszNames,
        cNames,
        lcid,
        rgDispId,
    );
}

unsafe extern "system" fn HTMLAreaElement_Invoke(
    iface: *mut IHTMLAreaElement,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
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

unsafe extern "system" fn HTMLAreaElement_put_shape(iface: *mut IHTMLAreaElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    FIXME!("(%p)->(%s)\n", This, debugstr_w(v as *const WCHAR));
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_shape(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0".as_ptr() as *const i8,
            b"HTMLAreaElement_get_shape\0".as_ptr() as *const i8,
            97i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_coords(
    mut iface: *mut IHTMLAreaElement,
    mut v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const i8,
            b"HTMLAreaElement_put_coords\0" as *const u8 as *const i8,
            104 as i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_coords(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_href(iface: *mut IHTMLAreaElement, v: BSTR) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_href(
    mut iface: *mut IHTMLAreaElement,
    mut p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_get_href\0" as *const u8 as *const ::core::ffi::c_char,
            125 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_target(iface: *mut IHTMLAreaElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_target\0" as *const u8 as *const ::core::ffi::c_char,
            132 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_target(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    TRACE!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_alt(
    iface: *mut IHTMLAreaElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_alt\0" as *const u8 as *const ::core::ffi::c_char,
            146 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_alt(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}

static HTMLAreaElement_put_noHref: unsafe extern "system" fn(*mut IHTMLAreaElement, VARIANT_BOOL) -> HRESULT = {
    unsafe extern "system" fn HTMLAreaElement_put_noHref(iface: *mut IHTMLAreaElement, v: VARIANT_BOOL) -> HRESULT {
        let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
        if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmlarea.c\0".as_ptr() as *const i8,
                b"HTMLAreaElement_put_noHref\0".as_ptr() as *const i8,
                160i32,
                b"(%p)->(%i)\n\0".as_ptr() as *const i8,
                This,
                v as i32,
            );
        }
        return E_NOTIMPL;
    }
    HTMLAreaElement_put_noHref
};
unsafe extern "system" fn HTMLAreaElement_get_noHref(
    mut iface: *mut IHTMLAreaElement,
    mut p: *mut VARIANT_BOOL,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_get_noHref\0" as *const u8 as *const ::core::ffi::c_char,
            167 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_host(
    iface: *mut IHTMLAreaElement,
    v: BSTR,
) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const i8,
            b"HTMLAreaElement_put_host\0" as *const u8 as *const i8,
            174i32,
            b"(%p)->(%s)\n\0" as *const u8 as *const i8,
            This,
            debugstr_w(v as *const u16),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_host(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0".as_ptr() as *const i8,
            b"HTMLAreaElement_get_host\0".as_ptr() as *const i8,
            181 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_hostname(mut iface: *mut IHTMLAreaElement, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_hostname\0" as *const u8 as *const ::core::ffi::c_char,
            188 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_hostname(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << (__WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0".as_ptr() as *const i8,
            b"HTMLAreaElement_get_hostname\0".as_ptr() as *const i8,
            195,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_pathname(mut iface: *mut IHTMLAreaElement, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_pathname\0" as *const u8 as *const ::core::ffi::c_char,
            202 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_pathname(
    iface: *mut IHTMLAreaElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1 as i32) << __WINE_DBCL_FIXME as i32 != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const i8,
            b"HTMLAreaElement_get_pathname\0" as *const u8 as *const i8,
            209 as i32,
            b"(%p)->(%p)\n\0" as *const u8 as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_port(mut iface: *mut IHTMLAreaElement, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_port\0" as *const u8 as *const ::core::ffi::c_char,
            216 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_port(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0".as_ptr() as *const i8,
            b"HTMLAreaElement_get_port\0".as_ptr() as *const i8,
            223,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_protocol(iface: *mut IHTMLAreaElement, v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    DPRINT1!(
        "(%p)->(%s)\n",
        This,
        debugstr_w(v as *const WCHAR)
    );
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_protocol(
    iface: *mut IHTMLAreaElement,
    p: *mut BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_get_protocol\0" as *const u8 as *const ::core::ffi::c_char,
            237 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_search(
    iface: *mut IHTMLAreaElement,
    v: BSTR,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_search\0" as *const u8 as *const ::core::ffi::c_char,
            244 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_search(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_get_search\0" as *const u8 as *const ::core::ffi::c_char,
            251 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_hash(mut iface: *mut IHTMLAreaElement, mut v: BSTR) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_hash\0" as *const u8 as *const ::core::ffi::c_char,
            258 as ::core::ffi::c_int,
            b"(%p)->(%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            debugstr_w(v as *const WCHAR),
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_hash(iface: *mut IHTMLAreaElement, p: *mut BSTR) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if ((*__wine_dbch___default).flags as i32 & ((1 as i32) << (__WINE_DBCL_FIXME as i32))) != 0 {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0".as_ptr() as *const i8,
            b"HTMLAreaElement_get_hash\0".as_ptr() as *const i8,
            265 as i32,
            b"(%p)->(%p)\n\0".as_ptr() as *const i8,
            This,
            p,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_onblur(iface: *mut IHTMLAreaElement, v: VARIANT) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_onblur(iface: *mut IHTMLAreaElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    DPRINT1!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_put_onfocus(
    mut iface: *mut IHTMLAreaElement,
    mut v: VARIANT,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_onfocus\0" as *const u8 as *const ::core::ffi::c_char,
            286 as ::core::ffi::c_int,
            b"(%p)->(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            &raw mut v,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_get_onfocus(iface: *mut IHTMLAreaElement, p: *mut VARIANT) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_put_tabIndex(iface: *mut IHTMLAreaElement, v: ::core::ffi::c_short) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_put_tabIndex\0" as *const u8 as *const ::core::ffi::c_char,
            300 as ::core::ffi::c_int,
            b"(%p)->(%i)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
            v as ::core::ffi::c_int,
        );
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_get_tabIndex(
    mut iface: *mut IHTMLAreaElement,
    mut p: *mut ::core::ffi::c_short,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    FIXME!("(%p)->(%p)\n", This, p);
    return E_NOTIMPL;
}
unsafe extern "system" fn HTMLAreaElement_focus(mut iface: *mut IHTMLAreaElement) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/mshtml/htmlarea.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"HTMLAreaElement_focus\0" as *const u8 as *const ::core::ffi::c_char,
            314 as ::core::ffi::c_int,
            b"(%p)\n\0" as *const u8 as *const ::core::ffi::c_char,
            This,
        );
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn HTMLAreaElement_blur(iface: *mut IHTMLAreaElement) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_IHTMLAreaElement(iface);
    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_HTMLDOMNode(
    iface: *mut HTMLDOMNode,
) -> *mut HTMLAreaElement {
    (iface as *mut u8).sub(core::mem::offset_of!(HTMLAreaElement, element.node)) as *mut HTMLAreaElement
}

unsafe extern "C" fn HTMLAreaElement_QI(
    iface: *mut HTMLDOMNode,
    riid: *const IID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut This: *mut HTMLAreaElement = impl_from_HTMLDOMNode(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualGUID(core::ptr::addr_of!(IID_IHTMLAreaElement), riid) != 0 {
        if (*__wine_dbch___default).flags as core::ffi::c_int
            & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/win32/mshtml/htmlarea.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"HTMLAreaElement_QI\0" as *const u8 as *const core::ffi::c_char,
                381 as core::ffi::c_int,
                b"(%p)->(IID_IHTMLAreaElement %p)\n\0" as *const u8
                    as *const core::ffi::c_char,
                This,
                ppv,
            );
        }
        *ppv = core::ptr::addr_of_mut!((*This).IHTMLAreaElement_iface) as *mut core::ffi::c_void;
    } else {
        return HTMLElement_QI(
            core::ptr::addr_of_mut!((*This).element.node),
            riid,
            ppv,
        );
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn HTMLAreaElement_handle_event(
    iface: *mut HTMLDOMNode,
    eid: DWORD,
    event: *mut nsIDOMEvent,
    prevent_default: *mut BOOL,
) -> HRESULT {
    let This: *mut HTMLAreaElement = impl_from_HTMLDOMNode(iface);
    let mut href_str: nsAString = core::mem::zeroed();
    let mut target_str: nsAString = core::mem::zeroed();
    let mut nsres: nsresult;

    if eid == EVENTID_CLICK as DWORD {
        'fallback: {
            nsAString_Init(core::ptr::addr_of_mut!(href_str), core::ptr::null_mut());
            nsres = nsIDOMHTMLAreaElement_GetHref((*This).nsarea, core::ptr::addr_of_mut!(href_str));
            if NS_FAILED(nsres) != 0 {
                ERR!("Could not get area href: %08x\n", nsres);
                break 'fallback;
            }

            nsAString_Init(core::ptr::addr_of_mut!(target_str), core::ptr::null_mut());
            nsres = nsIDOMHTMLAreaElement_GetTarget((*This).nsarea, core::ptr::addr_of_mut!(target_str));
            if NS_FAILED(nsres) != 0 {
                ERR!("Could not get area target: %08x\n", nsres);
                break 'fallback;
            }

            return handle_link_click_event(
                core::ptr::addr_of_mut!((*This).element),
                core::ptr::addr_of_mut!(href_str),
                core::ptr::addr_of_mut!(target_str),
                event,
                prevent_default,
            );
        }
        // fallback:
        nsAString_Finish(core::ptr::addr_of_mut!(href_str));
        nsAString_Finish(core::ptr::addr_of_mut!(target_str));
    }

    return HTMLElement_handle_event(
        core::ptr::addr_of_mut!((*This).element.node),
        eid,
        event,
        prevent_default,
    );
}
#[no_mangle]
pub unsafe extern "C" fn HTMLAreaElement_Create(
    mut doc: *mut HTMLDocumentNode,
    mut nselem: *mut nsIDOMHTMLElement,
    mut elem: *mut *mut HTMLElement,
) -> HRESULT {
    let mut ret: *mut HTMLAreaElement = core::ptr::null_mut::<HTMLAreaElement>();
    let mut nsres: nsresult = 0;
    ret = heap_alloc_zero(core::mem::size_of::<HTMLAreaElement>() as size_t) as *mut HTMLAreaElement;
    if ret.is_null() {
        return E_OUTOFMEMORY;
    }
    (*ret).IHTMLAreaElement_iface.lpVtbl = core::ptr::addr_of!(HTMLAreaElementVtbl);
    (*ret).element.node.vtbl = core::ptr::addr_of!(HTMLAreaElementImplVtbl);
    HTMLElement_Init(
        core::ptr::addr_of_mut!((*ret).element),
        doc,
        nselem,
        core::ptr::addr_of_mut!(HTMLAreaElement_dispex),
    );
    nsres = nsIDOMHTMLElement_QueryInterface(
        nselem,
        core::ptr::addr_of!(IID_nsIDOMHTMLAreaElement),
        core::ptr::addr_of_mut!((*ret).nsarea) as *mut *mut ::core::ffi::c_void,
    );
    assert(nsres == NS_OK);
    *elem = core::ptr::addr_of_mut!((*ret).element);
    return S_OK;
}

// COM vtable tables — generated from htmlarea.c by vtbl_gen.py
/// htmlarea.c:325 `static const IHTMLAreaElementVtbl HTMLAreaElementVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAreaElementVtbl: IHTMLAreaElementVtbl = IHTMLAreaElementVtbl {
    QueryInterface: Some(HTMLAreaElement_QueryInterface),
    AddRef: Some(HTMLAreaElement_AddRef),
    Release: Some(HTMLAreaElement_Release),
    GetTypeInfoCount: Some(HTMLAreaElement_GetTypeInfoCount),
    GetTypeInfo: Some(HTMLAreaElement_GetTypeInfo),
    GetIDsOfNames: Some(HTMLAreaElement_GetIDsOfNames),
    Invoke: Some(HTMLAreaElement_Invoke),
    put_shape: Some(HTMLAreaElement_put_shape),
    get_shape: Some(HTMLAreaElement_get_shape),
    put_coords: Some(HTMLAreaElement_put_coords),
    get_coords: Some(HTMLAreaElement_get_coords),
    put_href: Some(HTMLAreaElement_put_href),
    get_href: Some(HTMLAreaElement_get_href),
    put_target: Some(HTMLAreaElement_put_target),
    get_target: Some(HTMLAreaElement_get_target),
    put_alt: Some(HTMLAreaElement_put_alt),
    get_alt: Some(HTMLAreaElement_get_alt),
    put_noHref: Some(HTMLAreaElement_put_noHref),
    get_noHref: Some(HTMLAreaElement_get_noHref),
    put_host: Some(HTMLAreaElement_put_host),
    get_host: Some(HTMLAreaElement_get_host),
    put_hostname: Some(HTMLAreaElement_put_hostname),
    get_hostname: Some(HTMLAreaElement_get_hostname),
    put_pathname: Some(HTMLAreaElement_put_pathname),
    get_pathname: Some(HTMLAreaElement_get_pathname),
    put_port: Some(HTMLAreaElement_put_port),
    get_port: Some(HTMLAreaElement_get_port),
    put_protocol: Some(HTMLAreaElement_put_protocol),
    get_protocol: Some(HTMLAreaElement_get_protocol),
    put_search: Some(HTMLAreaElement_put_search),
    get_search: Some(HTMLAreaElement_get_search),
    put_hash: Some(HTMLAreaElement_put_hash),
    get_hash: Some(HTMLAreaElement_get_hash),
    put_onblur: Some(HTMLAreaElement_put_onblur),
    get_onblur: Some(HTMLAreaElement_get_onblur),
    put_onfocus: Some(HTMLAreaElement_put_onfocus),
    get_onfocus: Some(HTMLAreaElement_get_onfocus),
    put_tabIndex: Some(HTMLAreaElement_put_tabIndex),
    get_tabIndex: Some(HTMLAreaElement_get_tabIndex),
    focus: Some(HTMLAreaElement_focus),
    blur: Some(HTMLAreaElement_blur),
};

/// htmlarea.c:422 `static const NodeImplVtbl HTMLAreaElementImplVtbl`  (slot order: rust:types_amd64.rs)
pub static HTMLAreaElementImplVtbl: NodeImplVtbl = NodeImplVtbl {
    qi: Some(HTMLAreaElement_QI),
    destructor: Some(HTMLElement_destructor),
    cpc_entries: HTMLElement_cpc,
    clone: Some(HTMLElement_clone),
    handle_event: Some(HTMLAreaElement_handle_event),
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
